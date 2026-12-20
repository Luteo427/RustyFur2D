# Записи 1466001–1467000

[По модулям](README.md) · [Предыдущий том](symbols-1466.md) · [Следующий том](symbols-1468.md)

<a id="sym-1466001"></a>

## FMessagingModule::HandleCorePreExit

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 195 · function

```
void FMessagingModule::HandleCorePreExit()
```

Передаёт управление ShutdownDefaultBus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает ShutdownDefaultBus()
```

<a id="sym-1466002"></a>

## IMPLEMENT_MODULE

Source/Runtime/Messaging/Private/MessagingModule.cpp, строка 216 · prototype

```
IMPLEMENT_MODULE(FMessagingModule,Messaging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1466003"></a>

## IAuthorizeMessageRecipients::AuthorizeInterceptor

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 31 · function

```
bool IAuthorizeMessageRecipients::AuthorizeInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FName & MessageType)
```

AST · строки 31–34

```
33 Возвращает AuthorizeInterceptor(Interceptor, UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()))
```

<a id="sym-1466004"></a>

## IAuthorizeMessageRecipients::AuthorizeInterceptor

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 43 · prototype

```
bool IAuthorizeMessageRecipients::AuthorizeInterceptor(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466005"></a>

## IAuthorizeMessageRecipients::AuthorizeRegistration

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 52 · prototype

```
bool IAuthorizeMessageRecipients::AuthorizeRegistration(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient,const FMessageAddress & Address)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466006"></a>

## IAuthorizeMessageRecipients::AuthorizeSubscription

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 62 · function

```
bool IAuthorizeMessageRecipients::AuthorizeSubscription(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FName & TopicPattern)
```

AST · строки 62–65

```
64 Возвращает AuthorizeSubscription(Subscriber, UClass::TryConvertShortTypeNameToPathName<UStruct>(TopicPattern.ToString()))
```

<a id="sym-1466007"></a>

## IAuthorizeMessageRecipients::AuthorizeSubscription

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 74 · prototype

```
bool IAuthorizeMessageRecipients::AuthorizeSubscription(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & TopicPattern)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466008"></a>

## IAuthorizeMessageRecipients::AuthorizeUnregistration

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 82 · prototype

```
bool IAuthorizeMessageRecipients::AuthorizeUnregistration(const FMessageAddress & Address)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466009"></a>

## IAuthorizeMessageRecipients::AuthorizeUnsubscription

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 92 · function

```
bool IAuthorizeMessageRecipients::AuthorizeUnsubscription(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FName & TopicPattern)
```

AST · строки 92–95

```
94 Возвращает AuthorizeUnsubscription(Subscriber, UClass::TryConvertShortTypeNameToPathName<UStruct>(TopicPattern.ToString()))
```

<a id="sym-1466010"></a>

## IAuthorizeMessageRecipients::AuthorizeUnsubscription

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 104 · prototype

```
bool IAuthorizeMessageRecipients::AuthorizeUnsubscription(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & TopicPattern)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466011"></a>

## IAuthorizeMessageRecipients::~IAuthorizeMessageRecipients

Source/Runtime/Messaging/Public/IAuthorizeMessageRecipients.h, строка 109 · prototype

```
IAuthorizeMessageRecipients::~IAuthorizeMessageRecipients()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466012"></a>

## IMessageAttachment::CreateReader

Source/Runtime/Messaging/Public/IMessageAttachment.h, строка 34 · prototype

```
FArchive * IMessageAttachment::CreateReader()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466013"></a>

## IMessageAttachment::~IMessageAttachment

Source/Runtime/Messaging/Public/IMessageAttachment.h, строка 39 · prototype

```
IMessageAttachment::~IMessageAttachment()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466014"></a>

## IMessageBridge::Disable

Source/Runtime/Messaging/Public/IMessageBridge.h, строка 33 · prototype

```
void IMessageBridge::Disable()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466015"></a>

## IMessageBridge::Enable

Source/Runtime/Messaging/Public/IMessageBridge.h, строка 43 · prototype

```
void IMessageBridge::Enable()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466016"></a>

## IMessageBridge::IsEnabled

Source/Runtime/Messaging/Public/IMessageBridge.h, строка 51 · prototype

```
bool IMessageBridge::IsEnabled() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466017"></a>

## IMessageBridge::LookupAddress

Source/Runtime/Messaging/Public/IMessageBridge.h, строка 59 · prototype

```
FGuid IMessageBridge::LookupAddress(const FMessageAddress & InAddress)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466018"></a>

## IMessageBridge::IsSubscribed

Source/Runtime/Messaging/Public/IMessageBridge.h, строка 65 · prototype

```
bool IMessageBridge::IsSubscribed(const FTopLevelAssetPath & MessageType) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466019"></a>

## IMessageBridge::~IMessageBridge

Source/Runtime/Messaging/Public/IMessageBridge.h, строка 70 · prototype

```
IMessageBridge::~IMessageBridge()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466020"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Messaging/Public/IMessageBus.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMessageBusShutdown)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageBusShutdown). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1466021"></a>

## IMessageBus::Forward

Source/Runtime/Messaging/Public/IMessageBus.h, строка 128 · prototype

```
void IMessageBus::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Forwarder)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466022"></a>

## IMessageBus::GetTracer

Source/Runtime/Messaging/Public/IMessageBus.h, строка 135 · prototype

```
TSharedRef<IMessageTracer,ESPMode::ThreadSafe> IMessageBus::GetTracer()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466023"></a>

## IMessageBus::Intercept

Source/Runtime/Messaging/Public/IMessageBus.h, строка 145 · prototype

```
void IMessageBus::Intercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FName & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465781)

Комментарий исходника

```
Adds an interceptor for messages of the specified type.

@param Interceptor The interceptor.
@param MessageType The type of messages to intercept.
@see Unintercept
```

<a id="sym-1466024"></a>

## IMessageBus::Intercept

Source/Runtime/Messaging/Public/IMessageBus.h, строка 154 · prototype

```
void IMessageBus::Intercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466025"></a>

## IMessageBus::Publish

Source/Runtime/Messaging/Public/IMessageBus.h, строка 171 · prototype

```
void IMessageBus::Publish(void * Message,UScriptStruct * TypeInfo,EMessageScope Scope,const TMap<FName,FString> & Annotations,const FTimespan & Delay,const FDateTime & Expiration,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Publisher)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466026"></a>

## IMessageBus::Register

Source/Runtime/Messaging/Public/IMessageBus.h, строка 180 · prototype

```
void IMessageBus::Register(const FMessageAddress & Address,const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Recipient)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466027"></a>

## IMessageBus::Send

Source/Runtime/Messaging/Public/IMessageBus.h, строка 199 · prototype

```
void IMessageBus::Send(void * Message,UScriptStruct * TypeInfo,EMessageFlags Flags,const TMap<FName,FString> & Annotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration,const TSharedRef<IMessageSender,ESPMode::ThreadSafe> & Sender)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466028"></a>

## IMessageBus::Shutdown

Source/Runtime/Messaging/Public/IMessageBus.h, строка 206 · prototype

```
void IMessageBus::Shutdown()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466029"></a>

## IMessageBus::Subscribe

Source/Runtime/Messaging/Public/IMessageBus.h, строка 221 · prototype

```
TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe> IMessageBus::Subscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FName & MessageType,const TRange<EMessageScope> & ScopeRange)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465782)

Комментарий исходника

```
Adds a subscription for published messages of the specified type.

Subscriptions allow message consumers to receive published messages from the message bus.
The returned interface can be used to query the subscription's details and its enabled state.

@param Subscriber The subscriber wishing to receive the messages.
@param MessageType The type of messages to subscribe to (NAME_All = subscribe to all message types).
@param ScopeRange The range of message scopes to include in the subscription.
@return The added subscription, or nullptr if the subscription failed.
@see Unsubscribe
```

<a id="sym-1466030"></a>

## IMessageBus::Subscribe

Source/Runtime/Messaging/Public/IMessageBus.h, строка 235 · prototype

```
TSharedPtr<IMessageSubscription,ESPMode::ThreadSafe> IMessageBus::Subscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType,const TRange<EMessageScope> & ScopeRange)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466031"></a>

## IMessageBus::Unintercept

Source/Runtime/Messaging/Public/IMessageBus.h, строка 245 · prototype

```
void IMessageBus::Unintercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FName & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465783)

Комментарий исходника

```
Removes an interceptor for messages of the specified type.

@param Interceptor The interceptor to remove.
@param MessageType The type of messages to stop intercepting.
@see Intercept
```

<a id="sym-1466032"></a>

## IMessageBus::Unintercept

Source/Runtime/Messaging/Public/IMessageBus.h, строка 254 · prototype

```
void IMessageBus::Unintercept(const TSharedRef<IMessageInterceptor,ESPMode::ThreadSafe> & Interceptor,const FTopLevelAssetPath & MessageType)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466033"></a>

## IMessageBus::Unregister

Source/Runtime/Messaging/Public/IMessageBus.h, строка 262 · prototype

```
void IMessageBus::Unregister(const FMessageAddress & Address)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466034"></a>

## IMessageBus::Unsubscribe

Source/Runtime/Messaging/Public/IMessageBus.h, строка 272 · prototype

```
void IMessageBus::Unsubscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FName & MessageType)
```

[Разбор связанной реализации](symbols-1466.md#sym-1465784)

Комментарий исходника

```
Cancels the specified message subscription.

@param Subscriber The subscriber wishing to stop receiving the messages.
@param MessageType The type of messages to unsubscribe from (NAME_All = all types).
@see Subscribe
```

<a id="sym-1466035"></a>

## IMessageBus::Unsubscribe

Source/Runtime/Messaging/Public/IMessageBus.h, строка 281 · prototype

```
void IMessageBus::Unsubscribe(const TSharedRef<IMessageReceiver,ESPMode::ThreadSafe> & Subscriber,const FTopLevelAssetPath & MessageType)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466036"></a>

## IMessageBus::AddNotificationListener

Source/Runtime/Messaging/Public/IMessageBus.h, строка 287 · prototype

```
void IMessageBus::AddNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466037"></a>

## IMessageBus::RemoveNotificationListener

Source/Runtime/Messaging/Public/IMessageBus.h, строка 293 · prototype

```
void IMessageBus::RemoveNotificationListener(const TSharedRef<IBusListener,ESPMode::ThreadSafe> & Listener)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466038"></a>

## IMessageBus::GetName

Source/Runtime/Messaging/Public/IMessageBus.h, строка 298 · prototype

```
const FString & IMessageBus::GetName() const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466039"></a>

## IMessageBus::OnShutdown

Source/Runtime/Messaging/Public/IMessageBus.h, строка 308 · prototype

```
FOnMessageBusShutdown & IMessageBus::OnShutdown()
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466040"></a>

## IMessageBus::~IMessageBus

Source/Runtime/Messaging/Public/IMessageBus.h, строка 315 · prototype

```
IMessageBus::~IMessageBus()
```

Явное объявление · строки 315–315

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466041"></a>

## IBusListener::~IBusListener

Source/Runtime/Messaging/Public/IMessageBusListener.h, строка 29 · prototype

```
IBusListener::~IBusListener()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466042"></a>

## IBusListener::GetListenerThread

Source/Runtime/Messaging/Public/IMessageBusListener.h, строка 38 · prototype

```
ENamedThreads::Type IBusListener::GetListenerThread() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466043"></a>

## IBusListener::NotifyRegistration

Source/Runtime/Messaging/Public/IMessageBusListener.h, строка 47 · prototype

```
void IBusListener::NotifyRegistration(const FMessageAddress & Address,EMessageBusNotification Notification)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466044"></a>

## FMessageAddress::FMessageAddress

Source/Runtime/Messaging/Public/IMessageContext.h, строка 30 · function

```
FMessageAddress::FMessageAddress()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1466045"></a>

## operator ==

Source/Runtime/Messaging/Public/IMessageContext.h, строка 41 · function

```
bool operator ==(const FMessageAddress & X,const FMessageAddress & Y)
```

AST · строки 41–44

```
43 Возвращает (X.UniqueId == Y.UniqueId)
```

<a id="sym-1466046"></a>

## operator !=

Source/Runtime/Messaging/Public/IMessageContext.h, строка 53 · function

```
bool operator !=(const FMessageAddress & X,const FMessageAddress & Y)
```

AST · строки 53–56

```
55 Возвращает (X.UniqueId != Y.UniqueId)
```

<a id="sym-1466047"></a>

## operator <<

Source/Runtime/Messaging/Public/IMessageContext.h, строка 64 · function

```
FArchive & operator <<(FArchive & Ar,FMessageAddress & A)
```

Границы Ctags · строки 64–67

```
66 Возвращает Ar << A.UniqueId
```

<a id="sym-1466048"></a>

## FMessageAddress::Invalidate

Source/Runtime/Messaging/Public/IMessageContext.h, строка 76 · function

```
void FMessageAddress::Invalidate()
```

Передаёт управление UniqueId.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает UniqueId.Invalidate()
```

<a id="sym-1466049"></a>

## FMessageAddress::IsValid

Source/Runtime/Messaging/Public/IMessageContext.h, строка 87 · function

```
bool FMessageAddress::IsValid() const
```

Возвращает результат UniqueId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает UniqueId.IsValid()
```

<a id="sym-1466050"></a>

## FMessageAddress::ToString

Source/Runtime/Messaging/Public/IMessageContext.h, строка 98 · function

```
FString FMessageAddress::ToString() const
```

Возвращает результат UniqueId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает UniqueId.ToString()
```

<a id="sym-1466051"></a>

## GetTypeHash

Source/Runtime/Messaging/Public/IMessageContext.h, строка 111 · function

```
uint32 GetTypeHash(const FMessageAddress & Address)
```

AST · строки 111–114

```
113 Возвращает FCrc::MemCrc_DEPRECATED(&Address.UniqueId, sizeof(FGuid))
```

<a id="sym-1466052"></a>

## FMessageAddress::NewAddress

Source/Runtime/Messaging/Public/IMessageContext.h, строка 123 · function

```
FMessageAddress FMessageAddress::NewAddress()
```

AST · строки 123–129

```
125 Объявляет — FMessageAddress Result;
126 Записывает в Result.UniqueId значение FGuid::NewGuid()
128 Возвращает Result
```

<a id="sym-1466053"></a>

## FMessageAddress::Parse

Source/Runtime/Messaging/Public/IMessageContext.h, строка 139 · function

```
bool FMessageAddress::Parse(const FString & String,FMessageAddress & OutAddress)
```

Возвращает результат FGuid::Parse с аргументами String, OutAddress.UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FGuid::Parse(String, OutAddress.UniqueId)
```

<a id="sym-1466054"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Messaging/Public/IMessageContext.h, строка 196 · prototype

```
ENUM_CLASS_FLAGS(EMessageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1466055"></a>

## IMessageContext::GetAnnotations

Source/Runtime/Messaging/Public/IMessageContext.h, строка 233 · prototype

```
const TMap<FName,FString> & IMessageContext::GetAnnotations() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466056"></a>

## IMessageContext::GetAttachment

Source/Runtime/Messaging/Public/IMessageContext.h, строка 240 · prototype

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> IMessageContext::GetAttachment() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466057"></a>

## IMessageContext::GetExpiration

Source/Runtime/Messaging/Public/IMessageContext.h, строка 247 · prototype

```
const FDateTime & IMessageContext::GetExpiration() const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466058"></a>

## IMessageContext::GetMessage

Source/Runtime/Messaging/Public/IMessageContext.h, строка 255 · prototype

```
const void * IMessageContext::GetMessage() const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466059"></a>

## IMessageContext::GetMessageTypeInfo

Source/Runtime/Messaging/Public/IMessageContext.h, строка 263 · prototype

```
const TWeakObjectPtr<UScriptStruct> & IMessageContext::GetMessageTypeInfo() const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466060"></a>

## IMessageContext::GetOriginalContext

Source/Runtime/Messaging/Public/IMessageContext.h, строка 270 · prototype

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> IMessageContext::GetOriginalContext() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466061"></a>

## IMessageContext::GetRecipients

Source/Runtime/Messaging/Public/IMessageContext.h, строка 278 · prototype

```
const TArray<FMessageAddress> & IMessageContext::GetRecipients() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466062"></a>

## IMessageContext::GetScope

Source/Runtime/Messaging/Public/IMessageContext.h, строка 285 · prototype

```
EMessageScope IMessageContext::GetScope() const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466063"></a>

## IMessageContext::GetFlags

Source/Runtime/Messaging/Public/IMessageContext.h, строка 292 · prototype

```
EMessageFlags IMessageContext::GetFlags() const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466064"></a>

## IMessageContext::GetSender

Source/Runtime/Messaging/Public/IMessageContext.h, строка 300 · prototype

```
const FMessageAddress & IMessageContext::GetSender() const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466065"></a>

## IMessageContext::GetForwarder

Source/Runtime/Messaging/Public/IMessageContext.h, строка 308 · prototype

```
const FMessageAddress & IMessageContext::GetForwarder() const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466066"></a>

## IMessageContext::GetSenderThread

Source/Runtime/Messaging/Public/IMessageContext.h, строка 316 · prototype

```
ENamedThreads::Type IMessageContext::GetSenderThread() const
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466067"></a>

## IMessageContext::GetTimeForwarded

Source/Runtime/Messaging/Public/IMessageContext.h, строка 324 · prototype

```
const FDateTime & IMessageContext::GetTimeForwarded() const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466068"></a>

## IMessageContext::GetTimeSent

Source/Runtime/Messaging/Public/IMessageContext.h, строка 332 · prototype

```
const FDateTime & IMessageContext::GetTimeSent() const
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466069"></a>

## IMessageContext::GetMessageType

Source/Runtime/Messaging/Public/IMessageContext.h, строка 343 · function

```
FName IMessageContext::GetMessageType() const
```

AST · строки 343–352

```
345 Если (IsValid())
347   Объявляет — UStruct* MessageTypeInfoPtr = GetMessageTypeInfo().Get();
348   Возвращает MessageTypeInfoPtr->GetFName()
351 Возвращает NAME_None
```

<a id="sym-1466070"></a>

## IMessageContext::GetMessageTypePathName

Source/Runtime/Messaging/Public/IMessageContext.h, строка 360 · function

```
FTopLevelAssetPath IMessageContext::GetMessageTypePathName() const
```

AST · строки 360–369

```
362 Если (IsValid())
364   Объявляет — UStruct* MessageTypeInfoPtr = GetMessageTypeInfo().Get();
365   Возвращает MessageTypeInfoPtr->GetStructPathName()
368 Возвращает FTopLevelAssetPath()
```

<a id="sym-1466071"></a>

## IMessageContext::IsForwarded

Source/Runtime/Messaging/Public/IMessageContext.h, строка 377 · function

```
bool IMessageContext::IsForwarded() const
```

AST · строки 377–380

```
379 Возвращает GetOriginalContext().IsValid()
```

<a id="sym-1466072"></a>

## IMessageContext::IsValid

Source/Runtime/Messaging/Public/IMessageContext.h, строка 388 · function

```
bool IMessageContext::IsValid() const
```

AST · строки 388–391

```
390 Возвращает ((GetMessage() != nullptr) && GetMessageTypeInfo().IsValid(false, true))
```

<a id="sym-1466073"></a>

## IMessageContext::~IMessageContext

Source/Runtime/Messaging/Public/IMessageContext.h, строка 396 · prototype

```
IMessageContext::~IMessageContext()
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466074"></a>

## IMessageHandler::HandleMessage

Source/Runtime/Messaging/Public/IMessageHandler.h, строка 22 · prototype

```
void IMessageHandler::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466075"></a>

## IMessageHandler::~IMessageHandler

Source/Runtime/Messaging/Public/IMessageHandler.h, строка 27 · prototype

```
IMessageHandler::~IMessageHandler()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466076"></a>

## IMessageInterceptor::GetDebugName

Source/Runtime/Messaging/Public/IMessageInterceptor.h, строка 25 · prototype

```
FName IMessageInterceptor::GetDebugName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466077"></a>

## IMessageInterceptor::GetInterceptorId

Source/Runtime/Messaging/Public/IMessageInterceptor.h, строка 33 · prototype

```
const FGuid & IMessageInterceptor::GetInterceptorId() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466078"></a>

## IMessageInterceptor::InterceptMessage

Source/Runtime/Messaging/Public/IMessageInterceptor.h, строка 41 · prototype

```
bool IMessageInterceptor::InterceptMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466079"></a>

## IMessageInterceptor::~IMessageInterceptor

Source/Runtime/Messaging/Public/IMessageInterceptor.h, строка 46 · prototype

```
IMessageInterceptor::~IMessageInterceptor()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466080"></a>

## IMessageReceiver::GetDebugName

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 35 · prototype

```
FName IMessageReceiver::GetDebugName() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466081"></a>

## IMessageReceiver::GetRecipientId

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 43 · prototype

```
const FGuid & IMessageReceiver::GetRecipientId() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466082"></a>

## IMessageReceiver::GetRecipientThread

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 53 · prototype

```
ENamedThreads::Type IMessageReceiver::GetRecipientThread() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466083"></a>

## IMessageReceiver::IsLocal

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 64 · prototype

```
bool IMessageReceiver::IsLocal() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466084"></a>

## IMessageReceiver::ReceiveMessage

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 71 · prototype

```
void IMessageReceiver::ReceiveMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466085"></a>

## IMessageReceiver::IsRemote

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 84 · function

```
bool IMessageReceiver::IsRemote() const
```

AST · строки 84–87

```
86 Возвращает !IsLocal()
```

<a id="sym-1466086"></a>

## IMessageReceiver::~IMessageReceiver

Source/Runtime/Messaging/Public/IMessageReceiver.h, строка 92 · prototype

```
IMessageReceiver::~IMessageReceiver()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466087"></a>

## IMessageSender::GetSenderAddress

Source/Runtime/Messaging/Public/IMessageSender.h, строка 36 · prototype

```
FMessageAddress IMessageSender::GetSenderAddress()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466088"></a>

## IMessageSender::NotifyMessageError

Source/Runtime/Messaging/Public/IMessageSender.h, строка 44 · prototype

```
void IMessageSender::NotifyMessageError(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & Error)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466089"></a>

## IMessageSender::~IMessageSender

Source/Runtime/Messaging/Public/IMessageSender.h, строка 49 · prototype

```
IMessageSender::~IMessageSender()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466090"></a>

## IMessageSubscription::Disable

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 33 · prototype

```
void IMessageSubscription::Disable()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466091"></a>

## IMessageSubscription::Enable

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 40 · prototype

```
void IMessageSubscription::Enable()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466092"></a>

## IMessageSubscription::GetMessageType

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 49 · function

```
FName IMessageSubscription::GetMessageType()
```

AST · строки 49–52

```
51 Возвращает GetMessageTypePathName().GetAssetName()
```

<a id="sym-1466093"></a>

## IMessageSubscription::GetMessageTypePathName

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 60 · prototype

```
FTopLevelAssetPath IMessageSubscription::GetMessageTypePathName()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466094"></a>

## IMessageSubscription::GetScopeRange

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 68 · prototype

```
const TRange<EMessageScope> & IMessageSubscription::GetScopeRange()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466095"></a>

## IMessageSubscription::GetSubscriber

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 76 · prototype

```
const TWeakPtr<IMessageReceiver,ESPMode::ThreadSafe> & IMessageSubscription::GetSubscriber()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466096"></a>

## IMessageSubscription::IsEnabled

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 84 · prototype

```
bool IMessageSubscription::IsEnabled()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466097"></a>

## IMessageSubscription::~IMessageSubscription

Source/Runtime/Messaging/Public/IMessageSubscription.h, строка 89 · prototype

```
IMessageSubscription::~IMessageSubscription()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466098"></a>

## IMessageTracer::Break

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 215 · prototype

```
void IMessageTracer::Break()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466099"></a>

## IMessageTracer::Continue

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 222 · prototype

```
void IMessageTracer::Continue()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466100"></a>

## IMessageTracer::IsBreaking

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 230 · prototype

```
bool IMessageTracer::IsBreaking() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466101"></a>

## IMessageTracer::IsRunning

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 238 · prototype

```
bool IMessageTracer::IsRunning() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466102"></a>

## IMessageTracer::Reset

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 241 · prototype

```
void IMessageTracer::Reset()
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466103"></a>

## IMessageTracer::Step

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 248 · prototype

```
void IMessageTracer::Step()
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466104"></a>

## IMessageTracer::Stop

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 255 · prototype

```
void IMessageTracer::Stop()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466105"></a>

## IMessageTracer::Tick

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 263 · prototype

```
bool IMessageTracer::Tick(float DeltaTime)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466106"></a>

## IMessageTracer::GetEndpoints

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 273 · prototype

```
int32 IMessageTracer::GetEndpoints(TArray<TSharedPtr<FMessageTracerEndpointInfo>> & OutEndpoints) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466107"></a>

## IMessageTracer::GetMessages

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 280 · prototype

```
int32 IMessageTracer::GetMessages(TArray<TSharedPtr<FMessageTracerMessageInfo>> & OutMessages) const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466108"></a>

## IMessageTracer::GetMessageTypes

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 289 · prototype

```
int32 IMessageTracer::GetMessageTypes(TArray<TSharedPtr<FMessageTracerTypeInfo>> & OutTypes) const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466109"></a>

## IMessageTracer::HasMessages

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 296 · prototype

```
bool IMessageTracer::HasMessages() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466110"></a>

## IMessageTracer::DECLARE_EVENT_OneParam

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 308 · prototype

```
IMessageTracer::DECLARE_EVENT_OneParam(IMessageTracer,FOnMessageAdded,FMessageTracerMessageInfoRef)
```

Явное объявление · строки 308–308

```
Объявляет событие. Аргументы объявления — (IMessageTracer,FOnMessageAdded,FMessageTracerMessageInfoRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1466111"></a>

## IMessageTracer::DECLARE_EVENT

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 316 · prototype

```
IMessageTracer::DECLARE_EVENT(IMessageTracer,FOnMessagesReset)
```

Явное объявление · строки 316–316

```
Объявляет событие. Аргументы объявления — (IMessageTracer,FOnMessagesReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1466112"></a>

## IMessageTracer::DECLARE_EVENT_OneParam

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 324 · prototype

```
IMessageTracer::DECLARE_EVENT_OneParam(IMessageTracer,FOnTypeAdded,FMessageTracerTypeInfoRef)
```

Явное объявление · строки 324–324

```
Объявляет событие. Аргументы объявления — (IMessageTracer,FOnTypeAdded,FMessageTracerTypeInfoRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1466113"></a>

## IMessageTracer::~IMessageTracer

Source/Runtime/Messaging/Public/IMessageTracer.h, строка 330 · prototype

```
IMessageTracer::~IMessageTracer()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466114"></a>

## IMessageTracerBreakpoint::IsEnabled

Source/Runtime/Messaging/Public/IMessageTracerBreakpoint.h, строка 24 · prototype

```
bool IMessageTracerBreakpoint::IsEnabled() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466115"></a>

## IMessageTracerBreakpoint::ShouldBreak

Source/Runtime/Messaging/Public/IMessageTracerBreakpoint.h, строка 32 · prototype

```
bool IMessageTracerBreakpoint::ShouldBreak(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466116"></a>

## IMessageTracerBreakpoint::~IMessageTracerBreakpoint

Source/Runtime/Messaging/Public/IMessageTracerBreakpoint.h, строка 37 · prototype

```
IMessageTracerBreakpoint::~IMessageTracerBreakpoint()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466117"></a>

## IMessageTransport::GetDebugName

Source/Runtime/Messaging/Public/IMessageTransport.h, строка 29 · prototype

```
FName IMessageTransport::GetDebugName() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466118"></a>

## IMessageTransport::StartTransport

Source/Runtime/Messaging/Public/IMessageTransport.h, строка 38 · prototype

```
bool IMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466119"></a>

## IMessageTransport::StopTransport

Source/Runtime/Messaging/Public/IMessageTransport.h, строка 45 · prototype

```
void IMessageTransport::StopTransport()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466120"></a>

## IMessageTransport::TransportMessage

Source/Runtime/Messaging/Public/IMessageTransport.h, строка 54 · prototype

```
bool IMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466121"></a>

## IMessageTransport::~IMessageTransport

Source/Runtime/Messaging/Public/IMessageTransport.h, строка 59 · prototype

```
IMessageTransport::~IMessageTransport()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466122"></a>

## IMessageTransportHandler::DiscoverTransportNode

Source/Runtime/Messaging/Public/IMessageTransportHandler.h, строка 42 · prototype

```
void IMessageTransportHandler::DiscoverTransportNode(const FGuid & NodeId)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466123"></a>

## IMessageTransportHandler::ForgetTransportNode

Source/Runtime/Messaging/Public/IMessageTransportHandler.h, строка 50 · prototype

```
void IMessageTransportHandler::ForgetTransportNode(const FGuid & NodeId)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466124"></a>

## IMessageTransportHandler::ReceiveTransportMessage

Source/Runtime/Messaging/Public/IMessageTransportHandler.h, строка 58 · prototype

```
void IMessageTransportHandler::ReceiveTransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & NodeId)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466125"></a>

## IMessageTransportHandler::~IMessageTransportHandler

Source/Runtime/Messaging/Public/IMessageTransportHandler.h, строка 63 · prototype

```
IMessageTransportHandler::~IMessageTransportHandler()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466126"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMessaging,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for message bus code
```

<a id="sym-1466127"></a>

## IMessagingModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 31 · prototype

```
IMessagingModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMessageBusStartupOrShutdown,FMessageBusWeakPtr)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageBusStartupOrShutdown,FMessageBusWeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1466128"></a>

## IMessagingModule::OnMessageBusStartup

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 34 · prototype

```
FOnMessageBusStartupOrShutdown & IMessagingModule::OnMessageBusStartup()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466129"></a>

## IMessagingModule::OnMessageBusShutdown

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 37 · prototype

```
FOnMessageBusStartupOrShutdown & IMessagingModule::OnMessageBusShutdown()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466130"></a>

## IMessagingModule::CreateBridge

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 51 · prototype

```
TSharedPtr<IMessageBridge,ESPMode::ThreadSafe> IMessagingModule::CreateBridge(const FMessageAddress & Address,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & Bus,const TSharedRef<IMessageTransport,ESPMode::ThreadSafe> & Transport)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466131"></a>

## IMessagingModule::CreateBus

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 60 · prototype

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> IMessagingModule::CreateBus(const TSharedPtr<IAuthorizeMessageRecipients> & RecipientAuthorizer=nullptr)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466132"></a>

## IMessagingModule::CreateBus

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 70 · prototype

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> IMessagingModule::CreateBus(FString InName,const TSharedPtr<IAuthorizeMessageRecipients> & RecipientAuthorizer=nullptr)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466133"></a>

## IMessagingModule::GetDefaultBus

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 77 · prototype

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> IMessagingModule::GetDefaultBus() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466134"></a>

## IMessagingModule::GetAllBuses

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 85 · prototype

```
TArray<TSharedRef<IMessageBus,ESPMode::ThreadSafe>> IMessagingModule::GetAllBuses() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466135"></a>

## IMessagingModule::Get

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 95 · function

```
IMessagingModule & IMessagingModule::Get()
```

Границы Ctags · строки 95–103

```
97 Ветка препроцессора — #if PLATFORM_IOS
98   Объявляет — static IMessagingModule& MessageModule = FModuleManager::LoadModuleChecked<IMessagingModule>("Messaging");
99   Возвращает MessageModule
100   Ветка препроцессора — #else
101     Возвращает FModuleManager::LoadModuleChecked<IMessagingModule>("Messaging")
```

<a id="sym-1466136"></a>

## IMessagingModule::~IMessagingModule

Source/Runtime/Messaging/Public/IMessagingModule.h, строка 108 · prototype

```
IMessagingModule::~IMessagingModule()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466137"></a>

## IMutableMessageContext::AddRecipient

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 32 · prototype

```
void IMutableMessageContext::AddRecipient(const FMessageAddress & Recipient)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466138"></a>

## IMutableMessageContext::SetAttachment

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 39 · prototype

```
void IMutableMessageContext::SetAttachment(const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & InAttachment)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466139"></a>

## IMutableMessageContext::SetMessage

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 47 · prototype

```
void IMutableMessageContext::SetMessage(void * InMessage,UScriptStruct * InTypeInfo)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466140"></a>

## IMutableMessageContext::SetExpiration

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 54 · prototype

```
void IMutableMessageContext::SetExpiration(const FDateTime & InExpiration)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466141"></a>

## IMutableMessageContext::SetHeader

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 62 · prototype

```
void IMutableMessageContext::SetHeader(const FName & Key,const FString & Value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466142"></a>

## IMutableMessageContext::SetScope

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 69 · prototype

```
void IMutableMessageContext::SetScope(EMessageScope InScope)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466143"></a>

## IMutableMessageContext::SetSender

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 76 · prototype

```
void IMutableMessageContext::SetSender(const FMessageAddress & InSender)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466144"></a>

## IMutableMessageContext::SetTimeSent

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 83 · prototype

```
void IMutableMessageContext::SetTimeSent(const FDateTime & InTimeSent)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466145"></a>

## IMutableMessageContext::~IMutableMessageContext

Source/Runtime/Messaging/Public/IMutableMessageContext.h, строка 88 · prototype

```
IMutableMessageContext::~IMutableMessageContext()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466146"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 107 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnOutboundTransferDataUpdated,FOutboundTransferStatistics)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1466147"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 108 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnInboundTransferDataUpdated,FInboundTransferStatistics)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1466148"></a>

## INetworkMessagingExtension::GetName

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 124 · prototype

```
FName INetworkMessagingExtension::GetName() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466149"></a>

## INetworkMessagingExtension::IsSupportEnabled

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 130 · prototype

```
bool INetworkMessagingExtension::IsSupportEnabled() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466150"></a>

## INetworkMessagingExtension::RestartServices

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 137 · prototype

```
void INetworkMessagingExtension::RestartServices()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466151"></a>

## INetworkMessagingExtension::GetListeningAddresses

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 143 · prototype

```
TArray<FString> INetworkMessagingExtension::GetListeningAddresses() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466152"></a>

## INetworkMessagingExtension::CanProvideNetworkStatistics

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 148 · prototype

```
bool INetworkMessagingExtension::CanProvideNetworkStatistics() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466153"></a>

## INetworkMessagingExtension::GetLatestNetworkStatistics

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 153 · prototype

```
FMessageTransportStatistics INetworkMessagingExtension::GetLatestNetworkStatistics(FGuid NodeId) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466154"></a>

## INetworkMessagingExtension::GetNodeIdFromAddress

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 158 · prototype

```
FGuid INetworkMessagingExtension::GetNodeIdFromAddress(const FMessageAddress & MessageAddress) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466155"></a>

## INetworkMessagingExtension::OnOutboundTransferUpdatedFromThread

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 164 · prototype

```
FOnOutboundTransferDataUpdated & INetworkMessagingExtension::OnOutboundTransferUpdatedFromThread()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466156"></a>

## INetworkMessagingExtension::OnInboundTransferUpdatedFromThread

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 170 · prototype

```
FOnInboundTransferDataUpdated & INetworkMessagingExtension::OnInboundTransferUpdatedFromThread()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466157"></a>

## INetworkMessagingExtension::ShutdownServices

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 178 · prototype

```
void INetworkMessagingExtension::ShutdownServices()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466158"></a>

## INetworkMessagingExtension::GetKnownEndpoints

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 184 · prototype

```
TArray<FString> INetworkMessagingExtension::GetKnownEndpoints() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466159"></a>

## INetworkMessagingExtension::AddEndpoint

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 191 · prototype

```
void INetworkMessagingExtension::AddEndpoint(const FString & InEndpoint)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466160"></a>

## INetworkMessagingExtension::RemoveEndpoint

Source/Runtime/Messaging/Public/INetworkMessagingExtension.h, строка 198 · prototype

```
void INetworkMessagingExtension::RemoveEndpoint(const FString & InEndpoint)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466161"></a>

## IMPLEMENT_MODULE

Source/Runtime/MessagingCommon/Private/MessagingCommonModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MessagingCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1466162"></a>

## FFileMessageAttachment::FFileMessageAttachment

Source/Runtime/MessagingCommon/Public/FileMessageAttachment.h, строка 24 · function

```
FFileMessageAttachment::FFileMessageAttachment(const FString & InFilename)
```

AST · строки 24–27

```
25 Инициализирует — : AutoDeleteFile(false) , Filename(InFilename)
27 Пустое тело функции.
```

<a id="sym-1466163"></a>

## FFileMessageAttachment::FFileMessageAttachment

Source/Runtime/MessagingCommon/Public/FileMessageAttachment.h, строка 35 · function

```
FFileMessageAttachment::FFileMessageAttachment(const FString & InFilename,bool InAutoDeleteFile)
```

AST · строки 35–38

```
36 Инициализирует — : AutoDeleteFile(InAutoDeleteFile) , Filename(InFilename)
38 Пустое тело функции.
```

<a id="sym-1466164"></a>

## FFileMessageAttachment::~FFileMessageAttachment

Source/Runtime/MessagingCommon/Public/FileMessageAttachment.h, строка 41 · function

```
FFileMessageAttachment::~FFileMessageAttachment()
```

AST · строки 41–47

```
43 Если (AutoDeleteFile)
45   Вызывает IFileManager::Get().Delete(*Filename)
```

<a id="sym-1466165"></a>

## FFileMessageAttachment::CreateReader

Source/Runtime/MessagingCommon/Public/FileMessageAttachment.h, строка 53 · function

```
FArchive * FFileMessageAttachment::CreateReader()
```

AST · строки 53–56

```
55 Возвращает IFileManager::Get().CreateFileReader(*Filename)
```

<a id="sym-1466166"></a>

## FMessageBridgeBuilder::FMessageBridgeBuilder

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 21 · function

```
FMessageBridgeBuilder::FMessageBridgeBuilder()
```

AST · строки 21–26

```
22 Инициализирует — : Address(FMessageAddress::NewAddress()) , BusPtr(IMessagingModule::Get().GetDefaultBus()) , Disabled(false) , Transport(nullptr)
26 Пустое тело функции.
```

<a id="sym-1466167"></a>

## FMessageBridgeBuilder::FMessageBridgeBuilder

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 33 · function

```
FMessageBridgeBuilder::FMessageBridgeBuilder(const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & Bus)
```

AST · строки 33–38

```
34 Инициализирует — : Address(FMessageAddress::NewAddress()) , BusPtr(Bus) , Disabled(false) , Transport(nullptr)
38 Пустое тело функции.
```

<a id="sym-1466168"></a>

## FMessageBridgeBuilder::ThatIsDisabled

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 47 · function

```
FMessageBridgeBuilder & FMessageBridgeBuilder::ThatIsDisabled()
```

Границы Ctags · строки 47–52

```
49 Записывает в Disabled значение true
51 Возвращает *this
```

<a id="sym-1466169"></a>

## FMessageBridgeBuilder::UsingTransport

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 60 · function

```
FMessageBridgeBuilder & FMessageBridgeBuilder::UsingTransport(const TSharedRef<IMessageTransport,ESPMode::ThreadSafe> & InTransport)
```

Границы Ctags · строки 60–65

```
62 Записывает в Transport значение InTransport
64 Возвращает *this
```

<a id="sym-1466170"></a>

## FMessageBridgeBuilder::WithAddress

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 75 · function

```
FMessageBridgeBuilder & FMessageBridgeBuilder::WithAddress(const FMessageAddress & InAddress)
```

Границы Ctags · строки 75–80

```
77 Записывает в Address значение InAddress
79 Возвращает *this
```

<a id="sym-1466171"></a>

## FMessageBridgeBuilder::Build

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 89 · function

```
TSharedPtr<IMessageBridge,ESPMode::ThreadSafe> FMessageBridgeBuilder::Build()
```

AST · строки 89–115

```
91 Объявляет — TSharedPtr<IMessageBridge, ESPMode::ThreadSafe> Bridge;
93 Вызывает check(Transport.IsValid())
95 Объявляет — auto Bus = BusPtr.Pin();
97 Если (Bus.IsValid())
99   Записывает в Bridge значение IMessagingModule::Get().CreateBridge(Address, Bus.ToSharedRef(), Transport.ToSharedRef())
101   Если (Bridge.IsValid())
103     Если (Disabled)
105       Вызывает Bridge->Disable()
107     Иначе
109       Вызывает Bridge->Enable()
114 Возвращает Bridge
```

<a id="sym-1466172"></a>

## FMessageBridgeBuilder::operator TSharedPtr<IMessageBridge,ESPMode::ThreadSafe>

Source/Runtime/MessagingCommon/Public/MessageBridgeBuilder.h, строка 122 · function

```
FMessageBridgeBuilder::operator TSharedPtr<IMessageBridge,ESPMode::ThreadSafe>()
```

Возвращает результат Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает Build()
```

<a id="sym-1466173"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 29 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMessageEndpointError,const IMessageContext &,const FString &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMessageEndpointError,const IMessageContext &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1466174"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 45 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBusNotification,const FMessageBusNotification &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBusNotification,const FMessageBusNotification &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1466175"></a>

## FMessageEndpoint::FMessageEndpoint

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 90 · function

```
FMessageEndpoint::FMessageEndpoint(const FName & InName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InBus,const TArray<TSharedPtr<IMessageHandler,ESPMode::ThreadSafe>> & InHandlers,const FOnBusNotification InNotificationDelegate)
```

AST · строки 90–101

```
91 Инициализирует — : Address(FMessageAddress::NewAddress()) , BusPtr(InBus) , Enabled(true) , Handlers(InHandlers) , NotificationDelegate(InNotificationDelegate) , Id(FGuid::NewGuid()) , InboxEnabled(false) , Name(InName)
100 Вызывает SetRecipientThread(FTaskGraphInterface::Get().GetCurrentThreadIfKnown())
```

<a id="sym-1466176"></a>

## FMessageEndpoint::~FMessageEndpoint

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 104 · function

```
FMessageEndpoint::~FMessageEndpoint()
```

AST · строки 104–112

```
106 Объявляет — auto Bus = BusPtr.Pin();
108 Если (Bus.IsValid())
110   Вызывает Bus->Unregister(Address)
```

<a id="sym-1466177"></a>

## FMessageEndpoint::Disable

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 124 · function

```
void FMessageEndpoint::Disable()
```

Выполняет присваивание Enabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в Enabled значение false
```

<a id="sym-1466178"></a>

## FMessageEndpoint::Enable

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 137 · function

```
void FMessageEndpoint::Enable()
```

Выполняет присваивание Enabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в Enabled значение true
```

<a id="sym-1466179"></a>

## FMessageEndpoint::GetAddress

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 147 · function

```
const FMessageAddress & FMessageEndpoint::GetAddress() const
```

Границы Ctags · строки 147–150

```
149 Возвращает Address
```

<a id="sym-1466180"></a>

## FMessageEndpoint::IsConnected

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 158 · function

```
bool FMessageEndpoint::IsConnected() const
```

Возвращает результат BusPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает BusPtr.IsValid()
```

<a id="sym-1466181"></a>

## FMessageEndpoint::IsEnabled

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 169 · function

```
bool FMessageEndpoint::IsEnabled() const
```

AST · строки 169–172

```
171 Возвращает Enabled
```

<a id="sym-1466182"></a>

## FMessageEndpoint::SetRecipientThread

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 188 · function

```
void FMessageEndpoint::SetRecipientThread(const ENamedThreads::Type & NamedThread)
```

AST · строки 188–191

```
190 Записывает в RecipientThread значение ENamedThreads::GetThreadIndex(NamedThread)
```

<a id="sym-1466183"></a>

## FMessageEndpoint::Defer

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 204 · function

```
void FMessageEndpoint::Defer(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FTimespan & Delay)
```

AST · строки 204–212

```
206 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
208 Если (Bus.IsValid())
210   Вызывает Bus->Forward(Context, TArrayBuilder<FMessageAddress>().Add(Address), Delay, AsShared())
```

<a id="sym-1466184"></a>

## FMessageEndpoint::Forward

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 223 · function

```
void FMessageEndpoint::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay)
```

AST · строки 223–231

```
225 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
227 Если (Bus.IsValid())
229   Вызывает Bus->Forward(Context, Recipients, Delay, AsShared())
```

<a id="sym-1466185"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 243 · function

```
void FMessageEndpoint::Publish(void * Message,UScriptStruct * TypeInfo,EMessageScope Scope,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 243–246

```
245 Вызывает Publish(Message, TypeInfo, Scope, TMap<FName, FString>(), Delay, Expiration)
```

<a id="sym-1466186"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 259 · function

```
void FMessageEndpoint::Publish(void * Message,UScriptStruct * TypeInfo,EMessageScope Scope,const TMap<FName,FString> Annotations,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 259–267

```
261 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
263 Если (Bus.IsValid())
265   Вызывает Bus->Publish(Message, TypeInfo, Scope, Annotations, Delay, Expiration, AsShared())
```

<a id="sym-1466187"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 280 · function

```
void FMessageEndpoint::Send(void * Message,UScriptStruct * TypeInfo,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration)
```

Передаёт управление Send с аргументами Message, TypeInfo, EMessageFlags::None, Attachment, Recipients, Delay, Expiration. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает Send(Message, TypeInfo, EMessageFlags::None, Attachment, Recipients, Delay, Expiration)
```

<a id="sym-1466188"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 297 · function

```
void FMessageEndpoint::Send(void * Message,UScriptStruct * TypeInfo,EMessageFlags Flags,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 297–305

```
299 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
301 Если (Bus.IsValid())
303   Вызывает Bus->Send(Message, TypeInfo, Flags, TMap<FName, FString>(), Attachment, Recipients, Delay, Expiration, AsShared())
```

<a id="sym-1466189"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 319 · function

```
void FMessageEndpoint::Send(void * Message,UScriptStruct * TypeInfo,EMessageFlags Flags,const TMap<FName,FString> Annotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 319–327

```
321 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
323 Если (Bus.IsValid())
325   Вызывает Bus->Send(Message, TypeInfo, Flags, Annotations, Attachment, Recipients, Delay, Expiration, AsShared())
```

<a id="sym-1466190"></a>

## FMessageEndpoint::Subscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 336 · function

```
void FMessageEndpoint::Subscribe(const FName & MessageType,const FMessageScopeRange & ScopeRange)
```

AST · строки 336–339

```
338 Вызывает Subscribe(UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()), ScopeRange)
```

<a id="sym-1466191"></a>

## FMessageEndpoint::Subscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 347 · function

```
void FMessageEndpoint::Subscribe(const FTopLevelAssetPath & MessageType,const FMessageScopeRange & ScopeRange)
```

AST · строки 347–355

```
349 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
351 Если (Bus.IsValid())
353   Вызывает Bus->Subscribe(AsShared(), MessageType, ScopeRange)
```

<a id="sym-1466192"></a>

## FMessageEndpoint::Unsubscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 364 · function

```
void FMessageEndpoint::Unsubscribe(const FName & MessageType)
```

AST · строки 364–367

```
366 Вызывает Unsubscribe(UClass::TryConvertShortTypeNameToPathName<UStruct>(MessageType.ToString()))
```

<a id="sym-1466193"></a>

## FMessageEndpoint::Unsubscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 375 · function

```
void FMessageEndpoint::Unsubscribe(const FTopLevelAssetPath & MessageType)
```

AST · строки 375–383

```
377 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = GetBusIfEnabled();
379 Если (Bus.IsValid())
381   Вызывает Bus->Unsubscribe(AsShared(), MessageType)
```

<a id="sym-1466194"></a>

## FMessageEndpoint::DisableInbox

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 394 · function

```
void FMessageEndpoint::DisableInbox()
```

Выполняет присваивание InboxEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–397

```
396 Записывает в InboxEnabled значение false
```

<a id="sym-1466195"></a>

## FMessageEndpoint::EnableInbox

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 408 · function

```
void FMessageEndpoint::EnableInbox()
```

Выполняет присваивание InboxEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–411

```
410 Записывает в InboxEnabled значение true
```

<a id="sym-1466196"></a>

## FMessageEndpoint::IsInboxEmpty

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 419 · function

```
bool FMessageEndpoint::IsInboxEmpty() const
```

Возвращает результат Inbox.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает Inbox.IsEmpty()
```

<a id="sym-1466197"></a>

## FMessageEndpoint::IsInboxEnabled

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 429 · function

```
bool FMessageEndpoint::IsInboxEnabled() const
```

AST · строки 429–432

```
431 Возвращает InboxEnabled
```

<a id="sym-1466198"></a>

## FMessageEndpoint::ProcessInbox

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 443 · function

```
void FMessageEndpoint::ProcessInbox()
```

AST · строки 443–451

```
445 Объявляет — TSharedPtr<IMessageContext, ESPMode::ThreadSafe> Context;
447 Цикл с условием — while (Inbox.Dequeue(Context))
449   Вызывает ProcessMessage(Context.ToSharedRef())
```

<a id="sym-1466199"></a>

## FMessageEndpoint::ReceiveFromInbox

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 464 · function

```
bool FMessageEndpoint::ReceiveFromInbox(TSharedPtr<IMessageContext,ESPMode::ThreadSafe> & OutContext)
```

Возвращает результат Inbox.Dequeue с аргументами OutContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает Inbox.Dequeue(OutContext)
```

<a id="sym-1466200"></a>

## FMessageEndpoint::GetDebugName

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 473 · function

```
FName FMessageEndpoint::GetDebugName() const
```

AST · строки 473–476

```
475 Возвращает Name
```

<a id="sym-1466201"></a>

## FMessageEndpoint::GetRecipientId

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 478 · function

```
const FGuid & FMessageEndpoint::GetRecipientId() const
```

Границы Ctags · строки 478–481

```
480 Возвращает Id
```

<a id="sym-1466202"></a>

## FMessageEndpoint::GetRecipientThread

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 483 · function

```
ENamedThreads::Type FMessageEndpoint::GetRecipientThread() const
```

AST · строки 483–486

```
485 Возвращает RecipientThread
```

<a id="sym-1466203"></a>

## FMessageEndpoint::IsLocal

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 488 · function

```
bool FMessageEndpoint::IsLocal() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 488–491

```
490 Возвращает true
```

<a id="sym-1466204"></a>

## FMessageEndpoint::ReceiveMessage

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 493 · function

```
void FMessageEndpoint::ReceiveMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 493–508

```
495 Если (!Enabled)
497   Завершает вызов без значения
500 Если (InboxEnabled)
502   Вызывает Inbox.Enqueue(Context)
504 Иначе
506   Вызывает ProcessMessage(Context)
```

<a id="sym-1466205"></a>

## FMessageEndpoint::GetListenerThread

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 512 · function

```
ENamedThreads::Type FMessageEndpoint::GetListenerThread() const
```

AST · строки 512–515

```
514 Возвращает RecipientThread
```

<a id="sym-1466206"></a>

## FMessageEndpoint::NotifyRegistration

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 517 · function

```
void FMessageEndpoint::NotifyRegistration(const FMessageAddress & InAddress,EMessageBusNotification InNotification)
```

AST · строки 517–525

```
519 Если (!Enabled)
521   Завершает вызов без значения
524 Вызывает NotificationDelegate.ExecuteIfBound(FMessageBusNotification{ InNotification, InAddress })
```

<a id="sym-1466207"></a>

## FMessageEndpoint::GetSenderAddress

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 531 · function

```
FMessageAddress FMessageEndpoint::GetSenderAddress()
```

AST · строки 531–534

```
533 Возвращает Address
```

<a id="sym-1466208"></a>

## FMessageEndpoint::NotifyMessageError

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 536 · function

```
void FMessageEndpoint::NotifyMessageError(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & Error)
```

AST · строки 536–539

```
538 Вызывает ErrorDelegate.ExecuteIfBound(Context.Get(), Error)
```

<a id="sym-1466209"></a>

## FMessageEndpoint::MakeMessage

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 551 · function

```
T * FMessageEndpoint::MakeMessage(InArgTypes &&...Args)
```

AST · строки 551–558

```
553 Объявляет — void* Buffer = FMemory::Malloc(sizeof(T));
555 Объявляет — T* Message = new (Buffer) T(::Forward<InArgTypes>(Args)...);
557 Возвращает Message
```

<a id="sym-1466210"></a>

## FMessageEndpoint::Forward

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 568 · function

```
void FMessageEndpoint::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FMessageAddress & Recipient)
```

AST · строки 568–571

```
570 Вызывает Forward(Context, TArrayBuilder<FMessageAddress>().Add(Recipient), FTimespan::Zero())
```

<a id="sym-1466211"></a>

## FMessageEndpoint::Forward

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 583 · function

```
void FMessageEndpoint::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FMessageAddress & Recipient,const FTimespan & Delay)
```

AST · строки 583–586

```
585 Вызывает Forward(Context, TArrayBuilder<FMessageAddress>().Add(Recipient), Delay)
```

<a id="sym-1466212"></a>

## FMessageEndpoint::Forward

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 597 · function

```
void FMessageEndpoint::Forward(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FMessageAddress> & Recipients)
```

AST · строки 597–600

```
599 Вызывает Forward(Context, Recipients, FTimespan::Zero())
```

<a id="sym-1466213"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 608 · function

```
void FMessageEndpoint::Publish(MessageType * Message)
```

AST · строки 608–611

```
610 Вызывает Publish(Message, MessageType::StaticStruct(), EMessageScope::Network, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466214"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 620 · function

```
void FMessageEndpoint::Publish(MessageType * Message,EMessageScope Scope)
```

AST · строки 620–623

```
622 Вызывает Publish(Message, MessageType::StaticStruct(), Scope, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466215"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 632 · function

```
void FMessageEndpoint::Publish(MessageType * Message,const TMap<FName,FString> Annotations)
```

AST · строки 632–635

```
634 Вызывает Publish(Message, MessageType::StaticStruct(), EMessageScope::Network, Annotations, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466216"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 645 · function

```
void FMessageEndpoint::Publish(MessageType * Message,const TMap<FName,FString> Annotations,EMessageScope Scope)
```

AST · строки 645–648

```
647 Вызывает Publish(Message, MessageType::StaticStruct(), Scope, Annotations, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466217"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 657 · function

```
void FMessageEndpoint::Publish(MessageType * Message,const FTimespan & Delay)
```

AST · строки 657–660

```
659 Вызывает Publish(Message, MessageType::StaticStruct(), EMessageScope::Network, Delay, FDateTime::MaxValue())
```

<a id="sym-1466218"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 670 · function

```
void FMessageEndpoint::Publish(MessageType * Message,EMessageScope Scope,const FTimespan & Delay)
```

AST · строки 670–673

```
672 Вызывает Publish(Message, MessageType::StaticStruct(), Scope, Delay, FDateTime::MaxValue())
```

<a id="sym-1466219"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 685 · function

```
void FMessageEndpoint::Publish(MessageType * Message,EMessageScope Scope,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 685–688

```
687 Вызывает Publish(Message, MessageType::StaticStruct(), Scope, Delay, Expiration)
```

<a id="sym-1466220"></a>

## FMessageEndpoint::Publish

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 701 · function

```
void FMessageEndpoint::Publish(MessageType * Message,const TMap<FName,FString> Annotations,EMessageScope Scope,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 701–704

```
703 Вызывает Publish(Message, MessageType::StaticStruct(), Scope, Annotations, Delay, Expiration)
```

<a id="sym-1466221"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 714 · function

```
void FMessageEndpoint::Send(MessageType * Message,const FMessageAddress & Recipient)
```

AST · строки 714–717

```
716 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(Recipient), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466222"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 728 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TMap<FName,FString> Annotations,const FMessageAddress & Recipient)
```

AST · строки 728–731

```
730 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, Annotations, nullptr, TArrayBuilder<FMessageAddress>().Add(Recipient), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466223"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 742 · function

```
void FMessageEndpoint::Send(MessageType * Message,const FMessageAddress & Recipient,const FTimespan & Delay)
```

AST · строки 742–745

```
744 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(Recipient), Delay, FDateTime::MaxValue())
```

<a id="sym-1466224"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 757 · function

```
void FMessageEndpoint::Send(MessageType * Message,const FMessageAddress & Recipient,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 757–760

```
759 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(Recipient), Delay, Expiration)
```

<a id="sym-1466225"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 771 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const FMessageAddress & Recipient)
```

AST · строки 771–774

```
773 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, Attachment, TArrayBuilder<FMessageAddress>().Add(Recipient), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466226"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 787 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const FMessageAddress & Recipient,const FDateTime & Expiration,const FTimespan & Delay)
```

AST · строки 787–790

```
789 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, Attachment, TArrayBuilder<FMessageAddress>().Add(Recipient), Delay, Expiration)
```

<a id="sym-1466227"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 804 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TMap<FName,FString> Annotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const FMessageAddress & Recipient,const FDateTime & Expiration,const FTimespan & Delay)
```

AST · строки 804–807

```
806 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, Annotations, Attachment, TArrayBuilder<FMessageAddress>().Add(Recipient), Delay, Expiration)
```

<a id="sym-1466228"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 817 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TArray<FMessageAddress> & Recipients)
```

AST · строки 817–820

```
819 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, nullptr, Recipients, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1466229"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 831 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay)
```

AST · строки 831–834

```
833 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, nullptr, Recipients, Delay, FDateTime::MaxValue())
```

<a id="sym-1466230"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 846 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay)
```

AST · строки 846–849

```
848 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, Attachment, Recipients, Delay, FDateTime::MaxValue())
```

<a id="sym-1466231"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 862 · function

```
void FMessageEndpoint::Send(MessageType * Message,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 862–865

```
864 Вызывает Send(Message, MessageType::StaticStruct(), EMessageFlags::None, Attachment, Recipients, Delay, Expiration)
```

<a id="sym-1466232"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 880 · function

```
void FMessageEndpoint::Send(MessageType * Message,EMessageFlags Flags,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 880–883

```
882 Вызывает Send(Message, MessageType::StaticStruct(), Flags, Attachment, Recipients, Delay, Expiration)
```

<a id="sym-1466233"></a>

## FMessageEndpoint::Send

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 899 · function

```
void FMessageEndpoint::Send(MessageType * Message,EMessageFlags Flags,const TMap<FName,FString> Annotations,const TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> & Attachment,const TArray<FMessageAddress> & Recipients,const FTimespan & Delay,const FDateTime & Expiration)
```

AST · строки 899–902

```
901 Вызывает Send(Message, MessageType::StaticStruct(), Flags, Annotations, Attachment, Recipients, Delay, Expiration)
```

<a id="sym-1466234"></a>

## FMessageEndpoint::Subscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 915 · function

```
void FMessageEndpoint::Subscribe()
```

AST · строки 915–918

```
917 Вызывает Subscribe(MessageType::StaticStruct()->GetStructPathName(), FMessageScopeRange::AtLeast(EMessageScope::Thread))
```

<a id="sym-1466235"></a>

## FMessageEndpoint::Subscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 930 · function

```
void FMessageEndpoint::Subscribe(const FMessageScopeRange & ScopeRange)
```

AST · строки 930–933

```
932 Вызывает Subscribe(MessageType::StaticStruct()->GetStructPathName(), ScopeRange)
```

<a id="sym-1466236"></a>

## FMessageEndpoint::Unsubscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 940 · function

```
void FMessageEndpoint::Unsubscribe()
```

Передаёт управление Unsubscribe с аргументами IMessageBus::PATHNAME_All. Сам вызов записан как отдельная инструкция.

AST · строки 940–943

```
942 Вызывает Unsubscribe(IMessageBus::PATHNAME_All)
```

<a id="sym-1466237"></a>

## FMessageEndpoint::Unsubscribe

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 952 · function

```
void FMessageEndpoint::Unsubscribe()
```

AST · строки 952–955

```
954 Вызывает Unsubscribe(MessageType::StaticStruct()->GetStructPathName())
```

<a id="sym-1466238"></a>

## FMessageEndpoint::SafeRelease

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 970 · function

```
void FMessageEndpoint::SafeRelease(TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & Endpoint)
```

AST · строки 970–977

```
972 Если (Endpoint.IsValid())
974   Вызывает Endpoint->ClearHandlers()
975   Вызывает Endpoint.Reset()
```

<a id="sym-1466239"></a>

## FMessageEndpoint::ClearHandlers

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 985 · function

```
void FMessageEndpoint::ClearHandlers()
```

AST · строки 985–989

```
987 Объявляет — FScopeLock Lock(&HandlersCS);
988 Вызывает Handlers.Empty()
```

<a id="sym-1466240"></a>

## FMessageEndpoint::GetBusIfEnabled

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 996 · function

```
TSharedPtr<IMessageBus,ESPMode::ThreadSafe> FMessageEndpoint::GetBusIfEnabled() const
```

AST · строки 996–1004

```
998 Если (Enabled)
1000   Возвращает BusPtr.Pin()
1003 Возвращает nullptr
```

<a id="sym-1466241"></a>

## FMessageEndpoint::ProcessMessage

Source/Runtime/MessagingCommon/Public/MessageEndpoint.h, строка 1011 · function

```
void FMessageEndpoint::ProcessMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 1011–1024

```
1013 Если (!Context->IsValid())
1015   Завершает вызов без значения
1018 Объявляет — FScopeLock Lock(&HandlersCS);
1020 Цикл — for (int32 HandlerIndex = 0; HandlerIndex < Handlers.Num(); ++HandlerIndex)
1022   Вызывает Handlers[HandlerIndex]->HandleMessage(Context)
```

<a id="sym-1466242"></a>

## FMessageEndpointBuilder::FMessageEndpointBuilder

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 29 · function

```
FMessageEndpointBuilder::FMessageEndpointBuilder(const FName & InName)
```

AST · строки 29–35

```
30 Инициализирует — : BusPtr(IMessagingModule::Get().GetDefaultBus()) , Disabled(false) , InboxEnabled(false) , Name(InName) , RecipientThread(FTaskGraphInterface::Get().GetCurrentThreadIfKnown())
35 Пустое тело функции.
```

<a id="sym-1466243"></a>

## FMessageEndpointBuilder::FMessageEndpointBuilder

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 43 · function

```
FMessageEndpointBuilder::FMessageEndpointBuilder(const FName & InName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InBus)
```

AST · строки 43–49

```
44 Инициализирует — : BusPtr(InBus) , Disabled(false) , InboxEnabled(false) , Name(InName) , RecipientThread(FTaskGraphInterface::Get().GetCurrentThreadIfKnown())
49 Пустое тело функции.
```

<a id="sym-1466244"></a>

## FMessageEndpointBuilder::Handling

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 69 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::Handling(HandlerType * Handler,typename TRawMessageHandler<MessageType,HandlerType>::FuncType HandlerFunc)
```

Границы Ctags · строки 69–74

```
71 Вызывает Handlers.Add(MakeShareable(new TRawMessageHandler<MessageType, HandlerType>(Handler, MoveTemp(HandlerFunc))))
73 Возвращает *this
```

<a id="sym-1466245"></a>

## FMessageEndpointBuilder::Handling

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 91 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::Handling(typename TFunctionMessageHandler<MessageType>::FuncType HandlerFunc)
```

Границы Ctags · строки 91–96

```
93 Вызывает Handlers.Add(MakeShareable(new TFunctionMessageHandler<MessageType>(MoveTemp(HandlerFunc))))
95 Возвращает *this
```

<a id="sym-1466246"></a>

## FMessageEndpointBuilder::NotificationHandling

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 98 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::NotificationHandling(FOnBusNotification && InHandler)
```

Границы Ctags · строки 98–102

```
100 Записывает в OnNotification значение MoveTemp(InHandler)
101 Возвращает *this
```

<a id="sym-1466247"></a>

## FMessageEndpointBuilder::ReceivingOnAnyThread

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 119 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::ReceivingOnAnyThread()
```

Границы Ctags · строки 119–124

```
121 Записывает в RecipientThread значение ENamedThreads::AnyThread
123 Возвращает *this
```

<a id="sym-1466248"></a>

## FMessageEndpointBuilder::ReceivingOnThread

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 138 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::ReceivingOnThread(ENamedThreads::Type NamedThread)
```

Границы Ctags · строки 138–143

```
140 Записывает в RecipientThread значение NamedThread
142 Возвращает *this
```

<a id="sym-1466249"></a>

## FMessageEndpointBuilder::ThatIsDisabled

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 150 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::ThatIsDisabled()
```

Границы Ctags · строки 150–155

```
152 Записывает в Disabled значение true
154 Возвращает *this
```

<a id="sym-1466250"></a>

## FMessageEndpointBuilder::WithCatchall

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 173 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::WithCatchall(HandlerType * Handler,typename TRawMessageCatchall<HandlerType>::FuncType HandlerFunc)
```

Границы Ctags · строки 173–178

```
175 Вызывает Handlers.Add(MakeShareable(new TRawMessageCatchall<HandlerType>(Handler, MoveTemp(HandlerFunc))))
177 Возвращает *this
```

<a id="sym-1466251"></a>

## FMessageEndpointBuilder::WithCatchall

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 194 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::WithCatchall(FFunctionMessageCatchall::FuncType HandlerFunc)
```

Границы Ctags · строки 194–199

```
196 Вызывает Handlers.Add(MakeShareable(new FFunctionMessageCatchall(MoveTemp(HandlerFunc))))
198 Возвращает *this
```

<a id="sym-1466252"></a>

## FMessageEndpointBuilder::WithHandler

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 211 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::WithHandler(const TSharedRef<IMessageHandler,ESPMode::ThreadSafe> & Handler)
```

Границы Ctags · строки 211–216

```
213 Вызывает Handlers.Add(Handler)
215 Возвращает *this
```

<a id="sym-1466253"></a>

## FMessageEndpointBuilder::WithInbox

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 225 · function

```
FMessageEndpointBuilder & FMessageEndpointBuilder::WithInbox()
```

Границы Ctags · строки 225–230

```
227 Записывает в InboxEnabled значение true
229 Возвращает *this
```

<a id="sym-1466254"></a>

## FMessageEndpointBuilder::Build

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 239 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FMessageEndpointBuilder::Build()
```

AST · строки 239–271

```
241 Объявляет — TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> Endpoint;
242 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> Bus = BusPtr.Pin();
244 Если (Bus.IsValid())
246   Записывает в Endpoint значение MakeShared<FMessageEndpoint, ESPMode::ThreadSafe>(Name, Bus.ToSharedRef(), Handlers, OnNotification)
247   Вызывает Bus->Register(Endpoint->GetAddress(), Endpoint.ToSharedRef())
249   Если (OnNotification.IsBound())
251     Вызывает Bus->AddNotificationListener(Endpoint.ToSharedRef())
254   Если (Disabled)
256     Вызывает Endpoint->Disable()
259   Если (InboxEnabled)
261     Вызывает Endpoint->EnableInbox()
262     Вызывает Endpoint->SetRecipientThread(ENamedThreads::AnyThread)
264   Иначе
266     Вызывает Endpoint->SetRecipientThread(RecipientThread)
270 Возвращает Endpoint
```

<a id="sym-1466255"></a>

## FMessageEndpointBuilder::operator TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe>

Source/Runtime/MessagingCommon/Public/MessageEndpointBuilder.h, строка 278 · function

```
FMessageEndpointBuilder::operator TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe>()
```

Возвращает результат Build без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 278–281

```
280 Возвращает Build()
```

<a id="sym-1466256"></a>

## TRawMessageCatchall::TRawMessageCatchall

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 32 · function

```
TRawMessageCatchall::TRawMessageCatchall(HandlerType * InHandler,FuncType InFunc)
```

AST · строки 32–37

```
33 Инициализирует — : Handler(InHandler) , Func(InFunc)
36 Вызывает check(InHandler != nullptr)
```

<a id="sym-1466257"></a>

## TRawMessageCatchall::~TRawMessageCatchall

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 40 · prototype

```
TRawMessageCatchall::~TRawMessageCatchall()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466258"></a>

## TRawMessageCatchall::HandleMessage

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 46 · function

```
void TRawMessageCatchall::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 46–49

```
48 Вызывает (Handler->*Func)(Context)
```

<a id="sym-1466259"></a>

## TRawMessageHandler::TRawMessageHandler

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 84 · function

```
TRawMessageHandler::TRawMessageHandler(HandlerType * InHandler,FuncType InFunc)
```

AST · строки 84–89

```
85 Инициализирует — : Handler(InHandler) , Func(InFunc)
88 Вызывает check(InHandler != nullptr)
```

<a id="sym-1466260"></a>

## TRawMessageHandler::~TRawMessageHandler

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 92 · prototype

```
TRawMessageHandler::~TRawMessageHandler()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466261"></a>

## TRawMessageHandler::HandleMessage

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 98 · function

```
void TRawMessageHandler::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 98–105

```
100 Объявляет — UStruct* Struct = MessageType::StaticStruct();
101 Если (Struct && Context->GetMessageTypePathName() == Struct->GetStructPathName())
103   Вызывает (Handler->*Func)(*static_cast<const MessageType*>(Context->GetMessage()), Context)
```

<a id="sym-1466262"></a>

## FFunctionMessageCatchall::FFunctionMessageCatchall

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 135 · function

```
FFunctionMessageCatchall::FFunctionMessageCatchall(FuncType InFunc)
```

AST · строки 135–137

```
136 Инициализирует — : Func(MoveTemp(InFunc))
137 Пустое тело функции.
```

<a id="sym-1466263"></a>

## FFunctionMessageCatchall::~FFunctionMessageCatchall

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 140 · prototype

```
FFunctionMessageCatchall::~FFunctionMessageCatchall()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466264"></a>

## FFunctionMessageCatchall::HandleMessage

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 146 · function

```
void FFunctionMessageCatchall::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Передаёт управление Func с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Func(Context)
```

<a id="sym-1466265"></a>

## TFunctionMessageHandler::TFunctionMessageHandler

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 179 · function

```
TFunctionMessageHandler::TFunctionMessageHandler(FuncType InFunc)
```

AST · строки 179–181

```
180 Инициализирует — : Func(MoveTemp(InFunc))
181 Пустое тело функции.
```

<a id="sym-1466266"></a>

## TFunctionMessageHandler::~TFunctionMessageHandler

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 184 · prototype

```
TFunctionMessageHandler::~TFunctionMessageHandler()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466267"></a>

## TFunctionMessageHandler::HandleMessage

Source/Runtime/MessagingCommon/Public/MessageHandlers.h, строка 190 · function

```
void TFunctionMessageHandler::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 190–196

```
192 Если (Context->GetMessageTypePathName() == MessageType::StaticStruct()->GetStructPathName())
194   Вызывает Func(*static_cast<const MessageType*>(Context->GetMessage()), Context)
```

<a id="sym-1466268"></a>

## FMessageRpcClient::FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 19 · function

```
FMessageRpcClient::FMessageRpcClient()
```

AST · строки 19–22

```
20 Инициализирует — : FMessageRpcClient(FMessageEndpoint::Builder(TEXT("FMessageRpcClient")))
21 Пустое тело функции.
```

<a id="sym-1466269"></a>

## FMessageRpcClient::FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 24 · function

```
FMessageRpcClient::FMessageRpcClient(const FString & InDebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 24–27

```
25 Инициализирует — : FMessageRpcClient(FMessageEndpoint::Builder(*InDebugName, InMessageBus))
26 Пустое тело функции.
```

<a id="sym-1466270"></a>

## FMessageRpcClient::FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 29 · function

```
FMessageRpcClient::FMessageRpcClient(FMessageEndpointBuilder && InEndpointBuilder)
```

AST · строки 29–36

```
31 Записывает в MessageEndpoint значение InEndpointBuilder .Handling<FMessageRpcProgress>(this, &FMessageRpcClient::HandleProgressMessage) .WithCatchall(this, &FMessageRpcClient::HandleRpcMessages)
35 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FMessageRpcClient::HandleTicker), MESSAGE_RPC_RETRY_INTERVAL)
```

<a id="sym-1466271"></a>

## FMessageRpcClient::~FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 38 · function

```
FMessageRpcClient::~FMessageRpcClient()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1466272"></a>

## FMessageRpcClient::Connect

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 47 · function

```
void FMessageRpcClient::Connect(const FMessageAddress & InServerAddress)
```

AST · строки 47–51

```
49 Вызывает Disconnect()
50 Записывает в ServerAddress значение InServerAddress
```

<a id="sym-1466273"></a>

## FMessageRpcClient::Disconnect

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 54 · function

```
void FMessageRpcClient::Disconnect()
```

AST · строки 54–63

```
56 Цикл — for (TMap<FGuid, TSharedPtr<IMessageRpcCall>>::TIterator It(Calls); It; ++It)
58   Вызывает It.Value()->TimeOut()
61 Вызывает Calls.Empty()
62 Вызывает ServerAddress.Invalidate()
```

<a id="sym-1466274"></a>

## FMessageRpcClient::IsConnected

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 66 · function

```
bool FMessageRpcClient::IsConnected() const
```

Возвращает результат ServerAddress.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ServerAddress.IsValid()
```

<a id="sym-1466275"></a>

## FMessageRpcClient::FindCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 75 · function

```
TSharedPtr<IMessageRpcCall> FMessageRpcClient::FindCall(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 75–79

```
77 Объявляет — auto Request = static_cast<const FRpcMessage*>(Context->GetMessage());
78 Возвращает Calls.FindRef(Request->CallId)
```

<a id="sym-1466276"></a>

## FMessageRpcClient::SendCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 82 · function

```
void FMessageRpcClient::SendCall(const TSharedPtr<IMessageRpcCall> & Call)
```

AST · строки 82–96

```
84 Если (ServerAddress.IsValid())
86   Вызывает MessageEndpoint->Send( Call->ConstructMessage(), Call->GetMessageType(), EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(ServerAddress), FTimespan::Zero(), FDateTime::MaxValue() )
```

<a id="sym-1466277"></a>

## FMessageRpcClient::AddCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 102 · function

```
void FMessageRpcClient::AddCall(const TSharedRef<IMessageRpcCall> & Call)
```

AST · строки 102–106

```
104 Вызывает Calls.Add(Call->GetId(), Call)
105 Вызывает SendCall(Call)
```

<a id="sym-1466278"></a>

## FMessageRpcClient::CancelCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 109 · function

```
void FMessageRpcClient::CancelCall(const FGuid & CallId)
```

AST · строки 109–117

```
111 Объявляет — TSharedPtr<IMessageRpcCall> Call;
113 Если (Calls.RemoveAndCopyValue(CallId, Call))
115   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FMessageRpcCancel>(CallId), ServerAddress)
```

<a id="sym-1466279"></a>

## FMessageRpcClient::HandleProgressMessage

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 123 · function

```
void FMessageRpcClient::HandleProgressMessage(const FMessageRpcProgress & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 123–131

```
125 Объявляет — TSharedPtr<IMessageRpcCall> Call = Calls.FindRef(Message.CallId);
127 Если (Call.IsValid())
129   Вызывает Call->UpdateProgress(Message.Completion, FText::FromString(Message.StatusText))
```

<a id="sym-1466280"></a>

## FMessageRpcClient::HandleRpcMessages

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 134 · function

```
void FMessageRpcClient::HandleRpcMessages(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 134–153

```
136 Объявляет — const TWeakObjectPtr<UScriptStruct>& MessageTypeInfo = Context->GetMessageTypeInfo();
138 Если (!MessageTypeInfo.IsValid())
140   Завершает вызов без значения
143 Если (MessageTypeInfo->IsChildOf(FRpcMessage::StaticStruct()))
145   Объявляет — auto Request = static_cast<const FRpcMessage*>(Context->GetMessage());
146   Объявляет — TSharedPtr<IMessageRpcCall> Call;
148   Если (Calls.RemoveAndCopyValue(Request->CallId, Call))
150     Вызывает Call->Complete(Context)
```

<a id="sym-1466281"></a>

## FMessageRpcClient::HandleTicker

Source/Runtime/MessagingRpc/Private/MessageRpcClient.cpp, строка 156 · function

```
bool FMessageRpcClient::HandleTicker(float DeltaTime)
```

AST · строки 156–178

```
158 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageRpcClient_HandleTicker)
160 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
162 Цикл — for (TMap<FGuid, TSharedPtr<IMessageRpcCall>>::TIterator It(Calls); It; ++It)
164   Объявляет — auto Call = It.Value();
166   Если ((UtcNow - Call->GetTimeCreated()) > FTimespan::FromSeconds(MESSAGE_RPC_RETRY_TIMEOUT))
168     Вызывает It.RemoveCurrent()
169     Вызывает Call->TimeOut()
171   Иначе
171     Если ((UtcNow - Call->GetLastUpdated()) > FTimespan::FromSeconds(MESSAGE_RPC_RETRY_INTERVAL))
173       Вызывает SendCall(Call)
177 Возвращает true
```

<a id="sym-1466282"></a>

## FMessageRpcClient::FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 31 · prototype

```
FMessageRpcClient::FMessageRpcClient()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466268)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1466283"></a>

## FMessageRpcClient::FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 32 · prototype

```
FMessageRpcClient::FMessageRpcClient(const FString & InDebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466269)

<a id="sym-1466284"></a>

## FMessageRpcClient::~FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 35 · prototype

```
FMessageRpcClient::~FMessageRpcClient()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466271)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1466285"></a>

## FMessageRpcClient::Connect

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 41 · prototype

```
void FMessageRpcClient::Connect(const FMessageAddress & InServerAddress)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466272)

<a id="sym-1466286"></a>

## FMessageRpcClient::Disconnect

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 42 · prototype

```
void FMessageRpcClient::Disconnect()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466273)

<a id="sym-1466287"></a>

## FMessageRpcClient::IsConnected

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 43 · prototype

```
bool FMessageRpcClient::IsConnected() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466274)

<a id="sym-1466288"></a>

## FMessageRpcClient::FMessageRpcClient

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 46 · prototype

```
FMessageRpcClient::FMessageRpcClient(FMessageEndpointBuilder && InEndpointBuilder)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466270)

<a id="sym-1466289"></a>

## FMessageRpcClient::FindCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 54 · prototype

```
TSharedPtr<IMessageRpcCall> FMessageRpcClient::FindCall(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466275)

Комментарий исходника

```
Find the active RPC call for a received message.

@param Context The context of the received message.
@return The matching call object, or nullptr if not found.
```

<a id="sym-1466290"></a>

## FMessageRpcClient::SendCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 61 · prototype

```
void FMessageRpcClient::SendCall(const TSharedPtr<IMessageRpcCall> & Call)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466276)

Комментарий исходника

```
Sends an RPC call to the server.

@param Call The RPC call to make.
```

<a id="sym-1466291"></a>

## FMessageRpcClient::AddCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 67 · prototype

```
void FMessageRpcClient::AddCall(const TSharedRef<IMessageRpcCall> & Call)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466277)

<a id="sym-1466292"></a>

## FMessageRpcClient::CancelCall

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 68 · prototype

```
void FMessageRpcClient::CancelCall(const FGuid & CallId)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466278)

<a id="sym-1466293"></a>

## FMessageRpcClient::HandleProgressMessage

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 73 · prototype

```
void FMessageRpcClient::HandleProgressMessage(const FMessageRpcProgress & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466279)

Комментарий исходника

```
Callback for FMessageRpcProgress messages.
```

<a id="sym-1466294"></a>

## FMessageRpcClient::HandleRpcMessages

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 76 · prototype

```
void FMessageRpcClient::HandleRpcMessages(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466280)

Комментарий исходника

```
Callback for handling all message types.
```

<a id="sym-1466295"></a>

## FMessageRpcClient::HandleTicker

Source/Runtime/MessagingRpc/Private/MessageRpcClient.h, строка 79 · prototype

```
bool FMessageRpcClient::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466281)

Комментарий исходника

```
Callback for the ticker.
```

<a id="sym-1466296"></a>

## FMessageRpcServer::FMessageRpcServer

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 20 · function

```
FMessageRpcServer::FMessageRpcServer()
```

AST · строки 20–23

```
21 Инициализирует — : FMessageRpcServer(FMessageEndpoint::Builder(TEXT("FMessageRpcServer")))
22 Пустое тело функции.
```

<a id="sym-1466297"></a>

## FMessageRpcServer::FMessageRpcServer

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 25 · function

```
FMessageRpcServer::FMessageRpcServer(const FString & InDebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 25–28

```
26 Инициализирует — : FMessageRpcServer(FMessageEndpoint::Builder(*InDebugName, InMessageBus))
27 Пустое тело функции.
```

<a id="sym-1466298"></a>

## FMessageRpcServer::FMessageRpcServer

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 30 · function

```
FMessageRpcServer::FMessageRpcServer(FMessageEndpointBuilder && InEndpointBuilder)
```

AST · строки 30–34

```
32 Записывает в MessageEndpoint значение InEndpointBuilder.WithCatchall(this, &FMessageRpcServer::HandleMessage)
33 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FMessageRpcServer::HandleTicker), MESSAGE_RPC_TICK_DELAY)
```

<a id="sym-1466299"></a>

## FMessageRpcServer::~FMessageRpcServer

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 36 · function

```
FMessageRpcServer::~FMessageRpcServer()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickerHandle. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-1466300"></a>

## FMessageRpcServer::GetEndpoint

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 45 · function

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FMessageRpcServer::GetEndpoint() const
```

AST · строки 45–48

```
47 Возвращает MessageEndpoint
```

<a id="sym-1466301"></a>

## FMessageRpcServer::AddHandler

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 50 · function

```
void FMessageRpcServer::AddHandler(const FTopLevelAssetPath & RequestMessageType,const TSharedRef<IMessageRpcHandler> & Handler)
```

Передаёт управление Handlers.Add с аргументами RequestMessageType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Handlers.Add(RequestMessageType, Handler)
```

<a id="sym-1466302"></a>

## FMessageRpcServer::GetAddress

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 56 · function

```
const FMessageAddress & FMessageRpcServer::GetAddress() const
```

Возвращает результат MessageEndpoint->GetAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает MessageEndpoint->GetAddress()
```

<a id="sym-1466303"></a>

## FMessageRpcServer::OnNoHandler

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 63 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnMessageRpcNoHandler & FMessageRpcServer::OnNoHandler()
```

Границы Ctags · строки 63–66

```
65 Возвращает NoHandlerDelegate
```

<a id="sym-1466304"></a>

## FMessageRpcServer::OnNoHandlerWithPathName

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 69 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnMessagePathNameRpcNoHandler & FMessageRpcServer::OnNoHandlerWithPathName()
```

Границы Ctags · строки 69–72

```
71 Возвращает NoHandlerDelegateWithPathName
```

<a id="sym-1466305"></a>

## FMessageRpcServer::SetSendProgressUpdate

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 74 · function

```
void FMessageRpcServer::SetSendProgressUpdate(bool InSendProgress)
```

Выполняет присваивание bSendProgress из InSendProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в bSendProgress значение InSendProgress
```

<a id="sym-1466306"></a>

## FMessageRpcServer::ProcessCancelation

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 82 · function

```
void FMessageRpcServer::ProcessCancelation(const FMessageRpcCancel & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 82–90

```
84 Объявляет — FReturnInfo ReturnInfo;
86 Если (Returns.RemoveAndCopyValue(Message.CallId, ReturnInfo))
88   Вызывает ReturnInfo.Return->Cancel()
```

<a id="sym-1466307"></a>

## FMessageRpcServer::ProcessRequest

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 93 · function

```
void FMessageRpcServer::ProcessRequest(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 93–130

```
95 Объявляет — auto Message = (FRpcMessage*)Context->GetMessage();
96 Объявляет — const FTopLevelAssetPath MessageType = Context->GetMessageTypePathName();
98 Если (!Handlers.Contains(MessageType))
100   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Keeping checking and executing NoHandlerDelegate for backwards compatibility if (!NoHandlerDelegateWithPathName.IsBound() && !NoHandlerDelegate.IsBound())
104   Завершает вызов без значения
107   Вызывает NoHandlerDelegateWithPathName.ExecuteIfBound(MessageType)
108   Вызывает NoHandlerDelegate.ExecuteIfBound(MessageType.GetAssetName())
109   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
112 Объявляет — auto Handler = Handlers.FindRef(MessageType);
114 Если (Handler.IsValid())
116   Объявляет — FReturnInfo ReturnInfo;
118   Записывает в ReturnInfo.ClientAddress значение Context->GetSender()
119   Записывает в ReturnInfo.LastProgressSent значение FDateTime::UtcNow()
120   Записывает в ReturnInfo.Return значение Handler->HandleRequest(Context)
123   Вызывает Returns.Add(Message->CallId, ReturnInfo)
125 Иначе
128   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FMessageRpcUnhandled>(Message->CallId), Context->GetSender())
```

<a id="sym-1466308"></a>

## FMessageRpcServer::SendProgress

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 133 · function

```
void FMessageRpcServer::SendProgress(const FGuid & CallId,const FReturnInfo & ReturnInfo)
```

AST · строки 133–146

```
135 Объявляет — const TSharedPtr<IAsyncProgress>& Progress = ReturnInfo.Progress;
136 Объявляет — const TSharedPtr<IAsyncTask>& Task = ReturnInfo.Task;
138 Вызывает MessageEndpoint->Send( FMessageEndpoint::MakeMessage<FMessageRpcProgress>( CallId, Progress.IsValid() ? Progress->GetCompletion().Get(-1.0f) : -1.0f, Progress.IsValid() ? Progress->GetStatusText() : FText::GetEmpty() ), ReturnInfo.ClientAddress )
```

<a id="sym-1466309"></a>

## FMessageRpcServer::SendResult

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 149 · function

```
void FMessageRpcServer::SendResult(const FGuid & CallId,const FReturnInfo & ReturnInfo)
```

AST · строки 149–163

```
151 Объявляет — FRpcMessage* Message = ReturnInfo.Return->CreateResponseMessage();
152 Записывает в Message->CallId значение CallId
154 Вызывает MessageEndpoint->Send( Message, ReturnInfo.Return->GetResponseTypeInfo(), EMessageFlags::None, nullptr, TArrayBuilder<FMessageAddress>().Add(ReturnInfo.ClientAddress), FTimespan::Zero(), FDateTime::MaxValue() )
```

<a id="sym-1466310"></a>

## FMessageRpcServer::HandleMessage

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 169 · function

```
void FMessageRpcServer::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 169–186

```
171 Объявляет — const TWeakObjectPtr<UScriptStruct>& MessageTypeInfo = Context->GetMessageTypeInfo();
173 Если (!MessageTypeInfo.IsValid())
175   Завершает вызов без значения
178 Если (MessageTypeInfo == FMessageRpcCancel::StaticStruct())
180   Вызывает ProcessCancelation(*static_cast<const FMessageRpcCancel*>(Context->GetMessage()), Context)
182 Иначе
182   Если (MessageTypeInfo->IsChildOf(FRpcMessage::StaticStruct()))
184     Вызывает ProcessRequest(Context)
```

<a id="sym-1466311"></a>

## FMessageRpcServer::HandleTicker

Source/Runtime/MessagingRpc/Private/MessageRpcServer.cpp, строка 189 · function

```
bool FMessageRpcServer::HandleTicker(float DeltaTime)
```

AST · строки 189–213

```
191 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageRpcServer_HandleTicker)
193 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
195 Цикл — for (TMap<FGuid, FReturnInfo>::TIterator It(Returns); It; ++It)
197   Объявляет — FReturnInfo& ReturnInfo = It.Value();
199   Если (ReturnInfo.Return->IsReady())
201     Вызывает SendResult(It.Key(), ReturnInfo)
202     Вызывает It.RemoveCurrent()
204   Иначе
204     Если (bSendProgress && (UtcNow - ReturnInfo.LastProgressSent > FTimespan::FromSeconds(MESSAGE_RPC_PROGRESS_INTERVAL)))
207       Вызывает SendProgress(It.Key(), ReturnInfo)
208       Записывает в ReturnInfo.LastProgressSent значение UtcNow
212 Возвращает true
```

<a id="sym-1466312"></a>

## FMessagingRpcModule::CreateRpcClient

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 19 · function

```
TSharedRef<IMessageRpcClient> FMessagingRpcModule::CreateRpcClient()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FMessageRpcClient>()
```

<a id="sym-1466313"></a>

## FMessagingRpcModule::CreateRpcClient

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 24 · function

```
TSharedRef<IMessageRpcClient> FMessagingRpcModule::CreateRpcClient(const FString & DebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & MessageBus)
```

AST · строки 24–27

```
26 Возвращает MakeShared<FMessageRpcClient>(DebugName, MessageBus)
```

<a id="sym-1466314"></a>

## FMessagingRpcModule::CreateRpcServer

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 29 · function

```
TSharedRef<IMessageRpcServer> FMessagingRpcModule::CreateRpcServer()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FMessageRpcServer>()
```

<a id="sym-1466315"></a>

## FMessagingRpcModule::CreateRpcServer

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 34 · function

```
TSharedRef<IMessageRpcServer> FMessagingRpcModule::CreateRpcServer(const FString & DebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & MessageBus)
```

AST · строки 34–37

```
36 Возвращает MakeShared<FMessageRpcServer>(DebugName, MessageBus)
```

<a id="sym-1466316"></a>

## FMessagingRpcModule::StartupModule

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 43 · function

```
void FMessagingRpcModule::StartupModule()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1466317"></a>

## FMessagingRpcModule::ShutdownModule

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 44 · function

```
void FMessagingRpcModule::ShutdownModule()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1466318"></a>

## FMessagingRpcModule::SupportsDynamicReloading

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 46 · function

```
bool FMessagingRpcModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-1466319"></a>

## IMPLEMENT_MODULE

Source/Runtime/MessagingRpc/Private/MessagingRpcModule.cpp, строка 53 · prototype

```
IMPLEMENT_MODULE(FMessagingRpcModule,MessagingRpc)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1466320"></a>

## IMessageRpcCall::Complete

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 33 · prototype

```
void IMessageRpcCall::Complete(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & ResponseContext)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466321"></a>

## IMessageRpcCall::GetId

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 40 · prototype

```
const FGuid & IMessageRpcCall::GetId() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466322"></a>

## IMessageRpcCall::GetMessageTemplate

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 47 · prototype

```
void * IMessageRpcCall::GetMessageTemplate() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466323"></a>

## IMessageRpcCall::ConstructMessage

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 54 · prototype

```
void * IMessageRpcCall::ConstructMessage() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466324"></a>

## IMessageRpcCall::GetLastUpdated

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 61 · prototype

```
FDateTime IMessageRpcCall::GetLastUpdated() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466325"></a>

## IMessageRpcCall::GetMessageType

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 68 · prototype

```
UScriptStruct * IMessageRpcCall::GetMessageType() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466326"></a>

## IMessageRpcCall::GetTimeCreated

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 75 · prototype

```
FDateTime IMessageRpcCall::GetTimeCreated() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466327"></a>

## IMessageRpcCall::TimeOut

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 82 · prototype

```
void IMessageRpcCall::TimeOut()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466328"></a>

## IMessageRpcCall::UpdateProgress

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 90 · prototype

```
void IMessageRpcCall::UpdateProgress(float InCompletion,const FText & InStatusText)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466329"></a>

## IMessageRpcCall::~IMessageRpcCall

Source/Runtime/MessagingRpc/Public/IMessageRpcCall.h, строка 95 · prototype

```
IMessageRpcCall::~IMessageRpcCall()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466330"></a>

## IMessageRpcClient::FCall::FCall

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 28 · function

```
IMessageRpcClient::FCall::FCall()
```

AST · строки 28–31

```
29 Инициализирует — : State(EAsyncTaskState::Running) , TimeCreated(FDateTime::UtcNow())
31 Пустое тело функции.
```

<a id="sym-1466331"></a>

## IMessageRpcClient::FCall::OnCancelled

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 35 · function

```
FSimpleDelegate & IMessageRpcClient::FCall::OnCancelled()
```

Границы Ctags · строки 35–38

```
37 Возвращает CanceledDelegate
```

<a id="sym-1466332"></a>

## IMessageRpcClient::FCall::GetCompletion

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 42 · function

```
TOptional<float> IMessageRpcClient::FCall::GetCompletion()
```

AST · строки 42–45

```
44 Возвращает Completion
```

<a id="sym-1466333"></a>

## IMessageRpcClient::FCall::GetStatusText

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 47 · function

```
FText IMessageRpcClient::FCall::GetStatusText()
```

AST · строки 47–50

```
49 Возвращает StatusText
```

<a id="sym-1466334"></a>

## IMessageRpcClient::FCall::OnProgressChanged

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 52 · function

```
FSimpleDelegate & IMessageRpcClient::FCall::OnProgressChanged()
```

Границы Ctags · строки 52–55

```
54 Возвращает ProgressChangedDelegate
```

<a id="sym-1466335"></a>

## IMessageRpcClient::FCall::Cancel

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 59 · function

```
void IMessageRpcClient::FCall::Cancel()
```

AST · строки 59–63

```
61 Записывает в State значение EAsyncTaskState::Cancelled
62 Вызывает CanceledDelegate.ExecuteIfBound()
```

<a id="sym-1466336"></a>

## IMessageRpcClient::FCall::GetTaskState

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 65 · function

```
EAsyncTaskState IMessageRpcClient::FCall::GetTaskState()
```

AST · строки 65–68

```
67 Возвращает State
```

<a id="sym-1466337"></a>

## IMessageRpcClient::FCall::GetLastUpdated

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 72 · function

```
FDateTime IMessageRpcClient::FCall::GetLastUpdated() const
```

AST · строки 72–75

```
74 Возвращает LastUpdated
```

<a id="sym-1466338"></a>

## IMessageRpcClient::FCall::GetTimeCreated

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 77 · function

```
FDateTime IMessageRpcClient::FCall::GetTimeCreated() const
```

AST · строки 77–80

```
79 Возвращает TimeCreated
```

<a id="sym-1466339"></a>

## IMessageRpcClient::FCall::UpdateProgress

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 82 · function

```
void IMessageRpcClient::FCall::UpdateProgress(float InCompletion,const FText & InStatusText)
```

AST · строки 82–89

```
84 Записывает в Completion значение InCompletion
85 Записывает в StatusText значение InStatusText
86 Записывает в LastUpdated значение FDateTime::UtcNow()
88 Вызывает ProgressChangedDelegate.ExecuteIfBound()
```

<a id="sym-1466340"></a>

## IMessageRpcClient::TCall::TCall

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 113 · function

```
IMessageRpcClient::TCall::TCall(const FGuid & CallId,P...Params)
```

AST · строки 113–117

```
114 Инициализирует — : MessageTemplate(new typename RpcType::FRequest(Params...))
116 Записывает в MessageTemplate->CallId значение CallId
```

<a id="sym-1466341"></a>

## IMessageRpcClient::TCall::~TCall

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 119 · function

```
IMessageRpcClient::TCall::~TCall()
```

AST · строки 119–122

```
121 Операция — delete MessageTemplate
```

<a id="sym-1466342"></a>

## IMessageRpcClient::TCall::Complete

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 124 · function

```
void IMessageRpcClient::TCall::Complete(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & ResponseContext)
```

AST с фрагментами · строки 124–136

```
126 Если (ResponseContext->GetMessageTypeInfo() == RpcType::FResponse::StaticStruct())
128   Записывает в State значение EAsyncTaskState::Completed
129   Вызывает Promise.SetValue(static_cast<const typename RpcType::FResponse*>(ResponseContext->GetMessage())->Result)
131 Иначе
133   Записывает в State значение EAsyncTaskState::Failed
134   Вызывает Promise.SetValue(typename RpcType::FResult())
```

<a id="sym-1466343"></a>

## IMessageRpcClient::TCall::ConstructMessage

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 138 · function

```
void * IMessageRpcClient::TCall::ConstructMessage() const
```

AST · строки 138–141

```
140 Возвращает FMessageEndpoint::MakeMessage<typename RpcType::FRequest>(*MessageTemplate)
```

<a id="sym-1466344"></a>

## IMessageRpcClient::TCall::GetFuture

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 143 · function

```
TFuture<typename RpcType::FResult> IMessageRpcClient::TCall::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Promise.GetFuture()
```

<a id="sym-1466345"></a>

## IMessageRpcClient::TCall::GetId

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 148 · function

```
const FGuid & IMessageRpcClient::TCall::GetId() const
```

Границы Ctags · строки 148–151

```
150 Возвращает MessageTemplate->CallId
```

<a id="sym-1466346"></a>

## IMessageRpcClient::TCall::GetMessageTemplate

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 153 · function

```
void * IMessageRpcClient::TCall::GetMessageTemplate() const
```

AST · строки 153–156

```
155 Возвращает MessageTemplate
```

<a id="sym-1466347"></a>

## IMessageRpcClient::TCall::GetMessageType

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 158 · function

```
UScriptStruct * IMessageRpcClient::TCall::GetMessageType() const
```

Возвращает результат RpcType::FRequest::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает RpcType::FRequest::StaticStruct()
```

<a id="sym-1466348"></a>

## IMessageRpcClient::TCall::TimeOut

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 163 · function

```
void IMessageRpcClient::TCall::TimeOut()
```

AST с фрагментами · строки 163–167

```
165 Записывает в State значение EAsyncTaskState::Failed
166 Вызывает Promise.SetValue(typename RpcType::FResult())
```

<a id="sym-1466349"></a>

## IMessageRpcClient::Connect

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 183 · prototype

```
void IMessageRpcClient::Connect(const FMessageAddress & InServerAddress)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466350"></a>

## IMessageRpcClient::Disconnect

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 190 · prototype

```
void IMessageRpcClient::Disconnect()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466351"></a>

## IMessageRpcClient::IsConnected

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 197 · prototype

```
bool IMessageRpcClient::IsConnected() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466352"></a>

## IMessageRpcClient::Call

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 209 · function

```
TAsyncResult<typename RpcType::FResult> IMessageRpcClient::Call(P...Params)
```

AST · строки 209–224

```
211 Операция — typedef TCall<RpcType, P...> CallType;
213 Объявляет — FGuid CallId = FGuid::NewGuid();
214 Объявляет — TSharedRef<CallType> Call = MakeShareable(new CallType(CallId, Params...));
216 Вызывает AddCall(Call)
218 Вызывает Call->OnCancelled().BindLambda([this, CallId]() { CancelCall(CallId); })
223 Возвращает TAsyncResult<typename RpcType::FResult>(Call->GetFuture(), Call, Call)
```

<a id="sym-1466353"></a>

## IMessageRpcClient::Call::__anon99b02e400102

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 218 · function

```
IMessageRpcClient::Call::__anon99b02e400102()
```

Лямбда AST · строки 218–220

```
218 Захват лямбды — [this, CallId]
219 Вызывает CancelCall(CallId)
```

<a id="sym-1466354"></a>

## IMessageRpcClient::AddCall

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 233 · prototype

```
void IMessageRpcClient::AddCall(const TSharedRef<IMessageRpcCall> & Call)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466355"></a>

## IMessageRpcClient::CancelCall

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 240 · prototype

```
void IMessageRpcClient::CancelCall(const FGuid & CallId)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466356"></a>

## IMessageRpcClient::~IMessageRpcClient

Source/Runtime/MessagingRpc/Public/IMessageRpcClient.h, строка 245 · prototype

```
IMessageRpcClient::~IMessageRpcClient()
```

Явное объявление · строки 245–245

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466357"></a>

## IMessageRpcHandler::HandleRequest

Source/Runtime/MessagingRpc/Public/IMessageRpcHandler.h, строка 24 · prototype

```
TSharedRef<IMessageRpcReturn> IMessageRpcHandler::HandleRequest(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466358"></a>

## IMessageRpcHandler::~IMessageRpcHandler

Source/Runtime/MessagingRpc/Public/IMessageRpcHandler.h, строка 29 · prototype

```
IMessageRpcHandler::~IMessageRpcHandler()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466359"></a>

## IMessageRpcReturn::Cancel

Source/Runtime/MessagingRpc/Public/IMessageRpcReturn.h, строка 17 · prototype

```
void IMessageRpcReturn::Cancel()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466360"></a>

## IMessageRpcReturn::CreateResponseMessage

Source/Runtime/MessagingRpc/Public/IMessageRpcReturn.h, строка 21 · prototype

```
FRpcMessage * IMessageRpcReturn::CreateResponseMessage() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466361"></a>

## IMessageRpcReturn::GetResponseTypeInfo

Source/Runtime/MessagingRpc/Public/IMessageRpcReturn.h, строка 28 · prototype

```
UScriptStruct * IMessageRpcReturn::GetResponseTypeInfo() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466362"></a>

## IMessageRpcReturn::IsReady

Source/Runtime/MessagingRpc/Public/IMessageRpcReturn.h, строка 35 · prototype

```
bool IMessageRpcReturn::IsReady() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466363"></a>

## IMessageRpcReturn::~IMessageRpcReturn

Source/Runtime/MessagingRpc/Public/IMessageRpcReturn.h, строка 40 · prototype

```
IMessageRpcReturn::~IMessageRpcReturn()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466364"></a>

## IMessageRpcServer::TReturn::TReturn

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 34 · function

```
IMessageRpcServer::TReturn::TReturn(TAsyncResult<typename RpcType::FResult> && InResult)
```

AST · строки 34–36

```
35 Инициализирует — : Result(MoveTemp(InResult))
36 Пустое тело функции.
```

<a id="sym-1466365"></a>

## IMessageRpcServer::TReturn::Cancel

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 38 · function

```
void IMessageRpcServer::TReturn::Cancel()
```

AST · строки 38–46

```
40 Объявляет — auto Task = Result.GetTask();
42 Если (Task.IsValid())
44   Вызывает Task->Cancel()
```

<a id="sym-1466366"></a>

## IMessageRpcServer::TReturn::CreateResponseMessage

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 48 · function

```
FRpcMessage * IMessageRpcServer::TReturn::CreateResponseMessage() const
```

AST · строки 48–54

```
50 Объявляет — const TFuture<typename RpcType::FResult>& Future = Result.GetFuture();
51 Вызывает check(Future.IsReady())
53 Возвращает FMessageEndpoint::MakeMessage<typename RpcType::FResponse>(Future.Get())
```

<a id="sym-1466367"></a>

## IMessageRpcServer::TReturn::GetResponseTypeInfo

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 56 · function

```
UScriptStruct * IMessageRpcServer::TReturn::GetResponseTypeInfo() const
```

Возвращает результат RpcType::FResponse::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает RpcType::FResponse::StaticStruct()
```

<a id="sym-1466368"></a>

## IMessageRpcServer::TReturn::IsReady

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 61 · function

```
bool IMessageRpcServer::TReturn::IsReady() const
```

AST · строки 61–64

```
63 Возвращает Result.GetFuture().IsReady()
```

<a id="sym-1466369"></a>

## IMessageRpcServer::THandler::THandler

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 79 · function

```
IMessageRpcServer::THandler::THandler(HandlerType * InHandler,FuncType InFunc)
```

AST · строки 79–84

```
80 Инициализирует — : Handler(InHandler) , Func(InFunc)
83 Вызывает check(InHandler != nullptr)
```

<a id="sym-1466370"></a>

## IMessageRpcServer::THandler::HandleRequest

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 86 · function

```
TSharedRef<IMessageRpcReturn> IMessageRpcServer::THandler::HandleRequest(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST с фрагментами · строки 86–89

```
88 Возвращает MakeShareable(new TReturn<RpcType>((Handler->*Func)(*static_cast<const typename RpcType::FRequest*>(Context->GetMessage()))))
```

<a id="sym-1466371"></a>

## IMessageRpcServer::AddHandler

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 105 · function

```
void IMessageRpcServer::AddHandler(const FName & RequestMessageType,const TSharedRef<IMessageRpcHandler> & Handler)
```

AST · строки 105–108

```
107 Вызывает AddHandler(UClass::TryConvertShortTypeNameToPathName<UStruct>(RequestMessageType.ToString()), Handler)
```

<a id="sym-1466372"></a>

## IMessageRpcServer::AddHandler

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 115 · prototype

```
void IMessageRpcServer::AddHandler(const FTopLevelAssetPath & RequestMessageType,const TSharedRef<IMessageRpcHandler> & Handler)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466373"></a>

## IMessageRpcServer::GetAddress

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 122 · prototype

```
const FMessageAddress & IMessageRpcServer::GetAddress() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466374"></a>

## IMessageRpcServer::OnNoHandler

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 131 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnMessageRpcNoHandler & IMessageRpcServer::OnNoHandler()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466375"></a>

## IMessageRpcServer::OnNoHandlerWithPathName

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 139 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnMessagePathNameRpcNoHandler & IMessageRpcServer::OnNoHandlerWithPathName()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466376"></a>

## IMessageRpcServer::SetSendProgressUpdate

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 145 · prototype

```
void IMessageRpcServer::SetSendProgressUpdate(bool InSendProgress)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466377"></a>

## IMessageRpcServer::RegisterHandler

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 156 · function

```
void IMessageRpcServer::RegisterHandler(HandlerType * Handler,typename THandler<RpcType,HandlerType>::FuncType Func)
```

AST · строки 156–159

```
158 Вызывает AddHandler(RpcType::FRequest::StaticStruct()->GetFName(), MakeShareable(new THandler<RpcType, HandlerType>(Handler, Func)))
```

<a id="sym-1466378"></a>

## IMessageRpcServer::~IMessageRpcServer

Source/Runtime/MessagingRpc/Public/IMessageRpcServer.h, строка 164 · prototype

```
IMessageRpcServer::~IMessageRpcServer()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466379"></a>

## IMessagingRpcModule::CreateRpcClient

Source/Runtime/MessagingRpc/Public/IMessagingRpcModule.h, строка 28 · prototype

```
TSharedRef<IMessageRpcClient> IMessagingRpcModule::CreateRpcClient()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466380"></a>

## IMessagingRpcModule::CreateRpcClient

Source/Runtime/MessagingRpc/Public/IMessagingRpcModule.h, строка 37 · prototype

```
TSharedRef<IMessageRpcClient> IMessagingRpcModule::CreateRpcClient(const FString & DebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & MessageBus)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466381"></a>

## IMessagingRpcModule::CreateRpcServer

Source/Runtime/MessagingRpc/Public/IMessagingRpcModule.h, строка 44 · prototype

```
TSharedRef<IMessageRpcServer> IMessagingRpcModule::CreateRpcServer()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466382"></a>

## IMessagingRpcModule::CreateRpcServer

Source/Runtime/MessagingRpc/Public/IMessagingRpcModule.h, строка 53 · prototype

```
TSharedRef<IMessageRpcServer> IMessagingRpcModule::CreateRpcServer(const FString & DebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & MessageBus)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466383"></a>

## IMessagingRpcModule::~IMessagingRpcModule

Source/Runtime/MessagingRpc/Public/IMessagingRpcModule.h, строка 58 · prototype

```
IMessagingRpcModule::~IMessagingRpcModule()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1466384"></a>

## FMessageRpcCancel::GENERATED_USTRUCT_BODY

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 16 · prototype

```
FMessageRpcCancel::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1466385"></a>

## FMessageRpcCancel::FMessageRpcCancel

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 23 · function

```
FMessageRpcCancel::FMessageRpcCancel()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1466386"></a>

## FMessageRpcCancel::FMessageRpcCancel

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 26 · function

```
FMessageRpcCancel::FMessageRpcCancel(const FGuid & InCallId)
```

AST · строки 26–28

```
27 Инициализирует — : CallId(InCallId)
28 Пустое тело функции.
```

<a id="sym-1466387"></a>

## FMessageRpcProgress::GENERATED_USTRUCT_BODY

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 36 · prototype

```
FMessageRpcProgress::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1466388"></a>

## FMessageRpcProgress::FMessageRpcProgress

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 51 · function

```
FMessageRpcProgress::FMessageRpcProgress()
```

AST · строки 51–51

```
51 Инициализирует — : Completion(0.0f)
51 Пустое тело функции.
```

<a id="sym-1466389"></a>

## FMessageRpcProgress::FMessageRpcProgress

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 54 · function

```
FMessageRpcProgress::FMessageRpcProgress(const FGuid & InCallId,float InCompletion,const FText & InStatusText)
```

AST · строки 54–58

```
55 Инициализирует — : Completion(InCompletion) , CallId(InCallId) , StatusText(InStatusText.ToString())
58 Пустое тело функции.
```

<a id="sym-1466390"></a>

## FMessageRpcUnhandled::GENERATED_USTRUCT_BODY

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 66 · prototype

```
FMessageRpcUnhandled::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1466391"></a>

## FMessageRpcUnhandled::FMessageRpcUnhandled

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 73 · function

```
FMessageRpcUnhandled::FMessageRpcUnhandled()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1466392"></a>

## FMessageRpcUnhandled::FMessageRpcUnhandled

Source/Runtime/MessagingRpc/Public/MessageRpcMessages.h, строка 76 · function

```
FMessageRpcUnhandled::FMessageRpcUnhandled(const FGuid & InCallId)
```

AST · строки 76–78

```
77 Инициализирует — : CallId(InCallId)
78 Пустое тело функции.
```

<a id="sym-1466393"></a>

## FMessageRpcServer::FMessageRpcServer

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 34 · prototype

```
FMessageRpcServer::FMessageRpcServer()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466296)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1466394"></a>

## FMessageRpcServer::FMessageRpcServer

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 35 · prototype

```
FMessageRpcServer::FMessageRpcServer(const FString & InDebugName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466297)

<a id="sym-1466395"></a>

## FMessageRpcServer::~FMessageRpcServer

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 38 · prototype

```
FMessageRpcServer::~FMessageRpcServer()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466299)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1466396"></a>

## FMessageRpcServer::AddHandler

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 44 · prototype

```
void FMessageRpcServer::AddHandler(const FTopLevelAssetPath & RequestMessageType,const TSharedRef<IMessageRpcHandler> & Handler)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466301)

<a id="sym-1466397"></a>

## FMessageRpcServer::GetAddress

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 45 · prototype

```
const FMessageAddress & FMessageRpcServer::GetAddress() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466302)

<a id="sym-1466398"></a>

## FMessageRpcServer::OnNoHandler

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 47 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnMessageRpcNoHandler & FMessageRpcServer::OnNoHandler()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466303)

<a id="sym-1466399"></a>

## FMessageRpcServer::OnNoHandlerWithPathName

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 49 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnMessagePathNameRpcNoHandler & FMessageRpcServer::OnNoHandlerWithPathName()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466304)

<a id="sym-1466400"></a>

## FMessageRpcServer::SetSendProgressUpdate

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 50 · prototype

```
void FMessageRpcServer::SetSendProgressUpdate(bool InSendProgress)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466305)

<a id="sym-1466401"></a>

## FMessageRpcServer::FMessageRpcServer

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 52 · prototype

```
FMessageRpcServer::FMessageRpcServer(FMessageEndpointBuilder && InEndpointBuilder)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466298)

<a id="sym-1466402"></a>

## FMessageRpcServer::GetEndpoint

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 63 · prototype

```
TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> FMessageRpcServer::GetEndpoint() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466300)

<a id="sym-1466403"></a>

## FMessageRpcServer::ProcessCancelation

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 66 · prototype

```
void FMessageRpcServer::ProcessCancelation(const FMessageRpcCancel & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466306)

Комментарий исходника

```
Processes an FMessageRpcCancel message.
```

<a id="sym-1466404"></a>

## FMessageRpcServer::ProcessRequest

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 69 · prototype

```
void FMessageRpcServer::ProcessRequest(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466307)

Комментарий исходника

```
Processes an RPC request message.
```

<a id="sym-1466405"></a>

## FMessageRpcServer::SendProgress

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 72 · prototype

```
void FMessageRpcServer::SendProgress(const FGuid & CallId,const FReturnInfo & ReturnInfo)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466308)

Комментарий исходника

```
Send a progress message to the RPC client that made the RPC call.
```

<a id="sym-1466406"></a>

## FMessageRpcServer::SendResult

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 75 · prototype

```
void FMessageRpcServer::SendResult(const FGuid & CallId,const FReturnInfo & ReturnInfo)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466309)

Комментарий исходника

```
Send a result message to the RPC client that made the RPC call.
```

<a id="sym-1466407"></a>

## FMessageRpcServer::HandleMessage

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 85 · prototype

```
void FMessageRpcServer::HandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466310)

Комментарий исходника

```
Handles all incoming messages.
```

<a id="sym-1466408"></a>

## FMessageRpcServer::HandleTicker

Source/Runtime/MessagingRpc/Public/MessageRpcServer.h, строка 88 · prototype

```
bool FMessageRpcServer::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466311)

Комментарий исходника

```
Handles the ticker.
```

<a id="sym-1466409"></a>

## FRpcMessage::GENERATED_USTRUCT_BODY

Source/Runtime/MessagingRpc/Public/RpcMessage.h, строка 17 · prototype

```
FRpcMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1466410"></a>

## FRpcMessage::FRpcMessage

Source/Runtime/MessagingRpc/Public/RpcMessage.h, строка 24 · function

```
FRpcMessage::FRpcMessage()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1466411"></a>

## FGDKPackageManifestModule::StartupModule

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 63 · function

```
void FGDKPackageManifestModule::StartupModule()
```

AST · строки 63–78

```
65 Ветка препроцессора — #if WITH_GRDK
66   Записывает в bIsPackagedProcess значение XPackageIsPackagedProcess()
69   Вызывает FMemory::Memzero(GamePackageInfo.PackageIdentifier)
70   Вызывает XPackageGetCurrentProcessPackageIdentifier(XPACKAGE_IDENTIFIER_MAX_LENGTH, GamePackageInfo.PackageIdentifier)
73   Объявляет — FString PackageManifestText = FPlatformMisc::LoadTextFileFromPlatformPackage(TEXT("package.manifest"));
74   Вызывает ParseManifest(PackageManifestText, GamePackageInfo )
75   Ветка препроцессора — #else
76     Записывает в bIsPackagedProcess значение false
```

<a id="sym-1466412"></a>

## FGDKPackageManifestModule::ShutdownModule

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 81 · function

```
void FGDKPackageManifestModule::ShutdownModule()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1466413"></a>

## FGDKPackageManifestModule::HasManifest

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 85 · function

```
bool FGDKPackageManifestModule::HasManifest() const
```

AST · строки 85–92

```
87 Ветка препроцессора — #if WITH_GRDK
88   Возвращает GamePackageInfo.bManifestLoaded
89   Ветка препроцессора — #else
90     Возвращает false
```

<a id="sym-1466414"></a>

## FGDKPackageManifestModule::IsPakFileInstalled

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 95 · function

```
bool FGDKPackageManifestModule::IsPakFileInstalled(const FString & InFilename) const
```

Возвращает результат IsPakFileInstalled с аргументами nullptr, InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает IsPakFileInstalled(nullptr, InFilename)
```

<a id="sym-1466415"></a>

## FGDKPackageManifestModule::IsPakFileInstalled

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 100 · function

```
bool FGDKPackageManifestModule::IsPakFileInstalled(XPackageMountHandle MountHandle,const FString & InFilename) const
```

AST · строки 100–133

```
102 Ветка препроцессора — #if WITH_GRDK
104   Если (!bIsPackagedProcess)
106     Возвращает true
109   Объявляет — const FPackageManifestInfo& ManifestInfo = GetManifestInfo(MountHandle);
112   Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(InFilename).ToLower();
113   Объявляет — const int32* UnrealChunkIDPtr = ManifestInfo.PakToChunkMap.Find(CleanFilename);
114   Если (UnrealChunkIDPtr == nullptr || (*UnrealChunkIDPtr) < 0)
116     Возвращает true
120   Объявляет — XPackageChunkSelector ChunkSelector;
121   Записывает в ChunkSelector.type значение XPackageChunkSelectorType::Chunk
122   Записывает в ChunkSelector.chunkId значение (*UnrealChunkIDPtr) + ChunkIDOffset
125   Объявляет — XPackageChunkAvailability ChunkAvailability = XPackageChunkAvailability::Unavailable;
126   Объявляет — HRESULT hResult = XPackageFindChunkAvailability(ManifestInfo.PackageIdentifier, 1, &ChunkSelector, &ChunkAvailability);
127   Вызывает UE_CLOGF(FAILED(hResult), LogInit, Error, "Failed to query pak chunk %d availability for %ls. 0x%X", *UnrealChunkIDPtr, *CleanFilename, hResult)
129   Возвращает SUCCEEDED(hResult) && (ChunkAvailability == XPackageChunkAvailability::Ready)
130   Ветка препроцессора — #else
131     Возвращает true
```

<a id="sym-1466416"></a>

## FGDKPackageManifestModule::GetChunkIDFromPakchunkIndex

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 135 · function

```
int32 FGDKPackageManifestModule::GetChunkIDFromPakchunkIndex(int32 PakchunkIndex) const
```

AST · строки 135–150

```
137 Ветка препроцессора — #if WITH_GRDK
138   Перебор — for (const TPair<FString, int32>& PakToChunkPair : GamePackageInfo.PakToChunkMap)
140     Объявляет — int32 FilePakchunkIndex = FPlatformMisc::GetPakchunkIndexFromPakFile(PakToChunkPair.Key);
141     Если (FilePakchunkIndex == PakchunkIndex)
143       Возвращает PakToChunkPair.Value
149 Возвращает int32(PakchunkIndex)
```

<a id="sym-1466417"></a>

## FGDKPackageManifestModule::GetPakFilesInChunk

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 152 · function

```
TArray<FString> FGDKPackageManifestModule::GetPakFilesInChunk(int32 ChunkID) const
```

AST · строки 152–163

```
154 Объявляет — TArray<FString> Result;
155 Ветка препроцессора — #if WITH_GRDK
156   Объявляет — const TArray<FString>* PakFilesInChunkPtr = GamePackageInfo.ChunkToPakPaths.Find(ChunkID);
157   Если (PakFilesInChunkPtr)
159     Записывает в Result значение (*PakFilesInChunkPtr)
162 Возвращает MoveTemp(Result)
```

<a id="sym-1466418"></a>

## FGDKPackageManifestModule::GetChunks

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 166 · function

```
const TArray<FGDKPackageManifestChunk> & FGDKPackageManifestModule::GetChunks() const
```

Границы Ctags · строки 166–169

```
168 Возвращает GamePackageInfo.Chunks
```

<a id="sym-1466419"></a>

## FGDKPackageManifestModule::GetChunk

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 171 · function

```
const FGDKPackageManifestChunk * FGDKPackageManifestModule::GetChunk(int32 UnrealChunkID) const
```

AST · строки 171–177

```
173 Возвращает GamePackageInfo.Chunks.FindByPredicate([UnrealChunkID](const FGDKPackageManifestChunk& Chunk) { return UnrealChunkID == Chunk.UnrealChunkID; })
```

<a id="sym-1466420"></a>

## FGDKPackageManifestModule::GetChunk::__anon96e6187f0102

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 174 · function

```
FGDKPackageManifestModule::GetChunk::__anon96e6187f0102(const FGDKPackageManifestChunk& Chunk)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [UnrealChunkID]
175 Возвращает UnrealChunkID == Chunk.UnrealChunkID
```

<a id="sym-1466421"></a>

## FGDKPackageManifestModule::GetFeatures

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 179 · function

```
const TArray<FGDKPackageManifestFeature> & FGDKPackageManifestModule::GetFeatures() const
```

Границы Ctags · строки 179–182

```
181 Возвращает GamePackageInfo.Features
```

<a id="sym-1466422"></a>

## FGDKPackageManifestModule::GetLanguages

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 184 · function

```
const TArray<FName> & FGDKPackageManifestModule::GetLanguages() const
```

Границы Ctags · строки 184–187

```
186 Возвращает GamePackageInfo.Languages
```

<a id="sym-1466423"></a>

## FGDKPackageManifestModule::GetTags

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 189 · function

```
const TArray<FName> & FGDKPackageManifestModule::GetTags() const
```

Границы Ctags · строки 189–192

```
191 Возвращает GamePackageInfo.Tags
```

<a id="sym-1466424"></a>

## FGDKPackageManifestModule::GetUnrealChunkIDsByFeature

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 194 · function

```
bool FGDKPackageManifestModule::GetUnrealChunkIDsByFeature(const FString & Feature,TArray<int32> & OutUnrealChunkIDs) const
```

AST · строки 194–206

```
197 Ветка препроцессора — #if WITH_GRDK
198   Объявляет — const TArray<int32>* ResultPtr = GamePackageInfo.FeatureToUnrealChunkIDMap.Find(Feature);
199   Если (ResultPtr)
201     Записывает в OutUnrealChunkIDs значение *ResultPtr
202     Возвращает true
205 Возвращает false
```

<a id="sym-1466425"></a>

## FGDKPackageManifestModule::LoadManifestFromDLC

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 210 · function

```
bool FGDKPackageManifestModule::LoadManifestFromDLC(XPackageMountHandle MountHandle,const char * PackageIdentifier,const FString & MountPath)
```

AST · строки 210–226

```
212 Ветка препроцессора — #if WITH_GRDK
213   Объявляет — FPackageManifestInfo& ManifestInfo = DLCPackageInfo.Add(MountHandle);
214   Вызывает FCStringAnsi::Strncpy(ManifestInfo.PackageIdentifier, PackageIdentifier, XPACKAGE_IDENTIFIER_MAX_LENGTH)
216   Объявляет — FString PackageManifestText;
217   Если (FFileHelper::LoadFileToString(PackageManifestText, &IPlatformFile::GetPlatformPhysical(), *FPaths::Combine( MountPath, TEXT("package.manifest"))))
219     Вызывает ParseManifest(PackageManifestText, ManifestInfo )
222   Возвращает true
223   Ветка препроцессора — #else
224     Возвращает false
```

<a id="sym-1466426"></a>

## FGDKPackageManifestModule::UnloadDLC

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 228 · function

```
void FGDKPackageManifestModule::UnloadDLC(XPackageMountHandle MountHandle)
```

AST · строки 228–233

```
230 Ветка препроцессора — #if WITH_GRDK
231   Вызывает DLCPackageInfo.Remove(MountHandle)
```

<a id="sym-1466427"></a>

## FGDKPackageManifestModule::ParseManifest

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 271 · function

```
bool FGDKPackageManifestModule::ParseManifest(const FString & PackageManifestText,FPackageManifestInfo & ManifestInfo)
```

AST · строки 271–343

```
273 Объявляет — TUniquePtr<struct FJsonPackageManifestGDK> Manifest = MakeUnique<FJsonPackageManifestGDK>();
274 Записывает в ManifestInfo.bManifestLoaded значение Manifest->FromJson(PackageManifestText)
276 Если (ManifestInfo.bManifestLoaded)
278   Объявляет — TMap<FString,TArray<int32>> ChunkTagToUnrealChunkIDMap;
280   Перебор — for (const FJsonPackageManifestChunkGDK& Chunk : Manifest->Chunks)
283     Перебор — for (const FString& Filename : Chunk.Files)
285       Если (Filename.EndsWith(TEXT(".pak")) || Filename.EndsWith(TEXT(".uondemandtoc")))
287         Объявляет — FString CleanFilename = FPaths::GetCleanFilename(Filename).ToLower();
288         Вызывает ManifestInfo.PakToChunkMap.Add(MoveTemp(CleanFilename), Chunk.Data.UnrealChunkID)
289         Вызывает ManifestInfo.ChunkToPakPaths.FindOrAdd(Chunk.Data.UnrealChunkID).Add(Filename)
294     Вызывает ManifestInfo.Chunks.Add(Chunk.Data)
297     Объявляет — TArray<FString> TagArray;
298     Вызывает Chunk.Data.Tag.ParseIntoArray(TagArray, TEXT(";") )
299     Перебор — for (FString Tag : TagArray)
301       Объявляет — FString Tag2;
302       Если (Tag.Split(FString(TEXT("#")), &Tag, &Tag2 ))
304         Вызывает ChunkTagToUnrealChunkIDMap.FindOrAdd(Tag2).AddUnique(Chunk.Data.UnrealChunkID)
305         Вызывает ManifestInfo.Tags.AddUnique(FName(Tag2))
307       Вызывает ChunkTagToUnrealChunkIDMap.FindOrAdd(Tag).AddUnique(Chunk.Data.UnrealChunkID)
308       Вызывает ManifestInfo.Tags.AddUnique(FName(Tag))
312     Объявляет — TArray<FString> LanguageArray;
313     Вызывает Chunk.Data.Languages.ParseIntoArray(LanguageArray, TEXT(";") )
314     Перебор — for (const FString& Language : LanguageArray)
316       Вызывает ManifestInfo.Languages.AddUnique(FName(Language))
320   Перебор — for (const FJsonPackageManifestFeatureGDK& Feature : Manifest->Features)
323     Вызывает ManifestInfo.Features.Add(Feature.Data)
326     Объявляет — TArray<FString> TagArray;
327     Вызывает Feature.Data.Tags.ParseIntoArray(TagArray, TEXT(";") )
328     Перебор — for (const FString& Tag : TagArray)
330       Если (const TArray<int32>* UnrealChunkIDsPtr = ChunkTagToUnrealChunkIDMap.Find(Tag))
332         Объявляет — TArray<int32>& FeatureChunkIDs = ManifestInfo.FeatureToUnrealChunkIDMap.FindOrAdd(Feature.Data.Id);
333         Перебор — for (int32 UnrealChunkID : *UnrealChunkIDsPtr)
335           Вызывает FeatureChunkIDs.AddUnique(UnrealChunkID)
342 Возвращает ManifestInfo.bManifestLoaded
```

<a id="sym-1466428"></a>

## FGDKPackageManifestModule::GetManifestInfo

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 346 · function

```
const FPackageManifestInfo & FGDKPackageManifestModule::GetManifestInfo(XPackageMountHandle MountHandle) const
```

Границы Ctags · строки 346–359

```
348 Если (MountHandle == nullptr)
350   Возвращает GamePackageInfo
352 Иначе
354   Объявляет — const FPackageManifestInfo* ManifestInfo = DLCPackageInfo.Find(MountHandle);
355   Вызывает checkf(ManifestInfo, TEXT("invalid package mount handle"))
357   Возвращает *ManifestInfo
```

<a id="sym-1466429"></a>

## IMPLEMENT_MODULE

Source/Runtime/Microsoft/GDKPackageManifest/Private/GDKPackageManifestModule.cpp, строка 367 · prototype

```
IMPLEMENT_MODULE(FGDKPackageManifestModule,GDKPackageManifest)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1466430"></a>

## IGDKPackageManifestModule::Get

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 34 · function

```
IGDKPackageManifestModule & IGDKPackageManifestModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked<IGDKPackageManifestModule>("GDKPackageManifest")
```

<a id="sym-1466431"></a>

## IGDKPackageManifestModule::IsPakFileInstalled

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 40 · prototype

```
bool IGDKPackageManifestModule::IsPakFileInstalled(const FString & InFilename) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466432"></a>

## IGDKPackageManifestModule::HasManifest

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 43 · prototype

```
bool IGDKPackageManifestModule::HasManifest() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466433"></a>

## IGDKPackageManifestModule::GetChunkIDFromPakchunkIndex

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 46 · prototype

```
int32 IGDKPackageManifestModule::GetChunkIDFromPakchunkIndex(int32 PakchunkIndex) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466434"></a>

## IGDKPackageManifestModule::GetPakFilesInChunk

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 49 · prototype

```
TArray<FString> IGDKPackageManifestModule::GetPakFilesInChunk(int32 ChunkID) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466435"></a>

## IGDKPackageManifestModule::GetChunks

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 53 · prototype

```
const TArray<FGDKPackageManifestChunk> & IGDKPackageManifestModule::GetChunks() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466436"></a>

## IGDKPackageManifestModule::GetChunk

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 56 · prototype

```
const FGDKPackageManifestChunk * IGDKPackageManifestModule::GetChunk(int32 UnrealChunkID) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466437"></a>

## IGDKPackageManifestModule::GetFeatures

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 59 · prototype

```
const TArray<FGDKPackageManifestFeature> & IGDKPackageManifestModule::GetFeatures() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466438"></a>

## IGDKPackageManifestModule::GetLanguages

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 62 · prototype

```
const TArray<FName> & IGDKPackageManifestModule::GetLanguages() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466439"></a>

## IGDKPackageManifestModule::GetTags

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 65 · prototype

```
const TArray<FName> & IGDKPackageManifestModule::GetTags() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466440"></a>

## IGDKPackageManifestModule::GetUnrealChunkIDsByFeature

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 69 · prototype

```
bool IGDKPackageManifestModule::GetUnrealChunkIDsByFeature(const FString & Feature,TArray<int32> & OutUnrealChunkIDs) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466441"></a>

## IGDKPackageManifestModule::LoadManifestFromDLC

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 72 · prototype

```
bool IGDKPackageManifestModule::LoadManifestFromDLC(XPackageMountHandle MountHandle,const char * PackageIdentifier,const FString & MountPath)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466442"></a>

## IGDKPackageManifestModule::UnloadDLC

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 73 · prototype

```
void IGDKPackageManifestModule::UnloadDLC(XPackageMountHandle MountHandle)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466443"></a>

## IGDKPackageManifestModule::IsPakFileInstalled

Source/Runtime/Microsoft/GDKPackageManifest/Public/IGDKPackageManifestModule.h, строка 74 · prototype

```
bool IGDKPackageManifestModule::IsPakFileInstalled(XPackageMountHandle MountHandle,const FString & InFilename) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466444"></a>

## GDKHandleTrackerInternal::GetHandleTypeName

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 63 · function

```
const TCHAR * GDKHandleTrackerInternal::GetHandleTypeName(XSystemHandleType HandleType)
```

AST · строки 63–84

```
65 Выбор ветви — switch(HandleType)
67   Ветка XSystemHandleType::AppCaptureScreenshotStream
67     Возвращает TEXT("AppCaptureScreenshotStream")
68   Ветка XSystemHandleType::DisplayTimeoutDeferral
68     Возвращает TEXT("DisplayTimeoutDeferral")
69   Ветка XSystemHandleType::GameSaveContainer
69     Возвращает TEXT("GameSaveContainer")
70   Ветка XSystemHandleType::GameSaveProvider
70     Возвращает TEXT("GameSaveProvider")
71   Ветка XSystemHandleType::GameSaveUpdate
71     Возвращает TEXT("GameSaveUpdate")
72   Ветка XSystemHandleType::PackageInstallationMonitor
72     Возвращает TEXT("PackageInstallationMonitor")
73   Ветка XSystemHandleType::PackageMount
73     Возвращает TEXT("PackageMount")
74   Ветка XSystemHandleType::SpeechSynthesizer
74     Возвращает TEXT("SpeechSynthesizer")
75   Ветка XSystemHandleType::SpeechSynthesizerStream
75     Возвращает TEXT("SpeechSynthesizerStream")
76   Ветка XSystemHandleType::StoreContext
76     Возвращает TEXT("StoreContext")
77   Ветка XSystemHandleType::StoreLicense
77     Возвращает TEXT("StoreLicense")
78   Ветка XSystemHandleType::StoreProductQuery
78     Возвращает TEXT("StoreProductQuery")
79   Ветка XSystemHandleType::TaskQueue
79     Возвращает TEXT("TaskQueue")
80   Ветка XSystemHandleType::User
80     Возвращает TEXT("User")
81   Ветка XSystemHandleType::UserSignOutDeferral
81     Возвращает TEXT("UserSignOutDeferral")
82   Ветка default
82     Возвращает TEXT("(unknown)")
```

<a id="sym-1466445"></a>

## GDKHandleTrackerInternal::TrackCallstack

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 86 · function

```
uint32 GDKHandleTrackerInternal::TrackCallstack(XSystemHandleType HandleType)
```

AST · строки 86–117

```
89 Объявляет — static const uint32 MaxBacktraceDepth = 32;
90 Объявляет — uint64 Backtrace[MaxBacktraceDepth];
91 Объявляет — uint32 BacktraceDepth = FPlatformStackWalk::CaptureStackBackTrace( Backtrace, MaxBacktraceDepth );
94 Объявляет — static const uint32 BacktraceEntriesToIgnore = 4;
95 Объявляет — uint64* BacktraceStart = Backtrace + BacktraceEntriesToIgnore;
96 Обновляет BacktraceDepth операцией -= с BacktraceEntriesToIgnore
99 Объявляет — uint32 CallstackHash = FCrc::MemCrc32(BacktraceStart, sizeof(uint64) * BacktraceDepth, 0);
100 Объявляет — FGDKTrackedCallstack* Existing = TrackedCallstacks.Find(CallstackHash);
101 Если (Existing == nullptr)
103   Записывает в Existing значение &TrackedCallstacks.Add( CallstackHash )
104   Вызывает Existing->Backtrace.Append(BacktraceStart, BacktraceDepth)
105   Записывает в Existing->RefCount значение 0
106   Записывает в Existing->HandleType значение HandleType
108 Иначе
111   Вызывает check(Existing->HandleType == HandleType)
115 Операция — Existing->RefCount++
116 Возвращает CallstackHash
```

<a id="sym-1466446"></a>

## GDKHandleTrackerInternal::FreeCallstack

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 120 · function

```
void GDKHandleTrackerInternal::FreeCallstack(uint32 CallstackHash)
```

AST · строки 120–132

```
123 Объявляет — FGDKTrackedCallstack* Existing = TrackedCallstacks.Find(CallstackHash);
124 Если (ensure(Existing != nullptr))
126   Операция — Existing->RefCount--
127   Если (Existing->RefCount <= 0)
129     Вызывает TrackedCallstacks.Remove(CallstackHash)
```

<a id="sym-1466447"></a>

## GDKHandleTrackerInternal::GDKSystemHandleCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 135 · function

```
void CALLBACK GDKHandleTrackerInternal::GDKSystemHandleCallback(XSystemHandle Handle,XSystemHandleType HandleType,XSystemHandleCallbackReason Reason,void * Context)
```

AST · строки 135–163

```
138 Если (bLimitType && LimitType != HandleType)
140   Завершает вызов без значения
143 Если (Reason == XSystemHandleCallbackReason::Created)
146   Объявляет — FScopeLock Lock(&TrackLock);
147   Вызывает TrackedHandles.Add(Handle, TrackCallstack(HandleType) )
149   Записывает в MaxTrackedCallstacks значение FMath::Max( MaxTrackedCallstacks, TrackedCallstacks.Num() )
150   Записывает в MaxTrackedHandles значение FMath::Max( MaxTrackedHandles, TrackedHandles.Num() )
152 Иначе
152   Если (Reason == XSystemHandleCallbackReason::Destroyed)
155     Объявляет — FScopeLock Lock(&TrackLock);
156     Объявляет — const uint32* CallstackPtr = TrackedHandles.Find(Handle);
157     Если (CallstackPtr != nullptr)
159       Вызывает FreeCallstack(*CallstackPtr)
160       Вызывает TrackedHandles.Remove(Handle)
```

<a id="sym-1466448"></a>

## GDKHandleTrackerInternal::DumpHandles

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 166 · function

```
void GDKHandleTrackerInternal::DumpHandles()
```

AST · строки 166–197

```
168 Объявляет — FScopeLock Lock(&TrackLock);
171 Если (TrackedHandles.Num() > 0 )
173   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT("\n\n"))
175   Перебор — for ( const TPair<uint32,FGDKTrackedCallstack>& TrackedCallstack : TrackedCallstacks )
177     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("%d active %s GDK handles detected from callstack:\n"), TrackedCallstack.Value.RefCount, GetHandleTypeName(TrackedCallstack.Value.HandleType) )
180     Цикл — for (int32 Depth = 0; Depth < TrackedCallstack.Value.Backtrace.Num(); Depth++)
182       Объявляет — ANSICHAR Buffer[1024];
183       Записывает в Buffer[0] значение '\0'
184       Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Depth, TrackedCallstack.Value.Backtrace[Depth], Buffer, sizeof(Buffer) )
185       Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("\t%s\n"), ANSI_TO_TCHAR(Buffer))
187     Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT("\n\n"))
192 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("Total %d handles, %d unique callstacks. (Maximum was %d handles, %d unique callstacks)\n"), TrackedHandles.Num(), TrackedCallstacks.Num(), MaxTrackedHandles, MaxTrackedCallstacks)
193 Записывает в MaxTrackedHandles значение 0
194 Записывает в MaxTrackedCallstacks значение 0
195 Вызывает TrackedCallstacks.Reset()
196 Вызывает TrackedHandles.Reset()
```

<a id="sym-1466449"></a>

## FGDKHandleTracker::Start

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 200 · function

```
void FGDKHandleTracker::Start()
```

AST · строки 200–210

```
202 Если ((++GDKHandleTrackerInternal::ActiveCounter) == 1)
204   Объявляет — HRESULT hResult = XSystemHandleTrack( GDKHandleTrackerInternal::GDKSystemHandleCallback, nullptr);
205   Если (FAILED(hResult))
207     Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("Failed to start GDK handle tracking : 0x%X\n"), hResult)
```

<a id="sym-1466450"></a>

## FGDKHandleTracker::Stop

Source/Runtime/Microsoft/GDKRuntime/Private/GDKHandleTracker.cpp, строка 212 · function

```
void FGDKHandleTracker::Stop()
```

AST с фрагментами · строки 212–224

```
214 Если ((--GDKHandleTrackerInternal::ActiveCounter) == 0)
216   Вызывает CA_SUPPRESS(6387)
217   Вызывает XSystemHandleTrack(nullptr, nullptr)
218   Вызывает GDKHandleTrackerInternal::DumpHandles()
220 Иначе
222   Вызывает FPlatformMisc::LowLevelOutputDebugString( TEXT("Other GDK trackers are still active - ignoring stop\n"))
```

<a id="sym-1466451"></a>

## InitXGameRuntimeForDevelopment

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 27 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END HRESULT InitXGameRuntimeForDevelopment(const TCHAR * ConfigIniSection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1466452"></a>

## SetupGDKEnvironment

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 37 · function

```
bool SetupGDKEnvironment(const TCHAR * ConfigIniSection)
```

AST · строки 37–104

```
40 Если ((++GDKEnvironmentInitRefCount) > 1)
42   Возвращает bGDKEnvironmentInitialized
46 Если (IsRunningCommandlet())
48   Возвращает false
52 Ветка препроцессора — #if WITH_GRDK_DEV_RUNTIME_INIT
53   Объявляет — HRESULT hResult = InitXGameRuntimeForDevelopment(ConfigIniSection);
54   Если (FAILED(hResult))
56     Записывает в hResult значение XGameRuntimeInitialize()
58   Ветка препроцессора — #else
59     Объявляет — HRESULT hResult = XGameRuntimeInitialize();
63 Ветка препроцессора — #if defined(__clang__) && !PLATFORM_WINDOWS
64   Объявляет — int32 RetryCount = 0;
65   Цикл с условием — while (hResult == E_GAMERUNTIME_DLL_NOT_FOUND && RetryCount < 100)
68     Вызывает FPlatformProcess::Sleep(0.200f)
69     Вызывает UE_LOGF(LogGDK, Warning, "Error: Game Runtime dll wasn't found! Retrying")
70     Записывает в hResult значение XGameRuntimeInitialize()
71     Операция — RetryCount++
76 Ветка препроцессора — #if PLATFORM_WINDOWS
77   Вызывает UE_CLOGF(hResult == E_GAMERUNTIME_DLL_NOT_FOUND, LogGDK, Error, "Error: Game Runtime is not installed")
78   Вызывает UE_CLOGF(hResult == E_GAMERUNTIME_VERSION_MISMATCH, LogGDK, Error, "Game Runtime version mismatch")
79   Вызывает UE_CLOGF(hResult==0x80073CFC, LogGDK, Error, "GamingServicesRuntime may need reinstalling" )
80   Вызывает UE_CLOGF(hResult==0x87e5001f/*E_GAME_MISSING_GAME_CONFIG*/, LogGDK, Error, "Missing MicrosoftGame.config")
81   Ветка препроцессора — #else
82     Вызывает UE_CLOGF(hResult == E_GAMERUNTIME_DLL_NOT_FOUND, LogGDK, Fatal, "Error: Game Runtime is not installed")
83     Вызывает UE_CLOGF(hResult == E_GAMERUNTIME_VERSION_MISMATCH, LogGDK, Fatal, "Game Runtime version mismatch")
85 Вызывает UE_CLOGF(FAILED(hResult), LogGDK, Error, "XGameRuntimeInitialize failed: 0x%X", hResult)
88 Записывает в bGDKEnvironmentInitialized значение SUCCEEDED(hResult)
89 Если (!bGDKEnvironmentInitialized)
91   Возвращает false
95 Ветка препроцессора — #if WITH_GDK_HANDLE_TRACKER
96   Если (FParse::Param(FCommandLine::Get(),TEXT("gdkhandletrack") ) )
98     Записывает в bGDKIsTrackingHandles значение true
99     Вызывает FGDKHandleTracker::Start()
103 Возвращает true
```

<a id="sym-1466453"></a>

## TeardownGDKEnvironment

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 106 · function

```
void TeardownGDKEnvironment()
```

AST · строки 106–130

```
108 Если ((--GDKEnvironmentInitRefCount) != 0)
110   Завершает вызов без значения
113 Если (!bGDKEnvironmentInitialized)
115   Завершает вызов без значения
118 Ветка препроцессора — #if WITH_GDK_HANDLE_TRACKER
119   Если (bGDKIsTrackingHandles)
121     Вызывает FGDKHandleTracker::Stop()
122     Записывает в bGDKIsTrackingHandles значение false
126 Вызывает XErrorSetOptions(XErrorOptions::OutputDebugStringOnError, XErrorOptions::OutputDebugStringOnError)
127 Вызывает XGameRuntimeUninitialize()
129 Записывает в bGDKEnvironmentInitialized значение false
```

<a id="sym-1466454"></a>

## FindMSGameConfigFile

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 134 · function

```
FAnsiString FindMSGameConfigFile()
```

AST · строки 134–166

```
136 Объявляет — static const TCHAR* MSGameConfig = TEXT("MicrosoftGame.config");
139 Объявляет — FString MSGameConfigFile = FPaths::Combine( FPlatformProcess::BaseDir(), TEXT("../../.."), MSGameConfig);
140 Если (FPaths::FileExists(MSGameConfigFile))
142   Возвращает *MSGameConfigFile
146 Записывает в MSGameConfigFile значение FPaths::Combine( FPlatformProcess::BaseDir(), MSGameConfig)
147 Если (FPaths::FileExists(MSGameConfigFile))
149   Возвращает *MSGameConfigFile
153 Ветка препроцессора — #if !WITH_EDITOR
155   Если (FPaths::IsProjectFilePathSet())
157     Записывает в MSGameConfigFile значение FPaths::Combine( FPaths::ProjectSavedDir(), TEXT("Win64"), TEXT("Manifest"), TEXT("MicrosoftGame.config") )
158     Если (FPaths::FileExists(MSGameConfigFile))
160       Возвращает *MSGameConfigFile
165 Возвращает FAnsiString()
```

<a id="sym-1466455"></a>

## MakeInlineMSGameConfig

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 175 · function

```
FAnsiString MakeInlineMSGameConfig(const TCHAR * ConfigSectionName)
```

AST · строки 175–212

```
178 Если (ConfigSectionName == nullptr)
180   Вызывает UE_LOGF(LogGDK, Warning, "Config section name has not been specified.")
181   Возвращает FAnsiString()
186 Объявляет — FString TitleId, MSAAppId;
187 Если (!GConfig->GetString(ConfigSectionName, TEXT("TitleId"), TitleId, GEngineIni) || TitleId.IsEmpty() || !GConfig->GetString(ConfigSectionName, TEXT("MSAAppId"), MSAAppId, GEngineIni) || MSAAppId.IsEmpty())
190   Вызывает UE_LOGF(LogGDK, Warning, "TitleId and MSAppId must be specified in MSGamingRuntime plugin settings before GDK runtime can be used.")
191   Возвращает FAnsiString()
195 Объявляет — FString PackageName = FApp::GetProjectName();
196 Вызывает GConfig->GetString(ConfigSectionName, TEXT("PackageName"), PackageName, GEngineIni)
197 Если (PackageName.IsEmpty())
199   Записывает в PackageName значение TEXT("DefaultUEProject")
202 Объявляет — FString PublisherName;
203 Вызывает GConfig->GetString(ConfigSectionName, TEXT("PublisherName"), PublisherName, GEngineIni)
204 Если (PublisherName.IsEmpty())
206   Записывает в PublisherName значение TEXT("CN=NoPublisher")
211 Возвращает FAnsiString::Printf("<?xml version=\"1.0\" encoding=\"utf-8\"?><Game configVersion=\"1\"><Identity Name=\"%S\" Publisher=\"%S\"/><TitleId>%S</TitleId><MSAAppId>%S</MSAAppId></Game>", *PackageName, *PublisherName, *TitleId, *MSAAppId )
```

<a id="sym-1466456"></a>

## IsPackagedProcess

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 218 · function

```
bool IsPackagedProcess()
```

AST с фрагментами · строки 218–246

```
221 Ветка препроцессора — #if WITH_EDITOR
222   Возвращает false
223   Ветка препроцессора — #else
226     Объявляет — HMODULE hModule = ::GetModuleHandleW(TEXT("kernel32.dll"));
227     Если (hModule == nullptr)
229       Возвращает false
233     Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // unsafe conversion from 'type of expression' to 'type required' typedef LONG(WINAPI *GetCurrentPackageIdProc)(UINT32*, BYTE*);
235     Объявляет — GetCurrentPackageIdProc fnGetCurrentPackageId = (GetCurrentPackageIdProc)::GetProcAddress(hModule, "GetCurrentPackageId");
236     Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if (fnGetCurrentPackageId == nullptr)
240     Возвращает false
243     Объявляет — UINT32 BufferLength = 0;
244     Возвращает fnGetCurrentPackageId(&BufferLength, nullptr) != APPMODEL_ERROR_NO_PACKAGE
```

<a id="sym-1466457"></a>

## InitXGameRuntimeForDevelopment

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeInitialize.cpp, строка 252 · function

```
HRESULT InitXGameRuntimeForDevelopment(const TCHAR * ConfigIniSection)
```

AST · строки 252–329

```
254 Объявляет — HRESULT hResult = E_FAIL;
257 Если (IsPackagedProcess())
259   Вызывает UE_LOGF(LogGDK, Display, "Debugging packaged build")
260   Возвращает E_FAIL
264 Объявляет — FAnsiString MSGameConfigFile = FindMSGameConfigFile();
265 Если (!MSGameConfigFile.IsEmpty())
267   Объявляет — XGameRuntimeOptions Options;
268   Записывает в Options.gameConfigSource значение XGameRuntimeGameConfigSource::File
269   Записывает в Options.gameConfig значение *MSGameConfigFile
270   Записывает в hResult значение XGameRuntimeInitializeWithOptions(&Options)
274 Если (FAILED(hResult) && hResult != E_GAMERUNTIME_OPTIONS_NOT_SUPPORTED)
276   Объявляет — FAnsiString MSGameConfig = MakeInlineMSGameConfig(ConfigIniSection);
277   Если (!MSGameConfig.IsEmpty())
279     Объявляет — XGameRuntimeOptions Options;
280     Записывает в Options.gameConfigSource значение XGameRuntimeGameConfigSource::Inline
281     Записывает в Options.gameConfig значение *MSGameConfig
282     Записывает в hResult значение XGameRuntimeInitializeWithOptions(&Options)
283     Ветка препроцессора — #if WITH_EDITOR
284       Вызывает UE_CLOGF(SUCCEEDED(hResult), LogGDK, Display, "Using minimal XGameRuntime config for PIE - most settings ignored" )
285       Ветка препроцессора — #else
286         Вызывает UE_CLOGF(SUCCEEDED(hResult), LogGDK, Warning, "Using temporary XGameRuntime config - most settings ignored" )
288     Вызывает checkf(hResult != E_GAMERUNTIME_GAMECONFIG_BAD_FORMAT, TEXT("autogenerated MSGameConfig is malformed - check the code/GDK release notes"))
296 Если (hResult == E_GAMERUNTIME_OPTIONS_NOT_SUPPORTED)
299   Вызывает UE_LOGF(LogGDK, Display, "NOTE: There is a packaged version of this game installed as well but it is not the one being debugged.")
300   Вызывает UE_LOGF(LogGDK, Display, "To debug that in visual studio, use Debug -> Other Debug Targets -> Debug Installed App Package.")
301   Вызывает UE_LOGF(LogGDK, Display, "To debug this executable against the installed package's content, add the path to the installed package's binary folder to the command line.  e.g. -basedir=C:\\XboxGames\\[YourApp]\\Content\\[YourGame]\\Binaries\\Win64\\  (use wdapp.exe list /d to discover the install path)")
304   Объявляет — FString TempMSGameConfigFile = FPaths::Combine(FPaths::GetPath(FPlatformProcess::ExecutablePath()), TEXT("MicrosoftGame.config"));
305   Если (IPlatformFile::GetPlatformPhysical().FileExists(*TempMSGameConfigFile))
307     Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*TempMSGameConfigFile)
311   Объявляет — FAnsiString MSGameConfig = MakeInlineMSGameConfig(ConfigIniSection);
312   Если (FFileHelper::SaveStringToFile(ANSI_TO_TCHAR(*MSGameConfig), *TempMSGameConfigFile, FFileHelper::EEncodingOptions::ForceAnsi))
314     Записывает в hResult значение XGameRuntimeInitialize()
315     Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*TempMSGameConfigFile)
322 Если (FAILED(hResult))
324   Записывает в hResult значение XGameRuntimeInitialize()
325   Вызывает UE_CLOGF(SUCCEEDED(hResult), LogGDK, Warning, "Likely using XGameRuntime without a MicrosoftGame.config" )
328 Возвращает hResult
```

<a id="sym-1466458"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 85 · prototype

```
DEFINE_LOG_CATEGORY(LogGDK)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1466459"></a>

## FGDKRuntimeModule::StartupModule

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 91 · function

```
void FGDKRuntimeModule::StartupModule()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Init()
```

<a id="sym-1466460"></a>

## FGDKRuntimeModule::ShutdownModule

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 95 · function

```
void FGDKRuntimeModule::ShutdownModule()
```

Передаёт управление Teardown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Teardown()
```

<a id="sym-1466461"></a>

## FGDKRuntimeModule::IsAvailable

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 100 · prototype

```
bool FGDKRuntimeModule::IsAvailable() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466520)

<a id="sym-1466462"></a>

## FGDKRuntimeModule::MessageBoxExt

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 102 · prototype

```
EAppReturnType::Type FGDKRuntimeModule::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466547)

<a id="sym-1466463"></a>

## FGDKRuntimeModule::GetNetworkConnectionType

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 104 · prototype

```
ENetworkConnectionType FGDKRuntimeModule::GetNetworkConnectionType() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466521)

<a id="sym-1466464"></a>

## FGDKRuntimeModule::HasActiveWiFiConnection

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 105 · prototype

```
bool FGDKRuntimeModule::HasActiveWiFiConnection() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466522)

<a id="sym-1466465"></a>

## FGDKRuntimeModule::GetTitleId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 107 · prototype

```
uint32 FGDKRuntimeModule::GetTitleId() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466526)

<a id="sym-1466466"></a>

## FGDKRuntimeModule::GetXboxSandboxId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 108 · prototype

```
FString FGDKRuntimeModule::GetXboxSandboxId() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466527)

<a id="sym-1466467"></a>

## FGDKRuntimeModule::GetPrimaryServiceConfigId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 109 · prototype

```
FString FGDKRuntimeModule::GetPrimaryServiceConfigId(bool bAllowPlaceholder) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466528)

<a id="sym-1466468"></a>

## FGDKRuntimeModule::GetGamertag

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 110 · prototype

```
FString FGDKRuntimeModule::GetGamertag(const FGDKUserHandle & UserHandle) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466532)

<a id="sym-1466469"></a>

## FGDKRuntimeModule::GetGamertag

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 111 · prototype

```
FString FGDKRuntimeModule::GetGamertag(const FGDKUserHandle & UserHandle,XUserGamertagComponent GamertagComponent) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466533)

<a id="sym-1466470"></a>

## FGDKRuntimeModule::GetDefaultGamertagComponent

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 112 · prototype

```
XUserGamertagComponent FGDKRuntimeModule::GetDefaultGamertagComponent() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466534)

<a id="sym-1466471"></a>

## FGDKRuntimeModule::GetConfigSectionName

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 114 · prototype

```
const TCHAR * FGDKRuntimeModule::GetConfigSectionName() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466535)

<a id="sym-1466472"></a>

## FGDKRuntimeModule::IsUsingSimplifiedUserModel

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 115 · prototype

```
bool FGDKRuntimeModule::IsUsingSimplifiedUserModel() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466537)

<a id="sym-1466473"></a>

## FGDKRuntimeModule::IsNetworkInitialized

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 116 · prototype

```
bool FGDKRuntimeModule::IsNetworkInitialized() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466539)

<a id="sym-1466474"></a>

## FGDKRuntimeModule::DisableScreenTimeout

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 118 · prototype

```
void FGDKRuntimeModule::DisableScreenTimeout()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466540)

<a id="sym-1466475"></a>

## FGDKRuntimeModule::EnableScreenTimeout

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 119 · prototype

```
void FGDKRuntimeModule::EnableScreenTimeout()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466541)

<a id="sym-1466476"></a>

## FGDKRuntimeModule::Internal_HandlePlatformTextFieldVisible

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 121 · prototype

```
void FGDKRuntimeModule::Internal_HandlePlatformTextFieldVisible(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466542)

<a id="sym-1466477"></a>

## FGDKRuntimeModule::Internal_IsPlatformTextFieldVisible

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 122 · prototype

```
bool FGDKRuntimeModule::Internal_IsPlatformTextFieldVisible() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466543)

<a id="sym-1466478"></a>

## FGDKRuntimeModule::AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 124 · prototype

```
HRESULT FGDKRuntimeModule::AsyncGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction,XTaskQueueHandle TaskQueue) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466555)

<a id="sym-1466479"></a>

## FGDKRuntimeModule::AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 125 · prototype

```
HRESULT FGDKRuntimeModule::AsyncGDKTask(class FGDKAsyncTaskMonitor & OutMonitor,TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction,XTaskQueueHandle TaskQueue) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466556)

<a id="sym-1466480"></a>

## FGDKRuntimeModule::GetGenericTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 126 · prototype

```
XTaskQueueHandle FGDKRuntimeModule::GetGenericTaskQueue() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466557)

<a id="sym-1466481"></a>

## FGDKRuntimeModule::GetBackgroundTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 127 · prototype

```
XTaskQueueHandle FGDKRuntimeModule::GetBackgroundTaskQueue() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466558)

<a id="sym-1466482"></a>

## FGDKRuntimeModule::GetUserHandleByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 130 · prototype

```
FGDKUserHandle FGDKRuntimeModule::GetUserHandleByPlatformId(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466559)

<a id="sym-1466483"></a>

## FGDKRuntimeModule::GetUserHandleByXUserId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 131 · prototype

```
FGDKUserHandle FGDKRuntimeModule::GetUserHandleByXUserId(uint64 XUserId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466560)

<a id="sym-1466484"></a>

## FGDKRuntimeModule::GetPlatformIdByUserHandle

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 132 · prototype

```
FPlatformUserId FGDKRuntimeModule::GetPlatformIdByUserHandle(const FGDKUserHandle & UserHandle)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466561)

<a id="sym-1466485"></a>

## FGDKRuntimeModule::GetXUserIdByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 133 · prototype

```
TOptional<uint64> FGDKRuntimeModule::GetXUserIdByPlatformId(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466562)

<a id="sym-1466486"></a>

## FGDKRuntimeModule::GetAllUserHandles

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 134 · prototype

```
TArray<FGDKUserHandle> FGDKRuntimeModule::GetAllUserHandles() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466563)

<a id="sym-1466487"></a>

## FGDKRuntimeModule::WasUserRecentlySignedOut

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 135 · prototype

```
bool FGDKRuntimeModule::WasUserRecentlySignedOut(XUserLocalId UserLocalId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466564)

<a id="sym-1466488"></a>

## FGDKRuntimeModule::PickUserAsync

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 136 · prototype

```
void FGDKRuntimeModule::PickUserAsync(XUserAddOptions Options,FGDKPickUserCompleteDelegate Delegate) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466565)

<a id="sym-1466489"></a>

## FGDKRuntimeModule::GetUnpairedPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 137 · prototype

```
FPlatformUserId FGDKRuntimeModule::GetUnpairedPlatformId() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466566)

<a id="sym-1466490"></a>

## FGDKRuntimeModule::SetRuntimeErrorProcessDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 139 · prototype

```
void FGDKRuntimeModule::SetRuntimeErrorProcessDelegate(HRESULT hResult,FGDKRuntimeErrorProcessDelegate Delegate)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466567)

<a id="sym-1466491"></a>

## FGDKRuntimeModule::ClearRuntimeErrorProcessDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 140 · prototype

```
void FGDKRuntimeModule::ClearRuntimeErrorProcessDelegate(HRESULT hResult)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466568)

<a id="sym-1466492"></a>

## FGDKRuntimeModule::RegisterGameInviteReceivedDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 142 · prototype

```
FDelegateHandle FGDKRuntimeModule::RegisterGameInviteReceivedDelegate(FGDKOnGameInviteReceivedDelegate Delegate)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466569)

<a id="sym-1466493"></a>

## FGDKRuntimeModule::UnregisterGameInviteReceivedDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 143 · prototype

```
void FGDKRuntimeModule::UnregisterGameInviteReceivedDelegate(const FDelegateHandle & DelegateHandle)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466571)

<a id="sym-1466494"></a>

## FGDKRuntimeModule::GetUserManager

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 146 · function

```
FGDKUserManager & FGDKRuntimeModule::GetUserManager() const
```

Границы Ctags · строки 146–146

```
146 Возвращает *UserManagerInstance.Get()
```

<a id="sym-1466495"></a>

## FGDKRuntimeModule::OnNetworkConnectivityChangeCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 149 · prototype

```
void FGDKRuntimeModule::OnNetworkConnectivityChangeCallback(void *,const struct XNetworkingConnectivityHint * ConnectivityHint)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466523)

<a id="sym-1466496"></a>

## FGDKRuntimeModule::OnProtocolActivationCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 151 · prototype

```
void FGDKRuntimeModule::OnProtocolActivationCallback(void *,const char * ProtocolUri)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466552)

<a id="sym-1466497"></a>

## FGDKRuntimeModule::SetNetworkConnectionType

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 153 · prototype

```
void FGDKRuntimeModule::SetNetworkConnectionType(const struct XNetworkingConnectivityHint * ConnectivityHint)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466524)

<a id="sym-1466498"></a>

## FGDKRuntimeModule::SetDefaultGamertagComponent

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 154 · prototype

```
void FGDKRuntimeModule::SetDefaultGamertagComponent(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466531)

<a id="sym-1466499"></a>

## FGDKRuntimeModule::SetProtocolActivationUri

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 156 · prototype

```
void FGDKRuntimeModule::SetProtocolActivationUri(const FString & NewUriString)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466548)

<a id="sym-1466500"></a>

## FGDKRuntimeModule::TranslateUri

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 157 · prototype

```
bool FGDKRuntimeModule::TranslateUri(const FString & SourceUri,FString & OutDstUri) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466550)

<a id="sym-1466501"></a>

## FGDKRuntimeModule::ParseAndRemoveProtocolUri

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 159 · prototype

```
bool FGDKRuntimeModule::ParseAndRemoveProtocolUri(FString & InOutCommandLine)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466551)

<a id="sym-1466502"></a>

## FGDKRuntimeModule::OnGameInviteReceivedCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 161 · prototype

```
void FGDKRuntimeModule::OnGameInviteReceivedCallback(void *,const char * ProtocolUri)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466553)

<a id="sym-1466503"></a>

## FGDKRuntimeModule::Init

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 163 · prototype

```
void FGDKRuntimeModule::Init()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466513)

<a id="sym-1466504"></a>

## FGDKRuntimeModule::Teardown

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 164 · prototype

```
void FGDKRuntimeModule::Teardown()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466519)

<a id="sym-1466505"></a>

## FGDKRuntimeModule::CacheConfiguration

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 165 · prototype

```
void FGDKRuntimeModule::CacheConfiguration()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466525)

<a id="sym-1466506"></a>

## FGDKRuntimeModule::Internal_InitForPIE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 205 · prototype

```
void FGDKRuntimeModule::Internal_InitForPIE()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466572)

<a id="sym-1466507"></a>

## FGDKRuntimeModule::Internal_TeardownForPIE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 206 · prototype

```
void FGDKRuntimeModule::Internal_TeardownForPIE()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466573)

<a id="sym-1466508"></a>

## FGDKRuntimeModule::GetOnInitForPIE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 207 · function

```
TMulticastDelegate<void ()> & FGDKRuntimeModule::GetOnInitForPIE()
```

Границы Ctags · строки 207–207

```
207 Возвращает OnInitForPIEDelegate
```

<a id="sym-1466509"></a>

## FGDKRuntimeModule::GetOnTeardownForPIE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 208 · function

```
TMulticastDelegate<void ()> & FGDKRuntimeModule::GetOnTeardownForPIE()
```

Границы Ctags · строки 208–208

```
208 Возвращает OnTeardownForPIEDelegate
```

<a id="sym-1466510"></a>

## IMPLEMENT_MODULE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 216 · prototype

```
IMPLEMENT_MODULE(FGDKRuntimeModule,GDKRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1466511"></a>

## __anoncb2da4210102

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 227 · function

```
__anoncb2da4210102(const TArray<FString>& Args )
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — []
228 Объявляет — FGDKRuntimeModule& RuntimeInstance = ((FGDKRuntimeModule&)IGDKRuntimeModule::Get());
229 Вызывает RuntimeInstance.GetUserManager().DebugDump()
```

<a id="sym-1466512"></a>

## __anoncb2da4210202

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 238 · function

```
__anoncb2da4210202(const TArray<FString>& Args )
```

Лямбда AST · строки 238–240

```
237 Захват лямбды — []
239 Вызывает IGDKRuntimeModule::Get().PickUserAsync(XUserAddOptions::AllowGuests, nullptr)
```

<a id="sym-1466513"></a>

## FGDKRuntimeModule::Init

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 249 · function

```
void FGDKRuntimeModule::Init()
```

AST с фрагментами · строки 249–439

```
251 Ветка препроцессора — #if PLATFORM_WINDOWS
253   Записывает в bHasMSGamingModules значение FModuleManager::Get().ModuleExists(TEXT("MSGamingRuntime")) || FModuleManager::Get().ModuleExists(TEXT("MSGamingSupport")) || FModuleManager::Get().ModuleExists(TEXT("MSGameStore"))
256   Ветка препроцессора — #else
257     Записывает в bHasMSGamingModules значение false
261 Записывает в bGDKEnvironmentInitialized значение SetupGDKEnvironment(GetConfigSectionName())
262 Если (!bGDKEnvironmentInitialized)
264   Завершает вызов без значения
269 Вызывает FGDKAsyncTaskQueue::PlatformInit()
272 Ветка препроцессора — #if WITH_GDK_THREAD_CHECK
273   Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XThread) && IsGDKTimeSensitiveThreadCheckEnabled())
276     Вызывает check(IsInGameThread())
277     Вызывает XThreadSetTimeSensitive(true)
280     Вызывает AsyncTask( ENamedThreads::RHIThread,[]() { XThreadSetTimeSensitive(true); })
285     Вызывает AsyncTask( ENamedThreads::ActualRenderingThread,[]() { XThreadSetTimeSensitive(true); })
292 Вызывает SetDefaultGamertagComponent(CVarGDKDefaultGamertagComponent.AsVariable())
293 Вызывает CVarGDKDefaultGamertagComponent.AsVariable()->OnChangedDelegate().AddRaw(this, &FGDKRuntimeModule::SetDefaultGamertagComponent)
296 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XError))
298   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
299   Вызывает XErrorSetOptions(XErrorOptions::DebugBreakOnError | XErrorOptions::OutputDebugStringOnError, XErrorOptions::OutputDebugStringOnError)
300   Вызывает XErrorSetCallback([](HRESULT hResult, const char* Msg, void* Context) { if (FGDKRuntimeModule* This = reinterpret_cast<FGDKRuntimeModule*>(Context)) { FScopeLock ScopeLock(&This->RuntimeErrorProcessDelegatesLock); FGDKRuntimeErrorProcessDelegate* DelegatePtr = This->RuntimeErrorProcessDelegates.Find(hResult); if (DelegatePtr != nullptr) { FGDKRuntimeErrorProcessDelegate Delegate = *DelegatePtr; if (Delegate.Execute(Msg)) { return true; } } } if (hResult == E_OUTOFMEMORY) { // Cannot allocate memory during error handling if we are out of memory. We will recurse and eventually exceed the stack. char OutOfMemoryMessageBuffer[2 * 1024]; TCString<char>::Snprintf(OutOfMemoryMessageBuffer, sizeof(OutOfMemoryMessageBuffer), "XGameError: 0x%X - %s.\n", hResult, Msg ? Msg : "(no message)"); OutputDebugStringA(OutOfMemoryMessageBuffer); } else { UE_LOGF( LogGDK, Error, "XGameError: 0x%X - %ls.", hResult, Msg ? UTF8_TO_TCHAR(Msg) : TEXT("(no message)")); } return true; }, this)
334 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
336   Объявляет — XTaskQueueRegistrationToken Token;
337   Если (SUCCEEDED(XNetworkingRegisterConnectivityHintChanged( FGDKAsyncTaskQueue::GetGenericQueue(), this, &FGDKRuntimeModule::OnNetworkConnectivityChangeCallback, &Token)))
339     Записывает в NetworkConnectivityEventToken значение Token
343   Объявляет — XNetworkingConnectivityHint ConnectivityHint = {};
344   Объявляет — const HRESULT GetConnectivityHintResult = XNetworkingGetConnectivityHint(&ConnectivityHint);
345   Если (SUCCEEDED(GetConnectivityHintResult))
347     Вызывает SetNetworkConnectionType(&ConnectivityHint)
349   Иначе
351     Вызывает UE_LOGF(LogGDK, Error, "Failed to determine new network initialization status due to error. Error=[%0.8X]", GetConnectivityHintResult)
352     Вызывает FPlatformMisc::SetNetworkConnectionStatus(ENetworkConnectionStatus::Disabled)
356   Записывает в NetworkInitializedSuspendHandle значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddLambda([this]() { SCOPED_ENTER_BACKGROUND_EVENT(STAT_Networking_ApplicationWillEnterBackgroundLambda); // Pretend the network is gone as we're about to suspend if (bCachedNetworkInitialized != false) { bCachedNetworkInitialized = false; FCoreDelegates::ApplicationNetworkInitializationChanged.Broadcast(bCachedNetworkInitialized); } })
369   Записывает в NetworkInitializedResumeHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddLambda([this]() { if (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking)) { XNetworkingConnectivityHint ConnectivityHint = {}; const HRESULT GetConnectivityHintLambdaResult = XNetworkingGetConnectivityHint(&ConnectivityHint); if (SUCCEEDED(GetConnectivityHintLambdaResult)) { SetNetworkConnectionType(&ConnectivityHint); } else { UE_LOGF(LogGDK, Error, "Failed to determine new network initialization status due to error. Error=[%0.8X]", GetConnectivityHintLambdaResult); } } else { SetNetworkConnectionType(nullptr); } })
390 Иначе
392   Вызывает SetNetworkConnectionType(nullptr)
395 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
397 Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_XGAMEPROTOCOL
398   Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XGame))
400     Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
401     Объявляет — XTaskQueueRegistrationToken Token;
402     Если (SUCCEEDED(XGameProtocolRegisterForActivation( FGDKAsyncTaskQueue::GetGenericQueue(), this, FGDKRuntimeModule::OnProtocolActivationCallback, &Token )))
404       Записывает в ProtocolActivationRegistrationToken значение Token
410 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XGameInvite))
412   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
413   Объявляет — XTaskQueueRegistrationToken Token;
414   Если (SUCCEEDED(XGameInviteRegisterForEvent( FGDKAsyncTaskQueue::GetGenericQueue(), this, FGDKRuntimeModule::OnGameInviteReceivedCallback, &Token )))
416     Записывает в GameInviteRegistrationToken значение Token
419 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // create the GDK user manager UserManagerInstance.Reset(new FGDKUserManager);
427 Вызывает UserManagerInstance->AddDefaultUser()
431 Если (GConfig != nullptr && GConfig->IsReadyForUse())
433   Вызывает CacheConfiguration()
435 Иначе
437   Вызывает FCoreDelegates::TSConfigReadyForUse().AddRaw(this, &FGDKRuntimeModule::CacheConfiguration)
```

<a id="sym-1466514"></a>

## FGDKRuntimeModule::Init::__anoncb2da4210302

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 281 · function

```
FGDKRuntimeModule::Init::__anoncb2da4210302()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — []
282 Вызывает XThreadSetTimeSensitive(true)
```

<a id="sym-1466515"></a>

## FGDKRuntimeModule::Init::__anoncb2da4210402

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 286 · function

```
FGDKRuntimeModule::Init::__anoncb2da4210402()
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — []
287 Вызывает XThreadSetTimeSensitive(true)
```

<a id="sym-1466516"></a>

## FGDKRuntimeModule::Init::__anoncb2da4210502

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 301 · function

```
FGDKRuntimeModule::Init::__anoncb2da4210502(HRESULT hResult, const char* Msg, void* Context)
```

Лямбда AST · строки 301–328

```
300 Захват лямбды — []
302 Если (FGDKRuntimeModule* This = reinterpret_cast<FGDKRuntimeModule*>(Context))
304   Объявляет — FScopeLock ScopeLock(&This->RuntimeErrorProcessDelegatesLock);
305   Объявляет — FGDKRuntimeErrorProcessDelegate* DelegatePtr = This->RuntimeErrorProcessDelegates.Find(hResult);
306   Если (DelegatePtr != nullptr)
308     Объявляет — FGDKRuntimeErrorProcessDelegate Delegate = *DelegatePtr;
309     Если (Delegate.Execute(Msg))
311       Возвращает true
316 Если (hResult == E_OUTOFMEMORY)
319   Объявляет — char OutOfMemoryMessageBuffer[2 * 1024];
320   Вызывает TCString<char>::Snprintf(OutOfMemoryMessageBuffer, sizeof(OutOfMemoryMessageBuffer), "XGameError: 0x%X - %s.\n", hResult, Msg ? Msg : "(no message)")
321   Вызывает OutputDebugStringA(OutOfMemoryMessageBuffer)
323 Иначе
325   Вызывает UE_LOGF( LogGDK, Error, "XGameError: 0x%X - %ls.", hResult, Msg ? UTF8_TO_TCHAR(Msg) : TEXT("(no message)"))
327 Возвращает true
```

<a id="sym-1466517"></a>

## FGDKRuntimeModule::Init::__anoncb2da4210602

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 357 · function

```
FGDKRuntimeModule::Init::__anoncb2da4210602()
```

Лямбда AST · строки 357–366

```
356 Захват лямбды — [this]
358 Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_Networking_ApplicationWillEnterBackgroundLambda)
361 Если (bCachedNetworkInitialized != false)
363   Записывает в bCachedNetworkInitialized значение false
364   Вызывает FCoreDelegates::ApplicationNetworkInitializationChanged.Broadcast(bCachedNetworkInitialized)
```

<a id="sym-1466518"></a>

## FGDKRuntimeModule::Init::__anoncb2da4210702

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 370 · function

```
FGDKRuntimeModule::Init::__anoncb2da4210702()
```

Лямбда AST · строки 370–388

```
369 Захват лямбды — [this]
371 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking))
373   Объявляет — XNetworkingConnectivityHint ConnectivityHint = {};
374   Объявляет — const HRESULT GetConnectivityHintLambdaResult = XNetworkingGetConnectivityHint(&ConnectivityHint);
375   Если (SUCCEEDED(GetConnectivityHintLambdaResult))
377     Вызывает SetNetworkConnectionType(&ConnectivityHint)
379   Иначе
381     Вызывает UE_LOGF(LogGDK, Error, "Failed to determine new network initialization status due to error. Error=[%0.8X]", GetConnectivityHintLambdaResult)
384 Иначе
386   Вызывает SetNetworkConnectionType(nullptr)
```

<a id="sym-1466519"></a>

## FGDKRuntimeModule::Teardown

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 441 · function

```
void FGDKRuntimeModule::Teardown()
```

AST с фрагментами · строки 441–494

```
443 Если (bGDKEnvironmentInitialized)
445   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
447   Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_XGAMEPROTOCOL
448     Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XGame) && ProtocolActivationRegistrationToken.IsSet())
450       Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
451       Вызывает XGameProtocolUnregisterForActivation(ProtocolActivationRegistrationToken.GetValue(), true)
452       Вызывает ProtocolActivationRegistrationToken.Reset()
456   Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XGameInvite) && GameInviteRegistrationToken.IsSet())
458     Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
459     Вызывает XGameInviteUnregisterForEvent(GameInviteRegistrationToken.GetValue(), true)
460     Вызывает GameInviteRegistrationToken.Reset()
462   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XNetworking) && NetworkConnectivityEventToken.IsSet() )
466   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
467   Вызывает XNetworkingUnregisterConnectivityHintChanged(NetworkConnectivityEventToken.GetValue(), true)
468   Вызывает NetworkConnectivityEventToken.Reset()
471   Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XError))
473     Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
474     Вызывает XErrorSetCallback(nullptr, nullptr)
478   Вызывает FGDKAsyncTaskQueue::PlatformTeardown()
481   Вызывает UserManagerInstance.Reset()
485 Вызывает TeardownGDKEnvironment()
486 Записывает в bGDKEnvironmentInitialized значение false
489 Если (ProtocolActivationTickerHandle.IsValid())
491   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ProtocolActivationTickerHandle)
492   Вызывает ProtocolActivationTickerHandle.Reset()
```

<a id="sym-1466520"></a>

## FGDKRuntimeModule::IsAvailable

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 496 · function

```
bool FGDKRuntimeModule::IsAvailable() const
```

AST · строки 496–499

```
498 Возвращает bGDKEnvironmentInitialized
```

<a id="sym-1466521"></a>

## FGDKRuntimeModule::GetNetworkConnectionType

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 501 · function

```
ENetworkConnectionType FGDKRuntimeModule::GetNetworkConnectionType() const
```

AST · строки 501–504

```
503 Возвращает CachedNetworkConnectionType
```

<a id="sym-1466522"></a>

## FGDKRuntimeModule::HasActiveWiFiConnection

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 506 · function

```
bool FGDKRuntimeModule::HasActiveWiFiConnection() const
```

Результат определяет оператор == для левого операнда CachedNetworkConnectionType и правого операнда ENetworkConnectionType::WiFi.

AST · строки 506–509

```
508 Возвращает CachedNetworkConnectionType == ENetworkConnectionType::WiFi
```

<a id="sym-1466523"></a>

## FGDKRuntimeModule::OnNetworkConnectivityChangeCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 511 · function

```
void FGDKRuntimeModule::OnNetworkConnectivityChangeCallback(void * Context,const XNetworkingConnectivityHint * ConnectivityHint)
```

AST · строки 511–514

```
513 Вызывает ((FGDKRuntimeModule*)Context)->SetNetworkConnectionType(ConnectivityHint)
```

<a id="sym-1466524"></a>

## FGDKRuntimeModule::SetNetworkConnectionType

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 516 · function

```
void FGDKRuntimeModule::SetNetworkConnectionType(const XNetworkingConnectivityHint * ConnectivityHint)
```

AST · строки 516–555

```
518 Объявляет — ENetworkConnectionType OldConnectionType = CachedNetworkConnectionType;
520 Объявляет — bool bOldNetworkInitialization = bCachedNetworkInitialized;
521 Записывает в bCachedNetworkInitialized значение ConnectivityHint && ConnectivityHint->networkInitialized
523 Если (bCachedNetworkInitialized)
525   Если (ConnectivityHint->ianaInterfaceType == IF_TYPE_ETHERNET_CSMACD)
527     Вызывает UE_CLOGF( (OldConnectionType != CachedNetworkConnectionType), LogGDK, Log, "Network connectivity level: Ethernet" )
528     Записывает в CachedNetworkConnectionType значение ENetworkConnectionType::Ethernet
530   Иначе
530     Если (ConnectivityHint->ianaInterfaceType == IF_TYPE_IEEE80211)
532       Вызывает UE_CLOGF( (OldConnectionType != CachedNetworkConnectionType), LogGDK, Log, "Network connectivity level: Wifi" )
533       Записывает в CachedNetworkConnectionType значение ENetworkConnectionType::WiFi
536 Иначе
536   Если (CachedNetworkConnectionType != ENetworkConnectionType::Unknown)
538     Вызывает UE_CLOGF( (OldConnectionType != CachedNetworkConnectionType), LogGDK, Log, "Network connectivity level: Unknown" )
539     Записывает в CachedNetworkConnectionType значение ENetworkConnectionType::Unknown
542 Если (ConnectivityHint == nullptr)
545   Записывает в bCachedNetworkInitialized значение true
548 Объявляет — const ENetworkConnectionStatus NewNetworkConnectionStatus = (ConnectivityHint && ConnectivityHint->connectivityLevel == XNetworkingConnectivityLevelHint::InternetAccess) ? ENetworkConnectionStatus::Connected : ENetworkConnectionStatus::Disabled;
549 Вызывает FPlatformMisc::SetNetworkConnectionStatus(NewNetworkConnectionStatus)
551 Если (bOldNetworkInitialization != bCachedNetworkInitialized)
553   Вызывает FCoreDelegates::ApplicationNetworkInitializationChanged.Broadcast(bCachedNetworkInitialized)
```

<a id="sym-1466525"></a>

## FGDKRuntimeModule::CacheConfiguration

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 558 · function

```
void FGDKRuntimeModule::CacheConfiguration()
```

AST · строки 558–635

```
560 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
563 Объявляет — HRESULT hResult;
564 Записывает в hResult значение XGameGetXboxTitleId(&GDKEnvironment.TitleId)
565 Вызывает UE_CLOGF(FAILED(hResult), LogGDK, Display, "failed to get TitleId: %x", hResult)
568 Объявляет — char SandboxIdBuf[XSystemXboxLiveSandboxIdMaxBytes] = { 0 };
569 Записывает в hResult значение XSystemGetXboxLiveSandboxId(XSystemXboxLiveSandboxIdMaxBytes, SandboxIdBuf, nullptr)
570 Вызывает UE_CLOGF(FAILED(hResult), LogGDK, Display, "failed to get SandboxId: %x", hResult)
571 Если (SUCCEEDED(hResult))
573   Записывает в GDKEnvironment.XboxLiveSandboxId значение UTF8_TO_TCHAR(SandboxIdBuf)
577 Вызывает check(GConfig && GConfig->IsReadyForUse())
578 Объявляет — FString ConfiguredSCID;
579 Если (GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("PrimaryServiceConfigId"), ConfiguredSCID, GEngineIni) && !ConfiguredSCID.IsEmpty())
581   Записывает в GDKEnvironment.PrimaryServiceConfigId значение ConfiguredSCID
582   Записывает в GDKEnvironment.bHasValidPrimaryServiceConfigId значение true
584 Иначе
584   Если (GConfig->GetString(GetConfigSectionName(), TEXT("PrimaryServiceConfigId"), ConfiguredSCID, GEngineIni) && !ConfiguredSCID.IsEmpty())
586     Записывает в GDKEnvironment.PrimaryServiceConfigId значение ConfiguredSCID
587     Записывает в GDKEnvironment.bHasValidPrimaryServiceConfigId значение true
589   Иначе
591     Записывает в GDKEnvironment.PrimaryServiceConfigId значение FString::Printf(TEXT("00000000-0000-0000-0000-0000%08X"), GetTitleId())
592     Записывает в GDKEnvironment.bHasValidPrimaryServiceConfigId значение false
596 Вызывает UE_LOGF(LogGDK, Display, "TitleId: %x", GDKEnvironment.TitleId)
597 Вызывает UE_LOGF(LogGDK, Display, "SandboxId: %ls", *GDKEnvironment.XboxLiveSandboxId )
598 Вызывает UE_LOGF(LogGDK, Display, "Primary Service Configuration Id: %ls", *GDKEnvironment.PrimaryServiceConfigId )
599 Вызывает UE_LOGF(LogGDK, Display, "GDK Edition: %d", _GRDK_EDITION)
603 Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_XGAMEPROTOCOL
604   Объявляет — TArray<FString> RawActivationProtocols;
605   Вызывает GConfig->GetArray(GetConfigSectionName(), TEXT("UriActivationProtocols"), RawActivationProtocols, GEngineIni)
606   Перебор — for (FString& RawActivationProtocol : RawActivationProtocols)
608     Вызывает RawActivationProtocol.TrimStartAndEndInline()
609     Вызывает RawActivationProtocol.TrimCharInline(TEXT('('), nullptr)
610     Вызывает RawActivationProtocol.TrimCharInline(TEXT(')'), nullptr)
612     Объявляет — FString RegisteredProtocol;
613     Объявляет — FString InGameUriPrefix;
614     Если (FParse::Value(*RawActivationProtocol, TEXT("RegisteredProtocol="), RegisteredProtocol) && FParse::Value(*RawActivationProtocol, TEXT("InGameUriPrefix="), InGameUriPrefix ) )
616       Вызывает RegisteredProtocol.Split(TEXT(":"), &RegisteredProtocol, nullptr)
617       Вызывает RegisteredProtocol.ToLowerInline()
619       Вызывает UriActivationProtocols.Add(RegisteredProtocol, InGameUriPrefix)
624   Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_MS_XBL
626     Вызывает GConfig->GetString(TEXT("ConsoleVariables"), TEXT("GDK.TitleIdUriPrefix"), GDKTitleIdUriPrefix, GEngineIni)
628     Объявляет — FString CmdLine(FCommandLine::Get());
629     Если (ParseAndRemoveProtocolUri(CmdLine))
631       Вызывает FCommandLine::Set(*CmdLine)
```

<a id="sym-1466526"></a>

## FGDKRuntimeModule::GetTitleId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 638 · function

```
uint32 FGDKRuntimeModule::GetTitleId() const
```

AST · строки 638–641

```
640 Возвращает GDKEnvironment.TitleId
```

<a id="sym-1466527"></a>

## FGDKRuntimeModule::GetXboxSandboxId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 643 · function

```
FString FGDKRuntimeModule::GetXboxSandboxId() const
```

AST · строки 643–646

```
645 Возвращает GDKEnvironment.XboxLiveSandboxId
```

<a id="sym-1466528"></a>

## FGDKRuntimeModule::GetPrimaryServiceConfigId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 648 · function

```
FString FGDKRuntimeModule::GetPrimaryServiceConfigId(bool bAllowPlaceholder) const
```

AST · строки 648–658

```
650 Если (GDKEnvironment.bHasValidPrimaryServiceConfigId || bAllowPlaceholder)
652   Возвращает GDKEnvironment.PrimaryServiceConfigId
654 Иначе
656   Возвращает FString()
```

<a id="sym-1466529"></a>

## LexFromString

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 660 · function

```
void LexFromString(XUserGamertagComponent & Value,const TCHAR * ComponentName)
```

AST · строки 660–684

```
662 Если (FCString::Stricmp(ComponentName, TEXT("Classic")) == 0)
664   Записывает в Value значение XUserGamertagComponent::Classic
666 Иначе
666   Если (FCString::Stricmp(ComponentName, TEXT("Modern")) == 0)
668     Записывает в Value значение XUserGamertagComponent::Modern
670   Иначе
670     Если (FCString::Stricmp(ComponentName, TEXT("ModernSuffix")) == 0)
672       Записывает в Value значение XUserGamertagComponent::ModernSuffix
674     Иначе
674       Если (FCString::Stricmp(ComponentName, TEXT("UniqueModern")) == 0)
676         Записывает в Value значение XUserGamertagComponent::UniqueModern
678       Иначе
680         Вызывает UE_LOGF(LogGDK, Warning, "[LexFromString] ComponentName FString [%ls] did not match any XUserGamertagComponent. Returning XUserGamertagComponent::Classic as default.", ComponentName)
682         Записывает в Value значение XUserGamertagComponent::Classic
```

<a id="sym-1466530"></a>

## GetMaxBytesForGamertagComponent

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 686 · function

```
size_t GetMaxBytesForGamertagComponent(XUserGamertagComponent GamertagComponent)
```

AST · строки 686–702

```
688 Выбор ветви — switch (GamertagComponent)
690   Ветка XUserGamertagComponent::Classic
691     Возвращает XUserGamertagComponentClassicMaxBytes
692   Ветка XUserGamertagComponent::Modern
693     Возвращает XUserGamertagComponentModernMaxBytes
694   Ветка XUserGamertagComponent::ModernSuffix
695     Возвращает XUserGamertagComponentModernSuffixMaxBytes
696   Ветка XUserGamertagComponent::UniqueModern
697     Возвращает XUserGamertagComponentUniqueModernMaxBytes
698   Ветка default
699     Вызывает checkNoEntry()
700     Возвращает 0Ui64
```

<a id="sym-1466531"></a>

## FGDKRuntimeModule::SetDefaultGamertagComponent

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 704 · function

```
void FGDKRuntimeModule::SetDefaultGamertagComponent(IConsoleVariable * CVar)
```

AST · строки 704–708

```
706 Объявляет — FString UserGamertagComponentStr = CVar->AsVariable()->GetString();
707 Вызывает LexFromString(DefaultGamertagComponent, *UserGamertagComponentStr)
```

<a id="sym-1466532"></a>

## FGDKRuntimeModule::GetGamertag

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 710 · function

```
FString FGDKRuntimeModule::GetGamertag(const FGDKUserHandle & UserHandle) const
```

Возвращает результат GetGamertag с аргументами UserHandle, DefaultGamertagComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает GetGamertag(UserHandle, DefaultGamertagComponent)
```

<a id="sym-1466533"></a>

## FGDKRuntimeModule::GetGamertag

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 715 · function

```
FString FGDKRuntimeModule::GetGamertag(const FGDKUserHandle & UserHandle,XUserGamertagComponent GamertagComponent) const
```

AST · строки 715–738

```
717 Если (!UserHandle.IsValid())
719   Возвращает TEXT("(invalid user)")
722 Объявляет — FString Gamertag;
724 Объявляет — size_t GamertagComponentMaxBytes = GetMaxBytesForGamertagComponent(GamertagComponent);
725 Объявляет — TUniquePtr<char[]> GamerTagBuffer = MakeUnique<char[]>(GamertagComponentMaxBytes + 1);
726 Объявляет — size_t GamerTagBufferUsedSize = 0;
727 Объявляет — HRESULT Result = XUserGetGamertag(UserHandle, GamertagComponent, GamertagComponentMaxBytes, GamerTagBuffer.Get(), &GamerTagBufferUsedSize);
728 Если (SUCCEEDED(Result))
730   Записывает в Gamertag значение UTF8_TO_TCHAR(GamerTagBuffer.Get())
732 Иначе
734   Вызывает UE_LOGF(LogGDK, Warning, "[FGDKRuntimeModule::GetGamertag] Failed to get user gamertag. Result = (0x%0.8X)", Result)
737 Возвращает Gamertag
```

<a id="sym-1466534"></a>

## FGDKRuntimeModule::GetDefaultGamertagComponent

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 740 · function

```
XUserGamertagComponent FGDKRuntimeModule::GetDefaultGamertagComponent() const
```

AST · строки 740–743

```
742 Возвращает DefaultGamertagComponent
```

<a id="sym-1466535"></a>

## FGDKRuntimeModule::GetConfigSectionName

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 745 · function

```
const TCHAR * FGDKRuntimeModule::GetConfigSectionName() const
```

AST · строки 745–757

```
747 Ветка препроцессора — #if PLATFORM_WINDOWS
748   Объявляет — static FString ConfigSectionName = [this]() { return bHasMSGamingModules ? TEXT("/Script/MSGamingSupport.MSGamingSettings") : FPlatformProperties::GetRuntimeSettingsClassName(); }();
753   Возвращает *ConfigSectionName
754   Ветка препроцессора — #else
755     Возвращает FPlatformProperties::GetRuntimeSettingsClassName()
```

<a id="sym-1466536"></a>

## FGDKRuntimeModule::GetConfigSectionName::__anoncb2da4210802

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 749 · function

```
FGDKRuntimeModule::GetConfigSectionName::__anoncb2da4210802()
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this]
750 Возвращает bHasMSGamingModules ? TEXT("/Script/MSGamingSupport.MSGamingSettings") : FPlatformProperties::GetRuntimeSettingsClassName()
```

<a id="sym-1466537"></a>

## FGDKRuntimeModule::IsUsingSimplifiedUserModel

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 759 · function

```
bool FGDKRuntimeModule::IsUsingSimplifiedUserModel() const
```

AST · строки 759–769

```
761 Объявляет — static bool bIsUsingSimplifiedUserModel = []() { bool bResult = false; GConfig->GetBool(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("bUseSimplifiedUserModel"), bResult, GEngineIni); return bResult; }();
768 Возвращает bIsUsingSimplifiedUserModel
```

<a id="sym-1466538"></a>

## FGDKRuntimeModule::IsUsingSimplifiedUserModel::__anoncb2da4210902

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 762 · function

```
FGDKRuntimeModule::IsUsingSimplifiedUserModel::__anoncb2da4210902()
```

Лямбда AST · строки 762–766

```
761 Захват лямбды — []
763 Объявляет — bool bResult = false;
764 Вызывает GConfig->GetBool(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("bUseSimplifiedUserModel"), bResult, GEngineIni)
765 Возвращает bResult
```

<a id="sym-1466539"></a>

## FGDKRuntimeModule::IsNetworkInitialized

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 771 · function

```
bool FGDKRuntimeModule::IsNetworkInitialized() const
```

AST · строки 771–774

```
773 Возвращает bCachedNetworkInitialized
```

<a id="sym-1466540"></a>

## FGDKRuntimeModule::DisableScreenTimeout

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 776 · function

```
void FGDKRuntimeModule::DisableScreenTimeout()
```

AST · строки 776–788

```
778 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
780 Если (TimeoutDeferralHandle != nullptr)
782   Вызывает XDisplayCloseTimeoutDeferralHandle(TimeoutDeferralHandle)
783   Записывает в TimeoutDeferralHandle значение nullptr
786 Объявляет — HRESULT hResult = XDisplayAcquireTimeoutDeferral(&TimeoutDeferralHandle);
787 Вызывает UE_CLOGF(FAILED(hResult), LogGDK, Display, "failed to acquire timeout deferral handle: %x", hResult)
```

<a id="sym-1466541"></a>

## FGDKRuntimeModule::EnableScreenTimeout

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 790 · function

```
void FGDKRuntimeModule::EnableScreenTimeout()
```

AST · строки 790–795

```
792 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
794 Вызывает XDisplayCloseTimeoutDeferralHandle(TimeoutDeferralHandle)
```

<a id="sym-1466542"></a>

## FGDKRuntimeModule::Internal_HandlePlatformTextFieldVisible

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 798 · function

```
void FGDKRuntimeModule::Internal_HandlePlatformTextFieldVisible(bool bIsVisible)
```

AST · строки 798–809

```
800 Если (bIsVisible)
802   Вызывает FPlatformAtomics::InterlockedIncrement(&PlatformTextFieldVisibleCounter)
804 Иначе
806   Вызывает FPlatformAtomics::InterlockedDecrement(&PlatformTextFieldVisibleCounter)
807   Вызывает check(FPlatformAtomics::AtomicRead(&PlatformTextFieldVisibleCounter) >= 0)
```

<a id="sym-1466543"></a>

## FGDKRuntimeModule::Internal_IsPlatformTextFieldVisible

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 811 · function

```
bool FGDKRuntimeModule::Internal_IsPlatformTextFieldVisible() const
```

AST · строки 811–814

```
813 Возвращает (FPlatformAtomics::AtomicRead(&PlatformTextFieldVisibleCounter) > 0)
```

<a id="sym-1466544"></a>

## FGDKMessagBox::FGDKMessagBox

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 821 · function

```
FGDKMessagBox::FGDKMessagBox(const TCHAR * InText,const TCHAR * InCaption)
```

AST · строки 821–838

```
822 Инициализирует — : Text(InText) , Caption(InCaption) , DefaultButton(XGameUiMessageDialogButton::First) , CancelButton(XGameUiMessageDialogButton::Second) , bIsFinished(false) , Result(EAppReturnType::Cancel) , NumButtons(0)
830 Цикл — for( int i = 0; i < MaxButtons; i++ )
832   Записывает в Buttons[i].Text значение nullptr
835 Вызывает check( int(XGameUiMessageDialogButton::First) == 0 )
836 Вызывает check( int(XGameUiMessageDialogButton::Second) == 1 )
837 Вызывает check( int(XGameUiMessageDialogButton::Third) == 2 )
```

<a id="sym-1466545"></a>

## FGDKMessagBox::AddButton

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 840 · function

```
void FGDKMessagBox::AddButton(const char * InText,EAppReturnType::Type Id,bool bIsDefault=false)
```

AST · строки 840–859

```
842 Если ( NumButtons < MaxButtons )
844   Объявляет — FButton& Button = Buttons[NumButtons];
845   Записывает в Button.Text значение InText
846   Записывает в Button.Id значение Id
848   Если ( Id == EAppReturnType::Cancel )
850     Записывает в CancelButton значение (XGameUiMessageDialogButton)NumButtons
852   Если ( bIsDefault )
854     Записывает в DefaultButton значение (XGameUiMessageDialogButton)NumButtons
857   Операция — NumButtons++
```

<a id="sym-1466546"></a>

## FGDKMessagBox::Show

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 861 · function

```
EAppReturnType::Type FGDKMessagBox::Show()
```

AST · строки 861–879

```
863 Объявляет — FGDKLocalTaskBlock Block;
864 Если ( SUCCEEDED(XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(Caption), TCHAR_TO_UTF8(Text), Buttons[0].Text, Buttons[1].Text, Buttons[2].Text, DefaultButton, CancelButton )) )
866   Вызывает Block.BlockUntilComplete()
868   Объявляет — XGameUiMessageDialogButton Button;
869   Если (SUCCEEDED(XGameUiShowMessageDialogResult( Block, &Button)))
871     Объявляет — int ButtonIndex = (int)Button;
872     Записывает в Result значение Buttons[ButtonIndex].Id
875   Записывает в bIsFinished значение true
878 Возвращает Result
```

<a id="sym-1466547"></a>

## FGDKRuntimeModule::MessageBoxExt

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 906 · function

```
EAppReturnType::Type FGDKRuntimeModule::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption) const
```

AST · строки 906–952

```
908 Объявляет — FGDKMessagBox GDKMessageBox( Text, Caption );
911 Выбор ветви — switch( MsgType )
913   Ветка EAppMsgType::Ok
914     Вызывает GDKMessageBox.AddButton( "OK", EAppReturnType::Ok )
915     Выходит из ближайшего цикла или switch — break;
917   Ветка EAppMsgType::YesNo
918     Вызывает GDKMessageBox.AddButton( "Yes", EAppReturnType::Yes )
919     Вызывает GDKMessageBox.AddButton( "No", EAppReturnType::No )
920     Выходит из ближайшего цикла или switch — break;
922   Ветка EAppMsgType::OkCancel
923     Вызывает GDKMessageBox.AddButton( "OK", EAppReturnType::Ok )
924     Вызывает GDKMessageBox.AddButton( "Cancel", EAppReturnType::Cancel )
925     Выходит из ближайшего цикла или switch — break;
927   Ветка EAppMsgType::YesNoCancel
928     Вызывает GDKMessageBox.AddButton( "Yes", EAppReturnType::Yes )
929     Вызывает GDKMessageBox.AddButton( "No", EAppReturnType::No )
930     Вызывает GDKMessageBox.AddButton( "Cancel", EAppReturnType::Cancel )
931     Выходит из ближайшего цикла или switch — break;
933   Ветка EAppMsgType::CancelRetryContinue
934     Вызывает GDKMessageBox.AddButton( "Cancel", EAppReturnType::Cancel )
935     Вызывает GDKMessageBox.AddButton( "Retry", EAppReturnType::Retry, true )
936     Вызывает GDKMessageBox.AddButton( "Continue", EAppReturnType::Continue )
937     Выходит из ближайшего цикла или switch — break;
939   Ветка EAppMsgType::YesNoYesAll
940     Вызывает GDKMessageBox.AddButton( "Yes", EAppReturnType::Yes )
941     Вызывает GDKMessageBox.AddButton( "No", EAppReturnType::No )
942     Вызывает GDKMessageBox.AddButton( "Yes To All", EAppReturnType::YesAll )
943     Выходит из ближайшего цикла или switch — break;
945   Ветка default
946     Вызывает UE_LOGF(LogGDK, Warning, "MsgBox: type not supported\n" )
947     Возвращает FGenericPlatformMisc::MessageBoxExt(MsgType, Text, Caption)
950 Объявляет — EAppReturnType::Type Result = GDKMessageBox.Show();
951 Возвращает Result
```

<a id="sym-1466548"></a>

## FGDKRuntimeModule::SetProtocolActivationUri

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 957 · function

```
void FGDKRuntimeModule::SetProtocolActivationUri(const FString & NewUriString)
```

AST · строки 957–990

```
959 Записывает в ProtocolActivationUri значение NewUriString
962 Если (!ProtocolActivationUri.IsEmpty())
964   Вызывает UE_LOGF(LogGDK, Log, "Got protocol activation Uri : %ls", *NewUriString )
966   Если (!ProtocolActivationTickerHandle.IsValid())
968     Записывает в ProtocolActivationTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [this](float) { if (FCoreDelegates::OnActivatedByProtocol.IsBound()) { FCoreDelegates::OnActivatedByProtocol.Broadcast(ProtocolActivationUri, PLATFORMUSERID_NONE); ProtocolActivationUri.Reset(); ProtocolActivationTickerHandle.Reset(); return false; // remove from ticker } return true; // try again next tick } ))
985 Иначе
985   Если (ProtocolActivationTickerHandle.IsValid())
987     Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ProtocolActivationTickerHandle)
988     Вызывает ProtocolActivationTickerHandle.Reset()
```

<a id="sym-1466549"></a>

## FGDKRuntimeModule::SetProtocolActivationUri::__anoncb2da4210a02

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 970 · function

```
FGDKRuntimeModule::SetProtocolActivationUri::__anoncb2da4210a02(float)
```

Лямбда AST · строки 970–981

```
969 Захват лямбды — [this]
971 Если (FCoreDelegates::OnActivatedByProtocol.IsBound())
973   Вызывает FCoreDelegates::OnActivatedByProtocol.Broadcast(ProtocolActivationUri, PLATFORMUSERID_NONE)
975   Вызывает ProtocolActivationUri.Reset()
976   Вызывает ProtocolActivationTickerHandle.Reset()
977   Возвращает false
980 Возвращает true
```

<a id="sym-1466550"></a>

## FGDKRuntimeModule::TranslateUri

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 992 · function

```
bool FGDKRuntimeModule::TranslateUri(const FString & SourceUri,FString & OutDstUri) const
```

AST · строки 992–1020

```
995 Объявляет — FString UriScheme;
996 Объявляет — FString UriPayload;
997 Если (SourceUri.Split(FString(TEXT("://")), &UriScheme, &UriPayload) || SourceUri.Split(FString(TEXT(":")), &UriScheme, &UriPayload))
999   Вызывает UriScheme.ToLowerInline()
1001   Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_MS_XBL
1002     Если (UriScheme.StartsWith(TEXT("ms-xbl-")))
1004       Записывает в OutDstUri значение GDKTitleIdUriPrefix + UriPayload
1005       Возвращает true
1009   Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_XGAMEPROTOCOL
1010     Объявляет — const FString* UriPrefixPtr = UriActivationProtocols.Find(UriScheme);
1011     Если (UriPrefixPtr != nullptr)
1013       Записывает в OutDstUri значение (*UriPrefixPtr) + UriPayload
1014       Возвращает true
1019 Возвращает false
```

<a id="sym-1466551"></a>

## FGDKRuntimeModule::ParseAndRemoveProtocolUri

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1023 · function

```
bool FGDKRuntimeModule::ParseAndRemoveProtocolUri(FString & InOutCommandLine)
```

AST · строки 1023–1046

```
1025 Объявляет — bool bResult = false;
1027 Объявляет — const TCHAR* RawCmdLine = *InOutCommandLine;
1028 Объявляет — FString SourceUri;
1029 Если (FParse::Token(RawCmdLine, SourceUri, false))
1031   Объявляет — FString TranslatedUri;
1032   Если (TranslateUri(SourceUri, TranslatedUri))
1035     Объявляет — FString UpdatedCommandLine(RawCmdLine);
1036     Записывает в InOutCommandLine значение UpdatedCommandLine
1038     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Launched with URI: %s\n"), *SourceUri )
1039     Вызывает SetProtocolActivationUri(TranslatedUri)
1041     Записывает в bResult значение true
1045 Возвращает bResult
```

<a id="sym-1466552"></a>

## FGDKRuntimeModule::OnProtocolActivationCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1050 · function

```
void FGDKRuntimeModule::OnProtocolActivationCallback(void * Context,const char * ProtocolUri)
```

AST · строки 1050–1060

```
1052 Объявляет — FGDKRuntimeModule* RuntimeModule = (FGDKRuntimeModule*)Context;
1054 Объявляет — FString SourceUri(UTF8_TO_TCHAR(ProtocolUri));
1055 Объявляет — FString TranslatedUri;
1056 Если (RuntimeModule->TranslateUri(SourceUri, TranslatedUri))
1058   Вызывает RuntimeModule->SetProtocolActivationUri(TranslatedUri)
```

<a id="sym-1466553"></a>

## FGDKRuntimeModule::OnGameInviteReceivedCallback

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1063 · function

```
void FGDKRuntimeModule::OnGameInviteReceivedCallback(void * Context,const char * InviteUri)
```

AST · строки 1063–1078

```
1065 Объявляет — FGDKRuntimeModule* RuntimeModule = (FGDKRuntimeModule*)Context;
1068 Записывает в RuntimeModule->LastGameInviteRecivedUri значение UTF8_TO_TCHAR(InviteUri)
1069 Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [RuntimeModule, Uri = RuntimeModule->LastGameInviteRecivedUri]() { RuntimeModule->OnGameInviteReceivedDelegate.Broadcast(Uri); })
1075 Ветка препроцессора — #if GDK_PROTOCOL_SUPPORT_XGAMEPROTOCOL || GDK_PROTOCOL_SUPPORT_MS_XBL
1076   Вызывает OnProtocolActivationCallback(Context, InviteUri)
```

<a id="sym-1466554"></a>

## FGDKRuntimeModule::OnGameInviteReceivedCallback::__anoncb2da4210b02

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1070 · function

```
FGDKRuntimeModule::OnGameInviteReceivedCallback::__anoncb2da4210b02()
```

Лямбда AST · строки 1070–1072

```
1069 Захват лямбды — [RuntimeModule, Uri = RuntimeModule->LastGameInviteRecivedUri]
1071 Вызывает RuntimeModule->OnGameInviteReceivedDelegate.Broadcast(Uri)
```

<a id="sym-1466555"></a>

## FGDKRuntimeModule::AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1082 · function

```
HRESULT FGDKRuntimeModule::AsyncGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction,XTaskQueueHandle TaskQueue) const
```

AST · строки 1082–1085

```
1084 Возвращает ::AsyncGDKTask(InitFunction, ResultFunction, TaskQueue)
```

<a id="sym-1466556"></a>

## FGDKRuntimeModule::AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1087 · function

```
HRESULT FGDKRuntimeModule::AsyncGDKTask(class FGDKAsyncTaskMonitor & OutMonitor,TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction,XTaskQueueHandle TaskQueue) const
```

AST · строки 1087–1090

```
1089 Возвращает ::AsyncGDKTask(OutMonitor, InitFunction, ResultFunction, TaskQueue)
```

<a id="sym-1466557"></a>

## FGDKRuntimeModule::GetGenericTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1092 · function

```
XTaskQueueHandle FGDKRuntimeModule::GetGenericTaskQueue() const
```

Возвращает результат FGDKAsyncTaskQueue::GetGenericQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1095

```
1094 Возвращает FGDKAsyncTaskQueue::GetGenericQueue()
```

<a id="sym-1466558"></a>

## FGDKRuntimeModule::GetBackgroundTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1097 · function

```
XTaskQueueHandle FGDKRuntimeModule::GetBackgroundTaskQueue() const
```

Возвращает результат FGDKAsyncTaskQueue::GetBackgroundTaskQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1100

```
1099 Возвращает FGDKAsyncTaskQueue::GetBackgroundTaskQueue()
```

<a id="sym-1466559"></a>

## FGDKRuntimeModule::GetUserHandleByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1105 · function

```
FGDKUserHandle FGDKRuntimeModule::GetUserHandleByPlatformId(FPlatformUserId PlatformUserId) const
```

AST · строки 1105–1108

```
1107 Возвращает GetUserManager().GetUserHandleByPlatformId(PlatformUserId)
```

<a id="sym-1466560"></a>

## FGDKRuntimeModule::GetUserHandleByXUserId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1110 · function

```
FGDKUserHandle FGDKRuntimeModule::GetUserHandleByXUserId(uint64 XUserId) const
```

AST · строки 1110–1113

```
1112 Возвращает GetUserManager().GetUserHandleByXUserId(XUserId)
```

<a id="sym-1466561"></a>

## FGDKRuntimeModule::GetPlatformIdByUserHandle

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1115 · function

```
FPlatformUserId FGDKRuntimeModule::GetPlatformIdByUserHandle(const FGDKUserHandle & UserHandle)
```

AST · строки 1115–1118

```
1117 Возвращает GetUserManager().GetPlatformIdByUserHandle(UserHandle)
```

<a id="sym-1466562"></a>

## FGDKRuntimeModule::GetXUserIdByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1120 · function

```
TOptional<uint64> FGDKRuntimeModule::GetXUserIdByPlatformId(FPlatformUserId PlatformUserId) const
```

AST · строки 1120–1123

```
1122 Возвращает GetUserManager().GetXUserIdByPlatformId(PlatformUserId)
```

<a id="sym-1466563"></a>

## FGDKRuntimeModule::GetAllUserHandles

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1125 · function

```
TArray<FGDKUserHandle> FGDKRuntimeModule::GetAllUserHandles() const
```

AST · строки 1125–1128

```
1127 Возвращает GetUserManager().GetAllUserHandles()
```

<a id="sym-1466564"></a>

## FGDKRuntimeModule::WasUserRecentlySignedOut

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1130 · function

```
bool FGDKRuntimeModule::WasUserRecentlySignedOut(XUserLocalId UserLocalId) const
```

AST · строки 1130–1133

```
1132 Возвращает GetUserManager().WasUserRecentlySignedOut(UserLocalId)
```

<a id="sym-1466565"></a>

## FGDKRuntimeModule::PickUserAsync

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1135 · function

```
void FGDKRuntimeModule::PickUserAsync(XUserAddOptions Options,FGDKPickUserCompleteDelegate Delegate) const
```

AST · строки 1135–1138

```
1137 Возвращает GetUserManager().PickUserAsync(Options, Delegate)
```

<a id="sym-1466566"></a>

## FGDKRuntimeModule::GetUnpairedPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1140 · function

```
FPlatformUserId FGDKRuntimeModule::GetUnpairedPlatformId() const
```

AST · строки 1140–1143

```
1142 Возвращает FPlatformUserId::CreateFromInternalId( GetUserManager().FindEmptySeat() )
```

<a id="sym-1466567"></a>

## FGDKRuntimeModule::SetRuntimeErrorProcessDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1145 · function

```
void FGDKRuntimeModule::SetRuntimeErrorProcessDelegate(HRESULT hResult,FGDKRuntimeErrorProcessDelegate Delegate)
```

AST · строки 1145–1149

```
1147 Объявляет — FScopeLock ScopeLock(&RuntimeErrorProcessDelegatesLock);
1148 Вызывает RuntimeErrorProcessDelegates.Emplace(hResult, Delegate)
```

<a id="sym-1466568"></a>

## FGDKRuntimeModule::ClearRuntimeErrorProcessDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1151 · function

```
void FGDKRuntimeModule::ClearRuntimeErrorProcessDelegate(HRESULT hResult)
```

AST · строки 1151–1155

```
1153 Объявляет — FScopeLock ScopeLock(&RuntimeErrorProcessDelegatesLock);
1154 Вызывает RuntimeErrorProcessDelegates.Remove(hResult)
```

<a id="sym-1466569"></a>

## FGDKRuntimeModule::RegisterGameInviteReceivedDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1157 · function

```
FDelegateHandle FGDKRuntimeModule::RegisterGameInviteReceivedDelegate(FGDKOnGameInviteReceivedDelegate Delegate)
```

AST · строки 1157–1169

```
1160 Если (!LastGameInviteRecivedUri.IsEmpty())
1162   Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [Delegate, Uri = LastGameInviteRecivedUri]() { Delegate.ExecuteIfBound(Uri); })
1168 Возвращает OnGameInviteReceivedDelegate.Add(Delegate)
```

<a id="sym-1466570"></a>

## FGDKRuntimeModule::RegisterGameInviteReceivedDelegate::__anoncb2da4210c02

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1163 · function

```
FGDKRuntimeModule::RegisterGameInviteReceivedDelegate::__anoncb2da4210c02()
```

Лямбда AST · строки 1163–1165

```
1162 Захват лямбды — [Delegate, Uri = LastGameInviteRecivedUri]
1164 Вызывает Delegate.ExecuteIfBound(Uri)
```

<a id="sym-1466571"></a>

## FGDKRuntimeModule::UnregisterGameInviteReceivedDelegate

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1171 · function

```
void FGDKRuntimeModule::UnregisterGameInviteReceivedDelegate(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnGameInviteReceivedDelegate.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает OnGameInviteReceivedDelegate.Remove(DelegateHandle)
```

<a id="sym-1466572"></a>

## FGDKRuntimeModule::Internal_InitForPIE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1178 · function

```
void FGDKRuntimeModule::Internal_InitForPIE()
```

AST · строки 1178–1182

```
1180 Вызывает Init()
1181 Вызывает OnInitForPIEDelegate.Broadcast()
```

<a id="sym-1466573"></a>

## FGDKRuntimeModule::Internal_TeardownForPIE

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1183 · function

```
void FGDKRuntimeModule::Internal_TeardownForPIE()
```

AST · строки 1183–1187

```
1185 Вызывает OnTeardownForPIEDelegate.Broadcast()
1186 Вызывает Teardown()
```

<a id="sym-1466574"></a>

## LexToString

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1192 · function

```
FString LexToString(const FGDKUserHandle & UserHandle)
```

AST · строки 1192–1207

```
1194 Если (!UserHandle.IsValid())
1196   Возвращает TEXT("<null user>")
1199 Объявляет — FString Result = IGDKRuntimeModule::Get().GetGamertag(UserHandle);
1201 Если (Result.IsEmpty())
1203   Записывает в Result значение FString(TEXT("<invalid user>"))
1206 Возвращает Result
```

<a id="sym-1466575"></a>

## LexToString

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1211 · function

```
FString LexToString(const XUserLocalId & UserId)
```

AST · строки 1211–1225

```
1213 Объявляет — FString Result;
1214 Объявляет — FGDKUserHandle UserHandle;
1215 Если (SUCCEEDED(XUserFindUserByLocalId(UserId, UserHandle.GetInitReference())))
1217   Записывает в Result значение LexToString(UserHandle)
1219 Иначе
1221   Записывает в Result значение FString::Printf( TEXT("<invalid id: %llx>"), UserId.value )
1224 Возвращает Result
```

<a id="sym-1466576"></a>

## LexToString

Source/Runtime/Microsoft/GDKRuntime/Private/GDKRuntimeModule.cpp, строка 1228 · function

```
const TCHAR * LexToString(XNetworkingConnectivityLevelHint Value)
```

AST · строки 1228–1241

```
1230 Выбор ветви — switch (Value)
1232   Ветка XNetworkingConnectivityLevelHint::None
1232     Возвращает TEXT("None")
1233   Ветка XNetworkingConnectivityLevelHint::ConstrainedInternetAccess
1233     Возвращает TEXT("ConstrainedInternetAccess")
1234   Ветка XNetworkingConnectivityLevelHint::InternetAccess
1234     Возвращает TEXT("InternetAccess")
1235   Ветка XNetworkingConnectivityLevelHint::LocalAccess
1235     Возвращает TEXT("LocalAccess")
1236   Ветка XNetworkingConnectivityLevelHint::Unknown
1236     Возвращает TEXT("Unknown")
1239 Вызывает checkNoEntry()
1240 Возвращает TEXT("Invalid")
```

<a id="sym-1466577"></a>

## FGDKAsyncBlock::FGDKAsyncBlock

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 14 · function

```
FGDKAsyncBlock::FGDKAsyncBlock(void * InUserData,FGDKAsyncBlockDelegate InDelegate,XTaskQueueHandle TaskQueue)
```

AST · строки 14–34

```
15 Инициализирует — : UserData(InUserData) , Delegate(MoveTemp(InDelegate))
19 Записывает в AsyncBlock значение XAsyncBlock{ 0 }
22 Записывает в AsyncBlock.queue значение TaskQueue ? TaskQueue : FGDKAsyncTaskQueue::GetGenericQueue()
23 Записывает в AsyncBlock.context значение this
26 Если (Delegate)
28   Записывает в AsyncBlock.callback значение [](XAsyncBlock* InnerBlock) { // get our wrapper object ((FGDKAsyncBlock*)InnerBlock->context)->DelegateWrapper(); }
```

<a id="sym-1466578"></a>

## FGDKAsyncBlock::FGDKAsyncBlock::__anona58488020102

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 29 · function

```
FGDKAsyncBlock::FGDKAsyncBlock::__anona58488020102(XAsyncBlock* InnerBlock)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — []
31 Вызывает ((FGDKAsyncBlock*)InnerBlock->context)->DelegateWrapper()
```

<a id="sym-1466579"></a>

## FGDKAsyncBlock::~FGDKAsyncBlock

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 38 · function

```
FGDKAsyncBlock::~FGDKAsyncBlock()
```

AST · строки 38–45

```
40 Если (XAsyncGetStatus(&AsyncBlock, false) == E_PENDING)
42   Вызывает UE_LOGF(LogGDK, Warning, "[FGDKAsyncBlock::~FGDKAsyncBlock] AsyncBlock still pending for task. Cancelling and firing callback.")
43   Вызывает XAsyncCancel(&AsyncBlock)
```

<a id="sym-1466580"></a>

## FGDKAsyncBlock::DelegateWrapper

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 47 · function

```
void FGDKAsyncBlock::DelegateWrapper()
```

AST · строки 47–54

```
50 Если (Delegate)
52   Вызывает Delegate(this)
```

<a id="sym-1466581"></a>

## FGDKAsyncBlock::GetInnerBlockForGDKAPI

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 56 · function

```
XAsyncBlock * FGDKAsyncBlock::GetInnerBlockForGDKAPI()
```

Применяет унарный оператор & к AsyncBlock и возвращает результат.

AST · строки 56–59

```
58 Возвращает &AsyncBlock
```

<a id="sym-1466582"></a>

## FGDKAsyncBlock::GetUserData

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 61 · function

```
void * FGDKAsyncBlock::GetUserData()
```

AST · строки 61–64

```
63 Возвращает UserData
```

<a id="sym-1466583"></a>

## FGDKAsyncBlock::GetStatus

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 66 · function

```
HRESULT FGDKAsyncBlock::GetStatus()
```

Возвращает результат XAsyncGetStatus с аргументами &AsyncBlock, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает XAsyncGetStatus(&AsyncBlock, false)
```

<a id="sym-1466584"></a>

## FThreadPoolTaskQueue::FThreadPoolTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 78 · function

```
FThreadPoolTaskQueue::FThreadPoolTaskQueue()
```

AST · строки 78–87

```
79 Инициализирует — : FGDKAsyncTaskQueue(XTaskQueueDispatchMode::ThreadPool, XTaskQueueDispatchMode::Manual)
82 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float) { XTaskQueueDispatch(Queue, XTaskQueuePort::Completion, 0); return true; }))
```

<a id="sym-1466585"></a>

## FThreadPoolTaskQueue::FThreadPoolTaskQueue::__anona58488020202

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 83 · function

```
FThreadPoolTaskQueue::FThreadPoolTaskQueue::__anona58488020202(float)
```

Лямбда AST · строки 83–86

```
82 Захват лямбды — [this]
84 Вызывает XTaskQueueDispatch(Queue, XTaskQueuePort::Completion, 0)
85 Возвращает true
```

<a id="sym-1466586"></a>

## FThreadPoolTaskQueue::~FThreadPoolTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 89 · function

```
FThreadPoolTaskQueue::~FThreadPoolTaskQueue()
```

AST · строки 89–92

```
91 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickHandle)
```

<a id="sym-1466587"></a>

## FThreadPoolSerialTaskQueue::FThreadPoolSerialTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 101 · function

```
FThreadPoolSerialTaskQueue::FThreadPoolSerialTaskQueue()
```

AST · строки 101–125

```
102 Инициализирует — : FGDKAsyncTaskQueue(XTaskQueueDispatchMode::Manual, XTaskQueueDispatchMode::Manual)
105 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float) { // Try to launch one completion task per frame as done in FThreadPoolSerialTaskQueue, if the game thread queue is empty we launch a work task in the thread pool. if (!XTaskQueueDispatch(Queue, XTaskQueuePort::Completion, 0)) { if (!WorkTasksPipe.HasWork()) { WorkTasksPipe.Launch( TEXT("GDK Dispatch queue bg task"), [this] { XTaskQueueDispatch(Queue, XTaskQueuePort::Work, 0); }, UE::Tasks::ETaskPriority::Normal ); } } return true; }))
```

<a id="sym-1466588"></a>

## FThreadPoolSerialTaskQueue::FThreadPoolSerialTaskQueue::__anona58488020302

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 106 · function

```
FThreadPoolSerialTaskQueue::FThreadPoolSerialTaskQueue::__anona58488020302(float)
```

Лямбда AST · строки 106–124

```
105 Захват лямбды — [this]
108 Если (!XTaskQueueDispatch(Queue, XTaskQueuePort::Completion, 0))
110   Если (!WorkTasksPipe.HasWork())
112     Вызывает WorkTasksPipe.Launch( TEXT("GDK Dispatch queue bg task"), [this] { XTaskQueueDispatch(Queue, XTaskQueuePort::Work, 0); }, UE::Tasks::ETaskPriority::Normal )
123 Возвращает true
```

<a id="sym-1466589"></a>

## FThreadPoolSerialTaskQueue::FThreadPoolSerialTaskQueue::__anona58488020302::__anona58488020402

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 115 · function

```
FThreadPoolSerialTaskQueue::FThreadPoolSerialTaskQueue::__anona58488020302::__anona58488020402
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Вызывает XTaskQueueDispatch(Queue, XTaskQueuePort::Work, 0)
```

<a id="sym-1466590"></a>

## FThreadPoolSerialTaskQueue::~FThreadPoolSerialTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 127 · function

```
FThreadPoolSerialTaskQueue::~FThreadPoolSerialTaskQueue()
```

AST · строки 127–130

```
129 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickHandle)
```

<a id="sym-1466591"></a>

## FBackgroundTaskQueue::FBackgroundTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 140 · function

```
FBackgroundTaskQueue::FBackgroundTaskQueue()
```

AST · строки 140–143

```
141 Инициализирует — : FGDKAsyncTaskQueue(XTaskQueueDispatchMode::ThreadPool, XTaskQueueDispatchMode::ThreadPool)
142 Пустое тело функции.
```

<a id="sym-1466592"></a>

## FGDKAsyncTaskQueue::PlatformInit

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 155 · function

```
void FGDKAsyncTaskQueue::PlatformInit()
```

Выполняет присваивание bIsTornDown из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в bIsTornDown значение false
```

<a id="sym-1466593"></a>

## FGDKAsyncTaskQueue::PlatformTeardown

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 160 · function

```
void FGDKAsyncTaskQueue::PlatformTeardown()
```

AST с фрагментами · строки 160–181

```
162 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
164 Вызывает check(!bIsTornDown)
165 Записывает в bIsTornDown значение true
168 Вызывает GThreadPoolTaskQueue.Reset()
169 Вызывает GThreadPoolSerialTaskQueue.Reset()
170 Вызывает GBackgroundTaskQueue.Reset()
173 Объявляет — XTaskQueueHandle SystemTaskQueue;
174 Если (XTaskQueueGetCurrentProcessTaskQueue(&SystemTaskQueue) && SystemTaskQueue != nullptr)
176   Вызывает XTaskQueueTerminate(SystemTaskQueue, true, nullptr, nullptr)
177   Вызывает XTaskQueueCloseHandle(SystemTaskQueue)
179 Вызывает CA_SUPPRESS(6387)
180 Вызывает XTaskQueueSetCurrentProcessTaskQueue(nullptr)
```

<a id="sym-1466594"></a>

## FGDKAsyncTaskQueue::GetGenericQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 183 · function

```
XTaskQueueHandle FGDKAsyncTaskQueue::GetGenericQueue()
```

AST · строки 183–193

```
185 Вызывает check(!bIsTornDown)
187 Если (!GThreadPoolTaskQueue.IsValid())
189   Записывает в GThreadPoolTaskQueue значение MakeUnique<FThreadPoolTaskQueue>()
192 Возвращает GThreadPoolTaskQueue->GetQueue()
```

<a id="sym-1466595"></a>

## FGDKAsyncTaskQueue::GetGenericSerialQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 195 · function

```
XTaskQueueHandle FGDKAsyncTaskQueue::GetGenericSerialQueue()
```

AST · строки 195–205

```
197 Вызывает check(!bIsTornDown)
199 Если (!GThreadPoolSerialTaskQueue.IsValid())
201   Записывает в GThreadPoolSerialTaskQueue значение MakeUnique<FThreadPoolSerialTaskQueue>()
204 Возвращает GThreadPoolSerialTaskQueue->GetQueue()
```

<a id="sym-1466596"></a>

## FGDKAsyncTaskQueue::GetBackgroundTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 207 · function

```
XTaskQueueHandle FGDKAsyncTaskQueue::GetBackgroundTaskQueue()
```

AST · строки 207–217

```
209 Вызывает check(!bIsTornDown)
211 Если (!GBackgroundTaskQueue.IsValid())
213   Записывает в GBackgroundTaskQueue значение MakeUnique<FBackgroundTaskQueue>()
216 Возвращает GBackgroundTaskQueue->GetQueue()
```

<a id="sym-1466597"></a>

## FGDKAsyncTaskQueue::FGDKAsyncTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 224 · function

```
FGDKAsyncTaskQueue::FGDKAsyncTaskQueue(XTaskQueueDispatchMode InWorkDispatchMode,XTaskQueueDispatchMode InCompletionDispatchMode)
```

AST · строки 224–232

```
225 Инициализирует — : WorkDispatchMode(InWorkDispatchMode) , CompletionDispatchMode(InCompletionDispatchMode)
228 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
230 Объявляет — HRESULT hResult = XTaskQueueCreate(WorkDispatchMode, CompletionDispatchMode, &Queue);
231 Вызывает checkf(SUCCEEDED(hResult), TEXT("XTaskQueueCreate failed: 0x%x"), hResult)
```

<a id="sym-1466598"></a>

## FGDKAsyncTaskQueue::~FGDKAsyncTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 234 · function

```
FGDKAsyncTaskQueue::~FGDKAsyncTaskQueue()
```

Передаёт управление CancelPendingTasksAndDestroyQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 234–237

```
236 Вызывает CancelPendingTasksAndDestroyQueue()
```

<a id="sym-1466599"></a>

## FGDKAsyncTaskQueue::CancelPendingTasksAndDestroyQueue

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 239 · function

```
void FGDKAsyncTaskQueue::CancelPendingTasksAndDestroyQueue()
```

AST · строки 239–274

```
241 Если (Queue != nullptr)
243   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
246   Объявляет — FEvent* QueueTerminated = FPlatformProcess::GetSynchEventFromPool(false);
247   Вызывает XTaskQueueTerminate(Queue, false, (void*)QueueTerminated, []( void* Context) { ((FEvent*)Context)->Trigger(); })
253   Тело цикла — do
256     Если (WorkDispatchMode == XTaskQueueDispatchMode::Manual)
258       Вызывает XTaskQueueDispatch(Queue, XTaskQueuePort::Work, INFINITE)
262     Если (CompletionDispatchMode == XTaskQueueDispatchMode::Manual)
264       Вызывает XTaskQueueDispatch(Queue, XTaskQueuePort::Completion, INFINITE)
253   Условие продолжения — (!QueueTerminated->Wait(0))
270   Вызывает FPlatformProcess::ReturnSynchEventToPool(QueueTerminated)
271   Вызывает XTaskQueueCloseHandle(Queue)
272   Записывает в Queue значение nullptr
```

<a id="sym-1466600"></a>

## FGDKAsyncTaskQueue::CancelPendingTasksAndDestroyQueue::__anona58488020502

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 248 · function

```
FGDKAsyncTaskQueue::CancelPendingTasksAndDestroyQueue::__anona58488020502( void* Context)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — []
249 Вызывает ((FEvent*)Context)->Trigger()
```

<a id="sym-1466601"></a>

## FGDKAsyncTaskQueue::BlockUntilComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 276 · function

```
HRESULT FGDKAsyncTaskQueue::BlockUntilComplete(XAsyncBlock & AsyncBlock) const
```

AST · строки 276–304

```
278 Вызывает check(Queue)
280 Объявляет — HRESULT hResult;
283 Цикл с условием — while ((hResult = XAsyncGetStatus(&AsyncBlock, false)) == E_PENDING)
285   Если (IsInGameThread())
287     Вызывает FPlatformMisc::PumpMessagesOutsideMainLoop()
291   Если (WorkDispatchMode == XTaskQueueDispatchMode::Manual)
293     Вызывает XTaskQueueDispatch(Queue, XTaskQueuePort::Work, 0)
297   Если (CompletionDispatchMode == XTaskQueueDispatchMode::Manual)
299     Вызывает XTaskQueueDispatch(Queue, XTaskQueuePort::Completion, 0)
303 Возвращает hResult
```

<a id="sym-1466602"></a>

## FGDKLocalTaskBlock::FGDKLocalTaskBlock

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 315 · function

```
FGDKLocalTaskBlock::FGDKLocalTaskBlock()
```

AST · строки 315–320

```
316 Инициализирует — : AsyncBlock(XAsyncBlock{ 0 }) , Queue(XTaskQueueDispatchMode::ThreadPool, XTaskQueueDispatchMode::Manual)
319 Записывает в AsyncBlock.queue значение Queue.GetQueue()
```

<a id="sym-1466603"></a>

## FGDKLocalTaskBlock::~FGDKLocalTaskBlock

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 322 · function

```
FGDKLocalTaskBlock::~FGDKLocalTaskBlock()
```

AST · строки 322–325

```
324 Вызывает check(XAsyncGetStatus(&AsyncBlock, false) != E_PENDING)
```

<a id="sym-1466604"></a>

## FGDKLocalTaskBlock::BlockUntilComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 327 · function

```
HRESULT FGDKLocalTaskBlock::BlockUntilComplete()
```

Возвращает результат Queue.BlockUntilComplete с аргументами AsyncBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает Queue.BlockUntilComplete(AsyncBlock)
```

<a id="sym-1466605"></a>

## FGDKLocalTaskBlock::GetStatus

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 332 · function

```
HRESULT FGDKLocalTaskBlock::GetStatus()
```

Возвращает результат XAsyncGetStatus с аргументами &AsyncBlock, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает XAsyncGetStatus(&AsyncBlock, false)
```

<a id="sym-1466606"></a>

## FGDKAsyncTaskMonitor::TryCancel

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 341 · function

```
bool FGDKAsyncTaskMonitor::TryCancel(bool bWait)
```

AST · строки 341–370

```
343 Объявляет — TSharedPtr<FGDKAsyncBlock> PinnedBlock = WeakBlock.Pin();
344 Если (PinnedBlock.IsValid())
346   Объявляет — XAsyncBlock* AsyncBlock = PinnedBlock->GetInnerBlockForGDKAPI();
347   Объявляет — HRESULT hResult = XAsyncGetStatus(AsyncBlock, false);
348   Если (hResult == E_PENDING)
350     Вызывает XAsyncCancel(AsyncBlock)
352     Если (bWait)
354       Цикл с условием — while (hResult == E_PENDING)
356         Если (IsInGameThread())
358           Вызывает FPlatformMisc::PumpMessagesOutsideMainLoop()
361         Записывает в hResult значение XAsyncGetStatus(AsyncBlock, false)
365     Возвращает true
369 Возвращает false
```

<a id="sym-1466607"></a>

## FGDKAsyncTaskMonitor::IsValid

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 372 · function

```
bool FGDKAsyncTaskMonitor::IsValid() const
```

AST · строки 372–375

```
374 Возвращает WeakBlock.IsValid() && WeakBlock.Pin().IsValid()
```

<a id="sym-1466608"></a>

## Internal_InitAsyncTaskMonitor

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 378 · function

```
void Internal_InitAsyncTaskMonitor(FGDKAsyncTaskMonitor & TaskMonitor,TSharedPtr<FGDKAsyncBlock> Block)
```

Выполняет присваивание TaskMonitor.WeakBlock из Block. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в TaskMonitor.WeakBlock значение Block
```

<a id="sym-1466609"></a>

## AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 387 · function

```
HRESULT AsyncGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction,XTaskQueueHandle TaskQueue)
```

AST · строки 387–391

```
389 Объявляет — FGDKAsyncTaskMonitor UnusedMonitor;
390 Возвращает AsyncGDKTask( UnusedMonitor, MoveTemp(InitFunction), MoveTemp(ResultFunction), TaskQueue )
```

<a id="sym-1466610"></a>

## AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 393 · function

```
HRESULT AsyncGDKTask(FGDKAsyncTaskMonitor & OutAsyncTaskMonitor,TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction,XTaskQueueHandle TaskQueue)
```

AST · строки 393–434

```
396 Если (InitFunction == nullptr)
398   Вызывает Internal_InitAsyncTaskMonitor( OutAsyncTaskMonitor, nullptr )
399   Возвращает ERROR_INVALID_PARAMETER
403 Операция — struct FContext { TSharedPtr<FGDKAsyncBlock> TaskBlock; }
407 Объявляет — FContext* Context = new FContext();
410 Объявляет — auto OnGDKTaskComplete = [ResultFunction]( FGDKAsyncBlock* TaskBlock ) { FContext* Context = (FContext*)TaskBlock->GetUserData(); check(TaskBlock == Context->TaskBlock.Get()); if (ResultFunction) { ResultFunction( *TaskBlock ); } delete Context; };
424 Записывает в Context->TaskBlock значение MakeShared<FGDKAsyncBlock>(Context, OnGDKTaskComplete, TaskQueue)
425 Вызывает Internal_InitAsyncTaskMonitor( OutAsyncTaskMonitor, Context->TaskBlock )
427 Объявляет — HRESULT hResult = InitFunction( Context->TaskBlock->GetInnerBlockForGDKAPI() );
428 Если (FAILED(hResult))
430   Операция — delete Context
433 Возвращает hResult
```

<a id="sym-1466611"></a>

## AsyncGDKTask::__anona58488020602

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 411 · function

```
AsyncGDKTask::__anona58488020602( FGDKAsyncBlock* TaskBlock )
```

Лямбда AST · строки 411–421

```
410 Захват лямбды — [ResultFunction]
412 Объявляет — FContext* Context = (FContext*)TaskBlock->GetUserData();
413 Вызывает check(TaskBlock == Context->TaskBlock.Get())
415 Если (ResultFunction)
417   Вызывает ResultFunction( *TaskBlock )
420 Операция — delete Context
```

<a id="sym-1466612"></a>

## LocalGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 438 · function

```
HRESULT LocalGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<HRESULT (XAsyncBlock *)> ResultFunction)
```

AST · строки 438–459

```
441 Если (InitFunction == nullptr)
443   Возвращает ERROR_INVALID_PARAMETER
447 Объявляет — FGDKLocalTaskBlock Block;
448 Объявляет — HRESULT hResult = InitFunction(Block);
449 Если (SUCCEEDED(hResult))
451   Записывает в hResult значение Block.BlockUntilComplete()
452   Если (SUCCEEDED(hResult) && ResultFunction)
454     Записывает в hResult значение ResultFunction(Block)
458 Возвращает hResult
```

<a id="sym-1466613"></a>

## GDKPrivate::FGDKTaskContext::FGDKTaskContext

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 468 · prototype

```
GDKPrivate::FGDKTaskContext::FGDKTaskContext()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466616)

<a id="sym-1466614"></a>

## GDKPrivate::FGDKTaskContext::Init

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 469 · prototype

```
void GDKPrivate::FGDKTaskContext::Init(TUniqueFunction<HRESULT (XAsyncBlock *)> InitFunction)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466618)

<a id="sym-1466615"></a>

## GDKPrivate::FGDKTaskContext::Complete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 470 · prototype

```
HRESULT GDKPrivate::FGDKTaskContext::Complete(TUniqueFunction<HRESULT (XAsyncBlock *)> ResultFunction)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466619)

<a id="sym-1466616"></a>

## GDKPrivate::FGDKTaskContext::FGDKTaskContext

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 478 · function

```
GDKPrivate::FGDKTaskContext::FGDKTaskContext()
```

AST · строки 478–491

```
479 Инициализирует — : AsyncCompleted(UE_SOURCE_LOCATION) , hResult(HRESULT_FROM_WIN32(ERROR_INVALID_FUNCTION))
483 Записывает в AsyncBlock значение MakeShared<FGDKAsyncBlock>( nullptr, [this]( FGDKAsyncBlock* TaskBlock ) { AsyncCompleted.Trigger(); }, FGDKAsyncTaskQueue::GetBackgroundTaskQueue() // always use background task queue: we know the completion callback just sets the trigger, so no need to manage that from the gamethread )
```

<a id="sym-1466617"></a>

## GDKPrivate::FGDKTaskContext::FGDKTaskContext::__anona58488020702

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 486 · function

```
GDKPrivate::FGDKTaskContext::FGDKTaskContext::__anona58488020702( FGDKAsyncBlock* TaskBlock )
```

Лямбда AST · строки 486–488

```
485 Захват лямбды — [this]
487 Вызывает AsyncCompleted.Trigger()
```

<a id="sym-1466618"></a>

## GDKPrivate::FGDKTaskContext::Init

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 493 · function

```
void GDKPrivate::FGDKTaskContext::Init(TUniqueFunction<HRESULT (XAsyncBlock *)> InitFunction)
```

AST · строки 493–501

```
496 Записывает в hResult значение InitFunction(AsyncBlock->GetInnerBlockForGDKAPI())
497 Если (FAILED(hResult))
499   Вызывает AsyncCompleted.Trigger()
```

<a id="sym-1466619"></a>

## GDKPrivate::FGDKTaskContext::Complete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 503 · function

```
HRESULT GDKPrivate::FGDKTaskContext::Complete(TUniqueFunction<HRESULT (XAsyncBlock *)> ResultFunction)
```

AST · строки 503–511

```
506 Если (SUCCEEDED(hResult) && ResultFunction)
508   Записывает в hResult значение ResultFunction(AsyncBlock->GetInnerBlockForGDKAPI())
510 Возвращает hResult
```

<a id="sym-1466620"></a>

## LaunchGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 515 · function

```
FGDKTask LaunchGDKTask(const TCHAR * DebugName,TUniqueFunction<HRESULT (XAsyncBlock *)> InitFunction,TUniqueFunction<HRESULT (XAsyncBlock *)> ResultFunction,UE::Tasks::ETaskPriority Priority)
```

AST · строки 515–519

```
517 Объявляет — FGDKAsyncTaskMonitor UnusedMonitor;
518 Возвращает LaunchGDKTask( DebugName, UnusedMonitor, MoveTemp(InitFunction), MoveTemp(ResultFunction), Priority )
```

<a id="sym-1466621"></a>

## LaunchGDKTask

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 521 · function

```
FGDKTask LaunchGDKTask(const TCHAR * DebugName,FGDKAsyncTaskMonitor & OutAsyncTaskMonitor,TUniqueFunction<HRESULT (XAsyncBlock *)> InitFunction,TUniqueFunction<HRESULT (XAsyncBlock *)> ResultFunction,UE::Tasks::ETaskPriority Priority)
```

AST · строки 521–538

```
523 Объявляет — TUniquePtr<GDKPrivate::FGDKTaskContext> Context = MakeUnique<GDKPrivate::FGDKTaskContext>();
524 Вызывает Internal_InitAsyncTaskMonitor(OutAsyncTaskMonitor, Context->AsyncBlock)
527 Вызывает Context->Init(MoveTemp(InitFunction))
530 Возвращает Launch(DebugName, [Context = MoveTemp(Context), ResultFunction = MoveTemp(ResultFunction)]() mutable { return Context->Complete(MoveTemp(ResultFunction)); }, Context->AsyncCompleted, Priority )
```

<a id="sym-1466622"></a>

## LaunchGDKTask::__anona58488020802

Source/Runtime/Microsoft/GDKRuntime/Private/GDKTaskQueueHelpers.cpp, строка 532 · function

```
LaunchGDKTask::__anona58488020802()
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [Context = MoveTemp(Context), ResultFunction = MoveTemp(ResultFunction)]
533 Возвращает Context->Complete(MoveTemp(ResultFunction))
```

<a id="sym-1466623"></a>

## FGDKScopedNotTimeSensitive::FGDKScopedNotTimeSensitive

Source/Runtime/Microsoft/GDKRuntime/Private/GDKThreadCheck.cpp, строка 14 · function

```
FGDKScopedNotTimeSensitive::FGDKScopedNotTimeSensitive()
```

AST · строки 14–18

```
16 Записывает в bWasTimeSensitive значение XThreadIsTimeSensitive()
17 Вызывает XThreadSetTimeSensitive(false)
```

<a id="sym-1466624"></a>

## FGDKScopedNotTimeSensitive::~FGDKScopedNotTimeSensitive

Source/Runtime/Microsoft/GDKRuntime/Private/GDKThreadCheck.cpp, строка 20 · function

```
FGDKScopedNotTimeSensitive::~FGDKScopedNotTimeSensitive()
```

Передаёт управление XThreadSetTimeSensitive с аргументами bWasTimeSensitive. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает XThreadSetTimeSensitive(bWasTimeSensitive)
```

<a id="sym-1466625"></a>

## IsGDKTimeSensitiveThreadCheckEnabled

Source/Runtime/Microsoft/GDKRuntime/Private/GDKThreadCheck.cpp, строка 27 · function

```
bool IsGDKTimeSensitiveThreadCheckEnabled()
```

AST · строки 27–37

```
29 Ветка препроцессора — #if WITH_GDK_THREAD_CHECK_ALWAYS
30   Возвращает true
32   Ветка препроцессора — #else
33     Объявляет — static bool bTimeSensitiveThreadCheck = FParse::Param(FCommandLine::Get(), TEXT("TimeSensitiveThreadCheck"));
34     Возвращает bTimeSensitiveThreadCheck
```

<a id="sym-1466626"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 24 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogGDKUserManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1466627"></a>

## FGDKUserManager::FGDKUserManager

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 39 · function

```
FGDKUserManager::FGDKUserManager()
```

AST · строки 39–59

```
42 Объявляет — uint32_t MaxUsers = 0;
43 Объявляет — HRESULT Result = XUserGetMaxUsers(&MaxUsers);
44 Вызывает UE_CLOGF(FAILED(Result), LogGDKUserManager, Warning, "FGDKUserManager::Init - XUserGetMaxUsers - Error: (0x%0.8X).", Result)
45 Вызывает Seats.AddDefaulted(MaxUsers + 1)
49 Объявляет — auto UserChangeFn = [](void* Context, XUserLocalId UserLocalId, XUserChangeEvent Event) { ((FGDKUserManager*)Context)->OnUserChange(UserLocalId, Event); };
53 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
54 Вызывает XUserRegisterForChangeEvent(FGDKAsyncTaskQueue::GetGenericQueue(), this, UserChangeFn, &UserChangeCallbackToken)
57 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FGDKUserManager::OnApplicationWillEnterBackground)
58 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FGDKUserManager::OnApplicationHasEnteredForeground)
```

<a id="sym-1466628"></a>

## FGDKUserManager::FGDKUserManager::__anonf8ba0a510102

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 50 · function

```
FGDKUserManager::FGDKUserManager::__anonf8ba0a510102(void* Context, XUserLocalId UserLocalId, XUserChangeEvent Event)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Вызывает ((FGDKUserManager*)Context)->OnUserChange(UserLocalId, Event)
```

<a id="sym-1466629"></a>

## FGDKUserManager::~FGDKUserManager

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 63 · function

```
FGDKUserManager::~FGDKUserManager()
```

AST · строки 63–76

```
65 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
67 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
68 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
70 Вызывает XUserUnregisterForChangeEvent(UserChangeCallbackToken, true)
73 Объявляет — FScopeLock Lock(&StateLock);
74 Вызывает Seats.Reset()
```

<a id="sym-1466630"></a>

## FGDKUserManager::HasDefaultUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 80 · function

```
bool FGDKUserManager::HasDefaultUser() const
```

AST · строки 80–84

```
83 Возвращает Seats[0].PairedUserHandle.IsValid()
```

<a id="sym-1466631"></a>

## FGDKUserManager::PickUserAsync

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 86 · function

```
void FGDKUserManager::PickUserAsync(XUserAddOptions Options,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

AST · строки 86–108

```
88 Объявляет — HRESULT hResult = AsyncGDKTask( [Options](XAsyncBlock* Block) { HRESULT hResult = XUserAddAsync(Options, Block); UE_CLOGF(FAILED(hResult), LogGDKUserManager, Warning, "XUserAddAsync failed: 0x%0.8X", hResult); return hResult; }, [this, Options, OnPickUserCompleteDelegate] (XAsyncBlock* Block) { FGDKUserHandle User; HRESULT hResult = XUserAddResult(Block, User.GetInitReference()); UE_CLOGF(FAILED(hResult) && (hResult != E_ACCESSDENIED), LogGDKUserManager, Warning, "XUserAddResult failed: 0x%0.8X", hResult); HandleXUserAddComplete(Options, hResult, User, OnPickUserCompleteDelegate); } );
104 Если (FAILED(hResult))
106   Вызывает PickUserAsyncComplete(hResult, FGDKUserHandle(), OnPickUserCompleteDelegate)
```

<a id="sym-1466632"></a>

## FGDKUserManager::PickUserAsync::__anonf8ba0a510202

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 90 · function

```
FGDKUserManager::PickUserAsync::__anonf8ba0a510202(XAsyncBlock* Block)
```

Лямбда AST · строки 90–94

```
89 Захват лямбды — [Options]
91 Объявляет — HRESULT hResult = XUserAddAsync(Options, Block);
92 Вызывает UE_CLOGF(FAILED(hResult), LogGDKUserManager, Warning, "XUserAddAsync failed: 0x%0.8X", hResult)
93 Возвращает hResult
```

<a id="sym-1466633"></a>

## FGDKUserManager::PickUserAsync::__anonf8ba0a510302

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 96 · function

```
FGDKUserManager::PickUserAsync::__anonf8ba0a510302(XAsyncBlock* Block)
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — [this, Options, OnPickUserCompleteDelegate]
97 Объявляет — FGDKUserHandle User;
98 Объявляет — HRESULT hResult = XUserAddResult(Block, User.GetInitReference());
99 Вызывает UE_CLOGF(FAILED(hResult) && (hResult != E_ACCESSDENIED), LogGDKUserManager, Warning, "XUserAddResult failed: 0x%0.8X", hResult)
100 Вызывает HandleXUserAddComplete(Options, hResult, User, OnPickUserCompleteDelegate)
```

<a id="sym-1466634"></a>

## FGDKUserManager::HandleXUserAddComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 110 · function

```
void FGDKUserManager::HandleXUserAddComplete(XUserAddOptions Options,HRESULT hResult,FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

AST · строки 110–132

```
112 Если (hResult == E_ACCESSDENIED)
114   Вызывает PickUserAsync(Options, OnPickUserCompleteDelegate)
115   Завершает вызов без значения
118 Если (SUCCEEDED(hResult))
120   Объявляет — uint64 UserId;
121   Записывает в hResult значение XUserGetId(User, &UserId)
122   Вызывает UE_CLOGF(FAILED(hResult), LogGDKUserManager, Warning, "XUserGetId failed: 0x%0.8X", hResult)
125 Если (hResult == E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED && !FApp::IsUnattended())
127   Вызывает ResolveUserIssueWithUiAsync(User, OnPickUserCompleteDelegate)
128   Завершает вызов без значения
131 Вызывает PickUserAsyncComplete(hResult, User, OnPickUserCompleteDelegate)
```

<a id="sym-1466635"></a>

## FGDKUserManager::ResolveUserIssueWithUiAsync

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 134 · function

```
void FGDKUserManager::ResolveUserIssueWithUiAsync(FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

AST · строки 134–155

```
136 Объявляет — HRESULT hResult = AsyncGDKTask( [User](XAsyncBlock* Block) { HRESULT hResult = XUserResolveIssueWithUiAsync(User, nullptr, Block); UE_CLOGF(FAILED(hResult), LogGDKUserManager, Warning, "XUserResolveIssueWithUiAsync failed: 0x%0.8X", hResult); return hResult; }, [this, OnPickUserCompleteDelegate, User] (XAsyncBlock* Block) { HRESULT hResult = XUserResolveIssueWithUiResult(Block); UE_CLOGF(FAILED(hResult) && (hResult != E_ACCESSDENIED), LogGDKUserManager, Warning, "XUserResolveIssueWithUiResult failed: 0x%0.8X", hResult); HandleResolveUserIssueWithUiComplete(hResult, User, OnPickUserCompleteDelegate); } );
151 Если (FAILED(hResult))
153   Вызывает PickUserAsyncComplete(hResult, User, OnPickUserCompleteDelegate)
```

<a id="sym-1466636"></a>

## FGDKUserManager::ResolveUserIssueWithUiAsync::__anonf8ba0a510402

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 138 · function

```
FGDKUserManager::ResolveUserIssueWithUiAsync::__anonf8ba0a510402(XAsyncBlock* Block)
```

Лямбда AST · строки 138–142

```
137 Захват лямбды — [User]
139 Объявляет — HRESULT hResult = XUserResolveIssueWithUiAsync(User, nullptr, Block);
140 Вызывает UE_CLOGF(FAILED(hResult), LogGDKUserManager, Warning, "XUserResolveIssueWithUiAsync failed: 0x%0.8X", hResult)
141 Возвращает hResult
```

<a id="sym-1466637"></a>

## FGDKUserManager::ResolveUserIssueWithUiAsync::__anonf8ba0a510502

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 144 · function

```
FGDKUserManager::ResolveUserIssueWithUiAsync::__anonf8ba0a510502(XAsyncBlock* Block)
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [this, OnPickUserCompleteDelegate, User]
145 Объявляет — HRESULT hResult = XUserResolveIssueWithUiResult(Block);
146 Вызывает UE_CLOGF(FAILED(hResult) && (hResult != E_ACCESSDENIED), LogGDKUserManager, Warning, "XUserResolveIssueWithUiResult failed: 0x%0.8X", hResult)
147 Вызывает HandleResolveUserIssueWithUiComplete(hResult, User, OnPickUserCompleteDelegate)
```

<a id="sym-1466638"></a>

## FGDKUserManager::HandleResolveUserIssueWithUiComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 157 · function

```
void FGDKUserManager::HandleResolveUserIssueWithUiComplete(HRESULT hResult,FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

AST · строки 157–166

```
159 Если (hResult == E_ACCESSDENIED)
161   Вызывает ResolveUserIssueWithUiAsync(User, OnPickUserCompleteDelegate)
162   Завершает вызов без значения
165 Вызывает PickUserAsyncComplete(hResult, User, OnPickUserCompleteDelegate)
```

<a id="sym-1466639"></a>

## FGDKUserManager::PickUserAsyncComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 168 · function

```
void FGDKUserManager::PickUserAsyncComplete(HRESULT hResult,FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

AST · строки 168–189

```
170 Если (User.IsValid() && GetCurrentSeatForUser(User) == INDEX_NONE)
172   Объявляет — XUserLocalId UserLocalId;
173   Если (SUCCEEDED(XUserGetLocalId(User, &UserLocalId)))
175     Объявляет — FScopeLock Lock(&StateLock);
176     Вызывает SignedOutXUserLocalIds.Remove(UserLocalId.value)
179   Вызывает AutoDebugDump(TEXT("Before (via PickUser Callback)"), EDebugDumpType::BeforeStateChange)
181   Объявляет — int32 SeatIndex = FindSeatForUser(User);
182   Вызывает check(SeatIndex != INDEX_NONE)
184   Вызывает UE_LOGF(LogGDKUserManager, Log, "New user %ls[%d] signed in via callback", *LexToString(User), SeatIndex)
185   Вызывает AutoDebugDump(TEXT("After (via PickUser Callback)"), EDebugDumpType::AfterStateChange)
188 Вызывает OnPickUserCompleteDelegate.ExecuteIfBound(hResult, User)
```

<a id="sym-1466640"></a>

## FGDKUserManager::AddDefaultUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 191 · function

```
void FGDKUserManager::AddDefaultUser()
```

AST · строки 191–237

```
194 Объявляет — FGDKUserHandle User;
195 Объявляет — HRESULT hResult = LocalGDKTask( [&User]( XAsyncBlock* Block ) { return XUserAddAsync( XUserAddOptions::AddDefaultUserSilently, Block ); }, [&User]( XAsyncBlock* Block ) { return XUserAddResult(Block, User.GetInitReference()); } );
207 Если (SUCCEEDED(hResult))
209   Объявляет — uint64 UserId;
210   Записывает в hResult значение XUserGetId(User, &UserId)
211   Вызывает UE_CLOGF(FAILED(hResult), LogGDKUserManager, Warning, "Failed to get xuid for default user")
215 Если (SUCCEEDED(hResult))
217   Вызывает ensure(FindSeatForUser(User) != INDEX_NONE)
219 Иначе
219   Если (hResult == E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED && !FApp::IsUnattended())
222     Вызывает ResolveUserIssueWithUiAsync(User, FGDKPickUserCompleteDelegate::CreateLambda([this] (HRESULT hResult, FGDKUserHandle User) { ensure(FindSeatForUser(User) != INDEX_NONE); } ))
229   Иначе
232     Вызывает UE_LOGF(LogGDKUserManager, Warning, "Failed to add default user. Error 0x%X", hResult)
233     Вызывает UE_CLOGF((hResult == E_GAMEUSER_NO_DEFAULT_USER), LogGDKUserManager, Warning, "No default user.")
234     Вызывает UE_CLOGF((hResult == E_GAMEUSER_NO_PACKAGE_IDENTITY), LogGDKUserManager, Warning, "No package identity")
235     Вызывает UE_CLOGF((hResult == E_GAMEUSER_RESOLVE_USER_ISSUE_REQUIRED), LogGDKUserManager, Warning, "Not allowed to display user resolve UI." )
```

<a id="sym-1466641"></a>

## FGDKUserManager::AddDefaultUser::__anonf8ba0a510602

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 197 · function

```
FGDKUserManager::AddDefaultUser::__anonf8ba0a510602( XAsyncBlock* Block )
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [&User]
198 Возвращает XUserAddAsync( XUserAddOptions::AddDefaultUserSilently, Block )
```

<a id="sym-1466642"></a>

## FGDKUserManager::AddDefaultUser::__anonf8ba0a510702

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 201 · function

```
FGDKUserManager::AddDefaultUser::__anonf8ba0a510702( XAsyncBlock* Block )
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [&User]
202 Возвращает XUserAddResult(Block, User.GetInitReference())
```

<a id="sym-1466643"></a>

## FGDKUserManager::AddDefaultUser::__anonf8ba0a510802

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 224 · function

```
FGDKUserManager::AddDefaultUser::__anonf8ba0a510802(HRESULT hResult, FGDKUserHandle User)
```

Лямбда AST · строки 224–226

```
222 Захват лямбды — [this]
225 Вызывает ensure(FindSeatForUser(User) != INDEX_NONE)
```

<a id="sym-1466644"></a>

## FGDKUserManager::GetUserHandleByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 243 · function

```
FGDKUserHandle FGDKUserManager::GetUserHandleByPlatformId(FPlatformUserId PlatformUserId) const
```

AST · строки 243–252

```
245 Объявляет — int32 SeatIndex = PlatformUserId;
246 Если (!Seats.IsValidIndex(SeatIndex))
248   Возвращает FGDKUserHandle()
251 Возвращает Seats[SeatIndex].PairedUserHandle
```

<a id="sym-1466645"></a>

## FGDKUserManager::GetPlatformIdForSeat

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 255 · function

```
FPlatformUserId FGDKUserManager::GetPlatformIdForSeat(int32 SeatIndex) const
```

AST · строки 255–263

```
257 Если (Seats.IsValidIndex(SeatIndex))
259   Возвращает FPlatformMisc::GetPlatformUserForUserIndex(SeatIndex)
262 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-1466646"></a>

## FGDKUserManager::GetUserHandleByXUserId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 266 · function

```
FGDKUserHandle FGDKUserManager::GetUserHandleByXUserId(uint64 XUserId) const
```

AST · строки 266–273

```
268 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
270 Объявляет — FGDKUserHandle UserHandle;
271 Вызывает XUserFindUserById(XUserId, UserHandle.GetInitReference())
272 Возвращает UserHandle
```

<a id="sym-1466647"></a>

## FGDKUserManager::GetXUserIdByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 276 · function

```
TOptional<uint64> FGDKUserManager::GetXUserIdByPlatformId(FPlatformUserId PlatformUserId) const
```

AST · строки 276–292

```
278 Объявляет — FGDKUserHandle UserHandle = GetUserHandleByPlatformId(PlatformUserId);
280 Объявляет — TOptional<uint64> Result;
282 Если (UserHandle.IsValid())
284   Объявляет — uint64 Xuid;
285   Если (SUCCEEDED(XUserGetId(UserHandle, &Xuid)))
287     Записывает в Result значение Xuid
291 Возвращает Result
```

<a id="sym-1466648"></a>

## FGDKUserManager::GetPlatformIdByUserHandle

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 295 · function

```
FPlatformUserId FGDKUserManager::GetPlatformIdByUserHandle(const FGDKUserHandle & UserHandle)
```

AST · строки 295–298

```
297 Возвращает GetPlatformIdForSeat(FindSeatForUser(UserHandle))
```

<a id="sym-1466649"></a>

## FGDKUserManager::FindSeatForUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 302 · function

```
int32 FGDKUserManager::FindSeatForUser(const FGDKUserHandle & Handle)
```

AST · строки 302–335

```
304 Объявляет — FScopeLock Lock(&StateLock);
306 Если (!Handle.IsValid())
308   Возвращает INDEX_NONE
311 Объявляет — int32 SeatIndex = GetCurrentSeatForUser(Handle);
312 Если (SeatIndex == INDEX_NONE)
314   Объявляет — XUserLocalId UserLocalId;
315   Если (SUCCEEDED(XUserGetLocalId(Handle, &UserLocalId)) && SignedOutXUserLocalIds.Contains(UserLocalId.value))
317     Вызывает UE_LOGF(LogGDKUserManager, Log, "Will not assign seat to signed-out user %ls", *LexToString(Handle) )
318     Возвращает INDEX_NONE
321   Вызывает AutoDebugDump(TEXT("Before AssignSeatForUser"), EDebugDumpType::BeforeStateChange)
324   Записывает в SeatIndex значение FindEmptySeat()
325   Вызывает check(SeatIndex != INDEX_NONE)
326   Записывает в Seats[SeatIndex].PairedUserHandle значение Handle
328   Вызывает UE_LOGF(LogGDKUserManager, Log, "Assigning user %ls to seat %d", *LexToString(Handle), SeatIndex)
329   Вызывает AutoDebugDump(TEXT("After AssignSeatForUser"), EDebugDumpType::AfterStateChange)
331   Вызывает BroadcastUserAddedOnGameThread(SeatIndex)
334 Возвращает SeatIndex
```

<a id="sym-1466650"></a>

## FGDKUserManager::GetCurrentSeatForUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 339 · function

```
int32 FGDKUserManager::GetCurrentSeatForUser(const FGDKUserHandle & Handle) const
```

AST · строки 339–350

```
341 Если (!Handle.IsValid())
343   Возвращает INDEX_NONE
346 Возвращает Seats.IndexOfByPredicate([Handle](const FSeat& Seat) { return (Seat.PairedUserHandle.IsValid() && Handle == Seat.PairedUserHandle); })
```

<a id="sym-1466651"></a>

## FGDKUserManager::GetCurrentSeatForUser::__anonf8ba0a510902

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 347 · function

```
FGDKUserManager::GetCurrentSeatForUser::__anonf8ba0a510902(const FSeat& Seat)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — [Handle]
348 Возвращает (Seat.PairedUserHandle.IsValid() && Handle == Seat.PairedUserHandle)
```

<a id="sym-1466652"></a>

## FGDKUserManager::FindEmptySeat

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 354 · function

```
int32 FGDKUserManager::FindEmptySeat() const
```

AST · строки 354–367

```
356 Цикл — for( int SeatIndex = 0; SeatIndex < Seats.Num(); SeatIndex++ )
358   Если (Seats[SeatIndex].PairedUserHandle.IsValid())
360     Переходит к следующей итерации — continue;
363   Возвращает SeatIndex
366 Возвращает INDEX_NONE
```

<a id="sym-1466653"></a>

## FGDKUserManager::GetAllUserHandles

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 370 · function

```
TArray<FGDKUserHandle> FGDKUserManager::GetAllUserHandles() const
```

AST · строки 370–382

```
372 Объявляет — TArray<FGDKUserHandle> Result;
373 Цикл — for( int SeatIndex = 0; SeatIndex < Seats.Num(); SeatIndex++ )
375   Если (Seats[SeatIndex].PairedUserHandle.IsValid())
377     Вызывает Result.Add( Seats[SeatIndex].PairedUserHandle )
381 Возвращает MoveTemp(Result)
```

<a id="sym-1466654"></a>

## FGDKUserManager::WasUserRecentlySignedOut

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 385 · function

```
bool FGDKUserManager::WasUserRecentlySignedOut(XUserLocalId UserLocalId) const
```

Возвращает результат SignedOutXUserLocalIds.Contains с аргументами UserLocalId.value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает SignedOutXUserLocalIds.Contains(UserLocalId.value)
```

<a id="sym-1466655"></a>

## FGDKUserManager::OnUserChange

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 391 · function

```
void FGDKUserManager::OnUserChange(XUserLocalId UserLocalId,XUserChangeEvent Event)
```

AST · строки 391–416

```
393 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
395 Объявляет — FGDKUserHandle UserHandle;
396 Вызывает XUserFindUserByLocalId(UserLocalId, UserHandle.GetInitReference())
398 Если (Event == XUserChangeEvent::SignedInAgain )
402 Иначе
402   Если (Event == XUserChangeEvent::SigningOut)
405     Объявляет — FScopeLock Lock(&StateLock);
406     Вызывает SignedOutXUserLocalIds.Add(UserLocalId.value)
409     Объявляет — int32 SeatIndex = GetCurrentSeatForUser(UserHandle);
410     Если (SeatIndex != INDEX_NONE)
412       Вызывает UE_LOGF(LogGDKUserManager, Log, "User %ls[%d] signing out via callback", *LexToString(UserHandle), SeatIndex)
413       Вызывает RemoveUserOnGameThread(SeatIndex)
```

<a id="sym-1466656"></a>

## FGDKUserManager::BroadcastUserAddedOnGameThread

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 419 · function

```
void FGDKUserManager::BroadcastUserAddedOnGameThread(int32 SeatIndex)
```

AST · строки 419–436

```
421 Если (IsInGameThread())
424   Вызывает FCoreDelegates::OnUserLoginChangedEvent.Broadcast(true, GetPlatformIdForSeat(SeatIndex), SeatIndex)
425   Вызывает UE_CLOGF( GGDKUserAutoDebugDump != 0, LogGDKUserManager, Log, "\n**** FCoreDelegates::OnUserLoginChangedEvent - User %d Login ****\n", SeatIndex )
427 Иначе
430   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [SeatIndex, this]() { BroadcastUserAddedOnGameThread(SeatIndex); })
```

<a id="sym-1466657"></a>

## FGDKUserManager::BroadcastUserAddedOnGameThread::__anonf8ba0a510a02

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 431 · function

```
FGDKUserManager::BroadcastUserAddedOnGameThread::__anonf8ba0a510a02()
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [SeatIndex, this]
432 Вызывает BroadcastUserAddedOnGameThread(SeatIndex)
```

<a id="sym-1466658"></a>

## FGDKUserManager::RemoveUserOnGameThread

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 438 · function

```
void FGDKUserManager::RemoveUserOnGameThread(int32 SeatIndex)
```

AST · строки 438–464

```
440 Если (IsInGameThread())
443   Вызывает AutoDebugDump(TEXT("Before User Remove"), EDebugDumpType::BeforeStateChange)
444   Вызывает UE_LOGF(LogGDKUserManager, Log, "User %ls (%d) signed out", *LexToString(Seats[SeatIndex].PairedUserHandle), SeatIndex)
446   Вызывает FCoreDelegates::OnUserLoginChangedEvent.Broadcast(false, GetPlatformIdForSeat(SeatIndex), SeatIndex)
447   Вызывает UE_CLOGF( GGDKUserAutoDebugDump != 0, LogGDKUserManager, Log, "\n**** FCoreDelegates::OnUserLoginChangedEvent - User %d Logout ****\n", SeatIndex )
450   Объявляет — FScopeLock Lock(&StateLock);
451   Вызывает Seats[SeatIndex].PairedUserHandle.Clear()
454   Вызывает AutoDebugDump(TEXT("After User Remove"), EDebugDumpType::AfterStateChange)
456 Иначе
459   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [SeatIndex, this]() { RemoveUserOnGameThread(SeatIndex); })
```

<a id="sym-1466659"></a>

## FGDKUserManager::RemoveUserOnGameThread::__anonf8ba0a510b02

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 460 · function

```
FGDKUserManager::RemoveUserOnGameThread::__anonf8ba0a510b02()
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [SeatIndex, this]
461 Вызывает RemoveUserOnGameThread(SeatIndex)
```

<a id="sym-1466660"></a>

## FGDKUserManager::OnApplicationWillEnterBackground

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 467 · function

```
void FGDKUserManager::OnApplicationWillEnterBackground()
```

AST · строки 467–471

```
469 Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_FGDKUserManager_OnApplicationWillEnterBackground)
470 Вызывает AutoDebugDump(TEXT("OnApplicationWillEnterBackground"), EDebugDumpType::AfterStateChange)
```

<a id="sym-1466661"></a>

## FGDKUserManager::OnApplicationHasEnteredForeground

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 473 · function

```
void FGDKUserManager::OnApplicationHasEnteredForeground()
```

AST · строки 473–476

```
475 Вызывает AutoDebugDump(TEXT("OnApplicationHasEnteredForeground"), EDebugDumpType::AfterStateChange)
```

<a id="sym-1466662"></a>

## FGDKUserManager::DebugDump

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 481 · function

```
void FGDKUserManager::DebugDump(const TCHAR * BannerMessage,EDebugDumpType::Type Type) const
```

AST · строки 481–557

```
483 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
486 Вызывает UE_LOGF( LogGDKUserManager, Log, "*** GDK User Manager : %ls ***", BannerMessage ? BannerMessage : TEXT("") )
489 Объявляет — int EmptyRangeStart = INDEX_NONE;
490 Объявляет — auto WriteEmptyItems = [&EmptyRangeStart]( int SeatIndex ) { if (EmptyRangeStart != INDEX_NONE) { if (EmptyRangeStart == SeatIndex - 1) { UE_LOGF(LogGDKUserManager, Log, "\t\t%d - empty", EmptyRangeStart); } else { UE_LOGF(LogGDKUserManager, Log, "\t\t%d-%d : empty", EmptyRangeStart, SeatIndex - 1); } EmptyRangeStart = INDEX_NONE; } };
507 Цикл — for( int SeatIndex = 0; SeatIndex < Seats.Num(); SeatIndex++ )
509   Объявляет — const FSeat& Seat = Seats[SeatIndex];
510   Объявляет — bool bIsEmpty = !Seat.PairedUserHandle.IsValid();
512   Объявляет — bool bWasEmpty = (EmptyRangeStart != INDEX_NONE);
513   Если (bWasEmpty != bIsEmpty)
515     Если (bWasEmpty)
517       Вызывает WriteEmptyItems(SeatIndex)
519     Иначе
521       Записывает в EmptyRangeStart значение SeatIndex
524   Если (!bIsEmpty)
526     Вызывает UE_LOGF(LogGDKUserManager, Log, "\t\t%d : %ls", SeatIndex, *LexToString(Seat.PairedUserHandle))
529 Вызывает WriteEmptyItems(Seats.Num())
532 Цикл — for( int SeatIndex = 0; SeatIndex < Seats.Num(); SeatIndex++ )
534   Объявляет — const FSeat& Seat = Seats[SeatIndex];
535   Если (Seat.PairedUserHandle.IsValid())
537     Объявляет — XUserState State;
538     Объявляет — HRESULT Result = XUserGetState(Seat.PairedUserHandle, &State);
539     Если (SUCCEEDED(Result))
541       Вызывает UE_CLOGF(State != XUserState::SignedIn, LogGDKUserManager, Warning, "User in seat %d is not signed in (%d)", SeatIndex, EnumToUnderlyingType(State))
543     Иначе
543       Если (Result == E_GAMERUNTIME_SUSPENDED)
547       Иначе
549         Вызывает UE_LOGF(LogGDKUserManager, Warning, "Failed to get user state for user in seat %d : HR=0x%X", SeatIndex, Result )
555 Вызывает UE_LOGF( LogGDKUserManager, Log, "****************************************************\n" )
```

<a id="sym-1466663"></a>

## FGDKUserManager::DebugDump::__anonf8ba0a510c02

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 491 · function

```
FGDKUserManager::DebugDump::__anonf8ba0a510c02( int SeatIndex )
```

Лямбда AST · строки 491–504

```
490 Захват лямбды — [&EmptyRangeStart]
492 Если (EmptyRangeStart != INDEX_NONE)
494   Если (EmptyRangeStart == SeatIndex - 1)
496     Вызывает UE_LOGF(LogGDKUserManager, Log, "\t\t%d - empty", EmptyRangeStart)
498   Иначе
500     Вызывает UE_LOGF(LogGDKUserManager, Log, "\t\t%d-%d : empty", EmptyRangeStart, SeatIndex - 1)
502   Записывает в EmptyRangeStart значение INDEX_NONE
```

<a id="sym-1466664"></a>

## FGDKUserManager::DebugDump

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 559 · function

```
void FGDKUserManager::DebugDump() const
```

AST · строки 559–562

```
561 Вызывает DebugDump( TEXT("Debug Dump") )
```

<a id="sym-1466665"></a>

## FGDKUserManager::AutoDebugDump

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.cpp, строка 564 · function

```
void FGDKUserManager::AutoDebugDump(const TCHAR * BannerMessage,EDebugDumpType::Type Type)
```

AST · строки 564–572

```
566 Объявляет — bool bAfterStateChange = (Type & EDebugDumpType::AfterStateChange) != 0;
568 Если (GGDKUserAutoDebugDump && ( GGDKUserAutoDebugDump == 2 || bAfterStateChange ) )
570   Вызывает DebugDump(BannerMessage, Type )
```

<a id="sym-1466666"></a>

## FGDKUserManager::FGDKUserManager

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 25 · prototype

```
UE_API FGDKUserManager::FGDKUserManager()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466627)

<a id="sym-1466667"></a>

## FGDKUserManager::~FGDKUserManager

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 26 · prototype

```
UE_API FGDKUserManager::~FGDKUserManager()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466629)

<a id="sym-1466668"></a>

## FGDKUserManager::GetUserHandleByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 28 · prototype

```
UE_API FGDKUserHandle FGDKUserManager::GetUserHandleByPlatformId(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466644)

<a id="sym-1466669"></a>

## FGDKUserManager::GetUserHandleByXUserId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 29 · prototype

```
UE_API FGDKUserHandle FGDKUserManager::GetUserHandleByXUserId(uint64 XUserId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466646)

<a id="sym-1466670"></a>

## FGDKUserManager::GetPlatformIdByUserHandle

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 30 · prototype

```
UE_API FPlatformUserId FGDKUserManager::GetPlatformIdByUserHandle(const FGDKUserHandle & UserHandle)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466648)

<a id="sym-1466671"></a>

## FGDKUserManager::GetXUserIdByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 31 · prototype

```
UE_API TOptional<uint64> FGDKUserManager::GetXUserIdByPlatformId(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466647)

<a id="sym-1466672"></a>

## FGDKUserManager::GetAllUserHandles

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 32 · prototype

```
UE_API TArray<FGDKUserHandle> FGDKUserManager::GetAllUserHandles() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466653)

<a id="sym-1466673"></a>

## FGDKUserManager::WasUserRecentlySignedOut

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 33 · prototype

```
UE_API bool FGDKUserManager::WasUserRecentlySignedOut(XUserLocalId UserLocalId) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466654)

<a id="sym-1466674"></a>

## FGDKUserManager::FindEmptySeat

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 34 · prototype

```
UE_API int32 FGDKUserManager::FindEmptySeat() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466652)

<a id="sym-1466675"></a>

## FGDKUserManager::HasDefaultUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 35 · prototype

```
UE_API bool FGDKUserManager::HasDefaultUser() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466630)

<a id="sym-1466676"></a>

## FGDKUserManager::AddDefaultUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 36 · prototype

```
UE_API void FGDKUserManager::AddDefaultUser()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466640)

<a id="sym-1466677"></a>

## FGDKUserManager::PickUserAsync

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 37 · prototype

```
UE_API void FGDKUserManager::PickUserAsync(XUserAddOptions Options,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466631)

<a id="sym-1466678"></a>

## FGDKUserManager::DebugDump

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 39 · prototype

```
UE_API void FGDKUserManager::DebugDump() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466664)

<a id="sym-1466679"></a>

## FGDKUserManager::GetPlatformIdForSeat

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 43 · prototype

```
UE_API FPlatformUserId FGDKUserManager::GetPlatformIdForSeat(int32 SeatIndex) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466645)

Комментарий исходника

```
internal helper functions
```

<a id="sym-1466680"></a>

## FGDKUserManager::FindSeatForUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 44 · prototype

```
UE_API int32 FGDKUserManager::FindSeatForUser(const FGDKUserHandle & UserHandle)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466649)

<a id="sym-1466681"></a>

## FGDKUserManager::GetCurrentSeatForUser

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 45 · prototype

```
UE_API int32 FGDKUserManager::GetCurrentSeatForUser(const FGDKUserHandle & UserHandle) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466650)

<a id="sym-1466682"></a>

## FGDKUserManager::OnUserChange

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 49 · prototype

```
void FGDKUserManager::OnUserChange(XUserLocalId UserLocalId,XUserChangeEvent Event)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466655)

Комментарий исходника

```
callbacks
```

<a id="sym-1466683"></a>

## FGDKUserManager::OnApplicationWillEnterBackground

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 50 · prototype

```
void FGDKUserManager::OnApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466660)

<a id="sym-1466684"></a>

## FGDKUserManager::OnApplicationHasEnteredForeground

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 51 · prototype

```
void FGDKUserManager::OnApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466661)

<a id="sym-1466685"></a>

## FGDKUserManager::IsValid

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 54 · function

```
bool FGDKUserManager::IsValid(const XUserLocalId & UserLocalId)
```

Результат определяет оператор != для левого операнда UserLocalId.value и правого операнда 0.

AST · строки 54–54

```
54 Возвращает UserLocalId.value != 0
```

<a id="sym-1466686"></a>

## FGDKUserManager::HandleXUserAddComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 56 · prototype

```
void FGDKUserManager::HandleXUserAddComplete(XUserAddOptions Options,HRESULT hResult,FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466634)

<a id="sym-1466687"></a>

## FGDKUserManager::ResolveUserIssueWithUiAsync

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 57 · prototype

```
void FGDKUserManager::ResolveUserIssueWithUiAsync(FGDKUserHandle User,FGDKPickUserCompleteDelegate OnResolveUserIssueWithUiComplete)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466635)

<a id="sym-1466688"></a>

## FGDKUserManager::HandleResolveUserIssueWithUiComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 58 · prototype

```
void FGDKUserManager::HandleResolveUserIssueWithUiComplete(HRESULT hResult,FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466638)

<a id="sym-1466689"></a>

## FGDKUserManager::PickUserAsyncComplete

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 59 · prototype

```
void FGDKUserManager::PickUserAsyncComplete(HRESULT hResult,FGDKUserHandle User,FGDKPickUserCompleteDelegate OnPickUserCompleteDelegate)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466639)

<a id="sym-1466690"></a>

## FGDKUserManager::AutoDebugDump

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 67 · prototype

```
void FGDKUserManager::AutoDebugDump(const TCHAR * BannerMessage,EDebugDumpType::Type Type)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466665)

<a id="sym-1466691"></a>

## FGDKUserManager::DebugDump

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 68 · prototype

```
void FGDKUserManager::DebugDump(const TCHAR * BannerMessage,EDebugDumpType::Type Type=0) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466662)

<a id="sym-1466692"></a>

## FGDKUserManager::BroadcastUserAddedOnGameThread

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 70 · prototype

```
void FGDKUserManager::BroadcastUserAddedOnGameThread(int32 SeatIndex)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466656)

<a id="sym-1466693"></a>

## FGDKUserManager::RemoveUserOnGameThread

Source/Runtime/Microsoft/GDKRuntime/Private/GDKUserManager.h, строка 71 · prototype

```
void FGDKUserManager::RemoveUserOnGameThread(int32 SeatIndex)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466658)

<a id="sym-1466694"></a>

## GDKTests::FTestContext::FTestContext

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 21 · function

```
GDKTests::FTestContext::FTestContext(FAutomationTestBase * InTest)
```

AST · строки 21–21

```
21 Инициализирует — : Test(InTest)
21 Пустое тело функции.
```

<a id="sym-1466695"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 26 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FGDKTestCmd_Wait,float,Duration)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-1466696"></a>

## GDKTests::FGDKTestCmd_Wait::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 27 · function

```
bool GDKTests::FGDKTestCmd_Wait::Update()
```

AST · строки 27–35

```
29 Объявляет — const double NewTime = FPlatformTime::Seconds();
30 Если (NewTime - StartTime >= Duration)
32   Возвращает true
34 Возвращает false
```

<a id="sym-1466697"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 37 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FGDKTestCmd_WaitForEvent,FAutomationTestBase *,Test,FEvent *,Event)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-1466698"></a>

## GDKTests::FGDKTestCmd_WaitForEvent::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 38 · function

```
bool GDKTests::FGDKTestCmd_WaitForEvent::Update()
```

AST · строки 38–42

```
40 Возвращает Event->Wait(FTimespan::FromSeconds(0.1f))
```

<a id="sym-1466699"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 44 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_THREE_PARAMETER(FGDKTestCmd_CheckResult,FAutomationTestBase *,Test,HRESULT,hResult,HRESULT,hResultExpected)
```

[Одноимённые определения макроса](macros.md#macro-419)

<a id="sym-1466700"></a>

## GDKTests::FGDKTestCmd_CheckResult::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 45 · function

```
bool GDKTests::FGDKTestCmd_CheckResult::Update()
```

AST · строки 45–52

```
47 Если (hResultExpected != hResult)
49   Вызывает Test->AddError(FString::Printf(TEXT("Expected hResult 0x%X but got 0x%X"), hResultExpected, hResult ))
51 Возвращает true
```

<a id="sym-1466701"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 54 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FGDKTestCmd_RunOp,TFunction<void (void)>,Op)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-1466702"></a>

## GDKTests::FGDKTestCmd_RunOp::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 55 · function

```
bool GDKTests::FGDKTestCmd_RunOp::Update()
```

AST · строки 55–59

```
57 Вызывает Op()
58 Возвращает true
```

<a id="sym-1466703"></a>

## GDKTests::FTaskQueueTestContext::FTaskQueueTestContext

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 65 · function

```
GDKTests::FTaskQueueTestContext::FTaskQueueTestContext(FAutomationTestBase * InTest)
```

AST · строки 65–70

```
66 Инициализирует — : FTestContext(InTest) , Event(FPlatformProcess::GetSynchEventFromPool(false)) , hResult(E_NOTIMPL)
69 Пустое тело функции.
```

<a id="sym-1466704"></a>

## GDKTests::FTaskQueueTestContext::~FTaskQueueTestContext

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 72 · function

```
GDKTests::FTaskQueueTestContext::~FTaskQueueTestContext()
```

AST · строки 72–76

```
74 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
75 Вызывает TaskMonitor.TryCancel(false)
```

<a id="sym-1466705"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 87 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FGDKTestCmd_TaskQueue_Cancel,FTaskQueueTestContext *,TestContext)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-1466706"></a>

## GDKTests::FGDKTestCmd_TaskQueue_Cancel::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 88 · function

```
bool GDKTests::FGDKTestCmd_TaskQueue_Cancel::Update()
```

AST · строки 88–93

```
90 Объявляет — bool bCancelResult = TestContext->TaskMonitor.TryCancel(true);
91 Вызывает TestContext->Test->TestTrue("task cancel success", bCancelResult)
92 Возвращает true
```

<a id="sym-1466707"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 95 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FGDKTestCmd_TaskQueue_WaitForTask,FTaskQueueTestContext *,TestContext)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-1466708"></a>

## GDKTests::FGDKTestCmd_TaskQueue_WaitForTask::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 96 · function

```
bool GDKTests::FGDKTestCmd_TaskQueue_WaitForTask::Update()
```

AST · строки 96–99

```
98 Возвращает TestContext->Task.Wait(FTimespan::FromSeconds(0.1f))
```

<a id="sym-1466709"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 102 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FGDKTestCmd_TaskQueue_CheckResult,FTaskQueueTestContext *,TestContext,HRESULT,hResultExpected)
```

[Одноимённые определения макроса](macros.md#macro-420)

<a id="sym-1466710"></a>

## GDKTests::FGDKTestCmd_TaskQueue_CheckResult::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 103 · function

```
bool GDKTests::FGDKTestCmd_TaskQueue_CheckResult::Update()
```

AST · строки 103–111

```
105 Объявляет — HRESULT hResult = TestContext->Task.GetResult();
106 Если (hResultExpected != hResult)
108   Вызывает TestContext->Test->AddError(FString::Printf(TEXT("Expected hResult 0x%X but got 0x%X"), hResultExpected, hResult ))
110 Возвращает true
```

<a id="sym-1466711"></a>

## GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 113 · prototype

```
GDKTests::DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FGDKTestCmd_TaskQueue_CleanUp,FTaskQueueTestContext *,TestContext)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-1466712"></a>

## GDKTests::FGDKTestCmd_TaskQueue_CleanUp::Update

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 114 · function

```
bool GDKTests::FGDKTestCmd_TaskQueue_CleanUp::Update()
```

AST · строки 114–118

```
116 Операция — delete TestContext
117 Возвращает true
```

<a id="sym-1466713"></a>

## GDKTests::FGDKTaskQueueTestCancel::RunTest

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 123 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGDKTaskQueueTestCancel,"GDKTests.TaskQueue.CancelAsyncGDKTask",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool GDKTests::FGDKTaskQueueTestCancel::RunTest(const FString & Parameters)
```

AST · строки 123–152

```
125 Объявляет — FTaskQueueTestContext* TestContext = new FTaskQueueTestContext(this);
127 Объявляет — auto Op = [TestContext]() { AsyncGDKTask( TestContext->TaskMonitor, [TestContext]( XAsyncBlock* Block ) { return XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second ); }, [TestContext]( XAsyncBlock* Block ) { XGameUiMessageDialogButton Button; TestContext->hResult = XGameUiShowMessageDialogResult(Block, &Button); TestContext->Event->Trigger(); } ); };
144 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_RunOp(Op))
145 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_Wait(1.0f) )
146 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_Cancel(TestContext) )
147 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_WaitForEvent(this, TestContext->Event) )
148 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_CheckResult(this, TestContext->hResult, E_ABORT) )
149 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_CleanUp(TestContext) )
151 Возвращает true
```

<a id="sym-1466714"></a>

## GDKTests::FGDKTaskQueueTestCancel::RunTest::__anon61f818d00102

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 128 · function

```
GDKTests::FGDKTaskQueueTestCancel::RunTest::__anon61f818d00102()
```

Лямбда AST · строки 128–142

```
127 Захват лямбды — [TestContext]
129 Вызывает AsyncGDKTask( TestContext->TaskMonitor, [TestContext]( XAsyncBlock* Block ) { return XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second ); }, [TestContext]( XAsyncBlock* Block ) { XGameUiMessageDialogButton Button; TestContext->hResult = XGameUiShowMessageDialogResult(Block, &Button); TestContext->Event->Trigger(); } )
```

<a id="sym-1466715"></a>

## GDKTests::FGDKTaskQueueTestCancel::RunTest::__anon61f818d00102::__anon61f818d00202

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 132 · function

```
GDKTests::FGDKTaskQueueTestCancel::RunTest::__anon61f818d00102::__anon61f818d00202( XAsyncBlock* Block )
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [TestContext]
133 Возвращает XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second )
```

<a id="sym-1466716"></a>

## GDKTests::FGDKTaskQueueTestCancel::RunTest::__anon61f818d00102::__anon61f818d00302

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 136 · function

```
GDKTests::FGDKTaskQueueTestCancel::RunTest::__anon61f818d00102::__anon61f818d00302( XAsyncBlock* Block )
```

Лямбда AST · строки 136–140

```
135 Захват лямбды — [TestContext]
137 Объявляет — XGameUiMessageDialogButton Button;
138 Записывает в TestContext->hResult значение XGameUiShowMessageDialogResult(Block, &Button)
139 Вызывает TestContext->Event->Trigger()
```

<a id="sym-1466717"></a>

## GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 157 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGDKTaskQueueTestCancelFromBgThread,"GDKTests.TaskQueue.BgCancelAsyncGDKTask",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest(const FString & Parameters)
```

AST · строки 157–197

```
159 Объявляет — FTaskQueueTestContext* TestContext = new FTaskQueueTestContext(this);
161 Объявляет — auto Op = [TestContext]() { AsyncGDKTask( TestContext->TaskMonitor, [TestContext]( XAsyncBlock* Block ) { return XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second ); }, [TestContext]( XAsyncBlock* Block ) { XGameUiMessageDialogButton Button; TestContext->hResult = XGameUiShowMessageDialogResult(Block, &Button); TestContext->Event->Trigger(); } ); };
178 Объявляет — auto CancelOpOnBgThread = [TestContext]() { AsyncTask( ENamedThreads::AnyNormalThreadNormalTask,[TestContext]() { check(!IsInGameThread()); bool bCancelResult = TestContext->TaskMonitor.TryCancel(true); TestContext->Test->TestEqual("Check cancel success from background thread", bCancelResult, true); }); };
189 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_RunOp(Op))
190 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_Wait(1.0f) )
191 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_RunOp(CancelOpOnBgThread) )
192 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_WaitForEvent(this, TestContext->Event) )
193 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_CheckResult(this, TestContext->hResult, E_ABORT) )
194 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_CleanUp(TestContext) )
196 Возвращает true
```

<a id="sym-1466718"></a>

## GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00402

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 162 · function

```
GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00402()
```

Лямбда AST · строки 162–176

```
161 Захват лямбды — [TestContext]
163 Вызывает AsyncGDKTask( TestContext->TaskMonitor, [TestContext]( XAsyncBlock* Block ) { return XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second ); }, [TestContext]( XAsyncBlock* Block ) { XGameUiMessageDialogButton Button; TestContext->hResult = XGameUiShowMessageDialogResult(Block, &Button); TestContext->Event->Trigger(); } )
```

<a id="sym-1466719"></a>

## GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00402::__anon61f818d00502

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 166 · function

```
GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00402::__anon61f818d00502( XAsyncBlock* Block )
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [TestContext]
167 Возвращает XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second )
```

<a id="sym-1466720"></a>

## GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00402::__anon61f818d00602

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 170 · function

```
GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00402::__anon61f818d00602( XAsyncBlock* Block )
```

Лямбда AST · строки 170–174

```
169 Захват лямбды — [TestContext]
171 Объявляет — XGameUiMessageDialogButton Button;
172 Записывает в TestContext->hResult значение XGameUiShowMessageDialogResult(Block, &Button)
173 Вызывает TestContext->Event->Trigger()
```

<a id="sym-1466721"></a>

## GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00702

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 179 · function

```
GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00702()
```

Лямбда AST · строки 179–186

```
178 Захват лямбды — [TestContext]
180 Вызывает AsyncTask( ENamedThreads::AnyNormalThreadNormalTask,[TestContext]() { check(!IsInGameThread()); bool bCancelResult = TestContext->TaskMonitor.TryCancel(true); TestContext->Test->TestEqual("Check cancel success from background thread", bCancelResult, true); })
```

<a id="sym-1466722"></a>

## GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00702::__anon61f818d00802

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 181 · function

```
GDKTests::FGDKTaskQueueTestCancelFromBgThread::RunTest::__anon61f818d00702::__anon61f818d00802()
```

Лямбда AST · строки 181–185

```
180 Захват лямбды — [TestContext]
182 Вызывает check(!IsInGameThread())
183 Объявляет — bool bCancelResult = TestContext->TaskMonitor.TryCancel(true);
184 Вызывает TestContext->Test->TestEqual("Check cancel success from background thread", bCancelResult, true)
```

<a id="sym-1466723"></a>

## GDKTests::FGDKTaskQueueTestCancelTask::RunTest

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 203 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGDKTaskQueueTestCancelTask,"GDKTests.TaskQueue.CancelLaunchGDKTask",EAutomationTestFlags::ClientContext|EAutomationTestFlags::EngineFilter)bool GDKTests::FGDKTaskQueueTestCancelTask::RunTest(const FString & Parameters)
```

AST · строки 203–232

```
205 Объявляет — FTaskQueueTestContext* TestContext = new FTaskQueueTestContext(this);
207 Объявляет — auto Op = [TestContext]() { TestContext->Task = LaunchGDKTask( UE_SOURCE_LOCATION, TestContext->TaskMonitor, [TestContext]( XAsyncBlock* Block ) { return XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second ); }, [TestContext]( XAsyncBlock* Block ) { XGameUiMessageDialogButton Button; return XGameUiShowMessageDialogResult(Block, &Button); } ); };
224 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_RunOp(Op))
225 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_Wait(1.0f) )
226 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_Cancel(TestContext) )
227 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_WaitForTask(TestContext) )
228 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_CheckResult(TestContext, E_ABORT) )
229 Вызывает ADD_LATENT_AUTOMATION_COMMAND( FGDKTestCmd_TaskQueue_CleanUp(TestContext) )
231 Возвращает true
```

<a id="sym-1466724"></a>

## GDKTests::FGDKTaskQueueTestCancelTask::RunTest::__anon61f818d00902

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 208 · function

```
GDKTests::FGDKTaskQueueTestCancelTask::RunTest::__anon61f818d00902()
```

Лямбда AST · строки 208–222

```
207 Захват лямбды — [TestContext]
209 Записывает в TestContext->Task значение LaunchGDKTask( UE_SOURCE_LOCATION, TestContext->TaskMonitor, [TestContext]( XAsyncBlock* Block ) { return XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second ); }, [TestContext]( XAsyncBlock* Block ) { XGameUiMessageDialogButton Button; return XGameUiShowMessageDialogResult(Block, &Button); } )
```

<a id="sym-1466725"></a>

## GDKTests::FGDKTaskQueueTestCancelTask::RunTest::__anon61f818d00902::__anon61f818d00a02

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 213 · function

```
GDKTests::FGDKTaskQueueTestCancelTask::RunTest::__anon61f818d00902::__anon61f818d00a02( XAsyncBlock* Block )
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [TestContext]
214 Возвращает XGameUiShowMessageDialogAsync( Block, TCHAR_TO_UTF8(*TestContext->Test->GetTestFullName()), "Should Be Cancelled Automatically", "Test", "Test", "Test", XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second )
```

<a id="sym-1466726"></a>

## GDKTests::FGDKTaskQueueTestCancelTask::RunTest::__anon61f818d00902::__anon61f818d00b02

Source/Runtime/Microsoft/GDKRuntime/Private/Tests/GDKRuntimeTests.cpp, строка 217 · function

```
GDKTests::FGDKTaskQueueTestCancelTask::RunTest::__anon61f818d00902::__anon61f818d00b02( XAsyncBlock* Block )
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — [TestContext]
218 Объявляет — XGameUiMessageDialogButton Button;
219 Возвращает XGameUiShowMessageDialogResult(Block, &Button)
```

<a id="sym-1466727"></a>

## GDKHandleTraits::CompareHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 16 · function

```
int32 GDKHandleTraits::CompareHandle(T Lhs,T Rhs)
```

AST · строки 16–19

```
18 Возвращает (Lhs == Rhs) ? 0 : 1
```

<a id="sym-1466728"></a>

## GDKHandleTraits::DuplicateHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 22 · function

```
void GDKHandleTraits::DuplicateHandle(T Source,T * Target)
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1466729"></a>

## GDKHandleTraits::ReleaseHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 27 · function

```
void GDKHandleTraits::ReleaseHandle(T Handle)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1466730"></a>

## TGDKHandle::TGDKHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 38 · function

```
TGDKHandle::TGDKHandle()
```

AST · строки 38–41

```
38 Инициализирует — : Handle{ nullptr }
40 Пустое тело функции.
```

<a id="sym-1466731"></a>

## TGDKHandle::~TGDKHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 42 · function

```
TGDKHandle::~TGDKHandle()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Clear()
```

<a id="sym-1466732"></a>

## TGDKHandle::TGDKHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 47 · function

```
TGDKHandle::TGDKHandle(HandleType source)
```

AST · строки 47–50

```
47 Инициализирует — : Handle{ source }
49 Пустое тело функции.
```

<a id="sym-1466733"></a>

## TGDKHandle::TGDKHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 52 · function

```
TGDKHandle::TGDKHandle(const ThisType & source)
```

AST · строки 52–59

```
52 Инициализирует — : Handle{ nullptr }
55 Если (source.Handle)
57   Вызывает GDKHandleTraits::DuplicateHandle(source.Handle, &Handle)
```

<a id="sym-1466734"></a>

## TGDKHandle::operator =

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 61 · function

```
ThisType & TGDKHandle::operator =(const ThisType & source)
```

Границы Ctags · строки 61–70

```
63 Вызывает Clear()
65 Если (source.Handle)
67   Вызывает GDKHandleTraits::DuplicateHandle(source.Handle, &Handle)
69 Возвращает *this
```

<a id="sym-1466735"></a>

## TGDKHandle::TGDKHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 72 · function

```
TGDKHandle::TGDKHandle(ThisType && moveFrom)
```

AST · строки 72–76

```
72 Инициализирует — : Handle{ moveFrom.Handle }
75 Записывает в moveFrom.Handle значение nullptr
```

<a id="sym-1466736"></a>

## TGDKHandle::operator =

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 78 · function

```
ThisType & TGDKHandle::operator =(ThisType && moveFrom)
```

Границы Ctags · строки 78–86

```
80 Вызывает Clear()
82 Записывает в Handle значение moveFrom.Handle
83 Записывает в moveFrom.Handle значение nullptr
85 Возвращает *this
```

<a id="sym-1466737"></a>

## TGDKHandle::operator ==

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 88 · function

```
bool TGDKHandle::operator ==(const ThisType & Rhs) const
```

AST · строки 88–91

```
90 Возвращает (GDKHandleTraits::CompareHandle<HandleType>(*this, Rhs) == 0)
```

<a id="sym-1466738"></a>

## TGDKHandle::operator HandleType

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 93 · function

```
TGDKHandle::operator HandleType() const
```

Границы Ctags · строки 93–96

```
95 Возвращает Handle
```

<a id="sym-1466739"></a>

## TGDKHandle::operator const HandleType*

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 98 · function

```
TGDKHandle::operator const HandleType*() const
```

Границы Ctags · строки 98–101

```
100 Возвращает IsValid() ? &Handle : nullptr
```

<a id="sym-1466740"></a>

## TGDKHandle::operator bool

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 103 · function

```
TGDKHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–106

```
105 Возвращает IsValid()
```

<a id="sym-1466741"></a>

## TGDKHandle::IsValid

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 108 · function

```
bool TGDKHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда nullptr.

AST · строки 108–111

```
110 Возвращает Handle != nullptr
```

<a id="sym-1466742"></a>

## TGDKHandle::Reset

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 113 · function

```
void TGDKHandle::Reset(HandleType handle)
```

AST · строки 113–118

```
115 Вызывает Clear()
117 Записывает в Handle значение handle
```

<a id="sym-1466743"></a>

## TGDKHandle::Clear

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 120 · function

```
void TGDKHandle::Clear()
```

AST · строки 120–127

```
122 Если (Handle)
124   Вызывает GDKHandleTraits::ReleaseHandle(Handle)
125   Записывает в Handle значение nullptr
```

<a id="sym-1466744"></a>

## TGDKHandle::GetInitReference

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 129 · function

```
HandleType * TGDKHandle::GetInitReference()
```

AST · строки 129–133

```
131 Вызывает checkf(Handle == nullptr,TEXT("GDK handle already initalized"))
132 Возвращает &Handle
```

<a id="sym-1466745"></a>

## TGDKHandle::ReleaseAndGetInitReference

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 135 · function

```
HandleType * TGDKHandle::ReleaseAndGetInitReference()
```

AST · строки 135–139

```
137 Вызывает Clear()
138 Возвращает &Handle
```

<a id="sym-1466746"></a>

## GetTypeHash

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 142 · function

```
SIZE_T GetTypeHash(const ThisType & A)
```

AST · строки 142–145

```
144 Возвращает reinterpret_cast<SIZE_T>(A.Handle)
```

<a id="sym-1466747"></a>

## SETHANDLETYPETRAITS

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 169 · prototype

```
SETHANDLETYPETRAITS(XTaskQueueHandle,XTaskQueueDuplicateHandle,XTaskQueueCloseHandle)
```

[Одноимённые определения макроса](macros.md#macro-1777)

<a id="sym-1466748"></a>

## SETHANDLETYPETRAITSEX

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandle.h, строка 170 · prototype

```
SETHANDLETYPETRAITSEX(XUserHandle,XUserDuplicateHandle,XUserCloseHandle,XUserCompare)
```

[Одноимённые определения макроса](macros.md#macro-1778)

<a id="sym-1466749"></a>

## FGDKHandleTracker::FGDKHandleTracker

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandleTracker.h, строка 27 · function

```
FGDKHandleTracker::FGDKHandleTracker()
```

Передаёт управление Start без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает Start()
```

<a id="sym-1466750"></a>

## FGDKHandleTracker::~FGDKHandleTracker

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandleTracker.h, строка 28 · function

```
FGDKHandleTracker::~FGDKHandleTracker()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает Stop()
```

<a id="sym-1466751"></a>

## FGDKHandleTracker::Start

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandleTracker.h, строка 30 · prototype

```
UE_API void FGDKHandleTracker::Start()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466449)

<a id="sym-1466752"></a>

## FGDKHandleTracker::Stop

Source/Runtime/Microsoft/GDKRuntime/Public/GDKHandleTracker.h, строка 31 · prototype

```
UE_API void FGDKHandleTracker::Stop()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466450)

<a id="sym-1466753"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGDK,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1466754"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 39 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FGDKOnGameInviteReceived,const FString &)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FGDKOnGameInviteReceived,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1466755"></a>

## SetupGDKEnvironment

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 47 · prototype

```
bool SetupGDKEnvironment(const TCHAR * ConfigIniSection=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466452)

Комментарий исходника

```
Setup GDK runtime if there is any code rely on it before loading IGDKRuntimeModule
```

<a id="sym-1466756"></a>

## TeardownGDKEnvironment

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 52 · prototype

```
void TeardownGDKEnvironment()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466453)

Комментарий исходника

```
Shutdown GDK runtime, symmetrical call to SetupGDKEnvironment
```

<a id="sym-1466757"></a>

## IGDKRuntimeModule::Get

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 61 · function

```
IGDKRuntimeModule & IGDKRuntimeModule::Get()
```

Границы Ctags · строки 61–64

```
63 Возвращает FModuleManager::LoadModuleChecked<IGDKRuntimeModule>("GDKRuntime")
```

<a id="sym-1466758"></a>

## IGDKRuntimeModule::TryGet

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 70 · function

```
IGDKRuntimeModule * IGDKRuntimeModule::TryGet()
```

AST · строки 70–73

```
72 Возвращает FModuleManager::GetModulePtr<IGDKRuntimeModule>("GDKRuntime")
```

<a id="sym-1466759"></a>

## IGDKRuntimeModule::IsAvailable

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 78 · prototype

```
bool IGDKRuntimeModule::IsAvailable() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466760"></a>

## IGDKRuntimeModule::GetTitleId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 84 · prototype

```
uint32 IGDKRuntimeModule::GetTitleId() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466761"></a>

## IGDKRuntimeModule::GetXboxSandboxId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 89 · prototype

```
FString IGDKRuntimeModule::GetXboxSandboxId() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466762"></a>

## IGDKRuntimeModule::GetPrimaryServiceConfigId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 95 · prototype

```
FString IGDKRuntimeModule::GetPrimaryServiceConfigId(bool bAllowPlaceholder=true) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466763"></a>

## IGDKRuntimeModule::GetGamertag

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 102 · prototype

```
FString IGDKRuntimeModule::GetGamertag(const FGDKUserHandle & UserHandle) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466764"></a>

## IGDKRuntimeModule::GetGamertag

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 110 · prototype

```
FString IGDKRuntimeModule::GetGamertag(const FGDKUserHandle & UserHandle,XUserGamertagComponent GamertagComponent) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466765"></a>

## IGDKRuntimeModule::GetDefaultGamertagComponent

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 115 · prototype

```
XUserGamertagComponent IGDKRuntimeModule::GetDefaultGamertagComponent() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466766"></a>

## IGDKRuntimeModule::GetConfigSectionName

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 121 · prototype

```
const TCHAR * IGDKRuntimeModule::GetConfigSectionName() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466767"></a>

## IGDKRuntimeModule::IsUsingSimplifiedUserModel

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 126 · prototype

```
bool IGDKRuntimeModule::IsUsingSimplifiedUserModel() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466768"></a>

## IGDKRuntimeModule::IsNetworkInitialized

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 131 · prototype

```
bool IGDKRuntimeModule::IsNetworkInitialized() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466769"></a>

## IGDKRuntimeModule::AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 140 · prototype

```
HRESULT IGDKRuntimeModule::AsyncGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction=nullptr,XTaskQueueHandle TaskQueue=nullptr) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466770"></a>

## IGDKRuntimeModule::AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 149 · prototype

```
HRESULT IGDKRuntimeModule::AsyncGDKTask(class FGDKAsyncTaskMonitor & OutMonitor,TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction=nullptr,XTaskQueueHandle TaskQueue=nullptr) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466771"></a>

## IGDKRuntimeModule::GetGenericTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 155 · prototype

```
XTaskQueueHandle IGDKRuntimeModule::GetGenericTaskQueue() const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466772"></a>

## IGDKRuntimeModule::GetBackgroundTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 160 · prototype

```
XTaskQueueHandle IGDKRuntimeModule::GetBackgroundTaskQueue() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466773"></a>

## IGDKRuntimeModule::GetUserHandleByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 168 · prototype

```
FGDKUserHandle IGDKRuntimeModule::GetUserHandleByPlatformId(FPlatformUserId PlatformUserId) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466774"></a>

## IGDKRuntimeModule::GetUserHandleByXUserId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 175 · prototype

```
FGDKUserHandle IGDKRuntimeModule::GetUserHandleByXUserId(uint64 XUserId) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466775"></a>

## IGDKRuntimeModule::GetPlatformIdByUserHandle

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 182 · prototype

```
FPlatformUserId IGDKRuntimeModule::GetPlatformIdByUserHandle(const FGDKUserHandle & UserHandle)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466776"></a>

## IGDKRuntimeModule::GetXUserIdByPlatformId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 189 · prototype

```
TOptional<uint64> IGDKRuntimeModule::GetXUserIdByPlatformId(FPlatformUserId PlatformUserId) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466777"></a>

## IGDKRuntimeModule::GetAllUserHandles

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 194 · prototype

```
TArray<FGDKUserHandle> IGDKRuntimeModule::GetAllUserHandles() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466778"></a>

## IGDKRuntimeModule::WasUserRecentlySignedOut

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 202 · prototype

```
bool IGDKRuntimeModule::WasUserRecentlySignedOut(XUserLocalId UserLocalId) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466779"></a>

## IGDKRuntimeModule::PickUserAsync

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 209 · prototype

```
void IGDKRuntimeModule::PickUserAsync(XUserAddOptions Options,FGDKPickUserCompleteDelegate Delegate) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466780"></a>

## IGDKRuntimeModule::GetUnpairedPlatformId

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 214 · prototype

```
FPlatformUserId IGDKRuntimeModule::GetUnpairedPlatformId() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466781"></a>

## IGDKRuntimeModule::SetRuntimeErrorProcessDelegate

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 219 · prototype

```
void IGDKRuntimeModule::SetRuntimeErrorProcessDelegate(HRESULT hResult,FGDKRuntimeErrorProcessDelegate Delegate)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466782"></a>

## IGDKRuntimeModule::ClearRuntimeErrorProcessDelegate

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 224 · prototype

```
void IGDKRuntimeModule::ClearRuntimeErrorProcessDelegate(HRESULT hResult)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466783"></a>

## IGDKRuntimeModule::RegisterGameInviteReceivedDelegate

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 229 · prototype

```
FDelegateHandle IGDKRuntimeModule::RegisterGameInviteReceivedDelegate(FGDKOnGameInviteReceivedDelegate Delegate)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466784"></a>

## IGDKRuntimeModule::UnregisterGameInviteReceivedDelegate

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 234 · prototype

```
void IGDKRuntimeModule::UnregisterGameInviteReceivedDelegate(const FDelegateHandle & DelegateHandle)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466785"></a>

## IGDKRuntimeModule::MessageBoxExt

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 246 · prototype

```
EAppReturnType::Type IGDKRuntimeModule::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466786"></a>

## IGDKRuntimeModule::GetNetworkConnectionType

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 251 · prototype

```
ENetworkConnectionType IGDKRuntimeModule::GetNetworkConnectionType() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466787"></a>

## IGDKRuntimeModule::HasActiveWiFiConnection

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 256 · prototype

```
bool IGDKRuntimeModule::HasActiveWiFiConnection() const
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466788"></a>

## IGDKRuntimeModule::DisableScreenTimeout

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 261 · prototype

```
void IGDKRuntimeModule::DisableScreenTimeout()
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466789"></a>

## IGDKRuntimeModule::EnableScreenTimeout

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 266 · prototype

```
void IGDKRuntimeModule::EnableScreenTimeout()
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466790"></a>

## IGDKRuntimeModule::Internal_HandlePlatformTextFieldVisible

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 272 · prototype

```
void IGDKRuntimeModule::Internal_HandlePlatformTextFieldVisible(bool bIsVisible)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466791"></a>

## IGDKRuntimeModule::Internal_IsPlatformTextFieldVisible

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 273 · prototype

```
bool IGDKRuntimeModule::Internal_IsPlatformTextFieldVisible() const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466792"></a>

## IGDKRuntimeModule::Internal_InitForPIE

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 277 · prototype

```
void IGDKRuntimeModule::Internal_InitForPIE()
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466793"></a>

## IGDKRuntimeModule::Internal_TeardownForPIE

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 278 · prototype

```
void IGDKRuntimeModule::Internal_TeardownForPIE()
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466794"></a>

## IGDKRuntimeModule::GetOnInitForPIE

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 279 · prototype

```
TMulticastDelegate<void ()> & IGDKRuntimeModule::GetOnInitForPIE()
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466795"></a>

## IGDKRuntimeModule::GetOnTeardownForPIE

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 280 · prototype

```
TMulticastDelegate<void ()> & IGDKRuntimeModule::GetOnTeardownForPIE()
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1466796"></a>

## LexToString

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 286 · prototype

```
const TCHAR * LexToString(XNetworkingConnectivityLevelHint Value)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466576)

<a id="sym-1466797"></a>

## LexToString

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 287 · prototype

```
FString LexToString(const FGDKUserHandle & UserHandle)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466574)

<a id="sym-1466798"></a>

## LexToString

Source/Runtime/Microsoft/GDKRuntime/Public/GDKRuntimeModule.h, строка 288 · prototype

```
FString LexToString(const XUserLocalId & UserId)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466575)

<a id="sym-1466799"></a>

## FGDKAsyncBlock::FGDKAsyncBlock

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 30 · prototype

```
UE_API FGDKAsyncBlock::FGDKAsyncBlock(void * UserData,FGDKAsyncBlockDelegate Delegate,XTaskQueueHandle TaskQueue=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466577)

<a id="sym-1466800"></a>

## FGDKAsyncBlock::~FGDKAsyncBlock

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 32 · prototype

```
UE_API FGDKAsyncBlock::~FGDKAsyncBlock()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466579)

<a id="sym-1466801"></a>

## FGDKAsyncBlock::GetStatus

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 34 · prototype

```
UE_API HRESULT FGDKAsyncBlock::GetStatus()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466583)

<a id="sym-1466802"></a>

## FGDKAsyncBlock::GetInnerBlockForGDKAPI

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 36 · prototype

```
UE_API XAsyncBlock * FGDKAsyncBlock::GetInnerBlockForGDKAPI()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466581)

<a id="sym-1466803"></a>

## FGDKAsyncBlock::GetUserData

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 37 · prototype

```
UE_API void * FGDKAsyncBlock::GetUserData()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466582)

<a id="sym-1466804"></a>

## FGDKAsyncBlock::operator XAsyncBlock*

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 38 · function

```
FGDKAsyncBlock::operator XAsyncBlock*()
```

Возвращает результат GetInnerBlockForGDKAPI без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–38

```
38 Возвращает GetInnerBlockForGDKAPI()
```

<a id="sym-1466805"></a>

## FGDKAsyncBlock::DelegateWrapper

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 45 · prototype

```
UE_API void FGDKAsyncBlock::DelegateWrapper()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466580)

<a id="sym-1466806"></a>

## FGDKAsyncTaskQueue::FGDKAsyncTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 58 · prototype

```
UE_API FGDKAsyncTaskQueue::FGDKAsyncTaskQueue(XTaskQueueDispatchMode WorkDispatchMode=XTaskQueueDispatchMode::ThreadPool,XTaskQueueDispatchMode CompletionDispatchMode=XTaskQueueDispatchMode::ThreadPool)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466597)

<a id="sym-1466807"></a>

## FGDKAsyncTaskQueue::~FGDKAsyncTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 59 · prototype

```
UE_API FGDKAsyncTaskQueue::~FGDKAsyncTaskQueue()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466598)

<a id="sym-1466808"></a>

## FGDKAsyncTaskQueue::GetQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 61 · function

```
XTaskQueueHandle FGDKAsyncTaskQueue::GetQueue() const
```

AST · строки 61–61

```
61 Возвращает Queue
```

<a id="sym-1466809"></a>

## FGDKAsyncTaskQueue::BlockUntilComplete

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 62 · prototype

```
UE_API HRESULT FGDKAsyncTaskQueue::BlockUntilComplete(XAsyncBlock & AsyncBlock) const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466601)

<a id="sym-1466810"></a>

## FGDKAsyncTaskQueue::CancelPendingTasksAndDestroyQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 63 · prototype

```
UE_API void FGDKAsyncTaskQueue::CancelPendingTasksAndDestroyQueue()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466599)

<a id="sym-1466811"></a>

## FGDKAsyncTaskQueue::GetGenericQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 67 · prototype

```
UE_API XTaskQueueHandle FGDKAsyncTaskQueue::GetGenericQueue()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466594)

Комментарий исходника

```
access to common task queues
```

<a id="sym-1466812"></a>

## FGDKAsyncTaskQueue::GetGenericSerialQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 68 · prototype

```
UE_API XTaskQueueHandle FGDKAsyncTaskQueue::GetGenericSerialQueue()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466595)

<a id="sym-1466813"></a>

## FGDKAsyncTaskQueue::GetBackgroundTaskQueue

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 69 · prototype

```
UE_API XTaskQueueHandle FGDKAsyncTaskQueue::GetBackgroundTaskQueue()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466596)

<a id="sym-1466814"></a>

## FGDKAsyncTaskQueue::PlatformInit

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 72 · prototype

```
UE_API void FGDKAsyncTaskQueue::PlatformInit()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466592)

Комментарий исходника

```
internal use - startup & shutdown the queue system
```

<a id="sym-1466815"></a>

## FGDKAsyncTaskQueue::PlatformTeardown

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 73 · prototype

```
UE_API void FGDKAsyncTaskQueue::PlatformTeardown()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466593)

<a id="sym-1466816"></a>

## FGDKLocalTaskBlock::FGDKLocalTaskBlock

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 98 · prototype

```
UE_API FGDKLocalTaskBlock::FGDKLocalTaskBlock()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466602)

<a id="sym-1466817"></a>

## FGDKLocalTaskBlock::~FGDKLocalTaskBlock

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 99 · prototype

```
UE_API FGDKLocalTaskBlock::~FGDKLocalTaskBlock()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466603)

<a id="sym-1466818"></a>

## FGDKLocalTaskBlock::operator XAsyncBlock*

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 101 · function

```
FGDKLocalTaskBlock::operator XAsyncBlock*()
```

Применяет унарный оператор & к AsyncBlock и возвращает результат.

Границы Ctags · строки 101–101

```
101 Возвращает &AsyncBlock
```

<a id="sym-1466819"></a>

## FGDKLocalTaskBlock::BlockUntilComplete

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 103 · prototype

```
UE_API HRESULT FGDKLocalTaskBlock::BlockUntilComplete()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466604)

<a id="sym-1466820"></a>

## FGDKLocalTaskBlock::GetStatus

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 104 · prototype

```
UE_API HRESULT FGDKLocalTaskBlock::GetStatus()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466605)

<a id="sym-1466821"></a>

## AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 128 · prototype

```
UE_API HRESULT AsyncGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction=nullptr,XTaskQueueHandle TaskQueue=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466609)

Комментарий исходника

```
Simple wrapper for async GDK task execution. Returns the result from InitFunction, so S_OK means the async task has started successfully

AsyncGDKTask( 
[]( XAsyncBlock* Block )
{
return XUserAddAsync( XUserAddOptions::None, Block );
},
[]( XAsyncBlock* Block )
{
FGDKUserHandle User;
XUserAddResult(Block, User.GetInitReference());
}
);
```

<a id="sym-1466822"></a>

## AsyncGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 151 · prototype

```
UE_API HRESULT AsyncGDKTask(class FGDKAsyncTaskMonitor & OutAsyncTaskMonitor,TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<void (XAsyncBlock *)> ResultFunction=nullptr,XTaskQueueHandle TaskQueue=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466610)

Комментарий исходника

```
Simple wrapper for async GDK task execution that can be monitored via a helper class. Returns the result from InitFunction, so S_OK means the async task has started successfully

FGDKAsyncTaskMonitor MyTask;
AsyncGDKTask( 
MyTask,
[]( XAsyncBlock* Block )
{
return XUserAddAsync( XUserAddOptions::None, Block );
},
[]( XAsyncBlock* Block )
{
FGDKUserHandle User;
XUserAddResult(Block, User.GetInitReference());
}
);
MyTask.TryCancel(true);
```

<a id="sym-1466823"></a>

## LocalGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 171 · prototype

```
UE_API HRESULT LocalGDKTask(TFunction<HRESULT (XAsyncBlock *)> InitFunction,TFunction<HRESULT (XAsyncBlock *)> ResultFunction=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466612)

Комментарий исходника

```
Simple wrapper for local GDK task execution. Blocks until the task is completed. Returns the result from InitFunction or ResultFunction

LocalGDKTask( 
[]( XAsyncBlock* Block )
{
return XUserAddAsync( XUserAddOptions::None, Block );
},
[]( XAsyncBlock* Block )
{
FGDKUserHandle User;
return XUserAddResult(Block, User.GetInitReference());
}
);
```

<a id="sym-1466824"></a>

## LaunchGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 193 · prototype

```
UE_API FGDKTask LaunchGDKTask(const TCHAR * DebugName,TUniqueFunction<HRESULT (XAsyncBlock *)> InitFunction,TUniqueFunction<HRESULT (XAsyncBlock *)> ResultFunction,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466620)

Комментарий исходника

```
launches a gdk task for asynchronous execution
returns a trivially relocatable instance that can be used to wait for task completion or to obtain task execution result
```

<a id="sym-1466825"></a>

## LaunchGDKTask

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 199 · prototype

```
UE_API FGDKTask LaunchGDKTask(const TCHAR * DebugName,class FGDKAsyncTaskMonitor & OutAsyncTaskMonitor,TUniqueFunction<HRESULT (XAsyncBlock *)> InitFunction,TUniqueFunction<HRESULT (XAsyncBlock *)> ResultFunction,UE::Tasks::ETaskPriority Priority=UE::Tasks::ETaskPriority::Normal)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466621)

<a id="sym-1466826"></a>

## FGDKAsyncTaskMonitor::TryCancel

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 220 · prototype

```
UE_API bool FGDKAsyncTaskMonitor::TryCancel(bool bWait=true)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466606)

Комментарий исходника

```
Attempt to cancel the task. Note that the ResultFunction callback will be called and the GDK API function will likely return E_ABORT
- When bWait is false, returns true if cancel request was made.
- When bWait is true it returns true if the task was successfully cancelled. This will happen before the ResultFunction is called
- Returns false in all other failure cases, including if the task has already completed.
```

<a id="sym-1466827"></a>

## FGDKAsyncTaskMonitor::IsValid

Source/Runtime/Microsoft/GDKRuntime/Public/GDKTaskQueueHelpers.h, строка 223 · prototype

```
UE_API bool FGDKAsyncTaskMonitor::IsValid() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466607)

Комментарий исходника

```
Determines if the task that we're monitoring is still valid. This will be true until the ResultFunction callback has completed
```

<a id="sym-1466828"></a>

## FGDKScopedNotTimeSensitive::FGDKScopedNotTimeSensitive

Source/Runtime/Microsoft/GDKRuntime/Public/GDKThreadCheck.h, строка 24 · prototype

```
FGDKScopedNotTimeSensitive::FGDKScopedNotTimeSensitive()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466623)

<a id="sym-1466829"></a>

## FGDKScopedNotTimeSensitive::~FGDKScopedNotTimeSensitive

Source/Runtime/Microsoft/GDKRuntime/Public/GDKThreadCheck.h, строка 25 · prototype

```
FGDKScopedNotTimeSensitive::~FGDKScopedNotTimeSensitive()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466624)

<a id="sym-1466830"></a>

## IsGDKTimeSensitiveThreadCheckEnabled

Source/Runtime/Microsoft/GDKRuntime/Public/GDKThreadCheck.h, строка 40 · prototype

```
bool IsGDKTimeSensitiveThreadCheckEnabled()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466625)

Комментарий исходника

```
runtime check if time sensitive thread checking should be enabled
```

<a id="sym-1466831"></a>

## FGDKScopedNotTimeSensitive::FGDKScopedNotTimeSensitive

Source/Runtime/Microsoft/GDKRuntime/Public/GDKThreadCheck.h, строка 60 · function

```
FGDKScopedNotTimeSensitive::FGDKScopedNotTimeSensitive()
```

AST · строки 60–64

```
62 Записывает в bWasTimeSensitive значение XThreadIsTimeSensitive()
63 Вызывает XThreadSetTimeSensitive(false)
```

<a id="sym-1466832"></a>

## FGDKScopedNotTimeSensitive::~FGDKScopedNotTimeSensitive

Source/Runtime/Microsoft/GDKRuntime/Public/GDKThreadCheck.h, строка 66 · function

```
FGDKScopedNotTimeSensitive::~FGDKScopedNotTimeSensitive()
```

Передаёт управление XThreadSetTimeSensitive с аргументами bWasTimeSensitive. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает XThreadSetTimeSensitive(bWasTimeSensitive)
```

<a id="sym-1466833"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogGDKSaveGame)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1466834"></a>

## FGDKSaveGameSystem::FGDKSaveGameSystem

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 48 · function

```
FGDKSaveGameSystem::FGDKSaveGameSystem()
```

AST · строки 48–59

```
50 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
53 Объявляет — auto UserChangeFn = [](void* Context, XUserLocalId UserLocalId, XUserChangeEvent Event) { ((FGDKSaveGameSystem*)Context)->OnUserChange(UserLocalId, Event); };
57 Вызывает XUserRegisterForChangeEvent(FGDKAsyncTaskQueue::GetGenericQueue(), this, UserChangeFn, &UserChangeCallbackToken)
```

<a id="sym-1466835"></a>

## FGDKSaveGameSystem::FGDKSaveGameSystem::__anon8225370f0102

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 54 · function

```
FGDKSaveGameSystem::FGDKSaveGameSystem::__anon8225370f0102(void* Context, XUserLocalId UserLocalId, XUserChangeEvent Event)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Вызывает ((FGDKSaveGameSystem*)Context)->OnUserChange(UserLocalId, Event)
```

<a id="sym-1466836"></a>

## FGDKSaveGameSystem::~FGDKSaveGameSystem

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 61 · function

```
FGDKSaveGameSystem::~FGDKSaveGameSystem()
```

AST · строки 61–72

```
63 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
65 Вызывает XUserUnregisterForChangeEvent(UserChangeCallbackToken, true)
67 Перебор — for (auto Itr : PerUserSaveProviders)
69   Вызывает XGameSaveCloseProvider(Itr.Value)
71 Вызывает PerUserSaveProviders.Reset()
```

<a id="sym-1466837"></a>

## FGDKSaveGameSystem::OnUserChange

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 74 · function

```
void FGDKSaveGameSystem::OnUserChange(XUserLocalId UserLocalId,XUserChangeEvent Event)
```

AST · строки 74–90

```
77 Если (Event == XUserChangeEvent::SignedOut)
79   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
81   Объявляет — FGDKUserHandle UserHandle;
82   Вызывает XUserFindUserByLocalId(UserLocalId, UserHandle.GetInitReference())
84   Объявляет — XGameSaveProviderHandle Provider = nullptr;
85   Если (PerUserSaveProviders.RemoveAndCopyValue(UserHandle, Provider))
87     Вызывает XGameSaveCloseProvider(Provider)
```

<a id="sym-1466838"></a>

## FGDKSaveGameSystem::InitSaveGameProviderAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 93 · function

```
UE::Tasks::FTask FGDKSaveGameSystem::InitSaveGameProviderAsync(FPlatformUserId PlatformUserId)
```

AST · строки 93–145

```
95 Возвращает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, PlatformUserId] { const FGDKUserHandle User = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformUserId); if (!User.IsValid()) { UE_LOGF(LogGDKSaveGame, Warning, "User %d is not valid", PlatformUserId.GetInternalId()); return; } XGameSaveProviderHandle Provider = PerUserSaveProviders.FindRef(User); if (Provider == nullptr) { FString PrimaryServiceConfigId = IGDKRuntimeModule::Get().GetPrimaryServiceConfigId(false); if (PrimaryServiceConfigId.IsEmpty()) { UE_LOGF(LogGDKSaveGame, Warning, "PrimaryServiceConfigId is not set - please make sure Project Settings are configured correctly"); return; } // add a nested task to initialize the provider. this may display on-screen UI items // our task will not complete until the nested task has completed. AddNested( LaunchGDKTask( UE_SOURCE_LOCATION, [this, User, PrimaryServiceConfigId](XAsyncBlock* Block) { bool bSyncOnDemand = (GGDKSaveGameSyncOnDemand != 0); UE_LOGF(LogGDKSaveGame, Log, "Initializing save provider for user %ls...", *LexToString(User)); HRESULT hResult = XGameSaveInitializeProviderAsync(User, TCHAR_TO_UTF8(*PrimaryServiceConfigId), bSyncOnDemand, Block); ProcessErrorCode(hResult, TEXT("InitializeProviderInit")); return hResult; }, [this, User](XAsyncBlock* Block) { XGameSaveProviderHandle NewProvider; HRESULT hResult = XGameSaveInitializeProviderResult(Block, &NewProvider); ProcessErrorCode(hResult, TEXT("InitializeProvider")); // if the user was asked to resolve a save (i.e. choose between one offline and a newer online one for example), and selected "Cancel" or "Choose Next Time" // hResult will be E_GS_USER_CANCELED *and* we'll have a valid Provider representing the old/offline one. It's not possible to close the Provider and return null // because otherwise the next time this is called we will get S_OK and the same Provider, with no resolve UI displayed until the application is restarted. PerUserSaveProviders.Add(User, NewProvider); return hResult; } )); } } )
```

<a id="sym-1466839"></a>

## FGDKSaveGameSystem::InitSaveGameProviderAsync::__anon8225370f0202

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 97 · function

```
FGDKSaveGameSystem::InitSaveGameProviderAsync::__anon8225370f0202
```

Лямбда AST · строки 97–143

```
96 Захват лямбды — [this, PlatformUserId]
98 Объявляет — const FGDKUserHandle User = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformUserId);
99 Если (!User.IsValid())
101   Вызывает UE_LOGF(LogGDKSaveGame, Warning, "User %d is not valid", PlatformUserId.GetInternalId())
102   Завершает вызов без значения
105 Объявляет — XGameSaveProviderHandle Provider = PerUserSaveProviders.FindRef(User);
106 Если (Provider == nullptr)
108   Объявляет — FString PrimaryServiceConfigId = IGDKRuntimeModule::Get().GetPrimaryServiceConfigId(false);
109   Если (PrimaryServiceConfigId.IsEmpty())
111     Вызывает UE_LOGF(LogGDKSaveGame, Warning, "PrimaryServiceConfigId is not set - please make sure Project Settings are configured correctly")
112     Завершает вызов без значения
117   Вызывает AddNested( LaunchGDKTask( UE_SOURCE_LOCATION, [this, User, PrimaryServiceConfigId](XAsyncBlock* Block) { bool bSyncOnDemand = (GGDKSaveGameSyncOnDemand != 0); UE_LOGF(LogGDKSaveGame, Log, "Initializing save provider for user %ls...", *LexToString(User)); HRESULT hResult = XGameSaveInitializeProviderAsync(User, TCHAR_TO_UTF8(*PrimaryServiceConfigId), bSyncOnDemand, Block); ProcessErrorCode(hResult, TEXT("InitializeProviderInit")); return hResult; }, [this, User](XAsyncBlock* Block) { XGameSaveProviderHandle NewProvider; HRESULT hResult = XGameSaveInitializeProviderResult(Block, &NewProvider); ProcessErrorCode(hResult, TEXT("InitializeProvider")); // if the user was asked to resolve a save (i.e. choose between one offline and a newer online one for example), and selected "Cancel" or "Choose Next Time" // hResult will be E_GS_USER_CANCELED *and* we'll have a valid Provider representing the old/offline one. It's not possible to close the Provider and return null // because otherwise the next time this is called we will get S_OK and the same Provider, with no resolve UI displayed until the application is restarted. PerUserSaveProviders.Add(User, NewProvider); return hResult; } ))
```

<a id="sym-1466840"></a>

## FGDKSaveGameSystem::InitSaveGameProviderAsync::__anon8225370f0202::__anon8225370f0302

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 119 · function

```
FGDKSaveGameSystem::InitSaveGameProviderAsync::__anon8225370f0202::__anon8225370f0302(XAsyncBlock* Block)
```

Лямбда AST · строки 119–127

```
118 Захват лямбды — [this, User, PrimaryServiceConfigId]
120 Объявляет — bool bSyncOnDemand = (GGDKSaveGameSyncOnDemand != 0);
122 Вызывает UE_LOGF(LogGDKSaveGame, Log, "Initializing save provider for user %ls...", *LexToString(User))
123 Объявляет — HRESULT hResult = XGameSaveInitializeProviderAsync(User, TCHAR_TO_UTF8(*PrimaryServiceConfigId), bSyncOnDemand, Block);
124 Вызывает ProcessErrorCode(hResult, TEXT("InitializeProviderInit"))
126 Возвращает hResult
```

<a id="sym-1466841"></a>

## FGDKSaveGameSystem::InitSaveGameProviderAsync::__anon8225370f0202::__anon8225370f0402

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 129 · function

```
FGDKSaveGameSystem::InitSaveGameProviderAsync::__anon8225370f0202::__anon8225370f0402(XAsyncBlock* Block)
```

Лямбда AST · строки 129–140

```
128 Захват лямбды — [this, User]
130 Объявляет — XGameSaveProviderHandle NewProvider;
131 Объявляет — HRESULT hResult = XGameSaveInitializeProviderResult(Block, &NewProvider);
132 Вызывает ProcessErrorCode(hResult, TEXT("InitializeProvider"))
137 Вызывает PerUserSaveProviders.Add(User, NewProvider)
139 Возвращает hResult
```

<a id="sym-1466842"></a>

## FGDKSaveGameSystem::LoadGameIfExistsAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 147 · function

```
void FGDKSaveGameSystem::LoadGameIfExistsAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

Передаёт управление LoadGameAsync с аргументами bAttemptToUseUI, Name, PlatformUserId, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 147–151

```
150 Вызывает LoadGameAsync(bAttemptToUseUI, Name, PlatformUserId, Callback)
```

<a id="sym-1466843"></a>

## FGDKSaveGameSystem::GetProviderForUserId

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 153 · function

```
XGameSaveProviderHandle FGDKSaveGameSystem::GetProviderForUserId(FPlatformUserId PlatformUserId)
```

AST · строки 153–173

```
155 Если (!IGDKRuntimeModule::Get().IsAvailable())
157   Возвращает nullptr
160 Объявляет — const FGDKUserHandle User = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformUserId);
161 Если (!User.IsValid())
163   Возвращает nullptr
166 Объявляет — XGameSaveProviderHandle* HandlePtr = PerUserSaveProviders.Find(User);
167 Если (HandlePtr == nullptr)
169   Возвращает nullptr
172 Возвращает (*HandlePtr)
```

<a id="sym-1466844"></a>

## FGDKSaveGameSystem::InternalGetSaveGameNamesAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 176 · function

```
UE::Tasks::FTask FGDKSaveGameSystem::InternalGetSaveGameNamesAsync(FPlatformUserId PlatformUserId,TSharedRef<TArray<FString>> FoundSaves,FSaveGameAsyncGetNamesCallback Callback,TSharedPtr<bool> OutResult)
```

AST · строки 176–255

```
179 Возвращает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, PlatformUserId, FoundSaves, Callback, OutResult]() { bool bSucceeded = false; // look up the provider first XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId); if (Provider != nullptr) { // enumerate the save game names HRESULT hResult = S_OK; if (GGDKUseXDKCompatibleSave == 0) { // GDK save game names are the container names themselves auto GatherGDKContainerInfo = [](const XGameSaveContainerInfo* ContainerInfo, void* Context) { if (ContainerInfo->name != nullptr && (FCStringAnsi::Strcmp(ContainerInfo->name, XDKCompatibleContainerName) != 0)) // ignore XDK compatible saves when we're not looking for them { TArray<FString>* FoundSavesPtr = (TArray<FString>*)Context; FoundSavesPtr->Add(FString(FUTF8ToTCHAR(ContainerInfo->name))); } return true; }; hResult = XGameSaveEnumerateContainerInfo(Provider, &FoundSaves.Get(), GatherGDKContainerInfo); ProcessErrorCode(hResult, TEXT("EnumerateContainerInfo")); } else if (DoesContainerExist(Provider, FString(XDKCompatibleContainerName))) { // XDK-compatible save game names are the blob names within the specifically-named container auto GatherXDKBlobInfo = [](const XGameSaveBlobInfo* BlobInfo, void* Context) { if (BlobInfo->name != nullptr) { TArray<FString>* FoundSavesPtr = (TArray<FString>*)Context; FoundSavesPtr->Add(FString(FUTF8ToTCHAR(BlobInfo->name))); } return true; }; // create the XDK-compatible container & enumerate all blobs XGameSaveContainerHandle Container = nullptr; hResult = XGameSaveCreateContainer(Provider, XDKCompatibleContainerName, &Container); ProcessErrorCode(hResult, TEXT("CreateContainer")); if (Container) { hResult = XGameSaveEnumerateBlobInfo(Container, &FoundSaves.Get(), GatherXDKBlobInfo); ProcessErrorCode(hResult, TEXT("EnumerateBlobInfo")); XGameSaveCloseContainer(Container); } } bSucceeded = SUCCEEDED(hResult); } // store the result, if requested if (OutResult.IsValid()) { *OutResult = bSucceeded; } // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [PlatformUserId, bSucceeded, Callback, FoundSaves]() { Callback(PlatformUserId, bSucceeded, FoundSaves.Get()); } ); } }, // prerequisite - init save provider InitSaveGameProviderAsync(PlatformUserId) )
```

<a id="sym-1466845"></a>

## FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 181 · function

```
FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502()
```

Лямбда AST · строки 181–251

```
180 Захват лямбды — [this, PlatformUserId, FoundSaves, Callback, OutResult]
182 Объявляет — bool bSucceeded = false;
185 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
186 Если (Provider != nullptr)
189   Объявляет — HRESULT hResult = S_OK;
190   Если (GGDKUseXDKCompatibleSave == 0)
193     Объявляет — auto GatherGDKContainerInfo = [](const XGameSaveContainerInfo* ContainerInfo, void* Context) { if (ContainerInfo->name != nullptr && (FCStringAnsi::Strcmp(ContainerInfo->name, XDKCompatibleContainerName) != 0)) // ignore XDK compatible saves when we're not looking for them { TArray<FString>* FoundSavesPtr = (TArray<FString>*)Context; FoundSavesPtr->Add(FString(FUTF8ToTCHAR(ContainerInfo->name))); } return true; };
203     Записывает в hResult значение XGameSaveEnumerateContainerInfo(Provider, &FoundSaves.Get(), GatherGDKContainerInfo)
204     Вызывает ProcessErrorCode(hResult, TEXT("EnumerateContainerInfo"))
206   Иначе
206     Если (DoesContainerExist(Provider, FString(XDKCompatibleContainerName)))
209       Объявляет — auto GatherXDKBlobInfo = [](const XGameSaveBlobInfo* BlobInfo, void* Context) { if (BlobInfo->name != nullptr) { TArray<FString>* FoundSavesPtr = (TArray<FString>*)Context; FoundSavesPtr->Add(FString(FUTF8ToTCHAR(BlobInfo->name))); } return true; };
220       Объявляет — XGameSaveContainerHandle Container = nullptr;
221       Записывает в hResult значение XGameSaveCreateContainer(Provider, XDKCompatibleContainerName, &Container)
222       Вызывает ProcessErrorCode(hResult, TEXT("CreateContainer"))
223       Если (Container)
225         Записывает в hResult значение XGameSaveEnumerateBlobInfo(Container, &FoundSaves.Get(), GatherXDKBlobInfo)
226         Вызывает ProcessErrorCode(hResult, TEXT("EnumerateBlobInfo"))
228         Вызывает XGameSaveCloseContainer(Container)
232   Записывает в bSucceeded значение SUCCEEDED(hResult)
236 Если (OutResult.IsValid())
238   Записывает в *OutResult значение bSucceeded
242 Если (Callback)
244   Вызывает OnAsyncComplete( [PlatformUserId, bSucceeded, Callback, FoundSaves]() { Callback(PlatformUserId, bSucceeded, FoundSaves.Get()); } )
```

<a id="sym-1466846"></a>

## FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502::__anon8225370f0602

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 194 · function

```
FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502::__anon8225370f0602(const XGameSaveContainerInfo* ContainerInfo, void* Context)
```

Лямбда AST · строки 194–201

```
193 Захват лямбды — []
195 Если (ContainerInfo->name != nullptr && (FCStringAnsi::Strcmp(ContainerInfo->name, XDKCompatibleContainerName) != 0))
197   Объявляет — TArray<FString>* FoundSavesPtr = (TArray<FString>*)Context;
198   Вызывает FoundSavesPtr->Add(FString(FUTF8ToTCHAR(ContainerInfo->name)))
200 Возвращает true
```

<a id="sym-1466847"></a>

## FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502::__anon8225370f0702

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 210 · function

```
FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502::__anon8225370f0702(const XGameSaveBlobInfo* BlobInfo, void* Context)
```

Лямбда AST · строки 210–217

```
209 Захват лямбды — []
211 Если (BlobInfo->name != nullptr)
213   Объявляет — TArray<FString>* FoundSavesPtr = (TArray<FString>*)Context;
214   Вызывает FoundSavesPtr->Add(FString(FUTF8ToTCHAR(BlobInfo->name)))
216 Возвращает true
```

<a id="sym-1466848"></a>

## FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502::__anon8225370f0802

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 246 · function

```
FGDKSaveGameSystem::InternalGetSaveGameNamesAsync::__anon8225370f0502::__anon8225370f0802()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [PlatformUserId, bSucceeded, Callback, FoundSaves]
247 Вызывает Callback(PlatformUserId, bSucceeded, FoundSaves.Get())
```

<a id="sym-1466849"></a>

## FGDKSaveGameSystem::InternalDoesSaveGameExistAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 258 · function

```
UE::Tasks::FTask FGDKSaveGameSystem::InternalDoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback,TSharedPtr<ESaveExistsResult> OutResult)
```

AST · строки 258–310

```
260 Объявляет — FString SlotName(Name);
263 Возвращает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, SlotName, PlatformUserId, Callback, OutResult]() { ESaveExistsResult Result = ESaveExistsResult::UnspecifiedError; // look up the provider first. failure to find the provider is a different failure reason to 'does not exist' XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId); if (Provider != nullptr) { FString ContainerName, BlobName; GetContainerAndBlobNames(ContainerName, BlobName, SlotName); UE_LOGF(LogGDKSaveGame, Display, "Looking for blob '%ls' in container '%ls'", *BlobName, *ContainerName); // enumerate the blobs in the container and see if the one we want exists XGameSaveContainerHandle Container = nullptr; HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container); ProcessErrorCode(hResult, TEXT("CreateContainer")); Result = ISaveGameSystem::ESaveExistsResult::DoesNotExist; if (Container) { uint32 DataSize = 0; Result = GetBlobInfoByName(Container, BlobName, DataSize); XGameSaveCloseContainer(Container); } } // store the result, if requested if (OutResult.IsValid()) { *OutResult = Result; } // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, Result, Callback]() { Callback(SlotName, PlatformUserId, Result); } ); } }, // prerequisite - init save provider InitSaveGameProviderAsync(PlatformUserId) )
```

<a id="sym-1466850"></a>

## FGDKSaveGameSystem::InternalDoesSaveGameExistAsync::__anon8225370f0902

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 265 · function

```
FGDKSaveGameSystem::InternalDoesSaveGameExistAsync::__anon8225370f0902()
```

Лямбда AST · строки 265–306

```
264 Захват лямбды — [this, SlotName, PlatformUserId, Callback, OutResult]
266 Объявляет — ESaveExistsResult Result = ESaveExistsResult::UnspecifiedError;
269 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
270 Если (Provider != nullptr)
272   Объявляет — FString ContainerName, BlobName;
273   Вызывает GetContainerAndBlobNames(ContainerName, BlobName, SlotName)
274   Вызывает UE_LOGF(LogGDKSaveGame, Display, "Looking for blob '%ls' in container '%ls'", *BlobName, *ContainerName)
277   Объявляет — XGameSaveContainerHandle Container = nullptr;
278   Объявляет — HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container);
279   Вызывает ProcessErrorCode(hResult, TEXT("CreateContainer"))
281   Записывает в Result значение ISaveGameSystem::ESaveExistsResult::DoesNotExist
282   Если (Container)
284     Объявляет — uint32 DataSize = 0;
285     Записывает в Result значение GetBlobInfoByName(Container, BlobName, DataSize)
286     Вызывает XGameSaveCloseContainer(Container)
291 Если (OutResult.IsValid())
293   Записывает в *OutResult значение Result
297 Если (Callback)
299   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, Result, Callback]() { Callback(SlotName, PlatformUserId, Result); } )
```

<a id="sym-1466851"></a>

## FGDKSaveGameSystem::InternalDoesSaveGameExistAsync::__anon8225370f0902::__anon8225370f0a02

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 301 · function

```
FGDKSaveGameSystem::InternalDoesSaveGameExistAsync::__anon8225370f0902::__anon8225370f0a02()
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [SlotName, PlatformUserId, Result, Callback]
302 Вызывает Callback(SlotName, PlatformUserId, Result)
```

<a id="sym-1466852"></a>

## FGDKSaveGameSystem::InternalSaveGameAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 313 · function

```
UE::Tasks::FTask FGDKSaveGameSystem::InternalSaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback,TSharedPtr<bool> OutResult)
```

AST · строки 313–386

```
315 Объявляет — FString SlotName(Name);
318 Возвращает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, SlotName, PlatformUserId, Data, Callback, OutResult]() { bool bSucceeded = false; // look up the provider first XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId); if (Provider != nullptr) { FString ContainerName, BlobName; GetContainerAndBlobNames(ContainerName, BlobName, SlotName); UE_LOGF(LogGDKSaveGame, Display, "Saving Blob '%ls' in Container '%ls'...", *BlobName, *ContainerName); XGameSaveContainerHandle Container = nullptr; XGameSaveUpdateHandle Update = nullptr; // create the container object (or open existing) HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container); ProcessErrorCode(hResult, TEXT("CreateContainer")); if (SUCCEEDED(hResult)) { hResult = XGameSaveCreateUpdate(Container, TCHAR_TO_UTF8(*ContainerName), &Update); ProcessErrorCode(hResult, TEXT("CreateUpdate")); } if (SUCCEEDED(hResult)) { hResult = XGameSaveSubmitBlobWrite(Update, TCHAR_TO_UTF8(*BlobName), Data->GetData(), Data->Num()); ProcessErrorCode(hResult, TEXT("SubmitBlobWrite")); } if (SUCCEEDED(hResult)) { hResult = XGameSaveSubmitUpdate(Update); ProcessErrorCode(hResult, TEXT("SubmitUpdate")); } if (Update) { XGameSaveCloseUpdate(Update); } if (Container) { XGameSaveCloseContainer(Container); } bSucceeded = SUCCEEDED(hResult); } // store the result, if requested if (OutResult.IsValid()) { *OutResult = bSucceeded; } // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bSucceeded, Callback]() { Callback(SlotName, PlatformUserId, bSucceeded); } ); } }, // prerequisite - init save provider InitSaveGameProviderAsync(PlatformUserId) )
```

<a id="sym-1466853"></a>

## FGDKSaveGameSystem::InternalSaveGameAsync::__anon8225370f0b02

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 320 · function

```
FGDKSaveGameSystem::InternalSaveGameAsync::__anon8225370f0b02()
```

Лямбда AST · строки 320–382

```
319 Захват лямбды — [this, SlotName, PlatformUserId, Data, Callback, OutResult]
321 Объявляет — bool bSucceeded = false;
324 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
325 Если (Provider != nullptr)
327   Объявляет — FString ContainerName, BlobName;
328   Вызывает GetContainerAndBlobNames(ContainerName, BlobName, SlotName)
329   Вызывает UE_LOGF(LogGDKSaveGame, Display, "Saving Blob '%ls' in Container '%ls'...", *BlobName, *ContainerName)
331   Объявляет — XGameSaveContainerHandle Container = nullptr;
332   Объявляет — XGameSaveUpdateHandle Update = nullptr;
335   Объявляет — HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container);
336   Вызывает ProcessErrorCode(hResult, TEXT("CreateContainer"))
338   Если (SUCCEEDED(hResult))
340     Записывает в hResult значение XGameSaveCreateUpdate(Container, TCHAR_TO_UTF8(*ContainerName), &Update)
341     Вызывает ProcessErrorCode(hResult, TEXT("CreateUpdate"))
343   Если (SUCCEEDED(hResult))
345     Записывает в hResult значение XGameSaveSubmitBlobWrite(Update, TCHAR_TO_UTF8(*BlobName), Data->GetData(), Data->Num())
346     Вызывает ProcessErrorCode(hResult, TEXT("SubmitBlobWrite"))
348   Если (SUCCEEDED(hResult))
350     Записывает в hResult значение XGameSaveSubmitUpdate(Update)
351     Вызывает ProcessErrorCode(hResult, TEXT("SubmitUpdate"))
354   Если (Update)
356     Вызывает XGameSaveCloseUpdate(Update)
358   Если (Container)
360     Вызывает XGameSaveCloseContainer(Container)
363   Записывает в bSucceeded значение SUCCEEDED(hResult)
367 Если (OutResult.IsValid())
369   Записывает в *OutResult значение bSucceeded
373 Если (Callback)
375   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bSucceeded, Callback]() { Callback(SlotName, PlatformUserId, bSucceeded); } )
```

<a id="sym-1466854"></a>

## FGDKSaveGameSystem::InternalSaveGameAsync::__anon8225370f0b02::__anon8225370f0c02

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 377 · function

```
FGDKSaveGameSystem::InternalSaveGameAsync::__anon8225370f0b02::__anon8225370f0c02()
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [SlotName, PlatformUserId, bSucceeded, Callback]
378 Вызывает Callback(SlotName, PlatformUserId, bSucceeded)
```

<a id="sym-1466855"></a>

## FGDKSaveGameSystem::InternalLoadGameAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 389 · function

```
UE::Tasks::FTask FGDKSaveGameSystem::InternalLoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<TArray<uint8>> Data,FSaveGameAsyncLoadCompleteCallback Callback,TSharedPtr<bool> OutResult)
```

AST · строки 389–468

```
391 Объявляет — FString SlotName(Name);
394 Возвращает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, SlotName, PlatformUserId, Data, Callback, OutResult]() { bool bSucceeded = false; // look up the provider first XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId); if (Provider != nullptr) { FString ContainerName, BlobName; GetContainerAndBlobNames(ContainerName, BlobName, SlotName); UE_LOGF(LogGDKSaveGame, Display, "Loading blob '%ls' from container '%ls'...", *BlobName, *ContainerName); if (DoesContainerExist(Provider, ContainerName)) { // create the container object (or open existing) XGameSaveContainerHandle Container = nullptr; HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container); ProcessErrorCode(hResult, TEXT("CreateContainer")); // read the blob uint32 DataSize = 0; if (Container != nullptr && GetBlobInfoByName(Container, BlobName, DataSize) == ISaveGameSystem::ESaveExistsResult::OK) { uint32 AllocationSize = DataSize; AllocationSize += BlobName.Len() + 1; // +1 for null AllocationSize += sizeof(XGameSaveBlob); // header FTCHARToUTF8 BlobNameUTF8(*BlobName); const char* BlobNames[] = { BlobNameUTF8.Get() }; uint32 BlobCount = 1; XGameSaveBlob* Blob = (XGameSaveBlob*)FMemory::Malloc(AllocationSize); hResult = XGameSaveReadBlobData(Container, BlobNames, &BlobCount, AllocationSize, Blob); ProcessErrorCode(hResult, TEXT("ReadBlobData")); UE_CLOGF(BlobCount != 1, LogGDKSaveGame, Error, "Expected 1 blob, but got %d", BlobCount); if (SUCCEEDED(hResult) && BlobCount == 1) { int32 Offset = Data->AddUninitialized(Blob->info.size); FMemory::Memcpy(Data->GetData() + Offset, Blob->data, Blob->info.size); bSucceeded = true; } FMemory::Free(Blob); } if (Container) { XGameSaveCloseContainer(Container); } } } // store the result, if requested if (OutResult.IsValid()) { *OutResult = bSucceeded; } // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bSucceeded, Callback, Data]() { Callback(SlotName, PlatformUserId, bSucceeded, Data.Get()); } ); } }, // prerequisite - init save provider InitSaveGameProviderAsync(PlatformUserId) )
```

<a id="sym-1466856"></a>

## FGDKSaveGameSystem::InternalLoadGameAsync::__anon8225370f0d02

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 396 · function

```
FGDKSaveGameSystem::InternalLoadGameAsync::__anon8225370f0d02()
```

Лямбда AST · строки 396–464

```
395 Захват лямбды — [this, SlotName, PlatformUserId, Data, Callback, OutResult]
397 Объявляет — bool bSucceeded = false;
400 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
401 Если (Provider != nullptr)
403   Объявляет — FString ContainerName, BlobName;
404   Вызывает GetContainerAndBlobNames(ContainerName, BlobName, SlotName)
405   Вызывает UE_LOGF(LogGDKSaveGame, Display, "Loading blob '%ls' from container '%ls'...", *BlobName, *ContainerName)
407   Если (DoesContainerExist(Provider, ContainerName))
410     Объявляет — XGameSaveContainerHandle Container = nullptr;
411     Объявляет — HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container);
412     Вызывает ProcessErrorCode(hResult, TEXT("CreateContainer"))
415     Объявляет — uint32 DataSize = 0;
416     Если (Container != nullptr && GetBlobInfoByName(Container, BlobName, DataSize) == ISaveGameSystem::ESaveExistsResult::OK)
418       Объявляет — uint32 AllocationSize = DataSize;
419       Обновляет AllocationSize операцией += с BlobName.Len() + 1
420       Обновляет AllocationSize операцией += с sizeof(XGameSaveBlob)
422       Объявляет — FTCHARToUTF8 BlobNameUTF8(*BlobName);
423       Объявляет — const char* BlobNames[] = { BlobNameUTF8.Get() };
425       Объявляет — uint32 BlobCount = 1;
426       Объявляет — XGameSaveBlob* Blob = (XGameSaveBlob*)FMemory::Malloc(AllocationSize);
427       Записывает в hResult значение XGameSaveReadBlobData(Container, BlobNames, &BlobCount, AllocationSize, Blob)
428       Вызывает ProcessErrorCode(hResult, TEXT("ReadBlobData"))
430       Вызывает UE_CLOGF(BlobCount != 1, LogGDKSaveGame, Error, "Expected 1 blob, but got %d", BlobCount)
431       Если (SUCCEEDED(hResult) && BlobCount == 1)
433         Объявляет — int32 Offset = Data->AddUninitialized(Blob->info.size);
434         Вызывает FMemory::Memcpy(Data->GetData() + Offset, Blob->data, Blob->info.size)
435         Записывает в bSucceeded значение true
438       Вызывает FMemory::Free(Blob)
441     Если (Container)
443       Вызывает XGameSaveCloseContainer(Container)
449 Если (OutResult.IsValid())
451   Записывает в *OutResult значение bSucceeded
455 Если (Callback)
457   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bSucceeded, Callback, Data]() { Callback(SlotName, PlatformUserId, bSucceeded, Data.Get()); } )
```

<a id="sym-1466857"></a>

## FGDKSaveGameSystem::InternalLoadGameAsync::__anon8225370f0d02::__anon8225370f0e02

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 459 · function

```
FGDKSaveGameSystem::InternalLoadGameAsync::__anon8225370f0d02::__anon8225370f0e02()
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [SlotName, PlatformUserId, bSucceeded, Callback, Data]
460 Вызывает Callback(SlotName, PlatformUserId, bSucceeded, Data.Get())
```

<a id="sym-1466858"></a>

## FGDKSaveGameSystem::InternalDeleteGameAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 471 · function

```
UE::Tasks::FTask FGDKSaveGameSystem::InternalDeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback,TSharedPtr<bool> OutResult)
```

AST · строки 471–563

```
473 Объявляет — FString SlotName(Name);
476 Возвращает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, SlotName, PlatformUserId, Callback, OutResult]() { bool bSucceeded = false; // look up the provider first XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId); if (Provider != nullptr) { FString ContainerName, BlobName; GetContainerAndBlobNames(ContainerName, BlobName, SlotName); UE_LOGF(LogGDKSaveGame, Display, "Deleting blob '%ls' from container '%ls'...", *BlobName, *ContainerName); XGameSaveContainerHandle Container = nullptr; XGameSaveUpdateHandle Update = nullptr; if (DoesContainerExist(Provider, ContainerName)) { // create the container object (or open existing) HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container); ProcessErrorCode(hResult, TEXT("CreateContainer")); uint32 DataSize = 0; if (GetBlobInfoByName(Container, BlobName, DataSize) == ISaveGameSystem::ESaveExistsResult::OK) { if (SUCCEEDED(hResult)) { hResult = XGameSaveCreateUpdate(Container, TCHAR_TO_UTF8(*ContainerName), &Update); ProcessErrorCode(hResult, TEXT("CreateUpdate")); } if (SUCCEEDED(hResult)) { hResult = XGameSaveSubmitBlobDelete(Update, TCHAR_TO_UTF8(*BlobName)); ProcessErrorCode(hResult, TEXT("SubmitBlobDelete")); } if (SUCCEEDED(hResult)) { hResult = XGameSaveSubmitUpdate(Update); ProcessErrorCode(hResult, TEXT("SubmitUpdate")); } if (Update) { XGameSaveCloseUpdate(Update); } } uint32 NumBlobsRemaining = GetNumBlobsInContainer(Container); if (Container) { XGameSaveCloseContainer(Container); } bSucceeded = SUCCEEDED(hResult); // delete the container if it is now empty if (NumBlobsRemaining == 0) { UE_LOGF(LogGDKSaveGame, Display, "Deleting empty container '%ls'...", *ContainerName); hResult = XGameSaveDeleteContainer(Provider, TCHAR_TO_UTF8(*ContainerName)); ProcessErrorCode(hResult, TEXT("DeleteContainer")); } } } // store the result, if requested if (OutResult.IsValid()) { *OutResult = bSucceeded; } // trigger the callback on the game thread if (Callback) { OnAsyncComplete( [SlotName, PlatformUserId, bSucceeded, Callback]() { Callback(SlotName, PlatformUserId, bSucceeded); } ); } }, // prerequisite - init save provider InitSaveGameProviderAsync(PlatformUserId) )
```

<a id="sym-1466859"></a>

## FGDKSaveGameSystem::InternalDeleteGameAsync::__anon8225370f0f02

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 478 · function

```
FGDKSaveGameSystem::InternalDeleteGameAsync::__anon8225370f0f02()
```

Лямбда AST · строки 478–559

```
477 Захват лямбды — [this, SlotName, PlatformUserId, Callback, OutResult]
479 Объявляет — bool bSucceeded = false;
482 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
483 Если (Provider != nullptr)
485   Объявляет — FString ContainerName, BlobName;
486   Вызывает GetContainerAndBlobNames(ContainerName, BlobName, SlotName)
487   Вызывает UE_LOGF(LogGDKSaveGame, Display, "Deleting blob '%ls' from container '%ls'...", *BlobName, *ContainerName)
489   Объявляет — XGameSaveContainerHandle Container = nullptr;
490   Объявляет — XGameSaveUpdateHandle Update = nullptr;
492   Если (DoesContainerExist(Provider, ContainerName))
495     Объявляет — HRESULT hResult = XGameSaveCreateContainer(Provider, TCHAR_TO_UTF8(*ContainerName), &Container);
496     Вызывает ProcessErrorCode(hResult, TEXT("CreateContainer"))
498     Объявляет — uint32 DataSize = 0;
499     Если (GetBlobInfoByName(Container, BlobName, DataSize) == ISaveGameSystem::ESaveExistsResult::OK)
501       Если (SUCCEEDED(hResult))
503         Записывает в hResult значение XGameSaveCreateUpdate(Container, TCHAR_TO_UTF8(*ContainerName), &Update)
504         Вызывает ProcessErrorCode(hResult, TEXT("CreateUpdate"))
506       Если (SUCCEEDED(hResult))
508         Записывает в hResult значение XGameSaveSubmitBlobDelete(Update, TCHAR_TO_UTF8(*BlobName))
509         Вызывает ProcessErrorCode(hResult, TEXT("SubmitBlobDelete"))
511       Если (SUCCEEDED(hResult))
513         Записывает в hResult значение XGameSaveSubmitUpdate(Update)
514         Вызывает ProcessErrorCode(hResult, TEXT("SubmitUpdate"))
517       Если (Update)
519         Вызывает XGameSaveCloseUpdate(Update)
523     Объявляет — uint32 NumBlobsRemaining = GetNumBlobsInContainer(Container);
524     Если (Container)
526       Вызывает XGameSaveCloseContainer(Container)
529     Записывает в bSucceeded значение SUCCEEDED(hResult)
532     Если (NumBlobsRemaining == 0)
534       Вызывает UE_LOGF(LogGDKSaveGame, Display, "Deleting empty container '%ls'...", *ContainerName)
535       Записывает в hResult значение XGameSaveDeleteContainer(Provider, TCHAR_TO_UTF8(*ContainerName))
536       Вызывает ProcessErrorCode(hResult, TEXT("DeleteContainer"))
543 Если (OutResult.IsValid())
545   Записывает в *OutResult значение bSucceeded
550 Если (Callback)
552   Вызывает OnAsyncComplete( [SlotName, PlatformUserId, bSucceeded, Callback]() { Callback(SlotName, PlatformUserId, bSucceeded); } )
```

<a id="sym-1466860"></a>

## FGDKSaveGameSystem::InternalDeleteGameAsync::__anon8225370f0f02::__anon8225370f1002

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 554 · function

```
FGDKSaveGameSystem::InternalDeleteGameAsync::__anon8225370f0f02::__anon8225370f1002()
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — [SlotName, PlatformUserId, bSucceeded, Callback]
555 Вызывает Callback(SlotName, PlatformUserId, bSucceeded)
```

<a id="sym-1466861"></a>

## FGDKSaveGameSystem::InitAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 567 · function

```
void FGDKSaveGameSystem::InitAsync(bool bAttemptToUseUI,FPlatformUserId PlatformUserId,FSaveGameAsyncInitCompleteCallback Callback)
```

AST · строки 567–591

```
570 Вызывает AsyncTaskPipe.Launch(UE_SOURCE_LOCATION, [this, PlatformUserId, Callback] { // get the save provider handle XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId); bool bSuccess = (Provider != nullptr); //trigger the callback on the game thread if (Callback) { OnAsyncComplete( [PlatformUserId, bSuccess, Callback]() { Callback(PlatformUserId, bSuccess); } ); } }, // prerequisite - init save provider InitSaveGameProviderAsync(PlatformUserId) )
```

<a id="sym-1466862"></a>

## FGDKSaveGameSystem::InitAsync::__anon8225370f1102

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 572 · function

```
FGDKSaveGameSystem::InitAsync::__anon8225370f1102
```

Лямбда AST · строки 572–587

```
571 Захват лямбды — [this, PlatformUserId, Callback]
574 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
575 Объявляет — bool bSuccess = (Provider != nullptr);
578 Если (Callback)
580   Вызывает OnAsyncComplete( [PlatformUserId, bSuccess, Callback]() { Callback(PlatformUserId, bSuccess); } )
```

<a id="sym-1466863"></a>

## FGDKSaveGameSystem::InitAsync::__anon8225370f1102::__anon8225370f1202

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 582 · function

```
FGDKSaveGameSystem::InitAsync::__anon8225370f1102::__anon8225370f1202()
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [PlatformUserId, bSuccess, Callback]
583 Вызывает Callback(PlatformUserId, bSuccess)
```

<a id="sym-1466864"></a>

## FGDKSaveGameSystem::WaitForAsyncTask

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 595 · function

```
void FGDKSaveGameSystem::WaitForAsyncTask(UE::Tasks::FTask AsyncSaveTask)
```

AST · строки 595–614

```
598 Если (IsInGameThread())
601   Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
602   Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
604   Цикл с условием — while (!AsyncSaveTask.IsCompleted())
606     Вызывает FPlatformMisc::PumpMessagesOutsideMainLoop()
609 Иначе
612   Вызывает AsyncSaveTask.Wait()
```

<a id="sym-1466865"></a>

## FGDKSaveGameSystem::GetContainerAndBlobNames

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 618 · function

```
void FGDKSaveGameSystem::GetContainerAndBlobNames(FString & OutContainerName,FString & OutBlobName,const FString & InSaveName)
```

AST · строки 618–630

```
620 Если (GGDKUseXDKCompatibleSave)
622   Записывает в OutContainerName значение XDKCompatibleContainerName
623   Записывает в OutBlobName значение InSaveName
625 Иначе
627   Записывает в OutContainerName значение SanitizeContainerName(*InSaveName)
628   Записывает в OutBlobName значение DefaultBlobName
```

<a id="sym-1466866"></a>

## FGDKSaveGameSystem::SanitizeContainerName

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 633 · function

```
FString FGDKSaveGameSystem::SanitizeContainerName(const TCHAR * Name)
```

AST · строки 633–648

```
635 Объявляет — TCHAR ContainerName[MaxContainerName];
636 Объявляет — int WriteIdx = 0;
637 Цикл с условием — while( WriteIdx < (MaxContainerName-1) && *Name != '\0')
639   Если (FChar::IsAlnum(*Name) || *Name == '_' || *Name == '-')
641     Записывает в ContainerName[WriteIdx++] значение *Name
643   Операция — Name++
645 Записывает в ContainerName[WriteIdx++] значение '\0'
647 Возвращает (ContainerName[0] == '\0') ? TEXT("Default") : ContainerName
```

<a id="sym-1466867"></a>

## FGDKSaveGameSystem::GetBlobInfoByName

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 652 · function

```
ISaveGameSystem::ESaveExistsResult FGDKSaveGameSystem::GetBlobInfoByName(XGameSaveContainerHandle InContainer,const FString & InBlobName,uint32 & OutDataSize)
```

AST · строки 652–706

```
655 Операция — struct FBlobEnumData { FBlobEnumData( const FString& InName, XGameSaveContainerHandle InContainer ) : Container(InContainer), Name(*InName), Size(0), bFound(false) {} XGameSaveContainerHandle Container; FTCHARToUTF8 Name; uint32 Size; bool bFound; void Enumerate() { HRESULT hResult = XGameSaveEnumerateBlobInfo( Container, this, []( const XGameSaveBlobInfo* Info, void* Context ) { FBlobEnumData* BlobEnumData = (FBlobEnumData*)Context; if (FCStringAnsi::Strcmp(Info->name, BlobEnumData->Name.Get()) == 0) //NB. blob names are case-sensitive { BlobEnumData->Size = Info->size; BlobEnumData->bFound = true; return false; } return true; }); FGDKSaveGameSystem::ProcessErrorCode(hResult, TEXT("EnumerateBlobInfo")); } }
688 Объявляет — FBlobEnumData BlobEnumData(InBlobName, InContainer);
690 Вызывает BlobEnumData.Enumerate()
692 Если (BlobEnumData.bFound)
694   Вызывает UE_LOGF(LogGDKSaveGame, Display, "Found blob '%ls' - %d bytes", *InBlobName, BlobEnumData.Size )
696   Записывает в OutDataSize значение BlobEnumData.Size
697   Возвращает ISaveGameSystem::ESaveExistsResult::OK
699 Иначе
701   Вызывает UE_LOGF(LogGDKSaveGame, Display, "Blob '%ls' not found", *InBlobName )
703   Записывает в OutDataSize значение 0
704   Возвращает ISaveGameSystem::ESaveExistsResult::DoesNotExist
```

<a id="sym-1466868"></a>

## FGDKSaveGameSystem::GetBlobInfoByName::FBlobEnumData::FBlobEnumData

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 657 · function

```
FGDKSaveGameSystem::GetBlobInfoByName::FBlobEnumData::FBlobEnumData(const FString & InName,XGameSaveContainerHandle InContainer)
```

AST · строки 657–662

```
657 Инициализирует — : Container(InContainer), Name(*InName), Size(0), bFound(false)
662 Пустое тело функции.
```

<a id="sym-1466869"></a>

## FGDKSaveGameSystem::GetBlobInfoByName::FBlobEnumData::Enumerate

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 669 · function

```
void FGDKSaveGameSystem::GetBlobInfoByName::FBlobEnumData::Enumerate()
```

AST · строки 669–684

```
671 Объявляет — HRESULT hResult = XGameSaveEnumerateBlobInfo( Container, this, []( const XGameSaveBlobInfo* Info, void* Context ) { FBlobEnumData* BlobEnumData = (FBlobEnumData*)Context; if (FCStringAnsi::Strcmp(Info->name, BlobEnumData->Name.Get()) == 0) //NB. blob names are case-sensitive { BlobEnumData->Size = Info->size; BlobEnumData->bFound = true; return false; } return true; });
683 Вызывает FGDKSaveGameSystem::ProcessErrorCode(hResult, TEXT("EnumerateBlobInfo"))
```

<a id="sym-1466870"></a>

## FGDKSaveGameSystem::GetBlobInfoByName::FBlobEnumData::Enumerate::__anon8225370f1302

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 672 · function

```
FGDKSaveGameSystem::GetBlobInfoByName::FBlobEnumData::Enumerate::__anon8225370f1302( const XGameSaveBlobInfo* Info, void* Context )
```

Лямбда AST · строки 672–681

```
671 Захват лямбды — []
673 Объявляет — FBlobEnumData* BlobEnumData = (FBlobEnumData*)Context;
674 Если (FCStringAnsi::Strcmp(Info->name, BlobEnumData->Name.Get()) == 0)
676   Записывает в BlobEnumData->Size значение Info->size
677   Записывает в BlobEnumData->bFound значение true
678   Возвращает false
680 Возвращает true
```

<a id="sym-1466871"></a>

## FGDKSaveGameSystem::GetNumBlobsInContainer

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 709 · function

```
uint32 FGDKSaveGameSystem::GetNumBlobsInContainer(XGameSaveContainerHandle InContainer)
```

AST · строки 709–720

```
711 Объявляет — uint32 Result = 0;
712 Объявляет — HRESULT hResult = XGameSaveEnumerateBlobInfo( InContainer, &Result, []( const XGameSaveBlobInfo* Info, void* Context ) { (*static_cast<uint32*>(Context))++; return true; });
717 Вызывает ProcessErrorCode(hResult, TEXT("EnumerateBlobInfo"))
719 Возвращает Result
```

<a id="sym-1466872"></a>

## FGDKSaveGameSystem::GetNumBlobsInContainer::__anon8225370f1402

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 713 · function

```
FGDKSaveGameSystem::GetNumBlobsInContainer::__anon8225370f1402( const XGameSaveBlobInfo* Info, void* Context )
```

Лямбда AST · строки 713–716

```
712 Захват лямбды — []
714 Операция — (*static_cast<uint32*>(Context))++
715 Возвращает true
```

<a id="sym-1466873"></a>

## FGDKSaveGameSystem::DoesContainerExist

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 723 · function

```
bool FGDKSaveGameSystem::DoesContainerExist(XGameSaveProviderHandle InProvider,const FString & InContainerName)
```

AST · строки 723–735

```
725 Объявляет — bool bContainerExists = false;
726 Объявляет — HRESULT hResult = XGameSaveGetContainerInfo( InProvider, TCHAR_TO_UTF8(*InContainerName), &bContainerExists, [](const XGameSaveContainerInfo* Container, void* Context) //NB. container names are case sensitive { (*static_cast<bool*>(Context)) = true; return true; });
731 Вызывает ProcessErrorCode(hResult, TEXT("ContainerInfo") )
733 Вызывает UE_CLOGF(!bContainerExists, LogGDKSaveGame, Log, "Container '%ls' not found", *InContainerName )
734 Возвращает bContainerExists
```

<a id="sym-1466874"></a>

## FGDKSaveGameSystem::DoesContainerExist::__anon8225370f1502

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 727 · function

```
FGDKSaveGameSystem::DoesContainerExist::__anon8225370f1502(const XGameSaveContainerInfo* Container, void* Context)
```

Лямбда AST · строки 727–730

```
726 Захват лямбды — []
728 Записывает в (*static_cast<bool*>(Context)) значение true
729 Возвращает true
```

<a id="sym-1466875"></a>

## FGDKSaveGameSystem::ProcessErrorCode

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 738 · function

```
void FGDKSaveGameSystem::ProcessErrorCode(HRESULT Result,const TCHAR * Msg)
```

AST · строки 738–753

```
740 Выбор ветви — switch(Result)
742   Ветка S_OK
742     Завершает вызов без значения
743   Ветка E_GS_NO_ACCESS
743     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_NO_ACCESS: SCID, TitleID or package identity may not be set up correctly.", Msg)
743     Выходит из ближайшего цикла или switch — break;
744   Ветка E_GS_OUT_OF_LOCAL_STORAGE
744     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_OUT_OF_LOCAL_STORAGE.", Msg)
744     Выходит из ближайшего цикла или switch — break;
745   Ветка E_GS_UPDATE_TOO_BIG
745     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_UPDATE_TOO_BIG: reduce the savegame size", Msg)
745     Выходит из ближайшего цикла или switch — break;
746   Ветка E_GS_QUOTA_EXCEEDED
746     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_QUOTA_EXCEEDED: reduce the savegame size", Msg)
746     Выходит из ближайшего цикла или switch — break;
747   Ветка E_GS_CONTAINER_NOT_IN_SYNC
747     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_CONTAINER_NOT_IN_SYNC", Msg)
747     Выходит из ближайшего цикла или switch — break;
748   Ветка E_GS_CONTAINER_SYNC_FAILED
748     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_CONTAINER_SYNC_FAILED", Msg)
748     Выходит из ближайшего цикла или switch — break;
749   Ветка E_GS_HANDLE_EXPIRED
749     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_HANDLE_EXPIRED", Msg)
749     Выходит из ближайшего цикла или switch — break;
750   Ветка E_GS_USER_CANCELED
750     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: E_GS_USER_CANCELED", Msg)
750     Выходит из ближайшего цикла или switch — break;
751   Ветка default
751     Вызывает UE_LOGF(LogGDKSaveGame, Error, "%ls: Failed 0x%X", Msg, Result )
751     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1466876"></a>

## FGDKSaveGameSystem::DebugListSavesForAllUsers

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 755 · function

```
void FGDKSaveGameSystem::DebugListSavesForAllUsers()
```

AST · строки 755–764

```
757 Объявляет — TArray<FGDKUserHandle> AllUserHandles = IGDKRuntimeModule::Get().GetAllUserHandles();
758 Перебор — for (FGDKUserHandle UserHandle : AllUserHandles )
760   Объявляет — const FPlatformUserId PlatformUserId = IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(UserHandle);
761   Объявляет — const int32 UserIndex = FPlatformMisc::GetUserIndexForPlatformUser(PlatformUserId);
762   Вызывает DebugListSavesForUser(UserIndex)
```

<a id="sym-1466877"></a>

## FGDKSaveGameSystem::DebugListSavesForUser

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 766 · function

```
void FGDKSaveGameSystem::DebugListSavesForUser(const int32 UserIndex)
```

AST · строки 766–819

```
768 Объявляет — const FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(UserIndex);
769 Объявляет — XGameSaveProviderHandle Provider = GetProviderForUserId(PlatformUserId);
770 Если (Provider == nullptr)
772   Завершает вызов без значения
775 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
777 Объявляет — auto DumpContainerInfo = []( const XGameSaveContainerInfo* Info, void* Context ) { bool bIsXDKCompatibleContainer = Info->name && (FCStringAnsi::Strcmp( Info->name, XDKCompatibleContainerName ) == 0); FDateTime ModifiedTime = FDateTime::FromUnixTimestamp(Info->lastModifiedTime); FString ModifiedAgo = (FDateTime::UtcNow() - ModifiedTime).ToString(TEXT("%dd %hh %mmin %ss ago")); ModifiedAgo.RemoveFromStart(TEXT("+")); UE_LOGF(LogGDKSaveGame, Display, "\t%lsContainer: '%ls' %lld bytes (%ls)", bIsXDKCompatibleContainer ? TEXT("XDK-Compatible ") : TEXT(""), Info->name ? UTF8_TO_TCHAR(Info->name) : TEXT("<null>"), Info->totalSize, Info->needsSync ? TEXT("needs sync") : TEXT("synced")); if (Info->name != nullptr) { // create this container XGameSaveContainerHandle Container = nullptr; HRESULT hResult = XGameSaveCreateContainer( (XGameSaveProviderHandle)Context, Info->name, &Container ); ProcessErrorCode( hResult, *FString::Printf( TEXT("cannot create save game container for %s"), UTF8_TO_TCHAR(Info->name) ) ); // enumerate all blobs if (Container) { auto DumpBlobInfo = []( const XGameSaveBlobInfo* Info, void* Context ) { UE_LOGF( LogGDKSaveGame, Display, "\t\tBlob: '%ls' %d bytes", Info->name ? UTF8_TO_TCHAR(Info->name) : TEXT("<null>"), Info->size ); return true; }; hResult = XGameSaveEnumerateBlobInfo( Container, nullptr, DumpBlobInfo ); ProcessErrorCode( hResult, *FString::Printf( TEXT("cannot enumerate save games for container '%s'"), UTF8_TO_TCHAR(Info->name) ) ); XGameSaveCloseContainer(Container); } } UE_LOGF(LogGDKSaveGame, Display, "\tLast modified: %ls  (%ls)", *ModifiedAgo, *ModifiedTime.ToString()); UE_LOGF(LogGDKSaveGame, Display, "" ); return true; };
813 Вызывает UE_LOGF(LogGDKSaveGame, Display, "*** User %d save data (%ls) ***", UserIndex, *LexToString(IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformUserId)) )
814 Вызывает UE_LOGF(LogGDKSaveGame, Display, "" )
815 Объявляет — HRESULT hResult = XGameSaveEnumerateContainerInfo( Provider, (void*)Provider, DumpContainerInfo );
816 Вызывает ProcessErrorCode( hResult, TEXT("cannot enumerate save game containers") )
817 Вызывает UE_LOGF(LogGDKSaveGame, Display, "********" )
818 Вызывает UE_LOGF(LogGDKSaveGame, Display, "" )
```

<a id="sym-1466878"></a>

## FGDKSaveGameSystem::DebugListSavesForUser::__anon8225370f1602

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 778 · function

```
FGDKSaveGameSystem::DebugListSavesForUser::__anon8225370f1602( const XGameSaveContainerInfo* Info, void* Context )
```

Лямбда AST · строки 778–810

```
777 Захват лямбды — []
779 Объявляет — bool bIsXDKCompatibleContainer = Info->name && (FCStringAnsi::Strcmp( Info->name, XDKCompatibleContainerName ) == 0);
780 Объявляет — FDateTime ModifiedTime = FDateTime::FromUnixTimestamp(Info->lastModifiedTime);
781 Объявляет — FString ModifiedAgo = (FDateTime::UtcNow() - ModifiedTime).ToString(TEXT("%dd %hh %mmin %ss ago"));
782 Вызывает ModifiedAgo.RemoveFromStart(TEXT("+"))
784 Вызывает UE_LOGF(LogGDKSaveGame, Display, "\t%lsContainer: '%ls' %lld bytes (%ls)", bIsXDKCompatibleContainer ? TEXT("XDK-Compatible ") : TEXT(""), Info->name ? UTF8_TO_TCHAR(Info->name) : TEXT("<null>"), Info->totalSize, Info->needsSync ? TEXT("needs sync") : TEXT("synced"))
785 Если (Info->name != nullptr)
788   Объявляет — XGameSaveContainerHandle Container = nullptr;
789   Объявляет — HRESULT hResult = XGameSaveCreateContainer( (XGameSaveProviderHandle)Context, Info->name, &Container );
790   Вызывает ProcessErrorCode( hResult, *FString::Printf( TEXT("cannot create save game container for %s"), UTF8_TO_TCHAR(Info->name) ) )
793   Если (Container)
795     Объявляет — auto DumpBlobInfo = []( const XGameSaveBlobInfo* Info, void* Context ) { UE_LOGF( LogGDKSaveGame, Display, "\t\tBlob: '%ls' %d bytes", Info->name ? UTF8_TO_TCHAR(Info->name) : TEXT("<null>"), Info->size ); return true; };
801     Записывает в hResult значение XGameSaveEnumerateBlobInfo( Container, nullptr, DumpBlobInfo )
802     Вызывает ProcessErrorCode( hResult, *FString::Printf( TEXT("cannot enumerate save games for container '%s'"), UTF8_TO_TCHAR(Info->name) ) )
803     Вызывает XGameSaveCloseContainer(Container)
806 Вызывает UE_LOGF(LogGDKSaveGame, Display, "\tLast modified: %ls  (%ls)", *ModifiedAgo, *ModifiedTime.ToString())
807 Вызывает UE_LOGF(LogGDKSaveGame, Display, "" )
809 Возвращает true
```

<a id="sym-1466879"></a>

## FGDKSaveGameSystem::DebugListSavesForUser::__anon8225370f1602::__anon8225370f1702

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystem.cpp, строка 796 · function

```
FGDKSaveGameSystem::DebugListSavesForUser::__anon8225370f1602::__anon8225370f1702( const XGameSaveBlobInfo* Info, void* Context )
```

Лямбда AST · строки 796–799

```
795 Захват лямбды — []
797 Вызывает UE_LOGF( LogGDKSaveGame, Display, "\t\tBlob: '%ls' %d bytes", Info->name ? UTF8_TO_TCHAR(Info->name) : TEXT("<null>"), Info->size )
798 Возвращает true
```

<a id="sym-1466880"></a>

## FGDKSaveGameSystemModule::FGDKSaveGameSystemModule

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 15 · function

```
FGDKSaveGameSystemModule::FGDKSaveGameSystemModule()
```

AST · строки 15–28

```
16 Инициализирует — : bWantSystemCreation(true)
18 Ветка препроцессора — #if WITH_EDITOR
20   Вызывает IGDKRuntimeModule::Get().GetOnTeardownForPIE().AddRaw( this, &FGDKSaveGameSystemModule::OnTeardownForPIE )
21   Ветка препроцессора — #else
23     Если (!IGDKRuntimeModule::Get().IsAvailable())
25       Записывает в bWantSystemCreation значение false
```

<a id="sym-1466881"></a>

## FGDKSaveGameSystemModule::ShutdownModule

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 30 · function

```
void FGDKSaveGameSystemModule::ShutdownModule()
```

AST · строки 30–40

```
32 Вызывает SaveGameSystem.Reset()
34 Ветка препроцессора — #if WITH_EDITOR
35   Если (IGDKRuntimeModule* GDKRuntime = IGDKRuntimeModule::TryGet())
37     Вызывает GDKRuntime->GetOnTeardownForPIE().RemoveAll(this)
```

<a id="sym-1466882"></a>

## FGDKSaveGameSystemModule::GetSaveGameSystem

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 42 · function

```
ISaveGameSystem * FGDKSaveGameSystemModule::GetSaveGameSystem()
```

AST · строки 42–58

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Если (!IGDKRuntimeModule::Get().IsAvailable())
47     Возвращает nullptr
51 Если (bWantSystemCreation)
53   Записывает в bWantSystemCreation значение false
54   Вызывает SaveGameSystem.Reset( new FGDKSaveGameSystem())
57 Возвращает SaveGameSystem.Get()
```

<a id="sym-1466883"></a>

## FGDKSaveGameSystemModule::GetStatic

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 61 · function

```
FGDKSaveGameSystem * FGDKSaveGameSystemModule::GetStatic()
```

AST · строки 61–65

```
63 Объявляет — FGDKSaveGameSystemModule& ThisModule = FModuleManager::LoadModuleChecked<FGDKSaveGameSystemModule>("GDKSaveGameSystem");
64 Возвращает (FGDKSaveGameSystem*)ThisModule.GetSaveGameSystem()
```

<a id="sym-1466884"></a>

## FGDKSaveGameSystemModule::OnTeardownForPIE

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 68 · function

```
void FGDKSaveGameSystemModule::OnTeardownForPIE()
```

AST · строки 68–72

```
70 Вызывает SaveGameSystem.Reset()
71 Записывает в bWantSystemCreation значение true
```

<a id="sym-1466885"></a>

## __anon73b1d6d50102

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 94 · function

```
__anon73b1d6d50102(const TArray<FString>& Args )
```

Лямбда AST · строки 94–104

```
93 Захват лямбды — []
95 Если (Args.Num() > 0)
97   Объявляет — int32 UserIndex = Args.Num() > 0 ? FCString::Atoi(*Args[0]) : 0;
98   Вызывает FGDKSaveGameSystemModule::GetStatic()->DebugListSavesForUser(UserIndex)
100 Иначе
102   Вызывает FGDKSaveGameSystemModule::GetStatic()->DebugListSavesForAllUsers()
```

<a id="sym-1466886"></a>

## __anon73b1d6d50202

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 111 · function

```
__anon73b1d6d50202(const TArray<FString>& Args )
```

Лямбда AST · строки 111–118

```
110 Захват лямбды — []
112 Если (Args.Num() > 0)
114   Объявляет — int32 UserIndex = Args.Num() > 1 ? FCString::Atoi(*Args[1]) : 0;
115   Объявляет — bool bExists = FGDKSaveGameSystemModule::GetStatic()->DoesSaveGameExist(*Args[0], UserIndex );
116   Вызывает UE_LOGF( LogGDKSaveGame, Log, "Savegame %ls %ls", *Args[0], bExists ? TEXT("exists") : TEXT("does not exist") )
```

<a id="sym-1466887"></a>

## __anon73b1d6d50302

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 125 · function

```
__anon73b1d6d50302(const TArray<FString>& Args )
```

Лямбда AST · строки 125–133

```
124 Захват лямбды — []
126 Если (Args.Num() > 0)
128   Объявляет — int32 UserIndex = Args.Num() > 1 ? FCString::Atoi(*Args[1]) : 0;
129   Объявляет — bool bSuccess = FGDKSaveGameSystemModule::GetStatic()->DeleteGame(false, *Args[0], UserIndex );
130   Вызывает UE_LOGF( LogGDKSaveGame, Log, "Savegame %ls was %ls", *Args[0], bSuccess ? TEXT("deleted") : TEXT("not deleted") )
131   Вызывает FGDKSaveGameSystemModule::GetStatic()->DebugListSavesForUser(UserIndex)
```

<a id="sym-1466888"></a>

## __anon73b1d6d50402

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 140 · function

```
__anon73b1d6d50402(const TArray<FString>& Args )
```

Лямбда AST · строки 140–149

```
139 Захват лямбды — []
141 Если (Args.Num() > 0)
143   Объявляет — int32 UserIndex = Args.Num() > 1 ? FCString::Atoi(*Args[1]) : 0;
144   Объявляет — TArray<uint8> Result;
145   Объявляет — bool bSuccess = FGDKSaveGameSystemModule::GetStatic()->LoadGame(false, *Args[0], UserIndex, Result );
146   Вызывает UE_LOGF( LogGDKSaveGame, Log, "Savegame %ls was %ls", *Args[0], bSuccess ? TEXT("loaded") : TEXT("not loaded") )
147   Вызывает FGDKSaveGameSystemModule::GetStatic()->DebugListSavesForUser(UserIndex)
```

<a id="sym-1466889"></a>

## __anon73b1d6d50502

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 156 · function

```
__anon73b1d6d50502(const TArray<FString>& Args )
```

Лямбда AST · строки 156–166

```
155 Захват лямбды — []
157 Если (Args.Num() > 0)
159   Объявляет — int32 UserIndex = Args.Num() > 1 ? FCString::Atoi(*Args[1]) : 0;
160   Объявляет — TArray<uint8> Data;
161   Вызывает Data.AddZeroed(256)
162   Объявляет — bool bSuccess = FGDKSaveGameSystemModule::GetStatic()->SaveGame(false, *Args[0], UserIndex, Data );
163   Вызывает UE_LOGF( LogGDKSaveGame, Log, "Savegame %ls was %ls", *Args[0], bSuccess ? TEXT("saved") : TEXT("not saved") )
164   Вызывает FGDKSaveGameSystemModule::GetStatic()->DebugListSavesForUser(UserIndex)
```

<a id="sym-1466890"></a>

## __anon73b1d6d50602

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 173 · function

```
__anon73b1d6d50602(const TArray<FString>& Args)
```

Лямбда AST · строки 173–179

```
172 Захват лямбды — []
174 Объявляет — int32 UserIndex = Args.Num() > 0 ? FCString::Atoi(*Args[0]) : 0;
175 Вызывает FGDKSaveGameSystemModule::GetStatic()->InitAsync(false, FPlatformMisc::GetPlatformUserForUserIndex(UserIndex), [](FPlatformUserId id, bool succ) { UE_LOGF(LogGDKSaveGame, Log, "Savegame init %d %ls", id.GetInternalId(), succ ? TEXT("true") : TEXT("false")); })
```

<a id="sym-1466891"></a>

## __anon73b1d6d50602::__anon73b1d6d50702

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 176 · function

```
__anon73b1d6d50602::__anon73b1d6d50702(FPlatformUserId id, bool succ)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — []
177 Вызывает UE_LOGF(LogGDKSaveGame, Log, "Savegame init %d %ls", id.GetInternalId(), succ ? TEXT("true") : TEXT("false"))
```

<a id="sym-1466892"></a>

## IMPLEMENT_MODULE

Source/Runtime/Microsoft/GDKSaveGameSystem/Private/GDKSaveGameSystemModule.cpp, строка 188 · prototype

```
IMPLEMENT_MODULE(FGDKSaveGameSystemModule,GDKSaveGameSystem)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1466893"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 18 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogGDKSaveGame,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1466894"></a>

## FGDKSaveGameSystem::FGDKSaveGameSystem

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 23 · prototype

```
UE_API FGDKSaveGameSystem::FGDKSaveGameSystem()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466834)

<a id="sym-1466895"></a>

## FGDKSaveGameSystem::~FGDKSaveGameSystem

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 24 · prototype

```
UE_API FGDKSaveGameSystem::~FGDKSaveGameSystem()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466836)

<a id="sym-1466896"></a>

## FGDKSaveGameSystem::PlatformHasNativeUI

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 27 · function

```
bool FGDKSaveGameSystem::PlatformHasNativeUI()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1466897"></a>

## FGDKSaveGameSystem::DoesSaveSystemSupportMultipleUsers

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 32 · function

```
bool FGDKSaveGameSystem::DoesSaveSystemSupportMultipleUsers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-1466898"></a>

## FGDKSaveGameSystem::InitAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 38 · prototype

```
UE_API void FGDKSaveGameSystem::InitAsync(bool bAttemptToUseUI,FPlatformUserId PlatformUserId,FSaveGameAsyncInitCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466861)

Комментарий исходника

```
(Optional) initialise the save system for the given user. GDK may display the 'syncing' or 'resolve save' dialog when creating the save provider
```

<a id="sym-1466899"></a>

## FGDKSaveGameSystem::LoadGameIfExistsAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 41 · prototype

```
UE_API void FGDKSaveGameSystem::LoadGameIfExistsAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncLoadCompleteCallback Callback)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466842)

Комментарий исходника

```
Override as the custom queuing breaks the default implementation and is unnecessary
```

<a id="sym-1466900"></a>

## FGDKSaveGameSystem::DebugListSavesForAllUsers

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 45 · prototype

```
UE_API void FGDKSaveGameSystem::DebugListSavesForAllUsers()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466876)

Комментарий исходника

```
Debugging helper functions
```

<a id="sym-1466901"></a>

## FGDKSaveGameSystem::DebugListSavesForUser

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 46 · prototype

```
UE_API void FGDKSaveGameSystem::DebugListSavesForUser(const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466877)

<a id="sym-1466902"></a>

## FGDKSaveGameSystem::InternalDoesSaveGameExistAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 54 · prototype

```
UE_API UE::Tasks::FTask FGDKSaveGameSystem::InternalDoesSaveGameExistAsync(const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncExistsCallback Callback,TSharedPtr<ESaveExistsResult> OutResult=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466849)

Комментарий исходника

```
internal async helpers
```

<a id="sym-1466903"></a>

## FGDKSaveGameSystem::InternalSaveGameAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 55 · prototype

```
UE_API UE::Tasks::FTask FGDKSaveGameSystem::InternalSaveGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<const TArray<uint8>> Data,FSaveGameAsyncOpCompleteCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466852)

<a id="sym-1466904"></a>

## FGDKSaveGameSystem::InternalLoadGameAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 56 · prototype

```
UE_API UE::Tasks::FTask FGDKSaveGameSystem::InternalLoadGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,TSharedRef<TArray<uint8>> Data,FSaveGameAsyncLoadCompleteCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466855)

<a id="sym-1466905"></a>

## FGDKSaveGameSystem::InternalDeleteGameAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 57 · prototype

```
UE_API UE::Tasks::FTask FGDKSaveGameSystem::InternalDeleteGameAsync(bool bAttemptToUseUI,const TCHAR * Name,FPlatformUserId PlatformUserId,FSaveGameAsyncOpCompleteCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466858)

<a id="sym-1466906"></a>

## FGDKSaveGameSystem::InternalGetSaveGameNamesAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 58 · prototype

```
UE_API UE::Tasks::FTask FGDKSaveGameSystem::InternalGetSaveGameNamesAsync(FPlatformUserId PlatformUserId,TSharedRef<TArray<FString>> FoundSaves,FSaveGameAsyncGetNamesCallback Callback,TSharedPtr<bool> OutResult=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466844)

<a id="sym-1466907"></a>

## FGDKSaveGameSystem::InitSaveGameProviderAsync

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 60 · prototype

```
UE_API UE::Tasks::FTask FGDKSaveGameSystem::InitSaveGameProviderAsync(FPlatformUserId PlatformUserId)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466838)

<a id="sym-1466908"></a>

## FGDKSaveGameSystem::WaitForAsyncTask

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 62 · prototype

```
UE_API void FGDKSaveGameSystem::WaitForAsyncTask(UE::Tasks::FTask AsyncSaveTask)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466864)

<a id="sym-1466909"></a>

## FGDKSaveGameSystem::OnUserChange

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 66 · prototype

```
UE_API void FGDKSaveGameSystem::OnUserChange(XUserLocalId UserLocalId,XUserChangeEvent Event)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466837)

<a id="sym-1466910"></a>

## FGDKSaveGameSystem::GetContainerAndBlobNames

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 69 · prototype

```
UE_API void FGDKSaveGameSystem::GetContainerAndBlobNames(FString & OutContainerName,FString & OutBlobName,const FString & InSaveName)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466865)

Комментарий исходника

```
get the final blob and container names
```

<a id="sym-1466911"></a>

## FGDKSaveGameSystem::SanitizeContainerName

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 72 · prototype

```
UE_API FString FGDKSaveGameSystem::SanitizeContainerName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466866)

Комментарий исходника

```
remove invalid characters from the given save container name
```

<a id="sym-1466912"></a>

## FGDKSaveGameSystem::GetBlobInfoByName

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 75 · prototype

```
UE_API ESaveExistsResult FGDKSaveGameSystem::GetBlobInfoByName(XGameSaveContainerHandle InContainer,const FString & InBlobName,uint32 & OutDataSize)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466867)

Комментарий исходника

```
get the info for a particular named blob
```

<a id="sym-1466913"></a>

## FGDKSaveGameSystem::GetNumBlobsInContainer

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 78 · prototype

```
UE_API uint32 FGDKSaveGameSystem::GetNumBlobsInContainer(XGameSaveContainerHandle InContainer)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466871)

Комментарий исходника

```
get all blobs in the given container
```

<a id="sym-1466914"></a>

## FGDKSaveGameSystem::DoesContainerExist

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 81 · prototype

```
UE_API bool FGDKSaveGameSystem::DoesContainerExist(XGameSaveProviderHandle InProvider,const FString & InContainerName)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466873)

Комментарий исходника

```
check whether the given container exists
```

<a id="sym-1466915"></a>

## FGDKSaveGameSystem::ProcessErrorCode

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 84 · prototype

```
UE_API void FGDKSaveGameSystem::ProcessErrorCode(HRESULT Result,const TCHAR * Msg)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466875)

Комментарий исходника

```
error display helper
```

<a id="sym-1466916"></a>

## FGDKSaveGameSystem::GetProviderForUserId

Source/Runtime/Microsoft/GDKSaveGameSystem/Public/GDKSaveGameSystem.h, строка 87 · prototype

```
UE_API XGameSaveProviderHandle FGDKSaveGameSystem::GetProviderForUserId(FPlatformUserId UserId)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466843)

Комментарий исходника

```
get a provider for the user's save provider
```

<a id="sym-1466917"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMoviePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1466918"></a>

## SDefaultMovieBorder::SLATE_BEGIN_ARGS

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 37 · function

```
SDefaultMovieBorder::SLATE_BEGIN_ARGS(SDefaultMovieBorder)
```

AST · строки 37–39

```
38 Инициализирует — : _OnKeyDown()
39 Пустое тело функции.
```

<a id="sym-1466919"></a>

## SDefaultMovieBorder::SLATE_EVENT

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 41 · function

```
SDefaultMovieBorder::SLATE_EVENT(FPointerEventHandler,OnMouseButtonDown)
```

Границы Ctags · строки 41–61

```
54 Записывает в OnKeyDownHandler значение InArgs._OnKeyDown
56 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FCoreStyle::Get().GetBrush(TEXT("BlackBrush"))) .OnMouseButtonDown(InArgs._OnMouseButtonDown) .Padding(0)[InArgs._Content.Widget])
```

<a id="sym-1466920"></a>

## SDefaultMovieBorder::SetOnOnKeyDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 68 · function

```
void SDefaultMovieBorder::SetOnOnKeyDown(const FOnKeyDown & InHandler)
```

Выполняет присваивание OnKeyDownHandler из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в OnKeyDownHandler значение InHandler
```

<a id="sym-1466921"></a>

## SDefaultMovieBorder::OnKeyDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 77 · function

```
FReply SDefaultMovieBorder::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 77–85

```
79 Если (OnKeyDownHandler.IsBound())
82   Возвращает OnKeyDownHandler.Execute(MyGeometry, InKeyEvent)
84 Возвращает SBorder::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1466922"></a>

## SDefaultMovieBorder::SupportsKeyboardFocus

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 91 · function

```
bool SDefaultMovieBorder::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-1466923"></a>

## FDefaultGameMoviePlayer::Get

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 103 · function

```
FDefaultGameMoviePlayer * FDefaultGameMoviePlayer::Get()
```

Возвращает результат MoviePlayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает MoviePlayer.Get()
```

<a id="sym-1466924"></a>

## FDefaultGameMoviePlayer::FDefaultGameMoviePlayer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 108 · function

```
FDefaultGameMoviePlayer::FDefaultGameMoviePlayer()
```

AST · строки 108–127

```
109 Инициализирует — : FTickableObjectRenderThread(false, true) , SyncMechanism(NULL) , MovieStreamingIsDone(1) , LoadingIsDone(1) , IsMoviePlaying(false) , bUserCalledFinish(false) , bMainWindowClosed(false) , LoadingScreenAttributes() , LastPlayTime(0.0) , bInitialized(false) , bIsPlayOnBlockingEnabled(false) , bIsSlateThreadAllowed(true) , ViewportDPIScale(1.0f) , BlockingRefCount(0) , LastBlockingTickTime(0.0)
125 Вызывает FCoreDelegates::IsLoadingMovieCurrentlyPlaying.BindRaw(this, &FDefaultGameMoviePlayer::IsMovieCurrentlyPlaying)
126 Вызывает FCoreDelegates::RegisterMovieStreamerDelegate.AddRaw(this, &FDefaultGameMoviePlayer::RegisterMovieStreamer)
```

<a id="sym-1466925"></a>

## FDefaultGameMoviePlayer::~FDefaultGameMoviePlayer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 129 · function

```
FDefaultGameMoviePlayer::~FDefaultGameMoviePlayer()
```

AST · строки 129–150

```
131 Если ( bInitialized )
134   Вызывает Shutdown()
136 Иначе
136   Если (GIsRHIInitialized)
139     Объявляет — FDefaultGameMoviePlayer* InMoviePlayer = this;
140     Вызывает ENQUEUE_RENDER_COMMAND(UnregisterMoviePlayerTickable)( [InMoviePlayer](FRHICommandListImmediate& RHICmdList) { InMoviePlayer->Unregister(); })
147 Вызывает FCoreDelegates::IsLoadingMovieCurrentlyPlaying.Unbind()
149 Вызывает FlushRenderingCommands()
```

<a id="sym-1466926"></a>

## FDefaultGameMoviePlayer::~FDefaultGameMoviePlayer::__anon7d84aabb0102

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 142 · function

```
FDefaultGameMoviePlayer::~FDefaultGameMoviePlayer::__anon7d84aabb0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [InMoviePlayer]
143 Вызывает InMoviePlayer->Unregister()
```

<a id="sym-1466927"></a>

## FDefaultGameMoviePlayer::RegisterMovieStreamer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 152 · function

```
void FDefaultGameMoviePlayer::RegisterMovieStreamer(TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

AST · строки 152–159

```
154 Если (InMovieStreamer.IsValid() && !MovieStreamers.Contains(InMovieStreamer))
156   Вызывает MovieStreamers.Add(InMovieStreamer)
157   Вызывает InMovieStreamer->OnCurrentMovieClipFinished().AddRaw(this, &FDefaultGameMoviePlayer::BroadcastMovieClipFinished)
```

<a id="sym-1466928"></a>

## FDefaultGameMoviePlayer::Initialize

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 161 · function

```
void FDefaultGameMoviePlayer::Initialize(FSlateRenderer & InSlateRenderer,TSharedPtr<SWindow> TargetRenderWindow)
```

AST · строки 161–242

```
163 Если (bInitialized)
165   Завершает вызов без значения
168 Вызывает LLM_SCOPE_BYNAME(TEXT("SlateMoviePlayer"))
169 Вызывает UE_LOGF(LogMoviePlayer, Log, "Initializing movie player")
171 Объявляет — FDefaultGameMoviePlayer* InMoviePlayer = this;
172 Вызывает ENQUEUE_RENDER_COMMAND(RegisterMoviePlayerTickable)( [InMoviePlayer](FRHICommandListImmediate& RHICmdList) { InMoviePlayer->Register(); })
178 Записывает в bInitialized значение true
181 Если (!FPlatformProperties::RequiresCookedData())
183   Объявляет — TArray<int32> ShaderMapIds;
184   Вызывает ShaderMapIds.Add(GlobalShaderMapId)
185   Вызывает GShaderCompilingManager->FinishCompilation(TEXT("Global"), ShaderMapIds)
189 Вызывает FCoreUObjectDelegates::PreLoadMap.AddRaw( this, &FDefaultGameMoviePlayer::OnPreLoadMap )
192 Вызывает FCoreDelegates::OnPreExit.AddRaw( this, &FDefaultGameMoviePlayer::Shutdown )
194 Вызывает FPlatformSplash::Hide()
197 Объявляет — const TSharedRef<SWindow> GameWindow = TargetRenderWindow.IsValid() ? TargetRenderWindow.ToSharedRef() : UGameEngine::CreateGameWindow();
199 Объявляет — TSharedPtr<SViewport> MovieViewport;
201 Записывает в VirtualRenderWindow значение SNew(SVirtualWindow) .Size(GameWindow->GetClientSizeInScreen())
205 Записывает в WidgetRenderer значение MakeShared<FMoviePlayerWidgetRenderer, ESPMode::ThreadSafe>(GameWindow, VirtualRenderWindow, &InSlateRenderer)
207 Записывает в LoadingScreenContents значение SNew(SDefaultMovieBorder) .OnKeyDown(this, &FDefaultGameMoviePlayer::OnLoadingScreenKeyDown) .OnMouseButtonDown(this, &FDefaultGameMoviePlayer::OnLoadingScreenMouseButtonDown) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(this, &FDefaultGameMoviePlayer::GetMovieWidth) .HeightOverride(this, &FDefaultGameMoviePlayer::GetMovieHeight) [ SAssignNew(MovieViewport, SViewport) .EnableGammaCorrection(false) .Visibility(this, &FDefaultGameMoviePlayer::GetViewportVisibility) ] ] +SOverlay::Slot() [ SAssignNew(UserWidgetDPIScaler, SDPIScaler) [ SAssignNew(UserWidgetHolder, SBorder) .BorderImage(FCoreStyle::Get().GetBrush(TEXT("NoBorder"))) .Padding(0) ] ] ]
236 Записывает в MovieViewportWeakPtr значение MovieViewport
237 Вызывает MovieViewport->SetActive(true)
239 Записывает в MainWindow значение GameWindow
241 Вызывает GameWindow->GetOnWindowClosedEvent().AddRaw(this, &FDefaultGameMoviePlayer::OnMainWindowClosed)
```

<a id="sym-1466929"></a>

## FDefaultGameMoviePlayer::Initialize::__anon7d84aabb0202

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 174 · function

```
FDefaultGameMoviePlayer::Initialize::__anon7d84aabb0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [InMoviePlayer]
175 Вызывает InMoviePlayer->Register()
```

<a id="sym-1466930"></a>

## FDefaultGameMoviePlayer::OnMainWindowClosed

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 244 · function

```
void FDefaultGameMoviePlayer::OnMainWindowClosed(const TSharedRef<SWindow> & Window)
```

Выполняет присваивание bMainWindowClosed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–247

```
246 Записывает в bMainWindowClosed значение true
```

<a id="sym-1466931"></a>

## FDefaultGameMoviePlayer::Shutdown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 249 · function

```
void FDefaultGameMoviePlayer::Shutdown()
```

AST · строки 249–294

```
251 Вызывает UE_LOGF(LogMoviePlayer, Log, "Shutting down movie player")
253 Вызывает FMoviePlayerProxy::UnregisterServer()
254 Объявляет — TSharedPtr<SWindow> MainWindowShared = MainWindow.Pin();
255 Если (MainWindowShared.IsValid())
257   Вызывает MainWindowShared->GetOnWindowClosedEvent().RemoveAll(this)
258   Вызывает MainWindowShared.Reset()
261 Вызывает StopMovie()
262 Вызывает WaitForMovieToFinish()
264 Объявляет — FDefaultGameMoviePlayer* InMoviePlayer = this;
265 Вызывает ENQUEUE_RENDER_COMMAND(UnregisterMoviePlayerTickable)( [InMoviePlayer](FRHICommandListImmediate& RHICmdList) { InMoviePlayer->Unregister(); })
271 Записывает в bInitialized значение false
273 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
274 Вызывает FCoreUObjectDelegates::PreLoadMap.RemoveAll( this )
275 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
277 Вызывает LoadingScreenContents.Reset()
278 Вызывает UserWidgetHolder.Reset()
279 Вызывает MainWindow.Reset()
280 Вызывает VirtualRenderWindow.Reset()
282 Вызывает MovieStreamers.Empty()
283 Вызывает ActiveMovieStreamer.Reset()
285 Записывает в LoadingScreenAttributes значение FLoadingScreenAttributes()
287 Если ( SyncMechanism )
289   Вызывает SyncMechanism->DestroySlateThread()
290   Объявляет — FScopeLock SyncMechanismLock(&SyncMechanismCriticalSection);
291   Операция — delete SyncMechanism
292   Записывает в SyncMechanism значение NULL
```

<a id="sym-1466932"></a>

## FDefaultGameMoviePlayer::Shutdown::__anon7d84aabb0302

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 267 · function

```
FDefaultGameMoviePlayer::Shutdown::__anon7d84aabb0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [InMoviePlayer]
268 Вызывает InMoviePlayer->Unregister()
```

<a id="sym-1466933"></a>

## FDefaultGameMoviePlayer::PassLoadingScreenWindowBackToGame

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 295 · function

```
void FDefaultGameMoviePlayer::PassLoadingScreenWindowBackToGame() const
```

AST · строки 295–306

```
297 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
298 Если (MainWindow.IsValid() && GameEngine)
300   Записывает в GameEngine->GameViewportWindow значение MainWindow
302 Иначе
304   Вызывает UE_LOGF(LogMoviePlayer, Warning, "PassLoadingScreenWindowBackToGame failed.  No Window" )
```

<a id="sym-1466934"></a>

## FDefaultGameMoviePlayer::SetupLoadingScreen

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 308 · function

```
void FDefaultGameMoviePlayer::SetupLoadingScreen(const FLoadingScreenAttributes & InLoadingScreenAttributes)
```

AST · строки 308–319

```
310 Если (!CanPlayMovie())
312   Записывает в LoadingScreenAttributes значение FLoadingScreenAttributes()
313   Вызывает UE_LOGF(LogMoviePlayer, Warning, "Initial loading screen disabled from BaseDeviceProfiles.ini: r.AndroidDisableThreadedRenderingFirstLoad=1")
315 Иначе
317   Записывает в LoadingScreenAttributes значение InLoadingScreenAttributes
```

<a id="sym-1466935"></a>

## FDefaultGameMoviePlayer::HasEarlyStartupMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 321 · function

```
bool FDefaultGameMoviePlayer::HasEarlyStartupMovie() const
```

AST · строки 321–328

```
323 Ветка препроцессора — #if PLATFORM_SUPPORTS_EARLY_MOVIE_PLAYBACK
324   Возвращает LoadingScreenAttributes.bAllowInEarlyStartup == true
325   Ветка препроцессора — #else
326     Возвращает false
```

<a id="sym-1466936"></a>

## FDefaultGameMoviePlayer::PlayEarlyStartupMovies

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 330 · function

```
bool FDefaultGameMoviePlayer::PlayEarlyStartupMovies()
```

AST · строки 330–338

```
332 Если (HasEarlyStartupMovie())
334   Возвращает PlayMovie()
337 Возвращает false
```

<a id="sym-1466937"></a>

## FDefaultGameMoviePlayer::PlayMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 340 · function

```
bool FDefaultGameMoviePlayer::PlayMovie()
```

AST · строки 340–425

```
342 Объявляет — bool bBeganPlaying = false;
346 Если ( !LoadingScreenIsPrepared() )
348   Вызывает OnPrepareLoadingScreenDelegate.Broadcast()
351 Если (LoadingScreenIsPrepared() && !IsMovieCurrentlyPlaying() && FPlatformMisc::NumberOfCores() > 1)
353   Вызывает check(LoadingScreenAttributes.IsValid())
354   Записывает в bUserCalledFinish значение false
356   Записывает в LastPlayTime значение FPlatformTime::Seconds()
358   Вызывает ActiveMovieStreamer.Reset()
359   Если (MovieStreamingIsPrepared())
361     Перебор — for (TSharedPtr<IMovieStreamer, ESPMode::ThreadSafe> MovieStreamer : MovieStreamers)
363       Если (MovieStreamer->Init(LoadingScreenAttributes.MoviePaths, LoadingScreenAttributes.PlaybackType))
365         Записывает в ActiveMovieStreamer значение MovieStreamer
366         Если (MovieViewportWeakPtr.IsValid())
368           Вызывает MovieViewportWeakPtr.Pin()->SetViewportInterface(MovieStreamer->GetViewportInterface().ToSharedRef())
370         Выходит из ближайшего цикла или switch — break;
375   Если (ActiveMovieStreamer.IsValid() || !MovieStreamingIsPrepared())
377     Вызывает MovieStreamingIsDone.Set(MovieStreamingIsPrepared() ? 0 : 1)
378     Вызывает LoadingIsDone.Set(0)
379     Записывает в IsMoviePlaying значение true
381     Вызывает UserWidgetDPIScaler->SetDPIScale(GetViewportDPIScale())
383     Вызывает UserWidgetHolder->SetContent(LoadingScreenAttributes.WidgetLoadingScreen.IsValid() ? LoadingScreenAttributes.WidgetLoadingScreen.ToSharedRef() : SNullWidget::NullWidget)
384     Вызывает VirtualRenderWindow->Resize(MainWindow.Pin()->GetClientSizeInScreen())
385     Вызывает VirtualRenderWindow->SetContent(LoadingScreenContents.ToSharedRef())
389     Если ((!FPlatformProperties::SupportsWindowedMode()) && (ActiveMovieStreamer.IsValid()))
391       Объявляет — TSharedPtr<SViewport> MovieViewport = MovieViewportWeakPtr.Pin();
392       Если (MovieViewport.IsValid())
395         Объявляет — TSharedPtr<SViewport> GameViewport = FSlateApplication::Get().GetGameViewport();
396         Если (GameViewport.IsValid())
398           Объявляет — TSharedPtr<ISlateViewport> ViewportInterface = GameViewport->GetViewportInterface().Pin();
399           Вызывает ActiveMovieStreamer->PreviousViewportInterface(ViewportInterface)
402         Вызывает FSlateApplication::Get().RegisterGameViewport(MovieViewport.ToSharedRef())
407     Объявляет — FScopeLock SyncMechanismLock(&SyncMechanismCriticalSection);
408     Записывает в SyncMechanism значение new FSlateLoadingSynchronizationMechanism(WidgetRenderer, ActiveMovieStreamer)
409     Вызывает SyncMechanism->Initialize()
412     Записывает в bBeganPlaying значение true
413     Записывает в LastBlockingTickTime значение FPlatformTime::Seconds()
414     Записывает в OnAsyncLoadingFlushUpdateDelegateHandle значение FCoreDelegates::OnAsyncLoadingFlushUpdate.AddRaw(this, &FDefaultGameMoviePlayer::BlockingTick)
418   Если (bBeganPlaying)
420     Вызывает OnMoviePlaybackStarted().Broadcast()
424 Возвращает bBeganPlaying
```

<a id="sym-1466938"></a>

## FDefaultGameMoviePlayer::CanPlayMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 428 · function

```
bool FDefaultGameMoviePlayer::CanPlayMovie() const
```

AST · строки 428–436

```
430 Объявляет — const IConsoleVariable *const CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.AndroidDisableThreadedRenderingFirstLoad"));
431 Если (CVar && CVar->GetInt() != 0)
433   Возвращает (GEngine && GEngine->IsInitialized())
435 Возвращает true
```

<a id="sym-1466939"></a>

## FDefaultGameMoviePlayer::StopMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 438 · function

```
void FDefaultGameMoviePlayer::StopMovie()
```

AST · строки 438–442

```
440 Записывает в LastPlayTime значение 0
441 Записывает в bUserCalledFinish значение true
```

<a id="sym-1466940"></a>

## FDefaultGameMoviePlayer::WaitForMovieToFinish

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 444 · function

```
void FDefaultGameMoviePlayer::WaitForMovieToFinish(bool bAllowEngineTick)
```

AST · строки 444–631

```
446 Объявляет — const bool bEnforceMinimumTime = LoadingScreenAttributes.MinimumLoadingScreenDisplayTime >= 0.0f;
448 Если (LoadingScreenIsPrepared() && IsMovieCurrentlyPlaying())
451   Если (SyncMechanism)
453     Вызывает SyncMechanism->DestroySlateThread()
455     Объявляет — FScopeLock SyncMechanismLock(&SyncMechanismCriticalSection);
456     Операция — delete SyncMechanism
457     Записывает в SyncMechanism значение nullptr
459   Если ( !bEnforceMinimumTime )
461     Вызывает LoadingIsDone.Set(1)
464   Если (TSharedPtr<SWindow> MainWindowPtr = MainWindow.Pin())
467     Вызывает MainWindowPtr->SetContent(LoadingScreenContents.ToSharedRef())
469   Если (VirtualRenderWindow.IsValid())
471     Вызывает VirtualRenderWindow->SetContent(SNullWidget::NullWidget)
474   Объявляет — const bool bAutoCompleteWhenLoadingCompletes = LoadingScreenAttributes.bAutoCompleteWhenLoadingCompletes;
475   Объявляет — const bool bWaitForManualStop = LoadingScreenAttributes.bWaitForManualStop;
477   Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
480   Если (LoadingScreenContents.IsValid())
482     Вызывает SlateApp.SetAllUserFocus(LoadingScreenContents)
487   Цикл с условием — while ( !IsEngineExitRequested() && ((bWaitForManualStop && !bUserCalledFinish) || (!bUserCalledFinish && !bEnforceMinimumTime && !IsMovieStreamingFinished() && !bAutoCompleteWhenLoadingCompletes) || (bEnforceMinimumTime && (FPlatformTime::Seconds() - LastPlayTime) < LoadingScreenAttributes.MinimumLoadingScreenDisplayTime)))
492     Вызывает BeginExitIfRequested()
496     Если (ActiveMovieStreamer.IsValid() && LoadingScreenAttributes.PlaybackType == MT_LoadingLoop && ActiveMovieStreamer->IsLastMovieInPlaylist() && (!bWaitForManualStop || (bWaitForManualStop && bUserCalledFinish)))
498       Выходит из ближайшего цикла или switch — break;
501     Если (FSlateApplication::IsInitialized())
504       Если ( !MainWindow.IsValid() || bMainWindowClosed.Load() )
506         Если (ActiveMovieStreamer.IsValid())
508           Вызывает ActiveMovieStreamer->ForceCompletion()
510         Выходит из ближайшего цикла или switch — break;
513       Вызывает FPlatformApplicationMisc::PumpMessages(true)
515       Вызывает FCoreDelegates::OnSamplingInput.Broadcast()
517       Вызывает SlateApp.PollGameDeviceState()
519       Вызывает SlateApp.FinishedInputThisFrame()
521       Объявляет — float DeltaTime = SlateApp.GetDeltaTime();
523       Если (ActiveMovieStreamer.IsValid())
525         Вызывает ActiveMovieStreamer->TickPreEngine()
528       Если (GEngine && bAllowEngineTick && LoadingScreenAttributes.bAllowEngineTick)
530         Вызывает GEngine->Tick(DeltaTime, false)
533       Если (ActiveMovieStreamer.IsValid())
535         Вызывает ActiveMovieStreamer->TickPostEngine()
538       Операция — GFrameCounter++
540       Объявляет — FDefaultGameMoviePlayer* InMoviePlayer = this;
541       Вызывает ENQUEUE_RENDER_COMMAND(BeginLoadingMovieFrameAndTickMovieStreamer)( [InMoviePlayer, DeltaTime, CurrentFrameCounter = GFrameCounter](FRHICommandListImmediate& RHICmdList) { GFrameCounterRenderThread = CurrentFrameCounter; GFrameNumberRenderThread++; InMoviePlayer->TickStreamer(RHICmdList, DeltaTime); } )
551       Объявляет — FSlateRenderer* SlateRenderer = SlateApp.GetRenderer();
552       Объявляет — FScopeLock ScopeLock(SlateRenderer->GetResourceCriticalSection());
554       Вызывает SlateApp.Tick()
557       Вызывает SlateRenderer->Sync()
560       Вызывает ENQUEUE_RENDER_COMMAND(FinishLoadingMovieFrame)( [](FRHICommandListImmediate& RHICmdList) { RHICmdList.EndFrame(); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); } )
567       Вызывает FlushRenderingCommands()
569       Если (ActiveMovieStreamer.IsValid())
571         Вызывает ActiveMovieStreamer->TickPostRender()
576   Если (UserWidgetHolder.IsValid())
578     Вызывает UserWidgetHolder->SetContent(SNullWidget::NullWidget)
580   Вызывает LoadingIsDone.Set(1)
581   Записывает в IsMoviePlaying значение false
582   Вызывает FCoreDelegates::OnAsyncLoadingFlushUpdate.Remove(OnAsyncLoadingFlushUpdateDelegateHandle)
583   Вызывает OnAsyncLoadingFlushUpdateDelegateHandle.Reset()
585   Объявляет — IXRLoadingScreen* LoadingScreen;
586   Если (GEngine && GEngine->XRSystem.IsValid() && (LoadingScreen = GEngine->XRSystem->GetLoadingScreen()) != nullptr && SyncMechanism == nullptr)
588     Вызывает LoadingScreen->ClearSplashes()
591   Вызывает MovieStreamingIsDone.Set(1)
593   Вызывает FlushRenderingCommands()
595   Если ( ActiveMovieStreamer.IsValid() )
597     Вызывает ActiveMovieStreamer->ForceCompletion()
601   Если ( ActiveMovieStreamer.IsValid() )
603     Вызывает ActiveMovieStreamer->Cleanup()
608   Записывает в LoadingScreenAttributes значение FLoadingScreenAttributes()
610   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
613   Если (GameEngine && !IsEngineExitRequested())
615     Вызывает GameEngine->SwitchGameWindowToUseGameViewport()
618   Вызывает BroadcastMoviePlaybackFinished()
620 Иначе
622   Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
625   Если (GameEngine && !IsEngineExitRequested())
627     Вызывает GameEngine->SwitchGameWindowToUseGameViewport()
```

<a id="sym-1466941"></a>

## FDefaultGameMoviePlayer::WaitForMovieToFinish::__anon7d84aabb0402

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 543 · function

```
FDefaultGameMoviePlayer::WaitForMovieToFinish::__anon7d84aabb0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 543–547

```
542 Захват лямбды — [InMoviePlayer, DeltaTime, CurrentFrameCounter = GFrameCounter]
544 Записывает в GFrameCounterRenderThread значение CurrentFrameCounter
545 Операция — GFrameNumberRenderThread++
546 Вызывает InMoviePlayer->TickStreamer(RHICmdList, DeltaTime)
```

<a id="sym-1466942"></a>

## FDefaultGameMoviePlayer::WaitForMovieToFinish::__anon7d84aabb0502

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 562 · function

```
FDefaultGameMoviePlayer::WaitForMovieToFinish::__anon7d84aabb0502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 562–565

```
561 Захват лямбды — []
563 Вызывает RHICmdList.EndFrame()
564 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1466943"></a>

## FDefaultGameMoviePlayer::IsLoadingFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 633 · function

```
bool FDefaultGameMoviePlayer::IsLoadingFinished() const
```

AST · строки 633–636

```
635 Возвращает LoadingIsDone.GetValue() != 0
```

<a id="sym-1466944"></a>

## FDefaultGameMoviePlayer::IsMovieCurrentlyPlaying

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 638 · function

```
bool FDefaultGameMoviePlayer::IsMovieCurrentlyPlaying() const
```

Результат определяет оператор != для левого операнда SyncMechanism и правого операнда NULL.

AST · строки 638–641

```
640 Возвращает SyncMechanism != NULL
```

<a id="sym-1466945"></a>

## FDefaultGameMoviePlayer::IsMovieStreamingFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 643 · function

```
bool FDefaultGameMoviePlayer::IsMovieStreamingFinished() const
```

AST · строки 643–646

```
645 Возвращает MovieStreamingIsDone.GetValue() != 0
```

<a id="sym-1466946"></a>

## FDefaultGameMoviePlayer::BlockingStarted

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 648 · function

```
void FDefaultGameMoviePlayer::BlockingStarted()
```

AST · строки 648–656

```
650 Если ((bIsPlayOnBlockingEnabled) && (bIsSlateThreadAllowed))
652   Вызывает UE_LOGF(LogMoviePlayer, Verbose, "BlockingStarted %d", BlockingRefCount)
653   Операция — BlockingRefCount++
654   Вызывает PlayMovie()
```

<a id="sym-1466947"></a>

## FDefaultGameMoviePlayer::BlockingTick

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 658 · function

```
void FDefaultGameMoviePlayer::BlockingTick()
```

AST · строки 658–681

```
660 Вызывает check(IsInGameThread())
661 Если (IsMovieCurrentlyPlaying())
664   Объявляет — double Time = FPlatformTime::Seconds();
665   Объявляет — double DeltaTime = Time - LastBlockingTickTime;
666   Если (DeltaTime > 0.1f)
669     Записывает в LastBlockingTickTime значение Time
672     Объявляет — FHttpManager& HttpManager = FHttpModule::Get().GetHttpManager();
673     Вызывает HttpManager.Tick(0.0f)
676     Вызывает OnMoviePlaybackTick().Broadcast((float)DeltaTime)
678     Вызывает UE_LOGF(LogMoviePlayer, VeryVerbose, "BlockingTick deltatime:%f", DeltaTime)
```

<a id="sym-1466948"></a>

## FDefaultGameMoviePlayer::BlockingFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 683 · function

```
void FDefaultGameMoviePlayer::BlockingFinished()
```

AST · строки 683–698

```
685 Если (bIsPlayOnBlockingEnabled)
690   Если (LoadingScreenIsPrepared() && IsMovieCurrentlyPlaying())
692     Вызывает UE_LOGF(LogMoviePlayer, Verbose, "BlockingFinished. Refcount: %d.", BlockingRefCount)
693     Вызывает WaitForMovieToFinish()
696   Записывает в BlockingRefCount значение 0
```

<a id="sym-1466949"></a>

## FDefaultGameMoviePlayer::SetIsSlateThreadAllowed

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 700 · function

```
void FDefaultGameMoviePlayer::SetIsSlateThreadAllowed(bool bInIsSlateThreadAllowed)
```

AST · строки 700–713

```
702 Если (bIsSlateThreadAllowed != bInIsSlateThreadAllowed)
704   Записывает в bIsSlateThreadAllowed значение bInIsSlateThreadAllowed
707   Если (bIsSlateThreadAllowed == false)
710     Вызывает BlockingFinished()
```

<a id="sym-1466950"></a>

## FDefaultGameMoviePlayer::Tick

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 715 · function

```
void FDefaultGameMoviePlayer::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

AST · строки 715–733

```
717 Вызывает check(IsInRenderingThread())
718 Если (MainWindow.IsValid() && VirtualRenderWindow.IsValid() && !IsLoadingFinished() && GDynamicRHI && !GDynamicRHI->RHIIsRenderingSuspended())
720   Объявляет — FScopeLock SyncMechanismLock(&SyncMechanismCriticalSection);
721   Если (SyncMechanism)
723     Если (SyncMechanism->IsSlateDrawPassEnqueued())
725       Операция — GFrameNumberRenderThread++
726       Вызывает TickStreamer(RHICmdList, DeltaTime)
727       Вызывает SyncMechanism->ResetSlateDrawPassEnqueued()
728       Вызывает RHICmdList.EndFrame()
729       Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-1466951"></a>

## FDefaultGameMoviePlayer::TickStreamer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 735 · function

```
void FDefaultGameMoviePlayer::TickStreamer(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

AST · строки 735–766

```
737 Если (MovieStreamingIsPrepared() && ActiveMovieStreamer.IsValid() && !IsMovieStreamingFinished())
739   Объявляет — const bool bMovieIsDone = ActiveMovieStreamer->Tick(RHICmdList, DeltaTime);
740   Если (bMovieIsDone)
742     Вызывает MovieStreamingIsDone.Set(1)
```

<a id="sym-1466952"></a>

## FDefaultGameMoviePlayer::GetStatId

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 768 · function

```
TStatId FDefaultGameMoviePlayer::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDefaultGameMoviePlayer, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 768–771

```
770 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDefaultGameMoviePlayer, STATGROUP_Tickables)
```

<a id="sym-1466953"></a>

## FDefaultGameMoviePlayer::IsTickable

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 773 · function

```
bool FDefaultGameMoviePlayer::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 773–776

```
775 Возвращает true
```

<a id="sym-1466954"></a>

## FDefaultGameMoviePlayer::LoadingScreenIsPrepared

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 778 · function

```
bool FDefaultGameMoviePlayer::LoadingScreenIsPrepared() const
```

AST · строки 778–781

```
780 Возвращает LoadingScreenAttributes.WidgetLoadingScreen.IsValid() || MovieStreamingIsPrepared()
```

<a id="sym-1466955"></a>

## FDefaultGameMoviePlayer::SetupLoadingScreenFromIni

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 783 · function

```
void FDefaultGameMoviePlayer::SetupLoadingScreenFromIni()
```

AST · строки 783–837

```
786 Если ( !LoadingScreenAttributes.IsValid() )
789   Объявляет — FLoadingScreenAttributes LoadingScreen;
791   Объявляет — bool bWaitForMoviesToComplete = false;
793   Вызывает GConfig->GetBool(TEXT("/Script/MoviePlayer.MoviePlayerSettings"), TEXT("bWaitForMoviesToComplete"), bWaitForMoviesToComplete, GGameIni)
794   Вызывает GConfig->GetBool(TEXT("/Script/MoviePlayer.MoviePlayerSettings"), TEXT("bMoviesAreSkippable"), LoadingScreen.bMoviesAreSkippable, GGameIni)
796   Записывает в LoadingScreen.bAutoCompleteWhenLoadingCompletes значение !bWaitForMoviesToComplete
798   Объявляет — TArray<FString> StartupMovies;
799   Вызывает GConfig->GetArray(TEXT("/Script/MoviePlayer.MoviePlayerSettings"), TEXT("StartupMovies"), StartupMovies, GGameIni)
801   Если (StartupMovies.Num() == 0)
803     Вызывает StartupMovies.Add(TEXT("Default_Startup"))
809   Объявляет — TArray<FString> ExistingMovieFiles;
810   Вызывает IFileManager::Get().FindFiles(ExistingMovieFiles, *(FPaths::ProjectContentDir() + TEXT("Movies")))
812   Объявляет — bool bHasValidMovie = false;
813   Перебор — for(const FString& Movie : StartupMovies)
815     Объявляет — bool bFound = ExistingMovieFiles.ContainsByPredicate( [&Movie](const FString& ExistingMovie) { return ExistingMovie.Contains(Movie); });
821     Если (bFound)
823       Записывает в bHasValidMovie значение true
824       Вызывает LoadingScreen.MoviePaths.Add(Movie)
828   Если (bHasValidMovie)
831     Записывает в LoadingScreen.bAllowInEarlyStartup значение true
834     Вызывает SetupLoadingScreen(LoadingScreen)
```

<a id="sym-1466956"></a>

## FDefaultGameMoviePlayer::SetupLoadingScreenFromIni::__anon7d84aabb0602

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 817 · function

```
FDefaultGameMoviePlayer::SetupLoadingScreenFromIni::__anon7d84aabb0602(const FString& ExistingMovie)
```

Лямбда AST · строки 817–819

```
816 Захват лямбды — [&Movie]
818 Возвращает ExistingMovie.Contains(Movie)
```

<a id="sym-1466957"></a>

## FDefaultGameMoviePlayer::SetViewportDPIScale

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 839 · function

```
void FDefaultGameMoviePlayer::SetViewportDPIScale(float InViewportDPIScale)
```

AST · строки 839–848

```
841 Записывает в ViewportDPIScale значение InViewportDPIScale
844 Если (WidgetRenderer != nullptr)
846   Вызывает WidgetRenderer->EnableDPIScale(false)
```

<a id="sym-1466958"></a>

## FDefaultGameMoviePlayer::MovieStreamingIsPrepared

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 850 · function

```
bool FDefaultGameMoviePlayer::MovieStreamingIsPrepared() const
```

AST · строки 850–853

```
852 Возвращает MovieStreamers.Num() > 0 && LoadingScreenAttributes.MoviePaths.Num() > 0
```

<a id="sym-1466959"></a>

## FDefaultGameMoviePlayer::GetMovieSize

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 855 · function

```
FVector2D FDefaultGameMoviePlayer::GetMovieSize() const
```

AST · строки 855–874

```
857 Объявляет — const FVector2D ScreenSize = MainWindow.Pin()->GetClientSizeInScreen();
858 Если (MovieStreamingIsPrepared() && ActiveMovieStreamer.IsValid())
860   Объявляет — const double MovieAspectRatio = ActiveMovieStreamer->GetAspectRatio();
861   Объявляет — const double ScreenAspectRatio = ScreenSize.X / ScreenSize.Y;
862   Если (MovieAspectRatio < ScreenAspectRatio)
864     Возвращает FVector2D(ScreenSize.Y * MovieAspectRatio, ScreenSize.Y)
866   Иначе
868     Возвращает FVector2D(ScreenSize.X, ScreenSize.X / MovieAspectRatio)
873 Возвращает ScreenSize
```

<a id="sym-1466960"></a>

## FDefaultGameMoviePlayer::GetMovieWidth

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 876 · function

```
FOptionalSize FDefaultGameMoviePlayer::GetMovieWidth() const
```

AST · строки 876–879

```
878 Возвращает (float)GetMovieSize().X
```

<a id="sym-1466961"></a>

## FDefaultGameMoviePlayer::GetMovieHeight

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 881 · function

```
FOptionalSize FDefaultGameMoviePlayer::GetMovieHeight() const
```

AST · строки 881–884

```
883 Возвращает (float)GetMovieSize().Y
```

<a id="sym-1466962"></a>

## FDefaultGameMoviePlayer::GetSlateBackgroundVisibility

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 886 · function

```
EVisibility FDefaultGameMoviePlayer::GetSlateBackgroundVisibility() const
```

AST · строки 886–889

```
888 Возвращает MovieStreamingIsPrepared() && ActiveMovieStreamer.IsValid() && !IsMovieStreamingFinished() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1466963"></a>

## FDefaultGameMoviePlayer::GetViewportVisibility

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 891 · function

```
EVisibility FDefaultGameMoviePlayer::GetViewportVisibility() const
```

AST · строки 891–894

```
893 Возвращает MovieStreamingIsPrepared() && ActiveMovieStreamer.IsValid() && !IsMovieStreamingFinished() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1466964"></a>

## FDefaultGameMoviePlayer::OnLoadingScreenMouseButtonDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 896 · function

```
FReply FDefaultGameMoviePlayer::OnLoadingScreenMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

Возвращает результат OnAnyDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–899

```
898 Возвращает OnAnyDown()
```

<a id="sym-1466965"></a>

## FDefaultGameMoviePlayer::OnLoadingScreenKeyDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 901 · function

```
FReply FDefaultGameMoviePlayer::OnLoadingScreenKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

Возвращает результат OnAnyDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает OnAnyDown()
```

<a id="sym-1466966"></a>

## FDefaultGameMoviePlayer::OnAnyDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 906 · function

```
FReply FDefaultGameMoviePlayer::OnAnyDown()
```

AST · строки 906–926

```
908 Если (IsLoadingFinished())
910   Если (LoadingScreenAttributes.bMoviesAreSkippable)
912     Вызывает MovieStreamingIsDone.Set(1)
913     Если (ActiveMovieStreamer.IsValid())
915       Вызывает ActiveMovieStreamer->ForceCompletion()
919   Если (IsMovieStreamingFinished())
921     Записывает в bUserCalledFinish значение true
925 Возвращает FReply::Handled()
```

<a id="sym-1466967"></a>

## FDefaultGameMoviePlayer::OnPreLoadMap

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 928 · function

```
void FDefaultGameMoviePlayer::OnPreLoadMap(const FString & LevelName)
```

AST · строки 928–940

```
930 Если (bIsPlayOnBlockingEnabled == false)
932   Вызывает UE_LOGF(LogMoviePlayer, Verbose, "PreLoadMap")
933   Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
935   Если (PlayMovie())
937     Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FDefaultGameMoviePlayer::OnPostLoadMap)
```

<a id="sym-1466968"></a>

## FDefaultGameMoviePlayer::OnPostLoadMap

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 942 · function

```
void FDefaultGameMoviePlayer::OnPostLoadMap(UWorld * LoadedWorld)
```

AST · строки 942–953

```
944 Если (bIsPlayOnBlockingEnabled == false)
946   Вызывает UE_LOGF(LogMoviePlayer, Verbose, "PostLoadMap")
947   Если (!LoadingScreenAttributes.bAllowEngineTick)
950     Вызывает WaitForMovieToFinish()
```

<a id="sym-1466969"></a>

## FDefaultGameMoviePlayer::SetSlateOverlayWidget

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 955 · function

```
void FDefaultGameMoviePlayer::SetSlateOverlayWidget(TSharedPtr<SWidget> NewOverlayWidget)
```

AST · строки 955–961

```
957 Если (ActiveMovieStreamer.IsValid() && UserWidgetHolder.IsValid())
959   Вызывает UserWidgetHolder->SetContent(NewOverlayWidget.ToSharedRef())
```

<a id="sym-1466970"></a>

## FDefaultGameMoviePlayer::WillAutoCompleteWhenLoadFinishes

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 963 · function

```
bool FDefaultGameMoviePlayer::WillAutoCompleteWhenLoadFinishes()
```

AST · строки 963–966

```
965 Возвращает LoadingScreenAttributes.bAutoCompleteWhenLoadingCompletes || (LoadingScreenAttributes.PlaybackType == MT_LoadingLoop && (ActiveMovieStreamer.IsValid() && ActiveMovieStreamer->IsLastMovieInPlaylist()))
```

<a id="sym-1466971"></a>

## FDefaultGameMoviePlayer::GetMovieName

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 968 · function

```
FString FDefaultGameMoviePlayer::GetMovieName()
```

AST · строки 968–971

```
970 Возвращает ActiveMovieStreamer.IsValid() ? ActiveMovieStreamer->GetMovieName() : TEXT("")
```

<a id="sym-1466972"></a>

## FDefaultGameMoviePlayer::IsLastMovieInPlaylist

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 973 · function

```
bool FDefaultGameMoviePlayer::IsLastMovieInPlaylist()
```

AST · строки 973–976

```
975 Возвращает ActiveMovieStreamer.IsValid() ? ActiveMovieStreamer->IsLastMovieInPlaylist() : false
```

<a id="sym-1466973"></a>

## FMoviePlayerWidgetRenderer::FMoviePlayerWidgetRenderer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 978 · function

```
FMoviePlayerWidgetRenderer::FMoviePlayerWidgetRenderer(TSharedPtr<SWindow> InMainWindow,TSharedPtr<SVirtualWindow> InVirtualRenderWindow,FSlateRenderer * InRenderer)
```

AST · строки 978–985

```
979 Инициализирует — : MainWindow(InMainWindow.Get()) , VirtualRenderWindow(InVirtualRenderWindow.ToSharedRef()) , SlateRenderer(InRenderer) , bIsDPIScaleEnabled(true)
984 Записывает в HittestGrid значение MakeShareable(new FHittestGrid)
```

<a id="sym-1466974"></a>

## FMoviePlayerWidgetRenderer::EnableDPIScale

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 987 · function

```
void FMoviePlayerWidgetRenderer::EnableDPIScale(bool bShouldEnable)
```

Выполняет присваивание bIsDPIScaleEnabled из bShouldEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 987–990

```
989 Записывает в bIsDPIScaleEnabled значение bShouldEnable
```

<a id="sym-1466975"></a>

## FMoviePlayerWidgetRenderer::DrawWindow

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 992 · function

```
void FMoviePlayerWidgetRenderer::DrawWindow(float DeltaTime)
```

AST · строки 992–1043

```
994 Если (GDynamicRHI && GDynamicRHI->RHIIsRenderingSuspended())
998   Завершает вызов без значения
1000 Объявляет — float Scale = FSlateApplication::Get().GetApplicationScale();
1001 Если (bIsDPIScaleEnabled)
1003   Обновляет Scale операцией *= с MainWindow->GetDPIScaleFactor()
1006 Объявляет — FVector2D DrawSize = VirtualRenderWindow->GetClientSizeInScreen() / Scale;
1008 Вызывает FSlateApplication::Get().Tick(ESlateTickType::Time)
1010 Объявляет — FGeometry WindowGeometry = FGeometry::MakeRoot(DrawSize, FSlateLayoutTransform(Scale));
1012 Вызывает VirtualRenderWindow->SlatePrepass(WindowGeometry.Scale)
1014 Объявляет — FSlateRect ClipRect = WindowGeometry.GetLayoutBoundingRect();
1016 Вызывает HittestGrid->SetHittestArea(VirtualRenderWindow->GetPositionInScreen(), VirtualRenderWindow->GetViewportSize())
1017 Вызывает HittestGrid->Clear()
1021 Объявляет — FSlateRenderer::FScopedAcquireDrawBuffer ScopedDrawBuffer{ *SlateRenderer };
1022 Объявляет — FSlateWindowElementList& WindowElementList = ScopedDrawBuffer.GetDrawBuffer().AddWindowElementList(VirtualRenderWindow);
1024 Вызывает WindowElementList.SetRenderTargetWindow(MainWindow)
1026 Объявляет — int32 MaxLayerId = 0;
1028 Объявляет — FPaintArgs PaintArgs(nullptr, *HittestGrid, FVector2D::ZeroVector, FSlateApplication::Get().GetCurrentTime(), FSlateApplication::Get().GetDeltaTime());
1031 Записывает в MaxLayerId значение VirtualRenderWindow->Paint( PaintArgs, WindowGeometry, ClipRect, WindowElementList, 0, FWidgetStyle(), VirtualRenderWindow->IsEnabled())
1040 Вызывает SlateRenderer->DrawWindows(ScopedDrawBuffer.GetDrawBuffer())
1041 Записывает в ScopedDrawBuffer.GetDrawBuffer().ViewOffset значение FVector2D::ZeroVector
```

<a id="sym-1466976"></a>

## FDefaultGameMoviePlayer::GetViewportDPIScale

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 1045 · function

```
float FDefaultGameMoviePlayer::GetViewportDPIScale() const
```

AST · строки 1045–1048

```
1047 Возвращает ViewportDPIScale
```

<a id="sym-1466977"></a>

## FDefaultGameMoviePlayer::ForceCompletion

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 1049 · function

```
void FDefaultGameMoviePlayer::ForceCompletion()
```

AST · строки 1049–1058

```
1051 Записывает в bUserCalledFinish значение true
1052 Вызывает MovieStreamingIsDone.Set(1)
1054 Если (ActiveMovieStreamer.IsValid())
1056   Вызывает ActiveMovieStreamer->ForceCompletion()
```

<a id="sym-1466978"></a>

## FDefaultGameMoviePlayer::Suspend

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 1060 · function

```
void FDefaultGameMoviePlayer::Suspend()
```

AST · строки 1060–1066

```
1062 Если (ActiveMovieStreamer.IsValid())
1064   Вызывает ActiveMovieStreamer->Suspend()
```

<a id="sym-1466979"></a>

## FDefaultGameMoviePlayer::Resume

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 1068 · function

```
void FDefaultGameMoviePlayer::Resume()
```

AST · строки 1068–1074

```
1070 Если (ActiveMovieStreamer.IsValid())
1072   Вызывает ActiveMovieStreamer->Resume()
```

<a id="sym-1466980"></a>

## FDefaultGameMoviePlayer::SetIsPlayOnBlockingEnabled

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.cpp, строка 1076 · function

```
void FDefaultGameMoviePlayer::SetIsPlayOnBlockingEnabled(bool bIsEnabled)
```

AST · строки 1076–1092

```
1078 Если (bIsPlayOnBlockingEnabled != bIsEnabled)
1080   Записывает в bIsPlayOnBlockingEnabled значение bIsEnabled
1082   Если (bIsPlayOnBlockingEnabled)
1084     Вызывает FMoviePlayerProxy::RegisterServer(this)
1086   Иначе
1088     Вызывает BlockingFinished()
1089     Вызывает FMoviePlayerProxy::UnregisterServer()
```

<a id="sym-1466981"></a>

## FMoviePlayerWidgetRenderer::FMoviePlayerWidgetRenderer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 27 · prototype

```
FMoviePlayerWidgetRenderer::FMoviePlayerWidgetRenderer(TSharedPtr<SWindow> InMainWindow,TSharedPtr<SVirtualWindow> InVirtualRenderWindowWindow,FSlateRenderer * InRenderer)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466973)

<a id="sym-1466982"></a>

## FMoviePlayerWidgetRenderer::EnableDPIScale

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 34 · prototype

```
void FMoviePlayerWidgetRenderer::EnableDPIScale(bool bShouldEnable)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466974)

Комментарий исходника

```
Call this enable or disable DPI scale. *

@param bInIsEanbled True to apply a DPI scale.
```

<a id="sym-1466983"></a>

## FMoviePlayerWidgetRenderer::DrawWindow

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 35 · prototype

```
void FMoviePlayerWidgetRenderer::DrawWindow(float DeltaTime)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466975)

<a id="sym-1466984"></a>

## FDefaultGameMoviePlayer::Create

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 60 · function

```
void FDefaultGameMoviePlayer::Create()
```

AST · строки 60–66

```
62 Вызывает check(IsInGameThread() && !IsInSlateThread())
63 Вызывает check(!MoviePlayer.IsValid())
65 Записывает в MoviePlayer значение MakeShareable(new FDefaultGameMoviePlayer)
```

<a id="sym-1466985"></a>

## FDefaultGameMoviePlayer::Destroy

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 68 · function

```
void FDefaultGameMoviePlayer::Destroy()
```

AST · строки 68–72

```
70 Вызывает check(IsInGameThread() && !IsInSlateThread())
71 Вызывает MoviePlayer.Reset()
```

<a id="sym-1466986"></a>

## FDefaultGameMoviePlayer::Get

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 74 · prototype

```
FDefaultGameMoviePlayer * FDefaultGameMoviePlayer::Get()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466923)

<a id="sym-1466987"></a>

## FDefaultGameMoviePlayer::~FDefaultGameMoviePlayer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 75 · prototype

```
FDefaultGameMoviePlayer::~FDefaultGameMoviePlayer()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466925)

<a id="sym-1466988"></a>

## FDefaultGameMoviePlayer::RegisterMovieStreamer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 78 · prototype

```
void FDefaultGameMoviePlayer::RegisterMovieStreamer(TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466927)

Комментарий исходника

```
IGameMoviePlayer Interface
```

<a id="sym-1466989"></a>

## FDefaultGameMoviePlayer::Initialize

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 79 · prototype

```
void FDefaultGameMoviePlayer::Initialize(FSlateRenderer & InSlateRenderer,TSharedPtr<SWindow> TargetRenderWindow=nullptr)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466928)

<a id="sym-1466990"></a>

## FDefaultGameMoviePlayer::Shutdown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 80 · prototype

```
void FDefaultGameMoviePlayer::Shutdown()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466931)

<a id="sym-1466991"></a>

## FDefaultGameMoviePlayer::PassLoadingScreenWindowBackToGame

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 81 · prototype

```
void FDefaultGameMoviePlayer::PassLoadingScreenWindowBackToGame() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466933)

<a id="sym-1466992"></a>

## FDefaultGameMoviePlayer::SetupLoadingScreen

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 82 · prototype

```
void FDefaultGameMoviePlayer::SetupLoadingScreen(const FLoadingScreenAttributes & LoadingScreenAttributes)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466934)

<a id="sym-1466993"></a>

## FDefaultGameMoviePlayer::HasEarlyStartupMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 83 · prototype

```
bool FDefaultGameMoviePlayer::HasEarlyStartupMovie() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466935)

<a id="sym-1466994"></a>

## FDefaultGameMoviePlayer::PlayEarlyStartupMovies

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 84 · prototype

```
bool FDefaultGameMoviePlayer::PlayEarlyStartupMovies()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466936)

<a id="sym-1466995"></a>

## FDefaultGameMoviePlayer::PlayMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 85 · prototype

```
bool FDefaultGameMoviePlayer::PlayMovie()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466937)

<a id="sym-1466996"></a>

## FDefaultGameMoviePlayer::StopMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 86 · prototype

```
void FDefaultGameMoviePlayer::StopMovie()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466939)

<a id="sym-1466997"></a>

## FDefaultGameMoviePlayer::WaitForMovieToFinish

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 87 · prototype

```
void FDefaultGameMoviePlayer::WaitForMovieToFinish(bool bAllowEngineTick=false)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466940)

<a id="sym-1466998"></a>

## FDefaultGameMoviePlayer::IsLoadingFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 88 · prototype

```
bool FDefaultGameMoviePlayer::IsLoadingFinished() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466943)

<a id="sym-1466999"></a>

## FDefaultGameMoviePlayer::IsMovieCurrentlyPlaying

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 89 · prototype

```
bool FDefaultGameMoviePlayer::IsMovieCurrentlyPlaying() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466944)

<a id="sym-1467000"></a>

## FDefaultGameMoviePlayer::LoadingScreenIsPrepared

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 90 · prototype

```
bool FDefaultGameMoviePlayer::LoadingScreenIsPrepared() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466954)

