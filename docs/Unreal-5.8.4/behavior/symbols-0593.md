# Записи 592001–593000

[По модулям](README.md) · [Предыдущий том](symbols-0592.md) · [Следующий том](symbols-0594.md)

<a id="sym-592001"></a>

## UAnalyticsBlueprintLibrary::FlushEvents

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 43 · prototype

```
void UAnalyticsBlueprintLibrary::FlushEvents()
```

[Разбор связанной реализации](symbols-0593.md#sym-592033)

Комментарий исходника

```
Requests that any cached events be sent immediately
```

<a id="sym-592002"></a>

## UAnalyticsBlueprintLibrary::RecordEvent

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 47 · prototype

```
void UAnalyticsBlueprintLibrary::RecordEvent(const FString & EventName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592034)

Комментарий исходника

```
Records an event has happened by name without any attributes (an event counter)
```

<a id="sym-592003"></a>

## UAnalyticsBlueprintLibrary::RecordEventWithAttribute

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 51 · prototype

```
void UAnalyticsBlueprintLibrary::RecordEventWithAttribute(const FString & EventName,const FString & AttributeName,const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0593.md#sym-592035)

Комментарий исходника

```
Records an event has happened by name with a single attribute
```

<a id="sym-592004"></a>

## UAnalyticsBlueprintLibrary::RecordEventWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 55 · prototype

```
void UAnalyticsBlueprintLibrary::RecordEventWithAttributes(const FString & EventName,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592036)

Комментарий исходника

```
Records an event has happened by name with a single attribute
```

<a id="sym-592005"></a>

## UAnalyticsBlueprintLibrary::RecordItemPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 59 · prototype

```
void UAnalyticsBlueprintLibrary::RecordItemPurchase(const FString & ItemId,const FString & Currency,int32 PerItemCost,int32 ItemQuantity)
```

[Разбор связанной реализации](symbols-0593.md#sym-592037)

Комментарий исходника

```
Records an in-game item was purchased using the specified in-game currency
```

<a id="sym-592006"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleItemPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 63 · prototype

```
void UAnalyticsBlueprintLibrary::RecordSimpleItemPurchase(const FString & ItemId,int32 ItemQuantity)
```

[Разбор связанной реализации](symbols-0593.md#sym-592038)

Комментарий исходника

```
Records an in-game item was purchased
```

<a id="sym-592007"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleItemPurchaseWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 67 · prototype

```
void UAnalyticsBlueprintLibrary::RecordSimpleItemPurchaseWithAttributes(const FString & ItemId,int32 ItemQuantity,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592039)

Комментарий исходника

```
Records an in-game item was purchased with attributes
```

<a id="sym-592008"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 71 · prototype

```
void UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchase(const FString & GameCurrencyType,int32 GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-0593.md#sym-592040)

Комментарий исходника

```
Records an in-game currency was purchased using real-world money
```

<a id="sym-592009"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchaseWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 75 · prototype

```
void UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchaseWithAttributes(const FString & GameCurrencyType,int32 GameCurrencyAmount,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592041)

Комментарий исходника

```
Records an in-game currency was purchased using real-world money
```

<a id="sym-592010"></a>

## UAnalyticsBlueprintLibrary::RecordCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 79 · prototype

```
void UAnalyticsBlueprintLibrary::RecordCurrencyPurchase(const FString & GameCurrencyType,int32 GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

[Разбор связанной реализации](symbols-0593.md#sym-592042)

Комментарий исходника

```
Records an in-game currency was purchased using real-world money
```

<a id="sym-592011"></a>

## UAnalyticsBlueprintLibrary::RecordCurrencyGiven

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 83 · prototype

```
void UAnalyticsBlueprintLibrary::RecordCurrencyGiven(const FString & GameCurrencyType,int32 GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-0593.md#sym-592043)

Комментарий исходника

```
Records an in-game currency was granted by the game with no real-world money being involved
```

<a id="sym-592012"></a>

## UAnalyticsBlueprintLibrary::RecordCurrencyGivenWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 87 · prototype

```
void UAnalyticsBlueprintLibrary::RecordCurrencyGivenWithAttributes(const FString & GameCurrencyType,int32 GameCurrencyAmount,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592044)

Комментарий исходника

```
Records an in-game currency was granted by the game with no real-world money being involved
```

<a id="sym-592013"></a>

## UAnalyticsBlueprintLibrary::MakeEventAttribute

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 91 · prototype

```
FAnalyticsEventAttr UAnalyticsBlueprintLibrary::MakeEventAttribute(const FString & AttributeName,const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0593.md#sym-592049)

Комментарий исходника

```
Builds a struct from the attribute name and value
```

<a id="sym-592014"></a>

## UAnalyticsBlueprintLibrary::GetSessionId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 95 · prototype

```
FString UAnalyticsBlueprintLibrary::GetSessionId()
```

[Разбор связанной реализации](symbols-0593.md#sym-592045)

Комментарий исходника

```
Gets the current session id from the analytics provider
```

<a id="sym-592015"></a>

## UAnalyticsBlueprintLibrary::SetSessionId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 99 · prototype

```
void UAnalyticsBlueprintLibrary::SetSessionId(const FString & SessionId)
```

[Разбор связанной реализации](symbols-0593.md#sym-592046)

Комментарий исходника

```
Sets the session id (if supported) on the analytics provider
```

<a id="sym-592016"></a>

## UAnalyticsBlueprintLibrary::GetUserId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 103 · prototype

```
FString UAnalyticsBlueprintLibrary::GetUserId()
```

[Разбор связанной реализации](symbols-0593.md#sym-592047)

Комментарий исходника

```
Gets the current user id from the analytics provider
```

<a id="sym-592017"></a>

## UAnalyticsBlueprintLibrary::SetUserId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 107 · prototype

```
void UAnalyticsBlueprintLibrary::SetUserId(const FString & UserId)
```

[Разбор связанной реализации](symbols-0593.md#sym-592048)

Комментарий исходника

```
Sets the user id (if supported) on the analytics provider
```

<a id="sym-592018"></a>

## UAnalyticsBlueprintLibrary::SetAge

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 111 · prototype

```
void UAnalyticsBlueprintLibrary::SetAge(int32 Age)
```

[Разбор связанной реализации](symbols-0593.md#sym-592050)

Комментарий исходника

```
Sets the user's age (if supported) on the analytics provider
```

<a id="sym-592019"></a>

## UAnalyticsBlueprintLibrary::SetLocation

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 115 · prototype

```
void UAnalyticsBlueprintLibrary::SetLocation(const FString & Location)
```

[Разбор связанной реализации](symbols-0593.md#sym-592051)

Комментарий исходника

```
Sets the user's location (if supported) on the analytics provider
```

<a id="sym-592020"></a>

## UAnalyticsBlueprintLibrary::SetGender

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 119 · prototype

```
void UAnalyticsBlueprintLibrary::SetGender(const FString & Gender)
```

[Разбор связанной реализации](symbols-0593.md#sym-592052)

Комментарий исходника

```
Sets the user's gender (if supported) on the analytics provider
```

<a id="sym-592021"></a>

## UAnalyticsBlueprintLibrary::SetBuildInfo

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 123 · prototype

```
void UAnalyticsBlueprintLibrary::SetBuildInfo(const FString & BuildInfo)
```

[Разбор связанной реализации](symbols-0593.md#sym-592053)

Комментарий исходника

```
Sets the game's build info (if supported) on the analytics provider
```

<a id="sym-592022"></a>

## UAnalyticsBlueprintLibrary::RecordErrorWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 127 · prototype

```
void UAnalyticsBlueprintLibrary::RecordErrorWithAttributes(const FString & Error,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592054)

Комментарий исходника

```
Records an error event has happened with attributes
```

<a id="sym-592023"></a>

## UAnalyticsBlueprintLibrary::RecordError

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 131 · prototype

```
void UAnalyticsBlueprintLibrary::RecordError(const FString & Error)
```

[Разбор связанной реализации](symbols-0593.md#sym-592055)

Комментарий исходника

```
Records an error event has happened
```

<a id="sym-592024"></a>

## UAnalyticsBlueprintLibrary::RecordProgressWithFullHierarchyAndAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 135 · prototype

```
void UAnalyticsBlueprintLibrary::RecordProgressWithFullHierarchyAndAttributes(const FString & ProgressType,const TArray<FString> & ProgressNames,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592056)

Комментарий исходника

```
Records a user progress event has happened with a full list of progress hierarchy names and with attributes
```

<a id="sym-592025"></a>

## UAnalyticsBlueprintLibrary::RecordProgressWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 139 · prototype

```
void UAnalyticsBlueprintLibrary::RecordProgressWithAttributes(const FString & ProgressType,const FString & ProgressName,const TArray<FAnalyticsEventAttr> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592057)

Комментарий исходника

```
Records a user progress event has happened with attributes
```

<a id="sym-592026"></a>

## UAnalyticsBlueprintLibrary::RecordProgress

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Classes/AnalyticsBlueprintLibrary.h, строка 143 · prototype

```
void UAnalyticsBlueprintLibrary::RecordProgress(const FString & ProgressType,const FString & ProgressName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592058)

Комментарий исходника

```
Records a user progress event has happened
```

<a id="sym-592027"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnalyticsBPLib,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592028"></a>

## ConvertAttrs

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 14 · function

```
TArray<FAnalyticsEventAttribute> ConvertAttrs(const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 14–23

```
16 Объявляет — TArray<FAnalyticsEventAttribute> Converted;
17 Вызывает Converted.Reserve(Attributes.Num())
18 Перебор — for (const FAnalyticsEventAttr& Attr : Attributes)
20   Вызывает Converted.Emplace(Attr.Name, Attr.Value)
22 Возвращает Converted
```

<a id="sym-592029"></a>

## UAnalyticsBlueprintLibrary::UAnalyticsBlueprintLibrary

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 26 · function

```
UAnalyticsBlueprintLibrary::UAnalyticsBlueprintLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-592030"></a>

## UAnalyticsBlueprintLibrary::StartSession

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 31 · function

```
bool UAnalyticsBlueprintLibrary::StartSession()
```

AST · строки 31–43

```
33 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
34 Если (Provider.IsValid())
36   Возвращает Provider->StartSession()
38 Иначе
40   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "StartSession: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
42 Возвращает false
```

<a id="sym-592031"></a>

## UAnalyticsBlueprintLibrary::StartSessionWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 45 · function

```
bool UAnalyticsBlueprintLibrary::StartSessionWithAttributes(const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 45–57

```
47 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
48 Если (Provider.IsValid())
50   Возвращает Provider->StartSession(ConvertAttrs(Attributes))
52 Иначе
54   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "StartSessionWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
56 Возвращает false
```

<a id="sym-592032"></a>

## UAnalyticsBlueprintLibrary::EndSession

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 59 · function

```
void UAnalyticsBlueprintLibrary::EndSession()
```

AST · строки 59–70

```
61 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
62 Если (Provider.IsValid())
64   Вызывает Provider->EndSession()
66 Иначе
68   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "EndSession: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592033"></a>

## UAnalyticsBlueprintLibrary::FlushEvents

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 72 · function

```
void UAnalyticsBlueprintLibrary::FlushEvents()
```

AST · строки 72–83

```
74 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
75 Если (Provider.IsValid())
77   Вызывает Provider->FlushEvents()
79 Иначе
81   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "FlushEvents: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592034"></a>

## UAnalyticsBlueprintLibrary::RecordEvent

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 85 · function

```
void UAnalyticsBlueprintLibrary::RecordEvent(const FString & EventName)
```

AST · строки 85–100

```
87 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
88 Если (Provider.IsValid())
90   Вызывает Provider->RecordEvent(EventName)
92 Иначе
94   Объявляет — static bool bHasLogged = false;
95   Если (!bHasLogged)
97     Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordEvent: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592035"></a>

## UAnalyticsBlueprintLibrary::RecordEventWithAttribute

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 102 · function

```
void UAnalyticsBlueprintLibrary::RecordEventWithAttribute(const FString & EventName,const FString & AttributeName,const FString & AttributeValue)
```

AST · строки 102–118

```
104 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
105 Если (Provider.IsValid())
107   Объявляет — FAnalyticsEventAttribute Attribute(AttributeName, AttributeValue);
108   Вызывает Provider->RecordEvent(EventName, Attribute)
110 Иначе
112   Объявляет — static bool bHasLogged = false;
113   Если (!bHasLogged)
115     Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordEventWithAttribute: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592036"></a>

## UAnalyticsBlueprintLibrary::RecordEventWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 120 · function

```
void UAnalyticsBlueprintLibrary::RecordEventWithAttributes(const FString & EventName,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 120–135

```
122 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
123 Если (Provider.IsValid())
125   Вызывает Provider->RecordEvent(EventName, ConvertAttrs(Attributes))
127 Иначе
129   Объявляет — static bool bHasLogged = false;
130   Если (!bHasLogged)
132     Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordEventWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592037"></a>

## UAnalyticsBlueprintLibrary::RecordItemPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 137 · function

```
void UAnalyticsBlueprintLibrary::RecordItemPurchase(const FString & ItemId,const FString & Currency,int32 PerItemCost,int32 ItemQuantity)
```

AST · строки 137–152

```
139 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
140 Если (Provider.IsValid())
142   Вызывает Provider->RecordItemPurchase(ItemId, Currency, PerItemCost, ItemQuantity)
144 Иначе
146   Объявляет — static bool bHasLogged = false;
147   Если (!bHasLogged)
149     Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordItemPurchase: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592038"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleItemPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 154 · function

```
void UAnalyticsBlueprintLibrary::RecordSimpleItemPurchase(const FString & ItemId,int32 ItemQuantity)
```

AST · строки 154–169

```
156 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
157 Если (Provider.IsValid())
159   Вызывает Provider->RecordItemPurchase(ItemId, ItemQuantity)
161 Иначе
163   Объявляет — static bool bHasLogged = false;
164   Если (!bHasLogged)
166     Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordSimpleItemPurchase: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592039"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleItemPurchaseWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 171 · function

```
void UAnalyticsBlueprintLibrary::RecordSimpleItemPurchaseWithAttributes(const FString & ItemId,int32 ItemQuantity,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 171–186

```
173 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
174 Если (Provider.IsValid())
176   Вызывает Provider->RecordItemPurchase(ItemId, ItemQuantity, ConvertAttrs(Attributes))
178 Иначе
180   Объявляет — static bool bHasLogged = false;
181   Если (!bHasLogged)
183     Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordSimpleItemPurchaseWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592040"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 188 · function

```
void UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchase(const FString & GameCurrencyType,int32 GameCurrencyAmount)
```

AST · строки 188–199

```
190 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
191 Если (Provider.IsValid())
193   Вызывает Provider->RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount)
195 Иначе
197   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordSimpleCurrencyPurchase: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592041"></a>

## UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchaseWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 201 · function

```
void UAnalyticsBlueprintLibrary::RecordSimpleCurrencyPurchaseWithAttributes(const FString & GameCurrencyType,int32 GameCurrencyAmount,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 201–212

```
203 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
204 Если (Provider.IsValid())
206   Вызывает Provider->RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount, ConvertAttrs(Attributes))
208 Иначе
210   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordSimpleCurrencyPurchaseWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592042"></a>

## UAnalyticsBlueprintLibrary::RecordCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 214 · function

```
void UAnalyticsBlueprintLibrary::RecordCurrencyPurchase(const FString & GameCurrencyType,int32 GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST · строки 214–225

```
216 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
217 Если (Provider.IsValid())
219   Вызывает Provider->RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount, RealCurrencyType, RealMoneyCost, PaymentProvider)
221 Иначе
223   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordCurrencyPurchase: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592043"></a>

## UAnalyticsBlueprintLibrary::RecordCurrencyGiven

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 227 · function

```
void UAnalyticsBlueprintLibrary::RecordCurrencyGiven(const FString & GameCurrencyType,int32 GameCurrencyAmount)
```

AST · строки 227–238

```
229 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
230 Если (Provider.IsValid())
232   Вызывает Provider->RecordCurrencyGiven(GameCurrencyType, GameCurrencyAmount)
234 Иначе
236   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordCurrencyGiven: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592044"></a>

## UAnalyticsBlueprintLibrary::RecordCurrencyGivenWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 240 · function

```
void UAnalyticsBlueprintLibrary::RecordCurrencyGivenWithAttributes(const FString & GameCurrencyType,int32 GameCurrencyAmount,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 240–251

```
242 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
243 Если (Provider.IsValid())
245   Вызывает Provider->RecordCurrencyGiven(GameCurrencyType, GameCurrencyAmount, ConvertAttrs(Attributes))
247 Иначе
249   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordCurrencyGivenWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592045"></a>

## UAnalyticsBlueprintLibrary::GetSessionId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 253 · function

```
FString UAnalyticsBlueprintLibrary::GetSessionId()
```

AST · строки 253–261

```
255 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
256 Если (Provider.IsValid())
258   Возвращает Provider->GetSessionID()
260 Возвращает FString()
```

<a id="sym-592046"></a>

## UAnalyticsBlueprintLibrary::SetSessionId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 263 · function

```
void UAnalyticsBlueprintLibrary::SetSessionId(const FString & SessionId)
```

AST · строки 263–274

```
265 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
266 Если (Provider.IsValid())
268   Вызывает Provider->SetSessionID(SessionId)
270 Иначе
272   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "SetSessionId: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592047"></a>

## UAnalyticsBlueprintLibrary::GetUserId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 276 · function

```
FString UAnalyticsBlueprintLibrary::GetUserId()
```

AST · строки 276–284

```
278 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
279 Если (Provider.IsValid())
281   Возвращает Provider->GetUserID()
283 Возвращает FString()
```

<a id="sym-592048"></a>

## UAnalyticsBlueprintLibrary::SetUserId

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 286 · function

```
void UAnalyticsBlueprintLibrary::SetUserId(const FString & UserId)
```

AST · строки 286–297

```
288 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
289 Если (Provider.IsValid())
291   Вызывает Provider->SetUserID(UserId)
293 Иначе
295   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "SetUserId: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592049"></a>

## UAnalyticsBlueprintLibrary::MakeEventAttribute

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 299 · function

```
FAnalyticsEventAttr UAnalyticsBlueprintLibrary::MakeEventAttribute(const FString & AttributeName,const FString & AttributeValue)
```

AST · строки 299–305

```
301 Объявляет — FAnalyticsEventAttr EventAttr;
302 Записывает в EventAttr.Name значение AttributeName
303 Записывает в EventAttr.Value значение AttributeValue
304 Возвращает EventAttr
```

<a id="sym-592050"></a>

## UAnalyticsBlueprintLibrary::SetAge

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 307 · function

```
void UAnalyticsBlueprintLibrary::SetAge(int32 Age)
```

AST · строки 307–318

```
309 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
310 Если (Provider.IsValid())
312   Вызывает Provider->SetAge(Age)
314 Иначе
316   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "SetAge: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592051"></a>

## UAnalyticsBlueprintLibrary::SetLocation

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 320 · function

```
void UAnalyticsBlueprintLibrary::SetLocation(const FString & Location)
```

AST · строки 320–331

```
322 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
323 Если (Provider.IsValid())
325   Вызывает Provider->SetLocation(Location)
327 Иначе
329   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "SetLocation: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592052"></a>

## UAnalyticsBlueprintLibrary::SetGender

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 333 · function

```
void UAnalyticsBlueprintLibrary::SetGender(const FString & Gender)
```

AST · строки 333–344

```
335 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
336 Если (Provider.IsValid())
338   Вызывает Provider->SetGender(Gender)
340 Иначе
342   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "SetGender: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592053"></a>

## UAnalyticsBlueprintLibrary::SetBuildInfo

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 346 · function

```
void UAnalyticsBlueprintLibrary::SetBuildInfo(const FString & BuildInfo)
```

AST · строки 346–357

```
348 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
349 Если (Provider.IsValid())
351   Вызывает Provider->SetBuildInfo(BuildInfo)
353 Иначе
355   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "SetBuildInfo: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592054"></a>

## UAnalyticsBlueprintLibrary::RecordErrorWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 359 · function

```
void UAnalyticsBlueprintLibrary::RecordErrorWithAttributes(const FString & Error,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 359–370

```
361 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
362 Если (Provider.IsValid())
364   Вызывает Provider->RecordError(Error, ConvertAttrs(Attributes))
366 Иначе
368   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordErrorWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592055"></a>

## UAnalyticsBlueprintLibrary::RecordError

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 372 · function

```
void UAnalyticsBlueprintLibrary::RecordError(const FString & Error)
```

AST · строки 372–383

```
374 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
375 Если (Provider.IsValid())
377   Вызывает Provider->RecordError(Error)
379 Иначе
381   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordError: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592056"></a>

## UAnalyticsBlueprintLibrary::RecordProgressWithFullHierarchyAndAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 385 · function

```
void UAnalyticsBlueprintLibrary::RecordProgressWithFullHierarchyAndAttributes(const FString & ProgressType,const TArray<FString> & ProgressNames,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 385–396

```
387 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
388 Если (Provider.IsValid())
390   Вызывает Provider->RecordProgress(ProgressType, ProgressNames, ConvertAttrs(Attributes))
392 Иначе
394   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordProgressWithFullHierarchyAndAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592057"></a>

## UAnalyticsBlueprintLibrary::RecordProgressWithAttributes

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 398 · function

```
void UAnalyticsBlueprintLibrary::RecordProgressWithAttributes(const FString & ProgressType,const FString & ProgressName,const TArray<FAnalyticsEventAttr> & Attributes)
```

AST · строки 398–409

```
400 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
401 Если (Provider.IsValid())
403   Вызывает Provider->RecordProgress(ProgressType, ProgressName, ConvertAttrs(Attributes))
405 Иначе
407   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordProgressWithAttributes: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592058"></a>

## UAnalyticsBlueprintLibrary::RecordProgress

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibrary.cpp, строка 411 · function

```
void UAnalyticsBlueprintLibrary::RecordProgress(const FString & ProgressType,const FString & ProgressName)
```

AST · строки 411–422

```
413 Объявляет — TSharedPtr<IAnalyticsProvider> Provider = FAnalytics::Get().GetDefaultConfiguredProvider();
414 Если (Provider.IsValid())
416   Вызывает Provider->RecordProgress(ProgressType, ProgressName)
418 Иначе
420   Вызывает UE_LOGF(LogAnalyticsBPLib, Warning, "RecordProgress: Failed to get the default analytics provider. Double check your [Analytics] configuration in your INI")
```

<a id="sym-592059"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibraryModule.cpp, строка 5 · function

```
IMPLEMENT_MODULE(FAnalyticsBlueprintLibraryModule,AnalyticsBlueprintLibrary)
```

Границы Ctags · строки 5–9

```
8 Пустое тело функции.
```

<a id="sym-592060"></a>

## FAnalyticsBlueprintLibraryModule::ShutdownModule

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Private/AnalyticsBlueprintLibraryModule.cpp, строка 11 · function

```
void FAnalyticsBlueprintLibraryModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-592061"></a>

## FAnalyticsBlueprintLibraryModule::Get

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Public/AnalyticsBlueprintLibraryModule.h, строка 23 · function

```
FAnalyticsBlueprintLibraryModule & FAnalyticsBlueprintLibraryModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsBlueprintLibraryModule >( "AnalyticsBlueprintLibrary" )
```

<a id="sym-592062"></a>

## FAnalyticsBlueprintLibraryModule::StartupModule

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Public/AnalyticsBlueprintLibraryModule.h, строка 29 · prototype

```
void FAnalyticsBlueprintLibraryModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-592063"></a>

## FAnalyticsBlueprintLibraryModule::ShutdownModule

Plugins/Runtime/Analytics/AnalyticsBlueprintLibrary/Source/AnalyticsBlueprintLibrary/Public/AnalyticsBlueprintLibraryModule.h, строка 30 · prototype

```
void FAnalyticsBlueprintLibraryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592060)

<a id="sym-592064"></a>

## UAnalyticsMulticastSettings::ReadConfigSettings

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Classes/AnalyticsMulticastSettings.h, строка 37 · prototype

```
void UAnalyticsMulticastSettings::ReadConfigSettings()
```

[Разбор связанной реализации](symbols-0593.md#sym-592072)

Комментарий исходника

```
Provides a mechanism to read the section based information into this UObject's properties
```

<a id="sym-592065"></a>

## UAnalyticsMulticastSettings::WriteConfigSettings

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Classes/AnalyticsMulticastSettings.h, строка 41 · prototype

```
void UAnalyticsMulticastSettings::WriteConfigSettings()
```

[Разбор связанной реализации](symbols-0593.md#sym-592073)

Комментарий исходника

```
Provides a mechanism to save this object's properties to the section based ini values
```

<a id="sym-592066"></a>

## UAnalyticsMulticastSettings::BuildArrayFromString

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Classes/AnalyticsMulticastSettings.h, строка 45 · prototype

```
void UAnalyticsMulticastSettings::BuildArrayFromString(const FString & List,TArray<FString> & Array)
```

[Разбор связанной реализации](symbols-0593.md#sym-592074)

Комментарий исходника

```
Helper to populate an array with the results of the config read
```

<a id="sym-592067"></a>

## UAnalyticsMulticastSettings::BuildStringFromArray

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Classes/AnalyticsMulticastSettings.h, строка 47 · prototype

```
FString UAnalyticsMulticastSettings::BuildStringFromArray(TArray<FString> & Array)
```

[Разбор связанной реализации](symbols-0593.md#sym-592075)

Комментарий исходника

```
Helper to build the comma delimited string from the array
```

<a id="sym-592068"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FAnalyticsMulticastEditorModule,AnalyticsMulticastEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592069"></a>

## FAnalyticsMulticastEditorModule::StartupModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 12 · function

```
void FAnalyticsMulticastEditorModule::StartupModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-592070"></a>

## FAnalyticsMulticastEditorModule::ShutdownModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 16 · function

```
void FAnalyticsMulticastEditorModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-592071"></a>

## UAnalyticsMulticastSettings::UAnalyticsMulticastSettings

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 20 · function

```
UAnalyticsMulticastSettings::UAnalyticsMulticastSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–25

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в SettingsDisplayName значение LOCTEXT("SettingsDisplayName", "Multicast")
24 Записывает в SettingsTooltip значение LOCTEXT("SettingsTooltip", "Configuration settings for the Multicast Analytics Provider")
```

<a id="sym-592072"></a>

## UAnalyticsMulticastSettings::ReadConfigSettings

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 27 · function

```
void UAnalyticsMulticastSettings::ReadConfigSettings()
```

AST · строки 27–52

```
29 Объявляет — FString ProviderList = FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetReleaseIniSection(), TEXT("ProviderModuleNames"), true);
30 Вызывает BuildArrayFromString(ProviderList, ReleaseMulticastProviders)
32 Объявляет — FString ProviderList2 = FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetTestIniSection(), TEXT("ProviderModuleNames"), true);
33 Если (ProviderList2.Len() == 0)
35   Записывает в ProviderList2 значение ProviderList
37 Вызывает BuildArrayFromString(ProviderList2, TestMulticastProviders)
39 Объявляет — FString ProviderList3 = FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetDebugIniSection(), TEXT("ProviderModuleNames"), true);
40 Если (ProviderList3.Len() == 0)
42   Записывает в ProviderList3 значение ProviderList
44 Вызывает BuildArrayFromString(ProviderList3, DebugMulticastProviders)
46 Объявляет — FString ProviderList4 = FAnalytics::Get().GetConfigValueFromIni(GetIniName(), GetDevelopmentIniSection(), TEXT("ProviderModuleNames"), true);
47 Если (ProviderList4.Len() == 0)
49   Записывает в ProviderList4 значение ProviderList
51 Вызывает BuildArrayFromString(ProviderList4, DevelopmentMulticastProviders)
```

<a id="sym-592073"></a>

## UAnalyticsMulticastSettings::WriteConfigSettings

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 54 · function

```
void UAnalyticsMulticastSettings::WriteConfigSettings()
```

AST · строки 54–67

```
56 Объявляет — FString ProviderList = BuildStringFromArray(ReleaseMulticastProviders);
57 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetReleaseIniSection(), TEXT("ProviderModuleNames"), ProviderList)
59 Записывает в ProviderList значение BuildStringFromArray(TestMulticastProviders)
60 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetTestIniSection(), TEXT("ProviderModuleNames"), ProviderList)
62 Записывает в ProviderList значение BuildStringFromArray(DebugMulticastProviders)
63 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetDebugIniSection(), TEXT("ProviderModuleNames"), ProviderList)
65 Записывает в ProviderList значение BuildStringFromArray(DevelopmentMulticastProviders)
66 Вызывает FAnalytics::Get().WriteConfigValueToIni(GetIniName(), GetDevelopmentIniSection(), TEXT("ProviderModuleNames"), ProviderList)
```

<a id="sym-592074"></a>

## UAnalyticsMulticastSettings::BuildArrayFromString

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 69 · function

```
void UAnalyticsMulticastSettings::BuildArrayFromString(const FString & List,TArray<FString> & Array)
```

AST · строки 69–73

```
71 Вызывает Array.Empty()
72 Вызывает List.ParseIntoArray(Array, TEXT(","), true)
```

<a id="sym-592075"></a>

## UAnalyticsMulticastSettings::BuildStringFromArray

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Private/AnalyticsMulticastEditor.cpp, строка 75 · function

```
FString UAnalyticsMulticastSettings::BuildStringFromArray(TArray<FString> & Array)
```

AST · строки 75–88

```
77 Объявляет — FString List;
79 Перебор — for (auto ProviderName : Array)
81   Если (List.Len() > 0)
83     Обновляет List операцией += с TEXT(",")
85   Обновляет List операцией += с ProviderName
87 Возвращает List
```

<a id="sym-592076"></a>

## FAnalyticsMulticastEditorModule::StartupModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Public/AnalyticsMulticastEditor.h, строка 12 · prototype

```
void FAnalyticsMulticastEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592069)

<a id="sym-592077"></a>

## FAnalyticsMulticastEditorModule::ShutdownModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnaltyicsMulticastEditor/Public/AnalyticsMulticastEditor.h, строка 13 · prototype

```
void FAnalyticsMulticastEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592070)

<a id="sym-592078"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FAnalyticsMulticast,AnalyticsMulticast)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592079"></a>

## FAnalyticsProviderMulticast::FAnalyticsProviderMulticast

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 14 · prototype

```
FAnalyticsProviderMulticast::FAnalyticsProviderMulticast(const FAnalyticsMulticast::Config & ConfigValues,const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

[Разбор связанной реализации](symbols-0593.md#sym-592113)

<a id="sym-592080"></a>

## FAnalyticsProviderMulticast::Create

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 17 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsProviderMulticast::Create(const FAnalyticsMulticast::Config & ConfigValues,const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

AST · строки 17–24

```
19 Если (!Provider.IsValid())
21   Записывает в Provider значение TSharedPtr<IAnalyticsProvider>(new FAnalyticsProviderMulticast(ConfigValues, GetConfigValue))
23 Возвращает Provider
```

<a id="sym-592081"></a>

## FAnalyticsProviderMulticast::Destroy

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 25 · function

```
void FAnalyticsProviderMulticast::Destroy()
```

Передаёт управление Provider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Provider.Reset()
```

<a id="sym-592082"></a>

## FAnalyticsProviderMulticast::StartSession

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 30 · prototype

```
bool FAnalyticsProviderMulticast::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592115)

<a id="sym-592083"></a>

## FAnalyticsProviderMulticast::EndSession

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 31 · prototype

```
void FAnalyticsProviderMulticast::EndSession()
```

[Разбор связанной реализации](symbols-0593.md#sym-592116)

<a id="sym-592084"></a>

## FAnalyticsProviderMulticast::FlushEvents

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 32 · prototype

```
void FAnalyticsProviderMulticast::FlushEvents()
```

[Разбор связанной реализации](symbols-0593.md#sym-592117)

<a id="sym-592085"></a>

## FAnalyticsProviderMulticast::SetUserID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 34 · prototype

```
void FAnalyticsProviderMulticast::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-0593.md#sym-592118)

<a id="sym-592086"></a>

## FAnalyticsProviderMulticast::GetUserID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 35 · prototype

```
FString FAnalyticsProviderMulticast::GetUserID() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592119)

<a id="sym-592087"></a>

## FAnalyticsProviderMulticast::GetSessionID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 37 · prototype

```
FString FAnalyticsProviderMulticast::GetSessionID() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592120)

<a id="sym-592088"></a>

## FAnalyticsProviderMulticast::SetSessionID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 38 · prototype

```
bool FAnalyticsProviderMulticast::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-0593.md#sym-592121)

<a id="sym-592089"></a>

## FAnalyticsProviderMulticast::RecordEvent

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 40 · prototype

```
void FAnalyticsProviderMulticast::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592122)

<a id="sym-592090"></a>

## FAnalyticsProviderMulticast::RecordItemPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 41 · prototype

```
void FAnalyticsProviderMulticast::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

[Разбор связанной реализации](symbols-0593.md#sym-592123)

<a id="sym-592091"></a>

## FAnalyticsProviderMulticast::RecordCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 42 · prototype

```
void FAnalyticsProviderMulticast::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

[Разбор связанной реализации](symbols-0593.md#sym-592124)

<a id="sym-592092"></a>

## FAnalyticsProviderMulticast::RecordCurrencyGiven

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 43 · prototype

```
void FAnalyticsProviderMulticast::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-0593.md#sym-592125)

<a id="sym-592093"></a>

## FAnalyticsProviderMulticast::SetDefaultEventAttributes

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 45 · prototype

```
void FAnalyticsProviderMulticast::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592136)

<a id="sym-592094"></a>

## FAnalyticsProviderMulticast::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 46 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderMulticast::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592137)

<a id="sym-592095"></a>

## FAnalyticsProviderMulticast::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 47 · prototype

```
int32 FAnalyticsProviderMulticast::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592138)

<a id="sym-592096"></a>

## FAnalyticsProviderMulticast::GetDefaultEventAttribute

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 48 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderMulticast::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592139)

<a id="sym-592097"></a>

## FAnalyticsProviderMulticast::~FAnalyticsProviderMulticast

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 50 · prototype

```
FAnalyticsProviderMulticast::~FAnalyticsProviderMulticast()
```

[Разбор связанной реализации](symbols-0593.md#sym-592114)

<a id="sym-592098"></a>

## FAnalyticsProviderMulticast::HasValidProviders

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 52 · function

```
bool FAnalyticsProviderMulticast::HasValidProviders() const
```

AST · строки 52–52

```
52 Возвращает Providers.Num() > 0
```

<a id="sym-592099"></a>

## FAnalyticsProviderMulticast::SetBuildInfo

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 54 · prototype

```
void FAnalyticsProviderMulticast::SetBuildInfo(const FString & InBuildInfo)
```

[Разбор связанной реализации](symbols-0593.md#sym-592126)

<a id="sym-592100"></a>

## FAnalyticsProviderMulticast::SetGender

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 55 · prototype

```
void FAnalyticsProviderMulticast::SetGender(const FString & InGender)
```

[Разбор связанной реализации](symbols-0593.md#sym-592127)

<a id="sym-592101"></a>

## FAnalyticsProviderMulticast::SetLocation

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 56 · prototype

```
void FAnalyticsProviderMulticast::SetLocation(const FString & InLocation)
```

[Разбор связанной реализации](symbols-0593.md#sym-592128)

<a id="sym-592102"></a>

## FAnalyticsProviderMulticast::SetAge

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 57 · prototype

```
void FAnalyticsProviderMulticast::SetAge(const int32 InAge)
```

[Разбор связанной реализации](symbols-0593.md#sym-592129)

<a id="sym-592103"></a>

## FAnalyticsProviderMulticast::RecordItemPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 59 · prototype

```
void FAnalyticsProviderMulticast::RecordItemPurchase(const FString & ItemId,int ItemQuantity,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592130)

<a id="sym-592104"></a>

## FAnalyticsProviderMulticast::RecordCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 60 · prototype

```
void FAnalyticsProviderMulticast::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592131)

<a id="sym-592105"></a>

## FAnalyticsProviderMulticast::RecordCurrencyGiven

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 61 · prototype

```
void FAnalyticsProviderMulticast::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592132)

<a id="sym-592106"></a>

## FAnalyticsProviderMulticast::RecordError

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 62 · prototype

```
void FAnalyticsProviderMulticast::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592133)

<a id="sym-592107"></a>

## FAnalyticsProviderMulticast::RecordProgress

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 63 · prototype

```
void FAnalyticsProviderMulticast::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592134)

<a id="sym-592108"></a>

## FAnalyticsProviderMulticast::RecordProgress

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 64 · prototype

```
void FAnalyticsProviderMulticast::RecordProgress(const FString & ProgressType,const TArray<FString> & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592135)

<a id="sym-592109"></a>

## FAnalyticsMulticast::StartupModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 74 · function

```
void FAnalyticsMulticast::StartupModule()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-592110"></a>

## FAnalyticsMulticast::ShutdownModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 78 · function

```
void FAnalyticsMulticast::ShutdownModule()
```

Передаёт управление FAnalyticsProviderMulticast::Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FAnalyticsProviderMulticast::Destroy()
```

<a id="sym-592111"></a>

## FAnalyticsMulticast::CreateAnalyticsProvider

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 83 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsMulticast::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 83–101

```
85 Если (GetConfigValue.IsBound())
87   Объявляет — Config ConfigValues;
88   Записывает в ConfigValues.ProviderModuleNames значение GetConfigValue.Execute(Config::GetKeyNameForProviderModuleNames(), true)
89   Если (ConfigValues.ProviderModuleNames.IsEmpty())
91     Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider delegate did not contain required parameter %ls", *Config::GetKeyNameForProviderModuleNames())
92     Возвращает NULL
94   Возвращает CreateAnalyticsProvider(ConfigValues, GetConfigValue)
96 Иначе
98   Вызывает UE_LOGF(LogAnalytics, Warning, "CreateAnalyticsProvider called with an unbound delegate")
100 Возвращает NULL
```

<a id="sym-592112"></a>

## FAnalyticsMulticast::CreateAnalyticsProvider

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 103 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsMulticast::CreateAnalyticsProvider(const Config & ConfigValues,const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

Возвращает результат FAnalyticsProviderMulticast::Create с аргументами ConfigValues, GetConfigValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает FAnalyticsProviderMulticast::Create(ConfigValues, GetConfigValue)
```

<a id="sym-592113"></a>

## FAnalyticsProviderMulticast::FAnalyticsProviderMulticast

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 111 · function

```
FAnalyticsProviderMulticast::FAnalyticsProviderMulticast(const FAnalyticsMulticast::Config & ConfigValues,const FAnalyticsProviderConfigurationDelegate & GetConfigValue)
```

AST · строки 111–129

```
113 Вызывает UE_LOGF(LogAnalytics, Verbose, "Initializing Multicast Analytics provider")
115 Если (GetConfigValue.IsBound())
117   Объявляет — TArray<FString> ModuleNamesArray;
118   Вызывает ConfigValues.ProviderModuleNames.ParseIntoArray(ModuleNamesArray, TEXT(","), true)
119   Цикл — for (TArray<FString>::TConstIterator it(ModuleNamesArray);it;++it)
121     Объявляет — TSharedPtr<IAnalyticsProvider> NewProvider = FAnalytics::Get().CreateAnalyticsProvider(FName(**it), GetConfigValue);
122     Если (NewProvider.IsValid())
124       Вызывает Providers.Add(NewProvider)
125       Вызывает ProviderModules.Add(*it)
```

<a id="sym-592114"></a>

## FAnalyticsProviderMulticast::~FAnalyticsProviderMulticast

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 131 · function

```
FAnalyticsProviderMulticast::~FAnalyticsProviderMulticast()
```

Передаёт управление UE_LOGF с аргументами LogAnalytics, Verbose, "Destroying Multicast Analytics provider". Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает UE_LOGF(LogAnalytics, Verbose, "Destroying Multicast Analytics provider")
```

<a id="sym-592115"></a>

## FAnalyticsProviderMulticast::StartSession

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 136 · function

```
bool FAnalyticsProviderMulticast::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 136–144

```
138 Объявляет — bool bResult = false;
139 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
141   Обновляет bResult операцией |= с (*it)->StartSession(Attributes)
143 Возвращает bResult
```

<a id="sym-592116"></a>

## FAnalyticsProviderMulticast::EndSession

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 146 · function

```
void FAnalyticsProviderMulticast::EndSession()
```

AST · строки 146–152

```
148 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
150   Вызывает (*it)->EndSession()
```

<a id="sym-592117"></a>

## FAnalyticsProviderMulticast::FlushEvents

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 154 · function

```
void FAnalyticsProviderMulticast::FlushEvents()
```

AST · строки 154–160

```
156 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
158   Вызывает (*it)->FlushEvents()
```

<a id="sym-592118"></a>

## FAnalyticsProviderMulticast::SetUserID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 162 · function

```
void FAnalyticsProviderMulticast::SetUserID(const FString & InUserID)
```

AST · строки 162–168

```
164 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
166   Вызывает (*it)->SetUserID(InUserID)
```

<a id="sym-592119"></a>

## FAnalyticsProviderMulticast::GetUserID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 170 · function

```
FString FAnalyticsProviderMulticast::GetUserID() const
```

AST · строки 170–177

```
172 Если (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it)
174   Возвращает (*it)->GetUserID()
176 Возвращает FString()
```

<a id="sym-592120"></a>

## FAnalyticsProviderMulticast::GetSessionID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 179 · function

```
FString FAnalyticsProviderMulticast::GetSessionID() const
```

AST · строки 179–189

```
182 Объявляет — FString Result;
183 Цикл — for (int i=0;i<Providers.Num();++i)
185   Если (i>0)
185     Обновляет Result операцией += с "##"
186   Обновляет Result операцией += с ProviderModules[i] + "@@" + Providers[i]->GetSessionID()
188 Возвращает Result
```

<a id="sym-592121"></a>

## FAnalyticsProviderMulticast::SetSessionID

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 191 · function

```
bool FAnalyticsProviderMulticast::SetSessionID(const FString & InSessionID)
```

AST · строки 191–216

```
193 Объявляет — bool bResult = false;
195 Объявляет — TArray<FString> SessionIDs;
197 Вызывает InSessionID.ParseIntoArray(SessionIDs, TEXT("##"), true)
198 Цикл — for (TArray<FString>::TConstIterator it(SessionIDs);it;++it)
200   Объявляет — FString ModuleName, SessionID;
202   Если (it->Split(TEXT("@@"), &ModuleName, &SessionID))
205     Цикл — for (int i=0;i<Providers.Num();++i)
208       Если (ProviderModules[i] == ModuleName && !SessionID.IsEmpty())
210         Обновляет bResult операцией |= с Providers[i]->SetSessionID(SessionID)
215 Возвращает bResult
```

<a id="sym-592122"></a>

## FAnalyticsProviderMulticast::RecordEvent

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 219 · function

```
void FAnalyticsProviderMulticast::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 219–225

```
221 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
223   Вызывает (*it)->RecordEvent(EventName, Attributes)
```

<a id="sym-592123"></a>

## FAnalyticsProviderMulticast::RecordItemPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 227 · function

```
void FAnalyticsProviderMulticast::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

AST · строки 227–233

```
229 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
231   Вызывает (*it)->RecordItemPurchase(ItemId, Currency, PerItemCost, ItemQuantity)
```

<a id="sym-592124"></a>

## FAnalyticsProviderMulticast::RecordCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 235 · function

```
void FAnalyticsProviderMulticast::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST · строки 235–241

```
237 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
239   Вызывает (*it)->RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount, RealCurrencyType, RealMoneyCost, PaymentProvider)
```

<a id="sym-592125"></a>

## FAnalyticsProviderMulticast::RecordCurrencyGiven

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 243 · function

```
void FAnalyticsProviderMulticast::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST · строки 243–249

```
245 Цикл — for (TArray<TSharedPtr<IAnalyticsProvider> >::TConstIterator it(Providers);it;++it)
247   Вызывает (*it)->RecordCurrencyGiven(GameCurrencyType, GameCurrencyAmount)
```

<a id="sym-592126"></a>

## FAnalyticsProviderMulticast::SetBuildInfo

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 251 · function

```
void FAnalyticsProviderMulticast::SetBuildInfo(const FString & InBuildInfo)
```

AST · строки 251–257

```
253 Перебор — for (auto CurrentProvider : Providers)
255   Вызывает CurrentProvider->SetBuildInfo(InBuildInfo)
```

<a id="sym-592127"></a>

## FAnalyticsProviderMulticast::SetGender

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 259 · function

```
void FAnalyticsProviderMulticast::SetGender(const FString & InGender)
```

AST · строки 259–265

```
261 Перебор — for (auto CurrentProvider : Providers)
263   Вызывает CurrentProvider->SetGender(InGender)
```

<a id="sym-592128"></a>

## FAnalyticsProviderMulticast::SetLocation

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 267 · function

```
void FAnalyticsProviderMulticast::SetLocation(const FString & InLocation)
```

AST · строки 267–273

```
269 Перебор — for (auto CurrentProvider : Providers)
271   Вызывает CurrentProvider->SetLocation(InLocation)
```

<a id="sym-592129"></a>

## FAnalyticsProviderMulticast::SetAge

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 275 · function

```
void FAnalyticsProviderMulticast::SetAge(const int32 InAge)
```

AST · строки 275–281

```
277 Перебор — for (auto CurrentProvider : Providers)
279   Вызывает CurrentProvider->SetAge(InAge)
```

<a id="sym-592130"></a>

## FAnalyticsProviderMulticast::RecordItemPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 283 · function

```
void FAnalyticsProviderMulticast::RecordItemPurchase(const FString & ItemId,int ItemQuantity,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 283–289

```
285 Перебор — for (auto CurrentProvider : Providers)
287   Вызывает CurrentProvider->RecordItemPurchase(ItemId, ItemQuantity, EventAttrs)
```

<a id="sym-592131"></a>

## FAnalyticsProviderMulticast::RecordCurrencyPurchase

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 291 · function

```
void FAnalyticsProviderMulticast::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 291–297

```
293 Перебор — for (auto CurrentProvider : Providers)
295   Вызывает CurrentProvider->RecordCurrencyPurchase(GameCurrencyType, GameCurrencyAmount, EventAttrs)
```

<a id="sym-592132"></a>

## FAnalyticsProviderMulticast::RecordCurrencyGiven

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 299 · function

```
void FAnalyticsProviderMulticast::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 299–305

```
301 Перебор — for (auto CurrentProvider : Providers)
303   Вызывает CurrentProvider->RecordCurrencyGiven(GameCurrencyType, GameCurrencyAmount, EventAttrs)
```

<a id="sym-592133"></a>

## FAnalyticsProviderMulticast::RecordError

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 307 · function

```
void FAnalyticsProviderMulticast::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 307–313

```
309 Перебор — for (auto CurrentProvider : Providers)
311   Вызывает CurrentProvider->RecordError(Error, EventAttrs)
```

<a id="sym-592134"></a>

## FAnalyticsProviderMulticast::RecordProgress

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 315 · function

```
void FAnalyticsProviderMulticast::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 315–321

```
317 Перебор — for (auto CurrentProvider : Providers)
319   Вызывает CurrentProvider->RecordProgress(ProgressType, ProgressHierarchy, EventAttrs)
```

<a id="sym-592135"></a>

## FAnalyticsProviderMulticast::RecordProgress

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 323 · function

```
void FAnalyticsProviderMulticast::RecordProgress(const FString & ProgressType,const TArray<FString> & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

AST · строки 323–329

```
325 Перебор — for (auto CurrentProvider : Providers)
327   Вызывает CurrentProvider->RecordProgress(ProgressType, ProgressHierarchy, EventAttrs)
```

<a id="sym-592136"></a>

## FAnalyticsProviderMulticast::SetDefaultEventAttributes

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 331 · function

```
void FAnalyticsProviderMulticast::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

AST · строки 331–339

```
333 Записывает в DefaultEventAttributes значение Attributes
335 Перебор — for (auto CurrentProvider : Providers)
337   Вызывает CurrentProvider->SetDefaultEventAttributes(CopyTemp(DefaultEventAttributes))
```

<a id="sym-592137"></a>

## FAnalyticsProviderMulticast::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 341 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderMulticast::GetDefaultEventAttributesSafe() const
```

AST · строки 341–344

```
343 Возвращает DefaultEventAttributes
```

<a id="sym-592138"></a>

## FAnalyticsProviderMulticast::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 346 · function

```
int32 FAnalyticsProviderMulticast::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-592139"></a>

## FAnalyticsProviderMulticast::GetDefaultEventAttribute

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Private/AnalyticsMulticast.cpp, строка 351 · function

```
FAnalyticsEventAttribute FAnalyticsProviderMulticast::GetDefaultEventAttribute(int AttributeIndex) const
```

Возвращает результат индексирования DefaultEventAttributes значением AttributeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DefaultEventAttributes.

AST · строки 351–354

```
353 Возвращает DefaultEventAttributes[AttributeIndex]
```

<a id="sym-592140"></a>

## FAnalyticsMulticast::Get

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Public/AnalyticsMulticast.h, строка 28 · function

```
FAnalyticsMulticast & FAnalyticsMulticast::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsMulticast >( "AnalyticsMulticast" )
```

<a id="sym-592141"></a>

## FAnalyticsMulticast::Config::GetKeyNameForProviderModuleNames

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Public/AnalyticsMulticast.h, строка 50 · function

```
FString FAnalyticsMulticast::Config::GetKeyNameForProviderModuleNames()
```

Возвращает результат TEXT с аргументами "ProviderModuleNames". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("ProviderModuleNames")
```

<a id="sym-592142"></a>

## FAnalyticsMulticast::CreateAnalyticsProvider

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Public/AnalyticsMulticast.h, строка 65 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsMulticast::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592111)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object. 

When a particular provider module is loaded, it will create an instance and use the
provided Configuration delegate to configure each provider.
```

<a id="sym-592143"></a>

## FAnalyticsMulticast::CreateAnalyticsProvider

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Public/AnalyticsMulticast.h, строка 71 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsMulticast::CreateAnalyticsProvider(const Config & ConfigValues,const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592112)

Комментарий исходника

```
Construct an analytics provider directly from a config object (and a delegate to provide configuration to each configured provider).
```

<a id="sym-592144"></a>

## FAnalyticsMulticast::StartupModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Public/AnalyticsMulticast.h, строка 74 · prototype

```
void FAnalyticsMulticast::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592109)

<a id="sym-592145"></a>

## FAnalyticsMulticast::ShutdownModule

Plugins/Runtime/Analytics/AnalyticsMulticast/Source/AnalyticsMulticast/Public/AnalyticsMulticast.h, строка 75 · prototype

```
void FAnalyticsMulticast::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592110)

<a id="sym-592146"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFileLoggingAnalytics,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592147"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 10 · function

```
IMPLEMENT_MODULE(FAnalyticsFileLogging,FileLogging)
```

Границы Ctags · строки 10–15

```
14 Записывает в FileLoggingProvider значение MakeShareable(new FAnalyticsProviderFileLogging())
```

<a id="sym-592148"></a>

## FAnalyticsFileLogging::ShutdownModule

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 17 · function

```
void FAnalyticsFileLogging::ShutdownModule()
```

AST · строки 17–23

```
19 Если (FileLoggingProvider.IsValid())
21   Вызывает FileLoggingProvider->EndSession()
```

<a id="sym-592149"></a>

## FAnalyticsFileLogging::CreateAnalyticsProvider

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 25 · function

```
TSharedPtr<IAnalyticsProvider> FAnalyticsFileLogging::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

AST · строки 25–28

```
27 Возвращает FileLoggingProvider
```

<a id="sym-592150"></a>

## FAnalyticsProviderFileLogging::FAnalyticsProviderFileLogging

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 32 · function

```
FAnalyticsProviderFileLogging::FAnalyticsProviderFileLogging()
```

AST · строки 32–41

```
32 Инициализирует — : bHasSessionStarted(false), bHasWrittenFirstEvent(false), Age(0), FileArchive(nullptr)
38 Записывает в FileArchive значение nullptr
39 Записывает в AnalyticsFilePath значение FPaths::ProjectSavedDir() + TEXT("Analytics/")
40 Записывает в UserId значение FPlatformMisc::GetLoginId()
```

<a id="sym-592151"></a>

## FAnalyticsProviderFileLogging::~FAnalyticsProviderFileLogging

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 43 · function

```
FAnalyticsProviderFileLogging::~FAnalyticsProviderFileLogging()
```

AST · строки 43–49

```
45 Если (bHasSessionStarted)
47   Вызывает EndSession()
```

<a id="sym-592152"></a>

## FAnalyticsProviderFileLogging::StartSession

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 51 · function

```
bool FAnalyticsProviderFileLogging::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 51–91

```
53 Если (bHasSessionStarted)
55   Вызывает EndSession()
57 Записывает в SessionId значение UserId + TEXT("-") + FDateTime::Now().ToString()
58 Объявляет — const FString FileName = AnalyticsFilePath + SessionId + TEXT(".analytics");
60 Записывает в FileArchive значение IFileManager::Get().CreateFileWriter(*FileName)
61 Если (FileArchive != nullptr)
63   Вызывает FileArchive->Logf(TEXT("{"))
64   Вызывает FileArchive->Logf(TEXT("\t\"sessionId\" : \"%s\","), *SessionId)
65   Вызывает FileArchive->Logf(TEXT("\t\"userId\" : \"%s\","), *UserId)
66   Если (BuildInfo.Len() > 0)
68     Вызывает FileArchive->Logf(TEXT("\t\"buildInfo\" : \"%s\","), *BuildInfo)
70   Если (Age != 0)
72     Вызывает FileArchive->Logf(TEXT("\t\"age\" : %d,"), Age)
74   Если (Gender.Len() > 0)
76     Вызывает FileArchive->Logf(TEXT("\t\"gender\" : \"%s\","), *Gender)
78   Если (Location.Len() > 0)
80     Вызывает FileArchive->Logf(TEXT("\t\"location\" : \"%s\","), *Location)
82   Вызывает FileArchive->Logf(TEXT("\t\"events\" : ["))
83   Записывает в bHasSessionStarted значение true
84   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Session created file (%ls) for user (%ls)", *FileName, *UserId)
86 Иначе
88   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::StartSession failed to create file to log analytics events to")
90 Возвращает bHasSessionStarted
```

<a id="sym-592153"></a>

## FAnalyticsProviderFileLogging::EndSession

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 93 · function

```
void FAnalyticsProviderFileLogging::EndSession()
```

AST · строки 93–107

```
95 Если (FileArchive != nullptr)
97   Вызывает FileArchive->Logf(TEXT("\t]"))
98   Вызывает FileArchive->Logf(TEXT("}"))
99   Вызывает FileArchive->Flush()
100   Вызывает FileArchive->Close()
101   Операция — delete FileArchive
102   Записывает в FileArchive значение nullptr
103   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Session ended for user (%ls) and session id (%ls)", *UserId, *SessionId)
105 Записывает в bHasWrittenFirstEvent значение false
106 Записывает в bHasSessionStarted значение false
```

<a id="sym-592154"></a>

## FAnalyticsProviderFileLogging::FlushEvents

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 109 · function

```
void FAnalyticsProviderFileLogging::FlushEvents()
```

AST · строки 109–116

```
111 Если (FileArchive != nullptr)
113   Вызывает FileArchive->Flush()
114   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Analytics file flushed")
```

<a id="sym-592155"></a>

## FAnalyticsProviderFileLogging::SetUserID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 118 · function

```
void FAnalyticsProviderFileLogging::SetUserID(const FString & InUserID)
```

AST · строки 118–130

```
120 Если (!bHasSessionStarted)
122   Записывает в UserId значение InUserID
123   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "User is now (%ls)", *UserId)
125 Иначе
128   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::SetUserID called while a session is in progress. Ignoring.")
```

<a id="sym-592156"></a>

## FAnalyticsProviderFileLogging::GetUserID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 132 · function

```
FString FAnalyticsProviderFileLogging::GetUserID() const
```

AST · строки 132–135

```
134 Возвращает UserId
```

<a id="sym-592157"></a>

## FAnalyticsProviderFileLogging::GetSessionID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 137 · function

```
FString FAnalyticsProviderFileLogging::GetSessionID() const
```

AST · строки 137–140

```
139 Возвращает SessionId
```

<a id="sym-592158"></a>

## FAnalyticsProviderFileLogging::SetSessionID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 142 · function

```
bool FAnalyticsProviderFileLogging::SetSessionID(const FString & InSessionID)
```

AST · строки 142–155

```
144 Если (!bHasSessionStarted)
146   Записывает в SessionId значение InSessionID
147   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Session is now (%ls)", *SessionId)
149 Иначе
152   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::SetSessionID called while a session is in progress. Ignoring.")
154 Возвращает !bHasSessionStarted
```

<a id="sym-592159"></a>

## FAnalyticsProviderFileLogging::RecordEvent

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 157 · function

```
void FAnalyticsProviderFileLogging::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 157–225

```
159 Если (bHasSessionStarted)
161   Вызывает check(FileArchive != nullptr)
163   Если (bHasWrittenFirstEvent)
165     Вызывает FileArchive->Logf(TEXT(","))
167   Записывает в bHasWrittenFirstEvent значение true
169   Вызывает FileArchive->Logf(TEXT("\t\t{"))
170   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventName\" : \"%s\""), *EventName)
171   Если (Attributes.Num() > 0)
173     Вызывает FileArchive->Logf(TEXT(",\t\t\t\"attributes\" : ["))
174     Объявляет — bool bHasWrittenFirstAttr = false;
176     Перебор — for (auto Attr : DefaultEventAttributes)
178       Если (bHasWrittenFirstAttr)
180         Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
182       Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
183       Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
184       Если (Attr.IsJsonFragment())
186         Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : %s"), *Attr.GetValue())
188       Иначе
190         Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
192       Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
193       Записывает в bHasWrittenFirstAttr значение true
196     Перебор — for (auto Attr : Attributes)
198       Если (bHasWrittenFirstAttr)
200         Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
202       Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
203       Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
204       Если (Attr.IsJsonFragment())
206         Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : %s"), *Attr.GetValue())
208       Иначе
210         Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
212       Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
213       Записывает в bHasWrittenFirstAttr значение true
215     Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
217   Вызывает FileArchive->Logf(TEXT("\t\t}"))
219   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Analytics event (%ls) written with (%d) attributes", *EventName, Attributes.Num())
221 Иначе
223   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordEvent called before StartSession. Ignoring.")
```

<a id="sym-592160"></a>

## FAnalyticsProviderFileLogging::RecordItemPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 227 · function

```
void FAnalyticsProviderFileLogging::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

AST · строки 227–260

```
229 Если (bHasSessionStarted)
231   Вызывает check(FileArchive != nullptr)
233   Если (bHasWrittenFirstEvent)
235     Вызывает FileArchive->Logf(TEXT("\t\t,"))
237   Записывает в bHasWrittenFirstEvent значение true
239   Вызывает FileArchive->Logf(TEXT("\t\t{"))
240   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventName\" : \"recordItemPurchase\","))
242   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
243   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
245   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"itemId\", \t\"value\" : \"%s\" },"), *ItemId)
246   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"currency\", \t\"value\" : \"%s\" },"), *Currency)
247   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"perItemCost\", \t\"value\" : \"%d\" },"), PerItemCost)
248   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"itemQuantity\", \t\"value\" : \"%d\" }"), ItemQuantity)
250   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
252   Вызывает FileArchive->Logf(TEXT("\t\t}"))
254   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "(%d) number of item (%ls) purchased with (%ls) at a cost of (%d) each", ItemQuantity, *ItemId, *Currency, PerItemCost)
256 Иначе
258   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordItemPurchase called before StartSession. Ignoring.")
```

<a id="sym-592161"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 262 · function

```
void FAnalyticsProviderFileLogging::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

AST · строки 262–296

```
264 Если (bHasSessionStarted)
266   Вызывает check(FileArchive != nullptr)
268   Если (bHasWrittenFirstEvent)
270     Вызывает FileArchive->Logf(TEXT("\t\t,"))
272   Записывает в bHasWrittenFirstEvent значение true
274   Вызывает FileArchive->Logf(TEXT("\t\t{"))
275   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventName\" : \"recordCurrencyPurchase\","))
277   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
278   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
280   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"gameCurrencyType\", \t\"value\" : \"%s\" },"), *GameCurrencyType)
281   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"gameCurrencyAmount\", \t\"value\" : \"%d\" },"), GameCurrencyAmount)
282   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"realCurrencyType\", \t\"value\" : \"%s\" },"), *RealCurrencyType)
283   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"realMoneyCost\", \t\"value\" : \"%f\" },"), RealMoneyCost)
284   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"paymentProvider\", \t\"value\" : \"%s\" }"), *PaymentProvider)
286   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
288   Вызывает FileArchive->Logf(TEXT("\t\t}"))
290   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "(%d) amount of in game currency (%ls) purchased with (%ls) at a cost of (%f) each", GameCurrencyAmount, *GameCurrencyType, *RealCurrencyType, RealMoneyCost)
292 Иначе
294   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordCurrencyPurchase called before StartSession. Ignoring.")
```

<a id="sym-592162"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyGiven

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 298 · function

```
void FAnalyticsProviderFileLogging::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

AST · строки 298–329

```
300 Если (bHasSessionStarted)
302   Вызывает check(FileArchive != nullptr)
304   Если (bHasWrittenFirstEvent)
306     Вызывает FileArchive->Logf(TEXT("\t\t,"))
308   Записывает в bHasWrittenFirstEvent значение true
310   Вызывает FileArchive->Logf(TEXT("\t\t{"))
311   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventName\" : \"recordCurrencyGiven\","))
313   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
314   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
316   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"gameCurrencyType\", \t\"value\" : \"%s\" },"), *GameCurrencyType)
317   Вызывает FileArchive->Logf(TEXT("\t\t\t\t{ \"name\" : \"gameCurrencyAmount\", \t\"value\" : \"%d\" }"), GameCurrencyAmount)
319   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
321   Вызывает FileArchive->Logf(TEXT("\t\t}"))
323   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "(%d) amount of in game currency (%ls) given to user", GameCurrencyAmount, *GameCurrencyType)
325 Иначе
327   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordCurrencyGiven called before StartSession. Ignoring.")
```

<a id="sym-592163"></a>

## FAnalyticsProviderFileLogging::SetAge

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 331 · function

```
void FAnalyticsProviderFileLogging::SetAge(int InAge)
```

Выполняет присваивание Age из InAge. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в Age значение InAge
```

<a id="sym-592164"></a>

## FAnalyticsProviderFileLogging::SetLocation

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 336 · function

```
void FAnalyticsProviderFileLogging::SetLocation(const FString & InLocation)
```

Выполняет присваивание Location из InLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в Location значение InLocation
```

<a id="sym-592165"></a>

## FAnalyticsProviderFileLogging::SetGender

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 341 · function

```
void FAnalyticsProviderFileLogging::SetGender(const FString & InGender)
```

Выполняет присваивание Gender из InGender. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в Gender значение InGender
```

<a id="sym-592166"></a>

## FAnalyticsProviderFileLogging::SetBuildInfo

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 346 · function

```
void FAnalyticsProviderFileLogging::SetBuildInfo(const FString & InBuildInfo)
```

Выполняет присваивание BuildInfo из InBuildInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в BuildInfo значение InBuildInfo
```

<a id="sym-592167"></a>

## FAnalyticsProviderFileLogging::RecordError

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 351 · function

```
void FAnalyticsProviderFileLogging::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 351–392

```
353 Если (bHasSessionStarted)
355   Вызывает check(FileArchive != nullptr)
357   Если (bHasWrittenFirstEvent)
359     Вызывает FileArchive->Logf(TEXT("\t\t,"))
361   Записывает в bHasWrittenFirstEvent значение true
363   Вызывает FileArchive->Logf(TEXT("\t\t{"))
364   Вызывает FileArchive->Logf(TEXT("\t\t\t\"error\" : \"%s\","), *Error)
366   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
367   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
368   Объявляет — bool bHasWrittenFirstAttr = false;
370   Перебор — for (auto Attr : Attributes)
372     Если (bHasWrittenFirstAttr)
374       Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
376     Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
377     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
378     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
379     Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
380     Записывает в bHasWrittenFirstAttr значение true
382   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
384   Вызывает FileArchive->Logf(TEXT("\t\t}"))
386   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Error is (%ls) number of attributes is (%d)", *Error, Attributes.Num())
388 Иначе
390   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordError called before StartSession. Ignoring.")
```

<a id="sym-592168"></a>

## FAnalyticsProviderFileLogging::RecordProgress

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 394 · function

```
void FAnalyticsProviderFileLogging::RecordProgress(const FString & ProgressType,const FString & ProgressName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 394–437

```
396 Если (bHasSessionStarted)
398   Вызывает check(FileArchive != nullptr)
400   Если (bHasWrittenFirstEvent)
402     Вызывает FileArchive->Logf(TEXT("\t\t,"))
404   Записывает в bHasWrittenFirstEvent значение true
406   Вызывает FileArchive->Logf(TEXT("\t\t{"))
407   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventType\" : \"Progress\","))
408   Вызывает FileArchive->Logf(TEXT("\t\t\t\"progressType\" : \"%s\","), *ProgressType)
409   Вызывает FileArchive->Logf(TEXT("\t\t\t\"progressName\" : \"%s\","), *ProgressName)
411   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
412   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
413   Объявляет — bool bHasWrittenFirstAttr = false;
415   Перебор — for (auto Attr : Attributes)
417     Если (bHasWrittenFirstAttr)
419       Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
421     Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
422     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
423     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
424     Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
425     Записывает в bHasWrittenFirstAttr значение true
427   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
429   Вызывает FileArchive->Logf(TEXT("\t\t}"))
431   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Progress event is type (%ls), named (%ls), number of attributes is (%d)", *ProgressType, *ProgressName, Attributes.Num())
433 Иначе
435   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordProgress called before StartSession. Ignoring.")
```

<a id="sym-592169"></a>

## FAnalyticsProviderFileLogging::RecordItemPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 439 · function

```
void FAnalyticsProviderFileLogging::RecordItemPurchase(const FString & ItemId,int ItemQuantity,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 439–482

```
441 Если (bHasSessionStarted)
443   Вызывает check(FileArchive != nullptr)
445   Если (bHasWrittenFirstEvent)
447     Вызывает FileArchive->Logf(TEXT("\t\t,"))
449   Записывает в bHasWrittenFirstEvent значение true
451   Вызывает FileArchive->Logf(TEXT("\t\t{"))
452   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventType\" : \"ItemPurchase\","))
453   Вызывает FileArchive->Logf(TEXT("\t\t\t\"itemId\" : \"%s\","), *ItemId)
454   Вызывает FileArchive->Logf(TEXT("\t\t\t\"itemQuantity\" : %d,"), ItemQuantity)
456   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
457   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
458   Объявляет — bool bHasWrittenFirstAttr = false;
460   Перебор — for (auto Attr : Attributes)
462     Если (bHasWrittenFirstAttr)
464       Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
466     Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
467     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
468     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
469     Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
470     Записывает в bHasWrittenFirstAttr значение true
472   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
474   Вызывает FileArchive->Logf(TEXT("\t\t}"))
476   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Item purchase id (%ls), quantity (%d), number of attributes is (%d)", *ItemId, ItemQuantity, Attributes.Num())
478 Иначе
480   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordItemPurchase called before StartSession. Ignoring.")
```

<a id="sym-592170"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 484 · function

```
void FAnalyticsProviderFileLogging::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 484–527

```
486 Если (bHasSessionStarted)
488   Вызывает check(FileArchive != nullptr)
490   Если (bHasWrittenFirstEvent)
492     Вызывает FileArchive->Logf(TEXT("\t\t,"))
494   Записывает в bHasWrittenFirstEvent значение true
496   Вызывает FileArchive->Logf(TEXT("\t\t{"))
497   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventType\" : \"CurrencyPurchase\","))
498   Вызывает FileArchive->Logf(TEXT("\t\t\t\"gameCurrencyType\" : \"%s\","), *GameCurrencyType)
499   Вызывает FileArchive->Logf(TEXT("\t\t\t\"gameCurrencyAmount\" : %d,"), GameCurrencyAmount)
501   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
502   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
503   Объявляет — bool bHasWrittenFirstAttr = false;
505   Перебор — for (auto Attr : Attributes)
507     Если (bHasWrittenFirstAttr)
509       Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
511     Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
512     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
513     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
514     Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
515     Записывает в bHasWrittenFirstAttr значение true
517   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
519   Вызывает FileArchive->Logf(TEXT("\t\t}"))
521   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Currency purchase type (%ls), quantity (%d), number of attributes is (%d)", *GameCurrencyType, GameCurrencyAmount, Attributes.Num())
523 Иначе
525   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordCurrencyPurchase called before StartSession. Ignoring.")
```

<a id="sym-592171"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyGiven

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 529 · function

```
void FAnalyticsProviderFileLogging::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 529–572

```
531 Если (bHasSessionStarted)
533   Вызывает check(FileArchive != nullptr)
535   Если (bHasWrittenFirstEvent)
537     Вызывает FileArchive->Logf(TEXT("\t\t,"))
539   Записывает в bHasWrittenFirstEvent значение true
541   Вызывает FileArchive->Logf(TEXT("\t\t{"))
542   Вызывает FileArchive->Logf(TEXT("\t\t\t\"eventType\" : \"CurrencyGiven\","))
543   Вызывает FileArchive->Logf(TEXT("\t\t\t\"gameCurrencyType\" : \"%s\","), *GameCurrencyType)
544   Вызывает FileArchive->Logf(TEXT("\t\t\t\"gameCurrencyAmount\" : %d,"), GameCurrencyAmount)
546   Вызывает FileArchive->Logf(TEXT("\t\t\t\"attributes\" :"))
547   Вызывает FileArchive->Logf(TEXT("\t\t\t["))
548   Объявляет — bool bHasWrittenFirstAttr = false;
550   Перебор — for (auto Attr : Attributes)
552     Если (bHasWrittenFirstAttr)
554       Вызывает FileArchive->Logf(TEXT("\t\t\t,"))
556     Вызывает FileArchive->Logf(TEXT("\t\t\t{"))
557     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"name\" : \"%s\","), *Attr.GetName())
558     Вызывает FileArchive->Logf(TEXT("\t\t\t\t\"value\" : \"%s\""), *Attr.GetValue())
559     Вызывает FileArchive->Logf(TEXT("\t\t\t}"))
560     Записывает в bHasWrittenFirstAttr значение true
562   Вызывает FileArchive->Logf(TEXT("\t\t\t]"))
564   Вызывает FileArchive->Logf(TEXT("\t\t}"))
566   Вызывает UE_LOGF(LogFileLoggingAnalytics, Display, "Currency given type (%ls), quantity (%d), number of attributes is (%d)", *GameCurrencyType, GameCurrencyAmount, Attributes.Num())
568 Иначе
570   Вызывает UE_LOGF(LogFileLoggingAnalytics, Warning, "FAnalyticsProviderFileLogging::RecordCurrencyGiven called before StartSession. Ignoring.")
```

<a id="sym-592172"></a>

## FAnalyticsProviderFileLogging::SetDefaultEventAttributes

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 574 · function

```
void FAnalyticsProviderFileLogging::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

Выполняет присваивание DefaultEventAttributes из Attributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 574–577

```
576 Записывает в DefaultEventAttributes значение Attributes
```

<a id="sym-592173"></a>

## FAnalyticsProviderFileLogging::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 579 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderFileLogging::GetDefaultEventAttributesSafe() const
```

AST · строки 579–582

```
581 Возвращает DefaultEventAttributes
```

<a id="sym-592174"></a>

## FAnalyticsProviderFileLogging::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 584 · function

```
int32 FAnalyticsProviderFileLogging::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–587

```
586 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-592175"></a>

## FAnalyticsProviderFileLogging::GetDefaultEventAttribute

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLogging.cpp, строка 589 · function

```
FAnalyticsEventAttribute FAnalyticsProviderFileLogging::GetDefaultEventAttribute(int AttributeIndex) const
```

Возвращает результат индексирования DefaultEventAttributes значением AttributeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа DefaultEventAttributes.

AST · строки 589–592

```
591 Возвращает DefaultEventAttributes[AttributeIndex]
```

<a id="sym-592176"></a>

## FAnalyticsProviderFileLogging::FAnalyticsProviderFileLogging

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 36 · prototype

```
FAnalyticsProviderFileLogging::FAnalyticsProviderFileLogging()
```

[Разбор связанной реализации](symbols-0593.md#sym-592150)

<a id="sym-592177"></a>

## FAnalyticsProviderFileLogging::~FAnalyticsProviderFileLogging

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 37 · prototype

```
FAnalyticsProviderFileLogging::~FAnalyticsProviderFileLogging()
```

[Разбор связанной реализации](symbols-0593.md#sym-592151)

<a id="sym-592178"></a>

## FAnalyticsProviderFileLogging::StartSession

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 39 · prototype

```
bool FAnalyticsProviderFileLogging::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592152)

<a id="sym-592179"></a>

## FAnalyticsProviderFileLogging::EndSession

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 40 · prototype

```
void FAnalyticsProviderFileLogging::EndSession()
```

[Разбор связанной реализации](symbols-0593.md#sym-592153)

<a id="sym-592180"></a>

## FAnalyticsProviderFileLogging::FlushEvents

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 41 · prototype

```
void FAnalyticsProviderFileLogging::FlushEvents()
```

[Разбор связанной реализации](symbols-0593.md#sym-592154)

<a id="sym-592181"></a>

## FAnalyticsProviderFileLogging::SetUserID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 43 · prototype

```
void FAnalyticsProviderFileLogging::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-0593.md#sym-592155)

<a id="sym-592182"></a>

## FAnalyticsProviderFileLogging::GetUserID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 44 · prototype

```
FString FAnalyticsProviderFileLogging::GetUserID() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592156)

<a id="sym-592183"></a>

## FAnalyticsProviderFileLogging::GetSessionID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 46 · prototype

```
FString FAnalyticsProviderFileLogging::GetSessionID() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592157)

<a id="sym-592184"></a>

## FAnalyticsProviderFileLogging::SetSessionID

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 47 · prototype

```
bool FAnalyticsProviderFileLogging::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-0593.md#sym-592158)

<a id="sym-592185"></a>

## FAnalyticsProviderFileLogging::RecordEvent

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 49 · prototype

```
void FAnalyticsProviderFileLogging::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592159)

<a id="sym-592186"></a>

## FAnalyticsProviderFileLogging::RecordItemPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 51 · prototype

```
void FAnalyticsProviderFileLogging::RecordItemPurchase(const FString & ItemId,const FString & Currency,int PerItemCost,int ItemQuantity)
```

[Разбор связанной реализации](symbols-0593.md#sym-592160)

<a id="sym-592187"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 53 · prototype

```
void FAnalyticsProviderFileLogging::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const FString & RealCurrencyType,float RealMoneyCost,const FString & PaymentProvider)
```

[Разбор связанной реализации](symbols-0593.md#sym-592161)

<a id="sym-592188"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyGiven

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 55 · prototype

```
void FAnalyticsProviderFileLogging::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount)
```

[Разбор связанной реализации](symbols-0593.md#sym-592162)

<a id="sym-592189"></a>

## FAnalyticsProviderFileLogging::SetBuildInfo

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 57 · prototype

```
void FAnalyticsProviderFileLogging::SetBuildInfo(const FString & InBuildInfo)
```

[Разбор связанной реализации](symbols-0593.md#sym-592166)

<a id="sym-592190"></a>

## FAnalyticsProviderFileLogging::SetGender

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 58 · prototype

```
void FAnalyticsProviderFileLogging::SetGender(const FString & InGender)
```

[Разбор связанной реализации](symbols-0593.md#sym-592165)

<a id="sym-592191"></a>

## FAnalyticsProviderFileLogging::SetLocation

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 59 · prototype

```
void FAnalyticsProviderFileLogging::SetLocation(const FString & InLocation)
```

[Разбор связанной реализации](symbols-0593.md#sym-592164)

<a id="sym-592192"></a>

## FAnalyticsProviderFileLogging::SetAge

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 60 · prototype

```
void FAnalyticsProviderFileLogging::SetAge(const int32 InAge)
```

Реализация для этой записи пока не установлена.

<a id="sym-592193"></a>

## FAnalyticsProviderFileLogging::RecordItemPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 62 · prototype

```
void FAnalyticsProviderFileLogging::RecordItemPurchase(const FString & ItemId,int ItemQuantity,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592169)

<a id="sym-592194"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyPurchase

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 63 · prototype

```
void FAnalyticsProviderFileLogging::RecordCurrencyPurchase(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592170)

<a id="sym-592195"></a>

## FAnalyticsProviderFileLogging::RecordCurrencyGiven

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 64 · prototype

```
void FAnalyticsProviderFileLogging::RecordCurrencyGiven(const FString & GameCurrencyType,int GameCurrencyAmount,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592171)

<a id="sym-592196"></a>

## FAnalyticsProviderFileLogging::RecordError

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 65 · prototype

```
void FAnalyticsProviderFileLogging::RecordError(const FString & Error,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592167)

<a id="sym-592197"></a>

## FAnalyticsProviderFileLogging::RecordProgress

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 66 · prototype

```
void FAnalyticsProviderFileLogging::RecordProgress(const FString & ProgressType,const FString & ProgressHierarchy,const TArray<FAnalyticsEventAttribute> & EventAttrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592168)

<a id="sym-592198"></a>

## FAnalyticsProviderFileLogging::SetDefaultEventAttributes

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 68 · prototype

```
void FAnalyticsProviderFileLogging::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592172)

<a id="sym-592199"></a>

## FAnalyticsProviderFileLogging::GetDefaultEventAttributesSafe

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 69 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderFileLogging::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592173)

<a id="sym-592200"></a>

## FAnalyticsProviderFileLogging::GetDefaultEventAttributeCount

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 70 · prototype

```
int32 FAnalyticsProviderFileLogging::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592174)

<a id="sym-592201"></a>

## FAnalyticsProviderFileLogging::GetDefaultEventAttribute

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Private/FileLoggingProvider.h, строка 71 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderFileLogging::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592175)

<a id="sym-592202"></a>

## FAnalyticsFileLogging::Get

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Public/FileLogging.h, строка 30 · function

```
FAnalyticsFileLogging & FAnalyticsFileLogging::Get()
```

Границы Ctags · строки 30–33

```
32 Возвращает FModuleManager::LoadModuleChecked< FAnalyticsFileLogging >( "FileLogging" )
```

<a id="sym-592203"></a>

## FAnalyticsFileLogging::CreateAnalyticsProvider

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Public/FileLogging.h, строка 44 · prototype

```
TSharedPtr<IAnalyticsProvider> FAnalyticsFileLogging::CreateAnalyticsProvider(const FAnalyticsProviderConfigurationDelegate & GetConfigValue) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592149)

Комментарий исходника

```
IAnalyticsProviderModule interface.
Creates the analytics provider given a configuration delegate.
The keys required exactly match the field names in the Config object.
```

<a id="sym-592204"></a>

## FAnalyticsFileLogging::StartupModule

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Public/FileLogging.h, строка 47 · prototype

```
void FAnalyticsFileLogging::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-592205"></a>

## FAnalyticsFileLogging::ShutdownModule

Plugins/Runtime/Analytics/FileLogging/Source/FileLogging/Public/FileLogging.h, строка 48 · prototype

```
void FAnalyticsFileLogging::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592148)

<a id="sym-592206"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/AndroidBackgroundService.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AndroidBackgroundService)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592207"></a>

## UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStart

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/AndroidJniWorkManagerUEWorker.h, строка 15 · prototype

```
void JNICALL UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStart(JNIEnv * env,jobject thiz,jstring WorkID)
```

[Разбор связанной реализации](symbols-0593.md#sym-592228)

<a id="sym-592208"></a>

## UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStop

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/AndroidJniWorkManagerUEWorker.h, строка 16 · prototype

```
void JNICALL UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStop(JNIEnv * env,jobject thiz,jstring WorkID)
```

[Разбор связанной реализации](symbols-0593.md#sym-592229)

<a id="sym-592209"></a>

## FUEWorkManagerNativeWrapper::FJavaClassInfo::Initialize

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 48 · function

```
void FUEWorkManagerNativeWrapper::FJavaClassInfo::Initialize()
```

Границы Ctags · строки 48–83

```
51 Вызывает check(IsInGameThread())
53 Если (!bHasInitialized)
55   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
56   Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Skipping Initialize!")))
58     Записывает в bHasInitialized значение true
60     Объявляет — const bool bIsOptional = false;
64     Записывает в DefaultUEWorkerJavaClass значение UE::Jni::Class<UE::Jni::WorkManager::FUEWorker>
65     Записывает в UEWorkManagerJavaInterfaceClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/workmanager/UEWorkManagerJavaInterface")
66     Записывает в WorkRequestParametersJavaInterfaceClass значение FAndroidApplication::FindJavaClassGlobalRef("com/epicgames/unreal/workmanager/UEWorkManagerJavaInterface$FWorkRequestParametersJavaInterface")
71     Записывает в GetApplicationContextMethod значение FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "getApplicationContext", "()Landroid/content/Context;", bIsOptional)
76     Записывает в JavaInterface_Method_CreateWorkRequestParameters значение FJavaWrapper::FindStaticMethod(Env, UEWorkManagerJavaInterfaceClass, "AndroidThunkJava_CreateWorkRequestParameters", "()Lcom/epicgames/unreal/workmanager/UEWorkManagerJavaInterface$FWorkRequestParametersJavaInterface;", bIsOptional)
77     Записывает в JavaInterface_Method_RegisterWork значение FJavaWrapper::FindStaticMethod(Env, UEWorkManagerJavaInterfaceClass, "AndroidThunkJava_RegisterWork", "(Landroid/content/Context;Ljava/lang/String;Lcom/epicgames/unreal/workmanager/UEWorkManagerJavaInterface$FWorkRequestParametersJavaInterface;)Z", bIsOptional)
78     Записывает в JavaInterface_Method_IsWorkActive значение FJavaWrapper::FindStaticMethod(Env, UEWorkManagerJavaInterfaceClass, "AndroidThunkJava_IsWorkActive", "(Landroid/content/Context;Ljava/lang/String;)Z", bIsOptional)
79     Записывает в JavaInterface_Method_CancelWork значение FJavaWrapper::FindStaticMethod(Env, UEWorkManagerJavaInterfaceClass, "AndroidThunkJava_CancelWork", "(Landroid/content/Context;Ljava/lang/String;)V", bIsOptional)
```

<a id="sym-592210"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::PopulateWorkRequestParameterJavaInfo

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 85 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::PopulateWorkRequestParameterJavaInfo()
```

Границы Ctags · строки 85–130

```
87 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
88 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv!")))
90   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject!")))
92     Объявляет — const bool bIsOptional = false;
94     Объявляет — jclass JavaInterfaceClass = Env->GetObjectClass(UnderlyingJavaObject);
95     Вызывает CHECK_JNI_RESULT(JavaInterfaceClass)
99     Записывает в WorkRequestParams_Method_AddExtraWorkDataObj значение FJavaWrapper::FindMethod(Env, JavaInterfaceClass, "AndroidThunk_AddExtraWorkData", "(Ljava/lang/String;Ljava/lang/Object;)V", bIsOptional)
100     Записывает в WorkRequestParams_Method_AddExtraWorkDataInt значение FJavaWrapper::FindMethod(Env, JavaInterfaceClass, "AndroidThunk_AddExtraWorkData", "(Ljava/lang/String;I)V", bIsOptional)
101     Записывает в WorkRequestParams_Method_AddExtraWorkDataLong значение FJavaWrapper::FindMethod(Env, JavaInterfaceClass, "AndroidThunk_AddExtraWorkData", "(Ljava/lang/String;J)V", bIsOptional)
102     Записывает в WorkRequestParams_Method_AddExtraWorkDataFloat значение FJavaWrapper::FindMethod(Env, JavaInterfaceClass, "AndroidThunk_AddExtraWorkData", "(Ljava/lang/String;F)V", bIsOptional)
103     Записывает в WorkRequestParams_Method_AddExtraWorkDataDouble значение FJavaWrapper::FindMethod(Env, JavaInterfaceClass, "AndroidThunk_AddExtraWorkData", "(Ljava/lang/String;D)V", bIsOptional)
104     Записывает в WorkRequestParams_Method_AddExtraWorkDataBool значение FJavaWrapper::FindMethod(Env, JavaInterfaceClass, "AndroidThunk_AddExtraWorkData", "(Ljava/lang/String;Z)V", bIsOptional)
109     Записывает в WorkRequestParams_Field_bRequireBatteryNotLow значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bRequireBatteryNotLow", "Z", bIsOptional)
110     Записывает в WorkRequestParams_Field_bRequireCharging значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bRequireCharging", "Z", bIsOptional)
111     Записывает в WorkRequestParams_Field_bRequireDeviceIdle значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bRequireDeviceIdle", "Z", bIsOptional)
112     Записывает в WorkRequestParams_Field_bRequireWifi значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bRequireWifi", "Z", bIsOptional)
113     Записывает в WorkRequestParams_Field_bRequireAnyInternet значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bRequireAnyInternet", "Z", bIsOptional)
114     Записывает в WorkRequestParams_Field_bAllowRoamingInternet значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bAllowRoamingInternet", "Z", bIsOptional)
115     Записывает в WorkRequestParams_Field_bRequireStorageNotLow значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bRequireStorageNotLow", "Z", bIsOptional)
116     Записывает в WorkRequestParams_Field_bStartAsForegroundService значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bStartAsForegroundService", "Z", bIsOptional)
117     Записывает в WorkRequestParams_Field_bIsPeriodicWork значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bIsPeriodicWork", "Z", bIsOptional)
119     Записывает в WorkRequestParams_Field_InitialStartDelayInSeconds значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "InitialStartDelayInSeconds", "J", bIsOptional)
121     Записывает в WorkRequestParams_Field_bIsRecurringWork значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bIsRecurringWork", "Z", bIsOptional)
122     Записывает в WorkRequestParams_Field_RepeatIntervalInMinutes значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "RepeatIntervalInMinutes", "I", bIsOptional)
124     Записывает в WorkRequestParams_Field_bUseLinearBackoffPolicy значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "bUseLinearBackoffPolicy", "Z", bIsOptional)
125     Записывает в WorkRequestParams_Field_InitialBackoffDelayInSeconds значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "InitialBackoffDelayInSeconds", "I", bIsOptional)
126     Записывает в WorkRequestParams_Field_WorkerJavaClass значение FJavaWrapper::FindField(Env, JavaInterfaceClass, "WorkerJavaClass", "Ljava/lang/Class;", bIsOptional)
```

<a id="sym-592211"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::FWorkRequestParametersNative

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 132 · function

```
FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::FWorkRequestParametersNative()
```

Границы Ctags · строки 132–178

```
134 Вызывает FUEWorkManagerNativeWrapper::JavaInfo.Initialize()
142 Записывает в bRequireBatteryNotLow значение false
143 Записывает в bRequireCharging значение false
144 Записывает в bRequireDeviceIdle значение false
145 Записывает в bRequireWifi значение false
146 Записывает в bRequireAnyInternet значение false
147 Записывает в bAllowRoamingInternet значение false
148 Записывает в bRequireStorageNotLow значение false
149 Записывает в bStartAsForegroundService значение false
151 Записывает в bIsPeriodicWork значение false
153 Записывает в InitialStartDelayInSeconds значение 0
155 Записывает в bIsRecurringWork значение false
158 Записывает в RepeatIntervalInMinutes значение 15
161 Записывает в bUseLinearBackoffPolicy значение false
162 Записывает в InitialBackoffDelayInSeconds значение 10
164 Записывает в WorkerJavaClass значение JavaInfo.DefaultUEWorkerJavaClass
169 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
170 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to create a valid FWorkRequestParametersNative or the underlying object!")))
173   Записывает в UnderlyingJavaObject значение Env->NewGlobalRef(Env->CallStaticObjectMethod(FUEWorkManagerNativeWrapper::JavaInfo.UEWorkManagerJavaInterfaceClass, FUEWorkManagerNativeWrapper::JavaInfo.JavaInterface_Method_CreateWorkRequestParameters))
176 Вызывает PopulateWorkRequestParameterJavaInfo()
```

<a id="sym-592212"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::~FWorkRequestParametersNative

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 180 · function

```
FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::~FWorkRequestParametersNative()
```

Границы Ctags · строки 180–189

```
182 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
183 Если ((nullptr != Env) && (nullptr != UnderlyingJavaObject))
185   Вызывает Env->DeleteGlobalRef(UnderlyingJavaObject)
188 Записывает в UnderlyingJavaObject значение nullptr
```

<a id="sym-592213"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 191 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,jobject JObjIn)
```

Границы Ctags · строки 191–202

```
193 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
194 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
196   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
198     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
199     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataObj, *JavaDataKey, JObjIn)
```

<a id="sym-592214"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 204 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,const FString & StringIn)
```

Границы Ctags · строки 204–216

```
206 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
207 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
209   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
211     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
212     Объявляет — FScopedJavaObject<jstring> JavaStringIn = FJavaHelper::ToJavaString(Env, StringIn);
213     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataObj, *JavaDataKey, *JavaStringIn)
```

<a id="sym-592215"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 218 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,const FText & TextIn)
```

Границы Ctags · строки 218–221

```
220 Вызывает AddDataToWorkerParameters(DataKey, TextIn.ToString())
```

<a id="sym-592216"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 223 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,int IntIn)
```

Границы Ctags · строки 223–234

```
225 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
226 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
228   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
230     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
231     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataInt, *JavaDataKey, IntIn)
```

<a id="sym-592217"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 236 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,bool BoolIn)
```

Границы Ctags · строки 236–247

```
238 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
239 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
241   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
243     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
244     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataBool, *JavaDataKey, BoolIn)
```

<a id="sym-592218"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 249 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,long LongIn)
```

Границы Ctags · строки 249–260

```
251 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
252 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
254   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
256     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
257     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataLong, *JavaDataKey, LongIn)
```

<a id="sym-592219"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 262 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,float FloatIn)
```

Границы Ctags · строки 262–273

```
264 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
265 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
267   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
269     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
270     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataFloat, *JavaDataKey, FloatIn)
```

<a id="sym-592220"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 275 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,double DoubleIn)
```

Границы Ctags · строки 275–286

```
277 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
278 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv! Will not be able to add to worker parameters!")))
280   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject! Should always be available!")))
282     Объявляет — FScopedJavaObject<jstring> JavaDataKey = FJavaHelper::ToJavaString(Env, DataKey);
283     Вызывает FJavaWrapper::CallVoidMethod(Env, UnderlyingJavaObject, WorkRequestParams_Method_AddExtraWorkDataDouble, *JavaDataKey, DoubleIn)
```

<a id="sym-592221"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::UpdateUnderlyingJavaFields

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 288 · function

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::UpdateUnderlyingJavaFields()
```

Границы Ctags · строки 288–319

```
290 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
291 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv!")))
293   Если (ensureAlwaysMsgf((nullptr != UnderlyingJavaObject), TEXT("Invalid UnderlyingJavaObject!")))
296     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bRequireBatteryNotLow, bRequireBatteryNotLow)
297     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bRequireCharging, bRequireCharging)
298     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bRequireDeviceIdle, bRequireDeviceIdle)
299     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bRequireWifi, bRequireWifi)
300     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bRequireAnyInternet, bRequireAnyInternet)
301     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bAllowRoamingInternet, bAllowRoamingInternet)
302     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bRequireStorageNotLow, bRequireStorageNotLow)
303     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bStartAsForegroundService, bStartAsForegroundService)
305     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bIsPeriodicWork, bIsPeriodicWork)
307     Вызывает Env->SetLongField(UnderlyingJavaObject, WorkRequestParams_Field_InitialStartDelayInSeconds, InitialStartDelayInSeconds)
309     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bIsRecurringWork, bIsRecurringWork)
311     Вызывает Env->SetIntField(UnderlyingJavaObject, WorkRequestParams_Field_RepeatIntervalInMinutes, RepeatIntervalInMinutes)
313     Вызывает Env->SetBooleanField(UnderlyingJavaObject, WorkRequestParams_Field_bUseLinearBackoffPolicy, bUseLinearBackoffPolicy)
314     Вызывает Env->SetIntField(UnderlyingJavaObject, WorkRequestParams_Field_InitialBackoffDelayInSeconds, InitialBackoffDelayInSeconds)
316     Вызывает Env->SetObjectField(UnderlyingJavaObject, WorkRequestParams_Field_WorkerJavaClass, WorkerJavaClass)
```

<a id="sym-592222"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::GetUnderlyingJavaObject

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 321 · function

```
jobject FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::GetUnderlyingJavaObject()
```

Границы Ctags · строки 321–326

```
324 Вызывает UpdateUnderlyingJavaFields()
325 Возвращает UnderlyingJavaObject
```

<a id="sym-592223"></a>

## FUEWorkManagerNativeWrapper::ScheduleBackgroundWork

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 329 · function

```
bool FUEWorkManagerNativeWrapper::ScheduleBackgroundWork(FString UniqueWorkName,FWorkRequestParametersNative & WorkParameters)
```

AST · строки 329–345

```
331 Объявляет — bool bWasSuccess = false;
333 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
334 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv!")))
336   Вызывает FUEWorkManagerNativeWrapper::JavaInfo.Initialize()
338   Объявляет — FScopedJavaObject<jobject> JavaAppContext = NewScopedJavaObject(Env, FJavaWrapper::CallObjectMethod(Env, FAndroidApplication::GetGameActivityThis(), JavaInfo.GetApplicationContextMethod));
339   Объявляет — FScopedJavaObject<jstring> JavaWorkName = FJavaHelper::ToJavaString(Env, UniqueWorkName);
341   Записывает в bWasSuccess значение (bool)Env->CallStaticBooleanMethod(FUEWorkManagerNativeWrapper::JavaInfo.UEWorkManagerJavaInterfaceClass, JavaInfo.JavaInterface_Method_RegisterWork, *JavaAppContext, *JavaWorkName, WorkParameters.GetUnderlyingJavaObject())
344 Возвращает bWasSuccess
```

<a id="sym-592224"></a>

## FUEWorkManagerNativeWrapper::CheckIfBackgroundWorkerIsRunning

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 347 · function

```
TOptional<bool> FUEWorkManagerNativeWrapper::CheckIfBackgroundWorkerIsRunning(FString UniqueWorkName)
```

AST · строки 347–363

```
349 Объявляет — TOptional<bool> bIsActive;
351 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
352 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv!")))
354   Вызывает FUEWorkManagerNativeWrapper::JavaInfo.Initialize()
356   Объявляет — FScopedJavaObject<jobject> JavaAppContext = NewScopedJavaObject(Env, FJavaWrapper::CallObjectMethod(Env, FAndroidApplication::GetGameActivityThis(), JavaInfo.GetApplicationContextMethod));
357   Объявляет — FScopedJavaObject<jstring> JavaWorkName = FJavaHelper::ToJavaString(Env, UniqueWorkName);
359   Записывает в bIsActive значение (bool)Env->CallStaticBooleanMethod(FUEWorkManagerNativeWrapper::JavaInfo.UEWorkManagerJavaInterfaceClass, JavaInfo.JavaInterface_Method_IsWorkActive, *JavaAppContext, *JavaWorkName)
362 Возвращает bIsActive
```

<a id="sym-592225"></a>

## FUEWorkManagerNativeWrapper::CancelBackgroundWork

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 365 · function

```
void FUEWorkManagerNativeWrapper::CancelBackgroundWork(FString UniqueWorkName)
```

AST · строки 365–377

```
367 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
368 Если (ensureAlwaysMsgf(Env, TEXT("Invalid JNIEnv!")))
370   Вызывает FUEWorkManagerNativeWrapper::JavaInfo.Initialize()
372   Объявляет — FScopedJavaObject<jobject> JavaAppContext = NewScopedJavaObject(Env, FJavaWrapper::CallObjectMethod(Env, FAndroidApplication::GetGameActivityThis(), JavaInfo.GetApplicationContextMethod));
373   Объявляет — FScopedJavaObject<jstring> JavaWorkName = FJavaHelper::ToJavaString(Env, UniqueWorkName);
375   Вызывает Env->CallStaticVoidMethod(FUEWorkManagerNativeWrapper::JavaInfo.UEWorkManagerJavaInterfaceClass, JavaInfo.JavaInterface_Method_CancelWork, *JavaAppContext, *JavaWorkName)
```

<a id="sym-592226"></a>

## FUEWorkManagerNativeWrapper::SetWorkResultOnWorker

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 379 · function

```
void FUEWorkManagerNativeWrapper::SetWorkResultOnWorker(jobject Worker,FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult Result)
```

AST · строки 379–412

```
381 Если (ensureAlwaysMsgf((Result != EAndroidBackgroundWorkResult::NotSet), TEXT("WorkResult can not be set to NotSet! Skipping invalid SetWorkResultOnWorker call!")))
383   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
384   Если (ensureAlwaysMsgf((Env != nullptr), TEXT("Unexpected invalid JNI environment found! Can not respond to UnderlyingWorker!")))
386     Объявляет — const bool bIsOptional = false;
387     Объявляет — jclass JavaWorkerClass = Env->GetObjectClass(Worker);
388     Вызывает CHECK_JNI_RESULT(JavaWorkerClass)
390     Если (Result == EAndroidBackgroundWorkResult::Success)
392       Объявляет — jmethodID WorkerMethod_SetWorkResult_Success = FJavaWrapper::FindMethod(Env, JavaWorkerClass, "SetWorkResult_Success", "()V", bIsOptional);
393       Вызывает FJavaWrapper::CallVoidMethod(Env, Worker, WorkerMethod_SetWorkResult_Success)
395     Иначе
395       Если (Result == EAndroidBackgroundWorkResult::Failure)
397         Объявляет — jmethodID WorkerMethod_SetWorkResult_Failure = FJavaWrapper::FindMethod(Env, JavaWorkerClass, "SetWorkResult_Failure", "()V", bIsOptional);
398         Вызывает FJavaWrapper::CallVoidMethod(Env, Worker, WorkerMethod_SetWorkResult_Failure)
400       Иначе
400         Если (Result == EAndroidBackgroundWorkResult::Retry)
402           Объявляет — jmethodID WorkerMethod_SetWorkResult_Retry = FJavaWrapper::FindMethod(Env, JavaWorkerClass, "SetWorkResult_Retry", "()V", bIsOptional);
403           Вызывает FJavaWrapper::CallVoidMethod(Env, Worker, WorkerMethod_SetWorkResult_Retry)
405         Иначе
408           Вызывает ensureAlwaysMsgf(false, TEXT("Missing implementation for EAndroidBackgroundWorkResult entry %d in SetWorkResultOnWorker"), int(Result))
```

<a id="sym-592227"></a>

## FUEWorkManagerNativeWrapper::GetWorkResultOnWorker

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 414 · function

```
FUEWorkManagerNativeWrapper::EAndroidBackgroundWorkResult FUEWorkManagerNativeWrapper::GetWorkResultOnWorker(jobject Worker)
```

AST · строки 414–450

```
416 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
417 Если (ensureAlwaysMsgf((Env != nullptr), TEXT("Unexpected invalid JNI environment found! Can not query to UnderlyingWorker!")))
419   Объявляет — const bool bIsOptional = false;
420   Объявляет — jclass JavaWorkerClass = Env->GetObjectClass(Worker);
421   Вызывает CHECK_JNI_RESULT(JavaWorkerClass)
424   Объявляет — jmethodID WorkerMethod_DidReceiveResult = FJavaWrapper::FindMethod(Env, JavaWorkerClass, "DidReceiveResult", "()Z", bIsOptional);
425   Если (!FJavaWrapper::CallBooleanMethod(Env, Worker, WorkerMethod_DidReceiveResult))
427     Возвращает EAndroidBackgroundWorkResult::NotSet
431   Объявляет — jmethodID WorkerMethod_DidWorkEndInSuccess = FJavaWrapper::FindMethod(Env, JavaWorkerClass, "DidWorkEndInSuccess", "()Z", bIsOptional);
432   Если (FJavaWrapper::CallBooleanMethod(Env, Worker, WorkerMethod_DidWorkEndInSuccess))
434     Возвращает EAndroidBackgroundWorkResult::Success
438   Объявляет — jmethodID WorkerMethod_DidWorkEndInFailure = FJavaWrapper::FindMethod(Env, JavaWorkerClass, "DidWorkEndInFailure", "()Z", bIsOptional);
439   Если (FJavaWrapper::CallBooleanMethod(Env, Worker, WorkerMethod_DidWorkEndInFailure))
441     Возвращает EAndroidBackgroundWorkResult::Failure
445   Возвращает EAndroidBackgroundWorkResult::Retry
449 Возвращает EAndroidBackgroundWorkResult::NotSet
```

<a id="sym-592228"></a>

## UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStart

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 454 · function

```
void JNICALL UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStart(JNIEnv * jenv,jobject thiz,jstring WorkID)
```

Границы Ctags · строки 454–461

```
456 Объявляет — FString UEWorkID = FJavaHelper::FStringFromParam(jenv, WorkID);
458 Вызывает UE_LOGF(LogEngine, Display, "AndroidBackgroundServices called OnWorkerStart for %ls", *UEWorkID)
459 Вызывает FAndroidBackgroundServicesDelegates::AndroidBackgroundServices_OnWorkerStart.Broadcast(UEWorkID, thiz)
```

<a id="sym-592229"></a>

## UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStop

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Private/UEWorkManagerNativeWrapper.cpp, строка 463 · function

```
void JNICALL UE::Jni::WorkManager::FUEWorker::nativeAndroidBackgroundServicesOnWorkerStop(JNIEnv * jenv,jobject thiz,jstring WorkID)
```

Границы Ctags · строки 463–469

```
465 Объявляет — FString UEWorkID = FJavaHelper::FStringFromParam(jenv, WorkID);
467 Вызывает UE_LOGF(LogEngine, Display, "AndroidBackgroundServices called OnWorkerStop for %ls", *UEWorkID)
468 Вызывает FAndroidBackgroundServicesDelegates::AndroidBackgroundServices_OnWorkerStop.Broadcast(UEWorkID, thiz)
```

<a id="sym-592230"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::UpdateUnderlyingJavaFields

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 48 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::UpdateUnderlyingJavaFields()
```

[Разбор связанной реализации](symbols-0593.md#sym-592221)

Комментарий исходника

```
Calling this will update the underlying Java object with any changes we have made to our public fields on the C++ side.
```

<a id="sym-592231"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::PopulateWorkRequestParameterJavaInfo

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 53 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::PopulateWorkRequestParameterJavaInfo()
```

[Разбор связанной реализации](symbols-0593.md#sym-592210)

<a id="sym-592232"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::FWorkRequestParametersNative

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 80 · prototype

```
FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::FWorkRequestParametersNative()
```

[Разбор связанной реализации](symbols-0593.md#sym-592211)

<a id="sym-592233"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::~FWorkRequestParametersNative

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 81 · prototype

```
FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::~FWorkRequestParametersNative()
```

[Разбор связанной реализации](symbols-0593.md#sym-592212)

<a id="sym-592234"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 84 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,jobject JObjIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592213)

Комментарий исходника

```
Add values to the eventual Worker's WorkParameters through these functions.
```

<a id="sym-592235"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 85 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,const FString & StringIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592214)

<a id="sym-592236"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 86 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,const FText & TextIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592215)

<a id="sym-592237"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 87 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,int IntIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592216)

<a id="sym-592238"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 88 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,bool BoolIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592217)

<a id="sym-592239"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 89 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,long LongIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592218)

<a id="sym-592240"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 90 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,float FloatIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592219)

<a id="sym-592241"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 91 · prototype

```
void FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::AddDataToWorkerParameters(const FString & DataKey,double DoubleIn)
```

[Разбор связанной реализации](symbols-0593.md#sym-592220)

<a id="sym-592242"></a>

## FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::GetUnderlyingJavaObject

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 94 · prototype

```
jobject FUEWorkManagerNativeWrapper::FWorkRequestParametersNative::GetUnderlyingJavaObject()
```

[Разбор связанной реализации](symbols-0593.md#sym-592222)

Комментарий исходника

```
Gets the underlying java object representing this struct
```

<a id="sym-592243"></a>

## FUEWorkManagerNativeWrapper::FJavaClassInfo::Initialize

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 114 · prototype

```
void FUEWorkManagerNativeWrapper::FJavaClassInfo::Initialize()
```

[Разбор связанной реализации](symbols-0593.md#sym-592209)

<a id="sym-592244"></a>

## FUEWorkManagerNativeWrapper::FJavaClassInfo::FJavaClassInfo

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 116 · function

```
FUEWorkManagerNativeWrapper::FJavaClassInfo::FJavaClassInfo()
```

AST · строки 116–124

```
117 Инициализирует — : DefaultUEWorkerJavaClass(0) , UEWorkManagerJavaInterfaceClass(0) , WorkRequestParametersJavaInterfaceClass(0) , GetApplicationContextMethod(0) , JavaInterface_Method_RegisterWork(0) , JavaInterface_Method_CancelWork(0) , JavaInterface_Method_CreateWorkRequestParameters(0)
124 Пустое тело функции.
```

<a id="sym-592245"></a>

## FUEWorkManagerNativeWrapper::ScheduleBackgroundWork

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 129 · prototype

```
bool FUEWorkManagerNativeWrapper::ScheduleBackgroundWork(FString UniqueWorkName,FWorkRequestParametersNative & WorkParameters)
```

[Разбор связанной реализации](symbols-0593.md#sym-592223)

Комментарий исходника

```
Functions used to control work
```

<a id="sym-592246"></a>

## FUEWorkManagerNativeWrapper::CheckIfBackgroundWorkerIsRunning

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 130 · prototype

```
TOptional<bool> FUEWorkManagerNativeWrapper::CheckIfBackgroundWorkerIsRunning(FString UniqueWorkName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592224)

<a id="sym-592247"></a>

## FUEWorkManagerNativeWrapper::CancelBackgroundWork

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 131 · prototype

```
void FUEWorkManagerNativeWrapper::CancelBackgroundWork(FString UniqueWorkName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592225)

<a id="sym-592248"></a>

## FUEWorkManagerNativeWrapper::SetWorkResultOnWorker

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 145 · prototype

```
void FUEWorkManagerNativeWrapper::SetWorkResultOnWorker(jobject Worker,EAndroidBackgroundWorkResult Result)
```

Комментарий исходника

```
Wrapper for setting the work result on the underlying java worker through JNI
```

<a id="sym-592249"></a>

## FUEWorkManagerNativeWrapper::GetWorkResultOnWorker

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 148 · prototype

```
EAndroidBackgroundWorkResult FUEWorkManagerNativeWrapper::GetWorkResultOnWorker(jobject Worker)
```

[Разбор связанной реализации](symbols-0593.md#sym-592227)

Комментарий исходника

```
Wrapper for getting the work result on the underlying java worker through JNI
```

<a id="sym-592250"></a>

## FAndroidBackgroundServicesDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 155 · prototype

```
FAndroidBackgroundServicesDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FAndroidBackgroundServices_OnWorkerStart,FString,jobject)
```

Явное объявление · строки 155–155

```
Объявляет многоадресный делегат. Аргументы объявления — (FAndroidBackgroundServices_OnWorkerStart,FString,jobject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-592251"></a>

## FAndroidBackgroundServicesDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AndroidBackgroundService/Source/AndroidBackgroundService/Public/UEWorkManagerNativeWrapper.h, строка 156 · prototype

```
FAndroidBackgroundServicesDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FAndroidBackgroundServices_OnWorkerStop,FString,jobject)
```

Явное объявление · строки 156–156

```
Объявляет многоадресный делегат. Аргументы объявления — (FAndroidBackgroundServices_OnWorkerStop,FString,jobject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-592252"></a>

## FAndroidDeviceProfileCommandlets::StartupModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/AndroidDeviceProfileCommandlets.cpp, строка 9 · function

```
void FAndroidDeviceProfileCommandlets::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-592253"></a>

## FAndroidDeviceProfileCommandlets::ShutdownModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/AndroidDeviceProfileCommandlets.cpp, строка 13 · function

```
void FAndroidDeviceProfileCommandlets::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-592254"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/CreateAndroidPreviewDataFromADBCommandlet.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCreateAndroidPreviewDataFromADB,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592255"></a>

## UpdateJSONWithConfigrules

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/CreateAndroidPreviewDataFromADBCommandlet.cpp, строка 27 · function

```
void UpdateJSONWithConfigrules(const FConfigRules & HardwareToGPUName,const FString & JsonPath)
```

AST · строки 27–65

```
29 Объявляет — TSharedPtr<FJsonObject> JsonRootObject;
30 Объявляет — FString Json;
31 Если (FFileHelper::LoadFileToString(Json, *JsonPath))
33   Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(Json);
34   Вызывает FJsonSerializer::Deserialize(JsonReader, JsonRootObject)
36 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
38 Если (JsonRootObject.IsValid() && FJsonObjectConverter::JsonAttributesToUStruct(JsonRootObject->Values, FPIEPreviewDeviceSpecifications::StaticStruct(), &DeviceSpecs, 0, 0))
40   Перебор — for (const FConfigRuleChipsetEntry& ConfRule : HardwareToGPUName)
42     Если (ConfRule.Hardware.Contains(DeviceSpecs.AndroidProperties.Hardware) || DeviceSpecs.AndroidProperties.Hardware.Contains(ConfRule.Hardware))
44       Записывает в DeviceSpecs.AndroidProperties.Hardware значение ConfRule.Hardware
45       Записывает в DeviceSpecs.AndroidProperties.GPUFamily значение ConfRule.GPUFamily
46       Записывает в DeviceSpecs.AndroidProperties.Chipset значение ConfRule.Chipset
53 Объявляет — TSharedPtr<FJsonObject> JsonObject = FJsonObjectConverter::UStructToJsonObject<FPIEPreviewDeviceSpecifications>(DeviceSpecs);
55 Вызывает JsonObject->RemoveField(TEXT("IOSProperties"))
56 Вызывает JsonObject->RemoveField(TEXT("switchProperties"))
59 Объявляет — FString OutputString;
60 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutputString);
61 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
64 Вызывает FFileHelper::SaveStringToFile(OutputString, *JsonPath)
```

<a id="sym-592256"></a>

## UCreateAndroidPreviewDataFromADBCommandlet::Main

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/CreateAndroidPreviewDataFromADBCommandlet.cpp, строка 68 · function

```
int32 UCreateAndroidPreviewDataFromADBCommandlet::Main(const FString & RawCommandLine)
```

AST с фрагментами · строки 68–144

```
70 Объявляет — TArray<FString> Tokens;
71 Объявляет — TArray<FString> Switches;
72 Объявляет — TMap<FString, FString> Params;
73 Вызывает ParseCommandLine(*RawCommandLine, Tokens, Switches, Params)
75 Объявляет — FString ParamDeviceSpecsFolder = Params.FindRef(TEXT("DeviceSpecsFolder"));
76 Объявляет — FString ConfigRulesFile = Params.FindRef(TEXT("ConfigRules"));
78 Объявляет — FConfigRules HardwareToGPUName;
79 Если (!ConfigRulesFile.IsEmpty())
81   Объявляет — TArray<FString> Results;
83   Вызывает FFileHelper::LoadFileToStringArrayWithPredicate(Results, *ConfigRulesFile, [](const FString& Line) { return Line.StartsWith(TEXT("chipset:"));})
85   Перебор — for (const FString& Line : Results)
87     Объявляет — FCsvParser lineParser(Line.RightChop(8));
88     Объявляет — const FCsvParser::FRows& Rows = lineParser.GetRows();
89     Если (Rows.Num() == 1)
91       Если (Rows[0].Num() == 7)
93         Объявляет — FConfigRuleChipsetEntry NewEntry;
94         Записывает в NewEntry.Hardware значение FString(Rows[0][0]).TrimStartAndEnd().TrimQuotes()
95         Записывает в NewEntry.Chipset значение FString(Rows[0][2]).TrimStartAndEnd().TrimQuotes()
96         Записывает в NewEntry.GPUFamily значение FString(Rows[0][3]).TrimStartAndEnd().TrimQuotes()
97         Вызывает HardwareToGPUName.Add(NewEntry)
103 Объявляет — IAndroidDeviceDetection* DeviceDetection;
104 Записывает в DeviceDetection значение FModuleManager::LoadModuleChecked<IAndroidDeviceDetectionModule>("AndroidDeviceDetection").GetAndroidDeviceDetection()
105 Фрагмент с неоднозначным синтаксисом — DeviceDetection->Initialize(TEXT("ANDROID_HOME"),
106 Ветка препроцессора — #if PLATFORM_WINDOWS
107   Операция — TEXT("platform-tools\\adb.exe"), #else TEXT("platform-tools/adb"), #endif TEXT("shell getprop"), true
114   Объявляет — IConsoleVariable* const CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Android.DeviceDetectionPollInterval"));
115   Если (CVar)
117     Вызывает CVar->Set(1)
120   Объявляет — TSet<FString> AlreadyExported;
121   Тело цикла — do
124     Объявляет — FScopeLock ExportLock(DeviceDetection->GetDeviceMapLock());
126     Объявляет — const TMap<FString, FAndroidDeviceInfo>& Devices = DeviceDetection->GetDeviceMap();
127     Перебор — for (auto DeviceTuple : Devices)
129       Объявляет — const FAndroidDeviceInfo& DeviceInfo = DeviceTuple.Value;
130       Объявляет — FString DeviceName = FString::Printf(TEXT("%s_%s(OS%s)"), *DeviceInfo.DeviceBrand, *DeviceInfo.Model, *DeviceInfo.HumanAndroidVersion);
131       Если (!AlreadyExported.Find(DeviceName))
133         Объявляет — FString ExportPath = ParamDeviceSpecsFolder / (DeviceName + TEXT(".json"));
134         Вызывает UE_LOGF(LogCreateAndroidPreviewDataFromADB, Log, "Found new device '%ls' Exporting to %ls", *DeviceName, *ExportPath)
135         Вызывает DeviceDetection->ExportDeviceProfile(ExportPath, DeviceTuple.Key)
136         Вызывает AlreadyExported.Add(DeviceName)
138         Вызывает UpdateJSONWithConfigrules(HardwareToGPUName, ExportPath)
142     Вызывает FPlatformProcess::Sleep(1.0f)
121   Условие продолжения — (true)
```

<a id="sym-592257"></a>

## UCreateAndroidPreviewDataFromADBCommandlet::Main::__anon0f50304e0102

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/CreateAndroidPreviewDataFromADBCommandlet.cpp, строка 83 · function

```
UCreateAndroidPreviewDataFromADBCommandlet::Main::__anon0f50304e0102(const FString& Line)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает Line.StartsWith(TEXT("chipset:"))
```

<a id="sym-592258"></a>

## UCreateAndroidPreviewDataFromADBCommandlet::Main

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileCommandlets/Private/CreateAndroidPreviewDataFromADBCommandlet.h, строка 25 · prototype

```
int32 UCreateAndroidPreviewDataFromADBCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0593.md#sym-592256)

<a id="sym-592259"></a>

## FProfileMatchItem::GENERATED_USTRUCT_BODY

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileMatchingRules.h, строка 53 · prototype

```
FProfileMatchItem::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592260"></a>

## FProfileMatch::GENERATED_USTRUCT_BODY

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileMatchingRules.h, строка 68 · prototype

```
FProfileMatch::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592261"></a>

## UAndroidDeviceProfileMatchingRules::GetConfigOverridePlatform

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileMatchingRules.h, строка 85 · function

```
const TCHAR * UAndroidDeviceProfileMatchingRules::GetConfigOverridePlatform() const
```

Возвращает результат TEXT с аргументами "Android". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает TEXT("Android")
```

<a id="sym-592262"></a>

## UAndroidDeviceProfileMatchingRules::UAndroidDeviceProfileMatchingRules

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 13 · function

```
UAndroidDeviceProfileMatchingRules::UAndroidDeviceProfileMatchingRules(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-592263"></a>

## UAndroidJavaSurfaceViewDevices::UAndroidJavaSurfaceViewDevices

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 18 · function

```
UAndroidJavaSurfaceViewDevices::UAndroidJavaSurfaceViewDevices(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-592264"></a>

## GetAndroidDeviceProfileMatchingRules

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 23 · function

```
UAndroidDeviceProfileMatchingRules * GetAndroidDeviceProfileMatchingRules()
```

AST · строки 23–36

```
25 Ветка препроцессора — #if !UE_WITH_CONSTINIT_UOBJECT
27   Объявляет — extern UClass* Z_Construct_UClass_UAndroidDeviceProfileMatchingRules(ETypeConstructPhase);
28   Вызывает CreatePackage(UAndroidDeviceProfileMatchingRules::StaticPackage())
29   Вызывает Z_Construct_UClass_UAndroidDeviceProfileMatchingRules(ETypeConstructPhase::Outer)
33 Объявляет — UAndroidDeviceProfileMatchingRules* Rules = Cast<UAndroidDeviceProfileMatchingRules>(UAndroidDeviceProfileMatchingRules::StaticClass()->GetDefaultObject());
34 Вызывает check(Rules)
35 Возвращает Rules
```

<a id="sym-592265"></a>

## FAndroidDeviceProfileSelector::VerifySelectorParams

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 40 · function

```
void FAndroidDeviceProfileSelector::VerifySelectorParams()
```

AST · строки 40–61

```
42 Объявляет — auto GetSelectorPropertiesValue = [](const FStringView& InStringView) { return SelectorProperties.FindByHash(GetTypeHash(InStringView), InStringView); };
46 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_GPUFamily))
47 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_GLVersion))
48 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_AndroidVersion))
49 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_DeviceMake))
50 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_DeviceModel))
51 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_DeviceBuildNumber))
52 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_VulkanVersion))
53 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_UsingHoudini))
54 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_VulkanAvailable))
55 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_Hardware))
56 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_Chipset))
57 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_HMDSystemName))
58 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_TotalPhysicalGB))
59 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_SM5Available))
60 Вызывает check(GetSelectorPropertiesValue(FAndroidProfileSelectorSourceProperties::SRC_VKQuality))
```

<a id="sym-592266"></a>

## FAndroidDeviceProfileSelector::VerifySelectorParams::__anon0b63526b0102

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 43 · function

```
FAndroidDeviceProfileSelector::VerifySelectorParams::__anon0b63526b0102(const FStringView& InStringView)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает SelectorProperties.FindByHash(GetTypeHash(InStringView), InStringView)
```

<a id="sym-592267"></a>

## FAndroidDeviceProfileSelector::FindMatchingProfile

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 63 · function

```
FString FAndroidDeviceProfileSelector::FindMatchingProfile(const FString & FallbackProfileName)
```

AST с фрагментами · строки 63–328

```
65 Объявляет — FString OutProfileName = FallbackProfileName;
66 Объявляет — FString CommandLine = FCommandLine::Get();
68 Объявляет — auto GetSelectorPropertiesValueChecked = [](const FStringView& InStringView) { return SelectorProperties.FindByHashChecked(GetTypeHash(InStringView), InStringView); };
72 Объявляет — FString GPUFamily = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_GPUFamily);
73 Объявляет — FString GLVersion = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_GLVersion);
74 Объявляет — FString AndroidVersion = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_AndroidVersion);
75 Объявляет — FString DeviceMake = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_DeviceMake);
76 Объявляет — FString DeviceModel = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_DeviceModel);
77 Объявляет — FString DeviceBuildNumber = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_DeviceBuildNumber);
78 Объявляет — FString VulkanVersion = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_VulkanVersion);
79 Объявляет — FString UsingHoudini = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_UsingHoudini);
80 Объявляет — FString VulkanAvailable = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_VulkanAvailable);
81 Объявляет — FString Hardware = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_Hardware);
82 Объявляет — FString Chipset = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_Chipset);
83 Объявляет — FString TotalPhysicalGB = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_TotalPhysicalGB);
84 Объявляет — FString HMDSystemName = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_HMDSystemName);
85 Объявляет — FString SM5Available = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_SM5Available);
86 Объявляет — FString VKQuality = GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_VKQuality);
88 Перебор — for (const FProfileMatch& Profile : GetAndroidDeviceProfileMatchingRules()->MatchProfile)
90   Объявляет — FString PreviousRegexMatch;
91   Объявляет — bool bFoundMatch = true;
92   Перебор — for (const FProfileMatchItem& Item : Profile.Match)
94     Объявляет — FString ConfigRuleString;
95     Объявляет — const FString* SourceString = nullptr;
96     Объявляет — FString MatchString = Item.MatchString;
97     Выбор ветви — switch (Item.SourceType)
99       Ветка ESourceType::SRC_PreviousRegexMatch
100         Записывает в SourceString значение &PreviousRegexMatch
101         Выходит из ближайшего цикла или switch — break;
102       Ветка ESourceType::SRC_GpuFamily
103         Записывает в SourceString значение &GPUFamily
104         Выходит из ближайшего цикла или switch — break;
105       Ветка ESourceType::SRC_GlVersion
106         Записывает в SourceString значение &GLVersion
107         Выходит из ближайшего цикла или switch — break;
108       Ветка ESourceType::SRC_AndroidVersion
109         Записывает в SourceString значение &AndroidVersion
110         Выходит из ближайшего цикла или switch — break;
111       Ветка ESourceType::SRC_DeviceMake
112         Записывает в SourceString значение &DeviceMake
113         Выходит из ближайшего цикла или switch — break;
114       Ветка ESourceType::SRC_DeviceModel
115         Записывает в SourceString значение &DeviceModel
116         Выходит из ближайшего цикла или switch — break;
117       Ветка ESourceType::SRC_DeviceBuildNumber
118         Записывает в SourceString значение &DeviceBuildNumber
119         Выходит из ближайшего цикла или switch — break;
120       Ветка ESourceType::SRC_VulkanVersion
121         Записывает в SourceString значение &VulkanVersion
122         Выходит из ближайшего цикла или switch — break;
123       Ветка ESourceType::SRC_UsingHoudini
124         Записывает в SourceString значение &UsingHoudini
125         Выходит из ближайшего цикла или switch — break;
126       Ветка ESourceType::SRC_VulkanAvailable
127         Записывает в SourceString значение &VulkanAvailable
128         Выходит из ближайшего цикла или switch — break;
129       Ветка ESourceType::SRC_CommandLine
130         Записывает в SourceString значение &CommandLine
131         Выходит из ближайшего цикла или switch — break;
132       Ветка ESourceType::SRC_Hardware
133         Записывает в SourceString значение &Hardware
134         Выходит из ближайшего цикла или switch — break;
135       Ветка ESourceType::SRC_Chipset
136         Записывает в SourceString значение &Chipset
137         Выходит из ближайшего цикла или switch — break;
138       Ветка ESourceType::SRC_HMDSystemName
139         Записывает в SourceString значение &HMDSystemName
140         Выходит из ближайшего цикла или switch — break;
141       Ветка ESourceType::SRC_SM5Available
142         Записывает в SourceString значение &SM5Available
143         Выходит из ближайшего цикла или switch — break;
144       Ветка ESourceType::SRC_VKQuality
145         Записывает в SourceString значение &VKQuality
146         Выходит из ближайшего цикла или switch — break;
147       Ветка ESourceType::SRC_ConfigRuleVar
152         Объявляет — FString VariableValueMatchString;
153         Объявляет — FString ConfigRuleVarName;
154         Записывает в SourceString значение &ConfigRuleString
155         Если (MatchString.Split(TEXT("|"), &ConfigRuleVarName, &VariableValueMatchString))
157           Записывает в MatchString значение VariableValueMatchString
158           Ветка препроцессора — #if PLATFORM_ANDROID
159             Объявляет — const FString* ConfigRuleVar = FPlatformMisc::GetConfigRulesVariable(ConfigRuleVarName);
160             Ветка препроцессора — #elif WITH_EDITOR
161               Объявляет — const FString* ConfigRuleVar = SelectorProperties.Find(FString::Printf(TEXT("SRC_ConfigRuleVar[%s]"), *ConfigRuleVarName));
163           Если (ConfigRuleVar)
165             Записывает в ConfigRuleString значение *ConfigRuleVar
168         Выходит из ближайшего цикла или switch — break;
170       Ветка default
171         Переходит к следующей итерации — continue;
174     Объявляет — const bool bNumericOperands = SourceString->IsNumeric() && MatchString.IsNumeric();
176     Выбор ветви — switch (Item.CompareType)
178       Ветка CMP_Equal
179         Если (Item.SourceType == SRC_CommandLine)
181           Если (!FParse::Param(*CommandLine, *MatchString))
183             Записывает в bFoundMatch значение false
186         Иначе
188           Если (*SourceString != MatchString)
190             Записывает в bFoundMatch значение false
193         Выходит из ближайшего цикла или switch — break;
194       Ветка CMP_Less
195         Если ((bNumericOperands && FCString::Atof(**SourceString) >= FCString::Atof(*MatchString)) || (!bNumericOperands && *SourceString >= MatchString))
197           Записывает в bFoundMatch значение false
199         Выходит из ближайшего цикла или switch — break;
200       Ветка CMP_LessEqual
201         Если ((bNumericOperands && FCString::Atof(**SourceString) > FCString::Atof(*MatchString)) || (!bNumericOperands && *SourceString > MatchString))
203           Записывает в bFoundMatch значение false
205         Выходит из ближайшего цикла или switch — break;
206       Ветка CMP_Greater
207         Если ((bNumericOperands && FCString::Atof(**SourceString) <= FCString::Atof(*MatchString)) || (!bNumericOperands && *SourceString <= MatchString))
209           Записывает в bFoundMatch значение false
211         Выходит из ближайшего цикла или switch — break;
212       Ветка CMP_GreaterEqual
213         Если ((bNumericOperands && FCString::Atof(**SourceString) < FCString::Atof(*MatchString)) || (!bNumericOperands && *SourceString < MatchString))
215           Записывает в bFoundMatch значение false
217         Выходит из ближайшего цикла или switch — break;
218       Ветка CMP_NotEqual
219         Если (Item.SourceType == SRC_CommandLine)
221           Если (FParse::Param(*CommandLine, *MatchString))
223             Записывает в bFoundMatch значение false
226         Иначе
228           Если (*SourceString == MatchString)
230             Записывает в bFoundMatch значение false
233         Выходит из ближайшего цикла или switch — break;
234       Ветка CMP_EqualIgnore
235         Если (SourceString->ToLower() != MatchString.ToLower())
237           Записывает в bFoundMatch значение false
239         Выходит из ближайшего цикла или switch — break;
240       Ветка CMP_LessIgnore
241         Если (SourceString->ToLower() >= MatchString.ToLower())
243           Записывает в bFoundMatch значение false
245         Выходит из ближайшего цикла или switch — break;
246       Ветка CMP_LessEqualIgnore
247         Если (SourceString->ToLower() > MatchString.ToLower())
249           Записывает в bFoundMatch значение false
251         Выходит из ближайшего цикла или switch — break;
252       Ветка CMP_GreaterIgnore
253         Если (SourceString->ToLower() <= MatchString.ToLower())
255           Записывает в bFoundMatch значение false
257         Выходит из ближайшего цикла или switch — break;
258       Ветка CMP_GreaterEqualIgnore
259         Если (SourceString->ToLower() < MatchString.ToLower())
261           Записывает в bFoundMatch значение false
263         Выходит из ближайшего цикла или switch — break;
264       Ветка CMP_NotEqualIgnore
265         Если (SourceString->ToLower() == MatchString.ToLower())
267           Записывает в bFoundMatch значение false
269         Выходит из ближайшего цикла или switch — break;
270       Ветка CMP_Regex
272         Объявляет — const FRegexPattern RegexPattern(MatchString);
273         Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *SourceString);
274         Если (RegexMatcher.FindNext())
276           Записывает в PreviousRegexMatch значение RegexMatcher.GetCaptureGroup(1)
278         Иначе
280           Записывает в bFoundMatch значение false
283         Выходит из ближайшего цикла или switch — break;
284       Ветка CMP_Hash
291         Объявляет — FString MatchHashString;
292         Объявляет — FString SaltString;
293         Если (!MatchString.Split(TEXT("|"), &SaltString, &MatchHashString))
295           Записывает в MatchHashString значение MatchString
297         Объявляет — FString HashInputString = *SourceString + SaltString
298         Ветка препроцессора — #ifdef HASH_PEPPER_SECRET_GUID
299           Операция — + HASH_PEPPER_SECRET_GUID.ToString()
301         Операция — ;
303         Объявляет — FSHAHash SourceHash;
304         Вызывает FSHA1::HashBuffer(TCHAR_TO_ANSI(*HashInputString), HashInputString.Len(), SourceHash.Hash)
305         Если (SourceHash.ToString() != MatchHashString.ToUpper())
307           Записывает в bFoundMatch значение false
310         Выходит из ближайшего цикла или switch — break;
311       Ветка default
312         Записывает в bFoundMatch значение false
315     Если (!bFoundMatch)
317       Выходит из ближайшего цикла или switch — break;
321   Если (bFoundMatch)
323     Записывает в OutProfileName значение Profile.Profile
324     Выходит из ближайшего цикла или switch — break;
327 Возвращает OutProfileName
```

<a id="sym-592268"></a>

## FAndroidDeviceProfileSelector::FindMatchingProfile::__anon0b63526b0202

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 69 · function

```
FAndroidDeviceProfileSelector::FindMatchingProfile::__anon0b63526b0202(const FStringView& InStringView)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает SelectorProperties.FindByHashChecked(GetTypeHash(InStringView), InStringView)
```

<a id="sym-592269"></a>

## FAndroidDeviceProfileSelector::GetNumProfiles

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelector.cpp, строка 330 · function

```
int32 FAndroidDeviceProfileSelector::GetNumProfiles()
```

AST · строки 330–333

```
332 Возвращает GetAndroidDeviceProfileMatchingRules()->MatchProfile.Num()
```

<a id="sym-592270"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FAndroidDeviceProfileSelectorModule,AndroidDeviceProfileSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592271"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 25 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogAndroidDPSelector,Log,All)
```

Границы Ctags · строки 25–29

```
28 Пустое тело функции.
```

<a id="sym-592272"></a>

## FAndroidDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 31 · function

```
void FAndroidDeviceProfileSelectorModule::ShutdownModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-592273"></a>

## FAndroidDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 35 · function

```
const FString FAndroidDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

AST · строки 35–42

```
40 Вызывает checkNoEntry()
41 Возвращает FString()
```

<a id="sym-592274"></a>

## FAndroidDeviceProfileSelectorModule::ExportDeviceParametersToJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 45 · function

```
void FAndroidDeviceProfileSelectorModule::ExportDeviceParametersToJson(FString & FolderLocation,TArray<FString> & OutExportedFiles)
```

AST с фрагментами · строки 45–89

```
47 Ветка препроцессора — #if WITH_ANDROID_DEVICE_DETECTION
48   Объявляет — IAndroidDeviceDetection* DeviceDetection;
49   Записывает в DeviceDetection значение FModuleManager::LoadModuleChecked<IAndroidDeviceDetectionModule>("AndroidDeviceDetection").GetAndroidDeviceDetection()
50   Фрагмент с неоднозначным синтаксисом — DeviceDetection->Initialize(TEXT("ANDROID_HOME"),
51   Ветка препроцессора — #if PLATFORM_WINDOWS
52     Операция — TEXT("platform-tools\\adb.exe"), #else TEXT("platform-tools/adb"), #endif TEXT("shell getprop"), true
58     Объявляет — TSet<FString> AlreadyExported;
61     Объявляет — FScopeLock ExportLock(DeviceDetection->GetDeviceMapLock());
63     Объявляет — const TMap<FString, FAndroidDeviceInfo>& Devices = DeviceDetection->GetDeviceMap();
64     Если (Devices.Num() == 0)
66       Вызывает UE_LOGF(LogAndroidDPSelector, Warning, "ExportDeviceParametersToJson - No device detected. Check that $ANDROID_HOME is set and USB debugging is enabled on the device.")
68     Иначе
70       Перебор — for (auto DeviceTuple : Devices)
72         Объявляет — const FAndroidDeviceInfo& DeviceInfo = DeviceTuple.Value;
73         Если (!DeviceInfo.DeviceBrand.IsEmpty() && !DeviceInfo.Model.IsEmpty())
75           Объявляет — FString DeviceName = FString::Printf(TEXT("%s_%s(OS%s)"), *DeviceInfo.DeviceBrand, *DeviceInfo.Model, *DeviceInfo.HumanAndroidVersion);
76           Если (!AlreadyExported.Find(DeviceName))
78             Объявляет — FString ExportPath = FolderLocation / (DeviceName + TEXT(".json"));
79             Вызывает OutExportedFiles.Add(ExportPath)
80             Вызывает DeviceDetection->ExportDeviceProfile(ExportPath, DeviceTuple.Key)
81             Вызывает AlreadyExported.Add(DeviceName)
87     Вызывает FPlatformProcess::Sleep(1.0f)
```

<a id="sym-592275"></a>

## FAndroidDeviceProfileSelectorModule::CanExportDeviceParametersToJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 91 · function

```
bool FAndroidDeviceProfileSelectorModule::CanExportDeviceParametersToJson()
```

AST · строки 91–98

```
93 Ветка препроцессора — #if WITH_ANDROID_DEVICE_DETECTION
94   Возвращает true
95   Ветка препроцессора — #else
96     Возвращает false
```

<a id="sym-592276"></a>

## GetDeviceSpecsFromJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 100 · function

```
bool GetDeviceSpecsFromJson(const FString & JsonLocation,FPIEPreviewDeviceSpecifications & OutDeviceSpecs)
```

AST · строки 100–128

```
102 Объявляет — static TMap<const FString, FPIEPreviewDeviceSpecifications> FileLocationToDeviceSpec;
103 Если (FPIEPreviewDeviceSpecifications* CachedDeviceSpecs = FileLocationToDeviceSpec.Find(JsonLocation))
105   Записывает в OutDeviceSpecs значение *CachedDeviceSpecs
106   Возвращает true
109 Объявляет — TSharedPtr<FJsonObject> JsonRootObject;
110 Объявляет — FString Json;
112 Если (FFileHelper::LoadFileToString(Json, *JsonLocation))
114   Объявляет — TSharedRef<TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(Json);
115   Вызывает FJsonSerializer::Deserialize(JsonReader, JsonRootObject)
118 Если (JsonRootObject.IsValid() && FJsonObjectConverter::JsonAttributesToUStruct(JsonRootObject->Values, FPIEPreviewDeviceSpecifications::StaticStruct(), &OutDeviceSpecs, 0, 0))
120   Если (OutDeviceSpecs.AndroidProperties.Version == ANDROID_DEVICE_PROPERTIES_VERSION)
122     Вызывает FileLocationToDeviceSpec.Add(JsonLocation, OutDeviceSpecs)
124   Возвращает true
127 Возвращает false
```

<a id="sym-592277"></a>

## FAndroidDeviceProfileSelectorModule::IsJsonCompatible

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 130 · function

```
bool FAndroidDeviceProfileSelectorModule::IsJsonCompatible(const FString & JsonLocation)
```

AST · строки 130–153

```
132 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
133 Если (GetDeviceSpecsFromJson(JsonLocation, DeviceSpecs))
135   Если (DeviceSpecs.AndroidProperties.Version > ANDROID_DEVICE_PROPERTIES_VERSION)
137     Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Json %ls was saved with a newer version than this Engine Version supports(Found v%d, Expected v%d), please update your Json by connecting the same device that generated this Json and call Generate Preview Json.", *JsonLocation, DeviceSpecs.AndroidProperties.Version, ANDROID_DEVICE_PROPERTIES_VERSION)
139     Возвращает false
141   Иначе
141     Если (DeviceSpecs.DevicePlatform != EPIEPreviewDeviceType::Android)
143       Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Json %ls was saved with a different DevicePlatform than Android. ", *JsonLocation)
144       Возвращает false
147 Иначе
149   Возвращает false
152 Возвращает true
```

<a id="sym-592278"></a>

## MakeOutdatedDeviceSpecCompatible

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 155 · function

```
void MakeOutdatedDeviceSpecCompatible(FPIEPreviewDeviceSpecifications & OutDeviceSpecs)
```

AST · строки 155–158

```
156 Пустое тело функции.
```

<a id="sym-592279"></a>

## FAndroidDeviceProfileSelectorModule::GetDeviceParametersFromJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 160 · function

```
void FAndroidDeviceProfileSelectorModule::GetDeviceParametersFromJson(FString & JsonLocation,TMap<FString,FString> & OutDeviceParameters)
```

AST · строки 160–215

```
162 Объявляет — FPIEPreviewDeviceSpecifications DeviceSpecs;
163 Если (GetDeviceSpecsFromJson(JsonLocation, DeviceSpecs))
165   Если (DeviceSpecs.AndroidProperties.Version < ANDROID_DEVICE_PROPERTIES_VERSION)
167     Вызывает MakeOutdatedDeviceSpecCompatible(DeviceSpecs)
168     Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Json %ls is using an Outdated Json Version(Found v%d, Expected v%d), please update your Json by connecting the same device that generated this Json and call Generate Preview Json.", *JsonLocation, DeviceSpecs.AndroidProperties.Version, ANDROID_DEVICE_PROPERTIES_VERSION)
171   Объявляет — FPIEAndroidDeviceProperties& AndroidProperties = DeviceSpecs.AndroidProperties;
172   Вызывает OutDeviceParameters.Add(TEXT("SRC_GPUFamily"), AndroidProperties.GPUFamily)
173   Вызывает OutDeviceParameters.Add(TEXT("SRC_GLVersion"), AndroidProperties.GLVersion)
174   Вызывает OutDeviceParameters.Add(TEXT("SRC_VulkanAvailable"), AndroidProperties.VulkanAvailable ? "true" : "false")
175   Вызывает OutDeviceParameters.Add(TEXT("SRC_VulkanVersion"), AndroidProperties.VulkanVersion)
176   Вызывает OutDeviceParameters.Add(TEXT("SRC_AndroidVersion"), AndroidProperties.AndroidVersion)
177   Вызывает OutDeviceParameters.Add(TEXT("SRC_DeviceMake"), AndroidProperties.DeviceMake)
178   Вызывает OutDeviceParameters.Add(TEXT("SRC_DeviceModel"), AndroidProperties.DeviceModel)
179   Вызывает OutDeviceParameters.Add(TEXT("SRC_DeviceBuildNumber"), AndroidProperties.DeviceBuildNumber)
180   Вызывает OutDeviceParameters.Add(TEXT("SRC_UsingHoudini"), AndroidProperties.UsingHoudini ? "true" : "false")
181   Вызывает OutDeviceParameters.Add(TEXT("SRC_Hardware"), AndroidProperties.Hardware)
182   Вызывает OutDeviceParameters.Add(TEXT("SRC_Chipset"), AndroidProperties.Chipset)
183   Вызывает OutDeviceParameters.Add(TEXT("SRC_TotalPhysicalGB"), AndroidProperties.TotalPhysicalGB)
184   Вызывает OutDeviceParameters.Add(TEXT("SRC_HMDSystemName"), TEXT(""))
185   Вызывает OutDeviceParameters.Add(TEXT("SRC_SM5Available"), AndroidProperties.SM5Available ? "true" : "false")
186   Вызывает OutDeviceParameters.Add(TEXT("SRC_VKQuality"), TEXT(""))
187   Вызывает OutDeviceParameters.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_ResolutionX), FString::Printf(TEXT("%d"), DeviceSpecs.ResolutionX))
188   Вызывает OutDeviceParameters.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_ResolutionY), FString::Printf(TEXT("%d"), DeviceSpecs.ResolutionY))
189   Вызывает OutDeviceParameters.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_InsetsLeft), FString::Printf(TEXT("%f"), DeviceSpecs.InsetsLeft))
190   Вызывает OutDeviceParameters.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_InsetsTop), FString::Printf(TEXT("%f"), DeviceSpecs.InsetsTop))
191   Вызывает OutDeviceParameters.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_InsetsRight), FString::Printf(TEXT("%f"), DeviceSpecs.InsetsRight))
192   Вызывает OutDeviceParameters.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_InsetsBottom), FString::Printf(TEXT("%f"), DeviceSpecs.InsetsBottom))
194 Иначе
196   Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Json %ls failed to load", *JsonLocation)
197   Завершает вызов без значения
201 Объявляет — FString ConfigRulesFile = FPaths::ProjectDir() + TEXT("Build/Android/configrules.txt");
202 Объявляет — TArray<uint8> ConfigRulesData;
203 Объявляет — TMap<FString, FString> PredefinedVariables(OutDeviceParameters);
204 Если (FFileHelper::LoadFileToArray(ConfigRulesData, *ConfigRulesFile))
206   Объявляет — const TMap<FString, FString>& PreviewConfigRules = FGenericConfigRules::ParseConfigRules(ConfigRulesData, MoveTemp(PredefinedVariables));
208   Перебор — for (const TPair<FString, FString>& Pair : PreviewConfigRules)
210     Объявляет — const FString& VariableName = Pair.Key;
211     Объявляет — const FString& VariableValue = Pair.Value;
212     Вызывает OutDeviceParameters.Add(FString::Printf(TEXT("SRC_ConfigRuleVar[%s]"), *VariableName), *VariableValue)
```

<a id="sym-592280"></a>

## FAndroidDeviceProfileSelectorModule::GetPreviewShaderPlatform

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 217 · function

```
const EShaderPlatform FAndroidDeviceProfileSelectorModule::GetPreviewShaderPlatform()
```

AST · строки 217–247

```
220 Вызывает check(FAndroidDeviceProfileSelector::GetSelectorProperties().Num() > 0)
221 Объявляет — FString ProfileName = ANDROID_DEFAULT_DEVICE_PROFILE_NAME;
222 Записывает в ProfileName значение FAndroidDeviceProfileSelector::FindMatchingProfile(ProfileName)
223 Объявляет — EShaderPlatform ParentShaderPlatform = SP_OPENGL_ES3_1_ANDROID;
224 Объявляет — TMap<FName, FString> DeviceProfileCVars = UDeviceProfileManager::Get().GatherDeviceProfileCVars(ProfileName, UDeviceProfileManager::EDeviceProfileMode::DPM_CacheValues);
225 Если (const FString* DisableVulkanSupport = DeviceProfileCVars.Find(TEXT("r.Android.DisableVulkanSupport")))
227   Объявляет — bool bIsDisableVulkanSupport = FCString::Atoi(**DisableVulkanSupport) == 1;
228   Если (!bIsDisableVulkanSupport)
230     Записывает в ParentShaderPlatform значение SP_VULKAN_ES3_1_ANDROID
234 Объявляет — EShaderPlatform PreviewPlatform = SP_NumPlatforms;
235 Цикл — for (int32 PlatformIndex = SP_CUSTOM_PLATFORM_FIRST; PlatformIndex < SP_NumPlatforms; PlatformIndex++)
237   Объявляет — EShaderPlatform PreviewPlatformToCheck = EShaderPlatform(PlatformIndex);
238   Если (FDataDrivenShaderPlatformInfo::IsValid(PreviewPlatformToCheck) && FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(PreviewPlatformToCheck) && FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(PreviewPlatformToCheck) == ParentShaderPlatform)
242     Записывает в PreviewPlatform значение PreviewPlatformToCheck
243     Выходит из ближайшего цикла или switch — break;
246 Возвращает PreviewPlatform
```

<a id="sym-592281"></a>

## FAndroidDeviceProfileSelectorModule::GetDeviceProfileName

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 251 · function

```
const FString FAndroidDeviceProfileSelectorModule::GetDeviceProfileName()
```

AST · строки 251–282

```
253 Объявляет — FString ProfileName = ANDROID_DEFAULT_DEVICE_PROFILE_NAME;
256 Вызывает check(FAndroidDeviceProfileSelector::GetSelectorProperties().Num() > 0)
258 Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Checking %d rules from DeviceProfile ini file.", FAndroidDeviceProfileSelector::GetNumProfiles() )
259 Вызывает UE_LOGF(LogAndroidDPSelector, Log, "  Default profile: %ls", *ProfileName)
260 Перебор — for (const TTuple<FString,FString>& MapIt : FAndroidDeviceProfileSelector::GetSelectorProperties())
262   Вызывает UE_LOGF(LogAndroidDPSelector, Log, "  %ls: %ls", *MapIt.Key, *MapIt.Value)
266 Объявляет — const FString* ConfigProfile = FAndroidDeviceProfileSelector::GetSelectorProperties().Find(TEXT("Profile"));
267 Если (ConfigProfile != nullptr)
269   Записывает в ProfileName значение *ConfigProfile
270   Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Using ConfigRules Profile: [%ls]", *ProfileName)
272 Иначе
275   Записывает в ProfileName значение FAndroidDeviceProfileSelector::FindMatchingProfile(ProfileName)
276   Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Selected Device Profile: [%ls]", *ProfileName)
279 Вызывает UE_LOGF(LogAndroidDPSelector, Log, "Selected Device Profile: [%ls]", *ProfileName)
281 Возвращает ProfileName
```

<a id="sym-592282"></a>

## FAndroidDeviceProfileSelectorModule::GetSelectorPropertyValue

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 284 · function

```
bool FAndroidDeviceProfileSelectorModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

AST · строки 284–301

```
286 Если (const FString* Found = FAndroidDeviceProfileSelector::GetSelectorProperties().Find(PropertyType.ToString()))
288   Записывает в PropertyValueOUT значение *Found
289   Возвращает true
294 Если (PropertyType.ToString().StartsWith(TEXT("SRC_ConfigRuleVar[")))
296   Записывает в PropertyValueOUT значение TEXT("[null]")
297   Возвращает true
300 Возвращает false
```

<a id="sym-592283"></a>

## FAndroidDeviceProfileSelectorModule::SetSelectorProperties

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 303 · function

```
void FAndroidDeviceProfileSelectorModule::SetSelectorProperties(const TMap<FString,FString> & SelectorPropertiesIn)
```

AST · строки 303–341

```
305 Объявляет — auto GetSelectorPropertiesValueChecked = [SelectorPropertiesIn](const FStringView& InStringView) { return SelectorPropertiesIn.FindByHashChecked(GetTypeHash(InStringView), InStringView); };
309 Объявляет — const int32 ResolutionX= FCString::Atoi(*GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_ResolutionX));
310 Объявляет — const int32 ResolutionY = FCString::Atoi(*GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_ResolutionY));
311 Объявляет — const float InsetsLeft = FCString::Atof(*GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_InsetsLeft));
312 Объявляет — const float InsetsTop = FCString::Atof(*GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_InsetsTop));
313 Объявляет — const float InsetsRight = FCString::Atof(*GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_InsetsRight));
314 Объявляет — const float InsetsBottom = FCString::Atof(*GetSelectorPropertiesValueChecked(FAndroidProfileSelectorSourceProperties::SRC_InsetsBottom));
316 Объявляет — FString Orientation;
317 Объявляет — bool bNeedPortrait = false;
318 Вызывает GConfig->GetString(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("Orientation"), Orientation, GEngineIni)
319 Если (Orientation.ToLower().Equals("portrait") || Orientation.ToLower().Equals("reverseportrait") || Orientation.ToLower().Equals("sensorportrait"))
321   Записывает в bNeedPortrait значение true
324 Если (bNeedPortrait)
326   Записывает в SafeZones.X значение InsetsLeft
327   Записывает в SafeZones.Y значение InsetsTop
328   Записывает в SafeZones.Z значение InsetsRight
329   Записывает в SafeZones.W значение InsetsBottom
330   Записывает в ConstrainedAspectRatio значение float(ResolutionX) / float(ResolutionY)
332 Иначе
334   Записывает в SafeZones.X значение InsetsTop
335   Записывает в SafeZones.Y значение InsetsRight
336   Записывает в SafeZones.Z значение InsetsBottom
337   Записывает в SafeZones.W значение InsetsLeft
338   Записывает в ConstrainedAspectRatio значение float(ResolutionY) / float(ResolutionX)
340 Вызывает FAndroidDeviceProfileSelector::SetSelectorProperties(SelectorPropertiesIn)
```

<a id="sym-592284"></a>

## FAndroidDeviceProfileSelectorModule::SetSelectorProperties::__anon81c607310102

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.cpp, строка 306 · function

```
FAndroidDeviceProfileSelectorModule::SetSelectorProperties::__anon81c607310102(const FStringView& InStringView)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [SelectorPropertiesIn]
307 Возвращает SelectorPropertiesIn.FindByHashChecked(GetTypeHash(InStringView), InStringView)
```

<a id="sym-592285"></a>

## FAndroidDeviceProfileSelectorModule::GetDeviceProfileName

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 17 · prototype

```
const FString FAndroidDeviceProfileSelectorModule::GetDeviceProfileName()
```

[Разбор связанной реализации](symbols-0593.md#sym-592281)

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-592286"></a>

## FAndroidDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 18 · prototype

```
const FString FAndroidDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

[Разбор связанной реализации](symbols-0593.md#sym-592273)

<a id="sym-592287"></a>

## FAndroidDeviceProfileSelectorModule::ExportDeviceParametersToJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 20 · prototype

```
void FAndroidDeviceProfileSelectorModule::ExportDeviceParametersToJson(FString & FolderLocation,TArray<FString> & OutExportedFiles)
```

[Разбор связанной реализации](symbols-0593.md#sym-592274)

<a id="sym-592288"></a>

## FAndroidDeviceProfileSelectorModule::CanExportDeviceParametersToJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 21 · prototype

```
bool FAndroidDeviceProfileSelectorModule::CanExportDeviceParametersToJson()
```

[Разбор связанной реализации](symbols-0593.md#sym-592275)

<a id="sym-592289"></a>

## FAndroidDeviceProfileSelectorModule::IsJsonCompatible

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 22 · prototype

```
bool FAndroidDeviceProfileSelectorModule::IsJsonCompatible(const FString & JsonLocation)
```

[Разбор связанной реализации](symbols-0593.md#sym-592277)

<a id="sym-592290"></a>

## FAndroidDeviceProfileSelectorModule::GetDeviceParametersFromJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 23 · prototype

```
void FAndroidDeviceProfileSelectorModule::GetDeviceParametersFromJson(FString & JsonLocation,TMap<FString,FString> & OutDeviceParameters)
```

[Разбор связанной реализации](symbols-0593.md#sym-592279)

<a id="sym-592291"></a>

## FAndroidDeviceProfileSelectorModule::CanGetDeviceParametersFromJson

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 24 · function

```
bool FAndroidDeviceProfileSelectorModule::CanGetDeviceParametersFromJson()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-592292"></a>

## FAndroidDeviceProfileSelectorModule::GetPreviewShaderPlatform

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 25 · prototype

```
const EShaderPlatform FAndroidDeviceProfileSelectorModule::GetPreviewShaderPlatform()
```

[Разбор связанной реализации](symbols-0593.md#sym-592280)

<a id="sym-592293"></a>

## FAndroidDeviceProfileSelectorModule::SetSelectorProperties

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 28 · prototype

```
void FAndroidDeviceProfileSelectorModule::SetSelectorProperties(const TMap<FString,FString> & SelectorProperties)
```

[Разбор связанной реализации](symbols-0593.md#sym-592283)

Комментарий исходника

```
Set the device parameters this selector will use.
```

<a id="sym-592294"></a>

## FAndroidDeviceProfileSelectorModule::GetSelectorPropertyValue

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 29 · prototype

```
bool FAndroidDeviceProfileSelectorModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

[Разбор связанной реализации](symbols-0593.md#sym-592282)

<a id="sym-592295"></a>

## FAndroidDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 33 · prototype

```
void FAndroidDeviceProfileSelectorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-592296"></a>

## FAndroidDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 34 · prototype

```
void FAndroidDeviceProfileSelectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592272)

<a id="sym-592297"></a>

## FAndroidDeviceProfileSelectorModule::~FAndroidDeviceProfileSelectorModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Private/AndroidDeviceProfileSelectorModule.h, строка 40 · prototype

```
FAndroidDeviceProfileSelectorModule::~FAndroidDeviceProfileSelectorModule()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-592298"></a>

## FAndroidDeviceProfileSelector::VerifySelectorParams

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Public/AndroidDeviceProfileSelector.h, строка 39 · prototype

```
UE_API void FAndroidDeviceProfileSelector::VerifySelectorParams()
```

[Разбор связанной реализации](symbols-0593.md#sym-592265)

<a id="sym-592299"></a>

## FAndroidDeviceProfileSelector::FindMatchingProfile

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Public/AndroidDeviceProfileSelector.h, строка 42 · prototype

```
UE_API FString FAndroidDeviceProfileSelector::FindMatchingProfile(const FString & FallbackProfileName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592267)

<a id="sym-592300"></a>

## FAndroidDeviceProfileSelector::GetNumProfiles

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Public/AndroidDeviceProfileSelector.h, строка 43 · prototype

```
UE_API int32 FAndroidDeviceProfileSelector::GetNumProfiles()
```

[Разбор связанной реализации](symbols-0593.md#sym-592269)

<a id="sym-592301"></a>

## FAndroidDeviceProfileSelector::SetSelectorProperties

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Public/AndroidDeviceProfileSelector.h, строка 44 · function

```
void FAndroidDeviceProfileSelector::SetSelectorProperties(const TMap<FString,FString> & Params)
```

AST · строки 44–44

```
44 Записывает в SelectorProperties значение Params
44 Вызывает VerifySelectorParams()
```

<a id="sym-592302"></a>

## FAndroidDeviceProfileSelector::GetSelectorProperties

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Public/AndroidDeviceProfileSelector.h, строка 45 · function

```
const TMap<FString,FString> & FAndroidDeviceProfileSelector::GetSelectorProperties()
```

Границы Ctags · строки 45–45

```
45 Возвращает SelectorProperties
```

<a id="sym-592303"></a>

## FJavaSurfaceViewDevice::GENERATED_USTRUCT_BODY

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelector/Public/AndroidJavaSurfaceViewDevices.h, строка 10 · prototype

```
FJavaSurfaceViewDevice::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592304"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FAndroidDeviceProfileSelectorRuntimeModule,AndroidDeviceProfileSelectorRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592305"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::StartupModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 15 · function

```
void FAndroidDeviceProfileSelectorRuntimeModule::StartupModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-592306"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::ShutdownModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 19 · function

```
void FAndroidDeviceProfileSelectorRuntimeModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-592307"></a>

## GetDeviceSelectorParams

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 24 · function

```
const TMap<FString,FString> & GetDeviceSelectorParams()
```

Границы Ctags · строки 24–95

```
26 Объявляет — static bool bInitialized = false;
27 Объявляет — static TMap<FString, FString> AndroidParams;
28 Если (!bInitialized)
30   Записывает в bInitialized значение true
31   Объявляет — auto GetParam = [](const FString& DefaultParam, const TCHAR* ConfRuleVarName) { #if PLATFORM_ANDROID if (const FString* ConfRuleVarValue = FPlatformMisc::GetConfigRulesVariable(ConfRuleVarName)) { return *ConfRuleVarValue; } #endif return DefaultParam; };
42   Ветка препроцессора — #if !(PLATFORM_ANDROID_X86 || PLATFORM_ANDROID_X64)
44     Объявляет — bool bUsingHoudini = (access("/system/lib/libhoudini.so", F_OK) != -1);
45     Ветка препроцессора — #else
46       Объявляет — bool bUsingHoudini = false;
49   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
52   Объявляет — uint64 MemoryBucketRoundingAddition = 384;
53   Ветка препроцессора — #if PLATFORM_ANDROID
54     Если (const FString* MemoryBucketRoundingAdditionVar = FPlatformMisc::GetConfigRulesVariable(TEXT("MemoryBucketRoundingAddition")))
56       Записывает в MemoryBucketRoundingAddition значение FCString::Atoi64(**MemoryBucketRoundingAdditionVar)
59   Объявляет — uint32 TotalPhysicalGB = (uint32)((Stats.TotalPhysical + MemoryBucketRoundingAddition * 1024 * 1024 - 1) / 1024 / 1024 / 1024);
61   Объявляет — FString HMDRequestedProfileName;
62   Если (IHeadMountedDisplayModule::IsAvailable())
64     Записывает в HMDRequestedProfileName значение IHeadMountedDisplayModule::Get().GetDeviceSystemName()
67   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_GPUFamily), GetParam(FAndroidMisc::GetGPUFamily(), TEXT("gpu")))
68   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_GLVersion), FAndroidMisc::GetGLVersion())
69   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_VulkanAvailable), FAndroidMisc::IsVulkanAvailable() ? TEXT("true") : TEXT("false"))
70   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_VulkanVersion), FAndroidMisc::GetVulkanVersion())
71   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_AndroidVersion), FAndroidMisc::GetAndroidVersion())
72   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_DeviceMake), FAndroidMisc::GetDeviceMake())
73   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_DeviceModel), FAndroidMisc::GetDeviceModel())
74   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_DeviceBuildNumber), FAndroidMisc::GetDeviceBuildNumber())
75   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_UsingHoudini), bUsingHoudini ? TEXT("true") : TEXT("false"))
76   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_Hardware), GetParam(FString(TEXT("unknown")), TEXT("hardware")))
77   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_Chipset), GetParam(FString(TEXT("unknown")), TEXT("chipset")))
78   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_HMDSystemName), HMDRequestedProfileName)
79   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_TotalPhysicalGB), FString::Printf(TEXT("%d"), TotalPhysicalGB))
80   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_SM5Available), FAndroidMisc::IsDesktopVulkanAvailable() ? TEXT("true") : TEXT("false"))
81   Вызывает AndroidParams.Add(FString(FAndroidProfileSelectorSourceProperties::SRC_VKQuality), FAndroidMisc::GetVKQualityRecommendation())
83   Ветка препроцессора — #if PLATFORM_ANDROID
85     Объявляет — const TMap<FString, FString>& ConfigRules = FPlatformMisc::GetConfigRuleVars();
86     Перебор — for (const TPair<FString, FString>& Pair : ConfigRules)
88       Объявляет — const FString& VariableName = Pair.Key;
89       Объявляет — const FString& VariableValue = Pair.Value;
90       Вызывает AndroidParams.Add(FString::Printf(TEXT("SRC_ConfigRuleVar[%s]"), *VariableName), *VariableValue)
94 Возвращает AndroidParams
```

<a id="sym-592308"></a>

## GetDeviceSelectorParams::__anonc8fafff90102

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 32 · function

```
GetDeviceSelectorParams::__anonc8fafff90102(const FString& DefaultParam, const TCHAR* ConfRuleVarName)
```

Лямбда AST · строки 32–40

```
31 Захват лямбды — []
33 Ветка препроцессора — #if PLATFORM_ANDROID
34   Если (const FString* ConfRuleVarValue = FPlatformMisc::GetConfigRulesVariable(ConfRuleVarName))
36     Возвращает *ConfRuleVarValue
39 Возвращает DefaultParam
```

<a id="sym-592309"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::GetRuntimeDeviceProfileName

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 97 · function

```
FString const FAndroidDeviceProfileSelectorRuntimeModule::GetRuntimeDeviceProfileName()
```

AST · строки 97–166

```
99 Объявляет — static FString ProfileName;
101 Если (ProfileName.IsEmpty())
104   Записывает в ProfileName значение FPlatformMisc::GetDefaultDeviceProfileName()
105   Если (ProfileName.IsEmpty())
107     Записывает в ProfileName значение FPlatformProperties::PlatformName()
109   Объявляет — const TMap<FString, FString>& AndroidParams = GetDeviceSelectorParams();
111   Вызывает FAndroidDeviceProfileSelector::SetSelectorProperties(AndroidParams)
113   Вызывает UE_LOGF(LogAndroid, Log, "Checking %d rules from DeviceProfile ini file.", FAndroidDeviceProfileSelector::GetNumProfiles() )
114   Вызывает UE_LOGF(LogAndroid, Log, "  Default profile: %ls", * ProfileName)
115   Вызывает UE_LOGF(LogAndroid, Log, "  Android selector params: ")
116   Перебор — for(auto& MapIt : AndroidParams)
118     Вызывает UE_LOGF(LogAndroid, Log, "  %ls: %ls", *MapIt.Key, *MapIt.Value)
121   Объявляет — const FString& DeviceMake = AndroidParams.FindByHashChecked(GetTypeHash(FAndroidProfileSelectorSourceProperties::SRC_DeviceMake), FAndroidProfileSelectorSourceProperties::SRC_DeviceMake);
122   Объявляет — const FString& DeviceModel = AndroidParams.FindByHashChecked(GetTypeHash(FAndroidProfileSelectorSourceProperties::SRC_DeviceModel), FAndroidProfileSelectorSourceProperties::SRC_DeviceModel);
124   Вызывает CheckForJavaSurfaceViewWorkaround(DeviceMake, DeviceModel)
125   Ветка препроцессора — #if !UE_BUILD_SHIPPING
128     Объявляет — bool bForceEmulatorProfileSelectionInNonShippingBuilds = true;
129     Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bForceEmulatorProfileSelectionInNonShippingBuilds"), bForceEmulatorProfileSelectionInNonShippingBuilds, GEngineIni)
131     Если (bForceEmulatorProfileSelectionInNonShippingBuilds && DeviceMake == TEXT("Google"))
133       Если (DeviceModel == TEXT("HPE device"))
135         Записывает в ProfileName значение TEXT("Android_PC_Emulator")
136         Вызывает UE_LOGF(LogAndroid, Log, "Forced Profile: [Android_PC_Emulator]")
137         Возвращает ProfileName
140       Если (AndroidParams.FindByHashChecked(GetTypeHash(FAndroidProfileSelectorSourceProperties::SRC_GPUFamily), FAndroidProfileSelectorSourceProperties::SRC_GPUFamily).StartsWith(TEXT("Android Emulator")))
142         Записывает в ProfileName значение TEXT("Android_Emulator")
143         Вызывает UE_LOGF(LogAndroid, Log, "Forced Profile: [Android_Emulator]")
144         Возвращает ProfileName
151   Объявляет — const FString* ConfigProfile = FPlatformMisc::GetConfigRulesVariable(TEXT("Profile"));
152   Если (ConfigProfile != nullptr)
154     Записывает в ProfileName значение *ConfigProfile
155     Вызывает UE_LOGF(LogAndroid, Log, "Using ConfigRules Profile: [%ls]", *ProfileName)
157   Иначе
160     Записывает в ProfileName значение FAndroidDeviceProfileSelector::FindMatchingProfile(ProfileName)
161     Вызывает UE_LOGF(LogAndroid, Log, "Selected Device Profile: [%ls]", *ProfileName)
165 Возвращает ProfileName
```

<a id="sym-592310"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::GetSelectorPropertyValue

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 168 · function

```
bool FAndroidDeviceProfileSelectorRuntimeModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

AST · строки 168–185

```
170 Если (const FString* Found = GetDeviceSelectorParams().Find(PropertyType.ToString()))
172   Записывает в PropertyValueOUT значение *Found
173   Возвращает true
178 Если (PropertyType.ToString().StartsWith(TEXT("SRC_ConfigRuleVar[")))
180   Записывает в PropertyValueOUT значение TEXT("[null]")
181   Возвращает true
184 Возвращает false
```

<a id="sym-592311"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::CheckForJavaSurfaceViewWorkaround

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.cpp, строка 187 · function

```
void FAndroidDeviceProfileSelectorRuntimeModule::CheckForJavaSurfaceViewWorkaround(const FString & DeviceMake,const FString & DeviceModel) const
```

AST · строки 187–209

```
189 Ветка препроцессора — #if USE_ANDROID_JNI
191   Ветка препроцессора — #if !UE_WITH_CONSTINIT_UOBJECT
192     Объявляет — extern UClass* Z_Construct_UClass_UAndroidJavaSurfaceViewDevices(ETypeConstructPhase);
193     Вызывает Z_Construct_UClass_UAndroidJavaSurfaceViewDevices(ETypeConstructPhase::Outer)
196   Объявляет — const UAndroidJavaSurfaceViewDevices *const SurfaceViewDevices = Cast<UAndroidJavaSurfaceViewDevices>(UAndroidJavaSurfaceViewDevices::StaticClass()->GetDefaultObject());
197   Вызывает check(SurfaceViewDevices)
199   Перебор — for(const FJavaSurfaceViewDevice& Device : SurfaceViewDevices->SurfaceViewDevices)
201     Если (Device.Manufacturer == DeviceMake && Device.Model == DeviceModel)
203       Объявляет — extern void AndroidThunkCpp_UseSurfaceViewWorkaround();
204       Вызывает AndroidThunkCpp_UseSurfaceViewWorkaround()
205       Завершает вызов без значения
```

<a id="sym-592312"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::GetRuntimeDeviceProfileName

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.h, строка 17 · prototype

```
const FString FAndroidDeviceProfileSelectorRuntimeModule::GetRuntimeDeviceProfileName()
```

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-592313"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::GetSelectorPropertyValue

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.h, строка 18 · prototype

```
bool FAndroidDeviceProfileSelectorRuntimeModule::GetSelectorPropertyValue(const FName & PropertyType,FString & PropertyValueOUT)
```

[Разбор связанной реализации](symbols-0593.md#sym-592310)

<a id="sym-592314"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::StartupModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.h, строка 23 · prototype

```
void FAndroidDeviceProfileSelectorRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592305)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-592315"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::ShutdownModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.h, строка 24 · prototype

```
void FAndroidDeviceProfileSelectorRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592306)

<a id="sym-592316"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::~FAndroidDeviceProfileSelectorRuntimeModule

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.h, строка 31 · function

```
FAndroidDeviceProfileSelectorRuntimeModule::~FAndroidDeviceProfileSelectorRuntimeModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-592317"></a>

## FAndroidDeviceProfileSelectorRuntimeModule::CheckForJavaSurfaceViewWorkaround

Plugins/Runtime/AndroidDeviceProfileSelector/Source/AndroidDeviceProfileSelectorRuntime/Private/AndroidDeviceProfileSelectorRuntimeModule.h, строка 40 · prototype

```
void FAndroidDeviceProfileSelectorRuntimeModule::CheckForJavaSurfaceViewWorkaround(const FString & DeviceMake,const FString & DeviceModel) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592311)

Комментарий исходника

```
Make sure we use the java workaround for view scaling on devices that require this
```

<a id="sym-592318"></a>

## UAndroidFileServerBPLibrary::StartFileServer

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Classes/AndroidFileServerBPLibrary.h, строка 27 · prototype

```
bool UAndroidFileServerBPLibrary::StartFileServer(bool bUSB=true,bool bNetwork=false,int32 Port=57099)
```

[Разбор связанной реализации](symbols-0593.md#sym-592323)

Комментарий исходника

```
Request startup of Android FileServer
```

<a id="sym-592319"></a>

## UAndroidFileServerBPLibrary::StopFileServer

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Classes/AndroidFileServerBPLibrary.h, строка 31 · prototype

```
bool UAndroidFileServerBPLibrary::StopFileServer(bool bUSB=true,bool bNetwork=true)
```

[Разбор связанной реализации](symbols-0593.md#sym-592324)

Комментарий исходника

```
Request termination of Android FileServer
```

<a id="sym-592320"></a>

## UAndroidFileServerBPLibrary::IsFileServerRunning

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Classes/AndroidFileServerBPLibrary.h, строка 35 · prototype

```
TEnumAsByte<EAFSActiveType::Type> UAndroidFileServerBPLibrary::IsFileServerRunning()
```

[Разбор связанной реализации](symbols-0593.md#sym-592325)

Комментарий исходника

```
Check if Android FileServer is running
```

<a id="sym-592321"></a>

## FAndroidFileServerModule::StartupModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Private/AndroidFileServer.cpp, строка 8 · function

```
void FAndroidFileServerModule::StartupModule()
```

AST · строки 8–12

```
9 Пустое тело функции.
```

<a id="sym-592322"></a>

## FAndroidFileServerModule::ShutdownModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Private/AndroidFileServer.cpp, строка 14 · function

```
void FAndroidFileServerModule::ShutdownModule()
```

AST · строки 14–19

```
15 Пустое тело функции.
```

<a id="sym-592323"></a>

## UAndroidFileServerBPLibrary::StartFileServer

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Private/AndroidFileServerBPLibrary.cpp, строка 17 · function

```
bool UAndroidFileServerBPLibrary::StartFileServer(bool bUSB,bool bNetwork,int32 Port)
```

AST · строки 17–31

```
19 Объявляет — bool result = false;
20 Ветка препроцессора — #if PLATFORM_ANDROID
21   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
23     Объявляет — static jmethodID StartFunc = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_AndroidFileServer_Start", "(ZZI)Z", false);
24     Если (StartFunc != nullptr)
26       Записывает в result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, StartFunc, bUSB, bNetwork, Port)
30 Возвращает result
```

<a id="sym-592324"></a>

## UAndroidFileServerBPLibrary::StopFileServer

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Private/AndroidFileServerBPLibrary.cpp, строка 33 · function

```
bool UAndroidFileServerBPLibrary::StopFileServer(bool bUSB,bool bNetwork)
```

AST · строки 33–47

```
35 Объявляет — bool result = false;
36 Ветка препроцессора — #if PLATFORM_ANDROID
37   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
39     Объявляет — static jmethodID StopFunc = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_AndroidFileServer_Stop", "(ZZ)Z", false);
40     Если (StopFunc != nullptr)
42       Записывает в result значение FJavaWrapper::CallBooleanMethod(Env, FJavaWrapper::GameActivityThis, StopFunc, bUSB, bNetwork)
46 Возвращает result
```

<a id="sym-592325"></a>

## UAndroidFileServerBPLibrary::IsFileServerRunning

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Private/AndroidFileServerBPLibrary.cpp, строка 49 · function

```
TEnumAsByte<EAFSActiveType::Type> UAndroidFileServerBPLibrary::IsFileServerRunning()
```

AST · строки 49–63

```
51 Объявляет — TEnumAsByte<EAFSActiveType::Type> result = EAFSActiveType::None;
52 Ветка препроцессора — #if PLATFORM_ANDROID
53   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
55     Объявляет — static jmethodID IsRunningFunc = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_AndroidFileServer_IsRunning", "()I", false);
56     Если (IsRunningFunc != nullptr)
58       Записывает в result значение (TEnumAsByte<EAFSActiveType::Type>)FJavaWrapper::CallIntMethod(Env, FJavaWrapper::GameActivityThis, IsRunningFunc)
62 Возвращает result
```

<a id="sym-592326"></a>

## FAndroidFileServerModule::StartupModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Public/AndroidFileServer.h, строка 12 · prototype

```
void FAndroidFileServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592321)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-592327"></a>

## FAndroidFileServerModule::ShutdownModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServer/Public/AndroidFileServer.h, строка 13 · prototype

```
void FAndroidFileServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592322)

<a id="sym-592328"></a>

## FAndroidFileServerEditorModule::StartupModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Private/AndroidFileServerEditor.cpp, строка 14 · function

```
void FAndroidFileServerEditorModule::StartupModule()
```

AST · строки 14–27

```
17 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
19 Если (SettingsModule != nullptr)
21   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "AndroidFileServer", LOCTEXT("AndroidFileServerSettingsName", "AndroidFileServer"), LOCTEXT("AndroidFileServerSettingsDescription", "Project settings for AndroidFileServer plugin"), GetMutableDefault<UAndroidFileServerRuntimeSettings>() )
```

<a id="sym-592329"></a>

## FAndroidFileServerEditorModule::ShutdownModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Private/AndroidFileServerEditor.cpp, строка 29 · function

```
void FAndroidFileServerEditorModule::ShutdownModule()
```

AST · строки 29–38

```
32 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
34 Если (SettingsModule != nullptr)
36   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "AndroidFileServer")
```

<a id="sym-592330"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Private/AndroidFileServerEditor.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FAndroidFileServerEditorModule,AndroidFileServerEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592331"></a>

## UAndroidFileServerRuntimeSettings::UAndroidFileServerRuntimeSettings

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Private/AndroidFileServerRuntimeSettings.cpp, строка 10 · function

```
UAndroidFileServerRuntimeSettings::UAndroidFileServerRuntimeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–25

```
11 Инициализирует — : Super(ObjectInitializer) , bEnablePlugin(true) , bAllowNetworkConnection(true) , SecurityToken(TEXT("[AUTO]")) , bIncludeInShipping(false) , bAllowExternalStartInShipping(false) , bCompileAFSProject(false) , bUseCompression(false) , bLogFiles(false) , bReportStats(false) , ConnectionType(EAFSConnectionType::USBOnly) , bUseManualIPAddress(false) , ManualIPAddress(TEXT(""))
24 Пустое тело функции.
```

<a id="sym-592332"></a>

## UAndroidFileServerRuntimeSettings::PostInitProperties

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Private/AndroidFileServerRuntimeSettings.cpp, строка 27 · function

```
void UAndroidFileServerRuntimeSettings::PostInitProperties()
```

AST · строки 27–38

```
29 Вызывает Super::PostInitProperties()
32 Если (SecurityToken == "[AUTO]")
34   Объявляет — FGuid UniqueId = FGuid::NewGuid();
35   Записывает в SecurityToken значение UniqueId.ToString()
36   Вызывает TryUpdateDefaultConfigFile(TEXT(""), false)
```

<a id="sym-592333"></a>

## FAndroidFileServerEditorModule::StartupModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Public/AndroidFileServerEditor.h, строка 15 · prototype

```
void FAndroidFileServerEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592328)

<a id="sym-592334"></a>

## FAndroidFileServerEditorModule::ShutdownModule

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Public/AndroidFileServerEditor.h, строка 16 · prototype

```
void FAndroidFileServerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592329)

<a id="sym-592335"></a>

## UAndroidFileServerRuntimeSettings::PostInitProperties

Plugins/Runtime/AndroidFileServer/Source/AndroidFileServerEditor/Public/AndroidFileServerRuntimeSettings.h, строка 78 · prototype

```
void UAndroidFileServerRuntimeSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0593.md#sym-592332)

Комментарий исходника

```
UObject interface
```

<a id="sym-592336"></a>

## FAndroidMoviePlayerModule::StartupModule

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMoviePlayer.cpp, строка 13 · function

```
void FAndroidMoviePlayerModule::StartupModule()
```

AST · строки 13–22

```
15 Если (IsSupported())
17   Объявляет — FAndroidMediaPlayerStreamer* Streamer = new FAndroidMediaPlayerStreamer;
18   Записывает в AndroidMovieStreamer значение MakeShareable(Streamer)
20   Вызывает FCoreDelegates::RegisterMovieStreamerDelegate.Broadcast(AndroidMovieStreamer)
```

<a id="sym-592337"></a>

## FAndroidMoviePlayerModule::ShutdownModule

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMoviePlayer.cpp, строка 24 · function

```
void FAndroidMoviePlayerModule::ShutdownModule()
```

AST · строки 24–37

```
26 Если (AndroidMovieStreamer.IsValid())
28   Вызывает FCoreDelegates::UnRegisterMovieStreamerDelegate.Broadcast(AndroidMovieStreamer)
31 Если (IsSupported())
33   Вызывает AndroidMovieStreamer->Cleanup()
36 Вызывает AndroidMovieStreamer.Reset()
```

<a id="sym-592338"></a>

## FAndroidMoviePlayerModule::IsSupported

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMoviePlayer.cpp, строка 41 · function

```
bool FAndroidMoviePlayerModule::IsSupported()
```

AST · строки 41–44

```
43 Возвращает FAndroidMisc::GetAndroidBuildVersion() >= 14
```

<a id="sym-592339"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAndroidMediaPlayerStreamer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592340"></a>

## FAndroidMediaPlayerStreamer::FAndroidMediaPlayerStreamer

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 27 · function

```
FAndroidMediaPlayerStreamer::FAndroidMediaPlayerStreamer()
```

AST · строки 27–33

```
28 Инициализирует — : JavaMediaPlayer(nullptr) , CurrentPosition(-1)
31 Записывает в JavaMediaPlayer значение MakeShareable(new FJavaAndroidMediaPlayer(false, FAndroidMisc::ShouldUseVulkan(), false, true))
32 Записывает в MovieViewport значение MakeShareable(new FMovieViewport())
```

<a id="sym-592341"></a>

## FAndroidMediaPlayerStreamer::~FAndroidMediaPlayerStreamer

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 35 · function

```
FAndroidMediaPlayerStreamer::~FAndroidMediaPlayerStreamer()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-592342"></a>

## FAndroidMediaPlayerStreamer::Init

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 39 · function

```
bool FAndroidMediaPlayerStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

AST · строки 39–46

```
42 Объявляет — FScopeLock Lock(&MovieQueueCriticalSection);
43 Вызывает MovieQueue.Append(MoviePaths)
45 Возвращает StartNextMovie()
```

<a id="sym-592343"></a>

## FAndroidMediaPlayerStreamer::ForceCompletion

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 48 · function

```
void FAndroidMediaPlayerStreamer::ForceCompletion()
```

Передаёт управление CloseMovie без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает CloseMovie()
```

<a id="sym-592344"></a>

## DoUpdateTextureMovieSampleExecute

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 53 · function

```
void DoUpdateTextureMovieSampleExecute(TWeakPtr<FJavaAndroidMediaPlayer,ESPMode::ThreadSafe> JavaMediaPlayerPtr,int32 DestTexture)
```

AST · строки 53–63

```
55 Объявляет — auto PinnedJavaMediaPlayer = JavaMediaPlayerPtr.Pin();
57 Если (!PinnedJavaMediaPlayer.IsValid())
59   Завершает вызов без значения
62 Вызывает PinnedJavaMediaPlayer->GetVideoLastFrame(DestTexture)
```

<a id="sym-592345"></a>

## FRHICommandUpdateTextureMovieSample::FRHICommandUpdateTextureMovieSample

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 70 · function

```
FRHICommandUpdateTextureMovieSample::FRHICommandUpdateTextureMovieSample(TWeakPtr<FJavaAndroidMediaPlayer,ESPMode::ThreadSafe> InJavaMediaPlayerPtr,FSlateTexture2DRHIRef * InDestTexture)
```

Границы Ctags · строки 70–74

```
73 Пустое тело функции.
```

<a id="sym-592346"></a>

## FRHICommandUpdateTextureMovieSample::Execute

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 75 · function

```
void FRHICommandUpdateTextureMovieSample::Execute(FRHICommandListBase & CmdList)
```

AST · строки 75–81

```
77 Объявляет — int32 NativeDestTexture = *reinterpret_cast<int32*>(DestTexture->GetTypedResource().GetReference()->GetNativeResource());
79 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateTextureMovieSample_Execute)
80 Вызывает DoUpdateTextureMovieSampleExecute(JavaMediaPlayerPtr, NativeDestTexture)
```

<a id="sym-592347"></a>

## FAndroidMediaPlayerStreamer::Tick

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 84 · function

```
bool FAndroidMediaPlayerStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

AST · строки 84–162

```
87 Цикл — for (int32 TextureIndex = 0; TextureIndex < TexturesPendingDeletion.Num();)
89   Объявляет — TSharedPtr<FSlateTexture2DRHIRef, ESPMode::ThreadSafe> Tex = TexturesPendingDeletion[TextureIndex];
90   Если (!Tex->IsInitialized())
93     Вызывает TexturesPendingDeletion.RemoveAt(TextureIndex)
97   Иначе
100     Операция — ++TextureIndex
104 Объявляет — FSlateTexture2DRHIRef* CurrentTexture = Texture.Get();
106 Если (IsInRenderingThread())
108   Объявляет — int32 NextPosition = JavaMediaPlayer->GetCurrentPosition();
109   Если (CurrentPosition != NextPosition)
114     Если (!CurrentTexture->IsInitialized())
116       Вызывает CurrentTexture->InitResource(RHICmdList)
119     Если (!FAndroidMisc::ShouldUseVulkan())
121       Если (IsRunningRHIInSeparateThread())
123         Операция — new (RHICmdList.AllocCommand<FRHICommandUpdateTextureMovieSample>()) FRHICommandUpdateTextureMovieSample(JavaMediaPlayer, CurrentTexture)
125       Иначе
127         Объявляет — int32 DestTexture = *reinterpret_cast<int32*>(CurrentTexture->GetTypedResource().GetReference()->GetNativeResource());
128         Вызывает DoUpdateTextureMovieSampleExecute(JavaMediaPlayer, DestTexture)
131     Иначе
133       Объявляет — uint32 Stride = 0;
134       Объявляет — int64 SampleCount = 0;
135       Объявляет — void* LastFrameData = nullptr;
136       Если (JavaMediaPlayer->GetVideoLastFrameData(LastFrameData, SampleCount))
138         Объявляет — void* DestTextureData = RHICmdList.GetAsImmediate().LockTexture2D(CurrentTexture->GetTypedResource(), 0, RLM_WriteOnly, Stride, false);
139         Вызывает FMemory::Memcpy(DestTextureData, LastFrameData, SampleCount)
140         Вызывает RHICmdList.GetAsImmediate().UnlockTexture2D(CurrentTexture->GetTypedResource(), 0, false)
144     Записывает в CurrentPosition значение NextPosition
148 Если (!JavaMediaPlayer->IsPlaying())
152   Вызывает CloseMovie()
153   Если (!StartNextMovie())
157     Возвращает true
161 Возвращает false
```

<a id="sym-592348"></a>

## FAndroidMediaPlayerStreamer::GetViewportInterface

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 164 · function

```
TSharedPtr<class ISlateViewport> FAndroidMediaPlayerStreamer::GetViewportInterface()
```

AST · строки 164–167

```
166 Возвращает MovieViewport
```

<a id="sym-592349"></a>

## FAndroidMediaPlayerStreamer::GetAspectRatio

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 169 · function

```
float FAndroidMediaPlayerStreamer::GetAspectRatio() const
```

AST · строки 169–172

```
171 Возвращает (float)MovieViewport->GetSize().X / (float)MovieViewport->GetSize().Y
```

<a id="sym-592350"></a>

## FAndroidMediaPlayerStreamer::Cleanup

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 174 · function

```
void FAndroidMediaPlayerStreamer::Cleanup()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-592351"></a>

## FAndroidMediaPlayerStreamer::StartNextMovie

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 178 · function

```
bool FAndroidMediaPlayerStreamer::StartNextMovie()
```

AST · строки 178–312

```
180 Объявляет — FString MoviePath;
182 Объявляет — FScopeLock QueueLock(&MovieQueueCriticalSection);
183 Если (MovieQueue.Num() == 0)
185   Возвращает false
189 Записывает в MoviePath значение FPaths::ProjectContentDir() + FString("Movies/") + MovieQueue[0] + FString(".") + FString(MOVIE_FILE_EXTENSION)
192 Вызывает FPaths::NormalizeFilename(MoviePath)
193 Вызывает MovieQueue.RemoveAt(0)
196 Объявляет — bool movieOK = true;
198 Объявляет — IAndroidPlatformFile& PlatformFile = IAndroidPlatformFile::GetPlatformPhysical();
201 Если (!PlatformFile.FileExists(*MoviePath))
204   Объявляет — FPakPlatformFile* PakPlatformFile = (FPakPlatformFile*)(FPlatformFileManager::Get().FindPlatformFile(FPakPlatformFile::GetTypeName()));
206   Объявляет — TRefCountPtr<FPakFile> PakFile;
207   Объявляет — FPakEntry FileEntry;
208   Если (PakPlatformFile == nullptr || !PakPlatformFile->FindFileInPakFiles(*MoviePath, &PakFile, &FileEntry))
210     Возвращает false
214   Если (FileEntry.CompressionMethodIndex == 0 && !FileEntry.IsEncrypted())
216     Объявляет — FString PakFilename = PakFile->GetFilename();
217     Объявляет — int64 PakHeaderSize = FileEntry.GetSerializedSize(PakFile->GetInfo().Version);
218     Объявляет — int64 OffsetInPak = FileEntry.Offset + PakHeaderSize;
219     Объявляет — int64 FileSize = FileEntry.Size;
221     Объявляет — int64 FileOffset = PlatformFile.FileStartOffset(*PakFilename) + OffsetInPak;
222     Объявляет — FString FileRootPath = PlatformFile.FileRootPath(*PakFilename);
224     Если (!JavaMediaPlayer->SetDataSource(FileRootPath, FileOffset, FileSize))
226       Возвращает false
229   Иначе
232     Если (FAndroidMisc::GetAndroidBuildVersion() < 23)
235       Возвращает false
238     Объявляет — TSharedRef<FArchive, ESPMode::ThreadSafe> Archive = MakeShareable(IFileManager::Get().CreateFileReader(*MoviePath));
240     Если (!JavaMediaPlayer->SetDataSource(Archive))
243       Возвращает false
247 Иначе
250   Объявляет — int64 FileOffset = PlatformFile.FileStartOffset(*MoviePath);
251   Объявляет — int64 FileSize = PlatformFile.FileSize(*MoviePath);
252   Объявляет — FString FileRootPath = PlatformFile.FileRootPath(*MoviePath);
255   Если (PlatformFile.IsAsset(*MoviePath))
257     Записывает в movieOK значение JavaMediaPlayer->SetDataSource( IAndroidPlatformFile::GetPlatformPhysical().GetAssetManager(), FileRootPath, FileOffset, FileSize)
261   Иначе
263     Записывает в movieOK значение JavaMediaPlayer->SetDataSource(FileRootPath, FileOffset, FileSize)
267 Объявляет — FIntPoint VideoDimensions;
268 Если (movieOK)
270   Вызывает JavaMediaPlayer->Prepare()
271   Записывает в VideoDimensions.X значение JavaMediaPlayer->GetVideoWidth()
272   Записывает в VideoDimensions.Y значение JavaMediaPlayer->GetVideoHeight()
273   Записывает в movieOK значение VideoDimensions != FIntPoint::ZeroValue
275 Если (movieOK)
277   Записывает в Texture значение MakeShareable(new FSlateTexture2DRHIRef( VideoDimensions.X, VideoDimensions.Y, PF_B8G8R8A8, NULL, TexCreate_RenderTargetable | TexCreate_ShaderResource, true))
284   Объявляет — uint32 FrameBytes = VideoDimensions.X * VideoDimensions.Y * GPixelFormats[PF_B8G8R8A8].BlockBytes;
286   Объявляет — FSlateTexture2DRHIRef* TextureRHIRef = Texture.Get();
287   Вызывает ENQUEUE_RENDER_COMMAND(InitMovieTexture)( [TextureRHIRef, FrameBytes](FRHICommandListImmediate& RHICmdList) { TextureRHIRef->InitResource(RHICmdList); // clear texture to black uint32 Stride = 0; void* TextureBuffer = RHICmdList.LockTexture2D(TextureRHIRef->GetTypedResource(), 0, RLM_WriteOnly, Stride, false); FMemory::Memset(TextureBuffer, 0, FrameBytes); RHICmdList.UnlockTexture2D(TextureRHIRef->GetTypedResource(), 0, false); RHICmdList.Transition(FRHITransitionInfo(TextureRHIRef->GetTypedResource(), ERHIAccess::Unknown, ERHIAccess::SRVMask)); })
301   Вызывает MovieViewport->SetTexture(Texture)
303 Если (movieOK)
305   Вызывает JavaMediaPlayer->Start()
307 Если (!movieOK)
309   Вызывает JavaMediaPlayer->Reset()
311 Возвращает movieOK
```

<a id="sym-592352"></a>

## FAndroidMediaPlayerStreamer::StartNextMovie::__anonac6129420102

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 289 · function

```
FAndroidMediaPlayerStreamer::StartNextMovie::__anonac6129420102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 289–299

```
288 Захват лямбды — [TextureRHIRef, FrameBytes]
290 Вызывает TextureRHIRef->InitResource(RHICmdList)
293 Объявляет — uint32 Stride = 0;
294 Объявляет — void* TextureBuffer = RHICmdList.LockTexture2D(TextureRHIRef->GetTypedResource(), 0, RLM_WriteOnly, Stride, false);
295 Вызывает FMemory::Memset(TextureBuffer, 0, FrameBytes)
296 Вызывает RHICmdList.UnlockTexture2D(TextureRHIRef->GetTypedResource(), 0, false)
298 Вызывает RHICmdList.Transition(FRHITransitionInfo(TextureRHIRef->GetTypedResource(), ERHIAccess::Unknown, ERHIAccess::SRVMask))
```

<a id="sym-592353"></a>

## FAndroidMediaPlayerStreamer::CloseMovie

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 314 · function

```
void FAndroidMediaPlayerStreamer::CloseMovie()
```

AST · строки 314–326

```
316 Вызывает JavaMediaPlayer->Stop()
317 Вызывает JavaMediaPlayer->Reset()
319 Если (Texture.IsValid())
321   Вызывает TexturesPendingDeletion.Add(Texture)
323   Вызывает MovieViewport->SetTexture(NULL)
324   Вызывает Texture.Reset()
```

<a id="sym-592354"></a>

## FAndroidMediaPlayerStreamer::GetMovieName

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 328 · function

```
FString FAndroidMediaPlayerStreamer::GetMovieName()
```

AST · строки 328–331

```
330 Возвращает MovieQueue.Num() > 0 ? MovieQueue[0] : TEXT("")
```

<a id="sym-592355"></a>

## FAndroidMediaPlayerStreamer::IsLastMovieInPlaylist

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.cpp, строка 333 · function

```
bool FAndroidMediaPlayerStreamer::IsLastMovieInPlaylist()
```

AST · строки 333–336

```
335 Возвращает MovieQueue.Num() <= 1
```

<a id="sym-592356"></a>

## FAndroidMediaPlayerStreamer::FAndroidMediaPlayerStreamer

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 14 · prototype

```
FAndroidMediaPlayerStreamer::FAndroidMediaPlayerStreamer()
```

[Разбор связанной реализации](symbols-0593.md#sym-592340)

<a id="sym-592357"></a>

## FAndroidMediaPlayerStreamer::~FAndroidMediaPlayerStreamer

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 15 · prototype

```
FAndroidMediaPlayerStreamer::~FAndroidMediaPlayerStreamer()
```

[Разбор связанной реализации](symbols-0593.md#sym-592341)

<a id="sym-592358"></a>

## FAndroidMediaPlayerStreamer::Init

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 17 · prototype

```
bool FAndroidMediaPlayerStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

[Разбор связанной реализации](symbols-0593.md#sym-592342)

<a id="sym-592359"></a>

## FAndroidMediaPlayerStreamer::ForceCompletion

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 18 · prototype

```
void FAndroidMediaPlayerStreamer::ForceCompletion()
```

[Разбор связанной реализации](symbols-0593.md#sym-592343)

<a id="sym-592360"></a>

## FAndroidMediaPlayerStreamer::Tick

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 19 · prototype

```
bool FAndroidMediaPlayerStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-0593.md#sym-592347)

<a id="sym-592361"></a>

## FAndroidMediaPlayerStreamer::GetViewportInterface

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 20 · prototype

```
TSharedPtr<class ISlateViewport> FAndroidMediaPlayerStreamer::GetViewportInterface()
```

[Разбор связанной реализации](symbols-0593.md#sym-592348)

<a id="sym-592362"></a>

## FAndroidMediaPlayerStreamer::GetAspectRatio

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 21 · prototype

```
float FAndroidMediaPlayerStreamer::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592349)

<a id="sym-592363"></a>

## FAndroidMediaPlayerStreamer::Cleanup

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 22 · prototype

```
void FAndroidMediaPlayerStreamer::Cleanup()
```

[Разбор связанной реализации](symbols-0593.md#sym-592350)

<a id="sym-592364"></a>

## FAndroidMediaPlayerStreamer::GetMovieName

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 24 · prototype

```
FString FAndroidMediaPlayerStreamer::GetMovieName()
```

[Разбор связанной реализации](symbols-0593.md#sym-592354)

<a id="sym-592365"></a>

## FAndroidMediaPlayerStreamer::IsLastMovieInPlaylist

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 25 · prototype

```
bool FAndroidMediaPlayerStreamer::IsLastMovieInPlaylist()
```

[Разбор связанной реализации](symbols-0593.md#sym-592355)

<a id="sym-592366"></a>

## FAndroidMediaPlayerStreamer::OnCurrentMovieClipFinished

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 28 · function

```
FOnCurrentMovieClipFinished & FAndroidMediaPlayerStreamer::OnCurrentMovieClipFinished()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnCurrentMovieClipFinishedDelegate
```

<a id="sym-592367"></a>

## FAndroidMediaPlayerStreamer::StartNextMovie

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 59 · prototype

```
bool FAndroidMediaPlayerStreamer::StartNextMovie()
```

[Разбор связанной реализации](symbols-0593.md#sym-592351)

<a id="sym-592368"></a>

## FAndroidMediaPlayerStreamer::CloseMovie

Plugins/Runtime/AndroidMoviePlayer/Source/AndroidMoviePlayer/Private/AndroidMovieStreamer.h, строка 60 · prototype

```
void FAndroidMediaPlayerStreamer::CloseMovie()
```

[Разбор связанной реализации](symbols-0593.md#sym-592353)

<a id="sym-592369"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Classes/AndroidPermissionCallbackProxy.h, строка 9 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FAndroidPermissionDynamicDelegate,const TArray<FString> &,Permissions,const TArray<bool> &,GrantResults)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FAndroidPermissionDynamicDelegate,const TArray<FString> &,Permissions,const TArray<bool> &,GrantResults). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-592370"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Classes/AndroidPermissionCallbackProxy.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FAndroidPermissionDelegate,const TArray<FString> &,const TArray<bool> &)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FAndroidPermissionDelegate,const TArray<FString> &,const TArray<bool> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-592371"></a>

## UAndroidPermissionCallbackProxy::GetInstance

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Classes/AndroidPermissionCallbackProxy.h, строка 22 · prototype

```
UE_API UAndroidPermissionCallbackProxy * UAndroidPermissionCallbackProxy::GetInstance()
```

[Разбор связанной реализации](symbols-0593.md#sym-592377)

<a id="sym-592372"></a>

## UAndroidPermissionFunctionLibrary::CheckPermission

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Classes/AndroidPermissionFunctionLibrary.h, строка 19 · prototype

```
UE_API bool UAndroidPermissionFunctionLibrary::CheckPermission(const FString & permission)
```

[Разбор связанной реализации](symbols-0593.md#sym-592382)

Комментарий исходника

```
check if the permission is already granted
```

<a id="sym-592373"></a>

## UAndroidPermissionFunctionLibrary::AcquirePermissions

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Classes/AndroidPermissionFunctionLibrary.h, строка 23 · prototype

```
UE_API UAndroidPermissionCallbackProxy * UAndroidPermissionFunctionLibrary::AcquirePermissions(const TArray<FString> & permissions)
```

[Разбор связанной реализации](symbols-0593.md#sym-592383)

Комментарий исходника

```
try to acquire permissions and return a singleton callback proxy object containing OnPermissionsGranted delegate
```

<a id="sym-592374"></a>

## UAndroidPermissionFunctionLibrary::Initialize

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Classes/AndroidPermissionFunctionLibrary.h, строка 27 · prototype

```
UE_API void UAndroidPermissionFunctionLibrary::Initialize()
```

[Разбор связанной реализации](symbols-0593.md#sym-592381)

Комментарий исходника

```
initialize java objects and cache them for further usage. called when the module is loaded
```

<a id="sym-592375"></a>

## FAndroidPermissionModule::StartupModule

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermission.cpp, строка 13 · function

```
void FAndroidPermissionModule::StartupModule()
```

AST · строки 13–19

```
16 Вызывает UAndroidPermissionFunctionLibrary::Initialize()
18 Вызывает UAndroidPermissionCallbackProxy::GetInstance()
```

<a id="sym-592376"></a>

## FAndroidPermissionModule::ShutdownModule

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermission.cpp, строка 21 · function

```
void FAndroidPermissionModule::ShutdownModule()
```

AST · строки 21–25

```
22 Пустое тело функции.
```

<a id="sym-592377"></a>

## UAndroidPermissionCallbackProxy::GetInstance

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionCallbackProxy.cpp, строка 17 · function

```
UAndroidPermissionCallbackProxy * UAndroidPermissionCallbackProxy::GetInstance()
```

AST · строки 17–26

```
19 Если (!pProxy)
20   Записывает в pProxy значение NewObject<UAndroidPermissionCallbackProxy>()
21   Вызывает pProxy->AddToRoot()
24 Вызывает UE_LOGF(LogAndroidPermission, Log, "UAndroidPermissionCallbackProxy::GetInstance")
25 Возвращает pProxy
```

<a id="sym-592378"></a>

## Java_com_google_vr_sdk_samples_permission_PermissionHelper_onAcquirePermissions

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionCallbackProxy.cpp, строка 29 · function

```
JNI_METHOD void Java_com_google_vr_sdk_samples_permission_PermissionHelper_onAcquirePermissions(JNIEnv * env,jclass clazz,jobjectArray permissions,jintArray grantResults)
```

AST · строки 29–56

```
31 Если (!pProxy)
31   Завершает вызов без значения
33 Объявляет — TArray<FString> arrPermissions;
34 Объявляет — TArray<bool> arrGranted;
35 Объявляет — int num = env->GetArrayLength(permissions);
36 Объявляет — jint* jarrGranted = env->GetIntArrayElements(grantResults, 0);
37 Цикл — for (int i = 0; i < num; i++)
39   Вызывает arrPermissions.Add(FJavaHelper::FStringFromLocalRef(env, (jstring)env->GetObjectArrayElement(permissions, i)))
40   Вызывает arrGranted.Add(jarrGranted[i] == 0 ? true : false)
42 Вызывает env->ReleaseIntArrayElements(grantResults, jarrGranted, 0)
44 Вызывает UE_LOGF(LogAndroidPermission, Log, "PermissionHelper_onAcquirePermissions %ls %d (%d), Broadcasting...", *(arrPermissions[0]), arrGranted[0], num)
47 Если (FTaskGraphInterface::IsRunning())
49   Объявляет — FGraphEventRef AquirePermissionsTask = FFunctionGraphTask::CreateAndDispatchWhenReady([arrPermissions, arrGranted]() { // pProxy has to be valid if got here (never reset after set) pProxy->OnPermissionsGrantedDelegate.Broadcast(arrPermissions, arrGranted); pProxy->OnPermissionsGrantedDynamicDelegate.Broadcast(arrPermissions, arrGranted); }, TStatId(), NULL, ENamedThreads::GameThread);
```

<a id="sym-592379"></a>

## Java_com_google_vr_sdk_samples_permission_PermissionHelper_onAcquirePermissions::__anonb74ca9ef0102

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionCallbackProxy.cpp, строка 50 · function

```
Java_com_google_vr_sdk_samples_permission_PermissionHelper_onAcquirePermissions::__anonb74ca9ef0102()
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [arrPermissions, arrGranted]
52 Вызывает pProxy->OnPermissionsGrantedDelegate.Broadcast(arrPermissions, arrGranted)
53 Вызывает pProxy->OnPermissionsGrantedDynamicDelegate.Broadcast(arrPermissions, arrGranted)
```

<a id="sym-592380"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionFunctionLibrary.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogAndroidPermission)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-592381"></a>

## UAndroidPermissionFunctionLibrary::Initialize

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionFunctionLibrary.cpp, строка 22 · function

```
void UAndroidPermissionFunctionLibrary::Initialize()
```

AST · строки 22–30

```
24 Ветка препроцессора — #if PLATFORM_ANDROID && USE_ANDROID_JNI
25   Объявляет — JNIEnv* env = FAndroidApplication::GetJavaEnv();
26   Записывает в _PermissionHelperClass значение FAndroidApplication::FindJavaClassGlobalRef("com/google/vr/sdk/samples/permission/PermissionHelper")
27   Записывает в _CheckPermissionMethodId значение env->GetStaticMethodID(_PermissionHelperClass, "checkPermission", "(Ljava/lang/String;)Z")
28   Записывает в _AcquirePermissionMethodId значение env->GetStaticMethodID(_PermissionHelperClass, "acquirePermissions", "([Ljava/lang/String;)V")
```

<a id="sym-592382"></a>

## UAndroidPermissionFunctionLibrary::CheckPermission

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionFunctionLibrary.cpp, строка 32 · function

```
bool UAndroidPermissionFunctionLibrary::CheckPermission(const FString & permission)
```

AST · строки 32–44

```
34 Ветка препроцессора — #if PLATFORM_ANDROID && USE_ANDROID_JNI
35   Вызывает UE_LOGF(LogAndroidPermission, Log, "UAndroidPermissionFunctionLibrary::CheckPermission %ls (Android)", *permission)
36   Объявляет — JNIEnv* env = FAndroidApplication::GetJavaEnv();
37   Объявляет — auto argument = FJavaHelper::ToJavaString(env, permission);
38   Объявляет — bool bResult = env->CallStaticBooleanMethod(_PermissionHelperClass, _CheckPermissionMethodId, *argument);
39   Возвращает bResult
40   Ветка препроцессора — #else
41     Вызывает UE_LOGF(LogAndroidPermission, Log, "UAndroidPermissionFunctionLibrary::CheckPermission (Else)")
42     Возвращает false
```

<a id="sym-592383"></a>

## UAndroidPermissionFunctionLibrary::AcquirePermissions

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Private/AndroidPermissionFunctionLibrary.cpp, строка 46 · function

```
UAndroidPermissionCallbackProxy * UAndroidPermissionFunctionLibrary::AcquirePermissions(const TArray<FString> & permissions)
```

AST · строки 46–63

```
48 Ветка препроцессора — #if PLATFORM_ANDROID && USE_ANDROID_JNI
49   Вызывает UE_LOGF(LogAndroidPermission, Log, "UAndroidPermissionFunctionLibrary::AcquirePermissions")
50   Объявляет — JNIEnv* env = FAndroidApplication::GetJavaEnv();
51   Объявляет — auto permissionsArray = NewScopedJavaObject(env, (jobjectArray)env->NewObjectArray(permissions.Num(), FJavaWrapper::JavaStringClass, NULL));
52   Цикл — for (int i = 0; i < permissions.Num(); i++)
54     Объявляет — auto str = FJavaHelper::ToJavaString(env, permissions[i]);
55     Вызывает env->SetObjectArrayElement(*permissionsArray, i, *str)
57   Вызывает env->CallStaticVoidMethod(_PermissionHelperClass, _AcquirePermissionMethodId, *permissionsArray)
58   Возвращает UAndroidPermissionCallbackProxy::GetInstance()
59   Ветка препроцессора — #else
60     Вызывает UE_LOGF(LogAndroidPermission, Log, "UAndroidPermissionFunctionLibrary::AcquirePermissions(%ls) (Android)", *(FString::Join(permissions, TEXT(","))))
61     Возвращает UAndroidPermissionCallbackProxy::GetInstance()
```

<a id="sym-592384"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Public/AndroidPermission.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAndroidPermission,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-592385"></a>

## FAndroidPermissionModule::StartupModule

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Public/AndroidPermission.h, строка 13 · prototype

```
void FAndroidPermissionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592375)

<a id="sym-592386"></a>

## FAndroidPermissionModule::ShutdownModule

Plugins/Runtime/AndroidPermission/Source/AndroidPermission/Public/AndroidPermission.h, строка 14 · prototype

```
void FAndroidPermissionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592376)

<a id="sym-592387"></a>

## CSV_DEFINE_CATEGORY

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 26 · prototype

```
CSV_DEFINE_CATEGORY(AnimationBudget,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-592388"></a>

## FAnimBudgetAllocatorComponentData::FAnimBudgetAllocatorComponentData

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 30 · function

```
FAnimBudgetAllocatorComponentData::FAnimBudgetAllocatorComponentData(USkeletalMeshComponentBudgeted * InComponent,float InGameThreadLastTickTimeMs,int32 InStateChangeThrottle)
```

AST · строки 30–55

```
31 Инициализирует — : Component(InComponent) , RootPrerequisite(nullptr) , Significance(1.0f) , AccumulatedDeltaTime(0.0f) , GameThreadLastTickTimeMs(InGameThreadLastTickTimeMs) , GameThreadLastCompletionTimeMs(0.0f) #if ENABLE_DRAW_DEBUG , PrevFrameGameThreadLastCompletionTimeMs(0.0f) #endif , FrameOffset(0) , DesiredTickRate(1) , TickRate(1) , SkippedTicks(0) , StateChangeThrottle(InStateChangeThrottle) , bTickEnabled(true) , bAlwaysTick(false) , bTickEvenIfNotRendered(false) , bInterpolate(false) , bReducedWork(false) , bAllowReducedWork(true) , bAutoCalculateSignificance(false) , bOnScreen(false) , bWasOffScreenPrevTick(false) , bNeverThrottle(true)
55 Пустое тело функции.
```

<a id="sym-592389"></a>

## FAnimationBudgetAllocator::FAnimationBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 57 · function

```
FAnimationBudgetAllocator::FAnimationBudgetAllocator(UWorld * InWorld)
```

AST · строки 57–87

```
58 Инициализирует — : World(InWorld) , AverageWorkUnitTimeMs(GBudgetParameters.InitialEstimatedWorkUnitTimeMs) , NumComponentsToNotSkip(0) , TotalEstimatedTickTimeMs(0.0f) , NumWorkUnitsForAverage(0.0f) , SmoothedBudgetPressure(0.0f) #if ENABLE_DRAW_DEBUG , DebugTotalTime(0.0f) , CurrentDebugTimeDisplay(0.0f) , DebugSmoothedTotalTime(0.0f) #endif , ReducedComponentWorkCounter(0) , CurrentFrameOffset(0) , bEnabled(false) , bCurrentlyUpdating(false) , bHasBegunPlay(InWorld->HasBegunPlay())
75 Записывает в FAnimationBudgetAllocator::bCachedEnabled значение GAnimationBudgetEnabled == 1
77 Вызывает SetParametersFromCVars()
79 Записывает в OnWorldBeginPlayHandle значение InWorld->OnWorldBeginPlay.AddRaw(this, &FAnimationBudgetAllocator::HandleWorldBeginPlay)
80 Записывает в GarbageCollectStartedHandle значение FCoreUObjectDelegates::GetGarbageCollectStartedDelegate().AddRaw(this, &FAnimationBudgetAllocator::HandleGarbageCollectStarted)
81 Записывает в PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FAnimationBudgetAllocator::HandlePostGarbageCollect)
82 Записывает в OnWorldPreActorTickHandle значение FWorldDelegates::OnWorldPreActorTick.AddRaw(this, &FAnimationBudgetAllocator::OnWorldPreActorTick)
83 Записывает в OnCVarParametersChangedHandle значение GOnCVarParametersChanged.AddRaw(this, &FAnimationBudgetAllocator::SetParametersFromCVars)
84 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
85   Записывает в OnHUDPostRenderHandle значение AHUD::OnHUDPostRender.AddRaw(this, &FAnimationBudgetAllocator::OnHUDPostRender)
```

<a id="sym-592390"></a>

## FAnimationBudgetAllocator::~FAnimationBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 89 · function

```
FAnimationBudgetAllocator::~FAnimationBudgetAllocator()
```

AST · строки 89–104

```
91 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
92   Вызывает AHUD::OnHUDPostRender.Remove(OnHUDPostRenderHandle)
94 Если (World)
96   Вызывает World->OnWorldBeginPlay.Remove(OnWorldBeginPlayHandle)
97   Записывает в World значение nullptr
100 Вызывает FCoreUObjectDelegates::GetGarbageCollectStartedDelegate().Remove(GarbageCollectStartedHandle)
101 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGarbageCollectHandle)
102 Вызывает FWorldDelegates::OnWorldPreActorTick.Remove(OnWorldPreActorTickHandle)
103 Вызывает GOnCVarParametersChanged.Remove(OnCVarParametersChangedHandle)
```

<a id="sym-592391"></a>

## IAnimationBudgetAllocator::Get

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 106 · function

```
IAnimationBudgetAllocator * IAnimationBudgetAllocator::Get(UWorld * InWorld)
```

Возвращает результат IAnimationBudgetAllocatorModule::Get с аргументами InWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает IAnimationBudgetAllocatorModule::Get(InWorld)
```

<a id="sym-592392"></a>

## FAnimationBudgetAllocator::SetComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 111 · function

```
void FAnimationBudgetAllocator::SetComponentTickEnabled(USkeletalMeshComponentBudgeted * Component,bool bShouldTick)
```

AST · строки 111–129

```
113 Вызывает checkSlow(World == Component->GetWorld())
115 Если (FAnimationBudgetAllocator::bCachedEnabled && bEnabled)
117   Объявляет — int32 Handle = Component->GetAnimationBudgetHandle();
118   Если (Handle != INDEX_NONE)
120     Записывает в AllComponentData[Handle].bTickEnabled значение bShouldTick
123   Вызывает TickEnableHelper(Component, bShouldTick)
125 Иначе
127   Вызывает TickEnableHelper(Component, bShouldTick)
```

<a id="sym-592393"></a>

## FAnimationBudgetAllocator::IsComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 131 · function

```
bool FAnimationBudgetAllocator::IsComponentTickEnabled(USkeletalMeshComponentBudgeted * Component) const
```

AST · строки 131–149

```
133 Вызывает checkSlow(World == Component->GetWorld())
135 Если (FAnimationBudgetAllocator::bCachedEnabled && bEnabled)
137   Объявляет — int32 Handle = Component->GetAnimationBudgetHandle();
138   Если (Handle != INDEX_NONE)
140     Возвращает AllComponentData[Handle].bTickEnabled
143   Возвращает Component->PrimaryComponentTick.IsTickFunctionEnabled()
145 Иначе
147   Возвращает Component->PrimaryComponentTick.IsTickFunctionEnabled()
```

<a id="sym-592394"></a>

## FAnimationBudgetAllocator::SetComponentSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 151 · function

```
void FAnimationBudgetAllocator::SetComponentSignificance(USkeletalMeshComponentBudgeted * Component,float Significance,bool bAlwaysTick,bool bTickEvenIfNotRendered,bool bAllowReducedWork,bool bNeverThrottle)
```

AST · строки 151–165

```
153 Вызывает checkSlow(World == Component->GetWorld())
155 Объявляет — int32 Handle = Component->GetAnimationBudgetHandle();
156 Если (Handle != INDEX_NONE)
158   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[Handle];
159   Записывает в ComponentData.Significance значение Significance
160   Записывает в ComponentData.bAlwaysTick значение bAlwaysTick
161   Записывает в ComponentData.bTickEvenIfNotRendered значение bTickEvenIfNotRendered
162   Записывает в ComponentData.bAllowReducedWork значение !bAlwaysTick && bAllowReducedWork
163   Записывает в ComponentData.bNeverThrottle значение bNeverThrottle
```

<a id="sym-592395"></a>

## FAnimationBudgetAllocator::TickEnableHelper

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 167 · function

```
void FAnimationBudgetAllocator::TickEnableHelper(USkeletalMeshComponent * InComponent,bool bInEnable)
```

Передаёт управление InComponent->PrimaryComponentTick.SetTickFunctionEnable с аргументами bInEnable. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает InComponent->PrimaryComponentTick.SetTickFunctionEnable(bInEnable)
```

<a id="sym-592396"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 172 · function

```
void FAnimationBudgetAllocator::QueueSortedComponentIndices(float InDeltaSeconds)
```

AST с фрагментами · строки 172–423

```
174 Объявляет — const float WorldTime = World->TimeSeconds - 1.0f;
176 Записывает в NumComponentsToNotSkip значение 0
177 Записывает в NumComponentsToNotThrottle значение 0
178 Записывает в TotalEstimatedTickTimeMs значение 0.0f
179 Записывает в NumWorkUnitsForAverage значение 0.0f
181 Объявляет — const bool bUseSignificanceDelegate = USkeletalMeshComponentBudgeted::OnCalculateSignificance().IsBound();
183 Объявляет — auto QueueComponentTick = [InDeltaSeconds, this, bUseSignificanceDelegate](FAnimBudgetAllocatorComponentData& InComponentData, int32 InComponentIndex, bool bInOnScreen) { InComponentData.AccumulatedDeltaTime += InDeltaSeconds; InComponentData.bWasOffScreenPrevTick = (bInOnScreen && !InComponentData.bOnScreen); InComponentData.bOnScreen = bInOnScreen; InComponentData.StateChangeThrottle = InComponentData.StateChangeThrottle < 0 ? InComponentData.StateChangeThrottle : InComponentData.StateChangeThrottle - 1; if(InComponentData.bAlwaysTick) { NumComponentsToNotSkip++; } else if(InComponentData.bNeverThrottle) { NumComponentsToNotThrottle++; } // Accumulate average tick time TotalEstimatedTickTimeMs += InComponentData.GameThreadLastTickTimeMs + InComponentData.GameThreadLastCompletionTimeMs; NumWorkUnitsForAverage += 1.0f; AllSortedComponentData.Add(InComponentIndex); #if WITH_TICK_DEBUG AllSortedComponentDataDebug.Add(&InComponentData); #endif // Auto-calculate significance here if we are set to if(InComponentData.bAutoCalculateSignificance) { float Significance; if(bUseSignificanceDelegate) { Significance = USkeletalMeshComponentBudgeted::OnCalculateSignificance().Execute(InComponentData.Component); } else { Significance = InComponentData.Component->GetDefaultSignificance(); } SetComponentSignificance(InComponentData.Component, Significance, InComponentData.bAlwaysTick, InComponentData.bTickEvenIfNotRendered, InComponentData.bAllowReducedWork, InComponentData.bNeverThrottle); } };
232 Объявляет — auto DisableComponentTick = [this](FAnimBudgetAllocatorComponentData& InComponentData) { InComponentData.SkippedTicks = 0; InComponentData.AccumulatedDeltaTime = 0.0f; // Re-distribute frame offsets for components that wont be ticked, to try to 'level' the distribution InComponentData.FrameOffset = CurrentFrameOffset++; TickEnableHelper(InComponentData.Component, false); };
243 Объявляет — uint8 MaxComponentTickFunctionIndex = 0;
244 Объявляет — int32 ComponentIndex = 0;
245 Перебор — for (FAnimBudgetAllocatorComponentData& ComponentData : AllComponentData)
247   Записывает в ComponentData.bReducedWorkDueToOffscreen значение false
249   Если (ComponentData.bTickEnabled)
251     Объявляет — USkeletalMeshComponentBudgeted* Component = ComponentData.Component;
252     Если (Component && Component->IsRegistered())
254       Объявляет — auto ShouldComponentTick = [WorldTime](const USkeletalMeshComponentBudgeted* InComponent, const FAnimBudgetAllocatorComponentData& InComponentData) { return (((InComponent->bUseScreenRenderStateForUpdate ? InComponent->GetLastRenderTimeOnScreen() : InComponent->GetLastRenderTime()) > WorldTime) || (InComponent->GetShouldUseActorRenderedFlag() && InComponent->GetAttachmentRootActor() && InComponent->GetAttachmentRootActor()->WasRecentlyRendered()) || InComponentData.bTickEvenIfNotRendered || InComponent->ShouldTickPose() || InComponent->ShouldUpdateTransform(false) || // We can force this to false, only used in WITH_EDITOR InComponent->VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPose || InComponent->VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones); };
266       Объявляет — bool bShouldTick = ShouldComponentTick(Component, ComponentData);
269       Если (bShouldTick && ComponentData.RootPrerequisite != nullptr)
271         Объявляет — const int32 PrerequisiteHandle = ComponentData.RootPrerequisite->GetAnimationBudgetHandle();
272         Если (PrerequisiteHandle != INDEX_NONE)
274           Объявляет — const FAnimBudgetAllocatorComponentData& RootPrerequisiteComponentData = AllComponentData[PrerequisiteHandle];
275           Обновляет bShouldTick операцией &= с ShouldComponentTick(ComponentData.RootPrerequisite, RootPrerequisiteComponentData)
279       Если (bShouldTick)
283         Если ((Component->bUseScreenRenderStateForUpdate ? Component->GetLastRenderTimeOnScreen() : Component->GetLastRenderTime()) <= WorldTime && ComponentData.bTickEvenIfNotRendered && ((GAnimationBudgetComponentsWithZeroSigAreNonRendered && ComponentData.Significance >= 0.0f) || (!GAnimationBudgetComponentsWithZeroSigAreNonRendered && ComponentData.Significance > 0.0f)))
287           Вызывает NonRenderedComponentData.Add(ComponentIndex)
289         Иначе
291           Вызывает QueueComponentTick(ComponentData, ComponentIndex, true)
294       Иначе
296         Вызывает DisableComponentTick(ComponentData)
298         Ветка препроцессора — #if ENABLE_DRAW_DEBUG
299           Вызывает NonRenderedNotSignificantComponentDataForDebugDraw.Add(ComponentIndex)
304   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
305     Операция — else { DisabledTickingComponentDataForDebugDraw.Add(ComponentIndex); }
312   Если (ComponentData.bReducedWork)
314     Если (!ComponentData.bAllowReducedWork)
316       Вызывает DisallowedReducedWorkComponentData.Add(ComponentIndex)
318     Иначе
320       Вызывает ReducedWorkComponentData.Add(ComponentIndex)
324   Операция — ComponentIndex++
328 Объявляет — auto SignificanceSortPredicate = [this](int32 InIndex0, int32 InIndex1) { const FAnimBudgetAllocatorComponentData& ComponentData0 = AllComponentData[InIndex0]; const FAnimBudgetAllocatorComponentData& ComponentData1 = AllComponentData[InIndex1]; // prioritize component with always tick enabled if (ComponentData0.bAlwaysTick != ComponentData1.bAlwaysTick) { return static_cast<bool>(ComponentData0.bAlwaysTick); } return ComponentData0.Significance > ComponentData1.Significance; };
342 Вызывает AllSortedComponentData.Sort(SignificanceSortPredicate)
343 Вызывает ReducedWorkComponentData.Sort(SignificanceSortPredicate)
344 Вызывает NonRenderedComponentData.Sort(SignificanceSortPredicate)
346 Объявляет — const int32 MaxOffscreenComponents = FMath::Min(NonRenderedComponentData.Num(), Parameters.MaxTickedOffsreenComponents);
347 Если (MaxOffscreenComponents > 0)
349   Объявляет — auto ReduceWorkForOffscreenComponent = [](FAnimBudgetAllocatorComponentData& InComponentData) { if(InComponentData.bAllowReducedWork #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && !GAnimationBudgetDebugForce #endif ) { InComponentData.bReducedWorkDueToOffscreen = true; if (!InComponentData.bReducedWork && InComponentData.Component->OnReduceWork().IsBound()) { #if WITH_TICK_DEBUG UE_LOGF(LogTemp, Warning, "Force-decreasing offscreen component work (mesh %ls) (actor %llx)", InComponentData.Component->SkeletalMesh ? *InComponentData.Component->SkeletalMesh->GetName() : TEXT("null"), (uint64)InComponentData.Component->GetOwner()); #endif InComponentData.Component->OnReduceWork().Execute(InComponentData.Component, true); InComponentData.bReducedWork = true; } } };
371   Объявляет — int32 NonRenderedComponentIndex = 0;
372   Цикл — for(; NonRenderedComponentIndex < MaxOffscreenComponents; ++NonRenderedComponentIndex)
374     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[NonRenderedComponentData[NonRenderedComponentIndex]];
375     Вызывает QueueComponentTick(ComponentData, NonRenderedComponentData[NonRenderedComponentIndex], false)
378     Вызывает ReduceWorkForOffscreenComponent(ComponentData)
381     Записывает в ComponentData.StateChangeThrottle значение -1
385   Цикл — for(; NonRenderedComponentIndex < NonRenderedComponentData.Num(); ++NonRenderedComponentIndex)
387     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[NonRenderedComponentData[NonRenderedComponentIndex]];
388     Вызывает DisableComponentTick(AllComponentData[NonRenderedComponentData[NonRenderedComponentIndex]])
391     Вызывает ReduceWorkForOffscreenComponent(ComponentData)
394     Записывает в ComponentData.StateChangeThrottle значение -1
397   Если (GAnimationBudgetMaintainReduceWorkWhenOffScreen)
400     Цикл — for (int32 SortedCompIdx = 0 ; SortedCompIdx < AllSortedComponentData.Num() ; ++SortedCompIdx)
402       Объявляет — FAnimBudgetAllocatorComponentData& SortedComponentData = AllComponentData[AllSortedComponentData[SortedCompIdx]];
403       Если (!SortedComponentData.bTickEnabled)
405         Вызывает AllSortedComponentData.RemoveAt(SortedCompIdx)
406         Операция — --SortedCompIdx
412   Вызывает AllSortedComponentData.Sort(SignificanceSortPredicate)
415 Ветка препроцессора — #if WITH_TICK_DEBUG
416   Объявляет — auto SignificanceDebugSortPredicate = [](const FAnimBudgetAllocatorComponentData& InComponentData0, const FAnimBudgetAllocatorComponentData& InComponentData1) { return InComponentData0.Significance > InComponentData1.Significance; };
421   Вызывает AllSortedComponentDataDebug.Sort(SignificanceDebugSortPredicate)
```

<a id="sym-592397"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760102

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 184 · function

```
FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760102(FAnimBudgetAllocatorComponentData& InComponentData, int32 InComponentIndex, bool bInOnScreen)
```

Лямбда AST · строки 184–230

```
183 Захват лямбды — [InDeltaSeconds, this, bUseSignificanceDelegate]
185 Обновляет InComponentData.AccumulatedDeltaTime операцией += с InDeltaSeconds
187 Записывает в InComponentData.bWasOffScreenPrevTick значение (bInOnScreen && !InComponentData.bOnScreen)
189 Записывает в InComponentData.bOnScreen значение bInOnScreen
190 Записывает в InComponentData.StateChangeThrottle значение InComponentData.StateChangeThrottle < 0 ? InComponentData.StateChangeThrottle : InComponentData.StateChangeThrottle - 1
192 Если (InComponentData.bAlwaysTick)
194   Операция — NumComponentsToNotSkip++
196 Иначе
196   Если (InComponentData.bNeverThrottle)
198     Операция — NumComponentsToNotThrottle++
202 Обновляет TotalEstimatedTickTimeMs операцией += с InComponentData.GameThreadLastTickTimeMs + InComponentData.GameThreadLastCompletionTimeMs
203 Обновляет NumWorkUnitsForAverage операцией += с 1.0f
205 Вызывает AllSortedComponentData.Add(InComponentIndex)
206 Ветка препроцессора — #if WITH_TICK_DEBUG
207   Вызывает AllSortedComponentDataDebug.Add(&InComponentData)
211 Если (InComponentData.bAutoCalculateSignificance)
213   Объявляет — float Significance;
214   Если (bUseSignificanceDelegate)
216     Записывает в Significance значение USkeletalMeshComponentBudgeted::OnCalculateSignificance().Execute(InComponentData.Component)
218   Иначе
220     Записывает в Significance значение InComponentData.Component->GetDefaultSignificance()
223   Вызывает SetComponentSignificance(InComponentData.Component, Significance, InComponentData.bAlwaysTick, InComponentData.bTickEvenIfNotRendered, InComponentData.bAllowReducedWork, InComponentData.bNeverThrottle)
```

<a id="sym-592398"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760202

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 233 · function

```
FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760202(FAnimBudgetAllocatorComponentData& InComponentData)
```

Лямбда AST · строки 233–241

```
232 Захват лямбды — [this]
234 Записывает в InComponentData.SkippedTicks значение 0
235 Записывает в InComponentData.AccumulatedDeltaTime значение 0.0f
238 Записывает в InComponentData.FrameOffset значение CurrentFrameOffset++
240 Вызывает TickEnableHelper(InComponentData.Component, false)
```

<a id="sym-592399"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760302

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 255 · function

```
FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760302(const USkeletalMeshComponentBudgeted* InComponent, const FAnimBudgetAllocatorComponentData& InComponentData)
```

Лямбда AST · строки 255–263

```
254 Захват лямбды — [WorldTime]
256 Возвращает (((InComponent->bUseScreenRenderStateForUpdate ? InComponent->GetLastRenderTimeOnScreen() : InComponent->GetLastRenderTime()) > WorldTime) || (InComponent->GetShouldUseActorRenderedFlag() && InComponent->GetAttachmentRootActor() && InComponent->GetAttachmentRootActor()->WasRecentlyRendered()) || InComponentData.bTickEvenIfNotRendered || InComponent->ShouldTickPose() || InComponent->ShouldUpdateTransform(false) || // We can force this to false, only used in WITH_EDITOR InComponent->VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPose || InComponent->VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones)
```

<a id="sym-592400"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760402

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 329 · function

```
FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760402(int32 InIndex0, int32 InIndex1)
```

Лямбда AST · строки 329–340

```
328 Захват лямбды — [this]
330 Объявляет — const FAnimBudgetAllocatorComponentData& ComponentData0 = AllComponentData[InIndex0];
331 Объявляет — const FAnimBudgetAllocatorComponentData& ComponentData1 = AllComponentData[InIndex1];
334 Если (ComponentData0.bAlwaysTick != ComponentData1.bAlwaysTick)
336   Возвращает static_cast<bool>(ComponentData0.bAlwaysTick)
339 Возвращает ComponentData0.Significance > ComponentData1.Significance
```

<a id="sym-592401"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760502

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 350 · function

```
FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760502(FAnimBudgetAllocatorComponentData& InComponentData)
```

Лямбда AST с фрагментами · строки 350–368

```
349 Захват лямбды — []
351 Если (InComponentData.bAllowReducedWork #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && !GAnimationBudgetDebugForce #endif )
357   Записывает в InComponentData.bReducedWorkDueToOffscreen значение true
359   Если (!InComponentData.bReducedWork && InComponentData.Component->OnReduceWork().IsBound())
361     Ветка препроцессора — #if WITH_TICK_DEBUG
362       Вызывает UE_LOGF(LogTemp, Warning, "Force-decreasing offscreen component work (mesh %ls) (actor %llx)", InComponentData.Component->SkeletalMesh ? *InComponentData.Component->SkeletalMesh->GetName() : TEXT("null"), (uint64)InComponentData.Component->GetOwner())
364     Вызывает InComponentData.Component->OnReduceWork().Execute(InComponentData.Component, true)
365     Записывает в InComponentData.bReducedWork значение true
```

<a id="sym-592402"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760602

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 417 · function

```
FAnimationBudgetAllocator::QueueSortedComponentIndices::__anon779fa3760602(const FAnimBudgetAllocatorComponentData& InComponentData0, const FAnimBudgetAllocatorComponentData& InComponentData1)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — []
418 Возвращает InComponentData0.Significance > InComponentData1.Significance
```

<a id="sym-592403"></a>

## FAnimationBudgetAllocator::CalculateWorkDistributionAndQueue

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 425 · function

```
int32 FAnimationBudgetAllocator::CalculateWorkDistributionAndQueue(float InDeltaSeconds,float & OutAverageTickRate)
```

AST с фрагментами · строки 425–795

```
427 Объявляет — int32 NumTicked = 0;
429 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
430   Записывает в bEmergencyReducedWorkActive значение false
433 Объявляет — auto QueueForTick = [&NumTicked, this](FAnimBudgetAllocatorComponentData& InComponentData, int32 InStateChangeThrottleInFrames) { const int32 PrerequisiteHandle = InComponentData.RootPrerequisite != nullptr ? InComponentData.RootPrerequisite->GetAnimationBudgetHandle() : INDEX_NONE; const FAnimBudgetAllocatorComponentData& ComponentDataToCheck = PrerequisiteHandle != INDEX_NONE ? AllComponentData[PrerequisiteHandle] : InComponentData; // Using (frame offset + frame counter) % tick rate allows us to only tick at the specified interval, // but at a roughly even distribution over all registered components bool bTickThisFrame = (((GFrameCounter + ComponentDataToCheck.FrameOffset) % ComponentDataToCheck.TickRate) == 0); if (GAnimationBudgetForceTickWhenComponentExitsOffScreen != 0) { if (InComponentData.bWasOffScreenPrevTick && !bTickThisFrame) { // force tick this frame and fix up frameoffset so we maintain the same tick rate bTickThisFrame = true; InComponentData.FrameOffset += (InComponentData.TickRate - ((GFrameCounter + InComponentData.FrameOffset) % InComponentData.TickRate)); } } // Calculate interp alpha even when interpolation or ticking is disabled as this is used to decide how much root motion to consume // each frame by character movement InComponentData.SkippedTicks = bTickThisFrame ? 0 : (InComponentData.SkippedTicks + 1); // Each frame we replace the source pose with the interpolated pose, so Alpha is set to blend from the current pose, one tick closer to the final pose. const int TicksRemaining = InComponentData.TickRate - InComponentData.SkippedTicks; float Alpha = (InComponentData.TickRate > 1) ? FMath::Clamp((1.0f / TicksRemaining), 0.0f, 1.0f) : 1.f; InComponentData.Component->SetExternalInterpolationAlpha(Alpha); #if ENABLE_DRAW_DEBUG InComponentData.PrevFrameGameThreadLastCompletionTimeMs = InComponentData.GameThreadLastCompletionTimeMs; #endif if((ComponentDataToCheck.bInterpolate && ComponentDataToCheck.bOnScreen) || bTickThisFrame) { InComponentData.bInterpolate = ComponentDataToCheck.bInterpolate; // Reset completion time as it may not always be run InComponentData.GameThreadLastCompletionTimeMs = 0.0f; InComponentData.Component->EnableExternalInterpolation(InComponentData.TickRate > 1 && InComponentData.bInterpolate); InComponentData.Component->EnableExternalUpdate(bTickThisFrame); InComponentData.Component->EnableExternalEvaluationRateLimiting(InComponentData.TickRate > 1); AActor* MyOwner = InComponentData.Component->GetOwner(); const float CustomTimeDialation = MyOwner ? MyOwner->CustomTimeDilation : 1.0f; InComponentData.Component->SetExternalDeltaTime(InComponentData.AccumulatedDeltaTime * CustomTimeDialation); InComponentData.Component->SetExternalTickRate(InComponentData.TickRate); InComponentData.AccumulatedDeltaTime = bTickThisFrame ? 0.0f : InComponentData.AccumulatedDeltaTime; TickEnableHelper(InComponentData.Component, true); // Only switch to desired tick rate when we actually tick (throttled) if(bTickThisFrame && InComponentData.StateChangeThrottle < 0) { InComponentData.TickRate = InComponentData.DesiredTickRate; InComponentData.StateChangeThrottle = InStateChangeThrottleInFrames; } NumTicked++; } else { // Disable external update here as character movement 'manual ticks' need to respect the external control as well // otherwise they will end up ticking too often, ending up with incorrect root motion InComponentData.Component->EnableExternalUpdate(false); TickEnableHelper(InComponentData.Component, false); } };
503 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
504   Если (GAnimationBudgetDebugForce)
506     Перебор — for(int32 SortedComponentIndex : AllSortedComponentData)
508       Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[SortedComponentIndex];
510       Если (GAnimationBudgetDebugForceExcludeAlwaysTicked == 0 || !ComponentData.bAlwaysTick)
512         Записывает в ComponentData.TickRate значение ComponentData.DesiredTickRate = GAnimationBudgetDebugForceRate
513         Записывает в ComponentData.bInterpolate значение !!GAnimationBudgetDebugForceInterpolation
514         Если (ComponentData.Component->OnReduceWork().IsBound())
516           Если (ComponentData.bReducedWork && !GAnimationBudgetDebugForceReducedWork)
518             Вызывает ComponentData.Component->OnReduceWork().Execute(ComponentData.Component, false)
519             Записывает в ComponentData.bReducedWork значение false
521           Иначе
521             Если (!ComponentData.bReducedWork && GAnimationBudgetDebugForceReducedWork)
523               Вызывает ComponentData.Component->OnReduceWork().Execute(ComponentData.Component, true)
524               Записывает в ComponentData.bReducedWork значение true
528       Иначе
530         Записывает в ComponentData.TickRate значение 1
531         Записывает в ComponentData.DesiredTickRate значение 1
532         Записывает в ComponentData.bInterpolate значение false
535       Записывает в ComponentData.StateChangeThrottle значение -1
536       Вызывает QueueForTick(ComponentData, -1)
539   Фрагмент с неоднозначным синтаксисом — else
542 Объявляет — const int32 TotalIdealWorkUnits = AllSortedComponentData.Num();
544 Вызывает SET_DWORD_STAT(STAT_AnimationBudgetAllocator_Demand, TotalIdealWorkUnits)
546 Если (TotalIdealWorkUnits > 0)
549   Объявляет — const float AverageTickTimeMs = TotalEstimatedTickTimeMs / NumWorkUnitsForAverage;
550   Записывает в AverageWorkUnitTimeMs значение FMath::FInterpTo(AverageWorkUnitTimeMs, AverageTickTimeMs, InDeltaSeconds, Parameters.WorkUnitSmoothingSpeed)
552   Вызывает SET_FLOAT_STAT(STAT_AnimationBudgetAllocator_AverageWorkUnitTime, AverageWorkUnitTimeMs)
553   Вызывает CSV_CUSTOM_STAT(AnimationBudget, AverageWorkUnitTimeMs, AverageTickTimeMs, ECsvCustomStatOp::Set)
558   Объявляет — const float AvailableBudget = Parameters.BudgetInMs - ExternalAnimationTimeSpent;
559   Записывает в ExternalAnimationTimeSpent значение 0.0f
561   Объявляет — const float WorkUnitBudget = FMath::Max(AvailableBudget / AverageWorkUnitTimeMs, (float)TotalIdealWorkUnits * Parameters.MinQuality);
563   Вызывает SET_FLOAT_STAT(STAT_AnimationBudgetAllocator_Budget, WorkUnitBudget)
566   Объявляет — const float WorkUnitsExcess = FMath::Max(0.0f, TotalIdealWorkUnits - WorkUnitBudget);
567   Объявляет — const float WorkUnitsToRunInFull = FMath::Clamp(WorkUnitBudget - (WorkUnitsExcess * Parameters.AlwaysTickFalloffAggression), (float)NumComponentsToNotSkip, (float)TotalIdealWorkUnits);
568   Вызывает SET_DWORD_STAT(STAT_AnimationBudgetAllocator_AlwaysTick, WorkUnitsToRunInFull)
569   Вызывает BUDGET_CSV_STAT(AnimationBudget, NumAlwaysTicked, WorkUnitsToRunInFull, ECsvCustomStatOp::Set)
570   Объявляет — const int32 FullIndexEnd = (int32)WorkUnitsToRunInFull;
574   Объявляет — float FullTickTime = 0.0f;
575   Объявляет — int32 SortedComponentIndex;
576   Цикл — for (SortedComponentIndex = 0; SortedComponentIndex < FullIndexEnd; ++SortedComponentIndex)
578     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
579     Обновляет FullTickTime операцией += с ComponentData.GameThreadLastCompletionTimeMs + ComponentData.GameThreadLastTickTimeMs
582   Объявляет — float FullTickWorkUnits = FMath::Min(FullTickTime / AverageWorkUnitTimeMs, WorkUnitsToRunInFull);
584   Объявляет — float RemainingBudget = FMath::Max(0.0f, WorkUnitBudget - FullTickWorkUnits);
585   Объявляет — float RemainingWorkUnitsToRun = FMath::Max(0.0f, TotalIdealWorkUnits - FullTickWorkUnits);
588   Объявляет — const float WorkUnitsToInterpolate = FMath::Min(FMath::Max(RemainingBudget - (WorkUnitsExcess * Parameters.InterpolationFalloffAggression), (float)FMath::Min(Parameters.MaxInterpolatedComponents, NumComponentsToNotThrottle)), RemainingWorkUnitsToRun);
589   Вызывает SET_DWORD_STAT(STAT_AnimationBudgetAllocator_Interpolated, WorkUnitsToInterpolate)
591   Объявляет — const int32 InterpolationIndexEnd = FMath::Min((int32)WorkUnitsToInterpolate + (int32)WorkUnitsToRunInFull, TotalIdealWorkUnits);
593   Объявляет — const float MaxInterpolationRate = (float)Parameters.InterpolationMaxRate;
596   Записывает в RemainingBudget значение FMath::Max(0.0f, RemainingBudget - (WorkUnitsToInterpolate * Parameters.InterpolationTickMultiplier))
597   Записывает в RemainingWorkUnitsToRun значение FMath::Max(0.0f, RemainingWorkUnitsToRun - (WorkUnitsToInterpolate * Parameters.InterpolationTickMultiplier))
599   Вызывает SET_DWORD_STAT(STAT_AnimationBudgetAllocator_Throttled, RemainingWorkUnitsToRun)
606   Объявляет — const float ThrottleRateDenominator = RemainingBudget > 1.0f ? RemainingBudget : 1.0f;
607   Объявляет — const float MaxThrottleRate = FMath::Min(FMath::CeilToFloat(FMath::Max(1.0f, RemainingWorkUnitsToRun / ThrottleRateDenominator) * 2.0f), (float)Parameters.MaxTickRate);
608   Объявляет — const float ThrottleDenominator = RemainingWorkUnitsToRun > 0.0f ? RemainingWorkUnitsToRun : 1.0f;
611   Цикл — for (SortedComponentIndex = 0; SortedComponentIndex < FullIndexEnd; ++SortedComponentIndex)
613     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
616     Записывает в ComponentData.TickRate значение 1
617     Записывает в ComponentData.DesiredTickRate значение 1
618     Записывает в ComponentData.bInterpolate значение false
622   Объявляет — int32 NumInterpolated = 0;
623   Цикл — for (SortedComponentIndex = FullIndexEnd; SortedComponentIndex < InterpolationIndexEnd; ++SortedComponentIndex)
625     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
627     Объявляет — const float Alpha = (((float)SortedComponentIndex - FullIndexEnd) / WorkUnitsToInterpolate);
628     Записывает в ComponentData.DesiredTickRate значение FMath::Min((int32)FMath::FloorToFloat(FMath::Lerp(2.0f, MaxInterpolationRate, Alpha) + 0.5f), 255)
629     Записывает в ComponentData.bInterpolate значение true
630     Операция — NumInterpolated++
634   Объявляет — int32 NumThrottled = 0;
635   Цикл — for (SortedComponentIndex = InterpolationIndexEnd; SortedComponentIndex < TotalIdealWorkUnits; ++SortedComponentIndex)
637     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
639     Объявляет — const float Alpha = (((float)SortedComponentIndex - InterpolationIndexEnd) / ThrottleDenominator);
640     Записывает в ComponentData.DesiredTickRate значение FMath::Min((int32)FMath::FloorToFloat(FMath::Lerp(2.0f, MaxThrottleRate, Alpha) + 0.5f), 255)
641     Записывает в ComponentData.bInterpolate значение false
642     Операция — NumThrottled++
645   Вызывает BUDGET_CSV_STAT(AnimationBudget, NumInterpolated, NumInterpolated, ECsvCustomStatOp::Set)
646   Вызывает BUDGET_CSV_STAT(AnimationBudget, NumThrottled, RemainingWorkUnitsToRun, ECsvCustomStatOp::Set)
648   Объявляет — const float BudgetPressure = (float)TotalIdealWorkUnits / WorkUnitBudget;
649   Записывает в SmoothedBudgetPressure значение FMath::FInterpTo(SmoothedBudgetPressure, BudgetPressure, InDeltaSeconds, Parameters.BudgetPressureSmoothingSpeed)
651   Объявляет — float BudgetPressureInterpAlpha = FMath::Clamp((SmoothedBudgetPressure - Parameters.BudgetFactorBeforeAggressiveReducedWork) * 0.5f, 0.0f, 1.0f);
652   Объявляет — int32 StateChangeThrottleInFrames = (int32)FMath::Lerp(4.0f, (float)Parameters.StateChangeThrottleInFrames, BudgetPressureInterpAlpha);
654   Вызывает SET_FLOAT_STAT(STAT_AnimationBudgetAllocator_SmoothedBudgetPressure, SmoothedBudgetPressure)
656   Объявляет — const bool bEmergencyReducedWork = (SmoothedBudgetPressure >= Parameters.BudgetPressureBeforeEmergencyReducedWork) && (GAnimationBudgetEmergencyReduceWorkDisabled == 0);
658   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
659     Записывает в bEmergencyReducedWorkActive значение bEmergencyReducedWork
663   Цикл — for (SortedComponentIndex = 0; SortedComponentIndex < TotalIdealWorkUnits; ++SortedComponentIndex)
665     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
668     Если (ComponentData.RootPrerequisite != nullptr)
670       Объявляет — const int32 PrerequisiteHandle = ComponentData.RootPrerequisite->GetAnimationBudgetHandle();
671       Если (PrerequisiteHandle != INDEX_NONE)
673         Объявляет — FAnimBudgetAllocatorComponentData& RootPrerequisiteComponentData = AllComponentData[PrerequisiteHandle];
674         Записывает в RootPrerequisiteComponentData.TickRate значение ComponentData.TickRate = FMath::Min(ComponentData.TickRate, RootPrerequisiteComponentData.TickRate)
675         Записывает в RootPrerequisiteComponentData.DesiredTickRate значение ComponentData.DesiredTickRate = FMath::Min(ComponentData.DesiredTickRate, RootPrerequisiteComponentData.DesiredTickRate)
676         Записывает в RootPrerequisiteComponentData.StateChangeThrottle значение ComponentData.StateChangeThrottle = FMath::Min(ComponentData.StateChangeThrottle, RootPrerequisiteComponentData.StateChangeThrottle)
682   Цикл — for (SortedComponentIndex = 0; SortedComponentIndex < TotalIdealWorkUnits; ++SortedComponentIndex)
684     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
686     Вызывает QueueForTick(ComponentData, StateChangeThrottleInFrames)
690   Перебор — for(int32 DisallowedReducedWorkComponentIndex : DisallowedReducedWorkComponentData)
692     Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[DisallowedReducedWorkComponentIndex];
693     Если (ComponentData.bReducedWork && ComponentData.Component->OnReduceWork().IsBound())
695       Ветка препроцессора — #if WITH_TICK_DEBUG
696         Вызывает UE_LOGF(LogTemp, Warning, "Force-increasing component work (mesh %ls) (actor %llx)", ComponentData.Component->SkeletalMesh ? *ComponentData.Component->SkeletalMesh->GetName() : TEXT("null"), (uint64)ComponentData.Component->GetOwner())
698       Вызывает ComponentData.Component->OnReduceWork().Execute(ComponentData.Component, false)
699       Записывает в ComponentData.bReducedWork значение false
703   Если (--ReducedComponentWorkCounter <= 0)
706     Объявляет — const int32 NumComponentsToSwitch = (int32)FMath::Lerp(1.0f, (float)Parameters.ReducedWorkThrottleMaxPerFrame, BudgetPressureInterpAlpha);
707     Объявляет — int32 ComponentsSwitched = 0;
710     Если (ReducedWorkComponentData.Num() > 0 && SmoothedBudgetPressure < Parameters.BudgetFactorBeforeReducedWork - Parameters.BudgetFactorBeforeReducedWorkEpsilon)
712       Перебор — for(int32 ReducedWorkComponentIndex : ReducedWorkComponentData)
714         Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ReducedWorkComponentIndex];
717         Объявляет — bool bReducedWorkDueToOffscreen = false;
719         Если (GAnimationBudgetMaintainReduceWorkWhenOffScreen)
721           Записывает в bReducedWorkDueToOffscreen значение ComponentData.bReducedWorkDueToOffscreen
722           Если (ComponentData.RootPrerequisite != nullptr)
724             Объявляет — const int32 PrerequisiteHandle = ComponentData.RootPrerequisite->GetAnimationBudgetHandle();
725             Если (PrerequisiteHandle != INDEX_NONE)
727               Объявляет — FAnimBudgetAllocatorComponentData& RootPrerequisiteComponentData = AllComponentData[PrerequisiteHandle];
728               Обновляет bReducedWorkDueToOffscreen операцией |= с RootPrerequisiteComponentData.bReducedWorkDueToOffscreen
733         Если (ComponentData.bReducedWork && !bReducedWorkDueToOffscreen && ComponentData.Component->OnReduceWork().IsBound())
735           Ветка препроцессора — #if WITH_TICK_DEBUG
736             Вызывает UE_LOGF(LogTemp, Warning, "Increasing component work (mesh %ls) (actor %llx)", ComponentData.Component->SkeletalMesh ? *ComponentData.Component->SkeletalMesh->GetName() : TEXT("null"), (uint64)ComponentData.Component->GetOwner())
738           Вызывает ComponentData.Component->OnReduceWork().Execute(ComponentData.Component, false)
739           Записывает в ComponentData.bReducedWork значение false
741           Операция — ComponentsSwitched++
742           Если (ComponentsSwitched >= NumComponentsToSwitch)
744             Выходит из ближайшего цикла или switch — break;
749     Иначе
749       Если (SmoothedBudgetPressure > Parameters.BudgetFactorBeforeReducedWork)
752         Цикл — for (SortedComponentIndex = TotalIdealWorkUnits - 1; SortedComponentIndex >= FullIndexEnd; --SortedComponentIndex)
754           Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[AllSortedComponentData[SortedComponentIndex]];
756           Объявляет — const bool bAllowReducedWork = (ComponentData.bAllowReducedWork || bEmergencyReducedWork) && !ComponentData.bAlwaysTick;
758           Если (bAllowReducedWork && !ComponentData.bReducedWork && ComponentData.Component->OnReduceWork().IsBound())
760             Ветка препроцессора — #if WITH_TICK_DEBUG
761               Вызывает UE_LOGF(LogTemp, Warning, "Reducing component work (mesh %ls) (actor %llx)", ComponentData.Component->SkeletalMesh ? *ComponentData.Component->SkeletalMesh->GetName() : TEXT("null"), (uint64)ComponentData.Component->GetOwner())
763             Вызывает ComponentData.Component->OnReduceWork().Execute(ComponentData.Component, true)
764             Записывает в ComponentData.bReducedWork значение true
766             Операция — ComponentsSwitched++
767             Если (ComponentsSwitched >= NumComponentsToSwitch)
769               Выходит из ближайшего цикла или switch — break;
776     Записывает в ReducedComponentWorkCounter значение (int32)FMath::Lerp((float)Parameters.ReducedWorkThrottleMaxInFrames, (float)Parameters.ReducedWorkThrottleMinInFrames, BudgetPressureInterpAlpha)
780 Ветка препроцессора — #if CSV_PROFILER_STATS
781   Если (AllSortedComponentData.Num() > 0)
783     Перебор — for (int32 ComponentDataIndex : AllSortedComponentData)
785       Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ComponentDataIndex];
786       Обновляет OutAverageTickRate операцией += с (float)ComponentData.TickRate
789     Обновляет OutAverageTickRate операцией /= с (float)AllSortedComponentData.Num()
794 Возвращает NumTicked
```

<a id="sym-592404"></a>

## FAnimationBudgetAllocator::CalculateWorkDistributionAndQueue::__anon779fa3760702

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 434 · function

```
FAnimationBudgetAllocator::CalculateWorkDistributionAndQueue::__anon779fa3760702(FAnimBudgetAllocatorComponentData& InComponentData, int32 InStateChangeThrottleInFrames)
```

Лямбда AST · строки 434–501

```
433 Захват лямбды — [&NumTicked, this]
435 Объявляет — const int32 PrerequisiteHandle = InComponentData.RootPrerequisite != nullptr ? InComponentData.RootPrerequisite->GetAnimationBudgetHandle() : INDEX_NONE;
436 Объявляет — const FAnimBudgetAllocatorComponentData& ComponentDataToCheck = PrerequisiteHandle != INDEX_NONE ? AllComponentData[PrerequisiteHandle] : InComponentData;
440 Объявляет — bool bTickThisFrame = (((GFrameCounter + ComponentDataToCheck.FrameOffset) % ComponentDataToCheck.TickRate) == 0);
442 Если (GAnimationBudgetForceTickWhenComponentExitsOffScreen != 0)
444   Если (InComponentData.bWasOffScreenPrevTick && !bTickThisFrame)
447     Записывает в bTickThisFrame значение true
448     Обновляет InComponentData.FrameOffset операцией += с (InComponentData.TickRate - ((GFrameCounter + InComponentData.FrameOffset) % InComponentData.TickRate))
454 Записывает в InComponentData.SkippedTicks значение bTickThisFrame ? 0 : (InComponentData.SkippedTicks + 1)
457 Объявляет — const int TicksRemaining = InComponentData.TickRate - InComponentData.SkippedTicks;
458 Объявляет — float Alpha = (InComponentData.TickRate > 1) ? FMath::Clamp((1.0f / TicksRemaining), 0.0f, 1.0f) : 1.f;
459 Вызывает InComponentData.Component->SetExternalInterpolationAlpha(Alpha)
461 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
462   Записывает в InComponentData.PrevFrameGameThreadLastCompletionTimeMs значение InComponentData.GameThreadLastCompletionTimeMs
465 Если ((ComponentDataToCheck.bInterpolate && ComponentDataToCheck.bOnScreen) || bTickThisFrame)
467   Записывает в InComponentData.bInterpolate значение ComponentDataToCheck.bInterpolate
470   Записывает в InComponentData.GameThreadLastCompletionTimeMs значение 0.0f
472   Вызывает InComponentData.Component->EnableExternalInterpolation(InComponentData.TickRate > 1 && InComponentData.bInterpolate)
473   Вызывает InComponentData.Component->EnableExternalUpdate(bTickThisFrame)
474   Вызывает InComponentData.Component->EnableExternalEvaluationRateLimiting(InComponentData.TickRate > 1)
475   Объявляет — AActor* MyOwner = InComponentData.Component->GetOwner();
476   Объявляет — const float CustomTimeDialation = MyOwner ? MyOwner->CustomTimeDilation : 1.0f;
477   Вызывает InComponentData.Component->SetExternalDeltaTime(InComponentData.AccumulatedDeltaTime * CustomTimeDialation)
478   Вызывает InComponentData.Component->SetExternalTickRate(InComponentData.TickRate)
480   Записывает в InComponentData.AccumulatedDeltaTime значение bTickThisFrame ? 0.0f : InComponentData.AccumulatedDeltaTime
482   Вызывает TickEnableHelper(InComponentData.Component, true)
485   Если (bTickThisFrame && InComponentData.StateChangeThrottle < 0)
487     Записывает в InComponentData.TickRate значение InComponentData.DesiredTickRate
488     Записывает в InComponentData.StateChangeThrottle значение InStateChangeThrottleInFrames
491   Операция — NumTicked++
493 Иначе
497   Вызывает InComponentData.Component->EnableExternalUpdate(false)
499   Вызывает TickEnableHelper(InComponentData.Component, false)
```

<a id="sym-592405"></a>

## FAnimationBudgetAllocator::OnWorldPreActorTick

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 797 · function

```
void FAnimationBudgetAllocator::OnWorldPreActorTick(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

AST · строки 797–803

```
799 Если (World == InWorld && InLevelTick == LEVELTICK_All)
801   Вызывает Update(InDeltaSeconds)
```

<a id="sym-592406"></a>

## FAnimationBudgetAllocator::Update

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 805 · function

```
void FAnimationBudgetAllocator::Update(float DeltaSeconds)
```

AST с фрагментами · строки 805–1028

```
807 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimationBudgetAllocator_Update)
808 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(AnimationBudgetAllocator)
810 Вызывает CheckAndPropagateUpdateStatusChange()
812 Если (bCurrentlyUpdating)
814   Вызывает check(IsInGameThread())
816   Вызывает AllSortedComponentData.Reset()
817   Вызывает ReducedWorkComponentData.Reset()
818   Вызывает DisallowedReducedWorkComponentData.Reset()
819   Вызывает NonRenderedComponentData.Reset()
821   Ветка препроцессора — #if WITH_TICK_DEBUG
822     Вызывает AllSortedComponentDataDebug.Reset()
825   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
826     Вызывает DisabledTickingComponentDataForDebugDraw.Reset()
827     Вызывает NonRenderedNotSignificantComponentDataForDebugDraw.Reset()
830   Вызывает QueueSortedComponentIndices(DeltaSeconds)
832   Объявляет — float AverageTickRate = 0.0f;
833   Объявляет — const int32 NumTicked = CalculateWorkDistributionAndQueue(DeltaSeconds, AverageTickRate);
836   Вызывает SET_DWORD_STAT(STAT_AnimationBudgetAllocator_NumTickedComponents, NumTicked)
837   Вызывает SET_DWORD_STAT(STAT_AnimationBudgetAllocator_NumRegisteredComponents, AllComponentData.Num())
838   Вызывает BUDGET_CSV_STAT(AnimationBudget, NumTicked, NumTicked, ECsvCustomStatOp::Set)
839   Вызывает BUDGET_CSV_STAT(AnimationBudget, AnimQuality, AllSortedComponentData.Num() > 0 ? (float)NumTicked / (float)AllSortedComponentData.Num() : 0.0f, ECsvCustomStatOp::Set)
840   Вызывает BUDGET_CSV_STAT(AnimationBudget, AverageTickRate, AverageTickRate, ECsvCustomStatOp::Set)
842   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
843     Если (GAnimationBudgetDebugEnabled != 0)
845       Объявляет — TMap<AActor*, TArray<int32>> ActorMap;
846       Перебор — for (int32 ComponentDataIndex : AllSortedComponentData)
848         Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ComponentDataIndex];
849         Объявляет — TArray<int32>& ComponentIndexArray = ActorMap.FindOrAdd(ComponentData.Component->GetOwner());
850         Вызывает ComponentIndexArray.Add(ComponentDataIndex)
853       Если (GAnimationBudgetDebugVerboseActive)
855         Объявляет — const float WorldTime = World->TimeSeconds - 1.0f;
857         Если (GAnimationBudgetDebugVerboseShowNonTicking)
859           Перебор — for (int32 DisabledTickingComponentDataIndex : DisabledTickingComponentDataForDebugDraw)
861             Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[DisabledTickingComponentDataIndex];
862             Объявляет — TArray<int32>& ComponentIndexArray = ActorMap.FindOrAdd(ComponentData.Component->GetOwner());
863             Вызывает ComponentIndexArray.Add(DisabledTickingComponentDataIndex)
866           Перебор — for (int32 NonRenderedComponentDataIndex : NonRenderedNotSignificantComponentDataForDebugDraw)
868             Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[NonRenderedComponentDataIndex];
869             Объявляет — TArray<int32>& ComponentIndexArray = ActorMap.FindOrAdd(ComponentData.Component->GetOwner());
870             Вызывает ComponentIndexArray.Add(NonRenderedComponentDataIndex)
874         Перебор — for(TPair<AActor*, TArray<int32>>& ActorIndicesPair : ActorMap)
876           Вызывает ActorIndicesPair.Value.Sort()
878           Объявляет — FString DebugString;
879           Объявляет — bool bActorOffscreen = false;
881           Перебор — for(int32 ComponentDataIndex : ActorIndicesPair.Value)
883             Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ComponentDataIndex];
885             Если (!ComponentData.bOnScreen)
887               Записывает в bActorOffscreen значение true
891             Объявляет — const bool bTicking = ComponentData.Component->PrimaryComponentTick.IsTickFunctionEnabled();
893             Если ((bTicking && ComponentData.bOnScreen) || GAnimationBudgetDebugVerboseShowNonTicking)
895               Объявляет — FString StatusStr = FString::Printf(TEXT("%s %s %.2f "), ComponentData.Component->bHiddenInGame ? TEXT("HID") : TEXT("NOTHID"), ComponentData.Component->IsVisible() ? TEXT("VIS") : TEXT("NOTVIS"), ComponentData.Component->GetComponentScale().X);
900               Если (!ComponentData.bTickEnabled)
902                 Обновляет StatusStr операцией += с TEXT(" DISABLED ")
904               Иначе
904                 Если (NonRenderedNotSignificantComponentDataForDebugDraw.Contains(ComponentDataIndex))
906                   Обновляет StatusStr операцией += с TEXT(" OFF (NOT SIG) ")
908                 Иначе
908                   Если (!ComponentData.bOnScreen)
910                     Обновляет StatusStr операцией += с TEXT(" OFF (SIG) ")
913               Объявляет — FString TickStr = TEXT("   ");
915               Если (bTicking)
918                 Если (ComponentData.Component->GetLastRenderTime() <= WorldTime)
920                   Выбор ветви — switch (ComponentData.Component->VisibilityBasedAnimTickOption)
922                     Ветка EVisibilityBasedAnimTickOption::AlwaysTickPose
923                     Ветка EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
925                       Записывает в TickStr значение TEXT(" A")
927                       Выходит из ближайшего цикла или switch — break;
929                     Ветка EVisibilityBasedAnimTickOption::OnlyTickMontagesWhenNotRendered
931                       Записывает в TickStr значение TEXT(" M")
933                       Выходит из ближайшего цикла или switch — break;
935                     Ветка EVisibilityBasedAnimTickOption::OnlyTickPoseWhenRendered
937                       Записывает в TickStr значение TEXT(" X")
939                       Выходит из ближайшего цикла или switch — break;
941                     Ветка default
942                       Выходит из ближайшего цикла или switch — break;
945                 Иначе
947                   Записывает в TickStr значение TEXT(" *")
951               Обновляет DebugString операцией += с FString::Printf(TEXT("%s%s%s%.03f %d %s %s%s - T:%.3f E:%.3f A:%.3f\n"), *StatusStr, (GAnimationBudgetDebugShowAddresses) ? *FString::Printf(TEXT("0x%" UPTRINT_x_FMT " "), (UPTRINT)ComponentData.Component) : TEXT(""), (GAnimationBudgetDebugVerboseShowNames) ? *FString::Printf(TEXT("%s%s "), (GAnimationBudgetDebugVerboseShowActorNames) ? *FString::Printf(TEXT("%s - "), *ComponentData.Component->GetOwner()->GetName()) : TEXT(""), *ComponentData.Component->GetName()) : TEXT(""), ComponentData.Significance, ComponentData.TickRate, ComponentData.bInterpolate ? TEXT("I") : TEXT(" "), ComponentData.bReducedWork ? TEXT("Lo") : TEXT("Hi"), *TickStr, ComponentData.GameThreadLastTickTimeMs, ComponentData.PrevFrameGameThreadLastCompletionTimeMs, ComponentData.GameThreadLastTickTimeMs + ComponentData.PrevFrameGameThreadLastCompletionTimeMs)
959           Если (GAnimationBudgetDebugVerboseOnCanvas != 0)
961             Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, FColor::White, DebugString)
963           Иначе
965             Вызывает DrawDebugString(World, FVector::ZeroVector, DebugString, ActorIndicesPair.Key, FColor::White, 0.016f, false)
969         Если (bEmergencyReducedWorkActive)
971           Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, FColor::Red, TEXT("Emergency Reduce Work Enabled"))
974         Если (AllSortedComponentData.Num() > 0)
976           Объявляет — FString Prefix;
977           Если (World->WorldType == EWorldType::PIE && World->GetNetMode() == NM_Client)
979             Записывает в Prefix значение FString::Printf(TEXT("Client %d: "), UE::GetPlayInEditorID())
982           Вызывает GEngine->AddOnScreenDebugMessage(-1, 0.0f, FColor::White, *FString::Printf(TEXT("%s Frame: %d Frame Budget: %.4f"), *Prefix, GFrameNumber, Parameters.BudgetInMs))
985       Иначе
987         Перебор — for (const TPair<AActor*, TArray<int32>>& ActorIndicesPair : ActorMap)
989           Объявляет — FString DebugString;
991           Перебор — for (int32 ComponentDataIndex : ActorIndicesPair.Value)
993             Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ComponentDataIndex];
994             Если (ComponentData.bTickEnabled && ComponentData.bOnScreen)
996               Если (GAnimationBudgetDebugShowAddresses != 0)
998                 Обновляет DebugString операцией += с FString::Printf(TEXT("0x%" UPTRINT_x_FMT " %d %s %s\n"), (UPTRINT)&ComponentData, ComponentData.TickRate, ComponentData.bInterpolate ? TEXT("I") : TEXT(" "), ComponentData.bReducedWork ? TEXT("Lo") : TEXT("Hi"))
1000               Иначе
1002                 Обновляет DebugString операцией += с FString::Printf(TEXT("%.03f %d %s %s\n"), ComponentData.Significance, ComponentData.TickRate, ComponentData.bInterpolate ? TEXT("I") : TEXT(" "), ComponentData.bReducedWork ? TEXT("Lo") : TEXT("Hi"))
1007           Вызывает DrawDebugString(World, FVector::ZeroVector, DebugString, ActorIndicesPair.Key, FColor::White, 0.016f, false)
1011       Вызывает DebugTimes.Add(FVector2D(CurrentDebugTimeDisplay, DebugTotalTime))
1013       Объявляет — float DebugTimeAccumulator = 0.0f;
1014       Объявляет — float DebugTimeNum = 0.0f;
1015       Цикл — for(int32 DebugTimeIndex = DebugTimes.Num() - 1, DebugTimeCount = 0; DebugTimeIndex >= 0 && DebugTimeCount < 20; DebugTimeIndex--, DebugTimeCount++)
1017         Обновляет DebugTimeAccumulator операцией += с DebugTimes[DebugTimeIndex].Y
1018         Обновляет DebugTimeNum операцией += с 1.0f
1020       Вызывает DebugTimesSmoothed.Add(FVector2D(CurrentDebugTimeDisplay, DebugTimeNum > 0.0f ? DebugTimeAccumulator / DebugTimeNum : 0.0f))
1022       Обновляет CurrentDebugTimeDisplay операцией += с 0.016f
1023       Записывает в DebugSmoothedTotalTime значение FMath::Max(FMath::CeilToFloat(DebugTimesSmoothed.Last().Y * 0.5f) / 0.5f, Parameters.BudgetInMs)
1024       Записывает в DebugTotalTime значение 0.0f
```

<a id="sym-592407"></a>

## FAnimationBudgetAllocator::OnHUDPostRender

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1031 · function

```
void FAnimationBudgetAllocator::OnHUDPostRender(AHUD * HUD,UCanvas * Canvas)
```

AST с фрагментами · строки 1031–1126

```
1033 Если (FAnimationBudgetAllocator::bCachedEnabled && bEnabled && GAnimationBudgetDebugEnabled != 0 && GAnimationBudgetDebugDisableGraph == 0)
1035   Если (HUD->GetWorld() == World)
1037     Объявляет — TWeakObjectPtr<UReporterGraph> Graph = Canvas->GetReporterGraph();
1039     Вызывает Graph->SetNumGraphLines(2)
1041     Объявляет — FGraphLine* RawGraphLine = Graph->GetGraphLine(0);
1043     Записывает в RawGraphLine->Color значение FLinearColor::Gray.CopyWithNewOpacity(0.3f)
1044     Записывает в RawGraphLine->LineName значение TEXT("Raw")
1045     Записывает в RawGraphLine->Data значение DebugTimes
1047     Объявляет — FGraphLine* SmoothedGraphLine = Graph->GetGraphLine(1);
1049     Записывает в SmoothedGraphLine->Color значение FLinearColor::White
1050     Записывает в SmoothedGraphLine->LineName значение TEXT("Smoothed")
1051     Записывает в SmoothedGraphLine->Data значение DebugTimesSmoothed
1053     Вызывает Graph->SetNumThresholds(1)
1055     Объявляет — FGraphThreshold* Threshold = Graph->GetThreshold(0);
1056     Записывает в Threshold->Color значение FLinearColor::White
1057     Записывает в Threshold->ThresholdName значение TEXT("Budget")
1058     Записывает в Threshold->Threshold значение Parameters.BudgetInMs
1060     Вызывает Graph->SetNotchesPerAxis(20, 3)
1061     Вызывает Graph->SetAxesMinMax(CurrentDebugTimeDisplay - 10.0f, CurrentDebugTimeDisplay, 0.0f, DebugSmoothedTotalTime * 1.5f)
1062     Вызывает Graph->SetGraphScreenSize(0.1f, 0.9f, 0.1f, 0.3f)
1063     Вызывает Graph->DrawCursorOnGraph(false)
1064     Вызывает Graph->UseTinyFont(true)
1065     Вызывает Graph->SetCursorLocation(CurrentDebugTimeDisplay)
1066     Вызывает Graph->SetStyles(EGraphAxisStyle::Grid, EGraphDataStyle::Lines)
1067     Вызывает Graph->SetLegendPosition(ELegendPosition::Outside)
1068     Вызывает Graph->OffsetDataSets(false)
1069     Вызывает Graph->DrawExtremesOnGraph(false)
1070     Записывает в Graph->bVisible значение true
1071     Вызывает Graph->Draw(Canvas)
1074     Объявляет — TMap<AActor*, TArray<int32>> ActorMap;
1075     Цикл — for (int32 ComponentDataIndex = 0; ComponentDataIndex < AllComponentData.Num(); ++ComponentDataIndex)
1077       Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ComponentDataIndex];
1078       Объявляет — TArray<int32>& ComponentIndexArray = ActorMap.FindOrAdd(ComponentData.Component->GetOwner());
1079       Вызывает ComponentIndexArray.Add(ComponentDataIndex)
1082     Объявляет — float LineOffset = 0.0f;
1084     Перебор — for(TPair<AActor*, TArray<int32>>& ActorIndicesPair : ActorMap)
1087       Вызывает ActorIndicesPair.Value.Sort([this](int32 Index0, int32 Index1) { const FAnimBudgetAllocatorComponentData& ComponentData0 = AllComponentData[Index0]; const FAnimBudgetAllocatorComponentData& ComponentData1 = AllComponentData[Index1]; return ComponentData0.Significance < ComponentData1.Significance; })
1095       Объявляет — FVector Location = ActorIndicesPair.Key->GetActorLocation();
1097       Объявляет — FString DebugString;
1099       Объявляет — float SubLineOffset = 0.0f;
1101       Перебор — for(int32 ComponentDataIndex : ActorIndicesPair.Value)
1103         Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ComponentDataIndex];
1104         Если (ComponentData.bTickEnabled && !ComponentData.bOnScreen)
1106           Если (GAnimationBudgetDebugShowAddresses != 0)
1108             Обновляет DebugString операцией += с FString::Printf(TEXT("0x%" UPTRINT_x_FMT " %d %s %s\n"), (UPTRINT)&ComponentData, ComponentData.TickRate, ComponentData.bInterpolate ? TEXT("I") : TEXT(" "), ComponentData.bReducedWork ? TEXT("Lo") : TEXT("Hi"))
1110           Иначе
1112             Обновляет DebugString операцией += с FString::Printf(TEXT("%.03f %d %s %s\n"), ComponentData.Significance, ComponentData.TickRate, ComponentData.bInterpolate ? TEXT("I") : TEXT(" "), ComponentData.bReducedWork ? TEXT("Lo") : TEXT("Hi"))
1115           Обновляет SubLineOffset операцией += с 15.0f
1119       Вызывает Canvas->DrawText(GEngine->GetSmallFont(), FText::FromString(DebugString), 100.0f, 100.0f + LineOffset)
1121       Обновляет LineOffset операцией += с SubLineOffset
```

<a id="sym-592408"></a>

## FAnimationBudgetAllocator::OnHUDPostRender::__anon779fa3760802

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1088 · function

```
FAnimationBudgetAllocator::OnHUDPostRender::__anon779fa3760802(int32 Index0, int32 Index1)
```

Лямбда AST · строки 1088–1093

```
1087 Захват лямбды — [this]
1089 Объявляет — const FAnimBudgetAllocatorComponentData& ComponentData0 = AllComponentData[Index0];
1090 Объявляет — const FAnimBudgetAllocatorComponentData& ComponentData1 = AllComponentData[Index1];
1092 Возвращает ComponentData0.Significance < ComponentData1.Significance
```

<a id="sym-592409"></a>

## FAnimationBudgetAllocator::RemoveHelper

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1129 · function

```
void FAnimationBudgetAllocator::RemoveHelper(int32 Index,USkeletalMeshComponentBudgeted * InExpectedComponent)
```

AST · строки 1129–1155

```
1133 Если (AllComponentData.IsValidIndex(Index))
1135   Объявляет — USkeletalMeshComponentBudgeted* const CurrentComponent = AllComponentData[Index].Component;
1136   Если (CurrentComponent == InExpectedComponent)
1138     Если (CurrentComponent != nullptr)
1140       Вызывает CurrentComponent->SetAnimationBudgetHandle(INDEX_NONE)
1143     Вызывает AllComponentData.RemoveAtSwap(Index, EAllowShrinking::No)
1146     Если (AllComponentData.IsValidIndex(Index))
1148       Если (USkeletalMeshComponentBudgeted* SwappedComponent = AllComponentData[Index].Component)
1150         Вызывает SwappedComponent->SetAnimationBudgetHandle(Index)
```

<a id="sym-592410"></a>

## FindRootPrerequisiteRecursive

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1157 · function

```
USkeletalMeshComponentBudgeted * FindRootPrerequisiteRecursive(USkeletalMeshComponentBudgeted * InComponent,TArray<USkeletalMeshComponentBudgeted * > & InVisitedComponents)
```

AST · строки 1157–1175

```
1159 Вызывает InVisitedComponents.Add(InComponent)
1161 Объявляет — USkeletalMeshComponentBudgeted* Root = InComponent;
1163 Перебор — for(FTickPrerequisite& TickPrerequisite : InComponent->PrimaryComponentTick.GetPrerequisites())
1165   Если (USkeletalMeshComponentBudgeted* PrerequisiteObject = Cast<USkeletalMeshComponentBudgeted>(TickPrerequisite.PrerequisiteObject.Get()))
1167     Если (!InVisitedComponents.Contains(PrerequisiteObject))
1169       Записывает в Root значение FindRootPrerequisiteRecursive(PrerequisiteObject, InVisitedComponents)
1174 Возвращает Root
```

<a id="sym-592411"></a>

## FindRootPrerequisite

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1177 · function

```
USkeletalMeshComponentBudgeted * FindRootPrerequisite(USkeletalMeshComponentBudgeted * InComponent)
```

AST · строки 1177–1185

```
1179 Вызывает check(IsInGameThread())
1181 Объявляет — static TArray<USkeletalMeshComponentBudgeted*> VisitedComponents;
1182 Вызывает VisitedComponents.Reset()
1184 Возвращает FindRootPrerequisiteRecursive(InComponent, VisitedComponents)
```

<a id="sym-592412"></a>

## FAnimationBudgetAllocator::RegisterComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1187 · function

```
void FAnimationBudgetAllocator::RegisterComponent(USkeletalMeshComponentBudgeted * InComponent)
```

AST · строки 1187–1216

```
1189 Вызывает checkSlow(World == InComponent->GetWorld())
1191 Объявляет — const bool bIsCurrentlyEnabled = FAnimationBudgetAllocator::bCachedEnabled && bEnabled;
1193 Если (bIsCurrentlyEnabled)
1195   Записывает в InComponent->bEnableUpdateRateOptimizations значение false
1196   Вызывает InComponent->EnableExternalTickRateControl(true)
1199 Если (InComponent->GetAnimationBudgetHandle() == INDEX_NONE)
1201   Вызывает InComponent->SetAnimationBudgetHandle(AllComponentData.Num())
1204   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData.Emplace_GetRef(InComponent, Parameters.InitialEstimatedWorkUnitTimeMs, Parameters.StateChangeThrottleInFrames);
1205   Объявляет — USkeletalMeshComponentBudgeted* RootPrerequisite = FindRootPrerequisite(InComponent);
1206   Записывает в ComponentData.RootPrerequisite значение (RootPrerequisite != nullptr && RootPrerequisite != InComponent) ? RootPrerequisite : nullptr
1207   Записывает в ComponentData.FrameOffset значение CurrentFrameOffset++
1208   Записывает в ComponentData.bAutoCalculateSignificance значение InComponent->GetAutoCalculateSignificance()
1210   Вызывает InComponent->SetAnimationBudgetAllocator(this)
1212 Иначе
1214   Вызывает UpdateComponentTickPrerequsites(InComponent)
```

<a id="sym-592413"></a>

## FAnimationBudgetAllocator::UnregisterComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1218 · function

```
void FAnimationBudgetAllocator::UnregisterComponent(USkeletalMeshComponentBudgeted * InComponent)
```

AST · строки 1218–1233

```
1220 Вызывает checkSlow(World == InComponent->GetWorld())
1222 Объявляет — int32 ManagerHandle = InComponent->GetAnimationBudgetHandle();
1223 Если (ManagerHandle != INDEX_NONE)
1225   Вызывает RemoveHelper(ManagerHandle, InComponent)
1227   Записывает в InComponent->bEnableUpdateRateOptimizations значение true
1228   Вызывает InComponent->EnableExternalTickRateControl(false)
1229   Вызывает InComponent->SetAnimationBudgetAllocator(nullptr)
1231   Вызывает TickEnableHelper(InComponent, true)
```

<a id="sym-592414"></a>

## FAnimationBudgetAllocator::UnregisterAllComponents

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1235 · function

```
void FAnimationBudgetAllocator::UnregisterAllComponents()
```

AST · строки 1235–1245

```
1237 Цикл — for (int32 DataIndex = AllComponentData.Num() - 1; DataIndex >= 0; --DataIndex)
1239   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[DataIndex];
1240   Если (IsValid(ComponentData.Component))
1242     Вызывает UnregisterComponent(ComponentData.Component)
```

<a id="sym-592415"></a>

## FAnimationBudgetAllocator::UpdateComponentTickPrerequsites

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1247 · function

```
void FAnimationBudgetAllocator::UpdateComponentTickPrerequsites(USkeletalMeshComponentBudgeted * InComponent)
```

AST · строки 1247–1258

```
1249 Вызывает checkSlow(World == InComponent->GetWorld())
1251 Объявляет — int32 ManagerHandle = InComponent->GetAnimationBudgetHandle();
1252 Если (ManagerHandle != INDEX_NONE)
1254   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ManagerHandle];
1255   Объявляет — USkeletalMeshComponentBudgeted* RootPrerequisite = FindRootPrerequisite(InComponent);
1256   Записывает в ComponentData.RootPrerequisite значение (RootPrerequisite != nullptr && RootPrerequisite != InComponent) ? RootPrerequisite : nullptr
```

<a id="sym-592416"></a>

## FAnimationBudgetAllocator::AddReferencedObjects

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1260 · function

```
void FAnimationBudgetAllocator::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1260–1269

```
1262 Вызывает Collector.AddReferencedObject(World)
1264 Перебор — for (FAnimBudgetAllocatorComponentData& ComponentData : AllComponentData)
1266   Вызывает Collector.AddReferencedObject(ComponentData.Component)
1267   Вызывает Collector.AddReferencedObject(ComponentData.RootPrerequisite)
```

<a id="sym-592417"></a>

## FAnimationBudgetAllocator::RemoveDeadComponents

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1271 · function

```
void FAnimationBudgetAllocator::RemoveDeadComponents()
```

AST · строки 1271–1280

```
1273 Цикл — for (int32 DataIndex = AllComponentData.Num() - 1; DataIndex >= 0; --DataIndex)
1275   Если (!IsValid(AllComponentData[DataIndex].Component))
1277     Вызывает RemoveHelper(DataIndex, nullptr)
```

<a id="sym-592418"></a>

## FAnimationBudgetAllocator::HandleGarbageCollectStarted

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1282 · function

```
void FAnimationBudgetAllocator::HandleGarbageCollectStarted()
```

Передаёт управление RemoveDeadComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1282–1285

```
1284 Вызывает RemoveDeadComponents()
```

<a id="sym-592419"></a>

## FAnimationBudgetAllocator::HandlePostGarbageCollect

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1287 · function

```
void FAnimationBudgetAllocator::HandlePostGarbageCollect()
```

Передаёт управление RemoveDeadComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1287–1290

```
1289 Вызывает RemoveDeadComponents()
```

<a id="sym-592420"></a>

## FAnimationBudgetAllocator::SetGameThreadLastTickTimeMs

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1292 · function

```
void FAnimationBudgetAllocator::SetGameThreadLastTickTimeMs(int32 InManagerHandle,float InGameThreadLastTickTimeMs)
```

AST · строки 1292–1302

```
1294 Если (InManagerHandle != INDEX_NONE)
1296   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[InManagerHandle];
1297   Записывает в ComponentData.GameThreadLastTickTimeMs значение InGameThreadLastTickTimeMs
1298   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1299     Обновляет DebugTotalTime операцией += с InGameThreadLastTickTimeMs
```

<a id="sym-592421"></a>

## FAnimationBudgetAllocator::SetGameThreadLastCompletionTimeMs

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1304 · function

```
void FAnimationBudgetAllocator::SetGameThreadLastCompletionTimeMs(int32 InManagerHandle,float InGameThreadLastCompletionTimeMs)
```

AST · строки 1304–1314

```
1306 Если (InManagerHandle != INDEX_NONE)
1308   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[InManagerHandle];
1309   Записывает в ComponentData.GameThreadLastCompletionTimeMs значение InGameThreadLastCompletionTimeMs
1310   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1311     Обновляет DebugTotalTime операцией += с InGameThreadLastCompletionTimeMs
```

<a id="sym-592422"></a>

## FAnimationBudgetAllocator::SetIsRunningReducedWork

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1316 · function

```
void FAnimationBudgetAllocator::SetIsRunningReducedWork(USkeletalMeshComponentBudgeted * InComponent,bool bInReducedWork)
```

AST · строки 1316–1326

```
1318 Вызывает checkSlow(World == InComponent->GetWorld())
1320 Объявляет — int32 ManagerHandle = InComponent->GetAnimationBudgetHandle();
1321 Если (ManagerHandle != INDEX_NONE)
1323   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ManagerHandle];
1324   Записывает в ComponentData.bReducedWork значение bInReducedWork
```

<a id="sym-592423"></a>

## FAnimationBudgetAllocator::SetEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1328 · function

```
void FAnimationBudgetAllocator::SetEnabled(bool bInEnabled)
```

AST · строки 1328–1332

```
1330 Записывает в bEnabled значение bInEnabled
1331 Вызывает CheckAndPropagateUpdateStatusChange()
```

<a id="sym-592424"></a>

## FAnimationBudgetAllocator::GetEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1334 · function

```
bool FAnimationBudgetAllocator::GetEnabled() const
```

AST · строки 1334–1337

```
1336 Возвращает bEnabled
```

<a id="sym-592425"></a>

## FAnimationBudgetAllocator::SetParameters

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1339 · function

```
void FAnimationBudgetAllocator::SetParameters(const FAnimationBudgetAllocatorParameters & InParameters)
```

Выполняет присваивание Parameters из InParameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1339–1342

```
1341 Записывает в Parameters значение InParameters
```

<a id="sym-592426"></a>

## FAnimationBudgetAllocator::ForceNextTickThisFrame

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1344 · function

```
void FAnimationBudgetAllocator::ForceNextTickThisFrame(USkeletalMeshComponentBudgeted * InComponent)
```

AST · строки 1344–1356

```
1346 Вызывает checkSlow(World == InComponent->GetWorld())
1348 Объявляет — int32 ManagerHandle = InComponent->GetAnimationBudgetHandle();
1349 Если (ManagerHandle != INDEX_NONE)
1351   Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[ManagerHandle];
1354   Обновляет ComponentData.FrameOffset операцией += с (ComponentData.TickRate - ((GFrameCounter + ComponentData.FrameOffset) % ComponentData.TickRate))
```

<a id="sym-592427"></a>

## FAnimationBudgetAllocator::AddExternalAnimationTimeSpentThisFrame

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1358 · function

```
void FAnimationBudgetAllocator::AddExternalAnimationTimeSpentThisFrame(float TimeSpent)
```

AST · строки 1358–1361

```
1360 Обновляет ExternalAnimationTimeSpent операцией += с TimeSpent
```

<a id="sym-592428"></a>

## FAnimationBudgetAllocator::CheckAndPropagateUpdateStatusChange

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1363 · function

```
void FAnimationBudgetAllocator::CheckAndPropagateUpdateStatusChange()
```

AST · строки 1363–1400

```
1365 Записывает в FAnimationBudgetAllocator::bCachedEnabled значение GAnimationBudgetEnabled == 1
1366 Объявляет — const bool bUpdatingThisTick = FAnimationBudgetAllocator::bCachedEnabled && bEnabled;
1368 Если (bUpdatingThisTick != bCurrentlyUpdating)
1370   Если (bUpdatingThisTick)
1372     Цикл — for (int32 DataIndex = 0; DataIndex < AllComponentData.Num(); ++DataIndex)
1374       Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[DataIndex];
1375       Если (ComponentData.Component != nullptr)
1377         Записывает в ComponentData.Component->bEnableUpdateRateOptimizations значение false
1378         Вызывает ComponentData.Component->EnableExternalTickRateControl(true)
1382   Иначе
1384     Цикл — for (int32 DataIndex = 0; DataIndex < AllComponentData.Num(); ++DataIndex)
1386       Объявляет — FAnimBudgetAllocatorComponentData& ComponentData = AllComponentData[DataIndex];
1387       Если (ComponentData.Component != nullptr)
1389         Записывает в ComponentData.Component->bEnableUpdateRateOptimizations значение true
1390         Вызывает ComponentData.Component->EnableExternalTickRateControl(false)
1393         Вызывает TickEnableHelper(ComponentData.Component, true)
1399 Записывает в bCurrentlyUpdating значение bUpdatingThisTick
```

<a id="sym-592429"></a>

## FAnimationBudgetAllocator::SetParametersFromCVars

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1402 · function

```
void FAnimationBudgetAllocator::SetParametersFromCVars()
```

Выполняет присваивание Parameters из GBudgetParameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1402–1405

```
1404 Записывает в Parameters значение GBudgetParameters
```

<a id="sym-592430"></a>

## FAnimationBudgetAllocator::RegisterComponentDeferred

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1407 · function

```
void FAnimationBudgetAllocator::RegisterComponentDeferred(USkeletalMeshComponentBudgeted * InComponent)
```

Передаёт управление DeferredRegistrations.Add с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1407–1410

```
1409 Вызывает DeferredRegistrations.Add(InComponent)
```

<a id="sym-592431"></a>

## FAnimationBudgetAllocator::HandleWorldBeginPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.cpp, строка 1412 · function

```
void FAnimationBudgetAllocator::HandleWorldBeginPlay()
```

AST · строки 1412–1426

```
1415 Записывает в FAnimationBudgetAllocator::bCachedEnabled значение GAnimationBudgetEnabled == 1
1417 Записывает в bHasBegunPlay значение true
1420 Перебор — for(USkeletalMeshComponentBudgeted* Component : DeferredRegistrations)
1422   Вызывает RegisterComponent(Component)
1425 Вызывает DeferredRegistrations.Empty()
```

<a id="sym-592432"></a>

## FAnimBudgetAllocatorComponentData::FAnimBudgetAllocatorComponentData

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 37 · function

```
FAnimBudgetAllocatorComponentData::FAnimBudgetAllocatorComponentData()
```

AST · строки 37–63

```
38 Инициализирует — : Component(nullptr) , RootPrerequisite(nullptr) , Significance(0.0f) , AccumulatedDeltaTime(0.0f) , GameThreadLastTickTimeMs(0.0f) , GameThreadLastCompletionTimeMs(0.0f) #if ENABLE_DRAW_DEBUG , PrevFrameGameThreadLastCompletionTimeMs(0.0f) #endif , FrameOffset(0) , DesiredTickRate(0) , TickRate(0) , SkippedTicks(0) , StateChangeThrottle(0) , bTickEnabled(false) , bAlwaysTick(false) , bTickEvenIfNotRendered(false) , bInterpolate(false) , bReducedWork(false) , bReducedWorkDueToOffscreen(false) , bAllowReducedWork(false) , bAutoCalculateSignificance(false) , bOnScreen(false) , bWasOffScreenPrevTick(false) , bNeverThrottle(true)
63 Пустое тело функции.
```

<a id="sym-592433"></a>

## FAnimBudgetAllocatorComponentData::FAnimBudgetAllocatorComponentData

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 65 · prototype

```
FAnimBudgetAllocatorComponentData::FAnimBudgetAllocatorComponentData(USkeletalMeshComponentBudgeted * InComponent,float InGameThreadLastTickTimeMs,int32 InStateChangeThrottle)
```

[Разбор связанной реализации](symbols-0593.md#sym-592388)

<a id="sym-592434"></a>

## FAnimBudgetAllocatorComponentData::operator ==

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 67 · function

```
bool FAnimBudgetAllocatorComponentData::operator ==(const FAnimBudgetAllocatorComponentData & InOther) const
```

Результат определяет оператор == для левого операнда Component и правого операнда InOther.Component.

AST · строки 67–70

```
69 Возвращает Component == InOther.Component
```

<a id="sym-592435"></a>

## FAnimationBudgetAllocator::FAnimationBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 148 · prototype

```
UE_API FAnimationBudgetAllocator::FAnimationBudgetAllocator(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0593.md#sym-592389)

<a id="sym-592436"></a>

## FAnimationBudgetAllocator::~FAnimationBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 149 · prototype

```
UE_API FAnimationBudgetAllocator::~FAnimationBudgetAllocator()
```

[Разбор связанной реализации](symbols-0593.md#sym-592390)

<a id="sym-592437"></a>

## FAnimationBudgetAllocator::RegisterComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 152 · prototype

```
UE_API void FAnimationBudgetAllocator::RegisterComponent(USkeletalMeshComponentBudgeted * InComponent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592412)

Комментарий исходника

```
IAnimationBudgetAllocator interface
```

<a id="sym-592438"></a>

## FAnimationBudgetAllocator::UnregisterComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 153 · prototype

```
UE_API void FAnimationBudgetAllocator::UnregisterComponent(USkeletalMeshComponentBudgeted * InComponent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592413)

<a id="sym-592439"></a>

## FAnimationBudgetAllocator::UnregisterAllComponents

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 154 · prototype

```
UE_API void FAnimationBudgetAllocator::UnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0593.md#sym-592414)

<a id="sym-592440"></a>

## FAnimationBudgetAllocator::UpdateComponentTickPrerequsites

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 155 · prototype

```
UE_API void FAnimationBudgetAllocator::UpdateComponentTickPrerequsites(USkeletalMeshComponentBudgeted * InComponent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592415)

<a id="sym-592441"></a>

## FAnimationBudgetAllocator::SetComponentSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 156 · prototype

```
UE_API void FAnimationBudgetAllocator::SetComponentSignificance(USkeletalMeshComponentBudgeted * Component,float Significance,bool bNeverSkip=false,bool bTickEvenIfNotRendered=false,bool bAllowReducedWork=true,bool bForceInterpolate=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592394)

<a id="sym-592442"></a>

## FAnimationBudgetAllocator::SetComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 157 · prototype

```
UE_API void FAnimationBudgetAllocator::SetComponentTickEnabled(USkeletalMeshComponentBudgeted * Component,bool bShouldTick)
```

[Разбор связанной реализации](symbols-0593.md#sym-592392)

<a id="sym-592443"></a>

## FAnimationBudgetAllocator::IsComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 158 · prototype

```
UE_API bool FAnimationBudgetAllocator::IsComponentTickEnabled(USkeletalMeshComponentBudgeted * Component) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592393)

<a id="sym-592444"></a>

## FAnimationBudgetAllocator::SetGameThreadLastTickTimeMs

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 159 · prototype

```
UE_API void FAnimationBudgetAllocator::SetGameThreadLastTickTimeMs(int32 InManagerHandle,float InGameThreadLastTickTimeMs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592420)

<a id="sym-592445"></a>

## FAnimationBudgetAllocator::SetGameThreadLastCompletionTimeMs

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 160 · prototype

```
UE_API void FAnimationBudgetAllocator::SetGameThreadLastCompletionTimeMs(int32 InManagerHandle,float InGameThreadLastCompletionTimeMs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592421)

<a id="sym-592446"></a>

## FAnimationBudgetAllocator::SetIsRunningReducedWork

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 161 · prototype

```
UE_API void FAnimationBudgetAllocator::SetIsRunningReducedWork(USkeletalMeshComponentBudgeted * Component,bool bInReducedWork)
```

[Разбор связанной реализации](symbols-0593.md#sym-592422)

<a id="sym-592447"></a>

## FAnimationBudgetAllocator::Update

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 162 · prototype

```
UE_API void FAnimationBudgetAllocator::Update(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0593.md#sym-592406)

<a id="sym-592448"></a>

## FAnimationBudgetAllocator::SetEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 163 · prototype

```
UE_API void FAnimationBudgetAllocator::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0593.md#sym-592423)

<a id="sym-592449"></a>

## FAnimationBudgetAllocator::GetEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 164 · prototype

```
UE_API bool FAnimationBudgetAllocator::GetEnabled() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592424)

<a id="sym-592450"></a>

## FAnimationBudgetAllocator::SetParameters

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 165 · prototype

```
UE_API void FAnimationBudgetAllocator::SetParameters(const FAnimationBudgetAllocatorParameters & InParameters)
```

[Разбор связанной реализации](symbols-0593.md#sym-592425)

<a id="sym-592451"></a>

## FAnimationBudgetAllocator::ForceNextTickThisFrame

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 166 · prototype

```
UE_API void FAnimationBudgetAllocator::ForceNextTickThisFrame(USkeletalMeshComponentBudgeted * Component)
```

[Разбор связанной реализации](symbols-0593.md#sym-592426)

<a id="sym-592452"></a>

## FAnimationBudgetAllocator::AddExternalAnimationTimeSpentThisFrame

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 167 · prototype

```
UE_API void FAnimationBudgetAllocator::AddExternalAnimationTimeSpentThisFrame(float TimeSpent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592427)

<a id="sym-592453"></a>

## FAnimationBudgetAllocator::AddReferencedObjects

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 170 · prototype

```
UE_API void FAnimationBudgetAllocator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0593.md#sym-592416)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-592454"></a>

## FAnimationBudgetAllocator::GetReferencerName

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 171 · function

```
FString FAnimationBudgetAllocator::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAnimationBudgetAllocator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает TEXT("FAnimationBudgetAllocator")
```

<a id="sym-592455"></a>

## FAnimationBudgetAllocator::RegisterComponentDeferred

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 177 · prototype

```
UE_API void FAnimationBudgetAllocator::RegisterComponentDeferred(USkeletalMeshComponentBudgeted * InComponent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592430)

Комментарий исходника

```
Registers a component for deferred registration (post begin play)
```

<a id="sym-592456"></a>

## FAnimationBudgetAllocator::HasBegunPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 180 · function

```
bool FAnimationBudgetAllocator::HasBegunPlay() const
```

AST · строки 180–180

```
180 Возвращает bHasBegunPlay
```

<a id="sym-592457"></a>

## FAnimationBudgetAllocator::OnWorldPreActorTick

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 184 · prototype

```
UE_API void FAnimationBudgetAllocator::OnWorldPreActorTick(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0593.md#sym-592405)

Комментарий исходника

```
We tick before all actors in the world using this delegate
```

<a id="sym-592458"></a>

## FAnimationBudgetAllocator::RemoveDeadComponents

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 187 · prototype

```
UE_API void FAnimationBudgetAllocator::RemoveDeadComponents()
```

[Разбор связанной реализации](symbols-0593.md#sym-592417)

Комментарий исходника

```
Remove dead components backwards, readjusting indices
```

<a id="sym-592459"></a>

## FAnimationBudgetAllocator::HandleGarbageCollectStarted

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 190 · prototype

```
UE_API void FAnimationBudgetAllocator::HandleGarbageCollectStarted()
```

[Разбор связанной реализации](symbols-0593.md#sym-592418)

Комментарий исходника

```
Clean up dead components at the start of GC, but before Lock.
```

<a id="sym-592460"></a>

## FAnimationBudgetAllocator::HandlePostGarbageCollect

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 193 · prototype

```
UE_API void FAnimationBudgetAllocator::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-0593.md#sym-592419)

Комментарий исходника

```
Clean up dead components post GC
```

<a id="sym-592461"></a>

## FAnimationBudgetAllocator::HandleWorldBeginPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 196 · prototype

```
UE_API void FAnimationBudgetAllocator::HandleWorldBeginPlay()
```

[Разбор связанной реализации](symbols-0593.md#sym-592431)

Комментарий исходника

```
Handle when a world begins play
```

<a id="sym-592462"></a>

## FAnimationBudgetAllocator::QueueSortedComponentIndices

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 199 · prototype

```
UE_API void FAnimationBudgetAllocator::QueueSortedComponentIndices(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0593.md#sym-592396)

Комментарий исходника

```
First pass of the Update(). Queues component indices that want to tick into AllSortedComponentData.
```

<a id="sym-592463"></a>

## FAnimationBudgetAllocator::CalculateWorkDistributionAndQueue

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 205 · prototype

```
UE_API int32 FAnimationBudgetAllocator::CalculateWorkDistributionAndQueue(float InDeltaSeconds,float & OutAverageTickRate)
```

[Разбор связанной реализации](symbols-0593.md#sym-592403)

Комментарий исходника

```
Second pass of the Update(). Looks at average time taken per unit of work (i.e. a component tick & completion task) and
determines appropriate tick rates to suit the requested time budget.
```

<a id="sym-592464"></a>

## FAnimationBudgetAllocator::RemoveHelper

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 208 · prototype

```
UE_API void FAnimationBudgetAllocator::RemoveHelper(int32 Index,USkeletalMeshComponentBudgeted * InExpectedComponent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592409)

Комментарий исходника

```
Helper function for keeping handle indices in sync
```

<a id="sym-592465"></a>

## FAnimationBudgetAllocator::TickEnableHelper

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 211 · prototype

```
UE_API void FAnimationBudgetAllocator::TickEnableHelper(USkeletalMeshComponent * InComponent,bool bInEnable)
```

[Разбор связанной реализации](symbols-0593.md#sym-592395)

Комментарий исходника

```
Helper function to enable/disable ticks
```

<a id="sym-592466"></a>

## FAnimationBudgetAllocator::SetParametersFromCVars

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 214 · prototype

```
UE_API void FAnimationBudgetAllocator::SetParametersFromCVars()
```

[Разбор связанной реализации](symbols-0593.md#sym-592429)

Комментарий исходника

```
Initializes internal parameters from CVars.
```

<a id="sym-592467"></a>

## FAnimationBudgetAllocator::CheckAndPropagateUpdateStatusChange

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 217 · prototype

```
UE_API void FAnimationBudgetAllocator::CheckAndPropagateUpdateStatusChange()
```

[Разбор связанной реализации](symbols-0593.md#sym-592428)

Комментарий исходника

```
check for change in update status and set component external tick states to match
```

<a id="sym-592468"></a>

## FAnimationBudgetAllocator::OnHUDPostRender

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocator.h, строка 221 · prototype

```
UE_API void FAnimationBudgetAllocator::OnHUDPostRender(AHUD * HUD,UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0593.md#sym-592407)

Комментарий исходника

```
Debug support function
```

<a id="sym-592469"></a>

## __anon783864350102

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 161 · function

```
__anon783864350102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Записывает в GAnimationBudgetDebugForceRate значение FMath::Max(GAnimationBudgetDebugForceRate, 1)
```

<a id="sym-592470"></a>

## __anon783864350202

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 201 · function

```
__anon783864350202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — []
202 Записывает в GBudgetParameters.BudgetInMs значение FMath::Max(GBudgetParameters.BudgetInMs, 0.1f)
203 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592471"></a>

## __anon783864350302

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 214 · function

```
__anon783864350302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 214–217

```
213 Захват лямбды — []
215 Записывает в GBudgetParameters.MinQuality значение FMath::Clamp(GBudgetParameters.MinQuality, 0.0f, 1.0f)
216 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592472"></a>

## __anon783864350402

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 226 · function

```
__anon783864350402(IConsoleVariable* InVariable)
```

Лямбда AST · строки 226–229

```
225 Захват лямбды — []
227 Записывает в GBudgetParameters.MaxTickRate значение FMath::Max(GBudgetParameters.MaxTickRate, 1)
228 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592473"></a>

## __anon783864350502

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 238 · function

```
__anon783864350502(IConsoleVariable* InVariable)
```

Лямбда AST · строки 238–241

```
237 Захват лямбды — []
239 Записывает в GBudgetParameters.WorkUnitSmoothingSpeed значение FMath::Max(GBudgetParameters.WorkUnitSmoothingSpeed, 0.1f)
240 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592474"></a>

## __anon783864350602

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 250 · function

```
__anon783864350602(IConsoleVariable* InVariable)
```

Лямбда AST · строки 250–253

```
249 Захват лямбды — []
251 Записывает в GBudgetParameters.AlwaysTickFalloffAggression значение FMath::Clamp(GBudgetParameters.AlwaysTickFalloffAggression, 0.1f, 0.9f)
252 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592475"></a>

## __anon783864350702

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 264 · function

```
__anon783864350702(IConsoleVariable* InVariable)
```

Лямбда AST · строки 264–267

```
263 Захват лямбды — []
265 Записывает в GBudgetParameters.InterpolationFalloffAggression значение FMath::Clamp(GBudgetParameters.InterpolationFalloffAggression, 0.1f, 0.9f)
266 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592476"></a>

## __anon783864350802

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 276 · function

```
__anon783864350802(IConsoleVariable* InVariable)
```

Лямбда AST · строки 276–279

```
275 Захват лямбды — []
277 Записывает в GBudgetParameters.InterpolationMaxRate значение FMath::Max(GBudgetParameters.InterpolationMaxRate, 2)
278 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592477"></a>

## __anon783864350902

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 288 · function

```
__anon783864350902(IConsoleVariable* InVariable)
```

Лямбда AST · строки 288–291

```
287 Захват лямбды — []
289 Записывает в GBudgetParameters.MaxInterpolatedComponents значение FMath::Max(GBudgetParameters.MaxInterpolatedComponents, 0)
290 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592478"></a>

## __anon783864350a02

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 300 · function

```
__anon783864350a02(IConsoleVariable* InVariable)
```

Лямбда AST · строки 300–303

```
299 Захват лямбды — []
301 Записывает в GBudgetParameters.InterpolationTickMultiplier значение FMath::Clamp(GBudgetParameters.InterpolationTickMultiplier, 0.1f, 0.9f)
302 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592479"></a>

## __anon783864350b02

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 313 · function

```
__anon783864350b02(IConsoleVariable* InVariable)
```

Лямбда AST · строки 313–316

```
312 Захват лямбды — []
314 Записывает в GBudgetParameters.InitialEstimatedWorkUnitTimeMs значение FMath::Max(GBudgetParameters.InitialEstimatedWorkUnitTimeMs, KINDA_SMALL_NUMBER)
315 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592480"></a>

## __anon783864350c02

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 325 · function

```
__anon783864350c02(IConsoleVariable* InVariable)
```

Лямбда AST · строки 325–328

```
324 Захват лямбды — []
326 Записывает в GBudgetParameters.MaxTickedOffsreenComponents значение FMath::Max(GBudgetParameters.MaxTickedOffsreenComponents, 1)
327 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592481"></a>

## __anon783864350d02

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 337 · function

```
__anon783864350d02(IConsoleVariable* InVariable)
```

Лямбда AST · строки 337–340

```
336 Захват лямбды — []
338 Записывает в GBudgetParameters.StateChangeThrottleInFrames значение FMath::Clamp(GBudgetParameters.StateChangeThrottleInFrames, 1, 128)
339 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592482"></a>

## __anon783864350e02

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 350 · function

```
__anon783864350e02(IConsoleVariable* InVariable)
```

Лямбда AST · строки 350–353

```
349 Захват лямбды — []
351 Записывает в GBudgetParameters.BudgetFactorBeforeReducedWork значение FMath::Max(GBudgetParameters.BudgetFactorBeforeReducedWork, 1.0f)
352 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592483"></a>

## __anon783864350f02

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 362 · function

```
__anon783864350f02(IConsoleVariable* InVariable)
```

Лямбда AST · строки 362–365

```
361 Захват лямбды — []
363 Записывает в GBudgetParameters.BudgetFactorBeforeReducedWorkEpsilon значение FMath::Max(GBudgetParameters.BudgetFactorBeforeReducedWorkEpsilon, 0.0f)
364 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592484"></a>

## __anon783864351002

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 374 · function

```
__anon783864351002(IConsoleVariable* InVariable)
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — []
375 Записывает в GBudgetParameters.BudgetPressureSmoothingSpeed значение FMath::Max(GBudgetParameters.BudgetPressureSmoothingSpeed, KINDA_SMALL_NUMBER)
376 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592485"></a>

## __anon783864351102

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 386 · function

```
__anon783864351102(IConsoleVariable* InVariable)
```

Лямбда AST · строки 386–389

```
385 Захват лямбды — []
387 Записывает в GBudgetParameters.ReducedWorkThrottleMinInFrames значение FMath::Clamp(GBudgetParameters.ReducedWorkThrottleMinInFrames, 1, 255)
388 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592486"></a>

## __anon783864351202

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 398 · function

```
__anon783864351202(IConsoleVariable* InVariable)
```

Лямбда AST · строки 398–401

```
397 Захват лямбды — []
399 Записывает в GBudgetParameters.ReducedWorkThrottleMaxInFrames значение FMath::Clamp(GBudgetParameters.ReducedWorkThrottleMaxInFrames, 1, 255)
400 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592487"></a>

## __anon783864351302

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 410 · function

```
__anon783864351302(IConsoleVariable* InVariable)
```

Лямбда AST · строки 410–413

```
409 Захват лямбды — []
411 Записывает в GBudgetParameters.BudgetFactorBeforeAggressiveReducedWork значение FMath::Max(GBudgetParameters.BudgetFactorBeforeAggressiveReducedWork, 1.0f)
412 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592488"></a>

## __anon783864351402

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 422 · function

```
__anon783864351402(IConsoleVariable* InVariable)
```

Лямбда AST · строки 422–425

```
421 Захват лямбды — []
423 Записывает в GBudgetParameters.ReducedWorkThrottleMaxPerFrame значение FMath::Clamp(GBudgetParameters.ReducedWorkThrottleMaxPerFrame, 1, 255)
424 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592489"></a>

## __anon783864351502

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 434 · function

```
__anon783864351502(IConsoleVariable* InVariable)
```

Лямбда AST · строки 434–437

```
433 Захват лямбды — []
435 Записывает в GBudgetParameters.BudgetPressureBeforeEmergencyReducedWork значение FMath::Max(GBudgetParameters.BudgetPressureBeforeEmergencyReducedWork, 0.0f)
436 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592490"></a>

## __anon783864351602

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorCVars.cpp, строка 446 · function

```
__anon783864351602(IConsoleVariable* InVariable)
```

Лямбда AST · строки 446–450

```
445 Захват лямбды — []
447 Записывает в GBudgetParameters.AutoCalculatedSignificanceMaxDistance значение FMath::Max(GBudgetParameters.AutoCalculatedSignificanceMaxDistance, 1.0f)
448 Записывает в GBudgetParameters.AutoCalculatedSignificanceMaxDistanceSqr значение GBudgetParameters.AutoCalculatedSignificanceMaxDistance * GBudgetParameters.AutoCalculatedSignificanceMaxDistance
449 Вызывает GOnCVarParametersChanged.Broadcast()
```

<a id="sym-592491"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FAnimationBudgetAllocatorModule,AnimationBudgetAllocator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592492"></a>

## FAnimationBudgetAllocatorModule::GetBudgetAllocatorForWorld

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 8 · function

```
IAnimationBudgetAllocator * FAnimationBudgetAllocatorModule::GetBudgetAllocatorForWorld(UWorld * World)
```

AST · строки 8–20

```
10 Вызывает check(World)
12 Объявляет — FAnimationBudgetAllocator* Budgeter = WorldAnimationBudgetAllocators.FindRef(World);
13 Если (Budgeter == nullptr && World->IsGameWorld())
15   Записывает в Budgeter значение new FAnimationBudgetAllocator(World)
16   Вызывает WorldAnimationBudgetAllocators.Add(World, Budgeter)
19 Возвращает Budgeter
```

<a id="sym-592493"></a>

## FAnimationBudgetAllocatorModule::StartupModule

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 22 · function

```
void FAnimationBudgetAllocatorModule::StartupModule()
```

AST · строки 22–26

```
24 Записывает в PreWorldInitializationHandle значение FWorldDelegates::OnPreWorldInitialization.AddRaw(this, &FAnimationBudgetAllocatorModule::HandleWorldInit)
25 Записывает в PostWorldCleanupHandle значение FWorldDelegates::OnPostWorldCleanup.AddRaw(this, &FAnimationBudgetAllocatorModule::HandleWorldCleanup)
```

<a id="sym-592494"></a>

## FAnimationBudgetAllocatorModule::ShutdownModule

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 28 · function

```
void FAnimationBudgetAllocatorModule::ShutdownModule()
```

AST · строки 28–32

```
30 Вызывает FWorldDelegates::OnPreWorldInitialization.Remove(PreWorldInitializationHandle)
31 Вызывает FWorldDelegates::OnPostWorldCleanup.Remove(PostWorldCleanupHandle)
```

<a id="sym-592495"></a>

## FAnimationBudgetAllocatorModule::AddReferencedObjects

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 34 · function

```
void FAnimationBudgetAllocatorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 34–40

```
36 Перебор — for (auto& WorldAnimationBudgetAllocatorPair : WorldAnimationBudgetAllocators)
38   Вызывает Collector.AddReferencedObject(WorldAnimationBudgetAllocatorPair.Key)
```

<a id="sym-592496"></a>

## FAnimationBudgetAllocatorModule::HandleWorldInit

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 42 · function

```
void FAnimationBudgetAllocatorModule::HandleWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

Передаёт управление GetBudgetAllocatorForWorld с аргументами World. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает GetBudgetAllocatorForWorld(World)
```

<a id="sym-592497"></a>

## FAnimationBudgetAllocatorModule::HandleWorldCleanup

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.cpp, строка 47 · function

```
void FAnimationBudgetAllocatorModule::HandleWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 47–59

```
49 Объявляет — FAnimationBudgetAllocator* Budgeter = WorldAnimationBudgetAllocators.FindRef(World);
50 Если (Budgeter)
54   Вызывает Budgeter->SetEnabled(false)
55   Вызывает Budgeter->UnregisterAllComponents()
56   Операция — delete Budgeter
57   Вызывает WorldAnimationBudgetAllocators.Remove(World)
```

<a id="sym-592498"></a>

## FAnimationBudgetAllocatorModule::GetBudgetAllocatorForWorld

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 17 · prototype

```
UE_API IAnimationBudgetAllocator * FAnimationBudgetAllocatorModule::GetBudgetAllocatorForWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0593.md#sym-592492)

Комментарий исходника

```
IAnimationBudgetAllocatorModule interface
```

<a id="sym-592499"></a>

## FAnimationBudgetAllocatorModule::StartupModule

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 20 · prototype

```
UE_API void FAnimationBudgetAllocatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592493)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-592500"></a>

## FAnimationBudgetAllocatorModule::ShutdownModule

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 21 · prototype

```
UE_API void FAnimationBudgetAllocatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592494)

<a id="sym-592501"></a>

## FAnimationBudgetAllocatorModule::AddReferencedObjects

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 24 · prototype

```
UE_API void FAnimationBudgetAllocatorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0593.md#sym-592495)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-592502"></a>

## FAnimationBudgetAllocatorModule::GetReferencerName

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 25 · function

```
FString FAnimationBudgetAllocatorModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FAnimationBudgetAllocatorModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("FAnimationBudgetAllocatorModule")
```

<a id="sym-592503"></a>

## FAnimationBudgetAllocatorModule::HandleWorldInit

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 32 · prototype

```
UE_API void FAnimationBudgetAllocatorModule::HandleWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0593.md#sym-592496)

Комментарий исходника

```
Handle world initialization
```

<a id="sym-592504"></a>

## FAnimationBudgetAllocatorModule::HandleWorldCleanup

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetAllocatorModule.h, строка 35 · prototype

```
UE_API void FAnimationBudgetAllocatorModule::HandleWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0593.md#sym-592497)

Комментарий исходника

```
Handle world cleanup
```

<a id="sym-592505"></a>

## UAnimationBudgetBlueprintLibrary::EnableAnimationBudget

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetBlueprintLibrary.cpp, строка 10 · function

```
void UAnimationBudgetBlueprintLibrary::EnableAnimationBudget(UObject * WorldContextObject,bool bEnabled)
```

AST · строки 10–21

```
12 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
14   Объявляет — FAnimationBudgetAllocatorModule& AnimationBudgetAllocatorModule = FModuleManager::LoadModuleChecked<FAnimationBudgetAllocatorModule>("AnimationBudgetAllocator");
15   Объявляет — IAnimationBudgetAllocator* AnimationBudgetAllocator = AnimationBudgetAllocatorModule.GetBudgetAllocatorForWorld(World);
16   Если (AnimationBudgetAllocator)
18     Вызывает AnimationBudgetAllocator->SetEnabled(bEnabled)
```

<a id="sym-592506"></a>

## UAnimationBudgetBlueprintLibrary::SetAnimationBudgetParameters

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetBlueprintLibrary.cpp, строка 23 · function

```
void UAnimationBudgetBlueprintLibrary::SetAnimationBudgetParameters(UObject * WorldContextObject,const FAnimationBudgetAllocatorParameters & InParameters)
```

AST · строки 23–34

```
25 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
27   Объявляет — FAnimationBudgetAllocatorModule& AnimationBudgetAllocatorModule = FModuleManager::LoadModuleChecked<FAnimationBudgetAllocatorModule>("AnimationBudgetAllocator");
28   Объявляет — IAnimationBudgetAllocator* AnimationBudgetAllocator = AnimationBudgetAllocatorModule.GetBudgetAllocatorForWorld(World);
29   Если (AnimationBudgetAllocator)
31     Вызывает AnimationBudgetAllocator->SetParameters(InParameters)
```

<a id="sym-592507"></a>

## UAnimationBudgetBlueprintLibrary::EnableAnimationBudget

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetBlueprintLibrary.h, строка 23 · prototype

```
void UAnimationBudgetBlueprintLibrary::EnableAnimationBudget(UObject * WorldContextObject,bool bEnabled)
```

[Разбор связанной реализации](symbols-0593.md#sym-592505)

Комментарий исходника

```
Enable/disable the animation budgeting system.
Note that the system can also be disabled globally via CVar, which overrides this setting.
```

<a id="sym-592508"></a>

## UAnimationBudgetBlueprintLibrary::SetAnimationBudgetParameters

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/AnimationBudgetBlueprintLibrary.h, строка 30 · prototype

```
void UAnimationBudgetBlueprintLibrary::SetAnimationBudgetParameters(UObject * WorldContextObject,const FAnimationBudgetAllocatorParameters & InParameters)
```

[Разбор связанной реализации](symbols-0593.md#sym-592506)

Комментарий исходника

```
Set the parameters of the animation budgeting system.
Note that the parameters can also be set globally via CVar.
```

<a id="sym-592509"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 13 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(AnimationBudget)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-592510"></a>

## USkeletalMeshComponentBudgeted::USkeletalMeshComponentBudgeted

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 21 · function

```
USkeletalMeshComponentBudgeted::USkeletalMeshComponentBudgeted(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–27

```
22 Инициализирует — : Super(ObjectInitializer) , bAutoRegisterWithBudgetAllocator(true) , bAutoCalculateSignificance(false) , bShouldUseActorRenderedFlag(false)
26 Пустое тело функции.
```

<a id="sym-592511"></a>

## USkeletalMeshComponentBudgeted::BeginPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 29 · function

```
void USkeletalMeshComponentBudgeted::BeginPlay()
```

AST · строки 29–52

```
31 Вызывает Super::BeginPlay()
33 Если (bAutoRegisterWithBudgetAllocator && !UKismetSystemLibrary::IsDedicatedServer(this))
35   Если (UWorld* LocalWorld = GetWorld())
37     Если (FAnimationBudgetAllocator* LocalAnimationBudgetAllocator = static_cast<FAnimationBudgetAllocator*>(IAnimationBudgetAllocator::Get(LocalWorld)))
39       Если (LocalAnimationBudgetAllocator->HasBegunPlay())
42         Вызывает LocalAnimationBudgetAllocator->RegisterComponent(this)
44       Иначе
47         Вызывает LocalAnimationBudgetAllocator->RegisterComponentDeferred(this)
```

<a id="sym-592512"></a>

## USkeletalMeshComponentBudgeted::EndPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 54 · function

```
void USkeletalMeshComponentBudgeted::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 54–65

```
56 Если (UWorld* LocalWorld = GetWorld())
58   Если (IAnimationBudgetAllocator* LocalAnimationBudgetAllocator = IAnimationBudgetAllocator::Get(LocalWorld))
60     Вызывает LocalAnimationBudgetAllocator->UnregisterComponent(this)
64 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-592513"></a>

## USkeletalMeshComponentBudgeted::SetComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 67 · function

```
void USkeletalMeshComponentBudgeted::SetComponentTickEnabled(bool bEnabled)
```

AST · строки 67–77

```
69 Если (AnimationBudgetAllocator)
71   Вызывает AnimationBudgetAllocator->SetComponentTickEnabled(this, bEnabled)
73 Иначе
75   Вызывает Super::SetComponentTickEnabled(bEnabled)
```

<a id="sym-592514"></a>

## USkeletalMeshComponentBudgeted::SetComponentSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 79 · function

```
void USkeletalMeshComponentBudgeted::SetComponentSignificance(float Significance,bool bNeverSkip,bool bTickEvenIfNotRendered,bool bAllowReducedWork,bool bForceInterpolate)
```

AST · строки 79–89

```
81 Если (AnimationBudgetAllocator)
83   Вызывает AnimationBudgetAllocator->SetComponentSignificance(this, Significance, bNeverSkip, bTickEvenIfNotRendered, bAllowReducedWork, bForceInterpolate)
85 Иначе
85   Если (HasBegunPlay())
87     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "SetComponentSignificance called on [%ls] before registering with budget allocator", *GetName())
```

<a id="sym-592515"></a>

## USkeletalMeshComponentBudgeted::TickComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 91 · function

```
void USkeletalMeshComponentBudgeted::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 91–134

```
93 Ветка препроцессора — #if !UE_BUILD_SHIPPING
94   Вызывает CSV_SCOPED_TIMING_STAT(AnimationBudget, BudgetedAnimation)
97 Если (AnimationBudgetAllocator)
99   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
101   Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
103   Если (bAutoCalculateSignificance && !USkeletalMeshComponentBudgeted::OnCalculateSignificance().IsBound())
106     Записывает в AutoCalculatedSignificance значение 0.0f
108     Объявляет — const FVector WorldLocation = GetComponentTransform().GetLocation();
109     Объявляет — const UWorld* ComponentWorld = GetWorld();
110     Цикл — for (FConstPlayerControllerIterator It = ComponentWorld->GetPlayerControllerIterator(); It; ++It)
112       Если (const APlayerController* PlayerController = It->Get())
114         Объявляет — FVector PlayerViewLocation = FVector::ZeroVector;
115         Объявляет — FRotator PlayerViewRotation = FRotator::ZeroRotator;
116         Вызывает PlayerController->GetPlayerViewPoint(PlayerViewLocation, PlayerViewRotation)
118         Объявляет — const float DistanceSqr = (WorldLocation - PlayerViewLocation).SizeSquared();
119         Объявляет — const float Significance = FMath::Max(GBudgetParameters.AutoCalculatedSignificanceMaxDistanceSqr - DistanceSqr, 1.0f) / GBudgetParameters.AutoCalculatedSignificanceMaxDistanceSqr;
120         Записывает в AutoCalculatedSignificance значение FMath::Max(AutoCalculatedSignificance, Significance)
125   Если (AnimationBudgetAllocator)
127     Вызывает AnimationBudgetAllocator->SetGameThreadLastTickTimeMs(AnimationBudgetHandle, FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - StartTime))
130 Иначе
132   Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-592516"></a>

## USkeletalMeshComponentBudgeted::CompleteParallelAnimationEvaluation

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 136 · function

```
void USkeletalMeshComponentBudgeted::CompleteParallelAnimationEvaluation(bool bDoPostAnimEvaluation)
```

AST · строки 136–157

```
138 Ветка препроцессора — #if !UE_BUILD_SHIPPING
139   Вызывает CSV_SCOPED_TIMING_STAT(AnimationBudget, BudgetedAnimation)
142 Если (AnimationBudgetAllocator)
144   Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
146   Вызывает Super::CompleteParallelAnimationEvaluation(bDoPostAnimEvaluation)
148   Если (AnimationBudgetAllocator)
150     Вызывает AnimationBudgetAllocator->SetGameThreadLastCompletionTimeMs(AnimationBudgetHandle, FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - StartTime))
153 Иначе
155   Вызывает Super::CompleteParallelAnimationEvaluation(bDoPostAnimEvaluation)
```

<a id="sym-592517"></a>

## USkeletalMeshComponentBudgeted::GetDefaultSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Private/SkeletalMeshComponentBudgeted.cpp, строка 159 · function

```
float USkeletalMeshComponentBudgeted::GetDefaultSignificance() const
```

AST · строки 159–162

```
161 Возвращает AutoCalculatedSignificance
```

<a id="sym-592518"></a>

## IAnimationBudgetAllocator::Get

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 18 · prototype

```
IAnimationBudgetAllocator * IAnimationBudgetAllocator::Get(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0593.md#sym-592391)

Комментарий исходника

```
Get the budgeter for the specified world
```

<a id="sym-592519"></a>

## IAnimationBudgetAllocator::RegisterComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 27 · prototype

```
void IAnimationBudgetAllocator::RegisterComponent(USkeletalMeshComponentBudgeted * InComponent)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592520"></a>

## IAnimationBudgetAllocator::UnregisterComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 36 · prototype

```
void IAnimationBudgetAllocator::UnregisterComponent(USkeletalMeshComponentBudgeted * InComponent)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592521"></a>

## IAnimationBudgetAllocator::UnregisterAllComponents

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 41 · prototype

```
void IAnimationBudgetAllocator::UnregisterAllComponents()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592522"></a>

## IAnimationBudgetAllocator::UpdateComponentTickPrerequsites

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 46 · prototype

```
void IAnimationBudgetAllocator::UpdateComponentTickPrerequsites(USkeletalMeshComponentBudgeted * InComponent)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592523"></a>

## IAnimationBudgetAllocator::SetComponentSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 52 · prototype

```
void IAnimationBudgetAllocator::SetComponentSignificance(USkeletalMeshComponentBudgeted * Component,float Significance,bool bNeverSkip=false,bool bTickEvenIfNotRendered=false,bool bAllowReducedWork=true,bool bForceInterpolate=false)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592524"></a>

## IAnimationBudgetAllocator::SetComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 55 · prototype

```
void IAnimationBudgetAllocator::SetComponentTickEnabled(USkeletalMeshComponentBudgeted * Component,bool bShouldTick)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592525"></a>

## IAnimationBudgetAllocator::IsComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 58 · prototype

```
bool IAnimationBudgetAllocator::IsComponentTickEnabled(USkeletalMeshComponentBudgeted * Component) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592526"></a>

## IAnimationBudgetAllocator::SetIsRunningReducedWork

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 61 · prototype

```
void IAnimationBudgetAllocator::SetIsRunningReducedWork(USkeletalMeshComponentBudgeted * Component,bool bInReducedWork)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592527"></a>

## IAnimationBudgetAllocator::SetGameThreadLastTickTimeMs

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 64 · prototype

```
void IAnimationBudgetAllocator::SetGameThreadLastTickTimeMs(int32 InManagerHandle,float InGameThreadLastTickTimeMs)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592528"></a>

## IAnimationBudgetAllocator::SetGameThreadLastCompletionTimeMs

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 67 · prototype

```
void IAnimationBudgetAllocator::SetGameThreadLastCompletionTimeMs(int32 InManagerHandle,float InGameThreadLastCompletionTimeMs)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592529"></a>

## IAnimationBudgetAllocator::Update

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 70 · prototype

```
void IAnimationBudgetAllocator::Update(float DeltaSeconds)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592530"></a>

## IAnimationBudgetAllocator::SetEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 73 · prototype

```
void IAnimationBudgetAllocator::SetEnabled(bool bInEnabled)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592531"></a>

## IAnimationBudgetAllocator::GetEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 76 · prototype

```
bool IAnimationBudgetAllocator::GetEnabled() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592532"></a>

## IAnimationBudgetAllocator::SetParameters

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 79 · prototype

```
void IAnimationBudgetAllocator::SetParameters(const FAnimationBudgetAllocatorParameters & InParameters)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592533"></a>

## IAnimationBudgetAllocator::ForceNextTickThisFrame

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 82 · prototype

```
void IAnimationBudgetAllocator::ForceNextTickThisFrame(USkeletalMeshComponentBudgeted * Component)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592534"></a>

## IAnimationBudgetAllocator::AddExternalAnimationTimeSpentThisFrame

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocator.h, строка 88 · prototype

```
void IAnimationBudgetAllocator::AddExternalAnimationTimeSpentThisFrame(float TimeSpent)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592535"></a>

## IAnimationBudgetAllocatorModule::GetBudgetAllocatorForWorld

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocatorModule.h, строка 18 · prototype

```
IAnimationBudgetAllocator * IAnimationBudgetAllocatorModule::GetBudgetAllocatorForWorld(UWorld * World)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592536"></a>

## IAnimationBudgetAllocatorModule::Get

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/IAnimationBudgetAllocatorModule.h, строка 21 · function

```
IAnimationBudgetAllocator * IAnimationBudgetAllocatorModule::Get(UWorld * World)
```

AST · строки 21–25

```
23 Объявляет — IAnimationBudgetAllocatorModule& AnimationBudgetAllocatorModule = FModuleManager::LoadModuleChecked<IAnimationBudgetAllocatorModule>("AnimationBudgetAllocator");
24 Возвращает AnimationBudgetAllocatorModule.GetBudgetAllocatorForWorld(World)
```

<a id="sym-592537"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 16 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnReduceWork,USkeletalMeshComponentBudgeted *,bool)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReduceWork,USkeletalMeshComponentBudgeted *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-592538"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(float,FOnCalculateSignificance,USkeletalMeshComponentBudgeted *)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FOnCalculateSignificance,USkeletalMeshComponentBudgeted *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-592539"></a>

## USkeletalMeshComponentBudgeted::USkeletalMeshComponentBudgeted

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 30 · prototype

```
UE_API USkeletalMeshComponentBudgeted::USkeletalMeshComponentBudgeted(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0593.md#sym-592510)

<a id="sym-592540"></a>

## USkeletalMeshComponentBudgeted::SetComponentTickEnabled

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 33 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::SetComponentTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0593.md#sym-592513)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-592541"></a>

## USkeletalMeshComponentBudgeted::SetComponentSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 36 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::SetComponentSignificance(float Significance,bool bNeverSkip=false,bool bTickEvenIfNotRendered=false,bool bAllowReducedWork=true,bool bForceInterpolate=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592514)

Комментарий исходника

```
Updates significance budget if this component has been registered with a AnimationBudgetAllocator
```

<a id="sym-592542"></a>

## USkeletalMeshComponentBudgeted::SetAutoRegisterWithBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 40 · function

```
void USkeletalMeshComponentBudgeted::SetAutoRegisterWithBudgetAllocator(bool bInAutoRegisterWithBudgetAllocator)
```

Выполняет присваивание bAutoRegisterWithBudgetAllocator из bInAutoRegisterWithBudgetAllocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bAutoRegisterWithBudgetAllocator значение bInAutoRegisterWithBudgetAllocator
```

<a id="sym-592543"></a>

## USkeletalMeshComponentBudgeted::SetAutoCalculateSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 43 · function

```
void USkeletalMeshComponentBudgeted::SetAutoCalculateSignificance(bool bInAutoCalculateSignificance)
```

Выполняет присваивание bAutoCalculateSignificance из bInAutoCalculateSignificance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bAutoCalculateSignificance значение bInAutoCalculateSignificance
```

<a id="sym-592544"></a>

## USkeletalMeshComponentBudgeted::GetAutoCalculateSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 46 · function

```
bool USkeletalMeshComponentBudgeted::GetAutoCalculateSignificance() const
```

AST · строки 46–46

```
46 Возвращает bAutoCalculateSignificance
```

<a id="sym-592545"></a>

## USkeletalMeshComponentBudgeted::OnReduceWork

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 49 · function

```
FOnReduceWork & USkeletalMeshComponentBudgeted::OnReduceWork()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnReduceWorkDelegate
```

<a id="sym-592546"></a>

## USkeletalMeshComponentBudgeted::OnCalculateSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 52 · function

```
FOnCalculateSignificance & USkeletalMeshComponentBudgeted::OnCalculateSignificance()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnCalculateSignificanceDelegate
```

<a id="sym-592547"></a>

## USkeletalMeshComponentBudgeted::GetShouldUseActorRenderedFlag

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 54 · function

```
bool USkeletalMeshComponentBudgeted::GetShouldUseActorRenderedFlag() const
```

AST · строки 54–54

```
54 Возвращает bShouldUseActorRenderedFlag
```

<a id="sym-592548"></a>

## USkeletalMeshComponentBudgeted::SetShouldUseActorRenderedFlag

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 56 · function

```
void USkeletalMeshComponentBudgeted::SetShouldUseActorRenderedFlag(bool value)
```

Выполняет присваивание bShouldUseActorRenderedFlag из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в bShouldUseActorRenderedFlag значение value
```

<a id="sym-592549"></a>

## USkeletalMeshComponentBudgeted::TickComponent

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 61 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0593.md#sym-592515)

Комментарий исходника

```
USkeletalMeshComponent interface
```

<a id="sym-592550"></a>

## USkeletalMeshComponentBudgeted::CompleteParallelAnimationEvaluation

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 62 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::CompleteParallelAnimationEvaluation(bool bDoPostAnimEvaluation)
```

[Разбор связанной реализации](symbols-0593.md#sym-592516)

<a id="sym-592551"></a>

## USkeletalMeshComponentBudgeted::BeginPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 65 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::BeginPlay()
```

[Разбор связанной реализации](symbols-0593.md#sym-592511)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-592552"></a>

## USkeletalMeshComponentBudgeted::EndPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 66 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0593.md#sym-592512)

<a id="sym-592553"></a>

## USkeletalMeshComponentBudgeted::GetAnimationBudgetHandle

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 71 · function

```
int32 USkeletalMeshComponentBudgeted::GetAnimationBudgetHandle() const
```

AST · строки 71–71

```
71 Возвращает AnimationBudgetHandle
```

<a id="sym-592554"></a>

## USkeletalMeshComponentBudgeted::SetAnimationBudgetHandle

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 74 · function

```
void USkeletalMeshComponentBudgeted::SetAnimationBudgetHandle(int32 InHandle)
```

Выполняет присваивание AnimationBudgetHandle из InHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–74

```
74 Записывает в AnimationBudgetHandle значение InHandle
```

<a id="sym-592555"></a>

## USkeletalMeshComponentBudgeted::SetAnimationBudgetAllocator

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 77 · function

```
void USkeletalMeshComponentBudgeted::SetAnimationBudgetAllocator(IAnimationBudgetAllocator * InAnimationBudgetAllocator)
```

Выполняет присваивание AnimationBudgetAllocator из InAnimationBudgetAllocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в AnimationBudgetAllocator значение InAnimationBudgetAllocator
```

<a id="sym-592556"></a>

## USkeletalMeshComponentBudgeted::HandleWorldBeginPlay

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 80 · prototype

```
UE_API void USkeletalMeshComponentBudgeted::HandleWorldBeginPlay()
```

Комментарий исходника

```
Handles self-registration after actors have begun play
```

<a id="sym-592557"></a>

## USkeletalMeshComponentBudgeted::GetDefaultSignificance

Plugins/Runtime/AnimationBudgetAllocator/Source/AnimationBudgetAllocator/Public/SkeletalMeshComponentBudgeted.h, строка 83 · prototype

```
UE_API float USkeletalMeshComponentBudgeted::GetDefaultSignificance() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592517)

Комментарий исходника

```
Gets the default significance value based on distance
```

<a id="sym-592558"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructibleAssetImport.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogApexDestructibleAssetImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592559"></a>

## FApexDestructionModule::StartupModule

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructionModule.cpp, строка 31 · function

```
void FApexDestructionModule::StartupModule()
```

AST · строки 31–39

```
33 Записывает в OnPhysSceneInitHandle значение FPhysicsDelegates::OnPhysSceneInit.AddRaw(this, &FApexDestructionModule::OnInitPhys)
34 Записывает в OnPhysDispatchNotifications значение FPhysicsDelegates::OnPhysDispatchNotifications.AddRaw(this, &FApexDestructionModule::OnDispatchNotifications)
36 Записывает в Singleton значение this
38 Вызывает UE_LOGF(LogPhysicsCore, Log, "APEX is deprecated. Destruction in future will be supported using Chaos Destruction.")
```

<a id="sym-592560"></a>

## FApexDestructionModule::OnInitPhys

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructionModule.cpp, строка 41 · function

```
void FApexDestructionModule::OnInitPhys(FPhysScene * PhysScene)
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-592561"></a>

## FApexDestructionModule::OnDispatchNotifications

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructionModule.cpp, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FApexDestructionModule::OnDispatchNotifications(FPhysScene * PhysScene)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-592562"></a>

## FApexDestructionModule::AddPendingDamageEvent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructionModule.cpp, строка 49 · function

```
void FApexDestructionModule::AddPendingDamageEvent(UDestructibleComponent * DestructibleComponent,const nvidia::apex::DamageEventReportData & DamageEvent)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-592563"></a>

## FApexDestructionModule::ShutdownModule

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructionModule.cpp, строка 53 · function

```
void FApexDestructionModule::ShutdownModule()
```

Передаёт управление FPhysicsDelegates::OnPhysSceneInit.Remove с аргументами OnPhysSceneInitHandle. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает FPhysicsDelegates::OnPhysSceneInit.Remove(OnPhysSceneInitHandle)
```

<a id="sym-592564"></a>

## FApexDestructionModule::GetSingleton

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/ApexDestructionModule.cpp, строка 59 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FApexDestructionModule & FApexDestructionModule::GetSingleton()
```

Границы Ctags · строки 59–62

```
61 Возвращает *Singleton
```

<a id="sym-592565"></a>

## ADestructibleActor::ADestructibleActor

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleActor.cpp, строка 13 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ADestructibleActor::ADestructibleActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в DestructibleComponent значение CreateDefaultSubobject<UDestructibleComponent>(TEXT("DestructibleComponent0"))
17 Записывает в RootComponent значение DestructibleComponent
```

<a id="sym-592566"></a>

## ADestructibleActor::GetReferencedContentObjects

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleActor.cpp, строка 21 · function

```
bool ADestructibleActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 21–30

```
23 Вызывает Super::GetReferencedContentObjects(Objects)
25 Если (DestructibleComponent && DestructibleComponent->GetSkinnedAsset())
27   Вызывает Objects.Add(DestructibleComponent->GetSkinnedAsset())
29 Возвращает true
```

<a id="sym-592567"></a>

## ADestructibleActor::PostLoad

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleActor.cpp, строка 32 · function

```
void ADestructibleActor::PostLoad()
```

AST · строки 32–41

```
34 Вызывает Super::PostLoad()
36 Если (DestructibleComponent && bAffectNavigation)
38   Вызывает DestructibleComponent->SetCanEverAffectNavigation(bAffectNavigation)
39   Записывает в bAffectNavigation значение false
```

<a id="sym-592568"></a>

## UDestructibleComponent::UDestructibleComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDestructibleComponent::UDestructibleComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–38

```
21 Инициализирует — : Super(ObjectInitializer)
24 Записывает в PrimaryComponentTick.bCanEverTick значение false
26 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
28 Объявляет — static FName CollisionProfileName(TEXT("Destructible"));
29 Вызывает SetCollisionProfileName(CollisionProfileName)
31 Записывает в bAlwaysCreatePhysicsState значение true
32 Вызывает SetActiveFlag(true)
33 Записывает в bMultiBodyOverlap значение true
35 Записывает в LargeChunkThreshold значение 25.f
37 Вызывает SetComponentSpaceTransformsDoubleBuffering(false)
```

<a id="sym-592569"></a>

## UDestructibleComponent::Serialize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 41 · function

```
void UDestructibleComponent::Serialize(FArchive & Ar)
```

AST · строки 41–50

```
43 Вызывает Super::Serialize(Ar)
45 Если (Ar.IsLoading())
48   Записывает в this->DestructibleMesh_DEPRECATED значение GetDestructibleMesh()
```

<a id="sym-592570"></a>

## UDestructibleComponent::PostEditChangeProperty

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 54 · function

```
void UDestructibleComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 54–70

```
56 Объявляет — static const FName NAME_DestructibleComponent = FName(TEXT("DestructibleComponent"));
57 Объявляет — static const FName NAME_DestructibleMesh = FName(TEXT("DestructibleMesh"));
59 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
61 Если (PropertyChangedEvent.Property != NULL)
63   Если ((FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property) == NAME_DestructibleComponent) && (PropertyChangedEvent.Property->GetFName() == NAME_DestructibleMesh))
67     Вызывает SetSkeletalMesh( this->DestructibleMesh_DEPRECATED )
```

<a id="sym-592571"></a>

## UDestructibleComponent::CalcBounds

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 73 · function

```
FBoxSphereBounds UDestructibleComponent::CalcBounds(const FTransform & LocalToWorld) const
```

Возвращает результат Super::CalcBounds с аргументами LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Super::CalcBounds(LocalToWorld)
```

<a id="sym-592572"></a>

## IsImpactDamageEnabled

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 78 · function

```
bool IsImpactDamageEnabled(const UDestructibleMesh * TheDestructibleMesh,int32 Level)
```

AST · строки 78–107

```
80 Если (TheDestructibleMesh->DefaultDestructibleParameters.DamageParameters.ImpactDamage == 0.f)
82   Возвращает false
85 Объявляет — bool bEnableImpactDamage = false;
86 Объявляет — const FDestructibleDepthParameters& DepthParams = TheDestructibleMesh->DefaultDestructibleParameters.DepthParameters[Level];
87 Объявляет — const EImpactDamageOverride LevelOverride = DepthParams.ImpactDamageOverride;
89 Выбор ветви — switch(LevelOverride)
91   Ветка EImpactDamageOverride::IDO_On
93     Возвращает true
96   Ветка EImpactDamageOverride::IDO_Off
98     Возвращает false
101   Ветка default
104     Возвращает TheDestructibleMesh->DefaultDestructibleParameters.DamageParameters.DefaultImpactDamageDepth >= Level ? TheDestructibleMesh->DefaultDestructibleParameters.DamageParameters.bEnableImpactDamage : false
```

<a id="sym-592573"></a>

## UDestructibleComponent::OnUpdateTransform

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 109 · function

```
void UDestructibleComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 109–142

```
112 Вызывает Super::OnUpdateTransform(UpdateTransformFlags | EUpdateTransformFlags::SkipPhysicsUpdate, Teleport)
114 Если (GetSkinnedAsset() == NULL)
116   Завершает вызов без значения
119 Если (!bPhysicsStateCreated || !!(UpdateTransformFlags & EUpdateTransformFlags::SkipPhysicsUpdate))
121   Завершает вызов без значения
124 Объявляет — const FTransform& CurrentLocalToWorld = GetComponentTransform();
126 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
127   Если (CurrentLocalToWorld.ContainsNaN())
129     Вызывает logOrEnsureNanError(TEXT("UDestructibleComponent:OnUpdateTransform found NaN in CurrentLocalToWorld: %s"), *CurrentLocalToWorld.ToString())
130     Завершает вызов без значения
135 Объявляет — const FVector& MeshScale3D = CurrentLocalToWorld.GetScale3D();
136 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
137   Если ( !MeshScale3D.IsUniform() )
139     Вызывает UE_LOGF(LogPhysics, Log, "UDestructibleComponent::SendPhysicsTransform : Non-uniform scale factor (%ls) can cause physics to mismatch for %ls  SkelMesh: %ls", *MeshScale3D.ToString(), *GetFullName(), GetSkinnedAsset() ? *GetSkinnedAsset()->GetFullName() : TEXT("NULL"))
```

<a id="sym-592574"></a>

## UDestructibleComponent::OnCreatePhysicsState

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 144 · function

```
void UDestructibleComponent::OnCreatePhysicsState()
```

AST · строки 144–156

```
148 Вызывает UActorComponent::OnCreatePhysicsState()
149 Записывает в bPhysicsStateCreated значение true
152 Объявляет — UBodySetup* BodySetup = GetBodySetup();
153 Записывает в BodyInstance.OwnerComponent значение this
154 Записывает в BodyInstance.BodySetup значение BodySetup
155 Записывает в BodyInstance.InstanceBodyIndex значение 0
```

<a id="sym-592575"></a>

## UDestructibleComponent::OnDestroyPhysicsState

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 158 · function

```
void UDestructibleComponent::OnDestroyPhysicsState()
```

Передаёт управление Super::OnDestroyPhysicsState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Super::OnDestroyPhysicsState()
```

<a id="sym-592576"></a>

## UDestructibleComponent::GetBodySetup

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 163 · function

```
UBodySetup * UDestructibleComponent::GetBodySetup()
```

AST · строки 163–177

```
165 Если (GetSkinnedAsset() != NULL)
167   Объявляет — UDestructibleMesh* TheDestructibleMesh = GetDestructibleMesh();
169   Если (TheDestructibleMesh != NULL)
171     Объявляет — const UDestructibleMesh* TheDestructibleMeshConst = TheDestructibleMesh;
172     Возвращает TheDestructibleMeshConst->GetBodySetup()
176 Возвращает NULL
```

<a id="sym-592577"></a>

## UDestructibleComponent::CanEditSimulatePhysics

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 179 · function

```
bool UDestructibleComponent::CanEditSimulatePhysics()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–183

```
182 Возвращает true
```

<a id="sym-592578"></a>

## UDestructibleComponent::AddImpulse

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 185 · function

```
void UDestructibleComponent::AddImpulse(FVector Impulse,FName BoneName,bool bVelChange)
```

AST · строки 185–187

```
186 Пустое тело функции.
```

<a id="sym-592579"></a>

## UDestructibleComponent::AddImpulseAtLocation

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 189 · function

```
void UDestructibleComponent::AddImpulseAtLocation(FVector Impulse,FVector Position,FName BoneName)
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-592580"></a>

## UDestructibleComponent::AddForce

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 193 · function

```
void UDestructibleComponent::AddForce(FVector Force,FName BoneName,bool bAccelChange)
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-592581"></a>

## UDestructibleComponent::AddForceAtLocation

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 197 · function

```
void UDestructibleComponent::AddForceAtLocation(FVector Force,FVector Location,FName BoneName)
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-592582"></a>

## UDestructibleComponent::AddForceAtLocationLocal

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 201 · function

```
void UDestructibleComponent::AddForceAtLocationLocal(FVector Force,FVector Location,FName BoneName)
```

AST · строки 201–203

```
202 Пустое тело функции.
```

<a id="sym-592583"></a>

## UDestructibleComponent::AddRadialImpulse

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 205 · function

```
void UDestructibleComponent::AddRadialImpulse(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bVelChange)
```

AST · строки 205–207

```
206 Пустое тело функции.
```

<a id="sym-592584"></a>

## UDestructibleComponent::AddRadialForce

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 209 · function

```
void UDestructibleComponent::AddRadialForce(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bAccelChange)
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-592585"></a>

## UDestructibleComponent::ReceiveComponentDamage

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 213 · function

```
void UDestructibleComponent::ReceiveComponentDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

AST · строки 213–226

```
215 Объявляет — UDamageType const* const DamageTypeCDO = DamageEvent.DamageTypeClass ? DamageEvent.DamageTypeClass->GetDefaultObject<UDamageType>() : GetDefault<UDamageType>();
216 Если (DamageEvent.IsOfType(FPointDamageEvent::ClassID))
218   Объявляет — FPointDamageEvent const* const PointDamageEvent = (FPointDamageEvent*)(&DamageEvent);
219   Вызывает ApplyDamage(DamageAmount, PointDamageEvent->HitInfo.ImpactPoint, PointDamageEvent->ShotDirection, DamageTypeCDO->DestructibleImpulse)
221 Иначе
221   Если (DamageEvent.IsOfType(FRadialDamageEvent::ClassID))
223     Объявляет — FRadialDamageEvent const* const RadialDamageEvent = (FRadialDamageEvent*)(&DamageEvent);
224     Вызывает ApplyRadiusDamage(DamageAmount, RadialDamageEvent->Origin, RadialDamageEvent->Params.OuterRadius, DamageTypeCDO->DestructibleImpulse, false)
```

<a id="sym-592586"></a>

## UDestructibleComponent::IsFracturedOrInitiallyStatic

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 228 · function

```
bool UDestructibleComponent::IsFracturedOrInitiallyStatic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–231

```
230 Возвращает false
```

<a id="sym-592587"></a>

## UDestructibleComponent::ExecuteOnPhysicsReadOnly

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 233 · function

```
bool UDestructibleComponent::ExecuteOnPhysicsReadOnly(TFunctionRef<void ()> Func) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–236

```
235 Возвращает false
```

<a id="sym-592588"></a>

## UDestructibleComponent::ExecuteOnPhysicsReadWrite

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 238 · function

```
bool UDestructibleComponent::ExecuteOnPhysicsReadWrite(TFunctionRef<void ()> Func) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–241

```
240 Возвращает false
```

<a id="sym-592589"></a>

## UDestructibleComponent::RefreshBoneTransforms

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 243 · function

```
void UDestructibleComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction)
```

AST · строки 243–245

```
244 Пустое тело функции.
```

<a id="sym-592590"></a>

## UDestructibleComponent::SetDestructibleMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 247 · function

```
void UDestructibleComponent::SetDestructibleMesh(class UDestructibleMesh * NewMesh)
```

AST · строки 247–257

```
249 Вызывает Super::SetSkeletalMesh( NewMesh )
251 Ветка препроцессора — #if WITH_EDITORONLY_DATA
253   Записывает в DestructibleMesh_DEPRECATED значение GetDestructibleMesh()
256 Вызывает RecreatePhysicsState()
```

<a id="sym-592591"></a>

## UDestructibleComponent::GetDestructibleMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 259 · function

```
class:UDestructibleMesh * UDestructibleComponent::GetDestructibleMesh()
```

AST · строки 259–262

```
261 Возвращает Cast<UDestructibleMesh>(GetSkinnedAsset())
```

<a id="sym-592592"></a>

## UDestructibleComponent::SetSkeletalMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 264 · function

```
void UDestructibleComponent::SetSkeletalMesh(USkeletalMesh * InSkelMesh,bool bReinitPose)
```

AST · строки 264–275

```
266 Если (InSkelMesh != NULL && !InSkelMesh->IsA(UDestructibleMesh::StaticClass()))
269   Вызывает UE_LOGF(LogPhysics, Log, "UDestructibleComponent::SetSkeletalMesh(): Passed-in USkeletalMesh (%ls) must be a UDestructibleMesh.  SkeletalMesh not set.", *InSkelMesh->GetPathName() )
270   Завершает вызов без значения
273 Объявляет — UDestructibleMesh* TheDestructibleMesh = static_cast<UDestructibleMesh*>(InSkelMesh);
274 Вызывает SetDestructibleMesh(TheDestructibleMesh)
```

<a id="sym-592593"></a>

## UDestructibleComponent::GetSocketTransform

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 277 · function

```
FTransform UDestructibleComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 277–290

```
279 Объявляет — FTransform ST = Super::GetSocketTransform(InSocketName, TransformSpace);
281 Объявляет — int32 BoneIdx = GetBoneIndex(InSocketName);
284 Если (BoneIdx > 0 && IsBoneHidden(BoneIdx))
286   Вызывает ST.SetScale3D(FVector(1.0f, 1.0f, 1.0f))
289 Возвращает ST
```

<a id="sym-592594"></a>

## UDestructibleComponent::SetChunkVisible

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 292 · function

```
void UDestructibleComponent::SetChunkVisible(int32 ChunkIndex,bool bInVisible)
```

AST · строки 292–294

```
293 Пустое тело функции.
```

<a id="sym-592595"></a>

## UDestructibleComponent::SetChunksWorldTM

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 297 · function

```
void UDestructibleComponent::SetChunksWorldTM(const TArray<FUpdateChunksInfo> & UpdateInfos)
```

AST · строки 297–324

```
299 Объявляет — const FQuat InvRotation = GetComponentTransform().GetRotation().Inverse();
301 Перебор — for (const FUpdateChunksInfo& UpdateInfo : UpdateInfos)
304   Объявляет — const int32 BoneIndex = ChunkIdxToBoneIdx(UpdateInfo.ChunkIndex);
305   Объявляет — const FVector WorldTranslation = UpdateInfo.WorldTM.GetLocation();
306   Объявляет — const FQuat WorldRotation = UpdateInfo.WorldTM.GetRotation();
308   Объявляет — const FQuat BoneRotation = InvRotation*WorldRotation;
309   Объявляет — const FVector BoneTranslation = InvRotation.RotateVector(WorldTranslation - GetComponentTransform().GetTranslation()) / GetComponentTransform().GetScale3D();
311   Записывает в GetEditableComponentSpaceTransforms()[BoneIndex] значение FTransform(BoneRotation, BoneTranslation)
314 Записывает в bNeedToFlipSpaceBaseBuffers значение true
317 Вызывает MarkRenderTransformDirty()
320 Вызывает MarkRenderDynamicDataDirty()
323 Вызывает FinalizeBoneTransform()
```

<a id="sym-592596"></a>

## UDestructibleComponent::SetChunkWorldRT

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 326 · function

```
void UDestructibleComponent::SetChunkWorldRT(int32 ChunkIndex,const FQuat & WorldRotation,const FVector & WorldTranslation)
```

AST · строки 326–348

```
329 Объявляет — const int32 BoneIndex = ChunkIdxToBoneIdx(ChunkIndex);
332 Вызывает MarkRenderTransformDirty()
335 Вызывает MarkRenderDynamicDataDirty()
337 Ветка препроцессора — #if 0
340   Объявляет — const FTransform WorldRT(WorldRotation, WorldTranslation, GetComponentTransform().GetScale3D());
341   Записывает в SpaceBases(BoneIndex) значение WorldRT*GetComponentTransform().Inverse()
342   Ветка препроцессора — #elif 1
344     Объявляет — const FQuat BoneRotation = GetComponentTransform().GetRotation().Inverse()*WorldRotation;
345     Объявляет — const FVector BoneTranslation = GetComponentTransform().GetRotation().Inverse().RotateVector(WorldTranslation - GetComponentTransform().GetTranslation())/GetComponentTransform().GetScale3D();
346     Записывает в GetEditableComponentSpaceTransforms()[BoneIndex] значение FTransform(BoneRotation, BoneTranslation)
```

<a id="sym-592597"></a>

## UDestructibleComponent::ApplyDamage

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 350 · function

```
void UDestructibleComponent::ApplyDamage(float DamageAmount,const FVector & HitLocation,const FVector & ImpulseDir,float ImpulseStrength)
```

AST · строки 350–352

```
351 Пустое тело функции.
```

<a id="sym-592598"></a>

## UDestructibleComponent::ApplyRadiusDamage

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 354 · function

```
void UDestructibleComponent::ApplyRadiusDamage(float BaseDamage,const FVector & HurtOrigin,float DamageRadius,float ImpulseStrength,bool bFullDamage)
```

AST · строки 354–356

```
355 Пустое тело функции.
```

<a id="sym-592599"></a>

## UDestructibleComponent::DoCustomNavigableGeometryExport

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 360 · function

```
bool UDestructibleComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 360–366

```
362 Объявляет — bool bExportFromBodySetup = true;
365 Возвращает bExportFromBodySetup
```

<a id="sym-592600"></a>

## UDestructibleComponent::Activate

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 368 · function

```
void UDestructibleComponent::Activate(bool bReset)
```

AST · строки 368–374

```
370 Если (bReset || ShouldActivate()==true)
372   Вызывает SetActiveFlag(true)
```

<a id="sym-592601"></a>

## UDestructibleComponent::Deactivate

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 376 · function

```
void UDestructibleComponent::Deactivate()
```

AST · строки 376–382

```
378 Если (ShouldActivate()==false)
380   Вызывает SetActiveFlag(false)
```

<a id="sym-592602"></a>

## UDestructibleComponent::BeginPlay

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 384 · function

```
void UDestructibleComponent::BeginPlay()
```

AST · строки 384–392

```
386 Вызывает Super::BeginPlay()
388 Ветка препроцессора — #if WITH_DESTRUCTIBLE_DEPRECATION
390   Вызывает UE_LOGF(LogDestructible, Warning, "(%ls): DestructibleComponent is deprecated. Destruction is now supported by UGeometryCollection. Please update your assets before upgrading to the next release.", *GetPathName())
```

<a id="sym-592603"></a>

## UDestructibleComponent::SetCollisionResponseToChannel

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 394 · function

```
void UDestructibleComponent::SetCollisionResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

AST · строки 394–396

```
395 Пустое тело функции.
```

<a id="sym-592604"></a>

## UDestructibleComponent::SetCollisionResponseToAllChannels

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 398 · function

```
void UDestructibleComponent::SetCollisionResponseToAllChannels(ECollisionResponse NewResponse)
```

AST · строки 398–400

```
399 Пустое тело функции.
```

<a id="sym-592605"></a>

## UDestructibleComponent::SetCollisionResponseToChannels

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 402 · function

```
void UDestructibleComponent::SetCollisionResponseToChannels(const FCollisionResponseContainer & NewReponses)
```

AST · строки 402–404

```
403 Пустое тело функции.
```

<a id="sym-592606"></a>

## UDestructibleComponent::ShouldUpdateTransform

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 406 · function

```
bool UDestructibleComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 406–410

```
409 Возвращает false
```

<a id="sym-592607"></a>

## UDestructibleComponent::LineTraceComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 412 · function

```
bool UDestructibleComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–415

```
414 Возвращает false
```

<a id="sym-592608"></a>

## UDestructibleComponent::SweepComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 417 · function

```
bool UDestructibleComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–420

```
419 Возвращает false
```

<a id="sym-592609"></a>

## UDestructibleComponent::WakeRigidBody

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 422 · function

```
void UDestructibleComponent::WakeRigidBody(FName BoneName)
```

AST · строки 422–424

```
423 Пустое тело функции.
```

<a id="sym-592610"></a>

## UDestructibleComponent::SetSimulatePhysics

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 426 · function

```
void UDestructibleComponent::SetSimulatePhysics(bool bSimulate)
```

AST · строки 426–428

```
427 Пустое тело функции.
```

<a id="sym-592611"></a>

## UDestructibleComponent::SetEnableGravity

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 430 · function

```
void UDestructibleComponent::SetEnableGravity(bool bGravityEnabled)
```

Передаёт управление Super::SetEnableGravity с аргументами bGravityEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает Super::SetEnableGravity(bGravityEnabled)
```

<a id="sym-592612"></a>

## UDestructibleComponent::GetBodyInstance

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 435 · function

```
FBodyInstance * UDestructibleComponent::GetBodyInstance(FName BoneName,bool,int) const
```

AST · строки 435–438

```
437 Возвращает (FBodyInstance*)&BodyInstance
```

<a id="sym-592613"></a>

## UDestructibleComponent::IsAnySimulatingPhysics

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 440 · function

```
bool UDestructibleComponent::IsAnySimulatingPhysics() const
```

AST · строки 440–443

```
442 Возвращает !!BodyInstance.bSimulatePhysics
```

<a id="sym-592614"></a>

## UDestructibleComponent::OnActorEnableCollisionChanged

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 445 · function

```
void UDestructibleComponent::OnActorEnableCollisionChanged()
```

AST · строки 445–449

```
447 Объявляет — ECollisionEnabled::Type NewCollisionType = GetBodyInstance()->GetCollisionEnabled();
448 Вызывает SetCollisionEnabled(NewCollisionType)
```

<a id="sym-592615"></a>

## UDestructibleComponent::SetCollisionEnabled

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 451 · function

```
void UDestructibleComponent::SetCollisionEnabled(ECollisionEnabled::Type NewType)
```

AST · строки 451–453

```
452 Пустое тело функции.
```

<a id="sym-592616"></a>

## UDestructibleComponent::SetCollisionProfileName

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 455 · function

```
void UDestructibleComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps)
```

AST · строки 455–483

```
457 Объявляет — FBodyInstance* LocalInstance = GetBodyInstance();
458 Если (!LocalInstance)
460   Завершает вызов без значения
463 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
464 Если (ThreadContext.ConstructedObject == this)
468   Вызывает LocalInstance->SetCollisionProfileNameDeferred(InCollisionProfileName)
470 Иначе
472   Объявляет — ECollisionEnabled::Type OldCollisionEnabled = LocalInstance->GetCollisionEnabled();
473   Вызывает LocalInstance->SetCollisionProfileName(InCollisionProfileName)
475   Объявляет — ECollisionEnabled::Type NewCollisionEnabled = LocalInstance->GetCollisionEnabled();
477   Если (OldCollisionEnabled != NewCollisionEnabled)
479     Вызывает EnsurePhysicsStateCreated()
481   Вызывает OnComponentCollisionSettingsChanged(bUpdateOverlaps)
```

<a id="sym-592617"></a>

## UDestructibleComponent::SetMaterial

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleComponent.cpp, строка 485 · function

```
void UDestructibleComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

AST · строки 485–511

```
488 Вызывает Super::SetMaterial(ElementIndex, Material)
491 Объявляет — FBodyInstance* BodyInst = GetBodyInstance();
492 Если (BodyInst)
494   Вызывает BodyInst->UpdatePhysicalMaterials()
498 Если (GetSkinnedAsset())
500   Объявляет — int32 NumBones = GetSkinnedAsset()->GetRefSkeleton().GetRawBoneNum();
501   Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
503     Объявляет — FName BoneName = GetSkinnedAsset()->GetRefSkeleton().GetBoneName(BoneIdx);
504     Объявляет — FBodyInstance* Instance = GetBodyInstance(BoneName);
505     Если (Instance)
507       Вызывает Instance->UpdatePhysicalMaterials()
```

<a id="sym-592618"></a>

## UDestructibleFractureSettings::~UDestructibleFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 7 · function

```
UDestructibleFractureSettings::~UDestructibleFractureSettings()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-592619"></a>

## Resize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 17 · function

```
void Resize(TArray<ElementType> & Array,const ElementType & Item,uint32 Size)
```

AST · строки 17–33

```
19 Объявляет — const uint32 OldSize = Array.Num();
20 Если (Size < OldSize)
22   Вызывает Array.RemoveAt(Size, OldSize-Size)
24 Иначе
25   Если (Size > OldSize)
27     Вызывает Array.Reserve(Size)
28     Цикл — for (uint32 Index = OldSize; Index < Size; ++Index)
30       Вызывает Array.Add(Item)
```

<a id="sym-592620"></a>

## UDestructibleFractureSettings::UDestructibleFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 40 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDestructibleFractureSettings::UDestructibleFractureSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–45

```
41 Инициализирует — : Super(ObjectInitializer)
43 Записывает в CellSiteCount значение 25
44 Записывает в OriginalSubmeshCount значение 0
```

<a id="sym-592621"></a>

## UDestructibleFractureSettings::UDestructibleFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 47 · function

```
UDestructibleFractureSettings::UDestructibleFractureSettings(FVTableHelper & Helper)
```

AST · строки 47–51

```
48 Инициализирует — : Super(Helper)
49 Пустое тело функции.
```

<a id="sym-592622"></a>

## UDestructibleFractureSettings::Serialize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDestructibleFractureSettings::Serialize(FArchive & Ar)
```

AST · строки 54–80

```
56 Вызывает Super::Serialize(Ar)
58 Ветка препроцессора — #if WITH_EDITOR // Fracture code is only needed in editor
60   Если (Ar.IsLoading())
63     Объявляет — TArray<uint8> Buffer;
64     Объявляет — uint32 Size;
65     Операция — Ar << Size
66     Если (Size > 0)
69       Вызывает Buffer.AddUninitialized(Size)
70       Вызывает Ar.Serialize(Buffer.GetData(), Size)
73   Иначе
73     Если (Ar.IsSaving())
75       Объявляет — uint32 size=0;
76       Операция — Ar << size
```

<a id="sym-592623"></a>

## UDestructibleFractureSettings::PostInitProperties

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 84 · function

```
void UDestructibleFractureSettings::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Super::PostInitProperties()
```

<a id="sym-592624"></a>

## UDestructibleFractureSettings::BeginDestroy

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleFractureSettings.cpp, строка 89 · function

```
void UDestructibleFractureSettings::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Super::BeginDestroy()
```

<a id="sym-592625"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 17 · function

```
DEFINE_LOG_CATEGORY(LogDestructible)
```

Границы Ctags · строки 17–23

```
22 Пустое тело функции.
```

<a id="sym-592626"></a>

## UDestructibleMesh::PostLoad

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 26 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDestructibleMesh::PostLoad()
```

AST · строки 26–37

```
28 Вызывает Super::PostLoad()
30 Ветка препроцессора — #if WITH_DESTRUCTIBLE_DEPRECATION
32   Вызывает UE_LOGF(LogDestructible, Warning, "During PostLoad for Mesh %ls: DestructibleMesh is deprecated. Destruction is now supported by UGeometryCollection. Please update your assets before upgrading to the next release.", *GetPathName())
36 Вызывает CreateBodySetup()
```

<a id="sym-592627"></a>

## UDestructibleMesh::PreEditChange

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 40 · function

```
void UDestructibleMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 40–45

```
42 Вызывает Super::PreEditChange(PropertyAboutToChange)
44 Вызывает CreateBodySetup()
```

<a id="sym-592628"></a>

## ImpactResistanceToAPEX

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 48 · function

```
float ImpactResistanceToAPEX(bool bCustomResistance,float ImpactResistance)
```

AST · строки 48–51

```
50 Возвращает bCustomResistance ? ImpactResistance : 0.f
```

<a id="sym-592629"></a>

## APEXToImpactResistance

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 54 · function

```
void APEXToImpactResistance(bool & bCustomImpactResistance,float & ImpactResistance)
```

AST · строки 54–62

```
57 Записывает в bCustomImpactResistance значение ImpactResistance != 0.f
58 Если (ImpactResistance == 0.f)
60   Записывает в ImpactResistance значение 1.f
```

<a id="sym-592630"></a>

## DefaultImpactDamageDepthToAPEX

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 64 · function

```
int32 DefaultImpactDamageDepthToAPEX(bool bEnableImpactDamage,int32 DefaultImpactDamageDepth)
```

AST · строки 64–67

```
66 Возвращает bEnableImpactDamage ? DefaultImpactDamageDepth : -1.f
```

<a id="sym-592631"></a>

## APEXToDefaultImpactDamageDepth

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 69 · function

```
void APEXToDefaultImpactDamageDepth(bool & bEnableImpactDamage,int32 & DefaultImpactDamageDepth)
```

AST · строки 69–74

```
72 Записывает в bEnableImpactDamage значение DefaultImpactDamageDepth != -1
73 Записывает в DefaultImpactDamageDepth значение 1
```

<a id="sym-592632"></a>

## DebrisDepthToAPEX

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 76 · function

```
int32 DebrisDepthToAPEX(bool bEnableDebris,int32 DebrisDepth)
```

Выбирает возвращаемое выражение по условию bEnableDebris. При истинном условии вычисляется DebrisDepth, при ложном — -1.

AST · строки 76–79

```
78 Возвращает bEnableDebris ? DebrisDepth : -1
```

<a id="sym-592633"></a>

## APEXToDebrisDepth

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 81 · function

```
void APEXToDebrisDepth(bool & bEnableDebris,int32 & DebrisDepth)
```

AST · строки 81–88

```
83 Записывает в bEnableDebris значение DebrisDepth != -1
84 Если (DebrisDepth == -1)
86   Записывает в DebrisDepth значение 0
```

<a id="sym-592634"></a>

## UDestructibleMesh::Serialize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 90 · function

```
void UDestructibleMesh::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 90–150

```
92 Вызывает Super::Serialize( Ar )
94 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
96 Если ( Ar.IsLoading() )
99   Объявляет — TArray<uint8> NameBuffer;
100   Объявляет — uint32 NameBufferSize;
101   Операция — Ar << NameBufferSize
102   Вызывает NameBuffer.AddUninitialized( NameBufferSize )
103   Вызывает Ar.Serialize( NameBuffer.GetData(), NameBufferSize )
106   Объявляет — TArray<uint8> Buffer;
107   Объявляет — uint32 Size;
108   Операция — Ar << Size
109   Если ( Size > 0 )
113     Вызывает Buffer.AddUninitialized( Size )
114     Вызывает Ar.Serialize( Buffer.GetData(), Size )
116   Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::CacheDestructibleOverlaps)
118     Операция — Ar << Size
119     Если ( Size > 0 )
122       Вызывает Buffer.Reset(Size)
123       Вызывает Buffer.AddZeroed(Size)
125       Вызывает Ar.Serialize( Buffer.GetData(), Size )
129 Иначе
129   Если ( Ar.IsSaving() )
131     Объявляет — const char* Name = "NO_APEX";
133     Объявляет — uint32 NameBufferSize = FCStringAnsi::Strlen( Name )+1;
134     Операция — Ar << NameBufferSize
135     Вызывает Ar.Serialize( (void*)Name, NameBufferSize )
137     Объявляет — uint32 size=0;
138     Операция — Ar << size
139     Операция — Ar << size
142 Если (Ar.UEVer() < VER_UE4_CLEAN_DESTRUCTIBLE_SETTINGS)
144   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS APEXToImpactResistance(DefaultDestructibleParameters.DamageParameters.bCustomImpactResistance, DefaultDestructibleParameters.DamageParameters.ImpactResistance);
146   Вызывает APEXToDefaultImpactDamageDepth(DefaultDestructibleParameters.DamageParameters.bEnableImpactDamage, DefaultDestructibleParameters.DamageParameters.DefaultImpactDamageDepth)
147   Вызывает APEXToDebrisDepth(DefaultDestructibleParameters.SpecialHierarchyDepths.bEnableDebris, DefaultDestructibleParameters.SpecialHierarchyDepths.DebrisDepth)
148   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592635"></a>

## UDestructibleMesh::FinishDestroy

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 152 · function

```
void UDestructibleMesh::FinishDestroy()
```

Передаёт управление Super::FinishDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Super::FinishDestroy()
```

<a id="sym-592636"></a>

## UDestructibleMesh::LoadDefaultDestructibleParametersFromApexAsset

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 157 · function

```
void UDestructibleMesh::LoadDefaultDestructibleParametersFromApexAsset()
```

AST · строки 157–160

```
158 Пустое тело функции.
```

<a id="sym-592637"></a>

## UDestructibleMesh::CreateFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 162 · function

```
void UDestructibleMesh::CreateFractureSettings()
```

AST с фрагментами · строки 162–173

```
164 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
165 Ветка препроцессора — #if WITH_EDITORONLY_DATA
166   Если (FractureSettings == NULL)
168     Записывает в FractureSettings значение NewObject<UDestructibleFractureSettings>(this)
169     Вызывает check(FractureSettings)
172 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592638"></a>

## UDestructibleMesh::BuildFractureSettingsFromStaticMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 175 · function

```
bool UDestructibleMesh::BuildFractureSettingsFromStaticMesh(UStaticMesh * StaticMesh)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–178

```
177 Возвращает false
```

<a id="sym-592639"></a>

## UDestructibleMesh::BuildFromStaticMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 180 · function

```
bool UDestructibleMesh::BuildFromStaticMesh(UStaticMesh & StaticMesh)
```

AST · строки 180–203

```
182 Ветка препроцессора — #if WITH_EDITOR
183   Вызывает PreEditChange(NULL)
186   Если (!BuildFractureSettingsFromStaticMesh(&StaticMesh))
188     Возвращает false
191   Записывает в SourceStaticMesh значение &StaticMesh
193   Записывает в SourceSMImportTimestamp значение FDateTime::MinValue()
194   Если ( StaticMesh.GetAssetImportData() && StaticMesh.GetAssetImportData()->SourceData.SourceFiles.Num() == 1)
196     Записывает в SourceSMImportTimestamp значение StaticMesh.GetAssetImportData()->SourceData.SourceFiles[0].Timestamp
199   Вызывает PostEditChange()
200   Вызывает MarkPackageDirty()
202 Возвращает true
```

<a id="sym-592640"></a>

## UDestructibleMesh::SetupChunksFromStaticMeshes

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Private/DestructibleMesh.cpp, строка 205 · function

```
bool UDestructibleMesh::SetupChunksFromStaticMeshes(const TArray<UStaticMesh * > & ChunkMeshes)
```

AST · строки 205–232

```
207 Ветка препроцессора — #if WITH_EDITOR
208   Если (SourceStaticMesh == NULL)
210     Вызывает UE_LOGF(LogDestructible, Warning, "Unable to import FBX as level 1 chunks if the DM was not created from a static mesh.")
211     Возвращает false
214   Вызывает PreEditChange(NULL)
216   Вызывает FractureChunkMeshes.Empty(ChunkMeshes.Num())
217   Вызывает FractureChunkMeshes.Append(ChunkMeshes)
220   Если (!BuildFractureSettingsFromStaticMesh(SourceStaticMesh))
222     Возвращает false
226   Вызывает FractureChunkMeshes.Empty()
228   Вызывает PostEditChange()
229   Вызывает MarkPackageDirty()
231 Возвращает true
```

<a id="sym-592641"></a>

## FUpdateChunksInfo::FUpdateChunksInfo

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/ApexDestructionCustomPayload.h, строка 13 · function

```
FUpdateChunksInfo::FUpdateChunksInfo(int32 InChunkIndex,const FTransform & InWorldTM)
```

AST · строки 13–14

```
13 Инициализирует — : ChunkIndex(InChunkIndex), WorldTM(InWorldTM)
14 Пустое тело функции.
```

<a id="sym-592642"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleActor.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FActorFractureSignature,const FVector &,HitPoint,const FVector &,HitDirection)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorFractureSignature,const FVector &,HitPoint,const FVector &,HitDirection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-592643"></a>

## ADestructibleActor::GetReferencedContentObjects

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleActor.h, строка 44 · prototype

```
bool ADestructibleActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592566)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-592644"></a>

## ADestructibleActor::PostLoad

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleActor.h, строка 45 · prototype

```
void ADestructibleActor::PostLoad()
```

[Разбор связанной реализации](symbols-0593.md#sym-592567)

<a id="sym-592645"></a>

## ADestructibleActor::GetDestructibleComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleActor.h, строка 52 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDestructibleComponent * ADestructibleActor::GetDestructibleComponent() const
```

AST · строки 52–52

```
52 Возвращает DestructibleComponent
```

<a id="sym-592646"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FComponentFractureSignature,const FVector &,HitPoint,const FVector &,HitDirection)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FComponentFractureSignature,const FVector &,HitPoint,const FVector &,HitDirection). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-592647"></a>

## UDestructibleComponent::PostEditChangeProperty

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 66 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDestructibleComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592570)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-592648"></a>

## UDestructibleComponent::Serialize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 69 · prototype

```
void UDestructibleComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0593.md#sym-592569)

<a id="sym-592649"></a>

## UDestructibleComponent::ApplyDamage

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 75 · prototype

```
void UDestructibleComponent::ApplyDamage(float DamageAmount,const FVector & HitLocation,const FVector & ImpulseDir,float ImpulseStrength)
```

[Разбор связанной реализации](symbols-0593.md#sym-592597)

Комментарий исходника

```
Take damage
```

<a id="sym-592650"></a>

## UDestructibleComponent::ApplyRadiusDamage

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 79 · prototype

```
void UDestructibleComponent::ApplyRadiusDamage(float BaseDamage,const FVector & HurtOrigin,float DamageRadius,float ImpulseStrength,bool bFullDamage)
```

[Разбор связанной реализации](symbols-0593.md#sym-592598)

Комментарий исходника

```
Take radius damage
```

<a id="sym-592651"></a>

## UDestructibleComponent::SetDestructibleMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 83 · prototype

```
void UDestructibleComponent::SetDestructibleMesh(class UDestructibleMesh * NewMesh)
```

[Разбор связанной реализации](symbols-0593.md#sym-592590)

<a id="sym-592652"></a>

## UDestructibleComponent::GetDestructibleMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 87 · prototype

```
class:UDestructibleMesh * UDestructibleComponent::GetDestructibleMesh()
```

[Разбор связанной реализации](symbols-0593.md#sym-592591)

<a id="sym-592653"></a>

## UDestructibleComponent::CalcBounds

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 96 · prototype

```
FBoxSphereBounds UDestructibleComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592571)

Комментарий исходника

```
~ Begin USceneComponent Interface.
```

<a id="sym-592654"></a>

## UDestructibleComponent::OnUpdateTransform

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 97 · prototype

```
void UDestructibleComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592573)

<a id="sym-592655"></a>

## UDestructibleComponent::Activate

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 98 · prototype

```
void UDestructibleComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592600)

<a id="sym-592656"></a>

## UDestructibleComponent::Deactivate

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 99 · prototype

```
void UDestructibleComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0593.md#sym-592601)

<a id="sym-592657"></a>

## UDestructibleComponent::BeginPlay

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 103 · prototype

```
void UDestructibleComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0593.md#sym-592602)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-592658"></a>

## UDestructibleComponent::OnCreatePhysicsState

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 105 · prototype

```
void UDestructibleComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0593.md#sym-592574)

<a id="sym-592659"></a>

## UDestructibleComponent::OnDestroyPhysicsState

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 106 · prototype

```
void UDestructibleComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0593.md#sym-592575)

<a id="sym-592660"></a>

## UDestructibleComponent::GetBodySetup

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 108 · prototype

```
class:UBodySetup * UDestructibleComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0593.md#sym-592576)

<a id="sym-592661"></a>

## UDestructibleComponent::GetBodyInstance

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 112 · prototype

```
FBodyInstance * UDestructibleComponent::GetBodyInstance(FName BoneName=NAME_None,bool bGetWelded=true,int32 Index=INDEX_NONE) const
```

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-592662"></a>

## UDestructibleComponent::CanEditSimulatePhysics

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 113 · prototype

```
bool UDestructibleComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-0593.md#sym-592577)

<a id="sym-592663"></a>

## UDestructibleComponent::IsAnySimulatingPhysics

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 114 · prototype

```
bool UDestructibleComponent::IsAnySimulatingPhysics() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592613)

<a id="sym-592664"></a>

## UDestructibleComponent::AddImpulse

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 116 · prototype

```
void UDestructibleComponent::AddImpulse(FVector Impulse,FName BoneName=NAME_None,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592578)

<a id="sym-592665"></a>

## UDestructibleComponent::AddImpulseAtLocation

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 117 · prototype

```
void UDestructibleComponent::AddImpulseAtLocation(FVector Impulse,FVector Position,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592579)

<a id="sym-592666"></a>

## UDestructibleComponent::AddForce

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 118 · prototype

```
void UDestructibleComponent::AddForce(FVector Force,FName BoneName=NAME_None,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592580)

<a id="sym-592667"></a>

## UDestructibleComponent::AddForceAtLocation

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 119 · prototype

```
void UDestructibleComponent::AddForceAtLocation(FVector Force,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592581)

<a id="sym-592668"></a>

## UDestructibleComponent::AddForceAtLocationLocal

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 120 · prototype

```
void UDestructibleComponent::AddForceAtLocationLocal(FVector Force,FVector Location,FName BoneName=NAME_None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592582)

<a id="sym-592669"></a>

## UDestructibleComponent::AddRadialImpulse

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 121 · prototype

```
void UDestructibleComponent::AddRadialImpulse(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bVelChange=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592583)

<a id="sym-592670"></a>

## UDestructibleComponent::AddRadialForce

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 122 · prototype

```
void UDestructibleComponent::AddRadialForce(FVector Origin,float Radius,float Strength,ERadialImpulseFalloff Falloff,bool bAccelChange=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592584)

<a id="sym-592671"></a>

## UDestructibleComponent::ReceiveComponentDamage

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 123 · prototype

```
void UDestructibleComponent::ReceiveComponentDamage(float DamageAmount,FDamageEvent const & DamageEvent,AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-0593.md#sym-592585)

<a id="sym-592672"></a>

## UDestructibleComponent::LineTraceComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 125 · prototype

```
bool UDestructibleComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

[Разбор связанной реализации](symbols-0593.md#sym-592607)

<a id="sym-592673"></a>

## UDestructibleComponent::SweepComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 126 · prototype

```
bool UDestructibleComponent::SweepComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FQuat & ShapeWorldRotation,const FCollisionShape & CollisionShape,bool bTraceComplex=false)
```

[Разбор связанной реализации](symbols-0593.md#sym-592608)

<a id="sym-592674"></a>

## UDestructibleComponent::SetEnableGravity

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 127 · prototype

```
void UDestructibleComponent::SetEnableGravity(bool bGravityEnabled)
```

[Разбор связанной реализации](symbols-0593.md#sym-592611)

<a id="sym-592675"></a>

## UDestructibleComponent::WakeRigidBody

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 129 · prototype

```
void UDestructibleComponent::WakeRigidBody(FName BoneName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592609)

<a id="sym-592676"></a>

## UDestructibleComponent::SetSimulatePhysics

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 130 · prototype

```
void UDestructibleComponent::SetSimulatePhysics(bool bSimulate)
```

[Разбор связанной реализации](symbols-0593.md#sym-592610)

<a id="sym-592677"></a>

## UDestructibleComponent::SetMaterial

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 132 · prototype

```
void UDestructibleComponent::SetMaterial(int32 ElementIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0593.md#sym-592617)

<a id="sym-592678"></a>

## UDestructibleComponent::SetCollisionEnabled

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 133 · prototype

```
void UDestructibleComponent::SetCollisionEnabled(ECollisionEnabled::Type NewType)
```

[Разбор связанной реализации](symbols-0593.md#sym-592615)

<a id="sym-592679"></a>

## UDestructibleComponent::SetCollisionProfileName

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 134 · prototype

```
void UDestructibleComponent::SetCollisionProfileName(FName InCollisionProfileName,bool bUpdateOverlaps=true)
```

[Разбор связанной реализации](symbols-0593.md#sym-592616)

<a id="sym-592680"></a>

## UDestructibleComponent::OnActorEnableCollisionChanged

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 135 · prototype

```
void UDestructibleComponent::OnActorEnableCollisionChanged()
```

[Разбор связанной реализации](symbols-0593.md#sym-592614)

<a id="sym-592681"></a>

## UDestructibleComponent::SetCollisionResponseToChannel

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 137 · prototype

```
void UDestructibleComponent::SetCollisionResponseToChannel(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-0593.md#sym-592603)

<a id="sym-592682"></a>

## UDestructibleComponent::SetCollisionResponseToAllChannels

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 138 · prototype

```
void UDestructibleComponent::SetCollisionResponseToAllChannels(ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-0593.md#sym-592604)

<a id="sym-592683"></a>

## UDestructibleComponent::SetCollisionResponseToChannels

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 139 · prototype

```
void UDestructibleComponent::SetCollisionResponseToChannels(const FCollisionResponseContainer & NewReponses)
```

[Разбор связанной реализации](symbols-0593.md#sym-592605)

<a id="sym-592684"></a>

## UDestructibleComponent::ShouldUpdateTransform

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 143 · prototype

```
bool UDestructibleComponent::ShouldUpdateTransform(bool bLODHasChanged) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592606)

Комментарий исходника

```
~ Begin SkinnedMeshComponent Interface.
```

<a id="sym-592685"></a>

## UDestructibleComponent::RefreshBoneTransforms

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 144 · prototype

```
void UDestructibleComponent::RefreshBoneTransforms(FActorComponentTickFunction * TickFunction=NULL)
```

[Разбор связанной реализации](symbols-0593.md#sym-592589)

<a id="sym-592686"></a>

## UDestructibleComponent::SetSkeletalMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 145 · prototype

```
void UDestructibleComponent::SetSkeletalMesh(USkeletalMesh * InSkelMesh,bool bReinitPose=true)
```

[Разбор связанной реализации](symbols-0593.md#sym-592592)

<a id="sym-592687"></a>

## UDestructibleComponent::GetSocketTransform

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 146 · prototype

```
FTransform UDestructibleComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592593)

<a id="sym-592688"></a>

## UDestructibleComponent::SetChunkVisible

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 156 · prototype

```
void UDestructibleComponent::SetChunkVisible(int32 ChunkIndex,bool bInVisible)
```

[Разбор связанной реализации](symbols-0593.md#sym-592594)

Комментарий исходника

```
This method makes a chunk (fractured piece) visible or invisible.

@param ChunkIndex - Which chunk to affect.  ChunkIndex must lie in the range: 0 <= ChunkIndex < ((DestructibleMesh*)USkeletalMesh)->ApexDestructibleAsset->chunkCount().
@param bVisible - If true, the chunk will be made visible.  Otherwise, the chunk is made invisible.
```

<a id="sym-592689"></a>

## UDestructibleComponent::SetChunkWorldRT

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 165 · prototype

```
void UDestructibleComponent::SetChunkWorldRT(int32 ChunkIndex,const FQuat & WorldRotation,const FVector & WorldTranslation)
```

[Разбор связанной реализации](symbols-0593.md#sym-592596)

Комментарий исходника

```
This method sets a chunk's (fractured piece's) world rotation and translation.

@param ChunkIndex - Which chunk to affect.  ChunkIndex must lie in the range: 0 <= ChunkIndex < ((DestructibleMesh*)USkeletalMesh)->ApexDestructibleAsset->chunkCount().
@param WorldRotation - The orientation to give to the chunk in world space, represented as a quaternion.
@param WorldRotation - The world space position to give to the chunk.
```

<a id="sym-592690"></a>

## UDestructibleComponent::DoCustomNavigableGeometryExport

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 169 · prototype

```
bool UDestructibleComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592599)

<a id="sym-592691"></a>

## UDestructibleComponent::ChunkIdxToBoneIdx

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 171 · function

```
int32 UDestructibleComponent::ChunkIdxToBoneIdx(int32 ChunkIdx)
```

AST · строки 171–171

```
171 Возвращает ChunkIdx + 1
```

<a id="sym-592692"></a>

## UDestructibleComponent::BoneIdxToChunkIdx

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 172 · function

```
int32 UDestructibleComponent::BoneIdxToChunkIdx(int32 BoneIdx)
```

Возвращает результат FMath::Max с аргументами BoneIdx - 1, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает FMath::Max(BoneIdx - 1, 0)
```

<a id="sym-592693"></a>

## UDestructibleComponent::SetChunksWorldTM

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 176 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UDestructibleComponent::SetChunksWorldTM(const TArray<FUpdateChunksInfo> & UpdateInfos)
```

[Разбор связанной реализации](symbols-0593.md#sym-592595)

<a id="sym-592694"></a>

## UDestructibleComponent::IsFracturedOrInitiallyStatic

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 179 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UDestructibleComponent::IsFracturedOrInitiallyStatic() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592586)

<a id="sym-592695"></a>

## UDestructibleComponent::ExecuteOnPhysicsReadOnly

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 182 · prototype

```
bool UDestructibleComponent::ExecuteOnPhysicsReadOnly(TFunctionRef<void ()> Func) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592587)

Комментарий исходника

```
Obtains the appropriate PhysX scene lock for READING and executes the passed in lambda.
```

<a id="sym-592696"></a>

## UDestructibleComponent::ExecuteOnPhysicsReadWrite

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleComponent.h, строка 185 · prototype

```
bool UDestructibleComponent::ExecuteOnPhysicsReadWrite(TFunctionRef<void ()> Func) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592588)

Комментарий исходника

```
Obtains the appropriate PhysX scene lock for WRITING and executes the passed in lambda.
```

<a id="sym-592697"></a>

## FFractureMaterial::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 33 · prototype

```
FFractureMaterial::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592698"></a>

## FFractureMaterial::FFractureMaterial

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 71 · function

```
FFractureMaterial::FFractureMaterial()
```

AST · строки 71–77

```
72 Инициализирует — : UVScale(100.0f, 100.0f) , UVOffset(0.0f, 0.0f) , Tangent(0.0f, 0.0f, 0.0f) , UAngle(0.0f) , InteriorElementIndex(-1)
77 Пустое тело функции.
```

<a id="sym-592699"></a>

## FDestructibleChunkParameters::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 85 · prototype

```
FDestructibleChunkParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592700"></a>

## FDestructibleChunkParameters::FDestructibleChunkParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 122 · function

```
FDestructibleChunkParameters::FDestructibleChunkParameters()
```

AST · строки 122–127

```
123 Инициализирует — : bIsSupportChunk(false) , bDoNotFracture(false) , bDoNotDamage(false) , bDoNotCrumble(false)
127 Пустое тело функции.
```

<a id="sym-592701"></a>

## UDestructibleFractureSettings::~UDestructibleFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 141 · prototype

```
UDestructibleFractureSettings::~UDestructibleFractureSettings()
```

[Разбор связанной реализации](symbols-0593.md#sym-592618)

Комментарий исходника

```
Destructor. Defined to avoid compilation errors on clang where the UHT generated CPP file 
	ends up instantiating destructors for member variables without full type information
```

<a id="sym-592702"></a>

## UDestructibleFractureSettings::UDestructibleFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 144 · prototype

```
UDestructibleFractureSettings::UDestructibleFractureSettings(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0593.md#sym-592621)

Комментарий исходника

```
DO NOT USE. This constructor is for internal usage only for hot-reload purposes.
```

<a id="sym-592703"></a>

## UDestructibleFractureSettings::PostInitProperties

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 179 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDestructibleFractureSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0593.md#sym-592623)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-592704"></a>

## UDestructibleFractureSettings::BeginDestroy

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 180 · prototype

```
void UDestructibleFractureSettings::BeginDestroy()
```

[Разбор связанной реализации](symbols-0593.md#sym-592624)

<a id="sym-592705"></a>

## UDestructibleFractureSettings::Serialize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleFractureSettings.h, строка 181 · prototype

```
void UDestructibleFractureSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0593.md#sym-592622)

<a id="sym-592706"></a>

## FDestructibleDepthParameters::FDestructibleDepthParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 43 · function

```
FDestructibleDepthParameters::FDestructibleDepthParameters()
```

AST · строки 43–45

```
44 Инициализирует — : ImpactDamageOverride(IDO_None)
45 Пустое тело функции.
```

<a id="sym-592707"></a>

## FDestructibleParametersFlag::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 53 · prototype

```
FDestructibleParametersFlag::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592708"></a>

## FDestructibleParametersFlag::FDestructibleParametersFlag

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 135 · function

```
FDestructibleParametersFlag::FDestructibleParametersFlag()
```

AST · строки 135–145

```
136 Инициализирует — : bAccumulateDamage(false) , bAssetDefinedSupport(false) , bWorldSupport(false) , bDebrisTimeout(false) , bDebrisMaxSeparation(false) , bCrumbleSmallestChunks(false) , bAccurateRaycasts(false) , bUseValidBounds(false) , bFormExtendedStructures(false)
145 Пустое тело функции.
```

<a id="sym-592709"></a>

## FDestructibleDamageParameters::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 153 · prototype

```
FDestructibleDamageParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592710"></a>

## FDestructibleDamageParameters::FDestructibleDamageParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 201 · function

```
FDestructibleDamageParameters::FDestructibleDamageParameters()
```

AST · строки 201–209

```
202 Инициализирует — : DamageThreshold(1.0f) , DamageSpread(0.1f) , bEnableImpactDamage(false) , ImpactDamage(0.1f) , DefaultImpactDamageDepth(0.f) , bCustomImpactResistance(false) , ImpactResistance(1.f)
209 Пустое тело функции.
```

<a id="sym-592711"></a>

## FDestructibleDebrisParameters::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 217 · prototype

```
FDestructibleDebrisParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592712"></a>

## FDestructibleDebrisParameters::FDestructibleDebrisParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 257 · function

```
FDestructibleDebrisParameters::FDestructibleDebrisParameters()
```

AST · строки 257–263

```
258 Инициализирует — : DebrisLifetimeMin(1.0f) , DebrisLifetimeMax(10.0f) , DebrisMaxSeparationMin(1.0f) , DebrisMaxSeparationMax(10.0f) , ValidBounds(FVector(-500000.0f), FVector(500000.0f))
263 Пустое тело функции.
```

<a id="sym-592713"></a>

## FDestructibleAdvancedParameters::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 271 · prototype

```
FDestructibleAdvancedParameters::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592714"></a>

## FDestructibleAdvancedParameters::FDestructibleAdvancedParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 304 · function

```
FDestructibleAdvancedParameters::FDestructibleAdvancedParameters()
```

AST · строки 304–309

```
305 Инициализирует — : DamageCap(0) , ImpactVelocityThreshold(0) , MaxChunkSpeed(0) , FractureImpulseScale(0)
309 Пустое тело функции.
```

<a id="sym-592715"></a>

## FDestructibleSpecialHierarchyDepths::GENERATED_USTRUCT_BODY

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 317 · prototype

```
FDestructibleSpecialHierarchyDepths::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592716"></a>

## FDestructibleSpecialHierarchyDepths::FDestructibleSpecialHierarchyDepths

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 359 · function

```
FDestructibleSpecialHierarchyDepths::FDestructibleSpecialHierarchyDepths()
```

AST · строки 359–365

```
360 Инициализирует — : SupportDepth(0) , MinimumFractureDepth(0) , bEnableDebris(false) , DebrisDepth(-1) , EssentialDepth(0)
365 Пустое тело функции.
```

<a id="sym-592717"></a>

## UDestructibleMesh::PostLoad

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 447 · prototype

```
void UDestructibleMesh::PostLoad()
```

[Разбор связанной реализации](symbols-0593.md#sym-592626)

<a id="sym-592718"></a>

## UDestructibleMesh::Serialize

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 448 · prototype

```
void UDestructibleMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0593.md#sym-592634)

<a id="sym-592719"></a>

## UDestructibleMesh::FinishDestroy

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 449 · prototype

```
void UDestructibleMesh::FinishDestroy()
```

[Разбор связанной реализации](symbols-0593.md#sym-592635)

<a id="sym-592720"></a>

## UDestructibleMesh::PreEditChange

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 451 · prototype

```
void UDestructibleMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0593.md#sym-592627)

<a id="sym-592721"></a>

## UDestructibleMesh::HasCustomActorFactory

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 453 · function

```
bool UDestructibleMesh::HasCustomActorFactory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 453–456

```
455 Возвращает true
```

<a id="sym-592722"></a>

## UDestructibleMesh::HasCustomActorReimportFactory

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 458 · function

```
bool UDestructibleMesh::HasCustomActorReimportFactory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 458–461

```
460 Возвращает true
```

<a id="sym-592723"></a>

## UDestructibleMesh::LoadDefaultDestructibleParametersFromApexAsset

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 467 · prototype

```
void UDestructibleMesh::LoadDefaultDestructibleParametersFromApexAsset()
```

[Разбор связанной реализации](symbols-0593.md#sym-592636)

Комментарий исходника

```
Fills DefaultDestructibleParameters with parameters from the NxDestructibleAsset.
```

<a id="sym-592724"></a>

## UDestructibleMesh::CreateFractureSettings

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 472 · prototype

```
void UDestructibleMesh::CreateFractureSettings()
```

[Разбор связанной реализации](symbols-0593.md#sym-592637)

Комментарий исходника

```
Create DestructibleFractureSettings for this DestructibleMesh if it doesn't have one.
```

<a id="sym-592725"></a>

## UDestructibleMesh::BuildFractureSettingsFromStaticMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 480 · prototype

```
bool UDestructibleMesh::BuildFractureSettingsFromStaticMesh(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0593.md#sym-592638)

Комментарий исходника

```
Imports FractureSettings data from a StaticMesh

@param StaticMesh The StaticMesh to import
@return true on success, false otherwise.
```

<a id="sym-592726"></a>

## UDestructibleMesh::BuildFromStaticMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 488 · prototype

```
bool UDestructibleMesh::BuildFromStaticMesh(UStaticMesh & StaticMesh)
```

[Разбор связанной реализации](symbols-0593.md#sym-592639)

Комментарий исходника

```
Initializes this DestructibleMesh from a StaticMesh.

@param StaticMesh The StaticMesh to import
@return true on success, false otherwise.
```

<a id="sym-592727"></a>

## UDestructibleMesh::SetupChunksFromStaticMeshes

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 497 · prototype

```
bool UDestructibleMesh::SetupChunksFromStaticMeshes(const TArray<UStaticMesh * > & ChunkMeshes)
```

[Разбор связанной реализации](symbols-0593.md#sym-592640)

Комментарий исходника

```
Initialized this DestructibleMesh from the StaticMesh it was created from and the passed
in ChunkMeshes to build the level 1 chunks from.

@param ChunkMeshes Meshes to build the level1 chunks from
@return true on success, false otherwise.
```

<a id="sym-592728"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ApexDestruction/Source/ApexDestruction/Public/DestructibleMesh.h, строка 500 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDestructible,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-592729"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDestructibleFactories,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592730"></a>

## UActorFactoryDestructible::UActorFactoryDestructible

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.cpp, строка 16 · function

```
UActorFactoryDestructible::UActorFactoryDestructible(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–25

```
17 Инициализирует — : Super(ObjectInitializer)
19 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NewActorClass = ADestructibleActor::StaticClass();
21 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DisplayName = LOCTEXT("DestructibleDisplayName", "Destructible");
24 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-592731"></a>

## UActorFactoryDestructible::CanCreateActorFrom

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.cpp, строка 27 · function

```
bool UActorFactoryDestructible::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST с фрагментами · строки 27–37

```
29 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UDestructibleMesh::StaticClass()))
32 Записывает в OutErrorMsg значение NSLOCTEXT("CanCreateActor", "NoDestructibleMeshSpecified", "No destructible mesh was specified.")
33 Возвращает false
35 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-592732"></a>

## UActorFactoryDestructible::PostSpawnActor

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.cpp, строка 39 · function

```
void UActorFactoryDestructible::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST с фрагментами · строки 39–56

```
41 Вызывает Super::PostSpawnActor(Asset, NewActor)
43 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UDestructibleMesh* DestructibleMesh = CastChecked<UDestructibleMesh>(Asset);
45 Объявляет — ADestructibleActor* NewDestructibleActor = CastChecked<ADestructibleActor>(NewActor);
48 Вызывает NewDestructibleActor->GetDestructibleComponent()->UnregisterComponent()
51 Вызывает NewDestructibleActor->GetDestructibleComponent()->SetSkeletalMesh(DestructibleMesh)
54 Вызывает NewDestructibleActor->GetDestructibleComponent()->RegisterComponent()
55 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592733"></a>

## UActorFactoryDestructible::GetAssetFromActorInstance

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.cpp, строка 58 · function

```
UObject * UActorFactoryDestructible::GetAssetFromActorInstance(AActor * Instance)
```

AST с фрагментами · строки 58–67

```
60 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(Instance->IsA(NewActorClass));
62 Объявляет — ADestructibleActor* DA = CastChecked<ADestructibleActor>(Instance);
64 Вызывает check(DA->GetDestructibleComponent())
65 Возвращает DA->GetDestructibleComponent()->SkeletalMesh
66 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592734"></a>

## UActorFactoryDestructible::AlignObjectToSurfaceNormal

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.cpp, строка 69 · function

```
FQuat UActorFactoryDestructible::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 69–73

```
72 Возвращает FindActorAlignmentRotation(ActorRotation, FVector(0.f, 0.f, 1.f), InSurfaceNormal)
```

<a id="sym-592735"></a>

## UActorFactoryDestructible::PostSpawnActor

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.h, строка 18 · prototype

```
void UActorFactoryDestructible::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0593.md#sym-592732)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-592736"></a>

## UActorFactoryDestructible::CanCreateActorFrom

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.h, строка 19 · prototype

```
bool UActorFactoryDestructible::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0593.md#sym-592731)

<a id="sym-592737"></a>

## UActorFactoryDestructible::GetAssetFromActorInstance

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.h, строка 20 · prototype

```
UObject * UActorFactoryDestructible::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0593.md#sym-592733)

<a id="sym-592738"></a>

## UActorFactoryDestructible::AlignObjectToSurfaceNormal

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ActorFactoryDestructible.h, строка 21 · prototype

```
FQuat UActorFactoryDestructible::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592734)

<a id="sym-592739"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ApexDestructionEditorModule.cpp, строка 9 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IMPLEMENT_MODULE(FDestructibleMeshEditorModule,ApexDestructionEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592740"></a>

## FDestructibleMeshEditorModule::StartupModule

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ApexDestructionEditorModule.cpp, строка 14 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDestructibleMeshEditorModule::StartupModule()
```

AST с фрагментами · строки 14–27

```
17 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
19 Записывает в AssetAction значение MakeShareable(new FAssetTypeActions_DestructibleMesh)
20 Вызывает AssetTools.RegisterAssetTypeActions(AssetAction.ToSharedRef())
21 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UThumbnailManager::Get().RegisterCustomRenderer(UDestructibleMesh::StaticClass(), UDestructibleMeshThumbnailRenderer::StaticClass());
24 Записывает в DestructibleMeshComponentBroker значение MakeShareable(new FDestructibleMeshComponentBroker)
25 Вызывает FComponentAssetBrokerage::RegisterBroker(DestructibleMeshComponentBroker, UDestructibleComponent::StaticClass(), false, true)
26 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592741"></a>

## FDestructibleMeshEditorModule::ShutdownModule

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ApexDestructionEditorModule.cpp, строка 29 · function

```
void FDestructibleMeshEditorModule::ShutdownModule()
```

AST с фрагментами · строки 29–44

```
31 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (FModuleManager::Get().IsModuleLoaded("AssetTools"))
34 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
35 Вызывает AssetTools.UnregisterAssetTypeActions(AssetAction.ToSharedRef())
38 Если (UObjectInitialized())
40   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UDestructibleMesh::StaticClass())
41   Вызывает FComponentAssetBrokerage::UnregisterBroker(DestructibleMeshComponentBroker)
43 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592742"></a>

## FDestructibleMeshEditorModule::StartupModule

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ApexDestructionEditorModule.h, строка 29 · prototype

```
void FDestructibleMeshEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592740)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-592743"></a>

## FDestructibleMeshEditorModule::ShutdownModule

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/ApexDestructionEditorModule.h, строка 30 · prototype

```
void FDestructibleMeshEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592741)

<a id="sym-592744"></a>

## FAssetTypeActions_DestructibleMesh::GetSupportedClass

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.cpp, строка 9 · function

```
UClass * FAssetTypeActions_DestructibleMesh::GetSupportedClass() const
```

AST с фрагментами · строки 9–14

```
11 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UDestructibleMesh::StaticClass();
13 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592745"></a>

## FAssetTypeActions_DestructibleMesh::OpenAssetEditor

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.cpp, строка 16 · function

```
void FAssetTypeActions_DestructibleMesh::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 16–30

```
17 Пустое тело функции.
```

<a id="sym-592746"></a>

## FAssetTypeActions_DestructibleMesh::GetName

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.h, строка 11 · function

```
FText FAssetTypeActions_DestructibleMesh::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_DestructibleMesh", "Destructible Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–11

```
11 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_DestructibleMesh", "Destructible Mesh")
```

<a id="sym-592747"></a>

## FAssetTypeActions_DestructibleMesh::GetTypeColor

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.h, строка 12 · function

```
FColor FAssetTypeActions_DestructibleMesh::GetTypeColor() const
```

Возвращает результат FColor с аргументами 200,128,128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает FColor(200,128,128)
```

<a id="sym-592748"></a>

## FAssetTypeActions_DestructibleMesh::GetSupportedClass

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.h, строка 13 · prototype

```
UClass * FAssetTypeActions_DestructibleMesh::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592744)

<a id="sym-592749"></a>

## FAssetTypeActions_DestructibleMesh::GetCategories

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.h, строка 14 · function

```
uint32 FAssetTypeActions_DestructibleMesh::GetCategories()
```

AST · строки 14–14

```
14 Возвращает EAssetTypeCategories::Physics
```

<a id="sym-592750"></a>

## FAssetTypeActions_DestructibleMesh::OpenAssetEditor

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.h, строка 15 · prototype

```
void FAssetTypeActions_DestructibleMesh::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0593.md#sym-592745)

<a id="sym-592751"></a>

## FAssetTypeActions_DestructibleMesh::IsImportedAsset

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/AssetTypeActions_DestructibleMesh.h, строка 16 · function

```
bool FAssetTypeActions_DestructibleMesh::IsImportedAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-592752"></a>

## FDestructibleMeshComponentBroker::GetSupportedAssetClass

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshComponentBroker.h, строка 15 · function

```
UClass * FDestructibleMeshComponentBroker::GetSupportedAssetClass()
```

Возвращает результат UDestructibleMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UDestructibleMesh::StaticClass()
```

<a id="sym-592753"></a>

## FDestructibleMeshComponentBroker::AssignAssetToComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshComponentBroker.h, строка 20 · function

```
bool FDestructibleMeshComponentBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 20–34

```
22 Если (UDestructibleComponent* DestMeshComp = Cast<UDestructibleComponent>(InComponent))
24   Объявляет — UDestructibleMesh* DMesh = Cast<UDestructibleMesh>(InAsset);
26   Если (DMesh)
28     Вызывает DestMeshComp->SetDestructibleMesh(DMesh)
29     Возвращает true
33 Возвращает false
```

<a id="sym-592754"></a>

## FDestructibleMeshComponentBroker::GetAssetFromComponent

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshComponentBroker.h, строка 36 · function

```
UObject * FDestructibleMeshComponentBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 36–43

```
38 Если (UDestructibleComponent* DestMeshComp = Cast<UDestructibleComponent>(InComponent))
40   Возвращает DestMeshComp->GetDestructibleMesh()
42 Возвращает NULL
```

<a id="sym-592755"></a>

## UDestructibleMeshThumbnailRenderer::UDestructibleMeshThumbnailRenderer

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailRenderer.cpp, строка 10 · function

```
UDestructibleMeshThumbnailRenderer::UDestructibleMeshThumbnailRenderer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ThumbnailScene значение nullptr
```

<a id="sym-592756"></a>

## UDestructibleMeshThumbnailRenderer::Draw

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailRenderer.cpp, строка 16 · function

```
void UDestructibleMeshThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget * RenderTarget,FCanvas * Canvas,bool bAdditionalViewFamily)
```

AST с фрагментами · строки 16–40

```
18 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UDestructibleMesh* DestructibleMesh = Cast<UDestructibleMesh>(Object);
20 Если (DestructibleMesh != nullptr)
22   Если ( ThumbnailScene == nullptr )
24     Записывает в ThumbnailScene значение new FDestructibleMeshThumbnailScene()
27   Вызывает ThumbnailScene->SetDestructibleMesh(DestructibleMesh)
28   Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues( RenderTarget, ThumbnailScene->GetScene(), FEngineShowFlags(ESFIM_Game) ) .SetTime(UThumbnailRenderer::GetTime()) .SetAdditionalViewFamily(bAdditionalViewFamily));
32   Вызывает ViewFamily.EngineShowFlags.DisableAdvancedFeatures()
33   Записывает в ViewFamily.EngineShowFlags.MotionBlur значение 0
34   Записывает в ViewFamily.EngineShowFlags.LOD значение 0
36   Вызывает RenderViewFamily(Canvas, &ViewFamily, ThumbnailScene->CreateView(&ViewFamily, X, Y, Width, Height))
37   Вызывает ThumbnailScene->SetDestructibleMesh(nullptr)
39 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592757"></a>

## UDestructibleMeshThumbnailRenderer::BeginDestroy

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailRenderer.cpp, строка 42 · function

```
void UDestructibleMeshThumbnailRenderer::BeginDestroy()
```

AST · строки 42–51

```
44 Если ( ThumbnailScene != nullptr )
46   Операция — delete ThumbnailScene
47   Записывает в ThumbnailScene значение nullptr
50 Вызывает Super::BeginDestroy()
```

<a id="sym-592758"></a>

## UDestructibleMeshThumbnailRenderer::Draw

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailRenderer.h, строка 23 · prototype

```
void UDestructibleMeshThumbnailRenderer::Draw(UObject * Object,int32 X,int32 Y,uint32 Width,uint32 Height,FRenderTarget *,FCanvas * Canvas,bool bAdditionalViewFamily)
```

[Разбор связанной реализации](symbols-0593.md#sym-592756)

Комментарий исходника

```
Begin UThumbnailRenderer Object
```

<a id="sym-592759"></a>

## UDestructibleMeshThumbnailRenderer::BeginDestroy

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailRenderer.h, строка 27 · prototype

```
void UDestructibleMeshThumbnailRenderer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0593.md#sym-592757)

Комментарий исходника

```
UObject implementation
```

<a id="sym-592760"></a>

## FDestructibleMeshThumbnailScene::FDestructibleMeshThumbnailScene

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailScene.cpp, строка 15 · function

```
FDestructibleMeshThumbnailScene::FDestructibleMeshThumbnailScene()
```

AST с фрагментами · строки 15–31

```
16 Инициализирует — : FThumbnailPreviewScene()
18 Записывает в bForceAllUsedMipsResident значение false
21 Объявляет — FActorSpawnParameters SpawnInfo;
22 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
23 Записывает в SpawnInfo.bNoFail значение true
24 Записывает в SpawnInfo.ObjectFlags значение RF_Transient
26 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PreviewActor = GetWorld()->SpawnActor<ADestructibleActor>(SpawnInfo);
28 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PreviewActor->SetActorEnableCollision(false);
```

<a id="sym-592761"></a>

## FDestructibleMeshThumbnailScene::SetDestructibleMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailScene.cpp, строка 34 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDestructibleMeshThumbnailScene::SetDestructibleMesh(UDestructibleMesh * InMesh)
```

AST · строки 34–51

```
36 Вызывает PreviewActor->GetDestructibleComponent()->OverrideMaterials.Empty()
37 Вызывает PreviewActor->GetDestructibleComponent()->SetDestructibleMesh(InMesh)
39 Если (InMesh)
41   Объявляет — FTransform MeshTransform = FTransform::Identity;
43   Вызывает PreviewActor->SetActorLocation(FVector(0, 0, 0), false)
44   Вызывает PreviewActor->GetDestructibleComponent()->UpdateBounds()
47   Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetDestructibleComponent()->Bounds);
48   Вызывает PreviewActor->SetActorLocation(-PreviewActor->GetDestructibleComponent()->Bounds.Origin + FVector(0, 0, BoundsZOffset), false)
49   Вызывает PreviewActor->GetDestructibleComponent()->RecreateRenderState_Concurrent()
```

<a id="sym-592762"></a>

## FDestructibleMeshThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailScene.cpp, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDestructibleMeshThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

AST с фрагментами · строки 54–88

```
56 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(PreviewActor->GetDestructibleComponent());
58 Вызывает check(PreviewActor->GetDestructibleComponent()->GetDestructibleMesh())
59 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const float HalfFOVRadians = FMath::DegreesToRadians<float>(InFOVDegrees) * 0.5f;
63 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // No need to add extra size to view slightly outside of the sphere to compensate for perspective since skeletal meshes already buffer bounds. const float HalfMeshSize = PreviewActor->GetDestructibleComponent()->Bounds.SphereRadius;
66 Объявляет — const float BoundsZOffset = GetBoundsZOffset(PreviewActor->GetDestructibleComponent()->Bounds);
67 Объявляет — const float TargetDistance = HalfMeshSize / FMath::Tan(HalfFOVRadians);
69 Объявляет — USceneThumbnailInfo* ThumbnailInfo = Cast<USceneThumbnailInfo>(PreviewActor->GetDestructibleComponent()->DestructibleMesh_DEPRECATED->GetThumbnailInfo());
70 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
79 Операция — else { ThumbnailInfo = USceneThumbnailInfo::StaticClass()->GetDefaultObject<USceneThumbnailInfo>()
```

<a id="sym-592763"></a>

## FDestructibleMeshThumbnailScene::FDestructibleMeshThumbnailScene

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailScene.h, строка 17 · prototype

```
FDestructibleMeshThumbnailScene::FDestructibleMeshThumbnailScene()
```

[Разбор связанной реализации](symbols-0593.md#sym-592760)

Комментарий исходника

```
Constructor
```

<a id="sym-592764"></a>

## FDestructibleMeshThumbnailScene::SetDestructibleMesh

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailScene.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDestructibleMeshThumbnailScene::SetDestructibleMesh(class UDestructibleMesh * InMesh)
```

[Разбор связанной реализации](symbols-0593.md#sym-592761)

Комментарий исходника

```
Sets the skeletal mesh to use in the next CreateView()
```

<a id="sym-592765"></a>

## FDestructibleMeshThumbnailScene::GetViewMatrixParameters

Plugins/Runtime/ApexDestruction/Source/ApexDestructionEditor/Private/DestructibleMeshThumbnailScene.h, строка 26 · prototype

```
void FDestructibleMeshThumbnailScene::GetViewMatrixParameters(const float InFOVDegrees,FVector & OutOrigin,float & OutOrbitPitch,float & OutOrbitYaw,float & OutOrbitZoom) const
```

[Разбор связанной реализации](symbols-0593.md#sym-592762)

Комментарий исходника

```
FThumbnailPreviewScene implementation
```

<a id="sym-592766"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::UAppleImageUtilsBaseAsyncTaskBlueprintProxy

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsBlueprintProxy.cpp, строка 8 · function

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy::UAppleImageUtilsBaseAsyncTaskBlueprintProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer) , bShouldTick(true)
11 Пустое тело функции.
```

<a id="sym-592767"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::Tick

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsBlueprintProxy.cpp, строка 14 · function

```
void UAppleImageUtilsBaseAsyncTaskBlueprintProxy::Tick(float DeltaTime)
```

AST · строки 14–40

```
16 Если (!ConversionTask.IsValid())
18   Записывает в ConversionResult.Error значение TEXT("Invalid conversion task")
19   Записывает в bShouldTick значение false
20   Вызывает OnFailure.Broadcast(ConversionResult)
21   Завершает вызов без значения
24 Если (ConversionTask->IsDone())
26   Записывает в bShouldTick значение false
28   Если (!ConversionTask->HadError())
30     Записывает в ConversionResult.Error значение TEXT("Success")
31     Записывает в ConversionResult.ImageData значение ConversionTask->GetData()
32     Вызывает OnSuccess.Broadcast(ConversionResult)
34   Иначе
36     Записывает в ConversionResult.Error значение ConversionTask->GetErrorReason()
37     Вызывает OnFailure.Broadcast(ConversionResult)
```

<a id="sym-592768"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsBlueprintProxy.cpp, строка 42 · function

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToJPEG(UTexture * SourceImage,int32 Quality,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 42–50

```
44 Объявляет — UAppleImageUtilsBaseAsyncTaskBlueprintProxy* Proxy = NewObject<UAppleImageUtilsBaseAsyncTaskBlueprintProxy>();
45 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
47 Записывает в Proxy->ConversionTask значение IAppleImageUtilsPlugin::Get().ConvertToJPEG(SourceImage, Quality, bWantColor, bUseGpu, Scale, Rotate)
49 Возвращает Proxy
```

<a id="sym-592769"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsBlueprintProxy.cpp, строка 52 · function

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToHEIF(UTexture * SourceImage,int32 Quality,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 52–60

```
54 Объявляет — UAppleImageUtilsBaseAsyncTaskBlueprintProxy* Proxy = NewObject<UAppleImageUtilsBaseAsyncTaskBlueprintProxy>();
55 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
57 Записывает в Proxy->ConversionTask значение IAppleImageUtilsPlugin::Get().ConvertToHEIF(SourceImage, Quality, bWantColor, bUseGpu, Scale, Rotate)
59 Возвращает Proxy
```

<a id="sym-592770"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsBlueprintProxy.cpp, строка 62 · function

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToTIFF(UTexture * SourceImage,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 62–70

```
64 Объявляет — UAppleImageUtilsBaseAsyncTaskBlueprintProxy* Proxy = NewObject<UAppleImageUtilsBaseAsyncTaskBlueprintProxy>();
65 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
67 Записывает в Proxy->ConversionTask значение IAppleImageUtilsPlugin::Get().ConvertToTIFF(SourceImage, bWantColor, bUseGpu, Scale, Rotate)
69 Возвращает Proxy
```

<a id="sym-592771"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsBlueprintProxy.cpp, строка 72 · function

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToPNG(UTexture * SourceImage,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 72–80

```
74 Объявляет — UAppleImageUtilsBaseAsyncTaskBlueprintProxy* Proxy = NewObject<UAppleImageUtilsBaseAsyncTaskBlueprintProxy>();
75 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
77 Записывает в Proxy->ConversionTask значение IAppleImageUtilsPlugin::Get().ConvertToPNG(SourceImage, bWantColor, bUseGpu, Scale, Rotate)
79 Возвращает Proxy
```

<a id="sym-592772"></a>

## FAppleImageUtilsPlugin::StartupModule

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 24 · prototype

```
void FAppleImageUtilsPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592784)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-592773"></a>

## FAppleImageUtilsPlugin::ShutdownModule

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 25 · prototype

```
void FAppleImageUtilsPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592785)

<a id="sym-592774"></a>

## FAppleImageUtilsPlugin::ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 27 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToJPEG(UTexture * SourceImage,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592799)

<a id="sym-592775"></a>

## FAppleImageUtilsPlugin::ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 28 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToHEIF(UTexture * SourceImage,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592801)

<a id="sym-592776"></a>

## FAppleImageUtilsPlugin::ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 29 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToPNG(UTexture * SourceImage,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592803)

<a id="sym-592777"></a>

## FAppleImageUtilsPlugin::ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 30 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToTIFF(UTexture * SourceImage,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592805)

<a id="sym-592778"></a>

## FAppleImageUtilsPlugin::UTexture2DToCGImage

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 32 · prototype

```
CGImageRef FAppleImageUtilsPlugin::UTexture2DToCGImage(UTexture2D * Source)
```

[Разбор связанной реализации](symbols-0593.md#sym-592807)

<a id="sym-592779"></a>

## FAppleImageUtilsPlugin::ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 33 · prototype

```
void FAppleImageUtilsPlugin::ConvertToJPEG(CIImage * SourceImage,TArray<uint8> & OutBytes,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592808)

<a id="sym-592780"></a>

## FAppleImageUtilsPlugin::ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 35 · prototype

```
void FAppleImageUtilsPlugin::ConvertToHEIF(CIImage * SourceImage,TArray<uint8> & OutBytes,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592809)

<a id="sym-592781"></a>

## FAppleImageUtilsPlugin::ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 36 · prototype

```
void FAppleImageUtilsPlugin::ConvertToPNG(CIImage * SourceImage,TArray<uint8> & OutBytes,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592810)

<a id="sym-592782"></a>

## FAppleImageUtilsPlugin::ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 37 · prototype

```
void FAppleImageUtilsPlugin::ConvertToTIFF(CIImage * SourceImage,TArray<uint8> & OutBytes,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592811)

<a id="sym-592783"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 42 · prototype

```
IMPLEMENT_MODULE(FAppleImageUtilsPlugin,AppleImageUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592784"></a>

## FAppleImageUtilsPlugin::StartupModule

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 44 · function

```
void FAppleImageUtilsPlugin::StartupModule()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-592785"></a>

## FAppleImageUtilsPlugin::ShutdownModule

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 48 · function

```
void FAppleImageUtilsPlugin::ShutdownModule()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-592786"></a>

## FAppleImageUtilsFailedConversionTask::FAppleImageUtilsFailedConversionTask

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 56 · function

```
FAppleImageUtilsFailedConversionTask::FAppleImageUtilsFailedConversionTask(const FString & InError)
```

AST · строки 56–62

```
56 Инициализирует — : FAppleImageUtilsConversionTaskBase()
59 Записывает в Error значение InError
60 Записывает в bHadError значение true
61 Записывает в bIsDone значение true
```

<a id="sym-592787"></a>

## FAppleImageUtilsFailedConversionTask::GetData

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 64 · function

```
TArray<uint8> FAppleImageUtilsFailedConversionTask::GetData()
```

AST · строки 64–64

```
64 Возвращает TArray<uint8>()
```

<a id="sym-592788"></a>

## FAppleImageUtilsConversionTask::FAppleImageUtilsConversionTask

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 72 · function

```
FAppleImageUtilsConversionTask::FAppleImageUtilsConversionTask(CIImage * InSourceImage)
```

AST · строки 72–78

```
72 Инициализирует — : FAppleImageUtilsConversionTaskBase() , SourceImage(InSourceImage)
76 Вызывает check(InSourceImage != nullptr)
77 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-592789"></a>

## FAppleImageUtilsConversionTask::~FAppleImageUtilsConversionTask

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 80 · function

```
FAppleImageUtilsConversionTask::~FAppleImageUtilsConversionTask()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-592790"></a>

## FAppleImageUtilsConversionTask::GetData

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 89 · function

```
TArray<uint8> FAppleImageUtilsConversionTask::GetData()
```

Возвращает результат MoveTemp с аргументами ConvertedBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает MoveTemp(ConvertedBytes)
```

<a id="sym-592791"></a>

## FAppleImageUtilsConversionTask::GetConvertedImageSize

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 90 · function

```
FIntPoint FAppleImageUtilsConversionTask::GetConvertedImageSize() const
```

AST · строки 90–90

```
90 Возвращает ConvertedImageSize
```

<a id="sym-592792"></a>

## FAppleImageUtilsConversionTask::MarkComplete

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 93 · function

```
void FAppleImageUtilsConversionTask::MarkComplete()
```

AST с фрагментами · строки 93–105

```
95 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_1_0
97   Если (SourceImage != nullptr)
99     Фрагмент с неоднозначным синтаксисом — [SourceImage release]
99     Операция — ;
100     Записывает в SourceImage значение nullptr
103 Записывает в EndTime значение FPlatformTime::Seconds()
104 Записывает в bIsDone значение true
```

<a id="sym-592793"></a>

## ToQualityDictionary

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 119 · function

```
NSDictionary * ToQualityDictionary(int32 Quality)
```

AST с фрагментами · строки 119–127

```
122 Записывает в Quality значение FMath::Clamp(Quality, 0, 100)
123 Объявляет — float QualityF = float(Quality) * 0.01f;
125 Объявляет — NSDictionary* Options = [NSDictionary dictionaryWithObjectsAndKeys:[NSNumber numberWithFloat: QualityF], kCGImageDestinationLossyCompressionQuality, nil];
126 Возвращает Options
```

<a id="sym-592794"></a>

## ToCpuDictionary

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 129 · function

```
NSDictionary * ToCpuDictionary(bool bUseGpu)
```

AST с фрагментами · строки 129–134

```
131 Объявляет — BOOL UseCpu = bUseGpu ? NO : YES;
132 Объявляет — NSDictionary* Options = [NSDictionary dictionaryWithObjectsAndKeys:[NSNumber numberWithBool: UseCpu], kCIContextUseSoftwareRenderer, nil];
133 Возвращает Options
```

<a id="sym-592795"></a>

## ToColorSpace

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 136 · function

```
CGColorSpaceRef ToColorSpace(bool bWantColor)
```

AST · строки 136–139

```
138 Возвращает bWantColor ? CGColorSpaceCreateWithName(kCGColorSpaceSRGB) : CGColorSpaceCreateWithName(kCGColorSpaceGenericGrayGamma2_2)
```

<a id="sym-592796"></a>

## AllocateImage

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 142 · function

```
CIImage * AllocateImage(IAppleImageInterface * AppleImageInterface)
```

AST с фрагментами · строки 142–193

```
145 Вызывает check(IsInGameThread())
146 Вызывает check(AppleImageInterface != nullptr)
148 Объявляет — CIImage* Image = nullptr;
149 Выбор ветви — switch (AppleImageInterface->GetTextureType())
151   Ветка EAppleTextureType::Image
153     Записывает в Image значение AppleImageInterface->GetImage()
154     Фрагмент с неоднозначным синтаксисом — [Image retain]
154     Операция — ;
155     Выходит из ближайшего цикла или switch — break;
158   Ветка EAppleTextureType::PixelBuffer
160     Объявляет — CVPixelBufferRef PixelBuffer = AppleImageInterface->GetPixelBuffer();
161     Если (PixelBuffer != nullptr)
163       Операция — Image
163       Фрагмент с неоднозначным синтаксисом — = [[CIImage alloc] initWithCVPixelBuffer: PixelBuffer]
165     Выходит из ближайшего цикла или switch — break;
168   Ветка EAppleTextureType::Surface
170     Объявляет — IOSurfaceRef Surface = AppleImageInterface->GetSurface();
171     Если (Surface != nullptr)
173       Операция — Image
173       Фрагмент с неоднозначным синтаксисом — = [[CIImage alloc] initWithIOSurface: Surface]
175     Выходит из ближайшего цикла или switch — break;
178   Ветка EAppleTextureType::MetalTexture
180     Если (auto MetalTexture = AppleImageInterface->GetMetalTexture())
184       Объявляет — CIImage* MetalImage = [[CIImage alloc] initWithMTLTexture: MetalTexture options: nullptr];
185       Операция — Image
189     Выходит из ближайшего цикла или switch — break;
192 Возвращает Image
```

<a id="sym-592797"></a>

## ApplyScaleAndRotation

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 196 · function

```
CIImage * ApplyScaleAndRotation(CIImage * SourceImage,float Scale,ETextureRotationDirection Rotate)
```

AST с фрагментами · строки 196–238

```
198 Объявляет — CIImage* Image = SourceImage;
200 Если (Scale != 1.f)
202   Объявляет — CGRect Rect = Image.extent;
205   Объявляет — const auto AspectRatio = 1.f;
206   Объявляет — CIFilter* ScaleFilter = [CIFilter filterWithName: @"CILanczosScaleTransform"];
207   Фрагмент с неоднозначным синтаксисом — [ScaleFilter setValue: Image forKey: kCIInputImageKey]; [ScaleFilter setValue: @(Scale) forKey: kCIInputScaleKey]; [ScaleFilter setValue: @(AspectRatio) forKey: kCIInputAspectRatioKey]
209   Операция — ;
210   Записывает в Image значение ScaleFilter.outputImage
213 Выбор ветви — switch (Rotate)
215   Ветка ETextureRotationDirection::Left
216     Операция — Image
217     Выходит из ближайшего цикла или switch — break;
218   Ветка ETextureRotationDirection::Right
219     Операция — Image
220     Выходит из ближайшего цикла или switch — break;
221   Ветка ETextureRotationDirection::Down
222     Операция — Image
223     Выходит из ближайшего цикла или switch — break;
224   Ветка ETextureRotationDirection::LeftMirrored
225     Операция — Image
226     Выходит из ближайшего цикла или switch — break;
227   Ветка ETextureRotationDirection::RightMirrored
228     Операция — Image
229     Выходит из ближайшего цикла или switch — break;
230   Ветка ETextureRotationDirection::DownMirrored
231     Операция — Image
232     Выходит из ближайшего цикла или switch — break;
233   Ветка ETextureRotationDirection::UpMirrored
234     Операция — Image
235     Выходит из ближайшего цикла или switch — break;
237 Возвращает Image
```

<a id="sym-592798"></a>

## CanBeConverted

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 241 · function

```
bool CanBeConverted(IAppleImageInterface * AppleImageInterface)
```

AST · строки 241–254

```
243 Вызывает check(AppleImageInterface != nullptr)
245 Выбор ветви — switch (AppleImageInterface->GetTextureType())
247   Ветка EAppleTextureType::Image
248   Ветка EAppleTextureType::PixelBuffer
249   Ветка EAppleTextureType::Surface
250   Ветка EAppleTextureType::MetalTexture
251     Возвращает true
253 Возвращает false
```

<a id="sym-592799"></a>

## FAppleImageUtilsPlugin::ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 256 · function

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToJPEG(UTexture * SourceImage,int32 Quality,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 256–286

```
259 Объявляет — IAppleImageInterface* AppleImage = Cast<IAppleImageInterface>(SourceImage);
260 Если (AppleImage == nullptr)
262   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToJPEG only supports UAppleImageInterface derived textures"))
264 Если (!CanBeConverted(AppleImage))
266   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(FString::Printf(TEXT("ConvertToJPEG texture type (%d) was not supported"), (int32)AppleImage->GetTextureType()))
269 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_1_0
270   Если (!FAppleImageUtilsAvailability::SupportsImageUtils10())
272     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToJPEG requires iOS 10.0+ or macOS 10.12+"))
275   Объявляет — TSharedPtr<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe> ConversionTask = MakeShared<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe>(AllocateImage(AppleImage));
276   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, ConversionTask, Quality, bWantColor, bUseGpu, Scale, Rotate]() { ConvertToJPEG(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, Quality, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize); // Notify any async listeners that we are done ConversionTask->MarkComplete(); })
282   Возвращает ConversionTask
283   Ветка препроцессора — #else
284     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToJPEG requires iOS 10.0+ or macOS 10.12+"))
```

<a id="sym-592800"></a>

## FAppleImageUtilsPlugin::ConvertToJPEG::__anon7dbacf830102

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 277 · function

```
FAppleImageUtilsPlugin::ConvertToJPEG::__anon7dbacf830102()
```

Лямбда AST · строки 277–281

```
276 Захват лямбды — [this, ConversionTask, Quality, bWantColor, bUseGpu, Scale, Rotate]
278 Вызывает ConvertToJPEG(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, Quality, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize)
280 Вызывает ConversionTask->MarkComplete()
```

<a id="sym-592801"></a>

## FAppleImageUtilsPlugin::ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 288 · function

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToHEIF(UTexture * SourceImage,int32 Quality,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 288–318

```
291 Объявляет — IAppleImageInterface* AppleImage = Cast<IAppleImageInterface>(SourceImage);
292 Если (AppleImage == nullptr)
294   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToHEIF only supports UAppleImageInterface derived textures"))
296 Если (!CanBeConverted(AppleImage))
298   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(FString::Printf(TEXT("ConvertToHEIF texture type (%d) was not supported"), (int32)AppleImage->GetTextureType()))
301 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_2_1
302   Если (!FAppleImageUtilsAvailability::SupportsImageUtils21())
304     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToHEIF requires iOS 11.0+ or macOS 10.13.4+"))
307   Объявляет — TSharedPtr<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe> ConversionTask = MakeShared<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe>(AllocateImage(AppleImage));
308   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, ConversionTask, Quality, bWantColor, bUseGpu, Scale, Rotate]() { ConvertToHEIF(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, Quality, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize); // Notify any async listeners that we are done ConversionTask->MarkComplete(); })
314   Возвращает ConversionTask
315   Ветка препроцессора — #else
316     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToHEIF requires iOS 11.0+ or macOS 10.13.4+"))
```

<a id="sym-592802"></a>

## FAppleImageUtilsPlugin::ConvertToHEIF::__anon7dbacf830202

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 309 · function

```
FAppleImageUtilsPlugin::ConvertToHEIF::__anon7dbacf830202()
```

Лямбда AST · строки 309–313

```
308 Захват лямбды — [this, ConversionTask, Quality, bWantColor, bUseGpu, Scale, Rotate]
310 Вызывает ConvertToHEIF(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, Quality, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize)
312 Вызывает ConversionTask->MarkComplete()
```

<a id="sym-592803"></a>

## FAppleImageUtilsPlugin::ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 320 · function

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToPNG(UTexture * SourceImage,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 320–350

```
323 Объявляет — IAppleImageInterface* AppleImage = Cast<IAppleImageInterface>(SourceImage);
324 Если (AppleImage == nullptr)
326   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToPNG only supports UAppleImageInterface derived textures"))
328 Если (!CanBeConverted(AppleImage))
330   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(FString::Printf(TEXT("ConvertToPNG texture type (%d) was not supported"), (int32)AppleImage->GetTextureType()))
333 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_2_1
334   Если (!FAppleImageUtilsAvailability::SupportsImageUtils21())
336     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToPNG requires iOS 11.0+ or macOS 10.13.4+"))
339   Объявляет — TSharedPtr<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe> ConversionTask = MakeShared<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe>(AllocateImage(AppleImage));
340   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, ConversionTask, bWantColor, bUseGpu, Scale, Rotate]() { ConvertToPNG(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize); // Notify any async listeners that we are done ConversionTask->MarkComplete(); })
346   Возвращает ConversionTask
347   Ветка препроцессора — #else
348     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToPNG requires iOS 11.0+ or macOS 10.13.4+"))
```

<a id="sym-592804"></a>

## FAppleImageUtilsPlugin::ConvertToPNG::__anon7dbacf830302

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 341 · function

```
FAppleImageUtilsPlugin::ConvertToPNG::__anon7dbacf830302()
```

Лямбда AST · строки 341–345

```
340 Захват лямбды — [this, ConversionTask, bWantColor, bUseGpu, Scale, Rotate]
342 Вызывает ConvertToPNG(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize)
344 Вызывает ConversionTask->MarkComplete()
```

<a id="sym-592805"></a>

## FAppleImageUtilsPlugin::ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 352 · function

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> FAppleImageUtilsPlugin::ConvertToTIFF(UTexture * SourceImage,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate)
```

AST · строки 352–382

```
355 Объявляет — IAppleImageInterface* AppleImage = Cast<IAppleImageInterface>(SourceImage);
356 Если (AppleImage == nullptr)
358   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToTIFF only supports UAppleImageInterface derived textures"))
360 Если (!CanBeConverted(AppleImage))
362   Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(FString::Printf(TEXT("ConvertToTIFF texture type (%d) was not supported"), (int32)AppleImage->GetTextureType()))
365 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_2_1
366   Если (!FAppleImageUtilsAvailability::SupportsImageUtils21())
368     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToTIFF requires iOS 11.0+ or macOS 10.13.4+"))
371   Объявляет — TSharedPtr<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe> ConversionTask = MakeShared<FAppleImageUtilsConversionTask, ESPMode::ThreadSafe>(AllocateImage(AppleImage));
372   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, ConversionTask, bWantColor, bUseGpu, Scale, Rotate]() { ConvertToTIFF(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize); // Notify any async listeners that we are done ConversionTask->MarkComplete(); })
378   Возвращает ConversionTask
379   Ветка препроцессора — #else
380     Возвращает MakeShared<FAppleImageUtilsFailedConversionTask, ESPMode::ThreadSafe>(TEXT("ConvertToTIFF requires iOS 11.0+ or macOS 10.13.4+"))
```

<a id="sym-592806"></a>

## FAppleImageUtilsPlugin::ConvertToTIFF::__anon7dbacf830402

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 373 · function

```
FAppleImageUtilsPlugin::ConvertToTIFF::__anon7dbacf830402()
```

Лямбда AST · строки 373–377

```
372 Захват лямбды — [this, ConversionTask, bWantColor, bUseGpu, Scale, Rotate]
374 Вызывает ConvertToTIFF(ConversionTask->SourceImage, ConversionTask->ConvertedBytes, bWantColor, bUseGpu, Scale, Rotate, &ConversionTask->ConvertedImageSize)
376 Вызывает ConversionTask->MarkComplete()
```

<a id="sym-592807"></a>

## FAppleImageUtilsPlugin::UTexture2DToCGImage

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 386 · function

```
CGImageRef FAppleImageUtilsPlugin::UTexture2DToCGImage(UTexture2D * Source)
```

AST · строки 386–445

```
388 Вызывает check(Source != nullptr)
390 Объявляет — const EPixelFormat SourceFormat = Source->GetPixelFormat();
391 Если (!(SourceFormat == PF_A8R8G8B8 || SourceFormat == PF_R8G8B8A8 || SourceFormat == PF_B8G8R8A8))
393   Вызывает UE_LOGF(LogTemp, Warning, "TextureToCGImage() can only convert textures of types PF_A8R8G8B8, PF_R8G8B8A8, and PF_B8G8R8A8")
394   Возвращает nullptr
397 Объявляет — int32 Width = Source->GetSizeX();
398 Объявляет — int32 Height = Source->GetSizeY();
399 Объявляет — const int32 NumComponents = 4;
400 Объявляет — const int32 BitsPerComponent = 8;
401 Объявляет — const int32 BitsPerPixel = NumComponents * BitsPerComponent;
402 Объявляет — const int32 ImageSizeInBytes = Width * Height * NumComponents;
403 Объявляет — const int32 BytesPerRow = Width * NumComponents;
405 Объявляет — CGBitmapInfo BitmapInfo = 0;
406 Выбор ветви — switch (SourceFormat)
408   Ветка PF_A8R8G8B8
410     Записывает в BitmapInfo значение kCGBitmapByteOrder32Big | kCGImageAlphaLast
411     Выходит из ближайшего цикла или switch — break;
413   Ветка PF_R8G8B8A8
415     Записывает в BitmapInfo значение kCGBitmapByteOrder32Big | kCGImageAlphaFirst
416     Выходит из ближайшего цикла или switch — break;
418   Ветка PF_B8G8R8A8
420     Записывает в BitmapInfo значение kCGBitmapByteOrder32Little | kCGImageAlphaLast
421     Выходит из ближайшего цикла или switch — break;
425 Объявляет — CGImageRef ImageRef = nullptr;
427 Объявляет — TArray<uint8*> MipPointers;
428 Вызывает MipPointers.AddZeroed(Source->GetNumMips())
429 Вызывает Source->GetMipData(0, (void**)MipPointers.GetData())
430 Если (MipPointers[0] != nullptr)
433   Объявляет — CFDataRef DataRef = CFDataCreateWithBytesNoCopy(NULL, MipPointers[0], ImageSizeInBytes, kCFAllocatorDefault);
434   Объявляет — CGDataProviderRef DataProviderRef = CGDataProviderCreateWithCFData(DataRef);
435   Объявляет — CGColorSpaceRef ColorSpaceRef = CGColorSpaceCreateDeviceRGB();
437   Записывает в ImageRef значение CGImageCreate(Width, Height, BitsPerComponent, BitsPerPixel, BytesPerRow, ColorSpaceRef, BitmapInfo, DataProviderRef, nullptr, true, kCGRenderingIntentDefault)
440   Вызывает CGColorSpaceRelease(ColorSpaceRef)
441   Вызывает CGDataProviderRelease(DataProviderRef)
442   Вызывает CFRelease(DataRef)
444 Возвращает ImageRef
```

<a id="sym-592808"></a>

## FAppleImageUtilsPlugin::ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 447 · function

```
void FAppleImageUtilsPlugin::ConvertToJPEG(CIImage * SourceImage,TArray<uint8> & OutBytes,int32 Quality,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate,FIntPoint * ConvertedImageSize)
```

AST с фрагментами · строки 447–472

```
449 Операция — SCOPED_AUTORELEASE_POOL
452 Объявляет — CIContext* ConversionContext = [CIContext contextWithOptions: ToCpuDictionary(bUseGpu)]; CGColorSpaceRef ColorSpace = ToColorSpace(bWantColor);
454 Объявляет — CIImage* Image = ApplyScaleAndRotation(SourceImage, Scale, Rotate);
456 Если (ConvertedImageSize)
458   Записывает в ConvertedImageSize->X значение (int32)Image.extent.size.width
459   Записывает в ConvertedImageSize->Y значение (int32)Image.extent.size.height
463 Объявляет — NSData* ConvertedData = [ConversionContext JPEGRepresentationOfImage: Image colorSpace: ColorSpace options: ToQualityDictionary(Quality)]; if (ConvertedData != nullptr) { uint32 CompressedSize = ConvertedData.length; OutBytes.AddUninitialized(CompressedSize); FPlatformMemory::Memcpy(OutBytes.GetData(), [ConvertedData bytes], CompressedSize); }
471 Вызывает CGColorSpaceRelease(ColorSpace)
```

<a id="sym-592809"></a>

## FAppleImageUtilsPlugin::ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 475 · function

```
void FAppleImageUtilsPlugin::ConvertToHEIF(CIImage * SourceImage,TArray<uint8> & OutBytes,int32 Quality,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate,FIntPoint * ConvertedImageSize)
```

AST с фрагментами · строки 475–500

```
477 Операция — SCOPED_AUTORELEASE_POOL
480 Объявляет — CIContext* ConversionContext = [CIContext contextWithOptions: ToCpuDictionary(bUseGpu)]; CGColorSpaceRef ColorSpace = ToColorSpace(bWantColor);
482 Объявляет — CIImage* Image = ApplyScaleAndRotation(SourceImage, Scale, Rotate);
484 Если (ConvertedImageSize)
486   Записывает в ConvertedImageSize->X значение (int32)Image.extent.size.width
487   Записывает в ConvertedImageSize->Y значение (int32)Image.extent.size.height
491 Объявляет — NSData* ConvertedData = [ConversionContext HEIFRepresentationOfImage: Image format: kCIFormatARGB8 colorSpace: ColorSpace options: ToQualityDictionary(Quality)]; if (ConvertedData != nullptr) { uint32 CompressedSize = ConvertedData.length; OutBytes.AddUninitialized(CompressedSize); FPlatformMemory::Memcpy(OutBytes.GetData(), [ConvertedData bytes], CompressedSize); }
499 Вызывает CGColorSpaceRelease(ColorSpace)
```

<a id="sym-592810"></a>

## FAppleImageUtilsPlugin::ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 502 · function

```
void FAppleImageUtilsPlugin::ConvertToPNG(CIImage * SourceImage,TArray<uint8> & OutBytes,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate,FIntPoint * ConvertedImageSize)
```

AST с фрагментами · строки 502–527

```
504 Операция — SCOPED_AUTORELEASE_POOL
507 Объявляет — CIContext* ConversionContext = [CIContext contextWithOptions: ToCpuDictionary(bUseGpu)]; CGColorSpaceRef ColorSpace = ToColorSpace(bWantColor);
509 Объявляет — CIImage* Image = ApplyScaleAndRotation(SourceImage, Scale, Rotate);
511 Если (ConvertedImageSize)
513   Записывает в ConvertedImageSize->X значение (int32)Image.extent.size.width
514   Записывает в ConvertedImageSize->Y значение (int32)Image.extent.size.height
518 Объявляет — NSData* ConvertedData = [ConversionContext PNGRepresentationOfImage: Image format: kCIFormatARGB8 colorSpace: ColorSpace options: @{}];
519 Если (ConvertedData != nullptr)
521   Объявляет — uint32 CompressedSize = ConvertedData.length;
522   Вызывает OutBytes.AddUninitialized(CompressedSize)
523   Вызывает FPlatformMemory::Memcpy(OutBytes.GetData(), [ConvertedData bytes], CompressedSize)
526 Вызывает CGColorSpaceRelease(ColorSpace)
```

<a id="sym-592811"></a>

## FAppleImageUtilsPlugin::ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 529 · function

```
void FAppleImageUtilsPlugin::ConvertToTIFF(CIImage * SourceImage,TArray<uint8> & OutBytes,bool bWantColor,bool bUseGpu,float Scale,ETextureRotationDirection Rotate,FIntPoint * ConvertedImageSize)
```

AST с фрагментами · строки 529–554

```
531 Операция — SCOPED_AUTORELEASE_POOL
534 Объявляет — CIContext* ConversionContext = [CIContext contextWithOptions: ToCpuDictionary(bUseGpu)]; CGColorSpaceRef ColorSpace = ToColorSpace(bWantColor);
536 Объявляет — CIImage* Image = ApplyScaleAndRotation(SourceImage, Scale, Rotate);
538 Если (ConvertedImageSize)
540   Записывает в ConvertedImageSize->X значение (int32)Image.extent.size.width
541   Записывает в ConvertedImageSize->Y значение (int32)Image.extent.size.height
545 Объявляет — NSData* ConvertedData = [ConversionContext TIFFRepresentationOfImage: Image format: kCIFormatARGB8 colorSpace: ColorSpace options: @{}];
546 Если (ConvertedData != nullptr)
548   Объявляет — uint32 CompressedSize = ConvertedData.length;
549   Вызывает OutBytes.AddUninitialized(CompressedSize)
550   Вызывает FPlatformMemory::Memcpy(OutBytes.GetData(), [ConvertedData bytes], CompressedSize)
553 Вызывает CGColorSpaceRelease(ColorSpace)
```

<a id="sym-592812"></a>

## UAppleImageInterface::UAppleImageInterface

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Private/AppleImageUtilsPlugin.cpp, строка 561 · function

```
UAppleImageInterface::UAppleImageInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 561–564

```
561 Инициализирует — : Super(ObjectInitializer)
563 Пустое тело функции.
```

<a id="sym-592813"></a>

## FAppleImageUtilsAvailability::SupportsImageUtils10

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsAvailability.h, строка 81 · function

```
bool FAppleImageUtilsAvailability::SupportsImageUtils10()
```

AST · строки 81–97

```
83 Объявляет — static bool bSupportsImageUtils10 = false;
84 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_1_0
85   Объявляет — static bool bSupportChecked = false;
86   Если (!bSupportChecked)
88     Записывает в bSupportChecked значение true
90     Если (RT_CHECK_IMAGE_UTILS_1_0)
92       Записывает в bSupportsImageUtils10 значение true
96 Возвращает bSupportsImageUtils10
```

<a id="sym-592814"></a>

## FAppleImageUtilsAvailability::SupportsImageUtils20

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsAvailability.h, строка 99 · function

```
bool FAppleImageUtilsAvailability::SupportsImageUtils20()
```

AST · строки 99–115

```
101 Объявляет — static bool bSupportsImageUtils20 = false;
102 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_2_0
103   Объявляет — static bool bSupportChecked = false;
104   Если (!bSupportChecked)
106     Записывает в bSupportChecked значение true
108     Если (RT_CHECK_IMAGE_UTILS_2_0)
110       Записывает в bSupportsImageUtils20 значение true
114 Возвращает bSupportsImageUtils20
```

<a id="sym-592815"></a>

## FAppleImageUtilsAvailability::SupportsImageUtils21

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsAvailability.h, строка 117 · function

```
bool FAppleImageUtilsAvailability::SupportsImageUtils21()
```

AST · строки 117–133

```
119 Объявляет — static bool bSupportsImageUtils21 = false;
120 Ветка препроцессора — #if SUPPORTS_IMAGE_UTILS_2_1
121   Объявляет — static bool bSupportChecked = false;
122   Если (!bSupportChecked)
124     Записывает в bSupportChecked значение true
126     Если (RT_CHECK_IMAGE_UTILS_2_1)
128       Записывает в bSupportsImageUtils21 значение true
132 Возвращает bSupportsImageUtils21
```

<a id="sym-592816"></a>

## FAppleImageUtilsImageConversionResult::GENERATED_USTRUCT_BODY

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 18 · prototype

```
FAppleImageUtilsImageConversionResult::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-592817"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 27 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAppleImageConversionDelegate,const FAppleImageUtilsImageConversionResult &,ConversionResult)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FAppleImageConversionDelegate,const FAppleImageUtilsImageConversionResult &,ConversionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-592818"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 54 · prototype

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToJPEG(UTexture * SourceImage,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592768)

Комментарий исходника

```
Converts a image to an array of JPEG data in a background task

@param SourceImage the image to compress
@param Quality the quality level to compress to
@param bWantColor whether the JPEG is color (true) or monochrome (false)
@param bUseGpu whether to use the GPU (true) or the CPU (false) to compress
@param Scale whether to scale the image before conversion, defaults to no scaling
@param Rotate a direction to rotate the image in during conversion, defaults to none
```

<a id="sym-592819"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 67 · prototype

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToHEIF(UTexture * SourceImage,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592769)

Комментарий исходника

```
Converts a image to an array of HEIF data in a background task

@param SourceImage the image to compress
@param Quality the quality level to compress to
@param bWantColor whether the HEIF is color (true) or monochrome (false)
@param bUseGpu whether to use the GPU (true) or the CPU (false) to compress
@param Scale whether to scale the image before conversion, defaults to no scaling
@param Rotate a direction to rotate the image in during conversion, defaults to none
```

<a id="sym-592820"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 80 · prototype

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToTIFF(UTexture * SourceImage,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592770)

Комментарий исходника

```
Converts a image to an array of TIFF data in a background task

@param SourceImage the image to compress
@param Quality the quality level to compress to
@param bWantColor whether the TIFF is color (true) or monochrome (false)
@param bUseGpu whether to use the GPU (true) or the CPU (false) to compress
@param Scale whether to scale the image before conversion, defaults to no scaling
@param Rotate a direction to rotate the image in during conversion, defaults to none
```

<a id="sym-592821"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 93 · prototype

```
UAppleImageUtilsBaseAsyncTaskBlueprintProxy * UAppleImageUtilsBaseAsyncTaskBlueprintProxy::CreateProxyObjectForConvertToPNG(UTexture * SourceImage,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

[Разбор связанной реализации](symbols-0593.md#sym-592771)

Комментарий исходника

```
Converts a image to an array of TIFF data in a background task

@param SourceImage the image to compress
@param Quality the quality level to compress to
@param bWantColor whether the PNG is color (true) or monochrome (false)
@param bUseGpu whether to use the GPU (true) or the CPU (false) to compress
@param Scale whether to scale the image before conversion, defaults to no scaling
@param Rotate a direction to rotate the image in during conversion, defaults to none
```

<a id="sym-592822"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::Tick

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 96 · prototype

```
void UAppleImageUtilsBaseAsyncTaskBlueprintProxy::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0593.md#sym-592767)

Комментарий исходника

```
~ Begin FTickableObject Interface
```

<a id="sym-592823"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::IsTickable

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 97 · function

```
bool UAppleImageUtilsBaseAsyncTaskBlueprintProxy::IsTickable() const
```

AST · строки 97–97

```
97 Возвращает bShouldTick
```

<a id="sym-592824"></a>

## UAppleImageUtilsBaseAsyncTaskBlueprintProxy::GetStatId

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsBlueprintProxy.h, строка 98 · function

```
TStatId UAppleImageUtilsBaseAsyncTaskBlueprintProxy::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAppleImageUtilsBaseAsyncTaskBlueprintProxy, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAppleImageUtilsBaseAsyncTaskBlueprintProxy, STATGROUP_Tickables)
```

<a id="sym-592825"></a>

## IAppleImageInterface::GetTextureType

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsTypes.h, строка 54 · prototype

```
EAppleTextureType IAppleImageInterface::GetTextureType() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592826"></a>

## IAppleImageInterface::GetImage

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsTypes.h, строка 58 · function

```
CIImage * IAppleImageInterface::GetImage() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–58

```
58 Возвращает nullptr
```

<a id="sym-592827"></a>

## IAppleImageInterface::GetPixelBuffer

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsTypes.h, строка 60 · function

```
CVPixelBufferRef IAppleImageInterface::GetPixelBuffer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-592828"></a>

## IAppleImageInterface::GetSurface

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsTypes.h, строка 62 · function

```
IOSurfaceRef IAppleImageInterface::GetSurface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–62

```
62 Возвращает nullptr
```

<a id="sym-592829"></a>

## IAppleImageInterface::GetMetalTexture

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/AppleImageUtilsTypes.h, строка 65 · function

```
id<MTLTexture> IAppleImageInterface::GetMetalTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-592830"></a>

## IAppleImageUtilsConversionTask::HadError

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 26 · prototype

```
bool IAppleImageUtilsConversionTask::HadError() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592831"></a>

## IAppleImageUtilsConversionTask::GetErrorReason

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 28 · prototype

```
FString IAppleImageUtilsConversionTask::GetErrorReason() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592832"></a>

## IAppleImageUtilsConversionTask::IsDone

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 30 · prototype

```
bool IAppleImageUtilsConversionTask::IsDone() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592833"></a>

## IAppleImageUtilsConversionTask::GetElapsedTime

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 32 · prototype

```
float IAppleImageUtilsConversionTask::GetElapsedTime() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592834"></a>

## IAppleImageUtilsConversionTask::GetData

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 34 · prototype

```
TArray<uint8> IAppleImageUtilsConversionTask::GetData()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592835"></a>

## IAppleImageUtilsConversionTask::GetConvertedImageSize

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 36 · prototype

```
FIntPoint IAppleImageUtilsConversionTask::GetConvertedImageSize() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592836"></a>

## FAppleImageUtilsConversionTaskBase::FAppleImageUtilsConversionTaskBase

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 46 · function

```
FAppleImageUtilsConversionTaskBase::FAppleImageUtilsConversionTaskBase()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-592837"></a>

## FAppleImageUtilsConversionTaskBase::~FAppleImageUtilsConversionTaskBase

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 47 · prototype

```
FAppleImageUtilsConversionTaskBase::~FAppleImageUtilsConversionTaskBase()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-592838"></a>

## FAppleImageUtilsConversionTaskBase::IsDone

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 50 · function

```
bool FAppleImageUtilsConversionTaskBase::IsDone() const
```

AST · строки 50–50

```
50 Возвращает bIsDone
```

<a id="sym-592839"></a>

## FAppleImageUtilsConversionTaskBase::HadError

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 51 · function

```
bool FAppleImageUtilsConversionTaskBase::HadError() const
```

AST · строки 51–51

```
51 Возвращает bHadError
```

<a id="sym-592840"></a>

## FAppleImageUtilsConversionTaskBase::GetErrorReason

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 52 · function

```
FString FAppleImageUtilsConversionTaskBase::GetErrorReason() const
```

AST · строки 52–52

```
52 Возвращает Error
```

<a id="sym-592841"></a>

## FAppleImageUtilsConversionTaskBase::GetElapsedTime

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 53 · function

```
float FAppleImageUtilsConversionTaskBase::GetElapsedTime() const
```

AST · строки 53–53

```
53 Возвращает (float)(EndTime - StartTime) * 1000.f
```

<a id="sym-592842"></a>

## FAppleImageUtilsConversionTaskBase::GetConvertedImageSize

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 54 · function

```
FIntPoint FAppleImageUtilsConversionTaskBase::GetConvertedImageSize() const
```

AST · строки 54–54

```
54 Возвращает FIntPoint::ZeroValue
```

<a id="sym-592843"></a>

## IAppleImageUtilsPlugin::Load

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 75 · function

```
IAppleImageUtilsPlugin & IAppleImageUtilsPlugin::Load()
```

Границы Ctags · строки 75–78

```
77 Возвращает FModuleManager::LoadModuleChecked<IAppleImageUtilsPlugin>("AppleImageUtils")
```

<a id="sym-592844"></a>

## IAppleImageUtilsPlugin::Get

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 86 · function

```
IAppleImageUtilsPlugin & IAppleImageUtilsPlugin::Get()
```

Границы Ctags · строки 86–89

```
88 Возвращает FModuleManager::GetModuleChecked<IAppleImageUtilsPlugin>("AppleImageUtils")
```

<a id="sym-592845"></a>

## IAppleImageUtilsPlugin::IsAvailable

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 96 · function

```
bool IAppleImageUtilsPlugin::IsAvailable()
```

AST · строки 96–99

```
98 Возвращает FModuleManager::Get().IsModuleLoaded("AppleImageUtils")
```

<a id="sym-592846"></a>

## IAppleImageUtilsPlugin::ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 113 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> IAppleImageUtilsPlugin::ConvertToJPEG(UTexture * SourceImage,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592847"></a>

## IAppleImageUtilsPlugin::ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 127 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> IAppleImageUtilsPlugin::ConvertToHEIF(UTexture * SourceImage,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592848"></a>

## IAppleImageUtilsPlugin::ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 141 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> IAppleImageUtilsPlugin::ConvertToPNG(UTexture * SourceImage,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592849"></a>

## IAppleImageUtilsPlugin::ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 154 · prototype

```
TSharedPtr<FAppleImageUtilsConversionTaskBase,ESPMode::ThreadSafe> IAppleImageUtilsPlugin::ConvertToTIFF(UTexture * SourceImage,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592850"></a>

## IAppleImageUtilsPlugin::UTexture2DToCGImage

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 164 · prototype

```
CGImageRef IAppleImageUtilsPlugin::UTexture2DToCGImage(UTexture2D * Source)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592851"></a>

## IAppleImageUtilsPlugin::ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 178 · prototype

```
void IAppleImageUtilsPlugin::ConvertToJPEG(CIImage * SourceImage,TArray<uint8> & OutBytes,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592852"></a>

## IAppleImageUtilsPlugin::ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 193 · prototype

```
void IAppleImageUtilsPlugin::ConvertToHEIF(CIImage * SourceImage,TArray<uint8> & OutBytes,int32 Quality=85,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592853"></a>

## IAppleImageUtilsPlugin::ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 207 · prototype

```
void IAppleImageUtilsPlugin::ConvertToPNG(CIImage * SourceImage,TArray<uint8> & OutBytes,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592854"></a>

## IAppleImageUtilsPlugin::ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtils/Public/IAppleImageUtilsPlugin.h, строка 220 · prototype

```
void IAppleImageUtilsPlugin::ConvertToTIFF(CIImage * SourceImage,TArray<uint8> & OutBytes,bool bWantColor=true,bool bUseGpu=true,float Scale=1.f,ETextureRotationDirection Rotate=ETextureRotationDirection::None,FIntPoint * ConvertedImageSize=nullptr)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-592855"></a>

## FAppleImageUtilsBlueprintSupport::StartupModule

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 14 · function

```
void FAppleImageUtilsBlueprintSupport::StartupModule()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-592856"></a>

## FAppleImageUtilsBlueprintSupport::ShutdownModule

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 15 · function

```
void FAppleImageUtilsBlueprintSupport::ShutdownModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-592857"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FAppleImageUtilsBlueprintSupport,AppleImageUtilsBlueprintSupport)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592858"></a>

## UK2Node_ConvertToJPEG::UK2Node_ConvertToJPEG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 21 · function

```
UK2Node_ConvertToJPEG::UK2Node_ConvertToJPEG(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–27

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UAppleImageUtilsBaseAsyncTaskBlueprintProxy, CreateProxyObjectForConvertToJPEG)
25 Записывает в ProxyFactoryClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
26 Записывает в ProxyClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
```

<a id="sym-592859"></a>

## UK2Node_ConvertToHEIF::UK2Node_ConvertToHEIF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 29 · function

```
UK2Node_ConvertToHEIF::UK2Node_ConvertToHEIF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–35

```
30 Инициализирует — : Super(ObjectInitializer)
32 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UAppleImageUtilsBaseAsyncTaskBlueprintProxy, CreateProxyObjectForConvertToHEIF)
33 Записывает в ProxyFactoryClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
34 Записывает в ProxyClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
```

<a id="sym-592860"></a>

## UK2Node_ConvertToTIFF::UK2Node_ConvertToTIFF

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 37 · function

```
UK2Node_ConvertToTIFF::UK2Node_ConvertToTIFF(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–43

```
38 Инициализирует — : Super(ObjectInitializer)
40 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UAppleImageUtilsBaseAsyncTaskBlueprintProxy, CreateProxyObjectForConvertToTIFF)
41 Записывает в ProxyFactoryClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
42 Записывает в ProxyClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
```

<a id="sym-592861"></a>

## UK2Node_ConvertToPNG::UK2Node_ConvertToPNG

Plugins/Runtime/AppleImageUtils/Source/AppleImageUtilsBlueprintSupport/Private/AppleImageUtilsBlueprintSupport.cpp, строка 45 · function

```
UK2Node_ConvertToPNG::UK2Node_ConvertToPNG(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–51

```
46 Инициализирует — : Super(ObjectInitializer)
48 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UAppleImageUtilsBaseAsyncTaskBlueprintProxy, CreateProxyObjectForConvertToPNG)
49 Записывает в ProxyFactoryClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
50 Записывает в ProxyClass значение UAppleImageUtilsBaseAsyncTaskBlueprintProxy::StaticClass()
```

<a id="sym-592862"></a>

## FAppleMoviePlayerModule::StartupModule

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMoviePlayer.cpp, строка 15 · function

```
void FAppleMoviePlayerModule::StartupModule()
```

AST · строки 15–21

```
17 Объявляет — FAVPlayerMovieStreamer *Streamer = new FAVPlayerMovieStreamer;
18 Записывает в AppleMovieStreamer значение MakeShareable(Streamer)
20 Вызывает FCoreDelegates::RegisterMovieStreamerDelegate.Broadcast(AppleMovieStreamer)
```

<a id="sym-592863"></a>

## FAppleMoviePlayerModule::ShutdownModule

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMoviePlayer.cpp, строка 23 · function

```
void FAppleMoviePlayerModule::ShutdownModule()
```

AST · строки 23–30

```
25 Если (AppleMovieStreamer.IsValid())
27   Вызывает FCoreDelegates::UnRegisterMovieStreamerDelegate.Broadcast(AppleMovieStreamer)
28   Вызывает AppleMovieStreamer.Reset()
```

<a id="sym-592864"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMoviePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592865"></a>

## ConvertToNativePath

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 27 · function

```
FString ConvertToNativePath(const FString & Filename,bool bForWrite)
```

AST с фрагментами · строки 27–75

```
29 Объявляет — FString Result = Filename;
30 Ветка препроцессора — #if !PLATFORM_MAC
31   Если (Result.Contains(TEXT("/OnDemandResources/")))
33     Возвращает Result
36   Вызывает Result.ReplaceInline(TEXT("../"), TEXT(""))
37   Вызывает Result.ReplaceInline(TEXT(".."), TEXT(""))
38   Вызывает Result.ReplaceInline(FPlatformProcess::BaseDir(), TEXT(""))
40   Если (bForWrite)
42     Ветка препроцессора — #if FILESHARING_ENABLED
43       Объявляет — static FString WritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSLibraryDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
44       Ветка препроцессора — #else
45         Объявляет — static FString WritePathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
47     Возвращает WritePathBase + Result
49   Иначе
52     Объявляет — FString Value;
54     Объявляет — static bool bHasHostIP = FParse::Value(FCommandLine::Get(), TEXT("filehostip"), Value) || FParse::Value(FCommandLine::Get(), TEXT("streaminghostip"), Value);
55     Объявляет — static bool bIsIterative = FParse::Value(FCommandLine::Get(), TEXT("iterative"), Value);
56     Если (bHasHostIP)
58       Объявляет — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
59       Возвращает ReadPathBase + Result
61     Иначе
61       Если (bIsIterative)
63         Объявляет — static FString ReadPathBase = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/");
64         Возвращает ReadPathBase + Result.ToLower()
66       Иначе
68         Объявляет — static FString ReadPathBase = FString([[NSBundle mainBundle] bundlePath]) + TEXT("/cookeddata/");
69         Возвращает ReadPathBase + Result.ToLower()
72   Ветка препроцессора — #else
73     Возвращает Result
```

<a id="sym-592866"></a>

## FAVPlayerMovieStreamer::FAVPlayerMovieStreamer

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 81 · function

```
FAVPlayerMovieStreamer::FAVPlayerMovieStreamer()
```

AST · строки 81–101

```
81 Инициализирует — : AudioPlayer ( NULL ), AVMovie ( NULL ), AVReader ( NULL ), AVVideoOutput ( NULL ), AVVideoTrack ( NULL ), LatestSamples ( NULL ), VideoRate ( 0.0f ), SyncStatus ( Default ), StartTime ( 0.0 ), Cursor ( 0.0 ), bVideoTracksLoaded ( false ), bWasActive ( false ), bIsMovieInterrupted ( false ), ResumeTime ( kCMTimeZero ), MetalTextureCache ( NULL )
98 Вызывает UE_LOGF(LogMoviePlayer, Log, "FAVMoviePlayer ctor...")
100 Записывает в MovieViewport значение MakeShareable(new FMovieViewport())
```

<a id="sym-592867"></a>

## FAVPlayerMovieStreamer::~FAVPlayerMovieStreamer

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 103 · function

```
FAVPlayerMovieStreamer::~FAVPlayerMovieStreamer()
```

AST · строки 103–111

```
105 Ветка препроцессора — #if !PLATFORM_MAC // Crash on quit - the plugin won't be destroyed until after everything has been de-inited.
106   Вызывает UE_LOGF(LogMoviePlayer, Log, "FAVMoviePlayer dtor...")
110 Вызывает Cleanup()
```

<a id="sym-592868"></a>

## FAVPlayerMovieStreamer::ForceCompletion

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 113 · function

```
void FAVPlayerMovieStreamer::ForceCompletion()
```

AST с фрагментами · строки 113–129

```
116 Вызывает MovieQueue.Empty()
118 Если ( bVideoTracksLoaded && AVReader != nil )
120   Фрагмент с неоднозначным синтаксисом — [AVReader cancelReading]
120   Операция — ;
122 Если ( AudioPlayer != nil )
124   Фрагмент с неоднозначным синтаксисом — [AudioPlayer stop]
124   Операция — ;
128 Вызывает TeardownPlayback()
```

<a id="sym-592869"></a>

## FAVPlayerMovieStreamer::Init

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 131 · function

```
bool FAVPlayerMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

AST с фрагментами · строки 131–158

```
133 Если (MetalTextureCache == NULL && FApp::CanEverRender())
135   Объявляет — id<MTLDevice> Device = (__bridge id<MTLDevice>)GetIMetalDynamicRHI()->RHIGetDevice();
136   Вызывает check(Device != nil)
138   Объявляет — CVReturn Return = CVMetalTextureCacheCreate(kCFAllocatorDefault, nullptr, Device, nullptr, &MetalTextureCache);
139   Вызывает check(Return == kCVReturnSuccess)
140   Вызывает check(MetalTextureCache != NULL)
143 Если (MetalTextureCache == NULL)
145   Возвращает false
151 Вызывает UE_LOGF(LogMoviePlayer, Log, "FAVMoviePlayer init. Path count = %d...", MoviePaths.Num())
154 Вызывает MovieQueue.Append(MoviePaths)
157 Возвращает StartNextMovie()
```

<a id="sym-592870"></a>

## FAVPlayerMovieStreamer::Tick

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 160 · function

```
bool FAVPlayerMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

AST с фрагментами · строки 160–238

```
162 Объявляет — FScopeLock LockVideoTracksLoading(&VideoTracksLoadingLock);
164 Если (bIsMovieInterrupted)
166   Возвращает false
169 Если ( bVideoTracksLoaded )
172   Записывает в bWasActive значение true
174   Вызывает CheckForNextFrameAndCopy(RHICmdList)
176   Вызывает check(AVReader != nil)
177   Объявляет — AVAssetReaderStatus Status = [AVReader status];
178   Выбор ветви — switch( Status )
180     Ветка AVAssetReaderStatusReading
182       Выходит из ближайшего цикла или switch — break;
183     Ветка AVAssetReaderStatusCompleted
185       Записывает в bVideoTracksLoaded значение false
186       Выходит из ближайшего цикла или switch — break;
187     Ветка AVAssetReaderStatusFailed
188       Вызывает UE_LOGF(LogMoviePlayer, Error, "Movie reader entered Failure status." )
189       Записывает в bVideoTracksLoaded значение false
190       Выходит из ближайшего цикла или switch — break;
191     Ветка AVAssetReaderStatusCancelled
192       Вызывает UE_LOGF(LogMoviePlayer, Error, "Movie reader entered Cancelled status." )
193       Записывает в bVideoTracksLoaded значение false
194       Выходит из ближайшего цикла или switch — break;
195     Ветка default
196       Вызывает UE_LOGF(LogMoviePlayer, Error, "Movie reader encountered unknown error." )
197       Записывает в bVideoTracksLoaded значение false
198       Выходит из ближайшего цикла или switch — break;
201 Иначе
204   Если (bWasActive)
207     Записывает в bWasActive значение false
211     Вызывает TeardownPlayback()
213     Вызывает UE_LOGF(LogMoviePlayer, Verbose, "%d movie(s) left to play.", MovieQueue.Num())
215     Если (MovieQueue.Num() > 0)
217       Вызывает StartNextMovie()
220       Возвращает false
222     Иначе
225       Возвращает true
228   Иначе
232     Возвращает AVMovie == nil && MovieQueue.Num() == 0
237 Возвращает false
```

<a id="sym-592871"></a>

## FAVPlayerMovieStreamer::GetViewportInterface

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 240 · function

```
TSharedPtr<class ISlateViewport> FAVPlayerMovieStreamer::GetViewportInterface()
```

AST · строки 240–243

```
242 Возвращает MovieViewport
```

<a id="sym-592872"></a>

## FAVPlayerMovieStreamer::GetAspectRatio

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 245 · function

```
float FAVPlayerMovieStreamer::GetAspectRatio() const
```

AST · строки 245–248

```
247 Возвращает (float)MovieViewport->GetSize().X / (float)MovieViewport->GetSize().Y
```

<a id="sym-592873"></a>

## FAVPlayerMovieStreamer::Cleanup

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 250 · function

```
void FAVPlayerMovieStreamer::Cleanup()
```

AST · строки 250–283

```
253 Записывает в bWasActive значение false
254 Записывает в SyncStatus значение Default
256 Если ( LatestSamples != NULL )
258   Вызывает CFRelease( LatestSamples )
259   Записывает в LatestSamples значение NULL
262 Вызывает MovieViewport->SetTexture(NULL)
264 Если (SlateTexture.IsValid() && SlateTexture->IsValid())
266   Объявляет — TSharedPtr<FSlateTexture2DRHIRef, ESPMode::ThreadSafe> SlateTextureCleanUp = SlateTexture;
267   Вызывает ENQUEUE_RENDER_COMMAND(FAVPlayerMovieStreamerCleanUp) ( [SlateTextureCleanUp](FRHICommandListImmediate& RHICmdList) { SlateTextureCleanUp->ReleaseRHI(); } )
275   Вызывает SlateTexture.Reset()
278 Если (MetalTextureCache != nullptr)
280   Вызывает CFRelease(MetalTextureCache)
281   Записывает в MetalTextureCache значение nullptr
```

<a id="sym-592874"></a>

## FAVPlayerMovieStreamer::Cleanup::__anonc242bc150102

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 270 · function

```
FAVPlayerMovieStreamer::Cleanup::__anonc242bc150102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [SlateTextureCleanUp]
271 Вызывает SlateTextureCleanUp->ReleaseRHI()
```

<a id="sym-592875"></a>

## FAVPlayerMovieStreamer::StartNextMovie

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 285 · function

```
bool FAVPlayerMovieStreamer::StartNextMovie()
```

AST с фрагментами · строки 285–334

```
287 Вызывает UE_LOGF(LogMoviePlayer, Verbose, "Starting next movie...." )
288 Записывает в ResumeTime значение kCMTimeZero
291 Записывает в bVideoTracksLoaded значение false
293 Если (MovieQueue.Num() > 0)
295   Если ( AVMovie != NULL )
298     Вызывает UE_LOGF(LogMoviePlayer, Error, "can't setup FAVPlayerMovieStreamer because it is already set up")
299     Возвращает false
302   Объявляет — NSURL* nsURL = nil;
303   Объявляет — FString MoviePath = FPaths::ProjectContentDir() + TEXT("Movies/") + MovieQueue[0] + TEXT(".") + FString(MOVIE_FILE_EXTENSION);
304   Если (FPaths::FileExists(MoviePath))
306     Операция — nsURL = [NSURL fileURLWithPath:ConvertToNativePath(MoviePath, false).GetNSString()];
309   Если (nsURL == nil)
311     Вызывает UE_LOGF(LogMoviePlayer, Warning, "Couldn't find movie: %ls", *MovieQueue[0])
312     Вызывает MovieQueue.RemoveAt(0)
313     Возвращает false
316   Объявляет — NSError *error = nil;
317   Операция — AudioPlayer = [[AVAudioPlayer alloc] initWithContentsOfURL:nsURL error:&error];
318   Если ( AudioPlayer == nil )
320     Вызывает UE_LOGF(LogMoviePlayer, Warning, "couldn't initialize Movie player audio, bad file, or possibly just no Audio")
322   Иначе
324     Записывает в AudioPlayer.numberOfLoops значение 0
325     Записывает в AudioPlayer.volume значение 1
326     Фрагмент с неоднозначным синтаксисом — [AudioPlayer prepareToPlay]
326     Операция — ;
328   Записывает в MovieName значение MovieQueue[0]
329   Вызывает MovieQueue.RemoveAt(0)
331   Возвращает LoadMovieAsync(MovieName)
333 Возвращает false
```

<a id="sym-592876"></a>

## FAVPlayerMovieStreamer::LoadMovieAsync

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 336 · function

```
bool FAVPlayerMovieStreamer::LoadMovieAsync(FString InMovieName)
```

AST с фрагментами · строки 336–372

```
338 Объявляет — FScopeLock LockVideoTracksLoading(&VideoTracksLoadingLock);
341 Записывает в bVideoTracksLoaded значение false
342 Объявляет — NSURL* nsURL = nil;
343 Объявляет — FString MoviePath = FPaths::ProjectContentDir() + TEXT("Movies/") + InMovieName + TEXT(".") + FString(MOVIE_FILE_EXTENSION);
344 Если (FPaths::FileExists(MoviePath))
346   Операция — nsURL = [NSURL fileURLWithPath : ConvertToNativePath(MoviePath, false).GetNSString()];
349 Если (nsURL == nil)
351   Возвращает false
355 Операция — AVMovie = [[AVURLAsset alloc] initWithURL:nsURL options:nil];
358 Объявляет — NSArray* nsTrackKeys = @[@"tracks"];
359 Фрагмент с неоднозначным синтаксисом — [AVMovie loadValuesAsynchronouslyForKeys:nsTrackKeys completionHandler:^() { FScopeLock AynscLockVideoTracksLoading(&VideoTracksLoadingLock); // Once loaded, initialize our reader object to start pulling frames bVideoTracksLoaded = FinishLoadingTracks()
364 Операция — ;
366 Ветка препроцессора — #if PLATFORM_IOS
367   Записывает в bIsMovieInterrupted значение GIsSuspended
```

<a id="sym-592877"></a>

## FAVPlayerMovieStreamer::FinishLoadingTracks

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 374 · function

```
bool FAVPlayerMovieStreamer::FinishLoadingTracks()
```

AST с фрагментами · строки 374–459

```
376 Объявляет — NSError *nsError = nil;
377 Объявляет — AVKeyValueStatus TrackStatus = [AVMovie statusOfValueForKey:@"tracks"
377 Операция — error:&nsError];
379 Объявляет — bool bLoadedAndReading = false;
380 Выбор ветви — switch( TrackStatus )
382   Ветка AVKeyValueStatusLoaded
387     Операция — AVReader = [[AVAssetReader alloc] initWithAsset: AVMovie error: &nsError];
388     Вызывает check(AVReader != nil)
391     Объявляет — NSArray* nsVideoTracks = [AVMovie tracksWithMediaType:AVMediaTypeVideo];
392     Если ( [nsVideoTracks count] == 0 )
394       Вызывает UE_LOGF(LogMoviePlayer, Error, "Movie contains no Video tracks." )
395       Возвращает false
397     Иначе
400       Операция — AVVideoTrack
400       Фрагмент с неоднозначным синтаксисом — = [nsVideoTracks objectAtIndex:0]
402       Объявляет — CGSize naturalSize = [AVVideoTrack naturalSize];
403       Если ((int(naturalSize.width) % 16) != 0)
405         Вызывает UE_LOGF(LogMoviePlayer, Error, "Movie width must be a multiple of 16 pixels." )
406         Возвращает false
410       Объявляет — NSMutableDictionary* OutputSettings = [NSMutableDictionary dictionary]; [OutputSettings setObject:[NSNumber numberWithInt:kCVPixelFormatType_32BGRA] forKey:(NSString*)kCVPixelBufferPixelFormatTypeKey]; [OutputSettings setObject:[NSDictionary dictionary] forKey:(id)kCVPixelBufferIOSurfacePropertiesKey]; [OutputSettings setObject:[NSNumber numberWithBool:YES] forKey:(NSString*)kCVPixelBufferMetalCompatibilityKey]; [OutputSettings setObject:[NSNumber numberWithInteger:1] forKey:(NSString*)kCVPixelBufferBytesPerRowAlignmentKey]; AVVideoOutput = [[AVAssetReaderTrackOutput alloc] initWithTrack:AVVideoTrack outputSettings:OutputSettings];
418       Записывает в AVVideoOutput.alwaysCopiesSampleData значение NO
421       Фрагмент с неоднозначным синтаксисом — [AVReader addOutput:AVVideoOutput]; // Begin reading! [AVReader setTimeRange : CMTimeRangeMake(ResumeTime, kCMTimePositiveInfinity)]
424       Операция — ;
426       Если ( ![AVReader startReading] ) { UE_LOGF(LogMoviePlayer, Error, "AVReader 'startReading' returned failure."); return false; } // Save the rate of playback.
433         Вызывает check( AVVideoTrack.nominalFrameRate )
434       Записывает в VideoRate значение 1.0f / AVVideoTrack.nominalFrameRate
437       Записывает в StartTime значение 0.0
440       Записывает в bLoadedAndReading значение true
443     Выходит из ближайшего цикла или switch — break;
444   Ветка AVKeyValueStatusFailed
446     Вызывает UE_LOGF(LogMoviePlayer, Error, "Failed to load Tracks for Movie." )
447     Выходит из ближайшего цикла или switch — break;
448   Ветка AVKeyValueStatusCancelled
450     Вызывает UE_LOGF(LogMoviePlayer, Error, "Cancelled loading Tracks for Movie." )
451     Выходит из ближайшего цикла или switch — break;
452   Ветка default
454     Вызывает UE_LOGF(LogMoviePlayer, Error, "Unknown error loading Tracks for Movie." )
455     Выходит из ближайшего цикла или switch — break;
458 Возвращает bLoadedAndReading
```

<a id="sym-592878"></a>

## FAVPlayerMovieStreamer::CheckForNextFrameAndCopy

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 461 · function

```
bool FAVPlayerMovieStreamer::CheckForNextFrameAndCopy(FRHICommandListBase & RHICmdList)
```

AST с фрагментами · строки 461–582

```
463 Вызывает check( bVideoTracksLoaded )
465 Объявляет — bool bHasNewFrame = false;
472 Если (StartTime == 0.0)
475   Записывает в StartTime значение CACurrentMediaTime() - CMTimeGetSeconds(ResumeTime)
477   Если (AudioPlayer != nil && !AudioPlayer.isPlaying)
479     Фрагмент с неоднозначным синтаксисом — [AudioPlayer play]
479     Операция — ;
483 Цикл с условием — while( SyncStatus != Ready )
485   Если ( SyncStatus != Ahead )
487     Операция — LatestSamples
487     Фрагмент с неоднозначным синтаксисом — = [AVVideoOutput copyNextSampleBuffer]
489   Если ( LatestSamples == NULL )
492     Выходит из ближайшего цикла или switch — break;
496   Объявляет — CMTime FrameTimeStamp = CMSampleBufferGetPresentationTimeStamp(LatestSamples);
499   Записывает в Cursor значение CACurrentMediaTime() - StartTime
502   Объявляет — double Delta = Cursor - CMTimeGetSeconds(FrameTimeStamp);
504   Если ( Delta < 0.0 )
506     Обновляет Delta операцией *= с - 1.0
507     Записывает в SyncStatus значение Ahead
509   Иначе
511     Записывает в SyncStatus значение Behind
514   Если ( Delta < VideoRate )
517     Записывает в SyncStatus значение Ready
519   Иначе
519     Если (SyncStatus == Ahead)
522       Выходит из ближайшего цикла или switch — break;
524     Иначе
527       Вызывает CFRelease(LatestSamples)
528       Записывает в LatestSamples значение NULL
534 Если ( SyncStatus == Ready )
536   Вызывает check(LatestSamples != NULL)
537   Вызывает check(MetalTextureCache != NULL)
539   Объявляет — CVImageBufferRef pPixelBuffer = CMSampleBufferGetImageBuffer(LatestSamples);
541   Объявляет — CGSize Size = CVImageBufferGetEncodedSize(pPixelBuffer);
543   Объявляет — uint32 Width = (uint32)Size.width;
544   Объявляет — uint32 Height = (uint32)Size.height;
546   Объявляет — CVMetalTextureRef TextureCacheRef = NULL;
547   Объявляет — CVReturn Result = CVMetalTextureCacheCreateTextureFromImage(kCFAllocatorDefault, MetalTextureCache, pPixelBuffer, nullptr, MTLPixelFormatBGRA8Unorm, Width, Height, 0, &TextureCacheRef);
548   Вызывает check(Result == kCVReturnSuccess)
549   Вызывает check(TextureCacheRef)
551   Объявляет — IMetalDynamicRHI* MetalDynamicRHI = GetIMetalDynamicRHI();
553   Объявляет — FTextureRHIRef MediaWrappedTexture = MetalDynamicRHI->RHICreateTexture2DFromCVMetalTexture(PF_B8G8R8A8, ETextureCreateFlags::NoTiling | ETextureCreateFlags::ShaderResource, FClearValueBinding::White, TextureCacheRef);
554   Вызывает CFRelease(TextureCacheRef)
556   Если (SlateTexture.IsValid())
558     Если (SlateTexture->IsValid())
560       Вызывает SlateTexture->ReleaseRHI()
562     Вызывает SlateTexture->SetRHIRef(MediaWrappedTexture, Width, Height)
564   Иначе
566     Записывает в SlateTexture значение MakeShareable(new FSlateTexture2DRHIRef(MediaWrappedTexture, Width, Height))
567     Вызывает MovieViewport->SetTexture(SlateTexture)
570   Вызывает CFRelease(LatestSamples)
571   Записывает в LatestSamples значение NULL
573   Записывает в bHasNewFrame значение true
575 Если ( SyncStatus != Ahead )
578   Записывает в SyncStatus значение Default
581 Возвращает bHasNewFrame
```

<a id="sym-592879"></a>

## FAVPlayerMovieStreamer::TeardownPlayback

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 584 · function

```
void FAVPlayerMovieStreamer::TeardownPlayback()
```

AST · строки 584–598

```
586 Если ( LatestSamples != NULL )
588   Вызывает CFRelease( LatestSamples )
589   Записывает в LatestSamples значение NULL
592 Вызывает ReleaseMovie()
594 Если ( AudioPlayer != nil )
596   Записывает в AudioPlayer значение nil
```

<a id="sym-592880"></a>

## FAVPlayerMovieStreamer::ReleaseMovie

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 600 · function

```
void FAVPlayerMovieStreamer::ReleaseMovie()
```

AST · строки 600–620

```
602 Если (AVMovie != nil)
604   Записывает в AVMovie значение nil
607 Если (AVVideoOutput != nil)
609   Записывает в AVVideoOutput значение nil
611 Если (AVVideoTrack != nil)
613   Записывает в AVVideoTrack значение nil
615 Если (AVReader != nil)
617   Записывает в AVReader значение nil
```

<a id="sym-592881"></a>

## FAVPlayerMovieStreamer::GetMovieName

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 622 · function

```
FString FAVPlayerMovieStreamer::GetMovieName()
```

AST · строки 622–625

```
624 Возвращает MovieName
```

<a id="sym-592882"></a>

## FAVPlayerMovieStreamer::IsLastMovieInPlaylist

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 627 · function

```
bool FAVPlayerMovieStreamer::IsLastMovieInPlaylist()
```

AST · строки 627–630

```
629 Возвращает MovieQueue.Num() <= 1
```

<a id="sym-592883"></a>

## FAVPlayerMovieStreamer::Suspend

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 634 · function

```
void FAVPlayerMovieStreamer::Suspend()
```

AST с фрагментами · строки 634–655

```
636 Если (bIsMovieInterrupted)
639   Завершает вызов без значения
641 Записывает в bIsMovieInterrupted значение true
643 Объявляет — FScopeLock LockVideoTracksLoading(&VideoTracksLoadingLock);
645 Если (bVideoTracksLoaded && AVReader != nil)
647   Записывает в ResumeTime значение CMTimeMake(Cursor * TIMESCALE, TIMESCALE)
649   Фрагмент с неоднозначным синтаксисом — [AudioPlayer pause]; [AVReader cancelReading]
651   Операция — ;
654 Вызывает ReleaseMovie()
```

<a id="sym-592884"></a>

## FAVPlayerMovieStreamer::Resume

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.cpp, строка 657 · function

```
void FAVPlayerMovieStreamer::Resume()
```

AST · строки 657–666

```
659 Если (!bIsMovieInterrupted)
662   Завершает вызов без значения
665 Вызывает LoadMovieAsync(MovieName)
```

<a id="sym-592885"></a>

## FAVPlayerMovieStreamer::FAVPlayerMovieStreamer

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 22 · prototype

```
FAVPlayerMovieStreamer::FAVPlayerMovieStreamer()
```

[Разбор связанной реализации](symbols-0593.md#sym-592866)

<a id="sym-592886"></a>

## FAVPlayerMovieStreamer::~FAVPlayerMovieStreamer

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 23 · prototype

```
FAVPlayerMovieStreamer::~FAVPlayerMovieStreamer()
```

[Разбор связанной реализации](symbols-0593.md#sym-592867)

<a id="sym-592887"></a>

## FAVPlayerMovieStreamer::Init

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 25 · prototype

```
bool FAVPlayerMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

[Разбор связанной реализации](symbols-0593.md#sym-592869)

<a id="sym-592888"></a>

## FAVPlayerMovieStreamer::ForceCompletion

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 26 · prototype

```
void FAVPlayerMovieStreamer::ForceCompletion()
```

[Разбор связанной реализации](symbols-0593.md#sym-592868)

<a id="sym-592889"></a>

## FAVPlayerMovieStreamer::Tick

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 27 · prototype

```
bool FAVPlayerMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-0593.md#sym-592870)

<a id="sym-592890"></a>

## FAVPlayerMovieStreamer::GetViewportInterface

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 28 · prototype

```
TSharedPtr<class ISlateViewport> FAVPlayerMovieStreamer::GetViewportInterface()
```

[Разбор связанной реализации](symbols-0593.md#sym-592871)

<a id="sym-592891"></a>

## FAVPlayerMovieStreamer::GetAspectRatio

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 29 · prototype

```
float FAVPlayerMovieStreamer::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592872)

<a id="sym-592892"></a>

## FAVPlayerMovieStreamer::Cleanup

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 30 · prototype

```
void FAVPlayerMovieStreamer::Cleanup()
```

[Разбор связанной реализации](symbols-0593.md#sym-592873)

<a id="sym-592893"></a>

## FAVPlayerMovieStreamer::GetMovieName

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 32 · prototype

```
FString FAVPlayerMovieStreamer::GetMovieName()
```

[Разбор связанной реализации](symbols-0593.md#sym-592881)

<a id="sym-592894"></a>

## FAVPlayerMovieStreamer::IsLastMovieInPlaylist

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 33 · prototype

```
bool FAVPlayerMovieStreamer::IsLastMovieInPlaylist()
```

[Разбор связанной реализации](symbols-0593.md#sym-592882)

<a id="sym-592895"></a>

## FAVPlayerMovieStreamer::Suspend

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 34 · prototype

```
void FAVPlayerMovieStreamer::Suspend()
```

[Разбор связанной реализации](symbols-0593.md#sym-592883)

<a id="sym-592896"></a>

## FAVPlayerMovieStreamer::Resume

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 35 · prototype

```
void FAVPlayerMovieStreamer::Resume()
```

[Разбор связанной реализации](symbols-0593.md#sym-592884)

<a id="sym-592897"></a>

## FAVPlayerMovieStreamer::OnCurrentMovieClipFinished

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 38 · function

```
FOnCurrentMovieClipFinished & FAVPlayerMovieStreamer::OnCurrentMovieClipFinished()
```

Границы Ctags · строки 38–38

```
38 Возвращает OnCurrentMovieClipFinishedDelegate
```

<a id="sym-592898"></a>

## FAVPlayerMovieStreamer::StartNextMovie

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 89 · prototype

```
bool FAVPlayerMovieStreamer::StartNextMovie()
```

[Разбор связанной реализации](symbols-0593.md#sym-592875)

Комментарий исходника

```
Sets up and starts playback on the next movie in the queue
```

<a id="sym-592899"></a>

## FAVPlayerMovieStreamer::FinishLoadingTracks

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 91 · prototype

```
bool FAVPlayerMovieStreamer::FinishLoadingTracks()
```

[Разбор связанной реализации](symbols-0593.md#sym-592877)

<a id="sym-592900"></a>

## FAVPlayerMovieStreamer::TeardownPlayback

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 93 · prototype

```
void FAVPlayerMovieStreamer::TeardownPlayback()
```

[Разбор связанной реализации](symbols-0593.md#sym-592879)

<a id="sym-592901"></a>

## FAVPlayerMovieStreamer::CheckForNextFrameAndCopy

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 95 · prototype

```
bool FAVPlayerMovieStreamer::CheckForNextFrameAndCopy(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0593.md#sym-592878)

<a id="sym-592902"></a>

## FAVPlayerMovieStreamer::ReleaseMovie

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 97 · prototype

```
void FAVPlayerMovieStreamer::ReleaseMovie()
```

[Разбор связанной реализации](symbols-0593.md#sym-592880)

<a id="sym-592903"></a>

## FAVPlayerMovieStreamer::LoadMovieAsync

Plugins/Runtime/AppleMoviePlayer/Source/AppleMoviePlayer/Private/AppleMovieStreamer.h, строка 99 · prototype

```
bool FAVPlayerMovieStreamer::LoadMovieAsync(FString MovieName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592876)

<a id="sym-592904"></a>

## UArchVisCharMovementComponent::UArchVisCharMovementComponent

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharMovementComponent.cpp, строка 9 · function

```
UArchVisCharMovementComponent::UArchVisCharMovementComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–23

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в RotationalAcceleration значение FRotator(300.f, 300.f, 0.f)
13 Записывает в RotationalDeceleration значение FRotator(300.f, 300.f, 0.f)
14 Записывает в MaxRotationalVelocity значение FRotator(80.f, 100.f, 0.f)
15 Записывает в MinPitch значение -85.f
16 Записывает в MaxPitch значение 85.f
18 Записывает в WalkingFriction значение 4.f
19 Записывает в WalkingSpeed значение 165.f
20 Записывает в WalkingAcceleration значение 500.f
22 Записывает в BrakingDecelerationWalking значение 0.f
```

<a id="sym-592905"></a>

## UArchVisCharMovementComponent::OnRegister

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharMovementComponent.cpp, строка 25 · function

```
void UArchVisCharMovementComponent::OnRegister()
```

AST · строки 25–33

```
27 Вызывает Super::OnRegister()
30 Записывает в GroundFriction значение WalkingFriction
31 Записывает в MaxWalkSpeed значение WalkingSpeed
32 Записывает в MaxAcceleration значение WalkingAcceleration
```

<a id="sym-592906"></a>

## UArchVisCharMovementComponent::PhysWalking

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharMovementComponent.cpp, строка 35 · function

```
void UArchVisCharMovementComponent::PhysWalking(float DeltaTime,int32 Iterations)
```

AST · строки 35–129

```
38 Вызывает Super::PhysWalking(DeltaTime, Iterations)
45 Если (CurrentRotInput.Yaw == 0)
48   Если (CurrentRotationalVelocity.Yaw > 0.f)
50     Обновляет CurrentRotationalVelocity.Yaw операцией -= с RotationalDeceleration.Yaw * DeltaTime
51     Записывает в CurrentRotationalVelocity.Yaw значение FMath::Max(CurrentRotationalVelocity.Yaw, 0.f)
53   Иначе
55     Обновляет CurrentRotationalVelocity.Yaw операцией += с RotationalDeceleration.Yaw * DeltaTime
56     Записывает в CurrentRotationalVelocity.Yaw значение FMath::Min(CurrentRotationalVelocity.Yaw, 0.f)
59 Иначе
64   Объявляет — float const MaxYawVelMag = FMath::Min(1.f, FMath::Abs(CurrentRotInput.Yaw)) * MaxRotationalVelocity.Yaw;
65   Объявляет — float const MaxDeltaYawVel = FMath::Max(0.f, MaxYawVelMag - CurrentRotationalVelocity.Yaw);
66   Объявляет — float const MinDeltaYawVel = FMath::Min(0.f, -(CurrentRotationalVelocity.Yaw + MaxYawVelMag));
67   Объявляет — float const DeltaYaw = FMath::Clamp(CurrentRotInput.Yaw * RotationalAcceleration.Yaw * DeltaTime, MinDeltaYawVel, MaxDeltaYawVel);
68   Обновляет CurrentRotationalVelocity.Yaw операцией += с DeltaYaw
72 Если (CurrentRotInput.Pitch == 0)
75   Если (CurrentRotationalVelocity.Pitch > 0.f)
77     Обновляет CurrentRotationalVelocity.Pitch операцией -= с RotationalDeceleration.Pitch * DeltaTime
78     Записывает в CurrentRotationalVelocity.Pitch значение FMath::Max(CurrentRotationalVelocity.Pitch, 0.f)
80   Иначе
82     Обновляет CurrentRotationalVelocity.Pitch операцией += с RotationalDeceleration.Pitch * DeltaTime
83     Записывает в CurrentRotationalVelocity.Pitch значение FMath::Min(CurrentRotationalVelocity.Pitch, 0.f)
86 Иначе
88   Объявляет — float const MaxPitchVelMag = FMath::Min(1.f, FMath::Abs(CurrentRotInput.Pitch)) * MaxRotationalVelocity.Pitch;
89   Объявляет — float const MaxDeltaPitchVel = FMath::Max(0.f, MaxPitchVelMag - CurrentRotationalVelocity.Pitch);
90   Объявляет — float const MinDeltaPitchVel = FMath::Min(0.f, -(CurrentRotationalVelocity.Pitch + MaxPitchVelMag));
91   Объявляет — float const DeltaPitch = FMath::Clamp(CurrentRotInput.Pitch * RotationalAcceleration.Pitch * DeltaTime, MinDeltaPitchVel, MaxDeltaPitchVel);
92   Обновляет CurrentRotationalVelocity.Pitch операцией += с DeltaPitch
96 Объявляет — FRotator RotDelta = CurrentRotationalVelocity * DeltaTime;
97 Если (!RotDelta.IsNearlyZero() && CharacterOwner)
99   Объявляет — FRotator const ViewRot = CharacterOwner->GetControlRotation();
100   Объявляет — FRotator const ComponentRot = UpdatedComponent->GetComponentRotation();
101   Объявляет — FRotator const CurrentComponentRot(ViewRot.Pitch, ComponentRot.Yaw, ComponentRot.Roll);
104   Объявляет — float const CurrentPitch = CurrentComponentRot.Pitch;
105   Объявляет — float const MinDeltaPitch = MinPitch - CurrentPitch;
106   Объявляет — float const MaxDeltaPitch = MaxPitch - CurrentPitch;
107   Объявляет — float const OldPitch = RotDelta.Pitch;
108   Записывает в RotDelta.Pitch значение FMath::Clamp(RotDelta.Pitch, MinDeltaPitch, MaxDeltaPitch)
109   Если (OldPitch != RotDelta.Pitch)
112     Записывает в CurrentRotationalVelocity.Pitch значение 0.f
115   Объявляет — FRotator const NewRot = CurrentComponentRot + RotDelta;
117   Объявляет — FHitResult Hit(1.f);
118   Вызывает SafeMoveUpdatedComponent(FVector::ZeroVector, FRotator(0.f, NewRot.Yaw, NewRot.Roll), false, Hit)
119   Вызывает CharacterOwner->GetController()->SetControlRotation(FRotator(NewRot.Pitch, 0.f, 0.f))
122   Объявляет — float const PercentSpeed = (90.f - fabs(NewRot.Pitch)) / 90.f;
123   Записывает в MaxWalkSpeed значение WalkingSpeed * PercentSpeed
124   Записывает в MaxAcceleration значение WalkingAcceleration * PercentSpeed
128 Записывает в CurrentRotInput значение FRotator::ZeroRotator
```

<a id="sym-592907"></a>

## UArchVisCharMovementComponent::AddRotInput

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharMovementComponent.cpp, строка 131 · function

```
void UArchVisCharMovementComponent::AddRotInput(float Pitch,float Yaw,float Roll)
```

AST · строки 131–136

```
133 Обновляет CurrentRotInput.Roll операцией += с Roll
134 Обновляет CurrentRotInput.Pitch операцией += с Pitch
135 Обновляет CurrentRotInput.Yaw операцией += с Yaw
```

<a id="sym-592908"></a>

## AArchVisCharacter::AArchVisCharacter

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 10 · function

```
AArchVisCharacter::AArchVisCharacter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–26

```
11 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UArchVisCharMovementComponent>(ACharacter::CharacterMovementComponentName))
13 Записывает в TurnAxisName значение TEXT("Turn")
14 Записывает в TurnAtRateAxisName значение TEXT("TurnRate")
15 Записывает в LookUpAxisName значение TEXT("LookUp")
16 Записывает в LookUpAtRateAxisName значение TEXT("LookUpRate")
17 Записывает в MoveForwardAxisName значение TEXT("MoveForward")
18 Записывает в MoveRightAxisName значение TEXT("MoveRight")
20 Записывает в bUseControllerRotationPitch значение false
21 Записывает в bUseControllerRotationYaw значение false
22 Записывает в bUseControllerRotationRoll значение false
24 Записывает в MouseSensitivityScale_Pitch значение 0.025f
25 Записывает в MouseSensitivityScale_Yaw значение 0.025f
```

<a id="sym-592909"></a>

## AArchVisCharacter::GetArchVisCharMoveComponent

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 28 · function

```
UArchVisCharMovementComponent * AArchVisCharacter::GetArchVisCharMoveComponent() const
```

AST · строки 28–31

```
30 Возвращает Cast<UArchVisCharMovementComponent>(GetMovementComponent())
```

<a id="sym-592910"></a>

## AArchVisCharacter::SetupPlayerInputComponent

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 33 · function

```
void AArchVisCharacter::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 33–44

```
35 Вызывает Super::SetupPlayerInputComponent(PlayerInputComponent)
37 Вызывает PlayerInputComponent->BindAxis(*TurnAxisName, this, &AArchVisCharacter::Turn)
38 Вызывает PlayerInputComponent->BindAxis(*LookUpAxisName, this, &AArchVisCharacter::LookUp)
39 Вызывает PlayerInputComponent->BindAxis(*TurnAtRateAxisName, this, &AArchVisCharacter::TurnAtRate)
40 Вызывает PlayerInputComponent->BindAxis(*LookUpAtRateAxisName, this, &AArchVisCharacter::LookUpAtRate)
42 Вызывает PlayerInputComponent->BindAxis(*MoveForwardAxisName, this, &AArchVisCharacter::MoveForward)
43 Вызывает PlayerInputComponent->BindAxis(*MoveRightAxisName, this, &AArchVisCharacter::MoveRight)
```

<a id="sym-592911"></a>

## AArchVisCharacter::Turn

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 46 · function

```
void AArchVisCharacter::Turn(float Val)
```

AST · строки 46–61

```
49 Если (Val != 0.f)
51   Объявляет — UArchVisCharMovementComponent* const MoveComp = GetArchVisCharMoveComponent();
52   Если (MoveComp)
55     Объявляет — float const InputVelocity = Val / GetWorld()->GetDeltaSeconds();
57     Объявляет — float const ClampedVal = FMath::Clamp(MouseSensitivityScale_Yaw * InputVelocity, -1.f, 1.f);
58     Вызывает MoveComp->AddRotInput(0.f, ClampedVal, 0.f)
```

<a id="sym-592912"></a>

## AArchVisCharacter::TurnAtRate

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 63 · function

```
void AArchVisCharacter::TurnAtRate(float Val)
```

AST · строки 63–73

```
65 Если (Val != 0.f)
67   Объявляет — UArchVisCharMovementComponent* const MoveComp = GetArchVisCharMoveComponent();
68   Если (MoveComp)
70     Вызывает MoveComp->AddRotInput(0.f, Val, 0.f)
```

<a id="sym-592913"></a>

## AArchVisCharacter::LookUp

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 75 · function

```
void AArchVisCharacter::LookUp(float Val)
```

AST · строки 75–90

```
78 Если (Val != 0.f)
80   Объявляет — UArchVisCharMovementComponent* const MoveComp = GetArchVisCharMoveComponent();
81   Если (MoveComp)
84     Объявляет — float const InputVelocity = Val / GetWorld()->GetDeltaSeconds();
86     Объявляет — float const ClampedVal = FMath::Clamp(MouseSensitivityScale_Pitch * InputVelocity, -1.f, 1.f);
87     Вызывает MoveComp->AddRotInput(-ClampedVal, 0.f, 0.f)
```

<a id="sym-592914"></a>

## AArchVisCharacter::LookUpAtRate

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 92 · function

```
void AArchVisCharacter::LookUpAtRate(float Val)
```

AST · строки 92–102

```
94 Если (Val != 0.f)
96   Объявляет — UArchVisCharMovementComponent* const MoveComp = GetArchVisCharMoveComponent();
97   Если (MoveComp)
99     Вызывает MoveComp->AddRotInput(-Val, 0.f, 0.f)
```

<a id="sym-592915"></a>

## AArchVisCharacter::MoveRight

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 104 · function

```
void AArchVisCharacter::MoveRight(float Val)
```

AST · строки 104–116

```
106 Если (Val != 0.f)
108   Если (GetController())
110     Объявляет — FRotator const ControlSpaceRot = GetActorRotation();
113     Вызывает AddMovementInput(FRotationMatrix(ControlSpaceRot).GetScaledAxis(EAxis::Y), Val)
```

<a id="sym-592916"></a>

## AArchVisCharacter::MoveForward

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 118 · function

```
void AArchVisCharacter::MoveForward(float Val)
```

AST · строки 118–130

```
120 Если (Val != 0.f)
122   Если (GetController())
124     Объявляет — FRotator const ControlSpaceRot = GetActorRotation();
127     Вызывает AddMovementInput(FRotationMatrix(ControlSpaceRot).GetScaledAxis(EAxis::X), Val)
```

<a id="sym-592917"></a>

## AArchVisCharacter::GetViewRotation

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacter.cpp, строка 132 · function

```
FRotator AArchVisCharacter::GetViewRotation() const
```

AST · строки 132–138

```
135 Объявляет — float const Pitch = GetControlRotation().Pitch;
136 Объявляет — float const Yaw = GetActorRotation().Yaw;
137 Возвращает FRotator(Pitch, Yaw, 0.f)
```

<a id="sym-592918"></a>

## FArchVisCharacterPlugin::StartupModule

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacterPlugin.cpp, строка 9 · prototype

```
void FArchVisCharacterPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-592919"></a>

## FArchVisCharacterPlugin::ShutdownModule

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacterPlugin.cpp, строка 10 · prototype

```
void FArchVisCharacterPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0593.md#sym-592921)

<a id="sym-592920"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacterPlugin.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FArchVisCharacterPlugin,ArchVisCharacter)
```

Границы Ctags · строки 13–19

```
17 Пустое тело функции.
```

<a id="sym-592921"></a>

## FArchVisCharacterPlugin::ShutdownModule

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Private/ArchVisCharacterPlugin.cpp, строка 21 · function

```
void FArchVisCharacterPlugin::ShutdownModule()
```

AST · строки 21–24

```
22 Пустое тело функции.
```

<a id="sym-592922"></a>

## UArchVisCharMovementComponent::UArchVisCharMovementComponent

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharMovementComponent.h, строка 19 · prototype

```
UE_API UArchVisCharMovementComponent::UArchVisCharMovementComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0593.md#sym-592904)

Комментарий исходника

```
Ctor
```

<a id="sym-592923"></a>

## UArchVisCharMovementComponent::AddRotInput

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharMovementComponent.h, строка 55 · prototype

```
UE_API void UArchVisCharMovementComponent::AddRotInput(float Pitch,float Yaw,float Roll)
```

[Разбор связанной реализации](symbols-0593.md#sym-592907)

Комментарий исходника

```
Adds rotational input.
```

<a id="sym-592924"></a>

## UArchVisCharMovementComponent::PhysWalking

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharMovementComponent.h, строка 63 · prototype

```
UE_API void UArchVisCharMovementComponent::PhysWalking(float DeltaTime,int32 Iterations)
```

[Разбор связанной реализации](symbols-0593.md#sym-592906)

<a id="sym-592925"></a>

## UArchVisCharMovementComponent::OnRegister

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharMovementComponent.h, строка 64 · prototype

```
UE_API void UArchVisCharMovementComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0593.md#sym-592905)

<a id="sym-592926"></a>

## AArchVisCharacter::AArchVisCharacter

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 21 · prototype

```
UE_API AArchVisCharacter::AArchVisCharacter(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0593.md#sym-592908)

Комментарий исходника

```
Ctor
```

<a id="sym-592927"></a>

## AArchVisCharacter::GetArchVisCharMoveComponent

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 58 · prototype

```
UE_API class UArchVisCharMovementComponent * AArchVisCharacter::GetArchVisCharMoveComponent() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592909)

Комментарий исходника

```
helper
```

<a id="sym-592928"></a>

## AArchVisCharacter::SetupPlayerInputComponent

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 60 · prototype

```
UE_API void AArchVisCharacter::SetupPlayerInputComponent(UInputComponent * InputComponent)
```

[Разбор связанной реализации](symbols-0593.md#sym-592910)

<a id="sym-592929"></a>

## AArchVisCharacter::GetViewRotation

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 61 · prototype

```
UE_API FRotator AArchVisCharacter::GetViewRotation() const
```

[Разбор связанной реализации](symbols-0593.md#sym-592917)

<a id="sym-592930"></a>

## AArchVisCharacter::Turn

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 64 · prototype

```
UE_API void AArchVisCharacter::Turn(float Val)
```

[Разбор связанной реализации](symbols-0593.md#sym-592911)

Комментарий исходника

```
input handlers
```

<a id="sym-592931"></a>

## AArchVisCharacter::TurnAtRate

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 65 · prototype

```
UE_API void AArchVisCharacter::TurnAtRate(float Val)
```

[Разбор связанной реализации](symbols-0593.md#sym-592912)

<a id="sym-592932"></a>

## AArchVisCharacter::LookUp

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 66 · prototype

```
UE_API void AArchVisCharacter::LookUp(float Val)
```

[Разбор связанной реализации](symbols-0593.md#sym-592913)

<a id="sym-592933"></a>

## AArchVisCharacter::LookUpAtRate

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 67 · prototype

```
UE_API void AArchVisCharacter::LookUpAtRate(float Val)
```

[Разбор связанной реализации](symbols-0593.md#sym-592914)

<a id="sym-592934"></a>

## AArchVisCharacter::MoveRight

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 68 · prototype

```
UE_API void AArchVisCharacter::MoveRight(float Val)
```

[Разбор связанной реализации](symbols-0593.md#sym-592915)

<a id="sym-592935"></a>

## AArchVisCharacter::MoveForward

Plugins/Runtime/ArchVisCharacter/Source/ArchVisCharacter/Public/ArchVisCharacter.h, строка 69 · prototype

```
UE_API void AArchVisCharacter::MoveForward(float Val)
```

[Разбор связанной реализации](symbols-0593.md#sym-592916)

<a id="sym-592936"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AssetTags)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-592937"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetTags,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-592938"></a>

## AssetTagsSubsystemUtil::ECollectionShareType_To_ECollectionScriptingShareType

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 28 · function

```
ECollectionScriptingShareType AssetTagsSubsystemUtil::ECollectionShareType_To_ECollectionScriptingShareType(const ECollectionShareType::Type ShareType)
```

AST · строки 28–35

```
30 Операция — static_assert((int32)ECollectionShareType::CST_Local == (int32)ECollectionScriptingShareType::Local + 1, "ECollectionShareType::CST_Local is expected to be ECollectionScriptingShareType::Local + 1");
31 Операция — static_assert((int32)ECollectionShareType::CST_Private == (int32)ECollectionScriptingShareType::Private + 1, "ECollectionShareType::CST_Private is expected to be ECollectionScriptingShareType::Private + 1");
32 Операция — static_assert((int32)ECollectionShareType::CST_Shared == (int32)ECollectionScriptingShareType::Shared + 1, "ECollectionShareType::CST_Shared is expected to be ECollectionScriptingShareType::Shared + 1");
34 Возвращает (ECollectionScriptingShareType)((int32)ShareType - 1)
```

<a id="sym-592939"></a>

## AssetTagsSubsystemUtil::FindCollectionByName

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 37 · function

```
bool AssetTagsSubsystemUtil::FindCollectionByName(ICollectionContainer & CollectionContainer,const FName Name,FCollectionScriptingRef & OutCollection)
```

AST · строки 37–57

```
39 Объявляет — TArray<FCollectionNameType> CollectionNamesAndTypes;
40 Вызывает CollectionContainer.GetCollections(Name, CollectionNamesAndTypes)
42 Если (CollectionNamesAndTypes.Num() == 0)
44   Вызывает UE_LOGF(LogAssetTags, Warning, "No collection found called '%ls'", *Name.ToString())
45   Возвращает false
47 Иначе
47   Если (CollectionNamesAndTypes.Num() > 1)
49     Вызывает UE_LOGF(LogAssetTags, Warning, "%d collections found called '%ls'; ambiguous result", CollectionNamesAndTypes.Num(), *Name.ToString())
50     Возвращает false
53 Записывает в OutCollection значение { .Container = CollectionContainer.GetCollectionSource()->GetName(), .Name = CollectionNamesAndTypes[0].Name, .ShareType = AssetTagsSubsystemUtil::ECollectionShareType_To_ECollectionScriptingShareType(CollectionNamesAndTypes[0].Type) }
56 Возвращает true
```

<a id="sym-592940"></a>

## UAssetTagsSubsystem::CreateCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 61 · function

```
bool UAssetTagsSubsystem::CreateCollection(const FName Name,const ECollectionScriptingShareType ShareType)
```

AST · строки 61–71

```
63 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
65   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
66   Объявляет — FCollectionScriptingRef NewCollection;
67   Возвращает Subsystem->CreateCollection(FCollectionScriptingContainerSource{ CollectionContainer->GetCollectionSource()->GetName(), CollectionContainer->GetCollectionSource()->GetTitle() }, Name, ShareType, NewCollection)
70 Возвращает false
```

<a id="sym-592941"></a>

## UAssetTagsSubsystem::DestroyCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 73 · function

```
bool UAssetTagsSubsystem::DestroyCollection(const FName Name)
```

AST · строки 73–86

```
75 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
77   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
78   Объявляет — FCollectionScriptingRef Collection;
79   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, Collection))
81     Возвращает Subsystem->DestroyCollection(Collection)
85 Возвращает false
```

<a id="sym-592942"></a>

## UAssetTagsSubsystem::RenameCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 88 · function

```
bool UAssetTagsSubsystem::RenameCollection(const FName Name,const FName NewName)
```

AST · строки 88–102

```
90 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
92   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
94   Объявляет — FCollectionScriptingRef Collection;
95   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, Collection))
97     Возвращает Subsystem->RenameCollection(Collection, NewName, Collection.ShareType)
101 Возвращает false
```

<a id="sym-592943"></a>

## UAssetTagsSubsystem::ReparentCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 104 · function

```
bool UAssetTagsSubsystem::ReparentCollection(const FName Name,const FName NewParentName)
```

AST · строки 104–122

```
106 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
108   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
110   Объявляет — FCollectionScriptingRef ResolvedCollection;
111   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
113     Объявляет — FCollectionScriptingRef ResolvedParentCollection { .Container = CollectionContainer->GetCollectionSource()->GetName() };
114     Если (NewParentName.IsNone() || AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, NewParentName, ResolvedParentCollection))
116       Возвращает Subsystem->ReparentCollection(ResolvedCollection, ResolvedParentCollection)
121 Возвращает false
```

<a id="sym-592944"></a>

## UAssetTagsSubsystem::EmptyCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 124 · function

```
bool UAssetTagsSubsystem::EmptyCollection(const FName Name)
```

AST · строки 124–138

```
126 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
128   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
130   Объявляет — FCollectionScriptingRef ResolvedCollection;
131   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
133     Возвращает Subsystem->EmptyCollection(ResolvedCollection)
137 Возвращает false
```

<a id="sym-592945"></a>

## UAssetTagsSubsystem::K2_AddAssetToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 140 · function

```
bool UAssetTagsSubsystem::K2_AddAssetToCollection(const FName Name,const FSoftObjectPath & AssetPath)
```

AST · строки 140–154

```
142 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
144   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
146   Объявляет — FCollectionScriptingRef ResolvedCollection;
147   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
149     Возвращает Subsystem->AddAssetToCollection(ResolvedCollection, AssetPath)
153 Возвращает false
```

<a id="sym-592946"></a>

## UAssetTagsSubsystem::AddAssetToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 156 · function

```
bool UAssetTagsSubsystem::AddAssetToCollection(const FName Name,const FName AssetPathName)
```

AST с фрагментами · строки 156–161

```
158 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_AddAssetToCollection(Name, FSoftObjectPath(AssetPathName.ToString()));
160 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592947"></a>

## UAssetTagsSubsystem::AddAssetDataToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 163 · function

```
bool UAssetTagsSubsystem::AddAssetDataToCollection(const FName Name,const FAssetData & AssetData)
```

AST с фрагментами · строки 163–168

```
165 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_AddAssetToCollection(Name, AssetData.GetSoftObjectPath());
167 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592948"></a>

## UAssetTagsSubsystem::AddAssetPtrToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 170 · function

```
bool UAssetTagsSubsystem::AddAssetPtrToCollection(const FName Name,const UObject * AssetPtr)
```

AST с фрагментами · строки 170–175

```
172 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_AddAssetToCollection(Name, FSoftObjectPath(AssetPtr));
174 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592949"></a>

## UAssetTagsSubsystem::K2_AddAssetsToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 177 · function

```
bool UAssetTagsSubsystem::K2_AddAssetsToCollection(const FName Name,const TArray<FSoftObjectPath> & AssetPaths)
```

AST · строки 177–191

```
179 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
181   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
183   Объявляет — FCollectionScriptingRef ResolvedCollection;
184   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
186     Возвращает Subsystem->AddAssetsToCollection(ResolvedCollection, AssetPaths)
190 Возвращает false
```

<a id="sym-592950"></a>

## UAssetTagsSubsystem::AddAssetsToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 193 · function

```
bool UAssetTagsSubsystem::AddAssetsToCollection(const FName Name,const TArray<FName> & AssetPathNames)
```

AST с фрагментами · строки 193–198

```
195 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_AddAssetsToCollection(Name, UE::SoftObjectPath::Private::ConvertObjectPathNames(AssetPathNames));
197 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592951"></a>

## UAssetTagsSubsystem::AddAssetDatasToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 200 · function

```
bool UAssetTagsSubsystem::AddAssetDatasToCollection(const FName Name,const TArray<FAssetData> & AssetDatas)
```

AST с фрагментами · строки 200–212

```
202 Объявляет — TArray<FSoftObjectPath> AssetPaths;
203 Вызывает AssetPaths.Reserve(AssetDatas.Num())
204 Перебор — for (const FAssetData& AssetData : AssetDatas)
206   Вызывает AssetPaths.Add(AssetData.GetSoftObjectPath())
209 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_AddAssetsToCollection(Name, AssetPaths);
211 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592952"></a>

## UAssetTagsSubsystem::AddAssetPtrsToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 214 · function

```
bool UAssetTagsSubsystem::AddAssetPtrsToCollection(const FName Name,const TArray<UObject * > & AssetPtrs)
```

AST с фрагментами · строки 214–226

```
216 Объявляет — TArray<FSoftObjectPath> AssetPaths;
217 Вызывает AssetPaths.Reserve(AssetPtrs.Num())
218 Перебор — for (const UObject* AssetPtr : AssetPtrs)
220   Вызывает AssetPaths.Add(FSoftObjectPath(AssetPtr))
223 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_AddAssetsToCollection(Name, AssetPaths);
225 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592953"></a>

## UAssetTagsSubsystem::K2_RemoveAssetFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 228 · function

```
bool UAssetTagsSubsystem::K2_RemoveAssetFromCollection(const FName Name,const FSoftObjectPath & AssetPath)
```

AST · строки 228–242

```
230 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
232   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
234   Объявляет — FCollectionScriptingRef ResolvedCollection;
235   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
237     Возвращает Subsystem->RemoveAssetFromCollection(ResolvedCollection, AssetPath)
241 Возвращает false
```

<a id="sym-592954"></a>

## UAssetTagsSubsystem::RemoveAssetFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 244 · function

```
bool UAssetTagsSubsystem::RemoveAssetFromCollection(const FName Name,const FName AssetPathName)
```

AST с фрагментами · строки 244–249

```
246 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_RemoveAssetFromCollection(Name, FSoftObjectPath(AssetPathName.ToString()));
248 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592955"></a>

## UAssetTagsSubsystem::RemoveAssetDataFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 251 · function

```
bool UAssetTagsSubsystem::RemoveAssetDataFromCollection(const FName Name,const FAssetData & AssetData)
```

AST с фрагментами · строки 251–256

```
253 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_RemoveAssetFromCollection(Name, AssetData.GetSoftObjectPath());
255 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592956"></a>

## UAssetTagsSubsystem::RemoveAssetPtrFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 258 · function

```
bool UAssetTagsSubsystem::RemoveAssetPtrFromCollection(const FName Name,const UObject * AssetPtr)
```

AST с фрагментами · строки 258–263

```
260 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_RemoveAssetFromCollection(Name, FSoftObjectPath(AssetPtr));
262 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592957"></a>

## UAssetTagsSubsystem::K2_RemoveAssetsFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 265 · function

```
bool UAssetTagsSubsystem::K2_RemoveAssetsFromCollection(const FName Name,const TArray<FSoftObjectPath> & AssetPaths)
```

AST · строки 265–279

```
267 Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
269   Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
271   Объявляет — FCollectionScriptingRef ResolvedCollection;
272   Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
274     Возвращает Subsystem->RemoveAssetsFromCollection(ResolvedCollection, AssetPaths)
278 Возвращает false
```

<a id="sym-592958"></a>

## UAssetTagsSubsystem::RemoveAssetsFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 281 · function

```
bool UAssetTagsSubsystem::RemoveAssetsFromCollection(const FName Name,const TArray<FName> & AssetPathNames)
```

AST с фрагментами · строки 281–286

```
283 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_RemoveAssetsFromCollection(Name, UE::SoftObjectPath::Private::ConvertObjectPathNames(AssetPathNames));
285 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592959"></a>

## UAssetTagsSubsystem::RemoveAssetDatasFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 288 · function

```
bool UAssetTagsSubsystem::RemoveAssetDatasFromCollection(const FName Name,const TArray<FAssetData> & AssetDatas)
```

AST с фрагментами · строки 288–299

```
290 Объявляет — TArray<FSoftObjectPath> AssetPaths;
291 Вызывает AssetPaths.Reserve(AssetDatas.Num())
292 Перебор — for (const FAssetData& AssetData : AssetDatas)
294   Вызывает AssetPaths.Add(AssetData.GetSoftObjectPath())
296 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_RemoveAssetsFromCollection(Name, AssetPaths);
298 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592960"></a>

## UAssetTagsSubsystem::RemoveAssetPtrsFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 301 · function

```
bool UAssetTagsSubsystem::RemoveAssetPtrsFromCollection(const FName Name,const TArray<UObject * > & AssetPtrs)
```

AST с фрагментами · строки 301–312

```
303 Объявляет — TArray<FSoftObjectPath> AssetPaths;
304 Вызывает AssetPaths.Reserve(AssetPtrs.Num())
305 Перебор — for (const UObject* AssetPtr : AssetPtrs)
307   Вызывает AssetPaths.Add(FSoftObjectPath(AssetPtr))
309 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return K2_RemoveAssetsFromCollection(Name, AssetPaths);
311 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-592961"></a>

## UAssetTagsSubsystem::CollectionExists

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 316 · function

```
bool UAssetTagsSubsystem::CollectionExists(const FName Name)
```

AST · строки 316–340

```
318 Объявляет — bool bExists = false;
320 Ветка препроцессора — #if WITH_EDITOR
322   Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
324     Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
326     Объявляет — TArray<FCollectionScriptingRef> FoundCollections;
327     Записывает в bExists значение Subsystem->GetCollectionsByName(FCollectionScriptingContainerSource{ CollectionContainer->GetCollectionSource()->GetName(), CollectionContainer->GetCollectionSource()->GetTitle() }, Name, FoundCollections)
330   Ветка препроцессора — #else // WITH_EDITOR
332     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
334     Объявляет — const FString TagNameStr = FString::Printf(TEXT("%s%s"), FAssetData::GetCollectionTagPrefix(), *Name.ToString());
335     Записывает в bExists значение AssetRegistry.ContainsTag(*TagNameStr)
339 Возвращает bExists
```

<a id="sym-592962"></a>

## UAssetTagsSubsystem::GetCollections

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 342 · function

```
TArray<FName> UAssetTagsSubsystem::GetCollections()
```

AST · строки 342–387

```
344 Объявляет — TArray<FName> CollectionNames;
346 Ветка препроцессора — #if WITH_EDITOR
348   Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
350     Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
352     Объявляет — TArray<FCollectionScriptingRef> Collections;
353     Если (Subsystem->GetCollections(FCollectionScriptingContainerSource{ CollectionContainer->GetCollectionSource()->GetName(), CollectionContainer->GetCollectionSource()->GetTitle() }, Collections))
355       Вызывает CollectionNames.Reserve(Collections.Num())
356       Перебор — for (const FCollectionScriptingRef& Collection : Collections)
358         Вызывает CollectionNames.AddUnique(Collection.Name)
363   Ветка препроцессора — #else // WITH_EDITOR
365     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
367     Объявляет — FStringView CollectionTagPrefix(FAssetData::GetCollectionTagPrefix());
369     Объявляет — FString TagNameStr;
370     Вызывает AssetRegistry.ReadLockEnumerateAllTagToAssetDatas( [&TagNameStr, &CollectionTagPrefix, &CollectionNames](FName TagName, IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets) { TagName.ToString(TagNameStr); if (FStringView(TagNameStr).StartsWith(CollectionTagPrefix, ESearchCase::IgnoreCase)) { const FString TrimmedTagNameStr = TagNameStr.Mid(CollectionTagPrefix.Len()); CollectionNames.Add(*TrimmedTagNameStr); } return true; })
385 Вызывает CollectionNames.Sort(FNameLexicalLess())
386 Возвращает CollectionNames
```

<a id="sym-592963"></a>

## UAssetTagsSubsystem::GetCollections::__anon444d47be0102

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 372 · function

```
UAssetTagsSubsystem::GetCollections::__anon444d47be0102(FName TagName, IAssetRegistry::FEnumerateAssetDatasFunc EnumerateAssets)
```

Лямбда AST · строки 372–381

```
371 Захват лямбды — [&TagNameStr, &CollectionTagPrefix, &CollectionNames]
373 Вызывает TagName.ToString(TagNameStr)
374 Если (FStringView(TagNameStr).StartsWith(CollectionTagPrefix, ESearchCase::IgnoreCase))
376   Объявляет — const FString TrimmedTagNameStr = TagNameStr.Mid(CollectionTagPrefix.Len());
377   Вызывает CollectionNames.Add(*TrimmedTagNameStr)
380 Возвращает true
```

<a id="sym-592964"></a>

## UAssetTagsSubsystem::GetAssetsInCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 389 · function

```
TArray<FAssetData> UAssetTagsSubsystem::GetAssetsInCollection(const FName Name)
```

AST · строки 389–421

```
391 Объявляет — TArray<FAssetData> Assets;
393 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
394 Ветка препроцессора — #if WITH_EDITOR
396   Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
398     Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
400     Объявляет — FCollectionScriptingRef ResolvedCollection;
401     Если (AssetTagsSubsystemUtil::FindCollectionByName(*CollectionContainer, Name, ResolvedCollection))
403       Вызывает Subsystem->GetAssetsInCollection(ResolvedCollection, Assets)
407   Ветка препроцессора — #else // WITH_EDITOR
409     Объявляет — const FString TagNameStr = FString::Printf(TEXT("%s%s"), FAssetData::GetCollectionTagPrefix(), *Name.ToString());
411     Объявляет — FARFilter Filter;
412     Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
413     Вызывает Filter.TagsAndValues.Add(*TagNameStr)
415     Вызывает AssetRegistry.GetAssets(Filter, Assets)
419 Вызывает Assets.Sort()
420 Возвращает Assets
```

<a id="sym-592965"></a>

## UAssetTagsSubsystem::K2_GetCollectionsContainingAsset

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 423 · function

```
TArray<FName> UAssetTagsSubsystem::K2_GetCollectionsContainingAsset(const FSoftObjectPath & AssetPath)
```

AST · строки 423–470

```
425 Объявляет — TArray<FName> CollectionNames;
427 Ветка препроцессора — #if WITH_EDITOR
429   Если (UCollectionManagerScriptingSubsystem* Subsystem = GEditor->GetEditorSubsystem<UCollectionManagerScriptingSubsystem>(); ensure(Subsystem))
431     Объявляет — const TSharedRef<ICollectionContainer>& CollectionContainer = FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer();
433     Объявляет — TArray<FCollectionScriptingRef> Collections;
434     Если (Subsystem->GetCollectionsContainingAsset(FCollectionScriptingContainerSource{ CollectionContainer->GetCollectionSource()->GetName(), CollectionContainer->GetCollectionSource()->GetTitle() }, AssetPath, Collections))
436       Вызывает CollectionNames.Reserve(Collections.Num())
437       Перебор — for (const FCollectionScriptingRef& Collection : Collections)
439         Вызывает CollectionNames.Add(Collection.Name)
444   Ветка препроцессора — #else // WITH_EDITOR
446     Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
448     Объявляет — const bool bIncludeOnlyOnDiskAssets = true;
449     Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(AssetPath, bIncludeOnlyOnDiskAssets);
450     Если (AssetData.IsValid())
452       Объявляет — const TCHAR* CollectionTagPrefix = FAssetData::GetCollectionTagPrefix();
453       Объявляет — const int32 CollectionTagPrefixLen = FCString::Strlen(CollectionTagPrefix);
455       Перебор — for (const auto& TagAndValuePair : AssetData.TagsAndValues)
457         Объявляет — const FString TagNameStr = TagAndValuePair.Key.ToString();
458         Если (TagNameStr.StartsWith(CollectionTagPrefix))
460           Объявляет — const FString TrimmedTagNameStr = TagNameStr.Mid(CollectionTagPrefixLen);
461           Вызывает CollectionNames.Add(*TrimmedTagNameStr)
468 Вызывает CollectionNames.Sort(FNameLexicalLess())
469 Возвращает CollectionNames
```

<a id="sym-592966"></a>

## UAssetTagsSubsystem::GetCollectionsContainingAsset

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 472 · function

```
TArray<FName> UAssetTagsSubsystem::GetCollectionsContainingAsset(const FName AssetPathName)
```

AST · строки 472–475

```
474 Возвращает K2_GetCollectionsContainingAsset(FSoftObjectPath(AssetPathName.ToString()))
```

<a id="sym-592967"></a>

## UAssetTagsSubsystem::GetCollectionsContainingAssetData

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 477 · function

```
TArray<FName> UAssetTagsSubsystem::GetCollectionsContainingAssetData(const FAssetData & AssetData)
```

AST · строки 477–483

```
482 Возвращает K2_GetCollectionsContainingAsset(AssetData.GetSoftObjectPath())
```

<a id="sym-592968"></a>

## UAssetTagsSubsystem::GetCollectionsContainingAssetPtr

Plugins/Runtime/AssetTags/Source/AssetTags/Private/AssetTagsSubsystem.cpp, строка 485 · function

```
TArray<FName> UAssetTagsSubsystem::GetCollectionsContainingAssetPtr(const UObject * AssetPtr)
```

AST · строки 485–491

```
490 Возвращает K2_GetCollectionsContainingAsset(FSoftObjectPath(AssetPtr))
```

<a id="sym-592969"></a>

## UAssetTagsSubsystem::CreateCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 29 · prototype

```
UE_API bool UAssetTagsSubsystem::CreateCollection(const FName Name,const ECollectionScriptingShareType ShareType)
```

[Разбор связанной реализации](symbols-0593.md#sym-592940)

Комментарий исходника

```
Create a new collection with the given name and share type.

@param Name Name to give to the collection.
@param ShareType Whether the collection should be local, private, or shared?

@return True if the collection was created, false otherwise (see the output log for details on error).
```

<a id="sym-592970"></a>

## UAssetTagsSubsystem::DestroyCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 40 · prototype

```
UE_API bool UAssetTagsSubsystem::DestroyCollection(const FName Name)
```

[Разбор связанной реализации](symbols-0593.md#sym-592941)

Комментарий исходника

```
Destroy the given collection.

@param Name Name of the collection to destroy.

@return True if the collection was destroyed, false otherwise (see the output log for details on error).
```

<a id="sym-592971"></a>

## UAssetTagsSubsystem::RenameCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 52 · prototype

```
UE_API bool UAssetTagsSubsystem::RenameCollection(const FName Name,const FName NewName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592942)

Комментарий исходника

```
Rename the given collection.

@param Name Name of the collection to rename.
@param NewName Name to give to the collection.

@return True if the collection was renamed, false otherwise (see the output log for details on error).
```

<a id="sym-592972"></a>

## UAssetTagsSubsystem::ReparentCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 64 · prototype

```
UE_API bool UAssetTagsSubsystem::ReparentCollection(const FName Name,const FName NewParentName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592943)

Комментарий исходника

```
Re-parent the given collection.

@param Name Name of the collection to re-parent.
@param NewParentName Name of the new parent collection, or None to have the collection become a root collection.

@return True if the collection was renamed, false otherwise (see the output log for details on error).
```

<a id="sym-592973"></a>

## UAssetTagsSubsystem::EmptyCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 75 · prototype

```
UE_API bool UAssetTagsSubsystem::EmptyCollection(const FName Name)
```

[Разбор связанной реализации](symbols-0593.md#sym-592944)

Комментарий исходника

```
Remove all assets from the given collection.

@param Name Name of the collection to modify.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592974"></a>

## UAssetTagsSubsystem::K2_AddAssetToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 87 · prototype

```
UE_API bool UAssetTagsSubsystem::K2_AddAssetToCollection(const FName Name,const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0593.md#sym-592945)

Комментарий исходника

```
Add the given asset to the given collection.

@param Name Name of the collection to modify.
@param AssetPathName Asset to add (its path name, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592975"></a>

## UAssetTagsSubsystem::AddAssetToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 91 · prototype

```
UE_API bool UAssetTagsSubsystem::AddAssetToCollection(const FName Name,const FName AssetPathName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592946)

<a id="sym-592976"></a>

## UAssetTagsSubsystem::AddAssetDataToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 103 · prototype

```
UE_API bool UAssetTagsSubsystem::AddAssetDataToCollection(const FName Name,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0593.md#sym-592947)

Комментарий исходника

```
Add the given asset to the given collection.

@param Name Name of the collection to modify.
@param AssetData Asset to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592977"></a>

## UAssetTagsSubsystem::AddAssetPtrToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 115 · prototype

```
UE_API bool UAssetTagsSubsystem::AddAssetPtrToCollection(const FName Name,const UObject * AssetPtr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592948)

Комментарий исходника

```
Add the given asset to the given collection.

@param Name Name of the collection to modify.
@param AssetPtr Asset to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592978"></a>

## UAssetTagsSubsystem::K2_AddAssetsToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 127 · prototype

```
UE_API bool UAssetTagsSubsystem::K2_AddAssetsToCollection(const FName Name,const TArray<FSoftObjectPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-0593.md#sym-592949)

Комментарий исходника

```
Add the given assets to the given collection.

@param Name Name of the collection to modify.
@param AssetPathNames Assets to add (their path names, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592979"></a>

## UAssetTagsSubsystem::AddAssetsToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 131 · prototype

```
UE_API bool UAssetTagsSubsystem::AddAssetsToCollection(const FName Name,const TArray<FName> & AssetPathNames)
```

[Разбор связанной реализации](symbols-0593.md#sym-592950)

<a id="sym-592980"></a>

## UAssetTagsSubsystem::AddAssetDatasToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 143 · prototype

```
UE_API bool UAssetTagsSubsystem::AddAssetDatasToCollection(const FName Name,const TArray<FAssetData> & AssetDatas)
```

[Разбор связанной реализации](symbols-0593.md#sym-592951)

Комментарий исходника

```
Add the given assets to the given collection.

@param Name Name of the collection to modify.
@param AssetDatas Assets to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592981"></a>

## UAssetTagsSubsystem::AddAssetPtrsToCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 155 · prototype

```
UE_API bool UAssetTagsSubsystem::AddAssetPtrsToCollection(const FName Name,const TArray<UObject * > & AssetPtrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592952)

Комментарий исходника

```
Add the given assets to the given collection.

@param Name Name of the collection to modify.
@param AssetPtrs Assets to add.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592982"></a>

## UAssetTagsSubsystem::K2_RemoveAssetFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 167 · prototype

```
UE_API bool UAssetTagsSubsystem::K2_RemoveAssetFromCollection(const FName Name,const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0593.md#sym-592953)

Комментарий исходника

```
Remove the given asset from the given collection.

@param Name Name of the collection to modify.
@param AssetPath Asset to remove (its path, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592983"></a>

## UAssetTagsSubsystem::RemoveAssetFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 171 · prototype

```
UE_API bool UAssetTagsSubsystem::RemoveAssetFromCollection(const FName Name,const FName AssetPathName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592954)

<a id="sym-592984"></a>

## UAssetTagsSubsystem::RemoveAssetDataFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 183 · prototype

```
UE_API bool UAssetTagsSubsystem::RemoveAssetDataFromCollection(const FName Name,const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0593.md#sym-592955)

Комментарий исходника

```
Remove the given asset from the given collection.

@param Name Name of the collection to modify.
@param AssetData Asset to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592985"></a>

## UAssetTagsSubsystem::RemoveAssetPtrFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 195 · prototype

```
UE_API bool UAssetTagsSubsystem::RemoveAssetPtrFromCollection(const FName Name,const UObject * AssetPtr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592956)

Комментарий исходника

```
Remove the given asset from the given collection.

@param Name Name of the collection to modify.
@param AssetPtr Asset to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592986"></a>

## UAssetTagsSubsystem::K2_RemoveAssetsFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 207 · prototype

```
UE_API bool UAssetTagsSubsystem::K2_RemoveAssetsFromCollection(const FName Name,const TArray<FSoftObjectPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-0593.md#sym-592957)

Комментарий исходника

```
Remove the given assets from the given collection.

@param Name Name of the collection to modify.
@param AssetPathNames Assets to remove (their path names, eg) /Game/MyFolder/MyAsset.MyAsset).

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592987"></a>

## UAssetTagsSubsystem::RemoveAssetsFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 211 · prototype

```
UE_API bool UAssetTagsSubsystem::RemoveAssetsFromCollection(const FName Name,const TArray<FName> & AssetPathNames)
```

[Разбор связанной реализации](symbols-0593.md#sym-592958)

<a id="sym-592988"></a>

## UAssetTagsSubsystem::RemoveAssetDatasFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 223 · prototype

```
UE_API bool UAssetTagsSubsystem::RemoveAssetDatasFromCollection(const FName Name,const TArray<FAssetData> & AssetDatas)
```

[Разбор связанной реализации](symbols-0593.md#sym-592959)

Комментарий исходника

```
Remove the given assets from the given collection.

@param Name Name of the collection to modify.
@param AssetDatas Assets to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592989"></a>

## UAssetTagsSubsystem::RemoveAssetPtrsFromCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 235 · prototype

```
UE_API bool UAssetTagsSubsystem::RemoveAssetPtrsFromCollection(const FName Name,const TArray<UObject * > & AssetPtrs)
```

[Разбор связанной реализации](symbols-0593.md#sym-592960)

Комментарий исходника

```
Remove the given assets from the given collection.

@param Name Name of the collection to modify.
@param AssetPtrs Assets to remove.

@return True if the collection was modified, false otherwise (see the output log for details on error).
```

<a id="sym-592990"></a>

## UAssetTagsSubsystem::CollectionExists

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 247 · prototype

```
UE_API bool UAssetTagsSubsystem::CollectionExists(const FName Name)
```

[Разбор связанной реализации](symbols-0593.md#sym-592961)

Комментарий исходника

```
Check whether the given collection exists.
Use this for in-game access. Use the Collections Manager Scripting Subsystem for any other use case.

@param Name Name of the collection to test.

@return True if the collection exists, false otherwise.
```

<a id="sym-592991"></a>

## UAssetTagsSubsystem::GetCollections

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 256 · prototype

```
UE_API TArray<FName> UAssetTagsSubsystem::GetCollections()
```

[Разбор связанной реализации](symbols-0593.md#sym-592962)

Комментарий исходника

```
Get the names of all available collections.
Use this for in-game access. Use the Collections Manager Scripting Subsystem for any other use case.

@return Names of all available collections.
```

<a id="sym-592992"></a>

## UAssetTagsSubsystem::GetAssetsInCollection

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 267 · prototype

```
UE_API TArray<FAssetData> UAssetTagsSubsystem::GetAssetsInCollection(const FName Name)
```

[Разбор связанной реализации](symbols-0593.md#sym-592964)

Комментарий исходника

```
Get the assets in the given collection.
Use this for in-game access. Use the Collections Manager Scripting Subsystem for any other use case.

@param Name Name of the collection to test.

@return Assets in the given collection.
```

<a id="sym-592993"></a>

## UAssetTagsSubsystem::K2_GetCollectionsContainingAsset

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 278 · prototype

```
UE_API TArray<FName> UAssetTagsSubsystem::K2_GetCollectionsContainingAsset(const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-0593.md#sym-592965)

Комментарий исходника

```
Get the names of the collections that contain the given asset.
Use this for in-game access. Use the Collections Manager Scripting Subsystem for any other use case.

@param AssetPathName Asset to test (its path name, eg) /Game/MyFolder/MyAsset.MyAsset).

@return Names of the collections that contain the asset.
```

<a id="sym-592994"></a>

## UAssetTagsSubsystem::GetCollectionsContainingAsset

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 282 · prototype

```
UE_API TArray<FName> UAssetTagsSubsystem::GetCollectionsContainingAsset(const FName AssetPathName)
```

[Разбор связанной реализации](symbols-0593.md#sym-592966)

<a id="sym-592995"></a>

## UAssetTagsSubsystem::GetCollectionsContainingAssetData

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 293 · prototype

```
UE_API TArray<FName> UAssetTagsSubsystem::GetCollectionsContainingAssetData(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0593.md#sym-592967)

Комментарий исходника

```
Get the names of the collections that contain the given asset.
Use this for in-game access. Use the Collections Manager Scripting Subsystem for any other use case.

@param AssetData Asset to test.

@return Names of the collections that contain the asset.
```

<a id="sym-592996"></a>

## UAssetTagsSubsystem::GetCollectionsContainingAssetPtr

Plugins/Runtime/AssetTags/Source/AssetTags/Public/AssetTagsSubsystem.h, строка 304 · prototype

```
UE_API TArray<FName> UAssetTagsSubsystem::GetCollectionsContainingAssetPtr(const UObject * AssetPtr)
```

[Разбор связанной реализации](symbols-0593.md#sym-592968)

Комментарий исходника

```
Get the names of the collections that contain the given asset.
Use this for in-game access. Use the Collections Manager Scripting Subsystem for any other use case.

@param AssetPtr Asset to test.

@return Names of the collections that contain the asset.
```

<a id="sym-592997"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-592998"></a>

## UAudioCapture::UAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 12 · function

```
UAudioCapture::UAudioCapture()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-592999"></a>

## UAudioCapture::~UAudioCapture

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 17 · function

```
UAudioCapture::~UAudioCapture()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-593000"></a>

## UAudioCapture::OpenDefaultAudioStream

Plugins/Runtime/AudioCapture/Source/AudioCapture/Private/AudioCapture.cpp, строка 22 · function

```
bool UAudioCapture::OpenDefaultAudioStream()
```

AST · строки 22–45

```
24 Если (!AudioCapture.IsStreamOpen())
26   Объявляет — Audio::FOnAudioCaptureFunction OnCapture = [this](const void* AudioData, int32 NumFrames, int32 InNumChannels, int32 InSampleRate, double StreamTime, bool bOverFlow) { OnGeneratedAudio((const float*)AudioData, NumFrames * InNumChannels); };
32   Объявляет — Audio::FAudioCaptureDeviceParams Params;
33   Если (AudioCapture.OpenAudioCaptureStream(Params, MoveTemp(OnCapture), 1024))
36     Объявляет — Audio::FCaptureDeviceInfo Info;
37     Если (AudioCapture.GetCaptureDeviceInfo(Info))
39       Вызывает Init(Info.PreferredSampleRate, Info.InputChannels)
40       Возвращает true
44 Возвращает false
```

