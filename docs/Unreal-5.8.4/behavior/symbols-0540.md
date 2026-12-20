# Записи 539001–540000

[По модулям](README.md) · [Предыдущий том](symbols-0539.md) · [Следующий том](symbols-0541.md)

<a id="sym-539001"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.cpp, строка 37 · function

```
void FOnlineAsyncTaskGDKQueryActivitiesForUsers::ProcessResults()
```

AST с фрагментами · строки 37–106

```
39 Объявляет — uint64 NumActivityResults = 0;
40 Объявляет — HRESULT Result = XblMultiplayerGetActivitiesForUsersResultCount(*AsyncBlock, &NumActivityResults);
42 Если (Result == S_OK)
44   Объявляет — TArray<XblMultiplayerActivityDetails> ActivityArray;
45   Вызывает ActivityArray.Reserve(NumActivityResults)
46   Записывает в Result значение XblMultiplayerGetActivitiesForUsersResult(*AsyncBlock, NumActivityResults, ActivityArray.GetData())
47   Если (Result == S_OK)
49     Вызывает ActivityArray.SetNum(NumActivityResults)
52     Вызывает Results.Empty(XUIDs.Num())
53     Перебор — for (uint64 GDKUserId : XUIDs)
55       Вызывает Results.Emplace(FUniqueNetIdGDK::Create(GDKUserId), FUniqueNetIdPtr())
58     Объявляет — FOnlineSessionGDKPtr GDKSessionInt = Subsystem->GetSessionInterfaceGDK();
59     Объявляет — const int32 FoundActivityCount = ActivityArray.Num();
60     Цикл — for (int32 Index = 0; Index < FoundActivityCount; ++Index)
62       Объявляет — const XblMultiplayerActivityDetails& UserActivity = ActivityArray[Index];
64       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Found User Activity:"))
65       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  OwnerXuid: %" UINT64_FMT), UserActivity.OwnerXuid)
66       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  bIsClosed: %d"), UserActivity.Closed)
67       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  HandleId: %ls"), UTF8_TO_TCHAR(UserActivity.HandleId))
68       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  JoinRestriction: %d"), EnumToUnderlyingType(UserActivity.JoinRestriction))
69       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MembersCount: %d"), UserActivity.MembersCount)
70       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MaxMembersCount: %d"), UserActivity.MaxMembersCount)
71       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MultiplayerSessionReference: %ls"), *FOnlineSessionMpsdGDK::SessionReferenceToUri(UserActivity.SessionReference))
72       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  TitleId: %d"), UserActivity.TitleId)
73       Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  Visibility: %d"), EnumToUnderlyingType(UserActivity.Visibility))
75       Объявляет — const bool bHasEmptySlot = UserActivity.MembersCount < UserActivity.MaxMembersCount;
76       Объявляет — const bool bSessionOpen = !UserActivity.Closed;
78       Объявляет — const bool bIsJoinable = bHasEmptySlot && bSessionOpen;
81       Если (bIsJoinable)
83         Объявляет — FUniqueNetIdPtr* SessionInfo = Results.Find(FUniqueNetIdGDK::Create(UserActivity.OwnerXuid));
84         Если (ensure(SessionInfo))
86           Записывает в *SessionInfo значение FUniqueNetIdString::Create(GDKSessionInt->GetMpsdImpl()->SessionReferenceToUri(UserActivity.SessionReference), GDK_SUBSYSTEM)
91     Записывает в ErrorResponse.bSucceeded значение true
93   Иначе
95     Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend session details, error: (0x%0.8X)."), Result)
96     Записывает в ErrorResponse значение OnlinePresenceGDK::Errors::HResultError(Result)
99 Иначе
101   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend session details, error: (0x%0.8X)."), Result)
102   Записывает в ErrorResponse значение OnlinePresenceGDK::Errors::HResultError(Result)
104 Записывает в bWasSuccessful значение ErrorResponse.bSucceeded
105 Записывает в bIsComplete значение true
```

<a id="sym-539002"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.cpp, строка 108 · function

```
void FOnlineAsyncTaskGDKQueryActivitiesForUsers::TriggerDelegates()
```

AST · строки 108–112

```
110 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryActivitiesForUsers_TriggerDelegates)
111 Вызывает CompletionDelegate.ExecuteIfBound(ErrorResponse, Results)
```

<a id="sym-539003"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 12 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGDKQueryActivitiesForUsersComplete,const FOnlineError &,const FOnlineGDKActivitiesResultMap &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGDKQueryActivitiesForUsersComplete,const FOnlineError &,const FOnlineGDKActivitiesResultMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539004"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::FOnlineAsyncTaskGDKQueryActivitiesForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 21 · prototype

```
FOnlineAsyncTaskGDKQueryActivitiesForUsers::FOnlineAsyncTaskGDKQueryActivitiesForUsers(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> & InXUIDs,const FOnGDKQueryActivitiesForUsersComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538999)

<a id="sym-539005"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::~FOnlineAsyncTaskGDKQueryActivitiesForUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKQueryActivitiesForUsers::~FOnlineAsyncTaskGDKQueryActivitiesForUsers()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539006"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKQueryActivitiesForUsers::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryActivitiesForUsers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKQueryActivitiesForUsers")
```

<a id="sym-539007"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKQueryActivitiesForUsers::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-539000)

<a id="sym-539008"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKQueryActivitiesForUsers::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539001)

<a id="sym-539009"></a>

## FOnlineAsyncTaskGDKQueryActivitiesForUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryActivitiesForUsers.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKQueryActivitiesForUsers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539002)

<a id="sym-539010"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::FOnlineAsyncTaskGDKQueryAllOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 16 · function

```
FOnlineAsyncTaskGDKQueryAllOffers::FOnlineAsyncTaskGDKQueryAllOffers(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const FOnQueryOnlineStoreOffersComplete & InDelegate)
```

AST · строки 16–23

```
17 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKQueryAllOffers")) , Delegate(InDelegate) , GDKContext(InGDKContext) , bHasMoreToQuery(false)
22 Вызывает check(Subsystem)
```

<a id="sym-539011"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::~FOnlineAsyncTaskGDKQueryAllOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 25 · function

```
FOnlineAsyncTaskGDKQueryAllOffers::~FOnlineAsyncTaskGDKQueryAllOffers()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-539012"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 29 · function

```
void FOnlineAsyncTaskGDKQueryAllOffers::Tick()
```

AST · строки 29–61

```
31 Если (bTaskStarted)
33   Завершает вызов без значения
35 Записывает в bTaskStarted значение true
37 Объявляет — HRESULT Result = XblContextGetUser(GDKContext, GDKUserHandle.GetInitReference());
38 Если (Result == S_OK)
41   Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUserHandle);
42   Если (StoreContextHandle != nullptr)
44     Вызывает StartQuery()
46   Иначе
48     Записывает в ErrorResponse.bSucceeded значение false
49     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error querying store offers (store context), error: (0x%0.8X)."), Result)))
50     Записывает в bWasSuccessful значение false
51     Записывает в bIsComplete значение true
54 Иначе
56   Записывает в ErrorResponse.bSucceeded значение false
57   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error querying store offers (user handle), error: (0x%0.8X)."), Result)))
58   Записывает в bWasSuccessful значение false
59   Записывает в bIsComplete значение true
```

<a id="sym-539013"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::StartQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 63 · function

```
void FOnlineAsyncTaskGDKQueryAllOffers::StartQuery()
```

AST · строки 63–82

```
65 Объявляет — XStoreProductKind ProductKinds = XStoreProductKind::Consumable | XStoreProductKind::Durable | XStoreProductKind::Game | XStoreProductKind::Pass | XStoreProductKind::UnmanagedConsumable;
72 Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUserHandle);
74 Объявляет — HRESULT Result = XStoreQueryAssociatedProductsAsync(StoreContextHandle, ProductKinds, MaxOffersToRequest, *AsyncBlock);
75 Если (Result != S_OK)
77   Записывает в ErrorResponse.bSucceeded значение false
78   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error querying store offers, error: (0x%0.8X)."), Result)))
79   Записывает в bWasSuccessful значение false
80   Записывает в bIsComplete значение true
```

<a id="sym-539014"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 84 · function

```
void FOnlineAsyncTaskGDKQueryAllOffers::ProcessResults()
```

AST · строки 84–134

```
86 Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
87 Объявляет — HRESULT Result = bHasMoreToQuery ? XStoreProductsQueryNextPageResult(*AsyncBlock, &ProductQueryHandle) : XStoreQueryAssociatedProductsResult(*AsyncBlock, &ProductQueryHandle);
89 Если (Result == S_OK)
91   Записывает в Result значение XStoreEnumerateProductsQuery(ProductQueryHandle, this, [](const XStoreProduct* Product, void* Context) { FOnlineAsyncTaskGDKQueryAllOffers* Owner = static_cast<FOnlineAsyncTaskGDKQueryAllOffers*>(Context); return Owner->EnumerateProductResults(Product); })
98   Если (Result == S_OK)
100     Записывает в bHasMoreToQuery значение XStoreProductsQueryHasMorePages(ProductQueryHandle)
101     Если (bHasMoreToQuery)
103       Вызывает XStoreProductsQueryNextPageAsync(ProductQueryHandle, *AsyncBlock)
105     Иначе
107       Записывает в ErrorResponse.bSucceeded значение true
108       Записывает в bWasSuccessful значение true
109       Записывает в bIsComplete значение true
112   Иначе
114     Объявляет — FString ErrorMessage = FString::Printf(TEXT("FOnlineStoreLive::QueryOffersById failed with code 0x%0.8X."), Result);
115     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
116     Записывает в ErrorResponse.bSucceeded значение false
117     Записывает в bWasSuccessful значение false
118     Записывает в bIsComplete значение true
121 Иначе
123   Объявляет — FString ErrorMessage = FString::Printf(TEXT("FOnlineStoreLive::QueryOffersById failed with code 0x%0.8X."), Result);
124   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
125   Записывает в ErrorResponse.bSucceeded значение false
126   Записывает в bWasSuccessful значение false
127   Записывает в bIsComplete значение true
130 Если (ProductQueryHandle)
132   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
```

<a id="sym-539015"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::ProcessResults::__anonfaaf99f60102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 92 · function

```
FOnlineAsyncTaskGDKQueryAllOffers::ProcessResults::__anonfaaf99f60102(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 92–96

```
91 Захват лямбды — []
93 Объявляет — FOnlineAsyncTaskGDKQueryAllOffers* Owner = static_cast<FOnlineAsyncTaskGDKQueryAllOffers*>(Context);
95 Возвращает Owner->EnumerateProductResults(Product)
```

<a id="sym-539016"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::EnumerateProductResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 136 · function

```
bool FOnlineAsyncTaskGDKQueryAllOffers::EnumerateProductResults(const XStoreProduct * Product)
```

AST · строки 136–220

```
138 Если (Product->skusCount > 0)
140   Объявляет — XStoreSku& Sku = Product->skus[0];
142   Ветка препроцессора — #if DEBUG_LOG_GDK_STORE_ITEMS && !UE_BUILD_SHIPPING
143     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("storeId"), Product->storeId ? UTF8_TO_TCHAR(Product->storeId) : TEXT(""))
144     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("title"), Product->title ? UTF8_TO_TCHAR(Product->title) : TEXT(""))
145     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("description"), Product->description ? UTF8_TO_TCHAR(Product->description) : TEXT(""))
146     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("language"), Product->language ? UTF8_TO_TCHAR(Product->language) : TEXT(""))
147     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("inAppOfferToken"), Product->inAppOfferToken ? UTF8_TO_TCHAR(Product->inAppOfferToken) : TEXT(""))
148     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("linkUri"), Product->linkUri ? UTF8_TO_TCHAR(Product->linkUri) : TEXT(""))
149     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %ld"), TEXT("productKind"), Product->productKind)
150     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("hasDigitalDownload"), *LexToString(Product->hasDigitalDownload))
151     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("isInUserCollection"), *LexToString(Product->isInUserCollection))
154   Если (Sku.availabilitiesCount > 0)
156     Объявляет — const XStoreAvailability& ItemAvailability = Sku.availabilities[0];
158     Ветка препроцессора — #if DEBUG_LOG_GDK_STORE_ITEMS && !UE_BUILD_SHIPPING
182     Объявляет — FOnlineStoreOfferGDKRef NewOffer = MakeShared<FOnlineStoreOfferGDK>();
185     Записывает в NewOffer->OfferId значение FString(UTF8_TO_TCHAR(Product->storeId))
188     Записывает в NewOffer->Title значение FText::FromString(FString(UTF8_TO_TCHAR(Product->title)))
189     Записывает в NewOffer->Description значение FText::FromString(FString(UTF8_TO_TCHAR(Product->description)))
190     Записывает в NewOffer->LongDescription значение NewOffer->Description
193     Записывает в NewOffer->SignedOffer значение FString(UTF8_TO_TCHAR(Product->inAppOfferToken))
196     Записывает в NewOffer->CurrencyCode значение FString(FString(UTF8_TO_TCHAR(ItemAvailability.price.currencyCode)))
199     Объявляет — const FCulture& Culture = *FInternationalization::Get().GetCurrentCulture();
201     Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(NewOffer->CurrencyCode);
202     Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
205     Записывает в NewOffer->PriceText значение FText::FromString(FString(UTF8_TO_TCHAR(ItemAvailability.price.formattedPrice)))
206     Объявляет — const double PriceValueAsDouble = static_cast<double>(ItemAvailability.price.price) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
207     Записывает в NewOffer->NumericPrice значение FMath::RoundToInt(PriceValueAsDouble)
210     Записывает в NewOffer->RegularPriceText значение FText::FromString(FString(UTF8_TO_TCHAR(ItemAvailability.price.formattedBasePrice)))
211     Объявляет — const double BasePriceValueAsDouble = static_cast<double>(ItemAvailability.price.basePrice) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
212     Записывает в NewOffer->RegularPrice значение FMath::RoundToInt(BasePriceValueAsDouble)
215     Вызывает OffersData.Emplace(MoveTemp(NewOffer))
219 Возвращает true
```

<a id="sym-539017"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 222 · function

```
void FOnlineAsyncTaskGDKQueryAllOffers::Finalize()
```

AST · строки 222–236

```
224 Если (ErrorResponse.bSucceeded)
226   Объявляет — FOnlineStoreGDKPtr StoreInt = Subsystem->GetStoreGDK();
227   Если (StoreInt.IsValid())
229     Вызывает StoreInt->CachedOffers.Reserve(StoreInt->CachedOffers.Num() + OffersData.Num())
230     Перебор — for (FOnlineStoreOfferRef& StoreOffer : OffersData)
232       Вызывает StoreInt->CachedOffers.Emplace(StoreOffer->OfferId, StoreOffer)
```

<a id="sym-539018"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.cpp, строка 238 · function

```
void FOnlineAsyncTaskGDKQueryAllOffers::TriggerDelegates()
```

AST · строки 238–249

```
240 Объявляет — TArray<FUniqueOfferId> NewOfferIds;
241 Вызывает NewOfferIds.Reserve(OffersData.Num())
242 Перебор — for (const FOnlineStoreOfferRef& Offer : OffersData)
244   Вызывает NewOfferIds.AddUnique(Offer->OfferId)
247 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryAllOffers_TriggerDelegates)
248 Вызывает Delegate.ExecuteIfBound(ErrorResponse.bSucceeded, NewOfferIds, ErrorResponse.GetErrorMessage().ToString())
```

<a id="sym-539019"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::FOnlineAsyncTaskGDKQueryAllOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKQueryAllOffers::FOnlineAsyncTaskGDKQueryAllOffers(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const FOnQueryOnlineStoreOffersComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539010)

<a id="sym-539020"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::~FOnlineAsyncTaskGDKQueryAllOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKQueryAllOffers::~FOnlineAsyncTaskGDKQueryAllOffers()
```

[Разбор связанной реализации](symbols-0540.md#sym-539011)

<a id="sym-539021"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKQueryAllOffers::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539012)

<a id="sym-539022"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKQueryAllOffers::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539014)

<a id="sym-539023"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKQueryAllOffers::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryAllOffers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKQueryAllOffers")
```

<a id="sym-539024"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKQueryAllOffers::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539017)

<a id="sym-539025"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKQueryAllOffers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539018)

<a id="sym-539026"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::StartQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKQueryAllOffers::StartQuery()
```

[Разбор связанной реализации](symbols-0540.md#sym-539013)

<a id="sym-539027"></a>

## FOnlineAsyncTaskGDKQueryAllOffers::EnumerateProductResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAllOffers.h, строка 32 · prototype

```
bool FOnlineAsyncTaskGDKQueryAllOffers::EnumerateProductResults(const XStoreProduct * Product)
```

[Разбор связанной реализации](symbols-0540.md#sym-539016)

<a id="sym-539028"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<XblAnonymousUserType> & InUserTypesToQuery,const TArray<XblPermission> & InPermissionsToQuery,const FOnGDKAnonymousUserPrivacyPermissionsQueryComplete & InDelegate)
```

AST · строки 8–20

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions")) , UserTypesToQuery(InUserTypesToQuery) , PermissionsToQuery(InPermissionsToQuery) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext)
19 Пустое тело функции.
```

<a id="sym-539029"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.cpp, строка 22 · function

```
void FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize()
```

AST · строки 22–136

```
25 Если (PermissionsToQuery.Num() < 1)
27   Вызывает OnlineError.SetFromErrorCode(TEXT("Error starting anonymous user privacy permissions query, no permissions were requested"))
28   Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *OnlineError.ErrorCode)
29   Записывает в bWasSuccessful значение false
30   Записывает в bIsComplete значение true
31   Завершает вызов без значения
35 Если (UserTypesToQuery.Num() < 1)
37   Вызывает OnlineError.SetFromErrorCode(TEXT("Error starting anonymous user privacy permissions query, no anonymous user types were requested"))
38   Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *OnlineError.ErrorCode)
39   Записывает в bWasSuccessful значение false
40   Записывает в bIsComplete значение true
41   Завершает вызов без значения
44 Записывает в NumTasksRemaining значение UserTypesToQuery.Num() * PermissionsToQuery.Num()
46 Перебор — for (XblAnonymousUserType UserType : UserTypesToQuery)
48   Перебор — for (XblPermission Permission : PermissionsToQuery)
50     Если (NumTasksFailed > 0)
52       Операция — NumTasksRemaining--
53       Переходит к следующей итерации — continue;
56     Объявляет — FGDKAsyncBlockPtr TaskBlock = CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock) { Subsystem->ExecuteNextTick([this, LambdaAsyncBlock]() { NumTasksRemaining--; uint64 ResultSizeInBytes = 0; HRESULT Result = XblPrivacyCheckPermissionForAnonymousUserResultSize(*LambdaAsyncBlock, &ResultSizeInBytes); if (Result == S_OK) { TArray<uint8> ResultBuffer; XblPermissionCheckResult* PermissionResult = nullptr; ResultBuffer.Reserve(ResultSizeInBytes); Result = XblPrivacyCheckPermissionForAnonymousUserResult(*LambdaAsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &PermissionResult, nullptr); if (Result == S_OK) { // Read our record const XblAnonymousUserType UserType = PermissionResult->targetUserType; const XblPermission Permission = PermissionResult->permissionRequested; const bool bIsAllowed = PermissionResult->isAllowed; TMap<XblPermission, bool>& PermissionsMap = ResultPermissionsMap.FindOrAdd(UserType); PermissionsMap.Add(Permission, bIsAllowed); } else { OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result)); UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode); NumTasksFailed++; } } else { OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result)); UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode); NumTasksFailed++; } if (NumTasksRemaining == 0) { bWasSuccessful = NumTasksFailed == 0; if (bWasSuccessful) { OnlineError.bSucceeded = true; } else { ResultPermissionsMap.Reset(); } bIsComplete = true; } }); });
113     Объявляет — HRESULT Result = XblPrivacyCheckPermissionForAnonymousUserAsync(GDKContext, Permission, UserType, *TaskBlock);
114     Если (Result != S_OK)
116       Вызывает UE_LOG_ONLINE(Error, TEXT("Error starting user privacy permissions query, error: (0x%0.8X)."), Result)
117       Операция — NumTasksRemaining--
118       Операция — NumTasksFailed++
123 Если (NumTasksRemaining == 0)
125   Записывает в bWasSuccessful значение NumTasksFailed == 0
126   Если (bWasSuccessful)
128     Записывает в OnlineError.bSucceeded значение true
130   Иначе
132     Вызывает ResultPermissionsMap.Reset()
134   Записывает в bIsComplete значение true
```

<a id="sym-539030"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize::__anonf37d4c9a0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.cpp, строка 57 · function

```
FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize::__anonf37d4c9a0102(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 57–110

```
56 Захват лямбды — [this]
58 Вызывает Subsystem->ExecuteNextTick([this, LambdaAsyncBlock]() { NumTasksRemaining--; uint64 ResultSizeInBytes = 0; HRESULT Result = XblPrivacyCheckPermissionForAnonymousUserResultSize(*LambdaAsyncBlock, &ResultSizeInBytes); if (Result == S_OK) { TArray<uint8> ResultBuffer; XblPermissionCheckResult* PermissionResult = nullptr; ResultBuffer.Reserve(ResultSizeInBytes); Result = XblPrivacyCheckPermissionForAnonymousUserResult(*LambdaAsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &PermissionResult, nullptr); if (Result == S_OK) { // Read our record const XblAnonymousUserType UserType = PermissionResult->targetUserType; const XblPermission Permission = PermissionResult->permissionRequested; const bool bIsAllowed = PermissionResult->isAllowed; TMap<XblPermission, bool>& PermissionsMap = ResultPermissionsMap.FindOrAdd(UserType); PermissionsMap.Add(Permission, bIsAllowed); } else { OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result)); UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode); NumTasksFailed++; } } else { OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result)); UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode); NumTasksFailed++; } if (NumTasksRemaining == 0) { bWasSuccessful = NumTasksFailed == 0; if (bWasSuccessful) { OnlineError.bSucceeded = true; } else { ResultPermissionsMap.Reset(); } bIsComplete = true; } })
```

<a id="sym-539031"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize::__anonf37d4c9a0102::__anonf37d4c9a0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.cpp, строка 59 · function

```
FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize::__anonf37d4c9a0102::__anonf37d4c9a0202()
```

Лямбда AST · строки 59–109

```
58 Захват лямбды — [this, LambdaAsyncBlock]
60 Операция — NumTasksRemaining--
62 Объявляет — uint64 ResultSizeInBytes = 0;
63 Объявляет — HRESULT Result = XblPrivacyCheckPermissionForAnonymousUserResultSize(*LambdaAsyncBlock, &ResultSizeInBytes);
64 Если (Result == S_OK)
66   Объявляет — TArray<uint8> ResultBuffer;
67   Объявляет — XblPermissionCheckResult* PermissionResult = nullptr;
68   Вызывает ResultBuffer.Reserve(ResultSizeInBytes)
69   Записывает в Result значение XblPrivacyCheckPermissionForAnonymousUserResult(*LambdaAsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &PermissionResult, nullptr)
70   Если (Result == S_OK)
73     Объявляет — const XblAnonymousUserType UserType = PermissionResult->targetUserType;
74     Объявляет — const XblPermission Permission = PermissionResult->permissionRequested;
75     Объявляет — const bool bIsAllowed = PermissionResult->isAllowed;
77     Объявляет — TMap<XblPermission, bool>& PermissionsMap = ResultPermissionsMap.FindOrAdd(UserType);
78     Вызывает PermissionsMap.Add(Permission, bIsAllowed)
80   Иначе
82     Вызывает OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result))
83     Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode)
85     Операция — NumTasksFailed++
88 Иначе
90   Вызывает OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result))
91   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode)
93   Операция — NumTasksFailed++
96 Если (NumTasksRemaining == 0)
98   Записывает в bWasSuccessful значение NumTasksFailed == 0
99   Если (bWasSuccessful)
101     Записывает в OnlineError.bSucceeded значение true
103   Иначе
105     Вызывает ResultPermissionsMap.Reset()
107   Записывает в bIsComplete значение true
```

<a id="sym-539032"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.cpp, строка 138 · function

```
void FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::TriggerDelegates()
```

AST · строки 138–142

```
140 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions_TriggerDelegates)
141 Вызывает Delegate.ExecuteIfBound(OnlineError, ResultPermissionsMap)
```

<a id="sym-539033"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.h, строка 24 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGDKAnonymousUserPrivacyPermissionsQueryComplete,const FOnlineError &,const FAnonymousUserPrivacyPermissionsResultsMap &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGDKAnonymousUserPrivacyPermissionsQueryComplete,const FOnlineError &,const FAnonymousUserPrivacyPermissionsResultsMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539034"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.h, строка 33 · prototype

```
FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<XblAnonymousUserType> & InUserTypesToQuery,const TArray<XblPermission> & InPermissionsToQuery,const FOnGDKAnonymousUserPrivacyPermissionsQueryComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539028)

<a id="sym-539035"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::~FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.h, строка 38 · prototype

```
FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::~FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539036"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.h, строка 41 · function

```
FString FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions")
```

<a id="sym-539037"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.h, строка 43 · prototype

```
void FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539029)

<a id="sym-539038"></a>

## FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions.h, строка 45 · prototype

```
void FOnlineAsyncTaskGDKQueryAnonymousUserPrivacyPermissions::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539032)

<a id="sym-539039"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::FOnlineAsyncTaskGDKQueryAvoidList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKQueryAvoidList::FOnlineAsyncTaskGDKQueryAvoidList(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK)
```

AST · строки 8–13

```
9 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryAvoidList")) , UserIdGDK(InUserIdGDK) , GDKContext(InGDKContext)
12 Пустое тело функции.
```

<a id="sym-539040"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.cpp, строка 15 · function

```
void FOnlineAsyncTaskGDKQueryAvoidList::Initialize()
```

AST · строки 15–27

```
17 Объявляет — HRESULT Result = XblPrivacyGetAvoidListAsync(GDKContext, *AsyncBlock);
19 Если (Result != S_OK)
21   Записывает в OutError значение FString::Printf(TEXT("Error querying block list, error: (0x%0.8X)."), Result)
22   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OutError)
24   Записывает в bWasSuccessful значение false
25   Записывает в bIsComplete значение true
```

<a id="sym-539041"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.cpp, строка 29 · function

```
void FOnlineAsyncTaskGDKQueryAvoidList::ProcessResults()
```

AST · строки 29–74

```
31 Объявляет — uint64 ResultCount = 0;
32 Объявляет — HRESULT Result = XblPrivacyGetAvoidListResultCount(*AsyncBlock, &ResultCount);
33 Если (Result == S_OK)
35   Если (ResultCount > 0)
37     Объявляет — uint64* AvoidListResults = new uint64[ResultCount];
38     Записывает в Result значение XblPrivacyGetAvoidListResult(*AsyncBlock, ResultCount, AvoidListResults)
39     Если (Result == S_OK)
41       Цикл — for (uint64 i = 0; i < ResultCount; ++i)
43         Объявляет — uint64 AvoidId = AvoidListResults[i];
45         Вызывает AvoidList.Emplace(MakeShared<FOnlineBlockedPlayerGDK>(AvoidId))
48       Записывает в bWasSuccessful значение true
49       Записывает в bIsComplete значение true
51     Иначе
53       Записывает в OutError значение FString::Printf(TEXT("Error querying block list, error: (0x%0.8X)."), Result)
54       Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OutError)
55       Записывает в bWasSuccessful значение false
56       Записывает в bIsComplete значение true
58     Операция — delete[] AvoidListResults
60   Иначе
62     Записывает в bWasSuccessful значение true
63     Записывает в bIsComplete значение true
67 Иначе
69   Записывает в OutError значение FString::Printf(TEXT("Error querying block list size, error: (0x%0.8X)."), Result)
70   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OutError)
71   Записывает в bWasSuccessful значение false
72   Записывает в bIsComplete значение true
```

<a id="sym-539042"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.cpp, строка 76 · function

```
void FOnlineAsyncTaskGDKQueryAvoidList::Finalize()
```

AST · строки 76–82

```
78 Если (bWasSuccessful)
80   Вызывает Subsystem->GetFriendsGDK()->AvoidListMap.Emplace(UserIdGDK, MoveTemp(AvoidList))
```

<a id="sym-539043"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.cpp, строка 84 · function

```
void FOnlineAsyncTaskGDKQueryAvoidList::TriggerDelegates()
```

AST · строки 84–88

```
86 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryAvoidList_TriggerDelegates)
87 Вызывает Subsystem->GetFriendsGDK()->TriggerOnQueryBlockedPlayersCompleteDelegates(*UserIdGDK, bWasSuccessful, OutError)
```

<a id="sym-539044"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::FOnlineAsyncTaskGDKQueryAvoidList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKQueryAvoidList::FOnlineAsyncTaskGDKQueryAvoidList(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK)
```

[Разбор связанной реализации](symbols-0540.md#sym-539039)

<a id="sym-539045"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::~FOnlineAsyncTaskGDKQueryAvoidList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKQueryAvoidList::~FOnlineAsyncTaskGDKQueryAvoidList()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539046"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 26 · function

```
FString FOnlineAsyncTaskGDKQueryAvoidList::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryAvoidList". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("FOnlineAsyncTaskGDKQueryAvoidList")
```

<a id="sym-539047"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKQueryAvoidList::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539040)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539048"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKQueryAvoidList::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539041)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539049"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKQueryAvoidList::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539042)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539050"></a>

## FOnlineAsyncTaskGDKQueryAvoidList::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryAvoidList.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKQueryAvoidList::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539043)

<a id="sym-539051"></a>

## FOnlineAsyncTaskGDKQueryFriends::FOnlineAsyncTaskGDKQueryFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 18 · function

```
FOnlineAsyncTaskGDKQueryFriends::FOnlineAsyncTaskGDKQueryFriends(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,const FUniqueNetIdGDKRef & InGDKUniqueNetId,const FString & InListName)
```

AST · строки 18–30

```
23 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryFriends")) , LocalUserNum(InLocalUserNum) , GDKUniqueNetId(InGDKUniqueNetId) , ListName(InListName) , FoundItemCount(0) , GDKContext(InGDKContext)
29 Пустое тело функции.
```

<a id="sym-539052"></a>

## FOnlineAsyncTaskGDKQueryFriends::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 32 · function

```
void FOnlineAsyncTaskGDKQueryFriends::Initialize()
```

AST · строки 32–42

```
34 Объявляет — HRESULT Result = XblSocialGetSocialRelationshipsAsync(GDKContext, GDKUniqueNetId->ToUint64(), XblSocialRelationshipFilter::All, 0, 0, *AsyncBlock);
35 Если (Result != S_OK)
37   Записывает в OutError значение FString::Printf(TEXT("Error querying friends, error: (0x%0.8X)"), Result)
38   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OutError)
39   Записывает в bWasSuccessful значение false
40   Записывает в bIsComplete значение true
```

<a id="sym-539053"></a>

## FOnlineAsyncTaskGDKQueryFriends::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 44 · function

```
void FOnlineAsyncTaskGDKQueryFriends::ProcessResults()
```

AST · строки 44–59

```
46 Объявляет — XblSocialRelationshipResultHandle RelationshipHandle = nullptr;
48 Объявляет — HRESULT Result = XblSocialGetSocialRelationshipsResult(*AsyncBlock, &RelationshipHandle);
49 Если (Result != S_OK)
51   Записывает в OutError значение FString::Printf(TEXT("Error querying friends, error: (0x%0.8X)."), Result)
52   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OutError)
53   Записывает в bWasSuccessful значение false
54   Записывает в bIsComplete значение true
55   Завершает вызов без значения
58 Вызывает ProcessNextPage(RelationshipHandle)
```

<a id="sym-539054"></a>

## FOnlineAsyncTaskGDKQueryFriends::GetNextPage

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 61 · function

```
void FOnlineAsyncTaskGDKQueryFriends::GetNextPage(XblSocialRelationshipResultHandle RelationshipHandle)
```

AST · строки 61–79

```
63 Вызывает RemoveAsyncBlock(PagesAsyncBlock)
64 Записывает в PagesAsyncBlock значение CreateAsyncBlock(nullptr, [this, RelationshipHandle](FGDKAsyncBlock* Block) mutable { XblSocialRelationshipResultCloseHandle(RelationshipHandle); HRESULT Result = XblSocialRelationshipResultGetNextResult(*Block, &RelationshipHandle); ProcessNextPage(RelationshipHandle); })
71 Объявляет — HRESULT Result = XblSocialRelationshipResultGetNextAsync(GDKContext, RelationshipHandle, 0, *PagesAsyncBlock);
72 Если (FAILED(Result))
74   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
75   Записывает в bWasSuccessful значение false
76   Записывает в bIsComplete значение true
77   Завершает вызов без значения
```

<a id="sym-539055"></a>

## FOnlineAsyncTaskGDKQueryFriends::GetNextPage::__anon69471d830102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 65 · function

```
FOnlineAsyncTaskGDKQueryFriends::GetNextPage::__anon69471d830102(FGDKAsyncBlock* Block)
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [this, RelationshipHandle]
66 Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
67 Объявляет — HRESULT Result = XblSocialRelationshipResultGetNextResult(*Block, &RelationshipHandle);
68 Вызывает ProcessNextPage(RelationshipHandle)
```

<a id="sym-539056"></a>

## FOnlineAsyncTaskGDKQueryFriends::ProcessNextPage

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 81 · function

```
void FOnlineAsyncTaskGDKQueryFriends::ProcessNextPage(XblSocialRelationshipResultHandle RelationshipHandle)
```

AST · строки 81–118

```
83 Объявляет — const XblSocialRelationship* SocialRelationships = nullptr;
85 Объявляет — size_t ItemCount = 0;
86 Объявляет — HRESULT Result = XblSocialRelationshipResultGetRelationships(RelationshipHandle, &SocialRelationships, &ItemCount);
87 Если (Result != S_OK)
89   Записывает в OutError значение FString::Printf(TEXT("Error querying friends, error: (0x%0.8X)."), Result)
90   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OutError)
91   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
92   Записывает в bWasSuccessful значение false
93   Записывает в bIsComplete значение true
94   Завершает вызов без значения
96 Записывает в FoundItemCount значение ItemCount
99 Вызывает FriendsListMap.Reserve(FriendsListMap.Num()+FoundItemCount)
101 Цикл — for (int32 Index = 0; Index < FoundItemCount; ++Index)
103   Объявляет — const XblSocialRelationship& FriendItem = SocialRelationships[Index];
104   Объявляет — TSharedRef<FOnlineFriendGDK> GDKFriend = MakeShared<FOnlineFriendGDK>(FriendItem);
105   Вызывает FriendsListMap.Emplace(GDKFriend->GetUserId(), GDKFriend)
108 Объявляет — bool bHasNext = false;
109 Записывает в Result значение XblSocialRelationshipResultHasNext(RelationshipHandle, &bHasNext)
110 Если (FAILED(Result) || !bHasNext)
112   Вызывает XblSocialRelationshipResultCloseHandle(RelationshipHandle)
113   Записывает в bWasSuccessful значение true
114   Записывает в bIsComplete значение true
115   Завершает вызов без значения
117 Вызывает GetNextPage(RelationshipHandle)
```

<a id="sym-539057"></a>

## FOnlineAsyncTaskGDKQueryFriends::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 120 · function

```
void FOnlineAsyncTaskGDKQueryFriends::Finalize()
```

AST · строки 120–226

```
122 Если (!bWasSuccessful)
124   Завершает вызов без значения
126 Объявляет — FOnlineFriendsGDKPtr FriendsInt = Subsystem->GetFriendsGDK();
127 Вызывает check(FriendsInt.IsValid())
128 Объявляет — FOnlineFriendsListGDKMap& CurrentFriends = FriendsInt->FriendsMap.FindOrAdd(GDKUniqueNetId);
129 Перебор — for (const TPair<FUniqueNetIdRef, TSharedRef<FOnlineFriendGDK> >& FriendPair : CurrentFriends)
131   Если (FriendsListMap.Find(FriendPair.Key) == nullptr)
133     Вызывает FriendsInt->TriggerOnFriendRemovedDelegates(*GDKUniqueNetId, *FriendPair.Key)
137 Если (FoundItemCount > 0)
139   Если (FOnlineAsyncTaskManagerGDK* const MyTaskManager = Subsystem->GetAsyncTaskManager())
141     Объявляет — const FOnlinePresenceGDKPtr PresencePtr = Subsystem->GetPresenceGDK();
142     Объявляет — TArray<FUniqueNetIdGDKRef> UnsubscribedGDKUsers;
143     Объявляет — TArray<uint64> UnsubscribedGDKUserXuids;
146     Вызывает FriendsListMap.ValueSort([](const TSharedRef<FOnlineFriendGDK>& FriendA, const TSharedRef<FOnlineFriendGDK>& FriendB) { return static_cast<int32>(FriendA->IsFavorite()) >= static_cast<int32>(FriendB->IsFavorite()); })
152     Перебор — for (const TPair<FUniqueNetIdRef, TSharedRef<FOnlineFriendGDK> >& FriendPair : FriendsListMap)
154       Объявляет — TSharedRef<FOnlineFriendGDK> FriendRef = StaticCastSharedRef<FOnlineFriendGDK>(FriendPair.Value);
155       Объявляет — uint64 UserToQueryXuid = StaticCastSharedRef<const FUniqueNetIdGDK>(FriendPair.Key)->ToUint64();
156       Вызывает XUIDs.Add(UserToQueryXuid)
158       Если (PresencePtr.IsValid())
160         Объявляет — FUniqueNetIdGDKRef GDKFriendId = StaticCastSharedRef<const FUniqueNetIdGDK>(FriendPair.Key);
161         Если (!PresencePtr->IsSubscribedToPresenceUpdates(GDKFriendId))
164           Вызывает UnsubscribedGDKUsers.Add(GDKFriendId)
165           Вызывает UnsubscribedGDKUserXuids.Add(UserToQueryXuid)
171     Если (UnsubscribedGDKUsers.Num() > 0)
174       Вызывает AsyncTask(ENamedThreads::AnyThread, [PresencePtr, GDKContext = FGDKContextHandle(GDKContext), UnsubscribedGDKUsers, UnsubscribedGDKUserXuids]() { HRESULT Result = XblPresenceTrackUsers(GDKContext, UnsubscribedGDKUserXuids.GetData(), UnsubscribedGDKUserXuids.Num()); if (Result == S_OK) { PresencePtr->AddPresenceUpdateSubscriptions(UnsubscribedGDKUsers); } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlineAsyncTaskGDKQueryFriends::Finalize] Error from XblPresenceTrackUsers, with code 0x%08X."), Result); } })
189     Объявляет — FOnlineAsyncTaskGDKQueryFriendManagerTask* ManagerTask = new FOnlineAsyncTaskGDKQueryFriendManagerTask(Subsystem, MoveTemp(FriendsListMap), LocalUserNum, GDKUniqueNetId, MoveTemp(ListName));
192     Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryFriendAccountDetails>(Subsystem, GDKContext, XUIDs, *ManagerTask)
195     Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryFriendPresenceDetails>(Subsystem, GDKContext, XUIDs, *ManagerTask)
198     Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryFriendSessionDetails>(Subsystem, GDKContext, XUIDs, *ManagerTask)
201     Объявляет — TArray<FString> PresenceStatNames = FOnlinePresenceGDK::GetAutoSubscribePresenceStatNames();
202     Если (PresenceStatNames.Num() > 0)
204       Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryFriendPresenceStats>(Subsystem, GDKContext, XUIDs, 0, MoveTemp(PresenceStatNames), *ManagerTask)
206     Иначе
209       Записывает в ManagerTask->PresenceStatsStatus значение EOnlineAsyncTaskState::Done
213     Вызывает MyTaskManager->AddToParallelTasks(ManagerTask)
215   Иначе
217     Записывает в bWasSuccessful значение false
218     Записывает в OutError значение FString(TEXT("FOnlineAsyncTaskLiveQueryFriends Could not load AsyncTaskManager"))
221 Иначе
224   Вызывает FriendsInt->FriendsMap.FindOrAdd(GDKUniqueNetId).Empty()
```

<a id="sym-539058"></a>

## FOnlineAsyncTaskGDKQueryFriends::Finalize::__anon69471d830202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 147 · function

```
FOnlineAsyncTaskGDKQueryFriends::Finalize::__anon69471d830202(const TSharedRef<FOnlineFriendGDK>& FriendA, const TSharedRef<FOnlineFriendGDK>& FriendB)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает static_cast<int32>(FriendA->IsFavorite()) >= static_cast<int32>(FriendB->IsFavorite())
```

<a id="sym-539059"></a>

## FOnlineAsyncTaskGDKQueryFriends::Finalize::__anon69471d830302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 175 · function

```
FOnlineAsyncTaskGDKQueryFriends::Finalize::__anon69471d830302()
```

Лямбда AST · строки 175–185

```
174 Захват лямбды — [PresencePtr, GDKContext = FGDKContextHandle(GDKContext), UnsubscribedGDKUsers, UnsubscribedGDKUserXuids]
176 Объявляет — HRESULT Result = XblPresenceTrackUsers(GDKContext, UnsubscribedGDKUserXuids.GetData(), UnsubscribedGDKUserXuids.Num());
177 Если (Result == S_OK)
179   Вызывает PresencePtr->AddPresenceUpdateSubscriptions(UnsubscribedGDKUsers)
181 Иначе
183   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineAsyncTaskGDKQueryFriends::Finalize] Error from XblPresenceTrackUsers, with code 0x%08X."), Result)
```

<a id="sym-539060"></a>

## FOnlineAsyncTaskGDKQueryFriends::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 228 · function

```
void FOnlineAsyncTaskGDKQueryFriends::TriggerDelegates()
```

AST · строки 228–251

```
230 Объявляет — FOnlineFriendsGDKPtr FriendsInt = Subsystem->GetFriendsGDK();
231 Вызывает check(FriendsInt.IsValid())
234 Если (bWasSuccessful && FoundItemCount == 0)
236   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryFriends_TriggerDelegates_OnFriendsChange)
237   Вызывает FriendsInt->TriggerOnFriendsChangeDelegates(LocalUserNum)
240 Если (!bWasSuccessful || FoundItemCount == 0)
242   Объявляет — TArray<FOnReadFriendsListComplete> PendingFriendDelegates = MoveTemp(FriendsInt->FriendsListInProgressDelegates.FindOrAdd(GDKUniqueNetId));
244   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryFriends_TriggerDelegates_PendingFriends_Loop)
245   Перебор — for (const FOnReadFriendsListComplete& Delegate : PendingFriendDelegates)
247     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryFriends_TriggerDelegates_PendingFriends_Delegate)
248     Вызывает Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, ListName, OutError)
```

<a id="sym-539061"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 253 · function

```
void FOnlineAsyncTaskGDKQueryFriendManagerTask::Tick()
```

AST · строки 253–266

```
255 Если ((AccountDetailsStatus == EOnlineAsyncTaskState::Done || AccountDetailsStatus == EOnlineAsyncTaskState::Failed) && (PresenceDetailsStatus == EOnlineAsyncTaskState::Done || PresenceDetailsStatus == EOnlineAsyncTaskState::Failed) && (PresenceStatsStatus == EOnlineAsyncTaskState::Done || PresenceStatsStatus == EOnlineAsyncTaskState::Failed) && (SessionDetailsStatus == EOnlineAsyncTaskState::Done || SessionDetailsStatus == EOnlineAsyncTaskState::Failed))
260   Записывает в bWasSuccessful значение (AccountDetailsStatus == EOnlineAsyncTaskState::Done && PresenceDetailsStatus == EOnlineAsyncTaskState::Done && PresenceStatsStatus == EOnlineAsyncTaskState::Done && SessionDetailsStatus == EOnlineAsyncTaskState::Done)
264   Записывает в bIsComplete значение true
```

<a id="sym-539062"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 268 · function

```
void FOnlineAsyncTaskGDKQueryFriendManagerTask::Finalize()
```

AST · строки 268–298

```
270 Если (bWasSuccessful)
272   Объявляет — FUniqueNetIdGDKPtr UserId = StaticCastSharedPtr<const FUniqueNetIdGDK>(Subsystem->GetIdentityGDK()->GetUniquePlayerId(LocalUserNum));
273   Если (UserId.IsValid())
275     Объявляет — FOnlinePresenceGDKPtr PresenceInt = Subsystem->GetPresenceGDK();
276     Если (PresenceInt.IsValid())
279       Перебор — for (const FOnlineFriendsListGDKMap::ElementType& FriendPair : FriendsListMap)
281         Объявляет — const FOnlineUserPresenceGDK& PresenceToCopy = static_cast<const FOnlineUserPresenceGDK&>(FriendPair.Value->GetPresence());
282         Вызывает PresenceInt->PresenceCache.Add(FriendPair.Key, MakeShared<FOnlineUserPresenceGDK>(PresenceToCopy))
286     Объявляет — FOnlineFriendsGDKPtr FriendsInt = Subsystem->GetFriendsGDK();
287     Если (FriendsInt.IsValid())
289       Вызывает FriendsInt->FriendsMap.Emplace(UserId.ToSharedRef(), MoveTemp(FriendsListMap))
293   Иначе
295     Записывает в bWasSuccessful значение false
```

<a id="sym-539063"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 300 · function

```
void FOnlineAsyncTaskGDKQueryFriendManagerTask::TriggerDelegates()
```

AST · строки 300–349

```
302 Объявляет — FString ErrorString;
304 Если (!bWasSuccessful)
306   Если (AccountDetailsStatus == EOnlineAsyncTaskState::Failed)
308     Обновляет ErrorString операцией += с TEXT("Failed to query account details. ")
310   Если (PresenceDetailsStatus == EOnlineAsyncTaskState::Failed)
312     Обновляет ErrorString операцией += с TEXT("Failed to query presence details. ")
314   Если (PresenceStatsStatus == EOnlineAsyncTaskState::Failed)
316     Обновляет ErrorString операцией += с TEXT("Failed to query presence stats. ")
318   Если (SessionDetailsStatus == EOnlineAsyncTaskState::Failed)
320     Обновляет ErrorString операцией += с TEXT("Failed to query session details. ")
323   Если (ErrorString.IsEmpty())
325     Записывает в ErrorString значение TEXT("An unknown error has occured")
330 Объявляет — FOnlineFriendsGDKPtr FriendsInt = Subsystem->GetFriendsGDK();
331 Вызывает check(FriendsInt.IsValid())
333 Объявляет — TArray<FOnReadFriendsListComplete> PendingFriendDelegates = MoveTemp(FriendsInt->FriendsListInProgressDelegates.FindOrAdd(GDKUniqueNetId));
334 Вызывает FriendsInt->FriendsListInProgressDelegates.FindChecked(GDKUniqueNetId).Reset()
337 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryFriendManagerTask_TriggerDelegates_ReadFriendsListComplete_Loop)
338 Перебор — for (const FOnReadFriendsListComplete& Delegate : PendingFriendDelegates)
340   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryFriendManagerTask_TriggerDelegates_ReadFriendsListComplete_Delegate)
341   Вызывает Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, ListName, ErrorString)
344 Если (bWasSuccessful)
346   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryFriendManagerTask_TriggerDelegates_OnFriendsChange)
347   Вызывает FriendsInt->TriggerOnFriendsChangeDelegates(LocalUserNum)
```

<a id="sym-539064"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::FOnlineAsyncTaskGDKQueryFriendAccountDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 351 · function

```
FOnlineAsyncTaskGDKQueryFriendAccountDetails::FOnlineAsyncTaskGDKQueryFriendAccountDetails(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

AST · строки 351–360

```
355 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryFriendAccountDetails")) , XUIDs(InXUIDs) , ManagerTask(InManagerTask) , GDKContext(InGDKContext)
359 Пустое тело функции.
```

<a id="sym-539065"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 362 · function

```
void FOnlineAsyncTaskGDKQueryFriendAccountDetails::Initialize()
```

AST · строки 362–376

```
364 Объявляет — HRESULT Result = XblProfileGetUserProfilesAsync(GDKContext, (uint64*)XUIDs.GetData(), XUIDs.Num(), *AsyncBlock);
366 Если (Result == S_OK)
368   Записывает в ManagerTask.AccountDetailsStatus значение EOnlineAsyncTaskState::InProgress
370 Иначе
372   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend account details for friends list, error: (0x%0.8X)."), Result)
373   Записывает в bWasSuccessful значение false
374   Записывает в bIsComplete значение true
```

<a id="sym-539066"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 378 · function

```
void FOnlineAsyncTaskGDKQueryFriendAccountDetails::ProcessResults()
```

AST · строки 378–419

```
380 Объявляет — size_t NumProfiles = 0;
381 Объявляет — HRESULT Result = XblProfileGetUserProfilesResultCount(*AsyncBlock, &NumProfiles);
383 Если (Result == S_OK)
385   Объявляет — TArray<XblUserProfile> UserProfiles;
386   Вызывает UserProfiles.Reserve(NumProfiles)
387   Записывает в Result значение XblProfileGetUserProfilesResult(*AsyncBlock, NumProfiles, UserProfiles.GetData())
388   Если (Result == S_OK)
390     Вызывает UserProfiles.SetNum(NumProfiles)
392     Перебор — for (XblUserProfile& Profile : UserProfiles)
394       Объявляет — TSharedRef<FOnlineFriendGDK>& FoundFriend = ManagerTask.FriendsListMap.FindChecked(FUniqueNetIdGDK::Create(Profile.xboxUserId));
396       Записывает в FoundFriend->DisplayName значение FOnlineUserInfoGDK::FilterPlayerName(FOnlineUserInfoGDK::GetGamertag(Profile))
397       Вызывает FoundFriend->UserAttributes.Emplace(FString(TEXT("Gamerscore")), FString(UTF8_TO_TCHAR(Profile.gamerscore)))
401       Вызывает FoundFriend->UserAttributes.Emplace(FString(TEXT("DisplayPictureUri")), FString(UTF8_TO_TCHAR(Profile.gameDisplayPictureResizeUri)))
403     Записывает в bWasSuccessful значение true
404     Записывает в bIsComplete значение true
406   Иначе
408     Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend account details, error: (0x%0.8X)."), Result)
409     Записывает в bWasSuccessful значение true
410     Записывает в bIsComplete значение true
413 Иначе
415   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend account details, error: (0x%0.8X)."), Result)
416   Записывает в bWasSuccessful значение true
417   Записывает в bIsComplete значение true
```

<a id="sym-539067"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 421 · function

```
void FOnlineAsyncTaskGDKQueryFriendAccountDetails::Finalize()
```

AST · строки 421–424

```
423 Записывает в ManagerTask.AccountDetailsStatus значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-539068"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::FOnlineAsyncTaskGDKQueryFriendPresenceDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 426 · function

```
FOnlineAsyncTaskGDKQueryFriendPresenceDetails::FOnlineAsyncTaskGDKQueryFriendPresenceDetails(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

AST · строки 426–435

```
430 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryFriendPresenceDetails")) , XUIDs(InXUIDs) , ManagerTask(InManagerTask) , GDKContext(InGDKContext)
434 Пустое тело функции.
```

<a id="sym-539069"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 437 · function

```
void FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Initialize()
```

AST · строки 437–455

```
439 Записывает в Filter.detailLevel значение XblPresenceDetailLevel::All
440 Объявляет — HRESULT Result = XblPresenceGetPresenceForMultipleUsersAsync(GDKContext,(uint64*) XUIDs.GetData(), XUIDs.Num(), &Filter, *AsyncBlock);
441 Если (Result == S_OK)
446   Записывает в ManagerTask.PresenceDetailsStatus значение EOnlineAsyncTaskState::InProgress
448 Иначе
450   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend presence details for friends list, error: (0x%0.8X)."), Result)
451   Записывает в bWasSuccessful значение false
452   Записывает в bIsComplete значение true
```

<a id="sym-539070"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 457 · function

```
void FOnlineAsyncTaskGDKQueryFriendPresenceDetails::ProcessResults()
```

AST · строки 457–510

```
459 Объявляет — size_t NumResults = 0;
460 Объявляет — HRESULT Result = XblPresenceGetPresenceForMultipleUsersResultCount(*AsyncBlock, &NumResults);
461 Если (Result == S_OK)
463   Объявляет — XblPresenceRecordHandle* PresenceRecordHandles = new XblPresenceRecordHandle[NumResults];
464   Записывает в Result значение XblPresenceGetPresenceForMultipleUsersResult(*AsyncBlock, PresenceRecordHandles, NumResults)
466   Если (Result == S_OK)
468     Объявляет — bool bAllUsersFound = true;
470     Цикл — for (uint64 i = 0; i < NumResults; ++i)
472       Объявляет — const XblPresenceRecordHandle& PresenceRecordHandle = PresenceRecordHandles[i];
474       Объявляет — FGDKPresenceRecordHandle PresenceHandle = FGDKPresenceRecordHandle(PresenceRecordHandle);
477       Объявляет — uint64 UserXuid;
478       Если (SUCCEEDED(XblPresenceRecordGetXuid(PresenceHandle, &UserXuid)))
480         Объявляет — TSharedRef<FOnlineFriendGDK>& FoundFriend = ManagerTask.FriendsListMap.FindChecked(FUniqueNetIdGDK::Create(UserXuid));
484         Вызывает FoundFriend->Presence.SetPresenceFromPresenceRecord(PresenceHandle)
486       Иначе
488         Записывает в bAllUsersFound значение false
490       Вызывает XblPresenceRecordCloseHandle(PresenceRecordHandle)
493     Записывает в bWasSuccessful значение bAllUsersFound
494     Записывает в bIsComplete значение true
496   Иначе
498     Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend presence details, error: (0x%0.8X)."), Result)
499     Записывает в bWasSuccessful значение false
500     Записывает в bIsComplete значение true
502   Операция — delete[] PresenceRecordHandles
504 Иначе
506   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend presence details, error: (0x%0.8X)."), Result)
507   Записывает в bWasSuccessful значение false
508   Записывает в bIsComplete значение true
```

<a id="sym-539071"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 512 · function

```
void FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Finalize()
```

AST · строки 512–548

```
514 Если (bWasSuccessful)
516   Если (XUIDs.Num() > 0)
519     Объявляет — FOnlinePresenceGDKPtr PresenceInterface(Subsystem->GetPresenceGDK());
520     Если (PresenceInterface.IsValid())
522       Объявляет — uint64 LocalGDKUserId;
523       Если (SUCCEEDED(XblContextGetXboxUserId(GDKContext, &LocalGDKUserId)))
525         Объявляет — const FUniqueNetIdGDKRef LocalUserId = FUniqueNetIdGDK::Create(LocalGDKUserId);
527         Перебор — for (uint64 FriendXUID : XUIDs)
529           Объявляет — const FUniqueNetIdGDKRef FriendNetId = FUniqueNetIdGDK::Create(FriendXUID);
532           Объявляет — TSharedRef<FOnlineFriendGDK>& FoundFriend = ManagerTask.FriendsListMap.FindChecked(FriendNetId);
533           Если (FoundFriend->Presence.bIsOnline && FoundFriend->Presence.bIsPlayingThisGame)
535             Вызывает PresenceInterface->EstablishDefaultPresenceStatSubscriptions(LocalUserId, FriendNetId)
542   Записывает в ManagerTask.PresenceDetailsStatus значение EOnlineAsyncTaskState::Done
544 Иначе
546   Записывает в ManagerTask.PresenceDetailsStatus значение EOnlineAsyncTaskState::Failed
```

<a id="sym-539072"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::FOnlineAsyncTaskGDKQueryFriendPresenceStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 550 · function

```
FOnlineAsyncTaskGDKQueryFriendPresenceStats::FOnlineAsyncTaskGDKQueryFriendPresenceStats(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,const int32 InStartIndex,const TArray<FString> && InPresenceStatNames,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

AST · строки 550–573

```
556 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryFriendPresenceStats")) , StartIndex(InStartIndex) , NextRequestIndex(FMath::Min<int32>(InXUIDs.Num(), InStartIndex + MAX_USER_QUERY_COUNT)) , XUIDs(InXUIDs) , PresenceStatNames(InPresenceStatNames) , ManagerTask(InManagerTask) , GDKContext(InGDKContext)
564 Перебор — for (const FString& StatName : PresenceStatNames)
567   Объявляет — TArray<ANSICHAR>& AnsiCharArray = PresenceStatNamesAnsiChar.AddDefaulted_GetRef();
568   Вызывает AnsiCharArray.Append(TCHAR_TO_ANSI(*StatName), StatName.Len() + 1)
571   Вызывает PresenceStatNamesCharPtr.Add(AnsiCharArray.GetData())
```

<a id="sym-539073"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 575 · function

```
void FOnlineAsyncTaskGDKQueryFriendPresenceStats::Initialize()
```

AST · строки 575–603

```
578 Объявляет — TArray<uint64> ThisRequestUsers(&XUIDs[StartIndex], NextRequestIndex - StartIndex);
579 Вызывает UE_LOG_ONLINE(Verbose, TEXT("Starting request batch of %d users, from index %d up until %d"), NextRequestIndex - StartIndex, StartIndex, NextRequestIndex)
581 Объявляет — const ANSICHAR* Scid = nullptr;
582 Вызывает XblGetScid(&Scid)
584 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsAsync( GDKContext, ThisRequestUsers.GetData(), ThisRequestUsers.Num(), Scid, PresenceStatNamesCharPtr.GetData(), PresenceStatNamesCharPtr.Num(), *AsyncBlock);
593 Если (Result == S_OK)
595   Записывает в ManagerTask.PresenceStatsStatus значение EOnlineAsyncTaskState::InProgress
597 Иначе
599   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend presence stats for friends list, error: (0x%0.8X)"), Result)
600   Записывает в bWasSuccessful значение false
601   Записывает в bIsComplete значение true
```

<a id="sym-539074"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 605 · function

```
void FOnlineAsyncTaskGDKQueryFriendPresenceStats::ProcessResults()
```

AST · строки 605–650

```
607 Объявляет — uint64 ResultSizeInBytes = 0;
608 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsResultSize(*AsyncBlock, &ResultSizeInBytes);
609 Объявляет — XblUserStatisticsResult* UserStatistics = nullptr;
610 Если (Result == S_OK)
612   Объявляет — uint64 NumResults = 0;
613   Объявляет — TArray<uint8> BufferArray;
614   Вызывает BufferArray.Reserve(ResultSizeInBytes)
615   Записывает в Result значение XblUserStatisticsGetMultipleUserStatisticsResult(*AsyncBlock, ResultSizeInBytes, BufferArray.GetData(), &UserStatistics, &NumResults, nullptr)
616   Если (Result == S_OK)
618     Цикл — for (uint64 Index = 0; Index < NumResults; ++Index)
620       Объявляет — const XblUserStatisticsResult& GDKStats = UserStatistics[Index];
623       Объявляет — TSharedRef<FOnlineFriendGDK>& FoundFriend = ManagerTask.FriendsListMap.FindChecked(FUniqueNetIdGDK::Create(GDKStats.xboxUserId));
624       Вызывает FoundFriend->Presence.SetStatusPropertiesFromStatistics(GDKStats)
628     Объявляет — const bool bIsFinishedProcessingAllFriends = NextRequestIndex >= static_cast<int32>(XUIDs.Num());
629     Если (!bIsFinishedProcessingAllFriends)
631       Вызывает UE_LOG_ONLINE(Verbose, TEXT("Queuing next batch of user-statistic queries, starting at index %d"), NextRequestIndex)
632       Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryFriendPresenceStats>(Subsystem, GDKContext, XUIDs, NextRequestIndex, MoveTemp(PresenceStatNames), ManagerTask)
634     Записывает в bWasSuccessful значение true
635     Записывает в bIsComplete значение true
637   Иначе
639     Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend presence stats, error: (0x%0.8X)."), Result)
640     Записывает в bWasSuccessful значение false
641     Записывает в bIsComplete значение true
644 Иначе
646   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend presence stats, error: (0x%0.8X)."), Result)
647   Записывает в bWasSuccessful значение false
648   Записывает в bIsComplete значение true
```

<a id="sym-539075"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 652 · function

```
void FOnlineAsyncTaskGDKQueryFriendPresenceStats::Finalize()
```

AST · строки 652–670

```
654 Если (bWasSuccessful)
656   Объявляет — const bool bIsFinishedProcessingAllFriends = NextRequestIndex >= static_cast<int32>(XUIDs.Num());
657   Если (bIsFinishedProcessingAllFriends)
659     Записывает в ManagerTask.PresenceStatsStatus значение EOnlineAsyncTaskState::Done
661   Иначе
666 Иначе
668   Записывает в ManagerTask.PresenceStatsStatus значение EOnlineAsyncTaskState::Failed
```

<a id="sym-539076"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::FOnlineAsyncTaskGDKQueryFriendSessionDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 672 · function

```
FOnlineAsyncTaskGDKQueryFriendSessionDetails::FOnlineAsyncTaskGDKQueryFriendSessionDetails(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

AST · строки 672–681

```
676 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryFriendSessionDetails")) , XUIDs(InXUIDs) , ManagerTask(InManagerTask) , GDKContext(InGDKContext)
680 Пустое тело функции.
```

<a id="sym-539077"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 683 · function

```
void FOnlineAsyncTaskGDKQueryFriendSessionDetails::Initialize()
```

AST · строки 683–707

```
685 Объявляет — const ANSICHAR* Scid = nullptr;
686 Вызывает XblGetScid(&Scid)
687 Объявляет — HRESULT Result = S_OK;
688 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
690   Записывает в Result значение XblMultiplayerActivityGetActivityAsync(GDKContext, (uint64*)XUIDs.GetData(), XUIDs.Num(), *AsyncBlock)
692 Иначе
694   Записывает в Result значение XblMultiplayerGetActivitiesForUsersAsync(GDKContext, Scid, (uint64*)XUIDs.GetData(), XUIDs.Num(), *AsyncBlock)
697 Если (Result == S_OK)
699   Записывает в ManagerTask.SessionDetailsStatus значение EOnlineAsyncTaskState::InProgress
701 Иначе
703   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend session details for friends list, error: (0x%0.8X)."), Result)
704   Записывает в bWasSuccessful значение false
705   Записывает в bIsComplete значение true
```

<a id="sym-539078"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 709 · function

```
void FOnlineAsyncTaskGDKQueryFriendSessionDetails::ProcessResults()
```

AST · строки 709–803

```
711 Объявляет — uint64 NumActivities = 0;
712 Объявляет — uint64 ResultSizeInBytes = 0;
713 Объявляет — TArray<uint8> BufferArray;
714 Объявляет — XblMultiplayerActivityInfo* MPAActivities = nullptr;
715 Объявляет — XblMultiplayerActivityDetails* MPSDActivities = nullptr;
716 Объявляет — HRESULT Result = S_OK;
717 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
719   Записывает в Result значение XblMultiplayerActivityGetActivityResultSize(*AsyncBlock, &ResultSizeInBytes)
720   Если (SUCCEEDED(Result))
722     Вызывает BufferArray.Reserve(ResultSizeInBytes)
723     Записывает в Result значение XblMultiplayerActivityGetActivityResult(*AsyncBlock, ResultSizeInBytes, BufferArray.GetData(), &MPAActivities, &NumActivities, nullptr)
726 Иначе
728   Записывает в Result значение XblMultiplayerGetActivitiesForUsersResultCount(*AsyncBlock, &NumActivities)
729   Если (SUCCEEDED(Result) && NumActivities > 0)
731     Записывает в MPSDActivities значение new XblMultiplayerActivityDetails[NumActivities]
732     Записывает в Result значение XblMultiplayerGetActivitiesForUsersResult(*AsyncBlock, NumActivities, MPSDActivities)
737 Если (SUCCEEDED(Result))
739   Если (NumActivities > 0)
741     Цикл — for (uint64 i = 0; i < NumActivities; ++i)
743       Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
745         Объявляет — const XblMultiplayerActivityInfo& UserActivity = MPAActivities[i];
746         Объявляет — TSharedRef<FOnlineFriendGDK>& FoundFriend = ManagerTask.FriendsListMap.FindChecked(FUniqueNetIdGDK::Create(UserActivity.xuid));
748         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Found Friend User Activity:"))
749         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  OwnerXboxUserId: %lld"), UserActivity.xuid)
750         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  ConnectString: %ls"), UTF8_TO_TCHAR(UserActivity.connectionString))
751         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  JoinRestriction: %ld"), EnumToUnderlyingType(UserActivity.joinRestriction))
752         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  CurrentPlayers: %lld"), UserActivity.currentPlayers)
753         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MaxPlayers: %lld"), UserActivity.maxPlayers)
756         Записывает в FoundFriend->Presence.SessionId значение FUniqueNetIdString::Create(FString(UserActivity.connectionString), GDK_SUBSYSTEM)
757         Записывает в FoundFriend->Presence.bIsJoinable значение UserActivity.currentPlayers < UserActivity.maxPlayers
759       Иначе
761         Объявляет — const XblMultiplayerActivityDetails& UserActivity = MPSDActivities[i];
762         Объявляет — TSharedRef<FOnlineFriendGDK>& FoundFriend = ManagerTask.FriendsListMap.FindChecked(FUniqueNetIdGDK::Create(UserActivity.OwnerXuid));
764         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Found Friend User Activity:"))
765         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  OwnerXboxUserId: %lld"), UserActivity.OwnerXuid)
766         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  bIsClosed: %d"), UserActivity.Closed)
767         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  HandleId: %ls"), UTF8_TO_TCHAR(UserActivity.HandleId))
768         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  JoinRestriction: %ld"), EnumToUnderlyingType(UserActivity.JoinRestriction))
769         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MembersCount: %d"), UserActivity.MembersCount)
770         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MaxMembersCount: %d"), UserActivity.MaxMembersCount)
771         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  MultiplayerSessionReference: %ls"), *FOnlineSessionMpsdGDK::SessionReferenceToUri(UserActivity.SessionReference))
772         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  TitleId: %d"), UserActivity.TitleId)
773         Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("  Visibility: %ld"), EnumToUnderlyingType(UserActivity.Visibility))
775         Объявляет — const bool bHasEmptySlot = UserActivity.MembersCount < UserActivity.MaxMembersCount;
776         Объявляет — const bool bSessionOpen = !UserActivity.Closed;
778         Объявляет — const bool bIsJoinable = bHasEmptySlot && bSessionOpen;
780         Записывает в FoundFriend->Presence.SessionId значение FUniqueNetIdString::Create(FOnlineSessionMpsdGDK::SessionReferenceToUri(UserActivity.SessionReference), GDK_SUBSYSTEM)
781         Записывает в FoundFriend->Presence.bIsJoinable значение bIsJoinable
784     Записывает в bWasSuccessful значение true
785     Записывает в bIsComplete значение true
787   Иначе
789     Записывает в bWasSuccessful значение true
790     Записывает в bIsComplete значение true
793 Иначе
795   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying friend session details, error: (0x%0.8X)."), Result)
796   Записывает в bWasSuccessful значение false
797   Записывает в bIsComplete значение true
799 Если (MPSDActivities)
801   Операция — delete[] MPSDActivities
```

<a id="sym-539079"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.cpp, строка 805 · function

```
void FOnlineAsyncTaskGDKQueryFriendSessionDetails::Finalize()
```

AST · строки 805–808

```
807 Записывает в ManagerTask.SessionDetailsStatus значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-539080"></a>

## FOnlineAsyncTaskGDKQueryFriends::FOnlineAsyncTaskGDKQueryFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKQueryFriends::FOnlineAsyncTaskGDKQueryFriends(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const int32 InLocalUserNum,const FUniqueNetIdGDKRef & InGDKUniqueNetId,const FString & InListName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539051)

<a id="sym-539081"></a>

## FOnlineAsyncTaskGDKQueryFriends::~FOnlineAsyncTaskGDKQueryFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 19 · prototype

```
FOnlineAsyncTaskGDKQueryFriends::~FOnlineAsyncTaskGDKQueryFriends()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539082"></a>

## FOnlineAsyncTaskGDKQueryFriends::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 22 · function

```
FString FOnlineAsyncTaskGDKQueryFriends::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryFriends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("FOnlineAsyncTaskGDKQueryFriends")
```

<a id="sym-539083"></a>

## FOnlineAsyncTaskGDKQueryFriends::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKQueryFriends::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539052)

Комментарий исходника

```
Start in Game Thread
```

<a id="sym-539084"></a>

## FOnlineAsyncTaskGDKQueryFriends::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKQueryFriends::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539053)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539085"></a>

## FOnlineAsyncTaskGDKQueryFriends::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKQueryFriends::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539057)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539086"></a>

## FOnlineAsyncTaskGDKQueryFriends::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKQueryFriends::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539060)

<a id="sym-539087"></a>

## FOnlineAsyncTaskGDKQueryFriends::GetNextPage

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKQueryFriends::GetNextPage(XblSocialRelationshipResultHandle RelationshipHandle)
```

[Разбор связанной реализации](symbols-0540.md#sym-539054)

<a id="sym-539088"></a>

## FOnlineAsyncTaskGDKQueryFriends::ProcessNextPage

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKQueryFriends::ProcessNextPage(XblSocialRelationshipResultHandle RelationshipHandle)
```

[Разбор связанной реализации](symbols-0540.md#sym-539056)

<a id="sym-539089"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::FOnlineAsyncTaskGDKQueryFriendManagerTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 62 · function

```
FOnlineAsyncTaskGDKQueryFriendManagerTask::FOnlineAsyncTaskGDKQueryFriendManagerTask(FOnlineSubsystemGDK * const InSubsystem,FOnlineFriendsListGDKMap && InFriendsListMap,const int32 InLocalUserNum,const FUniqueNetIdGDKRef & InGDKUniqueNetId,FString && InListName)
```

AST · строки 62–73

```
63 Инициализирует — : FOnlineAsyncTaskGDK(InSubsystem, TEXT("FOnlineAsyncTaskGDKQueryFriendManagerTask"), InLocalUserNum) , FriendsListMap(MoveTemp(InFriendsListMap)) , LocalUserNum(InLocalUserNum) , GDKUniqueNetId(InGDKUniqueNetId) , ListName(MoveTemp(InListName)) , AccountDetailsStatus(EOnlineAsyncTaskState::NotStarted) , PresenceDetailsStatus(EOnlineAsyncTaskState::NotStarted) , PresenceStatsStatus(EOnlineAsyncTaskState::NotStarted) , SessionDetailsStatus(EOnlineAsyncTaskState::NotStarted)
72 Пустое тело функции.
```

<a id="sym-539090"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::~FOnlineAsyncTaskGDKQueryFriendManagerTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 75 · prototype

```
FOnlineAsyncTaskGDKQueryFriendManagerTask::~FOnlineAsyncTaskGDKQueryFriendManagerTask()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539091"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 77 · function

```
FString FOnlineAsyncTaskGDKQueryFriendManagerTask::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryFriendManagerTask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TEXT("FOnlineAsyncTaskGDKQueryFriendManagerTask")
```

<a id="sym-539092"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 79 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendManagerTask::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539061)

<a id="sym-539093"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 80 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendManagerTask::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539062)

<a id="sym-539094"></a>

## FOnlineAsyncTaskGDKQueryFriendManagerTask::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 81 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendManagerTask::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539063)

<a id="sym-539095"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::FOnlineAsyncTaskGDKQueryFriendAccountDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 102 · prototype

```
FOnlineAsyncTaskGDKQueryFriendAccountDetails::FOnlineAsyncTaskGDKQueryFriendAccountDetails(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

[Разбор связанной реализации](symbols-0540.md#sym-539064)

<a id="sym-539096"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::~FOnlineAsyncTaskGDKQueryFriendAccountDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 106 · prototype

```
FOnlineAsyncTaskGDKQueryFriendAccountDetails::~FOnlineAsyncTaskGDKQueryFriendAccountDetails()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539097"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 109 · function

```
FString FOnlineAsyncTaskGDKQueryFriendAccountDetails::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryFriendAccountDetails". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает TEXT("FOnlineAsyncTaskGDKQueryFriendAccountDetails")
```

<a id="sym-539098"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 111 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendAccountDetails::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539065)

<a id="sym-539099"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 112 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendAccountDetails::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539066)

<a id="sym-539100"></a>

## FOnlineAsyncTaskGDKQueryFriendAccountDetails::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 114 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendAccountDetails::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539067)

<a id="sym-539101"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::FOnlineAsyncTaskGDKQueryFriendPresenceDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 129 · prototype

```
FOnlineAsyncTaskGDKQueryFriendPresenceDetails::FOnlineAsyncTaskGDKQueryFriendPresenceDetails(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

[Разбор связанной реализации](symbols-0540.md#sym-539068)

<a id="sym-539102"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::~FOnlineAsyncTaskGDKQueryFriendPresenceDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 133 · prototype

```
FOnlineAsyncTaskGDKQueryFriendPresenceDetails::~FOnlineAsyncTaskGDKQueryFriendPresenceDetails()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539103"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 136 · function

```
FString FOnlineAsyncTaskGDKQueryFriendPresenceDetails::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryFriendPresenceDetails". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает TEXT("FOnlineAsyncTaskGDKQueryFriendPresenceDetails")
```

<a id="sym-539104"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 138 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539069)

<a id="sym-539105"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 139 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendPresenceDetails::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539070)

<a id="sym-539106"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 141 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendPresenceDetails::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539071)

<a id="sym-539107"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::FOnlineAsyncTaskGDKQueryFriendPresenceStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 157 · prototype

```
FOnlineAsyncTaskGDKQueryFriendPresenceStats::FOnlineAsyncTaskGDKQueryFriendPresenceStats(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,const int32 InStartIndex,const TArray<FString> && InPresenceStatNames,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

[Разбор связанной реализации](symbols-0540.md#sym-539072)

<a id="sym-539108"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::~FOnlineAsyncTaskGDKQueryFriendPresenceStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 163 · prototype

```
FOnlineAsyncTaskGDKQueryFriendPresenceStats::~FOnlineAsyncTaskGDKQueryFriendPresenceStats()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539109"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 166 · function

```
FString FOnlineAsyncTaskGDKQueryFriendPresenceStats::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryFriendPresenceStats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает TEXT("FOnlineAsyncTaskGDKQueryFriendPresenceStats")
```

<a id="sym-539110"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 168 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendPresenceStats::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539073)

<a id="sym-539111"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 169 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendPresenceStats::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539074)

<a id="sym-539112"></a>

## FOnlineAsyncTaskGDKQueryFriendPresenceStats::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 171 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendPresenceStats::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539075)

<a id="sym-539113"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::FOnlineAsyncTaskGDKQueryFriendSessionDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 204 · prototype

```
FOnlineAsyncTaskGDKQueryFriendSessionDetails::FOnlineAsyncTaskGDKQueryFriendSessionDetails(FOnlineSubsystemGDK * const InGDKInterface,FGDKContextHandle InGDKContext,const TArray<uint64> InXUIDs,FOnlineAsyncTaskGDKQueryFriendManagerTask & InManagerTask)
```

[Разбор связанной реализации](symbols-0540.md#sym-539076)

<a id="sym-539114"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::~FOnlineAsyncTaskGDKQueryFriendSessionDetails

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 208 · prototype

```
FOnlineAsyncTaskGDKQueryFriendSessionDetails::~FOnlineAsyncTaskGDKQueryFriendSessionDetails()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539115"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 211 · function

```
FString FOnlineAsyncTaskGDKQueryFriendSessionDetails::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryFriendSessionDetails". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает TEXT("FOnlineAsyncTaskGDKQueryFriendSessionDetails")
```

<a id="sym-539116"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 213 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendSessionDetails::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539077)

<a id="sym-539117"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 214 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendSessionDetails::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539078)

<a id="sym-539118"></a>

## FOnlineAsyncTaskGDKQueryFriendSessionDetails::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryFriends.h, строка 216 · prototype

```
void FOnlineAsyncTaskGDKQueryFriendSessionDetails::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539079)

<a id="sym-539119"></a>

## FOnlineAsyncTaskGDKQueryOffers::FOnlineAsyncTaskGDKQueryOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 16 · function

```
FOnlineAsyncTaskGDKQueryOffers::FOnlineAsyncTaskGDKQueryOffers(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FUniqueOfferId> & InOfferIds,const FOnQueryOnlineStoreOffersComplete & InDelegate)
```

AST · строки 16–25

```
17 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKQueryOffers")) , OfferIds(InOfferIds) , Delegate(InDelegate) , OfferQueriedIndex(0) , GDKContext(InGDKContext)
23 Вызывает check(Subsystem)
24 Вызывает OffersData.Empty(OfferIds.Num())
```

<a id="sym-539120"></a>

## FOnlineAsyncTaskGDKQueryOffers::~FOnlineAsyncTaskGDKQueryOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 27 · function

```
FOnlineAsyncTaskGDKQueryOffers::~FOnlineAsyncTaskGDKQueryOffers()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-539121"></a>

## FOnlineAsyncTaskGDKQueryOffers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 31 · function

```
void FOnlineAsyncTaskGDKQueryOffers::Tick()
```

AST · строки 31–63

```
33 Если (bTaskStarted)
35   Завершает вызов без значения
37 Записывает в bTaskStarted значение true
39 Объявляет — HRESULT Result = XblContextGetUser(GDKContext, GDKUserHandle.GetInitReference());
40 Если (Result == S_OK)
43   Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUserHandle);
44   Если (StoreContextHandle != nullptr)
46     Вызывает StartQuery()
48   Иначе
50     Записывает в ErrorResponse.bSucceeded значение false
51     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error querying store offers (store context), error: (0x%0.8X)."), Result)))
52     Записывает в bWasSuccessful значение false
53     Записывает в bIsComplete значение true
56 Иначе
58   Записывает в ErrorResponse.bSucceeded значение false
59   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error querying store offers (user handle), error: (0x%0.8X)."), Result)))
60   Записывает в bWasSuccessful значение false
61   Записывает в bIsComplete значение true
```

<a id="sym-539122"></a>

## FOnlineAsyncTaskGDKQueryOffers::StartQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 65 · function

```
void FOnlineAsyncTaskGDKQueryOffers::StartQuery()
```

AST с фрагментами · строки 65–110

```
67 Вызывает OfferIdsAnsiChar.Empty()
68 Вызывает OfferIdsCharPtr.Empty()
70 Цикл — for (int32 i = OfferQueriedIndex; i < OfferIds.Num() && OfferIdsAnsiChar.Num() < MaxDetailItemRequestSize; ++i, ++OfferQueriedIndex)
74   Объявляет — TArray<ANSICHAR>& AnsiCharArray = OfferIdsAnsiChar.AddDefaulted_GetRef();
75   Вызывает AnsiCharArray.Append(TCHAR_TO_ANSI(*(OfferIds[i])), OfferIds[i].Len() + 1)
76   Вызывает OfferIdsCharPtr.Add(AnsiCharArray.GetData())
79 Объявляет — XStoreProductKind ProductKinds = XStoreProductKind::Consumable | XStoreProductKind::Durable | XStoreProductKind::Game | XStoreProductKind::Pass | XStoreProductKind::UnmanagedConsumable;
86 Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUserHandle);
87 Если (!StoreContextHandle)
89   Записывает в ErrorResponse.bSucceeded значение false
90   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(TEXT("Error querying store offers ContextHandle.")))
91   Записывает в bWasSuccessful значение false
92   Записывает в bIsComplete значение true
93   Завершает вызов без значения
99 Объявляет — const ANSICHAR* ActionFilter[] = { "Purchase" };
101 Вызывает CA_SUPPRESS(6054)
102 Объявляет — HRESULT Result = XStoreQueryProductsAsync(StoreContextHandle, ProductKinds, OfferIdsCharPtr.GetData(), OfferIdsCharPtr.Num(), ActionFilter, sizeof(ActionFilter) / sizeof(ActionFilter[0]), *AsyncBlock);
103 Если (Result != S_OK)
105   Записывает в ErrorResponse.bSucceeded значение false
106   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(FString::Printf(TEXT("Error querying store offers, error: (0x%0.8X)."), Result)))
107   Записывает в bWasSuccessful значение false
108   Записывает в bIsComplete значение true
```

<a id="sym-539123"></a>

## FOnlineAsyncTaskGDKQueryOffers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 112 · function

```
void FOnlineAsyncTaskGDKQueryOffers::ProcessResults()
```

AST · строки 112–160

```
114 Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
115 Объявляет — HRESULT Result = XStoreQueryProductsResult(*AsyncBlock, &ProductQueryHandle);
117 Если (Result == S_OK)
119   Записывает в Result значение XStoreEnumerateProductsQuery(ProductQueryHandle, this, [](const XStoreProduct* Product, void* Context) { FOnlineAsyncTaskGDKQueryOffers* Owner = static_cast<FOnlineAsyncTaskGDKQueryOffers*>(Context); return Owner->EnumerateProductResults(Product); })
124   Если (Result == S_OK)
126     Объявляет — const bool bHasMoreToQuery = OfferQueriedIndex < OfferIds.Num();
127     Если (bHasMoreToQuery)
129       Вызывает StartQuery()
131     Иначе
133       Записывает в ErrorResponse.bSucceeded значение true
134       Записывает в bWasSuccessful значение true
135       Записывает в bIsComplete значение true
138   Иначе
140     Объявляет — FString ErrorMessage = FString::Printf(TEXT("FOnlineStoreLive::QueryOffersById failed with code 0x%0.8X."), Result);
141     Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
142     Записывает в ErrorResponse.bSucceeded значение false
143     Записывает в bWasSuccessful значение false
144     Записывает в bIsComplete значение true
147 Иначе
149   Объявляет — FString ErrorMessage = FString::Printf(TEXT("FOnlineStoreLive::QueryOffersById failed with code 0x%0.8X."), Result);
150   Вызывает ErrorResponse.SetFromErrorMessage(FText::FromString(ErrorMessage))
151   Записывает в ErrorResponse.bSucceeded значение false
152   Записывает в bWasSuccessful значение false
153   Записывает в bIsComplete значение true
156 Если (ProductQueryHandle)
158   Вызывает XStoreCloseProductsQueryHandle(ProductQueryHandle)
```

<a id="sym-539124"></a>

## FOnlineAsyncTaskGDKQueryOffers::ProcessResults::__anon2d81b53d0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 119 · function

```
FOnlineAsyncTaskGDKQueryOffers::ProcessResults::__anon2d81b53d0102(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 119–122

```
119 Захват лямбды — []
120 Объявляет — FOnlineAsyncTaskGDKQueryOffers* Owner = static_cast<FOnlineAsyncTaskGDKQueryOffers*>(Context);
121 Возвращает Owner->EnumerateProductResults(Product)
```

<a id="sym-539125"></a>

## FOnlineAsyncTaskGDKQueryOffers::EnumerateProductResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 162 · function

```
bool FOnlineAsyncTaskGDKQueryOffers::EnumerateProductResults(const XStoreProduct * Product)
```

AST · строки 162–246

```
164 Если (Product->skusCount > 0)
166   Объявляет — XStoreSku& Sku = Product->skus[0];
168   Ветка препроцессора — #if DEBUG_LOG_GDK_STORE_ITEMS && !UE_BUILD_SHIPPING
169     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("storeId"), Product->storeId ? UTF8_TO_TCHAR(Product->storeId) : TEXT(""))
170     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("title"), Product->title ? UTF8_TO_TCHAR(Product->title) : TEXT(""))
171     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("description"), Product->description ? UTF8_TO_TCHAR(Product->description) : TEXT(""))
172     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("language"), Product->language ? UTF8_TO_TCHAR(Product->language) : TEXT(""))
173     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("inAppOfferToken"), Product->inAppOfferToken ? UTF8_TO_TCHAR(Product->inAppOfferToken) : TEXT(""))
174     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("linkUri"), Product->linkUri ? UTF8_TO_TCHAR(Product->linkUri) : TEXT(""))
175     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %ld"), TEXT("productKind"), Product->productKind)
176     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("hasDigitalDownload"), *LexToString(Product->hasDigitalDownload))
177     Вызывает UE_LOG_ONLINE(Log, TEXT("ProductDetails: %s = %s"), TEXT("isInUserCollection"), *LexToString(Product->isInUserCollection))
180   Если (Sku.availabilitiesCount > 0)
182     Объявляет — const XStoreAvailability& ItemAvailability = Sku.availabilities[0];
184     Ветка препроцессора — #if DEBUG_LOG_GDK_STORE_ITEMS && !UE_BUILD_SHIPPING
208     Объявляет — FOnlineStoreOfferGDKRef NewOffer = MakeShared<FOnlineStoreOfferGDK>();
211     Записывает в NewOffer->OfferId значение FString(UTF8_TO_TCHAR(Product->storeId))
214     Записывает в NewOffer->Title значение FText::FromString(FString(UTF8_TO_TCHAR(Product->title)))
215     Записывает в NewOffer->Description значение FText::FromString(FString(UTF8_TO_TCHAR(Product->description)))
216     Записывает в NewOffer->LongDescription значение NewOffer->Description
219     Записывает в NewOffer->SignedOffer значение FString(UTF8_TO_TCHAR(Product->inAppOfferToken))
222     Записывает в NewOffer->CurrencyCode значение FString(FString(UTF8_TO_TCHAR(ItemAvailability.price.currencyCode)))
225     Объявляет — const FCulture& Culture = *FInternationalization::Get().GetCurrentCulture();
227     Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(NewOffer->CurrencyCode);
228     Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
231     Записывает в NewOffer->PriceText значение FText::FromString(FString(UTF8_TO_TCHAR(ItemAvailability.price.formattedPrice)))
232     Объявляет — const double PriceValueAsDouble = static_cast<double>(ItemAvailability.price.price) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
233     Записывает в NewOffer->NumericPrice значение FMath::RoundToInt(PriceValueAsDouble)
236     Записывает в NewOffer->RegularPriceText значение FText::FromString(FString(UTF8_TO_TCHAR(ItemAvailability.price.formattedBasePrice)))
237     Объявляет — const double BasePriceValueAsDouble = static_cast<double>(ItemAvailability.price.basePrice) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
238     Записывает в NewOffer->RegularPrice значение FMath::RoundToInt(BasePriceValueAsDouble)
241     Вызывает OffersData.Emplace(MoveTemp(NewOffer))
245 Возвращает true
```

<a id="sym-539126"></a>

## FOnlineAsyncTaskGDKQueryOffers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 248 · function

```
void FOnlineAsyncTaskGDKQueryOffers::Finalize()
```

AST · строки 248–262

```
250 Если (ErrorResponse.bSucceeded)
252   Объявляет — FOnlineStoreGDKPtr StoreInt = Subsystem->GetStoreGDK();
253   Если (StoreInt.IsValid())
255     Вызывает StoreInt->CachedOffers.Reserve(StoreInt->CachedOffers.Num() + OffersData.Num())
256     Перебор — for (FOnlineStoreOfferRef& StoreOffer : OffersData)
258       Вызывает StoreInt->CachedOffers.Emplace(StoreOffer->OfferId, StoreOffer)
```

<a id="sym-539127"></a>

## FOnlineAsyncTaskGDKQueryOffers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.cpp, строка 264 · function

```
void FOnlineAsyncTaskGDKQueryOffers::TriggerDelegates()
```

AST · строки 264–275

```
266 Объявляет — TArray<FUniqueOfferId> NewOfferIds;
267 Вызывает NewOfferIds.Reserve(OffersData.Num())
268 Перебор — for (const FOnlineStoreOfferRef& Offer : OffersData)
270   Вызывает NewOfferIds.AddUnique(Offer->OfferId)
273 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryOffers_TriggerDelegates)
274 Вызывает Delegate.ExecuteIfBound(ErrorResponse.bSucceeded, NewOfferIds, ErrorResponse.GetErrorMessage().ToString())
```

<a id="sym-539128"></a>

## FOnlineAsyncTaskGDKQueryOffers::FOnlineAsyncTaskGDKQueryOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKQueryOffers::FOnlineAsyncTaskGDKQueryOffers(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FUniqueOfferId> & InOfferIds,const FOnQueryOnlineStoreOffersComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539119)

<a id="sym-539129"></a>

## FOnlineAsyncTaskGDKQueryOffers::~FOnlineAsyncTaskGDKQueryOffers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKQueryOffers::~FOnlineAsyncTaskGDKQueryOffers()
```

[Разбор связанной реализации](symbols-0540.md#sym-539120)

<a id="sym-539130"></a>

## FOnlineAsyncTaskGDKQueryOffers::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKQueryOffers::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539121)

<a id="sym-539131"></a>

## FOnlineAsyncTaskGDKQueryOffers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKQueryOffers::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539123)

<a id="sym-539132"></a>

## FOnlineAsyncTaskGDKQueryOffers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKQueryOffers::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryOffers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKQueryOffers")
```

<a id="sym-539133"></a>

## FOnlineAsyncTaskGDKQueryOffers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKQueryOffers::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539126)

<a id="sym-539134"></a>

## FOnlineAsyncTaskGDKQueryOffers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKQueryOffers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539127)

<a id="sym-539135"></a>

## FOnlineAsyncTaskGDKQueryOffers::StartQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKQueryOffers::StartQuery()
```

[Разбор связанной реализации](symbols-0540.md#sym-539122)

<a id="sym-539136"></a>

## FOnlineAsyncTaskGDKQueryOffers::EnumerateProductResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryOffers.h, строка 32 · prototype

```
bool FOnlineAsyncTaskGDKQueryOffers::EnumerateProductResults(const XStoreProduct * Product)
```

[Разбор связанной реализации](symbols-0540.md#sym-539125)

<a id="sym-539137"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort(FOnlineSubsystemGDK * InGDKInterface,const FOnQueryPreferredLocalUdpMultiplayerPortCompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 8–15

```
11 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort")) , TaskCompletionDelegate(InTaskCompletionDelegate)
13 Пустое тело функции.
```

<a id="sym-539138"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.cpp, строка 18 · function

```
void FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::Initialize()
```

AST · строки 18–27

```
20 Объявляет — HRESULT Result = XNetworkingQueryPreferredLocalUdpMultiplayerPortAsync(*AsyncBlock);
21 Если (Result != S_OK)
23   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::Initialize unable to resolve with code 0x%0.8X."), Result)
24   Записывает в bWasSuccessful значение false
25   Записывает в bIsComplete значение true
```

<a id="sym-539139"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.cpp, строка 29 · function

```
void FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ProcessResults()
```

AST · строки 29–44

```
31 Объявляет — HRESULT Result = XNetworkingQueryPreferredLocalUdpMultiplayerPortAsyncResult(*AsyncBlock, &GDKPort);
33 Если (Result != S_OK)
35   Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ProcessResults unable to resolve with code 0x%0.8X."), Result)
36   Записывает в bWasSuccessful значение false
37   Записывает в bIsComplete значение true
39 Иначе
41   Записывает в bWasSuccessful значение true
42   Записывает в bIsComplete значение true
```

<a id="sym-539140"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.cpp, строка 47 · function

```
void FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::TriggerDelegates()
```

AST · строки 47–51

```
49 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort_TriggerDelegates)
50 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, GDKPort)
```

<a id="sym-539141"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 20 · prototype

```
FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::DECLARE_DELEGATE_TwoParams(FOnQueryPreferredLocalUdpMultiplayerPortCompleteDelegate,bool,uint16_t)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryPreferredLocalUdpMultiplayerPortCompleteDelegate,bool,uint16_t). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539142"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort(FOnlineSubsystemGDK * InGDKInterface,const FOnQueryPreferredLocalUdpMultiplayerPortCompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539137)

<a id="sym-539143"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::~FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::~FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539144"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 29 · function

```
FString FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort")
```

<a id="sym-539145"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539138)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539146"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539139)

<a id="sym-539147"></a>

## FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKQueryPreferredLocalUdpMultiplayerPort::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539140)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539148"></a>

## FOnlineAsyncTaskGDKQueryPresence::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 8 · function

```
void FOnlineAsyncTaskGDKQueryPresence::Initialize()
```

AST · строки 8–59

```
10 Объявляет — uint64 UserToQueryXuid = User->ToUint64();
12 Записывает в PresenceAsyncBlock.context значение this
13 Записывает в PresenceAsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKQueryPresence* Owner = static_cast<FOnlineAsyncTaskGDKQueryPresence*>(LambdaAsyncBlock->context); Owner->ProcessPresenceResult(); }
19 Объявляет — HRESULT Result = XblPresenceGetPresenceAsync(GDKContext, UserToQueryXuid, &PresenceAsyncBlock);
21 Если (Result == S_OK)
24   Объявляет — TArray<FString> StatNames = FOnlinePresenceGDK::GetAutoSubscribePresenceStatNames();
25   Если (StatNames.Num() > 0)
27     Вызывает FMemory::Memzero(&StatsAsyncBlock, sizeof(XAsyncBlock))
28     Записывает в StatsAsyncBlock.context значение this
29     Записывает в StatsAsyncBlock.callback значение [](XAsyncBlock* LambdaAsyncBlock) { FOnlineAsyncTaskGDKQueryPresence* Owner = static_cast<FOnlineAsyncTaskGDKQueryPresence*>(LambdaAsyncBlock->context); Owner->ProcessStatsResult(); }
35     Объявляет — const char* ServiceConfigurationId = nullptr;
36     Вызывает XblGetScid(&ServiceConfigurationId)
38     Записывает в Result значение XblUserStatisticsGetSingleUserStatisticAsync(GDKContext, UserToQueryXuid, ServiceConfigurationId, TCHAR_TO_UTF8(*(StatNames[0])), &StatsAsyncBlock)
40     Если (Result != S_OK)
42       Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKQueryPresence::Initialize: Error from GetSingleUserStatisticsAsync, with code 0x%08X."), Result)
43       Записывает в bWasSuccessful значение false
44       Записывает в bIsComplete значение true
47   Иначе
49     Записывает в bStatsTaskIsDone значение true
50     Записывает в bStatsTaskSucceeded значение true
53 Иначе
55   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKQueryPresence::Initialize: Error from PresenceGetPresence, with code 0x%08X."), Result)
56   Записывает в bWasSuccessful значение false
57   Записывает в bIsComplete значение true
```

<a id="sym-539149"></a>

## FOnlineAsyncTaskGDKQueryPresence::Initialize::__anon5c39b38d0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 14 · function

```
FOnlineAsyncTaskGDKQueryPresence::Initialize::__anon5c39b38d0102(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 14–17

```
13 Захват лямбды — []
15 Объявляет — FOnlineAsyncTaskGDKQueryPresence* Owner = static_cast<FOnlineAsyncTaskGDKQueryPresence*>(LambdaAsyncBlock->context);
16 Вызывает Owner->ProcessPresenceResult()
```

<a id="sym-539150"></a>

## FOnlineAsyncTaskGDKQueryPresence::Initialize::__anon5c39b38d0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 30 · function

```
FOnlineAsyncTaskGDKQueryPresence::Initialize::__anon5c39b38d0202(XAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — []
31 Объявляет — FOnlineAsyncTaskGDKQueryPresence* Owner = static_cast<FOnlineAsyncTaskGDKQueryPresence*>(LambdaAsyncBlock->context);
32 Вызывает Owner->ProcessStatsResult()
```

<a id="sym-539151"></a>

## FOnlineAsyncTaskGDKQueryPresence::ProcessStatsResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 61 · function

```
void FOnlineAsyncTaskGDKQueryPresence::ProcessStatsResult()
```

AST · строки 61–84

```
63 Объявляет — uint64 ResultSizeInBytes = 0;
64 Объявляет — HRESULT Result = XblUserStatisticsGetSingleUserStatisticsResultSize(&StatsAsyncBlock, &ResultSizeInBytes);
66 Если (Result == S_OK)
68   Вызывает StatsResultBuffer.Reserve(ResultSizeInBytes)
69   Записывает в Result значение XblUserStatisticsGetSingleUserStatisticsResult(&StatsAsyncBlock, ResultSizeInBytes, StatsResultBuffer.GetData(), &StatisticsResult, nullptr)
70   Если (Result == S_OK)
72     Записывает в bStatsTaskSucceeded значение true
74   Иначе
76     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKQueryPresence::ProcessStatsResult: Error from UserStatisticsGetSingleUserStatisticsResult, with code 0x%08X."), Result)
79 Иначе
81   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKQueryPresence::ProcessStatsResult: Error from UserStatisticsGetSingleUserStatisticsResultNum, with code 0x%08X."), Result)
83 Записывает в bStatsTaskIsDone значение true
```

<a id="sym-539152"></a>

## FOnlineAsyncTaskGDKQueryPresence::ProcessPresenceResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 86 · function

```
void FOnlineAsyncTaskGDKQueryPresence::ProcessPresenceResult()
```

AST · строки 86–99

```
88 Объявляет — uint64 ResultSizeInBytes = 0;
89 Объявляет — HRESULT Result = XblPresenceGetPresenceResult(&PresenceAsyncBlock, PresenceRecordHandle.GetInitReference());
90 Если (Result == S_OK)
92   Записывает в bPresenceTaskSucceeded значение true
94 Иначе
96   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKQueryPresence::ProcessPresenceResult: Error from PresenceGetPresenceResult, with code 0x%08X."), Result)
98 Записывает в bPresenceTaskIsDone значение true
```

<a id="sym-539153"></a>

## FOnlineAsyncTaskGDKQueryPresence::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 101 · function

```
void FOnlineAsyncTaskGDKQueryPresence::Tick()
```

AST · строки 101–113

```
103 Если (bIsComplete)
105   Завершает вызов без значения
108 Если (bPresenceTaskIsDone && bStatsTaskIsDone)
110   Записывает в bWasSuccessful значение bPresenceTaskSucceeded && bStatsTaskSucceeded
111   Записывает в bIsComplete значение true
```

<a id="sym-539154"></a>

## FOnlineAsyncTaskGDKQueryPresence::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 115 · function

```
void FOnlineAsyncTaskGDKQueryPresence::Finalize()
```

AST · строки 115–155

```
117 Вызывает FOnlineAsyncTaskBasic::Finalize()
119 Если (!Subsystem)
121   Записывает в bWasSuccessful значение false
122   Завершает вызов без значения
125 Объявляет — FOnlinePresenceGDKPtr PresenceGDK = Subsystem->GetPresenceGDK();
126 Вызывает check(PresenceGDK.IsValid())
128 Объявляет — const XblPresenceDeviceRecord* DeviceRecords = nullptr;
129 Объявляет — uint64 DeviceRecordsCount = 0;
130 Объявляет — HRESULT Result = XblPresenceRecordGetDeviceRecords(PresenceRecordHandle, &DeviceRecords, &DeviceRecordsCount);
131 Если (Result != S_OK)
133   Записывает в bWasSuccessful значение false
134   Завершает вызов без значения
137 Объявляет — TSharedRef<FOnlineUserPresenceGDK> NewPresence = MakeShared<FOnlineUserPresenceGDK>(PresenceRecordHandle);
138 Если (StatisticsResult != nullptr)
140   Вызывает NewPresence->SetStatusPropertiesFromStatistics(*StatsResult)
142 Вызывает PresenceGDK->PresenceCache.Emplace(User, NewPresence)
145 Если (NewPresence->bIsOnline && NewPresence->bIsPlayingThisGame)
147   Объявляет — uint64 RequestingUserId;
148   Если (SUCCEEDED(XblContextGetXboxUserId(GDKContext, &RequestingUserId)))
151     Объявляет — FUniqueNetIdGDKRef RequestingUser = FUniqueNetIdGDK::Create(RequestingUserId);
152     Вызывает PresenceGDK->EstablishDefaultPresenceStatSubscriptions(RequestingUser, User)
```

<a id="sym-539155"></a>

## FOnlineAsyncTaskGDKQueryPresence::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.cpp, строка 157 · function

```
void FOnlineAsyncTaskGDKQueryPresence::TriggerDelegates()
```

AST · строки 157–178

```
159 Вызывает FOnlineAsyncTaskBasic::TriggerDelegates()
162 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryPresence_TriggerDelegates)
163 Вызывает Delegate.ExecuteIfBound(*User, bWasSuccessful)
166 Если (bWasSuccessful)
168   Объявляет — TSharedPtr<FOnlineUserPresence> Presence;
169   Если (Subsystem && Subsystem->GetPresenceGDK().IsValid() && Subsystem->GetPresenceGDK()->GetCachedPresence(*User, Presence) == EOnlineCachedResult::Success && Presence.IsValid())
174     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryPresence_TriggerDelegates)
175     Вызывает Subsystem->GetPresenceGDK()->TriggerOnPresenceReceivedDelegates(*User, Presence.ToSharedRef())
```

<a id="sym-539156"></a>

## FOnlineAsyncTaskGDKQueryPresence::FOnlineAsyncTaskGDKQueryPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 15 · function

```
FOnlineAsyncTaskGDKQueryPresence::FOnlineAsyncTaskGDKQueryPresence(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUser,const IOnlinePresence::FOnPresenceTaskCompleteDelegate & InDelegate)
```

AST · строки 15–25

```
20 Инициализирует — : FOnlineAsyncTaskBasic(InGDKSubsystem) , GDKContext(InGDKContext) , User(InUser) , Delegate(InDelegate)
24 Пустое тело функции.
```

<a id="sym-539157"></a>

## FOnlineAsyncTaskGDKQueryPresence::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 27 · function

```
FString FOnlineAsyncTaskGDKQueryPresence::ToString() const
```

AST · строки 27–30

```
29 Возвращает FString(TEXT("FOnlineAsyncTaskGDKQueryPresence"))
```

<a id="sym-539158"></a>

## FOnlineAsyncTaskGDKQueryPresence::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539148)

<a id="sym-539159"></a>

## FOnlineAsyncTaskGDKQueryPresence::ProcessResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::ProcessResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-539160"></a>

## FOnlineAsyncTaskGDKQueryPresence::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539153)

<a id="sym-539161"></a>

## FOnlineAsyncTaskGDKQueryPresence::ProcessPresenceResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::ProcessPresenceResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539152)

<a id="sym-539162"></a>

## FOnlineAsyncTaskGDKQueryPresence::ProcessStatsResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::ProcessStatsResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539151)

<a id="sym-539163"></a>

## FOnlineAsyncTaskGDKQueryPresence::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539154)

<a id="sym-539164"></a>

## FOnlineAsyncTaskGDKQueryPresence::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryPresence.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKQueryPresence::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539155)

<a id="sym-539165"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 12 · function

```
FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts(FOnlineSubsystemGDK * const InGDKInterface,const FUniqueNetIdGDKRef & InUserId,FGDKContextHandle InGDKContext,const FOnQueryReceiptsComplete & InQueryReceiptsDelegate)
```

AST · строки 12–21

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryReceipts")) , GDKContext(InGDKContext) , UserId(InUserId) , bSoftFailReceiptFailures(false) , ErrorResponse(true) , QueryReceiptsDelegate(InQueryReceiptsDelegate)
20 Вызывает check(GDKContext)
```

<a id="sym-539166"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 23 · function

```
FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts(FOnlineSubsystemGDK * const InGDKInterface,const FUniqueNetIdGDKRef & InUserId,FGDKContextHandle InGDKContext,const FOnPurchaseCheckoutComplete & InPurchaseCheckoutDelegate)
```

AST · строки 23–32

```
24 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKQueryReceipts")) , GDKContext(InGDKContext) , UserId(InUserId) , bSoftFailReceiptFailures(false) , ErrorResponse(true) , PurchaseCheckoutDelegate(InPurchaseCheckoutDelegate)
31 Вызывает check(GDKContext)
```

<a id="sym-539167"></a>

## FOnlineAsyncTaskGDKQueryReceipts::~FOnlineAsyncTaskGDKQueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 34 · function

```
FOnlineAsyncTaskGDKQueryReceipts::~FOnlineAsyncTaskGDKQueryReceipts()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-539168"></a>

## FOnlineAsyncTaskGDKQueryReceipts::TickStartTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 38 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::TickStartTask()
```

AST · строки 38–114

```
40 Если (bTaskStarted)
42   Завершает вызов без значения
44 Записывает в bTaskStarted значение true
46 Объявляет — FOnlinePurchaseGDKPtr PurchaseInt = Subsystem->GetPurchaseGDK();
47 Если (!PurchaseInt.IsValid())
49   Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineAsyncTaskGDKQueryReceipts::Initialize] unable to get purchase interface."))
50   Вызывает FailTask(false /* Hard-fail on missing PurchaseInt (not possible?) */)
51   Завершает вызов без значения
54 Записывает в bSoftFailReceiptFailures значение PurchaseInt->bSoftFailReceiptFailures
56 Вызывает XblContextGetUser(GDKContext, UserHandle.GetInitReference())
58 Если (!PurchaseInt->ReceiptsXSTSEndpoint.IsEmpty())
60   Вызывает RemoveAsyncBlock(AsyncBlock)
61   Записывает в AsyncBlock значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock) { ProcessTokenResult(); })
65   Объявляет — HRESULT Result = XUserGetTokenAndSignatureAsync(UserHandle, XUserGetTokenAndSignatureOptions::None, "GET", TCHAR_TO_UTF8(*PurchaseInt->ReceiptsXSTSEndpoint), 0, nullptr, 0, nullptr, *AsyncBlock);
67   Если (Result != S_OK)
69     Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineAsyncTaskGDKQueryReceipts::Initialize] starting GetTokenAndSignatureAsync operation failed with code 0x%0.8X."), Result)
70     Вызывает FailTaskCode(Result, false /* Hard-fail on task starts*/)
71     Завершает вызов без значения
74 Иначе
76   Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineAsyncTaskGDKQueryReceipts::Initialize] Missing ReceiptsXSTSEndpoint configuration."))
79   Вызывает XSTSToken.Empty()
80   Записывает в bXSTSTokenTaskIsSuccessful значение true
81   Записывает в bXSTSTokenTaskIsComplete значение true
84 Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(UserHandle);
86 Если (!StoreContextHandle)
88   Записывает в bProductTaskIsSuccessful значение false
89   Записывает в bProductTaskIsComplete значение true
90   Завершает вызов без значения
93 Объявляет — XStoreProductKind allProductKinds = XStoreProductKind::Consumable | XStoreProductKind::Durable | XStoreProductKind::Game | XStoreProductKind::Pass | XStoreProductKind::UnmanagedConsumable;
100 Вызывает RemoveAsyncBlock(AsyncBlockProducts)
101 Записывает в AsyncBlockProducts значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock) { ProcessProductsResult(); })
105 Объявляет — HRESULT Result = XStoreQueryEntitledProductsAsync(StoreContextHandle, allProductKinds, INVENTORY_PAGE_SIZE, *AsyncBlockProducts);
106 Если (Result != S_OK)
108   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKQueryReceipts starting GetInventoryItems operation failed with code 0x%0.8X."), Result)
110   Вызывает RemoveAsyncBlock(AsyncBlockProducts)
111   Записывает в bProductTaskIsSuccessful значение false
112   Записывает в bProductTaskIsComplete значение true
```

<a id="sym-539169"></a>

## FOnlineAsyncTaskGDKQueryReceipts::TickStartTask::__anon0528c0770102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 61 · function

```
FOnlineAsyncTaskGDKQueryReceipts::TickStartTask::__anon0528c0770102(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — [this]
62 Вызывает ProcessTokenResult()
```

<a id="sym-539170"></a>

## FOnlineAsyncTaskGDKQueryReceipts::TickStartTask::__anon0528c0770202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 101 · function

```
FOnlineAsyncTaskGDKQueryReceipts::TickStartTask::__anon0528c0770202(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 101–103

```
101 Захват лямбды — [this]
102 Вызывает ProcessProductsResult()
```

<a id="sym-539171"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ProcessTokenResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 116 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::ProcessTokenResult()
```

AST · строки 116–133

```
118 Объявляет — uint64 BufferSize = 0;
119 Объявляет — HRESULT Result = XUserGetTokenAndSignatureResultSize(*AsyncBlock, &BufferSize);
120 Если (Result == S_OK)
122   Объявляет — TArray<uint8> ResultBuffer;
123   Вызывает ResultBuffer.Reserve(BufferSize)
124   Объявляет — XUserGetTokenAndSignatureData* Tokens = nullptr;
125   Записывает в Result значение XUserGetTokenAndSignatureResult(*AsyncBlock, BufferSize, ResultBuffer.GetData(), &Tokens, nullptr)
126   Если (Result == S_OK)
128     Записывает в XSTSToken значение UTF8_TO_TCHAR(Tokens[0].token)
129     Записывает в bXSTSTokenTaskIsSuccessful значение true
132 Записывает в bXSTSTokenTaskIsComplete значение true
```

<a id="sym-539172"></a>

## FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 135 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult(XStoreProductQueryHandle QueryHandle)
```

AST · строки 135–179

```
138 Объявляет — HRESULT Result = XStoreEnumerateProductsQuery(QueryHandle, this, [](const XStoreProduct* Product, void* Context) { if (Context) { FOnlineAsyncTaskGDKQueryReceipts* Owner = static_cast<FOnlineAsyncTaskGDKQueryReceipts*>(Context); Owner->ProductArray.Add(Product); } return true; });
149 Если (Result == S_OK)
151   Если (XStoreProductsQueryHasMorePages(QueryHandle))
153     Вызывает RemoveAsyncBlock(AsyncBlockProducts)
154     Записывает в AsyncBlockProducts значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock) { ProcessProductsNextPageResult(); })
158     Записывает в Result значение XStoreProductsQueryNextPageAsync(QueryHandle, *AsyncBlockProducts)
159     Если (Result != S_OK)
161       Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKQueryReceipts failed to query additional entitled product pages. ErrorCode=[0x%0.8X]"), Result)
163       Записывает в bProductTaskIsComplete значение true
165     Завершает вызов без значения
167   Иначе
169     Записывает в bProductTaskIsSuccessful значение true
170     Записывает в bProductTaskIsComplete значение true
173 Иначе
175   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKQueryReceipts failed to enumerate queried entitled products. ErrorCode=[0x%0.8X]"), Result)
177   Записывает в bProductTaskIsComplete значение true
```

<a id="sym-539173"></a>

## FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult::__anon0528c0770302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 139 · function

```
FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult::__anon0528c0770302(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 139–147

```
138 Захват лямбды — []
140 Если (Context)
142   Объявляет — FOnlineAsyncTaskGDKQueryReceipts* Owner = static_cast<FOnlineAsyncTaskGDKQueryReceipts*>(Context);
144   Вызывает Owner->ProductArray.Add(Product)
146 Возвращает true
```

<a id="sym-539174"></a>

## FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult::__anon0528c0770402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 154 · function

```
FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult::__anon0528c0770402(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 154–156

```
154 Захват лямбды — [this]
155 Вызывает ProcessProductsNextPageResult()
```

<a id="sym-539175"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 181 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsResult()
```

AST · строки 181–195

```
183 Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
184 Объявляет — HRESULT Result = XStoreQueryEntitledProductsResult(*AsyncBlockProducts, &ProductQueryHandle);
185 Если (Result == S_OK)
187   Вызывает EnumerateProductsResult(ProductQueryHandle)
189 Иначе
191   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKQueryReceipts failed to get queried entitled products results. ErrorCode=[0x%0.8X]"), Result)
193   Записывает в bProductTaskIsComplete значение true
```

<a id="sym-539176"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsNextPageResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 197 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsNextPageResult()
```

AST · строки 197–211

```
199 Объявляет — XStoreProductQueryHandle ProductQueryHandle = nullptr;
200 Объявляет — HRESULT Result = XStoreProductsQueryNextPageResult(*AsyncBlockProducts, &ProductQueryHandle);
201 Если (Result == S_OK)
203   Вызывает EnumerateProductsResult(ProductQueryHandle)
205 Иначе
207   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKQueryReceipts failed to get additional queried entitled product result pages. ErrorCode=[0x%0.8X]"), Result)
209   Записывает в bProductTaskIsComplete значение true
```

<a id="sym-539177"></a>

## FOnlineAsyncTaskGDKQueryReceipts::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 213 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::Tick()
```

AST · строки 213–331

```
215 Вызывает TickStartTask()
217 Если (bIsComplete)
219   Завершает вызов без значения
222 Если (bXSTSTokenTaskIsComplete && bProductTaskIsComplete)
224   Если (bProductTaskIsSuccessful && bXSTSTokenTaskIsSuccessful)
227     Объявляет — FPurchaseReceipt PurchaseReceipt;
229     Объявляет — const int32 FoundItems = ProductArray.Num();
230     Вызывает UE_LOG_ONLINE(Log, TEXT("[FOnlineAsyncTaskLiveQueryReceipts] Found %d Receipts"), FoundItems)
232     Если (ProductArray.Num() > 0)
234       Перебор — for (const XStoreProduct* PurchasedProduct : ProductArray)
236         Вызывает check(PurchasedProduct)
237         Объявляет — const XStoreProduct& Product = *PurchasedProduct;
240         Объявляет — const XStoreCollectionData* CollectionData = nullptr;
241         Цикл — for (uint32_t SkuIndex = 0; SkuIndex < Product.skusCount; ++SkuIndex)
243           Объявляет — const XStoreSku& Sku = Product.skus[SkuIndex];
244           Если (Sku.isInUserCollection)
246             Записывает в CollectionData значение &Sku.collectionData
247             Выходит из ближайшего цикла или switch — break;
251         Вызывает check(CollectionData)
253         Объявляет — int64 AcquiredDate = 0;
254         Объявляет — uint32 Quantity = 0;
255         Если (CollectionData != nullptr)
257           Записывает в AcquiredDate значение (int64)CollectionData->acquiredDate
259           Если (static_cast<uint32>(Product.productKind & XStoreProductKind::Consumable) != 0)
261             Записывает в Quantity значение CollectionData->quantity
263           Иначе
265             Записывает в Quantity значение 1
269         Объявляет — const FString ProductId(UTF8_TO_TCHAR(Product.storeId));
271         Вызывает UE_LOG_ONLINE(Log, TEXT("Start ReceiptItemDetails"))
272         Вызывает UE_LOG_ONLINE(Log, TEXT("ReceiptItemDetails: %s = %u"), TEXT("Quantity"), Quantity)
273         Вызывает UE_LOG_ONLINE(Log, TEXT("ReceiptItemDetails: %s = %lld"), TEXT("AcquiredDate"), AcquiredDate)
274         Вызывает UE_LOG_ONLINE(Log, TEXT("ReceiptItemDetails: %s = %d"), TEXT("ProductKind"), EnumToUnderlyingType(Product.productKind))
275         Вызывает UE_LOG_ONLINE(Log, TEXT("ReceiptItemDetails: %s = %s"), TEXT("StoreId"), UTF8_TO_TCHAR(Product.storeId))
276         Вызывает UE_LOG_ONLINE(Log, TEXT("ReceiptItemDetails: %s = %s"), TEXT("Title"), UTF8_TO_TCHAR(Product.title))
277         Вызывает UE_LOG_ONLINE(Log, TEXT("ReceiptItemDetails: %s = %s"), TEXT("Url"), UTF8_TO_TCHAR(Product.linkUri))
278         Вызывает UE_LOG_ONLINE(Log, TEXT("End ReceiptItemDetails"))
280         Объявляет — FPurchaseReceipt::FReceiptOfferEntry OfferEntry(FString(), ProductId, Quantity);
281         Объявляет — EPurchaseValidationMethod ValidationMethod = Subsystem->GetPurchaseGDK()->GetPurchaseValidationMethod(Product.productKind);
284         Цикл — for (uint32 ConsumableIndex = 1; ConsumableIndex <= Quantity; ++ConsumableIndex)
286           Объявляет — FPurchaseReceipt::FLineItemInfo LineItem;
287           Записывает в LineItem.ItemName значение ProductId
288           Если (static_cast<uint32>(Product.productKind & XStoreProductKind::Pass) != 0)
291             Записывает в LineItem.UniqueId значение FString::Printf(TEXT("%s:%s:%lld"), *UserId->ToString(), *ProductId, AcquiredDate)
293           Иначе
296             Записывает в LineItem.UniqueId значение FString::Printf(TEXT("%s:%d:%s"), *ProductId, ConsumableIndex, *FGuid::NewGuid().ToString())
298           Если (ValidationMethod == EPurchaseValidationMethod::XSTSToken)
300             Записывает в LineItem.ValidationInfo значение FString::Printf(TEXT("%s:%s"), *UserId->ToString(), *XSTSToken)
302           Иначе
302             Если (ValidationMethod == EPurchaseValidationMethod::UserCollectionsId)
304               Записывает в LineItem.ValidationInfo значение FString::Printf(TEXT("%s:UserCollectionsId::ServiceTicket:"), *UserId->ToString())
306             Иначе
306               Если (ValidationMethod == EPurchaseValidationMethod::UserPurchaseId)
308                 Записывает в LineItem.ValidationInfo значение FString::Printf(TEXT("%s:UserPurchaseId::ServiceTicket:"), *UserId->ToString())
310           Вызывает OfferEntry.LineItems.Emplace(MoveTemp(LineItem))
314         Вызывает PurchaseReceipt.ReceiptOffers.Emplace(MoveTemp(OfferEntry))
317       Вызывает ReceiptData.Add(MoveTemp(PurchaseReceipt))
320     Записывает в bWasSuccessful значение ErrorResponse.bSucceeded
321     Записывает в bIsComplete значение true
323   Иначе
325     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineAsyncTaskLiveQueryReceipts] bProductTaskIsSuccessful=%s bXSTSTokenTaskIsSuccessful=%s"), *LexToString(bProductTaskIsSuccessful), *LexToString(bXSTSTokenTaskIsSuccessful))
328     Вызывает FailTask(false)
```

<a id="sym-539178"></a>

## FOnlineAsyncTaskGDKQueryReceipts::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 333 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::Finalize()
```

AST · строки 333–343

```
335 Если (ErrorResponse.bSucceeded)
337   Объявляет — FOnlinePurchaseGDKPtr PurchaseInt = Subsystem->GetPurchaseGDK();
338   Если (PurchaseInt.IsValid())
340     Вызывает PurchaseInt->UserCachedReceipts.Emplace(MoveTemp(UserId), ReceiptData)
```

<a id="sym-539179"></a>

## FOnlineAsyncTaskGDKQueryReceipts::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 345 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::TriggerDelegates()
```

AST · строки 345–366

```
347 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryReceipts_TriggerDelegates)
350 Если (QueryReceiptsDelegate.IsBound())
352   Вызывает QueryReceiptsDelegate.ExecuteIfBound(ErrorResponse)
355 Если (PurchaseCheckoutDelegate.IsBound())
357   Если (ReceiptData.IsValidIndex(0) && ErrorResponse.bSucceeded)
359     Вызывает PurchaseCheckoutDelegate.ExecuteIfBound(ErrorResponse, MakeShared<FPurchaseReceipt>(ReceiptData[0]))
361   Иначе
363     Вызывает PurchaseCheckoutDelegate.ExecuteIfBound(ErrorResponse, MakeShared<FPurchaseReceipt>())
```

<a id="sym-539180"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTask_Internal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 368 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTask_Internal(const bool bSoftFail)
```

AST · строки 368–377

```
370 Записывает в ErrorResponse.bSucceeded значение bSoftFail
372 Записывает в bWasSuccessful значение bSoftFail
373 Если (!bSoftFail)
375   Записывает в bIsComplete значение true
```

<a id="sym-539181"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 379 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTask(const bool bSoftFail)
```

AST · строки 379–383

```
382 Вызывает FailTask(NSLOCTEXT("OnlineSubsystem", "FailedToRetrievePurchases", "An error has occurred while querying purchases; purchased content may be temporarily unavailable."), bSoftFail)
```

<a id="sym-539182"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 385 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTask(const FText ErrorMessage,const bool bSoftFail)
```

AST · строки 385–389

```
387 Вызывает ErrorResponse.SetFromErrorMessage(ErrorMessage)
388 Вызывает FailTask_Internal(bSoftFail)
```

<a id="sym-539183"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTaskCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.cpp, строка 391 · function

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTaskCode(const int32 ErrorCodeInt,const bool bSoftFail)
```

AST · строки 391–402

```
393 Объявляет — static const FText ServiceName = Subsystem->GetOnlineServiceName();
395 Объявляет — FFormatNamedArguments FormatArguments;
396 Вызывает FormatArguments.Add(TEXT("ServiceName"), ServiceName)
397 Вызывает FormatArguments.Add(TEXT("ErrorCode"), FText::FromString(FString::Printf(TEXT("0x%08X"), ErrorCodeInt)))
398 Объявляет — const FText ErrorMessageText(FText::Format(NSLOCTEXT("OnlineSubsystem", "FailedToRetrievePurchasesWithCode", "Unable to verify purchase with {ServiceName} services; purchased content may be temporarily unavailable. {ServiceName} Error Code: {ErrorCode}"), FormatArguments));
399 Записывает в ErrorResponse значение OnlinePurchaseGDK::Errors::HResultError(ErrorCodeInt, ErrorMessageText)
401 Вызывает FailTask_Internal(bSoftFail)
```

<a id="sym-539184"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts(FOnlineSubsystemGDK * const InGDKInterface,const FUniqueNetIdGDKRef & InUserId,FGDKContextHandle InGDKContext,const FOnQueryReceiptsComplete & InQueryReceiptsDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539165)

<a id="sym-539185"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKQueryReceipts::FOnlineAsyncTaskGDKQueryReceipts(FOnlineSubsystemGDK * const InGDKInterface,const FUniqueNetIdGDKRef & InUserId,FGDKContextHandle InGDKContext,const FOnPurchaseCheckoutComplete & InPurchaseCheckoutDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539166)

<a id="sym-539186"></a>

## FOnlineAsyncTaskGDKQueryReceipts::~FOnlineAsyncTaskGDKQueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 28 · prototype

```
FOnlineAsyncTaskGDKQueryReceipts::~FOnlineAsyncTaskGDKQueryReceipts()
```

[Разбор связанной реализации](symbols-0540.md#sym-539167)

<a id="sym-539187"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 31 · function

```
FString FOnlineAsyncTaskGDKQueryReceipts::ToString() const
```

AST · строки 31–31

```
31 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKQueryReceipts: %s"), *ErrorResponse.ToLogString())
```

<a id="sym-539188"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ProcessTokenResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::ProcessTokenResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539171)

<a id="sym-539189"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539175)

<a id="sym-539190"></a>

## FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::EnumerateProductsResult(XStoreProductQueryHandle QueryHandle)
```

[Разбор связанной реализации](symbols-0540.md#sym-539172)

<a id="sym-539191"></a>

## FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsNextPageResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::ProcessProductsNextPageResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539176)

<a id="sym-539192"></a>

## FOnlineAsyncTaskGDKQueryReceipts::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 39 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539177)

Комментарий исходника

```
~ Called on Online Thread
```

<a id="sym-539193"></a>

## FOnlineAsyncTaskGDKQueryReceipts::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 42 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539178)

Комментарий исходника

```
~ Called on Game Thread
```

<a id="sym-539194"></a>

## FOnlineAsyncTaskGDKQueryReceipts::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 43 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539179)

<a id="sym-539195"></a>

## FOnlineAsyncTaskGDKQueryReceipts::TickStartTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 46 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::TickStartTask()
```

[Разбор связанной реализации](symbols-0540.md#sym-539168)

<a id="sym-539196"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTask_Internal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 47 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTask_Internal(const bool bSoftFail)
```

[Разбор связанной реализации](symbols-0540.md#sym-539180)

<a id="sym-539197"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 48 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTask(const bool bSoftFail)
```

[Разбор связанной реализации](symbols-0540.md#sym-539181)

<a id="sym-539198"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 49 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTask(const FText ErrorMessage,const bool bSoftFail)
```

[Разбор связанной реализации](symbols-0540.md#sym-539182)

<a id="sym-539199"></a>

## FOnlineAsyncTaskGDKQueryReceipts::FailTaskCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryReceipts.h, строка 50 · prototype

```
void FOnlineAsyncTaskGDKQueryReceipts::FailTaskCode(const int32 ErrorCode,const bool bSoftFail)
```

[Разбор связанной реализации](symbols-0540.md#sym-539183)

<a id="sym-539200"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryUserPrivacyPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryUserPrivacyPermissions(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FUniqueNetIdRef> & InUsersToQuery,const TArray<XblPermission> & InPermissionsToQuery,const FOnGDKUserPrivacyPermissionsQueryComplete & InDelegate)
```

AST · строки 8–20

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKQueryUserPrivacyPermissions")) , UsersToQuery(InUsersToQuery) , PermissionsToQuery(InPermissionsToQuery) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext)
19 Пустое тело функции.
```

<a id="sym-539201"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.cpp, строка 22 · function

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Initialize()
```

AST · строки 22–74

```
25 Если (PermissionsToQuery.Num() < 1)
27   Вызывает OnlineError.SetFromErrorCode(TEXT("Error starting user privacy permissions query, no permissions were requested"))
28   Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *OnlineError.ErrorCode)
29   Записывает в bWasSuccessful значение false
30   Записывает в bIsComplete значение true
31   Завершает вызов без значения
35 Объявляет — TArray<uint64> XUIDs;
36 Перебор — for (const FUniqueNetIdRef& UserRef : UsersToQuery)
38   Объявляет — const FUniqueNetIdGDKRef GDKUserRef = StaticCastSharedRef<const FUniqueNetIdGDK>(UserRef);
39   Если (GDKUserRef->IsValid())
41     Вызывает XUIDs.Add(GDKUserRef->ToUint64())
46 Если (XUIDs.Num() < 1)
48   Вызывает OnlineError.SetFromErrorCode(TEXT("Error starting user privacy permissions query, no permissions were requested"))
49   Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *OnlineError.ErrorCode)
50   Записывает в bWasSuccessful значение false
51   Записывает в bIsComplete значение true
52   Завершает вызов без значения
57 Если (XUIDs.Num() > 50)
59   Вызывает OnlineError.SetFromErrorCode(TEXT("Error starting user privacy permissions query, more than 50 users were requested"))
60   Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *OnlineError.ErrorCode)
61   Записывает в bWasSuccessful значение false
62   Записывает в bIsComplete значение true
63   Завершает вызов без значения
67 Объявляет — HRESULT Result = XblPrivacyBatchCheckPermissionAsync(GDKContext, PermissionsToQuery.GetData(), PermissionsToQuery.Num(), XUIDs.GetData(), XUIDs.Num(), nullptr, 0, *AsyncBlock);
68 Если (Result != S_OK)
70   Вызывает UE_LOG_ONLINE(Error, TEXT("Error starting user privacy permissions query, error: (0x%0.8X)."), Result)
71   Записывает в bWasSuccessful значение false
72   Записывает в bIsComplete значение true
```

<a id="sym-539202"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.cpp, строка 76 · function

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::ProcessResults()
```

AST · строки 76–118

```
78 Объявляет — uint64 ResultSizeInBytes = 0;
79 Объявляет — HRESULT Result = XblPrivacyBatchCheckPermissionResultSize(*AsyncBlock, &ResultSizeInBytes);
80 Если (Result == S_OK)
82   Объявляет — TArray<uint8> ResultBuffer;
83   Объявляет — XblPermissionCheckResult* PermissionResults = nullptr;
84   Объявляет — uint64 NumPermissionResults = 0;
85   Вызывает ResultBuffer.Reserve(ResultSizeInBytes)
86   Записывает в Result значение XblPrivacyBatchCheckPermissionResult(*AsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &PermissionResults, &NumPermissionResults, nullptr)
87   Если (Result == S_OK)
90     Цикл — for (int32 PermissionRecordIndex = 0; PermissionRecordIndex < NumPermissionResults; ++PermissionRecordIndex)
92       Объявляет — XblPermissionCheckResult& UserPermissionsResult = PermissionResults[PermissionRecordIndex];
94       Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Create(UserPermissionsResult.targetXuid);
96       Объявляет — TMap<XblPermission, bool>& PermissionsMap = UserPermissionsMap.FindOrAdd(GDKUserId);
97       Вызывает PermissionsMap.Add(UserPermissionsResult.permissionRequested, UserPermissionsResult.isAllowed)
99     Записывает в OnlineError.bSucceeded значение true
100     Записывает в bWasSuccessful значение true
101     Записывает в bIsComplete значение true
103   Иначе
105     Вызывает OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result))
106     Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode)
107     Записывает в bWasSuccessful значение false
108     Записывает в bIsComplete значение true
111 Иначе
113   Вызывает OnlineError.SetFromErrorCode(FString::Printf(TEXT("Error querying user privacy permissions, error: (0x%0.8X)."), Result))
114   Вызывает UE_LOG_ONLINE(Error, TEXT("%s"), *OnlineError.ErrorCode)
115   Записывает в bWasSuccessful значение false
116   Записывает в bIsComplete значение true
```

<a id="sym-539203"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.cpp, строка 120 · function

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Finalize()
```

AST · строки 120–123

```
121 Пустое тело функции.
```

<a id="sym-539204"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.cpp, строка 125 · function

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::TriggerDelegates()
```

AST · строки 125–131

```
127 Объявляет — FUniqueNetIdGDKRef RequestingNetId = FUniqueNetIdGDK::Create(GDKContext);
129 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryUserPrivacyPermissions_TriggerDelegates)
130 Вызывает Delegate.ExecuteIfBound(OnlineError, RequestingNetId, UserPermissionsMap)
```

<a id="sym-539205"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 25 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGDKUserPrivacyPermissionsQueryComplete,const FOnlineError &,const FUniqueNetIdRef &,const FPrivacyPermissionsResultsMap &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGDKUserPrivacyPermissionsQueryComplete,const FOnlineError &,const FUniqueNetIdRef &,const FPrivacyPermissionsResultsMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-539206"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryUserPrivacyPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 34 · prototype

```
FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::FOnlineAsyncTaskGDKQueryUserPrivacyPermissions(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FUniqueNetIdRef> & InUsersToQuery,const TArray<XblPermission> & InPermissionsToQuery,const FOnGDKUserPrivacyPermissionsQueryComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539200)

<a id="sym-539207"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::~FOnlineAsyncTaskGDKQueryUserPrivacyPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 39 · prototype

```
FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::~FOnlineAsyncTaskGDKQueryUserPrivacyPermissions()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539208"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 42 · function

```
FString FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryUserPrivacyPermissions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("FOnlineAsyncTaskGDKQueryUserPrivacyPermissions")
```

<a id="sym-539209"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 44 · prototype

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539201)

<a id="sym-539210"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 45 · prototype

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539202)

<a id="sym-539211"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 47 · prototype

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539203)

<a id="sym-539212"></a>

## FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUserPrivacyPermissions.h, строка 48 · prototype

```
void FOnlineAsyncTaskGDKQueryUserPrivacyPermissions::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539204)

<a id="sym-539213"></a>

## FOnlineAsyncTaskGDKQueryUsers::FOnlineAsyncTaskGDKQueryUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKQueryUsers::FOnlineAsyncTaskGDKQueryUsers(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FUniqueNetIdRef> & InUsersToQuery,int32 InLocalUserNum,const FOnQueryUserInfoComplete & InDelegate)
```

AST · строки 9–21

```
14 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKQueryUsers")) , UsersToQuery(InUsersToQuery) , LocalUserNum(InLocalUserNum) , Delegate(InDelegate) , OnlineError(false) , GDKContext(InGDKContext)
20 Пустое тело функции.
```

<a id="sym-539214"></a>

## FOnlineAsyncTaskGDKQueryUsers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.cpp, строка 23 · function

```
void FOnlineAsyncTaskGDKQueryUsers::Initialize()
```

AST · строки 23–40

```
26 Объявляет — TArray<uint64> XUIDs;
27 Перебор — for (const FUniqueNetIdRef& UserRef : UsersToQuery)
29   Объявляет — const FUniqueNetIdGDKRef GDKUserRef = StaticCastSharedRef<const FUniqueNetIdGDK>(UserRef);
30   Вызывает XUIDs.Add(GDKUserRef->ToUint64())
33 Объявляет — HRESULT Result = XblProfileGetUserProfilesAsync(GDKContext, XUIDs.GetData(), XUIDs.Num(), *AsyncBlock);
34 Если (Result != S_OK)
36   Вызывает UE_LOG_ONLINE(Error, TEXT("Error starting user account details query, error: (0x%0.8X)."), Result)
37   Записывает в bWasSuccessful значение false
38   Записывает в bIsComplete значение true
```

<a id="sym-539215"></a>

## FOnlineAsyncTaskGDKQueryUsers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.cpp, строка 42 · function

```
void FOnlineAsyncTaskGDKQueryUsers::ProcessResults()
```

AST · строки 42–81

```
44 Объявляет — size_t FoundProfileCount = 0;
45 Объявляет — HRESULT Result = XblProfileGetUserProfilesResultCount(*AsyncBlock, &FoundProfileCount);
46 Если (Result == S_OK)
48   Объявляет — TArray<XblUserProfile> Profiles;
49   Вызывает Profiles.SetNumZeroed(FoundProfileCount)
50   Записывает в Result значение XblProfileGetUserProfilesResult(*AsyncBlock, Profiles.Num(), Profiles.GetData())
51   Если (Result == S_OK)
53     Вызывает UserInfoMap.Empty(FoundProfileCount)
54     Перебор — for (const XblUserProfile& Profile : Profiles)
56       Объявляет — TSharedRef<FOnlineUserInfoGDK> NewUser = MakeShared<FOnlineUserInfoGDK>(&Profile);
57       Вызывает UserInfoMap.Add(NewUser->GetUserId(), NewUser)
60     Записывает в OnlineError.bSucceeded значение true
61     Записывает в bWasSuccessful значение true
62     Записывает в bIsComplete значение true
64   Иначе
66     Записывает в OnlineError.bSucceeded значение false
67     Вызывает OnlineError.SetFromErrorCode(TEXT("Unable to query users"))
68     Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying user account details, error: (0x%0.8X)."), Result)
69     Записывает в bWasSuccessful значение false
70     Записывает в bIsComplete значение true
73 Иначе
75   Записывает в OnlineError.bSucceeded значение false
76   Вызывает OnlineError.SetFromErrorCode(TEXT("Unable to query users"))
77   Вызывает UE_LOG_ONLINE(Error, TEXT("Error querying user account details, error: (0x%0.8X)."), Result)
78   Записывает в bWasSuccessful значение false
79   Записывает в bIsComplete значение true
```

<a id="sym-539216"></a>

## FOnlineAsyncTaskGDKQueryUsers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.cpp, строка 83 · function

```
void FOnlineAsyncTaskGDKQueryUsers::Finalize()
```

AST · строки 83–93

```
85 Объявляет — FOnlineUserGDKPtr UserIntPtr = Subsystem->GetUsersGDK();
86 Если (UserIntPtr.IsValid())
88   Перебор — for (TUniqueNetIdMap<TSharedRef<FOnlineUserInfoGDK>>::ElementType& Pair : UserInfoMap)
90     Вызывает UserIntPtr->UsersMap.Add(Pair.Key, Pair.Value)
```

<a id="sym-539217"></a>

## FOnlineAsyncTaskGDKQueryUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.cpp, строка 95 · function

```
void FOnlineAsyncTaskGDKQueryUsers::TriggerDelegates()
```

AST · строки 95–99

```
97 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKQueryUsers_TriggerDelegates)
98 Вызывает Delegate.Broadcast(LocalUserNum, OnlineError.bSucceeded, UsersToQuery, OnlineError.ErrorCode)
```

<a id="sym-539218"></a>

## FOnlineAsyncTaskGDKQueryUsers::FOnlineAsyncTaskGDKQueryUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 19 · prototype

```
FOnlineAsyncTaskGDKQueryUsers::FOnlineAsyncTaskGDKQueryUsers(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FUniqueNetIdRef> & InUsersToQuery,int32 InLocalUserNum,const FOnQueryUserInfoComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539213)

<a id="sym-539219"></a>

## FOnlineAsyncTaskGDKQueryUsers::~FOnlineAsyncTaskGDKQueryUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 24 · prototype

```
FOnlineAsyncTaskGDKQueryUsers::~FOnlineAsyncTaskGDKQueryUsers()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539220"></a>

## FOnlineAsyncTaskGDKQueryUsers::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 27 · function

```
FString FOnlineAsyncTaskGDKQueryUsers::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKQueryUsers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("FOnlineAsyncTaskGDKQueryUsers")
```

<a id="sym-539221"></a>

## FOnlineAsyncTaskGDKQueryUsers::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKQueryUsers::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539214)

<a id="sym-539222"></a>

## FOnlineAsyncTaskGDKQueryUsers::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKQueryUsers::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539215)

<a id="sym-539223"></a>

## FOnlineAsyncTaskGDKQueryUsers::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKQueryUsers::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539216)

<a id="sym-539224"></a>

## FOnlineAsyncTaskGDKQueryUsers::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKQueryUsers.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKQueryUsers::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539217)

<a id="sym-539225"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::FOnlineAsyncTaskGDKReadLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.cpp, строка 10 · function

```
FOnlineAsyncTaskGDKReadLeaderboards::FOnlineAsyncTaskGDKReadLeaderboards(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,TArray<FOnlineLeaderboardReadRef> InLeaderboardReads,const FOnlineLeaderboardReadRef & InReadObject,const TArray<FUniqueNetIdRef> & InPlayers,XblSocialGroupType InSocialGroupType,const FString & InStatName,bool InSkipToUser,const FOnReadLeaderboardsCompleteDelegate & InDelegate)
```

AST · строки 10–30

```
20 Инициализирует — : FOnlineAsyncTaskBasic(InGDKSubsystem), LeaderboardReads(InLeaderboardReads), ReadObject(InReadObject), Players(InPlayers), Delegate(InDelegate), SocialGroupType(InSocialGroupType), SkipToUser(InSkipToUser), GDKContext(InGDKContext), StatName(InStatName)
29 Пустое тело функции.
```

<a id="sym-539226"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.cpp, строка 32 · function

```
void FOnlineAsyncTaskGDKReadLeaderboards::Initialize()
```

AST · строки 32–71

```
34 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
37 Вызывает ReadObject->Rows.Empty()
39 Вызывает LeaderboardReads.Empty()
41 Перебор — for (FUniqueNetIdRef Player : Players)
43   Объявляет — FOnlineLeaderboardReadRef LeaderboardRead = FOnlineLeaderboardReadRef(new FOnlineLeaderboardRead());
44   Записывает в LeaderboardRead->LeaderboardName значение ReadObject->LeaderboardName
45   Перебор — for (const FColumnMetaData& ColumnMetaData : ReadObject->ColumnMetadata)
47     Вызывает LeaderboardRead->ColumnMetadata.Add(ColumnMetaData)
49   Записывает в LeaderboardRead->SortedColumn значение ReadObject->SortedColumn
50   Вызывает LeaderboardReads.Add(LeaderboardRead)
52   Объявляет — FUniqueNetIdGDKRef GDKId = StaticCastSharedRef<const FUniqueNetIdGDK>(Player);
53   Объявляет — uint64 PlayerId = GDKId->ToUint64();
55   Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGetLeaderboard>( Subsystem, GDKContext, ReadObject->LeaderboardName, PlayerId, SocialGroupType, LeaderboardRead, SkipToUser, StatName, true, FOnGetLeaderboardCompleteDelegate::CreateRaw(this, &FOnlineAsyncTaskGDKReadLeaderboards::OnGetLeaderboardComplete))
```

<a id="sym-539227"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.cpp, строка 73 · function

```
void FOnlineAsyncTaskGDKReadLeaderboards::Tick()
```

AST · строки 73–101

```
76 Объявляет — bool bComplete = true;
77 Цикл — for(int i = 0; i < LeaderboardReads.Num(); i++)
79   Если (LeaderboardReads[i]->ReadState == EOnlineAsyncTaskState::NotStarted || LeaderboardReads[i]->ReadState == EOnlineAsyncTaskState::InProgress)
81     Записывает в bComplete значение false
82     Выходит из ближайшего цикла или switch — break;
87 Если (bComplete)
89   Объявляет — bool bSuccessful = true;
90   Цикл — for(int i = 0; i < LeaderboardReads.Num(); i++)
92     Если (LeaderboardReads[i]->ReadState != EOnlineAsyncTaskState::Done)
94       Записывает в bSuccessful значение false
95       Выходит из ближайшего цикла или switch — break;
98   Записывает в bWasSuccessful значение bSuccessful
99   Записывает в bIsComplete значение true
```

<a id="sym-539228"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::OnGetLeaderboardComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.cpp, строка 103 · function

```
void FOnlineAsyncTaskGDKReadLeaderboards::OnGetLeaderboardComplete(bool bSuccess)
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-539229"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.cpp, строка 108 · function

```
void FOnlineAsyncTaskGDKReadLeaderboards::Finalize()
```

AST · строки 108–134

```
110 Вызывает FOnlineAsyncTaskBasic::Finalize()
111 Если (bWasSuccessful && LeaderboardReads.Num() > 0)
114   Цикл — for(int ResultIndex = 0; ResultIndex < LeaderboardReads.Num(); ResultIndex++)
117     Цикл — for(int ResultRow = 0; ResultRow < LeaderboardReads[ResultIndex]->Rows.Num(); ResultRow++)
120       Объявляет — int InsertIndex = 0;
121       Цикл — for(; InsertIndex < ReadObject->Rows.Num(); InsertIndex++)
123         Если (ReadObject->Rows[InsertIndex].Rank >= LeaderboardReads[ResultIndex]->Rows[ResultRow].Rank)
125           Выходит из ближайшего цикла или switch — break;
128       Вызывает ReadObject->Rows.Insert(LeaderboardReads[ResultIndex]->Rows[ResultRow], InsertIndex)
133 Записывает в ReadObject->ReadState значение bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
```

<a id="sym-539230"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.cpp, строка 136 · function

```
void FOnlineAsyncTaskGDKReadLeaderboards::TriggerDelegates()
```

AST · строки 136–140

```
138 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKReadLeaderboards_TriggerDelegates)
139 Вызывает Delegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-539231"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::FOnlineAsyncTaskGDKReadLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 30 · prototype

```
FOnlineAsyncTaskGDKReadLeaderboards::FOnlineAsyncTaskGDKReadLeaderboards(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,TArray<FOnlineLeaderboardReadRef> InLeaderboardReads,const FOnlineLeaderboardReadRef & InReadObject,const TArray<FUniqueNetIdRef> & InPlayers,XblSocialGroupType InSocialGroupType,const FString & InStatName,bool InSkipToUser,const FOnReadLeaderboardsCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539225)

Комментарий исходника

```
Constructor

@param InGDKSubsystem - The GDKOnlineSubsystem used to retrieve the leaderboards interface
@param InLeaderboardReads - The array of LeaderboardReads to consolidate into the ReadObject
@param InReadObject - The storage location for the returned leaderboard data
```

<a id="sym-539232"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 44 · function

```
FString FOnlineAsyncTaskGDKReadLeaderboards::ToString() const
```

AST · строки 44–44

```
44 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKReadLeaderboards bWasSuccessful: %d"), WasSuccessful())
```

<a id="sym-539233"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 45 · prototype

```
void FOnlineAsyncTaskGDKReadLeaderboards::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539226)

<a id="sym-539234"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 46 · prototype

```
void FOnlineAsyncTaskGDKReadLeaderboards::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539227)

<a id="sym-539235"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 47 · prototype

```
void FOnlineAsyncTaskGDKReadLeaderboards::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539229)

<a id="sym-539236"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 48 · prototype

```
void FOnlineAsyncTaskGDKReadLeaderboards::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539230)

<a id="sym-539237"></a>

## FOnlineAsyncTaskGDKReadLeaderboards::OnGetLeaderboardComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKReadLeaderboards.h, строка 49 · prototype

```
void FOnlineAsyncTaskGDKReadLeaderboards::OnGetLeaderboardComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-0540.md#sym-539228)

<a id="sym-539238"></a>

## FOnlineAsyncTaskGDKRedeemCode::FOnlineAsyncTaskGDKRedeemCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.cpp, строка 11 · function

```
FOnlineAsyncTaskGDKRedeemCode::FOnlineAsyncTaskGDKRedeemCode(FOnlineSubsystemGDK * const InGDKInterface,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdGDK,const FRedeemCodeRequest & InRedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & InDelegate)
```

AST · строки 11–19

```
12 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKRedeemCode"), 0) , LocalUser(InGDKUser) , GDKContext(InGDKContext) , NetIdGDK(InNetIdGDK) , Delegate(InDelegate) , RedeemCodeRequest(InRedeemCodeRequest)
18 Пустое тело функции.
```

<a id="sym-539239"></a>

## FOnlineAsyncTaskGDKRedeemCode::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.cpp, строка 22 · function

```
void FOnlineAsyncTaskGDKRedeemCode::Tick()
```

AST · строки 22–47

```
24 Если (bTaskStarted)
26   Завершает вызов без значения
28 Записывает в bTaskStarted значение true
30 Объявляет — XStoreContextHandle StoreContextHandle = Subsystem->GetStoreGDK()->GetStoreContextHandle(LocalUser);
31 Если (!StoreContextHandle)
33   Вызывает ErrorResult.SetFromErrorMessage(NSLOCTEXT("OnlineSubsystemLive", "RedeemCodeFailed", "Failed to find or create store context."))
34   Записывает в bWasSuccessful значение false
35   Записывает в bIsComplete значение true
36   Завершает вызов без значения
39 Объявляет — HRESULT Result = XStoreShowRedeemTokenUIAsync(StoreContextHandle, TCHAR_TO_UTF8(*RedeemCodeRequest.Code), nullptr, 0, false, *AsyncBlock);
40 Если (Result != S_OK)
42   Вызывает ErrorResult.SetFromErrorMessage(NSLOCTEXT("OnlineSubsystemLive", "RedeemCodeFailed", "Unable to redeem code."))
43   Записывает в bWasSuccessful значение false
44   Записывает в bIsComplete значение true
45   Вызывает UE_LOG_ONLINE(Warning, TEXT("Error starting Code Redemption: %s error: (0x%0.8X)."), *RedeemCodeRequest.Code, Result)
```

<a id="sym-539240"></a>

## FOnlineAsyncTaskGDKRedeemCode::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.cpp, строка 49 · function

```
void FOnlineAsyncTaskGDKRedeemCode::ProcessResults()
```

AST · строки 49–64

```
51 Объявляет — HRESULT Result = XStoreShowRedeemTokenUIResult(*AsyncBlock);
52 Если (Result == S_OK)
54   Вызывает UE_LOG_ONLINE(Log, TEXT("Redeem Code: Code Redemption UI now displaying."))
55   Записывает в bWasSuccessful значение true
57 Иначе
59   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Code Redemption UI, error: (0x%0.8X)."), Result)
60   Записывает в bWasSuccessful значение false
63 Записывает в bIsComplete значение true
```

<a id="sym-539241"></a>

## FOnlineAsyncTaskGDKRedeemCode::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.cpp, строка 66 · function

```
void FOnlineAsyncTaskGDKRedeemCode::Finalize()
```

AST · строки 66–73

```
68 Записывает в ErrorResult.bSucceeded значение bWasSuccessful
69 Если (bWasSuccessful)
71   Вызывает Subsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryReceipts>(Subsystem, NetIdGDK, GDKContext, Delegate)
```

<a id="sym-539242"></a>

## FOnlineAsyncTaskGDKRedeemCode::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.cpp, строка 75 · function

```
void FOnlineAsyncTaskGDKRedeemCode::TriggerDelegates()
```

AST · строки 75–89

```
77 Объявляет — FOnlinePurchaseGDKPtr PurchaseInt = Subsystem->GetPurchaseGDK();
78 Если (PurchaseInt.IsValid())
80   Записывает в PurchaseInt->bIsCurrentlyInCheckout значение false
84 Если (!bWasSuccessful)
86   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKRedeemCode_TriggerDelegates)
87   Вызывает Delegate.ExecuteIfBound(ErrorResult, MakeShared<FPurchaseReceipt>())
```

<a id="sym-539243"></a>

## FOnlineAsyncTaskGDKRedeemCode::FOnlineAsyncTaskGDKRedeemCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKRedeemCode::FOnlineAsyncTaskGDKRedeemCode(FOnlineSubsystemGDK * const InGDKInterface,FGDKUserHandle InGDKUser,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InNetIdGDK,const FRedeemCodeRequest & InRedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539238)

<a id="sym-539244"></a>

## FOnlineAsyncTaskGDKRedeemCode::~FOnlineAsyncTaskGDKRedeemCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 24 · prototype

```
FOnlineAsyncTaskGDKRedeemCode::~FOnlineAsyncTaskGDKRedeemCode()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539245"></a>

## FOnlineAsyncTaskGDKRedeemCode::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 27 · function

```
FString FOnlineAsyncTaskGDKRedeemCode::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKRedeemCode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("FOnlineAsyncTaskGDKRedeemCode")
```

<a id="sym-539246"></a>

## FOnlineAsyncTaskGDKRedeemCode::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 30 · prototype

```
void FOnlineAsyncTaskGDKRedeemCode::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539239)

Комментарий исходника

```
FOnlineAsyncItemBasic
```

<a id="sym-539247"></a>

## FOnlineAsyncTaskGDKRedeemCode::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKRedeemCode::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539240)

<a id="sym-539248"></a>

## FOnlineAsyncTaskGDKRedeemCode::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKRedeemCode::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539241)

Комментарий исходника

```
FOnlineAsyncTask Interface
Move results and trigger delegates in Game Thread
```

<a id="sym-539249"></a>

## FOnlineAsyncTaskGDKRedeemCode::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKRedeemCode::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539242)

<a id="sym-539250"></a>

## FOnlineAsyncTaskGDKRedeemCode::OnApplicationReactivated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRedeemCode.h, строка 39 · prototype

```
void FOnlineAsyncTaskGDKRedeemCode::OnApplicationReactivated()
```

Реализация для этой записи пока не установлена.

<a id="sym-539251"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::FOnlineAsyncTaskGDKRegisterLocalUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.cpp, строка 18 · function

```
FOnlineAsyncTaskGDKRegisterLocalUser::FOnlineAsyncTaskGDKRegisterLocalUser(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FUniqueNetIdGDKRef InUserId,FGDKMultiplayerSessionHandle InGDKSession,XblMultiplayerSessionChangeTypes InSubscriptionType,const FOnRegisterLocalPlayerCompleteDelegate & InDelegate,TArray<const XblMultiplayerSessionMember * > InInitializationGroup)
```

AST · строки 18–34

```
27 Инициализирует — : FOnlineAsyncTaskGDKSafeWriteSession(InSubsystem, TEXT("FOnlineAsyncTaskGDKRegisterLocalUser"), InContext, InSessionName, InGDKSession) , UserId(InUserId) , SubscriptionType(InSubscriptionType) , Delegate(InDelegate) , Result(EOnJoinSessionCompleteResult::Success) , InitializationGroup(InInitializationGroup)
33 Пустое тело функции.
```

<a id="sym-539252"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.cpp, строка 36 · function

```
bool FOnlineAsyncTaskGDKRegisterLocalUser::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

AST · строки 36–86

```
39 Объявляет — FGDKUserHandle UserHandle;
40 Вызывает XblContextGetUser(GDKContext, UserHandle.GetInitReference())
42 Если (!Subsystem->GetSessionInterfaceGDK()->GetMpsdImpl()->CanUserJoinSession(UserHandle, Session))
44   Записывает в Result значение EOnJoinSessionCompleteResult::SessionIsFull
45   Возвращает false
48 Вызывает XblMultiplayerSessionJoin(Session, nullptr, true, true)
54 Объявляет — bool BindAll = false;
55 Объявляет — TSharedRef<FInternetAddr> LocalIp = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, BindAll);
56 Ветка препроцессора — #if WITH_ENGINE
57   Вызывает LocalIp->SetPort(FURL::UrlConfig.DefaultPort)
58   Ветка препроцессора — #else
59     Объявляет — FString Port;
61     Если (FParse::Value(FCommandLine::Get(),TEXT("Port="),Port) == false)
63       Записывает в Port значение GConfig->GetStr( TEXT("URL"), TEXT("Port"), GEngineIni )
65     Вызывает LocalIp->SetPort(FCString::Atoi( *Port ))
67 Если (LocalIp->IsValid())
69   Вызывает XblMultiplayerSessionCurrentUserSetSecureDeviceAddressBase64(Session, TCHAR_TO_UTF8(*FBase64::Encode(LocalIp->ToString(true))))
73 Вызывает XblMultiplayerSessionSetSessionChangeSubscription(Session, XblMultiplayerSessionChangeTypes::Everything)
76 Если (InitializationGroup.Num() > 0)
78   Объявляет — TArray<uint32> InitializationGroupIds;
79   Перебор — for (const XblMultiplayerSessionMember* Member : InitializationGroup)
81     Вызывает InitializationGroupIds.Add(Member->MemberId)
83   Вызывает XblMultiplayerSessionCurrentUserSetMembersInGroup(Session, InitializationGroupIds.GetData(), InitializationGroupIds.Num())
85 Возвращает true
```

<a id="sym-539253"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.cpp, строка 88 · function

```
void FOnlineAsyncTaskGDKRegisterLocalUser::TriggerDelegates()
```

AST · строки 88–97

```
90 Если (!WasSuccessful())
92   Записывает в Result значение EOnJoinSessionCompleteResult::UnknownError
95 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKRegisterLocalUser_TriggerDelegates)
96 Вызывает Delegate.ExecuteIfBound(*UserId, Result)
```

<a id="sym-539254"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.cpp, строка 99 · function

```
void FOnlineAsyncTaskGDKRegisterLocalUser::Finalize()
```

AST · строки 99–109

```
101 Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
104 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
105 Если (SessionInt.IsValid())
107   Вызывает SessionInt->GetMpsdImpl()->SetUserActiveSessionActivity(*UserId, GetLatestGDKSession())
```

<a id="sym-539255"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::FOnlineAsyncTaskGDKRegisterLocalUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.h, строка 15 · prototype

```
FOnlineAsyncTaskGDKRegisterLocalUser::FOnlineAsyncTaskGDKRegisterLocalUser(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FUniqueNetIdGDKRef InUserId,FGDKMultiplayerSessionHandle InGDKSession,XblMultiplayerSessionChangeTypes InSubscriptionType,const FOnRegisterLocalPlayerCompleteDelegate & InDelegate,TArray<const XblMultiplayerSessionMember * > InInitializationGroup)
```

[Разбор связанной реализации](symbols-0540.md#sym-539251)

<a id="sym-539256"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.h, строка 26 · function

```
FString FOnlineAsyncTaskGDKRegisterLocalUser::ToString() const
```

Возвращает результат TEXT с аргументами "RegisterLocalUser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("RegisterLocalUser")
```

<a id="sym-539257"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKRegisterLocalUser::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539253)

<a id="sym-539258"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.h, строка 28 · prototype

```
void FOnlineAsyncTaskGDKRegisterLocalUser::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539254)

<a id="sym-539259"></a>

## FOnlineAsyncTaskGDKRegisterLocalUser::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKRegisterLocalUser.h, строка 33 · prototype

```
bool FOnlineAsyncTaskGDKRegisterLocalUser::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0540.md#sym-539252)

Комментарий исходника

```
FOnlineAsyncTaskGDKSafeWriteSession
```

<a id="sym-539260"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::FOnlineAsyncTaskGDKResolvePrivilegeWithUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKResolvePrivilegeWithUI::FOnlineAsyncTaskGDKResolvePrivilegeWithUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser,XUserPrivilegeOptions InOptions,XUserPrivilege InPrivilege,const FOnQueryGDKResolvePrivilegeWithUICompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 8–23

```
16 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKResolvePrivilegeWithUI")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , GDKUser(InGDKUser) , Options(InOptions) , Privilege(InPrivilege)
22 Пустое тело функции.
```

<a id="sym-539261"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.cpp, строка 25 · function

```
void FOnlineAsyncTaskGDKResolvePrivilegeWithUI::Initialize()
```

AST · строки 25–35

```
27 Объявляет — HRESULT Result = XUserResolvePrivilegeWithUiAsync(GDKUser, Options, Privilege, *AsyncBlock);
29 Если (Result != S_OK)
31   Вызывает UE_LOG_ONLINE(Error, TEXT("Error calling XUserResolvePrivilegeWithUiAsync, error: (0x%0.8X)."), Result)
32   Записывает в bWasSuccessful значение false
33   Записывает в bIsComplete значение true
```

<a id="sym-539262"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.cpp, строка 37 · function

```
void FOnlineAsyncTaskGDKResolvePrivilegeWithUI::ProcessResults()
```

AST · строки 37–51

```
39 Объявляет — HRESULT Result = XUserResolvePrivilegeWithUiResult(*AsyncBlock);
40 Если (Result == S_OK)
42   Записывает в bWasSuccessful значение true
43   Записывает в bIsComplete значение true
45 Иначе
47   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("FOnlineAsyncTaskGDKResolvePrivilegeWithUI: Failed to resolve privilege with UI: error 0x%0.8X"), Result)
48   Записывает в bWasSuccessful значение false
49   Записывает в bIsComplete значение true
```

<a id="sym-539263"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.cpp, строка 53 · function

```
void FOnlineAsyncTaskGDKResolvePrivilegeWithUI::TriggerDelegates()
```

AST · строки 53–57

```
55 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKResolvePrivilegeWithUI_TriggerDelegates)
56 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-539264"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::FOnlineAsyncTaskGDKResolvePrivilegeWithUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKResolvePrivilegeWithUI::FOnlineAsyncTaskGDKResolvePrivilegeWithUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser,XUserPrivilegeOptions InOptions,XUserPrivilege InPrivilege,const FOnQueryGDKResolvePrivilegeWithUICompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539260)

<a id="sym-539265"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::~FOnlineAsyncTaskGDKResolvePrivilegeWithUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.h, строка 27 · prototype

```
FOnlineAsyncTaskGDKResolvePrivilegeWithUI::~FOnlineAsyncTaskGDKResolvePrivilegeWithUI()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539266"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.h, строка 30 · function

```
FString FOnlineAsyncTaskGDKResolvePrivilegeWithUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKResolvePrivilegeWithUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FOnlineAsyncTaskGDKResolvePrivilegeWithUI")
```

<a id="sym-539267"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKResolvePrivilegeWithUI::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539261)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539268"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKResolvePrivilegeWithUI::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539262)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539269"></a>

## FOnlineAsyncTaskGDKResolvePrivilegeWithUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKResolvePrivilegeWithUI.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKResolvePrivilegeWithUI::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539263)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539270"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 11 · function

```
FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession(FOnlineSubsystemGDK * const InGDKSubsystem,const FString & AsyncTaskName,FGDKContextHandle InGDKContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const int32 InMaxRetryCount)
```

AST · строки 11–41

```
19 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, AsyncTaskName) , SessionWriteMode(XblMultiplayerSessionWriteMode::SynchronizedUpdate) , GDKContext(InGDKContext) , SessionName(InSessionName) , GDKSession(InGDKSession) , GDKSessionReference(nullptr) , MaxRetryCount(InMaxRetryCount) , TotalRetryAttempts(0) , TotalSessionWrites(0) , TotalSessionReads(0) , bUpdatedSession(false)
31 Вызывает check(Subsystem != nullptr)
33 Вызывает check(GDKSession.IsValid())
35 Записывает в GDKSessionReference значение XblMultiplayerSessionSessionReference(GDKSession)
36 Вызывает check(GDKSessionReference != nullptr)
38 Вызывает check(GDKContext.IsValid())
39 Вызывает check(!SessionName.IsNone())
40 Вызывает check(MaxRetryCount > 0)
```

<a id="sym-539271"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 43 · function

```
FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession(FOnlineSubsystemGDK * const InGDKSubsystem,const FString & AsyncTaskName,FGDKContextHandle InGDKContext,const FName InSessionName,const int32 InMaxRetryCount)
```

AST · строки 43–66

```
50 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, AsyncTaskName) , SessionWriteMode(XblMultiplayerSessionWriteMode::SynchronizedUpdate) , GDKContext(InGDKContext) , SessionName(InSessionName) , GDKSession(nullptr) , GDKSessionReference(nullptr) , MaxRetryCount(InMaxRetryCount) , TotalRetryAttempts(0) , TotalSessionWrites(0) , TotalSessionReads(0) , bUpdatedSession(false)
62 Вызывает check(Subsystem != nullptr)
63 Вызывает check(GDKContext.IsValid())
64 Вызывает check(!SessionName.IsNone())
65 Вызывает check(MaxRetryCount > 0)
```

<a id="sym-539272"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::OnFailed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 68 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::OnFailed()
```

AST · строки 68–72

```
70 Записывает в bWasSuccessful значение false
71 Записывает в bIsComplete значение true
```

<a id="sym-539273"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Retry

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 74 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::Retry()
```

AST · строки 74–106

```
76 Если (TotalRetryAttempts >= MaxRetryCount)
78   Вызывает OnFailed()
79   Завершает вызов без значения
82 Операция — ++TotalRetryAttempts
84 Если (!GDKSession.IsValid())
86   Операция — ++TotalSessionReads
87   Вызывает RemoveAsyncBlock(AsyncBlock)
88   Записывает в AsyncBlock значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock){ ProcessGetSessionResult(); })
92   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::Retry XblMultiplayerGetSessionAsync called..."))
93   Объявляет — HRESULT Result = XblMultiplayerGetSessionAsync(GDKContext, GDKSessionReference, *AsyncBlock);
94   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::Retry XblMultiplayerGetSessionAsync returned Result: (0x%0.8X)"), Result)
96   Если (Result != S_OK)
98     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to get session from session reference."))
99     Вызывает OnFailed()
102 Иначе
104   Вызывает TryWriteSession()
```

<a id="sym-539274"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Retry::__anon3ca03a300102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 88 · function

```
FOnlineAsyncTaskGDKSafeWriteSession::Retry::__anon3ca03a300102(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 88–90

```
88 Захват лямбды — [this]
89 Вызывает ProcessGetSessionResult()
```

<a id="sym-539275"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::ProcessGetSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 108 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::ProcessGetSessionResult()
```

AST · строки 108–130

```
110 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessGetSessionResult XblMultiplayerGetSessionResult called..."))
111 Объявляет — HRESULT Result = XblMultiplayerGetSessionResult(*AsyncBlock, GDKSession.GetInitReference());
112 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessGetSessionResult XblMultiplayerGetSessionResult returned Result: (0x%0.8X)"), Result)
113 Если (Result == S_OK)
115   Вызывает TryWriteSession()
117 Иначе
119   Если (Result == HTTP_E_STATUS_NOT_FOUND)
121     Вызывает GDKSession.Clear()
122     Вызывает Retry()
124   Иначе
126     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to get session from session reference."))
127     Вызывает OnFailed()
```

<a id="sym-539276"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 133 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession()
```

AST · строки 133–169

```
135 Если (!GDKSession.IsValid())
137   Вызывает OnFailed()
138   Завершает вызов без значения
141 Записывает в bUpdatedSession значение UpdateSession(GDKSession)
142 Если (!bUpdatedSession)
145   Записывает в bWasSuccessful значение true
146   Записывает в bIsComplete значение true
147   Завершает вызов без значения
150 Операция — ++TotalSessionWrites
151 Вызывает RemoveAsyncBlock(WriteSessionAsyncBlock)
152 Записывает в WriteSessionAsyncBlock значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock){ ProcessWriteSessionResult(); })
156 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession XblMultiplayerSessionGetInfo called..."))
157 Объявляет — const XblMultiplayerSessionInfo* SessionInfo = XblMultiplayerSessionGetInfo(GDKSession);
158 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession XblMultiplayerSessionGetInfo returned"))
160 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession XblMultiplayerWriteSessionByHandleAsync called..."))
161 Объявляет — HRESULT Result = XblMultiplayerWriteSessionByHandleAsync(GDKContext, GDKSession, SessionWriteMode, SessionInfo->SearchHandleId, *WriteSessionAsyncBlock);
162 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession XblMultiplayerWriteSessionByHandleAsync returned Result: (0x%0.8X)"), Result)
164 Если (Result != S_OK)
166   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to write session."))
167   Вызывает OnFailed()
```

<a id="sym-539277"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession::__anon3ca03a300202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 152 · function

```
FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession::__anon3ca03a300202(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 152–154

```
152 Захват лямбды — [this]
153 Вызывает ProcessWriteSessionResult()
```

<a id="sym-539278"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 171 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult()
```

AST · строки 171–212

```
173 Объявляет — FGDKMultiplayerSessionHandle NewGDKSession;
174 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult XblMultiplayerWriteSessionByHandleResult called..."))
175 Объявляет — HRESULT Result = XblMultiplayerWriteSessionByHandleResult(*WriteSessionAsyncBlock, NewGDKSession.GetInitReference());
176 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult XblMultiplayerWriteSessionByHandleResult returned Result: (0x%0.8X)."), Result)
178 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult(): XblMultiplayerWriteSessionResult, Result: (0x%0.8X)."), Result)
181 Если (Result == S_OK)
183   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult XblMultiplayerSessionWriteStatus called..."))
184   Объявляет — XblWriteSessionStatus status = XblMultiplayerSessionWriteStatus(NewGDKSession);
185   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult XblMultiplayerSessionWriteStatus returned"))
186   Если (status == XblWriteSessionStatus::OutOfSync)
189     Записывает в GDKSession значение NewGDKSession
190     Вызывает Retry()
191     Завершает вызов без значения
193   Иначе
193     Если (FAILED(status))
195       Вызывает OnFailed()
196       Завершает вызов без значения
198   Записывает в GDKSession значение NewGDKSession
199   Записывает в bWasSuccessful значение true
200   Записывает в bIsComplete значение true
202 Иначе
202   Если (Result == HTTP_E_STATUS_PRECOND_FAILED)
205     Записывает в GDKSession значение NewGDKSession
206     Вызывает Retry()
208   Иначе
210     Вызывает OnFailed()
```

<a id="sym-539279"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 214 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
```

AST · строки 214–219

```
216 Вызывает Subsystem->CacheGDKSession(SessionName, GDKSession)
218 Вызывает Subsystem->GetSessionInterfaceGDK()->GetMpsdImpl()->DetermineSessionHost(SessionName, GDKSession)
```

<a id="sym-539280"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 221 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::Initialize()
```

AST · строки 221–229

```
223 Вызывает check(GDKSessionReference != nullptr)
225 Если (!bIsComplete)
227   Вызывает Retry()
```

<a id="sym-539281"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.cpp, строка 231 · function

```
void FOnlineAsyncTaskGDKSafeWriteSession::Tick()
```

AST · строки 231–241

```
233 Если (AsyncBlock)
235   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::Tick XblMultiplayerGetSessionAsync Status: (0x%0.8X)."), AsyncBlock->GetStatus())
237 Если (WriteSessionAsyncBlock)
239   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineAsyncTaskGDKSafeWriteSession::Tick XblMultiplayerWriteSessionByHandleAsync Status: (0x%0.8X)."), WriteSessionAsyncBlock->GetStatus())
```

<a id="sym-539282"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 22 · prototype

```
FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession(FOnlineSubsystemGDK * const InGDKSubsystem,const FString & AsyncTaskName,FGDKContextHandle InGDKContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const int32 InMaxRetryCount=DefaultMaxRetryCount)
```

[Разбор связанной реализации](symbols-0540.md#sym-539270)

Комментарий исходника

```
This constructor takes the GDK Session directly and is safe to call
in non-game threads.

@param InSubsystem the owning GDK online subsystem
@param InLiveContext the GDK context of the user who's updating the session
@param InSessionName the name of the session to update
@param InGDKSession the GDK session object to update
@param MaxRetryCount number of times to retry the session write
```

<a id="sym-539283"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 42 · prototype

```
FOnlineAsyncTaskGDKSafeWriteSession::FOnlineAsyncTaskGDKSafeWriteSession(FOnlineSubsystemGDK * const InGDKSubsystem,const FString & AsyncTaskName,FGDKContextHandle InLiveContext,const FName InSessionName,const int32 InMaxRetryCount)
```

[Разбор связанной реализации](symbols-0540.md#sym-539271)

Комментарий исходника

```
This constructor takes the GDK Session directly and is safe to call
in non-game threads.  It relies on overloading tasks to have populated
at least the GDK Session Reference before Initialize is called in this
base class.  In practice, this means tasks must be processed in Serial
rather than Parallel, on the async task manager.

@param InSubsystem the owning GDK online subsystem
@param InGDKContext the GDK context of the user who's updating the session
@param InSessionName the name of the session to update
@param MaxRetryCount number of times to retry the session write
```

<a id="sym-539284"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 50 · function

```
FString FOnlineAsyncTaskGDKSafeWriteSession::ToString() const
```

AST · строки 50–53

```
52 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKSafeWriteSession %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-539285"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::GetAsyncSafeWriteTaskInfoString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 55 · function

```
FString FOnlineAsyncTaskGDKSafeWriteSession::GetAsyncSafeWriteTaskInfoString() const
```

AST · строки 55–59

```
57 Возвращает FString::Printf(TEXT("SessionName=[%s] DidSessionUpdate=[%d] UpdateAttempts=[%d/%d] SessionWrites=[%d] SessionReads=[%d]"), *SessionName.ToString(), bUpdatedSession, TotalRetryAttempts, MaxRetryCount, TotalSessionWrites, TotalSessionReads)
```

<a id="sym-539286"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 61 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539279)

<a id="sym-539287"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 62 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539280)

<a id="sym-539288"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 63 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539281)

<a id="sym-539289"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::ProcessGetSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 64 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::ProcessGetSessionResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539275)

<a id="sym-539290"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 65 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::ProcessWriteSessionResult()
```

[Разбор связанной реализации](symbols-0540.md#sym-539278)

<a id="sym-539291"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::GetLatestGDKSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 69 · function

```
FGDKMultiplayerSessionHandle FOnlineAsyncTaskGDKSafeWriteSession::GetLatestGDKSession() const
```

AST · строки 69–69

```
69 Возвращает GDKSession
```

<a id="sym-539292"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::GetSessionName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 70 · function

```
FName FOnlineAsyncTaskGDKSafeWriteSession::GetSessionName() const
```

AST · строки 70–70

```
70 Возвращает SessionName
```

<a id="sym-539293"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::GetDidUpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 71 · function

```
bool FOnlineAsyncTaskGDKSafeWriteSession::GetDidUpdateSession() const
```

AST · строки 71–71

```
71 Возвращает bUpdatedSession
```

<a id="sym-539294"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 72 · function

```
FGDKContextHandle FOnlineAsyncTaskGDKSafeWriteSession::GetGDKContext() const
```

AST · строки 72–72

```
72 Возвращает GDKContext
```

<a id="sym-539295"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::GetSessionReference

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 73 · function

```
const XblMultiplayerSessionReference & FOnlineAsyncTaskGDKSafeWriteSession::GetSessionReference() const
```

Границы Ctags · строки 73–73

```
73 Возвращает *GDKSessionReference
```

<a id="sym-539296"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::OnFailed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 76 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::OnFailed()
```

[Разбор связанной реализации](symbols-0540.md#sym-539272)

Комментарий исходника

```
Called when a task has failed to mark it complete and as unsuccessful
```

<a id="sym-539297"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::Retry

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 79 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::Retry()
```

[Разбор связанной реализации](symbols-0540.md#sym-539273)

Комментарий исходника

```
Called to start our write flow
```

<a id="sym-539298"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 84 · prototype

```
void FOnlineAsyncTaskGDKSafeWriteSession::TryWriteSession()
```

[Разбор связанной реализации](symbols-0540.md#sym-539276)

Комментарий исходника

```
Called when we have a LiveSession object to write to
```

<a id="sym-539299"></a>

## FOnlineAsyncTaskGDKSafeWriteSession::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSafeWriteSession.h, строка 92 · function

```
bool FOnlineAsyncTaskGDKSafeWriteSession::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-539300"></a>

## __anon0059c9600111::SanitizeString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 15 · function

```
FString __anon0059c9600111::SanitizeString(const FString & StringToSanitize,const FString & OffensiveSubString)
```

AST · строки 15–31

```
17 Объявляет — FString SanitizedString = StringToSanitize;
18 Объявляет — int32 iSubStringIndex = StringToSanitize.Find(OffensiveSubString);
21 Если (iSubStringIndex < 0)
23   Записывает в iSubStringIndex значение 0
26 Цикл — for (int32 iCharPos = iSubStringIndex; iCharPos < SanitizedString.Len(); ++iCharPos)
28   Записывает в SanitizedString[iCharPos] значение TEXT('*')
30 Возвращает SanitizedString
```

<a id="sym-539301"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 34 · function

```
void FOnlineAsyncTaskGDKSanitizeSingleString::Initialize()
```

AST · строки 34–44

```
36 Объявляет — HRESULT Result = XblStringVerifyStringAsync(GDKContext, TCHAR_TO_UTF8(*StringToSanitize), *AsyncBlock);
38 Если (Result != S_OK)
40   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKVerifyString - Error verifying single string. Error: (0x%0.8X)."), Result)
41   Записывает в bWasSuccessful значение false
42   Записывает в bIsComplete значение true
```

<a id="sym-539302"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 46 · function

```
void FOnlineAsyncTaskGDKSanitizeSingleString::ProcessResults()
```

AST · строки 46–82

```
48 Объявляет — uint64 ResultSizeInBytes = 0;
50 Объявляет — HRESULT Result = XblStringVerifyStringResultSize(*AsyncBlock, &ResultSizeInBytes);
51 Если (Result == S_OK)
53   Объявляет — TArray<uint8> StringVerifiedBuffer;
54   Объявляет — XblVerifyStringResult* VerifyStringResult = nullptr;
56   Вызывает StringVerifiedBuffer.SetNumUninitialized(ResultSizeInBytes)
57   Объявляет — uint64 BytesRead = 0;
59   Записывает в Result значение XblStringVerifyStringResult(*AsyncBlock, ResultSizeInBytes, StringVerifiedBuffer.GetData(), &VerifyStringResult, &BytesRead)
60   Если (Result == S_OK)
62     Если (VerifyStringResult && VerifyStringResult->resultCode != XblVerifyStringResultCode::Success)
64       Записывает в SanitizedString значение SanitizeString(StringToSanitize, UTF8_TO_TCHAR(VerifyStringResult->firstOffendingSubstring))
66     Записывает в bWasSuccessful значение true
67     Записывает в bIsComplete значение true
69   Иначе
71     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKSanitizeSingleString - XblStringVerifyStringResult - Error: (0x%0.8X)."), Result)
72     Записывает в bWasSuccessful значение false
73     Записывает в bIsComplete значение true
76 Иначе
78   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKSanitizeSingleString - XblStringVerifyStringResultSize - Error: (0x%0.8X)."), Result)
79   Записывает в bWasSuccessful значение false
80   Записывает в bIsComplete значение true
```

<a id="sym-539303"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 84 · function

```
void FOnlineAsyncTaskGDKSanitizeSingleString::TriggerDelegates()
```

AST · строки 84–88

```
86 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKSanitizeSingleString_TriggerDelegates)
87 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, SanitizedString)
```

<a id="sym-539304"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 90 · function

```
void FOnlineAsyncTaskGDKSanitizeMultipleStrings::Initialize()
```

AST · строки 90–111

```
92 Объявляет — TArray<FTCHARToUTF8> StringArray;
93 Объявляет — TArray<const char*> CharPtrArray;
94 Вызывает StringArray.Reserve(StringArrayToSanitize.Num())
95 Вызывает CharPtrArray.Reserve(StringArrayToSanitize.Num())
97 Перебор — for (const FString& StringToSanitize : StringArrayToSanitize)
99   Объявляет — FTCHARToUTF8& Converter = StringArray.Emplace_GetRef(*StringToSanitize);
100   Вызывает CharPtrArray.Emplace(Converter.Get())
103 Объявляет — HRESULT Result = XblStringVerifyStringsAsync(GDKContext, const_cast<const char**>(CharPtrArray.GetData()), StringArrayToSanitize.Num(), *AsyncBlock);
105 Если (Result != S_OK)
107   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineAsyncTaskGDKSanitizeMultipleStrings - Error verifying multiple strings. Error: (0x%0.8X)."), Result)
108   Записывает в bWasSuccessful значение false
109   Записывает в bIsComplete значение true
```

<a id="sym-539305"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 113 · function

```
void FOnlineAsyncTaskGDKSanitizeMultipleStrings::ProcessResults()
```

AST · строки 113–159

```
115 Объявляет — uint64 ResultSizeInBytes = 0;
117 Объявляет — HRESULT Result = XblStringVerifyStringsResultSize(*AsyncBlock, &ResultSizeInBytes);
118 Если (Result == S_OK)
120   Объявляет — TArray<uint8> StringVerifiedBuffer;
121   Объявляет — XblVerifyStringResult* VerifyStringResult = nullptr;
123   Вызывает StringVerifiedBuffer.SetNumUninitialized(ResultSizeInBytes)
124   Объявляет — uint64 BytesRead = 0;
125   Объявляет — uint64 ResultCount = 0;
127   Записывает в Result значение XblStringVerifyStringsResult(*AsyncBlock, ResultSizeInBytes, StringVerifiedBuffer.GetData(), &VerifyStringResult, &ResultCount, &BytesRead)
128   Если (Result == S_OK)
130     Цикл — for (uint64 ResultIndex = 0; ResultIndex < ResultCount; ++ResultIndex)
132       Объявляет — XblVerifyStringResult& StringVerified = VerifyStringResult[ResultIndex];
134       Если (StringVerified.resultCode == XblVerifyStringResultCode::Success)
136         Вызывает SanitizedStringArray.Add(StringArrayToSanitize[ResultIndex])
138       Иначе
140         Вызывает SanitizedStringArray.Add(SanitizeString(StringArrayToSanitize[ResultIndex], UTF8_TO_TCHAR(StringVerified.firstOffendingSubstring)))
143     Записывает в bWasSuccessful значение true
144     Записывает в bIsComplete значение true
146   Иначе
148     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKSanitizeMultipleStrings - XblStringVerifyStringsResult - Error: (0x%0.8X)."), Result)
149     Записывает в bWasSuccessful значение false
150     Записывает в bIsComplete значение true
153 Иначе
155   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKSanitizeMultipleStrings - XblStringVerifyStringsResultSize - Error: (0x%0.8X)."), Result)
156   Записывает в bWasSuccessful значение false
157   Записывает в bIsComplete значение true
```

<a id="sym-539306"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.cpp, строка 161 · function

```
void FOnlineAsyncTaskGDKSanitizeMultipleStrings::TriggerDelegates()
```

AST · строки 161–165

```
163 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKSanitizeMultipleStrings_TriggerDelegates)
164 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, SanitizedStringArray)
```

<a id="sym-539307"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineAsyncTaskGDKSanitizeSingleStringComplete,bool,const FString &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineAsyncTaskGDKSanitizeSingleStringComplete,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539308"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::FOnlineAsyncTaskGDKSanitizeSingleString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 27 · function

```
FOnlineAsyncTaskGDKSanitizeSingleString::FOnlineAsyncTaskGDKSanitizeSingleString(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const FString & InStringToSanitize,const FOnlineAsyncTaskGDKSanitizeSingleStringComplete & InDelegate)
```

AST · строки 27–37

```
31 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKSanitizeSingleString")) , GDKContext(InGDKContext) , StringToSanitize(InStringToSanitize) , SanitizedString(InStringToSanitize) , Delegate(InDelegate)
36 Пустое тело функции.
```

<a id="sym-539309"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 38 · function

```
FString FOnlineAsyncTaskGDKSanitizeSingleString::ToString() const
```

AST · строки 38–41

```
40 Возвращает FString(TEXT("FOnlineAsyncTaskGDKSanitizeSingleString"))
```

<a id="sym-539310"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 43 · prototype

```
void FOnlineAsyncTaskGDKSanitizeSingleString::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539301)

<a id="sym-539311"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 44 · prototype

```
void FOnlineAsyncTaskGDKSanitizeSingleString::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539302)

<a id="sym-539312"></a>

## FOnlineAsyncTaskGDKSanitizeSingleString::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 45 · prototype

```
void FOnlineAsyncTaskGDKSanitizeSingleString::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539303)

<a id="sym-539313"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 61 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineAsyncTaskGDKSanitizeMultipleStringsComplete,bool,const TArray<FString> &)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineAsyncTaskGDKSanitizeMultipleStringsComplete,bool,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539314"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::FOnlineAsyncTaskGDKSanitizeMultipleStrings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 70 · function

```
FOnlineAsyncTaskGDKSanitizeMultipleStrings::FOnlineAsyncTaskGDKSanitizeMultipleStrings(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const TArray<FString> & InStringArrayToSanitize,const FOnlineAsyncTaskGDKSanitizeMultipleStringsComplete & InDelegate)
```

AST · строки 70–79

```
74 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKSanitizeMultipleStrings")) , GDKContext(InGDKContext) , StringArrayToSanitize(InStringArrayToSanitize) , Delegate(InDelegate)
78 Пустое тело функции.
```

<a id="sym-539315"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 80 · function

```
FString FOnlineAsyncTaskGDKSanitizeMultipleStrings::ToString() const
```

AST · строки 80–83

```
82 Возвращает FString(TEXT("FOnlineAsyncTaskGDKSanitizeMultipleStrings"))
```

<a id="sym-539316"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 85 · prototype

```
void FOnlineAsyncTaskGDKSanitizeMultipleStrings::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539304)

<a id="sym-539317"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 86 · prototype

```
void FOnlineAsyncTaskGDKSanitizeMultipleStrings::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539305)

<a id="sym-539318"></a>

## FOnlineAsyncTaskGDKSanitizeMultipleStrings::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSanitizeString.h, строка 87 · prototype

```
void FOnlineAsyncTaskGDKSanitizeMultipleStrings::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539306)

<a id="sym-539319"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::FOnlineAsyncTaskGDKSendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKSendSessionInviteToFriends::FOnlineAsyncTaskGDKSendSessionInviteToFriends(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,FGDKMultiplayerSessionHandle InGDKSession,const TArray<uint64> & InFriendsToInvite)
```

AST · строки 9–18

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKSendSessionInviteToFriends")) , GDKSession(InGDKSession) , FriendsToInvite(InFriendsToInvite) , GDKContext(InGDKContext)
17 Пустое тело функции.
```

<a id="sym-539320"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.cpp, строка 20 · function

```
void FOnlineAsyncTaskGDKSendSessionInviteToFriends::Initialize()
```

AST · строки 20–31

```
22 Объявляет — const XblMultiplayerSessionReference* GDKSessionReference = XblMultiplayerSessionSessionReference(GDKSession);
24 Объявляет — HRESULT Result = XblMultiplayerSendInvitesAsync(GDKContext, GDKSessionReference, FriendsToInvite.GetData(), FriendsToInvite.Num(), Subsystem->TitleId, nullptr, nullptr, *AsyncBlock);
25 Если (Result != S_OK)
27   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error starting SendSessionInvitesToFriends, error: (0x%0.8X)."), Result)
28   Записывает в bWasSuccessful значение false
29   Записывает в bIsComplete значение true
```

<a id="sym-539321"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.cpp, строка 33 · function

```
void FOnlineAsyncTaskGDKSendSessionInviteToFriends::ProcessResults()
```

AST · строки 33–50

```
35 Объявляет — TArray<XblMultiplayerInviteHandle> ResultArray;
36 Вызывает ResultArray.Reserve(FriendsToInvite.Num())
37 Объявляет — HRESULT Result = XblMultiplayerSendInvitesResult(*AsyncBlock, FriendsToInvite.Num(), ResultArray.GetData());
38 Если (Result == S_OK)
40   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("SendSessionInvitesToFriends Success"))
41   Записывает в bWasSuccessful значение true
42   Записывает в bIsComplete значение true
44 Иначе
46   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error SendSessionInvitesToFriends, error: (0x%0.8X)."), Result)
47   Записывает в bWasSuccessful значение false
48   Записывает в bIsComplete значение true
```

<a id="sym-539322"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::FOnlineAsyncTaskGDKSendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKSendSessionInviteToFriends::FOnlineAsyncTaskGDKSendSessionInviteToFriends(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,FGDKMultiplayerSessionHandle InGDKSession,const TArray<uint64> & InFriendsToInvite)
```

[Разбор связанной реализации](symbols-0540.md#sym-539319)

<a id="sym-539323"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::~FOnlineAsyncTaskGDKSendSessionInviteToFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.h, строка 21 · prototype

```
FOnlineAsyncTaskGDKSendSessionInviteToFriends::~FOnlineAsyncTaskGDKSendSessionInviteToFriends()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539324"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.h, строка 24 · function

```
FString FOnlineAsyncTaskGDKSendSessionInviteToFriends::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKSendSessionInviteToFriends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("FOnlineAsyncTaskGDKSendSessionInviteToFriends")
```

<a id="sym-539325"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKSendSessionInviteToFriends::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539320)

<a id="sym-539326"></a>

## FOnlineAsyncTaskGDKSendSessionInviteToFriends::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSendSessionInviteToFriends.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKSendSessionInviteToFriends::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539321)

<a id="sym-539327"></a>

## FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.cpp, строка 14 · function

```
FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase(class FOnlineSubsystemGDK * InGDKSubsystem,const FString & AsyncTaskName,int32 InUserIndex,FName InSessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST · строки 14–33

```
21 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, AsyncTaskName, InUserIndex) , GDKSession(nullptr) , SessionSettings(NewSessionSettings) , SessionName(InSessionName) , SessionTemplateName() , SessionMaxSeats(0) , ClientMatchmakingCapable(false) , PartyEnabledSession(true) , CustomConstantsJson(FString(TEXT("{}"))) , InitiatorUserIds(TArray<uint64>())
32 Вызывает ParseSessionSettings( &SessionSettings )
```

<a id="sym-539328"></a>

## FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.cpp, строка 40 · function

```
FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase(FOnlineAsyncTaskGDKSessionBase * PreviousTask)
```

AST · строки 40–49

```
41 Инициализирует — : FOnlineAsyncTaskGDK( PreviousTask->Subsystem, PreviousTask->AsyncTaskName, PreviousTask->UserIndex )
44 Записывает в *this значение *PreviousTask
47 Записывает в bWasSuccessful значение false
48 Записывает в bIsComplete значение false
```

<a id="sym-539329"></a>

## FOnlineAsyncTaskGDKSessionBase::~FOnlineAsyncTaskGDKSessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.cpp, строка 55 · function

```
FOnlineAsyncTaskGDKSessionBase::~FOnlineAsyncTaskGDKSessionBase()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-539330"></a>

## FOnlineAsyncTaskGDKSessionBase::ParseSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.cpp, строка 63 · function

```
void FOnlineAsyncTaskGDKSessionBase::ParseSessionSettings(FOnlineSessionSettings * InSessionSettings)
```

AST · строки 63–112

```
65 Если ( InSessionSettings )
67   Записывает в SessionMaxSeats значение InSessionSettings->NumPublicConnections
69   Объявляет — const FOnlineSessionSetting* HopperSetting = InSessionSettings->Settings.Find(SETTING_MATCHING_HOPPER);
70   Если (HopperSetting)
72     Вызывает HopperSetting->Data.GetValue(MatchHopperName)
75   Объявляет — const FOnlineSessionSetting* TimeoutSetting = InSessionSettings->Settings.Find( SETTING_MATCHING_TIMEOUT );
76   Если ( TimeoutSetting )
78     Вызывает TimeoutSetting->Data.GetValue( MatchTimeout )
81   Объявляет — const FOnlineSessionSetting* AttributesSetting = InSessionSettings->Settings.Find( SETTING_MATCHING_ATTRIBUTES );
82   Если ( AttributesSetting )
84     Вызывает AttributesSetting->Data.GetValue( MatchTicketAttributes )
87   Объявляет — const FOnlineSessionSetting* TemplateSetting = InSessionSettings->Settings.Find(SETTING_SESSION_TEMPLATE_NAME);
88   Если ( TemplateSetting )
90     Вызывает TemplateSetting->Data.GetValue( SessionTemplateName )
93   Объявляет — const FOnlineSessionSetting* CustomJsonSetting = InSessionSettings->Settings.Find( SETTING_CUSTOM );
94   Если ( CustomJsonSetting )
96     Объявляет — FString InJson;
98     Вызывает CustomJsonSetting->Data.GetValue( InJson )
100     Если ( InJson.Len() )
102       Записывает в CustomConstantsJson значение InJson
106   Объявляет — const FOnlineSessionSetting* PartyEnabledSessionSetting = InSessionSettings->Settings.Find( SETTING_PARTY_ENABLED_SESSION );
107   Если ( PartyEnabledSessionSetting )
109     Вызывает PartyEnabledSessionSetting->Data.GetValue( PartyEnabledSession )
```

<a id="sym-539331"></a>

## FOnlineAsyncTaskGDKSessionBase::ParseSearchSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.cpp, строка 118 · function

```
void FOnlineAsyncTaskGDKSessionBase::ParseSearchSettings(const FOnlineSessionSearch * InSearchSettings)
```

AST · строки 118–126

```
120 Если ( InSearchSettings )
122   Вызывает InSearchSettings->QuerySettings.Get(SETTING_MATCHING_HOPPER, MatchHopperName)
123   Вызывает InSearchSettings->QuerySettings.Get(SETTING_SESSION_TEMPLATE_NAME, SessionTemplateName)
124   Записывает в MatchTimeout значение InSearchSettings->TimeoutInSeconds
```

<a id="sym-539332"></a>

## FOnlineAsyncTaskGDKSessionBase::SettingsAreValid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.cpp, строка 132 · function

```
bool FOnlineAsyncTaskGDKSessionBase::SettingsAreValid()
```

AST · строки 132–142

```
134 Если ( MatchTimeout && SessionTemplateName.Len() && MatchHopperName.Len() )
138   Возвращает true
141 Возвращает false
```

<a id="sym-539333"></a>

## FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 19 · prototype

```
FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase(class FOnlineSubsystemGDK * GDKSubsystem,const FString & AsyncTaskName,int32 InUserIndex,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0540.md#sym-539327)

<a id="sym-539334"></a>

## FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 28 · prototype

```
FOnlineAsyncTaskGDKSessionBase::FOnlineAsyncTaskGDKSessionBase(FOnlineAsyncTaskGDKSessionBase * PreviousTask)
```

[Разбор связанной реализации](symbols-0540.md#sym-539328)

Комментарий исходника

```
. Copy constructor for new tasks based on old (e.g. Matchmaking advertisements)
```

<a id="sym-539335"></a>

## FOnlineAsyncTaskGDKSessionBase::~FOnlineAsyncTaskGDKSessionBase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 30 · prototype

```
FOnlineAsyncTaskGDKSessionBase::~FOnlineAsyncTaskGDKSessionBase()
```

[Разбор связанной реализации](symbols-0540.md#sym-539329)

<a id="sym-539336"></a>

## FOnlineAsyncTaskGDKSessionBase::SettingsAreValid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 32 · prototype

```
bool FOnlineAsyncTaskGDKSessionBase::SettingsAreValid()
```

[Разбор связанной реализации](symbols-0540.md#sym-539332)

<a id="sym-539337"></a>

## FOnlineAsyncTaskGDKSessionBase::GetSessionName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 34 · function

```
const FName & FOnlineAsyncTaskGDKSessionBase::GetSessionName()
```

Границы Ctags · строки 34–34

```
34 Возвращает SessionName
```

<a id="sym-539338"></a>

## FOnlineAsyncTaskGDKSessionBase::ParseSessionSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKSessionBase::ParseSessionSettings(FOnlineSessionSettings * InSessionSettings)
```

[Разбор связанной реализации](symbols-0540.md#sym-539330)

<a id="sym-539339"></a>

## FOnlineAsyncTaskGDKSessionBase::ParseSearchSettings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSessionBase.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKSessionBase::ParseSearchSettings(const FOnlineSessionSearch * InSearchSettings)
```

[Разбор связанной реализации](symbols-0540.md#sym-539331)

<a id="sym-539340"></a>

## FOnlineAsyncTaskGDKSetPresence::FOnlineAsyncTaskGDKSetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetPresence.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKSetPresence::FOnlineAsyncTaskGDKSetPresence(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FOnlineUserPresenceStatus & InPresenceStatus,const FString & InPresenceIdString,const FOnSetGDKPresenceCompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0539.md#sym-538588)

<a id="sym-539341"></a>

## FOnlineAsyncTaskGDKSetPresence::~FOnlineAsyncTaskGDKSetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetPresence.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKSetPresence::~FOnlineAsyncTaskGDKSetPresence()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539342"></a>

## FOnlineAsyncTaskGDKSetPresence::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetPresence.h, строка 29 · function

```
FString FOnlineAsyncTaskGDKSetPresence::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKSetPresence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("FOnlineAsyncTaskGDKSetPresence")
```

<a id="sym-539343"></a>

## FOnlineAsyncTaskGDKSetPresence::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetPresence.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKSetPresence::Initialize()
```

[Разбор связанной реализации](symbols-0539.md#sym-538589)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539344"></a>

## FOnlineAsyncTaskGDKSetPresence::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetPresence.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKSetPresence::ProcessResults()
```

[Разбор связанной реализации](symbols-0539.md#sym-538590)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539345"></a>

## FOnlineAsyncTaskGDKSetPresence::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetPresence.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKSetPresence::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0539.md#sym-538591)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539346"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::FOnlineAsyncTaskGDKSetSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.cpp, строка 10 · function

```
FOnlineAsyncTaskGDKSetSessionActivity::FOnlineAsyncTaskGDKSetSessionActivity(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,FGDKMultiplayerSessionHandle InGDKSession)
```

AST · строки 10–19

```
13 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKSetSessionActivity")) , GDKSession(InGDKSession) , GDKContext(InGDKContext)
17 Объявляет — FGDKUserHandle GDKUser;
18 Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
```

<a id="sym-539347"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.cpp, строка 21 · function

```
void FOnlineAsyncTaskGDKSetSessionActivity::Initialize()
```

AST · строки 21–33

```
23 Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Setting sessionActivity"))
24 Объявляет — const XblMultiplayerSessionReference*SessionReference = XblMultiplayerSessionSessionReference(GDKSession);
25 Объявляет — HRESULT Result = XblMultiplayerSetActivityAsync(GDKContext, SessionReference, *AsyncBlock);
26 Если (Result != S_OK)
28   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Error starting SetActivityAsync, error: (0x%0.8X)."), Result)
30   Записывает в bWasSuccessful значение false
31   Записывает в bIsComplete значение true
```

<a id="sym-539348"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.cpp, строка 35 · function

```
void FOnlineAsyncTaskGDKSetSessionActivity::ProcessResults()
```

AST · строки 35–39

```
37 Записывает в bWasSuccessful значение true
38 Записывает в bIsComplete значение true
```

<a id="sym-539349"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.cpp, строка 41 · function

```
void FOnlineAsyncTaskGDKSetSessionActivity::TriggerDelegates()
```

AST · строки 41–53

```
43 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
44 Вызывает check(SessionInt.IsValid())
45 Объявляет — const TSharedPtr<FOnlineSessionMpsdGDK>& SessionIntMpsd = SessionInt->GetMpsdImpl();
47 Вызывает SessionIntMpsd->ClearSessionActivityInProgress()
49 Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(GDKContext);
51 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKSetSessionActivity_TriggerDelegates)
52 Вызывает SessionIntMpsd->OnSetUserActiveSessionActivityComplete(*UserNetId, true)
```

<a id="sym-539350"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::FOnlineAsyncTaskGDKSetSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKSetSessionActivity::FOnlineAsyncTaskGDKSetSessionActivity(FOnlineSubsystemGDK * InGDKSubsystem,FGDKContextHandle InGDKContext,FGDKMultiplayerSessionHandle GDKSession)
```

[Разбор связанной реализации](symbols-0540.md#sym-539346)

<a id="sym-539351"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::~FOnlineAsyncTaskGDKSetSessionActivity

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.h, строка 21 · prototype

```
FOnlineAsyncTaskGDKSetSessionActivity::~FOnlineAsyncTaskGDKSetSessionActivity()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539352"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.h, строка 24 · function

```
FString FOnlineAsyncTaskGDKSetSessionActivity::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKSetSessionActivity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("FOnlineAsyncTaskGDKSetSessionActivity")
```

<a id="sym-539353"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.h, строка 26 · prototype

```
void FOnlineAsyncTaskGDKSetSessionActivity::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539347)

<a id="sym-539354"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.h, строка 27 · prototype

```
void FOnlineAsyncTaskGDKSetSessionActivity::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539348)

<a id="sym-539355"></a>

## FOnlineAsyncTaskGDKSetSessionActivity::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSetSessionActivity.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKSetSessionActivity::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539349)

<a id="sym-539356"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::FOnlineAsyncTaskGDKShowAchievementsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKShowAchievementsUI::FOnlineAsyncTaskGDKShowAchievementsUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser,const FOnQueryGDKShowAchievementsUICompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 14–25

```
20 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKShowAchievementsUI")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , GDKUser(InGDKUser)
24 Пустое тело функции.
```

<a id="sym-539357"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.cpp, строка 27 · function

```
void FOnlineAsyncTaskGDKShowAchievementsUI::Initialize()
```

AST · строки 27–41

```
29 Объявляет — HRESULT Result = XGameUiShowAchievementsAsync( *AsyncBlock, GDKUser, Subsystem->TitleId);
34 Если (Result != S_OK)
36   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Achievements UI, error: (0x%0.8X)."), Result)
38   Записывает в bWasSuccessful значение false
39   Записывает в bIsComplete значение true
```

<a id="sym-539358"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.cpp, строка 43 · function

```
void FOnlineAsyncTaskGDKShowAchievementsUI::ProcessResults()
```

AST · строки 43–58

```
45 Объявляет — HRESULT Result = XGameUiShowAchievementsResult(*AsyncBlock);
46 Если (Result == S_OK)
48   Записывает в bWasSuccessful значение true
49   Записывает в bIsComplete значение true
51 Иначе
53   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Failed to show invite UI with 0x%0.8X"), Result)
54   Записывает в bWasSuccessful значение false
55   Записывает в bIsComplete значение true
```

<a id="sym-539359"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.cpp, строка 60 · function

```
void FOnlineAsyncTaskGDKShowAchievementsUI::TriggerDelegates()
```

AST · строки 60–64

```
62 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKShowAchievementsUI_TriggerDelegates)
63 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-539360"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::FOnlineAsyncTaskGDKShowAchievementsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKShowAchievementsUI::FOnlineAsyncTaskGDKShowAchievementsUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser,const FOnQueryGDKShowAchievementsUICompleteDelegate & InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-539361"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::~FOnlineAsyncTaskGDKShowAchievementsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKShowAchievementsUI::~FOnlineAsyncTaskGDKShowAchievementsUI()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539362"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKShowAchievementsUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKShowAchievementsUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKShowAchievementsUI")
```

<a id="sym-539363"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKShowAchievementsUI::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539357)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539364"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKShowAchievementsUI::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539358)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539365"></a>

## FOnlineAsyncTaskGDKShowAchievementsUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowAchievementsUI.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKShowAchievementsUI::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539359)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539366"></a>

## FOnlineAsyncTaskGDKShowLoginUI::FOnlineAsyncTaskGDKShowLoginUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKShowLoginUI::FOnlineAsyncTaskGDKShowLoginUI(FOnlineSubsystemGDK * InGDKInterface,bool bInAllowGuestLogin,const FOnQueryGDKShowLoginUICompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 14–23

```
19 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKShowLoginUI")) , TaskCompletionDelegate(InTaskCompletionDelegate) , bAllowGuestLogin(bInAllowGuestLogin)
22 Пустое тело функции.
```

<a id="sym-539367"></a>

## FOnlineAsyncTaskGDKShowLoginUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.cpp, строка 25 · function

```
void FOnlineAsyncTaskGDKShowLoginUI::Initialize()
```

AST · строки 25–35

```
27 Объявляет — XUserAddOptions Options = bAllowGuestLogin ? XUserAddOptions::AllowGuests : XUserAddOptions::None;
28 Вызывает IGDKRuntimeModule::Get().PickUserAsync(Options, FGDKPickUserCompleteDelegate::CreateLambda([this](HRESULT hInResult, FGDKUserHandle User) { UE_CLOGF(FAILED(hInResult), LogOnline, Warning, "FOnlineAsyncTaskGDKShowLoginUI failed: 0x%0.8X", hInResult); NewUser = User; bWasSuccessful = SUCCEEDED(hInResult); hResult = hInResult; bIsComplete = true; }))
```

<a id="sym-539368"></a>

## FOnlineAsyncTaskGDKShowLoginUI::Initialize::__anon37bb903a0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.cpp, строка 28 · function

```
FOnlineAsyncTaskGDKShowLoginUI::Initialize::__anon37bb903a0102(HRESULT hInResult, FGDKUserHandle User)
```

Лямбда AST · строки 28–34

```
28 Захват лямбды — [this]
29 Вызывает UE_CLOGF(FAILED(hInResult), LogOnline, Warning, "FOnlineAsyncTaskGDKShowLoginUI failed: 0x%0.8X", hInResult)
30 Записывает в NewUser значение User
31 Записывает в bWasSuccessful значение SUCCEEDED(hInResult)
32 Записывает в hResult значение hInResult
33 Записывает в bIsComplete значение true
```

<a id="sym-539369"></a>

## FOnlineAsyncTaskGDKShowLoginUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.cpp, строка 37 · function

```
void FOnlineAsyncTaskGDKShowLoginUI::TriggerDelegates()
```

AST · строки 37–41

```
39 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKShowLoginUI_TriggerDelegates)
40 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful, hResult, NewUser)
```

<a id="sym-539370"></a>

## FOnlineAsyncTaskGDKShowLoginUI::FOnlineAsyncTaskGDKShowLoginUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKShowLoginUI::FOnlineAsyncTaskGDKShowLoginUI(FOnlineSubsystemGDK * InGDKInterface,bool bAllowGuestLogin,const FOnQueryGDKShowLoginUICompleteDelegate & InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-539371"></a>

## FOnlineAsyncTaskGDKShowLoginUI::~FOnlineAsyncTaskGDKShowLoginUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKShowLoginUI::~FOnlineAsyncTaskGDKShowLoginUI()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539372"></a>

## FOnlineAsyncTaskGDKShowLoginUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.h, строка 26 · function

```
FString FOnlineAsyncTaskGDKShowLoginUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKShowLoginUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("FOnlineAsyncTaskGDKShowLoginUI")
```

<a id="sym-539373"></a>

## FOnlineAsyncTaskGDKShowLoginUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.h, строка 29 · prototype

```
void FOnlineAsyncTaskGDKShowLoginUI::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539367)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539374"></a>

## FOnlineAsyncTaskGDKShowLoginUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowLoginUI.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKShowLoginUI::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539369)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539375"></a>

## FOnlineAsyncTaskGDKShowProfileUI::FOnlineAsyncTaskGDKShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKShowProfileUI::FOnlineAsyncTaskGDKShowProfileUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser,uint64 InTargetUser,const FOnQueryGDKShowProfileUICompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 14–27

```
21 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKShowProfileUI")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , GDKUser(InGDKUser) , TargetUser(InTargetUser)
26 Пустое тело функции.
```

<a id="sym-539376"></a>

## FOnlineAsyncTaskGDKShowProfileUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.cpp, строка 29 · function

```
void FOnlineAsyncTaskGDKShowProfileUI::Initialize()
```

AST · строки 29–39

```
31 Объявляет — HRESULT Result = XGameUiShowPlayerProfileCardAsync(*AsyncBlock, GDKUser, TargetUser);
33 Если (Result != S_OK)
35   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Profile UI, error: (0x%0.8X)."), Result)
36   Записывает в bWasSuccessful значение false
37   Записывает в bIsComplete значение true
```

<a id="sym-539377"></a>

## FOnlineAsyncTaskGDKShowProfileUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.cpp, строка 41 · function

```
void FOnlineAsyncTaskGDKShowProfileUI::ProcessResults()
```

AST · строки 41–55

```
43 Объявляет — HRESULT Result = XGameUiShowPlayerProfileCardResult(*AsyncBlock);
44 Если (Result == S_OK)
46   Записывает в bWasSuccessful значение true
47   Записывает в bIsComplete значение true
49 Иначе
51   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("FOnlineAsyncTaskGDKShowProfileUI: Failed to show profile UI with 0x%0.8X"), Result)
52   Записывает в bWasSuccessful значение false
53   Записывает в bIsComplete значение true
```

<a id="sym-539378"></a>

## FOnlineAsyncTaskGDKShowProfileUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.cpp, строка 57 · function

```
void FOnlineAsyncTaskGDKShowProfileUI::TriggerDelegates()
```

AST · строки 57–61

```
59 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKShowProfileUI_TriggerDelegates)
60 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-539379"></a>

## FOnlineAsyncTaskGDKShowProfileUI::FOnlineAsyncTaskGDKShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKShowProfileUI::FOnlineAsyncTaskGDKShowProfileUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKUserHandle InGDKUser,uint64 InTargetUser,const FOnQueryGDKShowProfileUICompleteDelegate & InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-539380"></a>

## FOnlineAsyncTaskGDKShowProfileUI::~FOnlineAsyncTaskGDKShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKShowProfileUI::~FOnlineAsyncTaskGDKShowProfileUI()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539381"></a>

## FOnlineAsyncTaskGDKShowProfileUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.h, строка 29 · function

```
FString FOnlineAsyncTaskGDKShowProfileUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKShowProfileUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("FOnlineAsyncTaskGDKShowProfileUI")
```

<a id="sym-539382"></a>

## FOnlineAsyncTaskGDKShowProfileUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKShowProfileUI::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539376)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539383"></a>

## FOnlineAsyncTaskGDKShowProfileUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKShowProfileUI::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539377)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539384"></a>

## FOnlineAsyncTaskGDKShowProfileUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowProfileUI.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKShowProfileUI::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539378)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539385"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::FOnlineAsyncTaskGDKShowSendGameInvitesUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.cpp, строка 14 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKShowSendGameInvitesUI::FOnlineAsyncTaskGDKShowSendGameInvitesUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKMultiplayerSessionHandle InGDKSession,const FOnQueryGDKShowSendGameInvitesUICompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 14–25

```
20 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKShowSendGameInvitesUI")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , GDKSession(InGDKSession)
24 Пустое тело функции.
```

<a id="sym-539386"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.cpp, строка 27 · function

```
void FOnlineAsyncTaskGDKShowSendGameInvitesUI::Initialize()
```

AST · строки 27–49

```
29 Объявляет — FGDKUserHandle RequestingUser;
30 Вызывает XblContextGetUser(GDKContext, RequestingUser.GetInitReference())
31 Объявляет — const XblMultiplayerSessionReference* GDKSessionReference = XblMultiplayerSessionSessionReference(GDKSession);
33 Объявляет — HRESULT Result = XGameUiShowSendGameInviteAsync( *AsyncBlock, RequestingUser, GDKSessionReference->Scid, GDKSessionReference->SessionTemplateName, GDKSessionReference->SessionName, nullptr, nullptr);
42 Если (Result != S_OK)
44   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Send Game Invite UI, error: (0x%0.8X)."), Result)
46   Записывает в bWasSuccessful значение false
47   Записывает в bIsComplete значение true
```

<a id="sym-539387"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.cpp, строка 51 · function

```
void FOnlineAsyncTaskGDKShowSendGameInvitesUI::ProcessResults()
```

AST · строки 51–66

```
53 Объявляет — HRESULT Result = XGameUiShowSendGameInviteResult(*AsyncBlock);
54 Если (Result == S_OK)
56   Записывает в bWasSuccessful значение true
57   Записывает в bIsComplete значение true
59 Иначе
61   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Failed to show invite UI with 0x%0.8X"), Result)
62   Записывает в bWasSuccessful значение false
63   Записывает в bIsComplete значение true
```

<a id="sym-539388"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.cpp, строка 68 · function

```
void FOnlineAsyncTaskGDKShowSendGameInvitesUI::TriggerDelegates()
```

AST · строки 68–72

```
70 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKShowSendGameInvitesUI_TriggerDelegates)
71 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-539389"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::FOnlineAsyncTaskGDKShowSendGameInvitesUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKShowSendGameInvitesUI::FOnlineAsyncTaskGDKShowSendGameInvitesUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,FGDKMultiplayerSessionHandle InGDKSession,const FOnQueryGDKShowSendGameInvitesUICompleteDelegate & InTaskCompletionDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-539390"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::~FOnlineAsyncTaskGDKShowSendGameInvitesUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKShowSendGameInvitesUI::~FOnlineAsyncTaskGDKShowSendGameInvitesUI()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539391"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKShowSendGameInvitesUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKShowSendGameInvitesUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("FOnlineAsyncTaskGDKShowSendGameInvitesUI")
```

<a id="sym-539392"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.h, строка 31 · prototype

```
void FOnlineAsyncTaskGDKShowSendGameInvitesUI::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539386)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539393"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.h, строка 33 · prototype

```
void FOnlineAsyncTaskGDKShowSendGameInvitesUI::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539387)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539394"></a>

## FOnlineAsyncTaskGDKShowSendGameInvitesUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowSendGameInvitesUI.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKShowSendGameInvitesUI::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539388)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539395"></a>

## FOnlineAsyncTaskGDKShowStoreUI::FOnlineAsyncTaskGDKShowStoreUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.cpp, строка 9 · function

```
FOnlineAsyncTaskGDKShowStoreUI::FOnlineAsyncTaskGDKShowStoreUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FShowStoreParams & InShowParams,const FOnQueryGDKShowStoreUICompleteDelegate & InTaskCompletionDelegate)
```

AST · строки 9–20

```
15 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKShowStoreUI")) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , ShowParams(InShowParams)
19 Пустое тело функции.
```

<a id="sym-539396"></a>

## FOnlineAsyncTaskGDKShowStoreUI::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.cpp, строка 22 · function

```
void FOnlineAsyncTaskGDKShowStoreUI::Tick()
```

AST · строки 22–67

```
24 Если (bTaskStarted)
26   Завершает вызов без значения
28 Записывает в bTaskStarted значение true
30 Если (ShowParams.ProductId.IsEmpty())
32   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Store UI, Browsing not supported - ProductId required for purchase."))
33   Записывает в bWasSuccessful значение false
34   Записывает в bIsComplete значение true
35   Завершает вызов без значения
38 Объявляет — FGDKUserHandle GDKUser;
39 Вызывает XblContextGetUser(GDKContext, GDKUser.GetInitReference())
41 Если (Subsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
43   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Store UI, Title/Store ID Mismatch"))
44   Записывает в bWasSuccessful значение false
45   Записывает в bIsComplete значение true
46   Завершает вызов без значения
49 Объявляет — XStoreContextHandle StoreContext = Subsystem->GetStoreGDK()->GetStoreContextHandle(GDKUser);
50 Если (!StoreContext)
52   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Store UI, failed to get store context."))
54   Записывает в bWasSuccessful значение false
55   Записывает в bIsComplete значение true
56   Завершает вызов без значения
59 Объявляет — HRESULT Result = XStoreShowPurchaseUIAsync(StoreContext, TCHAR_TO_UTF8(*ShowParams.ProductId), nullptr, nullptr, *AsyncBlock);
60 Если (Result != S_OK)
62   Вызывает UE_LOG_ONLINE(Error, TEXT("Error showing Store UI, error: (0x%0.8X)."), Result)
64   Записывает в bWasSuccessful значение false
65   Записывает в bIsComplete значение true
```

<a id="sym-539397"></a>

## FOnlineAsyncTaskGDKShowStoreUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.cpp, строка 69 · function

```
void FOnlineAsyncTaskGDKShowStoreUI::ProcessResults()
```

AST · строки 69–83

```
71 Объявляет — HRESULT Result = XStoreShowPurchaseUIResult(*AsyncBlock);
72 Если (Result == S_OK)
74   Записывает в bWasSuccessful значение true
75   Записывает в bIsComplete значение true
77 Иначе
79   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("FOnlineAsyncTaskGDKShowAchievementsUI: Failed to show store UI with 0x%0.8X"), Result)
80   Записывает в bWasSuccessful значение false
81   Записывает в bIsComplete значение true
```

<a id="sym-539398"></a>

## FOnlineAsyncTaskGDKShowStoreUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.cpp, строка 85 · function

```
void FOnlineAsyncTaskGDKShowStoreUI::TriggerDelegates()
```

AST · строки 85–89

```
87 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKShowStoreUI_TriggerDelegates)
88 Вызывает TaskCompletionDelegate.ExecuteIfBound(bWasSuccessful)
```

<a id="sym-539399"></a>

## FOnlineAsyncTaskGDKShowStoreUI::FOnlineAsyncTaskGDKShowStoreUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.h, строка 25 · prototype

```
FOnlineAsyncTaskGDKShowStoreUI::FOnlineAsyncTaskGDKShowStoreUI(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FShowStoreParams & InShowParams,const FOnQueryGDKShowStoreUICompleteDelegate & InTaskCompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539395)

<a id="sym-539400"></a>

## FOnlineAsyncTaskGDKShowStoreUI::~FOnlineAsyncTaskGDKShowStoreUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.h, строка 32 · prototype

```
FOnlineAsyncTaskGDKShowStoreUI::~FOnlineAsyncTaskGDKShowStoreUI()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539401"></a>

## FOnlineAsyncTaskGDKShowStoreUI::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.h, строка 35 · function

```
FString FOnlineAsyncTaskGDKShowStoreUI::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKShowStoreUI". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("FOnlineAsyncTaskGDKShowStoreUI")
```

<a id="sym-539402"></a>

## FOnlineAsyncTaskGDKShowStoreUI::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKShowStoreUI::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539396)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539403"></a>

## FOnlineAsyncTaskGDKShowStoreUI::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.h, строка 40 · prototype

```
void FOnlineAsyncTaskGDKShowStoreUI::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539397)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539404"></a>

## FOnlineAsyncTaskGDKShowStoreUI::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKShowStoreUI.h, строка 43 · prototype

```
void FOnlineAsyncTaskGDKShowStoreUI::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539398)

Комментарий исходника

```
Move results and trigger delegates in Game Thread
```

<a id="sym-539405"></a>

## FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.cpp, строка 20 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InUserIndex,const TUniqueNetIdMap<uint64> & InUserMapping,const FOnlineStatsQueryUserStatsComplete & InDelegate)
```

AST · строки 20–26

```
21 Инициализирует — : FOnlineAsyncTaskGDK( InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKStatsQuery"), InUserIndex) , UserMapping(InUserMapping) , GDKContext(InGDKContext) , SingleUserDelegate(InDelegate)
25 Пустое тело функции.
```

<a id="sym-539406"></a>

## FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.cpp, строка 28 · function

```
FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InUserIndex,const TUniqueNetIdMap<uint64> & InUserMapping,const TArray<FString> & InStatNames,const FOnlineStatsQueryUsersStatsComplete & InDelegate)
```

AST · строки 28–35

```
29 Инициализирует — : FOnlineAsyncTaskGDK( InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKStatsQuery"), InUserIndex ) , UserMapping(InUserMapping) , StatNames(InStatNames) , GDKContext(InGDKContext) , MultipleUsersDelegate(InDelegate)
34 Пустое тело функции.
```

<a id="sym-539407"></a>

## FOnlineAsyncTaskGDKStatsQuery::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.cpp, строка 37 · function

```
void FOnlineAsyncTaskGDKStatsQuery::Initialize()
```

AST · строки 37–82

```
39 Объявляет — bool bSuccess = false;
42 Объявляет — TArray<uint64> QueryUserIds;
43 Перебор — for( auto& UserPair : UserMapping )
45   Объявляет — uint64 User = UserPair.Value;
46   Вызывает QueryUserIds.Add(User)
50 Если (StatNames.Num() == 0)
52   Объявляет — const FOnlinePresenceGDKPtr PresencePtr = Subsystem->GetPresenceGDK();
53   Если (PresencePtr.IsValid())
55     Записывает в StatNames значение PresencePtr->GetAutoSubscribePresenceStatNames()
59 Объявляет — TArray<TArray<ANSICHAR>> StatisticNamesStore;
60 Объявляет — TArray<const ANSICHAR*> StatNamesCharPtr;
62 Перебор — for (const FString& StatName : StatNames)
65   Объявляет — TArray<ANSICHAR>& AnsiCharArray = StatisticNamesStore.AddDefaulted_GetRef();
66   Вызывает AnsiCharArray.Append(TCHAR_TO_ANSI(*StatName), StatName.Len() + 1)
69   Вызывает StatNamesCharPtr.Add(AnsiCharArray.GetData())
72 Объявляет — const ANSICHAR* Scid = nullptr;
73 Вызывает XblGetScid(&Scid)
75 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsAsync(GDKContext, QueryUserIds.GetData(), QueryUserIds.Num(), Scid, StatNamesCharPtr.GetData(), StatNamesCharPtr.Num(), *AsyncBlock);
76 Если (Result != S_OK)
78   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("FOnlineAsyncTaskLiveStatsQuery Error: (0x%0.8X)."), Result)
79   Записывает в bWasSuccessful значение false
80   Записывает в bIsComplete значение true
```

<a id="sym-539408"></a>

## FOnlineAsyncTaskGDKStatsQuery::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.cpp, строка 84 · function

```
void FOnlineAsyncTaskGDKStatsQuery::ProcessResults()
```

AST · строки 84–148

```
86 Записывает в bWasSuccessful значение false
88 Объявляет — uint64 ResultSizeInBytes = 0;
89 Объявляет — HRESULT Result = XblUserStatisticsGetMultipleUserStatisticsResultSize(*AsyncBlock, &ResultSizeInBytes);
90 Если (Result == S_OK)
92   Объявляет — TArray<uint8> ResultBuffer;
93   Вызывает ResultBuffer.SetNumUninitialized(ResultSizeInBytes)
95   Объявляет — XblUserStatisticsResult* StatisticsResultsArray{};
96   Объявляет — uint64 ResultsCount = 0;
97   Объявляет — uint64 BytesRead = 0;
100   Записывает в Result значение XblUserStatisticsGetMultipleUserStatisticsResult(*AsyncBlock, ResultSizeInBytes, ResultBuffer.GetData(), &StatisticsResultsArray, &ResultsCount, &BytesRead)
101   Если (Result == S_OK)
103     Объявляет — FOnlineStatsGDKPtr GDKStats = Subsystem->GetStatsGDK();
104     Вызывает check(GDKStats.IsValid())
106     Цикл — for (uint64 ResultsIndex = 0; ResultsIndex < ResultsCount; ++ResultsIndex)
108       Объявляет — const XblUserStatisticsResult& StatisticsResultForUser = StatisticsResultsArray[ResultsIndex];
110       Объявляет — FUniqueNetIdGDKRef UserId = FUniqueNetIdGDK::Create(StatisticsResultForUser.xboxUserId);
111       Объявляет — TSharedRef<FOnlineStatsUserStats> UserStats = MakeShared<FOnlineStatsUserStats>(UserId);
113       Если (StatisticsResultForUser.serviceConfigStatisticsCount > 0)
115         Цикл — for (uint32 i = 0; i < StatisticsResultForUser.serviceConfigStatisticsCount; ++i)
117           Объявляет — const XblServiceConfigurationStatistic& ServiceConfigStat = StatisticsResultForUser.serviceConfigStatistics[i];
119           Если (ServiceConfigStat.statisticsCount > 0)
121             Цикл — for (uint32 j = 0; j < ServiceConfigStat.statisticsCount; ++j)
123               Объявляет — const XblStatistic& Stat = ServiceConfigStat.statistics[j];
124               Объявляет — FString StatNameStr(UTF8_TO_TCHAR(Stat.statisticName));
125               Объявляет — FOnlineStatValue& StatToUpdate = UserStats->Stats.Add(StatNameStr);
126               Вызывает GDKStats->CopyStatValue(StatToUpdate, Stat.value, Stat.statisticType)
132       Вызывает UserStatsResult.Emplace(UserStats)
134     Записывает в bWasSuccessful значение true
135     Записывает в bIsComplete значение true
137   Иначе
139     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("FOnlineAsyncTaskLiveStatsQuery - XblUserStatisticsGetMultipleUserStatisticsResult - Error: (0x%0.8X)."), Result)
140     Записывает в bIsComplete значение true
143 Иначе
145   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("FOnlineAsyncTaskLiveStatsQuery - XblUserStatisticsGetMultipleUserStatisticsResultSize - Error: (0x%0.8X)."), Result)
146   Записывает в bIsComplete значение true
```

<a id="sym-539409"></a>

## FOnlineAsyncTaskGDKStatsQuery::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.cpp, строка 150 · function

```
void FOnlineAsyncTaskGDKStatsQuery::TriggerDelegates()
```

AST · строки 150–176

```
152 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKStatsQuery_TriggerDelegates)
153 Если (bWasSuccessful)
156   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKStatsQuery_TriggerDelegates_Success_Multiple)
157   Вызывает MultipleUsersDelegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), UserStatsResult)
159   Если ( UserStatsResult.Num() <= 1 )
161     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKStatsQuery_TriggerDelegates_Success_Single)
162     Вызывает SingleUserDelegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), UserStatsResult[0])
165 Иначе
168   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKStatsQuery_TriggerDelegates_Failure_Multiple)
169   Вызывает MultipleUsersDelegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidParams), UserStatsResult)
172   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKStatsQuery_TriggerDelegates_Failure_Single)
173   Вызывает SingleUserDelegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidParams), nullptr)
```

<a id="sym-539410"></a>

## FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InUserIndex,const TUniqueNetIdMap<uint64> & InUserMapping,const FOnlineStatsQueryUserStatsComplete & InDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-539411"></a>

## FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.h, строка 19 · prototype

```
FOnlineAsyncTaskGDKStatsQuery::FOnlineAsyncTaskGDKStatsQuery(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InGDKContext,const int32 InUserIndex,const TUniqueNetIdMap<uint64> & InUserMapping,const TArray<FString> & InStatNames,const FOnlineStatsQueryUsersStatsComplete & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539406)

<a id="sym-539412"></a>

## FOnlineAsyncTaskGDKStatsQuery::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.h, строка 20 · function

```
FString FOnlineAsyncTaskGDKStatsQuery::ToString() const
```

Возвращает результат TEXT с аргументами "QueryStats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("QueryStats")
```

<a id="sym-539413"></a>

## FOnlineAsyncTaskGDKStatsQuery::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.h, строка 21 · prototype

```
void FOnlineAsyncTaskGDKStatsQuery::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539407)

<a id="sym-539414"></a>

## FOnlineAsyncTaskGDKStatsQuery::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.h, строка 22 · prototype

```
void FOnlineAsyncTaskGDKStatsQuery::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539409)

<a id="sym-539415"></a>

## FOnlineAsyncTaskGDKStatsQuery::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsQuery.h, строка 23 · prototype

```
void FOnlineAsyncTaskGDKStatsQuery::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539408)

<a id="sym-539416"></a>

## FOnlineAsyncTaskGDKStatsUpdate::FOnlineAsyncTaskGDKStatsUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.cpp, строка 18 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKStatsUpdate::FOnlineAsyncTaskGDKStatsUpdate(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InUserContext,const TArray<FOnlineStatsUserUpdatedStats> & InUpdatedUserStats,const FOnlineStatsUpdateStatsComplete & InDelegate,const TMap<FUniqueNetIdGDKRef,uint64> & InGDKUserMapping)
```

AST · строки 18–25

```
19 Инициализирует — : FOnlineAsyncTaskGDK(InGDKSubsystem, TEXT("FOnlineAsyncTaskGDKStatsUpdate")) , GDKContext(InUserContext) , UpdatedUserStats(InUpdatedUserStats) , GDKUserMapping(InGDKUserMapping) , Delegate(InDelegate)
24 Пустое тело функции.
```

<a id="sym-539417"></a>

## FOnlineAsyncTaskGDKStatsUpdate::UpdateAllUserStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.cpp, строка 27 · function

```
HRESULT FOnlineAsyncTaskGDKStatsUpdate::UpdateAllUserStats(FUniqueNetIdGDKRef GDKId)
```

AST · строки 27–136

```
29 Объявляет — TArray<TArray<ANSICHAR>> CharBuffers;
30 Объявляет — TArray<XblTitleManagedStatistic> StatisticArray;
31 Объявляет — FOnlineStatsGDKPtr GDKStats = Subsystem->GetStatsGDK();
32 Объявляет — uint64 User = GDKUserMapping.FindChecked(GDKId);
35 Объявляет — TSharedPtr<const FOnlineStatsUserStats> UserStats = GDKStats->GetStats(GDKId);
36 Если (UserStats.IsValid())
38   Перебор — for (TPair<FString, FVariantData> CurrentStat : UserStats->Stats)
40     Объявляет — XblTitleManagedStatistic& CurrentStatistic = StatisticArray.AddZeroed_GetRef();
44     Объявляет — const FTCHARToUTF8 StatName(*CurrentStat.Key);
45     Объявляет — int32 StatNameSize = FCStringAnsi::Strlen(StatName.Get()) + 1;
46     Объявляет — char* StatNameCharPtr = (char*)FMemory::Malloc(StatNameSize);
47     Вызывает FCStringAnsi::Strncpy(StatNameCharPtr, StatName.Get(), StatNameSize)
49     Записывает в CurrentStatistic.statisticName значение StatNameCharPtr
51     Выбор ветви — switch (CurrentStat.Value.GetType())
53       Ветка EOnlineKeyValuePairDataType::Type::Int32
55         Объявляет — int32 TmpValue = 0;
56         Вызывает CurrentStat.Value.GetValue(TmpValue)
57         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
58         Записывает в CurrentStatistic.numberValue значение TmpValue
59         Записывает в CurrentStatistic.stringValue значение ""
60         Выходит из ближайшего цикла или switch — break;
62       Ветка EOnlineKeyValuePairDataType::Type::Int64
64         Объявляет — int64 TmpValue = 0;
65         Вызывает CurrentStat.Value.GetValue(TmpValue)
66         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
67         Записывает в CurrentStatistic.numberValue значение TmpValue
68         Записывает в CurrentStatistic.stringValue значение ""
69         Выходит из ближайшего цикла или switch — break;
71       Ветка EOnlineKeyValuePairDataType::Type::Double
73         Объявляет — double TmpValue = 0.0f;
74         Вызывает CurrentStat.Value.GetValue(TmpValue)
75         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
76         Записывает в CurrentStatistic.numberValue значение TmpValue
77         Записывает в CurrentStatistic.stringValue значение ""
78         Выходит из ближайшего цикла или switch — break;
80       Ветка EOnlineKeyValuePairDataType::Type::Float
82         Объявляет — float TmpValue = 0.0f;
83         Вызывает CurrentStat.Value.GetValue(TmpValue)
84         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
85         Записывает в CurrentStatistic.numberValue значение TmpValue
86         Записывает в CurrentStatistic.stringValue значение ""
87         Выходит из ближайшего цикла или switch — break;
89       Ветка EOnlineKeyValuePairDataType::Type::UInt32
91         Объявляет — uint32 TmpValue = 0;
92         Вызывает CurrentStat.Value.GetValue(TmpValue)
93         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
94         Записывает в CurrentStatistic.numberValue значение TmpValue
95         Записывает в CurrentStatistic.stringValue значение ""
96         Выходит из ближайшего цикла или switch — break;
98       Ветка EOnlineKeyValuePairDataType::Type::UInt64
100         Объявляет — uint64 TmpValue = 0;
101         Вызывает CurrentStat.Value.GetValue(TmpValue)
102         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::Number
103         Записывает в CurrentStatistic.numberValue значение TmpValue
104         Записывает в CurrentStatistic.stringValue значение ""
105         Выходит из ближайшего цикла или switch — break;
107       Ветка EOnlineKeyValuePairDataType::Type::Blob
108       Ветка EOnlineKeyValuePairDataType::Type::Bool
109       Ветка EOnlineKeyValuePairDataType::Type::String
110       Ветка EOnlineKeyValuePairDataType::Type::Json
111       Ветка EOnlineKeyValuePairDataType::Type::Empty
113         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::String
114         Записывает в CurrentStatistic.numberValue значение 0
115         Объявляет — TArray<ANSICHAR>& CharBuffer = CharBuffers.AddDefaulted_GetRef();
116         Объявляет — const auto ConvertedStatName = TStringConversion<FTCHARToUTF8_Convert>(*CurrentStat.Value.ToString());
117         Вызывает CharBuffer.Append(ConvertedStatName.Get(), FCStringAnsi::Strlen(ConvertedStatName.Get()))
118         Записывает в CurrentStatistic.stringValue значение CharBuffer.GetData()
119         Выходит из ближайшего цикла или switch — break;
122       Ветка default
124         Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Encountered Unknown StatType %d"), CurrentStat.Value.GetType())
125         Записывает в CurrentStatistic.statisticType значение XblTitleManagedStatType::String
126         Записывает в CurrentStatistic.numberValue значение 0
127         Записывает в CurrentStatistic.stringValue значение ""
128         Выходит из ближайшего цикла или switch — break;
135 Возвращает XblTitleManagedStatsWriteAsync(GDKContext, User, StatisticArray.GetData(), StatisticArray.Num(), *AsyncBlock)
```

<a id="sym-539418"></a>

## FOnlineAsyncTaskGDKStatsUpdate::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.cpp, строка 138 · function

```
void FOnlineAsyncTaskGDKStatsUpdate::Initialize()
```

AST · строки 138–193

```
140 Объявляет — FOnlineStatsGDKPtr GDKStats = Subsystem->GetStatsGDK();
141 Вызывает check(GDKStats.IsValid())
144 Объявляет — bool bSuccess = true;
146 Перебор — for (const FOnlineStatsUserUpdatedStats& UpdatedUserStat : UpdatedUserStats)
148   Объявляет — FUniqueNetIdGDKRef GDKId = FUniqueNetIdGDK::Cast(*UpdatedUserStat.Account);
150   Если (GDKId->IsValid())
152     Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
154     Объявляет — uint64 User = GDKUserMapping.FindChecked(GDKId);
155     Объявляет — FGDKUserHandle UserHandle;
156     Вызывает XUserFindUserById(User, UserHandle.GetInitReference())
158     Перебор — for (const TPair<FString, FOnlineStatUpdate>& UpdatePair : UpdatedUserStat.Stats)
160       Объявляет — const bool bStatUpdateSuccess = GDKStats->ApplyStatUpdate(GDKId, UpdatePair.Key, UpdatePair.Value);
162       Если (!bStatUpdateSuccess)
164         Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("Stat update not possible for stat %s"), *UpdatePair.Key)
167       Обновляет bSuccess операцией &= с bStatUpdateSuccess
170     Если (bSuccess)
172       Объявляет — HRESULT Result = UpdateAllUserStats(GDKId);
173       Если (Result != S_OK)
175         Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("FOnlineAsyncTaskGDKStatsUpdate - XblTitleManagedStatsWriteAsync - Error: (0x%0.8X)."), Result)
177         Записывает в bSuccess значение false
181   Иначе
183     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("%s is not a local valid user"), *UpdatedUserStat.Account->ToDebugString())
184     Обновляет bSuccess операцией &= с false
188 Записывает в bWasSuccessful значение bSuccess
189 Если (!bSuccess)
191   Записывает в bIsComplete значение true
```

<a id="sym-539419"></a>

## FOnlineAsyncTaskGDKStatsUpdate::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.cpp, строка 195 · function

```
void FOnlineAsyncTaskGDKStatsUpdate::ProcessResults()
```

Выполняет присваивание bIsComplete из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bIsComplete значение true
```

<a id="sym-539420"></a>

## FOnlineAsyncTaskGDKStatsUpdate::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.cpp, строка 200 · function

```
void FOnlineAsyncTaskGDKStatsUpdate::TriggerDelegates()
```

AST · строки 200–204

```
202 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKStatsUpdate_TriggerDelegates)
203 Вызывает Delegate.ExecuteIfBound(bWasSuccessful ? FOnlineError::Success() : ONLINE_ERROR(EOnlineErrorResult::InvalidParams))
```

<a id="sym-539421"></a>

## FOnlineAsyncTaskGDKStatsUpdate::FOnlineAsyncTaskGDKStatsUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.h, строка 17 · prototype

```
FOnlineAsyncTaskGDKStatsUpdate::FOnlineAsyncTaskGDKStatsUpdate(FOnlineSubsystemGDK * const InGDKSubsystem,FGDKContextHandle InUserContext,const TArray<FOnlineStatsUserUpdatedStats> & InUpdatedUserStats,const FOnlineStatsUpdateStatsComplete & InDelegate,const TMap<FUniqueNetIdGDKRef,uint64> & InGDKUserMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-539422"></a>

## FOnlineAsyncTaskGDKStatsUpdate::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.h, строка 19 · function

```
FString FOnlineAsyncTaskGDKStatsUpdate::ToString() const
```

Возвращает результат TEXT с аргументами "UpdateStats". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает TEXT("UpdateStats")
```

<a id="sym-539423"></a>

## FOnlineAsyncTaskGDKStatsUpdate::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.h, строка 21 · prototype

```
void FOnlineAsyncTaskGDKStatsUpdate::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539418)

<a id="sym-539424"></a>

## FOnlineAsyncTaskGDKStatsUpdate::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.h, строка 22 · prototype

```
void FOnlineAsyncTaskGDKStatsUpdate::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539419)

<a id="sym-539425"></a>

## FOnlineAsyncTaskGDKStatsUpdate::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.h, строка 23 · prototype

```
void FOnlineAsyncTaskGDKStatsUpdate::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539420)

<a id="sym-539426"></a>

## FOnlineAsyncTaskGDKStatsUpdate::UpdateAllUserStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKStatsUpdate.h, строка 26 · prototype

```
HRESULT FOnlineAsyncTaskGDKStatsUpdate::UpdateAllUserStats(FUniqueNetIdGDKRef GDKId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539417)

<a id="sym-539427"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::FOnlineAsyncTaskGDKSubmitMatchTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 20 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKSubmitMatchTicket::FOnlineAsyncTaskGDKSubmitMatchTicket(FOnlineSubsystemGDK * InSubsystem,uint64 InSearchingUser,FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const FString & InHopperName,const FString & InTicketAttributes,uint64 InTicketTimeout,XblPreserveSessionMode InTicketPreservation,bool InCancelExistingTicket)
```

AST · строки 20–52

```
31 Инициализирует — : FOnlineAsyncTaskGDK(InSubsystem, TEXT("FOnlineAsyncTaskGDKSubmitMatchTicket"), 0) , SearchingUser(InSearchingUser) , SessionName(InSessionName) , MatchGDKSession(InGDKSession) , HopperName(InHopperName) , TicketAttributes(InTicketAttributes) , TicketTimeout(InTicketTimeout) , TicketPreservation(InTicketPreservation) , CancelExistingTicket(InCancelExistingTicket)
42 Если (CancelExistingTicket)
44   Объявляет — FOnlineMatchTicketInfoPtr CurrentTicket;
45   Вызывает Subsystem->GetMatchmakingInterfaceGDK()->GetMatchmakingTicket(SessionName, CurrentTicket)
47   Если (CurrentTicket.IsValid())
49     Записывает в TicketIdToCancel значение CurrentTicket->TicketId
```

<a id="sym-539428"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 54 · function

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::Initialize()
```

AST · строки 54–81

```
56 Если (CancelExistingTicket)
58   Объявляет — FGDKContextHandle Context = Subsystem->GetGDKContext(SearchingUser);
60   Объявляет — const ANSICHAR* Scid = nullptr;
61   Вызывает XblGetScid(&Scid)
63   Вызывает RemoveAsyncBlock(AsyncBlock)
64   Записывает в AsyncBlock значение CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock){ UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskLiveSubmitMatchTicket: successfully deleted ticket %s."), *TicketIdToCancel); CreateMatchmakingTicket(); })
69   Объявляет — HRESULT Result = XblMatchmakingDeleteMatchTicketAsync(Context, Scid, TCHAR_TO_UTF8(*HopperName), TCHAR_TO_UTF8(*TicketIdToCancel), *AsyncBlock);
70   Если (Result != S_OK)
72     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineAsyncTaskGDKSubmitMatchTicket: failed to cancel existing ticket."))
73     Записывает в bWasSuccessful значение false
74     Записывает в bIsComplete значение true
77 Иначе
79   Вызывает CreateMatchmakingTicket()
```

<a id="sym-539429"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::Initialize::__anon094315470102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 64 · function

```
FOnlineAsyncTaskGDKSubmitMatchTicket::Initialize::__anon094315470102(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 64–67

```
64 Захват лямбды — [this]
65 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineAsyncTaskLiveSubmitMatchTicket: successfully deleted ticket %s."), *TicketIdToCancel)
66 Вызывает CreateMatchmakingTicket()
```

<a id="sym-539430"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::CreateMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 83 · function

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::CreateMatchmakingTicket()
```

AST · строки 83–101

```
85 Объявляет — FGDKContextHandle GDKContext = Subsystem->GetGDKContext(SearchingUser);
87 Вызывает RemoveAsyncBlock(AsyncBlock)
88 Записывает в AsyncBlock значение CreateAsyncBlock()
90 Объявляет — const ANSICHAR* Scid = nullptr;
91 Вызывает XblGetScid(&Scid)
92 Вызывает UE_LOG_ONLINE(Log, TEXT("CreateMatchTicketAsync attempt to create ticket"))
93 Объявляет — const XblMultiplayerSessionReference* MatchSessionRef = XblMultiplayerSessionSessionReference(MatchGDKSession);
94 Объявляет — HRESULT Result = XblMatchmakingCreateMatchTicketAsync(GDKContext, *MatchSessionRef, Scid, TCHAR_TO_UTF8(*HopperName), TicketTimeout, TicketPreservation, TCHAR_TO_UTF8(*TicketAttributes), *AsyncBlock);
95 Если (Result != S_OK)
97   Вызывает UE_LOG_ONLINE(Error, TEXT("CreateMatchTicketAsync failed with 0x%0.8X"), Result)
98   Записывает в bWasSuccessful значение false
99   Записывает в bIsComplete значение true
```

<a id="sym-539431"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 103 · function

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::ProcessResults()
```

AST · строки 103–121

```
105 Объявляет — XblCreateMatchTicketResponse CreateTicketResponse;
106 Объявляет — HRESULT Result = XblMatchmakingCreateMatchTicketResult(*AsyncBlock, &CreateTicketResponse);
107 Если (Result == S_OK)
109   Записывает в bWasSuccessful значение true
110   Записывает в ResultTicketId значение UTF8_TO_TCHAR(CreateTicketResponse.matchTicketId)
111   Записывает в ResultWaitTime значение ((float)CreateTicketResponse.estimatedWaitTime) / 10000000.0
112   Вызывает UE_LOG_ONLINE(Log, TEXT("Matchmaking ticket created... (%s)"), *ResultTicketId)
114 Иначе
116   Вызывает UE_LOG_ONLINE(Error, TEXT("CreateMatchTicketAsync failed with 0x%0.8X"), Result)
117   Записывает в bWasSuccessful значение false
120 Записывает в bIsComplete значение true
```

<a id="sym-539432"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 123 · function

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::Finalize()
```

AST · строки 123–172

```
126 Объявляет — FOnlineMatchTicketInfoPtr Ticket;
129 Вызывает Subsystem->GetMatchmakingInterfaceGDK()->GetMatchmakingTicket(SessionName, Ticket)
132 Объявляет — FGDKContextHandle UserContext = Subsystem->GetGDKContext(SearchingUser);
135 Если (Ticket.IsValid() == false || Ticket->MatchmakingState == EOnlineGDKMatchmakingState::UserCancelled)
137   Записывает в bWasSuccessful значение false
141   Объявляет — FOnlineAsyncTaskGDKCancelMatchmaking* CancelMatchTask = new FOnlineAsyncTaskGDKCancelMatchmaking( Subsystem, UserContext, SessionName, Ticket);
146   Вызывает Subsystem->QueueAsyncTask(CancelMatchTask)
147   Завершает вызов без значения
150 Если (!bWasSuccessful)
152   Вызывает Subsystem->GetMatchmakingInterfaceGDK()->RemoveMatchmakingTicket(SessionName)
153   Завершает вызов без значения
157 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
158 Если (SessionInt.IsValid() && UserContext)
160   Объявляет — uint64 UserId;
161   Если (XblContextGetXboxUserId(UserContext, &UserId) == S_OK)
163     Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(UserId);
164     Вызывает SessionInt->GetMpsdImpl()->SetUserActiveSessionActivity(*UserNetId, MatchGDKSession)
168 Записывает в Ticket->HopperName значение HopperName
169 Записывает в Ticket->TicketId значение ResultTicketId
170 Записывает в Ticket->EstimatedWaitTimeInSeconds значение ResultWaitTime
171 Записывает в Ticket->MatchmakingState значение EOnlineGDKMatchmakingState::WaitingForGameSession
```

<a id="sym-539433"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.cpp, строка 174 · function

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::TriggerDelegates()
```

AST · строки 174–187

```
176 Если (!bWasSuccessful)
181   Объявляет — auto MatchmakingInterface = Subsystem->GetMatchmakingInterfaceGDK();
182   Вызывает check(MatchmakingInterface.IsValid())
184   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKSubmitMatchTicket_TriggerDelegates)
185   Вызывает MatchmakingInterface->TriggerOnMatchmakingCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-539434"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::FOnlineAsyncTaskGDKSubmitMatchTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 21 · prototype

```
FOnlineAsyncTaskGDKSubmitMatchTicket::FOnlineAsyncTaskGDKSubmitMatchTicket(FOnlineSubsystemGDK * InSubsystem,uint64 InSearchingUser,FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const FString & InHopperName,const FString & InTicketAttributes,uint64 InTicketTimeout,XblPreserveSessionMode InTicketPreservation,bool InCancelExistingTicket)
```

Реализация для этой записи пока не установлена.

<a id="sym-539435"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539428)

<a id="sym-539436"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 34 · function

```
FString FOnlineAsyncTaskGDKSubmitMatchTicket::ToString() const
```

Возвращает результат TEXT с аргументами "SubmitMatchTicket". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает TEXT("SubmitMatchTicket")
```

<a id="sym-539437"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539432)

<a id="sym-539438"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 36 · prototype

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539433)

<a id="sym-539439"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 37 · prototype

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::ProcessResults()
```

[Разбор связанной реализации](symbols-0540.md#sym-539431)

<a id="sym-539440"></a>

## FOnlineAsyncTaskGDKSubmitMatchTicket::CreateMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKSubmitMatchTicket.h, строка 39 · prototype

```
void FOnlineAsyncTaskGDKSubmitMatchTicket::CreateMatchmakingTicket()
```

[Разбор связанной реализации](symbols-0540.md#sym-539430)

<a id="sym-539441"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::FOnlineAsyncTaskGDKUnregisterLocalUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.cpp, строка 8 · function

```
FOnlineAsyncTaskGDKUnregisterLocalUser::FOnlineAsyncTaskGDKUnregisterLocalUser(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const FUniqueNetIdGDKRef & InUserId,const FOnUnregisterLocalPlayerCompleteDelegate & InDelegate)
```

AST · строки 8–20

```
16 Инициализирует — : FOnlineAsyncTaskGDKSafeWriteSession(InSubsystem, TEXT("FOnlineAsyncTaskGDKUnregisterLocalUser"), InContext, InSessionName, InGDKSession) , UserId(InUserId) , Delegate(InDelegate)
19 Пустое тело функции.
```

<a id="sym-539442"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.cpp, строка 22 · function

```
bool FOnlineAsyncTaskGDKUnregisterLocalUser::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

AST · строки 22–26

```
24 Вызывает XblMultiplayerSessionLeave(Session)
25 Возвращает true
```

<a id="sym-539443"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.cpp, строка 28 · function

```
void FOnlineAsyncTaskGDKUnregisterLocalUser::TriggerDelegates()
```

AST · строки 28–32

```
30 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKUnregisterLocalUser_TriggerDelegates)
31 Вызывает Delegate.ExecuteIfBound(*UserId, bWasSuccessful)
```

<a id="sym-539444"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::FOnlineAsyncTaskGDKUnregisterLocalUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.h, строка 15 · prototype

```
FOnlineAsyncTaskGDKUnregisterLocalUser::FOnlineAsyncTaskGDKUnregisterLocalUser(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const FUniqueNetIdGDKRef & InUserId,const FOnUnregisterLocalPlayerCompleteDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539441)

<a id="sym-539445"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.h, строка 24 · function

```
FString FOnlineAsyncTaskGDKUnregisterLocalUser::ToString() const
```

AST · строки 24–24

```
24 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKUnregisterLocalUser %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-539446"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.h, строка 25 · prototype

```
void FOnlineAsyncTaskGDKUnregisterLocalUser::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539443)

<a id="sym-539447"></a>

## FOnlineAsyncTaskGDKUnregisterLocalUser::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUnregisterLocalUser.h, строка 30 · prototype

```
bool FOnlineAsyncTaskGDKUnregisterLocalUser::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0540.md#sym-539442)

Комментарий исходника

```
FOnlineAsyncTaskGDKSafeWriteSession
```

<a id="sym-539448"></a>

## FOnlineAsyncTaskGDKUpdateSession::FOnlineAsyncTaskGDKUpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.cpp, строка 13 · function

```
FOnlineAsyncTaskGDKUpdateSession::FOnlineAsyncTaskGDKUpdateSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,const FOnlineSessionSettings & InUpdatedSessionSettings,const int32 InMaxRetryCount)
```

AST · строки 13–23

```
20 Инициализирует — : FOnlineAsyncTaskGDKSafeWriteSession(InSubsystem, TEXT("FOnlineAsyncTaskGDKUpdateSession"), InContext, InSessionName, InMaxRetryCount) , UpdatedSessionSettings(InUpdatedSessionSettings)
22 Пустое тело функции.
```

<a id="sym-539449"></a>

## FOnlineAsyncTaskGDKUpdateSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.cpp, строка 25 · function

```
void FOnlineAsyncTaskGDKUpdateSession::Initialize()
```

AST · строки 25–59

```
27 Вызывает check(IsInGameThread())
29 Объявляет — FOnlineSessionGDKPtr SessionInt = Subsystem->GetSessionInterfaceGDK();
30 Вызывает check(SessionInt.IsValid())
33 Объявляет — FNamedOnlineSessionPtr NamedSession = SessionInt->GetNamedSessionPtr(GetSessionName());
34 Если (NamedSession.IsValid())
36   Объявляет — TSharedPtr<FOnlineSessionInfoMpsdGDK> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo);
37   Если (SessionInfo.IsValid())
39     Если (FGDKMultiplayerSessionHandle LocalGDKSession = SessionInfo->GetGDKMultiplayerSession())
41       Записывает в GDKSession значение LocalGDKSession
42       Записывает в GDKSessionReference значение XblMultiplayerSessionSessionReference(LocalGDKSession)
44     Иначе
44       Если (const XblMultiplayerSessionReference* LocalGDKSessionReference = SessionInfo->GetGDKMultiplayerSessionRef())
46         Записывает в GDKSessionReference значение LocalGDKSessionReference
51 Если (GDKSessionReference)
53   Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Initialize()
55 Иначе
57   Вызывает OnFailed()
```

<a id="sym-539450"></a>

## FOnlineAsyncTaskGDKUpdateSession::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.cpp, строка 61 · function

```
bool FOnlineAsyncTaskGDKUpdateSession::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

AST · строки 61–69

```
63 Объявляет — const bool SessionSettingsChanged = FOnlineSessionMpsdGDK::WriteSettingsToGDKJson(UpdatedSessionSettings, Session, FGDKUserHandle(), Subsystem);
67 Вызывает UE_CLOG_ONLINE_SESSION(!SessionSettingsChanged, Log, TEXT("Found no settings to update for session %s"), *GetSessionName().ToString())
68 Возвращает SessionSettingsChanged
```

<a id="sym-539451"></a>

## FOnlineAsyncTaskGDKUpdateSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.cpp, строка 71 · function

```
void FOnlineAsyncTaskGDKUpdateSession::Finalize()
```

AST · строки 71–93

```
73 Вызывает FOnlineAsyncTaskGDKSafeWriteSession::Finalize()
76 Объявляет — FOnlineSessionGDKPtr SessionInterface = Subsystem->GetSessionInterfaceGDK();
77 Если (SessionInterface.IsValid())
79   Если (GDKContext)
81     Объявляет — uint64 UserId;
83     Если (XblContextGetXboxUserId(GDKContext, &UserId) == S_OK)
85       Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(UserId);
86       Объявляет — const bool bShouldBeInActiveSession = FOnlineSessionMpsdGDK::AreInvitesAndJoinViaPresenceAllowed(UpdatedSessionSettings);
88       Объявляет — const FGDKMultiplayerSessionHandle GDKSessionHandle = bShouldBeInActiveSession ? GDKSession : FGDKMultiplayerSessionHandle();
89       Вызывает SessionInterface->GetMpsdImpl()->SetUserActiveSessionActivity(*UserNetId, GDKSessionHandle)
```

<a id="sym-539452"></a>

## FOnlineAsyncTaskGDKUpdateSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.cpp, строка 95 · function

```
void FOnlineAsyncTaskGDKUpdateSession::TriggerDelegates()
```

AST · строки 95–103

```
97 Объявляет — IOnlineSessionPtr SessionInterface = Subsystem->GetSessionInterface();
98 Если (SessionInterface.IsValid())
100   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKUpdateSession_TriggerDelegates)
101   Вызывает SessionInterface->TriggerOnUpdateSessionCompleteDelegates(GetSessionName(), WasSuccessful())
```

<a id="sym-539453"></a>

## FOnlineAsyncTaskGDKUpdateSession::FOnlineAsyncTaskGDKUpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.h, строка 23 · prototype

```
FOnlineAsyncTaskGDKUpdateSession::FOnlineAsyncTaskGDKUpdateSession(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,const FOnlineSessionSettings & InUpdatedSessionSettings,const int32 InMaxRetryCount)
```

[Разбор связанной реализации](symbols-0540.md#sym-539448)

Комментарий исходника

```
This constructor takes the Live SessionReference directly and is safe to call
in non-game threads.

@param InSubsystem the owning GDK online subsystem
@param InContext the GDK context of the user who's updating the session
@param InSessionName the name of the session to update
@param InUpdatedSessionSettings the session settings to write to the session object
@param InMaxRetryCount Maximum number of times to retry the session write
```

<a id="sym-539454"></a>

## FOnlineAsyncTaskGDKUpdateSession::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.h, строка 31 · function

```
FString FOnlineAsyncTaskGDKUpdateSession::ToString() const
```

AST · строки 31–31

```
31 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKUpdateSession %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-539455"></a>

## FOnlineAsyncTaskGDKUpdateSession::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKUpdateSession::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539449)

<a id="sym-539456"></a>

## FOnlineAsyncTaskGDKUpdateSession::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.h, строка 36 · prototype

```
bool FOnlineAsyncTaskGDKUpdateSession::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0540.md#sym-539450)

<a id="sym-539457"></a>

## FOnlineAsyncTaskGDKUpdateSession::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKUpdateSession::Finalize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539451)

<a id="sym-539458"></a>

## FOnlineAsyncTaskGDKUpdateSession::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSession.h, строка 39 · prototype

```
void FOnlineAsyncTaskGDKUpdateSession::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539452)

<a id="sym-539459"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::FOnlineAsyncTaskGDKUpdateSessionMember

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.cpp, строка 14 · function

```
FOnlineAsyncTaskGDKUpdateSessionMember::FOnlineAsyncTaskGDKUpdateSessionMember(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const int32 InMaxRetryCount)
```

AST · строки 14–23

```
21 Инициализирует — : FOnlineAsyncTaskGDKSafeWriteSession(InSubsystem, TEXT("FOnlineAsyncTaskGDKUpdateSessionMember"), InContext, InSessionName, InGDKSession, InMaxRetryCount)
22 Пустое тело функции.
```

<a id="sym-539460"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.cpp, строка 25 · function

```
bool FOnlineAsyncTaskGDKUpdateSessionMember::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

AST · строки 25–68

```
27 Объявляет — auto SessionInterface = Subsystem->GetSessionInterface();
29 Если (SessionInterface.IsValid() && XblMultiplayerSessionCurrentUser(Session))
31   Если (auto NamedSession = SessionInterface->GetNamedSession(GetSessionName()))
33     Объявляет — const XblMultiplayerSessionMember* CurrentUser = XblMultiplayerSessionCurrentUser(Session);
35     Объявляет — FString Key = FString::Printf(TEXT("%s%lld"), SETTING_GROUP_NAME_PREFIX, CurrentUser->Xuid);
36     Объявляет — FString Setting;
38     Если (NamedSession->SessionSettings.Get(FName(*Key), Setting))
40       Объявляет — TArray<const char*> GroupNameCharPtrArray;
41       Вызывает GroupNameCharPtrArray.Add(TCHAR_TO_UTF8(*Setting))
42       Вызывает XblMultiplayerSessionCurrentUserSetGroups(Session, GroupNameCharPtrArray.GetData(), GroupNameCharPtrArray.Num())
45     Записывает в Key значение FString::Printf(TEXT("%s%lld"), SETTING_SESSION_MEMBER_CONSTANT_CUSTOM_JSON_XUID_PREFIX, CurrentUser->Xuid)
46     Если (NamedSession->SessionSettings.Get(FName(*Key), Setting))
48       Объявляет — TSharedPtr< FJsonObject > JObj;
49       Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create( Setting );
51       Если ( FJsonSerializer::Deserialize(Reader, JObj) && JObj.IsValid() )
53         Цикл — for ( auto it = JObj->Values.CreateConstIterator(); it; ++it )
55           Объявляет — const FJsonObject::FStringType& JSettingName = it.Key();
56           Объявляет — const TSharedPtr<FJsonValue>& JSettingValue = it.Value();
58           Вызывает XblMultiplayerSessionCurrentUserSetCustomPropertyJson(Session, TCHAR_TO_UTF8(*JSettingName), TCHAR_TO_UTF8(*JSettingValue->AsString()))
64   Возвращает true
67 Возвращает false
```

<a id="sym-539461"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.cpp, строка 71 · function

```
void FOnlineAsyncTaskGDKUpdateSessionMember::TriggerDelegates()
```

AST · строки 71–79

```
73 Объявляет — auto SessionInterface = Subsystem->GetSessionInterface();
74 Если (SessionInterface.IsValid())
76   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKUpdateSessionMember_TriggerDelegates)
77   Вызывает SessionInterface->TriggerOnUpdateSessionCompleteDelegates(GetSessionName(), WasSuccessful())
```

<a id="sym-539462"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::FOnlineAsyncTaskGDKUpdateSessionMember

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.h, строка 20 · prototype

```
FOnlineAsyncTaskGDKUpdateSessionMember::FOnlineAsyncTaskGDKUpdateSessionMember(FOnlineSubsystemGDK * const InSubsystem,FGDKContextHandle InContext,const FName InSessionName,FGDKMultiplayerSessionHandle InGDKSession,const int32 InMaxRetryCount)
```

[Разбор связанной реализации](symbols-0540.md#sym-539459)

Комментарий исходника

```
This constructor takes the GDK Session directly and is safe to call
in non-game threads.

@param InSubsystem the owning GDK online subsystem
@param InContext the GDK context of the user who's updating the session
@param InSessionName the name of the session to update
@param InGDKSession the GDK session we're writing to
@param InMaxRetryCount number of times to retry the session write
```

<a id="sym-539463"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.h, строка 28 · function

```
FString FOnlineAsyncTaskGDKUpdateSessionMember::ToString() const
```

AST · строки 28–28

```
28 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskGDKUpdateSessionMember %s"), *GetAsyncSafeWriteTaskInfoString())
```

<a id="sym-539464"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::UpdateSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.h, строка 32 · prototype

```
bool FOnlineAsyncTaskGDKUpdateSessionMember::UpdateSession(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0540.md#sym-539460)

<a id="sym-539465"></a>

## FOnlineAsyncTaskGDKUpdateSessionMember::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKUpdateSessionMember.h, строка 34 · prototype

```
void FOnlineAsyncTaskGDKUpdateSessionMember::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539461)

<a id="sym-539466"></a>

## FOnlineAsyncTaskGDKWriteAchievements::FOnlineAsyncTaskGDKWriteAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.cpp, строка 15 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineAsyncTaskGDKWriteAchievements::FOnlineAsyncTaskGDKWriteAchievements(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & InTaskCompletionDelegate)
```

AST · строки 15–30

```
22 Инициализирует — : FOnlineAsyncTaskGDK(InGDKInterface, TEXT("FOnlineAsyncTaskGDKWriteAchievements")) , UserIdGDK(InUserIdGDK) , GDKContext(InGDKContext) , TaskCompletionDelegate(InTaskCompletionDelegate) , WriteObjectRef(WriteObject) , AchievementDataArray(WriteObject->Properties) , bErrorProcessingAPICalls(false)
29 Пустое тело функции.
```

<a id="sym-539467"></a>

## FOnlineAsyncTaskGDKWriteAchievements::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.cpp, строка 32 · function

```
void FOnlineAsyncTaskGDKWriteAchievements::Initialize()
```

AST · строки 32–148

```
34 Если (Subsystem->GetAchievementsInterfaceGDK().IsValid() == false)
36   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAsyncTaskGDKWriteAchievements::Initialize: Failed to get Achievements interface"))
37   Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Failed
38   Записывает в bWasSuccessful значение false
39   Записывает в bIsComplete значение true
40   Завершает вызов без значения
43 Если (AchievementDataArray.Num() < 1)
45   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAsyncTaskGDKWriteAchievements::Initialize: No achievements to write"))
46   Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Failed
47   Записывает в bWasSuccessful значение false
48   Записывает в bIsComplete значение true
49   Завершает вызов без значения
52 Записывает в NumOutstandingAPICalls значение 0
54 Объявляет — bool bErrorProcessingEvents = false;
56 Цикл — for (FStatPropertyArray::TConstIterator It(AchievementDataArray); It; ++It)
58   Объявляет — float Percent = 0.0f;
60   Вызывает It.Value().GetValue(Percent)
63   Записывает в Percent значение FMath::Clamp(Percent, 0.0f, 100.0f)
67   Объявляет — FString AchievementName = It.Key();
69   Объявляет — int32 AchievementId = Subsystem->GetAchievementsInterfaceGDK()->GetAchievementIdFromName(AchievementName);
71   Если (Subsystem->GetAchievementsInterfaceGDK()->AchievementMode == EGDKAchievementMode::Mode2013)
73     Если (Percent < 100.0f)
75       Переходит к следующей итерации — continue;
78     Если (AchievementId == INVALID_ACHIEVEMENT_ID)
80       Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAsyncTaskGDKWriteAchievements::Initialize: No mapping for achievement %s"), *AchievementName)
81       Записывает в bErrorProcessingEvents значение true
82       Переходит к следующей итерации — continue;
85     Объявляет — FString AchievementEventName = Subsystem->GetAchievementsInterfaceGDK()->GetAchievementEventName();
87     Объявляет — FOnlineEventParms Parms;
88     Вызывает Parms.Add(TEXT("AchievementIndex"), FVariantData(AchievementId))
90     Если (!Subsystem->GetEventsInterface()->TriggerEvent(*UserIdGDK, *AchievementEventName, Parms))
92       Записывает в bErrorProcessingEvents значение true
95   Иначе
99     Если (AchievementId == INVALID_ACHIEVEMENT_ID)
101       Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAsyncTaskGDKWriteAchievements::Initialize: No mapping for achievement %s"), *AchievementName)
102       Записывает в bErrorProcessingAPICalls значение true
103       Переходит к следующей итерации — continue;
106     Операция — NumOutstandingAPICalls++
107     Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::InProgress
109     Объявляет — FGDKAsyncBlockPtr& AchievementAsyncBlock = AsyncBlocksByAchievementName.Emplace(AchievementName, CreateAsyncBlock(nullptr, [this, AchievementName](FGDKAsyncBlock* LambdaAsyncBlock) { HandleWriteAchievementComplete(AchievementName); }));
113     Объявляет — FString AchievementIdStr = FString::FromInt(AchievementId);
114     Объявляет — HRESULT Result = XblAchievementsUpdateAchievementAsync(GDKContext, UserIdGDK->ToUint64(), TCHAR_TO_UTF8(*AchievementIdStr), Percent, *AchievementAsyncBlock);
116     Если (FAILED(Result) && Result != HTTP_E_STATUS_NOT_MODIFIED)
118       Вызывает UE_LOG_ONLINE(Error, TEXT("Error updating achievement %s, error: (0x%0.8X)."), *AchievementName, Result)
120       Записывает в bErrorProcessingAPICalls значение true
125 Если (Subsystem->GetAchievementsInterfaceGDK()->AchievementMode == EGDKAchievementMode::Mode2013)
127   Если (bErrorProcessingEvents)
129     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAsyncTaskGDKWriteAchievements::Initialize: Not all achievement events triggerd succesfully"))
130     Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Failed
131     Записывает в bWasSuccessful значение false
133   Иначе
135     Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Done
136     Записывает в bWasSuccessful значение true
139   Записывает в bIsComplete значение true
141 Иначе
141   Если (NumOutstandingAPICalls < 1 && bErrorProcessingAPICalls)
143     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAsyncTaskGDKWriteAchievements::Initialize: All achievements failed enumeration."))
144     Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Failed
145     Записывает в bWasSuccessful значение false
146     Записывает в bIsComplete значение true
```

<a id="sym-539468"></a>

## FOnlineAsyncTaskGDKWriteAchievements::Initialize::__anon6b6268e90102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.cpp, строка 109 · function

```
FOnlineAsyncTaskGDKWriteAchievements::Initialize::__anon6b6268e90102(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 109–111

```
109 Захват лямбды — [this, AchievementName]
110 Вызывает HandleWriteAchievementComplete(AchievementName)
```

<a id="sym-539469"></a>

## FOnlineAsyncTaskGDKWriteAchievements::HandleWriteAchievementComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.cpp, строка 150 · function

```
void FOnlineAsyncTaskGDKWriteAchievements::HandleWriteAchievementComplete(FString AchievementName)
```

AST · строки 150–171

```
152 Если (FGDKAsyncBlockPtr* AchievementAsyncBlock = AsyncBlocksByAchievementName.Find(AchievementName))
154   Объявляет — HRESULT Result = XAsyncGetStatus(**AchievementAsyncBlock, false);
155   Если (FAILED(Result) && Result != HTTP_E_STATUS_NOT_MODIFIED)
157     Вызывает UE_LOG_ONLINE(Error, TEXT("Error updating achievement %s, error: (0x%0.8X)."), *AchievementName, Result)
159     Записывает в bErrorProcessingAPICalls значение true
162 Иначе
164   Вызывает UE_LOG_ONLINE(Error, TEXT("AsyncBlock not found for achievement %s."), *AchievementName)
166   Записывает в bErrorProcessingAPICalls значение true
170 Операция — --NumOutstandingAPICalls
```

<a id="sym-539470"></a>

## FOnlineAsyncTaskGDKWriteAchievements::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.cpp, строка 173 · function

```
void FOnlineAsyncTaskGDKWriteAchievements::Tick()
```

AST · строки 173–193

```
176 Если (NumOutstandingAPICalls < 1)
180   Записывает в bWasSuccessful значение !bErrorProcessingAPICalls
182   Если (bWasSuccessful)
184     Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Done
186   Иначе
188     Записывает в WriteObjectRef->WriteState значение EOnlineAsyncTaskState::Failed
191   Записывает в bIsComplete значение true
```

<a id="sym-539471"></a>

## FOnlineAsyncTaskGDKWriteAchievements::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.cpp, строка 195 · function

```
void FOnlineAsyncTaskGDKWriteAchievements::TriggerDelegates()
```

AST · строки 195–199

```
197 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAsyncTaskGDKWriteAchievements_TriggerDelegates)
198 Вызывает TaskCompletionDelegate.ExecuteIfBound(*UserIdGDK, bWasSuccessful)
```

<a id="sym-539472"></a>

## FOnlineAsyncTaskGDKWriteAchievements::FOnlineAsyncTaskGDKWriteAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 18 · prototype

```
FOnlineAsyncTaskGDKWriteAchievements::FOnlineAsyncTaskGDKWriteAchievements(FOnlineSubsystemGDK * InGDKInterface,FGDKContextHandle InGDKContext,const FUniqueNetIdGDKRef & InUserIdGDK,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & InDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-539473"></a>

## FOnlineAsyncTaskGDKWriteAchievements::~FOnlineAsyncTaskGDKWriteAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 26 · prototype

```
FOnlineAsyncTaskGDKWriteAchievements::~FOnlineAsyncTaskGDKWriteAchievements()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539474"></a>

## FOnlineAsyncTaskGDKWriteAchievements::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 29 · function

```
FString FOnlineAsyncTaskGDKWriteAchievements::ToString() const
```

Возвращает результат TEXT с аргументами "FOnlineAsyncTaskGDKWriteAchievements". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("FOnlineAsyncTaskGDKWriteAchievements")
```

<a id="sym-539475"></a>

## FOnlineAsyncTaskGDKWriteAchievements::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 32 · prototype

```
void FOnlineAsyncTaskGDKWriteAchievements::Initialize()
```

[Разбор связанной реализации](symbols-0540.md#sym-539467)

Комментарий исходника

```
Starts in Game Thread
```

<a id="sym-539476"></a>

## FOnlineAsyncTaskGDKWriteAchievements::HandleWriteAchievementComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 35 · prototype

```
void FOnlineAsyncTaskGDKWriteAchievements::HandleWriteAchievementComplete(FString AchievementName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539469)

Комментарий исходника

```
Process in Online Thread
```

<a id="sym-539477"></a>

## FOnlineAsyncTaskGDKWriteAchievements::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 38 · prototype

```
void FOnlineAsyncTaskGDKWriteAchievements::Tick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539470)

Комментарий исходника

```
Tick to check that all subtasks have completed
```

<a id="sym-539478"></a>

## FOnlineAsyncTaskGDKWriteAchievements::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/AsyncTasks/OnlineAsyncTaskGDKWriteAchievements.h, строка 41 · prototype

```
void FOnlineAsyncTaskGDKWriteAchievements::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539471)

Комментарий исходника

```
Trigger delegates in Game Thread
```

<a id="sym-539479"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOnlineHCTrace,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-539480"></a>

## FHCTraceHandler::FHCTraceHandler

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.cpp, строка 13 · function

```
FHCTraceHandler::FHCTraceHandler()
```

AST · строки 13–19

```
15 Записывает в OnLogVerbosityChangedHandle значение FCoreDelegates::OnLogVerbosityChanged.AddRaw(this, &FHCTraceHandler::OnLogVerbosityChanged)
16 Вызывает OnLogVerbosityChanged(LogOnlineHCTrace.GetCategoryName(), ELogVerbosity::Log, LogOnlineHCTrace.GetVerbosity())
18 Вызывает HCTraceSetClientCallback(&FHCTraceHandler::TraceCallback)
```

<a id="sym-539481"></a>

## FHCTraceHandler::~FHCTraceHandler

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.cpp, строка 21 · function

```
FHCTraceHandler::~FHCTraceHandler()
```

AST · строки 21–25

```
23 Вызывает FCoreDelegates::OnLogVerbosityChanged.Remove(OnLogVerbosityChangedHandle)
24 Вызывает OnLogVerbosityChangedHandle.Reset()
```

<a id="sym-539482"></a>

## FHCTraceHandler::GetTraceLevel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.cpp, строка 27 · function

```
HCTraceLevel FHCTraceHandler::GetTraceLevel(ELogVerbosity::Type LogVerbosity)
```

AST · строки 27–41

```
29 Выбор ветви — switch (LogVerbosity)
31   Ветка ELogVerbosity::NoLogging
32   Ветка ELogVerbosity::Fatal
32     Возвращает HCTraceLevel::Off
33   Ветка ELogVerbosity::Error
33     Возвращает HCTraceLevel::Error
34   Ветка ELogVerbosity::Warning
34     Возвращает HCTraceLevel::Warning
35   Ветка default
36   Ветка ELogVerbosity::Display
37   Ветка ELogVerbosity::Log
37     Возвращает HCTraceLevel::Important
38   Ветка ELogVerbosity::Verbose
38     Возвращает HCTraceLevel::Information
39   Ветка ELogVerbosity::VeryVerbose
39     Возвращает HCTraceLevel::Verbose
```

<a id="sym-539483"></a>

## FHCTraceHandler::OnLogVerbosityChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.cpp, строка 43 · function

```
void FHCTraceHandler::OnLogVerbosityChanged(const FLogCategoryName & CategoryName,ELogVerbosity::Type,ELogVerbosity::Type NewVerbosity)
```

AST · строки 43–53

```
45 Если (CategoryName == LogOnlineHCTrace.GetCategoryName())
47   Объявляет — const HRESULT Result = HCSettingsSetTraceLevel(GetTraceLevel(NewVerbosity));
48   Если (Result != S_OK)
50     Вызывает UE_LOGF(LogOnlineHCTrace, Error, "Failed to set trace level, error: (0x%0.8X).", Result)
```

<a id="sym-539484"></a>

## FHCTraceHandler::TraceCallback

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.cpp, строка 55 · function

```
void FHCTraceHandler::TraceCallback(const char * AreaName,HCTraceLevel TraceLevel,uint64_t ThreadId,uint64_t Timestamp,const char * Message)
```

AST · строки 55–72

```
57 Операция — #define HCTraceLOG(Level) UE_LOGF(LogOnlineHCTrace, Level, "ThreadId=[%llu] Area=[%ls] Message=[%ls]", ThreadId, UTF8_TO_TCHAR(AreaName), UTF8_TO_TCHAR(Message))
59 Выбор ветви — switch (TraceLevel)
61   Ветка HCTraceLevel::Error
61     Вызывает HCTraceLOG(Error)
61     Выходит из ближайшего цикла или switch — break;
62   Ветка HCTraceLevel::Warning
62     Вызывает HCTraceLOG(Warning)
62     Выходит из ближайшего цикла или switch — break;
63   Ветка HCTraceLevel::Important
63     Вызывает HCTraceLOG(Log)
63     Выходит из ближайшего цикла или switch — break;
64   Ветка HCTraceLevel::Information
64     Вызывает HCTraceLOG(Verbose)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка HCTraceLevel::Verbose
65     Вызывает HCTraceLOG(VeryVerbose)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка HCTraceLevel::Off
67   Ветка default
69     Выходит из ближайшего цикла или switch — break;
71 Операция — #undef HCTraceLOG
```

<a id="sym-539485"></a>

## FHCTraceHandler::FHCTraceHandler

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.h, строка 23 · prototype

```
FHCTraceHandler::FHCTraceHandler()
```

[Разбор связанной реализации](symbols-0540.md#sym-539480)

<a id="sym-539486"></a>

## FHCTraceHandler::~FHCTraceHandler

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.h, строка 24 · prototype

```
FHCTraceHandler::~FHCTraceHandler()
```

[Разбор связанной реализации](symbols-0540.md#sym-539481)

<a id="sym-539487"></a>

## FHCTraceHandler::OnLogVerbosityChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.h, строка 28 · prototype

```
void FHCTraceHandler::OnLogVerbosityChanged(const FLogCategoryName & CategoryName,ELogVerbosity::Type OldVerbosity,ELogVerbosity::Type NewVerbosity)
```

[Разбор связанной реализации](symbols-0540.md#sym-539483)

<a id="sym-539488"></a>

## FHCTraceHandler::TraceCallback

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.h, строка 29 · prototype

```
void FHCTraceHandler::TraceCallback(const char * AreaName,HCTraceLevel TraceLevel,uint64_t ThreadId,uint64_t Timestamp,const char * Message)
```

[Разбор связанной реализации](symbols-0540.md#sym-539484)

<a id="sym-539489"></a>

## FHCTraceHandler::GetTraceLevel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/HCTraceHandler.h, строка 30 · prototype

```
HCTraceLevel FHCTraceHandler::GetTraceLevel(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0540.md#sym-539482)

<a id="sym-539490"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOnlineSanitizeGDK,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-539491"></a>

## FMessageSanitizerGDK::FMessageSanitizerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 15 · function

```
FMessageSanitizerGDK::FMessageSanitizerGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

AST · строки 15–21

```
15 Инициализирует — : GDKSubsystem(InGDKSubsystem)
18 Вызывает check(GDKSubsystem)
19 Записывает в AppResumeDelegateHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FMessageSanitizerGDK::HandleAppResume)
20 Записывает в AppReactivatedDelegateHandle значение FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FMessageSanitizerGDK::HandleAppReactivated)
```

<a id="sym-539492"></a>

## FMessageSanitizerGDK::~FMessageSanitizerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 23 · function

```
FMessageSanitizerGDK::~FMessageSanitizerGDK()
```

Передаёт управление FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove с аргументами AppResumeDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(AppResumeDelegateHandle)
```

<a id="sym-539493"></a>

## FMessageSanitizerGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 28 · function

```
void FMessageSanitizerGDK::HandleAppResume()
```

AST · строки 28–32

```
30 Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "FMessageSanitizerGDK::HandleAppResume")
31 Вызывает ResetBlockedUserCache()
```

<a id="sym-539494"></a>

## FMessageSanitizerGDK::HandleAppReactivated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 34 · function

```
void FMessageSanitizerGDK::HandleAppReactivated()
```

AST · строки 34–38

```
36 Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "FMessageSanitizerGDK::HandleAppReactivated")
37 Вызывает ResetBlockedUserCache()
```

<a id="sym-539495"></a>

## FMessageSanitizerGDK::SanitizeDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 40 · function

```
void FMessageSanitizerGDK::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

AST · строки 40–97

```
42 Объявляет — bool bUseDisplayNameSanitizer = true;
43 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bUseDisplayNameSanitizer"), bUseDisplayNameSanitizer, GEngineIni)
44 Если (bUseDisplayNameSanitizer)
46   Если (const FString* FoundStringPtr = WordMap.Find(DisplayName))
49     Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, FoundString = FString(*FoundStringPtr)]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate); CompletionDelegate.ExecuteIfBound(true, FoundString); })
55   Иначе
57     Объявляет — const IOnlineIdentityPtr IdentityInterface = GDKSubsystem->GetIdentityInterface();
58     Если (!IdentityInterface.IsValid())
60       Вызывает UE_LOGF(LogOnlineSanitizeGDK, Warning, "SanitizeDisplayName: couldn't get the identity interface")
61       Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate); CompletionDelegate.ExecuteIfBound(false, DisplayName); })
66       Завершает вызов без значения
69     Объявляет — const FUniqueNetIdPtr UserId = GetFirstSignedInUser(IdentityInterface);
70     Если (!UserId.IsValid())
72       Вызывает UE_LOGF(LogOnlineSanitizeGDK, Warning, "SanitizeDisplayName: invalid UserId")
73       Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate); CompletionDelegate.ExecuteIfBound(false, DisplayName); })
78       Завершает вызов без значения
80     Объявляет — FGDKContextHandle Context = GDKSubsystem->GetGDKContext(*UserId);
81     Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKSanitizeSingleString>( GDKSubsystem ,Context ,DisplayName , FOnlineAsyncTaskGDKSanitizeSingleStringComplete::CreateThreadSafeSP(this, &FMessageSanitizerGDK::HandleMessageSanitized, CompletionDelegate, DisplayName) )
89 Иначе
91   Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayName]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate); CompletionDelegate.ExecuteIfBound(true, DisplayName); })
```

<a id="sym-539496"></a>

## FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 50 · function

```
FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170102()
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [this, CompletionDelegate, FoundString = FString(*FoundStringPtr)]
51 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate)
52 Вызывает CompletionDelegate.ExecuteIfBound(true, FoundString)
```

<a id="sym-539497"></a>

## FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 62 · function

```
FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170202()
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [this, CompletionDelegate, DisplayName]
63 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate)
64 Вызывает CompletionDelegate.ExecuteIfBound(false, DisplayName)
```

<a id="sym-539498"></a>

## FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 74 · function

```
FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170302()
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this, CompletionDelegate, DisplayName]
75 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate)
76 Вызывает CompletionDelegate.ExecuteIfBound(false, DisplayName)
```

<a id="sym-539499"></a>

## FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 92 · function

```
FMessageSanitizerGDK::SanitizeDisplayName::__anon57e744170402()
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [this, CompletionDelegate, DisplayName]
93 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayName_Delegate)
94 Вызывает CompletionDelegate.ExecuteIfBound(true, DisplayName)
```

<a id="sym-539500"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 99 · function

```
void FMessageSanitizerGDK::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

AST · строки 99–182

```
101 Объявляет — bool bUseDisplayNameSanitizer = true;
102 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bUseDisplayNameSanitizer"), bUseDisplayNameSanitizer, GEngineIni)
103 Если (bUseDisplayNameSanitizer)
105   Объявляет — TArray<FString> UnsanitizedArray;
106   Объявляет — TArray<FString> AlreadyProcessedMessages;
107   Объявляет — TArray<int32> AlreadyProcessedIndex;
108   Цикл — for (int32 iMessageIndex = 0; iMessageIndex < DisplayNames.Num(); iMessageIndex++)
110     Объявляет — const FString& DisplayName = DisplayNames[iMessageIndex];
112     Объявляет — const FString* FoundString = WordMap.Find(DisplayName);
113     Если (!FoundString)
115       Вызывает UnsanitizedArray.Add(*DisplayName)
117     Иначе
119       Вызывает AlreadyProcessedMessages.Add(*FoundString)
120       Вызывает AlreadyProcessedIndex.Add(iMessageIndex)
124   Если (UnsanitizedArray.Num() > 0)
126     Объявляет — const IOnlineIdentityPtr IdentityInterface = GDKSubsystem->GetIdentityInterface();
127     Если (!IdentityInterface.IsValid())
129       Вызывает UE_LOGF(LogOnlineSanitizeGDK, Warning, "SanitizeDisplayNames: couldn't get the identity interface")
130       Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayNames]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate); CompletionDelegate.ExecuteIfBound(false, DisplayNames); })
135       Завершает вызов без значения
138     Объявляет — const FUniqueNetIdPtr UserId = GetFirstSignedInUser(IdentityInterface);
139     Если (!UserId.IsValid())
141       Вызывает UE_LOGF(LogOnlineSanitizeGDK, Warning, "SanitizeDisplayNames: invalid UserId")
142       Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayNames]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate); CompletionDelegate.ExecuteIfBound(false, DisplayNames); })
147       Завершает вызов без значения
149     Объявляет — FGDKContextHandle Context = GDKSubsystem->GetGDKContext(*UserId);
150     Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKSanitizeMultipleStrings>( GDKSubsystem , Context , UnsanitizedArray , FOnlineAsyncTaskGDKSanitizeMultipleStringsComplete::CreateThreadSafeSP(this, &FMessageSanitizerGDK::HandleMessageArraySanitized, CompletionDelegate, AlreadyProcessedMessages, AlreadyProcessedIndex, UnsanitizedArray) )
157   Иначе
157     Если (AlreadyProcessedMessages.Num() > 0)
159       Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, AlreadyProcessedMessages]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate); CompletionDelegate.ExecuteIfBound(true, AlreadyProcessedMessages); })
165     Иначе
167       Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayNames]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate); CompletionDelegate.ExecuteIfBound(true, DisplayNames); })
174 Иначе
176   Вызывает GDKSubsystem->ExecuteNextTick([this, CompletionDelegate, DisplayNames]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate); CompletionDelegate.ExecuteIfBound(true, DisplayNames); })
```

<a id="sym-539501"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 131 · function

```
FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170502()
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [this, CompletionDelegate, DisplayNames]
132 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate)
133 Вызывает CompletionDelegate.ExecuteIfBound(false, DisplayNames)
```

<a id="sym-539502"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 143 · function

```
FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170602()
```

Лямбда AST · строки 143–146

```
142 Захват лямбды — [this, CompletionDelegate, DisplayNames]
144 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate)
145 Вызывает CompletionDelegate.ExecuteIfBound(false, DisplayNames)
```

<a id="sym-539503"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 160 · function

```
FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170702()
```

Лямбда AST · строки 160–163

```
159 Захват лямбды — [this, CompletionDelegate, AlreadyProcessedMessages]
161 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate)
162 Вызывает CompletionDelegate.ExecuteIfBound(true, AlreadyProcessedMessages)
```

<a id="sym-539504"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 168 · function

```
FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170802()
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [this, CompletionDelegate, DisplayNames]
169 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate)
170 Вызывает CompletionDelegate.ExecuteIfBound(true, DisplayNames)
```

<a id="sym-539505"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 177 · function

```
FMessageSanitizerGDK::SanitizeDisplayNames::__anon57e744170902()
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [this, CompletionDelegate, DisplayNames]
178 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_SanitizeDisplayNames_Delegate)
179 Вызывает CompletionDelegate.ExecuteIfBound(true, DisplayNames)
```

<a id="sym-539506"></a>

## FMessageSanitizerGDK::QueryBlockedUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 184 · function

```
void FMessageSanitizerGDK::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserIdStr,const FString & FromPlatform,const FOnQueryUserBlockedResponse & CompletionDelegate)
```

AST · строки 184–267

```
186 Объявляет — IOnlineIdentityPtr IdentityInt = GDKSubsystem->GetIdentityInterface();
187 Если (IdentityInt.IsValid())
189   Объявляет — FUniqueNetIdPtr LocalUserId = IdentityInt->GetUniquePlayerId(LocalUserNum);
190   Если (LocalUserId.IsValid())
192     Объявляет — const FString LocalUserIdStr = LocalUserId->ToString();
193     Объявляет — FBlockedUserData& UserBlockQueries = UserBlockData.FindOrAdd(LocalUserIdStr);
194     Записывает в UserBlockQueries.LocalUserId значение LocalUserIdStr
196     Объявляет — FRemoteUserBlockInfo& RemoteUserData = UserBlockQueries.RemoteUserData.FindOrAdd(FromUserIdStr);
197     Если (RemoteUserData.State == EOnlineAsyncTaskState::NotStarted || RemoteUserData.State == EOnlineAsyncTaskState::Failed)
201       Записывает в RemoteUserData.State значение EOnlineAsyncTaskState::Failed
202       Записывает в RemoteUserData.RemoteUserId значение FromUserIdStr
203       Записывает в RemoteUserData.bIsSamePlatform значение IOnlineSubsystem::GetLocalPlatformName() == FromPlatform
205       Объявляет — FOnlineUserGDKPtr UserInt = GDKSubsystem->GetUsersGDK();
206       Если (UserInt.IsValid())
208         Если (RemoteUserData.bIsSamePlatform)
210           Объявляет — FUniqueNetIdPtr FromUserId = IdentityInt->CreateUniquePlayerId(FromUserIdStr);
211           Если (FromUserId.IsValid())
213             Записывает в RemoteUserData.State значение EOnlineAsyncTaskState::InProgress
215             Вызывает UserInt->QueryUserCommunicationPermissions( *LocalUserId, { FromUserId.ToSharedRef() }, { COMMUNICATE_USING_TEXT }, FOnGDKCommunicationPermissionsQueryComplete::CreateThreadSafeSP(this, &FMessageSanitizerGDK::OnQueryBlockedUserComplete, CompletionDelegate) )
223         Иначе
225           Объявляет — bool bUseCrossNetworkTextPermission = true;
226           Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bUseCrossNetworkTextPermission"), bUseCrossNetworkTextPermission, GEngineIni)
227           Если (bUseCrossNetworkTextPermission)
229             Записывает в RemoteUserData.State значение EOnlineAsyncTaskState::InProgress
231             Объявляет — TArray<FString> OtherPlatformIds;
232             Вызывает OtherPlatformIds.Add(FromUserIdStr)
234             Вызывает UserInt->QueryAnonymousUserCommunicationPermissions( *LocalUserId, { XblAnonymousUserType::CrossNetworkUser, XblAnonymousUserType::CrossNetworkFriend }, { COMMUNICATE_USING_TEXT }, FOnGDKAnonymousUserCommunicationPermissionsQueryComplete::CreateThreadSafeSP(this, &FMessageSanitizerGDK::OnQueryCrossPlatformPermissionsComplete, LocalUserId.ToSharedRef(), OtherPlatformIds, CompletionDelegate) )
245     Если (RemoteUserData.State == EOnlineAsyncTaskState::InProgress)
248       Вызывает RemoteUserData.Delegates.Add(CompletionDelegate)
250     Иначе
253       Вызывает ensure(RemoteUserData.State == EOnlineAsyncTaskState::Done || RemoteUserData.State == EOnlineAsyncTaskState::Failed)
254       Вызывает ensure(RemoteUserData.Delegates.Num() == 0)
256       Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "QueryBlockedUser - cached result local(%ls) remote(%ls) blocked:%d", *LocalUserIdStr, *FromUserIdStr, RemoteUserData.bIsBlocked)
258       Объявляет — FBlockedQueryResult Result;
259       Записывает в Result.UserId значение FromUserIdStr
260       Записывает в Result.bIsBlocked значение (RemoteUserData.State != EOnlineAsyncTaskState::Failed) ? RemoteUserData.bIsBlocked : true
261       Записывает в Result.bIsBlockedNonFriends значение RemoteUserData.bIsBlockedNonFriends
262       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_QueryBlockedUser_Delegate)
263       Вызывает CompletionDelegate.ExecuteIfBound(Result)
```

<a id="sym-539507"></a>

## FMessageSanitizerGDK::FRemoteUserBlockInfo::UpdatePermission

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 269 · function

```
void FMessageSanitizerGDK::FRemoteUserBlockInfo::UpdatePermission(bool bSucceeded,bool bInIsBlocked,bool bInIsBlockedNonFriends)
```

Границы Ctags · строки 269–286

```
271 Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete - user(%ls) blocked:%d blockedNonFriends:%d", *RemoteUserId, bInIsBlocked, bInIsBlockedNonFriends)
273 Записывает в bIsBlocked значение bInIsBlocked
274 Записывает в bIsBlockedNonFriends значение bInIsBlockedNonFriends
275 Записывает в State значение bSucceeded ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed
278 Объявляет — const FBlockedQueryResult Result(bIsBlocked, bIsBlockedNonFriends, RemoteUserId);
279 Объявляет — const TArray<FOnQueryUserBlockedResponse> DelegatesCopy = MoveTemp(Delegates);
280 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_FRemoteUserBlockInfo_UpdatePermission_DelegateLoop)
281 Перебор — for (const FOnQueryUserBlockedResponse& Delegate : DelegatesCopy)
283   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_FRemoteUserBlockInfo_UpdatePermission_Delegates)
284   Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-539508"></a>

## FMessageSanitizerGDK::OnQueryBlockedUserComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 288 · function

```
void FMessageSanitizerGDK::OnQueryBlockedUserComplete(const FOnlineError & RequestStatus,const FUniqueNetIdRef & RequestingUser,const FCommunicationPermissionResultsMap & Results,FOnQueryUserBlockedResponse CompletionDelegate)
```

AST · строки 288–324

```
290 Если (RequestingUser->IsValid())
292   Объявляет — const FString LocalUserId = RequestingUser->ToString();
294   Объявляет — FBlockedUserData* UserBlockQueries = UserBlockData.Find(LocalUserId);
295   Если (UserBlockQueries)
297     Перебор — for (const TPair<FUniqueNetIdRef, bool>& Result : Results)
299       Объявляет — FString RemoteUserId = Result.Key->ToString();
300       Объявляет — bool bHasPermission = Result.Value;
302       Объявляет — FRemoteUserBlockInfo* RemoteUserData = UserBlockQueries->RemoteUserData.Find(RemoteUserId);
303       Если (RemoteUserData)
305         Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete - user(%ls) blocked:%d", *RemoteUserId, !bHasPermission)
306         Объявляет — const bool bIsBlocked = !bHasPermission;
307         Вызывает RemoteUserData->UpdatePermission(RequestStatus.bSucceeded, bIsBlocked, bIsBlocked)
309       Иначе
311         Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete: No remote data found for user %ls", *RemoteUserId)
315   Иначе
317     Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete: No local data found for user %ls", *LocalUserId)
320 Иначе
322   Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete: Invalid requesting user")
```

<a id="sym-539509"></a>

## FMessageSanitizerGDK::OnQueryCrossPlatformPermissionsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 326 · function

```
void FMessageSanitizerGDK::OnQueryCrossPlatformPermissionsComplete(const FOnlineError & RequestStatus,const FAnonymousUserCommunicationPermissionResultsMap & Results,const FUniqueNetIdRef RequestingUser,const TArray<FString> OtherPlatformIds,FOnQueryUserBlockedResponse CompletionDelegate)
```

AST · строки 326–371

```
328 Если (RequestingUser->IsValid())
330   Объявляет — const FString LocalUserId = RequestingUser->ToString();
332   Объявляет — FBlockedUserData* UserBlockQueries = UserBlockData.Find(LocalUserId);
333   Если (UserBlockQueries)
335     Объявляет — bool bCrossPlatformIsBlocked = false;
336     Объявляет — bool bCrossPlatformIsBlockedNonFriends = false;
337     Перебор — for (const TPair<XblAnonymousUserType, bool>& Result : Results)
339       Объявляет — XblAnonymousUserType AnonymousUserType = Result.Key;
340       Объявляет — bool bHasPermission = Result.Value;
342       Если (AnonymousUserType == XblAnonymousUserType::CrossNetworkUser)
344         Записывает в bCrossPlatformIsBlocked значение !bHasPermission
346       Иначе
346         Если (AnonymousUserType == XblAnonymousUserType::CrossNetworkFriend)
348           Записывает в bCrossPlatformIsBlockedNonFriends значение !bHasPermission
352     Перебор — for (const FString& OtherPlatformId : OtherPlatformIds)
354       Объявляет — FRemoteUserBlockInfo* RemoteUserData = UserBlockQueries->RemoteUserData.Find(OtherPlatformId);
355       Если (RemoteUserData)
357         Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete - other platform user(%ls) blocked:%d blockednonfriend:%d", *OtherPlatformId, bCrossPlatformIsBlocked, bCrossPlatformIsBlockedNonFriends)
358         Вызывает RemoteUserData->UpdatePermission(RequestStatus.bSucceeded, bCrossPlatformIsBlocked, bCrossPlatformIsBlockedNonFriends)
362   Иначе
364     Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete: No local data found for user %ls", *LocalUserId)
367 Иначе
369   Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "OnQueryBlockedUserComplete: Invalid requesting user")
```

<a id="sym-539510"></a>

## FMessageSanitizerGDK::ResetBlockedUserCache

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 373 · function

```
void FMessageSanitizerGDK::ResetBlockedUserCache()
```

AST · строки 373–386

```
375 Вызывает UE_LOGF(LogOnlineSanitizeGDK, Verbose, "ResetBlockedUserCache")
376 Перебор — for (TPair<FString, FBlockedUserData>& LocalUserBlockData : UserBlockData)
378   Перебор — for (TPair<FString, FRemoteUserBlockInfo>& RemoteUserData : LocalUserBlockData.Value.RemoteUserData)
380     Если (RemoteUserData.Value.State != EOnlineAsyncTaskState::InProgress)
382       Записывает в RemoteUserData.Value.State значение EOnlineAsyncTaskState::NotStarted
```

<a id="sym-539511"></a>

## FMessageSanitizerGDK::HandleMessageSanitized

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 388 · function

```
void FMessageSanitizerGDK::HandleMessageSanitized(bool bSuccess,const FString & SanitizedMessage,FOnMessageProcessed CompletionDelegate,FString UnsanitizedMessage)
```

AST · строки 388–398

```
392 Если (bSuccess && !WordMap.Find(UnsanitizedMessage))
394   Вызывает WordMap.Emplace(MoveTemp(UnsanitizedMessage), SanitizedMessage)
396 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_HandleMessageSanitized_Delegate)
397 Вызывает CompletionDelegate.ExecuteIfBound(bSuccess, SanitizedMessage)
```

<a id="sym-539512"></a>

## FMessageSanitizerGDK::HandleMessageArraySanitized

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.cpp, строка 400 · function

```
void FMessageSanitizerGDK::HandleMessageArraySanitized(bool bSuccess,const TArray<FString> & SanitizedArrayMessage,FOnMessageArrayProcessed CompletionDelegate,TArray<FString> AlreadyProcessedMessages,TArray<int32> AlreadyProcessedIndex,TArray<FString> UnsanitizedArrayMessage)
```

AST с фрагментами · строки 400–436

```
402 Если (!bSuccess)
404   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_HandleMessageArraySanitized_Delegate)
405   Вызывает CompletionDelegate.ExecuteIfBound(false, SanitizedArrayMessage)
407 Иначе
409   Если (SanitizedArrayMessage.Num() != UnsanitizedArrayMessage.Num())
411     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_HandleMessageArraySanitized_Delegate)
412     Вызывает CompletionDelegate.ExecuteIfBound(false, SanitizedArrayMessage)
413     Завершает вызов без значения
416   Операция — check(SanitizedArrayMessage.Num() == UnsanitizedArrayMessage.Num()) TArray<FString> SanitizedStringArray
420   Цикл — for (int32 iMessageIndex = 0; iMessageIndex < UnsanitizedArrayMessage.Num(); iMessageIndex++)
422     Если (!WordMap.Find(UnsanitizedArrayMessage[iMessageIndex]))
424       Вызывает WordMap.Emplace(MoveTemp(UnsanitizedArrayMessage[iMessageIndex]), SanitizedArrayMessage[iMessageIndex])
426     Вызывает SanitizedStringArray.Add(SanitizedArrayMessage[iMessageIndex])
429   Цикл — for (int32 MessageIndex = 0; MessageIndex < AlreadyProcessedMessages.Num(); MessageIndex++)
431     Вызывает SanitizedStringArray.Insert(AlreadyProcessedMessages[MessageIndex], AlreadyProcessedIndex[MessageIndex])
433   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMessageSanitizerGDK_HandleMessageArraySanitized_Delegate)
434   Вызывает CompletionDelegate.ExecuteIfBound(true, SanitizedStringArray)
```

<a id="sym-539513"></a>

## FMessageSanitizerGDK::SanitizeDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 23 · prototype

```
void FMessageSanitizerGDK::SanitizeDisplayName(const FString & DisplayName,const FOnMessageProcessed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539495)

Комментарий исходника

```
IMessageSanitizer
```

<a id="sym-539514"></a>

## FMessageSanitizerGDK::SanitizeDisplayNames

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 24 · prototype

```
void FMessageSanitizerGDK::SanitizeDisplayNames(const TArray<FString> & DisplayNames,const FOnMessageArrayProcessed & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539500)

<a id="sym-539515"></a>

## FMessageSanitizerGDK::QueryBlockedUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 25 · prototype

```
void FMessageSanitizerGDK::QueryBlockedUser(int32 LocalUserNum,const FString & FromUserIdStr,const FString & FromPlatform,const FOnQueryUserBlockedResponse & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539506)

<a id="sym-539516"></a>

## FMessageSanitizerGDK::ResetBlockedUserCache

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 26 · prototype

```
void FMessageSanitizerGDK::ResetBlockedUserCache()
```

[Разбор связанной реализации](symbols-0540.md#sym-539510)

<a id="sym-539517"></a>

## FMessageSanitizerGDK::FMessageSanitizerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 29 · prototype

```
FMessageSanitizerGDK::FMessageSanitizerGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

[Разбор связанной реализации](symbols-0540.md#sym-539491)

<a id="sym-539518"></a>

## FMessageSanitizerGDK::~FMessageSanitizerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 30 · prototype

```
FMessageSanitizerGDK::~FMessageSanitizerGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539492)

<a id="sym-539519"></a>

## FMessageSanitizerGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 34 · prototype

```
void FMessageSanitizerGDK::HandleAppResume()
```

[Разбор связанной реализации](symbols-0540.md#sym-539493)

<a id="sym-539520"></a>

## FMessageSanitizerGDK::HandleAppReactivated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 35 · prototype

```
void FMessageSanitizerGDK::HandleAppReactivated()
```

[Разбор связанной реализации](symbols-0540.md#sym-539494)

<a id="sym-539521"></a>

## FMessageSanitizerGDK::OnQueryBlockedUserComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 36 · prototype

```
void FMessageSanitizerGDK::OnQueryBlockedUserComplete(const FOnlineError & RequestStatus,const FUniqueNetIdRef & RequestingUser,const FCommunicationPermissionResultsMap & Results,FOnQueryUserBlockedResponse CompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539508)

<a id="sym-539522"></a>

## FMessageSanitizerGDK::OnQueryCrossPlatformPermissionsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 37 · prototype

```
void FMessageSanitizerGDK::OnQueryCrossPlatformPermissionsComplete(const FOnlineError & RequestStatus,const FAnonymousUserCommunicationPermissionResultsMap & Results,const FUniqueNetIdRef RequestingUser,const TArray<FString> OtherPlatformIds,FOnQueryUserBlockedResponse CompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539509)

<a id="sym-539523"></a>

## FMessageSanitizerGDK::FRemoteUserBlockInfo::FRemoteUserBlockInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 47 · function

```
FMessageSanitizerGDK::FRemoteUserBlockInfo::FRemoteUserBlockInfo()
```

AST · строки 47–52

```
48 Инициализирует — : State(EOnlineAsyncTaskState::NotStarted) , bIsBlocked(false) , bIsBlockedNonFriends(false) , bIsSamePlatform(true)
52 Пустое тело функции.
```

<a id="sym-539524"></a>

## FMessageSanitizerGDK::FRemoteUserBlockInfo::UpdatePermission

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 71 · prototype

```
void FMessageSanitizerGDK::FRemoteUserBlockInfo::UpdatePermission(bool bSucceeded,bool bInIsBlocked,bool bIsBlockedNonFriends)
```

[Разбор связанной реализации](symbols-0540.md#sym-539507)

Комментарий исходника

```
Handle updated permission and trigger delegates
```

<a id="sym-539525"></a>

## FMessageSanitizerGDK::HandleMessageSanitized

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 87 · prototype

```
void FMessageSanitizerGDK::HandleMessageSanitized(bool bSuccess,const FString & SanitizedString,FOnMessageProcessed CompletionDelegate,FString UnsanitazedString)
```

[Разбор связанной реализации](symbols-0540.md#sym-539511)

Комментарий исходника

```
Handle the sanitized strings and trigger completion delegates
```

<a id="sym-539526"></a>

## FMessageSanitizerGDK::HandleMessageArraySanitized

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/MessageSanitizerGDK.h, строка 88 · prototype

```
void FMessageSanitizerGDK::HandleMessageArraySanitized(bool bSuccess,const TArray<FString> & SanitizedArrayMessage,FOnMessageArrayProcessed CompletionDelegate,TArray<FString> AlreadyProcessedMessages,TArray<int32> AlreadyProcessedIndex,TArray<FString> UnsanitizedArrayMessage)
```

[Разбор связанной реализации](symbols-0540.md#sym-539512)

<a id="sym-539527"></a>

## FOnlineAchievementsGDK::FOnlineAchievementsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 33 · function

```
FOnlineAchievementsGDK::FOnlineAchievementsGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 33–42

```
34 Инициализирует — : GDKSubsystem(InSubsystem) , AchievementMode(EGDKAchievementMode::Default)
37 Вызывает GetAchievementModeFromConfig()
39 Ветка препроцессора — #if TEST_ACHIEVEMENTS // Enable this to test achievements and events
40   Вызывает TestEventsAndAchievements()
```

<a id="sym-539528"></a>

## FOnlineAchievementsGDK::~FOnlineAchievementsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 44 · function

```
FOnlineAchievementsGDK::~FOnlineAchievementsGDK()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-539529"></a>

## FOnlineAchievementsGDK::LoadAndInitFromJsonConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 48 · function

```
bool FOnlineAchievementsGDK::LoadAndInitFromJsonConfig(const TCHAR * JsonConfigName)
```

AST · строки 48–76

```
51 Объявляет — FString JsonConfigFilename = FPaths::ProjectDir() / TEXT("Platforms/GDK/Config/OSS") / JsonConfigName;
52 Если (!FPaths::FileExists(JsonConfigFilename))
54   Записывает в JsonConfigFilename значение FPaths::ProjectDir() / TEXT("Config/Xbl") / JsonConfigName
56 Иначе
56   Если (ensureMsgf(!FPaths::FileExists(FPaths::ProjectDir() / TEXT("Config/Xbl") / JsonConfigName), TEXT("%s file found in both deprecated Platforms/GDK/Config/OSS and new Config/Xbl paths - remove the deprecated one"), JsonConfigName))
58     Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAchievementsGDK: Platforms/GDK/Config/OSS/ path for %s is deprecated - move it to Config/Xbl/"), JsonConfigName)
61 Объявляет — FString JsonText;
63 Если (!FFileHelper::LoadFileToString(JsonText, *JsonConfigFilename))
65   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAchievementsGDK: Failed to find json OSS achievements config: %s"), *JsonConfigFilename)
66   Возвращает false
69 Если (!AchievementsConfig.FromJson(JsonText))
71   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAchievementsGDK: Failed to parse json OSS achievements config: %s"), *JsonConfigFilename)
72   Возвращает false
75 Возвращает true
```

<a id="sym-539530"></a>

## FOnlineAchievementsGDK::TestEventsAndAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 78 · function

```
void FOnlineAchievementsGDK::TestEventsAndAchievements()
```

AST · строки 78–192

```
80 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
82 Вызывает check(Identity.IsValid())
84 Объявляет — uint64 PlayerXUID = 0;
85 Объявляет — FGDKContextHandle GDKContext;
87 Объявляет — bool bSuccess = false;
88 Объявляет — FGDKUserHandle TestUser = (Identity->GetCachedUsers())[0];
89 Если (TestUser.IsValid())
91   Записывает в GDKContext значение GDKSubsystem->GetGDKContext(TestUser)
92   Если (GDKContext.IsValid())
94     Записывает в bSuccess значение SUCCEEDED(XUserGetId(TestUser, &PlayerXUID))
98 Если (!bSuccess)
100   Завершает вызов без значения
106 Объявляет — XblCallRoutedHandler ServiceCallHandler = [](XblServiceCallRoutedArgs args, void* context) { /* const char* HttpMethod = nullptr; const char* HttpUrl = nullptr; HCHttpCallRequestGetUrl(args.call, &HttpMethod, &HttpUrl); const char* HttpRequestBody = nullptr; HCHttpCallRequestGetRequestBodyString(args.call, &HttpRequestBody); uint32 HttpStatusCode = 0; HCHttpCallResponseGetStatusCode(args.call, &HttpStatusCode); const char* HttpResponseBody = nullptr; HCHttpCallResponseGetResponseString(args.call, &HttpResponseBody); UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("[URL]: %s %s"), UTF8_TO_TCHAR(HttpMethod), UTF8_TO_TCHAR(HttpUrl)); if (HttpRequestBody) { UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("[RequestBody]: %s"), UTF8_TO_TCHAR(HttpRequestBody)); } UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("")); UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("[Response]: %d %s"), HttpStatusCode, UTF8_TO_TCHAR(HttpResponseBody)); UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("")); */ };
133 Объявляет — XblFunctionContext ServiceCallContext = XblAddServiceCallRoutedHandler(ServiceCallHandler, this);
135 Объявляет — FOnlineEventsGDK * EventInterface = (FOnlineEventsGDK*)GDKSubsystem->GetEventsInterface().Get();
137 Объявляет — FUniqueNetIdGDKRef PlayerId = FUniqueNetIdGDK::Create(PlayerXUID);
141 Объявляет — FOnlineEventParms Parms;
143 Вызывает Parms.Add(TEXT("GameplayModeId"), FVariantData((int32)1))
144 Вызывает Parms.Add(TEXT("DifficultyLevelId"), FVariantData((int32)1))
145 Вызывает Parms.Add(TEXT("MapName"), FVariantData(FString("Highrise")))
147 Вызывает EventInterface->TriggerEvent(*PlayerId, TEXT("PlayerSessionStart"), Parms)
152 Объявляет — FOnlineEventParms Parms;
154 Вызывает Parms.Add(TEXT("SectionId"), FVariantData((int32)0))
155 Вызывает Parms.Add(TEXT("GameplayModeId"), FVariantData((int32)0))
156 Вызывает Parms.Add(TEXT("DifficultyLevelId"), FVariantData((int32)0))
157 Вызывает Parms.Add(TEXT("PlayerRoleId"), FVariantData((int32)0))
158 Вызывает Parms.Add(TEXT("PlayerWeaponId"), FVariantData((int32)0))
159 Вызывает Parms.Add(TEXT("EnemyRoleId"), FVariantData((int32)0))
160 Вызывает Parms.Add(TEXT("KillTypeId"), FVariantData((int32)0))
161 Вызывает Parms.Add(TEXT("LocationX"), FVariantData((float)0))
162 Вызывает Parms.Add(TEXT("LocationY"), FVariantData((float)0))
163 Вызывает Parms.Add(TEXT("LocationZ"), FVariantData((float)0))
164 Вызывает Parms.Add(TEXT("EnemyWeaponId"), FVariantData((int32)0))
166 Вызывает EventInterface->TriggerEvent(*PlayerId, TEXT("KillOponent"), Parms)
171 Объявляет — FOnlineEventParms Parms;
172 Вызывает Parms.Add(TEXT("AchievementIndex"), FVariantData((int32)9))
176 Вызывает EventInterface->TriggerEvent(*PlayerId, TEXT("TempActivateAchiement"), Parms)
181 Объявляет — FOnlineEventParms Parms;
183 Вызывает Parms.Add(TEXT("GameplayModeId"), FVariantData((int32)1))
184 Вызывает Parms.Add(TEXT("DifficultyLevelId"), FVariantData((int32)1))
185 Вызывает Parms.Add(TEXT("ExitStatusId"), FVariantData((int32)0))
186 Вызывает Parms.Add(TEXT("MapName"), FVariantData(FString("Highrise")))
187 Вызывает Parms.Add(TEXT("PlayerScore"), FVariantData((int32)0))
188 Вызывает Parms.Add(TEXT("PlayerWon"), FVariantData((bool)false))
190 Вызывает EventInterface->TriggerEvent(*PlayerId, TEXT("PlayerSessionEnd"), Parms)
```

<a id="sym-539531"></a>

## FOnlineAchievementsGDK::TestEventsAndAchievements::__anon76d1f42b0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 107 · function

```
FOnlineAchievementsGDK::TestEventsAndAchievements::__anon76d1f42b0102(XblServiceCallRoutedArgs args, void* context)
```

Лямбда AST · строки 107–131

```
106 Захват лямбды — []
107 Пустое тело функции.
```

<a id="sym-539532"></a>

## FOnlineAchievementsGDK::WriteAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 194 · function

```
void FOnlineAchievementsGDK::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

AST · строки 194–224

```
196 Объявляет — FUniqueNetIdGDKRef GDKId = StaticCastSharedRef<const FUniqueNetIdGDK>(PlayerId.AsShared());
197 Если (!GDKId->IsValid())
199   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
200   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAchievementsGDK_WriteAchievements_Delegate)
201   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
202   Завершает вызов без значения
205 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(PlayerId);
206 Если (!GDKContext.IsValid())
208   Записывает в WriteObject->WriteState значение EOnlineAsyncTaskState::Failed
209   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
210   Завершает вызов без значения
213 Объявляет — bool bResult = true;
215 Объявляет — const IOnlineEventsPtr EventInterface = GDKSubsystem->GetEventsInterface();
216 Вызывает check(EventInterface.IsValid())
218 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
219 Вызывает check(Identity.IsValid())
221 Объявляет — FGDKUserHandle GDKUser = Identity->GetUserForUniqueNetId(*GDKId);
223 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKWriteAchievements>(GDKSubsystem, GDKContext, GDKId, WriteObject, Delegate)
```

<a id="sym-539533"></a>

## FOnlineAchievementsGDK::QueryAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 226 · function

```
void FOnlineAchievementsGDK::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST с фрагментами · строки 226–242

```
228 Фрагмент с неоднозначным синтаксисом — check(GDKSubsystem) const
230 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
231 Если (!Identity.IsValid())
233   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAchievementsGDK_QueryAchievements_Delegate)
234   Вызывает Delegate.ExecuteIfBound(PlayerId, false)
235   Завершает вызов без значения
238 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(PlayerId);
239 Объявляет — FGDKUserHandle GDKUser = Identity->GetUserForUniqueNetId(*GDKUserId);
240 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKUser);
241 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryAchievements>(GDKSubsystem, GDKContext, GDKUserId, FOnQueryGDKAchievementCompleteDelegate::CreateThreadSafeSP(this, &FOnlineAchievementsGDK::HandleQueryGDKAchievementComplete, Delegate))
```

<a id="sym-539534"></a>

## FOnlineAchievementsGDK::HandleQueryGDKAchievementComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 244 · function

```
void FOnlineAchievementsGDK::HandleQueryGDKAchievementComplete(const FUniqueNetId & PlayerNetId,bool bIsSuccess,const TArray<XblAchievement> & AchievementArray,FOnQueryAchievementsCompleteDelegate Delegate)
```

AST · строки 244–297

```
246 Объявляет — FOnlineAchievementsGDKPtr GDKSubsystemAchievements = GDKSubsystem->GetAchievementsInterfaceGDK();
247 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(PlayerNetId);
249 Если (GDKSubsystemAchievements.IsValid() && bIsSuccess)
251   Объявляет — TArray< FOnlineAchievement > AchievementsForPlayer;
253   Перебор — for (const XblAchievement& GDKAchievement : AchievementArray)
255     Объявляет — FOnlineAchievement OnlineAchievement;
259     Записывает в OnlineAchievement.Id значение GetAchievementNameFromId(FCString::Atoi(UTF8_TO_TCHAR(GDKAchievement.id)))
260     Если (GDKAchievement.progressState == XblAchievementProgressState::Achieved)
262       Записывает в OnlineAchievement.Progress значение 100
264     Иначе
264       Если (CVarXboxAchievementProgressEnabled.GetValueOnAnyThread() && GDKSubsystemAchievements->AchievementMode == EGDKAchievementMode::Mode2017 && GDKAchievement.progression.requirementsCount == 1 && GDKAchievement.progression.requirements != nullptr)
267         Записывает в OnlineAchievement.Progress значение FMath::Clamp(FCString::Atoi(UTF8_TO_TCHAR(GDKAchievement.progression.requirements[0].currentProgressValue)), 0, 100)
269       Иначе
271         Записывает в OnlineAchievement.Progress значение 0
273     Вызывает AchievementsForPlayer.Add(OnlineAchievement)
274     Объявляет — FOnlineAchievementDesc Desc;
277     Записывает в Desc.Title значение FText::FromString(UTF8_TO_TCHAR(GDKAchievement.name))
278     Записывает в Desc.LockedDesc значение FText::FromString(UTF8_TO_TCHAR(GDKAchievement.lockedDescription))
279     Записывает в Desc.UnlockedDesc значение FText::FromString(UTF8_TO_TCHAR(GDKAchievement.unlockedDescription))
280     Записывает в Desc.bIsHidden значение GDKAchievement.isSecret
281     Записывает в Desc.UnlockTime значение FDateTime(1601, 1, 1) + FTimespan((int64)GDKAchievement.progression.timeUnlocked)
284     Вызывает GDKSubsystemAchievements->AchievementDescriptions.Add(OnlineAchievement.Id, Desc)
288   Вызывает GDKSubsystemAchievements->PlayerAchievements.Add(GDKUserId, AchievementsForPlayer)
289   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAchievementsGDK_HandleQueryGDKAchievementComplete_Delegate)
290   Вызывает Delegate.ExecuteIfBound(PlayerNetId, true)
292 Иначе
294   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineAchievementsGDK_HandleQueryGDKAchievementComplete_Delegate)
295   Вызывает Delegate.ExecuteIfBound(PlayerNetId, false)
```

<a id="sym-539535"></a>

## FOnlineAchievementsGDK::QueryAchievementDescriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 299 · function

```
void FOnlineAchievementsGDK::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

Передаёт управление QueryAchievements с аргументами PlayerId, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 299–303

```
302 Вызывает QueryAchievements(PlayerId, Delegate)
```

<a id="sym-539536"></a>

## FOnlineAchievementsGDK::GetCachedAchievement

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 305 · function

```
EOnlineCachedResult::Type FOnlineAchievementsGDK::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

AST · строки 305–326

```
307 Объявляет — TArray<FOnlineAchievement>* AchievementsPtr = PlayerAchievements.Find(PlayerId.AsShared());
309 Если (AchievementsPtr == nullptr)
311   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("GDK achievements have not been read for player %s"), *PlayerId.ToString())
312   Возвращает EOnlineCachedResult::NotFound
315 Объявляет — const TArray<FOnlineAchievement>& Achievements = *AchievementsPtr;
316 Перебор — for (const FOnlineAchievement& Achievement : Achievements)
318   Если (Achievement.Id == AchievementId)
320     Записывает в OutAchievement значение Achievement
321     Возвращает EOnlineCachedResult::Success
325 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-539537"></a>

## FOnlineAchievementsGDK::GetCachedAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 328 · function

```
EOnlineCachedResult::Type FOnlineAchievementsGDK::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

AST · строки 328–341

```
330 Объявляет — TArray<FOnlineAchievement>* AchievementsPtr = PlayerAchievements.Find(PlayerId.AsShared());
332 Если (AchievementsPtr == nullptr)
334   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("GDK achievements have not been read for player %s"), *PlayerId.ToString())
335   Возвращает EOnlineCachedResult::NotFound
338 Записывает в OutAchievements значение *AchievementsPtr
340 Возвращает EOnlineCachedResult::Success
```

<a id="sym-539538"></a>

## FOnlineAchievementsGDK::GetCachedAchievementDescription

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 343 · function

```
EOnlineCachedResult::Type FOnlineAchievementsGDK::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

AST · строки 343–355

```
345 Объявляет — FOnlineAchievementDesc* AchievementDesc = AchievementDescriptions.Find(AchievementId);
347 Если (AchievementDesc == nullptr)
349   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("GDK achievements have not been read for id: %s"), *AchievementId)
350   Возвращает EOnlineCachedResult::NotFound
353 Записывает в OutAchievementDesc значение *AchievementDesc
354 Возвращает EOnlineCachedResult::Success
```

<a id="sym-539539"></a>

## FOnlineAchievementsGDK::ResetAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 358 · function

```
bool FOnlineAchievementsGDK::ResetAchievements(const FUniqueNetId & PlayerId)
```

AST · строки 358–362

```
360 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Resetting achievements not supported on GDK. Use Xbox Player Data Reset tool. "))
361 Возвращает false
```

<a id="sym-539540"></a>

## FOnlineAchievementsGDK::GetAchievementModeFromConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.cpp, строка 365 · function

```
void FOnlineAchievementsGDK::GetAchievementModeFromConfig()
```

AST · строки 365–390

```
368 Объявляет — FString AchievementModeString;
369 Если (GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("AchievementMode"), AchievementModeString, GEngineIni))
371   Если (AchievementModeString.Contains(TEXT("2013")))
373     Записывает в AchievementMode значение EGDKAchievementMode::Mode2013
375   Иначе
375     Если (AchievementModeString.Contains(TEXT("2017")))
377       Записывает в AchievementMode значение EGDKAchievementMode::Mode2017
379     Иначе
381       Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("FOnlineAchievementsGDK: invalid configuration value \"%s\" for AchievementMode."), *AchievementModeString)
384   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Log, TEXT("FOnlineAchievementsGDK: AchievementMode set to \"%d\""), static_cast<int32>(AchievementMode))
386 Иначе
388   Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Log, TEXT("FOnlineAchievementsGDK: No AchievementMode set; defaulting AchievementMode to \"%d\""), static_cast<int32>(AchievementMode))
```

<a id="sym-539541"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 46 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryGDKAchievementCompleteDelegate,const FUniqueNetId &,bool,const TArray<XblAchievement> &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKAchievementCompleteDelegate,const FUniqueNetId &,bool,const TArray<XblAchievement> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-539542"></a>

## FOnlineAchievementsGDK::GetAchievementModeFromConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 55 · prototype

```
void FOnlineAchievementsGDK::GetAchievementModeFromConfig()
```

[Разбор связанной реализации](symbols-0540.md#sym-539540)

<a id="sym-539543"></a>

## FOnlineAchievementsGDK::LoadAndInitFromJsonConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 56 · prototype

```
bool FOnlineAchievementsGDK::LoadAndInitFromJsonConfig(const TCHAR * JsonConfigName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539529)

<a id="sym-539544"></a>

## FOnlineAchievementsGDK::TestEventsAndAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 57 · prototype

```
void FOnlineAchievementsGDK::TestEventsAndAchievements()
```

[Разбор связанной реализации](symbols-0540.md#sym-539530)

<a id="sym-539545"></a>

## FOnlineAchievementsGDK::WriteAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 84 · prototype

```
void FOnlineAchievementsGDK::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate=FOnAchievementsWrittenDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539532)

Комментарий исходника

```
~ Begin IOnlineAchievements Interface
```

<a id="sym-539546"></a>

## FOnlineAchievementsGDK::QueryAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 85 · prototype

```
void FOnlineAchievementsGDK::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539533)

<a id="sym-539547"></a>

## FOnlineAchievementsGDK::QueryAchievementDescriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 86 · prototype

```
void FOnlineAchievementsGDK::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539535)

<a id="sym-539548"></a>

## FOnlineAchievementsGDK::GetCachedAchievement

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 87 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsGDK::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

[Разбор связанной реализации](symbols-0540.md#sym-539536)

<a id="sym-539549"></a>

## FOnlineAchievementsGDK::GetCachedAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 88 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsGDK::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

[Разбор связанной реализации](symbols-0540.md#sym-539537)

<a id="sym-539550"></a>

## FOnlineAchievementsGDK::GetCachedAchievementDescription

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 89 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsGDK::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

[Разбор связанной реализации](symbols-0540.md#sym-539538)

<a id="sym-539551"></a>

## FOnlineAchievementsGDK::ResetAchievements

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 91 · prototype

```
bool FOnlineAchievementsGDK::ResetAchievements(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539539)

<a id="sym-539552"></a>

## FOnlineAchievementsGDK::FOnlineAchievementsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 100 · prototype

```
FOnlineAchievementsGDK::FOnlineAchievementsGDK(class FOnlineSubsystemGDK * InSubsystem)
```

[Разбор связанной реализации](symbols-0540.md#sym-539527)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-539553"></a>

## FOnlineAchievementsGDK::~FOnlineAchievementsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 106 · prototype

```
FOnlineAchievementsGDK::~FOnlineAchievementsGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539528)

Комментарий исходника

```
Default destructor
```

<a id="sym-539554"></a>

## FOnlineAchievementsGDK::GetAchievementIdFromName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 108 · function

```
int32 FOnlineAchievementsGDK::GetAchievementIdFromName(const FString & AchievementName)
```

AST · строки 108–117

```
110 Если (AchievementsConfig.AchievementMap.Num() == 0)
112   Вызывает LoadAndInitFromJsonConfig(TEXT("Achievements.json"))
115 Объявляет — int32* AchievementId = AchievementsConfig.AchievementMap.Find(AchievementName);
116 Возвращает AchievementId ? *AchievementId : INVALID_ACHIEVEMENT_ID
```

<a id="sym-539555"></a>

## FOnlineAchievementsGDK::GetAchievementNameFromId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 120 · function

```
const FString & FOnlineAchievementsGDK::GetAchievementNameFromId(int32 AchievementId)
```

Границы Ctags · строки 120–130

```
122 Если (AchievementsConfig.AchievementMap.Num() == 0)
124   Вызывает LoadAndInitFromJsonConfig(TEXT("Achievements.json"))
127 Объявляет — static const FString NoAchievment=FString("No Mathing achievement");
128 Объявляет — const FString* AchievementName = AchievementsConfig.AchievementMap.FindKey(AchievementId);
129 Возвращает AchievementName ? *AchievementName : NoAchievment
```

<a id="sym-539556"></a>

## FOnlineAchievementsGDK::GetAchievementEventName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 132 · function

```
const FString & FOnlineAchievementsGDK::GetAchievementEventName()
```

Границы Ctags · строки 132–140

```
134 Если (AchievementsConfig.AchievementMap.Num() == 0)
136   Вызывает LoadAndInitFromJsonConfig(TEXT("Achievements.json"))
139 Возвращает AchievementsConfig.AchievementEventName
```

<a id="sym-539557"></a>

## FOnlineAchievementsGDK::HandleQueryGDKAchievementComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 142 · prototype

```
void FOnlineAchievementsGDK::HandleQueryGDKAchievementComplete(const FUniqueNetId & PlayerNetId,bool isSuccess,const TArray<XblAchievement> & AchievementArray,FOnQueryAchievementsCompleteDelegate Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539534)

<a id="sym-539558"></a>

## FOnlineAchievementsGDK::FAsyncEventQueryCompleted::FAsyncEventQueryCompleted

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 151 · function

```
FOnlineAchievementsGDK::FAsyncEventQueryCompleted::FAsyncEventQueryCompleted()
```

AST · строки 151–155

```
152 Инициализирует — : FOnlineAsyncEvent(nullptr) , PlayerId(FUniqueNetIdGDK::EmptyId())
154 Пустое тело функции.
```

<a id="sym-539559"></a>

## FOnlineAchievementsGDK::FAsyncEventQueryCompleted::FAsyncEventQueryCompleted

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 177 · function

```
FOnlineAchievementsGDK::FAsyncEventQueryCompleted::FAsyncEventQueryCompleted(FOnlineSubsystemGDK * InGDKSubsystem,const FUniqueNetIdGDKRef & InPlayerId,const TArray<XblAchievement * > & InAchievements,bool InWasSuccessful,const FOnQueryAchievementsCompleteDelegate & InDelegate)
```

AST · строки 177–184

```
178 Инициализирует — : FOnlineAsyncEvent(InGDKSubsystem) , PlayerId(InPlayerId) , Achievements(InAchievements) , bWasSuccessful(InWasSuccessful) , Delegate(InDelegate)
183 Пустое тело функции.
```

<a id="sym-539560"></a>

## FOnlineAchievementsGDK::FAsyncEventQueryCompleted::Finalize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 186 · prototype

```
void FOnlineAchievementsGDK::FAsyncEventQueryCompleted::Finalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-539561"></a>

## FOnlineAchievementsGDK::FAsyncEventQueryCompleted::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 187 · prototype

```
FString FOnlineAchievementsGDK::FAsyncEventQueryCompleted::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-539562"></a>

## FOnlineAchievementsGDK::FAsyncEventQueryCompleted::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 188 · prototype

```
void FOnlineAchievementsGDK::FAsyncEventQueryCompleted::TriggerDelegates()
```

Реализация для этой записи пока не установлена.

<a id="sym-539563"></a>

## FOnlineAchievementsGDK::ProcessGetAchievementsResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAchievementsInterfaceGDK.h, строка 192 · prototype

```
void FOnlineAchievementsGDK::ProcessGetAchievementsResults(const TArray<XblAchievement * > & AllAchievements,FUniqueNetIdGDKRef UserGDK,const FOnQueryAchievementsCompleteDelegate Delegate)
```

Комментарий исходника

```
Process the AchievementsResult and query for the next "page" of results if necessary
```

<a id="sym-539564"></a>

## FOnlineAsyncTaskManagerGDK::~FOnlineAsyncTaskManagerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.cpp, строка 10 · function

```
FOnlineAsyncTaskManagerGDK::~FOnlineAsyncTaskManagerGDK()
```

Передаёт управление OnlineTasksQueue.CancelPendingTasksAndDestroyQueue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–14

```
13 Вызывает OnlineTasksQueue.CancelPendingTasksAndDestroyQueue()
```

<a id="sym-539565"></a>

## FOnlineAsyncTaskManagerGDK::OnlineTick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.cpp, строка 16 · function

```
void FOnlineAsyncTaskManagerGDK::OnlineTick()
```

AST · строки 16–20

```
18 Вызывает check(GDKSubsystem)
19 Вызывает check(FPlatformTLS::GetCurrentThreadId() == OnlineThreadId)
```

<a id="sym-539566"></a>

## FOnlineAsyncTaskGDK::FOnlineAsyncTaskGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.cpp, строка 22 · function

```
FOnlineAsyncTaskGDK::FOnlineAsyncTaskGDK(FOnlineSubsystemGDK * const InGDKSubsystem,const FString & InAsyncTaskName,const int32 InUserIndex)
```

AST · строки 22–34

```
23 Инициализирует — : FOnlineAsyncTaskBasic(InGDKSubsystem) , UserIndex(InUserIndex) , AsyncTaskName(InAsyncTaskName)
27 Записывает в AsyncBlock значение CreateAsyncBlock()
29 Объявляет — double Timeout = 0.0f;
30 Если (GConfig->GetDouble(TEXT("GDKTaskTimeouts"), *AsyncTaskName, Timeout, GEngineIni))
32   Записывает в TimeoutInSeconds значение Timeout
```

<a id="sym-539567"></a>

## FOnlineAsyncTaskGDK::CreateAsyncBlock

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.cpp, строка 36 · function

```
FGDKAsyncBlockPtr FOnlineAsyncTaskGDK::CreateAsyncBlock(void * UserData,FGDKAsyncBlockDelegate Delegate)
```

AST · строки 36–42

```
38 Объявляет — FGDKAsyncBlockPtr LocalAsyncBlock = MakeShared<FGDKAsyncBlock>(UserData, Delegate);
39 Записывает в LocalAsyncBlock->GetInnerBlockForGDKAPI()->queue значение Subsystem->GetAsyncTaskManager()->GetGDKTaskQueue()
40 Вызывает AsyncBlocks.Add(LocalAsyncBlock)
41 Возвращает LocalAsyncBlock
```

<a id="sym-539568"></a>

## FOnlineAsyncTaskGDK::~FOnlineAsyncTaskGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.cpp, строка 45 · function

```
FOnlineAsyncTaskGDK::~FOnlineAsyncTaskGDK()
```

AST · строки 45–52

```
47 Перебор — for (FGDKAsyncBlockPtr AsyncBlockLocal : AsyncBlocks)
49   Вызывает checkf(!AsyncBlockLocal.IsValid() || XAsyncGetStatus(AsyncBlockLocal->GetInnerBlockForGDKAPI(), false) != E_PENDING, TEXT("[FOnlineAsyncTaskGDK::~FOnlineAsyncTaskGDK] AsyncBlock still pending on AsyncTask destruction for task %s"), *AsyncTaskName)
```

<a id="sym-539569"></a>

## FOnlineAsyncTaskGDK::CancelWhenTimeout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.cpp, строка 54 · function

```
void FOnlineAsyncTaskGDK::CancelWhenTimeout()
```

AST · строки 54–65

```
56 Если (TimeoutInSeconds.IsSet() && !bIsComplete && !bCancelled && GetElapsedTime() > TimeoutInSeconds.GetValue())
58   Вызывает UE_LOG_ONLINE(Warning, TEXT("Async task '%s' timed out in %.2f seconds, cancelling it..."), *ToString(), GetElapsedTime())
59   Записывает в bCancelled значение true
60   Перебор — for (FGDKAsyncBlockPtr AsyncBlockPtr : AsyncBlocks)
62     Вызывает XAsyncCancel(*AsyncBlockPtr)
```

<a id="sym-539570"></a>

## FOnlineAsyncTaskGDK::FOnlineAsyncTaskGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 39 · prototype

```
FOnlineAsyncTaskGDK::FOnlineAsyncTaskGDK()
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-539571"></a>

## FOnlineAsyncTaskGDK::FOnlineAsyncTaskGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 41 · prototype

```
FOnlineAsyncTaskGDK::FOnlineAsyncTaskGDK(FOnlineSubsystemGDK * const InGDKSubsystem,const FString & InAsyncTaskName,const int32 InUserIndex=-1)
```

[Разбор связанной реализации](symbols-0540.md#sym-539566)

<a id="sym-539572"></a>

## FOnlineAsyncTaskGDK::~FOnlineAsyncTaskGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 43 · prototype

```
FOnlineAsyncTaskGDK::~FOnlineAsyncTaskGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539568)

<a id="sym-539573"></a>

## FOnlineAsyncTaskGDK::ProcessResults

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 45 · function

```
void FOnlineAsyncTaskGDK::ProcessResults()
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-539574"></a>

## FOnlineAsyncTaskGDK::CreateAsyncBlock

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 50 · prototype

```
FGDKAsyncBlockPtr FOnlineAsyncTaskGDK::CreateAsyncBlock(void * UserData,FGDKAsyncBlockDelegate Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539567)

Комментарий исходника

```
Create a new async block for an async GDK call.
```

<a id="sym-539575"></a>

## FOnlineAsyncTaskGDK::RemoveAsyncBlock

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 55 · function

```
void FOnlineAsyncTaskGDK::RemoveAsyncBlock(FGDKAsyncBlockPtr InAsyncBlock)
```

AST · строки 55–61

```
57 Если (InAsyncBlock.IsValid())
59   Вызывает AsyncBlocks.Remove(InAsyncBlock)
```

<a id="sym-539576"></a>

## FOnlineAsyncTaskGDK::FindAsyncBlock

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 63 · function

```
FGDKAsyncBlockPtr FOnlineAsyncTaskGDK::FindAsyncBlock(XAsyncBlock * InAsyncBlock)
```

AST · строки 63–74

```
65 Перебор — for (FGDKAsyncBlockPtr AsyncBlockPtr : AsyncBlocks)
67   Если (AsyncBlockPtr->GetInnerBlockForGDKAPI() == InAsyncBlock)
69     Возвращает AsyncBlockPtr
73 Возвращает nullptr
```

<a id="sym-539577"></a>

## FOnlineAsyncTaskGDK::CreateAsyncBlock

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 79 · function

```
FGDKAsyncBlockPtr FOnlineAsyncTaskGDK::CreateAsyncBlock()
```

AST · строки 79–84

```
81 Возвращает CreateAsyncBlock(nullptr, [this](FGDKAsyncBlock* LambdaAsyncBlock) { ProcessResults(); })
```

<a id="sym-539578"></a>

## FOnlineAsyncTaskGDK::CreateAsyncBlock::__anon48881cef0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 81 · function

```
FOnlineAsyncTaskGDK::CreateAsyncBlock::__anon48881cef0102(FGDKAsyncBlock* LambdaAsyncBlock)
```

Лямбда AST · строки 81–83

```
81 Захват лямбды — [this]
82 Вызывает ProcessResults()
```

<a id="sym-539579"></a>

## FOnlineAsyncTaskGDK::Initialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 89 · function

```
void FOnlineAsyncTaskGDK::Initialize()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-539580"></a>

## FOnlineAsyncTaskGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 96 · function

```
void FOnlineAsyncTaskGDK::Tick()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-539581"></a>

## FOnlineAsyncTaskGDK::CancelWhenTimeout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 103 · prototype

```
void FOnlineAsyncTaskGDK::CancelWhenTimeout()
```

[Разбор связанной реализации](symbols-0540.md#sym-539569)

Комментарий исходника

```
Cancel when timeout if timeout is set for this task
```

<a id="sym-539582"></a>

## FOnlineAsyncTaskManagerGDK::FOnlineAsyncTaskManagerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 124 · function

```
FOnlineAsyncTaskManagerGDK::FOnlineAsyncTaskManagerGDK(FOnlineSubsystemGDK * InOnlineSubsystem)
```

AST · строки 124–127

```
125 Инициализирует — : GDKSubsystem(InOnlineSubsystem)
126 Пустое тело функции.
```

<a id="sym-539583"></a>

## FOnlineAsyncTaskManagerGDK::GetGDKTaskQueue

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 129 · function

```
XTaskQueueHandle FOnlineAsyncTaskManagerGDK::GetGDKTaskQueue()
```

Возвращает результат OnlineTasksQueue.GetQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает OnlineTasksQueue.GetQueue()
```

<a id="sym-539584"></a>

## FOnlineAsyncTaskManagerGDK::~FOnlineAsyncTaskManagerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 131 · prototype

```
FOnlineAsyncTaskManagerGDK::~FOnlineAsyncTaskManagerGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539564)

<a id="sym-539585"></a>

## FOnlineAsyncTaskManagerGDK::OnlineTick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineAsyncTaskManagerGDK.h, строка 134 · prototype

```
void FOnlineAsyncTaskManagerGDK::OnlineTick()
```

[Разбор связанной реализации](symbols-0540.md#sym-539565)

Комментарий исходника

```
FOnlineAsyncTaskManager
```

<a id="sym-539586"></a>

## FOnlineEventsGDK::FOnlineEventsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.cpp, строка 18 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FOnlineEventsGDK::FOnlineEventsGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 18–21

```
18 Инициализирует — : Subsystem( InSubsystem )
20 Пустое тело функции.
```

<a id="sym-539587"></a>

## FOnlineEventsGDK::TriggerEvent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.cpp, строка 23 · function

```
bool FOnlineEventsGDK::TriggerEvent(const FUniqueNetId & PlayerId,const TCHAR * EventName,const FOnlineEventParms & Parms)
```

AST · строки 23–146

```
25 Если (XGameRuntimeIsFeatureAvailable(XGameRuntimeFeature::XGameEvent) == false)
27   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineEventsGDK::TriggerEvent: Event System not Available"))
28   Возвращает false
31 Если (!PlayerId.IsValid())
33   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineEventsGDK::TriggerEvent: Invalid UniqueNetId"))
34   Возвращает false
37 Если (EventName == nullptr)
39   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineEventsGDK::TriggerEvent: Invalid Event Name"))
40   Возвращает false
43 Объявляет — FUniqueNetIdGDKRef GDKPlayerId = FUniqueNetIdGDK::Cast(PlayerId);
44 Объявляет — FGDKContextHandle GDKContext = Subsystem->GetGDKContext(*GDKPlayerId);
45 Если (!GDKContext.IsValid())
47   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineEventsGDK::TriggerEvent: Cannot find GDK context for player id"))
48   Возвращает false
51 Объявляет — FGuid PlayerSessionId;
52 Объявляет — FGuid* FoundPlayerSessionId = PlayerSessionIds.Find(GDKPlayerId);
53 Если (FoundPlayerSessionId)
55   Записывает в PlayerSessionId значение *FoundPlayerSessionId
58 Объявляет — TSharedRef<FJsonObject> JsonObject(new FJsonObject());
59 Вызывает JsonObject->SetStringField(TEXT("MultiplayerCorrelationId"), PlayerSessionId.ToString(EGuidFormats::DigitsWithHyphens))
61 Перебор — for (const TPair< FString, FVariantData >& Pair : Parms)
63   Объявляет — EOnlineKeyValuePairDataType::Type ValueType = Pair.Value.GetType();
64   Объявляет — const FString& FieldName = Pair.Key;
65   Выбор ветви — switch (ValueType)
67     Ветка EOnlineKeyValuePairDataType::Type::Int32
69       Объявляет — int32 TypedValue;
70       Вызывает Pair.Value.GetValue(TypedValue)
71       Вызывает JsonObject->SetNumberField(FieldName, static_cast<double>(TypedValue))
72       Выходит из ближайшего цикла или switch — break;
74     Ветка EOnlineKeyValuePairDataType::Type::UInt32
76       Объявляет — uint32 TypedValue;
77       Вызывает Pair.Value.GetValue(TypedValue)
78       Вызывает JsonObject->SetNumberField(FieldName, static_cast<double>(TypedValue))
79       Выходит из ближайшего цикла или switch — break;
81     Ветка EOnlineKeyValuePairDataType::Type::Int64
83       Объявляет — int64 TypedValue;
84       Вызывает Pair.Value.GetValue(TypedValue)
85       Вызывает JsonObject->SetNumberField(FieldName, static_cast<double>(TypedValue))
86       Выходит из ближайшего цикла или switch — break;
88     Ветка EOnlineKeyValuePairDataType::Type::UInt64
90       Объявляет — uint64 TypedValue;
91       Вызывает Pair.Value.GetValue(TypedValue)
92       Вызывает JsonObject->SetNumberField(FieldName, static_cast<double>(TypedValue))
93       Выходит из ближайшего цикла или switch — break;
95     Ветка EOnlineKeyValuePairDataType::Type::Float
97       Объявляет — float TypedValue;
98       Вызывает Pair.Value.GetValue(TypedValue)
99       Вызывает JsonObject->SetNumberField(FieldName, static_cast<double>(TypedValue))
100       Выходит из ближайшего цикла или switch — break;
102     Ветка EOnlineKeyValuePairDataType::Type::Double
104       Объявляет — double TypedValue;
105       Вызывает Pair.Value.GetValue(TypedValue)
106       Вызывает JsonObject->SetNumberField(FieldName, TypedValue)
107       Выходит из ближайшего цикла или switch — break;
109     Ветка EOnlineKeyValuePairDataType::Type::String
111       Объявляет — FString TypedValue;
112       Вызывает Pair.Value.GetValue(TypedValue)
113       Вызывает JsonObject->SetStringField(FieldName, TypedValue)
114       Выходит из ближайшего цикла или switch — break;
116     Ветка EOnlineKeyValuePairDataType::Type::Bool
118       Объявляет — bool TypedValue;
119       Вызывает Pair.Value.GetValue(TypedValue)
120       Вызывает JsonObject->SetBoolField(FieldName, TypedValue)
121       Выходит из ближайшего цикла или switch — break;
123     Ветка default
125       Вызывает UE_LOG_ONLINE_EVENTS(Warning, TEXT("FOnlineEventsGDK::TriggerEvent: [%s] Unsupported argument type %d for field %s."), EventName, ValueType, *FieldName)
126       Возвращает false
131 Объявляет — FString DimensionsJson;
132 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&DimensionsJson);
133 Вызывает FJsonSerializer::Serialize(JsonObject, JsonWriter)
134 Вызывает JsonWriter->Close()
136 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
137 Объявляет — HRESULT Result = XblEventsWriteInGameEvent(GDKContext, TCHAR_TO_UTF8(EventName), TCHAR_TO_UTF8(*DimensionsJson), "{}");
138 Если (Result != S_OK)
140   Вызывает UE_LOG_ONLINE_EVENTS(VeryVerbose, TEXT("FOnlineEventsGDK::TriggerEvent: XblEventsWriteInGameEvent Failed for event: %s"), *FString(EventName))
141   Возвращает false
144 Вызывает UE_LOG_ONLINE_EVENTS(VeryVerbose, TEXT("FOnlineEventsGDK::TriggerEvent: XblEventsWriteInGameEvent Succeeded for event: %s"), *FString(EventName))
145 Возвращает true
```

<a id="sym-539588"></a>

## FOnlineEventsGDK::SetPlayerSessionId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.cpp, строка 148 · function

```
void FOnlineEventsGDK::SetPlayerSessionId(const FUniqueNetId & PlayerId,const FGuid & PlayerSessionId)
```

AST · строки 148–151

```
150 Вызывает PlayerSessionIds.Add(PlayerId.AsShared(), PlayerSessionId)
```

<a id="sym-539589"></a>

## FOnlineEventsGDK::FOnlineEventsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.h, строка 18 · prototype

```
FOnlineEventsGDK::FOnlineEventsGDK(FOnlineSubsystemGDK * InSubsystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-539590"></a>

## FOnlineEventsGDK::~FOnlineEventsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.h, строка 19 · prototype

```
FOnlineEventsGDK::~FOnlineEventsGDK()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539591"></a>

## FOnlineEventsGDK::TriggerEvent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.h, строка 28 · prototype

```
bool FOnlineEventsGDK::TriggerEvent(const FUniqueNetId & PlayerId,const TCHAR * EventName,const FOnlineEventParms & Parms)
```

[Разбор связанной реализации](symbols-0540.md#sym-539587)

Комментарий исходника

```
Calls an event

@param PlayerId	- Id of the player to call the event on
@param Name		- Name of requested event
@param Parms		- Parameters that will be passed directly to the event
```

<a id="sym-539592"></a>

## FOnlineEventsGDK::SetPlayerSessionId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineEventsInterfaceGDK.h, строка 30 · prototype

```
void FOnlineEventsGDK::SetPlayerSessionId(const FUniqueNetId & PlayerId,const FGuid & PlayerSessionId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539588)

<a id="sym-539593"></a>

## FOnlineExternalUIGDK::ShowLoginUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 38 · function

```
bool FOnlineExternalUIGDK::ShowLoginUI(const int32 ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 38–43

```
40 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKShowLoginUI>(GDKSubsystem, bAllowGuestLogin, FOnQueryGDKShowLoginUICompleteDelegate::CreateThreadSafeSP(this, &FOnlineExternalUIGDK::HandleShowLoginUIComplete, Delegate))
42 Возвращает true
```

<a id="sym-539594"></a>

## FOnlineExternalUIGDK::HandleShowLoginUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 45 · function

```
void FOnlineExternalUIGDK::HandleShowLoginUIComplete(bool bSuccess,HRESULT hResult,FGDKUserHandle GDKUser,FOnLoginUIClosedDelegate Delegate)
```

AST · строки 45–53

```
47 Вызывает GDKSubsystem->ExecuteNextTick([this, hResult, GDKUser, Delegate]() { // We want to wait 1 extra tick so that the input system has definitely be called before we tell the game to check // the user's state. Without the ExecuteNextTick, this can happen before the input system registers the user/controllers GDKSubsystem->CreateAndDispatchAsyncEvent<FAsyncEventAccountPickerClosed>(GDKSubsystem, hResult, GDKUser, Delegate); })
```

<a id="sym-539595"></a>

## FOnlineExternalUIGDK::HandleShowLoginUIComplete::__anon52efe1100102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 48 · function

```
FOnlineExternalUIGDK::HandleShowLoginUIComplete::__anon52efe1100102()
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [this, hResult, GDKUser, Delegate]
51 Вызывает GDKSubsystem->CreateAndDispatchAsyncEvent<FAsyncEventAccountPickerClosed>(GDKSubsystem, hResult, GDKUser, Delegate)
```

<a id="sym-539596"></a>

## FOnlineExternalUIGDK::ShowFriendsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 56 · function

```
bool FOnlineExternalUIGDK::ShowFriendsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-539597"></a>

## FOnlineExternalUIGDK::ShowInviteUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 61 · function

```
bool FOnlineExternalUIGDK::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

AST · строки 61–121

```
63 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
64 Вызывает check(Identity.IsValid())
66 Объявляет — FGDKUserHandle GDKUser = Identity->GetUserForPlatformUserId(LocalUserNum);
68 Если (!GDKUser)
70   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Couldn't find GDK user for LocalUserNum %d."), LocalUserNum)
71   Возвращает false
74 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKUser);
75 Если (!GDKContext)
77   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Couldn't find GDK context for LocalUserNum %d."), LocalUserNum)
78   Возвращает false
81 Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
83   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKMpaSendInvitesWithUI>(GDKSubsystem, GDKContext, GDKUser)
84   Возвращает true
87 Объявляет — TArray<uint64> UserArray;
88 Объявляет — uint64 GDKUserId;
89 Если (FAILED(XUserGetId(GDKUser, &GDKUserId)))
91   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Couldn't find XUID for LocalUserNum %d."), LocalUserNum)
92   Возвращает false
95 Вызывает UserArray.Add(GDKUserId)
97 Объявляет — FOnlineSessionGDKPtr GDKSession = StaticCastSharedPtr<FOnlineSessionGDK>(GDKSubsystem->GetSessionInterface());
98 Объявляет — FNamedOnlineSessionPtr Session = GDKSession->GetNamedSessionPtr(SessionName);
99 Если (!Session.IsValid())
101   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Named session not found for %s session name. Can't send invite."), *SessionName.ToString())
102   Возвращает false
105 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(Session->SessionInfo);
106 Если (!GDKInfo.IsValid())
108   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: FOnlineSessionInfoMpsdGDK not valid for %s. Can't send invite."), *SessionName.ToString())
109   Возвращает false
112 Объявляет — FGDKMultiplayerSessionHandle GDKSessionHandle = GDKInfo->GetGDKMultiplayerSession();
113 Если (!GDKSessionHandle.IsValid())
115   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: GDKSessionHandle not valid for %s. Can't send invite."), *SessionName.ToString())
116   Возвращает false
119 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGetActivitiesForUsers>(GDKSubsystem, GDKContext, UserArray, FOnGetActivitiesForUsersCompleteDelegate::CreateThreadSafeSP(this, &FOnlineExternalUIGDK::HandleGetActivitiesForUsersComplete, GDKSessionHandle, GDKContext))
120 Возвращает true
```

<a id="sym-539598"></a>

## FOnlineExternalUIGDK::HandleGetActivitiesForUsersComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 123 · function

```
void FOnlineExternalUIGDK::HandleGetActivitiesForUsersComplete(const TArray<XblMultiplayerActivityDetails> & ActivityDetails,bool bIsSuccess,FGDKMultiplayerSessionHandle InGDKSession,FGDKContextHandle GDKContext)
```

AST · строки 123–150

```
125 Если (bIsSuccess && ActivityDetails.Num() > 0)
127   Объявляет — bool bFoundSessionMatch = false;
128   Перебор — for (const XblMultiplayerActivityDetails& CurActivityDetail : ActivityDetails)
130     Объявляет — const XblMultiplayerSessionReference* GDKSessionReference = XblMultiplayerSessionSessionReference(InGDKSession);
131     Объявляет — const XblMultiplayerSessionReference& CurrentSessionRef = CurActivityDetail.SessionReference;
132     Если (FString(GDKSessionReference->SessionName).Compare(FString(CurrentSessionRef.SessionName), ESearchCase::IgnoreCase) == 0)
134       Записывает в bFoundSessionMatch значение true
135       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKShowSendGameInvitesUI>(GDKSubsystem, GDKContext, InGDKSession, FOnQueryGDKShowSendGameInvitesUICompleteDelegate::CreateThreadSafeSP(this, &FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete))
136       Выходит из ближайшего цикла или switch — break;
139   Если (!bFoundSessionMatch)
141     Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: Could not find matching session. Can't send invite."))
142     Вызывает HandleShowSendGameInvitesUIComplete(false)
145 Иначе
147   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowInviteUI: User is not in a session. Can't send invite."))
148   Вызывает HandleShowSendGameInvitesUIComplete(false)
```

<a id="sym-539599"></a>

## FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 152 · function

```
void FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete(bool bIsSuccess)
```

AST · строки 152–159

```
154 Вызывает GDKSubsystem->ExecuteNextTick([this, bIsSuccess]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_HandleShowSendGameInvitesUIComplete_Delegate); TriggerOnExternalUIChangeDelegates(bIsSuccess); })
```

<a id="sym-539600"></a>

## FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete::__anon52efe1100202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 155 · function

```
FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete::__anon52efe1100202()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [this, bIsSuccess]
156 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_HandleShowSendGameInvitesUIComplete_Delegate)
157 Вызывает TriggerOnExternalUIChangeDelegates(bIsSuccess)
```

<a id="sym-539601"></a>

## FOnlineExternalUIGDK::ShowAchievementsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 161 · function

```
bool FOnlineExternalUIGDK::ShowAchievementsUI(int32 LocalUserNum)
```

AST · строки 161–183

```
163 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
164 Вызывает check(Identity.IsValid())
166 Объявляет — FGDKUserHandle GDKUser = Identity->GetUserForPlatformUserId(LocalUserNum);
168 Если (!GDKUser)
170   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowAchievementsUI: Couldn't find Live user for LocalUserNum %d."), LocalUserNum)
171   Возвращает false
174 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKUser);
175 Если (!GDKContext)
177   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowAchievementsUI: Couldn't find GDK context for LocalUserNum %d."), LocalUserNum)
178   Возвращает false
181 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKShowAchievementsUI>(GDKSubsystem, GDKContext, GDKUser, FOnQueryGDKShowAchievementsUICompleteDelegate::CreateThreadSafeSP(this, &FOnlineExternalUIGDK::HandleShowAchievementsUIComplete))
182 Возвращает true
```

<a id="sym-539602"></a>

## FOnlineExternalUIGDK::HandleShowAchievementsUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 185 · function

```
void FOnlineExternalUIGDK::HandleShowAchievementsUIComplete(bool bIsSuccess)
```

AST · строки 185–195

```
187 Если (bIsSuccess)
189   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("ShowAchievementsUI: Achievement task UI displaying."))
191 Иначе
193   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("ShowAchievementsUI: Achievement task UI failed. Not displaying."))
```

<a id="sym-539603"></a>

## FOnlineExternalUIGDK::ShowLeaderboardUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 197 · function

```
bool FOnlineExternalUIGDK::ShowLeaderboardUI(const FString & LeaderboardName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-539604"></a>

## FOnlineExternalUIGDK::ShowWebURL

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 202 · function

```
bool FOnlineExternalUIGDK::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

AST · строки 202–228

```
204 Если (ShowWebUrlRequest.WaitForProtocolActivationTimeRemaining > 0.0f)
207   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("FOnlineExternalUILive::ShowWebURL: Abandoning wait for previous ShowWebUrl protocol activation"))
208   Вызывает FinishShowWebUrl(MoveTemp(ShowWebUrlRequest.WebUrlBeingOpened))
210 Записывает в ShowWebUrlRequest.WebUrlBeingOpened значение Url
211 Записывает в ShowWebUrlRequest.WebUrlClosedDelegate значение Delegate
213 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddThreadSafeSP(this, &FOnlineExternalUIGDK::HandleApplicationHasReactivated_WebUrl)
216 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
217 Объявляет — HRESULT Result = XLaunchUri(nullptr, TCHAR_TO_UTF8(*Url));
218 Если (Result != S_OK)
220   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowWebURL: URL launch result error: 0x%0.8x"), Result)
222 Иначе
224   Вызывает UE_LOG_ONLINE_EXTERNALUI(Log, TEXT("ShowWebURL: URL launch completed, success: %d"), Result)
227 Возвращает true
```

<a id="sym-539605"></a>

## FOnlineExternalUIGDK::HandleApplicationHasReactivated_WebUrl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 230 · function

```
void FOnlineExternalUIGDK::HandleApplicationHasReactivated_WebUrl()
```

AST · строки 230–239

```
232 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
233 Если (!ShowWebUrlRequest.WebUrlBeingOpened.IsEmpty())
237   Записывает в ShowWebUrlRequest.WaitForProtocolActivationTimeRemaining значение 3.0f
```

<a id="sym-539606"></a>

## FOnlineExternalUIGDK::FOnlineExternalUIGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 241 · function

```
FOnlineExternalUIGDK::FOnlineExternalUIGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 241–247

```
242 Инициализирует — : GDKSubsystem(InSubsystem) , bShouldCallUIDelegate(false) , bAllowGuestLogin(true)
246 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bAllowGuestLogin"), bAllowGuestLogin, GEngineIni)
```

<a id="sym-539607"></a>

## FOnlineExternalUIGDK::CloseWebURL

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 249 · function

```
bool FOnlineExternalUIGDK::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–252

```
251 Возвращает false
```

<a id="sym-539608"></a>

## FOnlineExternalUIGDK::ShowAccountUpgradeUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 254 · function

```
bool FOnlineExternalUIGDK::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–257

```
256 Возвращает false
```

<a id="sym-539609"></a>

## FOnlineExternalUIGDK::ShowStoreUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 259 · function

```
bool FOnlineExternalUIGDK::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

AST · строки 259–293

```
261 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
262 Вызывает check(Identity.IsValid())
264 Объявляет — FGDKUserHandle GDKUser = Identity->GetUserForPlatformUserId(LocalUserNum);
265 Если (!GDKUser)
267   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowStoreUI: Couldn't find GDK user for LocalUserNum %d."), LocalUserNum)
268   Вызывает GDKSubsystem->ExecuteNextTick([this, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_ShowStoreUI_Delegate); Delegate.ExecuteIfBound(false); })
273   Возвращает false
276 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKUser);
277 Если (!GDKContext)
279   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("ShowStoreUI: Couldn't find GDK context for LocalUserNum %d."), LocalUserNum)
280   Вызывает GDKSubsystem->ExecuteNextTick([this, Delegate]() { Delegate.ExecuteIfBound(false); })
284   Возвращает false
287 Записывает в StoreUIClosedDelegate значение Delegate
288 Записывает в bShouldCallUIDelegate значение true
291 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKShowStoreUI>(GDKSubsystem, GDKContext, ShowParams, FOnQueryGDKShowStoreUICompleteDelegate::CreateThreadSafeSP(this, &FOnlineExternalUIGDK::HandleShowStoreUIComplete))
292 Возвращает true
```

<a id="sym-539610"></a>

## FOnlineExternalUIGDK::ShowStoreUI::__anon52efe1100302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 269 · function

```
FOnlineExternalUIGDK::ShowStoreUI::__anon52efe1100302()
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — [this, Delegate]
270 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_ShowStoreUI_Delegate)
271 Вызывает Delegate.ExecuteIfBound(false)
```

<a id="sym-539611"></a>

## FOnlineExternalUIGDK::ShowStoreUI::__anon52efe1100402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 281 · function

```
FOnlineExternalUIGDK::ShowStoreUI::__anon52efe1100402()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this, Delegate]
282 Вызывает Delegate.ExecuteIfBound(false)
```

<a id="sym-539612"></a>

## FOnlineExternalUIGDK::HandleShowStoreUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 295 · function

```
void FOnlineExternalUIGDK::HandleShowStoreUIComplete(bool wasPurchaseMade)
```

AST · строки 295–304

```
297 Вызывает check(IsInGameThread())
299 Если (bShouldCallUIDelegate)
301   Вызывает GDKSubsystem->CreateAndDispatchAsyncEvent<FAsyncEventStoreUIClosed>(GDKSubsystem, StoreUIClosedDelegate, wasPurchaseMade)
302   Записывает в bShouldCallUIDelegate значение false
```

<a id="sym-539613"></a>

## FOnlineExternalUIGDK::ShowSendMessageUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 306 · function

```
bool FOnlineExternalUIGDK::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–309

```
308 Возвращает false
```

<a id="sym-539614"></a>

## FOnlineExternalUIGDK::ShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 311 · function

```
bool FOnlineExternalUIGDK::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

AST · строки 311–335

```
313 Если (!GDKSubsystem || !GDKSubsystem->GetIdentityGDK().IsValid())
315   Возвращает false
318 Объявляет — FGDKUserHandle RequestingUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(*FUniqueNetIdGDK::Cast(Requestor));
319 Объявляет — const FUniqueNetIdGDKRef GDKRequestee = FUniqueNetIdGDK::Cast(Requestee);
320 Если (!ensure(RequestingUser.IsValid()))
322   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("Passed in invalider requester to FOnlineExternalUIGDK::ShowProfileUI"))
323   Возвращает false
326 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(RequestingUser);
327 Если (!GDKContext.IsValid())
329   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("Cannot find GDK context for FOnlineExternalUIGDK::ShowProfileUI"))
330   Возвращает false
333 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKShowProfileUI>(GDKSubsystem, GDKContext, RequestingUser, GDKRequestee->ToUint64(), FOnQueryGDKShowProfileUICompleteDelegate::CreateThreadSafeSP(this, &FOnlineExternalUIGDK::HandleShowProfileUIComplete, Delegate))
334 Возвращает true
```

<a id="sym-539615"></a>

## FOnlineExternalUIGDK::HandleShowProfileUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 337 · function

```
void FOnlineExternalUIGDK::HandleShowProfileUIComplete(bool bSuccess,const FOnProfileUIClosedDelegate Delegate)
```

AST · строки 337–343

```
339 Если (GDKSubsystem)
341   Вызывает GDKSubsystem->CreateAndDispatchAsyncEvent<FAsyncEventProfileCardClosed>(GDKSubsystem, Delegate)
```

<a id="sym-539616"></a>

## FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 345 · function

```
FString FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::ToString() const
```

Возвращает результат TEXT с аргументами "Account picker closed.". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–348

```
347 Возвращает TEXT("Account picker closed.")
```

<a id="sym-539617"></a>

## FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 350 · function

```
void FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::TriggerDelegates()
```

Границы Ctags · строки 350–373

```
352 Вызывает FOnlineAsyncEvent::TriggerDelegates()
354 Если (SignedInUser)
356   Объявляет — FUniqueNetIdGDKRef UniqueNetId = FUniqueNetIdGDK::Create(SignedInUser);
357   Объявляет — int32 ControllerIndex = INDEX_NONE;
359   Объявляет — const FOnlineIdentityGDKPtr Identity = Subsystem->GetIdentityGDK();
360   Если (Identity.IsValid())
362     Записывает в ControllerIndex значение Identity->GetPlatformUserIdFromGDKUser(SignedInUser)
363     Вызывает check(ControllerIndex != -1)
365   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_FAsyncEventAccountPickerClosed_TriggerDelegates_SignedIn)
366   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
368 Иначе
370   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_FAsyncEventAccountPickerClosed_TriggerDelegates_NotSignedIn)
371   Вызывает Delegate.ExecuteIfBound(nullptr, INDEX_NONE, hResult == E_ABORT ? OnlineIdentity::Errors::Canceled() : OnlineIdentity::Errors::RequestFailure())
```

<a id="sym-539618"></a>

## FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 375 · function

```
FString FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::ToString() const
```

Возвращает результат TEXT с аргументами "Profile card closed.". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 375–378

```
377 Возвращает TEXT("Profile card closed.")
```

<a id="sym-539619"></a>

## FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 380 · function

```
void FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::TriggerDelegates()
```

Границы Ctags · строки 380–386

```
382 Вызывает FOnlineAsyncEvent::TriggerDelegates()
384 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_FAsyncEventProfileCardClosed_TriggerDelegates)
385 Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-539620"></a>

## TestProfileCard

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 392 · function

```
void TestProfileCard(const TArray<FString> & Args,UWorld * InWorld)
```

AST · строки 392–434

```
394 Ветка препроцессора — #if WITH_ENGINE
395   Если (!InWorld || Args.Num() < 2)
397     Завершает вызов без значения
400   Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get();
401   Объявляет — IOnlineIdentityPtr Identity = OnlineSub ? OnlineSub->GetIdentityInterface() : nullptr;
402   Объявляет — IOnlineExternalUIPtr ExternalUI = OnlineSub ? OnlineSub->GetExternalUIInterface() : nullptr;
404   Объявляет — FUniqueNetIdPtr Requestor;
405   Объявляет — FUniqueNetIdPtr Requestee;
406   Цикл — for( auto Iterator = InWorld->GetPlayerControllerIterator(); Iterator; ++Iterator )
408     Объявляет — APlayerController* PlayerController = Iterator->Get();
410     Если ( PlayerController )
412       Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player);
413       Если ( LocalPlayer && Identity.IsValid() )
415         Объявляет — const int32 ControllerId = LocalPlayer->GetControllerId();
416         Если (ControllerId == FCString::Atoi(*Args[0]))
418           Записывает в Requestor значение Identity->GetUniquePlayerId(ControllerId)
421         Если (ControllerId == FCString::Atoi(*Args[1]))
423           Записывает в Requestee значение Identity->GetUniquePlayerId(ControllerId)
429   Если (ExternalUI.IsValid() && Requestor.IsValid() && Requestee.IsValid())
431     Вызывает ExternalUI->ShowProfileUI(*Requestor, *Requestee)
```

<a id="sym-539621"></a>

## FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 443 · function

```
FString FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::ToString() const
```

Возвращает результат TEXT с аргументами "Store UI Closed". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 443–446

```
445 Возвращает TEXT("Store UI Closed")
```

<a id="sym-539622"></a>

## FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 448 · function

```
void FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::TriggerDelegates()
```

Границы Ctags · строки 448–454

```
450 Вызывает FOnlineAsyncEvent::TriggerDelegates()
452 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_FAsyncEventStoreUIClosed_TriggerDelegates)
453 Вызывает Delegate.ExecuteIfBound(bPurchasedProduct)
```

<a id="sym-539623"></a>

## FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 456 · function

```
FString FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::ToString() const
```

Возвращает результат TEXT с аргументами "WebURL closed". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 456–459

```
458 Возвращает TEXT("WebURL closed")
```

<a id="sym-539624"></a>

## FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 461 · function

```
void FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::TriggerDelegates()
```

Границы Ctags · строки 461–467

```
463 Вызывает FOnlineAsyncEvent::TriggerDelegates()
465 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineExternalUIGDK_FAsyncEventWebUrlUIClosed_TriggerDelegates)
466 Вызывает Delegate.ExecuteIfBound(WebUrl)
```

<a id="sym-539625"></a>

## FOnlineExternalUIGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 469 · function

```
void FOnlineExternalUIGDK::Tick(float DeltaTime)
```

AST · строки 469–479

```
471 Если (ShowWebUrlRequest.WaitForProtocolActivationTimeRemaining > 0.0f)
473   Обновляет ShowWebUrlRequest.WaitForProtocolActivationTimeRemaining операцией -= с DeltaTime
474   Если (ShowWebUrlRequest.WaitForProtocolActivationTimeRemaining <= 0.0f)
476     Вызывает FinishShowWebUrl(MoveTemp(ShowWebUrlRequest.WebUrlBeingOpened))
```

<a id="sym-539626"></a>

## FOnlineExternalUIGDK::FinishShowWebUrl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.cpp, строка 481 · function

```
void FOnlineExternalUIGDK::FinishShowWebUrl(FString && FinalUrl)
```

AST · строки 481–488

```
483 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
485 Объявляет — FAsyncEventWebUrlUIClosed* NewEvent = new FAsyncEventWebUrlUIClosed(GDKSubsystem, MoveTemp(ShowWebUrlRequest.WebUrlClosedDelegate), MoveTemp(FinalUrl));
486 Вызывает ShowWebUrlRequest.Reset()
487 Вызывает GDKSubsystem->GetAsyncTaskManager()->AddToOutQueue(NewEvent)
```

<a id="sym-539627"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 14 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGetActivitiesForUsersCompleteDelegate,const TArray<XblMultiplayerActivityDetails> &,bool)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetActivitiesForUsersCompleteDelegate,const TArray<XblMultiplayerActivityDetails> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539628"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryGDKShowSendGameInvitesUICompleteDelegate,bool)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKShowSendGameInvitesUICompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539629"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryGDKShowAchievementsUICompleteDelegate,bool)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKShowAchievementsUICompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539630"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 29 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryGDKShowProfileUICompleteDelegate,bool)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKShowProfileUICompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539631"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 34 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryGDKShowStoreUICompleteDelegate,bool)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKShowStoreUICompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539632"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 39 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryGDKShowLoginUICompleteDelegate,bool,HRESULT,FGDKUserHandle)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKShowLoginUICompleteDelegate,bool,HRESULT,FGDKUserHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-539633"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 44 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryGDKResolvePrivilegeWithUICompleteDelegate,bool)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryGDKResolvePrivilegeWithUICompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539634"></a>

## FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::FAsyncEventAccountPickerClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 60 · function

```
FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::FAsyncEventAccountPickerClosed()
```

AST · строки 60–64

```
60 Инициализирует — : FOnlineAsyncEvent(NULL), SignedInUser(nullptr)
63 Пустое тело функции.
```

<a id="sym-539635"></a>

## FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::FAsyncEventAccountPickerClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 85 · function

```
FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::FAsyncEventAccountPickerClosed(FOnlineSubsystemGDK * InGDKSubsystem,HRESULT hInResult,FGDKUserHandle InUser,const FOnLoginUIClosedDelegate & InDelegate)
```

AST · строки 85–91

```
85 Инициализирует — : FOnlineAsyncEvent(InGDKSubsystem), hResult(hInResult), SignedInUser(InUser), Delegate(InDelegate)
90 Пустое тело функции.
```

<a id="sym-539636"></a>

## FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 93 · prototype

```
FString FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::ToString() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539616)

<a id="sym-539637"></a>

## FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 94 · prototype

```
void FOnlineExternalUIGDK::FAsyncEventAccountPickerClosed::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539617)

<a id="sym-539638"></a>

## FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::FAsyncEventProfileCardClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 103 · function

```
FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::FAsyncEventProfileCardClosed()
```

AST · строки 103–106

```
103 Инициализирует — : FOnlineAsyncEvent(NULL)
105 Пустое тело функции.
```

<a id="sym-539639"></a>

## FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::FAsyncEventProfileCardClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 119 · function

```
FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::FAsyncEventProfileCardClosed(FOnlineSubsystemGDK * InGDKSubsystem,const FOnProfileUIClosedDelegate & InDelegate)
```

AST · строки 119–123

```
119 Инициализирует — : FOnlineAsyncEvent(InGDKSubsystem), Delegate(InDelegate)
122 Пустое тело функции.
```

<a id="sym-539640"></a>

## FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 125 · prototype

```
FString FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::ToString() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539618)

<a id="sym-539641"></a>

## FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 126 · prototype

```
void FOnlineExternalUIGDK::FAsyncEventProfileCardClosed::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539619)

<a id="sym-539642"></a>

## FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::FAsyncEventStoreUIClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 135 · function

```
FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::FAsyncEventStoreUIClosed()
```

AST · строки 135–138

```
135 Инициализирует — : FOnlineAsyncEvent(NULL)
137 Пустое тело функции.
```

<a id="sym-539643"></a>

## FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::FAsyncEventStoreUIClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 155 · function

```
FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::FAsyncEventStoreUIClosed(FOnlineSubsystemGDK * InGDKSubsystem,const FOnShowStoreUIClosedDelegate & InDelegate,bool PurchasedProduct)
```

AST · строки 155–160

```
155 Инициализирует — : FOnlineAsyncEvent(InGDKSubsystem), Delegate(InDelegate), bPurchasedProduct(PurchasedProduct)
159 Пустое тело функции.
```

<a id="sym-539644"></a>

## FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 162 · prototype

```
FString FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::ToString() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539621)

<a id="sym-539645"></a>

## FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 163 · prototype

```
void FOnlineExternalUIGDK::FAsyncEventStoreUIClosed::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539622)

<a id="sym-539646"></a>

## FOnlineExternalUIGDK::HandleApplicationHasReactivated_WebUrl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 166 · prototype

```
void FOnlineExternalUIGDK::HandleApplicationHasReactivated_WebUrl()
```

[Разбор связанной реализации](symbols-0540.md#sym-539605)

<a id="sym-539647"></a>

## FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::FAsyncEventWebUrlUIClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 174 · function

```
FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::FAsyncEventWebUrlUIClosed()
```

AST · строки 174–177

```
174 Инициализирует — : FOnlineAsyncEvent(NULL)
176 Пустое тело функции.
```

<a id="sym-539648"></a>

## FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::FAsyncEventWebUrlUIClosed

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 193 · function

```
FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::FAsyncEventWebUrlUIClosed(FOnlineSubsystemGDK * InGDKSubsystem,FOnShowWebUrlClosedDelegate && InDelegate,FString && InWebUrl)
```

AST · строки 193–198

```
193 Инициализирует — : FOnlineAsyncEvent(InGDKSubsystem), Delegate(MoveTemp(InDelegate)), WebUrl(MoveTemp(InWebUrl))
197 Пустое тело функции.
```

<a id="sym-539649"></a>

## FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 200 · prototype

```
FString FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::ToString() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539623)

<a id="sym-539650"></a>

## FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::TriggerDelegates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 201 · prototype

```
void FOnlineExternalUIGDK::FAsyncEventWebUrlUIClosed::TriggerDelegates()
```

[Разбор связанной реализации](symbols-0540.md#sym-539624)

<a id="sym-539651"></a>

## FOnlineExternalUIGDK::FShowWebUrlRequest::FShowWebUrlRequest

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 223 · function

```
FOnlineExternalUIGDK::FShowWebUrlRequest::FShowWebUrlRequest()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Reset()
```

<a id="sym-539652"></a>

## FOnlineExternalUIGDK::FShowWebUrlRequest::Reset

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 227 · function

```
void FOnlineExternalUIGDK::FShowWebUrlRequest::Reset()
```

AST · строки 227–232

```
229 Вызывает WebUrlBeingOpened.Empty()
230 Записывает в WebUrlClosedDelegate значение FOnShowWebUrlClosedDelegate()
231 Записывает в WaitForProtocolActivationTimeRemaining значение 0.0f
```

<a id="sym-539653"></a>

## FOnlineExternalUIGDK::FinishShowWebUrl

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 239 · prototype

```
void FOnlineExternalUIGDK::FinishShowWebUrl(FString && FinalUrl)
```

[Разбор связанной реализации](symbols-0540.md#sym-539626)

<a id="sym-539654"></a>

## FOnlineExternalUIGDK::~FOnlineExternalUIGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 249 · function

```
FOnlineExternalUIGDK::~FOnlineExternalUIGDK()
```

AST · строки 249–251

```
250 Пустое тело функции.
```

<a id="sym-539655"></a>

## FOnlineExternalUIGDK::ShowLoginUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 254 · prototype

```
bool FOnlineExternalUIGDK::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

Комментарий исходника

```
IOnlineExternalUI
```

<a id="sym-539656"></a>

## FOnlineExternalUIGDK::ShowAccountCreationUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 255 · function

```
bool FOnlineExternalUIGDK::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–255

```
255 Возвращает false
```

<a id="sym-539657"></a>

## FOnlineExternalUIGDK::ShowFriendsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 256 · prototype

```
bool FOnlineExternalUIGDK::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0540.md#sym-539596)

<a id="sym-539658"></a>

## FOnlineExternalUIGDK::ShowInviteUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 257 · prototype

```
bool FOnlineExternalUIGDK::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0540.md#sym-539597)

<a id="sym-539659"></a>

## FOnlineExternalUIGDK::ShowAchievementsUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 258 · prototype

```
bool FOnlineExternalUIGDK::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0540.md#sym-539601)

<a id="sym-539660"></a>

## FOnlineExternalUIGDK::ShowLeaderboardUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 259 · prototype

```
bool FOnlineExternalUIGDK::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539603)

<a id="sym-539661"></a>

## FOnlineExternalUIGDK::ShowWebURL

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 260 · prototype

```
bool FOnlineExternalUIGDK::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539604)

<a id="sym-539662"></a>

## FOnlineExternalUIGDK::CloseWebURL

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 261 · prototype

```
bool FOnlineExternalUIGDK::CloseWebURL()
```

[Разбор связанной реализации](symbols-0540.md#sym-539607)

<a id="sym-539663"></a>

## FOnlineExternalUIGDK::ShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 262 · prototype

```
bool FOnlineExternalUIGDK::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539614)

<a id="sym-539664"></a>

## FOnlineExternalUIGDK::ShowAccountUpgradeUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 263 · prototype

```
bool FOnlineExternalUIGDK::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539608)

<a id="sym-539665"></a>

## FOnlineExternalUIGDK::ShowStoreUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 264 · prototype

```
bool FOnlineExternalUIGDK::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539609)

<a id="sym-539666"></a>

## FOnlineExternalUIGDK::ShowSendMessageUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 265 · prototype

```
bool FOnlineExternalUIGDK::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539613)

<a id="sym-539667"></a>

## FOnlineExternalUIGDK::HandleShowLoginUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 267 · prototype

```
void FOnlineExternalUIGDK::HandleShowLoginUIComplete(bool bSuccess,HRESULT hResult,FGDKUserHandle GDKUser,FOnLoginUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539594)

<a id="sym-539668"></a>

## FOnlineExternalUIGDK::HandleGetActivitiesForUsersComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 268 · prototype

```
void FOnlineExternalUIGDK::HandleGetActivitiesForUsersComplete(const TArray<XblMultiplayerActivityDetails> & ActivityDetails,bool bIsSuccess,FGDKMultiplayerSessionHandle InGDKSession,FGDKContextHandle GDKContext)
```

[Разбор связанной реализации](symbols-0540.md#sym-539598)

<a id="sym-539669"></a>

## FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 269 · prototype

```
void FOnlineExternalUIGDK::HandleShowSendGameInvitesUIComplete(bool bIsSuccess)
```

[Разбор связанной реализации](symbols-0540.md#sym-539599)

<a id="sym-539670"></a>

## FOnlineExternalUIGDK::HandleShowAchievementsUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 270 · prototype

```
void FOnlineExternalUIGDK::HandleShowAchievementsUIComplete(bool bIsSuccess)
```

[Разбор связанной реализации](symbols-0540.md#sym-539602)

<a id="sym-539671"></a>

## FOnlineExternalUIGDK::HandleShowStoreUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 271 · prototype

```
void FOnlineExternalUIGDK::HandleShowStoreUIComplete(bool wasPurchaseMade)
```

[Разбор связанной реализации](symbols-0540.md#sym-539612)

<a id="sym-539672"></a>

## FOnlineExternalUIGDK::HandleShowProfileUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 272 · prototype

```
void FOnlineExternalUIGDK::HandleShowProfileUIComplete(bool bSuccess,const FOnProfileUIClosedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539615)

<a id="sym-539673"></a>

## FOnlineExternalUIGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineExternalUIInterfaceGDK.h, строка 274 · prototype

```
void FOnlineExternalUIGDK::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0540.md#sym-539625)

<a id="sym-539674"></a>

## FOnlineFriendGDK::FOnlineFriendGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 16 · function

```
FOnlineFriendGDK::FOnlineFriendGDK(const XblSocialRelationship & InSocialRelationship)
```

AST · строки 16–21

```
17 Инициализирует — : SocialRelationship(InSocialRelationship) , UniqueNetIdGDK(FUniqueNetIdGDK::Create(InSocialRelationship.xboxUserId))
19 Пустое тело функции.
```

<a id="sym-539675"></a>

## FOnlineFriendGDK::GetInviteStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 23 · function

```
EInviteStatus::Type FOnlineFriendGDK::GetInviteStatus() const
```

AST · строки 23–27

```
26 Возвращает EInviteStatus::Accepted
```

<a id="sym-539676"></a>

## FOnlineFriendGDK::GetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 29 · function

```
const FOnlineUserPresence & FOnlineFriendGDK::GetPresence() const
```

Границы Ctags · строки 29–32

```
31 Возвращает Presence
```

<a id="sym-539677"></a>

## FOnlineFriendGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 34 · function

```
FUniqueNetIdRef FOnlineFriendGDK::GetUserId() const
```

AST · строки 34–37

```
36 Возвращает UniqueNetIdGDK
```

<a id="sym-539678"></a>

## FOnlineFriendGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 39 · function

```
FString FOnlineFriendGDK::GetRealName() const
```

AST · строки 39–42

```
41 Возвращает DisplayName
```

<a id="sym-539679"></a>

## FOnlineFriendGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 44 · function

```
FString FOnlineFriendGDK::GetDisplayName(const FString & Platform) const
```

AST · строки 44–47

```
46 Возвращает DisplayName
```

<a id="sym-539680"></a>

## FOnlineFriendGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 49 · function

```
bool FOnlineFriendGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 49–58

```
51 Объявляет — const FString* FoundAttribute = UserAttributes.Find(AttrName);
52 Если (FoundAttribute != nullptr)
54   Записывает в OutAttrValue значение *FoundAttribute
57 Возвращает FoundAttribute != nullptr
```

<a id="sym-539681"></a>

## FOnlineFriendGDK::IsFavorite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 60 · function

```
bool FOnlineFriendGDK::IsFavorite() const
```

AST · строки 60–63

```
62 Возвращает SocialRelationship.isFavorite
```

<a id="sym-539682"></a>

## FOnlineBlockedPlayerGDK::FOnlineBlockedPlayerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 65 · function

```
FOnlineBlockedPlayerGDK::FOnlineBlockedPlayerGDK(uint64 InXUID)
```

AST · строки 65–68

```
66 Инициализирует — : UniqueNetIdGDK(FUniqueNetIdGDK::Create(InXUID))
67 Пустое тело функции.
```

<a id="sym-539683"></a>

## FOnlineBlockedPlayerGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 70 · function

```
FUniqueNetIdRef FOnlineBlockedPlayerGDK::GetUserId() const
```

AST · строки 70–73

```
72 Возвращает UniqueNetIdGDK
```

<a id="sym-539684"></a>

## FOnlineBlockedPlayerGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 75 · function

```
FString FOnlineBlockedPlayerGDK::GetRealName() const
```

Возвращает результат TEXT с аргументами "BlockedPlayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
78 Возвращает TEXT("BlockedPlayer")
```

<a id="sym-539685"></a>

## FOnlineBlockedPlayerGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 81 · function

```
FString FOnlineBlockedPlayerGDK::GetDisplayName(const FString & Platform) const
```

Возвращает результат TEXT с аргументами "BlockedPlayer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает TEXT("BlockedPlayer")
```

<a id="sym-539686"></a>

## FOnlineBlockedPlayerGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 87 · function

```
bool FOnlineBlockedPlayerGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 87–91

```
89 Вызывает OutAttrValue.Empty()
90 Возвращает false
```

<a id="sym-539687"></a>

## FOnlineFriendsGDK::ReadFriendsList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 93 · function

```
bool FOnlineFriendsGDK::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST · строки 93–122

```
95 Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
96 Если (!UserGDKContext)
98   Объявляет — constexpr bool bWasSuccessful = false;
99   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsLive::ReadFriendsList failed, could not find user at index %d"), LocalUserNum)
100   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_ReadFriendsList_Delegate)
101   Вызывает Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, ListName, FString::Printf(TEXT("Could not find user at index %d"), LocalUserNum))
102   Возвращает false
105 Объявляет — uint64 userXuid;
106 Вызывает XblContextGetXboxUserId(UserGDKContext, &userXuid)
107 Объявляет — FUniqueNetIdGDKRef UserNetId = FUniqueNetIdGDK::Create(userXuid);
110 Объявляет — TArray<FOnReadFriendsListComplete>& QueuedDelegates = FriendsListInProgressDelegates.FindOrAdd(UserNetId);
111 Вызывает QueuedDelegates.Add(Delegate)
112 Если (QueuedDelegates.Num() > 1)
116   Возвращает true
119 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsLive::ReadFriendsList Request started for user %d/%s for friendslist %s"), LocalUserNum, *UserNetId->ToString(), *ListName)
120 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryFriends>(GDKSubsystem, UserGDKContext, LocalUserNum, UserNetId, ListName)
121 Возвращает true
```

<a id="sym-539688"></a>

## FOnlineFriendsGDK::DeleteFriendsList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 124 · function

```
bool FOnlineFriendsGDK::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate)
```

AST · строки 124–135

```
127 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsLive::DeleteFriendsList is not currently supported")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_DeleteFriendsList_Delegate); Delegate.ExecuteIfBound(LocalUserNum, false, ListName, TEXT("FOnlineFriendsLive::DeleteFriendsList is not currently supported")); })
134 Возвращает false
```

<a id="sym-539689"></a>

## FOnlineFriendsGDK::DeleteFriendsList::__anon1cb8e65a0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 128 · function

```
FOnlineFriendsGDK::DeleteFriendsList::__anon1cb8e65a0102()
```

Лямбда AST · строки 128–132

```
127 Захват лямбды — [LocalUserNum, ListName, Delegate]
129 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsLive::DeleteFriendsList is not currently supported"))
130 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_DeleteFriendsList_Delegate)
131 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, TEXT("FOnlineFriendsLive::DeleteFriendsList is not currently supported"))
```

<a id="sym-539690"></a>

## FOnlineFriendsGDK::SendInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 137 · function

```
bool FOnlineFriendsGDK::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 137–154

```
139 Объявляет — FUniqueNetIdGDKRef GDKFriendId = StaticCastSharedRef<const FUniqueNetIdGDK>(FriendId.AsShared());
141 Если (IsFriend(LocalUserNum, FriendId, ListName))
143   Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, GDKFriendId, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsLive::SendInvite failed; %s are already a friend"), *GDKFriendId->ToString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_SendInvite_Delegate); Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, TEXT("Selected user is already a friend")); })
149   Возвращает false
153 Возвращает ShowProfileUI(LocalUserNum, FriendId, ListName, Delegate)
```

<a id="sym-539691"></a>

## FOnlineFriendsGDK::SendInvite::__anon1cb8e65a0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 144 · function

```
FOnlineFriendsGDK::SendInvite::__anon1cb8e65a0202()
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [LocalUserNum, GDKFriendId, ListName, Delegate]
145 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsLive::SendInvite failed; %s are already a friend"), *GDKFriendId->ToString())
146 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_SendInvite_Delegate)
147 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, TEXT("Selected user is already a friend"))
```

<a id="sym-539692"></a>

## FOnlineFriendsGDK::ShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 156 · function

```
bool FOnlineFriendsGDK::ShowProfileUI(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 156–201

```
158 Объявляет — FUniqueNetIdGDKRef GDKFriendId = StaticCastSharedRef<const FUniqueNetIdGDK>(FriendId.AsShared());
161 Объявляет — FGDKContextHandle ContextHandle = GDKSubsystem->GetGDKContext(LocalUserNum);
162 Объявляет — FGDKUserHandle UserHandle;
163 Вызывает XblContextGetUser(ContextHandle, UserHandle.GetInitReference())
164 Если (!ContextHandle.IsValid() || !UserHandle.IsValid())
166   Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, GDKFriendId, ListName, Delegate]() { const FString ErrorString(TEXT("Local user is not signed in")); UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::AddRemoveFriend failed; %s"), *ErrorString); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_ShowProfileUI_Delegate); Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, ErrorString); })
173   Возвращает false
177 Объявляет — bool StartedUITask = false;
179 Объявляет — IOnlineExternalUIPtr ExternalUIInterface = GDKSubsystem->GetExternalUIInterface();
180 Если (ExternalUIInterface.IsValid())
182   Объявляет — uint64 UserId;
183   Если (SUCCEEDED(XblContextGetXboxUserId(ContextHandle, &UserId)))
185     Записывает в StartedUITask значение ExternalUIInterface->ShowProfileUI( *FUniqueNetIdGDK::Create(UserId), FriendId, FOnProfileUIClosedDelegate::CreateThreadSafeSP(this, &FOnlineFriendsGDK::HandleShowProfileUIComplete, LocalUserNum, GDKFriendId, ListName, Delegate))
192 Если (!StartedUITask)
194   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::ShowProfileUI failed to start"))
195   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_ShowProfileUI_Delegate)
196   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, TEXT("FOnlineFriendsGDK::ShowProfileUI failed to start"))
197   Возвращает false
200 Возвращает true
```

<a id="sym-539693"></a>

## FOnlineFriendsGDK::ShowProfileUI::__anon1cb8e65a0302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 167 · function

```
FOnlineFriendsGDK::ShowProfileUI::__anon1cb8e65a0302()
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [LocalUserNum, GDKFriendId, ListName, Delegate]
168 Объявляет — const FString ErrorString(TEXT("Local user is not signed in"));
169 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::AddRemoveFriend failed; %s"), *ErrorString)
170 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_ShowProfileUI_Delegate)
171 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, ErrorString)
```

<a id="sym-539694"></a>

## FOnlineFriendsGDK::HandleShowProfileUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 203 · function

```
void FOnlineFriendsGDK::HandleShowProfileUIComplete(int32 LocalUserNum,FUniqueNetIdGDKRef FriendId,const FString ListName,const FOnSendInviteComplete Delegate)
```

AST · строки 203–207

```
205 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_HandleShowProfileUIComplete_Delegate)
206 Вызывает Delegate.ExecuteIfBound(LocalUserNum, true, *FriendId, ListName, FString())
```

<a id="sym-539695"></a>

## FOnlineFriendsGDK::AcceptInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 209 · function

```
bool FOnlineFriendsGDK::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate)
```

AST · строки 209–221

```
212 Объявляет — FUniqueNetIdGDKRef GDKFriendId = StaticCastSharedRef<const FUniqueNetIdGDK>(FriendId.AsShared());
213 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, GDKFriendId, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::AcceptInvite is currently not implemented")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_AcceptInvite_Delegate); Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, TEXT("FOnlineFriendsGDK::AcceptInvite is currently not implemented")); })
220 Возвращает false
```

<a id="sym-539696"></a>

## FOnlineFriendsGDK::AcceptInvite::__anon1cb8e65a0402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 214 · function

```
FOnlineFriendsGDK::AcceptInvite::__anon1cb8e65a0402()
```

Лямбда AST · строки 214–218

```
213 Захват лямбды — [LocalUserNum, GDKFriendId, ListName, Delegate]
215 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::AcceptInvite is currently not implemented"))
216 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_AcceptInvite_Delegate)
217 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, *GDKFriendId, ListName, TEXT("FOnlineFriendsGDK::AcceptInvite is currently not implemented"))
```

<a id="sym-539697"></a>

## FOnlineFriendsGDK::RejectInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 223 · function

```
bool FOnlineFriendsGDK::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 223–235

```
226 Объявляет — FUniqueNetIdGDKRef GDKFriendId = StaticCastSharedRef<const FUniqueNetIdGDK>(FriendId.AsShared());
227 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, GDKFriendId, ListName, this]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::RejectInvite is currently not implemented")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_RejectInvite_Delegate); TriggerOnRejectInviteCompleteDelegates(LocalUserNum, false, *GDKFriendId, ListName, TEXT("FOnlineFriendsGDK::RejectInvite is currently not implemented")); })
234 Возвращает false
```

<a id="sym-539698"></a>

## FOnlineFriendsGDK::RejectInvite::__anon1cb8e65a0502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 228 · function

```
FOnlineFriendsGDK::RejectInvite::__anon1cb8e65a0502()
```

Лямбда AST · строки 228–232

```
227 Захват лямбды — [LocalUserNum, GDKFriendId, ListName, this]
229 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::RejectInvite is currently not implemented"))
230 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_RejectInvite_Delegate)
231 Вызывает TriggerOnRejectInviteCompleteDelegates(LocalUserNum, false, *GDKFriendId, ListName, TEXT("FOnlineFriendsGDK::RejectInvite is currently not implemented"))
```

<a id="sym-539699"></a>

## FOnlineFriendsGDK::SetFriendAlias

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 237 · function

```
void FOnlineFriendsGDK::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate)
```

AST · строки 237–247

```
240 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
241 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::SetFriendAlias is currently not implemented")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_SetFriendAlias_Delegate); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-539700"></a>

## FOnlineFriendsGDK::SetFriendAlias::__anon1cb8e65a0602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 242 · function

```
FOnlineFriendsGDK::SetFriendAlias::__anon1cb8e65a0602()
```

Лямбда AST · строки 242–246

```
241 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
243 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::SetFriendAlias is currently not implemented"))
244 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_SetFriendAlias_Delegate)
245 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-539701"></a>

## FOnlineFriendsGDK::DeleteFriendAlias

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 249 · function

```
void FOnlineFriendsGDK::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate)
```

AST · строки 249–259

```
252 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
253 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::DeleteFriendAlias is currently not implemented")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_DeleteFriendAlias_Delegate); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-539702"></a>

## FOnlineFriendsGDK::DeleteFriendAlias::__anon1cb8e65a0702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 254 · function

```
FOnlineFriendsGDK::DeleteFriendAlias::__anon1cb8e65a0702()
```

Лямбда AST · строки 254–258

```
253 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
255 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::DeleteFriendAlias is currently not implemented"))
256 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_DeleteFriendAlias_Delegate)
257 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-539703"></a>

## FOnlineFriendsGDK::DeleteFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 261 · function

```
bool FOnlineFriendsGDK::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 261–267

```
263 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_DeleteFriend_Delegate)
264 Вызывает TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, FriendId, ListName, TEXT("FOnlineFriendsGDK::DeleteFriend is currently not implemented"))
266 Возвращает false
```

<a id="sym-539704"></a>

## FOnlineFriendsGDK::GetFriendsList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 269 · function

```
bool FOnlineFriendsGDK::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

AST с фрагментами · строки 269–295

```
271 Объявляет — FUniqueNetIdGDKPtr GDKUserId = StaticCastSharedPtr<const FUniqueNetIdGDK>(GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(LocalUserNum));
272 Если (!GDKUserId.IsValid())
274   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Get FriendsList failed, could not find a user for LocalUserNum %d"), LocalUserNum)
275   Вызывает OutFriends.Empty()
276   Возвращает false
279 Объявляет — const FOnlineFriendsListGDKMap* UserFriendsList = FriendsMap.Find(GDKUserId.ToSharedRef());
280 Если (UserFriendsList != nullptr)
282   Вызывает OutFriends.Empty(UserFriendsList->Num())
283   Перебор — for (const FOnlineFriendsListGDKMap::ElementType& NetIdFriendPair : *UserFriendsList)
285     Вызывает OutFriends.Emplace(NetIdFriendPair.Value)
287   Возвращает true
289 Иначе
291   Вызывает OutFriends.Empty()
292   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Get FriendsList failed, could not find a friendslist for user %s; was this user's friendslist queried?"), *GDKUserId->ToString())
294 Возвращает false
```

<a id="sym-539705"></a>

## FOnlineFriendsGDK::GetFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 297 · function

```
TSharedPtr<FOnlineFriend> FOnlineFriendsGDK::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST с фрагментами · строки 297–320

```
299 Объявляет — FUniqueNetIdGDKPtr GDKUserId = StaticCastSharedPtr<const FUniqueNetIdGDK>(GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(LocalUserNum));
300 Если (!GDKUserId.IsValid())
302   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Get Friend failed, could not find a user for LocalUserNum %d"), LocalUserNum)
303   Возвращает nullptr
306 Объявляет — const FOnlineFriendsListGDKMap* UserFriendsList = FriendsMap.Find(GDKUserId.ToSharedRef());
307 Если (UserFriendsList == nullptr)
309   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Get Friend failed, could not find a friendslist for user %s; was this user's friendslist queried?"), *GDKUserId->ToString())
310   Возвращает nullptr
313 Объявляет — const TSharedRef<FOnlineFriendGDK>* FoundFriendPtr = UserFriendsList->Find(FriendId.AsShared());
314 Если (FoundFriendPtr == nullptr)
316   Возвращает nullptr
319 Возвращает *FoundFriendPtr
```

<a id="sym-539706"></a>

## FOnlineFriendsGDK::IsFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 322 · function

```
bool FOnlineFriendsGDK::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST с фрагментами · строки 322–339

```
324 Объявляет — const FUniqueNetIdGDKPtr GDKUserId = StaticCastSharedPtr<const FUniqueNetIdGDK>(GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(LocalUserNum));
325 Если (!GDKUserId.IsValid())
327   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("IsFriend failed, could not find a user for LocalUserNum %d"), LocalUserNum)
328   Возвращает false
331 Объявляет — const FOnlineFriendsListGDKMap* const UserFriendsList = FriendsMap.Find(GDKUserId.ToSharedRef());
332 Если (UserFriendsList == nullptr)
334   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("IsFriend failed, could not find a friendslist for user %s; was this user's friendslist queried?"), *GDKUserId->ToString())
335   Возвращает false
338 Возвращает UserFriendsList->Contains(FriendId.AsShared())
```

<a id="sym-539707"></a>

## FOnlineFriendsGDK::AddRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 341 · function

```
void FOnlineFriendsGDK::AddRecentPlayers(const FUniqueNetId & LocalUserId,const TArray<FReportPlayedWithUser> & InRecentPlayers,const FString & ListName,const FOnAddRecentPlayersComplete & InCompletionDelegate)
```

AST · строки 341–364

```
343 Объявляет — FOnlineSessionGDKPtr OnlineSessionGDK = GDKSubsystem->GetSessionInterfaceGDK();
344 Если (!OnlineSessionGDK->IsMpaEnabled())
346   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserId, FOnlineError::Success())
347   Завершает вызов без значения
350 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserId);
351 Если (!GDKContext)
353   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't post recent players, invalid GDKContext of player %s"), *LocalUserId.ToDebugString())
354   Вызывает InCompletionDelegate.ExecuteIfBound(LocalUserId, FOnlineError(EOnlineErrorResult::Unknown))
355   Завершает вызов без значения
358 Объявляет — FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnComplete UpdateRecentPlayersCompleteDelegate = FOnlineAsyncTaskGDKMpaUpdateRecentPlayers::FOnComplete::CreateLambda([this, LocalUserIdRef = LocalUserId.AsShared(), InCompletionDelegate](bool bWasSuccessful) { InCompletionDelegate.ExecuteIfBound(*LocalUserIdRef, bWasSuccessful ? FOnlineError::Success() : FOnlineError(EOnlineErrorResult::Unknown)); });
363 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKMpaUpdateRecentPlayers>(GDKSubsystem, GDKContext, InRecentPlayers, UpdateRecentPlayersCompleteDelegate)
```

<a id="sym-539708"></a>

## FOnlineFriendsGDK::AddRecentPlayers::__anon1cb8e65a0802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 359 · function

```
FOnlineFriendsGDK::AddRecentPlayers::__anon1cb8e65a0802(bool bWasSuccessful)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [this, LocalUserIdRef = LocalUserId.AsShared(), InCompletionDelegate]
360 Вызывает InCompletionDelegate.ExecuteIfBound(*LocalUserIdRef, bWasSuccessful ? FOnlineError::Success() : FOnlineError(EOnlineErrorResult::Unknown))
```

<a id="sym-539709"></a>

## FOnlineFriendsGDK::QueryRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 366 · function

```
bool FOnlineFriendsGDK::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

AST · строки 366–376

```
369 Объявляет — FUniqueNetIdGDKRef GDKUserId = StaticCastSharedRef<const FUniqueNetIdGDK>(UserId.AsShared());
370 Вызывает GDKSubsystem->ExecuteNextTick([GDKUserId, Namespace, this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_QueryRecentPlayers_Delegate); TriggerOnQueryRecentPlayersCompleteDelegates(*GDKUserId, Namespace, false, TEXT("FOnlineFriendsGDK::QueryRecentPlayers is currently not implemented")); })
375 Возвращает false
```

<a id="sym-539710"></a>

## FOnlineFriendsGDK::QueryRecentPlayers::__anon1cb8e65a0902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 371 · function

```
FOnlineFriendsGDK::QueryRecentPlayers::__anon1cb8e65a0902()
```

Лямбда AST · строки 371–374

```
370 Захват лямбды — [GDKUserId, Namespace, this]
372 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_QueryRecentPlayers_Delegate)
373 Вызывает TriggerOnQueryRecentPlayersCompleteDelegates(*GDKUserId, Namespace, false, TEXT("FOnlineFriendsGDK::QueryRecentPlayers is currently not implemented"))
```

<a id="sym-539711"></a>

## FOnlineFriendsGDK::GetRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 378 · function

```
bool FOnlineFriendsGDK::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

AST · строки 378–384

```
381 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::GetRecentPlayers is currently not implemented"))
382 Вызывает OutRecentPlayers.Empty()
383 Возвращает false
```

<a id="sym-539712"></a>

## FOnlineFriendsGDK::DumpRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 386 · function

```
void FOnlineFriendsGDK::DumpRecentPlayers() const
```

AST · строки 386–390

```
389 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::DumpRecentPlayers is currently not implemented"))
```

<a id="sym-539713"></a>

## FOnlineFriendsGDK::BlockPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 392 · function

```
bool FOnlineFriendsGDK::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & UserId)
```

AST · строки 392–404

```
395 Объявляет — FUniqueNetIdGDKRef GDKUserId = StaticCastSharedRef<const FUniqueNetIdGDK>(UserId.AsShared());
396 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, GDKUserId, this]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::BlockPlayer is not supported")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_BlockPlayer_Delegate); TriggerOnBlockedPlayerCompleteDelegates(LocalUserNum, false, *GDKUserId, FString(), TEXT("FOnlineFriendsGDK::BlockPlayer is not supported")); })
403 Возвращает false
```

<a id="sym-539714"></a>

## FOnlineFriendsGDK::BlockPlayer::__anon1cb8e65a0a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 397 · function

```
FOnlineFriendsGDK::BlockPlayer::__anon1cb8e65a0a02()
```

Лямбда AST · строки 397–401

```
396 Захват лямбды — [LocalUserNum, GDKUserId, this]
398 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::BlockPlayer is not supported"))
399 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_BlockPlayer_Delegate)
400 Вызывает TriggerOnBlockedPlayerCompleteDelegates(LocalUserNum, false, *GDKUserId, FString(), TEXT("FOnlineFriendsGDK::BlockPlayer is not supported"))
```

<a id="sym-539715"></a>

## FOnlineFriendsGDK::UnblockPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 406 · function

```
bool FOnlineFriendsGDK::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & UserId)
```

AST · строки 406–418

```
409 Объявляет — FUniqueNetIdGDKRef GDKUserId = StaticCastSharedRef<const FUniqueNetIdGDK>(UserId.AsShared());
410 Вызывает GDKSubsystem->ExecuteNextTick([LocalUserNum, GDKUserId, this]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::UnblockPlayer is not supported")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_UnblockPlayer_Delegate); TriggerOnUnblockedPlayerCompleteDelegates(LocalUserNum, false, *GDKUserId, FString(), TEXT("FOnlineFriendsGDK::UnblockPlayer is not supported")); })
417 Возвращает false
```

<a id="sym-539716"></a>

## FOnlineFriendsGDK::UnblockPlayer::__anon1cb8e65a0b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 411 · function

```
FOnlineFriendsGDK::UnblockPlayer::__anon1cb8e65a0b02()
```

Лямбда AST · строки 411–415

```
410 Захват лямбды — [LocalUserNum, GDKUserId, this]
412 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::UnblockPlayer is not supported"))
413 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_UnblockPlayer_Delegate)
414 Вызывает TriggerOnUnblockedPlayerCompleteDelegates(LocalUserNum, false, *GDKUserId, FString(), TEXT("FOnlineFriendsGDK::UnblockPlayer is not supported"))
```

<a id="sym-539717"></a>

## FOnlineFriendsGDK::QueryBlockedPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 420 · function

```
bool FOnlineFriendsGDK::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

AST · строки 420–440

```
422 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
424 Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(UserId);
425 Если (!UserGDKContext)
427   Вызывает GDKSubsystem->ExecuteNextTick([this, GDKUserId]() { constexpr bool bWasSuccessful = false; UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::UnblockPlayer Could not find user %s"), *GDKUserId->ToString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_QueryBlockedPlayers_Delegate); TriggerOnQueryBlockedPlayersCompleteDelegates(*GDKUserId, bWasSuccessful, FString::Printf(TEXT("Could not find user %s"), *GDKUserId->ToString())); })
435   Возвращает false
438 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryAvoidList>(GDKSubsystem, UserGDKContext, GDKUserId)
439 Возвращает true
```

<a id="sym-539718"></a>

## FOnlineFriendsGDK::QueryBlockedPlayers::__anon1cb8e65a0c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 428 · function

```
FOnlineFriendsGDK::QueryBlockedPlayers::__anon1cb8e65a0c02()
```

Лямбда AST · строки 428–433

```
427 Захват лямбды — [this, GDKUserId]
429 Объявляет — constexpr bool bWasSuccessful = false;
430 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsGDK::UnblockPlayer Could not find user %s"), *GDKUserId->ToString())
431 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineFriendsGDK_QueryBlockedPlayers_Delegate)
432 Вызывает TriggerOnQueryBlockedPlayersCompleteDelegates(*GDKUserId, bWasSuccessful, FString::Printf(TEXT("Could not find user %s"), *GDKUserId->ToString()))
```

<a id="sym-539719"></a>

## FOnlineFriendsGDK::GetBlockedPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 442 · function

```
bool FOnlineFriendsGDK::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

AST · строки 442–458

```
444 Объявляет — TArray<TSharedRef<FOnlineBlockedPlayerGDK>>* UserAvoidList = AvoidListMap.Find(UserId.AsShared());
445 Если (UserAvoidList == nullptr)
447   Вызывает OutBlockedPlayers.Empty()
448   Возвращает false
451 Вызывает OutBlockedPlayers.Empty(UserAvoidList->Num())
452 Перебор — for (const TSharedRef<FOnlineBlockedPlayerGDK>& BlockedPlayerRef : *UserAvoidList)
454   Вызывает OutBlockedPlayers.Emplace(BlockedPlayerRef)
457 Возвращает true
```

<a id="sym-539720"></a>

## FOnlineFriendsGDK::DumpBlockedPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 460 · function

```
void FOnlineFriendsGDK::DumpBlockedPlayers() const
```

AST · строки 460–469

```
462 Перебор — for (const auto& GDKUserIdBlockedPlayerPtrPair : AvoidListMap)
464   Перебор — for (const TSharedRef<FOnlineBlockedPlayerGDK>& BlockedPlayer : GDKUserIdBlockedPlayerPtrPair.Value)
466     Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("User %s has player %s blocked"), *GDKUserIdBlockedPlayerPtrPair.Key->ToString(), *BlockedPlayer->UniqueNetIdGDK->ToDebugString())
```

<a id="sym-539721"></a>

## FOnlineFriendsGDK::OnUserPresenceUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 471 · function

```
void FOnlineFriendsGDK::OnUserPresenceUpdate(const FUniqueNetIdGDK & FriendId,const TSharedRef<FOnlineUserPresenceGDK> & UpdatedPresenceRef)
```

AST · строки 471–503

```
473 Объявляет — FOnlineIdentityGDKPtr IdentityPtr = GDKSubsystem->GetIdentityGDK();
474 Объявляет — FOnlinePresenceGDKPtr PresencePtr = GDKSubsystem->GetPresenceGDK();
476 Перебор — for (FOnlineUserFriendsListGDKMap::ElementType& UserToFriendListMap : FriendsMap)
479   Объявляет — TSharedRef<FOnlineFriendGDK>* FriendRefPtr = UserToFriendListMap.Value.Find(FriendId.AsShared());
480   Если (FriendRefPtr)
482     Объявляет — TSharedRef<FOnlineFriendGDK>& FriendRef = *FriendRefPtr;
485     Записывает в FriendRef->Presence значение *UpdatedPresenceRef
488     Если (PresencePtr.IsValid())
490       Если (UpdatedPresenceRef->bIsOnline && UpdatedPresenceRef->bIsPlayingThisGame)
492         Вызывает PresencePtr->EstablishDefaultPresenceStatSubscriptions(StaticCastSharedRef<const FUniqueNetIdGDK>(UserToFriendListMap.Key), StaticCastSharedRef<const FUniqueNetIdGDK>(FriendRef->GetUserId()))
495       Иначе
497         Вызывает PresencePtr->ClearStatUpdateSubscriptionsForFriend(StaticCastSharedRef<const FUniqueNetIdGDK>(UserToFriendListMap.Key), StaticCastSharedRef<const FUniqueNetIdGDK>(FriendRef->GetUserId()))
```

<a id="sym-539722"></a>

## FOnlineFriendsGDK::OnUsersSessionPresenceUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 505 · function

```
void FOnlineFriendsGDK::OnUsersSessionPresenceUpdate(TArray<FOnlineSession> & OnlineSessions)
```

AST · строки 505–524

```
507 Перебор — for (const FOnlineSession& Session : OnlineSessions)
509   Перебор — for (FOnlineUserFriendsListGDKMap::ElementType& UserToFriendListMap : FriendsMap)
511     Если (TSharedRef<FOnlineFriendGDK>* FriendRefPtr = UserToFriendListMap.Value.Find(Session.OwningUserId.ToSharedRef()))
513       Объявляет — TSharedRef<FOnlineFriendGDK>& FriendRef = *FriendRefPtr;
515       Объявляет — FString ConnectionString;
516       Вызывает Session.SessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
519       Записывает в FriendRef->Presence.SessionId значение FUniqueNetIdString::Create(ConnectionString, GDK_SUBSYSTEM)
520       Записывает в FriendRef->Presence.bIsJoinable значение !ConnectionString.IsEmpty()
```

<a id="sym-539723"></a>

## FOnlineFriendsGDK::OnUsersSessionPresenceUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.cpp, строка 526 · function

```
void FOnlineFriendsGDK::OnUsersSessionPresenceUpdate(const FOnlineGDKActivitiesResultMap & ActivitiesResults)
```

AST · строки 526–542

```
528 Перебор — for (const TPair<FUniqueNetIdRef, FUniqueNetIdPtr>& FriendSessionIdPair : ActivitiesResults)
530   Перебор — for (FOnlineUserFriendsListGDKMap::ElementType& UserToFriendListMap : FriendsMap)
532     Если (TSharedRef<FOnlineFriendGDK>* FriendRefPtr = UserToFriendListMap.Value.Find(FriendSessionIdPair.Key))
534       Объявляет — TSharedRef<FOnlineFriendGDK>& FriendRef = *FriendRefPtr;
537       Записывает в FriendRef->Presence.SessionId значение FriendSessionIdPair.Value
538       Записывает в FriendRef->Presence.bIsJoinable значение FriendSessionIdPair.Value.IsValid()
```

<a id="sym-539724"></a>

## FOnlineFriendGDK::FOnlineFriendGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 33 · prototype

```
FOnlineFriendGDK::FOnlineFriendGDK(const XblSocialRelationship & InSocialRelationship)
```

[Разбор связанной реализации](symbols-0540.md#sym-539674)

Комментарий исходника

```
FOnlineFriendGDK
```

<a id="sym-539725"></a>

## FOnlineFriendGDK::~FOnlineFriendGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 34 · prototype

```
FOnlineFriendGDK::~FOnlineFriendGDK()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539726"></a>

## FOnlineFriendGDK::GetInviteStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 37 · prototype

```
EInviteStatus::Type FOnlineFriendGDK::GetInviteStatus() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539675)

Комментарий исходника

```
FOnlineFriend
```

<a id="sym-539727"></a>

## FOnlineFriendGDK::GetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 38 · prototype

```
const FOnlineUserPresence & FOnlineFriendGDK::GetPresence() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539676)

<a id="sym-539728"></a>

## FOnlineFriendGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 41 · prototype

```
FUniqueNetIdRef FOnlineFriendGDK::GetUserId() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539677)

Комментарий исходника

```
FOnlineUser
```

<a id="sym-539729"></a>

## FOnlineFriendGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 42 · prototype

```
FString FOnlineFriendGDK::GetRealName() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539678)

<a id="sym-539730"></a>

## FOnlineFriendGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 43 · prototype

```
FString FOnlineFriendGDK::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539679)

<a id="sym-539731"></a>

## FOnlineFriendGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 44 · prototype

```
bool FOnlineFriendGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539680)

<a id="sym-539732"></a>

## FOnlineFriendGDK::IsFavorite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 47 · prototype

```
bool FOnlineFriendGDK::IsFavorite() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539681)

Комментарий исходника

```
Helper to tell if this person has been been Favourited by the user; Favourite users should come first in a friendslist
```

<a id="sym-539733"></a>

## FOnlineBlockedPlayerGDK::FOnlineBlockedPlayerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 71 · prototype

```
FOnlineBlockedPlayerGDK::FOnlineBlockedPlayerGDK(uint64 InXUID)
```

[Разбор связанной реализации](symbols-0540.md#sym-539682)

Комментарий исходника

```
FOnlineFriendGDK
```

<a id="sym-539734"></a>

## FOnlineBlockedPlayerGDK::~FOnlineBlockedPlayerGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 72 · prototype

```
FOnlineBlockedPlayerGDK::~FOnlineBlockedPlayerGDK()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539735"></a>

## FOnlineBlockedPlayerGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 74 · prototype

```
FUniqueNetIdRef FOnlineBlockedPlayerGDK::GetUserId() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539683)

<a id="sym-539736"></a>

## FOnlineBlockedPlayerGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 75 · prototype

```
FString FOnlineBlockedPlayerGDK::GetRealName() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539684)

<a id="sym-539737"></a>

## FOnlineBlockedPlayerGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 76 · prototype

```
FString FOnlineBlockedPlayerGDK::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539685)

<a id="sym-539738"></a>

## FOnlineBlockedPlayerGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 77 · prototype

```
bool FOnlineBlockedPlayerGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539686)

<a id="sym-539739"></a>

## FOnlineFriendsGDK::ReadFriendsList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 96 · prototype

```
bool FOnlineFriendsGDK::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539687)

Комментарий исходника

```
IOnlineFriends
```

<a id="sym-539740"></a>

## FOnlineFriendsGDK::DeleteFriendsList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 97 · prototype

```
bool FOnlineFriendsGDK::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539688)

<a id="sym-539741"></a>

## FOnlineFriendsGDK::SendInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 98 · prototype

```
bool FOnlineFriendsGDK::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539690)

<a id="sym-539742"></a>

## FOnlineFriendsGDK::AcceptInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 99 · prototype

```
bool FOnlineFriendsGDK::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539695)

<a id="sym-539743"></a>

## FOnlineFriendsGDK::RejectInvite

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 100 · prototype

```
bool FOnlineFriendsGDK::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539697)

<a id="sym-539744"></a>

## FOnlineFriendsGDK::SetFriendAlias

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 101 · prototype

```
void FOnlineFriendsGDK::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539699)

<a id="sym-539745"></a>

## FOnlineFriendsGDK::DeleteFriendAlias

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 102 · prototype

```
void FOnlineFriendsGDK::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539701)

<a id="sym-539746"></a>

## FOnlineFriendsGDK::DeleteFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 103 · prototype

```
bool FOnlineFriendsGDK::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539703)

<a id="sym-539747"></a>

## FOnlineFriendsGDK::GetFriendsList

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 104 · prototype

```
bool FOnlineFriendsGDK::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

[Разбор связанной реализации](symbols-0540.md#sym-539704)

<a id="sym-539748"></a>

## FOnlineFriendsGDK::GetFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 105 · prototype

```
TSharedPtr<FOnlineFriend> FOnlineFriendsGDK::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539705)

<a id="sym-539749"></a>

## FOnlineFriendsGDK::IsFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 106 · prototype

```
bool FOnlineFriendsGDK::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539706)

<a id="sym-539750"></a>

## FOnlineFriendsGDK::AddRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 107 · prototype

```
void FOnlineFriendsGDK::AddRecentPlayers(const FUniqueNetId & LocalUserId,const TArray<FReportPlayedWithUser> & InRecentPlayers,const FString & ListName,const FOnAddRecentPlayersComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539707)

<a id="sym-539751"></a>

## FOnlineFriendsGDK::QueryRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 108 · prototype

```
bool FOnlineFriendsGDK::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0540.md#sym-539709)

<a id="sym-539752"></a>

## FOnlineFriendsGDK::GetRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 109 · prototype

```
bool FOnlineFriendsGDK::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

[Разбор связанной реализации](symbols-0540.md#sym-539711)

<a id="sym-539753"></a>

## FOnlineFriendsGDK::DumpRecentPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 110 · prototype

```
void FOnlineFriendsGDK::DumpRecentPlayers() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539712)

<a id="sym-539754"></a>

## FOnlineFriendsGDK::BlockPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 111 · prototype

```
bool FOnlineFriendsGDK::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539713)

<a id="sym-539755"></a>

## FOnlineFriendsGDK::UnblockPlayer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 112 · prototype

```
bool FOnlineFriendsGDK::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539715)

<a id="sym-539756"></a>

## FOnlineFriendsGDK::QueryBlockedPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 113 · prototype

```
bool FOnlineFriendsGDK::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539717)

<a id="sym-539757"></a>

## FOnlineFriendsGDK::GetBlockedPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 114 · prototype

```
bool FOnlineFriendsGDK::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

[Разбор связанной реализации](symbols-0540.md#sym-539719)

<a id="sym-539758"></a>

## FOnlineFriendsGDK::DumpBlockedPlayers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 115 · prototype

```
void FOnlineFriendsGDK::DumpBlockedPlayers() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539720)

<a id="sym-539759"></a>

## FOnlineFriendsGDK::FOnlineFriendsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 118 · function

```
FOnlineFriendsGDK::FOnlineFriendsGDK(class FOnlineSubsystemGDK * const InGDKSubsystem)
```

AST · строки 118–122

```
119 Инициализирует — : GDKSubsystem(InGDKSubsystem)
121 Вызывает check(GDKSubsystem)
```

<a id="sym-539760"></a>

## FOnlineFriendsGDK::~FOnlineFriendsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 124 · prototype

```
FOnlineFriendsGDK::~FOnlineFriendsGDK()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539761"></a>

## FOnlineFriendsGDK::OnUsersSessionPresenceUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 128 · prototype

```
void FOnlineFriendsGDK::OnUsersSessionPresenceUpdate(const FOnlineGDKActivitiesResultMap & ActivitiesResults)
```

[Разбор связанной реализации](symbols-0540.md#sym-539723)

<a id="sym-539762"></a>

## FOnlineFriendsGDK::OnUsersSessionPresenceUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 129 · prototype

```
void FOnlineFriendsGDK::OnUsersSessionPresenceUpdate(TArray<FOnlineSession> & OnlineSessions)
```

[Разбор связанной реализации](symbols-0540.md#sym-539722)

<a id="sym-539763"></a>

## FOnlineFriendsGDK::ShowProfileUI

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 130 · prototype

```
bool FOnlineFriendsGDK::ShowProfileUI(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539692)

<a id="sym-539764"></a>

## FOnlineFriendsGDK::HandleShowProfileUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineFriendsInterfaceGDK.h, строка 131 · prototype

```
void FOnlineFriendsGDK::HandleShowProfileUIComplete(int32 LocalUserNum,FUniqueNetIdGDKRef FriendId,const FString ListName,const FOnSendInviteComplete Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539694)

<a id="sym-539765"></a>

## __anon47866ed90111::GetLoginStatusForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 34 · function

```
ELoginStatus::Type __anon47866ed90111::GetLoginStatusForUser(FGDKUserHandle InUser)
```

AST · строки 34–49

```
36 Если (!InUser.IsValid())
38   Возвращает ELoginStatus::NotLoggedIn
41 Объявляет — XUserState UserState = XUserState::SignedOut;
42 Вызывает XUserGetState(InUser, &UserState)
43 Если (UserState == XUserState::SignedIn)
45   Возвращает ELoginStatus::LoggedIn
48 Возвращает ELoginStatus::UsingLocalProfile
```

<a id="sym-539766"></a>

## FOnlineIdentityGDK::FOnlineIdentityGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 52 · function

```
FOnlineIdentityGDK::FOnlineIdentityGDK(class FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 52–62

```
52 Инициализирует — : GDKSubsystem(InSubsystem)
55 Вызывает check(GDKSubsystem)
58 Вызывает GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("LoginXSTSEndpoint"), LoginXSTSEndpoint, GEngineIni)
59 Вызывает GConfig->GetFloat(TEXT("OnlineSubsystemGDK"), TEXT("PrivilegeCheckDelayOnResume"), PrivilegeCheckDelayOnResume, GEngineIni)
61 Вызывает HookGDKEvents()
```

<a id="sym-539767"></a>

## FOnlineIdentityGDK::~FOnlineIdentityGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 64 · function

```
FOnlineIdentityGDK::~FOnlineIdentityGDK()
```

Передаёт управление UnhookGDKEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает UnhookGDKEvents()
```

<a id="sym-539768"></a>

## FOnlineIdentityGDK::GetUserAccount

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 69 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityGDK::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 69–75

```
71 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
72 Объявляет — const TSharedRef<FUserOnlineAccountGDK>* FoundUserPtr = OnlineUsers.Find(GDKUserId);
74 Возвращает FoundUserPtr ? *FoundUserPtr : TSharedPtr<FUserOnlineAccountGDK>()
```

<a id="sym-539769"></a>

## FOnlineIdentityGDK::GetAllUserAccounts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 77 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityGDK::GetAllUserAccounts() const
```

AST · строки 77–88

```
79 Объявляет — TArray<TSharedPtr<FUserOnlineAccount>> UserAccounts;
80 Вызывает UserAccounts.Empty(OnlineUsers.Num())
82 Перебор — for (const TPair<FUniqueNetIdRef, TSharedRef<FUserOnlineAccountGDK>>& Pair : OnlineUsers)
84   Вызывает UserAccounts.Emplace(Pair.Value)
87 Возвращает UserAccounts
```

<a id="sym-539770"></a>

## FOnlineIdentityGDK::Login

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 90 · function

```
bool FOnlineIdentityGDK::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 90–169

```
92 Если (LocalUserNum < 0 || LocalUserNum > MAX_LOCAL_PLAYERS)
94   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Login_Delegate)
95   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGDK::EmptyId(), FString::Printf(TEXT("Invalid controller index %d"), LocalUserNum))
96   Возвращает false
99 Объявляет — FUniqueNetIdPtr UserId = FOnlineIdentityGDK::GetUniquePlayerId(LocalUserNum);
100 Если (!UserId.IsValid())
102   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Login_Delegate)
103   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdGDK::EmptyId(), FString::Printf(TEXT("No user logged in for controller=%d"), LocalUserNum))
104   Возвращает false
107 Если (LoginXSTSEndpoint.IsEmpty())
109   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Login_Delegate)
110   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *UserId, FString())
111   Возвращает true
114 Объявляет — FGDKUserHandle GDKUser = GetUserForUniqueNetId(static_cast<const FUniqueNetIdGDK&>(*UserId));
115 Если (!GDKUser)
117   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Login_Delegate)
118   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *UserId, FString::Printf(TEXT("No user logged in for controller=%d"), LocalUserNum))
119   Возвращает false
122 Объявляет — bool bNewUserAuth = true;
123 Если (const TSharedRef<FUserOnlineAccountGDK>* OnlineUserGDK = OnlineUsers.Find(FUniqueNetIdGDK::Cast(*UserId)))
125   Если (!(*OnlineUserGDK)->GetAccessToken().IsEmpty())
127     Записывает в bNewUserAuth значение false
130 Объявляет — auto OnLoginCompleteDelegate = FOnXSTSTokenCompleteDelegate::CreateLambda( [this,bNewUserAuth](FOnlineError Result, int32 LocalUserNum, const FUniqueNetIdGDKRef& GDKUserId, const FString& ResultSignature, const FString& ResultToken) { // At this point, if we were successful, our auth token is saved on this user for using in listening delegates { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Login_Delegate); TriggerOnLoginCompleteDelegates(LocalUserNum, Result.WasSuccessful(), *GDKUserId, Result.GetErrorMessage().ToString()); } if (TSharedRef<FUserOnlineAccountGDK>* OnlineUserGDK = OnlineUsers.Find(GDKUserId)) { // Find or create an GDK context for this user FGDKContextHandle LocalUserGDKContext = GDKSubsystem->GetGDKContext(*GDKUserId); if (LocalUserGDKContext) { if (bNewUserAuth) { // Clear any stale session state from the service. Could be left over from previous runs / other titles. GDKSubsystem->GetSessionInterfaceGDK()->ClearSessionState(LocalUserGDKContext, GDKUserId); } // Check if we need to query this user's bad reputation state, and do so if needed TOptional<bool> BadReputationState((*OnlineUserGDK)->GetIsBadReputation()); if (!BadReputationState.IsSet()) { // Have this user request their bad reputation state GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGetOverallReputation>( GDKSubsystem, LocalUserGDKContext, GDKUserId, FOnGetOverallReputationCompleteDelegate::CreateThreadSafeSP(this, &FOnlineIdentityGDK::OnReputationQueryComplete)); } } } });
166 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGetXSTSToken>(GDKSubsystem, GDKUser, LocalUserNum, LoginXSTSEndpoint, MoveTemp(OnLoginCompleteDelegate))
168 Возвращает true
```

<a id="sym-539771"></a>

## FOnlineIdentityGDK::Login::__anon47866ed90202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 132 · function

```
FOnlineIdentityGDK::Login::__anon47866ed90202(FOnlineError Result, int32 LocalUserNum, const FUniqueNetIdGDKRef& GDKUserId, const FString& ResultSignature, const FString& ResultToken)
```

Лямбда AST · строки 132–164

```
131 Захват лямбды — [this,bNewUserAuth]
135 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Login_Delegate)
136 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, Result.WasSuccessful(), *GDKUserId, Result.GetErrorMessage().ToString())
139 Если (TSharedRef<FUserOnlineAccountGDK>* OnlineUserGDK = OnlineUsers.Find(GDKUserId))
142   Объявляет — FGDKContextHandle LocalUserGDKContext = GDKSubsystem->GetGDKContext(*GDKUserId);
143   Если (LocalUserGDKContext)
145     Если (bNewUserAuth)
148       Вызывает GDKSubsystem->GetSessionInterfaceGDK()->ClearSessionState(LocalUserGDKContext, GDKUserId)
152     Объявляет — TOptional<bool> BadReputationState((*OnlineUserGDK)->GetIsBadReputation());
153     Если (!BadReputationState.IsSet())
156       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGetOverallReputation>( GDKSubsystem, LocalUserGDKContext, GDKUserId, FOnGetOverallReputationCompleteDelegate::CreateThreadSafeSP(this, &FOnlineIdentityGDK::OnReputationQueryComplete))
```

<a id="sym-539772"></a>

## FOnlineIdentityGDK::Logout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 171 · function

```
bool FOnlineIdentityGDK::Logout(int32 LocalUserNum)
```

AST · строки 171–176

```
173 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_Logout_Delegate)
174 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
175 Возвращает false
```

<a id="sym-539773"></a>

## FOnlineIdentityGDK::AutoLogin

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 178 · function

```
bool FOnlineIdentityGDK::AutoLogin(int32 LocalUserNum)
```

AST · строки 178–181

```
180 Возвращает Login(LocalUserNum, FOnlineAccountCredentials())
```

<a id="sym-539774"></a>

## FOnlineIdentityGDK::GetLoginStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 183 · function

```
ELoginStatus::Type FOnlineIdentityGDK::GetLoginStatus(int32 ControllerIndex) const
```

AST · строки 183–187

```
185 Объявляет — FGDKUserHandle RequestedUser = GetUserForPlatformUserId(ControllerIndex);
186 Возвращает GetLoginStatusForUser(RequestedUser)
```

<a id="sym-539775"></a>

## FOnlineIdentityGDK::GetLoginStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 189 · function

```
ELoginStatus::Type FOnlineIdentityGDK::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 189–193

```
191 Объявляет — FGDKUserHandle RequestedUser = GetUserForUniqueNetId(static_cast<const FUniqueNetIdGDK&>(UserId));
192 Возвращает GetLoginStatusForUser(RequestedUser)
```

<a id="sym-539776"></a>

## FOnlineIdentityGDK::GetUniquePlayerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 195 · function

```
FUniqueNetIdPtr FOnlineIdentityGDK::GetUniquePlayerId(int32 ControllerIndex) const
```

AST · строки 195–204

```
197 Объявляет — FGDKUserHandle User = GetUserForPlatformUserId(ControllerIndex);
198 Если ( User.IsValid())
200   Возвращает FUniqueNetIdGDK::Create(User)
203 Возвращает nullptr
```

<a id="sym-539777"></a>

## FOnlineIdentityGDK::CreateUniquePlayerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 223 · function

```
FUniqueNetIdPtr FOnlineIdentityGDK::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 223–232

```
225 Если (Bytes && Size == sizeof(uint64))
227   Объявляет — uint64* RawUniqueId = (uint64*)Bytes;
228   Возвращает FUniqueNetIdGDK::Create(*RawUniqueId)
231 Возвращает nullptr
```

<a id="sym-539778"></a>

## FOnlineIdentityGDK::CreateUniquePlayerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 234 · function

```
FUniqueNetIdPtr FOnlineIdentityGDK::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdGDK::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает FUniqueNetIdGDK::Create(Str)
```

<a id="sym-539779"></a>

## FOnlineIdentityGDK::GetPlayerNickname

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 239 · function

```
FString FOnlineIdentityGDK::GetPlayerNickname(int32 ControllerIndex) const
```

AST · строки 239–249

```
241 Объявляет — FString PlayerNickname;
242 Объявляет — FGDKUserHandle RequestedUser = GetUserForPlatformUserId(ControllerIndex);
243 Если ( RequestedUser )
245   Записывает в PlayerNickname значение GetPlayerNickname(RequestedUser)
248 Возвращает PlayerNickname
```

<a id="sym-539780"></a>

## FOnlineIdentityGDK::GetPlayerNickname

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 251 · function

```
FString FOnlineIdentityGDK::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 251–262

```
253 Объявляет — FString PlayerNickname;
255 Объявляет — FGDKUserHandle RequestedUser = GetUserForUniqueNetId(*FUniqueNetIdGDK::Cast(UserId));
256 Если (RequestedUser)
258   Записывает в PlayerNickname значение GetPlayerNickname(RequestedUser)
261 Возвращает PlayerNickname
```

<a id="sym-539781"></a>

## FOnlineIdentityGDK::GetPlayerNickname

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 264 · function

```
FString FOnlineIdentityGDK::GetPlayerNickname(const FGDKUserHandle RequestedUser) const
```

AST · строки 264–281

```
266 Объявляет — FString PlayerNickname;
268 Объявляет — uint64 RequestedUserId;
269 Если (SUCCEEDED(XUserGetId(RequestedUser, &RequestedUserId)))
271   Записывает в PlayerNickname значение FOnlineUserInfoGDK::FilterPlayerName(IGDKRuntimeModule::Get().GetGamertag(RequestedUser))
273   Вызывает UE_LOG_ONLINE_IDENTITY(VeryVerbose, TEXT("[FOnlineIdentityGDK LocalPlayer Info] XUID: [%llu] Nickname: [%s]"), RequestedUserId, *PlayerNickname)
275 Иначе
277   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("[FOnlineIdentityGDK::GetPlayerNickname] User was invalid"))
280 Возвращает PlayerNickname
```

<a id="sym-539782"></a>

## FOnlineIdentityGDK::GetAuthToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 283 · function

```
FString FOnlineIdentityGDK::GetAuthToken(int32 ControllerIndex) const
```

AST · строки 283–303

```
285 Объявляет — FString AuthToken;
287 Объявляет — FUniqueNetIdPtr UserId = GetUniquePlayerId(ControllerIndex);
288 Если (UserId.IsValid())
290   Объявляет — TSharedPtr<FUserOnlineAccountGDK> UserAccount = StaticCastSharedPtr<FUserOnlineAccountGDK>(GetUserAccount(*UserId));
291   Если (UserAccount.IsValid())
293     Записывает в AuthToken значение UserAccount->GetAccessToken()
297 Если (AuthToken.IsEmpty())
299   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("There was no AuthToken stored for ControllerId %d"), ControllerIndex)
302 Возвращает AuthToken
```

<a id="sym-539783"></a>

## FOnlineIdentityGDK::RevokeAuthToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 305 · function

```
void FOnlineIdentityGDK::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 305–314

```
307 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityGDK::RevokeAuthToken not implemented"))
308 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
309 Вызывает GDKSubsystem->ExecuteNextTick([UserIdRef, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_RevokeAuthToken_Delegate); Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-539784"></a>

## FOnlineIdentityGDK::RevokeAuthToken::__anon47866ed90302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 310 · function

```
FOnlineIdentityGDK::RevokeAuthToken::__anon47866ed90302()
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [UserIdRef, Delegate]
311 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_RevokeAuthToken_Delegate)
312 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-539785"></a>

## FOnlineIdentityGDK::GetUserForUniqueNetId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 316 · function

```
FGDKUserHandle FOnlineIdentityGDK::GetUserForUniqueNetId(const FUniqueNetIdGDK & UniqueId) const
```

AST · строки 316–319

```
318 Возвращает IGDKRuntimeModule::Get().GetUserHandleByXUserId(UniqueId.ToUint64())
```

<a id="sym-539786"></a>

## FOnlineIdentityGDK::GetUserForPlatformUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 321 · function

```
FGDKUserHandle FOnlineIdentityGDK::GetUserForPlatformUserId(int32 PlatformUserId) const
```

AST · строки 321–324

```
323 Возвращает IGDKRuntimeModule::Get().GetUserHandleByPlatformId(GetPlatformUserIdFromLocalUserNum(PlatformUserId))
```

<a id="sym-539787"></a>

## FOnlineIdentityGDK::GetPlatformUserIdFromGDKUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 326 · function

```
FPlatformUserId FOnlineIdentityGDK::GetPlatformUserIdFromGDKUser(FGDKUserHandle InUser) const
```

AST · строки 326–334

```
328 Если (!InUser)
330   Возвращает PLATFORMUSERID_NONE
333 Возвращает IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(InUser)
```

<a id="sym-539788"></a>

## FOnlineIdentityGDK::GetCachedUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 336 · function

```
TArray<FGDKUserHandle> & FOnlineIdentityGDK::GetCachedUsers()
```

Границы Ctags · строки 336–339

```
338 Возвращает CachedUsers
```

<a id="sym-539789"></a>

## FOnlineIdentityGDK::AddUserAccount

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 341 · function

```
bool FOnlineIdentityGDK::AddUserAccount(FGDKUserHandle InUser)
```

AST · строки 341–369

```
343 Если (InUser)
345   Объявляет — uint64 UserId;
346   Если (SUCCEEDED(XUserGetId(InUser, &UserId)))
348     Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Create(UserId);
349     Если (!OnlineUsers.Contains(GDKUserId))
351       Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("User %s added to OnlineUsers"), *GDKUserId->ToString())
352       Объявляет — TSharedRef<FUserOnlineAccountGDK> OnlineUser(MakeShared<FUserOnlineAccountGDK>(InUser, AsShared()));
353       Вызывает OnlineUsers.Add(GDKUserId, MoveTemp(OnlineUser))
354       Вызывает CachedUsers.Add(InUser)
355       Возвращает true
357     Иначе
359       Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("User %s already exists in OnlineUsers"), *GDKUserId->ToString())
362   Иначе
364     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("User does not have a xuid"))
368 Возвращает false
```

<a id="sym-539790"></a>

## FOnlineIdentityGDK::RemoveUserAccount

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 371 · function

```
bool FOnlineIdentityGDK::RemoveUserAccount(FGDKUserHandle InUser)
```

AST · строки 371–396

```
373 Если (InUser)
375   Объявляет — uint64 UserId;
376   Если (SUCCEEDED(XUserGetId(InUser, &UserId)))
378     Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Create(UserId);
379     Если (OnlineUsers.Remove(GDKUserId) > 0 && CachedUsers.Remove(InUser) > 0)
381       Возвращает true
383     Иначе
385       Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("User %s not found in OnlineUsers"), *GDKUserId->ToString())
388   Иначе
390     Вызывает check(!CachedUsers.Contains(InUser))
391     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("User does not have a xuid"))
395 Возвращает false
```

<a id="sym-539791"></a>

## FOnlineIdentityGDK::RefreshGamepadsAndUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 400 · function

```
void FOnlineIdentityGDK::RefreshGamepadsAndUsers()
```

AST · строки 400–467

```
402 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("RefreshGamepadsAndUsers"))
404 Объявляет — const FScopeLock CachedUsersScopeLock(&CachedUsersLock);
406 Объявляет — const TArray<FGDKUserHandle> AllUsers = IGDKRuntimeModule::Get().GetAllUserHandles();
408 Объявляет — TArray<FUniqueNetIdGDKRef> UserReputationsToQuery;
411 Перебор — for( const FGDKUserHandle& User : AllUsers )
413   Если (ensure(User.IsValid()))
415     Объявляет — const bool bIsNewUser = AddUserAccount(User);
416     Если (bIsNewUser)
418       Объявляет — uint64 UserId;
419       Если (SUCCEEDED(XUserGetId(User, &UserId)))
421         Вызывает UserReputationsToQuery.Add(FUniqueNetIdGDK::Create(UserId))
427 Цикл — for (GDKUserAccountMap::TIterator UserIter(OnlineUsers); UserIter; ++UserIter)
429   Объявляет — bool bFound = false;
430   Перебор — for( const FGDKUserHandle& User : AllUsers )
432     Если (ensure(User.IsValid()))
434       Объявляет — uint64 UserId;
435       Если (SUCCEEDED(XUserGetId(User, &UserId)) && *StaticCastSharedRef<const FUniqueNetIdGDK>(UserIter.Key()) == UserId)
437         Записывает в bFound значение true
438         Выходит из ближайшего цикла или switch — break;
443   Если (!bFound)
445     Вызывает CachedUsers.Remove(UserIter->Value->GetUserHandle())
446     Вызывает UserIter.RemoveCurrent()
451 Если (UserReputationsToQuery.Num() > 0)
453   Объявляет — FUniqueNetIdPtr LocalSignedInUser = GetFirstSignedInUser(AsShared());
454   Если (LocalSignedInUser.IsValid())
456     Объявляет — FGDKContextHandle LocalUserGDKContext = GDKSubsystem->GetGDKContext(*LocalSignedInUser);
457     Если (LocalUserGDKContext)
459       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKGetOverallReputation>( GDKSubsystem, LocalUserGDKContext, MoveTemp(UserReputationsToQuery), FOnGetOverallReputationCompleteDelegate::CreateThreadSafeSP(this, &FOnlineIdentityGDK::OnReputationQueryComplete))
```

<a id="sym-539792"></a>

## FOnlineIdentityGDK::OnReputationQueryComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 469 · function

```
void FOnlineIdentityGDK::OnReputationQueryComplete(const TUniqueNetIdMap<bool> & UserIsBadMap)
```

AST · строки 469–483

```
471 Перебор — for (const TPair<FUniqueNetIdRef, bool>& Pair : UserIsBadMap)
473   Если (TSharedRef<FUserOnlineAccountGDK>* GDKUserPtr = OnlineUsers.Find(Pair.Key))
475     Вызывает (*GDKUserPtr)->SetBadReputation(Pair.Value)
476     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("Setting User %s's BadReputation to %s"), *Pair.Key->ToString(), Pair.Value ? TEXT("1") : TEXT("0"))
478   Иначе
480     Вызывает UE_LOG_ONLINE_IDENTITY(Verbose, TEXT("User %s no longer present, but their BadReputation was %s"), *Pair.Key->ToString(), Pair.Value ? TEXT("1") : TEXT("0"))
```

<a id="sym-539793"></a>

## FOnlineIdentityGDK::SetUserXSTSToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 485 · function

```
void FOnlineIdentityGDK::SetUserXSTSToken(FGDKUserHandle User,const FString & AuthToken)
```

AST · строки 485–502

```
487 Вызывает check(User)
489 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Create(User);
491 Объявляет — const TSharedRef<FUserOnlineAccountGDK>* const FoundUser = OnlineUsers.Find(GDKUserId);
492 Если (FoundUser == nullptr)
494   Объявляет — TSharedRef<FUserOnlineAccountGDK> OnlineUser(MakeShared<FUserOnlineAccountGDK>(User, AsShared()));
495   Вызывает OnlineUser->SetAccessToken(AuthToken)
496   Вызывает OnlineUsers.Add(GDKUserId, OnlineUser)
498 Иначе
500   Вызывает (*FoundUser)->SetAccessToken(AuthToken)
```

<a id="sym-539794"></a>

## FOnlineIdentityGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 504 · function

```
void FOnlineIdentityGDK::HandleAppResume()
```

AST · строки 504–509

```
506 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("FOnlineIdentityGDK::HandleAppResume"))
507 Вызывает RefreshGamepadsAndUsers()
508 Записывает в PendingPrivilegeCheckDelay значение PrivilegeCheckDelayOnResume
```

<a id="sym-539795"></a>

## FOnlineIdentityGDK::OnEngineInitComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 511 · function

```
void FOnlineIdentityGDK::OnEngineInitComplete()
```

Передаёт управление RefreshGamepadsAndUsers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает RefreshGamepadsAndUsers()
```

<a id="sym-539796"></a>

## FOnlineIdentityGDK::OnPostPIEStarted

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 517 · function

```
void FOnlineIdentityGDK::OnPostPIEStarted(bool bIsSimulating)
```

AST · строки 517–521

```
519 Вызывает RefreshGamepadsAndUsers()
520 Вызывает TriggerOnPIEUsersRefreshedDelegates()
```

<a id="sym-539797"></a>

## FOnlineIdentityGDK::HookGDKEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 524 · function

```
void FOnlineIdentityGDK::HookGDKEvents()
```

AST · строки 524–537

```
526 Записывает в AppInitComplete значение FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FOnlineIdentityGDK::OnEngineInitComplete)
528 Ветка препроцессора — #if WITH_EDITOR
529   Записывает в PostPIEStartedHandle значение FEditorDelegates::PostPIEStarted.AddRaw(this, &FOnlineIdentityGDK::OnPostPIEStarted)
532 Записывает в InputDeviceConnectionChanged значение IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().AddRaw(this, &FOnlineIdentityGDK::OnInputDeviceConnectionChange)
533 Записывает в InputDevicePairingChanged значение IPlatformInputDeviceMapper::Get().GetOnInputDevicePairingChange().AddRaw(this, &FOnlineIdentityGDK::OnInputDevicePairingChange)
535 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FOnlineIdentityGDK::HandleAppResume)
```

<a id="sym-539798"></a>

## FOnlineIdentityGDK::UnhookGDKEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 539 · function

```
void FOnlineIdentityGDK::UnhookGDKEvents()
```

AST · строки 539–547

```
541 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(AppInitComplete)
542 Ветка препроцессора — #if WITH_EDITOR
543   Вызывает FEditorDelegates::PostPIEStarted.Remove(PostPIEStartedHandle)
545 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDeviceConnectionChange().Remove(InputDeviceConnectionChanged)
546 Вызывает IPlatformInputDeviceMapper::Get().GetOnInputDevicePairingChange().Remove(InputDevicePairingChanged)
```

<a id="sym-539799"></a>

## FOnlineIdentityGDK::GetUserPrivilege

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 549 · function

```
void FOnlineIdentityGDK::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 549–555

```
551 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
552 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(UserId);
554 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKGetUserPrivilege>(GDKSubsystem, GDKContext, GDKUserId, Privilege, Delegate, ShowResolveUI)
```

<a id="sym-539800"></a>

## FOnlineIdentityGDK::GetPlatformUserIdFromUniqueNetId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 557 · function

```
FPlatformUserId FOnlineIdentityGDK::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 557–562

```
559 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UniqueNetId);
560 Объявляет — FGDKUserHandle UserHandle = GetUserForUniqueNetId(*GDKUserId);
561 Возвращает IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(UserHandle)
```

<a id="sym-539801"></a>

## FOnlineIdentityGDK::GetAuthType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 564 · function

```
FString FOnlineIdentityGDK::GetAuthType() const
```

AST · строки 564–567

```
566 Возвращает FString(TEXT("xbl"))
```

<a id="sym-539802"></a>

## FOnlineIdentityGDK::GetLinkedAccountAuthToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 569 · function

```
void FOnlineIdentityGDK::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString &,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

AST · строки 569–605

```
571 Объявляет — FExternalAuthToken ExternalToken;
572 Записывает в ExternalToken.TokenString значение GetAuthToken(LocalUserNum)
575 Если (!ExternalToken.HasTokenString())
578   Объявляет — FOnlineIdentityGDK* MutableThis = const_cast<FOnlineIdentityGDK*>(this);
580   Объявляет — TSharedRef<FDelegateHandle> DelegateHandleRef = MakeShared<FDelegateHandle>();
581   Записывает в *DelegateHandleRef значение MutableThis->AddOnLoginCompleteDelegate_Handle(LocalUserNum, FOnLoginCompleteDelegate::CreateLambda([this, Delegate, DelegateHandleRef](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error) { if (bWasSuccessful) { FExternalAuthToken ExternalToken; ExternalToken.TokenString = GetAuthToken(LocalUserNum); Delegate.ExecuteIfBound(LocalUserNum, ExternalToken.HasTokenString(), ExternalToken); } else { UE_LOG_ONLINE(Warning, TEXT("[%hs] Login attempt failed for user [%d], unable to retrieve Linked Account Auth Token"), __FUNCTION__, LocalUserNum); Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken()); } FOnlineIdentityGDK* MutableThis = const_cast<FOnlineIdentityGDK*>(this); MutableThis->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandleRef); }))
599   Вызывает MutableThis->AutoLogin(LocalUserNum)
601 Иначе
603   Вызывает Delegate.ExecuteIfBound(LocalUserNum, ExternalToken.HasTokenString(), ExternalToken)
```

<a id="sym-539803"></a>

## FOnlineIdentityGDK::GetLinkedAccountAuthToken::__anon47866ed90402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 582 · function

```
FOnlineIdentityGDK::GetLinkedAccountAuthToken::__anon47866ed90402(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error)
```

Лямбда AST · строки 582–597

```
581 Захват лямбды — [this, Delegate, DelegateHandleRef]
583 Если (bWasSuccessful)
585   Объявляет — FExternalAuthToken ExternalToken;
586   Записывает в ExternalToken.TokenString значение GetAuthToken(LocalUserNum)
587   Вызывает Delegate.ExecuteIfBound(LocalUserNum, ExternalToken.HasTokenString(), ExternalToken)
589 Иначе
591   Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] Login attempt failed for user [%d], unable to retrieve Linked Account Auth Token"), __FUNCTION__, LocalUserNum)
592   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
595 Объявляет — FOnlineIdentityGDK* MutableThis = const_cast<FOnlineIdentityGDK*>(this);
596 Вызывает MutableThis->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandleRef)
```

<a id="sym-539804"></a>

## FOnlineIdentityGDK::OnUserAdded

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 607 · function

```
void FOnlineIdentityGDK::OnUserAdded(FGDKUserHandle InUserAdded)
```

AST · строки 607–622

```
609 Вызывает AddUserAccount(InUserAdded)
611 Объявляет — ELoginStatus::Type LoginStatus = GetLoginStatusForUser(InUserAdded);
612 Объявляет — const FPlatformUserId PlatformUserId = GetPlatformUserIdFromGDKUser(InUserAdded);
614 Объявляет — FUniqueNetIdGDKRef NewUserAdded = FUniqueNetIdGDK::Create(InUserAdded);
616 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("UserAdded PlatformUserId %d"), PlatformUserId.GetInternalId())
620 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_OnUserAdded_Delegate)
621 Вызывает TriggerOnLoginStatusChangedDelegates(PlatformUserId, (LoginStatus != ELoginStatus::LoggedIn) ? ELoginStatus::LoggedIn : ELoginStatus::NotLoggedIn, LoginStatus, *NewUserAdded)
```

<a id="sym-539805"></a>

## FOnlineIdentityGDK::OnUserRemoved

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 624 · function

```
void FOnlineIdentityGDK::OnUserRemoved(FGDKUserHandle InUserRemoved)
```

AST · строки 624–645

```
626 Вызывает RemoveUserAccount(InUserRemoved)
628 Объявляет — const FPlatformUserId PlatformUserId = GetPlatformUserIdFromGDKUser(InUserRemoved);
630 Объявляет — FUniqueNetIdGDKRef NewUserRemoved = FUniqueNetIdGDK::Create(InUserRemoved);
632 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("UserRemoved PlatformUserId %d"), PlatformUserId.GetInternalId())
636 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_OnUserRemoved_Delegate)
637 Вызывает TriggerOnLoginStatusChangedDelegates(PlatformUserId, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *NewUserRemoved)
640 Объявляет — FOnlinePresenceGDKPtr PresenceInterface(GDKSubsystem->GetPresenceGDK());
641 Если (PresenceInterface.IsValid())
643   Вызывает PresenceInterface->ClearAllStatUpdateSubscriptionsForUser(NewUserRemoved)
```

<a id="sym-539806"></a>

## FOnlineIdentityGDK::OnInputDeviceConnectionChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 647 · function

```
void FOnlineIdentityGDK::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

AST · строки 647–654

```
650 Если (NewConnectionState == EInputDeviceConnectionState::Disconnected)
652   Вызывает RefreshGamepadsAndUsers()
```

<a id="sym-539807"></a>

## FOnlineIdentityGDK::OnInputDevicePairingChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 656 · function

```
void FOnlineIdentityGDK::OnInputDevicePairingChange(FInputDeviceId InputDeviceId,FPlatformUserId InNewUserId,FPlatformUserId InOldUserId)
```

AST · строки 656–704

```
658 Вызывает RefreshGamepadsAndUsers()
660 Объявляет — TOptional<uint64> PreviousUserXuid = IGDKRuntimeModule::Get().GetXUserIdByPlatformId(InOldUserId);
661 Объявляет — TOptional<uint64> NewUserXuid = IGDKRuntimeModule::Get().GetXUserIdByPlatformId(InNewUserId);
663 Объявляет — FUniqueNetIdGDKRef PreviousUserId = PreviousUserXuid.IsSet() ? FUniqueNetIdGDK::Create(PreviousUserXuid.GetValue()) : FUniqueNetIdGDK::EmptyId();
664 Объявляет — FUniqueNetIdGDKRef NewUserId = NewUserXuid.IsSet() ? FUniqueNetIdGDK::Create(NewUserXuid.GetValue()) : FUniqueNetIdGDK::EmptyId();
666 Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Triggering OnInputDevicePairingChange with ControllerIndex %d, PreviousUser '%s', NewUser '%s'"), InputDeviceId.GetId(), *PreviousUserId->ToString(), *NewUserId->ToString())
669 Если (InputDeviceId.IsValid())
671   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
676   Объявляет — const FInputDeviceId DefaultDeviceId = DeviceMapper.GetDefaultInputDevice();
677   Объявляет — auto IsConnectedDevice = [&DeviceMapper, &DefaultDeviceId]( const FInputDeviceId& DeviceId ) { return (DeviceId != DefaultDeviceId) && (DeviceMapper.GetInputDeviceConnectionState(DeviceId) == EInputDeviceConnectionState::Connected); };
682   Объявляет — TArray<FInputDeviceId> Dummy;
683   Если (InOldUserId.IsValid())
685     Вызывает DeviceMapper.GetAllInputDevicesForUser(InOldUserId, Dummy)
687   Объявляет — int32 PreviousUserControllerNum = Algo::CountIf( Dummy, IsConnectedDevice );
689   Вызывает Dummy.Reset()
690   Если (InNewUserId.IsValid())
692     Вызывает DeviceMapper.GetAllInputDevicesForUser(InNewUserId, Dummy)
694   Объявляет — int32 NewUserControllerNum = Algo::CountIf( Dummy, IsConnectedDevice );
697   Объявляет — FControllerPairingChangedUserInfo PreviousUserInfo(*PreviousUserId, PreviousUserControllerNum);
698   Объявляет — FControllerPairingChangedUserInfo NewUserInfo(*NewUserId, NewUserControllerNum);
700   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineIdentityGDK_InputDevicePairingChanged_Delegate)
702   Вызывает TriggerOnControllerPairingChangedDelegates(InputDeviceId.GetId(), PreviousUserInfo, NewUserInfo)
```

<a id="sym-539808"></a>

## FOnlineIdentityGDK::OnInputDevicePairingChange::__anon47866ed90502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 678 · function

```
FOnlineIdentityGDK::OnInputDevicePairingChange::__anon47866ed90502( const FInputDeviceId& DeviceId )
```

Лямбда AST · строки 678–680

```
677 Захват лямбды — [&DeviceMapper, &DefaultDeviceId]
679 Возвращает (DeviceId != DefaultDeviceId) && (DeviceMapper.GetInputDeviceConnectionState(DeviceId) == EInputDeviceConnectionState::Connected)
```

<a id="sym-539809"></a>

## FOnlineIdentityGDK::OnUserLoginChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 706 · function

```
void FOnlineIdentityGDK::OnUserLoginChange(bool bIsSignIn,int32 UserId,int32 UserIndex)
```

AST · строки 706–720

```
708 Объявляет — const FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(GetPlatformUserIdFromLocalUserNum(UserId));
709 Если (UserHandle.IsValid())
711   Если (bIsSignIn)
713     Вызывает OnUserAdded(UserHandle)
715   Иначе
717     Вызывает OnUserRemoved(UserHandle)
```

<a id="sym-539810"></a>

## FOnlineIdentityGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 722 · function

```
void FOnlineIdentityGDK::Tick(const float DeltaTime)
```

AST · строки 722–728

```
724 Если (PendingPrivilegeCheckDelay > 0)
726   Обновляет PendingPrivilegeCheckDelay операцией -= с DeltaTime
```

<a id="sym-539811"></a>

## FUserOnlineAccountGDK::GetAccessToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 733 · function

```
FString FUserOnlineAccountGDK::GetAccessToken() const
```

AST · строки 733–736

```
735 Возвращает UserXSTSToken
```

<a id="sym-539812"></a>

## FUserOnlineAccountGDK::SetAccessToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 738 · function

```
void FUserOnlineAccountGDK::SetAccessToken(const FString & AuthToken)
```

Выполняет присваивание UserXSTSToken из AuthToken. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 738–741

```
740 Записывает в UserXSTSToken значение AuthToken
```

<a id="sym-539813"></a>

## FUserOnlineAccountGDK::SetBadReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 743 · function

```
void FUserOnlineAccountGDK::SetBadReputation(const bool bIsBadReputation)
```

AST · строки 743–746

```
745 Вызывает UserAttributes.Add(BAD_REPUTATION_ATTRIBUTE, bIsBadReputation ? TEXT("1") : TEXT("0"))
```

<a id="sym-539814"></a>

## FUserOnlineAccountGDK::GetIsBadReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 748 · function

```
TOptional<bool> FUserOnlineAccountGDK::GetIsBadReputation() const
```

AST · строки 748–758

```
750 Объявляет — TOptional<bool> ReturnValue;
752 Если (const FString* BadReputationStringPtr = UserAttributes.Find(BAD_REPUTATION_ATTRIBUTE))
754   Записывает в ReturnValue значение TOptional<bool>(BadReputationStringPtr->ToBool())
757 Возвращает ReturnValue
```

<a id="sym-539815"></a>

## FUserOnlineAccountGDK::GetAuthAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 760 · function

```
bool FUserOnlineAccountGDK::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetUserAttribute с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает GetUserAttribute(AttrName, OutAttrValue)
```

<a id="sym-539816"></a>

## FUserOnlineAccountGDK::SetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 765 · function

```
bool FUserOnlineAccountGDK::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

AST · строки 765–780

```
768 Объявляет — const FString* const ExistingAttrPtr = UserAttributes.Find(AttrName);
769 Если (ExistingAttrPtr != nullptr)
771   Если (ExistingAttrPtr->Equals(AttrValue))
773     Возвращает false
778 Вызывает UserAttributes.Add(AttrName, AttrValue)
779 Возвращает true
```

<a id="sym-539817"></a>

## FUserOnlineAccountGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 782 · function

```
FUniqueNetIdRef FUserOnlineAccountGDK::GetUserId() const
```

Возвращает результат UserId.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает UserId.ToSharedRef()
```

<a id="sym-539818"></a>

## FUserOnlineAccountGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 787 · function

```
FString FUserOnlineAccountGDK::GetRealName() const
```

Возвращает результат GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает GetDisplayName()
```

<a id="sym-539819"></a>

## FUserOnlineAccountGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 792 · function

```
FString FUserOnlineAccountGDK::GetDisplayName(const FString & Platform) const
```

AST · строки 792–806

```
794 Объявляет — FString Result;
796 Объявляет — const FOnlineIdentityGDKPtr IdentityInterface = IdentityInterfaceWeakPtr.Pin();
797 Если (!IdentityInterface.IsValid())
799   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("[FUserOnlineAccountGDK::GetDisplayName] Couldn't get the identity interface"))
800   Возвращает Result
803 Записывает в Result значение IdentityInterface->GetPlayerNickname(UserData)
805 Возвращает Result
```

<a id="sym-539820"></a>

## FUserOnlineAccountGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 808 · function

```
bool FUserOnlineAccountGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 808–819

```
810 Объявляет — const FString* const ExistingAttrPtr = UserAttributes.Find(AttrName);
811 Если (ExistingAttrPtr != nullptr)
813   Записывает в OutAttrValue значение *ExistingAttrPtr
814   Возвращает true
817 Вызывает OutAttrValue.Empty()
818 Возвращает false
```

<a id="sym-539821"></a>

## DebugLogReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 911 · function

```
void DebugLogReputation()
```

AST · строки 911–951

```
913 Объявляет — FOnlineSubsystemGDK* const GDKSubsystem = static_cast<FOnlineSubsystemGDK*>(IOnlineSubsystem::Get(GDK_SUBSYSTEM));
915 Если (GDKSubsystem == nullptr)
917   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("DebugLogReputation: couldn't get an online subsystem"))
918   Завершает вызов без значения
921 Объявляет — const IOnlineIdentityPtr IdentityInterface = GDKSubsystem->GetIdentityInterface();
922 Если (!IdentityInterface.IsValid())
924   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("DebugLogReputation: couldn't get the identity interface"))
925   Завершает вызов без значения
928 Объявляет — const FUniqueNetIdPtr UserId = GetFirstSignedInUser(IdentityInterface);
929 Если (!UserId.IsValid())
931   Вызывает UE_LOG_ONLINE_IDENTITY(Warning, TEXT("DebugLogReputation: invalid UserId"))
932   Завершает вызов без значения
935 Объявляет — FUniqueNetIdGDKRef UserIdGDKRef = StaticCastSharedRef<const FUniqueNetIdGDK>(UserId.ToSharedRef());
937 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*UserId);
938 Объявляет — TArray<FUniqueNetIdGDKRef> UserIdArray;
939 Вызывает UserIdArray.Add(UserIdGDKRef)
941 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKGetOverallReputation>(GDKSubsystem, GDKContext, MoveTemp(UserIdArray), FOnGetOverallReputationCompleteDelegate::CreateLambda([IdentityInterface](const UserReputationMap& UsersWithBadReputation) { for (const UserReputationMap::ElementType& UserPair : UsersWithBadReputation) { UE_LOG_ONLINE_IDENTITY(Log, TEXT("DebugLogReputation: user %s, OverallReputationIsBad: %s"), *IdentityInterface->GetPlayerNickname(*UserPair.Key), UserPair.Value ? TEXT("true") : TEXT("false")); } }))
```

<a id="sym-539822"></a>

## DebugLogReputation::__anon47866ed90602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineIdentityInterfaceGDK.cpp, строка 943 · function

```
DebugLogReputation::__anon47866ed90602(const UserReputationMap& UsersWithBadReputation)
```

Лямбда AST · строки 943–950

```
942 Захват лямбды — [IdentityInterface]
944 Перебор — for (const UserReputationMap::ElementType& UserPair : UsersWithBadReputation)
946   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("DebugLogReputation: user %s, OverallReputationIsBad: %s"), *IdentityInterface->GetPlayerNickname(*UserPair.Key), UserPair.Value ? TEXT("true") : TEXT("false"))
```

<a id="sym-539823"></a>

## FOnlineLeaderboardsGDK::FOnlineLeaderboardsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 14 · function

```
FOnlineLeaderboardsGDK::FOnlineLeaderboardsGDK(class FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 14–16

```
14 Инициализирует — : GDKSubsystem(InSubsystem)
15 Пустое тело функции.
```

<a id="sym-539824"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 18 · function

```
bool FOnlineLeaderboardsGDK::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 18–92

```
20 Если ( !GDKSubsystem )
22   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT( "ReadLeaderboards failed. GDKSubsystem is null."))
23   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboards_Delegate)
24   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
25   Возвращает false
28 Объявляет — FOnlineAsyncTaskManager* AsyncTaskManager = GDKSubsystem->GetAsyncTaskManager();
29 Если (!AsyncTaskManager)
31   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get AsyncTaskManager from Online Subsystem"))
32   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboards_Delegate)
33   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
34   Возвращает false
48 Объявляет — FGDKContextHandle GDKContext;
50 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
51 Вызывает check(Identity.IsValid())
53 Объявляет — TArray<FGDKUserHandle >& Users = Identity->GetCachedUsers();
54 Перебор — for (const FGDKUserHandle& User : Users)
56   Объявляет — XUserState UserState = XUserState::SignedOut;
57   Вызывает XUserGetState(User, &UserState)
59   Если (UserState != XUserState::SignedIn)
61     Переходит к следующей итерации — continue;
64   Записывает в GDKContext значение GDKSubsystem->GetGDKContext(User)
65   Если (GDKContext.IsValid())
67     Выходит из ближайшего цикла или switch — break;
71 Если (!GDKContext.IsValid())
73   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to obtain an GDKContext to retrieve leaderboards data."))
74   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
75   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboards_Delegate)
76   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
77   Возвращает false
80 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKReadLeaderboards>( GDKSubsystem, GDKContext, TArray<FOnlineLeaderboardReadRef>(), ReadObject, Players, XblSocialGroupType::None, ReadObject->SortedColumn, false, FOnReadLeaderboardsCompleteDelegate::CreateThreadSafeSP(this, &FOnlineLeaderboardsGDK::OnReadLeaderboardsComplete))
91 Возвращает true
```

<a id="sym-539825"></a>

## FOnlineLeaderboardsGDK::OnReadLeaderboardsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 94 · function

```
void FOnlineLeaderboardsGDK::OnReadLeaderboardsComplete(bool bSuccess)
```

AST · строки 94–98

```
96 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_OnReadLeaderboardsComplete_Delegate)
97 Вызывает TriggerOnLeaderboardReadCompleteDelegates(bSuccess)
```

<a id="sym-539826"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboardsForFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 100 · function

```
bool FOnlineLeaderboardsGDK::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 100–169

```
102 Если ( !GDKSubsystem )
104   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT( "ReadLeaderboardsForFriends failed. GDKSubsystem is null."))
105   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
106   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsForFriends_Delegate)
107   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
108   Возвращает false
111 Объявляет — FOnlineAsyncTaskManager* AsyncTaskManager = GDKSubsystem->GetAsyncTaskManager();
112 Если (!AsyncTaskManager)
114   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get AsyncTaskManager from Online Subsystem"))
115   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsForFriends_Delegate)
116   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
117   Возвращает false
129 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(LocalUserNum);
130 Если (!GDKContext.IsValid())
132   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to obtain an FGDKContextHandle to retrieve leaderboards data."))
133   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
134   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsForFriends_Delegate)
135   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
136   Возвращает false
139 Объявляет — FString StatName;
140 Если (ReadObject->ColumnMetadata.Num() > 0)
142   Записывает в StatName значение ReadObject->SortedColumn
145 Если (StatName.IsEmpty())
147   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failing Leaderboards request. No statistic requested for friends leaderboard."))
148   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
149   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsForFriends_Delegate)
150   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
151   Возвращает false
154 Объявляет — TArray<FUniqueNetIdRef> Players;
155 Вызывает Players.Add(GDKSubsystem->GetIdentityInterface()->GetUniquePlayerId(LocalUserNum).ToSharedRef())
157 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKReadLeaderboards>( GDKSubsystem, GDKContext, TArray<FOnlineLeaderboardReadRef>(), ReadObject, Players, XblSocialGroupType::People, StatName, true, FOnReadLeaderboardsCompleteDelegate::CreateThreadSafeSP(this, &FOnlineLeaderboardsGDK::OnReadLeaderboardsForFriendsComplete))
168 Возвращает true
```

<a id="sym-539827"></a>

## FOnlineLeaderboardsGDK::OnReadLeaderboardsForFriendsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 171 · function

```
void FOnlineLeaderboardsGDK::OnReadLeaderboardsForFriendsComplete(bool bSuccess)
```

AST · строки 171–175

```
173 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_OnReadLeaderboardsForFriendsComplete_Delegate)
174 Вызывает TriggerOnLeaderboardReadCompleteDelegates(bSuccess)
```

<a id="sym-539828"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboardsAroundRank

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 177 · function

```
bool FOnlineLeaderboardsGDK::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 177–183

```
179 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsGDK::ReadLeaderboardsAroundRank is currently not supported."))
180 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsAroundRank_Delegate)
181 Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
182 Возвращает false
```

<a id="sym-539829"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboardsAroundUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 184 · function

```
bool FOnlineLeaderboardsGDK::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 184–252

```
186 Если (!GDKSubsystem)
188   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("ReadLeaderboards failed. GDKSubsystem is null."))
189   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsAroundUser_Delegate)
190   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
191   Возвращает false
194 Объявляет — FOnlineAsyncTaskManager* AsyncTaskManager = GDKSubsystem->GetAsyncTaskManager();
195 Если (!AsyncTaskManager)
197   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to get AsyncTaskManager from Online Subsystem"))
198   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsAroundUser_Delegate)
199   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
200   Возвращает false
205 Объявляет — FGDKContextHandle GDKContext;
207 Объявляет — FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
208 Вызывает check(Identity.IsValid())
210 Объявляет — TArray<FGDKUserHandle >& Users = Identity->GetCachedUsers();
211 Перебор — for (const FGDKUserHandle& User : Users)
213   Объявляет — XUserState UserState = XUserState::SignedOut;
214   Вызывает XUserGetState(User, &UserState)
216   Если (UserState != XUserState::SignedIn)
218     Переходит к следующей итерации — continue;
221   Записывает в GDKContext значение GDKSubsystem->GetGDKContext(User)
222   Если (GDKContext.IsValid())
224     Выходит из ближайшего цикла или switch — break;
228 Если (!GDKContext.IsValid())
230   Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Failed to obtain an GDKContext to retrieve leaderboards data."))
231   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
232   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_ReadLeaderboardsAroundUser_Delegate)
233   Вызывает TriggerOnLeaderboardReadCompleteDelegates(false)
234   Возвращает false
237 Объявляет — TArray<FUniqueNetIdRef> Players;
238 Вызывает Players.Add(Player)
240 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKReadLeaderboards>( GDKSubsystem, GDKContext, TArray<FOnlineLeaderboardReadRef>(), ReadObject, Players, XblSocialGroupType::None, ReadObject->SortedColumn, true, FOnReadLeaderboardsCompleteDelegate::CreateThreadSafeSP(this, &FOnlineLeaderboardsGDK::OnReadLeaderboardsComplete))
251 Возвращает true
```

<a id="sym-539830"></a>

## FOnlineLeaderboardsGDK::FreeStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 254 · function

```
void FOnlineLeaderboardsGDK::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

Передаёт управление UNREFERENCED_PARAMETER с аргументами ReadObject. Сам вызов записан как отдельная инструкция.

AST · строки 254–258

```
256 Вызывает UNREFERENCED_PARAMETER(ReadObject)
```

<a id="sym-539831"></a>

## FOnlineLeaderboardsGDK::WriteLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 260 · function

```
bool FOnlineLeaderboardsGDK::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

AST · строки 260–266

```
262 Вызывает UNREFERENCED_PARAMETER(SessionName)
263 Вызывает UNREFERENCED_PARAMETER(Player)
264 Вызывает UNREFERENCED_PARAMETER(WriteObject)
265 Возвращает false
```

<a id="sym-539832"></a>

## FOnlineLeaderboardsGDK::FlushLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 268 · function

```
bool FOnlineLeaderboardsGDK::FlushLeaderboards(const FName & SessionName)
```

AST · строки 268–274

```
270 Вызывает UNREFERENCED_PARAMETER(SessionName)
271 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineLeaderboardsGDK_FlushLeaderboards_Delegate)
272 Вызывает TriggerOnLeaderboardFlushCompleteDelegates(SessionName, true)
273 Возвращает false
```

<a id="sym-539833"></a>

## FOnlineLeaderboardsGDK::WriteOnlinePlayerRatings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.cpp, строка 276 · function

```
bool FOnlineLeaderboardsGDK::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

AST · строки 276–282

```
278 Вызывает UNREFERENCED_PARAMETER(SessionName)
279 Вызывает UNREFERENCED_PARAMETER(LeaderboardId)
280 Вызывает UNREFERENCED_PARAMETER(PlayerScores)
281 Возвращает false
```

<a id="sym-539834"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 10 · prototype

```
DECLARE_DELEGATE_OneParam(FOnReadLeaderboardsCompleteDelegate,bool)
```

Явное объявление · строки 10–10

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReadLeaderboardsCompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539835"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetLeaderboardCompleteDelegate,bool)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetLeaderboardCompleteDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-539836"></a>

## FOnlineLeaderboardsGDK::~FOnlineLeaderboardsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 30 · function

```
FOnlineLeaderboardsGDK::~FOnlineLeaderboardsGDK()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-539837"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 33 · prototype

```
bool FOnlineLeaderboardsGDK::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0540.md#sym-539824)

Комментарий исходника

```
IOnlineLeaderboards
```

<a id="sym-539838"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboardsForFriends

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 34 · prototype

```
bool FOnlineLeaderboardsGDK::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0540.md#sym-539826)

<a id="sym-539839"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboardsAroundRank

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 35 · prototype

```
bool FOnlineLeaderboardsGDK::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0540.md#sym-539828)

<a id="sym-539840"></a>

## FOnlineLeaderboardsGDK::ReadLeaderboardsAroundUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 36 · prototype

```
bool FOnlineLeaderboardsGDK::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0540.md#sym-539829)

<a id="sym-539841"></a>

## FOnlineLeaderboardsGDK::FreeStats

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 37 · prototype

```
void FOnlineLeaderboardsGDK::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

[Разбор связанной реализации](symbols-0540.md#sym-539830)

<a id="sym-539842"></a>

## FOnlineLeaderboardsGDK::WriteLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 38 · prototype

```
bool FOnlineLeaderboardsGDK::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

[Разбор связанной реализации](symbols-0540.md#sym-539831)

<a id="sym-539843"></a>

## FOnlineLeaderboardsGDK::FlushLeaderboards

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 39 · prototype

```
bool FOnlineLeaderboardsGDK::FlushLeaderboards(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539832)

<a id="sym-539844"></a>

## FOnlineLeaderboardsGDK::WriteOnlinePlayerRatings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 40 · prototype

```
bool FOnlineLeaderboardsGDK::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

[Разбор связанной реализации](symbols-0540.md#sym-539833)

<a id="sym-539845"></a>

## FOnlineLeaderboardsGDK::OnReadLeaderboardsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 42 · prototype

```
void FOnlineLeaderboardsGDK::OnReadLeaderboardsComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-0540.md#sym-539825)

<a id="sym-539846"></a>

## FOnlineLeaderboardsGDK::OnReadLeaderboardsForFriendsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 43 · prototype

```
void FOnlineLeaderboardsGDK::OnReadLeaderboardsForFriendsComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-0540.md#sym-539827)

<a id="sym-539847"></a>

## FOnlineLeaderboardsGDK::FOnlineLeaderboardsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineLeaderboardInterfaceGDK.h, строка 50 · prototype

```
FOnlineLeaderboardsGDK::FOnlineLeaderboardsGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

[Разбор связанной реализации](symbols-0540.md#sym-539823)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-539848"></a>

## FOnlineMatchmakingInterfaceGDK::FOnlineMatchmakingInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 27 · function

```
FOnlineMatchmakingInterfaceGDK::FOnlineMatchmakingInterfaceGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 27–31

```
28 Инициализирует — : GDKSubsystem(InSubsystem)
30 Записывает в OnSessionChangedDelegate значение FOnSessionChangedDelegate::CreateRaw(this, &FOnlineMatchmakingInterfaceGDK::OnSessionChanged)
```

<a id="sym-539849"></a>

## FOnlineMatchmakingInterfaceGDK::~FOnlineMatchmakingInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 33 · function

```
FOnlineMatchmakingInterfaceGDK::~FOnlineMatchmakingInterfaceGDK()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-539850"></a>

## FOnlineMatchmakingInterfaceGDK::OnSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 37 · function

```
void FOnlineMatchmakingInterfaceGDK::OnSessionChanged(const FName SessionName,XblMultiplayerSessionChangeTypes Diff)
```

AST · строки 37–49

```
39 Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineMatchmakingInterfaceGDK::OnSessionChanged"))
41 Если ((Diff & XblMultiplayerSessionChangeTypes::MatchmakingStatusChange) == XblMultiplayerSessionChangeTypes::MatchmakingStatusChange)
43   Вызывает OnMatchmakingStatusChanged(SessionName)
45 Если ((Diff & XblMultiplayerSessionChangeTypes::MemberListChange) == XblMultiplayerSessionChangeTypes::MemberListChange)
47   Вызывает OnMemberListChanged(SessionName)
```

<a id="sym-539851"></a>

## FOnlineMatchmakingInterfaceGDK::StartMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 51 · function

```
bool FOnlineMatchmakingInterfaceGDK::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,const FName SessionName,const FOnlineSessionSettings & NewSessionSettings,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 51–84

```
53 Если (LocalPlayers.Num() == 0)
55   Вызывает UE_LOG_ONLINE(Error, TEXT("LocalPlayers was empty. At least one player is required for matchmaking."))
56   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineMatchmakingInterfaceGDK_StartMatchmaking_Delegate)
57   Вызывает TriggerOnMatchmakingCompleteDelegates(SessionName, false)
58   Возвращает false
61 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
62 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
64 Если (!MatchmakingTicket.IsValid())
66   Записывает в MatchmakingTicket значение MakeShared<FOnlineMatchTicketInfo>()
67   Вызывает AddMatchmakingTicket(SessionName, MatchmakingTicket)
70 Записывает в MatchmakingTicket->MatchmakingState значение EOnlineGDKMatchmakingState::CreatingMatchSession
71 Записывает в MatchmakingTicket->SessionName значение SessionName
72 Записывает в MatchmakingTicket->SessionSearch значение SearchSettings
73 Записывает в MatchmakingTicket->SessionSettings значение NewSessionSettings
75 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKCreateMatchSession>( GDKSubsystem, LocalPlayers, SessionName, NewSessionSettings, SearchSettings )
83 Возвращает true
```

<a id="sym-539852"></a>

## FOnlineMatchmakingInterfaceGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 86 · function

```
bool FOnlineMatchmakingInterfaceGDK::CancelMatchmaking(const int32 SearchingPlayerNum,const FName SessionName)
```

AST · строки 86–109

```
88 Объявляет — EOnlineGDKMatchmakingState::Type CurrentState = GetMatchmakingState(SessionName);
89 Выбор ветви — switch (CurrentState)
91   Ветка EOnlineGDKMatchmakingState::WaitingForGameSession
92     Выходит из ближайшего цикла или switch — break;
93   Ветка default
94     Вызывает UE_LOG_ONLINE(Log, TEXT("Can't cancel GDK Matchmaking in state %d"), CurrentState)
95     Возвращает false
98 Вызывает UE_LOG_ONLINE(Log, TEXT("GDK Cancel Matchmaking %s"), *SessionName.ToString())
100 Объявляет — FUniqueNetIdPtr UserId = GDKSubsystem->GetIdentityGDK()->GetUniquePlayerId(SearchingPlayerNum);
101 Если (!UserId.IsValid())
103   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineMatchmakingInterfaceGDK_CancelMatchmaking_Delegate)
104   Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
105   Возвращает true
108 Возвращает CancelMatchmaking(*UserId, SessionName)
```

<a id="sym-539853"></a>

## FOnlineMatchmakingInterfaceGDK::GetMatchmakingState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 111 · function

```
EOnlineGDKMatchmakingState::Type FOnlineMatchmakingInterfaceGDK::GetMatchmakingState(const FName SessionName) const
```

AST · строки 111–123

```
113 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
114 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
116 Если (MatchmakingTicket.IsValid())
118   Возвращает MatchmakingTicket->MatchmakingState
122 Возвращает EOnlineGDKMatchmakingState::None
```

<a id="sym-539854"></a>

## FOnlineMatchmakingInterfaceGDK::SetMatchmakingState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 125 · function

```
void FOnlineMatchmakingInterfaceGDK::SetMatchmakingState(const FName SessionName,const EOnlineGDKMatchmakingState::Type State)
```

AST · строки 125–134

```
127 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
128 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
130 Если (MatchmakingTicket.IsValid())
132   Записывает в MatchmakingTicket->MatchmakingState значение State
```

<a id="sym-539855"></a>

## FOnlineMatchmakingInterfaceGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 136 · function

```
bool FOnlineMatchmakingInterfaceGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,const FName SessionName)
```

AST · строки 136–185

```
138 Вызывает UE_LOG_ONLINE(Log, TEXT("GDK Cancel Matchmaking %s"), *SessionName.ToString())
140 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
141 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
143 Если (!MatchmakingTicket.IsValid())
145   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineMatchmakingInterfaceGDK_CancelMatchmaking_Delegate)
146   Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
147   Возвращает true
150 Выбор ветви — switch (MatchmakingTicket->MatchmakingState)
152   Ветка EOnlineGDKMatchmakingState::None
155     Вызывает RemoveMatchmakingTicket(SessionName)
156     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineMatchmakingInterfaceGDK_CancelMatchmaking_Delegate)
157     Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
158     Возвращает true
161   Ветка EOnlineGDKMatchmakingState::SubmittingInitialTicket
162   Ветка EOnlineGDKMatchmakingState::CreatingMatchSession
164     Вызывает RemoveMatchmakingTicket(SessionName)
165     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineMatchmakingInterfaceGDK_CancelMatchmaking_Delegate)
166     Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, true)
167     Возвращает true
170   Ветка default
172     Записывает в MatchmakingTicket->MatchmakingState значение EOnlineGDKMatchmakingState::UserCancelled
176 Объявляет — FGDKContextHandle UserContext = GDKSubsystem->GetGDKContext(static_cast<const FUniqueNetIdGDK&>(SearchingPlayerId));
178 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKCancelMatchmaking>( GDKSubsystem, UserContext, SessionName, MatchmakingTicket)
184 Возвращает true
```

<a id="sym-539856"></a>

## FOnlineMatchmakingInterfaceGDK::AddMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 187 · function

```
void FOnlineMatchmakingInterfaceGDK::AddMatchmakingTicket(const FName SessionName,const FOnlineMatchTicketInfoPtr InTicketInfo)
```

AST · строки 187–191

```
189 Объявляет — FScopeLock ScopeLock(&TicketsLock);
190 Вызывает MatchmakingTickets.Add(SessionName, InTicketInfo)
```

<a id="sym-539857"></a>

## FOnlineMatchmakingInterfaceGDK::RemoveMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 193 · function

```
void FOnlineMatchmakingInterfaceGDK::RemoveMatchmakingTicket(const FName SessionName)
```

AST · строки 193–203

```
195 Объявляет — FScopeLock ScopeLock(&TicketsLock);
197 Если (FOnlineMatchTicketInfoPtr* FoundTicket = MatchmakingTickets.Find(SessionName))
199   Вызывает GDKSubsystem->GetSessionMessageRouter()->ClearOnSessionChangedDelegate(OnSessionChangedDelegate, (*FoundTicket)->GetGDKSessionRef())
202 Вызывает MatchmakingTickets.Remove(SessionName)
```

<a id="sym-539858"></a>

## FOnlineMatchmakingInterfaceGDK::GetMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 205 · function

```
bool FOnlineMatchmakingInterfaceGDK::GetMatchmakingTicket(const FName SessionName,FOnlineMatchTicketInfoPtr & OutTicketInfo) const
```

AST · строки 205–217

```
207 Объявляет — FScopeLock ScopeLock(&TicketsLock);
209 Объявляет — const FOnlineMatchTicketInfoPtr* FoundTicket = MatchmakingTickets.Find(SessionName);
211 Если (FoundTicket)
213   Записывает в OutTicketInfo значение *FoundTicket
216 Возвращает (FoundTicket != nullptr)
```

<a id="sym-539859"></a>

## FOnlineMatchmakingInterfaceGDK::SetTicketState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 219 · function

```
void FOnlineMatchmakingInterfaceGDK::SetTicketState(const FName SessionName,const EOnlineGDKMatchmakingState::Type State)
```

AST · строки 219–228

```
221 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
222 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
224 Если (MatchmakingTicket.IsValid())
226   Записывает в MatchmakingTicket->MatchmakingState значение State
```

<a id="sym-539860"></a>

## FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 230 · function

```
void FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged(const FName SessionName)
```

AST · строки 230–349

```
232 Вызывает check(IsInGameThread())
234 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
235 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
237 Если (!MatchmakingTicket.IsValid())
239   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged - ticket doesn't exist or was destroyed before task ran"))
240   Завершает вызов без значения
243 Объявляет — FGDKMultiplayerSessionHandle GDKSession = MatchmakingTicket->GetGDKSession();
245 Объявляет — const XblMultiplayerMatchmakingServer* MatchmakingServer = XblMultiplayerSessionMatchmakingServer(GDKSession);
247 Объявляет — XblMatchmakingStatus MatchStatus = MatchmakingServer->Status;
249 Выбор ветви — switch (MatchStatus)
251   Ветка XblMatchmakingStatus::Unknown
252     Вызывает UE_LOG_ONLINE(Log, TEXT("  MatchStatus = Unknown"))
253     Выходит из ближайшего цикла или switch — break;
255   Ветка XblMatchmakingStatus::None
256     Вызывает UE_LOG_ONLINE(Log, TEXT("  MatchStatus = None"))
257     Выходит из ближайшего цикла или switch — break;
259   Ветка XblMatchmakingStatus::Searching
260     Вызывает UE_LOG_ONLINE(Log, TEXT("  MatchStatus = Searching"))
261     Выходит из ближайшего цикла или switch — break;
263   Ветка XblMatchmakingStatus::Expired
264     Вызывает UE_LOG_ONLINE(Log, TEXT("  MatchStatus = Expired"))
266     Вызывает SubmitMatchingTicket( GDKSession, SessionName, false)
270     Выходит из ближайшего цикла или switch — break;
272   Ветка XblMatchmakingStatus::Found
274     Вызывает UE_LOG_ONLINE(Log, TEXT("  MatchStatus = Found"))
278     Объявляет — FOnlineSessionGDKPtr SessionInterface = GDKSubsystem->GetSessionInterfaceGDK();
279     Объявляет — FNamedOnlineSessionPtr ExistingNamedSession = SessionInterface->GetNamedSessionPtr(SessionName);
280     Если (!ExistingNamedSession.IsValid() || SessionName == NAME_PartySession)
282       Объявляет — const XblMultiplayerSessionReference* TargetSessionReference = &MatchmakingServer->TargetSessionRef;
284       Вызывает GDKSubsystem->GetSessionMessageRouter()->ClearOnSessionChangedDelegate(OnSessionChangedDelegate, XblMultiplayerSessionSessionReference(GDKSession))
285       Вызывает MatchmakingTicket->RefreshGDKInfo(TargetSessionReference)
286       Вызывает MatchmakingTicket->SetLastDiffedSession(FGDKMultiplayerSessionHandle())
287       Записывает в MatchmakingTicket->MatchmakingState значение EOnlineGDKMatchmakingState::JoiningGameSession
289       Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(GDKSession);
290       Вызывает check(GDKContext.IsValid())
293       Объявляет — FNamedOnlineSessionRef NamedSession = SessionInterface->AddNamedSessionRef(NAME_GameSession, MatchmakingTicket->SessionSettings);
294       Записывает в NamedSession->HostingPlayerNum значение INDEX_NONE
297       Записывает в MatchmakingTicket->SessionName значение NAME_GameSession
299       Объявляет — FScopeLock ScopeLock(&TicketsLock);
300       Вызывает MatchmakingTickets.Remove(SessionName)
301       Вызывает MatchmakingTickets.Add(NAME_GameSession, MatchmakingTicket)
305       Если (SessionName == NAME_PartySession && ExistingNamedSession.IsValid())
307         Вызывает ExistingNamedSession->SessionSettings.Set(SETTING_GAME_SESSION_URI, FOnlineSessionMpsdGDK::SessionReferenceToUri(*TargetSessionReference), EOnlineDataAdvertisementType::ViaOnlineService)
308         Вызывает SessionInterface->UpdateSession(SessionName, ExistingNamedSession->SessionSettings, true)
311       Записывает в NamedSession->SessionInfo значение MakeShared<FOnlineSessionInfoMpsdGDK>(GDKSession)
313       Вызывает GDKSubsystem->GetSessionMessageRouter()->AddOnSessionChangedDelegate(SessionInterface->GetMpsdImpl()->OnSessionChangedDelegate, TargetSessionReference)
315       Вызывает UE_LOG_ONLINE(Log, TEXT("Session Found: %ls %ls"), UTF8_TO_TCHAR(TargetSessionReference->SessionTemplateName), UTF8_TO_TCHAR(TargetSessionReference->SessionName))
317       Объявляет — const bool bSessionIsMatchmakingResult = true;
318       Объявляет — const bool bInSetActivity = true;
320       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKJoinSession>( GDKSubsystem, GDKContext, TargetSessionReference, NamedSession, SessionInterface->MAX_RETRIES, bSessionIsMatchmakingResult, bInSetActivity, TOptional<FString>())
330     Выходит из ближайшего цикла или switch — break;
333   Ветка XblMatchmakingStatus::Canceled
334     Если (MatchmakingTicket.IsValid() && MatchmakingTicket->MatchmakingState != EOnlineGDKMatchmakingState::UserCancelled)
336       Вызывает SubmitMatchingTicket( GDKSession, SessionName, false)
342     Вызывает UE_LOG_ONLINE(Log, TEXT("  MatchStatus = Canceled"))
343     Выходит из ближайшего цикла или switch — break;
345   Ветка default
346     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged - Got unexpected MatchmakingStatus: %u"), (uint32)MatchStatus)
347     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-539861"></a>

## FOnlineMatchmakingInterfaceGDK::SubmitMatchingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 351 · function

```
void FOnlineMatchmakingInterfaceGDK::SubmitMatchingTicket(FGDKMultiplayerSessionHandle InGDKSession,const FName SessionName,const bool bCancelExistingTicket)
```

AST · строки 351–449

```
356 Объявляет — const XblMultiplayerSessionReference* SessionRef = XblMultiplayerSessionSessionReference(InGDKSession);
357 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
358 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
361 Если (!MatchmakingTicket.IsValid())
363   Завершает вызов без значения
366 Вызывает GDKSubsystem->GetSessionMessageRouter()->AddOnSessionChangedDelegate(OnSessionChangedDelegate, SessionRef)
368 Объявляет — FNamedOnlineSessionPtr NamedSession = GDKSubsystem->GetSessionInterfaceGDK()->GetNamedSessionPtr(SessionName);
369 Если (NamedSession.IsValid() && !NamedSession->SessionSettings.bShouldAdvertise)
371   Завершает вызов без значения
375 Если (MatchmakingTicket->MatchmakingState == EOnlineGDKMatchmakingState::None)
377   Завершает вызов без значения
381 Если ((MatchmakingTicket->MatchmakingState == EOnlineGDKMatchmakingState::Active) && NamedSession.IsValid() && NamedSession->OwningUserId.IsValid())
383   Если (!GDKSubsystem->IsLocalPlayer(*NamedSession->OwningUserId))
385     Завершает вызов без значения
389 Объявляет — FOnlineSessionInfoMpsdGDKPtr GDKInfo = NamedSession.IsValid() ? StaticCastSharedPtr<FOnlineSessionInfoMpsdGDK>(NamedSession->SessionInfo) : nullptr;
391 Если (GDKInfo.IsValid() && GDKInfo->GetGDKMultiplayerSession().IsValid())
393   Объявляет — FGDKMultiplayerSessionHandle SessionHandle = GDKInfo->GetGDKMultiplayerSession();
394   Объявляет — uint64 NumMembers = 0;
395   Объявляет — const XblMultiplayerSessionMember* Members;
396   Вызывает XblMultiplayerSessionMembers(SessionHandle, &Members, &NumMembers)
397   Объявляет — const uint64 CurrentSessionSize = NumMembers;
398   Если (CurrentSessionSize >= NamedSession->SessionSettings.NumPublicConnections)
400     Вызывает UE_LOG_ONLINE(Log, TEXT("FOnlineSessionGDK::SubmitMatchingTicket: Maximum players reached for this session. No longer matchmaking. Size: %lld"), CurrentSessionSize)
401     Завершает вызов без значения
405 Объявляет — TSharedPtr<FOnlineSessionSearch> SearchSettings = MatchmakingTicket->SessionSearch;
406 Вызывает check(SearchSettings.IsValid())
408 Объявляет — FString MatchHopperName;
409 Вызывает SearchSettings->QuerySettings.Get(SETTING_MATCHING_HOPPER, MatchHopperName)
410 Записывает в MatchmakingTicket->HopperName значение MatchHopperName
412 Объявляет — FString MatchTicketAttributes;
413 Объявляет — const FOnlineSessionSetting* AttributesSetting = MatchmakingTicket->SessionSettings.Settings.Find(SETTING_MATCHING_ATTRIBUTES);
414 Если (AttributesSetting)
416   Вызывает AttributesSetting->Data.GetValue(MatchTicketAttributes)
419 Объявляет — uint64 PlatformTimeout = (uint64)(1000 * SearchSettings->TimeoutInSeconds);
421 Объявляет — XblPreserveSessionMode Mode = XblPreserveSessionMode::Always;
423 Объявляет — bool bCreateNewSession = false;
424 Если (NamedSession.IsValid() && NamedSession->SessionSettings.Get(SETTING_MATCHING_PRESERVE_SESSION, bCreateNewSession))
426   Записывает в bCreateNewSession значение !bCreateNewSession
430 Если (!GDKInfo.IsValid() || !GDKInfo->GetGDKMultiplayerSession().IsValid() || bCreateNewSession)
432   Записывает в Mode значение XblPreserveSessionMode::Never
435 Объявляет — uint64 HostUserId;
436 Если (SUCCEEDED(XUserGetId(MatchmakingTicket->GetHostUser(), &HostUserId)))
438   Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKSubmitMatchTicket>( GDKSubsystem, HostUserId, SessionName, InGDKSession, MatchHopperName, MatchTicketAttributes, PlatformTimeout, Mode, bCancelExistingTicket)
```

<a id="sym-539862"></a>

## FOnlineMatchmakingInterfaceGDK::OnMemberListChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 451 · function

```
void FOnlineMatchmakingInterfaceGDK::OnMemberListChanged(const FName SessionName)
```

AST · строки 451–473

```
453 Вызывает check(IsInGameThread())
455 Объявляет — FOnlineMatchTicketInfoPtr MatchmakingTicket;
456 Вызывает GetMatchmakingTicket(SessionName, MatchmakingTicket)
458 Если (!MatchmakingTicket.IsValid())
460   Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged - session doesn't exist or was destroyed before task ran"))
461   Завершает вызов без значения
464 Если (GDKSubsystem->GetSessionInterfaceGDK()->GetNamedSessionPtr(SessionName).IsValid())
467   Завершает вызов без значения
472 Вызывает SubmitMatchingTicket(MatchmakingTicket->GetGDKSession(), SessionName, true)
```

<a id="sym-539863"></a>

## FOnlineMatchmakingInterfaceGDK::GetMatchTicketForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.cpp, строка 475 · function

```
FOnlineMatchTicketInfoPtr FOnlineMatchmakingInterfaceGDK::GetMatchTicketForGDKSessionRef(const XblMultiplayerSessionReference * GDKSessionRef)
```

AST · строки 475–500

```
477 Объявляет — FScopeLock ScopeLock(&TicketsLock);
478 Объявляет — FOnlineMatchTicketInfoPtr FoundTicket;
480 Перебор — for (TPair<FName, FOnlineMatchTicketInfoPtr>& TicketPair : MatchmakingTickets)
482   Объявляет — FOnlineMatchTicketInfoPtr& Ticket = TicketPair.Value;
483   Если (!Ticket.IsValid())
485     Переходит к следующей итерации — continue;
488   Если (const XblMultiplayerSessionReference* TicketSessionRef = Ticket->GetGDKSessionRef())
490     Если (TicketSessionRef && FOnlineSubsystemGDK::AreSessionReferencesEqual(TicketSessionRef, GDKSessionRef))
493       Записывает в FoundTicket значение Ticket
494       Выходит из ближайшего цикла или switch — break;
499 Возвращает FoundTicket
```

<a id="sym-539864"></a>

## FOnlineMatchmakingInterfaceGDK::FOnlineMatchmakingInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 18 · prototype

```
FOnlineMatchmakingInterfaceGDK::FOnlineMatchmakingInterfaceGDK(FOnlineSubsystemGDK * InSubsystem)
```

[Разбор связанной реализации](symbols-0540.md#sym-539848)

<a id="sym-539865"></a>

## FOnlineMatchmakingInterfaceGDK::~FOnlineMatchmakingInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 19 · prototype

```
FOnlineMatchmakingInterfaceGDK::~FOnlineMatchmakingInterfaceGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539849)

<a id="sym-539866"></a>

## FOnlineMatchmakingInterfaceGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 25 · prototype

```
bool FOnlineMatchmakingInterfaceGDK::CancelMatchmaking(const int32 SearchingPlayerNum,const FName SessionName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539852)

<a id="sym-539867"></a>

## FOnlineMatchmakingInterfaceGDK::CancelMatchmaking

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 26 · prototype

```
bool FOnlineMatchmakingInterfaceGDK::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,const FName SessionName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539855)

<a id="sym-539868"></a>

## FOnlineMatchmakingInterfaceGDK::AddMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 31 · prototype

```
void FOnlineMatchmakingInterfaceGDK::AddMatchmakingTicket(const FName SessionName,const FOnlineMatchTicketInfoPtr TicketInfo)
```

[Разбор связанной реализации](symbols-0540.md#sym-539856)

Комментарий исходника

```
Matchmaking related APIs
```

<a id="sym-539869"></a>

## FOnlineMatchmakingInterfaceGDK::RemoveMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 32 · prototype

```
void FOnlineMatchmakingInterfaceGDK::RemoveMatchmakingTicket(const FName SessionName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539857)

<a id="sym-539870"></a>

## FOnlineMatchmakingInterfaceGDK::GetMatchmakingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 33 · prototype

```
bool FOnlineMatchmakingInterfaceGDK::GetMatchmakingTicket(const FName SessionName,FOnlineMatchTicketInfoPtr & OutTicketInfo) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539858)

<a id="sym-539871"></a>

## FOnlineMatchmakingInterfaceGDK::SetTicketState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 34 · prototype

```
void FOnlineMatchmakingInterfaceGDK::SetTicketState(const FName SessionName,const EOnlineGDKMatchmakingState::Type State)
```

[Разбор связанной реализации](symbols-0540.md#sym-539859)

<a id="sym-539872"></a>

## FOnlineMatchmakingInterfaceGDK::SubmitMatchingTicket

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 37 · prototype

```
void FOnlineMatchmakingInterfaceGDK::SubmitMatchingTicket(FGDKMultiplayerSessionHandle InGDKSession,const FName SessionName,const bool bCancelExistingTicket)
```

[Разбор связанной реализации](symbols-0540.md#sym-539861)

Комментарий исходника

```
Resubmit a matchmaking ticket if necessary
```

<a id="sym-539873"></a>

## FOnlineMatchmakingInterfaceGDK::GetMatchTicketForGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 43 · prototype

```
FOnlineMatchTicketInfoPtr FOnlineMatchmakingInterfaceGDK::GetMatchTicketForGDKSessionRef(const XblMultiplayerSessionReference * GDKSessionRef)
```

[Разбор связанной реализации](symbols-0540.md#sym-539863)

Комментарий исходника

```
Look up the ticket corresponding to a Live session reference
```

<a id="sym-539874"></a>

## FOnlineMatchmakingInterfaceGDK::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 51 · prototype

```
FOnlineMatchmakingInterfaceGDK::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnMatchmakingComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the cloud matchmaking has completed

@param SessionName The name of the session that was found via matchmaking
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-539875"></a>

## FOnlineMatchmakingInterfaceGDK::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 59 · prototype

```
FOnlineMatchmakingInterfaceGDK::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnCancelMatchmakingComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the cloud matchmaking has been canceled

@param SessionName the name of the session that was canceled
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-539876"></a>

## FOnlineMatchmakingInterfaceGDK::GetMatchmakingState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 63 · prototype

```
EOnlineGDKMatchmakingState::Type FOnlineMatchmakingInterfaceGDK::GetMatchmakingState(FName SessionName) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539853)

<a id="sym-539877"></a>

## FOnlineMatchmakingInterfaceGDK::SetMatchmakingState

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 64 · prototype

```
void FOnlineMatchmakingInterfaceGDK::SetMatchmakingState(const FName SessionName,const EOnlineGDKMatchmakingState::Type State)
```

[Разбор связанной реализации](symbols-0540.md#sym-539854)

<a id="sym-539878"></a>

## FOnlineMatchmakingInterfaceGDK::OnSessionChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 66 · prototype

```
void FOnlineMatchmakingInterfaceGDK::OnSessionChanged(const FName SessionName,XblMultiplayerSessionChangeTypes Diff)
```

[Разбор связанной реализации](symbols-0540.md#sym-539850)

<a id="sym-539879"></a>

## FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 69 · prototype

```
void FOnlineMatchmakingInterfaceGDK::OnMatchmakingStatusChanged(const FName SessionName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539860)

Комментарий исходника

```
Handle changes to matchmaking status
```

<a id="sym-539880"></a>

## FOnlineMatchmakingInterfaceGDK::OnMemberListChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlineMatchmakingInterfaceGDK.h, строка 70 · prototype

```
void FOnlineMatchmakingInterfaceGDK::OnMemberListChanged(const FName SessionName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539862)

<a id="sym-539881"></a>

## SetPresencePropertyFromStat

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 22 · function

```
void SetPresencePropertyFromStat(FPresenceProperties & PresenceProperties,const FString & StatName,const FString & StatType,const FString & StatValue)
```

AST · строки 22–63

```
24 Если (StatType == TEXT("uint64"))
26   Объявляет — int64 Value = 0;
27   Вызывает LexFromString(Value, *StatValue)
28   Если (Value > TNumericLimits<int32>::Lowest() && Value < TNumericLimits<int32>::Max())
30     Вызывает PresenceProperties.FindOrAdd(StatName).SetValue((int32)Value)
32   Иначе
34     Вызывает PresenceProperties.FindOrAdd(StatName).SetValue(Value)
37 Иначе
37   Если (StatType == TEXT("double"))
39     Объявляет — double Value = 0.0;
40     Вызывает LexFromString(Value, *StatValue)
41     Если (Value > TNumericLimits<float>::Lowest() && Value < TNumericLimits<float>::Max())
43       Вызывает PresenceProperties.FindOrAdd(StatName).SetValue((float)Value)
45     Иначе
47       Вызывает PresenceProperties.FindOrAdd(StatName).SetValue(Value)
50   Иначе
50     Если (StatType == TEXT("string"))
52       Вызывает PresenceProperties.FindOrAdd(StatName).SetValue(StatValue)
54     Иначе
58       Вызывает UE_LOG_ONLINE_PRESENCE(Log, TEXT("Presence stat %s has unsupported type %s. Adding as a string. Value: %s"), *StatName, *StatType, *StatValue)
60       Вызывает PresenceProperties.FindOrAdd(StatName).SetValue(StatValue)
```

<a id="sym-539882"></a>

## FOnlineUserPresenceGDK::SetStatusPropertiesFromStatistics

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 65 · function

```
void FOnlineUserPresenceGDK::SetStatusPropertiesFromStatistics(const XblUserStatisticsResult & StatsResult)
```

AST · строки 65–88

```
68 Объявляет — const ANSICHAR* Scid = nullptr;
69 Вызывает XblGetScid(&Scid)
70 Объявляет — FString ServiceConfigurationId = UTF8_TO_TCHAR(Scid);
72 Цикл — for (uint32 i=0; i<StatsResult.serviceConfigStatisticsCount ; ++i)
74   Объявляет — const XblServiceConfigurationStatistic& ServiceConfigStat= StatsResult.serviceConfigStatistics[i];
75   Объявляет — FString ServiceConfigId = UTF8_TO_TCHAR(ServiceConfigStat.serviceConfigurationId);
76   Если (ServiceConfigId.Equals(ServiceConfigurationId))
78     Цикл — for (uint32 j=0; j< ServiceConfigStat.statisticsCount; ++j)
80       Объявляет — const XblStatistic& Stat = ServiceConfigStat.statistics[j];
81       Объявляет — const FString StatName(UTF8_TO_TCHAR(Stat.statisticName));
82       Объявляет — const FString StatType(UTF8_TO_TCHAR(Stat.statisticType));
83       Объявляет — const FString StatValue(UTF8_TO_TCHAR(Stat.value));
84       Вызывает SetPresencePropertyFromStat(Status.Properties, StatName, StatType, StatValue)
```

<a id="sym-539883"></a>

## FOnlinePresenceGDK::GetPresenceIdString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 90 · function

```
FString FOnlinePresenceGDK::GetPresenceIdString(const FOnlineUserPresenceStatus & Status)
```

AST · строки 90–110

```
93 Объявляет — const FVariantData* PresenceId = Status.Properties.Find(DefaultPresenceKey);
94 Если (!PresenceId || PresenceId->GetType() != EOnlineKeyValuePairDataType::String)
96   Записывает в PresenceId значение nullptr
99 Объявляет — FString PresenceIdString;
100 Если (PresenceId)
102   Вызывает PresenceId->GetValue(PresenceIdString)
104 Иначе
106   Записывает в PresenceIdString значение Status.StatusStr
109 Возвращает PresenceIdString
```

<a id="sym-539884"></a>

## FOnlinePresenceGDK::FOnlinePresenceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 112 · function

```
FOnlinePresenceGDK::FOnlinePresenceGDK(FOnlineSubsystemGDK * InSubsystem)
```

AST · строки 112–117

```
113 Инициализирует — : GDKSubsystem(InSubsystem)
115 Вызывает check(GDKSubsystem)
116 Вызывает GConfig->GetFloat(TEXT("OnlineSubsystemGDK"), TEXT("SessionPresencePollDelay"), SessionPresencePollDelay, GEngineIni)
```

<a id="sym-539885"></a>

## FOnlinePresenceGDK::SetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 119 · function

```
void FOnlinePresenceGDK::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 119–245

```
121 Объявляет — FUniqueNetIdGDKRef UserGDK = FUniqueNetIdGDK::Cast(User);
123 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
124 Если (!Identity.IsValid())
126   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserGDK]() { UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. Bad Identity interface.")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate); Delegate.ExecuteIfBound(*UserGDK, false); })
132   Завершает вызов без значения
136 Объявляет — FGDKUserHandle PresenceUser = FGDKUserHandle(Identity->GetUserForUniqueNetId(*UserGDK));
137 Если (!PresenceUser)
139   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserGDK]() { UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. No local user found.")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate); Delegate.ExecuteIfBound(*UserGDK, false); })
145   Завершает вызов без значения
148 Объявляет — const FString PresenceIdString = GetPresenceIdString(Status);
151 Если (PresenceIdString.IsEmpty())
153   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserGDK]() { UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. No presence value was set.")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate); Delegate.ExecuteIfBound(*UserGDK, false); })
159   Завершает вызов без значения
162 Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(PresenceUser);
163 Если (!GDKContext.IsValid())
165   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserGDK]() { UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. No GDK Context for local user.")); Delegate.ExecuteIfBound(*UserGDK, false); })
170   Завершает вызов без значения
174 Объявляет — const FOnlineUserPresenceStatus* const CurrentUsersPresencePtr = LocalUserPresenceCache.Find(UserGDK);
176 Объявляет — FOnlineEventParms AllTriggeredParams;
179 Объявляет — IOnlineEventsPtr EventsInterface = GDKSubsystem->GetEventsInterface();
180 Если (EventsInterface.IsValid())
182   Перебор — for (const FPresenceProperties::ElementType& PropertyPair : Status.Properties)
184     Объявляет — static const FString EventPrefix(TEXT("Event_"));
185     Если (PropertyPair.Key.StartsWith(EventPrefix, ESearchCase::IgnoreCase))
188       Если (CurrentUsersPresencePtr != nullptr)
190         Объявляет — const FVariantData* const FoundProperty = CurrentUsersPresencePtr->Properties.Find(PropertyPair.Key);
191         Если ((FoundProperty != nullptr) && (*FoundProperty == PropertyPair.Value))
193           Вызывает UE_LOG_ONLINE_PRESENCE(VeryVerbose, TEXT("Skipping updating presence stat %s, as it has the same value"), *PropertyPair.Key)
194           Переходит к следующей итерации — continue;
198       Объявляет — FOnlineEventParms Params;
199       Вызывает Params.Emplace(TEXT("Value"), PropertyPair.Value)
200       Вызывает AllTriggeredParams.Emplace(*PropertyPair.Key, PropertyPair.Value)
202       Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Updating presence stat %s to value %s"), *PropertyPair.Key, *PropertyPair.Value.ToString())
204       Вызывает EventsInterface->TriggerEvent(*UserGDK, *PropertyPair.Key, Params)
210 Объявляет — FString CurrentPresenceIdString;
211 Если (CurrentUsersPresencePtr != nullptr)
213   Записывает в CurrentPresenceIdString значение GetPresenceIdString(*CurrentUsersPresencePtr)
217 Вызывает LocalUserPresenceCache.Add(UserGDK, Status)
219 Если (CurrentPresenceIdString.Equals(PresenceIdString))
221   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserGDK]() { constexpr const bool bWasSuccessful = true; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate); Delegate.ExecuteIfBound(*UserGDK, bWasSuccessful); })
227   Завершает вызов без значения
230 Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Updating presence to %s"), *PresenceIdString)
231 Если (UE_LOG_ACTIVE(LogOnlinePresence, VeryVerbose))
233   Перебор — for (const FOnlineEventParms::ElementType& Pair : AllTriggeredParams)
235     Вызывает UE_LOG_ONLINE_PRESENCE(VeryVerbose, TEXT("Set Presence Key '%s' to '%s'"), *Pair.Key, *Pair.Value.ToString())
239 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKSetPresence>( GDKSubsystem, GDKContext, Status, PresenceIdString, FOnSetGDKPresenceCompleteDelegate::CreateThreadSafeSP(this, &FOnlinePresenceGDK::HandleSetGDKPresenceComplete, UserGDK, CurrentPresenceIdString, Delegate))
```

<a id="sym-539886"></a>

## FOnlinePresenceGDK::SetPresence::__anonad929d640102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 127 · function

```
FOnlinePresenceGDK::SetPresence::__anonad929d640102()
```

Лямбда AST · строки 127–131

```
126 Захват лямбды — [Delegate, UserGDK]
128 Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. Bad Identity interface."))
129 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate)
130 Вызывает Delegate.ExecuteIfBound(*UserGDK, false)
```

<a id="sym-539887"></a>

## FOnlinePresenceGDK::SetPresence::__anonad929d640202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 140 · function

```
FOnlinePresenceGDK::SetPresence::__anonad929d640202()
```

Лямбда AST · строки 140–144

```
139 Захват лямбды — [Delegate, UserGDK]
141 Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. No local user found."))
142 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate)
143 Вызывает Delegate.ExecuteIfBound(*UserGDK, false)
```

<a id="sym-539888"></a>

## FOnlinePresenceGDK::SetPresence::__anonad929d640302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 154 · function

```
FOnlinePresenceGDK::SetPresence::__anonad929d640302()
```

Лямбда AST · строки 154–158

```
153 Захват лямбды — [Delegate, UserGDK]
155 Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. No presence value was set."))
156 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate)
157 Вызывает Delegate.ExecuteIfBound(*UserGDK, false)
```

<a id="sym-539889"></a>

## FOnlinePresenceGDK::SetPresence::__anonad929d640402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 166 · function

```
FOnlinePresenceGDK::SetPresence::__anonad929d640402()
```

Лямбда AST · строки 166–169

```
165 Захват лямбды — [Delegate, UserGDK]
167 Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresence failed. No GDK Context for local user."))
168 Вызывает Delegate.ExecuteIfBound(*UserGDK, false)
```

<a id="sym-539890"></a>

## FOnlinePresenceGDK::SetPresence::__anonad929d640502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 222 · function

```
FOnlinePresenceGDK::SetPresence::__anonad929d640502()
```

Лямбда AST · строки 222–226

```
221 Захват лямбды — [Delegate, UserGDK]
223 Объявляет — constexpr const bool bWasSuccessful = true;
224 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_SetPresence_Delegate)
225 Вызывает Delegate.ExecuteIfBound(*UserGDK, bWasSuccessful)
```

<a id="sym-539891"></a>

## FOnlinePresenceGDK::HandleSetGDKPresenceComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 247 · function

```
void FOnlinePresenceGDK::HandleSetGDKPresenceComplete(bool bSuccessful,const FOnlineUserPresenceStatus & Status,const FUniqueNetIdGDKRef User,const FString CurrentPresenceIdString,const FOnPresenceTaskCompleteDelegate Delegate)
```

AST · строки 247–275

```
249 Если (bSuccessful)
252   Вызывает GDKSubsystem->ExecuteNextTick([this, User, Status, CurrentPresenceIdString, Delegate]() { TSharedRef<FOnlineUserPresenceGDK> Presence = MakeShared<FOnlineUserPresenceGDK>(); Presence->bIsOnline = true; Presence->bIsPlaying = true; Presence->bIsPlayingThisGame = true; Presence->Status = Status; PresenceCache.Add(User, Presence); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_HandleSetGDKPresenceComplete_Delegate); Delegate.ExecuteIfBound(*User, true); })
264   Вызывает UE_LOG_ONLINE_PRESENCE(Display, TEXT("SetPresenceAsync succeeded."))
266 Иначе
268   Вызывает GDKSubsystem->ExecuteNextTick([User, Delegate]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_HandleSetGDKPresenceComplete_Delegate); Delegate.ExecuteIfBound(*User, false); })
273   Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("SetPresenceAsync failed."))
```

<a id="sym-539892"></a>

## FOnlinePresenceGDK::HandleSetGDKPresenceComplete::__anonad929d640602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 253 · function

```
FOnlinePresenceGDK::HandleSetGDKPresenceComplete::__anonad929d640602()
```

Лямбда AST · строки 253–263

```
252 Захват лямбды — [this, User, Status, CurrentPresenceIdString, Delegate]
254 Объявляет — TSharedRef<FOnlineUserPresenceGDK> Presence = MakeShared<FOnlineUserPresenceGDK>();
255 Записывает в Presence->bIsOnline значение true
256 Записывает в Presence->bIsPlaying значение true
257 Записывает в Presence->bIsPlayingThisGame значение true
258 Записывает в Presence->Status значение Status
259 Вызывает PresenceCache.Add(User, Presence)
261 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_HandleSetGDKPresenceComplete_Delegate)
262 Вызывает Delegate.ExecuteIfBound(*User, true)
```

<a id="sym-539893"></a>

## FOnlinePresenceGDK::HandleSetGDKPresenceComplete::__anonad929d640702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 269 · function

```
FOnlinePresenceGDK::HandleSetGDKPresenceComplete::__anonad929d640702()
```

Лямбда AST · строки 269–272

```
268 Захват лямбды — [User, Delegate]
270 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_HandleSetGDKPresenceComplete_Delegate)
271 Вызывает Delegate.ExecuteIfBound(*User, false)
```

<a id="sym-539894"></a>

## FOnlinePresenceGDK::QueryPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 277 · function

```
void FOnlinePresenceGDK::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 277–345

```
279 Объявляет — FUniqueNetIdGDKRef UserGDK = FUniqueNetIdGDK::Cast(User);
286 Объявляет — FGDKContextHandle GDKContext;
288 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < MAX_LOCAL_PLAYERS; ++ControllerIndex)
290   Записывает в GDKContext значение GDKSubsystem->GetGDKContext(ControllerIndex)
291   Если (GDKContext.IsValid())
293     Выходит из ближайшего цикла или switch — break;
297 Если (!GDKContext)
299   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, UserGDK]() { UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Could not query presence, could not find an GDK context to use")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_QueryPresence_Delegate); Delegate.ExecuteIfBound(*UserGDK, false); })
305   Завершает вызов без значения
310 Если (!IsSubscribedToPresenceUpdates(UserGDK))
313   Объявляет — FOnlinePresenceGDKPtr PresencePtr = GDKSubsystem->GetPresenceGDK();
314   Вызывает AsyncTask(ENamedThreads::AnyThread, [PresencePtr, GDKContext, UserGDK]() { if (GDKContext.IsValid()) { TArray<uint64> UserQueryXuids; UserQueryXuids.Add(UserGDK->ToUint64()); HRESULT Result = XblPresenceTrackUsers(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num()); if (SUCCEEDED(Result)) { TArray<FUniqueNetIdGDKRef> GDKUsers; GDKUsers.Add(UserGDK); PresencePtr->AddPresenceUpdateSubscriptions(GDKUsers); } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::QueryPresence] Error from XblPresenceTrackUsers, with code 0x%08X."), Result); } } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::QueryPresence] GDKContext was invalid.")); } })
344 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskSerial<FOnlineAsyncTaskGDKQueryPresence>(GDKSubsystem, GDKContext, UserGDK, Delegate)
```

<a id="sym-539895"></a>

## FOnlinePresenceGDK::QueryPresence::__anonad929d640802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 300 · function

```
FOnlinePresenceGDK::QueryPresence::__anonad929d640802()
```

Лямбда AST · строки 300–304

```
299 Захват лямбды — [Delegate, UserGDK]
301 Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Could not query presence, could not find an GDK context to use"))
302 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_QueryPresence_Delegate)
303 Вызывает Delegate.ExecuteIfBound(*UserGDK, false)
```

<a id="sym-539896"></a>

## FOnlinePresenceGDK::QueryPresence::__anonad929d640902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 315 · function

```
FOnlinePresenceGDK::QueryPresence::__anonad929d640902()
```

Лямбда AST · строки 315–338

```
314 Захват лямбды — [PresencePtr, GDKContext, UserGDK]
316 Если (GDKContext.IsValid())
318   Объявляет — TArray<uint64> UserQueryXuids;
319   Вызывает UserQueryXuids.Add(UserGDK->ToUint64())
321   Объявляет — HRESULT Result = XblPresenceTrackUsers(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num());
322   Если (SUCCEEDED(Result))
324     Объявляет — TArray<FUniqueNetIdGDKRef> GDKUsers;
325     Вызывает GDKUsers.Add(UserGDK)
327     Вызывает PresencePtr->AddPresenceUpdateSubscriptions(GDKUsers)
329   Иначе
331     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::QueryPresence] Error from XblPresenceTrackUsers, with code 0x%08X."), Result)
334 Иначе
336   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::QueryPresence] GDKContext was invalid."))
```

<a id="sym-539897"></a>

## FOnlinePresenceGDK::GetCachedPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 347 · function

```
EOnlineCachedResult::Type FOnlinePresenceGDK::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 347–357

```
349 Объявляет — TSharedRef<FOnlineUserPresenceGDK>* Presence = PresenceCache.Find(FUniqueNetIdGDK::Cast(User));
350 Если (!Presence)
352   Возвращает EOnlineCachedResult::NotFound
355 Записывает в OutPresence значение *Presence
356 Возвращает EOnlineCachedResult::Success
```

<a id="sym-539898"></a>

## FOnlinePresenceGDK::GetCachedPresenceForApp

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 359 · function

```
EOnlineCachedResult::Type FOnlinePresenceGDK::GetCachedPresenceForApp(const FUniqueNetId &,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 359–369

```
361 Объявляет — EOnlineCachedResult::Type Result = EOnlineCachedResult::NotFound;
363 Если (GDKSubsystem->GetAppId() == AppId)
365   Записывает в Result значение GetCachedPresence(User, OutPresence)
368 Возвращает Result
```

<a id="sym-539899"></a>

## FOnlinePresenceGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 371 · function

```
void FOnlinePresenceGDK::Tick(const float DeltaTime)
```

AST · строки 371–418

```
373 Объявляет — static float TimeWaited = 0.0f;
374 Обновляет TimeWaited операцией += с DeltaTime
375 Если (TimeWaited >= SessionPresencePollDelay)
378   Объявляет — FGDKContextHandle GDKContext;
379   Цикл — for (int32 ControllerIndex = 0; ControllerIndex < MAX_LOCAL_PLAYERS; ++ControllerIndex)
381     Записывает в GDKContext значение GDKSubsystem->GetGDKContext(ControllerIndex)
382     Если (GDKContext.IsValid())
384       Выходит из ближайшего цикла или switch — break;
387   Если (GDKContext)
389     Объявляет — TArray<uint64> UsersToQuery;
390     Перебор — for (auto UserToQuery : PresenceCache)
392       Объявляет — const FUniqueNetIdGDKRef& GDKUserToQuery = StaticCastSharedRef<const FUniqueNetIdGDK>(UserToQuery.Key);
393       Вызывает UsersToQuery.Add(GDKUserToQuery->ToUint64())
395     Если (UsersToQuery.Num() != 0)
397       Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
399         Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKMpaGetActivities>( GDKSubsystem, GDKContext, UsersToQuery, FOnlineAsyncTaskGDKMpaGetActivities::FOnComplete::CreateThreadSafeSP(this, &FOnlinePresenceGDK::OnFriendSessionUpdated))
405       Иначе
407         Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryActivitiesForUsers>( GDKSubsystem, GDKContext, UsersToQuery, FOnGDKQueryActivitiesForUsersComplete::CreateThreadSafeSP(this, &FOnlinePresenceGDK::OnFriendSessionUpdated))
416   Записывает в TimeWaited значение 0.0f
```

<a id="sym-539900"></a>

## FOnlinePresenceGDK::GetAutoSubscribePresenceStatNames

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 420 · function

```
TArray<FString> FOnlinePresenceGDK::GetAutoSubscribePresenceStatNames()
```

AST · строки 420–426

```
422 Объявляет — TArray<FString> AutoSubscribePresenceStats;
423 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemGDK"), TEXT("AutoSubscribePresenceStats"), AutoSubscribePresenceStats, GEngineIni)
425 Возвращает AutoSubscribePresenceStats
```

<a id="sym-539901"></a>

## FOnlinePresenceGDK::ProcessStatUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 428 · function

```
void FOnlinePresenceGDK::ProcessStatUpdate(const FUniqueNetIdGDKRef & LocalUserId,const FUniqueNetIdGDKRef & UpdatedUserId,const FString & StatName,const FString & StatValue,const FString & StatType)
```

AST · строки 428–450

```
430 Если (IsSubscribedToStatUpdates(LocalUserId, UpdatedUserId, StatName))
433   Если (TSharedRef<FOnlineUserPresenceGDK>* CachedUserPresence = PresenceCache.Find(UpdatedUserId))
435     Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Processing update to stat [%s=%s] for LocalPlayer: %s Friend: %s"), *StatName, *StatValue, *LocalUserId->ToString(), *UpdatedUserId->ToString())
437     Вызывает SetPresencePropertyFromStat((*CachedUserPresence)->Status.Properties, StatName, StatType, StatValue)
438     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_ProcessStatUpdate_Delegate)
439     Вызывает TriggerOnPresenceReceivedDelegates(*UpdatedUserId, *CachedUserPresence)
441   Иначе
443     Вызывает UE_LOG_ONLINE_PRESENCE(Warning, TEXT("Received update to stat [%s=%s] for LocalPlayer: %s Friend: %s, but we have no cached presence to update for the friend"), *StatName, *StatValue, *LocalUserId->ToString(), *UpdatedUserId->ToString())
446 Иначе
448   Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Ingoring updated stat [%s=%s] for LocalPlayer: %s Friend: %s"), *StatName, *StatValue, *LocalUserId->ToString(), *UpdatedUserId->ToString())
```

<a id="sym-539902"></a>

## FOnlinePresenceGDK::OnPresenceDeviceChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 452 · function

```
void FOnlinePresenceGDK::OnPresenceDeviceChanged(const FUniqueNetIdGDK & UserGDK,XblPresenceDeviceType DeviceType,bool bIsUserLoggedOnDevice)
```

AST · строки 452–475

```
454 Объявляет — TSharedRef<FOnlineUserPresenceGDK>* UserPresencePtr = PresenceCache.Find(UserGDK.AsShared());
455 Если (!UserPresencePtr)
457   Завершает вызов без значения
461 Объявляет — TSharedRef<FOnlineUserPresenceGDK>& Presence = *UserPresencePtr;
462 Записывает в Presence->bIsOnline значение bIsUserLoggedOnDevice
463 Записывает в Presence->Status.State значение bIsUserLoggedOnDevice ? EOnlinePresenceState::Online : EOnlinePresenceState::Offline
466 Объявляет — FOnlineFriendsGDKPtr FriendsInt = GDKSubsystem->GetFriendsGDK();
467 Если (FriendsInt.IsValid())
469   Вызывает FriendsInt->OnUserPresenceUpdate(UserGDK, Presence)
473 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_OnPresenceDeviceChanged_Delegate)
474 Вызывает TriggerOnPresenceReceivedDelegates(UserGDK, Presence)
```

<a id="sym-539903"></a>

## FOnlinePresenceGDK::OnPresenceTitleChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 477 · function

```
void FOnlinePresenceGDK::OnPresenceTitleChanged(const FUniqueNetIdGDK & UserGDK,uint32 TitleId,XblPresenceTitleState TitleState)
```

AST · строки 477–500

```
479 Объявляет — TSharedRef<FOnlineUserPresenceGDK>* UserPresencePtr = PresenceCache.Find(UserGDK.AsShared());
480 Если (!UserPresencePtr)
482   Завершает вызов без значения
486 Объявляет — TSharedRef<FOnlineUserPresenceGDK>& Presence = *UserPresencePtr;
487 Записывает в Presence->bIsPlaying значение (TitleState == XblPresenceTitleState::Started)
488 Записывает в Presence->bIsPlayingThisGame значение Presence->bIsPlaying && (TitleId == GDKSubsystem->TitleId)
491 Объявляет — FOnlineFriendsGDKPtr FriendsInt = GDKSubsystem->GetFriendsGDK();
492 Если (FriendsInt.IsValid())
494   Вызывает FriendsInt->OnUserPresenceUpdate(UserGDK, Presence)
498 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_OnPresenceTitleChanged_Delegate)
499 Вызывает TriggerOnPresenceReceivedDelegates(UserGDK, Presence)
```

<a id="sym-539904"></a>

## FOnlinePresenceGDK::OnFriendSessionUpdated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 501 · function

```
void FOnlinePresenceGDK::OnFriendSessionUpdated(bool bWasSuccessful,TArray<FOnlineSession> OnlineSessions)
```

AST · строки 501–536

```
503 Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("OnFriendSessionUpdated bWasSuccessful: %d UserCount: %d"), bWasSuccessful, OnlineSessions.Num())
505 Если (!bWasSuccessful)
507   Завершает вызов без значения
510 Перебор — for (const FOnlineSession& Session : OnlineSessions)
513   Объявляет — TSharedRef<FOnlineUserPresenceGDK>* UserPresencePtr = PresenceCache.Find(Session.OwningUserId.ToSharedRef());
514   Если (UserPresencePtr)
516     Объявляет — TSharedRef<FOnlineUserPresenceGDK>& Presence = *UserPresencePtr;
518     Объявляет — FString ConnectionString;
519     Вызывает Session.SessionSettings.Get(SETTING_CUSTOM_JOIN_INFO, ConnectionString)
521     Записывает в Presence->bIsJoinable значение !ConnectionString.IsEmpty()
522     Записывает в Presence->SessionId значение FUniqueNetIdString::Create(ConnectionString, GDK_SUBSYSTEM)
524     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_OnFriendSessionUpdated_Delegate)
525     Вызывает TriggerOnPresenceReceivedDelegates(*Session.OwningUserId, Presence)
530 Объявляет — FOnlineFriendsGDKPtr FriendsInt = GDKSubsystem->GetFriendsGDK();
531 Если (FriendsInt.IsValid())
533   Вызывает FriendsInt->OnUsersSessionPresenceUpdate(OnlineSessions)
```

<a id="sym-539905"></a>

## FOnlinePresenceGDK::OnFriendSessionUpdated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 537 · function

```
void FOnlinePresenceGDK::OnFriendSessionUpdated(const FOnlineError & ErrorResult,const FOnlineGDKActivitiesResultMap & ActivitiesResults)
```

AST · строки 537–570

```
539 Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("OnFriendSessionUpdated bWasSuccessful: %d UserCount: %d"), ErrorResult.bSucceeded, ActivitiesResults.Num())
541 Если (!ErrorResult.bSucceeded)
543   Завершает вызов без значения
546 Перебор — for (const TPair<FUniqueNetIdRef, FUniqueNetIdPtr >& ActivityResult : ActivitiesResults)
548   Объявляет — FUniqueNetIdPtr SessionId = ActivityResult.Value;
551   Объявляет — TSharedRef<FOnlineUserPresenceGDK>* UserPresencePtr = PresenceCache.Find(ActivityResult.Key);
552   Если (UserPresencePtr)
554     Объявляет — TSharedRef<FOnlineUserPresenceGDK>& Presence = *UserPresencePtr;
556     Записывает в Presence->bIsJoinable значение SessionId.IsValid()
557     Записывает в Presence->SessionId значение SessionId
559     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePresenceGDK_OnFriendSessionUpdated_Delegate)
560     Вызывает TriggerOnPresenceReceivedDelegates(*ActivityResult.Key, Presence)
565 Объявляет — FOnlineFriendsGDKPtr FriendsInt = GDKSubsystem->GetFriendsGDK();
566 Если (FriendsInt.IsValid())
568   Вызывает FriendsInt->OnUsersSessionPresenceUpdate(ActivitiesResults)
```

<a id="sym-539906"></a>

## FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 572 · function

```
void FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser(FGDKContextHandle GDKContext)
```

AST · строки 572–611

```
574 Если (GDKContext.IsValid())
577   Объявляет — TArray<FUniqueNetIdGDKRef> GDKUsers;
578   Перебор — for (const FUniqueNetIdRef& UserId : PresenceSubscriptionSet)
580     Вызывает GDKUsers.Add(FUniqueNetIdGDK::Cast(*UserId))
584   Объявляет — FOnlinePresenceGDKPtr PresencePtr = GDKSubsystem->GetPresenceGDK();
585   Вызывает AsyncTask(ENamedThreads::AnyThread, [PresencePtr, GDKContext, GDKUsers]() { if (GDKContext.IsValid()) { TArray<uint64> UserQueryXuids; for (const FUniqueNetIdGDKRef& GDKUser : GDKUsers) { UserQueryXuids.Add(GDKUser->ToUint64()); } HRESULT Result = XblPresenceStopTrackingUsers(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num()); if (SUCCEEDED(Result)) { PresencePtr->RemovePresenceUpdateSubscriptions(GDKUsers); } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser] Error from XblPresenceTrackUsers, with code 0x%08X."), Result); } } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser] GDKContext was invalid.")); } })
```

<a id="sym-539907"></a>

## FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser::__anonad929d640a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 586 · function

```
FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser::__anonad929d640a02()
```

Лямбда AST · строки 586–609

```
585 Захват лямбды — [PresencePtr, GDKContext, GDKUsers]
587 Если (GDKContext.IsValid())
589   Объявляет — TArray<uint64> UserQueryXuids;
590   Перебор — for (const FUniqueNetIdGDKRef& GDKUser : GDKUsers)
592     Вызывает UserQueryXuids.Add(GDKUser->ToUint64())
595   Объявляет — HRESULT Result = XblPresenceStopTrackingUsers(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num());
596   Если (SUCCEEDED(Result))
598     Вызывает PresencePtr->RemovePresenceUpdateSubscriptions(GDKUsers)
600   Иначе
602     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser] Error from XblPresenceTrackUsers, with code 0x%08X."), Result)
605 Иначе
607   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser] GDKContext was invalid."))
```

<a id="sym-539908"></a>

## FOnlinePresenceGDK::IsSubscribedToPresenceUpdates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 613 · function

```
bool FOnlinePresenceGDK::IsSubscribedToPresenceUpdates(const FUniqueNetIdGDKRef & GDKUserId) const
```

Возвращает результат PresenceSubscriptionSet.Contains с аргументами GDKUserId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает PresenceSubscriptionSet.Contains(GDKUserId)
```

<a id="sym-539909"></a>

## FOnlinePresenceGDK::AddPresenceUpdateSubscriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 618 · function

```
void FOnlinePresenceGDK::AddPresenceUpdateSubscriptions(const TArray<FUniqueNetIdGDKRef> & GDKUserIds)
```

AST · строки 618–630

```
621 Вызывает check(!IsInGameThread())
623 Вызывает AsyncTask(ENamedThreads::GameThread, [this, GDKUserIds]() { for (const FUniqueNetIdGDKRef& GDKUserId : GDKUserIds) { PresenceSubscriptionSet.Emplace(GDKUserId); } })
```

<a id="sym-539910"></a>

## FOnlinePresenceGDK::AddPresenceUpdateSubscriptions::__anonad929d640b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 624 · function

```
FOnlinePresenceGDK::AddPresenceUpdateSubscriptions::__anonad929d640b02()
```

Лямбда AST · строки 624–629

```
623 Захват лямбды — [this, GDKUserIds]
625 Перебор — for (const FUniqueNetIdGDKRef& GDKUserId : GDKUserIds)
627   Вызывает PresenceSubscriptionSet.Emplace(GDKUserId)
```

<a id="sym-539911"></a>

## FOnlinePresenceGDK::RemovePresenceUpdateSubscriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 632 · function

```
void FOnlinePresenceGDK::RemovePresenceUpdateSubscriptions(const TArray<FUniqueNetIdGDKRef> & GDKUserIds)
```

AST · строки 632–644

```
635 Вызывает check(!IsInGameThread())
637 Вызывает AsyncTask(ENamedThreads::GameThread, [this, GDKUserIds]() { for (const FUniqueNetIdGDKRef& GDKUserId : GDKUserIds) { PresenceSubscriptionSet.Remove(GDKUserId); } })
```

<a id="sym-539912"></a>

## FOnlinePresenceGDK::RemovePresenceUpdateSubscriptions::__anonad929d640c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 638 · function

```
FOnlinePresenceGDK::RemovePresenceUpdateSubscriptions::__anonad929d640c02()
```

Лямбда AST · строки 638–643

```
637 Захват лямбды — [this, GDKUserIds]
639 Перебор — for (const FUniqueNetIdGDKRef& GDKUserId : GDKUserIds)
641   Вызывает PresenceSubscriptionSet.Remove(GDKUserId)
```

<a id="sym-539913"></a>

## FOnlinePresenceGDK::AddStatSubscriptionIfNeeded

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 646 · function

```
void FOnlinePresenceGDK::AddStatSubscriptionIfNeeded(FGDKContextHandle GDKContext,const FUniqueNetIdGDKRef & UserId,FStatsSubscriptionSetRef & StatSubscriptions,const FString & StatName)
```

AST · строки 646–677

```
648 Если (!StatSubscriptions->Contains(StatName) && !StatName.IsEmpty())
651   Вызывает AsyncTask(ENamedThreads::AnyThread, [this, GDKContext, UserId, StatSubscriptions, StatName]() { TArray<uint64> UserQueryXuids; UserQueryXuids.Add(UserId->ToUint64()); const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); const FTCHARToUTF8 StatNameUtf8(*StatName); TArray<const char*> StatNamesUtf8; StatNamesUtf8.Add(StatNameUtf8.Get()); HRESULT Result = XblUserStatisticsTrackStatistics(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num(), Scid, StatNamesUtf8.GetData(), StatNamesUtf8.Num()); if (SUCCEEDED(Result)) { AsyncTask(ENamedThreads::GameThread, [this, StatSubscriptions, StatName]() { StatSubscriptions->Add(StatName); }); } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::AddStatSubscriptionIfNeeded] Error from XblUserStatisticsTrackStatistics, with code 0x%08X."), Result); } })
```

<a id="sym-539914"></a>

## FOnlinePresenceGDK::AddStatSubscriptionIfNeeded::__anonad929d640d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 652 · function

```
FOnlinePresenceGDK::AddStatSubscriptionIfNeeded::__anonad929d640d02()
```

Лямбда AST · строки 652–675

```
651 Захват лямбды — [this, GDKContext, UserId, StatSubscriptions, StatName]
653 Объявляет — TArray<uint64> UserQueryXuids;
654 Вызывает UserQueryXuids.Add(UserId->ToUint64())
656 Объявляет — const ANSICHAR* Scid = nullptr;
657 Вызывает XblGetScid(&Scid)
659 Объявляет — const FTCHARToUTF8 StatNameUtf8(*StatName);
660 Объявляет — TArray<const char*> StatNamesUtf8;
661 Вызывает StatNamesUtf8.Add(StatNameUtf8.Get())
663 Объявляет — HRESULT Result = XblUserStatisticsTrackStatistics(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num(), Scid, StatNamesUtf8.GetData(), StatNamesUtf8.Num());
664 Если (SUCCEEDED(Result))
666   Вызывает AsyncTask(ENamedThreads::GameThread, [this, StatSubscriptions, StatName]() { StatSubscriptions->Add(StatName); })
671 Иначе
673   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::AddStatSubscriptionIfNeeded] Error from XblUserStatisticsTrackStatistics, with code 0x%08X."), Result)
```

<a id="sym-539915"></a>

## FOnlinePresenceGDK::AddStatSubscriptionIfNeeded::__anonad929d640d02::__anonad929d640e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 667 · function

```
FOnlinePresenceGDK::AddStatSubscriptionIfNeeded::__anonad929d640d02::__anonad929d640e02()
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [this, StatSubscriptions, StatName]
668 Вызывает StatSubscriptions->Add(StatName)
```

<a id="sym-539916"></a>

## FOnlinePresenceGDK::EstablishDefaultPresenceStatSubscriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 679 · function

```
void FOnlinePresenceGDK::EstablishDefaultPresenceStatSubscriptions(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & PlayerId)
```

AST · строки 679–692

```
681 Если (FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*RequestingPlayerId))
683   Объявляет — const TArray<FString> AutoSubscribePresenceStats = GetAutoSubscribePresenceStatNames();
684   Объявляет — FStatsSubscriptionSetRef StatSubscriptions = MakeShared<FStatsSubscriptionSet, ESPMode::ThreadSafe>(FStatsSubscriptionSet());
685   Записывает в StatSubscriptions значение AllStatSubscriptionsByLocalUserId.FindOrAdd(RequestingPlayerId).FindOrAdd(PlayerId, StatSubscriptions)
687   Перебор — for (const FString& AutoSubscriptionStatName : AutoSubscribePresenceStats)
689     Вызывает AddStatSubscriptionIfNeeded(GDKContext, PlayerId, StatSubscriptions, AutoSubscriptionStatName)
```

<a id="sym-539917"></a>

## FOnlinePresenceGDK::SubscribeToStatUpdates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 694 · function

```
void FOnlinePresenceGDK::SubscribeToStatUpdates(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & PlayerId,const FString & StatName)
```

AST · строки 694–703

```
696 Если (FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(*RequestingPlayerId))
698   Объявляет — FStatsSubscriptionSetRef StatSubscriptions = MakeShared<FStatsSubscriptionSet, ESPMode::ThreadSafe>(FStatsSubscriptionSet());
699   Вызывает AllStatSubscriptionsByLocalUserId.FindOrAdd(RequestingPlayerId).FindOrAdd(PlayerId, StatSubscriptions)
701   Вызывает AddStatSubscriptionIfNeeded(GDKContext, PlayerId, StatSubscriptions, StatName)
```

<a id="sym-539918"></a>

## FOnlinePresenceGDK::IsSubscribedToStatUpdates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 705 · function

```
bool FOnlinePresenceGDK::IsSubscribedToStatUpdates(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & PlayerId,const FString & StatName) const
```

AST · строки 705–715

```
707 Если (const TUniqueNetIdMap<FStatsSubscriptionSetRef>* UserSubscriptions = AllStatSubscriptionsByLocalUserId.Find(RequestingPlayerId))
709   Если (const FStatsSubscriptionSetRef* SubscribedStats = UserSubscriptions->Find(PlayerId))
711     Возвращает SubscribedStats->Get().Contains(StatName)
714 Возвращает false
```

<a id="sym-539919"></a>

## FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 717 · function

```
void FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser(const FUniqueNetIdGDKRef & RequestingPlayerId)
```

AST · строки 717–768

```
719 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
720 Если (Identity.IsValid())
722   Объявляет — FGDKUserHandle PresenceUser = FGDKUserHandle(Identity->GetUserForUniqueNetId(*RequestingPlayerId));
723   Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(PresenceUser);
724   Если (GDKContext.IsValid())
726     Объявляет — TUniqueNetIdMap<FStatsSubscriptionSetRef> StatSubscriptionsForAllUsers;
727     Вызывает AllStatSubscriptionsByLocalUserId.RemoveAndCopyValue(RequestingPlayerId, StatSubscriptionsForAllUsers)
729     Цикл — for (TUniqueNetIdMap<FStatsSubscriptionSetRef>::TIterator StatSubscriptionsIter(StatSubscriptionsForAllUsers); StatSubscriptionsIter; ++StatSubscriptionsIter)
732       Объявляет — FOnlinePresenceGDKPtr PresencePtr = GDKSubsystem->GetPresenceGDK();
733       Вызывает AsyncTask(ENamedThreads::AnyThread, [PresencePtr, GDKContext, UserId = FUniqueNetIdGDK::Create(*StatSubscriptionsIter.Key())->ToUint64(), StatNames = StatSubscriptionsIter.Value()->Array()]() { if (GDKContext.IsValid()) { TArray<uint64> UserQueryXuids; UserQueryXuids.Add(UserId); const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); // We have to keep this array to ensure the lifetime of the char* variables TArray<FTCHARToUTF8> StatNamesConverter; TArray<const char*> StatNamesUtf8; StatNamesConverter.Reserve(StatNames.Num()); StatNamesUtf8.Reserve(StatNames.Num()); for (const FString& StatName : StatNames) { FTCHARToUTF8& StatNameConverted = StatNamesConverter.Emplace_GetRef(*StatName); StatNamesUtf8.Emplace(StatNameConverted.Get()); } HRESULT Result = XblUserStatisticsStopTrackingStatistics(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num(), Scid, StatNamesUtf8.GetData(), StatNamesUtf8.Num()); if (FAILED(Result)) { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser] Error from XblUserStatisticsStopTrackingStatistics, with code 0x%08X."), Result); } } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser] GDKContext was invalid.")); } })
```

<a id="sym-539920"></a>

## FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser::__anonad929d640f02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 734 · function

```
FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser::__anonad929d640f02()
```

Лямбда AST · строки 734–764

```
733 Захват лямбды — [PresencePtr, GDKContext, UserId = FUniqueNetIdGDK::Create(*StatSubscriptionsIter.Key())->ToUint64(), StatNames = StatSubscriptionsIter.Value()->Array()]
735 Если (GDKContext.IsValid())
737   Объявляет — TArray<uint64> UserQueryXuids;
738   Вызывает UserQueryXuids.Add(UserId)
740   Объявляет — const ANSICHAR* Scid = nullptr;
741   Вызывает XblGetScid(&Scid)
744   Объявляет — TArray<FTCHARToUTF8> StatNamesConverter;
745   Объявляет — TArray<const char*> StatNamesUtf8;
746   Вызывает StatNamesConverter.Reserve(StatNames.Num())
747   Вызывает StatNamesUtf8.Reserve(StatNames.Num())
748   Перебор — for (const FString& StatName : StatNames)
750     Объявляет — FTCHARToUTF8& StatNameConverted = StatNamesConverter.Emplace_GetRef(*StatName);
751     Вызывает StatNamesUtf8.Emplace(StatNameConverted.Get())
754   Объявляет — HRESULT Result = XblUserStatisticsStopTrackingStatistics(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num(), Scid, StatNamesUtf8.GetData(), StatNamesUtf8.Num());
755   Если (FAILED(Result))
757     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser] Error from XblUserStatisticsStopTrackingStatistics, with code 0x%08X."), Result)
760 Иначе
762   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser] GDKContext was invalid."))
```

<a id="sym-539921"></a>

## FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 770 · function

```
void FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & TargetPlayerId)
```

AST · строки 770–822

```
772 Объявляет — const FOnlineIdentityGDKPtr Identity = GDKSubsystem->GetIdentityGDK();
773 Если (Identity.IsValid())
775   Объявляет — FGDKUserHandle PresenceUser = FGDKUserHandle(Identity->GetUserForUniqueNetId(*RequestingPlayerId));
776   Объявляет — FGDKContextHandle GDKContext = GDKSubsystem->GetGDKContext(PresenceUser);
777   Если (GDKContext.IsValid())
779     Если (TUniqueNetIdMap<FStatsSubscriptionSetRef>* UserSubscriptions = AllStatSubscriptionsByLocalUserId.Find(RequestingPlayerId))
781       Объявляет — FStatsSubscriptionSetRef StatSubscriptionsForFriend = MakeShared<FStatsSubscriptionSet, ESPMode::ThreadSafe>(FStatsSubscriptionSet());
782       Если (UserSubscriptions->RemoveAndCopyValue(TargetPlayerId, StatSubscriptionsForFriend))
785         Объявляет — FOnlinePresenceGDKPtr PresencePtr = GDKSubsystem->GetPresenceGDK();
786         Вызывает AsyncTask(ENamedThreads::AnyThread, [PresencePtr, GDKContext, TargetPlayerXuid = TargetPlayerId->ToUint64(), StatNames = StatSubscriptionsForFriend->Array()]() { if (GDKContext.IsValid()) { TArray<uint64> UserQueryXuids; UserQueryXuids.Add(TargetPlayerXuid); const ANSICHAR* Scid = nullptr; XblGetScid(&Scid); // We have to keep this array to ensure the lifetime of the char* variables TArray<FTCHARToUTF8> StatNamesConverter; TArray<const char*> StatNamesUtf8; StatNamesConverter.Reserve(StatNames.Num()); StatNamesUtf8.Reserve(StatNames.Num()); for (const FString& StatName : StatNames) { FTCHARToUTF8& StatNameConverted = StatNamesConverter.Emplace_GetRef(*StatName); StatNamesUtf8.Emplace(StatNameConverted.Get()); } HRESULT Result = XblUserStatisticsStopTrackingStatistics(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num(), Scid, StatNamesUtf8.GetData(), StatNamesUtf8.Num()); if (FAILED(Result)) { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend] Error from XblUserStatisticsStopTrackingStatistics, with code 0x%08X."), Result); } } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend] GDKContext was invalid.")); } })
```

<a id="sym-539922"></a>

## FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend::__anonad929d641002

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.cpp, строка 787 · function

```
FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend::__anonad929d641002()
```

Лямбда AST · строки 787–817

```
786 Захват лямбды — [PresencePtr, GDKContext, TargetPlayerXuid = TargetPlayerId->ToUint64(), StatNames = StatSubscriptionsForFriend->Array()]
788 Если (GDKContext.IsValid())
790   Объявляет — TArray<uint64> UserQueryXuids;
791   Вызывает UserQueryXuids.Add(TargetPlayerXuid)
793   Объявляет — const ANSICHAR* Scid = nullptr;
794   Вызывает XblGetScid(&Scid)
797   Объявляет — TArray<FTCHARToUTF8> StatNamesConverter;
798   Объявляет — TArray<const char*> StatNamesUtf8;
799   Вызывает StatNamesConverter.Reserve(StatNames.Num())
800   Вызывает StatNamesUtf8.Reserve(StatNames.Num())
801   Перебор — for (const FString& StatName : StatNames)
803     Объявляет — FTCHARToUTF8& StatNameConverted = StatNamesConverter.Emplace_GetRef(*StatName);
804     Вызывает StatNamesUtf8.Emplace(StatNameConverted.Get())
807   Объявляет — HRESULT Result = XblUserStatisticsStopTrackingStatistics(GDKContext, UserQueryXuids.GetData(), UserQueryXuids.Num(), Scid, StatNamesUtf8.GetData(), StatNamesUtf8.Num());
808   Если (FAILED(Result))
810     Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend] Error from XblUserStatisticsStopTrackingStatistics, with code 0x%08X."), Result)
813 Иначе
815   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend] GDKContext was invalid."))
```

<a id="sym-539923"></a>

## OnlinePresenceGDK::Errors::HResultError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 30 · function

```
FOnlineError OnlinePresenceGDK::Errors::HResultError(int32 InCode)
```

AST · строки 30–30

```
30 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("0x%08X"), InCode))
```

<a id="sym-539924"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 50 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSetGDKPresenceCompleteDelegate,bool,const FOnlineUserPresenceStatus &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetGDKPresenceCompleteDelegate,bool,const FOnlineUserPresenceStatus &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-539925"></a>

## FOnlineUserPresenceGDK::~FOnlineUserPresenceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 63 · prototype

```
FOnlineUserPresenceGDK::~FOnlineUserPresenceGDK()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539926"></a>

## FOnlineUserPresenceGDK::FOnlineUserPresenceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 64 · prototype

```
FOnlineUserPresenceGDK::FOnlineUserPresenceGDK(const FOnlineUserPresenceGDK & Other)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539927"></a>

## FOnlineUserPresenceGDK::FOnlineUserPresenceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 65 · prototype

```
FOnlineUserPresenceGDK::FOnlineUserPresenceGDK(FOnlineUserPresenceGDK && Other)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-539928"></a>

## FOnlineUserPresenceGDK::operator =

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 66 · prototype

```
FOnlineUserPresenceGDK & FOnlineUserPresenceGDK::operator =(const FOnlineUserPresenceGDK & Other)
```

Явное объявление · строки 66–66

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-539929"></a>

## FOnlineUserPresenceGDK::operator =

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 67 · prototype

```
FOnlineUserPresenceGDK & FOnlineUserPresenceGDK::operator =(FOnlineUserPresenceGDK && Other)
```

Явное объявление · строки 67–67

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-539930"></a>

## FOnlineUserPresenceGDK::FOnlineUserPresenceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 72 · function

```
FOnlineUserPresenceGDK::FOnlineUserPresenceGDK(FGDKPresenceRecordHandle Record)
```

Передаёт управление SetPresenceFromPresenceRecord с аргументами Record. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает SetPresenceFromPresenceRecord(Record)
```

<a id="sym-539931"></a>

## FOnlineUserPresenceGDK::SetPresenceFromPresenceRecord

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 77 · function

```
void FOnlineUserPresenceGDK::SetPresenceFromPresenceRecord(FGDKPresenceRecordHandle Record)
```

AST · строки 77–152

```
79 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
81 Объявляет — XblPresenceUserState UserState = XblPresenceUserState::Unknown;
82 Объявляет — HRESULT Result = XblPresenceRecordGetUserState(Record, &UserState);
83 Выбор ветви — switch (UserState)
85   Ветка XblPresenceUserState::Online
86     Записывает в Status.State значение EOnlinePresenceState::Online
87     Записывает в bIsOnline значение true
88     Выходит из ближайшего цикла или switch — break;
89   Ветка XblPresenceUserState::Away
90     Записывает в Status.State значение EOnlinePresenceState::Away
91     Записывает в bIsOnline значение true
92     Выходит из ближайшего цикла или switch — break;
93   Ветка XblPresenceUserState::Offline
94   Ветка XblPresenceUserState::Unknown
95   Ветка default
96     Записывает в Status.State значение EOnlinePresenceState::Offline
97     Выходит из ближайшего цикла или switch — break;
100 Объявляет — const XblPresenceDeviceRecord* PresenceDeviceRecords;
101 Объявляет — uint64 NumPresenceDeviceRecords = 0;
102 Записывает в Result значение XblPresenceRecordGetDeviceRecords(Record, &PresenceDeviceRecords, &NumPresenceDeviceRecords)
103 Если (SUCCEEDED(Result))
105   Объявляет — uint32 TitleId = 0;
106   Вызывает XGameGetXboxTitleId(&TitleId)
109   Цикл — for (uint64 DeviceRecordIndex = 0; DeviceRecordIndex < NumPresenceDeviceRecords; ++DeviceRecordIndex)
111     Объявляет — const XblPresenceDeviceRecord& DeviceRecord = PresenceDeviceRecords[DeviceRecordIndex];
113     Объявляет — const uint64 TitleRecordSize = DeviceRecord.titleRecordsCount;
114     Цикл — for (uint64 TitleRecordIndex = 0; TitleRecordIndex < TitleRecordSize; ++TitleRecordIndex)
116       Объявляет — const XblPresenceTitleRecord& TitleRecord = DeviceRecord.titleRecords[TitleRecordIndex];
118       Если (TitleRecord.titleActive)
120         Записывает в bIsPlaying значение true
123       Если (TitleId == TitleRecord.titleId)
125         Объявляет — uint64 GDKUserId;
126         Если (SUCCEEDED(XblPresenceRecordGetXuid(Record, &GDKUserId)))
128           Объявляет — FString PresenceString(UTF8_TO_TCHAR(TitleRecord.richPresenceString));
129           Если (!PresenceString.IsEmpty())
131             Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Presence for user %lld is: %s"), GDKUserId, *PresenceString)
133           Иначе
135             Вызывает UE_LOG_ONLINE_PRESENCE(Verbose, TEXT("Presence for user %lld is not set"), GDKUserId)
138           Записывает в bIsPlayingThisGame значение true
142           Вызывает Status.Properties.Add(DefaultPresenceKey, MoveTemp(PresenceString))
144         Иначе
146           Вызывает UE_LOG_ONLINE_PRESENCE(Error, TEXT("Failed to get xuid for Presence"))
```

<a id="sym-539932"></a>

## FOnlineUserPresenceGDK::SetStatusPropertiesFromStatistics

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 157 · prototype

```
void FOnlineUserPresenceGDK::SetStatusPropertiesFromStatistics(const XblUserStatisticsResult & StatsResult)
```

[Разбор связанной реализации](symbols-0540.md#sym-539882)

Комментарий исходника

```
Add status key/value properties based on GDK statistics.
```

<a id="sym-539933"></a>

## FOnlinePresenceGDK::SetPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 176 · prototype

```
void FOnlinePresenceGDK::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539885)

Комментарий исходника

```
IOnlinePresence
```

<a id="sym-539934"></a>

## FOnlinePresenceGDK::QueryPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 177 · prototype

```
void FOnlinePresenceGDK::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0540.md#sym-539894)

<a id="sym-539935"></a>

## FOnlinePresenceGDK::GetCachedPresence

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 178 · prototype

```
EOnlineCachedResult::Type FOnlinePresenceGDK::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0540.md#sym-539897)

<a id="sym-539936"></a>

## FOnlinePresenceGDK::GetCachedPresenceForApp

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 179 · prototype

```
EOnlineCachedResult::Type FOnlinePresenceGDK::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

[Разбор связанной реализации](symbols-0540.md#sym-539898)

<a id="sym-539937"></a>

## FOnlinePresenceGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 181 · prototype

```
void FOnlinePresenceGDK::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0540.md#sym-539899)

<a id="sym-539938"></a>

## FOnlinePresenceGDK::GetAutoSubscribePresenceStatNames

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 183 · prototype

```
TArray<FString> FOnlinePresenceGDK::GetAutoSubscribePresenceStatNames()
```

[Разбор связанной реализации](symbols-0540.md#sym-539900)

<a id="sym-539939"></a>

## FOnlinePresenceGDK::OnPresenceDeviceChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 193 · prototype

```
void FOnlinePresenceGDK::OnPresenceDeviceChanged(const FUniqueNetIdGDK & UserGDK,XblPresenceDeviceType DeviceType,bool bIsUserLoggedOnDevice)
```

[Разбор связанной реализации](symbols-0540.md#sym-539902)

<a id="sym-539940"></a>

## FOnlinePresenceGDK::OnPresenceTitleChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 194 · prototype

```
void FOnlinePresenceGDK::OnPresenceTitleChanged(const FUniqueNetIdGDK & UserGDK,uint32 TitleId,XblPresenceTitleState TitleState)
```

[Разбор связанной реализации](symbols-0540.md#sym-539903)

<a id="sym-539941"></a>

## FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 196 · prototype

```
void FOnlinePresenceGDK::UnsubscribeFromAllPresenceUpdatesForUser(FGDKContextHandle GDKContext)
```

[Разбор связанной реализации](symbols-0540.md#sym-539906)

<a id="sym-539942"></a>

## FOnlinePresenceGDK::IsSubscribedToPresenceUpdates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 197 · prototype

```
bool FOnlinePresenceGDK::IsSubscribedToPresenceUpdates(const FUniqueNetIdGDKRef & GDKUserId) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539908)

<a id="sym-539943"></a>

## FOnlinePresenceGDK::AddPresenceUpdateSubscriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 198 · prototype

```
void FOnlinePresenceGDK::AddPresenceUpdateSubscriptions(const TArray<FUniqueNetIdGDKRef> & GDKUserIds)
```

[Разбор связанной реализации](symbols-0540.md#sym-539909)

<a id="sym-539944"></a>

## FOnlinePresenceGDK::RemovePresenceUpdateSubscriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 199 · prototype

```
void FOnlinePresenceGDK::RemovePresenceUpdateSubscriptions(const TArray<FUniqueNetIdGDKRef> & GDKUserIds)
```

[Разбор связанной реализации](symbols-0540.md#sym-539911)

<a id="sym-539945"></a>

## FOnlinePresenceGDK::OnFriendSessionUpdated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 201 · prototype

```
void FOnlinePresenceGDK::OnFriendSessionUpdated(const FOnlineError & ErrorResult,const FOnlineGDKActivitiesResultMap & ActivitiesResults)
```

[Разбор связанной реализации](symbols-0540.md#sym-539905)

<a id="sym-539946"></a>

## FOnlinePresenceGDK::OnFriendSessionUpdated

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 202 · prototype

```
void FOnlinePresenceGDK::OnFriendSessionUpdated(bool bWasSuccessful,TArray<FOnlineSession> OnlineSessions)
```

[Разбор связанной реализации](symbols-0540.md#sym-539904)

<a id="sym-539947"></a>

## FOnlinePresenceGDK::ProcessStatUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 204 · prototype

```
void FOnlinePresenceGDK::ProcessStatUpdate(const FUniqueNetIdGDKRef & LocalUserId,const FUniqueNetIdGDKRef & UpdatedUserId,const FString & StatName,const FString & StatValue,const FString & StatType)
```

[Разбор связанной реализации](symbols-0540.md#sym-539901)

<a id="sym-539948"></a>

## FOnlinePresenceGDK::EstablishDefaultPresenceStatSubscriptions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 206 · prototype

```
void FOnlinePresenceGDK::EstablishDefaultPresenceStatSubscriptions(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & PlayerId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539916)

<a id="sym-539949"></a>

## FOnlinePresenceGDK::SubscribeToStatUpdates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 207 · prototype

```
void FOnlinePresenceGDK::SubscribeToStatUpdates(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & PlayerId,const FString & StatName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539917)

<a id="sym-539950"></a>

## FOnlinePresenceGDK::IsSubscribedToStatUpdates

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 208 · prototype

```
bool FOnlinePresenceGDK::IsSubscribedToStatUpdates(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & PlayerId,const FString & StatName) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539918)

<a id="sym-539951"></a>

## FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 209 · prototype

```
void FOnlinePresenceGDK::ClearAllStatUpdateSubscriptionsForUser(const FUniqueNetIdGDKRef & RequestingPlayerId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539919)

<a id="sym-539952"></a>

## FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 210 · prototype

```
void FOnlinePresenceGDK::ClearStatUpdateSubscriptionsForFriend(const FUniqueNetIdGDKRef & RequestingPlayerId,const FUniqueNetIdGDKRef & TargetPlayerId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539921)

<a id="sym-539953"></a>

## FOnlinePresenceGDK::HandleSetGDKPresenceComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 212 · prototype

```
void FOnlinePresenceGDK::HandleSetGDKPresenceComplete(bool bSuccessful,const FOnlineUserPresenceStatus & Status,const FUniqueNetIdGDKRef User,const FString CurrentPresenceIdString,const FOnPresenceTaskCompleteDelegate Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539891)

<a id="sym-539954"></a>

## FOnlinePresenceGDK::GetPresenceIdString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 237 · prototype

```
FString FOnlinePresenceGDK::GetPresenceIdString(const FOnlineUserPresenceStatus & Status)
```

[Разбор связанной реализации](symbols-0540.md#sym-539883)

Комментарий исходника

```
Helper function to get the presence string from presence status
```

<a id="sym-539955"></a>

## FOnlinePresenceGDK::AddStatSubscriptionIfNeeded

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePresenceInterfaceGDK.h, строка 240 · prototype

```
void FOnlinePresenceGDK::AddStatSubscriptionIfNeeded(FGDKContextHandle GDKContext,const FUniqueNetIdGDKRef & UserId,FStatsSubscriptionSetRef & StatSubscriptions,const FString & StatName)
```

[Разбор связанной реализации](symbols-0540.md#sym-539913)

Комментарий исходника

```
Helper function to launch the async task to track user statistics changes
```

<a id="sym-539956"></a>

## LexFromString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 22 · function

```
void LexFromString(EPurchaseValidationMethod & Value,const TCHAR * String)
```

AST · строки 22–40

```
24 Если (FCString::Stricmp(String, TEXT("XSTSToken")) == 0)
26   Записывает в Value значение EPurchaseValidationMethod::XSTSToken
28 Иначе
28   Если (FCString::Stricmp(String, TEXT("UserCollectionsId")) == 0)
30     Записывает в Value значение EPurchaseValidationMethod::UserCollectionsId
32   Иначе
32     Если (FCString::Stricmp(String, TEXT("UserPurchaseId")) == 0)
34       Записывает в Value значение EPurchaseValidationMethod::UserPurchaseId
36     Иначе
38       Записывает в Value значение EPurchaseValidationMethod::None
```

<a id="sym-539957"></a>

## FOnlinePurchaseGDK::FOnlinePurchaseGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 42 · function

```
FOnlinePurchaseGDK::FOnlinePurchaseGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

AST · строки 42–63

```
43 Инициализирует — : GDKSubsystem(InGDKSubsystem) , bIsCurrentlyInCheckout(false) , bSoftFailReceiptFailures(false) , ValidationMethod_Consumable(EPurchaseValidationMethod::XSTSToken) , ValidationMethod_Pass(EPurchaseValidationMethod::XSTSToken)
49 Вызывает check(GDKSubsystem)
50 Вызывает GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("ReceiptsXSTSEndpoint"), ReceiptsXSTSEndpoint, GEngineIni)
51 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemGDK"), TEXT("bSoftFailReceiptFailures"), bSoftFailReceiptFailures, GEngineIni)
53 Объявляет — FString PurchaseValidationMethodString;
54 Если (GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("ValidationMethod_Consumable"), PurchaseValidationMethodString, GEngineIni))
56   Вызывает LexFromString(ValidationMethod_Consumable, *PurchaseValidationMethodString)
59 Если (GConfig->GetString(TEXT("OnlineSubsystemGDK"), TEXT("ValidationMethod_Pass"), PurchaseValidationMethodString, GEngineIni))
61   Вызывает LexFromString(ValidationMethod_Pass, *PurchaseValidationMethodString)
```

<a id="sym-539958"></a>

## FOnlinePurchaseGDK::~FOnlinePurchaseGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 65 · function

```
FOnlinePurchaseGDK::~FOnlinePurchaseGDK()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-539959"></a>

## FOnlinePurchaseGDK::IsAllowedToPurchase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 69 · function

```
bool FOnlinePurchaseGDK::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

AST · строки 69–73

```
71 Объявляет — FOnlineError Temp;
72 Возвращает IsAllowedToPurchase(UserId, Temp)
```

<a id="sym-539960"></a>

## FOnlinePurchaseGDK::IsAllowedToPurchase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 75 · function

```
bool FOnlinePurchaseGDK::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 75–114

```
77 Объявляет — FGDKUserHandle GDKUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(static_cast<const FUniqueNetIdGDK&>(UserId));
78 Если (!GDKUser)
80   Записывает в Error значение ONLINE_ERROR(EOnlineErrorResult::InvalidUser)
81   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::IsAllowedToPurchase failed with due to known user %s."), *UserId.ToDebugString())
82   Возвращает false
85 Если (GDKSubsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
87   Записывает в Error значение ONLINE_ERROR(EOnlineErrorResult::MismatchedUser)
88   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::IsAllowedToPurchase There is mismatch between the local user and the store user "))
89   Возвращает false
93 Объявляет — const XalPrivilege XalPrivilegePurchaseContent = static_cast<XalPrivilege>(245);
95 Объявляет — bool bHasPermission = false;
97 Объявляет — HRESULT Result = XalUserCheckPrivilege(GDKUser, XalPrivilegePurchaseContent, &bHasPermission, nullptr);
98 Если (Result != S_OK)
100   Записывает в Error значение ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("0x%08X"), Result))
101   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::IsAllowedToPurchase failed with code 0x%0.8X."), Result)
102   Возвращает false
105 Если (!bHasPermission)
107   Записывает в Error значение ONLINE_ERROR(EOnlineErrorResult::InvalidCreds)
109 Иначе
111   Записывает в Error значение ONLINE_ERROR(EOnlineErrorResult::Success)
113 Возвращает bHasPermission
```

<a id="sym-539961"></a>

## FOnlinePurchaseGDK::Checkout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 116 · function

```
void FOnlinePurchaseGDK::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 116–163

```
119 Объявляет — auto CallDelegateError = [this, &Delegate](const FString& ErrorMessage, EOnlineErrorResult Result = EOnlineErrorResult::Unknown) { GDKSubsystem->ExecuteNextTick([Delegate, ErrorMessage, Result] { UE_LOG_ONLINE_PURCHASE(Error, TEXT("%s"), *ErrorMessage); const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>(); PurchaseReceipt->TransactionState = EPurchaseTransactionState::Failed; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_Checkout_Delegate); Delegate.ExecuteIfBound(FOnlineError(Result), PurchaseReceipt); }); };
133 Если (bIsCurrentlyInCheckout)
135   Вызывает CallDelegateError(TEXT("FOnlinePurchaseGDK::Checkout failed, another purchase already in progress."))
136   Завершает вызов без значения
139 Объявляет — FGDKUserHandle GDKUser;
140 Объявляет — FGDKContextHandle UserGDKContext;
141 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
142 Если (!GetGDKUserInfoOrCallDelegateOnError(GDKUserId, GDKUser, UserGDKContext, CallDelegateError))
145   Завершает вызов без значения
148 Если (GDKSubsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
150   Вызывает CallDelegateError(TEXT("FOnlinePurchaseGDK::Checkout There is mismatch between the local user and the store user."), EOnlineErrorResult::MismatchedUser)
151   Завершает вызов без значения
154 Объявляет — TOptional<FUniqueOfferId> StoreGDKOfferId = GetStoreGDKOfferIdOrCallDelegateOnError(CheckoutRequest, CallDelegateError);
155 Если (!StoreGDKOfferId.IsSet())
158   Завершает вызов без значения
161 Записывает в bIsCurrentlyInCheckout значение true
162 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKPurchaseOffer>(GDKSubsystem, StoreGDKOfferId.GetValue(), GDKUser, UserGDKContext, GDKUserId, Delegate)
```

<a id="sym-539962"></a>

## FOnlinePurchaseGDK::Checkout::__anon12e417aa0102

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 120 · function

```
FOnlinePurchaseGDK::Checkout::__anon12e417aa0102(const FString& ErrorMessage, EOnlineErrorResult Result = EOnlineErrorResult::Unknown)
```

Лямбда AST · строки 120–131

```
119 Захват лямбды — [this, &Delegate]
121 Вызывает GDKSubsystem->ExecuteNextTick([Delegate, ErrorMessage, Result] { UE_LOG_ONLINE_PURCHASE(Error, TEXT("%s"), *ErrorMessage); const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>(); PurchaseReceipt->TransactionState = EPurchaseTransactionState::Failed; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_Checkout_Delegate); Delegate.ExecuteIfBound(FOnlineError(Result), PurchaseReceipt); })
```

<a id="sym-539963"></a>

## FOnlinePurchaseGDK::Checkout::__anon12e417aa0102::__anon12e417aa0202

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 122 · function

```
FOnlinePurchaseGDK::Checkout::__anon12e417aa0102::__anon12e417aa0202
```

Лямбда AST · строки 122–130

```
121 Захват лямбды — [Delegate, ErrorMessage, Result]
123 Вызывает UE_LOG_ONLINE_PURCHASE(Error, TEXT("%s"), *ErrorMessage)
125 Объявляет — const TSharedRef<FPurchaseReceipt> PurchaseReceipt = MakeShared<FPurchaseReceipt>();
126 Записывает в PurchaseReceipt->TransactionState значение EPurchaseTransactionState::Failed
128 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_Checkout_Delegate)
129 Вызывает Delegate.ExecuteIfBound(FOnlineError(Result), PurchaseReceipt)
```

<a id="sym-539964"></a>

## FOnlinePurchaseGDK::Checkout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 165 · function

```
void FOnlinePurchaseGDK::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 165–209

```
168 Объявляет — auto CallDelegateError = [this, &Delegate](const FString& ErrorMessage, EOnlineErrorResult Result = EOnlineErrorResult::Unknown) { GDKSubsystem->ExecuteNextTick([Delegate, ErrorMessage, Result] { UE_LOG_ONLINE_PURCHASE(Error, TEXT("%s"), *ErrorMessage); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_Checkout_Delegate); Delegate.ExecuteIfBound(FOnlineError(Result)); }); };
179 Если (bIsCurrentlyInCheckout)
181   Вызывает CallDelegateError(TEXT("FOnlinePurchaseGDK::Checkout failed, another purchase already in progress."))
182   Завершает вызов без значения
185 Объявляет — FGDKUserHandle GDKUser;
186 Объявляет — FGDKContextHandle UserGDKContext;
187 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
188 Если (!GetGDKUserInfoOrCallDelegateOnError(GDKUserId, GDKUser, UserGDKContext, CallDelegateError))
191   Завершает вызов без значения
194 Если (GDKSubsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
196   Вызывает CallDelegateError(TEXT("FOnlinePurchaseGDK::Checkout There is mismatch between the local user and the store user."), EOnlineErrorResult::MismatchedUser)
197   Завершает вызов без значения
200 Объявляет — TOptional<FUniqueOfferId> StoreGDKOfferId = GetStoreGDKOfferIdOrCallDelegateOnError(CheckoutRequest, CallDelegateError);
201 Если (!StoreGDKOfferId.IsSet())
204   Завершает вызов без значения
207 Записывает в bIsCurrentlyInCheckout значение true
208 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKPurchaseOfferNoEntitlements>(GDKSubsystem, StoreGDKOfferId.GetValue(), GDKUser, UserGDKContext, GDKUserId, Delegate)
```

<a id="sym-539965"></a>

## FOnlinePurchaseGDK::Checkout::__anon12e417aa0302

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 169 · function

```
FOnlinePurchaseGDK::Checkout::__anon12e417aa0302(const FString& ErrorMessage, EOnlineErrorResult Result = EOnlineErrorResult::Unknown)
```

Лямбда AST · строки 169–177

```
168 Захват лямбды — [this, &Delegate]
170 Вызывает GDKSubsystem->ExecuteNextTick([Delegate, ErrorMessage, Result] { UE_LOG_ONLINE_PURCHASE(Error, TEXT("%s"), *ErrorMessage); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_Checkout_Delegate); Delegate.ExecuteIfBound(FOnlineError(Result)); })
```

<a id="sym-539966"></a>

## FOnlinePurchaseGDK::Checkout::__anon12e417aa0302::__anon12e417aa0402

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 171 · function

```
FOnlinePurchaseGDK::Checkout::__anon12e417aa0302::__anon12e417aa0402
```

Лямбда AST · строки 171–176

```
170 Захват лямбды — [Delegate, ErrorMessage, Result]
172 Вызывает UE_LOG_ONLINE_PURCHASE(Error, TEXT("%s"), *ErrorMessage)
174 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_Checkout_Delegate)
175 Вызывает Delegate.ExecuteIfBound(FOnlineError(Result))
```

<a id="sym-539967"></a>

## FOnlinePurchaseGDK::GetGDKUserInfoOrCallDelegateOnError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 211 · function

```
bool FOnlinePurchaseGDK::GetGDKUserInfoOrCallDelegateOnError(FUniqueNetIdGDKRef GDKUserId,FGDKUserHandle & OutGDKUser,FGDKContextHandle & OutUserGDKContext,const TCallDelegateOnError & CallDelegateOnError)
```

AST · строки 211–228

```
213 Записывает в OutGDKUser значение GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(*GDKUserId)
214 Если (!OutGDKUser)
216   Вызывает CallDelegateOnError(FString::Printf(TEXT("FOnlinePurchaseGDK::Checkout failed due to unknown user %s."), *(GDKUserId.Get().ToDebugString())))
217   Возвращает false
220 Записывает в OutUserGDKContext значение GDKSubsystem->GetGDKContext(OutGDKUser)
221 Если (!OutUserGDKContext)
223   Вызывает CallDelegateOnError(FString::Printf(TEXT("FOnlinePurchaseGDK::Checkout failed due to missing context for user %s."), *(GDKUserId.Get().ToDebugString())))
224   Возвращает false
227 Возвращает true
```

<a id="sym-539968"></a>

## FOnlinePurchaseGDK::GetStoreGDKOfferIdOrCallDelegateOnError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 230 · function

```
TOptional<FUniqueOfferId> FOnlinePurchaseGDK::GetStoreGDKOfferIdOrCallDelegateOnError(const FPurchaseCheckoutRequest & CheckoutRequest,const TCallDelegateOnError & CallDelegateOnError)
```

AST · строки 230–267

```
232 Объявляет — TOptional<FUniqueOfferId> StoreGDKOfferId;
233 Если (CheckoutRequest.PurchaseOffers.Num() == 0)
235   Вызывает CallDelegateOnError(TEXT("FOnlinePurchaseGDK::Checkout failed, there were no entries passed to purchase"))
236   Возвращает StoreGDKOfferId
238 Если (CheckoutRequest.PurchaseOffers.Num() != 1)
240   Вызывает CallDelegateOnError(TEXT("FOnlinePurchaseGDK::Checkout failed, there were more than one entry passed to purchase. GDK currently only supports one."))
241   Возвращает StoreGDKOfferId
243 Вызывает check(CheckoutRequest.PurchaseOffers.IsValidIndex(0))
244 Объявляет — const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Entry = CheckoutRequest.PurchaseOffers[0];
246 Если (Entry.Quantity != 1)
248   Вызывает CallDelegateOnError(TEXT("FOnlinePurchaseGDK::Checkout failed, purchase quantity not set to one. GDK currently only supports one."))
249   Возвращает StoreGDKOfferId
252 Если (Entry.OfferId.IsEmpty())
254   Вызывает CallDelegateOnError(TEXT("FOnlinePurchaseGDK::Checkout failed, OfferId is blank."))
255   Возвращает StoreGDKOfferId
258 Объявляет — TSharedPtr<FOnlineStoreOfferGDK> GDKOffer = StaticCastSharedPtr<FOnlineStoreOfferGDK>(GDKSubsystem->GetStoreGDK()->GetOffer(Entry.OfferId));
259 Если (!GDKOffer.IsValid())
261   Вызывает CallDelegateOnError(TEXT("FOnlinePurchaseGDK::Checkout failed, Could not find corresponding offer."))
262   Возвращает StoreGDKOfferId
265 Записывает в StoreGDKOfferId значение GDKOffer->OfferId
266 Возвращает StoreGDKOfferId
```

<a id="sym-539969"></a>

## FOnlinePurchaseGDK::FinalizePurchase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 270 · function

```
void FOnlinePurchaseGDK::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

AST · строки 270–275

```
273 Вызывает UNREFERENCED_PARAMETER(UserId)
274 Вызывает UNREFERENCED_PARAMETER(ReceiptId)
```

<a id="sym-539970"></a>

## FOnlinePurchaseGDK::RedeemCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 277 · function

```
void FOnlinePurchaseGDK::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 277–318

```
279 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
281 Объявляет — FGDKUserHandle GDKUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(*GDKUserId);
282 Если (!GDKUser)
284   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, GDKUserId] { UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No LocalUser found for user %s"), *GDKUserId->ToDebugString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_RedeemCode_Delegate); Delegate.ExecuteIfBound(FOnlineError(TEXT("NoLocalUserFound")), MakeShared<FPurchaseReceipt>()); })
290   Завершает вызов без значения
293 Если (GDKSubsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
295   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, GDKUserId] { UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::RedeemCode There is mismatch between the local user and the store user.")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_RedeemCode_Delegate); Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::MismatchedUser), MakeShared<FPurchaseReceipt>()); })
301   Завершает вызов без значения
304 Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(GDKUser);
305 Если (!UserGDKContext)
307   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, GDKUserId] { UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No XboxGDKContext found for user %s"), *GDKUserId->ToDebugString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_RedeemCode_Delegate); Delegate.ExecuteIfBound(FOnlineError(TEXT("NoGDKContextFound")), MakeShared<FPurchaseReceipt>()); })
313   Завершает вызов без значения
316 Записывает в bIsCurrentlyInCheckout значение true
317 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKRedeemCode>(GDKSubsystem, GDKUser, UserGDKContext, GDKUserId, RedeemCodeRequest, Delegate)
```

<a id="sym-539971"></a>

## FOnlinePurchaseGDK::RedeemCode::__anon12e417aa0502

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 285 · function

```
FOnlinePurchaseGDK::RedeemCode::__anon12e417aa0502
```

Лямбда AST · строки 285–289

```
284 Захват лямбды — [Delegate, GDKUserId]
286 Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No LocalUser found for user %s"), *GDKUserId->ToDebugString())
287 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_RedeemCode_Delegate)
288 Вызывает Delegate.ExecuteIfBound(FOnlineError(TEXT("NoLocalUserFound")), MakeShared<FPurchaseReceipt>())
```

<a id="sym-539972"></a>

## FOnlinePurchaseGDK::RedeemCode::__anon12e417aa0602

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 296 · function

```
FOnlinePurchaseGDK::RedeemCode::__anon12e417aa0602
```

Лямбда AST · строки 296–300

```
295 Захват лямбды — [Delegate, GDKUserId]
297 Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::RedeemCode There is mismatch between the local user and the store user."))
298 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_RedeemCode_Delegate)
299 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::MismatchedUser), MakeShared<FPurchaseReceipt>())
```

<a id="sym-539973"></a>

## FOnlinePurchaseGDK::RedeemCode::__anon12e417aa0702

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 308 · function

```
FOnlinePurchaseGDK::RedeemCode::__anon12e417aa0702
```

Лямбда AST · строки 308–312

```
307 Захват лямбды — [Delegate, GDKUserId]
309 Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No XboxGDKContext found for user %s"), *GDKUserId->ToDebugString())
310 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_RedeemCode_Delegate)
311 Вызывает Delegate.ExecuteIfBound(FOnlineError(TEXT("NoGDKContextFound")), MakeShared<FPurchaseReceipt>())
```

<a id="sym-539974"></a>

## FOnlinePurchaseGDK::QueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 320 · function

```
void FOnlinePurchaseGDK::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

AST · строки 320–361

```
322 Вызывает UNREFERENCED_PARAMETER(bRestoreReceipts)
324 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
325 Объявляет — FGDKUserHandle GDKUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(*GDKUserId);
326 Если (!GDKUser)
328   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, GDKUserId] { UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No LocalUser found for user %s"), *GDKUserId->ToDebugString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_QueryReceipts_Delegate); Delegate.ExecuteIfBound(FOnlineError(TEXT("NoLocalUserFound"))); })
334   Завершает вызов без значения
337 Если (GDKSubsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
339   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, GDKUserId] { UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::QueryReceipts There is mismatch between the local user and the store user.")); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_QueryReceipts_Delegate); Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::MismatchedUser)); })
345   Завершает вызов без значения
348 Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(GDKUser);
349 Если (!UserGDKContext)
351   Вызывает GDKSubsystem->ExecuteNextTick([Delegate, GDKUserId] { UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No XboxGDKContext found for user %s"), *GDKUserId->ToDebugString()); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_QueryReceipts_Delegate); Delegate.ExecuteIfBound(FOnlineError(TEXT("NoGDKContextFound"))); })
357   Завершает вызов без значения
360 Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGDKQueryReceipts>(GDKSubsystem, GDKUserId, UserGDKContext, Delegate)
```

<a id="sym-539975"></a>

## FOnlinePurchaseGDK::QueryReceipts::__anon12e417aa0802

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 329 · function

```
FOnlinePurchaseGDK::QueryReceipts::__anon12e417aa0802
```

Лямбда AST · строки 329–333

```
328 Захват лямбды — [Delegate, GDKUserId]
330 Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No LocalUser found for user %s"), *GDKUserId->ToDebugString())
331 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_QueryReceipts_Delegate)
332 Вызывает Delegate.ExecuteIfBound(FOnlineError(TEXT("NoLocalUserFound")))
```

<a id="sym-539976"></a>

## FOnlinePurchaseGDK::QueryReceipts::__anon12e417aa0902

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 340 · function

```
FOnlinePurchaseGDK::QueryReceipts::__anon12e417aa0902
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [Delegate, GDKUserId]
341 Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseGDK::QueryReceipts There is mismatch between the local user and the store user."))
342 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_QueryReceipts_Delegate)
343 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::MismatchedUser))
```

<a id="sym-539977"></a>

## FOnlinePurchaseGDK::QueryReceipts::__anon12e417aa0a02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 352 · function

```
FOnlinePurchaseGDK::QueryReceipts::__anon12e417aa0a02
```

Лямбда AST · строки 352–356

```
351 Захват лямбды — [Delegate, GDKUserId]
353 Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No XboxGDKContext found for user %s"), *GDKUserId->ToDebugString())
354 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_QueryReceipts_Delegate)
355 Вызывает Delegate.ExecuteIfBound(FOnlineError(TEXT("NoGDKContextFound")))
```

<a id="sym-539978"></a>

## FOnlinePurchaseGDK::GetReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 363 · function

```
void FOnlinePurchaseGDK::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

AST · строки 363–378

```
365 Объявляет — FUniqueNetIdGDKRef GDKUserId = FUniqueNetIdGDK::Cast(UserId);
367 Объявляет — const TArray<FPurchaseReceipt>* FoundReceipts = UserCachedReceipts.Find(GDKUserId);
368 Если (FoundReceipts == nullptr)
371   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("No cached receipts found for player %s"), *GDKUserId->ToDebugString())
372   Вызывает OutReceipts.Empty()
374 Иначе
376   Записывает в OutReceipts значение *FoundReceipts
```

<a id="sym-539979"></a>

## FOnlinePurchaseGDK::FinalizeReceiptValidationInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 380 · function

```
void FOnlinePurchaseGDK::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

AST · строки 380–461

```
382 Объявляет — FString ReceiptValidationInfo;
383 Объявляет — FString ServiceTicketAndPublisherUserId;
385 Если (InReceiptValidationInfo.Split(TEXT(":ServiceTicket:"), &ReceiptValidationInfo, &ServiceTicketAndPublisherUserId))
387   Объявляет — EOnlineErrorResult Error = EOnlineErrorResult::Unknown;
388   Объявляет — FString ErrorStr;
389   Объявляет — FGDKContextHandle UserGDKContext = GDKSubsystem->GetGDKContext(UserId);
390   Если (!UserGDKContext.IsValid())
392     Записывает в Error значение EOnlineErrorResult::InvalidUser
393     Записывает в ErrorStr значение TEXT("Could not map requested user to a GDKContext")
395   Иначе
395     Если (ServiceTicketAndPublisherUserId.IsEmpty())
397       Записывает в Error значение EOnlineErrorResult::InvalidParams
398       Записывает в ErrorStr значение TEXT("ServiceTicket is empty")
400   Объявляет — FGDKUserHandle GDKUser = GDKSubsystem->GetIdentityGDK()->GetUserForUniqueNetId(static_cast<const FUniqueNetIdGDK&>(UserId));
401   Если (GDKSubsystem->GetStoreGDK()->BlockMismatchedStoreUser(GDKUser))
403     Записывает в ErrorStr значение TEXT("Title/Store ID Mismatch")
404     Записывает в Error значение EOnlineErrorResult::MismatchedUser
407   Объявляет — FString ServiceTicket;
408   Объявляет — FString PublisherUserId;
409   Если (!ServiceTicketAndPublisherUserId.Split(TEXT(":PublisherUserId:"), &ServiceTicket, &PublisherUserId))
412     Записывает в ServiceTicket значение ServiceTicketAndPublisherUserId
415   Если (ErrorStr.IsEmpty())
417     Если (ReceiptValidationInfo.EndsWith(TEXT(":UserCollectionsId:")))
419       Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGetUserCollectionsId>(GDKSubsystem, UserGDKContext, ServiceTicket, PublisherUserId, FOnlineAsyncTaskGetUserCollectionsId::FOnCompleteDelegate::CreateLambda( [Delegate, ReceiptValidationInfo](const FString& StoreId, const FOnlineError& Result) { FString FinalValidationInfo = Result.WasSuccessful() ? ReceiptValidationInfo + StoreId : FString(); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate); Delegate.ExecuteIfBound(Result, FinalValidationInfo); }))
427       Завершает вызов без значения
429     Иначе
429       Если (ReceiptValidationInfo.EndsWith(TEXT(":UserPurchaseId:")))
431         Вызывает GDKSubsystem->CreateAndDispatchAsyncTaskParallel<FOnlineAsyncTaskGetUserPurchaseId>(GDKSubsystem, UserGDKContext, ServiceTicket, PublisherUserId, FOnlineAsyncTaskGetUserCollectionsId::FOnCompleteDelegate::CreateLambda( [Delegate, ReceiptValidationInfo](const FString& StoreId, const FOnlineError& Result) { FString FinalValidationInfo = Result.WasSuccessful() ? ReceiptValidationInfo + StoreId : FString(); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate); Delegate.ExecuteIfBound(Result, FinalValidationInfo); }))
439         Завершает вызов без значения
442   Иначе
444     Вызывает GDKSubsystem->ExecuteNextTick([ErrorStr, Delegate, Error]() { FOnlineError Result = ONLINE_ERROR(Error, ErrorStr); Result.bSucceeded = false; QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate); Delegate.ExecuteIfBound(Result, FString()); })
451     Завершает вызов без значения
455 Вызывает GDKSubsystem->ExecuteNextTick([InReceiptValidationInfo, Delegate]() { FOnlineError DefaultSuccess(true); QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate); Delegate.ExecuteIfBound(DefaultSuccess, InReceiptValidationInfo); })
```

<a id="sym-539980"></a>

## FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0b02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 422 · function

```
FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0b02(const FString& StoreId, const FOnlineError& Result)
```

Лямбда AST · строки 422–426

```
421 Захват лямбды — [Delegate, ReceiptValidationInfo]
423 Объявляет — FString FinalValidationInfo = Result.WasSuccessful() ? ReceiptValidationInfo + StoreId : FString();
424 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate)
425 Вызывает Delegate.ExecuteIfBound(Result, FinalValidationInfo)
```

<a id="sym-539981"></a>

## FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0c02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 434 · function

```
FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0c02(const FString& StoreId, const FOnlineError& Result)
```

Лямбда AST · строки 434–438

```
433 Захват лямбды — [Delegate, ReceiptValidationInfo]
435 Объявляет — FString FinalValidationInfo = Result.WasSuccessful() ? ReceiptValidationInfo + StoreId : FString();
436 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate)
437 Вызывает Delegate.ExecuteIfBound(Result, FinalValidationInfo)
```

<a id="sym-539982"></a>

## FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0d02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 445 · function

```
FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0d02()
```

Лямбда AST · строки 445–450

```
444 Захват лямбды — [ErrorStr, Delegate, Error]
446 Объявляет — FOnlineError Result = ONLINE_ERROR(Error, ErrorStr);
447 Записывает в Result.bSucceeded значение false
448 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate)
449 Вызывает Delegate.ExecuteIfBound(Result, FString())
```

<a id="sym-539983"></a>

## FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0e02

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 456 · function

```
FOnlinePurchaseGDK::FinalizeReceiptValidationInfo::__anon12e417aa0e02()
```

Лямбда AST · строки 456–460

```
455 Захват лямбды — [InReceiptValidationInfo, Delegate]
457 Объявляет — FOnlineError DefaultSuccess(true);
458 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlinePurchaseGDK_FinalizeReceiptValidationInfo_Delegate)
459 Вызывает Delegate.ExecuteIfBound(DefaultSuccess, InReceiptValidationInfo)
```

<a id="sym-539984"></a>

## FOnlinePurchaseGDK::GetPurchaseValidationMethod

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.cpp, строка 464 · function

```
EPurchaseValidationMethod FOnlinePurchaseGDK::GetPurchaseValidationMethod(XStoreProductKind ProductKind) const
```

AST · строки 464–477

```
466 Выбор ветви — switch (ProductKind)
468   Ветка XStoreProductKind::Consumable
469     Возвращает ValidationMethod_Consumable
471   Ветка XStoreProductKind::Pass
472     Возвращает ValidationMethod_Pass
474   Ветка default
475     Возвращает EPurchaseValidationMethod::None
```

<a id="sym-539985"></a>

## OnlinePurchaseGDK::Errors::PurchaseCanceled

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 19 · function

```
FOnlineError OnlinePurchaseGDK::Errors::PurchaseCanceled()
```

AST · строки 19–19

```
19 Возвращает ONLINE_ERROR(EOnlineErrorResult::Canceled, TEXT("purchase_cancelled"), LOCTEXT("PurchaseCancelled", "Your purchase was cancelled."))
```

<a id="sym-539986"></a>

## OnlinePurchaseGDK::Errors::PurchaseFailureStart

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 20 · function

```
FOnlineError OnlinePurchaseGDK::Errors::PurchaseFailureStart(int32 InCode)
```

AST · строки 20–20

```
20 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("purchase_failure_start[0x%08X]"), InCode), LOCTEXT("PurchaseFailedStart", "We were unable to initiate your purchase at this time."))
```

<a id="sym-539987"></a>

## OnlinePurchaseGDK::Errors::PurchaseFailure

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 21 · function

```
FOnlineError OnlinePurchaseGDK::Errors::PurchaseFailure(int32 InCode)
```

AST · строки 21–21

```
21 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("purchase_failure[0x%08X]"), InCode), LOCTEXT("PurchaseFailed", "We were unable to complete your purchase at this time."))
```

<a id="sym-539988"></a>

## OnlinePurchaseGDK::Errors::HResultError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 22 · function

```
FOnlineError OnlinePurchaseGDK::Errors::HResultError(int32 InCode)
```

AST · строки 22–22

```
22 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("0x%08X"), InCode))
```

<a id="sym-539989"></a>

## OnlinePurchaseGDK::Errors::HResultError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 23 · function

```
FOnlineError OnlinePurchaseGDK::Errors::HResultError(int32 InCode,const FText & InText)
```

AST · строки 23–23

```
23 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("0x%08X"), InCode), InText)
```

<a id="sym-539990"></a>

## FOnlinePurchaseGDK::FOnlinePurchaseGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 62 · prototype

```
FOnlinePurchaseGDK::FOnlinePurchaseGDK(FOnlineSubsystemGDK * InGDKSubsystem)
```

[Разбор связанной реализации](symbols-0540.md#sym-539957)

<a id="sym-539991"></a>

## FOnlinePurchaseGDK::~FOnlinePurchaseGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 63 · prototype

```
FOnlinePurchaseGDK::~FOnlinePurchaseGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539958)

<a id="sym-539992"></a>

## FOnlinePurchaseGDK::IsAllowedToPurchase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 67 · prototype

```
bool FOnlinePurchaseGDK::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539959)

Комментарий исходника

```
~ Begin IOnlinePurchase Interface
```

<a id="sym-539993"></a>

## FOnlinePurchaseGDK::IsAllowedToPurchase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 68 · prototype

```
bool FOnlinePurchaseGDK::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0540.md#sym-539960)

<a id="sym-539994"></a>

## FOnlinePurchaseGDK::Checkout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 69 · prototype

```
void FOnlinePurchaseGDK::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539961)

<a id="sym-539995"></a>

## FOnlinePurchaseGDK::Checkout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 70 · prototype

```
void FOnlinePurchaseGDK::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539964)

<a id="sym-539996"></a>

## FOnlinePurchaseGDK::FinalizePurchase

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 71 · prototype

```
void FOnlinePurchaseGDK::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539969)

<a id="sym-539997"></a>

## FOnlinePurchaseGDK::RedeemCode

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 72 · prototype

```
void FOnlinePurchaseGDK::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539970)

<a id="sym-539998"></a>

## FOnlinePurchaseGDK::QueryReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 73 · prototype

```
void FOnlinePurchaseGDK::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539974)

<a id="sym-539999"></a>

## FOnlinePurchaseGDK::GetReceipts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 74 · prototype

```
void FOnlinePurchaseGDK::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539978)

<a id="sym-540000"></a>

## FOnlinePurchaseGDK::FinalizeReceiptValidationInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/OnlinePurchaseInterfaceGDK.h, строка 75 · prototype

```
void FOnlinePurchaseGDK::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539979)

