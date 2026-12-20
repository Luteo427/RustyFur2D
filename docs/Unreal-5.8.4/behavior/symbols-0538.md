# Записи 537001–538000

[По модулям](README.md) · [Предыдущий том](symbols-0537.md) · [Следующий том](symbols-0539.md)

<a id="sym-537001"></a>

## FGoogleTransactionData::GetSignature

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 31 · function

```
const FString & FGoogleTransactionData::GetSignature() const
```

Границы Ctags · строки 31–31

```
31 Возвращает CombinedTransactionData.Signature
```

<a id="sym-537002"></a>

## FGoogleTransactionData::GetErrorStr

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 33 · function

```
const FString & FGoogleTransactionData::GetErrorStr() const
```

Границы Ctags · строки 33–33

```
33 Возвращает ErrorStr
```

<a id="sym-537003"></a>

## FGoogleTransactionData::GetTransactionIdentifier

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 35 · function

```
const FString & FGoogleTransactionData::GetTransactionIdentifier() const
```

Границы Ctags · строки 35–35

```
35 Возвращает PurchaseToken
```

<a id="sym-537004"></a>

## FGoogleTransactionData::GetPurchaseState

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 37 · function

```
EGooglePlayPurchaseState FGoogleTransactionData::GetPurchaseState() const
```

AST · строки 37–37

```
37 Возвращает PurchaseState
```

<a id="sym-537005"></a>

## FGoogleTransactionData::IsMatchingRequest

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 39 · prototype

```
bool FGoogleTransactionData::IsMatchingRequest(const FPurchaseCheckoutRequest & Request) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536890)

Комментарий исходника

```
Checks if all items reported in the transaction are present in the request
```

<a id="sym-537006"></a>

## FGoogleTransactionData::FJsonReceiptData::FJsonReceiptData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 50 · function

```
FGoogleTransactionData::FJsonReceiptData::FJsonReceiptData()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-537007"></a>

## FGoogleTransactionData::FJsonReceiptData::FJsonReceiptData

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 51 · prototype

```
FGoogleTransactionData::FJsonReceiptData::FJsonReceiptData(const TArray<FString> & InOfferIds,const FString & InReceiptData,const FString & InSignature)
```

[Разбор связанной реализации](symbols-0537.md#sym-536893)

<a id="sym-537008"></a>

## FOnlinePurchaseGooglePlay::IsAllowedToPurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 92 · prototype

```
bool FOnlinePurchaseGooglePlay::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536908)

<a id="sym-537009"></a>

## FOnlinePurchaseGooglePlay::IsAllowedToPurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 93 · prototype

```
bool FOnlinePurchaseGooglePlay::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

[Разбор связанной реализации](symbols-0537.md#sym-536909)

<a id="sym-537010"></a>

## FOnlinePurchaseGooglePlay::Checkout

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 94 · prototype

```
void FOnlinePurchaseGooglePlay::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536911)

<a id="sym-537011"></a>

## FOnlinePurchaseGooglePlay::Checkout

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 95 · prototype

```
void FOnlinePurchaseGooglePlay::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536914)

<a id="sym-537012"></a>

## FOnlinePurchaseGooglePlay::FinalizePurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 96 · prototype

```
void FOnlinePurchaseGooglePlay::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536915)

<a id="sym-537013"></a>

## FOnlinePurchaseGooglePlay::FinalizePurchase

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 97 · prototype

```
void FOnlinePurchaseGooglePlay::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId,const FString & ReceiptInfo)
```

[Разбор связанной реализации](symbols-0537.md#sym-536917)

<a id="sym-537014"></a>

## FOnlinePurchaseGooglePlay::RedeemCode

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 98 · prototype

```
void FOnlinePurchaseGooglePlay::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536918)

<a id="sym-537015"></a>

## FOnlinePurchaseGooglePlay::QueryReceipts

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 99 · prototype

```
void FOnlinePurchaseGooglePlay::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536919)

<a id="sym-537016"></a>

## FOnlinePurchaseGooglePlay::GetReceipts

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 100 · prototype

```
void FOnlinePurchaseGooglePlay::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536922)

<a id="sym-537017"></a>

## FOnlinePurchaseGooglePlay::FinalizeReceiptValidationInfo

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 101 · prototype

```
void FOnlinePurchaseGooglePlay::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536929)

<a id="sym-537018"></a>

## FOnlinePurchaseGooglePlay::FOnlinePurchaseGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 110 · prototype

```
FOnlinePurchaseGooglePlay::FOnlinePurchaseGooglePlay(class FOnlineSubsystemGooglePlay * InSubsystem)
```

[Разбор связанной реализации](symbols-0537.md#sym-536904)

Комментарий исходника

```
Constructor

@param InSubsystem GooglePlay subsystem being used
```

<a id="sym-537019"></a>

## FOnlinePurchaseGooglePlay::~FOnlinePurchaseGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 115 · prototype

```
FOnlinePurchaseGooglePlay::~FOnlinePurchaseGooglePlay()
```

[Разбор связанной реализации](symbols-0537.md#sym-536905)

Комментарий исходника

```
Destructor
```

<a id="sym-537020"></a>

## FOnlinePurchaseGooglePlay::Init

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 118 · prototype

```
void FOnlinePurchaseGooglePlay::Init()
```

[Разбор связанной реализации](symbols-0537.md#sym-536906)

Комментарий исходника

```
Initialize the interface
```

<a id="sym-537021"></a>

## FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 121 · prototype

```
void FOnlinePurchaseGooglePlay::ShowAlternativeBillingInformationDialog(const FOnShowAlternativeBillingInformationDialogComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536923)

Комментарий исходника

```
Show the required Google Play system alternative billing informational dialog
```

<a id="sym-537022"></a>

## FOnlinePurchaseGooglePlay::OnAlternativeBillingOnlyInformationDialogComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 124 · prototype

```
void FOnlinePurchaseGooglePlay::OnAlternativeBillingOnlyInformationDialogComplete(EGooglePlayBillingResponseCode InResponseCode)
```

[Разбор связанной реализации](symbols-0537.md#sym-536926)

Комментарий исходника

```
Handle response from showing the Google Play alternative billing only information dialog *
```

<a id="sym-537023"></a>

## FOnlinePurchaseGooglePlay::OnTransactionCompleteResponse

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 127 · prototype

```
void FOnlinePurchaseGooglePlay::OnTransactionCompleteResponse(EGooglePlayBillingResponseCode InResponseCode,const FGoogleTransactionData & InTransactionData)
```

[Разбор связанной реализации](symbols-0537.md#sym-536927)

Комментарий исходника

```
Handle Java side transaction completed notification
```

<a id="sym-537024"></a>

## FOnlinePurchaseGooglePlay::OnQueryExistingPurchasesComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 130 · prototype

```
void FOnlinePurchaseGooglePlay::OnQueryExistingPurchasesComplete(EGooglePlayBillingResponseCode InResponseCode,const TArray<FGoogleTransactionData> & InExistingPurchases)
```

[Разбор связанной реализации](symbols-0537.md#sym-536928)

Комментарий исходника

```
Handle Java side query purchases completed notification
```

<a id="sym-537025"></a>

## FOnlinePurchaseGooglePlay::IsSubscriptionProductId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 132 · prototype

```
bool FOnlinePurchaseGooglePlay::IsSubscriptionProductId(const FString & ProductId)
```

[Разбор связанной реализации](symbols-0537.md#sym-536907)

<a id="sym-537026"></a>

## FOnlinePurchaseGooglePlay::IsBillingClientConnected

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlinePurchaseGooglePlay.h, строка 136 · prototype

```
bool FOnlinePurchaseGooglePlay::IsBillingClientConnected()
```

[Разбор связанной реализации](symbols-0537.md#sym-536910)

Комментарий исходника

```
Returns true if the Billing Client is connected and ready
```

<a id="sym-537027"></a>

## FOnlineStoreGooglePlayV2::QueryCategories

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 22 · prototype

```
void FOnlineStoreGooglePlayV2::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536943)

<a id="sym-537028"></a>

## FOnlineStoreGooglePlayV2::GetCategories

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 23 · prototype

```
void FOnlineStoreGooglePlayV2::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536944)

<a id="sym-537029"></a>

## FOnlineStoreGooglePlayV2::QueryOffersByFilter

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 24 · prototype

```
void FOnlineStoreGooglePlayV2::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536945)

<a id="sym-537030"></a>

## FOnlineStoreGooglePlayV2::QueryOffersById

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 25 · prototype

```
void FOnlineStoreGooglePlayV2::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0537.md#sym-536946)

<a id="sym-537031"></a>

## FOnlineStoreGooglePlayV2::GetOffers

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 26 · prototype

```
void FOnlineStoreGooglePlayV2::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536948)

<a id="sym-537032"></a>

## FOnlineStoreGooglePlayV2::GetOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 27 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreGooglePlayV2::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0537.md#sym-536949)

<a id="sym-537033"></a>

## FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 36 · prototype

```
FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2(FOnlineSubsystemGooglePlay * InSubsystem)
```

[Разбор связанной реализации](symbols-0537.md#sym-536938)

Комментарий исходника

```
Constructor

@param InSubsystem Online subsystem being used
```

<a id="sym-537034"></a>

## FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 41 · prototype

```
FOnlineStoreGooglePlayV2::FOnlineStoreGooglePlayV2()
```

[Разбор связанной реализации](symbols-0537.md#sym-536939)

Комментарий исходника

```
Constructor
```

<a id="sym-537035"></a>

## FOnlineStoreGooglePlayV2::~FOnlineStoreGooglePlayV2

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 46 · prototype

```
FOnlineStoreGooglePlayV2::~FOnlineStoreGooglePlayV2()
```

[Разбор связанной реализации](symbols-0537.md#sym-536940)

Комментарий исходника

```
Destructor
```

<a id="sym-537036"></a>

## FOnlineStoreGooglePlayV2::OnGooglePlayAvailableIAPQueryComplete

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 49 · prototype

```
void FOnlineStoreGooglePlayV2::OnGooglePlayAvailableIAPQueryComplete(EGooglePlayBillingResponseCode InResponse,const TArray<FProvidedProductInformation> & InProvidedProductInformation)
```

[Разбор связанной реализации](symbols-0537.md#sym-536942)

Комментарий исходника

```
Handle Java side query available iap completed notification
```

<a id="sym-537037"></a>

## FOnlineStoreGooglePlayV2::AddOffer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineStoreGooglePlay.h, строка 53 · prototype

```
void FOnlineStoreGooglePlayV2::AddOffer(const TSharedRef<FOnlineStoreOffer> & NewOffer)
```

[Разбор связанной реализации](symbols-0537.md#sym-536947)

<a id="sym-537038"></a>

## FOnlineSubsystemGooglePlay::~FOnlineSubsystemGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 34 · prototype

```
FOnlineSubsystemGooglePlay::~FOnlineSubsystemGooglePlay()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537039"></a>

## FOnlineSubsystemGooglePlay::GetSessionInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 37 · prototype

```
IOnlineSessionPtr FOnlineSubsystemGooglePlay::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536966)

Комментарий исходника

```
~ Begin IOnlineSubsystem Interface
```

<a id="sym-537040"></a>

## FOnlineSubsystemGooglePlay::GetFriendsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 38 · prototype

```
IOnlineFriendsPtr FOnlineSubsystemGooglePlay::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536967)

<a id="sym-537041"></a>

## FOnlineSubsystemGooglePlay::GetPartyInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 39 · prototype

```
IOnlinePartyPtr FOnlineSubsystemGooglePlay::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536968)

<a id="sym-537042"></a>

## FOnlineSubsystemGooglePlay::GetGroupsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 40 · prototype

```
IOnlineGroupsPtr FOnlineSubsystemGooglePlay::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536969)

<a id="sym-537043"></a>

## FOnlineSubsystemGooglePlay::GetSharedCloudInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 41 · prototype

```
IOnlineSharedCloudPtr FOnlineSubsystemGooglePlay::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536970)

<a id="sym-537044"></a>

## FOnlineSubsystemGooglePlay::GetUserCloudInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 42 · prototype

```
IOnlineUserCloudPtr FOnlineSubsystemGooglePlay::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536971)

<a id="sym-537045"></a>

## FOnlineSubsystemGooglePlay::GetLeaderboardsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 43 · prototype

```
IOnlineLeaderboardsPtr FOnlineSubsystemGooglePlay::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536972)

<a id="sym-537046"></a>

## FOnlineSubsystemGooglePlay::GetVoiceInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 44 · prototype

```
IOnlineVoicePtr FOnlineSubsystemGooglePlay::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536973)

<a id="sym-537047"></a>

## FOnlineSubsystemGooglePlay::GetExternalUIInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 45 · prototype

```
IOnlineExternalUIPtr FOnlineSubsystemGooglePlay::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536974)

<a id="sym-537048"></a>

## FOnlineSubsystemGooglePlay::GetTimeInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 46 · prototype

```
IOnlineTimePtr FOnlineSubsystemGooglePlay::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536975)

<a id="sym-537049"></a>

## FOnlineSubsystemGooglePlay::GetIdentityInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 47 · prototype

```
IOnlineIdentityPtr FOnlineSubsystemGooglePlay::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536963)

<a id="sym-537050"></a>

## FOnlineSubsystemGooglePlay::GetTitleFileInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 48 · prototype

```
IOnlineTitleFilePtr FOnlineSubsystemGooglePlay::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536976)

<a id="sym-537051"></a>

## FOnlineSubsystemGooglePlay::GetEntitlementsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 49 · prototype

```
IOnlineEntitlementsPtr FOnlineSubsystemGooglePlay::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536977)

<a id="sym-537052"></a>

## FOnlineSubsystemGooglePlay::GetStoreV2Interface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 50 · prototype

```
IOnlineStoreV2Ptr FOnlineSubsystemGooglePlay::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536964)

<a id="sym-537053"></a>

## FOnlineSubsystemGooglePlay::GetPurchaseInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 51 · prototype

```
IOnlinePurchasePtr FOnlineSubsystemGooglePlay::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536965)

<a id="sym-537054"></a>

## FOnlineSubsystemGooglePlay::GetEventsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 52 · function

```
IOnlineEventsPtr FOnlineSubsystemGooglePlay::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-537055"></a>

## FOnlineSubsystemGooglePlay::GetMessageInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 53 · function

```
IOnlineMessagePtr FOnlineSubsystemGooglePlay::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–53

```
53 Возвращает nullptr
```

<a id="sym-537056"></a>

## FOnlineSubsystemGooglePlay::GetSharingInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 54 · function

```
IOnlineSharingPtr FOnlineSubsystemGooglePlay::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–54

```
54 Возвращает nullptr
```

<a id="sym-537057"></a>

## FOnlineSubsystemGooglePlay::GetUserInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 55 · function

```
IOnlineUserPtr FOnlineSubsystemGooglePlay::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 55–55

```
55 Возвращает nullptr
```

<a id="sym-537058"></a>

## FOnlineSubsystemGooglePlay::GetAchievementsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 56 · prototype

```
IOnlineAchievementsPtr FOnlineSubsystemGooglePlay::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536978)

<a id="sym-537059"></a>

## FOnlineSubsystemGooglePlay::GetPresenceInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 57 · function

```
IOnlinePresencePtr FOnlineSubsystemGooglePlay::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-537060"></a>

## FOnlineSubsystemGooglePlay::GetChatInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 58 · function

```
IOnlineChatPtr FOnlineSubsystemGooglePlay::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–58

```
58 Возвращает nullptr
```

<a id="sym-537061"></a>

## FOnlineSubsystemGooglePlay::GetStatsInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 59 · function

```
IOnlineStatsPtr FOnlineSubsystemGooglePlay::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 59–59

```
59 Возвращает nullptr
```

<a id="sym-537062"></a>

## FOnlineSubsystemGooglePlay::GetTurnBasedInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 60 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemGooglePlay::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–60

```
60 Возвращает nullptr
```

<a id="sym-537063"></a>

## FOnlineSubsystemGooglePlay::GetTournamentInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 61 · function

```
IOnlineTournamentPtr FOnlineSubsystemGooglePlay::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 61–61

```
61 Возвращает nullptr
```

<a id="sym-537064"></a>

## FOnlineSubsystemGooglePlay::GetNamedInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 63 · function

```
class:UObject * FOnlineSubsystemGooglePlay::GetNamedInterface(FName InterfaceName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-537065"></a>

## FOnlineSubsystemGooglePlay::SetNamedInterface

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 64 · function

```
void FOnlineSubsystemGooglePlay::SetNamedInterface(FName InterfaceName,class UObject * NewInterface)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-537066"></a>

## FOnlineSubsystemGooglePlay::IsDedicated

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 65 · function

```
bool FOnlineSubsystemGooglePlay::IsDedicated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-537067"></a>

## FOnlineSubsystemGooglePlay::IsServer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 66 · function

```
bool FOnlineSubsystemGooglePlay::IsServer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-537068"></a>

## FOnlineSubsystemGooglePlay::SetForceDedicated

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 67 · function

```
void FOnlineSubsystemGooglePlay::SetForceDedicated(bool bForce)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-537069"></a>

## FOnlineSubsystemGooglePlay::IsLocalPlayer

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 68 · function

```
bool FOnlineSubsystemGooglePlay::IsLocalPlayer(const FUniqueNetId & UniqueId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-537070"></a>

## FOnlineSubsystemGooglePlay::Init

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 70 · prototype

```
bool FOnlineSubsystemGooglePlay::Init()
```

[Разбор связанной реализации](symbols-0537.md#sym-536979)

<a id="sym-537071"></a>

## FOnlineSubsystemGooglePlay::Shutdown

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 71 · prototype

```
bool FOnlineSubsystemGooglePlay::Shutdown()
```

[Разбор связанной реализации](symbols-0537.md#sym-536981)

<a id="sym-537072"></a>

## FOnlineSubsystemGooglePlay::GetAppId

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 72 · prototype

```
FString FOnlineSubsystemGooglePlay::GetAppId() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536982)

<a id="sym-537073"></a>

## FOnlineSubsystemGooglePlay::Exec

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 73 · prototype

```
bool FOnlineSubsystemGooglePlay::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0537.md#sym-536983)

<a id="sym-537074"></a>

## FOnlineSubsystemGooglePlay::IsEnabled

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 74 · prototype

```
bool FOnlineSubsystemGooglePlay::IsEnabled() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536985)

<a id="sym-537075"></a>

## FOnlineSubsystemGooglePlay::GetOnlineServiceName

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 75 · prototype

```
FText FOnlineSubsystemGooglePlay::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0537.md#sym-536984)

<a id="sym-537076"></a>

## FOnlineSubsystemGooglePlay::Tick

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 78 · prototype

```
bool FOnlineSubsystemGooglePlay::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0537.md#sym-536980)

<a id="sym-537077"></a>

## FOnlineSubsystemGooglePlay::FOnlineSubsystemGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 83 · prototype

```
FOnlineSubsystemGooglePlay::FOnlineSubsystemGooglePlay(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0537.md#sym-536962)

<a id="sym-537078"></a>

## FOnlineSubsystemGooglePlay::GetAsyncTaskManager

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 86 · function

```
class:FOnlineAsyncTaskManagerGooglePlay * FOnlineSubsystemGooglePlay::GetAsyncTaskManager()
```

Возвращает результат OnlineAsyncTaskThreadRunnable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает OnlineAsyncTaskThreadRunnable.Get()
```

<a id="sym-537079"></a>

## FOnlineSubsystemGooglePlay::QueueAsyncTask

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 92 · prototype

```
void FOnlineSubsystemGooglePlay::QueueAsyncTask(class FOnlineAsyncTask * AsyncTask)
```

[Разбор связанной реализации](symbols-0537.md#sym-536987)

Комментарий исходника

```
Add an async task onto the task queue for processing
@param AsyncTask - new heap allocated task to process on the async task thread
```

<a id="sym-537080"></a>

## FOnlineSubsystemGooglePlay::GetGooglePlayGamesWrapper

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 94 · function

```
FGooglePlayGamesWrapper & FOnlineSubsystemGooglePlay::GetGooglePlayGamesWrapper()
```

Границы Ctags · строки 94–94

```
94 Возвращает GooglePlayGamesWrapper
```

<a id="sym-537081"></a>

## FOnlineSubsystemGooglePlay::GetIdentityGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 97 · function

```
FOnlineIdentityGooglePlayPtr FOnlineSubsystemGooglePlay::GetIdentityGooglePlay() const
```

AST · строки 97–97

```
97 Возвращает IdentityInterface
```

<a id="sym-537082"></a>

## FOnlineSubsystemGooglePlay::GetLeaderboardsGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 100 · function

```
FOnlineLeaderboardsGooglePlayPtr FOnlineSubsystemGooglePlay::GetLeaderboardsGooglePlay() const
```

AST · строки 100–100

```
100 Возвращает LeaderboardsInterface
```

<a id="sym-537083"></a>

## FOnlineSubsystemGooglePlay::GetAchievementsGooglePlay

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 103 · function

```
FOnlineAchievementsGooglePlayPtr FOnlineSubsystemGooglePlay::GetAchievementsGooglePlay() const
```

AST · строки 103–103

```
103 Возвращает AchievementsInterface
```

<a id="sym-537084"></a>

## FOnlineSubsystemGooglePlay::IsInAppPurchasingEnabled

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlay.h, строка 109 · prototype

```
bool FOnlineSubsystemGooglePlay::IsInAppPurchasingEnabled()
```

[Разбор связанной реализации](symbols-0537.md#sym-536986)

Комментарий исходника

```
Is IAP available for use
@return true if IAP should be available, false otherwise
```

<a id="sym-537085"></a>

## FOnlineSubsystemGooglePlayModule::~FOnlineSubsystemGooglePlayModule

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlayModule.h, строка 19 · function

```
FOnlineSubsystemGooglePlayModule::~FOnlineSubsystemGooglePlayModule()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-537086"></a>

## FOnlineSubsystemGooglePlayModule::StartupModule

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlayModule.h, строка 22 · prototype

```
void FOnlineSubsystemGooglePlayModule::StartupModule()
```

[Разбор связанной реализации](symbols-0537.md#sym-536993)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-537087"></a>

## FOnlineSubsystemGooglePlayModule::ShutdownModule

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlayModule.h, строка 23 · prototype

```
void FOnlineSubsystemGooglePlayModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0537.md#sym-536994)

<a id="sym-537088"></a>

## FOnlineSubsystemGooglePlayModule::SupportsDynamicReloading

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlayModule.h, строка 25 · function

```
bool FOnlineSubsystemGooglePlayModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–28

```
27 Возвращает false
```

<a id="sym-537089"></a>

## FOnlineSubsystemGooglePlayModule::SupportsAutomaticShutdown

Plugins/Online/Android/OnlineSubsystemGooglePlay/Source/Public/OnlineSubsystemGooglePlayModule.h, строка 30 · function

```
bool FOnlineSubsystemGooglePlayModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-537090"></a>

## IMPLEMENT_MODULE

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FEOSOverlayInputProviderModule,EOSOverlayInputProvider)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-537091"></a>

## FEOSOverlayInputProviderModule::StartupTicker

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 16 · function

```
void FEOSOverlayInputProviderModule::StartupTicker()
```

AST · строки 16–22

```
18 Если (!TickerHandle.IsValid())
20   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FEOSOverlayInputProviderModule::Tick), 0)
```

<a id="sym-537092"></a>

## FEOSOverlayInputProviderModule::ShutdownTicker

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 24 · function

```
void FEOSOverlayInputProviderModule::ShutdownTicker()
```

AST · строки 24–31

```
26 Если (TickerHandle.IsValid())
28   Вызывает FTSTicker::RemoveTicker(TickerHandle)
29   Вызывает TickerHandle.Reset()
```

<a id="sym-537093"></a>

## FEOSOverlayInputProviderModule::Tick

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 33 · function

```
bool FEOSOverlayInputProviderModule::Tick(float DeltaTime)
```

AST · строки 33–41

```
35 Если (IsRenderReady())
37   Вызывает ShutdownTicker()
40 Возвращает true
```

<a id="sym-537094"></a>

## FEOSOverlayInputProviderModule::IsRenderReady

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 43 · function

```
bool FEOSOverlayInputProviderModule::IsRenderReady()
```

AST · строки 43–73

```
45 Если (bRenderReady)
47   Возвращает true
51 Если (!IsRunningCommandlet() && FApp::HasProjectName())
53   Если (!FSlateApplication::IsInitialized())
55     Возвращает false
58   Если (!FSlateApplication::Get().GetRenderer())
60     Возвращает false
63   Записывает в InputPreprocessor значение MakeShared<FEOSOverlayInputProviderPreProcessor>()
64   Вызывает InputPreprocessor->Initialize()
67   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputPreprocessor, EInputPreProcessorType::Overlay)
70 Записывает в bRenderReady значение true
72 Возвращает true
```

<a id="sym-537095"></a>

## FEOSOverlayInputProviderModule::StartupModule

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 75 · function

```
void FEOSOverlayInputProviderModule::StartupModule()
```

Передаёт управление StartupTicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает StartupTicker()
```

<a id="sym-537096"></a>

## FEOSOverlayInputProviderModule::ShutdownModule

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.cpp, строка 80 · function

```
void FEOSOverlayInputProviderModule::ShutdownModule()
```

AST · строки 80–93

```
82 Если (!IsRunningCommandlet())
84   Если (FSlateApplication::IsInitialized())
86     Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputPreprocessor)
90 Вызывает InputPreprocessor.Reset()
92 Вызывает ShutdownTicker()
```

<a id="sym-537097"></a>

## FEOSOverlayInputProviderModule::FEOSOverlayInputProviderModule

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 11 · prototype

```
FEOSOverlayInputProviderModule::FEOSOverlayInputProviderModule()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537098"></a>

## FEOSOverlayInputProviderModule::~FEOSOverlayInputProviderModule

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 12 · prototype

```
FEOSOverlayInputProviderModule::~FEOSOverlayInputProviderModule()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537099"></a>

## FEOSOverlayInputProviderModule::StartupTicker

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 15 · prototype

```
void FEOSOverlayInputProviderModule::StartupTicker()
```

[Разбор связанной реализации](symbols-0538.md#sym-537091)

<a id="sym-537100"></a>

## FEOSOverlayInputProviderModule::ShutdownTicker

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 16 · prototype

```
void FEOSOverlayInputProviderModule::ShutdownTicker()
```

[Разбор связанной реализации](symbols-0538.md#sym-537092)

<a id="sym-537101"></a>

## FEOSOverlayInputProviderModule::Tick

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 17 · prototype

```
bool FEOSOverlayInputProviderModule::Tick(float)
```

[Разбор связанной реализации](symbols-0538.md#sym-537093)

<a id="sym-537102"></a>

## FEOSOverlayInputProviderModule::StartupModule

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 20 · prototype

```
void FEOSOverlayInputProviderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0538.md#sym-537095)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-537103"></a>

## FEOSOverlayInputProviderModule::ShutdownModule

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 21 · prototype

```
void FEOSOverlayInputProviderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0538.md#sym-537096)

<a id="sym-537104"></a>

## FEOSOverlayInputProviderModule::IsRenderReady

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderModule.h, строка 24 · prototype

```
bool FEOSOverlayInputProviderModule::IsRenderReady()
```

[Разбор связанной реализации](symbols-0538.md#sym-537094)

<a id="sym-537105"></a>

## FEOSOverlayInputProviderPreProcessor::GetUEKeyToEOSKeyMap

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 8 · function

```
const TMap<FKey,EOS_UI_EInputStateButtonFlags> & FEOSOverlayInputProviderPreProcessor::GetUEKeyToEOSKeyMap()
```

Границы Ctags · строки 8–34

```
10 Объявляет — static const TMap<FKey, EOS_UI_EInputStateButtonFlags> UEKeyToEOSKeyMap = []() { return TMap<FKey, EOS_UI_EInputStateButtonFlags>( { { EKeys::Gamepad_DPad_Down, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Down }, { EKeys::Gamepad_DPad_Left, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Left }, { EKeys::Gamepad_DPad_Right, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Right }, { EKeys::Gamepad_DPad_Up, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Up }, { EKeys::Gamepad_FaceButton_Bottom, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Bottom }, { EKeys::Gamepad_FaceButton_Left, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Left }, { EKeys::Gamepad_FaceButton_Right, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Right }, { EKeys::Gamepad_FaceButton_Top, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Top }, { EKeys::Gamepad_LeftShoulder, EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftShoulder }, { EKeys::Gamepad_LeftThumbstick, EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftThumbstick }, { EKeys::Gamepad_LeftTrigger, EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftTrigger }, { EKeys::Gamepad_RightShoulder, EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightShoulder }, { EKeys::Gamepad_RightThumbstick, EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightThumbstick }, { EKeys::Gamepad_RightTrigger, EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightTrigger }, { EKeys::Gamepad_Special_Left, EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Left }, { EKeys::Gamepad_Special_Right, EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Right } }); }();
33 Возвращает UEKeyToEOSKeyMap
```

<a id="sym-537106"></a>

## FEOSOverlayInputProviderPreProcessor::GetUEKeyToEOSKeyMap::__anon39ae19d60102

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 11 · function

```
FEOSOverlayInputProviderPreProcessor::GetUEKeyToEOSKeyMap::__anon39ae19d60102()
```

Лямбда AST · строки 11–31

```
10 Захват лямбды — []
12 Возвращает TMap<FKey, EOS_UI_EInputStateButtonFlags>( { { EKeys::Gamepad_DPad_Down, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Down }, { EKeys::Gamepad_DPad_Left, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Left }, { EKeys::Gamepad_DPad_Right, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Right }, { EKeys::Gamepad_DPad_Up, EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Up }, { EKeys::Gamepad_FaceButton_Bottom, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Bottom }, { EKeys::Gamepad_FaceButton_Left, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Left }, { EKeys::Gamepad_FaceButton_Right, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Right }, { EKeys::Gamepad_FaceButton_Top, EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Top }, { EKeys::Gamepad_LeftShoulder, EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftShoulder }, { EKeys::Gamepad_LeftThumbstick, EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftThumbstick }, { EKeys::Gamepad_LeftTrigger, EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftTrigger }, { EKeys::Gamepad_RightShoulder, EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightShoulder }, { EKeys::Gamepad_RightThumbstick, EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightThumbstick }, { EKeys::Gamepad_RightTrigger, EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightTrigger }, { EKeys::Gamepad_Special_Left, EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Left }, { EKeys::Gamepad_Special_Right, EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Right } })
```

<a id="sym-537107"></a>

## FEOSOverlayInputProviderPreProcessor::Initialize

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 36 · function

```
void FEOSOverlayInputProviderPreProcessor::Initialize()
```

AST · строки 36–48

```
39 Объявляет — TArray<IEOSPlatformHandlePtr> ActivePlatforms = IEOSSDKManager::Get()->GetActivePlatforms();
40 Перебор — for (const IEOSPlatformHandlePtr& ActivePlatform : ActivePlatforms)
42   Вызывает OnPlatformCreated(ActivePlatform)
45 Вызывает IEOSSDKManager::Get()->OnPlatformCreated.AddSP(this, &FEOSOverlayInputProviderPreProcessor::OnPlatformCreated)
47 Вызывает IEOSSDKManager::Get()->OnPreReleasePlatform.AddSP(this, &FEOSOverlayInputProviderPreProcessor::OnPreReleasePlatform)
```

<a id="sym-537108"></a>

## FEOSOverlayInputProviderPreProcessor::OnPlatformCreated

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 50 · function

```
void FEOSOverlayInputProviderPreProcessor::OnPlatformCreated(const IEOSPlatformHandlePtr & PlatformHandlePtr)
```

AST · строки 50–74

```
52 Если (EOS_HUI UIHandle = EOS_Platform_GetUIInterface(*PlatformHandlePtr))
54   Объявляет — EOS_HPlatform PlatformHandle = *PlatformHandlePtr;
57   Объявляет — EOS_UI_AddNotifyDisplaySettingsUpdatedOptions Options = {};
58   Записывает в Options.ApiVersion значение 1
59   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_UI_ADDNOTIFYDISPLAYSETTINGSUPDATED_API_LATEST, 1)
61   Если (!DisplaySettingsUpdatedCallback.IsValid())
63     Объявляет — TUniquePtr<FOnDisplaySettingsUpdatedCallback> CallbackObj = MakeUnique<FOnDisplaySettingsUpdatedCallback>(AsWeak());
64     Записывает в CallbackObj->CallbackLambda значение [this](const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo* Data) { bIsExclusiveInput = (bool)Data->bIsExclusiveInput; }
69     Записывает в DisplaySettingsUpdatedCallback значение MoveTemp(CallbackObj)
72   Вызывает DisplaySettingsUpdatedIdPerPlatform.Emplace(PlatformHandle, EOS_UI_AddNotifyDisplaySettingsUpdated(UIHandle, &Options, DisplaySettingsUpdatedCallback.Get(), DisplaySettingsUpdatedCallback->GetCallbackPtr()))
```

<a id="sym-537109"></a>

## FEOSOverlayInputProviderPreProcessor::OnPlatformCreated::__anon39ae19d60202

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 65 · function

```
FEOSOverlayInputProviderPreProcessor::OnPlatformCreated::__anon39ae19d60202(const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo* Data)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this]
66 Записывает в bIsExclusiveInput значение (bool)Data->bIsExclusiveInput
```

<a id="sym-537110"></a>

## FEOSOverlayInputProviderPreProcessor::OnPreReleasePlatform

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 76 · function

```
void FEOSOverlayInputProviderPreProcessor::OnPreReleasePlatform(const EOS_HPlatform & PlatformHandle)
```

Передаёт управление DisplaySettingsUpdatedIdPerPlatform.Remove с аргументами PlatformHandle. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает DisplaySettingsUpdatedIdPerPlatform.Remove(PlatformHandle)
```

<a id="sym-537111"></a>

## FEOSOverlayInputProviderPreProcessor::Tick

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 81 · function

```
void FEOSOverlayInputProviderPreProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 81–84

```
82 Пустое тело функции.
```

<a id="sym-537112"></a>

## FEOSOverlayInputProviderPreProcessor::HandleKeyDownEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 86 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 86–98

```
88 Объявляет — FEOSInputState& CurrentInputState = GetCurrentInputState((uint32_t)InKeyEvent.GetUserIndex());
90 Объявляет — FEOSInputState NewInputState = CurrentInputState;
92 Если (const EOS_UI_EInputStateButtonFlags* ButtonFlag = GetUEKeyToEOSKeyMap().Find(InKeyEvent.GetKey()))
94   Обновляет NewInputState.ButtonDownFlags операцией |= с *ButtonFlag
97 Возвращает ProcessInputEvent(NewInputState)
```

<a id="sym-537113"></a>

## FEOSOverlayInputProviderPreProcessor::HandleKeyUpEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 100 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 100–112

```
102 Объявляет — FEOSInputState& CurrentInputState = GetCurrentInputState((uint32_t)InKeyEvent.GetUserIndex());
104 Объявляет — FEOSInputState NewInputState = CurrentInputState;
106 Если (const EOS_UI_EInputStateButtonFlags* ButtonFlag = GetUEKeyToEOSKeyMap().Find(InKeyEvent.GetKey()))
108   Обновляет NewInputState.ButtonDownFlags операцией ^= с *ButtonFlag
111 Возвращает ProcessInputEvent(NewInputState)
```

<a id="sym-537114"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDownEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 114 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 114–126

```
116 Объявляет — FEOSInputState& CurrentInputState = GetCurrentInputState((uint32_t)MouseEvent.GetUserIndex());
118 Объявляет — FEOSInputState NewInputState = CurrentInputState;
120 Вызывает NewInputState .WithMouseButtonDown(true) // We hardcode this instead of using MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) because it did not return false on the ButtonUpEvent .WithMousePosX((uint32_t)MouseEvent.GetScreenSpacePosition().X) .WithMousePosY((uint32_t)MouseEvent.GetScreenSpacePosition().Y)
125 Возвращает ProcessInputEvent(NewInputState)
```

<a id="sym-537115"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseButtonUpEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 128 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 128–140

```
130 Объявляет — FEOSInputState& CurrentInputState = GetCurrentInputState((uint32_t)MouseEvent.GetUserIndex());
132 Объявляет — FEOSInputState NewInputState = CurrentInputState;
134 Вызывает NewInputState .WithMouseButtonDown(false) // We hardcode this instead of using MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) because it did not return false on the ButtonUpEvent .WithMousePosX((uint32_t)MouseEvent.GetScreenSpacePosition().X) .WithMousePosY((uint32_t)MouseEvent.GetScreenSpacePosition().Y)
139 Возвращает ProcessInputEvent(NewInputState)
```

<a id="sym-537116"></a>

## FEOSOverlayInputProviderPreProcessor::HandleAnalogInputEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 144 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 144–147

```
146 Возвращает bIsExclusiveInput
```

<a id="sym-537117"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseMoveEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 149 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 149–152

```
151 Возвращает bIsExclusiveInput
```

<a id="sym-537118"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDoubleClickEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 154 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 154–157

```
156 Возвращает bIsExclusiveInput
```

<a id="sym-537119"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseWheelOrGestureEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 159 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 159–162

```
161 Возвращает bIsExclusiveInput
```

<a id="sym-537120"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMotionDetectedEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 164 · function

```
bool FEOSOverlayInputProviderPreProcessor::HandleMotionDetectedEvent(FSlateApplication & SlateApp,const FMotionEvent & MotionEvent)
```

AST · строки 164–167

```
166 Возвращает bIsExclusiveInput
```

<a id="sym-537121"></a>

## FEOSOverlayInputProviderPreProcessor::ProcessInputEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 169 · function

```
bool FEOSOverlayInputProviderPreProcessor::ProcessInputEvent(const FEOSInputState & NewInputState)
```

AST · строки 169–174

```
171 Вызывает HandleInput(NewInputState)
173 Возвращает bIsExclusiveInput
```

<a id="sym-537122"></a>

## FEOSOverlayInputProviderPreProcessor::GetCurrentInputState

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 176 · function

```
FEOSInputState & FEOSOverlayInputProviderPreProcessor::GetCurrentInputState(uint32_t GamepadIndex)
```

Границы Ctags · строки 176–186

```
178 Если (FEOSInputState* CurrentInputState = CurrentInputStates.Find(GamepadIndex))
180   Возвращает *CurrentInputState
182 Иначе
184   Возвращает CurrentInputStates.Add(GamepadIndex).WithGamepadIndex(GamepadIndex)
```

<a id="sym-537123"></a>

## FEOSOverlayInputProviderPreProcessor::HandleInput

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.cpp, строка 188 · function

```
void FEOSOverlayInputProviderPreProcessor::HandleInput(const FEOSInputState & NewInputState)
```

AST · строки 188–222

```
190 Если (bIsReportInputStateSupported)
192   Объявляет — FEOSInputState& CurrentInputState = GetCurrentInputState(NewInputState.GamepadIndex);
194   Объявляет — const bool bButtonEvent = ( CurrentInputState.bAcceptIsFaceButtonRight != NewInputState.bAcceptIsFaceButtonRight || CurrentInputState.ButtonDownFlags != NewInputState.ButtonDownFlags );
199   Объявляет — const bool bMouseEvent = ( CurrentInputState.bMouseButtonDown != NewInputState.bMouseButtonDown || CurrentInputState.MousePosX != NewInputState.MousePosX || CurrentInputState.MousePosY != NewInputState.MousePosY );
206   Если (bMouseEvent || bButtonEvent)
208     Записывает в CurrentInputState значение NewInputState
210     Объявляет — bool bIsReportInputStateSupportedInAnyPlatform = false;
211     Объявляет — TArray<IEOSPlatformHandlePtr> ActivePlatforms = IEOSSDKManager::Get()->GetActivePlatforms();
212     Перебор — for (const IEOSPlatformHandlePtr& ActivePlatform : ActivePlatforms)
214       Если (EOS_HUI UIHandle = EOS_Platform_GetUIInterface(*ActivePlatform))
216         Обновляет bIsReportInputStateSupportedInAnyPlatform операцией |= с EOS_UI_ReportInputState(UIHandle, &NewInputState) != EOS_EResult::EOS_NotImplemented
219     Записывает в bIsReportInputStateSupported значение bIsReportInputStateSupportedInAnyPlatform
```

<a id="sym-537124"></a>

## FEOSInputState::FEOSInputState

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 16 · function

```
FEOSInputState::FEOSInputState()
```

AST · строки 16–32

```
18 Записывает в ApiVersion значение 2
19 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_UI_REPORTINPUTSTATE_API_LATEST, 2)
20 Записывает в bAcceptIsFaceButtonRight значение FPlatformInput::GetGamepadAcceptKey() == EKeys::Gamepad_FaceButton_Right
21 Записывает в ButtonDownFlags значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_None
22 Записывает в bMouseButtonDown значение EOS_FALSE
23 Записывает в MousePosX значение 0
24 Записывает в MousePosY значение 0
25 Записывает в GamepadIndex значение 0
26 Записывает в LeftStickX значение 0.0f
27 Записывает в LeftStickY значение 0.0f
28 Записывает в RightStickX значение 0.0f
29 Записывает в RightStickY значение 0.0f
30 Записывает в LeftTrigger значение 0.0f
31 Записывает в RightTrigger значение 0.0f
```

<a id="sym-537125"></a>

## FEOSInputState::WithButtonDownFlags

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 34 · function

```
FEOSInputState & FEOSInputState::WithButtonDownFlags(const EOS_UI_EInputStateButtonFlags InButtonDownFlags)
```

Границы Ctags · строки 34–38

```
36 Записывает в ButtonDownFlags значение InButtonDownFlags
37 Возвращает *this
```

<a id="sym-537126"></a>

## FEOSInputState::WithMouseButtonDown

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 40 · function

```
FEOSInputState & FEOSInputState::WithMouseButtonDown(const bool InMouseButtonDown)
```

Границы Ctags · строки 40–44

```
42 Записывает в bMouseButtonDown значение InMouseButtonDown
43 Возвращает *this
```

<a id="sym-537127"></a>

## FEOSInputState::WithMousePosX

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 46 · function

```
FEOSInputState & FEOSInputState::WithMousePosX(const uint32_t InMousePosX)
```

Границы Ctags · строки 46–50

```
48 Записывает в MousePosX значение InMousePosX
49 Возвращает *this
```

<a id="sym-537128"></a>

## FEOSInputState::WithMousePosY

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 52 · function

```
FEOSInputState & FEOSInputState::WithMousePosY(const uint32_t InMousePosY)
```

Границы Ctags · строки 52–56

```
54 Записывает в MousePosY значение InMousePosY
55 Возвращает *this
```

<a id="sym-537129"></a>

## FEOSInputState::WithGamepadIndex

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 58 · function

```
FEOSInputState & FEOSInputState::WithGamepadIndex(const uint32_t InGamepadIndex)
```

Границы Ctags · строки 58–62

```
60 Записывает в GamepadIndex значение InGamepadIndex
61 Возвращает *this
```

<a id="sym-537130"></a>

## FEOSInputState::WithLeftStick

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 64 · function

```
FEOSInputState & FEOSInputState::WithLeftStick(const float X,const float Y)
```

Границы Ctags · строки 64–69

```
66 Записывает в LeftStickX значение X
67 Записывает в LeftStickY значение Y
68 Возвращает *this
```

<a id="sym-537131"></a>

## FEOSInputState::WithRightStick

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 71 · function

```
FEOSInputState & FEOSInputState::WithRightStick(const float X,const float Y)
```

Границы Ctags · строки 71–76

```
73 Записывает в RightStickX значение X
74 Записывает в RightStickY значение Y
75 Возвращает *this
```

<a id="sym-537132"></a>

## FEOSInputState::WithLeftTrigger

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 78 · function

```
FEOSInputState & FEOSInputState::WithLeftTrigger(const float InLeftTrigger)
```

Границы Ctags · строки 78–82

```
80 Записывает в LeftTrigger значение InLeftTrigger
81 Возвращает *this
```

<a id="sym-537133"></a>

## FEOSInputState::WithRightTrigger

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 84 · function

```
FEOSInputState & FEOSInputState::WithRightTrigger(const float InRightTrigger)
```

Границы Ctags · строки 84–88

```
86 Записывает в RightTrigger значение InRightTrigger
87 Возвращает *this
```

<a id="sym-537134"></a>

## FEOSOverlayInputProviderPreProcessor::Initialize

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 96 · prototype

```
void FEOSOverlayInputProviderPreProcessor::Initialize()
```

[Разбор связанной реализации](symbols-0538.md#sym-537107)

<a id="sym-537135"></a>

## FEOSOverlayInputProviderPreProcessor::Tick

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 98 · prototype

```
void FEOSOverlayInputProviderPreProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-0538.md#sym-537111)

<a id="sym-537136"></a>

## FEOSOverlayInputProviderPreProcessor::HandleKeyDownEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 99 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537112)

<a id="sym-537137"></a>

## FEOSOverlayInputProviderPreProcessor::HandleKeyUpEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 100 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537113)

<a id="sym-537138"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDownEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 101 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537114)

<a id="sym-537139"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseButtonUpEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 102 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537115)

<a id="sym-537140"></a>

## FEOSOverlayInputProviderPreProcessor::HandleAnalogInputEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 104 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537116)

<a id="sym-537141"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseMoveEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 105 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537117)

<a id="sym-537142"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDoubleClickEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 106 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537118)

<a id="sym-537143"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMouseWheelOrGestureEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 107 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537119)

<a id="sym-537144"></a>

## FEOSOverlayInputProviderPreProcessor::HandleMotionDetectedEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 108 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::HandleMotionDetectedEvent(FSlateApplication & SlateApp,const FMotionEvent & MotionEvent)
```

[Разбор связанной реализации](symbols-0538.md#sym-537120)

<a id="sym-537145"></a>

## FEOSOverlayInputProviderPreProcessor::OnPlatformCreated

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 111 · prototype

```
void FEOSOverlayInputProviderPreProcessor::OnPlatformCreated(const IEOSPlatformHandlePtr & PlatformHandlePtr)
```

[Разбор связанной реализации](symbols-0538.md#sym-537108)

<a id="sym-537146"></a>

## FEOSOverlayInputProviderPreProcessor::OnPreReleasePlatform

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 112 · prototype

```
void FEOSOverlayInputProviderPreProcessor::OnPreReleasePlatform(const EOS_HPlatform & PlatformHandle)
```

[Разбор связанной реализации](symbols-0538.md#sym-537110)

<a id="sym-537147"></a>

## FEOSOverlayInputProviderPreProcessor::HandleInput

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 114 · prototype

```
void FEOSOverlayInputProviderPreProcessor::HandleInput(const FEOSInputState & NewInputState)
```

[Разбор связанной реализации](symbols-0538.md#sym-537123)

<a id="sym-537148"></a>

## FEOSOverlayInputProviderPreProcessor::ProcessInputEvent

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 115 · prototype

```
bool FEOSOverlayInputProviderPreProcessor::ProcessInputEvent(const FEOSInputState & NewInputState)
```

[Разбор связанной реализации](symbols-0538.md#sym-537121)

<a id="sym-537149"></a>

## FEOSOverlayInputProviderPreProcessor::GetCurrentInputState

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 116 · prototype

```
FEOSInputState & FEOSOverlayInputProviderPreProcessor::GetCurrentInputState(uint32_t GamepadIndex)
```

[Разбор связанной реализации](symbols-0538.md#sym-537122)

<a id="sym-537150"></a>

## FEOSOverlayInputProviderPreProcessor::GetUEKeyToEOSKeyMap

Plugins/Online/EOSOverlayInputProvider/Source/EOSOverlayInputProvider/Private/EOSOverlayInputProviderPreProcessor.h, строка 117 · prototype

```
const TMap<FKey,EOS_UI_EInputStateButtonFlags> & FEOSOverlayInputProviderPreProcessor::GetUEKeyToEOSKeyMap()
```

[Разбор связанной реализации](symbols-0538.md#sym-537105)

<a id="sym-537151"></a>

## FAndroidEOSSDKManager::FAndroidEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.cpp, строка 12 · function

```
FAndroidEOSSDKManager::FAndroidEOSSDKManager()
```

AST · строки 12–16

```
14 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FAndroidEOSSDKManager::OnApplicationStatusChanged, EOS_EApplicationStatus::EOS_AS_Foreground)
15 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FAndroidEOSSDKManager::OnApplicationStatusChanged, EOS_EApplicationStatus::EOS_AS_BackgroundSuspended)
```

<a id="sym-537152"></a>

## FAndroidEOSSDKManager::~FAndroidEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.cpp, строка 18 · function

```
FAndroidEOSSDKManager::~FAndroidEOSSDKManager()
```

AST · строки 18–22

```
20 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
21 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
```

<a id="sym-537153"></a>

## FAndroidEOSSDKManager::EOSInitialize

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.cpp, строка 24 · function

```
EOS_EResult FAndroidEOSSDKManager::EOSInitialize(EOS_InitializeOptions & Options)
```

AST · строки 24–36

```
26 Объявляет — EOS_Android_InitializeOptions SystemInitializeOptions = { 0 };
27 Записывает в SystemInitializeOptions.ApiVersion значение 2
28 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ANDROID_INITIALIZEOPTIONS_API_LATEST, 2)
29 Записывает в SystemInitializeOptions.Reserved значение nullptr
30 Записывает в SystemInitializeOptions.OptionalInternalDirectory значение nullptr
31 Записывает в SystemInitializeOptions.OptionalExternalDirectory значение nullptr
33 Записывает в Options.SystemInitializeOptions значение &SystemInitializeOptions
35 Возвращает FEOSSDKManager::EOSInitialize(Options)
```

<a id="sym-537154"></a>

## FAndroidEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.cpp, строка 38 · function

```
FString FAndroidEOSSDKManager::GetCacheDirBase() const
```

AST · строки 38–42

```
40 Объявляет — FString BaseCacheDirBase = FEOSSDKManager::GetCacheDirBase();
41 Возвращает IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*BaseCacheDirBase)
```

<a id="sym-537155"></a>

## FAndroidEOSSDKManager::FAndroidEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.h, строка 12 · prototype

```
FAndroidEOSSDKManager::FAndroidEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537151)

<a id="sym-537156"></a>

## FAndroidEOSSDKManager::~FAndroidEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.h, строка 13 · prototype

```
FAndroidEOSSDKManager::~FAndroidEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537152)

<a id="sym-537157"></a>

## FAndroidEOSSDKManager::EOSInitialize

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.h, строка 15 · prototype

```
EOS_EResult FAndroidEOSSDKManager::EOSInitialize(EOS_InitializeOptions & Options)
```

[Разбор связанной реализации](symbols-0538.md#sym-537153)

<a id="sym-537158"></a>

## FAndroidEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/Android/AndroidEOSSDKManager.h, строка 16 · prototype

```
FString FAndroidEOSSDKManager::GetCacheDirBase() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537154)

<a id="sym-537159"></a>

## __anon7f9cab430111::EosMalloc

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 52 · function

```
void * EOS_MEMORY_CALL __anon7f9cab430111::EosMalloc(size_t Bytes,size_t Alignment)
```

AST · строки 52–61

```
54 Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
56 Ветка препроцессора — #if !EOS_TRACE_MALLOC
57   Вызывает CALLSTACK_TRACE_LIMIT_CALLSTACKRESOLVE_SCOPE()
60 Возвращает FMemory::Malloc(Bytes, Alignment)
```

<a id="sym-537160"></a>

## __anon7f9cab430111::EosRealloc

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 63 · function

```
void * EOS_MEMORY_CALL __anon7f9cab430111::EosRealloc(void * Ptr,size_t Bytes,size_t Alignment)
```

AST · строки 63–72

```
65 Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
67 Ветка препроцессора — #if !EOS_TRACE_MALLOC
68   Вызывает CALLSTACK_TRACE_LIMIT_CALLSTACKRESOLVE_SCOPE()
71 Возвращает FMemory::Realloc(Ptr, Bytes, Alignment)
```

<a id="sym-537161"></a>

## __anon7f9cab430111::EosFree

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 74 · function

```
void EOS_MEMORY_CALL __anon7f9cab430111::EosFree(void * Ptr)
```

AST · строки 74–83

```
76 Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
78 Ветка препроцессора — #if !EOS_TRACE_MALLOC
79   Вызывает CALLSTACK_TRACE_LIMIT_CALLSTACKRESOLVE_SCOPE()
82 Вызывает FMemory::Free(Ptr)
```

<a id="sym-537162"></a>

## __anon7f9cab430111::EOSLogMessageReceived

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 86 · function

```
void EOS_CALL __anon7f9cab430111::EOSLogMessageReceived(const EOS_LogMessage * Message)
```

AST · строки 86–130

```
88 Объявляет — FString MessageStr(UTF8_TO_TCHAR(Message->Message));
89 Вызывает MessageStr.TrimStartAndEndInline()
90 Объявляет — FString CategoryStr(UTF8_TO_TCHAR(Message->Category));
91 Вызывает CategoryStr.TrimStartAndEndInline()
93 Объявляет — EOS_ELogLevel EOSLogLevel = Message->Level;
95 Если (FEOSSharedModule* Module = FEOSSharedModule::Get())
97   Объявляет — auto MessageProjection = [&MessageStr](const FString& Elem) { return MessageStr.Contains(Elem); };
98   Объявляет — auto CategoryProjection = [&CategoryStr](const FString& Elem) { return CategoryStr.Contains(Elem); };
100   Если (EOSLogLevel < EOS_ELogLevel::EOS_LOG_VeryVerbose && (Algo::AnyOf(Module->GetSuppressedLogStrings_VeryVerbose(), MessageProjection) || Algo::AnyOf(Module->GetSuppressedLogCategories_VeryVerbose(), CategoryProjection)))
104     Записывает в EOSLogLevel значение EOS_ELogLevel::EOS_LOG_VeryVerbose
107   Если (EOSLogLevel < EOS_ELogLevel::EOS_LOG_Info && (Algo::AnyOf(Module->GetSuppressedLogStrings_Log(), MessageProjection) || Algo::AnyOf(Module->GetSuppressedLogCategories_Log(), CategoryProjection)))
111     Записывает в EOSLogLevel значение EOS_ELogLevel::EOS_LOG_Info
115 Операция — #define EOSLOG(Level) UE_LOGF(LogEOSSDK, Level, "%ls: %ls", *CategoryStr, *MessageStr)
116 Выбор ветви — switch (EOSLogLevel)
118   Ветка EOS_ELogLevel::EOS_LOG_Fatal
118     Вызывает EOSLOG(Fatal)
118     Выходит из ближайшего цикла или switch — break;
119   Ветка EOS_ELogLevel::EOS_LOG_Error
119     Вызывает EOSLOG(Error)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка EOS_ELogLevel::EOS_LOG_Warning
120     Вызывает EOSLOG(Warning)
120     Выходит из ближайшего цикла или switch — break;
121   Ветка EOS_ELogLevel::EOS_LOG_Info
121     Вызывает EOSLOG(Log)
121     Выходит из ближайшего цикла или switch — break;
122   Ветка EOS_ELogLevel::EOS_LOG_Verbose
122     Вызывает EOSLOG(Verbose)
122     Выходит из ближайшего цикла или switch — break;
123   Ветка EOS_ELogLevel::EOS_LOG_VeryVerbose
123     Вызывает EOSLOG(VeryVerbose)
123     Выходит из ближайшего цикла или switch — break;
124   Ветка EOS_ELogLevel::EOS_LOG_Off
125   Ветка default
127     Выходит из ближайшего цикла или switch — break;
129 Операция — #undef EOSLOG
```

<a id="sym-537163"></a>

## __anon7f9cab430111::EOSLogMessageReceived::__anon7f9cab430202

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 97 · function

```
__anon7f9cab430111::EOSLogMessageReceived::__anon7f9cab430202(const FString& Elem)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [&MessageStr]
97 Возвращает MessageStr.Contains(Elem)
```

<a id="sym-537164"></a>

## __anon7f9cab430111::EOSLogMessageReceived::__anon7f9cab430302

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 98 · function

```
__anon7f9cab430111::EOSLogMessageReceived::__anon7f9cab430302(const FString& Elem)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [&CategoryStr]
98 Возвращает CategoryStr.Contains(Elem)
```

<a id="sym-537165"></a>

## __anon7f9cab430111::ConvertLogLevel

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 132 · function

```
EOS_ELogLevel __anon7f9cab430111::ConvertLogLevel(ELogVerbosity::Type UELogLevel)
```

AST · строки 132–146

```
134 Выбор ветви — switch (UELogLevel)
136   Ветка ELogVerbosity::NoLogging
136     Возвращает EOS_ELogLevel::EOS_LOG_Off
137   Ветка ELogVerbosity::Fatal
137     Возвращает EOS_ELogLevel::EOS_LOG_Fatal
138   Ветка ELogVerbosity::Error
138     Возвращает EOS_ELogLevel::EOS_LOG_Error
139   Ветка ELogVerbosity::Warning
139     Возвращает EOS_ELogLevel::EOS_LOG_Warning
140   Ветка default
141   Ветка ELogVerbosity::Display
142   Ветка ELogVerbosity::Log
142     Возвращает EOS_ELogLevel::EOS_LOG_Info
143   Ветка ELogVerbosity::Verbose
143     Возвращает EOS_ELogLevel::EOS_LOG_Verbose
144   Ветка ELogVerbosity::VeryVerbose
144     Возвращает EOS_ELogLevel::EOS_LOG_VeryVerbose
```

<a id="sym-537166"></a>

## FEOSSDKManager::LoadSDKHandle

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 151 · function

```
void FEOSSDKManager::LoadSDKHandle()
```

AST с фрагментами · строки 151–212

```
153 Вызывает check(SDKHandle == nullptr)
155 Объявляет — auto AttemptLoadDll = [](const FString& BinaryPath) -> void* { UE_LOGF(LogEOSShared, Verbose, "Attempting to load \"%ls\"", *BinaryPath); void* Result = FPlatformProcess::GetDllHandle(*BinaryPath); UE_CLOGF(Result, LogEOSShared, Log, "Loaded \"%ls\"", *BinaryPath); UE_CLOGF(!Result, LogEOSShared, Verbose, "Failed to load \"%ls\"", *BinaryPath); return Result; };
164 Ветка препроцессора — #if !UE_BUILD_SHIPPING
165   Объявляет — FString CommandLineBinary;
166   Если (FParse::Value(FCommandLine::Get(), TEXT("eossdkbinary="), CommandLineBinary))
168     Записывает в SDKHandle значение AttemptLoadDll(CommandLineBinary)
170   Фрагмент с неоднозначным синтаксисом — else
173 Объявляет — const FString RuntimeLibraryName = OnRequestRuntimeLibraryName.IsBound() ? OnRequestRuntimeLibraryName.Execute() : TEXT(EOSSDK_RUNTIME_LIBRARY_NAME);
177 Объявляет — const FString ProjectBinaryPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory(), *RuntimeLibraryName));
178 Если (FPaths::FileExists(ProjectBinaryPath))
180   Записывает в SDKHandle значение AttemptLoadDll(ProjectBinaryPath)
183 Если (!SDKHandle)
185   Объявляет — const FString EngineBinaryPath = FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory(), *RuntimeLibraryName));
186   Если (FPaths::FileExists(EngineBinaryPath))
188     Записывает в SDKHandle значение AttemptLoadDll(EngineBinaryPath)
192 Если (!SDKHandle)
194   Записывает в SDKHandle значение AttemptLoadDll(RuntimeLibraryName)
198 Если (!SDKHandle)
200   Объявляет — bool bDllLoadFailureIsFatal = false;
201   Вызывает GConfig->GetBool(TEXT("EOSSDK"), TEXT("bDllLoadFailureIsFatal"), bDllLoadFailureIsFatal, GEngineIni)
202   Если (bDllLoadFailureIsFatal)
204     Вызывает FPlatformMisc::MessageBoxExt( EAppMsgType::Ok, *NSLOCTEXT("EOSShared", "DllLoadFail", "Failed to load EOSSDK. Please verify your installation. Exiting...").ToString(), TEXT("Error") )
209     Вызывает UE_LOGF(LogEOSShared, Fatal, "%s Failed to load EOSSDK binary", __FUNCTION__)
```

<a id="sym-537167"></a>

## FEOSSDKManager::LoadSDKHandle::__anon7f9cab430402

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 156 · function

```
void * FEOSSDKManager::LoadSDKHandle::__anon7f9cab430402(const FString& BinaryPath)
```

Лямбда AST · строки 156–162

```
155 Захват лямбды — []
157 Вызывает UE_LOGF(LogEOSShared, Verbose, "Attempting to load \"%ls\"", *BinaryPath)
158 Объявляет — void* Result = FPlatformProcess::GetDllHandle(*BinaryPath);
159 Вызывает UE_CLOGF(Result, LogEOSShared, Log, "Loaded \"%ls\"", *BinaryPath)
160 Вызывает UE_CLOGF(!Result, LogEOSShared, Verbose, "Failed to load \"%ls\"", *BinaryPath)
161 Возвращает Result
```

<a id="sym-537168"></a>

## FEOSSDKManager::FEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 215 · function

```
FEOSSDKManager::FEOSSDKManager()
```

AST · строки 215–217

```
216 Пустое тело функции.
```

<a id="sym-537169"></a>

## FEOSSDKManager::~FEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 219 · function

```
FEOSSDKManager::~FEOSSDKManager()
```

AST · строки 219–227

```
221 Ветка препроцессора — #if EOSSDK_RUNTIME_LOAD_REQUIRED
222   Если (SDKHandle != nullptr)
224     Вызывает FPlatformProcess::FreeDllHandle(SDKHandle)
```

<a id="sym-537170"></a>

## FEOSSDKManager::Initialize

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 229 · function

```
EOS_EResult FEOSSDKManager::Initialize()
```

AST · строки 229–323

```
231 Если (FForkProcessHelper::IsForkRequested() && !FForkProcessHelper::IsForkedChildProcess())
233   Вызывает UE_LOGF(LogEOSShared, Error, "%s Initialize failed, pre-fork", __FUNCTION__)
234   Возвращает EOS_EResult::EOS_InvalidState
237 Ветка препроцессора — #if EOSSDK_RUNTIME_LOAD_REQUIRED
238   Если (SDKHandle == nullptr)
240     Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
241     Вызывает LoadSDKHandle()
243   Если (SDKHandle == nullptr)
245     Вызывает UE_LOGF(LogEOSShared, Log, "%s failed, SDKHandle=nullptr", __FUNCTION__)
246     Возвращает EOS_EResult::EOS_InvalidState
250 Если (IsInitialized())
252   Возвращает EOS_EResult::EOS_Success
254 Иначе
256   Вызывает UE_LOGF(LogEOSShared, Log, "%s Initializing EOSSDK Version:%ls", __FUNCTION__, UTF8_TO_TCHAR(EOS_GetVersion()))
258   Объявляет — FString ProductName = GetProductName();
259   Объявляет — constexpr FAsciiSet ValidProductNameChars("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._ !?&()+-:");
260   Если (!FAsciiSet::HasOnly(*ProductName, ValidProductNameChars))
262     Вызывает UE_LOGF(LogEOSShared, Warning, "ProductName=%ls contains invalid characters, please set a valid one", *ProductName)
264     Цикл с условием — while (TCHAR* BadChar = const_cast<TCHAR*>(FAsciiSet::Skip(*ProductName, ValidProductNameChars)))
266       Если (*BadChar == TCHAR('\0'))
268         Выходит из ближайшего цикла или switch — break;
270       Записывает в *BadChar значение TCHAR(' ')
273   Объявляет — const FTCHARToUTF8 ProductNameUtf8(*ProductName);
274   Объявляет — const FTCHARToUTF8 ProductVersion(*GetProductVersion());
276   Объявляет — EOS_InitializeOptions InitializeOptions = {};
277   Записывает в InitializeOptions.ApiVersion значение 4
278   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_INITIALIZE_API_LATEST, 5)
279   Записывает в InitializeOptions.AllocateMemoryFunction значение &EosMalloc
280   Записывает в InitializeOptions.ReallocateMemoryFunction значение &EosRealloc
281   Записывает в InitializeOptions.ReleaseMemoryFunction значение &EosFree
282   Записывает в InitializeOptions.ProductName значение ProductNameUtf8.Get()
283   Записывает в InitializeOptions.ProductVersion значение ProductVersion.Length() > 0 ? ProductVersion.Get() : nullptr
284   Записывает в InitializeOptions.Reserved значение nullptr
285   Записывает в InitializeOptions.SystemInitializeOptions значение nullptr
286   Записывает в InitializeOptions.OverrideThreadAffinity значение nullptr
288   Объявляет — EOS_EResult EosResult = EOSInitialize(InitializeOptions);
290   Если (EosResult == EOS_EResult::EOS_Success)
292     Записывает в bInitialized значение true
294     Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FEOSSDKManager::OnConfigSectionsChanged)
295     Вызывает LoadConfig()
297     Ветка препроцессора — #if !NO_LOGGING
298       Вызывает FCoreDelegates::OnLogVerbosityChanged.AddRaw(this, &FEOSSDKManager::OnLogVerbosityChanged)
300       Записывает в EosResult значение EOS_Logging_SetCallback(&EOSLogMessageReceived)
301       Если (EosResult != EOS_EResult::EOS_Success)
303         Вызывает UE_LOGF(LogEOSShared, Warning, "%s EOS_Logging_SetCallback failed error:%ls", __FUNCTION__, *LexToString(EosResult))
306       Записывает в EosResult значение EOS_Logging_SetLogLevel(EOS_ELogCategory::EOS_LC_ALL_CATEGORIES, ConvertLogLevel(LogEOSSDK.GetVerbosity()))
307       Если (EosResult != EOS_EResult::EOS_Success)
309         Вызывает UE_LOGF(LogEOSShared, Warning, "%s EOS_Logging_SetLogLevel failed Verbosity=%ls error=[%ls]", __FUNCTION__, ToString(LogEOSSDK.GetVerbosity()), *LexToString(EosResult))
313     Вызывает FCoreDelegates::OnNetworkConnectionStatusChanged.AddRaw(this, &FEOSSDKManager::OnNetworkConnectionStatusChanged)
315   Иначе
317     Вызывает UE_LOGF(LogEOSShared, Warning, "%s EOS_Initialize failed error:%ls", __FUNCTION__, *LexToString(EosResult))
320   Вызывает OnPostInitializeSDK.Broadcast(EosResult)
321   Возвращает EosResult
```

<a id="sym-537171"></a>

## FEOSSDKManager::GetPlatformConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 325 · function

```
const FEOSSDKPlatformConfig * FEOSSDKManager::GetPlatformConfig(const FString & PlatformConfigName,bool bLoadIfMissing)
```

AST · строки 325–431

```
327 Если (PlatformConfigName.IsEmpty())
329   Вызывает UE_LOGF(LogEOSShared, Warning, "%s PlatformConfigName empty", __FUNCTION__)
330   Возвращает nullptr
333 Объявляет — FEOSSDKPlatformConfig* PlatformConfig = PlatformConfigs.Find(PlatformConfigName);
334 Если (PlatformConfig || !bLoadIfMissing)
336   Возвращает PlatformConfig
339 Объявляет — const FString SectionName(TEXT("EOSSDK.Platform.") + PlatformConfigName);
340 Если (!GConfig->DoesSectionExist(*SectionName, GEngineIni))
342   Вызывает UE_LOGF(LogEOSShared, Warning, "%s PlatformConfigName \"%ls\" not found", __FUNCTION__, *PlatformConfigName)
343   Возвращает nullptr
346 Записывает в PlatformConfig значение &PlatformConfigs.Emplace(PlatformConfigName)
348 Записывает в PlatformConfig->Name значение PlatformConfigName
349 Вызывает GConfig->GetString(*SectionName, TEXT("ProductId"), PlatformConfig->ProductId, GEngineIni)
350 Вызывает GConfig->GetString(*SectionName, TEXT("SandboxId"), PlatformConfig->SandboxId, GEngineIni)
351 Вызывает GConfig->GetString(*SectionName, TEXT("ClientId"), PlatformConfig->ClientId, GEngineIni)
352 Вызывает GConfig->GetString(*SectionName, TEXT("ClientSecret"), PlatformConfig->ClientSecret, GEngineIni)
353 Если (GConfig->GetString(*SectionName, TEXT("EncryptionKey"), PlatformConfig->EncryptionKey, GEngineIni))
357   Вызывает UE_LOGF(LogEOSShared, Warning, "%s Config section \"EOSSDK.Platform.%ls\" contains deprecated key EncryptionKey, please migrate to ClientEncryptionKey.", __FUNCTION__, *PlatformConfigName)
359 Вызывает GConfig->GetString(*SectionName, TEXT("ClientEncryptionKey"), PlatformConfig->EncryptionKey, GEngineIni)
360 Вызывает GConfig->GetString(*SectionName, TEXT("RelyingPartyURI"), PlatformConfig->RelyingPartyURI, GEngineIni)
361 Вызывает GConfig->GetString(*SectionName, TEXT("OverrideCountryCode"), PlatformConfig->OverrideCountryCode, GEngineIni)
362 Вызывает GConfig->GetString(*SectionName, TEXT("OverrideLocaleCode"), PlatformConfig->OverrideLocaleCode, GEngineIni)
363 Вызывает GConfig->GetString(*SectionName, TEXT("DeploymentId"), PlatformConfig->DeploymentId, GEngineIni)
365 Если (GConfig->GetString(*SectionName, TEXT("CacheBaseSubdirectory"), PlatformConfig->CacheDirectory, GEngineIni))
367   Объявляет — const FString CacheDirBase = GetCacheDirBase();
368   Записывает в PlatformConfig->CacheDirectory значение CacheDirBase.IsEmpty() ? FString() : CacheDirBase / PlatformConfig->CacheDirectory
370 Вызывает GConfig->GetString(*SectionName, TEXT("CacheDirectory"), PlatformConfig->CacheDirectory, GEngineIni)
372 Объявляет — bool bCheckRuntimeType = false;
373 Вызывает GConfig->GetBool(*SectionName, TEXT("bCheckRuntimeType"), bCheckRuntimeType, GEngineIni)
374 Если (bCheckRuntimeType)
376   Записывает в PlatformConfig->bIsServer значение IsRunningDedicatedServer()
377   Записывает в PlatformConfig->bLoadingInEditor значение !IsRunningGame() && !IsRunningDedicatedServer()
379   Если (PlatformConfig->bIsServer || PlatformConfig->bLoadingInEditor)
382     Записывает в PlatformConfig->bDisableOverlay значение true
383     Записывает в PlatformConfig->bDisableSocialOverlay значение true
385   Иначе
388     Записывает в PlatformConfig->bWindowsEnableOverlayD3D9 значение true
389     Записывает в PlatformConfig->bWindowsEnableOverlayD3D10 значение true
390     Записывает в PlatformConfig->bWindowsEnableOverlayOpenGL значение true
394 Вызывает GConfig->GetBool(*SectionName, TEXT("bIsServer"), PlatformConfig->bIsServer, GEngineIni)
395 Вызывает GConfig->GetBool(*SectionName, TEXT("bLoadingInEditor"), PlatformConfig->bLoadingInEditor, GEngineIni)
396 Вызывает GConfig->GetBool(*SectionName, TEXT("bDisableOverlay"), PlatformConfig->bDisableOverlay, GEngineIni)
397 Вызывает GConfig->GetBool(*SectionName, TEXT("bDisableSocialOverlay"), PlatformConfig->bDisableSocialOverlay, GEngineIni)
398 Вызывает GConfig->GetBool(*SectionName, TEXT("bWindowsEnableOverlayD3D9"), PlatformConfig->bWindowsEnableOverlayD3D9, GEngineIni)
399 Вызывает GConfig->GetBool(*SectionName, TEXT("bWindowsEnableOverlayD3D10"), PlatformConfig->bWindowsEnableOverlayD3D10, GEngineIni)
400 Вызывает GConfig->GetBool(*SectionName, TEXT("bWindowsEnableOverlayOpenGL"), PlatformConfig->bWindowsEnableOverlayOpenGL, GEngineIni)
401 Вызывает GConfig->GetBool(*SectionName, TEXT("bEnableRTC"), PlatformConfig->bEnableRTC, GEngineIni)
402 Вызывает GConfig->GetInt(*SectionName, TEXT("TickBudgetInMilliseconds"), PlatformConfig->TickBudgetInMilliseconds, GEngineIni)
403 Вызывает GConfig->GetArray(*SectionName, TEXT("OptionalConfig"), PlatformConfig->OptionalConfig, GEngineIni)
407 Объявляет — FString SandboxIdOverride;
409 Объявляет — bool bHasSandboxIdOverride = FParse::Value(FCommandLine::Get(), TEXT("EpicSandboxId="), SandboxIdOverride);
411 Обновляет bHasSandboxIdOverride операцией |= с FParse::Value(FCommandLine::Get(), TEXT("EpicSandboxIdOverride="), SandboxIdOverride)
413 Если (bHasSandboxIdOverride)
415   Записывает в PlatformConfig->SandboxId значение SandboxIdOverride
418 Объявляет — FString DeploymentIdOverride;
420 Объявляет — bool bHasDeploymentIdOverride = FParse::Value(FCommandLine::Get(), TEXT("EpicDeploymentId="), DeploymentIdOverride);
422 Обновляет bHasDeploymentIdOverride операцией |= с FParse::Value(FCommandLine::Get(), TEXT("EpicDeploymentIdOverride="), DeploymentIdOverride)
424 Если (bHasDeploymentIdOverride)
426   Записывает в PlatformConfig->DeploymentId значение DeploymentIdOverride
429 Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Loaded platform config: %ls", __FUNCTION__, *PlatformConfigName)
430 Возвращает PlatformConfig
```

<a id="sym-537172"></a>

## FEOSSDKManager::AddPlatformConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 433 · function

```
bool FEOSSDKManager::AddPlatformConfig(const FEOSSDKPlatformConfig & PlatformConfig,bool bOverwriteExistingConfig)
```

AST · строки 433–450

```
435 Если (PlatformConfig.Name.IsEmpty())
437   Вызывает UE_LOGF(LogEOSShared, Warning, "%s Platform name can't be empty", __FUNCTION__)
438   Возвращает false
441 Если (PlatformConfigs.Find(PlatformConfig.Name) && !bOverwriteExistingConfig)
443   Вызывает UE_LOGF(LogEOSShared, Warning, "%s Platform config already exists: %ls", __FUNCTION__, *PlatformConfig.Name)
444   Возвращает false
447 Вызывает PlatformConfigs.Emplace(PlatformConfig.Name, PlatformConfig)
448 Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Added platform config: %ls", __FUNCTION__, *PlatformConfig.Name)
449 Возвращает true
```

<a id="sym-537173"></a>

## FEOSSDKManager::GetDefaultPlatformConfigName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 452 · function

```
const FString & FEOSSDKManager::GetDefaultPlatformConfigName()
```

Границы Ctags · строки 452–464

```
454 Если (DefaultPlatformConfigName.IsEmpty())
456   Объявляет — FString PlatformConfigName;
457   Если (GConfig->GetString(TEXT("EOSSDK"), TEXT("DefaultPlatformConfigName"), PlatformConfigName, GEngineIni))
459     Вызывает SetDefaultPlatformConfigName(PlatformConfigName)
463 Возвращает DefaultPlatformConfigName
```

<a id="sym-537174"></a>

## FEOSSDKManager::SetDefaultPlatformConfigName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 466 · function

```
void FEOSSDKManager::SetDefaultPlatformConfigName(const FString & PlatformConfigName)
```

AST · строки 466–474

```
468 Если (DefaultPlatformConfigName != PlatformConfigName)
470   Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Default platform name changed: New=%ls Old=%ls", __FUNCTION__, *PlatformConfigName, *DefaultPlatformConfigName)
471   Вызывает OnDefaultPlatformConfigNameChanged.Broadcast(PlatformConfigName, DefaultPlatformConfigName)
472   Записывает в DefaultPlatformConfigName значение PlatformConfigName
```

<a id="sym-537175"></a>

## FEOSSDKManager::CreateIntegratedPlatformOptionsContainer

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 476 · function

```
EOS_HIntegratedPlatformOptionsContainer FEOSSDKManager::CreateIntegratedPlatformOptionsContainer()
```

AST · строки 476–491

```
478 Объявляет — EOS_HIntegratedPlatformOptionsContainer Result;
480 Объявляет — EOS_IntegratedPlatform_CreateIntegratedPlatformOptionsContainerOptions Options = { };
481 Записывает в Options.ApiVersion значение 1
482 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_INTEGRATEDPLATFORM_CREATEINTEGRATEDPLATFORMOPTIONSCONTAINER_API_LATEST, 1)
484 Объявляет — EOS_EResult CreationResult = EOS_IntegratedPlatform_CreateIntegratedPlatformOptionsContainer(&Options, &Result);
485 Если (CreationResult != EOS_EResult::EOS_Success)
487   Вызывает UE_LOGF(LogEOSShared, Warning, "%s EOS_IntegratedPlatform_CreateIntegratedPlatformOptionsContainer Result=[%ls]", __FUNCTION__, *LexToString(CreationResult))
490 Возвращает Result
```

<a id="sym-537176"></a>

## FEOSSDKManager::GetIntegratedPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 493 · function

```
const void * FEOSSDKManager::GetIntegratedPlatformOptions()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 493–496

```
495 Возвращает nullptr
```

<a id="sym-537177"></a>

## FEOSSDKManager::GetIntegratedPlatformType

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 498 · function

```
EOS_IntegratedPlatformType FEOSSDKManager::GetIntegratedPlatformType()
```

AST · строки 498–501

```
500 Возвращает EOS_IPT_Unknown
```

<a id="sym-537178"></a>

## FEOSSDKManager::ApplyIntegratedPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 503 · function

```
void FEOSSDKManager::ApplyIntegratedPlatformOptions(EOS_HIntegratedPlatformOptionsContainer & Container)
```

AST · строки 503–542

```
505 Если (IsRunningCommandlet())
507   Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Method not supported when running Commandlet", __FUNCTION__)
508   Записывает в Container значение nullptr
509   Завершает вызов без значения
512 Если (bEnablePlatformIntegration)
514   Записывает в Container значение CreateIntegratedPlatformOptionsContainer()
516   Если (Container != nullptr)
519     Объявляет — EOS_IntegratedPlatform_Options PlatformOptions = {};
520     Записывает в PlatformOptions.ApiVersion значение 1
521     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_INTEGRATEDPLATFORM_OPTIONS_API_LATEST, 1)
522     Записывает в PlatformOptions.Type значение GetIntegratedPlatformType()
523     Записывает в PlatformOptions.Flags значение IntegratedPlatformManagementFlags
524     Записывает в PlatformOptions.InitOptions значение GetIntegratedPlatformOptions()
526     Объявляет — EOS_IntegratedPlatformOptionsContainer_AddOptions AddOptions = {};
527     Записывает в AddOptions.ApiVersion значение 1
528     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_INTEGRATEDPLATFORMOPTIONSCONTAINER_ADD_API_LATEST, 1)
529     Записывает в AddOptions.Options значение &PlatformOptions
531     Объявляет — EOS_EResult Result = EOS_IntegratedPlatformOptionsContainer_Add(Container, &AddOptions);
532     Если (Result != EOS_EResult::EOS_Success)
534       Вызывает UE_LOGF(LogEOSShared, Warning, "%s EOS_IntegratedPlatformOptionsContainer_Add Result=[%ls]", __FUNCTION__, *LexToString(Result))
538 Иначе
540   Записывает в Container значение nullptr
```

<a id="sym-537179"></a>

## FEOSSDKManager::ApplySystemSpecificOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 544 · function

```
void FEOSSDKManager::ApplySystemSpecificOptions(const void * & SystemSpecificOptions)
```

Выполняет присваивание SystemSpecificOptions из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в SystemSpecificOptions значение nullptr
```

<a id="sym-537180"></a>

## FEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 549 · function

```
IEOSPlatformHandlePtr FEOSSDKManager::CreatePlatform(const FString & PlatformConfigName,FName InstanceName)
```

AST · строки 549–652

```
551 Если (PlatformConfigName.IsEmpty())
553   Вызывает UE_LOGF(LogEOSShared, Warning, "%s Platform name can't be empty", __FUNCTION__)
554   Возвращает IEOSPlatformHandlePtr()
557 Объявляет — const FEOSSDKPlatformConfig* const PlatformConfig = GetPlatformConfig(PlatformConfigName, true);
558 Если (!PlatformConfig)
560   Возвращает IEOSPlatformHandlePtr()
563 Если (PlatformConfig->ProductId.IsEmpty() || PlatformConfig->SandboxId.IsEmpty() || PlatformConfig->DeploymentId.IsEmpty() || PlatformConfig->ClientId.IsEmpty() || PlatformConfig->ClientSecret.IsEmpty())
569   Вызывает UE_LOGF(LogEOSShared, Warning, "%s Platform config missing required options", __FUNCTION__)
570   Возвращает IEOSPlatformHandlePtr()
573 Объявляет — TMap<FName, IEOSPlatformHandleWeakPtr>* PlatformMap = PlatformHandles.Find(PlatformConfigName);
574 Если (PlatformMap)
576   Объявляет — IEOSPlatformHandleWeakPtr* WeakPlatformHandle = PlatformMap->Find(InstanceName);
577   Если (WeakPlatformHandle)
579     Если (IEOSPlatformHandlePtr Pinned = WeakPlatformHandle->Pin())
581       Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Found existing platform handle: PlatformConfigName=%ls InstanceName=%ls", __FUNCTION__, *PlatformConfigName, *InstanceName.ToString())
582       Возвращает Pinned
585     Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Removing stale platform handle pointer: PlatformConfigName=%ls InstanceName=%ls", __FUNCTION__, *PlatformConfigName, *InstanceName.ToString())
586     Вызывает PlatformMap->Remove(InstanceName)
589 Иначе
591   Записывает в PlatformMap значение &PlatformHandles.Emplace(PlatformConfigName)
594 Объявляет — const FTCHARToUTF8 Utf8ProductId(*PlatformConfig->ProductId);
595 Объявляет — const FTCHARToUTF8 Utf8SandboxId(*PlatformConfig->SandboxId);
596 Объявляет — const FTCHARToUTF8 Utf8ClientId(*PlatformConfig->ClientId);
597 Объявляет — const FTCHARToUTF8 Utf8ClientSecret(*PlatformConfig->ClientSecret);
598 Объявляет — const FTCHARToUTF8 Utf8EncryptionKey(*PlatformConfig->EncryptionKey);
599 Объявляет — const FTCHARToUTF8 Utf8OverrideCountryCode(*PlatformConfig->OverrideCountryCode);
600 Объявляет — const FTCHARToUTF8 Utf8OverrideLocaleCode(*PlatformConfig->OverrideLocaleCode);
601 Объявляет — const FTCHARToUTF8 Utf8DeploymentId(*PlatformConfig->DeploymentId);
602 Объявляет — const FTCHARToUTF8 Utf8CacheDirectory(*PlatformConfig->CacheDirectory);
604 Объявляет — EOS_Platform_Options PlatformOptions = {};
605 Записывает в PlatformOptions.ApiVersion значение 13
606 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_OPTIONS_API_LATEST, 15)
607 Записывает в PlatformOptions.Reserved значение nullptr
608 Записывает в PlatformOptions.ProductId значение Utf8ProductId.Length() ? Utf8ProductId.Get() : nullptr
609 Записывает в PlatformOptions.SandboxId значение Utf8SandboxId.Length() ? Utf8SandboxId.Get() : nullptr
610 Записывает в PlatformOptions.ClientCredentials.ClientId значение Utf8ClientId.Length() ? Utf8ClientId.Get() : nullptr
611 Записывает в PlatformOptions.ClientCredentials.ClientSecret значение Utf8ClientSecret.Length() ? Utf8ClientSecret.Get() : nullptr
612 Записывает в PlatformOptions.bIsServer значение PlatformConfig->bIsServer
613 Записывает в PlatformOptions.EncryptionKey значение Utf8EncryptionKey.Length() ? Utf8EncryptionKey.Get() : nullptr
614 Записывает в PlatformOptions.OverrideCountryCode значение Utf8OverrideCountryCode.Length() ? Utf8OverrideCountryCode.Get() : nullptr
615 Записывает в PlatformOptions.OverrideLocaleCode значение Utf8OverrideLocaleCode.Length() ? Utf8OverrideLocaleCode.Get() : nullptr
616 Записывает в PlatformOptions.DeploymentId значение Utf8DeploymentId.Length() ? Utf8DeploymentId.Get() : nullptr
618 Записывает в PlatformOptions.Flags значение 0
619 Если (PlatformConfig->bLoadingInEditor)
619   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_LOADING_IN_EDITOR
620 Если (PlatformConfig->bDisableOverlay)
620   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_DISABLE_OVERLAY
621 Если (PlatformConfig->bDisableSocialOverlay)
621   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_DISABLE_SOCIAL_OVERLAY
623 Если (FPlatformMisc::IsCacheStorageAvailable())
625   Записывает в PlatformOptions.CacheDirectory значение Utf8CacheDirectory.Length() ? Utf8CacheDirectory.Get() : nullptr
627 Иначе
629   Записывает в PlatformOptions.CacheDirectory значение nullptr
632 Записывает в PlatformOptions.TickBudgetInMilliseconds значение PlatformConfig->TickBudgetInMilliseconds
633 Записывает в PlatformOptions.TaskNetworkTimeoutSeconds значение nullptr
635 Объявляет — EOS_Platform_RTCOptions PlatformRTCOptions = {};
636 Записывает в PlatformRTCOptions.ApiVersion значение 3
637 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_RTCOPTIONS_API_LATEST, 3)
638 Записывает в PlatformRTCOptions.PlatformSpecificOptions значение nullptr
639 Записывает в PlatformRTCOptions.BackgroundMode значение PlatformConfig->RTCBackgroundMode
640 Записывает в PlatformRTCOptions.Reserved значение nullptr
642 Записывает в PlatformOptions.RTCOptions значение PlatformConfig->bEnableRTC ? &PlatformRTCOptions : nullptr
644 Объявляет — IEOSPlatformHandlePtr PlatformHandle = CreatePlatform(*PlatformConfig, PlatformOptions);
645 Если (PlatformHandle.IsValid())
647   Вызывает UE_LOGF(LogEOSShared, Verbose, "%s Created platform handle: PlatformConfigName=%ls InstanceName=%ls", __FUNCTION__, *PlatformConfigName, *InstanceName.ToString())
648   Вызывает PlatformMap->Emplace(InstanceName, PlatformHandle)
651 Возвращает PlatformHandle
```

<a id="sym-537181"></a>

## FEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 654 · function

```
IEOSPlatformHandlePtr FEOSSDKManager::CreatePlatform(const FEOSSDKPlatformConfig & PlatformConfig,EOS_Platform_Options & PlatformOptions)
```

AST · строки 654–664

```
656 Вызывает OnPreCreateNamedPlatform.Broadcast(PlatformConfig, PlatformOptions)
657 Объявляет — IEOSPlatformHandlePtr Result = CreatePlatform(PlatformOptions);
658 Если (Result)
660   Записывает в static_cast<FEOSPlatformHandle&>(*Result.Get()).ConfigName значение PlatformConfig.Name
663 Возвращает Result
```

<a id="sym-537182"></a>

## FEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 666 · function

```
IEOSPlatformHandlePtr FEOSSDKManager::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

AST · строки 666–716

```
668 Вызывает check(IsInGameThread())
670 Объявляет — IEOSPlatformHandlePtr SharedPlatform;
672 Если (IsInitialized())
674   Вызывает ApplySystemSpecificOptions(PlatformOptions.SystemSpecificOptions)
675   Вызывает ApplyIntegratedPlatformOptions(PlatformOptions.IntegratedPlatformOptionsContainerHandle)
677   Вызывает OnPreCreatePlatform.Broadcast(PlatformOptions)
679   Вызывает ApplyOverlayPlatformOptions(PlatformOptions)
681   Объявляет — const EOS_HPlatform PlatformHandle = EOS_Platform_Create(&PlatformOptions);
682   Если (PlatformHandle)
684     Вызывает EOS_IntegratedPlatformOptionsContainer_Release(PlatformOptions.IntegratedPlatformOptionsContainerHandle)
686     Записывает в SharedPlatform значение MakeShared<FEOSPlatformHandle, ESPMode::ThreadSafe>(*this, PlatformHandle)
688     Объявляет — FRWScopeLock ScopeLock(ActivePlatformsCS, SLT_Write);
689     Вызывает ActivePlatforms.Emplace(PlatformHandle, SharedPlatform)
692     Вызывает SetupTicker()
694     Вызывает EOS_Platform_SetApplicationStatus(PlatformHandle, CachedApplicationStatus)
695     Вызывает EOS_Platform_SetNetworkStatus(PlatformHandle, ConvertNetworkStatus(FPlatformMisc::GetNetworkConnectionStatus()))
697     Вызывает SetInvokeOverlayButton(PlatformHandle)
698     Вызывает RegisterDisplaySettingsUpdatedCallback(PlatformHandle)
701     Вызывает SharedPlatform->Tick()
703     Вызывает OnPlatformCreated.Broadcast(SharedPlatform)
705   Иначе
707     Вызывает UE_LOGF(LogEOSShared, Warning, "%s failed, EosPlatformHandle=nullptr", __FUNCTION__)
710 Иначе
712   Вызывает UE_LOGF(LogEOSShared, Warning, "%s failed, SDK not initialized", __FUNCTION__)
715 Возвращает SharedPlatform
```

<a id="sym-537183"></a>

## FEOSSDKManager::GetActivePlatforms

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 718 · function

```
TArray<IEOSPlatformHandlePtr> FEOSSDKManager::GetActivePlatforms()
```

AST · строки 718–736

```
720 Объявляет — FRWScopeLock ScopeLock(ActivePlatformsCS, SLT_ReadOnly);
722 Объявляет — TArray<IEOSPlatformHandlePtr> Result;
724 Перебор — for (const TPair<EOS_HPlatform, IEOSPlatformHandleWeakPtr>& Entry : ActivePlatforms)
726   Если (!ReleasedPlatforms.Contains(Entry.Key))
728     Если (IEOSPlatformHandlePtr SharedPtr = Entry.Value.Pin())
730       Вызывает Result.Add(SharedPtr)
735 Возвращает Result
```

<a id="sym-537184"></a>

## FEOSSDKManager::OnConfigSectionsChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 738 · function

```
void FEOSSDKManager::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 738–744

```
740 Если (IniFilename == GEngineIni && SectionNames.Contains(TEXT("EOSSDK")))
742   Вызывает LoadConfig()
```

<a id="sym-537185"></a>

## FEOSSDKManager::LoadConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 746 · function

```
void FEOSSDKManager::LoadConfig()
```

AST · строки 746–789

```
748 Объявляет — const TCHAR* SectionName = TEXT("EOSSDK");
750 Записывает в ConfigTickIntervalSeconds значение 0.f
751 Вызывает GConfig->GetDouble(SectionName, TEXT("TickIntervalSeconds"), ConfigTickIntervalSeconds, GEngineIni)
753 Записывает в bEnablePlatformIntegration значение false
754 Вызывает GConfig->GetBool(SectionName, TEXT("bEnablePlatformIntegration"), bEnablePlatformIntegration, GEngineIni)
757 Записывает в bEnableOverlayIntegration значение bEnablePlatformIntegration
758 Вызывает GConfig->GetBool(SectionName, TEXT("bEnableOverlayIntegration"), bEnableOverlayIntegration, GEngineIni)
760 Записывает в InvokeOverlayButtonCombination значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Left
761 Объявляет — FString ButtonCombinationStr;
762 Вызывает GConfig->GetString(SectionName, TEXT("InvokeOverlayButtonCombination"), ButtonCombinationStr, GEngineIni)
763 Если (!ButtonCombinationStr.IsEmpty())
765   Объявляет — EOS_UI_EInputStateButtonFlags ButtonCombination;
766   Если (LexFromString(ButtonCombination, *ButtonCombinationStr))
768     Записывает в InvokeOverlayButtonCombination значение ButtonCombination
772 Объявляет — TArray<FString> ManagementFlags;
773 Если (GConfig->GetArray(SectionName, TEXT("IntegratedPlatformManagementFlags"), ManagementFlags, GEngineIni))
775   Записывает в IntegratedPlatformManagementFlags значение {}
776   Перебор — for (const FString& ManagementFlagStr : ManagementFlags)
778     Объявляет — EOS_EIntegratedPlatformManagementFlags NewManagementFlag = {};
779     Если (!LexFromString(NewManagementFlag, *ManagementFlagStr))
781       Вызывает UE_LOGF(LogEOSShared, Verbose, "%s unknown EOS_EIntegratedPlatformManagementFlags \"%ls\"", __FUNCTION__, *ManagementFlagStr)
784     Обновляет IntegratedPlatformManagementFlags операцией |= с NewManagementFlag
788 Вызывает SetupTicker()
```

<a id="sym-537186"></a>

## FEOSSDKManager::SetupTicker

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 791 · function

```
void FEOSSDKManager::SetupTicker()
```

AST · строки 791–808

```
793 Вызывает check(IsInGameThread())
795 Если (TickerHandle.IsValid())
797   Вызывает FTSTicker::RemoveTicker(TickerHandle)
798   Вызывает TickerHandle.Reset()
801 Объявляет — int NumActivePlatforms = ActivePlatforms.Num();
802 Если (NumActivePlatforms > 0)
804   Объявляет — const bool bIsFastTicking = FastTickLock.IsValid();
805   Объявляет — const double TickIntervalSeconds = ConfigTickIntervalSeconds > SMALL_NUMBER && !bIsFastTicking ? ConfigTickIntervalSeconds / NumActivePlatforms : 0.f;
806   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FEOSSDKManager::Tick), TickIntervalSeconds)
```

<a id="sym-537187"></a>

## FEOSSDKManager::OnBackBufferReady_RenderThread

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 811 · function

```
void FEOSSDKManager::OnBackBufferReady_RenderThread(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST с фрагментами · строки 811–814

```
813 Вызывает UE_CALL_ONCE([]() { UE_LOGF(LogEOSShared, VeryVerbose, "%s unimplemented on this platform", __FUNCTION__) })
```

<a id="sym-537188"></a>

## FEOSSDKManager::OnBackBufferReady_RenderThread::__anon7f9cab430502

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 813 · function

```
FEOSSDKManager::OnBackBufferReady_RenderThread::__anon7f9cab430502()
```

Лямбда AST с фрагментами · строки 813–813

```
813 Захват лямбды — []
813 Вызывает UE_LOGF(LogEOSShared, VeryVerbose, "%s unimplemented on this platform", __FUNCTION__)
```

<a id="sym-537189"></a>

## FEOSSDKManager::CallUIPrePresent

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 817 · function

```
void FEOSSDKManager::CallUIPrePresent(const EOS_UI_PrePresentOptions & Options)
```

AST · строки 817–842

```
820 Объявляет — static TMap<EOS_HUI, EOS_EResult> LastResults;
821 Объявляет — TArray<IEOSPlatformHandlePtr> ActivePlatformsChecked = GetActivePlatforms();
822 Перебор — for (const IEOSPlatformHandlePtr& ActivePlatform : ActivePlatformsChecked)
824   Если (EOS_HUI UIHandle = EOS_Platform_GetUIInterface(*ActivePlatform))
826     Объявляет — EOS_EResult Result = EOS_UI_PrePresent(UIHandle, &Options);
827     Объявляет — EOS_EResult& LastResult = LastResults.FindOrAdd(UIHandle);
828     Если (LastResult != Result)
830       Записывает в LastResult значение Result
831       Если (Result == EOS_EResult::EOS_Success)
833         Вызывает UE_LOGF(LogEOSShared, Verbose, "%s EOS_UI_PrePresent is succeeding again.", __FUNCTION__)
835       Иначе
837         Вызывает UE_LOGF(LogEOSShared, Verbose, "%s EOS_UI_PrePresent failed with error: %ls", __FUNCTION__, *LexToString(Result))
```

<a id="sym-537190"></a>

## FEOSSDKManager::IsRenderReady

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 845 · function

```
bool FEOSSDKManager::IsRenderReady()
```

AST · строки 845–873

```
847 Если (bEnableOverlayIntegration)
849   Если (bRenderReady)
851     Возвращает true
854   Если (!FSlateApplication::IsInitialized())
856     Возвращает false
859   Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
860   Если (!Renderer)
862     Возвращает false
865   Вызывает Renderer->OnBackBufferReadyToPresent().AddRaw(this, &FEOSSDKManager::OnBackBufferReady_RenderThread)
866   Записывает в bRenderReady значение true
867   Возвращает true
869 Иначе
871   Возвращает false
```

<a id="sym-537191"></a>

## FEOSSDKManager::SetInvokeOverlayButton

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 876 · function

```
void FEOSSDKManager::SetInvokeOverlayButton(const EOS_HPlatform PlatformHandle)
```

AST · строки 876–894

```
878 Если (bEnableOverlayIntegration)
880   Если (EOS_HUI UIHandle = EOS_Platform_GetUIInterface(PlatformHandle))
882     Объявляет — EOS_UI_SetToggleFriendsButtonOptions Options = { };
883     Записывает в Options.ApiVersion значение 1
884     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_UI_SETTOGGLEFRIENDSBUTTON_API_LATEST, 1)
885     Записывает в Options.ButtonCombination значение InvokeOverlayButtonCombination
887     Объявляет — const EOS_EResult Result = EOS_UI_SetToggleFriendsButton(UIHandle, &Options);
888     Если (Result != EOS_EResult::EOS_Success)
890       Вызывает UE_LOGF(LogEOSShared, Verbose, "%s EOS_UI_SetToggleFriendsButton Result=[%ls]", __FUNCTION__, *LexToString(Result))
```

<a id="sym-537192"></a>

## FEOSSDKManager::OnDisplaySettingsUpdated

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 896 · function

```
void FEOSSDKManager::OnDisplaySettingsUpdated(const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo * Data)
```

AST · строки 896–907

```
898 Объявляет — static TSharedPtr<IEOSFastTickLock> OverlayFastTickLock;
899 Если (Data->bIsVisible && !OverlayFastTickLock.IsValid())
901   Записывает в OverlayFastTickLock значение reinterpret_cast<FEOSSDKManager*>(Data->ClientData)->GetFastTickLock()
903 Иначе
903   Если (!Data->bIsVisible && OverlayFastTickLock.IsValid())
905     Вызывает OverlayFastTickLock.Reset()
```

<a id="sym-537193"></a>

## FEOSSDKManager::RegisterDisplaySettingsUpdatedCallback

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 909 · function

```
void FEOSSDKManager::RegisterDisplaySettingsUpdatedCallback(const EOS_HPlatform PlatformHandle)
```

AST · строки 909–922

```
911 Если (bEnableOverlayIntegration)
913   Если (EOS_HUI UIHandle = EOS_Platform_GetUIInterface(PlatformHandle))
915     Объявляет — EOS_UI_AddNotifyDisplaySettingsUpdatedOptions Options = {};
916     Записывает в Options.ApiVersion значение 1
917     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_UI_ADDNOTIFYDISPLAYSETTINGSUPDATED_API_LATEST, 1)
919     Объявляет — EOS_NotificationId DisplaySettingsUpdatedId = EOS_UI_AddNotifyDisplaySettingsUpdated(UIHandle, &Options, this, &FEOSSDKManager::OnDisplaySettingsUpdated);
```

<a id="sym-537194"></a>

## FEOSSDKManager::ApplyOverlayPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 924 · function

```
void FEOSSDKManager::ApplyOverlayPlatformOptions(EOS_Platform_Options & PlatformOptions)
```

AST · строки 924–932

```
928 Если (PlatformOptions.Flags & EOS_PF_DISABLE_SOCIAL_OVERLAY)
930   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_CONSOLE_ENABLE_OVERLAY_AUTOMATIC_UNLOADING
```

<a id="sym-537195"></a>

## FEOSSDKManager::Tick

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 934 · function

```
bool FEOSSDKManager::Tick(float)
```

AST · строки 934–972

```
936 Вызывает check(IsInGameThread())
938 Ветка препроцессора — #if WITH_ENGINE
939   Вызывает IsRenderReady()
942 Вызывает ReleaseReleasedPlatforms()
944 Если (ActivePlatforms.Num())
946   Объявляет — TArray<EOS_HPlatform> PlatformsToTick;
948   Объявляет — TArray<EOS_HPlatform> ActivePlatformHandles;
949   Вызывает ActivePlatforms.GenerateKeyArray(ActivePlatformHandles)
951   Если (ConfigTickIntervalSeconds > SMALL_NUMBER)
953     Записывает в PlatformTickIdx значение (PlatformTickIdx + 1) % ActivePlatformHandles.Num()
954     Вызывает PlatformsToTick.Emplace(ActivePlatformHandles[PlatformTickIdx])
956   Иначе
958     Записывает в PlatformsToTick значение ActivePlatformHandles
961   Перебор — for (EOS_HPlatform PlatformHandle : PlatformsToTick)
963     Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
964     Вызывает QUICK_SCOPE_CYCLE_COUNTER(FEOSSDKManager_Tick)
965     Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSSDK)
967     Вызывает EOS_Platform_Tick(PlatformHandle)
971 Возвращает true
```

<a id="sym-537196"></a>

## FEOSSDKManager::ConvertNetworkStatus

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 974 · function

```
EOS_ENetworkStatus FEOSSDKManager::ConvertNetworkStatus(ENetworkConnectionStatus Status)
```

AST · строки 974–986

```
976 Выбор ветви — switch (Status)
978   Ветка ENetworkConnectionStatus::Unknown
978     Возвращает EOS_ENetworkStatus::EOS_NS_Online
979   Ветка ENetworkConnectionStatus::Disabled
979     Возвращает EOS_ENetworkStatus::EOS_NS_Disabled
980   Ветка ENetworkConnectionStatus::Local
980     Возвращает EOS_ENetworkStatus::EOS_NS_Offline
981   Ветка ENetworkConnectionStatus::Connected
981     Возвращает EOS_ENetworkStatus::EOS_NS_Online
984 Вызывает checkNoEntry()
985 Возвращает EOS_ENetworkStatus::EOS_NS_Disabled
```

<a id="sym-537197"></a>

## FEOSSDKManager::OnNetworkConnectionStatusChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 988 · function

```
void FEOSSDKManager::OnNetworkConnectionStatusChanged(ENetworkConnectionStatus LastConnectionState,ENetworkConnectionStatus ConnectionState)
```

AST · строки 988–1002

```
990 Вызывает check(IsInGameThread())
992 Объявляет — const EOS_ENetworkStatus OldNetworkStatus = ConvertNetworkStatus(LastConnectionState);
993 Объявляет — const EOS_ENetworkStatus NewNetworkStatus = ConvertNetworkStatus(ConnectionState);
995 Вызывает UE_LOGF(LogEOSShared, Log, "%s [%ls] -> [%ls]", __FUNCTION__, LexToString(OldNetworkStatus), LexToString(NewNetworkStatus))
997 Перебор — for (const TPair<EOS_HPlatform, IEOSPlatformHandleWeakPtr>& Entry : ActivePlatforms)
999   Вызывает EOS_Platform_SetNetworkStatus(Entry.Key, NewNetworkStatus)
1000   Вызывает OnNetworkStatusChanged.Broadcast(OldNetworkStatus, NewNetworkStatus)
```

<a id="sym-537198"></a>

## FEOSSDKManager::OnApplicationStatusChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1004 · function

```
void FEOSSDKManager::OnApplicationStatusChanged(EOS_EApplicationStatus ApplicationStatus)
```

AST · строки 1004–1014

```
1006 Вызывает check(IsInGameThread())
1008 Вызывает UE_LOGF(LogEOSShared, Log, "%s [%ls] -> [%ls]", __FUNCTION__, LexToString(CachedApplicationStatus), LexToString(ApplicationStatus))
1009 Записывает в CachedApplicationStatus значение ApplicationStatus
1010 Перебор — for (const TPair<EOS_HPlatform, IEOSPlatformHandleWeakPtr>& Entry : ActivePlatforms)
1012   Вызывает EOS_Platform_SetApplicationStatus(Entry.Key, ApplicationStatus)
```

<a id="sym-537199"></a>

## FEOSSDKManager::OnLogVerbosityChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1016 · function

```
void FEOSSDKManager::OnLogVerbosityChanged(const FLogCategoryName & CategoryName,ELogVerbosity::Type OldVerbosity,ELogVerbosity::Type NewVerbosity)
```

AST · строки 1016–1029

```
1018 Ветка препроцессора — #if !NO_LOGGING
1019   Если (IsInitialized() && CategoryName == LogEOSSDK.GetCategoryName())
1022     Объявляет — const EOS_EResult EosResult = EOS_Logging_SetLogLevel(EOS_ELogCategory::EOS_LC_ALL_CATEGORIES, ConvertLogLevel(NewVerbosity));
1023     Если (EosResult != EOS_EResult::EOS_Success)
1025       Вызывает UE_LOGF(LogEOSShared, Warning, "%s EOS_Logging_SetLogLevel Verbosity=[%ls] Result=[%ls]", __FUNCTION__, ToString(NewVerbosity), *LexToString(EosResult))
```

<a id="sym-537200"></a>

## FEOSSDKManager::GetSDKVersion

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1031 · function

```
FString FEOSSDKManager::GetSDKVersion() const
```

AST · строки 1031–1034

```
1033 Возвращает FString((const UTF8CHAR*)EOS_GetVersion())
```

<a id="sym-537201"></a>

## FEOSSDKManager::GetProductName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1036 · function

```
FString FEOSSDKManager::GetProductName() const
```

AST · строки 1036–1052

```
1038 Объявляет — FString ProductName;
1039 Вызывает GConfig->GetString(TEXT("EOSSDK"), TEXT("ProductName"), ProductName, GEngineIni)
1041 Если (ProductName.IsEmpty())
1043   Записывает в ProductName значение FApp::GetProjectName()
1046 Если (ProductName.IsEmpty())
1048   Записывает в ProductName значение TEXT("UnrealEngine")
1051 Возвращает ProductName
```

<a id="sym-537202"></a>

## FEOSSDKManager::GetProductVersion

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1054 · function

```
FString FEOSSDKManager::GetProductVersion() const
```

Возвращает результат FApp::GetBuildVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает FApp::GetBuildVersion()
```

<a id="sym-537203"></a>

## FEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1059 · function

```
FString FEOSSDKManager::GetCacheDirBase() const
```

AST · строки 1059–1070

```
1061 Если (FPlatformMisc::IsCacheStorageAvailable())
1063   Возвращает FPlatformProcess::UserDir()
1065 Иначе
1067   Возвращает FString()
```

<a id="sym-537204"></a>

## FEOSSDKManager::GetOverrideCountryCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1072 · function

```
FString FEOSSDKManager::GetOverrideCountryCode(const EOS_HPlatform Platform) const
```

AST · строки 1072–1084

```
1074 Объявляет — FString Result;
1076 Объявляет — char CountryCode[EOS_COUNTRYCODE_MAX_LENGTH + 1];
1077 Объявляет — int32_t CountryCodeLength = sizeof(CountryCode);
1078 Если (EOS_Platform_GetOverrideCountryCode(Platform, CountryCode, &CountryCodeLength) == EOS_EResult::EOS_Success)
1080   Записывает в Result значение UTF8_TO_TCHAR(CountryCode)
1083 Возвращает Result
```

<a id="sym-537205"></a>

## FEOSSDKManager::GetOverrideLocaleCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1086 · function

```
FString FEOSSDKManager::GetOverrideLocaleCode(const EOS_HPlatform Platform) const
```

AST · строки 1086–1098

```
1088 Объявляет — FString Result;
1090 Объявляет — char LocaleCode[EOS_LOCALECODE_MAX_LENGTH + 1];
1091 Объявляет — int32_t LocaleCodeLength = sizeof(LocaleCode);
1092 Если (EOS_Platform_GetOverrideLocaleCode(Platform, LocaleCode, &LocaleCodeLength) == EOS_EResult::EOS_Success)
1094   Записывает в Result значение UTF8_TO_TCHAR(LocaleCode)
1097 Возвращает Result
```

<a id="sym-537206"></a>

## FEOSSDKManager::ReleasePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1100 · function

```
void FEOSSDKManager::ReleasePlatform(EOS_HPlatform PlatformHandle)
```

AST · строки 1100–1112

```
1102 Вызывает check(IsInGameThread())
1104 Если (ActivePlatforms.Contains(PlatformHandle) && !ReleasedPlatforms.Contains(PlatformHandle))
1106   Объявляет — FRWScopeLock ScopeLock(ActivePlatformsCS, SLT_Write);
1108   Вызывает ReleasedPlatforms.Emplace(PlatformHandle)
1111 Вызывает OnPreReleasePlatform.Broadcast(PlatformHandle)
```

<a id="sym-537207"></a>

## FEOSSDKManager::ReleaseReleasedPlatforms

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1114 · function

```
void FEOSSDKManager::ReleaseReleasedPlatforms()
```

AST · строки 1114–1138

```
1116 Вызывает check(IsInGameThread())
1118 Если (ReleasedPlatforms.Num() > 0)
1121   Объявляет — FRWScopeLock ScopeLock(ActivePlatformsCS, SLT_Write);
1123   Перебор — for (EOS_HPlatform PlatformHandle : ReleasedPlatforms)
1125     Если (ensure(ActivePlatforms.Contains(PlatformHandle)))
1127       Вызывает EOS_Platform_Release(PlatformHandle)
1129       Вызывает ActivePlatforms.Remove(PlatformHandle)
1133   Вызывает ReleasedPlatforms.Empty()
1136   Вызывает SetupTicker()
```

<a id="sym-537208"></a>

## FEOSSDKManager::Shutdown

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1140 · function

```
void FEOSSDKManager::Shutdown()
```

AST · строки 1140–1191

```
1142 Вызывает check(IsInGameThread())
1144 Если (IsInitialized())
1147   Вызывает ReleaseReleasedPlatforms()
1149   Если (ActivePlatforms.Num() > 0)
1152     Объявляет — FRWScopeLock ScopeLock(ActivePlatformsCS, SLT_Write);
1154     Вызывает UE_LOGF(LogEOSShared, Warning, "%s Releasing %d remaining platforms", __FUNCTION__, ActivePlatforms.Num())
1156     Объявляет — TArray<EOS_HPlatform> ActivePlatformHandles;
1157     Вызывает ActivePlatforms.GenerateKeyArray(ActivePlatformHandles)
1158     Вызывает ReleasedPlatforms.Append(ActivePlatformHandles)
1161     Вызывает ReleaseReleasedPlatforms()
1164   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
1166   Ветка препроцессора — #if !NO_LOGGING
1167     Вызывает FCoreDelegates::OnLogVerbosityChanged.RemoveAll(this)
1170   Объявляет — const EOS_EResult Result = EOS_Shutdown();
1171   Вызывает UE_LOGF(LogEOSShared, Log, "%s EOS_Shutdown Result=[%ls]", __FUNCTION__, *LexToString(Result))
1173   Вызывает CallbackObjects.Empty()
1175   Записывает в bInitialized значение false
1177   Вызывает FCoreDelegates::OnNetworkConnectionStatusChanged.RemoveAll(this)
1179   Ветка препроцессора — #if WITH_ENGINE
1181     Если (FSlateApplication::IsInitialized())
1183       Объявляет — FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer();
1184       Если (Renderer)
1186         Вызывает Renderer->OnBackBufferReadyToPresent().RemoveAll(this)
```

<a id="sym-537209"></a>

## GetThreadPriority

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1195 · prototype

```
int __stdcall GetThreadPriority(void * hThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-537210"></a>

## GetCurrentThread

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1196 · prototype

```
void * __stdcall GetCurrentThread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-537211"></a>

## SetThreadPriority

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1197 · prototype

```
int __stdcall SetThreadPriority(void * hThread,int nPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-537212"></a>

## FEOSSDKManager::EOSInitialize

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1199 · function

```
EOS_EResult FEOSSDKManager::EOSInitialize(EOS_InitializeOptions & Options)
```

AST · строки 1199–1218

```
1201 Вызывает OnPreInitializeSDK.Broadcast(Options)
1203 Объявляет — EOS_InitializeOptions* OptionsPtr = &Options;
1204 Вызывает OnPreInitializeSDK2.Broadcast(OptionsPtr)
1206 Ветка препроцессора — #if PLATFORM_WINDOWS
1207   Объявляет — void* const hThread = ::GetCurrentThread();
1208   Объявляет — const int Priority = ::GetThreadPriority(hThread);
1210 Объявляет — const EOS_EResult Result = EOS_Initialize(OptionsPtr);
1211 Ветка препроцессора — #if PLATFORM_WINDOWS
1212   Если (Priority != 0x7fffffff)
1214     Вызывает ::SetThreadPriority(hThread, Priority)
1217 Возвращает Result
```

<a id="sym-537213"></a>

## FEOSSDKManager::Exec_Runtime

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1220 · function

```
bool FEOSSDKManager::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1220–1261

```
1222 Если (!FParse::Command(&Cmd, TEXT("EOSSDK")))
1224   Возвращает false
1227 Если (FParse::Command(&Cmd, TEXT("INFO")))
1229   Вызывает LogInfo()
1231 Иначе
1231   Если (FParse::Command(&Cmd, TEXT("DISABLENETWORK")))
1233     Перебор — for (const TPair<EOS_HPlatform, IEOSPlatformHandleWeakPtr>& Entry : ActivePlatforms)
1235       Объявляет — EOS_ENetworkStatus CurrentStatus = EOS_Platform_GetNetworkStatus(Entry.Key);
1237       Если (CurrentStatus == EOS_ENetworkStatus::EOS_NS_Online)
1239         Вызывает OnNetworkConnectionStatusChanged(ENetworkConnectionStatus::Connected, ENetworkConnectionStatus::Local)
1243   Иначе
1243     Если (FParse::Command(&Cmd, TEXT("ENABLENETWORK")))
1245       Перебор — for (const TPair<EOS_HPlatform, IEOSPlatformHandleWeakPtr>& Entry : ActivePlatforms)
1247         Объявляет — EOS_ENetworkStatus CurrentStatus = EOS_Platform_GetNetworkStatus(Entry.Key);
1249         Если (CurrentStatus == EOS_ENetworkStatus::EOS_NS_Offline)
1251           Вызывает OnNetworkConnectionStatusChanged(ENetworkConnectionStatus::Local, ENetworkConnectionStatus::Connected)
1255     Иначе
1257       Вызывает UE_LOGF(LogEOSShared, Warning, "%s Unknown exec command: %ls]", __FUNCTION__, Cmd)
1260 Возвращает true
```

<a id="sym-537214"></a>

## FEOSSDKManager::LogInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1265 · function

```
void FEOSSDKManager::LogInfo(int32 Indent) const
```

AST · строки 1265–1284

```
1267 Вызывает check(IsInGameThread())
1269 Вызывает UE_LOG_EOSSDK_INFO("ProductName=%s", *GetProductName())
1270 Вызывает UE_LOG_EOSSDK_INFO("ProductVersion=%s", *GetProductVersion())
1271 Вызывает UE_LOG_EOSSDK_INFO("CacheDirBase=%s", *GetCacheDirBase())
1272 Вызывает UE_LOG_EOSSDK_INFO("Platforms=%d", ActivePlatforms.Num())
1274 Объявляет — TArray<EOS_HPlatform> ActivePlatformHandles;
1275 Вызывает ActivePlatforms.GenerateKeyArray(ActivePlatformHandles)
1276 Цикл — for (int32 PlatformIndex = 0; PlatformIndex < ActivePlatformHandles.Num(); PlatformIndex++)
1278   Объявляет — const EOS_HPlatform Platform = ActivePlatformHandles[PlatformIndex];
1279   Вызывает UE_LOG_EOSSDK_INFO("Platform=%d", PlatformIndex)
1280   Операция — Indent++
1281   Вызывает LogPlatformInfo(Platform, Indent)
1282   Операция — Indent--
```

<a id="sym-537215"></a>

## FEOSSDKManager::LogPlatformInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1286 · function

```
void FEOSSDKManager::LogPlatformInfo(const EOS_HPlatform Platform,int32 Indent) const
```

AST · строки 1286–1338

```
1288 Вызывает UE_LOG_EOSSDK_INFO("ApplicationStatus=%s", LexToString(EOS_Platform_GetApplicationStatus(Platform)))
1289 Вызывает UE_LOG_EOSSDK_INFO("NetworkStatus=%s", LexToString(EOS_Platform_GetNetworkStatus(Platform)))
1290 Вызывает UE_LOG_EOSSDK_INFO("OverrideCountryCode=%s", *GetOverrideCountryCode(Platform))
1291 Вызывает UE_LOG_EOSSDK_INFO("OverrideLocaleCode=%s", *GetOverrideLocaleCode(Platform))
1293 Объявляет — EOS_Platform_GetDesktopCrossplayStatusOptions GetDesktopCrossplayStatusOptions;
1294 Записывает в GetDesktopCrossplayStatusOptions.ApiVersion значение 1
1295 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_GETDESKTOPCROSSPLAYSTATUS_API_LATEST, 1)
1297 Объявляет — EOS_Platform_GetDesktopCrossplayStatusInfo GetDesktopCrossplayStatusInfo;
1298 Объявляет — EOS_EResult Result = EOS_Platform_GetDesktopCrossplayStatus(Platform, &GetDesktopCrossplayStatusOptions, &GetDesktopCrossplayStatusInfo);
1299 Если (Result == EOS_EResult::EOS_Success)
1301   Вызывает UE_LOG_EOSSDK_INFO("DesktopCrossplayStatusInfo Status=%s ServiceInitResult=%d", LexToString(GetDesktopCrossplayStatusInfo.Status), GetDesktopCrossplayStatusInfo.ServiceInitResult)
1305 Иначе
1307   Вызывает UE_LOG_EOSSDK_INFO("DesktopCrossplayStatusInfo (EOS_Platform_GetDesktopCrossplayStatus failed: %s)", *LexToString(Result))
1310 Объявляет — const EOS_HAuth AuthHandle = EOS_Platform_GetAuthInterface(Platform);
1311 Объявляет — const int32_t AuthLoggedInAccountsCount = EOS_Auth_GetLoggedInAccountsCount(AuthHandle);
1312 Вызывает UE_LOG_EOSSDK_INFO("AuthLoggedInAccounts=%d", AuthLoggedInAccountsCount)
1314 Цикл — for (int32_t AuthLoggedInAccountIndex = 0; AuthLoggedInAccountIndex < AuthLoggedInAccountsCount; AuthLoggedInAccountIndex++)
1316   Объявляет — const EOS_EpicAccountId LoggedInAccount = EOS_Auth_GetLoggedInAccountByIndex(AuthHandle, AuthLoggedInAccountIndex);
1317   Вызывает UE_LOG_EOSSDK_INFO("AuthLoggedInAccount=%d", AuthLoggedInAccountIndex)
1318   Операция — Indent++
1319   Вызывает LogUserInfo(Platform, LoggedInAccount, LoggedInAccount, Indent)
1320   Вызывает LogAuthInfo(Platform, LoggedInAccount, Indent)
1321   Вызывает LogPresenceInfo(Platform, LoggedInAccount, LoggedInAccount, Indent)
1322   Вызывает LogFriendsInfo(Platform, LoggedInAccount, Indent)
1323   Операция — Indent--
1326 Объявляет — const EOS_HConnect ConnectHandle = EOS_Platform_GetConnectInterface(Platform);
1327 Объявляет — const int32_t ConnectLoggedInAccountsCount = EOS_Connect_GetLoggedInUsersCount(ConnectHandle);
1328 Вызывает UE_LOG_EOSSDK_INFO("ConnectLoggedInAccounts=%d", ConnectLoggedInAccountsCount)
1330 Цикл — for (int32_t ConnectLoggedInAccountIndex = 0; ConnectLoggedInAccountIndex < ConnectLoggedInAccountsCount; ConnectLoggedInAccountIndex++)
1332   Объявляет — const EOS_ProductUserId LoggedInAccount = EOS_Connect_GetLoggedInUserByIndex(ConnectHandle, ConnectLoggedInAccountIndex);
1333   Вызывает UE_LOG_EOSSDK_INFO("ConnectLoggedInAccount=%d", ConnectLoggedInAccountIndex)
1334   Операция — Indent++
1335   Вызывает LogConnectInfo(Platform, LoggedInAccount, Indent)
1336   Операция — Indent--
```

<a id="sym-537216"></a>

## FEOSSDKManager::LogAuthInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1340 · function

```
void FEOSSDKManager::LogAuthInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,int32 Indent) const
```

AST · строки 1340–1394

```
1342 Объявляет — const EOS_HAuth AuthHandle = EOS_Platform_GetAuthInterface(Platform);
1343 Вызывает UE_LOG_EOSSDK_INFO("LoginStatus=%s", LexToString(EOS_Auth_GetLoginStatus(AuthHandle, LoggedInAccount)))
1345 Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyUserAuthTokenOptions;
1346 Записывает в CopyUserAuthTokenOptions.ApiVersion значение 1
1347 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST, 1)
1349 Объявляет — EOS_Auth_Token* AuthToken;
1350 Объявляет — EOS_EResult Result = EOS_Auth_CopyUserAuthToken(AuthHandle, &CopyUserAuthTokenOptions, LoggedInAccount, &AuthToken);
1351 Если (Result == EOS_EResult::EOS_Success)
1353   Вызывает UE_LOG_EOSSDK_INFO("AuthToken")
1354   Операция — Indent++
1355   Вызывает UE_LOG_EOSSDK_INFO("App=%s", UTF8_TO_TCHAR(AuthToken->App))
1356   Вызывает UE_LOG_EOSSDK_INFO("ClientId=%s", UTF8_TO_TCHAR(AuthToken->ClientId))
1357   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1358     Вызывает UE_LOG_EOSSDK_INFO("AccessToken=%s", UTF8_TO_TCHAR(AuthToken->AccessToken))
1360   Вызывает UE_LOG_EOSSDK_INFO("ExpiresIn=%f", AuthToken->ExpiresIn)
1361   Вызывает UE_LOG_EOSSDK_INFO("ExpiresAt=%s", UTF8_TO_TCHAR(AuthToken->ExpiresAt))
1362   Вызывает UE_LOG_EOSSDK_INFO("AuthType=%s", LexToString(AuthToken->AuthType))
1363   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1364     Вызывает UE_LOG_EOSSDK_INFO("RefreshToken=%s", UTF8_TO_TCHAR(AuthToken->RefreshToken))
1366   Вызывает UE_LOG_EOSSDK_INFO("RefreshExpiresIn=%f", AuthToken->RefreshExpiresIn)
1367   Вызывает UE_LOG_EOSSDK_INFO("RefreshExpiresAt=%s", UTF8_TO_TCHAR(AuthToken->RefreshExpiresAt))
1368   Операция — Indent--
1369   Вызывает EOS_Auth_Token_Release(AuthToken)
1371 Иначе
1373   Вызывает UE_LOG_EOSSDK_INFO("AuthToken (EOS_Auth_CopyUserAuthToken failed: %s)", *LexToString(Result))
1376 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1377   Объявляет — EOS_Auth_CopyIdTokenOptions CopyIdTokenOptions;
1378   Записывает в CopyIdTokenOptions.ApiVersion значение 1
1379   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_COPYIDTOKEN_API_LATEST, 1)
1380   Записывает в CopyIdTokenOptions.AccountId значение LoggedInAccount
1382   Объявляет — EOS_Auth_IdToken* IdToken;
1383   Записывает в Result значение EOS_Auth_CopyIdToken(AuthHandle, &CopyIdTokenOptions, &IdToken)
1384   Если (Result == EOS_EResult::EOS_Success)
1386     Вызывает UE_LOG_EOSSDK_INFO("IdToken=%s", UTF8_TO_TCHAR(IdToken->JsonWebToken))
1387     Вызывает EOS_Auth_IdToken_Release(IdToken)
1389   Иначе
1391     Вызывает UE_LOG_EOSSDK_INFO("IdToken (EOS_Auth_CopyIdToken failed: %s)", *LexToString(Result))
```

<a id="sym-537217"></a>

## FEOSSDKManager::LogUserInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1396 · function

```
void FEOSSDKManager::LogUserInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent) const
```

AST · строки 1396–1464

```
1398 Вызывает UE_LOG_EOSSDK_INFO("EpicAccountId=%s", *LexToString(TargetAccount))
1400 Объявляет — EOS_UserInfo_CopyUserInfoOptions CopyUserInfoOptions;
1401 Записывает в CopyUserInfoOptions.ApiVersion значение 3
1402 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_COPYUSERINFO_API_LATEST, 3)
1403 Записывает в CopyUserInfoOptions.LocalUserId значение LoggedInAccount
1404 Записывает в CopyUserInfoOptions.TargetUserId значение TargetAccount
1406 Объявляет — const EOS_HUserInfo UserInfoHandle = EOS_Platform_GetUserInfoInterface(Platform);
1407 Объявляет — EOS_UserInfo* UserInfo;
1408 Объявляет — EOS_EResult Result = EOS_UserInfo_CopyUserInfo(UserInfoHandle, &CopyUserInfoOptions, &UserInfo);
1409 Если (Result == EOS_EResult::EOS_Success)
1411   Вызывает UE_LOG_EOSSDK_INFO("UserInfo")
1412   Операция — Indent++
1413   Вызывает UE_LOG_EOSSDK_INFO("Country=%s", UTF8_TO_TCHAR(UserInfo->Country))
1414   Вызывает UE_LOG_EOSSDK_INFO("DisplayName=%s", UTF8_TO_TCHAR(UserInfo->DisplayName))
1415   Вызывает UE_LOG_EOSSDK_INFO("PreferredLanguage=%s", UTF8_TO_TCHAR(UserInfo->PreferredLanguage))
1416   Вызывает UE_LOG_EOSSDK_INFO("Nickname=%s", UTF8_TO_TCHAR(UserInfo->Nickname))
1417   Вызывает UE_LOG_EOSSDK_INFO("DisplayNameSanitized=%s", UTF8_TO_TCHAR(UserInfo->DisplayNameSanitized))
1418   Операция — Indent--
1420   Вызывает EOS_UserInfo_Release(UserInfo)
1422 Иначе
1424   Вызывает UE_LOG_EOSSDK_INFO("UserInfo (EOS_UserInfo_CopyUserInfo failed: %s)", *LexToString(Result))
1427 Объявляет — EOS_UserInfo_CopyBestDisplayNameOptions Options = {};
1428 Записывает в Options.ApiVersion значение 1
1429 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_COPYBESTDISPLAYNAME_API_LATEST, 1)
1430 Записывает в Options.LocalUserId значение LoggedInAccount
1431 Записывает в Options.TargetUserId значение TargetAccount
1433 Объявляет — EOS_UserInfo_BestDisplayName* BestDisplayName;
1434 Записывает в Result значение EOS_UserInfo_CopyBestDisplayName(UserInfoHandle, &Options, &BestDisplayName)
1436 Если (Result == EOS_EResult::EOS_UserInfo_BestDisplayNameIndeterminate)
1438   Объявляет — EOS_UserInfo_CopyBestDisplayNameWithPlatformOptions WithPlatformOptions = {};
1439   Записывает в WithPlatformOptions.ApiVersion значение 1
1440   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_COPYBESTDISPLAYNAMEWITHPLATFORM_API_LATEST, 1)
1441   Записывает в WithPlatformOptions.LocalUserId значение LoggedInAccount
1442   Записывает в WithPlatformOptions.TargetUserId значение TargetAccount
1443   Записывает в WithPlatformOptions.TargetPlatformType значение EOS_OPT_Epic
1445   Записывает в Result значение EOS_UserInfo_CopyBestDisplayNameWithPlatform(UserInfoHandle, &WithPlatformOptions, &BestDisplayName)
1448 Если (Result == EOS_EResult::EOS_Success)
1450   Операция — Indent++
1451   Вызывает UE_LOG_EOSSDK_INFO("BestDisplayName")
1452   Операция — Indent++
1453   Вызывает UE_LOG_EOSSDK_INFO("DisplayName=%hs", BestDisplayName->DisplayName)
1454   Вызывает UE_LOG_EOSSDK_INFO("DisplayNameSanitized=%hs", BestDisplayName->DisplayNameSanitized)
1455   Вызывает UE_LOG_EOSSDK_INFO("Nickname=%hs", BestDisplayName->Nickname)
1456   Обновляет Indent операцией -= с 2
1458   Вызывает EOS_UserInfo_BestDisplayName_Release(BestDisplayName)
1460 Иначе
1462   Вызывает UE_LOG_EOSSDK_INFO("UserInfo (BestDisplayName retrieval failed: %s)", *LexToString(Result))
```

<a id="sym-537218"></a>

## FEOSSDKManager::LogPresenceInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1466 · function

```
void FEOSSDKManager::LogPresenceInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent) const
```

AST · строки 1466–1515

```
1468 Объявляет — EOS_Presence_HasPresenceOptions HasPresenceOptions;
1469 Записывает в HasPresenceOptions.ApiVersion значение 1
1470 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_HASPRESENCE_API_LATEST, 1)
1471 Записывает в HasPresenceOptions.LocalUserId значение LoggedInAccount
1472 Записывает в HasPresenceOptions.TargetUserId значение TargetAccount
1474 Объявляет — const EOS_HPresence PresenceHandle = EOS_Platform_GetPresenceInterface(Platform);
1475 Если (!EOS_Presence_HasPresence(PresenceHandle, &HasPresenceOptions))
1477   Вызывает UE_LOG_EOSSDK_INFO("Presence (None)")
1478   Завершает вызов без значения
1481 Объявляет — EOS_Presence_CopyPresenceOptions CopyPresenceOptions;
1482 Записывает в CopyPresenceOptions.ApiVersion значение 3
1483 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_COPYPRESENCE_API_LATEST, 3)
1484 Записывает в CopyPresenceOptions.LocalUserId значение LoggedInAccount
1485 Записывает в CopyPresenceOptions.TargetUserId значение TargetAccount
1487 Объявляет — EOS_Presence_Info* PresenceInfo;
1488 Объявляет — EOS_EResult Result = EOS_Presence_CopyPresence(PresenceHandle, &CopyPresenceOptions, &PresenceInfo);
1489 Если (Result == EOS_EResult::EOS_Success)
1491   Вызывает UE_LOG_EOSSDK_INFO("Presence")
1492   Операция — Indent++
1493   Вызывает UE_LOG_EOSSDK_INFO("Status=%s", LexToString(PresenceInfo->Status))
1494   Вызывает UE_LOG_EOSSDK_INFO("ProductId=%s", UTF8_TO_TCHAR(PresenceInfo->ProductId))
1495   Вызывает UE_LOG_EOSSDK_INFO("ProductName=%s", UTF8_TO_TCHAR(PresenceInfo->ProductName))
1496   Вызывает UE_LOG_EOSSDK_INFO("ProductVersion=%s", UTF8_TO_TCHAR(PresenceInfo->ProductVersion))
1497   Вызывает UE_LOG_EOSSDK_INFO("Platform=%s", UTF8_TO_TCHAR(PresenceInfo->Platform))
1498   Вызывает UE_LOG_EOSSDK_INFO("IntegratedPlatform=%s", UTF8_TO_TCHAR(PresenceInfo->IntegratedPlatform))
1499   Вызывает UE_LOG_EOSSDK_INFO("RichText=%s", UTF8_TO_TCHAR(PresenceInfo->RichText))
1500   Вызывает UE_LOG_EOSSDK_INFO("RecordsCount=%d", PresenceInfo->RecordsCount)
1501   Операция — Indent++
1502   Цикл — for (int32_t Index = 0; Index < PresenceInfo->RecordsCount; Index++)
1504     Вызывает UE_LOG_EOSSDK_INFO("Key=%s Value=%s", UTF8_TO_TCHAR(PresenceInfo->Records[Index].Key), UTF8_TO_TCHAR(PresenceInfo->Records[Index].Value))
1506   Операция — Indent--
1507   Операция — Indent--
1509   Вызывает EOS_Presence_Info_Release(PresenceInfo)
1511 Иначе
1513   Вызывает UE_LOG_EOSSDK_INFO("Presence (EOS_Presence_CopyPresence failed: %s)", *LexToString(Result))
```

<a id="sym-537219"></a>

## FEOSSDKManager::LogFriendsInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1517 · function

```
void FEOSSDKManager::LogFriendsInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,int32 Indent) const
```

AST · строки 1517–1553

```
1519 Объявляет — EOS_Friends_GetFriendsCountOptions FriendsCountOptions;
1520 Записывает в FriendsCountOptions.ApiVersion значение 1
1521 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETFRIENDSCOUNT_API_LATEST, 1)
1522 Записывает в FriendsCountOptions.LocalUserId значение LoggedInAccount
1524 Объявляет — const EOS_HFriends FriendsHandle = EOS_Platform_GetFriendsInterface(Platform);
1525 Объявляет — const int32_t FriendsCount = EOS_Friends_GetFriendsCount(FriendsHandle, &FriendsCountOptions);
1526 Вызывает UE_LOG_EOSSDK_INFO("Friends=%d", FriendsCount)
1528 Объявляет — EOS_Friends_GetFriendAtIndexOptions FriendAtIndexOptions;
1529 Записывает в FriendAtIndexOptions.ApiVersion значение 1
1530 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETFRIENDATINDEX_API_LATEST, 1)
1531 Записывает в FriendAtIndexOptions.LocalUserId значение LoggedInAccount
1533 Цикл — for (int32_t FriendIndex = 0; FriendIndex < FriendsCount; FriendIndex++)
1535   Записывает в FriendAtIndexOptions.Index значение FriendIndex
1536   Объявляет — const EOS_EpicAccountId FriendId = EOS_Friends_GetFriendAtIndex(FriendsHandle, &FriendAtIndexOptions);
1537   Вызывает UE_LOG_EOSSDK_INFO("Friend=%d", FriendIndex)
1538   Операция — Indent++
1540   Объявляет — EOS_Friends_GetStatusOptions GetStatusOptions;
1541   Записывает в GetStatusOptions.ApiVersion значение 1
1542   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETSTATUS_API_LATEST, 1)
1543   Записывает в GetStatusOptions.LocalUserId значение LoggedInAccount
1544   Записывает в GetStatusOptions.TargetUserId значение FriendId
1546   Объявляет — const EOS_EFriendsStatus FriendStatus = EOS_Friends_GetStatus(FriendsHandle, &GetStatusOptions);
1547   Вызывает UE_LOG_EOSSDK_INFO("FriendStatus=%s", LexToString(FriendStatus))
1549   Вызывает LogUserInfo(Platform, LoggedInAccount, FriendId, Indent)
1550   Вызывает LogPresenceInfo(Platform, LoggedInAccount, FriendId, Indent)
1551   Операция — Indent--
```

<a id="sym-537220"></a>

## FEOSSDKManager::LogConnectInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1555 · function

```
void FEOSSDKManager::LogConnectInfo(const EOS_HPlatform Platform,const EOS_ProductUserId LoggedInAccount,int32 Indent) const
```

AST · строки 1555–1623

```
1557 Вызывает UE_LOG_EOSSDK_INFO("ProductUserId=%s", *LexToString(LoggedInAccount))
1559 Объявляет — const EOS_HConnect ConnectHandle = EOS_Platform_GetConnectInterface(Platform);
1560 Вызывает UE_LOG_EOSSDK_INFO("LoginStatus=%s", LexToString(EOS_Connect_GetLoginStatus(ConnectHandle, LoggedInAccount)))
1562 Объявляет — EOS_EResult Result;
1564 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1565   Объявляет — EOS_Connect_CopyIdTokenOptions CopyIdTokenOptions;
1566   Записывает в CopyIdTokenOptions.ApiVersion значение 1
1567   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_COPYIDTOKEN_API_LATEST, 1)
1568   Записывает в CopyIdTokenOptions.LocalUserId значение LoggedInAccount
1570   Объявляет — EOS_Connect_IdToken* IdToken;
1571   Записывает в Result значение EOS_Connect_CopyIdToken(ConnectHandle, &CopyIdTokenOptions, &IdToken)
1572   Если (Result == EOS_EResult::EOS_Success)
1574     Вызывает UE_LOG_EOSSDK_INFO("IdToken=%s", UTF8_TO_TCHAR(IdToken->JsonWebToken))
1575     Вызывает EOS_Connect_IdToken_Release(IdToken)
1577   Иначе
1579     Вызывает UE_LOG_EOSSDK_INFO("IdToken (EOS_Connect_CopyIdToken failed: %s)", *LexToString(Result))
1583 Объявляет — EOS_Connect_GetProductUserExternalAccountCountOptions ExternalAccountCountOptions;
1584 Записывает в ExternalAccountCountOptions.ApiVersion значение 1
1585 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_GETPRODUCTUSEREXTERNALACCOUNTCOUNT_API_LATEST, 1)
1586 Записывает в ExternalAccountCountOptions.TargetUserId значение LoggedInAccount
1588 Объявляет — const uint32_t ExternalAccountCount = EOS_Connect_GetProductUserExternalAccountCount(ConnectHandle, &ExternalAccountCountOptions);
1589 Вызывает UE_LOG_EOSSDK_INFO("ExternalAccounts=%d", ExternalAccountCount)
1591 Объявляет — EOS_Connect_CopyProductUserExternalAccountByIndexOptions ExternalAccountByIndexOptions;
1592 Записывает в ExternalAccountByIndexOptions.ApiVersion значение 1
1593 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_COPYPRODUCTUSEREXTERNALACCOUNTBYINDEX_API_LATEST, 1)
1594 Записывает в ExternalAccountByIndexOptions.TargetUserId значение LoggedInAccount
1596 Цикл — for (uint32_t ExternalAccountIndex = 0; ExternalAccountIndex < ExternalAccountCount; ExternalAccountIndex++)
1598   Вызывает UE_LOG_EOSSDK_INFO("ExternalAccount=%u", ExternalAccountIndex)
1599   Операция — Indent++
1601   Записывает в ExternalAccountByIndexOptions.ExternalAccountInfoIndex значение ExternalAccountIndex
1602   Объявляет — EOS_Connect_ExternalAccountInfo* ExternalAccountInfo;
1603   Записывает в Result значение EOS_Connect_CopyProductUserExternalAccountByIndex(ConnectHandle, &ExternalAccountByIndexOptions, &ExternalAccountInfo)
1604   Если (Result == EOS_EResult::EOS_Success)
1606     Вызывает UE_LOG_EOSSDK_INFO("ExternalAccountInfo")
1607     Операция — Indent++
1608     Вызывает UE_LOG_EOSSDK_INFO("DisplayName=%s", UTF8_TO_TCHAR(ExternalAccountInfo->DisplayName))
1609     Вызывает UE_LOG_EOSSDK_INFO("AccountId=%s", UTF8_TO_TCHAR(ExternalAccountInfo->AccountId))
1610     Вызывает UE_LOG_EOSSDK_INFO("AccountIdType=%s", LexToString(ExternalAccountInfo->AccountIdType))
1611     Вызывает UE_LOG_EOSSDK_INFO("LastLoginTime=%lld", ExternalAccountInfo->LastLoginTime)
1612     Операция — Indent--
1614     Вызывает EOS_Connect_ExternalAccountInfo_Release(ExternalAccountInfo)
1616   Иначе
1618     Вызывает UE_LOG_EOSSDK_INFO("ExternalAccountInfo (EOS_Connect_CopyProductUserExternalAccountByIndex failed: %s)", *LexToString(Result))
1621   Операция — Indent--
```

<a id="sym-537221"></a>

## FEOSSDKManager::AddCallbackObject

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1625 · function

```
void FEOSSDKManager::AddCallbackObject(TUniquePtr<FCallbackBase> CallbackObj)
```

AST · строки 1625–1628

```
1627 Вызывает CallbackObjects.Emplace(MoveTemp(CallbackObj))
```

<a id="sym-537222"></a>

## FEOSSDKManager::GetFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1630 · function

```
TSharedRef<IEOSFastTickLock> FEOSSDKManager::GetFastTickLock()
```

AST с фрагментами · строки 1630–1643

```
1632 Если (TSharedPtr<IEOSFastTickLock> ExistingLock = FastTickLock.Pin())
1634   Возвращает ExistingLock.ToSharedRef()
1636 Вызывает CSV_TRACE_REGION_BEGIN(TEXT("HighPriorityEosLock"), TEXT("OnlineTick"))
1637 Объявляет — TSharedRef<IEOSFastTickLock> NewLock = MakeShared<FEOSFastTickLock>();
1638 Записывает в FastTickLock значение NewLock
1640 Вызывает SetupTicker()
1642 Возвращает NewLock
```

<a id="sym-537223"></a>

## FEOSPlatformHandle::~FEOSPlatformHandle

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1645 · function

```
FEOSPlatformHandle::~FEOSPlatformHandle()
```

Передаёт управление Manager.ReleasePlatform с аргументами PlatformHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1645–1648

```
1647 Вызывает Manager.ReleasePlatform(PlatformHandle)
```

<a id="sym-537224"></a>

## FEOSPlatformHandle::Tick

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1650 · function

```
void FEOSPlatformHandle::Tick()
```

AST · строки 1650–1656

```
1652 Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
1653 Вызывает QUICK_SCOPE_CYCLE_COUNTER(FEOSPlatformHandle_Tick)
1654 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSSDK)
1655 Вызывает EOS_Platform_Tick(PlatformHandle)
```

<a id="sym-537225"></a>

## FEOSPlatformHandle::GetFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1658 · function

```
TSharedRef<IEOSFastTickLock> FEOSPlatformHandle::GetFastTickLock()
```

Возвращает результат Manager.GetFastTickLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1658–1661

```
1660 Возвращает Manager.GetFastTickLock()
```

<a id="sym-537226"></a>

## FEOSPlatformHandle::GetConfigName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1663 · function

```
FString FEOSPlatformHandle::GetConfigName() const
```

AST · строки 1663–1666

```
1665 Возвращает ConfigName
```

<a id="sym-537227"></a>

## FEOSPlatformHandle::GetOverrideCountryCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1668 · function

```
FString FEOSPlatformHandle::GetOverrideCountryCode() const
```

Возвращает результат Manager.GetOverrideCountryCode с аргументами PlatformHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1668–1671

```
1670 Возвращает Manager.GetOverrideCountryCode(PlatformHandle)
```

<a id="sym-537228"></a>

## FEOSPlatformHandle::GetOverrideLocaleCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1673 · function

```
FString FEOSPlatformHandle::GetOverrideLocaleCode() const
```

Возвращает результат Manager.GetOverrideLocaleCode с аргументами PlatformHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1673–1676

```
1675 Возвращает Manager.GetOverrideLocaleCode(PlatformHandle)
```

<a id="sym-537229"></a>

## FEOSPlatformHandle::LogInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1678 · function

```
void FEOSPlatformHandle::LogInfo(int32 Indent) const
```

Передаёт управление Manager.LogPlatformInfo с аргументами PlatformHandle, Indent. Сам вызов записан как отдельная инструкция.

AST · строки 1678–1681

```
1680 Вызывает Manager.LogPlatformInfo(PlatformHandle, Indent)
```

<a id="sym-537230"></a>

## FEOSPlatformHandle::LogAuthInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1683 · function

```
void FEOSPlatformHandle::LogAuthInfo(const EOS_EpicAccountId LoggedInAccount,int32 Indent) const
```

Передаёт управление Manager.LogAuthInfo с аргументами PlatformHandle, LoggedInAccount, Indent. Сам вызов записан как отдельная инструкция.

AST · строки 1683–1686

```
1685 Вызывает Manager.LogAuthInfo(PlatformHandle, LoggedInAccount, Indent)
```

<a id="sym-537231"></a>

## FEOSPlatformHandle::LogUserInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1688 · function

```
void FEOSPlatformHandle::LogUserInfo(const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent) const
```

Передаёт управление Manager.LogUserInfo с аргументами PlatformHandle, LoggedInAccount, TargetAccount, Indent. Сам вызов записан как отдельная инструкция.

AST · строки 1688–1691

```
1690 Вызывает Manager.LogUserInfo(PlatformHandle, LoggedInAccount, TargetAccount, Indent)
```

<a id="sym-537232"></a>

## FEOSPlatformHandle::LogPresenceInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1693 · function

```
void FEOSPlatformHandle::LogPresenceInfo(const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent) const
```

Передаёт управление Manager.LogPresenceInfo с аргументами PlatformHandle, LoggedInAccount, TargetAccount, Indent. Сам вызов записан как отдельная инструкция.

AST · строки 1693–1696

```
1695 Вызывает Manager.LogPresenceInfo(PlatformHandle, LoggedInAccount, TargetAccount, Indent)
```

<a id="sym-537233"></a>

## FEOSPlatformHandle::LogFriendsInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1698 · function

```
void FEOSPlatformHandle::LogFriendsInfo(const EOS_EpicAccountId LoggedInAccount,int32 Indent) const
```

Передаёт управление Manager.LogFriendsInfo с аргументами PlatformHandle, LoggedInAccount, Indent. Сам вызов записан как отдельная инструкция.

AST · строки 1698–1701

```
1700 Вызывает Manager.LogFriendsInfo(PlatformHandle, LoggedInAccount, Indent)
```

<a id="sym-537234"></a>

## FEOSPlatformHandle::LogConnectInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1703 · function

```
void FEOSPlatformHandle::LogConnectInfo(const EOS_ProductUserId LoggedInAccount,int32 Indent) const
```

Передаёт управление Manager.LogConnectInfo с аргументами PlatformHandle, LoggedInAccount, Indent. Сам вызов записан как отдельная инструкция.

AST · строки 1703–1706

```
1705 Вызывает Manager.LogConnectInfo(PlatformHandle, LoggedInAccount, Indent)
```

<a id="sym-537235"></a>

## FEOSFastTickLock::~FEOSFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.cpp, строка 1708 · function

```
FEOSFastTickLock::~FEOSFastTickLock()
```

AST с фрагментами · строки 1708–1716

```
1710 Если (FEOSSDKManager* Manager = static_cast<FEOSSDKManager*>(IEOSSDKManager::Get()))
1712   Вызывает CSV_TRACE_REGION_END(TEXT("HighPriorityEosLock"), TEXT("OnlineTick")) Manager->FastTickLock.Reset()
1714   Вызывает Manager->SetupTicker()
```

<a id="sym-537236"></a>

## FEOSSDKManager::FEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 37 · prototype

```
FEOSSDKManager::FEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537168)

<a id="sym-537237"></a>

## FEOSSDKManager::~FEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 38 · prototype

```
FEOSSDKManager::~FEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537169)

<a id="sym-537238"></a>

## FEOSSDKManager::IsInitialized

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 41 · function

```
bool FEOSSDKManager::IsInitialized() const
```

AST · строки 41–41

```
41 Возвращает bInitialized
```

<a id="sym-537239"></a>

## FEOSSDKManager::GetPlatformConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 43 · prototype

```
const FEOSSDKPlatformConfig * FEOSSDKManager::GetPlatformConfig(const FString & PlatformConfigName,bool bLoadIfMissing=false)
```

[Разбор связанной реализации](symbols-0538.md#sym-537171)

<a id="sym-537240"></a>

## FEOSSDKManager::AddPlatformConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 44 · prototype

```
bool FEOSSDKManager::AddPlatformConfig(const FEOSSDKPlatformConfig & PlatformConfig,bool bOverwriteExistingConfig=false)
```

[Разбор связанной реализации](symbols-0538.md#sym-537172)

<a id="sym-537241"></a>

## FEOSSDKManager::GetDefaultPlatformConfigName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 45 · prototype

```
const FString & FEOSSDKManager::GetDefaultPlatformConfigName()
```

[Разбор связанной реализации](symbols-0538.md#sym-537173)

<a id="sym-537242"></a>

## FEOSSDKManager::SetDefaultPlatformConfigName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 46 · prototype

```
void FEOSSDKManager::SetDefaultPlatformConfigName(const FString & PlatformConfigName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537174)

<a id="sym-537243"></a>

## FEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 48 · prototype

```
IEOSPlatformHandlePtr FEOSSDKManager::CreatePlatform(const FString & PlatformConfigName,FName InstanceName=NAME_None)
```

[Разбор связанной реализации](symbols-0538.md#sym-537180)

<a id="sym-537244"></a>

## FEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 49 · prototype

```
IEOSPlatformHandlePtr FEOSSDKManager::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537182)

<a id="sym-537245"></a>

## FEOSSDKManager::GetActivePlatforms

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 50 · prototype

```
TArray<IEOSPlatformHandlePtr> FEOSSDKManager::GetActivePlatforms()
```

[Разбор связанной реализации](symbols-0538.md#sym-537183)

<a id="sym-537246"></a>

## FEOSSDKManager::GetSDKVersion

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 52 · prototype

```
FString FEOSSDKManager::GetSDKVersion() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537200)

<a id="sym-537247"></a>

## FEOSSDKManager::GetProductName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 53 · prototype

```
FString FEOSSDKManager::GetProductName() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537201)

<a id="sym-537248"></a>

## FEOSSDKManager::GetProductVersion

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 54 · prototype

```
FString FEOSSDKManager::GetProductVersion() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537202)

<a id="sym-537249"></a>

## FEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 55 · prototype

```
FString FEOSSDKManager::GetCacheDirBase() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537203)

<a id="sym-537250"></a>

## FEOSSDKManager::GetOverrideCountryCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 56 · prototype

```
FString FEOSSDKManager::GetOverrideCountryCode(const EOS_HPlatform Platform) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537204)

<a id="sym-537251"></a>

## FEOSSDKManager::GetOverrideLocaleCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 57 · prototype

```
FString FEOSSDKManager::GetOverrideLocaleCode(const EOS_HPlatform Platform) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537205)

<a id="sym-537252"></a>

## FEOSSDKManager::LogInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 59 · prototype

```
void FEOSSDKManager::LogInfo(int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537214)

<a id="sym-537253"></a>

## FEOSSDKManager::LogPlatformInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 60 · prototype

```
void FEOSSDKManager::LogPlatformInfo(const EOS_HPlatform Platform,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537215)

<a id="sym-537254"></a>

## FEOSSDKManager::LogAuthInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 61 · prototype

```
void FEOSSDKManager::LogAuthInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537216)

<a id="sym-537255"></a>

## FEOSSDKManager::LogUserInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 62 · prototype

```
void FEOSSDKManager::LogUserInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537217)

<a id="sym-537256"></a>

## FEOSSDKManager::LogPresenceInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 63 · prototype

```
void FEOSSDKManager::LogPresenceInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537218)

<a id="sym-537257"></a>

## FEOSSDKManager::LogFriendsInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 64 · prototype

```
void FEOSSDKManager::LogFriendsInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537219)

<a id="sym-537258"></a>

## FEOSSDKManager::LogConnectInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 65 · prototype

```
void FEOSSDKManager::LogConnectInfo(const EOS_HPlatform Platform,const EOS_ProductUserId LoggedInAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537220)

<a id="sym-537259"></a>

## FEOSSDKManager::AddCallbackObject

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 67 · prototype

```
void FEOSSDKManager::AddCallbackObject(TUniquePtr<class FCallbackBase> CallbackObj)
```

[Разбор связанной реализации](symbols-0538.md#sym-537221)

<a id="sym-537260"></a>

## FEOSSDKManager::GetFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 69 · prototype

```
TSharedRef<IEOSFastTickLock> FEOSSDKManager::GetFastTickLock()
```

[Разбор связанной реализации](symbols-0538.md#sym-537222)

<a id="sym-537261"></a>

## FEOSSDKManager::Initialize

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 72 · prototype

```
EOS_EResult FEOSSDKManager::Initialize()
```

[Разбор связанной реализации](symbols-0538.md#sym-537170)

<a id="sym-537262"></a>

## FEOSSDKManager::Shutdown

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 73 · prototype

```
void FEOSSDKManager::Shutdown()
```

[Разбор связанной реализации](symbols-0538.md#sym-537208)

<a id="sym-537263"></a>

## FEOSSDKManager::Exec_Runtime

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 77 · prototype

```
bool FEOSSDKManager::Exec_Runtime(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0538.md#sym-537213)

Комментарий исходника

```
Begin FSelfRegisteringExec
```

<a id="sym-537264"></a>

## FEOSSDKManager::EOSInitialize

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 80 · prototype

```
EOS_EResult FEOSSDKManager::EOSInitialize(EOS_InitializeOptions & Options)
```

[Разбор связанной реализации](symbols-0538.md#sym-537212)

<a id="sym-537265"></a>

## FEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 81 · prototype

```
IEOSPlatformHandlePtr FEOSSDKManager::CreatePlatform(const FEOSSDKPlatformConfig & PlatformConfig,EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537181)

<a id="sym-537266"></a>

## FEOSSDKManager::Tick

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 82 · prototype

```
bool FEOSSDKManager::Tick(float)
```

[Разбор связанной реализации](symbols-0538.md#sym-537195)

<a id="sym-537267"></a>

## FEOSSDKManager::GetIntegratedPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 83 · prototype

```
const void * FEOSSDKManager::GetIntegratedPlatformOptions()
```

[Разбор связанной реализации](symbols-0538.md#sym-537176)

<a id="sym-537268"></a>

## FEOSSDKManager::GetIntegratedPlatformType

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 84 · prototype

```
EOS_IntegratedPlatformType FEOSSDKManager::GetIntegratedPlatformType()
```

[Разбор связанной реализации](symbols-0538.md#sym-537177)

<a id="sym-537269"></a>

## FEOSSDKManager::OnBackBufferReady_RenderThread

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 88 · prototype

```
void FEOSSDKManager::OnBackBufferReady_RenderThread(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0538.md#sym-537187)

Комментарий исходника

```
Provided to `OnBackBufferReadyToPresent` to get access to the render thread.
```

<a id="sym-537270"></a>

## FEOSSDKManager::IsRenderReady

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 93 · prototype

```
bool FEOSSDKManager::IsRenderReady()
```

[Разбор связанной реализации](symbols-0538.md#sym-537190)

Комментарий исходника

```
Check that the overlay is ready to be rendered.
This will also add the Back Buffer Ready To Present handler.
```

<a id="sym-537271"></a>

## FEOSSDKManager::OnDisplaySettingsUpdated

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 96 · prototype

```
void FEOSSDKManager::OnDisplaySettingsUpdated(const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0538.md#sym-537192)

<a id="sym-537272"></a>

## FEOSSDKManager::RegisterDisplaySettingsUpdatedCallback

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 97 · prototype

```
void FEOSSDKManager::RegisterDisplaySettingsUpdatedCallback(const EOS_HPlatform PlatformHandle)
```

[Разбор связанной реализации](symbols-0538.md#sym-537193)

<a id="sym-537273"></a>

## FEOSSDKManager::SetInvokeOverlayButton

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 99 · prototype

```
void FEOSSDKManager::SetInvokeOverlayButton(const EOS_HPlatform PlatformHandle)
```

[Разбор связанной реализации](symbols-0538.md#sym-537191)

<a id="sym-537274"></a>

## FEOSSDKManager::ApplyOverlayPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 100 · prototype

```
void FEOSSDKManager::ApplyOverlayPlatformOptions(EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537194)

<a id="sym-537275"></a>

## FEOSSDKManager::CreateIntegratedPlatformOptionsContainer

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 101 · prototype

```
EOS_HIntegratedPlatformOptionsContainer FEOSSDKManager::CreateIntegratedPlatformOptionsContainer()
```

[Разбор связанной реализации](symbols-0538.md#sym-537175)

<a id="sym-537276"></a>

## FEOSSDKManager::ApplyIntegratedPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 102 · prototype

```
void FEOSSDKManager::ApplyIntegratedPlatformOptions(EOS_HIntegratedPlatformOptionsContainer & Container)
```

[Разбор связанной реализации](symbols-0538.md#sym-537178)

<a id="sym-537277"></a>

## FEOSSDKManager::ApplySystemSpecificOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 103 · prototype

```
void FEOSSDKManager::ApplySystemSpecificOptions(const void * & SystemSpecificOptions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537179)

<a id="sym-537278"></a>

## FEOSSDKManager::CallUIPrePresent

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 104 · prototype

```
void FEOSSDKManager::CallUIPrePresent(const EOS_UI_PrePresentOptions & Options)
```

[Разбор связанной реализации](symbols-0538.md#sym-537189)

<a id="sym-537279"></a>

## FEOSSDKManager::ConvertNetworkStatus

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 106 · prototype

```
EOS_ENetworkStatus FEOSSDKManager::ConvertNetworkStatus(ENetworkConnectionStatus Status)
```

[Разбор связанной реализации](symbols-0538.md#sym-537196)

<a id="sym-537280"></a>

## FEOSSDKManager::OnNetworkConnectionStatusChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 107 · prototype

```
void FEOSSDKManager::OnNetworkConnectionStatusChanged(ENetworkConnectionStatus LastConnectionState,ENetworkConnectionStatus ConnectionState)
```

[Разбор связанной реализации](symbols-0538.md#sym-537197)

<a id="sym-537281"></a>

## FEOSSDKManager::OnApplicationStatusChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 108 · prototype

```
void FEOSSDKManager::OnApplicationStatusChanged(EOS_EApplicationStatus ApplicationStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537198)

<a id="sym-537282"></a>

## FEOSSDKManager::OnConfigSectionsChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 114 · prototype

```
void FEOSSDKManager::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537184)

<a id="sym-537283"></a>

## FEOSSDKManager::LoadConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 115 · prototype

```
void FEOSSDKManager::LoadConfig()
```

[Разбор связанной реализации](symbols-0538.md#sym-537185)

<a id="sym-537284"></a>

## FEOSSDKManager::ReleasePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 116 · prototype

```
void FEOSSDKManager::ReleasePlatform(EOS_HPlatform PlatformHandle)
```

[Разбор связанной реализации](symbols-0538.md#sym-537206)

<a id="sym-537285"></a>

## FEOSSDKManager::ReleaseReleasedPlatforms

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 117 · prototype

```
void FEOSSDKManager::ReleaseReleasedPlatforms()
```

[Разбор связанной реализации](symbols-0538.md#sym-537207)

<a id="sym-537286"></a>

## FEOSSDKManager::SetupTicker

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 118 · prototype

```
void FEOSSDKManager::SetupTicker()
```

[Разбор связанной реализации](symbols-0538.md#sym-537186)

<a id="sym-537287"></a>

## FEOSSDKManager::OnLogVerbosityChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 119 · prototype

```
void FEOSSDKManager::OnLogVerbosityChanged(const FLogCategoryName & CategoryName,ELogVerbosity::Type OldVerbosity,ELogVerbosity::Type NewVerbosity)
```

[Разбор связанной реализации](symbols-0538.md#sym-537199)

<a id="sym-537288"></a>

## FEOSSDKManager::LoadSDKHandle

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 122 · prototype

```
void FEOSSDKManager::LoadSDKHandle()
```

[Разбор связанной реализации](symbols-0538.md#sym-537166)

<a id="sym-537289"></a>

## FEOSPlatformHandle::FEOSPlatformHandle

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 173 · function

```
FEOSPlatformHandle::FEOSPlatformHandle(FEOSSDKManager & InManager,EOS_HPlatform InPlatformHandle)
```

AST · строки 173–176

```
174 Инициализирует — : IEOSPlatformHandle(InPlatformHandle), Manager(InManager)
175 Пустое тело функции.
```

<a id="sym-537290"></a>

## FEOSPlatformHandle::~FEOSPlatformHandle

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 178 · prototype

```
FEOSPlatformHandle::~FEOSPlatformHandle()
```

[Разбор связанной реализации](symbols-0538.md#sym-537223)

<a id="sym-537291"></a>

## FEOSPlatformHandle::Tick

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 179 · prototype

```
void FEOSPlatformHandle::Tick()
```

[Разбор связанной реализации](symbols-0538.md#sym-537224)

<a id="sym-537292"></a>

## FEOSPlatformHandle::GetFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 180 · prototype

```
TSharedRef<IEOSFastTickLock> FEOSPlatformHandle::GetFastTickLock()
```

[Разбор связанной реализации](symbols-0538.md#sym-537225)

<a id="sym-537293"></a>

## FEOSPlatformHandle::GetConfigName

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 182 · prototype

```
FString FEOSPlatformHandle::GetConfigName() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537226)

<a id="sym-537294"></a>

## FEOSPlatformHandle::GetOverrideCountryCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 183 · prototype

```
FString FEOSPlatformHandle::GetOverrideCountryCode() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537227)

<a id="sym-537295"></a>

## FEOSPlatformHandle::GetOverrideLocaleCode

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 184 · prototype

```
FString FEOSPlatformHandle::GetOverrideLocaleCode() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537228)

<a id="sym-537296"></a>

## FEOSPlatformHandle::LogInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 186 · prototype

```
void FEOSPlatformHandle::LogInfo(int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537229)

<a id="sym-537297"></a>

## FEOSPlatformHandle::LogAuthInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 187 · prototype

```
void FEOSPlatformHandle::LogAuthInfo(const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537230)

<a id="sym-537298"></a>

## FEOSPlatformHandle::LogUserInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 188 · prototype

```
void FEOSPlatformHandle::LogUserInfo(const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537231)

<a id="sym-537299"></a>

## FEOSPlatformHandle::LogPresenceInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 189 · prototype

```
void FEOSPlatformHandle::LogPresenceInfo(const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537232)

<a id="sym-537300"></a>

## FEOSPlatformHandle::LogFriendsInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 190 · prototype

```
void FEOSPlatformHandle::LogFriendsInfo(const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537233)

<a id="sym-537301"></a>

## FEOSPlatformHandle::LogConnectInfo

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 191 · prototype

```
void FEOSPlatformHandle::LogConnectInfo(const EOS_ProductUserId LoggedInAccount,int32 Indent=0) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537234)

<a id="sym-537302"></a>

## FEOSFastTickLock::~FEOSFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSDKManager.h, строка 202 · prototype

```
FEOSFastTickLock::~FEOSFastTickLock()
```

[Разбор связанной реализации](symbols-0538.md#sym-537235)

<a id="sym-537303"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogEOSSDK)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-537304"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogEOSShared)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-537305"></a>

## LexToUtf8String

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 28 · function

```
UE_AUTORTFM_ALWAYS_OPEN const char * LexToUtf8String(const EOS_EResult EosResult)
```

Возвращает результат EOS_EResult_ToString с аргументами EosResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает EOS_EResult_ToString(EosResult)
```

<a id="sym-537306"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 33 · function

```
FString LexToString(const EOS_EResult EosResult)
```

AST · строки 33–36

```
35 Возвращает FString(UTF8_TO_TCHAR(LexToUtf8String(EosResult)))
```

<a id="sym-537307"></a>

## ProductUserIdToUtf8String

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 39 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool ProductUserIdToUtf8String(const EOS_ProductUserId UserId,char * ProductIdString,int32_t BufferSize)
```

AST · строки 39–44

```
41 Возвращает EOS_ProductUserId_IsValid(UserId) == EOS_TRUE && EOS_ProductUserId_ToString(UserId, ProductIdString, &BufferSize) == EOS_EResult::EOS_Success
```

<a id="sym-537308"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 46 · function

```
FString LexToString(const EOS_ProductUserId UserId)
```

AST · строки 46–59

```
48 Объявляет — FString Result;
50 Объявляет — char ProductUserIdString[EOS_PRODUCTUSERID_MAX_LENGTH + 1];
51 Записывает в ProductUserIdString[0] значение '\0'
53 Если (ProductUserIdToUtf8String(UserId, ProductUserIdString, sizeof(ProductUserIdString)))
55   Записывает в Result значение UTF8_TO_TCHAR(ProductUserIdString)
58 Возвращает Result
```

<a id="sym-537309"></a>

## ProductUserIdFromUtf8String

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 62 · function

```
UE_AUTORTFM_ALWAYS_OPEN EOS_ProductUserId ProductUserIdFromUtf8String(const char * Utf8String)
```

Возвращает результат EOS_ProductUserId_FromString с аргументами Utf8String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает EOS_ProductUserId_FromString(Utf8String)
```

<a id="sym-537310"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 67 · function

```
void LexFromString(EOS_ProductUserId & UserId,const TCHAR * String)
```

AST · строки 67–70

```
69 Записывает в UserId значение ProductUserIdFromUtf8String(TCHAR_TO_UTF8(String))
```

<a id="sym-537311"></a>

## EpicAccountIdToUtf8String

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 73 · function

```
UE_AUTORTFM_ALWAYS_OPEN bool EpicAccountIdToUtf8String(const EOS_EpicAccountId AccountId,char * AccountIdString,int32_t BufferSize)
```

AST · строки 73–78

```
75 Возвращает EOS_EpicAccountId_IsValid(AccountId) == EOS_TRUE && EOS_EpicAccountId_ToString(AccountId, AccountIdString, &BufferSize) == EOS_EResult::EOS_Success
```

<a id="sym-537312"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 80 · function

```
FString LexToString(const EOS_EpicAccountId AccountId)
```

AST · строки 80–93

```
82 Объявляет — FString Result;
84 Объявляет — char AccountIdString[EOS_EPICACCOUNTID_MAX_LENGTH + 1];
85 Записывает в AccountIdString[0] значение '\0'
87 Если (EpicAccountIdToUtf8String(AccountId, AccountIdString, sizeof(AccountIdString)))
89   Записывает в Result значение UTF8_TO_TCHAR(AccountIdString)
92 Возвращает Result
```

<a id="sym-537313"></a>

## EpicAccountIdFromUtf8String

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 96 · function

```
UE_AUTORTFM_ALWAYS_OPEN EOS_EpicAccountId EpicAccountIdFromUtf8String(const char * Utf8String)
```

Возвращает результат EOS_EpicAccountId_FromString с аргументами Utf8String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает EOS_EpicAccountId_FromString(Utf8String)
```

<a id="sym-537314"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 101 · function

```
void LexFromString(EOS_EpicAccountId & AccountId,const TCHAR * String)
```

AST · строки 101–104

```
103 Записывает в AccountId значение EpicAccountIdFromUtf8String(TCHAR_TO_UTF8(String))
```

<a id="sym-537315"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 106 · function

```
const TCHAR * LexToString(const EOS_EApplicationStatus ApplicationStatus)
```

AST · строки 106–116

```
108 Выбор ветви — switch (ApplicationStatus)
110   Ветка EOS_EApplicationStatus::EOS_AS_BackgroundConstrained
110     Возвращает TEXT("BackgroundConstrained")
111   Ветка EOS_EApplicationStatus::EOS_AS_BackgroundUnconstrained
111     Возвращает TEXT("BackgroundUnconstrained")
112   Ветка EOS_EApplicationStatus::EOS_AS_BackgroundSuspended
112     Возвращает TEXT("BackgroundSuspended")
113   Ветка EOS_EApplicationStatus::EOS_AS_Foreground
113     Возвращает TEXT("Foreground")
114   Ветка default
114     Вызывает checkNoEntry()
114     Возвращает TEXT("Unknown")
```

<a id="sym-537316"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 118 · function

```
const TCHAR * LexToString(const EOS_EAuthTokenType AuthTokenType)
```

AST · строки 118–126

```
120 Выбор ветви — switch (AuthTokenType)
122   Ветка EOS_EAuthTokenType::EOS_ATT_Client
122     Возвращает TEXT("Client")
123   Ветка EOS_EAuthTokenType::EOS_ATT_User
123     Возвращает TEXT("User")
124   Ветка default
124     Вызывает checkNoEntry()
124     Возвращает TEXT("Unknown")
```

<a id="sym-537317"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 128 · function

```
const TCHAR * LexToString(const EOS_EDesktopCrossplayStatus DesktopCrossplayStatus)
```

AST · строки 128–143

```
130 Выбор ветви — switch (DesktopCrossplayStatus)
132   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_OK
132     Возвращает TEXT("OK")
133   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_ApplicationNotBootstrapped
133     Возвращает TEXT("ApplicationNotBootstrapped")
134   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_ServiceNotInstalled
134     Возвращает TEXT("ServiceNotInstalled")
135   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_ServiceStartFailed
135     Возвращает TEXT("ServiceStartFailed")
136   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_ServiceNotRunning
136     Возвращает TEXT("ServiceNotRunning")
137   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_OverlayDisabled
137     Возвращает TEXT("OverlayDisabled")
138   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_OverlayNotInstalled
138     Возвращает TEXT("OverlayNotInstalled")
139   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_OverlayTrustCheckFailed
139     Возвращает TEXT("OverlayTrustCheckFailed")
140   Ветка EOS_EDesktopCrossplayStatus::EOS_DCS_OverlayLoadFailed
140     Возвращает TEXT("OverlayLoadFailed")
141   Ветка default
141     Вызывает checkNoEntry()
141     Возвращает TEXT("Unknown")
```

<a id="sym-537318"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 145 · function

```
const TCHAR * LexToString(const EOS_EExternalAccountType ExternalAccountType)
```

AST · строки 145–165

```
147 Выбор ветви — switch (ExternalAccountType)
149   Ветка EOS_EExternalAccountType::EOS_EAT_EPIC
149     Возвращает TEXT("Epic")
150   Ветка EOS_EExternalAccountType::EOS_EAT_STEAM
150     Возвращает TEXT("Steam")
151   Ветка EOS_EExternalAccountType::EOS_EAT_PSN
151     Возвращает TEXT("PSN")
152   Ветка EOS_EExternalAccountType::EOS_EAT_XBL
152     Возвращает TEXT("XBL")
153   Ветка EOS_EExternalAccountType::EOS_EAT_DISCORD
153     Возвращает TEXT("Discord")
154   Ветка EOS_EExternalAccountType::EOS_EAT_GOG
154     Возвращает TEXT("GOG")
155   Ветка EOS_EExternalAccountType::EOS_EAT_NINTENDO
155     Возвращает TEXT("Nintendo")
156   Ветка EOS_EExternalAccountType::EOS_EAT_UPLAY
156     Возвращает TEXT("UPlay")
157   Ветка EOS_EExternalAccountType::EOS_EAT_OPENID
157     Возвращает TEXT("OpenID")
158   Ветка EOS_EExternalAccountType::EOS_EAT_APPLE
158     Возвращает TEXT("Apple")
159   Ветка EOS_EExternalAccountType::EOS_EAT_GOOGLE
159     Возвращает TEXT("Google")
160   Ветка EOS_EExternalAccountType::EOS_EAT_OCULUS
160     Возвращает TEXT("Oculus")
161   Ветка EOS_EExternalAccountType::EOS_EAT_ITCHIO
161     Возвращает TEXT("ItchIO")
162   Ветка EOS_EExternalAccountType::EOS_EAT_AMAZON
162     Возвращает TEXT("Amazon")
163   Ветка default
163     Вызывает checkNoEntry()
163     Возвращает TEXT("Unknown")
```

<a id="sym-537319"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 167 · function

```
const TCHAR * LexToString(const EOS_EFriendsStatus FriendStatus)
```

AST · строки 167–177

```
169 Выбор ветви — switch (FriendStatus)
171   Ветка default
171     Вызывает checkNoEntry()
172   Ветка EOS_EFriendsStatus::EOS_FS_NotFriends
172     Возвращает TEXT("NotFriends")
173   Ветка EOS_EFriendsStatus::EOS_FS_InviteSent
173     Возвращает TEXT("InviteSent")
174   Ветка EOS_EFriendsStatus::EOS_FS_InviteReceived
174     Возвращает TEXT("InviteReceived")
175   Ветка EOS_EFriendsStatus::EOS_FS_Friends
175     Возвращает TEXT("Friends")
```

<a id="sym-537320"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 179 · function

```
const TCHAR * LexToString(const EOS_ELoginStatus LoginStatus)
```

AST · строки 179–188

```
181 Выбор ветви — switch (LoginStatus)
183   Ветка EOS_ELoginStatus::EOS_LS_NotLoggedIn
183     Возвращает TEXT("NotLoggedIn")
184   Ветка EOS_ELoginStatus::EOS_LS_UsingLocalProfile
184     Возвращает TEXT("UsingLocalProfile")
185   Ветка EOS_ELoginStatus::EOS_LS_LoggedIn
185     Возвращает TEXT("LoggedIn")
186   Ветка default
186     Вызывает checkNoEntry()
186     Возвращает TEXT("Unknown")
```

<a id="sym-537321"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 190 · function

```
const TCHAR * LexToString(const EOS_ENetworkStatus NetworkStatus)
```

AST · строки 190–199

```
192 Выбор ветви — switch (NetworkStatus)
194   Ветка EOS_ENetworkStatus::EOS_NS_Disabled
194     Возвращает TEXT("Disabled")
195   Ветка EOS_ENetworkStatus::EOS_NS_Offline
195     Возвращает TEXT("Offline")
196   Ветка EOS_ENetworkStatus::EOS_NS_Online
196     Возвращает TEXT("Online")
197   Ветка default
197     Вызывает checkNoEntry()
197     Возвращает TEXT("Unknown")
```

<a id="sym-537322"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 201 · function

```
const TCHAR * LexToString(const EOS_Presence_EStatus PresenceStatus)
```

AST · строки 201–212

```
203 Выбор ветви — switch (PresenceStatus)
205   Ветка EOS_Presence_EStatus::EOS_PS_Offline
205     Возвращает TEXT("Offline")
206   Ветка EOS_Presence_EStatus::EOS_PS_Online
206     Возвращает TEXT("Online")
207   Ветка EOS_Presence_EStatus::EOS_PS_Away
207     Возвращает TEXT("Away")
208   Ветка EOS_Presence_EStatus::EOS_PS_ExtendedAway
208     Возвращает TEXT("ExtendedAway")
209   Ветка EOS_Presence_EStatus::EOS_PS_DoNotDisturb
209     Возвращает TEXT("DoNotDisturb")
210   Ветка default
210     Вызывает checkNoEntry()
210     Возвращает TEXT("Unknown")
```

<a id="sym-537323"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 214 · function

```
const TCHAR * LexToString(const EOS_EExternalCredentialType ExternalCredentialType)
```

AST · строки 214–240

```
216 Выбор ветви — switch (ExternalCredentialType)
218   Ветка EOS_EExternalCredentialType::EOS_ECT_AMAZON_ACCESS_TOKEN
218     Возвращает TEXT("AmazonAccessToken")
219   Ветка EOS_EExternalCredentialType::EOS_ECT_APPLE_ID_TOKEN
219     Возвращает TEXT("AppleIdToken")
220   Ветка EOS_EExternalCredentialType::EOS_ECT_DEVICEID_ACCESS_TOKEN
220     Возвращает TEXT("DeviceIdAccessToken")
221   Ветка EOS_EExternalCredentialType::EOS_ECT_DISCORD_ACCESS_TOKEN
221     Возвращает TEXT("DiscordAccessToken")
222   Ветка EOS_EExternalCredentialType::EOS_ECT_EPIC
222     Возвращает TEXT("Epic")
223   Ветка EOS_EExternalCredentialType::EOS_ECT_EPIC_ID_TOKEN
223     Возвращает TEXT("EpicIdToken")
224   Ветка EOS_EExternalCredentialType::EOS_ECT_GOG_SESSION_TICKET
224     Возвращает TEXT("GOGSessionTicket")
225   Ветка EOS_EExternalCredentialType::EOS_ECT_GOOGLE_ID_TOKEN
225     Возвращает TEXT("GoogleIdToken")
226   Ветка EOS_EExternalCredentialType::EOS_ECT_ITCHIO_JWT
226     Возвращает TEXT("ITCHIOJWT")
227   Ветка EOS_EExternalCredentialType::EOS_ECT_ITCHIO_KEY
227     Возвращает TEXT("ITCHIOKey")
228   Ветка EOS_EExternalCredentialType::EOS_ECT_NINTENDO_ID_TOKEN
228     Возвращает TEXT("NintendoIdToken")
229   Ветка EOS_EExternalCredentialType::EOS_ECT_NINTENDO_NSA_ID_TOKEN
229     Возвращает TEXT("NintendoNSAIdToken")
230   Ветка EOS_EExternalCredentialType::EOS_ECT_OCULUS_USERID_NONCE
230     Возвращает TEXT("OculusUserIdNonce")
231   Ветка EOS_EExternalCredentialType::EOS_ECT_OPENID_ACCESS_TOKEN
231     Возвращает TEXT("OpenIdAccessToken")
232   Ветка EOS_EExternalCredentialType::EOS_ECT_PSN_ID_TOKEN
232     Возвращает TEXT("PSNIdToken")
233   Ветка EOS_EExternalCredentialType::EOS_ECT_STEAM_APP_TICKET
233     Возвращает TEXT("SteamAppTicket")
234   Ветка EOS_EExternalCredentialType::EOS_ECT_STEAM_SESSION_TICKET
234     Возвращает TEXT("SteamSessionTicket")
235   Ветка EOS_EExternalCredentialType::EOS_ECT_UPLAY_ACCESS_TOKEN
235     Возвращает TEXT("UplayAccessToken")
236   Ветка EOS_EExternalCredentialType::EOS_ECT_VIVEPORT_USER_TOKEN
236     Возвращает TEXT("ViveportUserToken")
237   Ветка EOS_EExternalCredentialType::EOS_ECT_XBL_XSTS_TOKEN
237     Возвращает TEXT("XBLXSTSToken")
238   Ветка default
238     Вызывает checkNoEntry()
238     Возвращает TEXT("Unknown")
```

<a id="sym-537324"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 242 · function

```
const TCHAR * LexToString(const EOS_ERTCAudioInputStatus Status)
```

AST · строки 242–253

```
244 Выбор ветви — switch (Status)
246   Ветка EOS_ERTCAudioInputStatus::EOS_RTCAIS_Idle
246     Возвращает TEXT("EOS_RTCAIS_Idle")
247   Ветка EOS_ERTCAudioInputStatus::EOS_RTCAIS_Recording
247     Возвращает TEXT("EOS_RTCAIS_Recording")
248   Ветка EOS_ERTCAudioInputStatus::EOS_RTCAIS_RecordingSilent
248     Возвращает TEXT("EOS_RTCAIS_RecordingSilent")
249   Ветка EOS_ERTCAudioInputStatus::EOS_RTCAIS_RecordingDisconnected
249     Возвращает TEXT("EOS_RTCAIS_RecordingDisconnected")
250   Ветка EOS_ERTCAudioInputStatus::EOS_RTCAIS_Failed
250     Возвращает TEXT("EOS_RTCAIS_Failed")
251   Ветка default
251     Вызывает checkNoEntry()
251     Возвращает TEXT("Unknown")
```

<a id="sym-537325"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 255 · function

```
bool LexFromString(EOS_EExternalAccountType & OutEnum,const TCHAR * InString)
```

AST · строки 255–320

```
257 Если (FCString::Stricmp(InString, TEXT("Amazon")) == 0)
259   Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_AMAZON
261 Иначе
261   Если (FCString::Stricmp(InString, TEXT("Apple")) == 0)
263     Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_APPLE
265   Иначе
265     Если (FCString::Stricmp(InString, TEXT("Discord")) == 0)
267       Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_DISCORD
269     Иначе
269       Если (FCString::Stricmp(InString, TEXT("Epic")) == 0)
271         Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_EPIC
273       Иначе
273         Если (FCString::Stricmp(InString, TEXT("GOG")) == 0)
275           Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_GOG
277         Иначе
277           Если (FCString::Stricmp(InString, TEXT("Google")) == 0)
279             Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_GOOGLE
281           Иначе
281             Если (FCString::Stricmp(InString, TEXT("ItchIO")) == 0)
283               Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_ITCHIO
285             Иначе
285               Если (FCString::Stricmp(InString, TEXT("Nintendo")) == 0)
287                 Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_NINTENDO
289               Иначе
289                 Если (FCString::Stricmp(InString, TEXT("Oculus")) == 0)
291                   Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_OCULUS
293                 Иначе
293                   Если (FCString::Stricmp(InString, TEXT("OpenID")) == 0)
295                     Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_OPENID
297                   Иначе
297                     Если (FCString::Stricmp(InString, TEXT("PSN")) == 0)
299                       Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_PSN
301                     Иначе
301                       Если (FCString::Stricmp(InString, TEXT("Steam")) == 0)
303                         Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_STEAM
305                       Иначе
305                         Если (FCString::Stricmp(InString, TEXT("UPlay")) == 0)
307                           Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_UPLAY
309                         Иначе
309                           Если (FCString::Stricmp(InString, TEXT("XBL")) == 0)
311                             Записывает в OutEnum значение EOS_EExternalAccountType::EOS_EAT_XBL
313                           Иначе
315                             Вызывает checkNoEntry()
316                             Возвращает false
319 Возвращает true
```

<a id="sym-537326"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 322 · function

```
bool LexFromString(EOS_EAuthScopeFlags & OutEnum,const FStringView & InString)
```

AST · строки 322–365

```
324 Записывает в OutEnum значение EOS_EAuthScopeFlags::EOS_AS_NoFlags
325 Объявляет — bool bParsedOk = true;
327 Объявляет — using namespace UE::String;
328 Объявляет — const EParseTokensOptions ParseOptions = EParseTokensOptions::SkipEmpty | EParseTokensOptions::Trim;
329 Объявляет — auto ParseFunc = [&OutEnum, &bParsedOk](FStringView Token) { if (Token == TEXT("BasicProfile")) { OutEnum |= EOS_EAuthScopeFlags::EOS_AS_BasicProfile; } else if (Token == TEXT("FriendsList")) { OutEnum |= EOS_EAuthScopeFlags::EOS_AS_FriendsList; } else if (Token == TEXT("Presence")) { OutEnum |= EOS_EAuthScopeFlags::EOS_AS_Presence; } else if (Token == TEXT("FriendsManagement")) { OutEnum |= EOS_EAuthScopeFlags::EOS_AS_FriendsManagement; } else if (Token == TEXT("Email")) { OutEnum |= EOS_EAuthScopeFlags::EOS_AS_Email; } else if (Token == TEXT("Country")) { OutEnum |= EOS_EAuthScopeFlags::EOS_AS_Country; } else { checkNoEntry(); bParsedOk = false; } };
362 Вызывает ParseTokens(InString, TCHAR('|'), (TFunctionRef<void(FStringView)>)ParseFunc, ParseOptions)
364 Возвращает bParsedOk
```

<a id="sym-537327"></a>

## LexFromString::__anoncd4e42bd0102

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 330 · function

```
LexFromString::__anoncd4e42bd0102(FStringView Token)
```

Лямбда AST · строки 330–360

```
329 Захват лямбды — [&OutEnum, &bParsedOk]
331 Если (Token == TEXT("BasicProfile"))
333   Обновляет OutEnum операцией |= с EOS_EAuthScopeFlags::EOS_AS_BasicProfile
335 Иначе
335   Если (Token == TEXT("FriendsList"))
337     Обновляет OutEnum операцией |= с EOS_EAuthScopeFlags::EOS_AS_FriendsList
339   Иначе
339     Если (Token == TEXT("Presence"))
341       Обновляет OutEnum операцией |= с EOS_EAuthScopeFlags::EOS_AS_Presence
343     Иначе
343       Если (Token == TEXT("FriendsManagement"))
345         Обновляет OutEnum операцией |= с EOS_EAuthScopeFlags::EOS_AS_FriendsManagement
347       Иначе
347         Если (Token == TEXT("Email"))
349           Обновляет OutEnum операцией |= с EOS_EAuthScopeFlags::EOS_AS_Email
351         Иначе
351           Если (Token == TEXT("Country"))
353             Обновляет OutEnum операцией |= с EOS_EAuthScopeFlags::EOS_AS_Country
355           Иначе
357             Вызывает checkNoEntry()
358             Записывает в bParsedOk значение false
```

<a id="sym-537328"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 367 · function

```
bool LexFromString(EOS_ELoginCredentialType & OutEnum,const TCHAR * InString)
```

AST · строки 367–402

```
369 Если (FCString::Stricmp(InString, TEXT("ExchangeCode")) == 0)
371   Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_ExchangeCode
373 Иначе
373   Если (FCString::Stricmp(InString, TEXT("PersistentAuth")) == 0)
375     Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_PersistentAuth
377   Иначе
377     Если (FCString::Stricmp(InString, TEXT("Password")) == 0)
379       Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_Password
381     Иначе
381       Если (FCString::Stricmp(InString, TEXT("Developer")) == 0)
383         Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_Developer
385       Иначе
385         Если (FCString::Stricmp(InString, TEXT("RefreshToken")) == 0)
387           Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_RefreshToken
389         Иначе
389           Если (FCString::Stricmp(InString, TEXT("AccountPortal")) == 0)
391             Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_AccountPortal
393           Иначе
393             Если (FCString::Stricmp(InString, TEXT("ExternalAuth")) == 0)
395               Записывает в OutEnum значение EOS_ELoginCredentialType::EOS_LCT_ExternalAuth
397             Иначе
399               Возвращает false
401 Возвращает true
```

<a id="sym-537329"></a>

## GetBestDisplayNameStr

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 404 · function

```
FString GetBestDisplayNameStr(const EOS_UserInfo_BestDisplayName & BestDisplayName)
```

AST · строки 404–409

```
406 Возвращает FString(UTF8_TO_TCHAR(BestDisplayName.Nickname ? BestDisplayName.Nickname : BestDisplayName.DisplayNameSanitized ? BestDisplayName.DisplayNameSanitized : BestDisplayName.DisplayName))
```

<a id="sym-537330"></a>

## GetUserInfoDisplayNameStr

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 411 · function

```
FString GetUserInfoDisplayNameStr(const EOS_UserInfo & UserInfo)
```

AST · строки 411–416

```
413 Возвращает FString(UTF8_TO_TCHAR(UserInfo.Nickname ? UserInfo.Nickname : (UserInfo.DisplayNameSanitized ? UserInfo.DisplayNameSanitized : UserInfo.DisplayName)))
```

<a id="sym-537331"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 418 · function

```
bool LexFromString(EOS_ERTCBackgroundMode & OutEnum,const TCHAR * InString)
```

AST · строки 418–435

```
420 Если (FCString::Stricmp(InString, TEXT("LeaveRooms")) == 0)
422   Записывает в OutEnum значение EOS_ERTCBackgroundMode::EOS_RTCBM_LeaveRooms
424 Иначе
424   Если (FCString::Stricmp(InString, TEXT("KeepRoomsAlive")) == 0)
426     Записывает в OutEnum значение EOS_ERTCBackgroundMode::EOS_RTCBM_KeepRoomsAlive
428   Иначе
430     Вызывает checkNoEntry()
431     Возвращает false
434 Возвращает true
```

<a id="sym-537332"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 438 · function

```
bool LexFromString(EOS_UI_EInputStateButtonFlags & OutEnum,const TCHAR * InString)
```

AST · строки 438–515

```
440 Если (FCString::Stricmp(InString, TEXT("DPad_Left")) == 0)
442   Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Left
444 Иначе
444   Если (FCString::Stricmp(InString, TEXT("DPad_Right")) == 0)
446     Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Right
448   Иначе
448     Если (FCString::Stricmp(InString, TEXT("DPad_Down")) == 0)
450       Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Down
452     Иначе
452       Если (FCString::Stricmp(InString, TEXT("DPad_Up")) == 0)
454         Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_DPad_Up
456       Иначе
456         Если (FCString::Stricmp(InString, TEXT("FaceButton_Left")) == 0)
458           Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Left
460         Иначе
460           Если (FCString::Stricmp(InString, TEXT("FaceButton_Right")) == 0)
462             Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Right
464           Иначе
464             Если (FCString::Stricmp(InString, TEXT("FaceButton_Bottom")) == 0)
466               Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Bottom
468             Иначе
468               Если (FCString::Stricmp(InString, TEXT("FaceButton_Top")) == 0)
470                 Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_FaceButton_Top
472               Иначе
472                 Если (FCString::Stricmp(InString, TEXT("LeftShoulder")) == 0)
474                   Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftShoulder
476                 Иначе
476                   Если (FCString::Stricmp(InString, TEXT("RightShoulder")) == 0)
478                     Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightShoulder
480                   Иначе
480                     Если (FCString::Stricmp(InString, TEXT("LeftTrigger")) == 0)
482                       Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftTrigger
484                     Иначе
484                       Если (FCString::Stricmp(InString, TEXT("RightTrigger")) == 0)
486                         Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightTrigger
488                       Иначе
488                         Если (FCString::Stricmp(InString, TEXT("Special_Left")) == 0)
490                           Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Left
492                         Иначе
492                           Если (FCString::Stricmp(InString, TEXT("Special_Right")) == 0)
494                             Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_Special_Right
496                           Иначе
496                             Если (FCString::Stricmp(InString, TEXT("LeftThumbstick")) == 0)
498                               Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_LeftThumbstick
500                             Иначе
500                               Если (FCString::Stricmp(InString, TEXT("RightThumbstick")) == 0)
502                                 Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_RightThumbstick
504                               Иначе
504                                 Если (FCString::Stricmp(InString, TEXT("None")) == 0)
506                                   Записывает в OutEnum значение EOS_UI_EInputStateButtonFlags::EOS_UISBF_None
508                                 Иначе
510                                   Вызывает checkNoEntry()
511                                   Возвращает false
514 Возвращает true
```

<a id="sym-537333"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 517 · function

```
bool LexFromString(EOS_EExternalCredentialType & OutEnum,const TCHAR * InString)
```

AST · строки 517–606

```
519 Если (FCString::Stricmp(InString, TEXT("AmazonAccessToken")) == 0)
521   Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_AMAZON_ACCESS_TOKEN
523 Иначе
523   Если (FCString::Stricmp(InString, TEXT("AppleIdToken")) == 0)
525     Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_APPLE_ID_TOKEN
527   Иначе
527     Если (FCString::Stricmp(InString, TEXT("DeviceIdAccessToken")) == 0)
529       Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_DEVICEID_ACCESS_TOKEN
531     Иначе
531       Если (FCString::Stricmp(InString, TEXT("DiscordAccessToken")) == 0)
533         Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_DISCORD_ACCESS_TOKEN
535       Иначе
535         Если (FCString::Stricmp(InString, TEXT("Epic")) == 0)
537           Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_EPIC
539         Иначе
539           Если (FCString::Stricmp(InString, TEXT("EpicIdToken")) == 0)
541             Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_EPIC_ID_TOKEN
543           Иначе
543             Если (FCString::Stricmp(InString, TEXT("GOGSessionTicket")) == 0)
545               Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_GOG_SESSION_TICKET
547             Иначе
547               Если (FCString::Stricmp(InString, TEXT("GoogleIdToken")) == 0)
549                 Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_GOOGLE_ID_TOKEN
551               Иначе
551                 Если (FCString::Stricmp(InString, TEXT("ITCHIOJWT")) == 0)
553                   Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_ITCHIO_JWT
555                 Иначе
555                   Если (FCString::Stricmp(InString, TEXT("ITCHIOKey")) == 0)
557                     Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_ITCHIO_KEY
559                   Иначе
559                     Если (FCString::Stricmp(InString, TEXT("NintendoIdToken")) == 0)
561                       Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_NINTENDO_ID_TOKEN
563                     Иначе
563                       Если (FCString::Stricmp(InString, TEXT("NintendoNSAIdToken")) == 0)
565                         Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_NINTENDO_NSA_ID_TOKEN
567                       Иначе
567                         Если (FCString::Stricmp(InString, TEXT("OculusUserIdNonce")) == 0)
569                           Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_OCULUS_USERID_NONCE
571                         Иначе
571                           Если (FCString::Stricmp(InString, TEXT("OpenIdAccessToken")) == 0)
573                             Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_OPENID_ACCESS_TOKEN
575                           Иначе
575                             Если (FCString::Stricmp(InString, TEXT("PSNIdToken")) == 0)
577                               Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_PSN_ID_TOKEN
579                             Иначе
579                               Если (FCString::Stricmp(InString, TEXT("SteamAppTicket")) == 0)
581                                 Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_STEAM_APP_TICKET
583                               Иначе
583                                 Если (FCString::Stricmp(InString, TEXT("SteamSessionTicket")) == 0)
585                                   Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_STEAM_SESSION_TICKET
587                                 Иначе
587                                   Если (FCString::Stricmp(InString, TEXT("UplayAccessToken")) == 0)
589                                     Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_UPLAY_ACCESS_TOKEN
591                                   Иначе
591                                     Если (FCString::Stricmp(InString, TEXT("ViveportUserToken")) == 0)
593                                       Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_VIVEPORT_USER_TOKEN
595                                     Иначе
595                                       Если (FCString::Stricmp(InString, TEXT("XBLXSTSToken")) == 0)
597                                         Записывает в OutEnum значение EOS_EExternalCredentialType::EOS_ECT_XBL_XSTS_TOKEN
599                                       Иначе
601                                         Вызывает checkNoEntry()
602                                         Возвращает false
605 Возвращает true
```

<a id="sym-537334"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 608 · function

```
bool LexFromString(EOS_EIntegratedPlatformManagementFlags & OutEnum,const TCHAR * InString)
```

AST · строки 608–649

```
610 Если (FCString::Stricmp(InString, TEXT("ApplicationManagedIdentityLogin")) == 0)
612   Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_ApplicationManagedIdentityLogin
614 Иначе
614   Если (FCString::Stricmp(InString, TEXT("Disabled")) == 0)
616     Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_Disabled
618   Иначе
618     Если (FCString::Stricmp(InString, TEXT("DisablePresenceMirroring")) == 0)
620       Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_DisablePresenceMirroring
622     Иначе
622       Если (FCString::Stricmp(InString, TEXT("DisableSDKManagedSessions")) == 0)
624         Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_DisableSDKManagedSessions
626       Иначе
626         Если (FCString::Stricmp(InString, TEXT("LibraryManagedByApplication")) == 0)
628           Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_LibraryManagedByApplication
630         Иначе
630           Если (FCString::Stricmp(InString, TEXT("LibraryManagedBySDK")) == 0)
632             Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_LibraryManagedBySDK
634           Иначе
634             Если (FCString::Stricmp(InString, TEXT("PreferEOSIdentity")) == 0)
636               Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_PreferEOSIdentity
638             Иначе
638               Если (FCString::Stricmp(InString, TEXT("PreferIntegratedIdentity")) == 0)
640                 Записывает в OutEnum значение EOS_EIntegratedPlatformManagementFlags::EOS_IPMF_PreferIntegratedIdentity
642               Иначе
644                 Вызывает checkNoEntry()
645                 Возвращает false
648 Возвращает true
```

<a id="sym-537335"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 651 · function

```
bool LexFromString(EOS_EPacketReliability & OutEnum,const TCHAR * InString)
```

AST · строки 651–672

```
653 Если (FCString::Stricmp(InString, TEXT("UnreliableUnordered")) == 0)
655   Записывает в OutEnum значение EOS_EPacketReliability::EOS_PR_UnreliableUnordered
657 Иначе
657   Если (FCString::Stricmp(InString, TEXT("ReliableUnordered")) == 0)
659     Записывает в OutEnum значение EOS_EPacketReliability::EOS_PR_ReliableUnordered
661   Иначе
661     Если (FCString::Stricmp(InString, TEXT("ReliableOrdered")) == 0)
663       Записывает в OutEnum значение EOS_EPacketReliability::EOS_PR_ReliableOrdered
665     Иначе
667       Вызывает checkNoEntry()
668       Возвращает false
671 Возвращает true
```

<a id="sym-537336"></a>

## EOSOnlinePlatformTypeFromString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 674 · function

```
EOS_OnlinePlatformType EOSOnlinePlatformTypeFromString(const FStringView & InString)
```

AST · строки 674–705

```
676 Если (InString == TEXT("Unknown"))
678   Возвращает EOS_OPT_Unknown
680 Иначе
680   Если (InString == TEXT("Epic"))
682     Возвращает EOS_OPT_Epic
684   Иначе
684     Если (InString == TEXT("Steam"))
686       Возвращает EOS_OPT_Steam
688     Иначе
688       Если (InString == TEXT("PSN"))
690         Возвращает EOS_OPT_PSN
692       Иначе
692         Если (InString == TEXT("Switch"))
694           Возвращает EOS_OPT_Nintendo
696         Иначе
696           Если (InString == TEXT("XBL"))
698             Возвращает EOS_OPT_XBL
700           Иначе
702             Вызывает checkNoEntry()
703             Возвращает EOS_OPT_Unknown
```

<a id="sym-537337"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSShared.cpp, строка 707 · function

```
FString LexToString(const EOS_RTC_Option & Option)
```

AST · строки 707–712

```
709 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTC_OPTION_API_LATEST, 1)
710 Вызывает check(Option.ApiVersion == 1)
711 Возвращает FString::Printf(TEXT("\"%hs\"=\"%hs\""), Option.Key, Option.Value)
```

<a id="sym-537338"></a>

## IMPLEMENT_MODULE

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FEOSSharedModule,EOSShared)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-537339"></a>

## FEOSSharedModule::StartupModule

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 21 · function

```
void FEOSSharedModule::StartupModule()
```

AST · строки 21–79

```
23 Ветка препроцессора — #if WITH_EOS_SDK
24   Объявляет — const bool bNoEOS = FParse::Param(FCommandLine::Get(), TEXT("NoEOS"));
25   Объявляет — const bool bAlreadyRegistered = IModularFeatures::Get().IsModularFeatureAvailable(IEOSSDKManager::GetModularFeatureName());
26   Если (bNoEOS || bAlreadyRegistered)
28     Завершает вызов без значения
31   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FEOSSharedModule::OnConfigSectionsChanged)
32   Вызывает LoadConfig()
34   Записывает в SDKManager значение MakeUnique<FPlatformEOSSDKManager>()
35   Вызывает check(SDKManager)
37   Вызывает IModularFeatures::Get().RegisterModularFeature(IEOSSDKManager::GetModularFeatureName(), SDKManager.Get())
40   Объявляет — TArray<FString> ModulesToLoad;
41   Вызывает GConfig->GetArray(TEXT("EOSShared"), TEXT("ModulesToLoad"), ModulesToLoad, GEngineIni)
42   Перебор — for (const FString& ModuleToLoad : ModulesToLoad)
44     Если (FModuleManager::Get().ModuleExists(*ModuleToLoad))
46       Вызывает FModuleManager::Get().LoadModule(*ModuleToLoad)
55   Если (FForkProcessHelper::IsForkRequested())
60     Записывает в OnPostForkDelegateHandle значение FCoreDelegates::OnPostFork.AddLambda([](EForkProcessRole ProcessRole) { if (ProcessRole == EForkProcessRole::Child) { if (FEOSSDKManager* SDKManagerPtr = static_cast<FEOSSDKManager*>(FEOSSDKManager::Get())) { SDKManagerPtr->Initialize(); } } })
71   Иначе
73     Если (SDKManager.IsValid())
75       Вызывает SDKManager->Initialize()
```

<a id="sym-537340"></a>

## FEOSSharedModule::StartupModule::__anoncc4c6d030102

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 61 · function

```
FEOSSharedModule::StartupModule::__anoncc4c6d030102(EForkProcessRole ProcessRole)
```

Лямбда AST · строки 61–69

```
60 Захват лямбды — []
62 Если (ProcessRole == EForkProcessRole::Child)
64   Если (FEOSSDKManager* SDKManagerPtr = static_cast<FEOSSDKManager*>(FEOSSDKManager::Get()))
66     Вызывает SDKManagerPtr->Initialize()
```

<a id="sym-537341"></a>

## FEOSSharedModule::ShutdownModule

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 81 · function

```
void FEOSSharedModule::ShutdownModule()
```

AST · строки 81–94

```
83 Ветка препроцессора — #if WITH_EOS_SDK
84   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
85   Вызывает FCoreDelegates::OnPostFork.Remove(OnPostForkDelegateHandle)
87   Если (SDKManager.IsValid())
89     Вызывает IModularFeatures::Get().UnregisterModularFeature(IEOSSDKManager::GetModularFeatureName(), SDKManager.Get())
90     Вызывает SDKManager->Shutdown()
91     Вызывает SDKManager.Reset()
```

<a id="sym-537342"></a>

## FEOSSharedModule::Get

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 96 · function

```
FEOSSharedModule * FEOSSharedModule::Get()
```

AST · строки 96–99

```
98 Возвращает FModuleManager::GetModulePtr<FEOSSharedModule>("EOSShared")
```

<a id="sym-537343"></a>

## FEOSSharedModule::OnConfigSectionsChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 101 · function

```
void FEOSSharedModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 101–107

```
103 Если (IniFilename == GEngineIni && SectionNames.Contains(CONFIG_SECTION_NAME))
105   Вызывает LoadConfig()
```

<a id="sym-537344"></a>

## FEOSSharedModule::LoadConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.cpp, строка 109 · function

```
void FEOSSharedModule::LoadConfig()
```

AST · строки 109–115

```
111 Вызывает GConfig->GetArray(CONFIG_SECTION_NAME, TEXT("SuppressedLogStrings"), SuppressedLogStrings_Log, GEngineIni)
112 Вызывает GConfig->GetArray(CONFIG_SECTION_NAME, TEXT("SuppressedLogCategories"), SuppressedLogCategories_Log, GEngineIni)
113 Вызывает GConfig->GetArray(CONFIG_SECTION_NAME, TEXT("SuppressedLogStrings_VeryVerbose"), SuppressedLogStrings_VeryVerbose, GEngineIni)
114 Вызывает GConfig->GetArray(CONFIG_SECTION_NAME, TEXT("SuppressedLogCategories_VeryVerbose"), SuppressedLogCategories_VeryVerbose, GEngineIni)
```

<a id="sym-537345"></a>

## FEOSSharedModule::FEOSSharedModule

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 16 · prototype

```
FEOSSharedModule::FEOSSharedModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537346"></a>

## FEOSSharedModule::~FEOSSharedModule

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 17 · prototype

```
FEOSSharedModule::~FEOSSharedModule()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537347"></a>

## FEOSSharedModule::Get

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 19 · prototype

```
FEOSSharedModule * FEOSSharedModule::Get()
```

[Разбор связанной реализации](symbols-0538.md#sym-537342)

<a id="sym-537348"></a>

## FEOSSharedModule::GetSuppressedLogStrings_Log

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 21 · function

```
const TArray<FString> & FEOSSharedModule::GetSuppressedLogStrings_Log() const
```

Границы Ctags · строки 21–21

```
21 Возвращает SuppressedLogStrings_Log
```

<a id="sym-537349"></a>

## FEOSSharedModule::GetSuppressedLogCategories_Log

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 22 · function

```
const TArray<FString> & FEOSSharedModule::GetSuppressedLogCategories_Log() const
```

Границы Ctags · строки 22–22

```
22 Возвращает SuppressedLogCategories_Log
```

<a id="sym-537350"></a>

## FEOSSharedModule::GetSuppressedLogStrings_VeryVerbose

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 23 · function

```
const TArray<FString> & FEOSSharedModule::GetSuppressedLogStrings_VeryVerbose() const
```

Границы Ctags · строки 23–23

```
23 Возвращает SuppressedLogStrings_VeryVerbose
```

<a id="sym-537351"></a>

## FEOSSharedModule::GetSuppressedLogCategories_VeryVerbose

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 24 · function

```
const TArray<FString> & FEOSSharedModule::GetSuppressedLogCategories_VeryVerbose() const
```

Границы Ctags · строки 24–24

```
24 Возвращает SuppressedLogCategories_VeryVerbose
```

<a id="sym-537352"></a>

## FEOSSharedModule::StartupModule

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 27 · prototype

```
void FEOSSharedModule::StartupModule()
```

[Разбор связанной реализации](symbols-0538.md#sym-537339)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-537353"></a>

## FEOSSharedModule::ShutdownModule

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 28 · prototype

```
void FEOSSharedModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0538.md#sym-537341)

<a id="sym-537354"></a>

## FEOSSharedModule::OnConfigSectionsChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 31 · prototype

```
void FEOSSharedModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-0538.md#sym-537343)

<a id="sym-537355"></a>

## FEOSSharedModule::LoadConfig

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSSharedModule.h, строка 32 · prototype

```
void FEOSSharedModule::LoadConfig()
```

[Разбор связанной реализации](symbols-0538.md#sym-537344)

<a id="sym-537356"></a>

## LLM_DEFINE_TAG

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.cpp, строка 7 · prototype

```
LLM_DEFINE_TAG(KITT)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-537357"></a>

## EOSVirtualMemoryCallbacks::Reserve

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.cpp, строка 14 · function

```
void * EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Reserve(size_t SizeInBytes,EOS_EVM_AccessType AccessType,void ** OutContextData)
```

AST · строки 14–20

```
16 Вызывает LLM_PLATFORM_SCOPE_BYTAG(KITT)
17 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock* Block = new FPlatformMemory::FPlatformVirtualMemoryBlock(FPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(SizeInBytes));
18 Записывает в *OutContextData значение Block
19 Возвращает Block->GetVirtualPointer()
```

<a id="sym-537358"></a>

## EOSVirtualMemoryCallbacks::Release

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.cpp, строка 22 · function

```
EOS_Bool EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Release(void * Address,size_t SizeInBytes,void * ContextData)
```

AST · строки 22–29

```
24 Вызывает LLM_PLATFORM_SCOPE_BYTAG(KITT)
25 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock* Block = static_cast<FPlatformMemory::FPlatformVirtualMemoryBlock*>(ContextData);
26 Вызывает Block->FreeVirtual()
27 Операция — delete Block
28 Возвращает true
```

<a id="sym-537359"></a>

## EOSVirtualMemoryCallbacks::Commit

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.cpp, строка 31 · function

```
EOS_Bool EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Commit(void * Address,size_t SizeInBytes,void * ContextData)
```

AST · строки 31–38

```
33 Вызывает LLM_PLATFORM_SCOPE_BYTAG(KITT)
34 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock* Block = static_cast<FPlatformMemory::FPlatformVirtualMemoryBlock*>(ContextData);
35 Вызывает Block->CommitByPtr(Address, SizeInBytes)
36 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, static_cast<int64>(SizeInBytes)))
37 Возвращает true
```

<a id="sym-537360"></a>

## EOSVirtualMemoryCallbacks::Decommit

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.cpp, строка 40 · function

```
EOS_Bool EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Decommit(void * Address,size_t SizeInBytes,void * ContextData)
```

AST · строки 40–47

```
42 Вызывает LLM_PLATFORM_SCOPE_BYTAG(KITT)
43 Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock* Block = static_cast<FPlatformMemory::FPlatformVirtualMemoryBlock*>(ContextData);
44 Вызывает Block->DecommitByPtr(Address, SizeInBytes)
45 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, -static_cast<int64>(SizeInBytes)))
46 Возвращает true
```

<a id="sym-537361"></a>

## EOSVirtualMemoryCallbacks::Reserve

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.h, строка 21 · prototype

```
void * EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Reserve(size_t SizeInBytes,EOS_EVM_AccessType AccessType,void ** OutContextData)
```

[Разбор связанной реализации](symbols-0538.md#sym-537357)

<a id="sym-537362"></a>

## EOSVirtualMemoryCallbacks::Release

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.h, строка 22 · prototype

```
EOS_Bool EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Release(void * Address,size_t SizeInBytes,void * ContextData)
```

[Разбор связанной реализации](symbols-0538.md#sym-537358)

<a id="sym-537363"></a>

## EOSVirtualMemoryCallbacks::Commit

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.h, строка 23 · prototype

```
EOS_Bool EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Commit(void * Address,size_t SizeInBytes,void * ContextData)
```

[Разбор связанной реализации](symbols-0538.md#sym-537359)

<a id="sym-537364"></a>

## EOSVirtualMemoryCallbacks::Decommit

Plugins/Online/EOSShared/Source/EOSShared/Private/EOSVirtualMemoryCallbacks.h, строка 24 · prototype

```
EOS_Bool EOS_MEMORY_CALL EOSVirtualMemoryCallbacks::Decommit(void * Address,size_t SizeInBytes,void * ContextData)
```

[Разбор связанной реализации](symbols-0538.md#sym-537360)

<a id="sym-537365"></a>

## OnUrlOpened

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.cpp, строка 9 · function

```
void OnUrlOpened(UIApplication * application,NSURL * url,NSString * sourceApplication,id annotation)
```

AST с фрагментами · строки 9–13

```
12 Фрагмент с неоднозначным синтаксисом — [[NSNotificationCenter defaultCenter] postNotificationName:@"EOSSDKAuthCallbackNotification"
12 Операция — object:nil userInfo: @{@"EOSSDKAuthCallbackURLKey" : url}];
```

<a id="sym-537366"></a>

## FIOSEOSSDKManager::FIOSEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.cpp, строка 15 · function

```
FIOSEOSSDKManager::FIOSEOSSDKManager()
```

AST · строки 15–20

```
17 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FIOSEOSSDKManager::OnApplicationForegroundChanged, false)
18 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FIOSEOSSDKManager::OnApplicationForegroundChanged, true)
19 Вызывает FIOSCoreDelegates::OnOpenURL.AddStatic(&OnUrlOpened)
```

<a id="sym-537367"></a>

## FIOSEOSSDKManager::~FIOSEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.cpp, строка 22 · function

```
FIOSEOSSDKManager::~FIOSEOSSDKManager()
```

AST · строки 22–26

```
24 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
25 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
```

<a id="sym-537368"></a>

## FIOSEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.cpp, строка 28 · function

```
FString FIOSEOSSDKManager::GetCacheDirBase() const
```

AST с фрагментами · строки 28–36

```
30 Объявляет — NSString* BundleIdentifier = [[NSBundle mainBundle]bundleIdentifier]; NSString* CacheDirectory = NSTemporaryDirectory();
32 Операция — CacheDirectory
34 Объявляет — const char* CStrCacheDirectory = [CacheDirectory UTF8String];
35 Возвращает FString(UTF8_TO_TCHAR(CStrCacheDirectory))
```

<a id="sym-537369"></a>

## FIOSEOSSDKManager::OnApplicationForegroundChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.cpp, строка 38 · function

```
void FIOSEOSSDKManager::OnApplicationForegroundChanged(bool bWillBeOnBackground)
```

AST · строки 38–46

```
40 Объявляет — EOS_EApplicationStatus NewStatus = bWillBeOnBackground ? EOS_EApplicationStatus::EOS_AS_BackgroundSuspended : EOS_EApplicationStatus::EOS_AS_Foreground;
41 Вызывает OnApplicationStatusChanged(NewStatus)
42 Если (bWillBeOnBackground)
44   Вызывает Tick(0.f)
```

<a id="sym-537370"></a>

## FIOSEOSSDKManager::FIOSEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.h, строка 12 · prototype

```
FIOSEOSSDKManager::FIOSEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537366)

<a id="sym-537371"></a>

## FIOSEOSSDKManager::~FIOSEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.h, строка 13 · prototype

```
FIOSEOSSDKManager::~FIOSEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537367)

<a id="sym-537372"></a>

## FIOSEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.h, строка 15 · prototype

```
FString FIOSEOSSDKManager::GetCacheDirBase() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537368)

<a id="sym-537373"></a>

## FIOSEOSSDKManager::OnApplicationForegroundChanged

Plugins/Online/EOSShared/Source/EOSShared/Private/IOS/IOSEOSSDKManager.h, строка 17 · prototype

```
void FIOSEOSSDKManager::OnApplicationForegroundChanged(bool bWillBeOnBackground)
```

[Разбор связанной реализации](symbols-0538.md#sym-537369)

<a id="sym-537374"></a>

## FWindowsEOSSDKManager::FWindowsEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 19 · function

```
FWindowsEOSSDKManager::FWindowsEOSSDKManager()
```

AST · строки 19–43

```
21 Ветка препроцессора — #if UE_WITH_EOS_STEAM_INTEGRATION
22   Записывает в PlatformSteamOptions.ApiVersion значение 3
23   Записывает в PlatformSteamOptions.OverrideLibraryPath значение nullptr
24   Записывает в PlatformSteamOptions.SteamMajorVersion значение 1
25   Записывает в PlatformSteamOptions.SteamMinorVersion значение 57
26   Записывает в PlatformSteamOptions.SteamApiInterfaceVersionsArray значение nullptr
27   Записывает в PlatformSteamOptions.SteamApiInterfaceVersionsArrayBytes значение 0
29   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_INTEGRATEDPLATFORM_STEAM_OPTIONS_API_LATEST, 3)
31   Вызывает GConfig->GetBool(TEXT("EOSSDK"), TEXT("bEnablePlatformIntegration"), bEnablePlatformIntegration, GEngineIni)
33   Если (bEnablePlatformIntegration)
35     Объявляет — ISteamSharedModule* SteamSharedModule = FModuleManager::LoadModulePtr<ISteamSharedModule>(TEXT("SteamShared"));
37     Если (!SteamSharedModule)
39       Вызывает UE_LOGF(LogEOSShared, Warning, "SteamShared module not available, creation of platforms requiring Steam integration will fail, ensure SteamShared plugin is enabled")
```

<a id="sym-537375"></a>

## FWindowsEOSSDKManager::~FWindowsEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 45 · function

```
FWindowsEOSSDKManager::~FWindowsEOSSDKManager()
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-537376"></a>

## FWindowsEOSSDKManager::Initialize

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 50 · function

```
EOS_EResult FWindowsEOSSDKManager::Initialize()
```

AST · строки 50–64

```
52 Ветка препроцессора — #if UE_WITH_EOS_STEAM_INTEGRATION
53   Если (bEnablePlatformIntegration)
56     Если (ISteamSharedModule* SteamSharedModule = FModuleManager::GetModulePtr<ISteamSharedModule>(TEXT("SteamShared")))
58       Записывает в SteamAPIClientHandle значение SteamSharedModule->ObtainSteamClientInstanceHandle()
63 Возвращает Super::Initialize()
```

<a id="sym-537377"></a>

## FWindowsEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 66 · function

```
IEOSPlatformHandlePtr FWindowsEOSSDKManager::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

AST · строки 66–78

```
68 Ветка препроцессора — #if UE_WITH_EOS_STEAM_INTEGRATION
70   Если (bEnablePlatformIntegration && !SteamAPIClientHandle.IsValid())
72     Вызывает UE_LOGF(LogEOSShared, Warning, "FWindowsEOSSDKManager::CreatePlatform failed. Steam integrated platform is enabled and steam initialization failed. EosPlatformHandle=nullptr")
73     Возвращает nullptr
77 Возвращает Super::CreatePlatform(PlatformOptions)
```

<a id="sym-537378"></a>

## FWindowsEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 80 · function

```
IEOSPlatformHandlePtr FWindowsEOSSDKManager::CreatePlatform(const FEOSSDKPlatformConfig & PlatformConfig,EOS_Platform_Options & PlatformOptions)
```

AST · строки 80–104

```
82 Если (PlatformConfig.bWindowsEnableOverlayD3D9)
82   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_WINDOWS_ENABLE_OVERLAY_D3D9
83 Если (PlatformConfig.bWindowsEnableOverlayD3D10)
83   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_WINDOWS_ENABLE_OVERLAY_D3D10
84 Если (PlatformConfig.bWindowsEnableOverlayOpenGL)
84   Обновляет PlatformOptions.Flags операцией |= с EOS_PF_WINDOWS_ENABLE_OVERLAY_OPENGL
86 Если (PlatformConfig.bEnableRTC)
88   Ветка препроцессора — #if !PLATFORM_CPU_ARM_FAMILY
89     Объявляет — static const FString XAudioPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/XAudio2_9/x64/xaudio2_9redist.dll")));
90     Ветка препроцессора — #else
91       Объявляет — static const FString XAudioPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::Combine(FWindowsPlatformProcess::WindowsSystemDir(), TEXT("xaudio2_9.dll")));
93   Объявляет — static const FTCHARToUTF8 Utf8XAudioPath(*XAudioPath);
95   Объявляет — static EOS_Windows_RTCOptions WindowsRTCOptions = {};
96   Записывает в WindowsRTCOptions.ApiVersion значение 1
97   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_WINDOWS_RTCOPTIONS_API_LATEST, 1)
98   Записывает в WindowsRTCOptions.XAudio29DllPath значение Utf8XAudioPath.Get()
100   Записывает в const_cast<EOS_Platform_RTCOptions*>(PlatformOptions.RTCOptions)->PlatformSpecificOptions значение &WindowsRTCOptions
103 Возвращает FEOSSDKManager::CreatePlatform(PlatformConfig, PlatformOptions)
```

<a id="sym-537379"></a>

## FWindowsEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 106 · function

```
FString FWindowsEOSSDKManager::GetCacheDirBase() const
```

AST · строки 106–118

```
108 Если (FPlatformMisc::IsCacheStorageAvailable())
111   Возвращает FWindowsPlatformProcess::UserSettingsDir()
113 Иначе
115   Возвращает FString()
```

<a id="sym-537380"></a>

## FWindowsEOSSDKManager::GetIntegratedPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 120 · function

```
const void * FWindowsEOSSDKManager::GetIntegratedPlatformOptions()
```

AST · строки 120–127

```
122 Ветка препроцессора — #if UE_WITH_EOS_STEAM_INTEGRATION
123   Возвращает &PlatformSteamOptions
124   Ветка препроцессора — #else
125     Возвращает nullptr
```

<a id="sym-537381"></a>

## FWindowsEOSSDKManager::GetIntegratedPlatformType

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.cpp, строка 129 · function

```
EOS_IntegratedPlatformType FWindowsEOSSDKManager::GetIntegratedPlatformType()
```

AST · строки 129–136

```
131 Ветка препроцессора — #if UE_WITH_EOS_STEAM_INTEGRATION
132   Возвращает EOS_IPT_Steam
133   Ветка препроцессора — #else
134     Возвращает EOS_IPT_Unknown
```

<a id="sym-537382"></a>

## FWindowsEOSSDKManager::FWindowsEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 14 · prototype

```
FWindowsEOSSDKManager::FWindowsEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537374)

<a id="sym-537383"></a>

## FWindowsEOSSDKManager::~FWindowsEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 15 · prototype

```
FWindowsEOSSDKManager::~FWindowsEOSSDKManager()
```

[Разбор связанной реализации](symbols-0538.md#sym-537375)

<a id="sym-537384"></a>

## FWindowsEOSSDKManager::Initialize

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 16 · prototype

```
EOS_EResult FWindowsEOSSDKManager::Initialize()
```

[Разбор связанной реализации](symbols-0538.md#sym-537376)

<a id="sym-537385"></a>

## FWindowsEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 17 · prototype

```
IEOSPlatformHandlePtr FWindowsEOSSDKManager::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537377)

<a id="sym-537386"></a>

## FWindowsEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 19 · prototype

```
IEOSPlatformHandlePtr FWindowsEOSSDKManager::CreatePlatform(const FEOSSDKPlatformConfig & PlatformConfig,EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0538.md#sym-537378)

<a id="sym-537387"></a>

## FWindowsEOSSDKManager::GetIntegratedPlatformOptions

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 21 · prototype

```
const void * FWindowsEOSSDKManager::GetIntegratedPlatformOptions()
```

[Разбор связанной реализации](symbols-0538.md#sym-537380)

<a id="sym-537388"></a>

## FWindowsEOSSDKManager::GetIntegratedPlatformType

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 22 · prototype

```
EOS_IntegratedPlatformType FWindowsEOSSDKManager::GetIntegratedPlatformType()
```

[Разбор связанной реализации](symbols-0538.md#sym-537381)

<a id="sym-537389"></a>

## FWindowsEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Private/Windows/WindowsEOSSDKManager.h, строка 32 · prototype

```
FString FWindowsEOSSDKManager::GetCacheDirBase() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537379)

<a id="sym-537390"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 52 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_EApplicationStatus)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537391"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 53 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_EAuthScopeFlags)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537392"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 54 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_EAuthTokenType)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537393"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 55 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_EDesktopCrossplayStatus)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537394"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 56 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_EFriendsStatus)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537395"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 57 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_ELoginCredentialType)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537396"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 58 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_ENetworkStatus)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537397"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 59 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_EPacketReliability)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537398"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 60 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_ERTCAudioInputStatus)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537399"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 61 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_Presence_EStatus)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537400"></a>

## EOS_ENUM_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 62 · prototype

```
EOS_ENUM_FORWARD_DECL(EOS_UI_EInputStateButtonFlags)
```

[Одноимённые определения макроса](macros.md#macro-524)

<a id="sym-537401"></a>

## EOS_STRUCT_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 66 · prototype

```
EOS_STRUCT_FORWARD_DECL(EOS_UserInfo)
```

[Одноимённые определения макроса](macros.md#macro-526)

<a id="sym-537402"></a>

## EOS_STRUCT_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 67 · prototype

```
EOS_STRUCT_FORWARD_DECL(EOS_UserInfo_BestDisplayName)
```

[Одноимённые определения макроса](macros.md#macro-526)

<a id="sym-537403"></a>

## EOS_STRUCT_FORWARD_DECL

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 68 · prototype

```
EOS_STRUCT_FORWARD_DECL(EOS_RTC_Option)
```

[Одноимённые определения макроса](macros.md#macro-526)

<a id="sym-537404"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 73 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEOSSDK,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-537405"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 74 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEOSShared,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-537406"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 76 · prototype

```
FString LexToString(const EOS_EResult EosResult)
```

[Разбор связанной реализации](symbols-0538.md#sym-537306)

<a id="sym-537407"></a>

## LexToUtf8String

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 77 · prototype

```
const char * LexToUtf8String(const EOS_EResult EosResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-537408"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 79 · prototype

```
FString LexToString(const EOS_ProductUserId UserId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537308)

<a id="sym-537409"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 80 · prototype

```
void LexFromString(EOS_ProductUserId & UserId,const TCHAR * String)
```

[Разбор связанной реализации](symbols-0538.md#sym-537310)

<a id="sym-537410"></a>

## EOSProductUserIdFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 81 · function

```
EOS_ProductUserId EOSProductUserIdFromString(const TCHAR * String)
```

AST · строки 81–86

```
83 Объявляет — EOS_ProductUserId UserId;
84 Вызывает LexFromString(UserId, String)
85 Возвращает UserId
```

<a id="sym-537411"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 88 · prototype

```
FString LexToString(const EOS_EpicAccountId AccountId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537312)

<a id="sym-537412"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 89 · prototype

```
void LexFromString(EOS_EpicAccountId & AccountId,const TCHAR * String)
```

[Разбор связанной реализации](symbols-0538.md#sym-537314)

<a id="sym-537413"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 91 · prototype

```
const TCHAR * LexToString(const EOS_EApplicationStatus ApplicationStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537315)

<a id="sym-537414"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 92 · prototype

```
const TCHAR * LexToString(const EOS_EAuthTokenType AuthTokenType)
```

[Разбор связанной реализации](symbols-0538.md#sym-537316)

<a id="sym-537415"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 93 · prototype

```
const TCHAR * LexToString(const EOS_EDesktopCrossplayStatus DesktopCrossplayStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537317)

<a id="sym-537416"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 94 · prototype

```
const TCHAR * LexToString(const EOS_EExternalAccountType ExternalAccountType)
```

[Разбор связанной реализации](symbols-0538.md#sym-537318)

<a id="sym-537417"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 95 · prototype

```
const TCHAR * LexToString(const EOS_EFriendsStatus FriendStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537319)

<a id="sym-537418"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 96 · prototype

```
const TCHAR * LexToString(const EOS_ELoginStatus LoginStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537320)

<a id="sym-537419"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 97 · prototype

```
const TCHAR * LexToString(const EOS_ENetworkStatus NetworkStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537321)

<a id="sym-537420"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 98 · prototype

```
const TCHAR * LexToString(const EOS_ERTCAudioInputStatus Status)
```

[Разбор связанной реализации](symbols-0538.md#sym-537324)

<a id="sym-537421"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 99 · prototype

```
const TCHAR * LexToString(const EOS_Presence_EStatus PresenceStatus)
```

[Разбор связанной реализации](symbols-0538.md#sym-537322)

<a id="sym-537422"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 100 · prototype

```
const TCHAR * LexToString(const EOS_EExternalCredentialType ExternalCredentialType)
```

[Разбор связанной реализации](symbols-0538.md#sym-537323)

<a id="sym-537423"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 102 · prototype

```
bool LexFromString(EOS_EAuthScopeFlags & OutEnum,const FStringView & InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537326)

<a id="sym-537424"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 103 · prototype

```
bool LexFromString(EOS_EExternalAccountType & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537325)

<a id="sym-537425"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 104 · prototype

```
bool LexFromString(EOS_EIntegratedPlatformManagementFlags & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537334)

<a id="sym-537426"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 105 · prototype

```
bool LexFromString(EOS_ELoginCredentialType & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537328)

<a id="sym-537427"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 106 · prototype

```
bool LexFromString(EOS_EPacketReliability & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537335)

<a id="sym-537428"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 107 · prototype

```
bool LexFromString(EOS_ERTCBackgroundMode & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537331)

<a id="sym-537429"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 108 · prototype

```
bool LexFromString(EOS_UI_EInputStateButtonFlags & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537332)

<a id="sym-537430"></a>

## LexFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 109 · prototype

```
bool LexFromString(EOS_EExternalCredentialType & OutEnum,const TCHAR * InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537333)

<a id="sym-537431"></a>

## EOSOnlinePlatformTypeFromString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 111 · prototype

```
EOS_OnlinePlatformType EOSOnlinePlatformTypeFromString(const FStringView & InString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537336)

<a id="sym-537432"></a>

## GetBestDisplayNameStr

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 114 · prototype

```
FString GetBestDisplayNameStr(const EOS_UserInfo_BestDisplayName & BestDisplayName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537329)

Комментарий исходника

```
Extracts the display name FString from a EOS_UserInfo_BestDisplayName using the following logic: Nickname > DisplayNameSanitized > DisplayName
```

<a id="sym-537433"></a>

## GetUserInfoDisplayNameStr

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 116 · prototype

```
FString GetUserInfoDisplayNameStr(const EOS_UserInfo & UserInfo)
```

[Разбор связанной реализации](symbols-0538.md#sym-537330)

Комментарий исходника

```
Extracts the display name FString from a EOS_UserInfo using the following logic: Nickname > DisplayNameSanitized > DisplayName
```

<a id="sym-537434"></a>

## LexToString

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSShared.h, строка 118 · prototype

```
FString LexToString(const EOS_RTC_Option & Option)
```

[Разбор связанной реализации](symbols-0538.md#sym-537337)

<a id="sym-537435"></a>

## FCallbackBase::~FCallbackBase

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 26 · prototype

```
FCallbackBase::~FCallbackBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537436"></a>

## TEOSGlobalCallback::TEOSGlobalCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 39 · function

```
TEOSGlobalCallback::TEOSGlobalCallback(TWeakPtr<OwningType> InOwner)
```

AST · строки 39–43

```
40 Инициализирует — : FCallbackBase() , Owner(InOwner)
42 Пустое тело функции.
```

<a id="sym-537437"></a>

## TEOSGlobalCallback::~TEOSGlobalCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 44 · prototype

```
TEOSGlobalCallback::~TEOSGlobalCallback()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537438"></a>

## TEOSGlobalCallback::GetCallbackPtr

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 46 · function

```
CallbackFuncType TEOSGlobalCallback::GetCallbackPtr()
```

Применяет унарный оператор & к CallbackImpl и возвращает результат.

AST · строки 46–49

```
48 Возвращает &CallbackImpl
```

<a id="sym-537439"></a>

## TEOSGlobalCallback::CallbackImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 58 · function

```
CallbackReturnType EOS_CALL TEOSGlobalCallback::CallbackImpl(const CallbackParamType * Data,CallbackExtraParams...ExtraParams)
```

AST · строки 58–88

```
60 Объявляет — TEOSGlobalCallback* CallbackThis = (TEOSGlobalCallback*)Data->ClientData;
61 Вызывает check(CallbackThis)
63 Если (CallbackThis->bIsGameThreadCallback)
65   Вызывает check(IsInGameThread())
68 Объявляет — TSharedPtr <OwningType> Pinned = CallbackThis->Owner.Pin();
69 Если (Pinned.IsValid())
71   Вызывает check(CallbackThis->CallbackLambda)
73   Если (std::is_void<CallbackReturnType>::value)
75     Вызывает CallbackThis->CallbackLambda(Data, ExtraParams...)
77   Иначе
79     Возвращает CallbackThis->CallbackLambda(Data, ExtraParams...)
83 Если (!std::is_void<CallbackReturnType>::value)
86   Возвращает CallbackReturnType{}
```

<a id="sym-537440"></a>

## TEOSCallback::TEOSCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 99 · function

```
TEOSCallback::TEOSCallback(TWeakPtr<OwningType> InOwner)
```

AST · строки 99–103

```
100 Инициализирует — : FCallbackBase() , Owner(InOwner)
102 Пустое тело функции.
```

<a id="sym-537441"></a>

## TEOSCallback::TEOSCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 104 · function

```
TEOSCallback::TEOSCallback(TWeakPtr<const OwningType> InOwner)
```

AST · строки 104–108

```
105 Инициализирует — : FCallbackBase() , Owner(InOwner)
107 Пустое тело функции.
```

<a id="sym-537442"></a>

## TEOSCallback::~TEOSCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 109 · prototype

```
TEOSCallback::~TEOSCallback()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537443"></a>

## TEOSCallback::GetCallbackPtr

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 111 · function

```
CallbackFuncType TEOSCallback::GetCallbackPtr()
```

Применяет унарный оператор & к CallbackImpl и возвращает результат.

AST · строки 111–114

```
113 Возвращает &CallbackImpl
```

<a id="sym-537444"></a>

## TEOSCallback::CallbackImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 121 · function

```
void EOS_CALL TEOSCallback::CallbackImpl(const CallbackType * Data)
```

AST · строки 121–139

```
123 Если (EOS_EResult_IsOperationComplete(Data->ResultCode) == EOS_FALSE)
126   Завершает вызов без значения
128 Вызывает check(IsInGameThread())
130 Объявляет — TEOSCallback* CallbackThis = (TEOSCallback*)Data->ClientData;
131 Вызывает check(CallbackThis)
133 Если (CallbackThis->Owner.IsValid())
135   Вызывает check(CallbackThis->CallbackLambda)
136   Вызывает CallbackThis->CallbackLambda(Data)
138 Операция — delete CallbackThis
```

<a id="sym-537445"></a>

## UE::Online::Private::TEOSCallback::TEOSCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 152 · prototype

```
UE::Online::Private::TEOSCallback::TEOSCallback()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537446"></a>

## UE::Online::Private::TEOSCallback::TEOSCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 153 · function

```
UE::Online::Private::TEOSCallback::TEOSCallback(TPromise<const CallbackType * > && InPromise)
```

AST · строки 153–153

```
153 Инициализирует — : Promise(MoveTemp(InPromise))
153 Пустое тело функции.
```

<a id="sym-537447"></a>

## UE::Online::Private::TEOSCallback::~TEOSCallback

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 154 · prototype

```
UE::Online::Private::TEOSCallback::~TEOSCallback()
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537448"></a>

## UE::Online::Private::TEOSCallback::operator CallbackFuncType

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 156 · function

```
UE::Online::Private::TEOSCallback::operator CallbackFuncType()
```

Применяет унарный оператор & к CallbackImpl и возвращает результат.

Границы Ctags · строки 156–159

```
158 Возвращает &CallbackImpl
```

<a id="sym-537449"></a>

## UE::Online::Private::TEOSCallback::GetFuture

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 161 · function

```
TFuture<const CallbackType * > UE::Online::Private::TEOSCallback::GetFuture()
```

Возвращает результат Promise.GetFuture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает Promise.GetFuture()
```

<a id="sym-537450"></a>

## UE::Online::Private::TEOSCallback::CallbackImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 166 · function

```
void EOS_CALL UE::Online::Private::TEOSCallback::CallbackImpl(const CallbackType * Data)
```

AST · строки 166–181

```
168 Если (EOS_EResult_IsOperationComplete(Data->ResultCode) == EOS_FALSE)
171   Завершает вызов без значения
173 Вызывает check(IsInGameThread())
175 Объявляет — TEOSCallback* CallbackThis = reinterpret_cast<TEOSCallback*>(Data->ClientData);
176 Вызывает check(CallbackThis)
178 Вызывает CallbackThis->Promise.EmplaceValue(Data)
180 Операция — delete CallbackThis
```

<a id="sym-537451"></a>

## UE::Online::EOS_Async

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 221 · function

```
decltype(auto) UE::Online::EOS_Async(TEOSFn EOSFn,TEOSHandle EOSHandle,TEOSParameters Parameters,TPromise<const TEOSResult * > && Promise)
```

AST · строки 221–225

```
223 Объявляет — Private::TEOSCallback<TEOSResult>* Callback = new Private::TEOSCallback<TEOSResult>(Forward< TPromise<const TEOSResult*>>(Promise));
224 Возвращает EOSFn(EOSHandle, &Parameters, Callback, *Callback)
```

<a id="sym-537452"></a>

## UE::Online::EOS_Async

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 232 · function

```
decltype(auto) UE::Online::EOS_Async(TEOSFn EOSFn,TEOSHandle EOSHandle,const TEOSParameters & Parameters,TCallback && Callback)
```

AST · строки 232–247

```
234 Операция — using CallbackDataType = typename Private::FEOSAsyncTraits<TEOSFn>::CallbackDataType;
235 Объявляет — TUniquePtr<TCallback> CallbackObj = MakeUnique<TCallback>(Forward<TCallback>(Callback));
236 Возвращает EOSFn(EOSHandle, &Parameters, CallbackObj.Release(), static_cast<void(EOS_CALL*)(const CallbackDataType* Data)>([](const CallbackDataType* Data) { if (EOS_EResult_IsOperationComplete(Data->ResultCode)) { check(IsInGameThread()); TUniquePtr<TCallback> CallbackObj(reinterpret_cast<TCallback*>(Data->ClientData)); check(CallbackObj); (*CallbackObj)(Data); } }))
```

<a id="sym-537453"></a>

## UE::Online::EOS_Async::__anon458ff99b0102

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 238 · function

```
UE::Online::EOS_Async::__anon458ff99b0102(const CallbackDataType* Data)
```

Лямбда AST · строки 238–246

```
237 Захват лямбды — []
239 Если (EOS_EResult_IsOperationComplete(Data->ResultCode))
241   Вызывает check(IsInGameThread())
242   Объявляет — TUniquePtr<TCallback> CallbackObj(reinterpret_cast<TCallback*>(Data->ClientData));
243   Вызывает check(CallbackObj)
244   Вызывает (*CallbackObj)(Data)
```

<a id="sym-537454"></a>

## UE::Online::FEOSEventRegistration::~FEOSEventRegistration

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 252 · prototype

```
UE::Online::FEOSEventRegistration::~FEOSEventRegistration()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537455"></a>

## UE::Online::EOS_RegisterComponentEventHandler

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 278 · prototype

```
FEOSEventRegistrationPtr UE::Online::EOS_RegisterComponentEventHandler(ComponentHandlerClass * HandlerClass,EOSHandle ClientHandle,int32_t ApiVersion,EOSNotfyRegisterFunction NotfyRegisterFunction,EOSNotfyUnregisterFunction NotfyUnregisterFunction,ComponentHandlerFunction HandlerFunction)
```

[Разбор связанной реализации](symbols-0538.md#sym-537462)

<a id="sym-537456"></a>

## UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 327 · function

```
UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl(ComponentHandlerClass * HandlerClass,EOSHandle ClientHandle,int32_t ApiVersion,EOSNotfyRegisterFunction NotfyRegisterFunction,EOSNotfyUnregisterFunction NotfyUnregisterFunction,ComponentHandlerFunction HandlerFunction)
```

AST с фрагментами · строки 327–348

```
334 Инициализирует — : HandlerClass(HandlerClass) , ClientHandle(ClientHandle) , NotfyUnregisterFunction(NotfyUnregisterFunction) , HandlerFunction(HandlerFunction)
339 Операция — using EventDataType = typename TEOSCallbackTraits<ComponentHandlerFunction>::EventDataType;
340 Объявляет — typename TEOSNotifyRegisterTraits<EOSNotfyRegisterFunction>::OptionsType Options = { };
341 Записывает в Options.ApiVersion значение ApiVersion
342 Записывает в NotificationId значение NotfyRegisterFunction(ClientHandle, &Options, this, static_cast<void(EOS_CALL*)(const EventDataType* Data)>([](const EventDataType* Data) { ThisClass* This = reinterpret_cast<ThisClass*>(Data->ClientData); (This->HandlerClass->*This->HandlerFunction)(Data); }))
```

<a id="sym-537457"></a>

## UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl::__anon458ff99b0202

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 344 · function

```
UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl::__anon458ff99b0202(const EventDataType* Data)
```

Лямбда AST с фрагментами · строки 344–347

```
343 Захват лямбды — []
345 Объявляет — ThisClass* This = reinterpret_cast<ThisClass*>(Data->ClientData);
346 Вызывает (This->HandlerClass->*This->HandlerFunction)(Data)
```

<a id="sym-537458"></a>

## UE::Online::Private::FEOSEventRegistrationImpl::~FEOSEventRegistrationImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 350 · function

```
UE::Online::Private::FEOSEventRegistrationImpl::~FEOSEventRegistrationImpl()
```

Передаёт управление NotfyUnregisterFunction с аргументами ClientHandle, NotificationId. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает NotfyUnregisterFunction(ClientHandle, NotificationId)
```

<a id="sym-537459"></a>

## UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 356 · prototype

```
UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl()
```

Явное объявление · строки 356–356

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-537460"></a>

## UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 357 · prototype

```
UE::Online::Private::FEOSEventRegistrationImpl::FEOSEventRegistrationImpl(const FEOSEventRegistrationImpl &)
```

Явное объявление · строки 357–357

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-537461"></a>

## UE::Online::Private::FEOSEventRegistrationImpl::operator =

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 358 · prototype

```
FEOSEventRegistrationImpl & UE::Online::Private::FEOSEventRegistrationImpl::operator =(const FEOSEventRegistrationImpl &)
```

Явное объявление · строки 358–358

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-537462"></a>

## UE::Online::EOS_RegisterComponentEventHandler

Plugins/Online/EOSShared/Source/EOSShared/Public/EOSSharedTypes.h, строка 377 · function

```
FEOSEventRegistrationPtr UE::Online::EOS_RegisterComponentEventHandler(ComponentHandlerClass * HandlerClass,EOSHandle ClientHandle,int32_t ApiVersion,EOSNotfyRegisterFunction NotfyRegisterFunction,EOSNotfyUnregisterFunction NotfyUnregisterFunction,ComponentHandlerFunction HandlerFunction)
```

AST · строки 377–398

```
385 Возвращает MakeUnique< Private::FEOSEventRegistrationImpl< ComponentHandlerClass, EOSHandle, EOSNotfyRegisterFunction, EOSNotfyUnregisterFunction, ComponentHandlerFunction>>( HandlerClass, ClientHandle, ApiVersion, NotfyRegisterFunction, NotfyUnregisterFunction, HandlerFunction)
```

<a id="sym-537463"></a>

## IEOSFastTickLock::~IEOSFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 49 · prototype

```
IEOSFastTickLock::~IEOSFastTickLock()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537464"></a>

## IEOSPlatformHandle::IEOSPlatformHandle

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 55 · function

```
IEOSPlatformHandle::IEOSPlatformHandle(EOS_HPlatform InPlatformHandle)
```

AST · строки 55–57

```
56 Инициализирует — : PlatformHandle(InPlatformHandle)
57 Пустое тело функции.
```

<a id="sym-537465"></a>

## IEOSPlatformHandle::~IEOSPlatformHandle

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 59 · prototype

```
IEOSPlatformHandle::~IEOSPlatformHandle()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537466"></a>

## IEOSPlatformHandle::Tick

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 61 · prototype

```
void IEOSPlatformHandle::Tick()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537467"></a>

## IEOSPlatformHandle::GetFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 62 · prototype

```
TSharedRef<IEOSFastTickLock> IEOSPlatformHandle::GetFastTickLock()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537468"></a>

## IEOSPlatformHandle::operator EOS_HPlatform

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 64 · function

```
IEOSPlatformHandle::operator EOS_HPlatform() const
```

Границы Ctags · строки 64–64

```
64 Возвращает PlatformHandle
```

<a id="sym-537469"></a>

## IEOSPlatformHandle::GetConfigName

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 66 · prototype

```
FString IEOSPlatformHandle::GetConfigName() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537470"></a>

## IEOSPlatformHandle::GetOverrideCountryCode

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 67 · prototype

```
FString IEOSPlatformHandle::GetOverrideCountryCode() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537471"></a>

## IEOSPlatformHandle::GetOverrideLocaleCode

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 68 · prototype

```
FString IEOSPlatformHandle::GetOverrideLocaleCode() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537472"></a>

## IEOSPlatformHandle::LogInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 70 · prototype

```
void IEOSPlatformHandle::LogInfo(int32 Indent=0) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537473"></a>

## IEOSPlatformHandle::LogAuthInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 71 · prototype

```
void IEOSPlatformHandle::LogAuthInfo(const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537474"></a>

## IEOSPlatformHandle::LogUserInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 72 · prototype

```
void IEOSPlatformHandle::LogUserInfo(const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537475"></a>

## IEOSPlatformHandle::LogPresenceInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 73 · prototype

```
void IEOSPlatformHandle::LogPresenceInfo(const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537476"></a>

## IEOSPlatformHandle::LogFriendsInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 74 · prototype

```
void IEOSPlatformHandle::LogFriendsInfo(const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537477"></a>

## IEOSPlatformHandle::LogConnectInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 75 · prototype

```
void IEOSPlatformHandle::LogConnectInfo(const EOS_ProductUserId LoggedInAccount,int32 Indent=0) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537478"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 85 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEOSSDKManagerOnPreInitializeSDK,EOS_InitializeOptions & Options)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPreInitializeSDK,EOS_InitializeOptions & Options). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537479"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 87 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEOSSDKManagerOnPreInitializeSDK2,EOS_InitializeOptions * & InOutOptions)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPreInitializeSDK2,EOS_InitializeOptions * & InOutOptions). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537480"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 88 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEOSSDKManagerOnPostInitializeSDK,EOS_EResult Result)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPostInitializeSDK,EOS_EResult Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537481"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 89 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FEOSSDKManagerOnDefaultPlatformConfigNameChanged,const FString & NewName,const FString & OldName)
```

Явное объявление · строки 89–89

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnDefaultPlatformConfigNameChanged,const FString & NewName,const FString & OldName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-537482"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 90 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FEOSSDKManagerOnPreCreateNamedPlatform,const FEOSSDKPlatformConfig & Config,EOS_Platform_Options & Options)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPreCreateNamedPlatform,const FEOSSDKPlatformConfig & Config,EOS_Platform_Options & Options). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-537483"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 91 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEOSSDKManagerOnPreCreatePlatform,EOS_Platform_Options & Options)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPreCreatePlatform,EOS_Platform_Options & Options). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537484"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 92 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEOSSDKManagerOnPlatformCreated,const IEOSPlatformHandlePtr & PlatformHandle)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPlatformCreated,const IEOSPlatformHandlePtr & PlatformHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537485"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 93 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FEOSSDKManagerOnPreReleasePlatform,const EOS_HPlatform & PlatformHandle)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnPreReleasePlatform,const EOS_HPlatform & PlatformHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537486"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 94 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FEOSSDKManagerOnNetworkStatusChanged,const EOS_ENetworkStatus OldNetworkStatus,const EOS_ENetworkStatus NewNetworkStatus)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FEOSSDKManagerOnNetworkStatusChanged,const EOS_ENetworkStatus OldNetworkStatus,const EOS_ENetworkStatus NewNetworkStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-537487"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 95 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FEOSSDKManagerOnRequestRuntimeLibraryName)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FEOSSDKManagerOnRequestRuntimeLibraryName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-537488"></a>

## IEOSSDKManager::Get

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 100 · function

```
IEOSSDKManager * IEOSSDKManager::Get()
```

AST · строки 100–107

```
102 Если (IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName()))
104   Возвращает &IModularFeatures::Get().GetModularFeature<IEOSSDKManager>(GetModularFeatureName())
106 Возвращает nullptr
```

<a id="sym-537489"></a>

## IEOSSDKManager::GetModularFeatureName

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 109 · function

```
FName IEOSSDKManager::GetModularFeatureName()
```

AST · строки 109–113

```
111 Объявляет — static const FName FeatureName = TEXT("EOSSDKManager");
112 Возвращает FeatureName
```

<a id="sym-537490"></a>

## IEOSSDKManager::~IEOSSDKManager

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 115 · prototype

```
IEOSSDKManager::~IEOSSDKManager()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-537491"></a>

## IEOSSDKManager::IsInitialized

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 117 · prototype

```
bool IEOSSDKManager::IsInitialized() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537492"></a>

## IEOSSDKManager::GetPlatformConfig

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 119 · prototype

```
const FEOSSDKPlatformConfig * IEOSSDKManager::GetPlatformConfig(const FString & PlatformConfigName,bool bLoadIfMissing=false)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537493"></a>

## IEOSSDKManager::AddPlatformConfig

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 120 · prototype

```
bool IEOSSDKManager::AddPlatformConfig(const FEOSSDKPlatformConfig & PlatformConfig,bool bOverwriteExistingConfig=false)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537494"></a>

## IEOSSDKManager::GetDefaultPlatformConfigName

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 121 · prototype

```
const FString & IEOSSDKManager::GetDefaultPlatformConfigName()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537495"></a>

## IEOSSDKManager::SetDefaultPlatformConfigName

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 122 · prototype

```
void IEOSSDKManager::SetDefaultPlatformConfigName(const FString & PlatformConfigName)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537496"></a>

## IEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 128 · prototype

```
IEOSPlatformHandlePtr IEOSSDKManager::CreatePlatform(const FString & PlatformConfigName,FName InstanceName=NAME_None)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537497"></a>

## IEOSSDKManager::CreatePlatform

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 131 · prototype

```
IEOSPlatformHandlePtr IEOSSDKManager::CreatePlatform(EOS_Platform_Options & PlatformOptions)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537498"></a>

## IEOSSDKManager::GetActivePlatforms

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 134 · prototype

```
TArray<IEOSPlatformHandlePtr> IEOSSDKManager::GetActivePlatforms()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537499"></a>

## IEOSSDKManager::GetSDKVersion

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 136 · prototype

```
FString IEOSSDKManager::GetSDKVersion() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537500"></a>

## IEOSSDKManager::GetProductName

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 137 · prototype

```
FString IEOSSDKManager::GetProductName() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537501"></a>

## IEOSSDKManager::GetProductVersion

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 138 · prototype

```
FString IEOSSDKManager::GetProductVersion() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537502"></a>

## IEOSSDKManager::GetCacheDirBase

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 139 · prototype

```
FString IEOSSDKManager::GetCacheDirBase() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537503"></a>

## IEOSSDKManager::GetOverrideCountryCode

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 140 · prototype

```
FString IEOSSDKManager::GetOverrideCountryCode(const EOS_HPlatform Platform) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537504"></a>

## IEOSSDKManager::GetOverrideLocaleCode

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 141 · prototype

```
FString IEOSSDKManager::GetOverrideLocaleCode(const EOS_HPlatform Platform) const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537505"></a>

## IEOSSDKManager::LogInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 143 · prototype

```
void IEOSSDKManager::LogInfo(int32 Indent=0) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537506"></a>

## IEOSSDKManager::LogPlatformInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 144 · prototype

```
void IEOSSDKManager::LogPlatformInfo(const EOS_HPlatform Platform,int32 Indent=0) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537507"></a>

## IEOSSDKManager::LogAuthInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 145 · prototype

```
void IEOSSDKManager::LogAuthInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537508"></a>

## IEOSSDKManager::LogUserInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 146 · prototype

```
void IEOSSDKManager::LogUserInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537509"></a>

## IEOSSDKManager::LogPresenceInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 147 · prototype

```
void IEOSSDKManager::LogPresenceInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,const EOS_EpicAccountId TargetAccount,int32 Indent=0) const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537510"></a>

## IEOSSDKManager::LogFriendsInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 148 · prototype

```
void IEOSSDKManager::LogFriendsInfo(const EOS_HPlatform Platform,const EOS_EpicAccountId LoggedInAccount,int32 Indent=0) const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537511"></a>

## IEOSSDKManager::LogConnectInfo

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 149 · prototype

```
void IEOSSDKManager::LogConnectInfo(const EOS_HPlatform Platform,const EOS_ProductUserId LoggedInAccount,int32 Indent=0) const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537512"></a>

## IEOSSDKManager::AddCallbackObject

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 152 · prototype

```
void IEOSSDKManager::AddCallbackObject(TUniquePtr<class FCallbackBase> CallbackObj)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537513"></a>

## IEOSSDKManager::GetFastTickLock

Plugins/Online/EOSShared/Source/EOSShared/Public/IEOSSDKManager.h, строка 154 · prototype

```
TSharedRef<IEOSFastTickLock> IEOSSDKManager::GetFastTickLock()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-537514"></a>

## FOnlineAchievementsIOS::FOnlineAchievementsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 16 · function

```
FOnlineAchievementsIOS::FOnlineAchievementsIOS(class FOnlineSubsystemIOS * InSubsystem)
```

AST · строки 16–20

```
18 Вызывает UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FOnlineSubsystemIOS::FOnlineAchievementsIOS()"))
19 Записывает в IOSSubsystem значение InSubsystem
```

<a id="sym-537515"></a>

## FOnlineAchievementsIOS::QueryAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 22 · function

```
void FOnlineAchievementsIOS::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST с фрагментами · строки 22–71

```
25 Объявляет — FOnQueryAchievementsCompleteDelegate CopiedDelegate = Delegate;
27 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { [GKAchievement loadAchievementsWithCompletionHandler: ^(NSArray *loadedAchievements, NSError *error) { bool bSuccess = (error == NULL); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FOnlineSubsystemIOS::loadAchievementsWithCompletionHandler - %d"), bSuccess); if (bSuccess) { // Write the achievements back to our Achievements array [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded %lld achievements"), [loadedAchievements count]); Achievements.Empty(); for( int32 AchievementIdx = 0; AchievementIdx < [loadedAchievements count]; AchievementIdx++ ) { GKAchievement* LoadedAchievement = [loadedAchievements objectAtIndex : AchievementIdx]; UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded achievement: %s"), *FString(LoadedAchievement.identifier)); Achievements.AddZeroed(); FOnlineAchievement& OnlineAchievement = Achievements[AchievementIdx]; OnlineAchievement.Id = LoadedAchievement.identifier; OnlineAchievement.Progress = LoadedAchievement.percentComplete; } CopiedDelegate.ExecuteIfBound(PlayerId, true); return true; }]; } else { UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Failed to load achievements with error [%lld]"), [error code]); // Report back to the game thread this failed. [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { CopiedDelegate.ExecuteIfBound(PlayerId, false); return true; }]; } } ]; })
```

<a id="sym-537516"></a>

## FOnlineAchievementsIOS::QueryAchievementDescriptions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 73 · function

```
void FOnlineAchievementsIOS::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate)
```

AST файла с фрагментами · строки 73–231

```
75 Объявляет — FOnQueryAchievementsCompleteDelegate CopiedDelegate = Delegate;
77 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { [GKAchievementDescription loadAchievementDescriptionsWithCompletionHandler : ^ (NSArray *descriptions, NSError *error) { bool bSuccess = (error == NULL); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FOnlineSubsystemIOS::loadAchievementDescriptionsWithCompletionHandler - %d"), bSuccess); if (bSuccess) { // Report back to the game thread whether this succeeded. [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { AchievementDescriptions.Empty(); for (GKAchievementDescription* desc in descriptions) { FString Id(desc.identifier); FOnlineAchievementDesc OnlineAchievementDesc; OnlineAchievementDesc.Title = FText::FromString(desc.title); OnlineAchievementDesc.LockedDesc = FText::FromString(desc.unachievedDescription); OnlineAchievementDesc.UnlockedDesc = FText::FromString(desc.achievedDescription); OnlineAchievementDesc.bIsHidden = desc.hidden; UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("============================================")); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded achievement id: %s"), *Id); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded achievement title: %s"), *OnlineAchievementDesc.Title.ToString()); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded achievement locked desc: %s"), *OnlineAchievementDesc.LockedDesc.ToString()); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded achievement unlocked desc: %s"), *OnlineAchievementDesc.UnlockedDesc.ToString()); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Loaded achievement hidden: %d"), OnlineAchievementDesc.bIsHidden); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("============================================")); AchievementDescriptions.Add(Id, OnlineAchievementDesc); } CopiedDelegate.ExecuteIfBound(PlayerId, true); return true; }]; } else { UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Failed to load achievement descriptions with error [%lld]"), [error code]); // Report the failure back to the game thread [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { CopiedDelegate.ExecuteIfBound(PlayerId, false); return true; }]; } }]; }); } void FOnlineAchievementsIOS::WriteAchievements(const FUniqueNetId& PlayerId, FOnlineAchievementsWriteRef& InWriteObject, const FOnAchievementsWrittenDelegate& Delegate) { // Make a copy of the delegate so it won't be a reference inside the FAppleAsyncTask FOnAchievementsWrittenDelegate CopiedDelegate = Delegate; // Hold a reference to the write object for the completion handler to write to. FOnlineAchievementsWriteRef WriteObject = InWriteObject; WriteObject->WriteState = EOnlineAsyncTaskState::InProgress; NSMutableArray* UnreportedAchievements = [NSMutableArray arrayWithCapacity:WriteObject->Properties.Num()]; [UnreportedAchievements retain]; int32 StatIdx = 0; for (FStatPropertyArray::TConstIterator It(WriteObject->Properties); It; ++It) { // Access the stat and the value. const FVariantData& Stat = It.Value(); // Create an achievement object which should be reported to the server. const FString AchievementName(It.Key()); NSString* AchievementID = [NSString stringWithFString:AchievementName]; GKAchievement* Achievement = [[[GKAchievement alloc] initWithIdentifier:AchievementID] autorelease]; Achievement.showsCompletionBanner = YES; // Setup the percentage complete with the value we are writing from the variant type switch (Stat.GetType()) { case EOnlineKeyValuePairDataType::Int32: { int32 Value; Stat.GetValue(Value); Achievement.percentComplete = (float)Value; break; } case EOnlineKeyValuePairDataType::Float: { float Value; Stat.GetValue(Value); Achievement.percentComplete = Value; break; } default: { UE_LOG_ONLINE_ACHIEVEMENTS(Error, TEXT("FOnlineSubsystemIOS Trying to write an achievement with incompatible format. Not a float or int")); break; } } [UnreportedAchievements addObject:Achievement]; } // flush the achievements to the server if ([UnreportedAchievements count] > 0) { dispatch_async(dispatch_get_main_queue(), ^ { [GKAchievement reportAchievements : UnreportedAchievements withCompletionHandler : ^ (NSError* Error) { if (Error == nil) { for (GKAchievement* achievement in UnreportedAchievements) { FString AchievementId(achievement.identifier); UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Successfully reported achievement: %s, isCompleted:%d"), *AchievementId, [achievement isCompleted] ? 1 : 0); // Report any completed achievements to the game thread if ([achievement isCompleted]) { [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { TriggerOnAchievementUnlockedDelegates(PlayerId, AchievementId); return true; }]; } } } else { UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Failed to report achievements with error[%lld]"), [Error code]); } // Release any handle of the achievements back to the IOS gc [UnreportedAchievements release]; // Report whether this succeeded or not back to whoever is listening. WriteObject->WriteState = (Error == nil) ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed; // Report back to the game thread whether this succeeded. [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { CopiedDelegate.ExecuteIfBound(PlayerId, Error == nil); return true; }]; } ]; })
```

<a id="sym-537517"></a>

## FOnlineAchievementsIOS::WriteAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 132 · function

```
void FOnlineAchievementsIOS::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & InWriteObject,const FOnAchievementsWrittenDelegate & Delegate)
```

Текст тела в диапазоне Ctags · строки 132–238

```
135 Строка реализации — FOnAchievementsWrittenDelegate CopiedDelegate = Delegate;
138 Строка реализации — FOnlineAchievementsWriteRef WriteObject = InWriteObject;
139 Строка реализации — WriteObject->WriteState = EOnlineAsyncTaskState::InProgress;
141 Строка реализации — NSMutableArray* UnreportedAchievements = [NSMutableArray arrayWithCapacity:WriteObject->Properties.Num()];
142 Строка реализации — [UnreportedAchievements retain];
144 Строка реализации — int32 StatIdx = 0;
145 Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject->Properties); It; ++It)
148 Строка реализации — const FVariantData& Stat = It.Value();
151 Строка реализации — const FString AchievementName(It.Key());
152 Строка реализации — NSString* AchievementID = [NSString stringWithFString:AchievementName];
154 Строка реализации — GKAchievement* Achievement = [[[GKAchievement alloc] initWithIdentifier:AchievementID] autorelease];
155 Строка реализации — Achievement.showsCompletionBanner = YES;
158 Выбор ветви — switch (Stat.GetType())
160 Ветка — case EOnlineKeyValuePairDataType::Int32:
162 Строка реализации — int32 Value;
163 Строка реализации — Stat.GetValue(Value);
164 Строка реализации — Achievement.percentComplete = (float)Value;
166 Строка реализации — break;
168 Ветка — case EOnlineKeyValuePairDataType::Float:
170 Строка реализации — float Value;
171 Строка реализации — Stat.GetValue(Value);
172 Строка реализации — Achievement.percentComplete = Value;
174 Строка реализации — break;
176 Строка реализации — default:
178 Строка реализации — UE_LOG_ONLINE_ACHIEVEMENTS(Error, TEXT("FOnlineSubsystemIOS Trying to write an achievement with incompatible format. Not a float or int"));
179 Строка реализации — break;
183 Строка реализации — [UnreportedAchievements addObject:Achievement];
187 Условие в исходнике — if ([UnreportedAchievements count] > 0)
189 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
191 Строка реализации — [GKAchievement reportAchievements : UnreportedAchievements withCompletionHandler : ^ (NSError* Error)
193 Условие в исходнике — if (Error == nil)
195 Цикл — for (GKAchievement* achievement in UnreportedAchievements)
197 Строка реализации — FString AchievementId(achievement.identifier);
198 Строка реализации — UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("Successfully reported achievement: %s, isCompleted:%d"), *AchievementId, [achievement isCompleted] ? 1 : 0);
201 Условие в исходнике — if ([achievement isCompleted])
203 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
205 Строка реализации — TriggerOnAchievementUnlockedDelegates(PlayerId, AchievementId);
206 Возвращает — return true;
207 Строка реализации — }];
211 Альтернативная ветвь — else
213 Строка реализации — UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("Failed to report achievements with error[%lld]"), [Error code]);
217 Строка реализации — [UnreportedAchievements release];
220 Строка реализации — WriteObject->WriteState = (Error == nil) ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed;
223 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
225 Строка реализации — CopiedDelegate.ExecuteIfBound(PlayerId, Error == nil);
226 Возвращает — return true;
227 Строка реализации — }];
229 Строка реализации — ];
230 Строка реализации — });
232 Альтернативная ветвь — else
234 Строка реализации — UE_LOG_ONLINE_ACHIEVEMENTS(Warning, TEXT("No achievements were written to be flushed"));
235 Строка реализации — WriteObject->WriteState = EOnlineAsyncTaskState::Failed;
236 Строка реализации — CopiedDelegate.ExecuteIfBound(PlayerId, false);
```

<a id="sym-537518"></a>

## FOnlineAchievementsIOS::GetCachedAchievement

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 241 · function

```
EOnlineCachedResult::Type FOnlineAchievementsIOS::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

AST · строки 241–253

```
243 Цикл — for (int32 AchievementIdx = 0; AchievementIdx < Achievements.Num(); AchievementIdx++)
245   Если (Achievements[AchievementIdx].Id == AchievementId)
247     Записывает в OutAchievement значение Achievements[AchievementIdx]
248     Возвращает EOnlineCachedResult::Success
252 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-537519"></a>

## FOnlineAchievementsIOS::GetCachedAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 256 · function

```
EOnlineCachedResult::Type FOnlineAchievementsIOS::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

AST · строки 256–263

```
259 Записывает в OutAchievements значение Achievements
262 Возвращает (OutAchievements.Num() > 0) ? EOnlineCachedResult::Success : EOnlineCachedResult::NotFound
```

<a id="sym-537520"></a>

## FOnlineAchievementsIOS::GetCachedAchievementDescription

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 265 · function

```
EOnlineCachedResult::Type FOnlineAchievementsIOS::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

AST · строки 265–276

```
267 Если (FOnlineAchievementDesc* FoundDesc = AchievementDescriptions.Find(AchievementId))
269   Записывает в OutAchievementDesc значение *FoundDesc
270   Возвращает EOnlineCachedResult::Success
272 Иначе
274   Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-537521"></a>

## FOnlineAchievementsIOS::ResetAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.cpp, строка 279 · function

```
bool FOnlineAchievementsIOS::ResetAchievements(const FUniqueNetId & PlayerId)
```

AST с фрагментами · строки 279–303

```
281 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { [GKAchievement resetAchievementsWithCompletionHandler : ^(NSError *error) { bool bSuccess = error == NULL; UE_LOG_ONLINE_ACHIEVEMENTS(Display, TEXT("FOnlineAchievementsIOS::ResetAchievements - %d"), bSuccess ? 1 : 0); if (bSuccess) { // Wipe out the achievement descriptions back on the game thread. [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { Achievements.Empty(); AchievementDescriptions.Empty(); return true; }]; } } ]; })
302 Возвращает true
```

<a id="sym-537522"></a>

## FOnlineAchievementsIOS::FOnlineAchievementsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 18 · function

```
FOnlineAchievementsIOS::FOnlineAchievementsIOS()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-537523"></a>

## FOnlineAchievementsIOS::WriteAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 30 · prototype

```
void FOnlineAchievementsIOS::WriteAchievements(const FUniqueNetId & PlayerId,FOnlineAchievementsWriteRef & WriteObject,const FOnAchievementsWrittenDelegate & Delegate=FOnAchievementsWrittenDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537517)

Комментарий исходника

```
~ Begin IOnlineAchievements Interface
```

<a id="sym-537524"></a>

## FOnlineAchievementsIOS::QueryAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 31 · prototype

```
void FOnlineAchievementsIOS::QueryAchievements(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537515)

<a id="sym-537525"></a>

## FOnlineAchievementsIOS::QueryAchievementDescriptions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 32 · prototype

```
void FOnlineAchievementsIOS::QueryAchievementDescriptions(const FUniqueNetId & PlayerId,const FOnQueryAchievementsCompleteDelegate & Delegate=FOnQueryAchievementsCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537516)

<a id="sym-537526"></a>

## FOnlineAchievementsIOS::GetCachedAchievement

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 33 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsIOS::GetCachedAchievement(const FUniqueNetId & PlayerId,const FString & AchievementId,FOnlineAchievement & OutAchievement)
```

[Разбор связанной реализации](symbols-0538.md#sym-537518)

<a id="sym-537527"></a>

## FOnlineAchievementsIOS::GetCachedAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 34 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsIOS::GetCachedAchievements(const FUniqueNetId & PlayerId,TArray<FOnlineAchievement> & OutAchievements)
```

[Разбор связанной реализации](symbols-0538.md#sym-537519)

<a id="sym-537528"></a>

## FOnlineAchievementsIOS::GetCachedAchievementDescription

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 35 · prototype

```
EOnlineCachedResult::Type FOnlineAchievementsIOS::GetCachedAchievementDescription(const FString & AchievementId,FOnlineAchievementDesc & OutAchievementDesc)
```

[Разбор связанной реализации](symbols-0538.md#sym-537520)

<a id="sym-537529"></a>

## FOnlineAchievementsIOS::ResetAchievements

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 37 · prototype

```
bool FOnlineAchievementsIOS::ResetAchievements(const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537521)

<a id="sym-537530"></a>

## FOnlineAchievementsIOS::FOnlineAchievementsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 47 · prototype

```
FOnlineAchievementsIOS::FOnlineAchievementsIOS(class FOnlineSubsystemIOS * InSubsystem)
```

[Разбор связанной реализации](symbols-0538.md#sym-537514)

Комментарий исходника

```
Constructor

@param InSubsystem - A reference to the owning subsystem
```

<a id="sym-537531"></a>

## FOnlineAchievementsIOS::~FOnlineAchievementsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAchievementsInterfaceIOS.h, строка 53 · function

```
FOnlineAchievementsIOS::~FOnlineAchievementsIOS()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-537532"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineAppStoreUtils.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryAppBundleIdResponse,NSDictionary *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryAppBundleIdResponse,NSDictionary *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-537533"></a>

## FOnlineExternalUIIOS::FOnlineExternalUIIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 8 · function

```
FOnlineExternalUIIOS::FOnlineExternalUIIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST · строки 8–12

```
9 Инициализирует — : Subsystem(InSubsystem)
11 Вызывает check(InSubsystem != nullptr)
```

<a id="sym-537534"></a>

## FOnlineExternalUIIOS::ShowLoginUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 14 · function

```
bool FOnlineExternalUIIOS::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 14–36

```
16 Объявляет — FOnlineIdentityIOS* IdentityInterface = static_cast<FOnlineIdentityIOS*>(Subsystem->GetIdentityInterface().Get());
18 Вызывает check(IdentityInterface != nullptr)
20 Если (FUniqueNetIdPtr UniqueNetId = IdentityInterface->GetUniquePlayerId(ControllerIndex))
22   Вызывает Delegate.ExecuteIfBound(UniqueNetId, ControllerIndex, FOnlineError::Success())
23   Возвращает true
29 Записывает в CopiedDelegate значение Delegate
32 Записывает в CompleteDelegate значение IdentityInterface->AddOnLoginCompleteDelegate_Handle(ControllerIndex, FOnLoginCompleteDelegate::CreateRaw(this, &FOnlineExternalUIIOS::OnLoginComplete))
33 Вызывает IdentityInterface->Login(ControllerIndex, FOnlineAccountCredentials())
35 Возвращает true
```

<a id="sym-537535"></a>

## FOnlineExternalUIIOS::ShowFriendsUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 38 · function

```
bool FOnlineExternalUIIOS::ShowFriendsUI(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-537536"></a>

## FOnlineExternalUIIOS::ShowInviteUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 43 · function

```
bool FOnlineExternalUIIOS::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-537537"></a>

## FOnlineExternalUIIOS::ShowAchievementsUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 48 · function

```
bool FOnlineExternalUIIOS::ShowAchievementsUI(int32 LocalUserNum)
```

AST с фрагментами · строки 48–54

```
51 Объявляет — extern CORE_API void IOSShowAchievementsUI();
52 Вызывает IOSShowAchievementsUI()
53 Возвращает true
```

<a id="sym-537538"></a>

## FOnlineExternalUIIOS::ShowLeaderboardUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 56 · function

```
bool FOnlineExternalUIIOS::ShowLeaderboardUI(const FString & LeaderboardName)
```

AST с фрагментами · строки 56–61

```
58 Объявляет — extern CORE_API void IOSShowLeaderboardUI(const FString& CategoryName);
59 Вызывает IOSShowLeaderboardUI(LeaderboardName)
60 Возвращает true
```

<a id="sym-537539"></a>

## FOnlineExternalUIIOS::ShowWebURL

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 63 · function

```
bool FOnlineExternalUIIOS::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

AST · строки 63–68

```
65 Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
67 Возвращает true
```

<a id="sym-537540"></a>

## FOnlineExternalUIIOS::CloseWebURL

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 70 · function

```
bool FOnlineExternalUIIOS::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-537541"></a>

## FOnlineExternalUIIOS::ShowProfileUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 75 · function

```
bool FOnlineExternalUIIOS::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

AST с фрагментами · строки 75–84

```
77 Если (Delegate.IsBound())
79   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("Game Center does not support delegate for notification of profile ui closure."))
82 Объявляет — extern CORE_API bool IOSShowDashboardUI();
83 Возвращает IOSShowDashboardUI()
```

<a id="sym-537542"></a>

## FOnlineExternalUIIOS::ShowAccountUpgradeUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 86 · function

```
bool FOnlineExternalUIIOS::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–89

```
88 Возвращает false
```

<a id="sym-537543"></a>

## FOnlineExternalUIIOS::ShowStoreUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 91 · function

```
bool FOnlineExternalUIIOS::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–94

```
93 Возвращает false
```

<a id="sym-537544"></a>

## FOnlineExternalUIIOS::ShowSendMessageUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 96 · function

```
bool FOnlineExternalUIIOS::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-537545"></a>

## FOnlineExternalUIIOS::OnLoginComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.cpp, строка 101 · function

```
void FOnlineExternalUIIOS::OnLoginComplete(int ControllerIndex,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & ErrorString)
```

AST · строки 101–117

```
103 Объявляет — FOnlineError Error(bWasSuccessful);
104 Вызывает Error.SetFromErrorCode(ErrorString)
106 Объявляет — FOnlineIdentityIOS* IdentityInterface = static_cast<FOnlineIdentityIOS*>(Subsystem->GetIdentityInterface().Get());
107 Объявляет — FUniqueNetIdIOSPtr UniqueNetId;
108 Если (bWasSuccessful)
110   Объявляет — const FString PlayerId(FOnlineSubsystemIOS::GetPlayerId(IdentityInterface->GetLocalGameCenterUser()));
111   Записывает в UniqueNetId значение FUniqueNetIdIOS::Create(PlayerId)
113 Вызывает CopiedDelegate.ExecuteIfBound(UniqueNetId, ControllerIndex, Error)
115 Вызывает check(IdentityInterface != nullptr)
116 Вызывает IdentityInterface->ClearOnLoginCompleteDelegate_Handle(ControllerIndex, CompleteDelegate)
```

<a id="sym-537546"></a>

## FOnlineExternalUIIOS::ShowLoginUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 19 · prototype

```
bool FOnlineExternalUIIOS::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537534)

Комментарий исходника

```
~ Begin IOnlineExternalUI Interface
```

<a id="sym-537547"></a>

## FOnlineExternalUIIOS::ShowAccountCreationUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 20 · function

```
bool FOnlineExternalUIIOS::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-537548"></a>

## FOnlineExternalUIIOS::ShowFriendsUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 21 · prototype

```
bool FOnlineExternalUIIOS::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0538.md#sym-537535)

<a id="sym-537549"></a>

## FOnlineExternalUIIOS::ShowInviteUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 22 · prototype

```
bool FOnlineExternalUIIOS::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0538.md#sym-537536)

<a id="sym-537550"></a>

## FOnlineExternalUIIOS::ShowAchievementsUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 23 · prototype

```
bool FOnlineExternalUIIOS::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0538.md#sym-537537)

<a id="sym-537551"></a>

## FOnlineExternalUIIOS::ShowLeaderboardUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 24 · prototype

```
bool FOnlineExternalUIIOS::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537538)

<a id="sym-537552"></a>

## FOnlineExternalUIIOS::ShowWebURL

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 25 · prototype

```
bool FOnlineExternalUIIOS::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate=FOnShowWebUrlClosedDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537539)

<a id="sym-537553"></a>

## FOnlineExternalUIIOS::CloseWebURL

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 26 · prototype

```
bool FOnlineExternalUIIOS::CloseWebURL()
```

[Разбор связанной реализации](symbols-0538.md#sym-537540)

<a id="sym-537554"></a>

## FOnlineExternalUIIOS::ShowProfileUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 27 · prototype

```
bool FOnlineExternalUIIOS::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate=FOnProfileUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537541)

<a id="sym-537555"></a>

## FOnlineExternalUIIOS::ShowAccountUpgradeUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 28 · prototype

```
bool FOnlineExternalUIIOS::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537542)

<a id="sym-537556"></a>

## FOnlineExternalUIIOS::ShowStoreUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 29 · prototype

```
bool FOnlineExternalUIIOS::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate=FOnShowStoreUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537543)

<a id="sym-537557"></a>

## FOnlineExternalUIIOS::ShowSendMessageUI

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 30 · prototype

```
bool FOnlineExternalUIIOS::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate=FOnShowSendMessageUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537544)

<a id="sym-537558"></a>

## FOnlineExternalUIIOS::OnLoginComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineExternalUIInterfaceIOS.h, строка 38 · prototype

```
void FOnlineExternalUIIOS::OnLoginComplete(int ControllerIndex,bool bWasSuccessful,const FUniqueNetId & UserId,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0538.md#sym-537545)

<a id="sym-537559"></a>

## FOnlineFriendIOS::GetUserId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 10 · function

```
FUniqueNetIdRef FOnlineFriendIOS::GetUserId() const
```

AST · строки 10–13

```
12 Возвращает UserId
```

<a id="sym-537560"></a>

## FOnlineFriendIOS::GetRealName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 15 · function

```
FString FOnlineFriendIOS::GetRealName() const
```

AST · строки 15–20

```
17 Объявляет — FString Result;
18 Вызывает GetAccountData(TEXT("nickname"), Result)
19 Возвращает Result
```

<a id="sym-537561"></a>

## FOnlineFriendIOS::GetDisplayName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 22 · function

```
FString FOnlineFriendIOS::GetDisplayName(const FString & Platform) const
```

AST · строки 22–27

```
24 Объявляет — FString Result;
25 Вызывает GetAccountData(TEXT("nickname"), Result)
26 Возвращает Result
```

<a id="sym-537562"></a>

## FOnlineFriendIOS::GetUserAttribute

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 29 · function

```
bool FOnlineFriendIOS::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

Возвращает результат GetAccountData с аргументами AttrName, OutAttrValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GetAccountData(AttrName, OutAttrValue)
```

<a id="sym-537563"></a>

## FOnlineFriendIOS::GetInviteStatus

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 34 · function

```
EInviteStatus::Type FOnlineFriendIOS::GetInviteStatus() const
```

AST · строки 34–37

```
36 Возвращает EInviteStatus::Accepted
```

<a id="sym-537564"></a>

## FOnlineFriendIOS::GetPresence

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 39 · function

```
const FOnlineUserPresence & FOnlineFriendIOS::GetPresence() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Presence
```

<a id="sym-537565"></a>

## FOnlineFriendsIOS::FOnlineFriendsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 46 · function

```
FOnlineFriendsIOS::FOnlineFriendsIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST · строки 46–51

```
46 Инициализирует — :IOSSubsystem(InSubsystem)
48 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsIOS::FOnlineFriendsIOS()"))
49 Вызывает check(IOSSubsystem)
50 Записывает в IdentityInterface значение (FOnlineIdentityIOS*)InSubsystem->GetIdentityInterface().Get()
```

<a id="sym-537566"></a>

## FOnlineFriendsIOS::ReadFriendsList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 53 · function

```
bool FOnlineFriendsIOS::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST · строки 53–58

```
55 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsIOS::ReadFriendsList()"))
56 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, FString(TEXT("ReadFriendsList() is not supported as of UE 4.21")))
57 Возвращает false
```

<a id="sym-537567"></a>

## FOnlineFriendsIOS::DeleteFriendsList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 60 · function

```
bool FOnlineFriendsIOS::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate)
```

AST · строки 60–64

```
62 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, FString(TEXT("DeleteFriendsList() is not supported")))
63 Возвращает false
```

<a id="sym-537568"></a>

## FOnlineFriendsIOS::SendInvite

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 66 · function

```
bool FOnlineFriendsIOS::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 66–70

```
68 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString(TEXT("SendInvite() is not supported")))
69 Возвращает false
```

<a id="sym-537569"></a>

## FOnlineFriendsIOS::AcceptInvite

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 72 · function

```
bool FOnlineFriendsIOS::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate)
```

AST · строки 72–76

```
74 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString(TEXT("AcceptInvite() is not supported")))
75 Возвращает false
```

<a id="sym-537570"></a>

## FOnlineFriendsIOS::RejectInvite

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 78 · function

```
bool FOnlineFriendsIOS::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 78–82

```
80 Вызывает TriggerOnRejectInviteCompleteDelegates(LocalUserNum, false, FriendId, ListName, FString(TEXT("RejectInvite() is not supported")))
81 Возвращает false
```

<a id="sym-537571"></a>

## FOnlineFriendsIOS::SetFriendAlias

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 84 · function

```
void FOnlineFriendsIOS::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate)
```

AST · строки 84–92

```
86 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
87 Вызывает IOSSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsIOS::SetFriendAlias is currently not supported")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-537572"></a>

## FOnlineFriendsIOS::SetFriendAlias::__anon3aaa97390102

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 88 · function

```
FOnlineFriendsIOS::SetFriendAlias::__anon3aaa97390102()
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
89 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsIOS::SetFriendAlias is currently not supported"))
90 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-537573"></a>

## FOnlineFriendsIOS::DeleteFriendAlias

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 94 · function

```
void FOnlineFriendsIOS::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate)
```

AST · строки 94–102

```
96 Объявляет — FUniqueNetIdRef FriendIdRef = FriendId.AsShared();
97 Вызывает IOSSubsystem->ExecuteNextTick([LocalUserNum, FriendIdRef, ListName, Delegate]() { UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsIOS::DeleteFriendAlias is currently not supported")); Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-537574"></a>

## FOnlineFriendsIOS::DeleteFriendAlias::__anon3aaa97390202

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 98 · function

```
FOnlineFriendsIOS::DeleteFriendAlias::__anon3aaa97390202()
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [LocalUserNum, FriendIdRef, ListName, Delegate]
99 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("FOnlineFriendsIOS::DeleteFriendAlias is currently not supported"))
100 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendIdRef, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-537575"></a>

## FOnlineFriendsIOS::DeleteFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 104 · function

```
bool FOnlineFriendsIOS::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 104–108

```
106 Вызывает TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, FriendId, ListName, FString(TEXT("DeleteFriend() is not supported")))
107 Возвращает false
```

<a id="sym-537576"></a>

## FOnlineFriendsIOS::GetFriendsList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 110 · function

```
bool FOnlineFriendsIOS::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

AST · строки 110–120

```
112 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsIOS::GetFriendsList()"))
114 Цикл — for (int32 Idx=0; Idx < CachedFriends.Num(); Idx++)
116   Вызывает OutFriends.Add(CachedFriends[Idx])
119 Возвращает true
```

<a id="sym-537577"></a>

## FOnlineFriendsIOS::GetFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 122 · function

```
TSharedPtr<FOnlineFriend> FOnlineFriendsIOS::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 122–138

```
124 Объявляет — TSharedPtr<FOnlineFriend> Result;
126 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsIOS::GetFriend()"))
128 Цикл — for (int32 Idx=0; Idx < CachedFriends.Num(); Idx++)
130   Если (*(CachedFriends[Idx]->GetUserId()) == FriendId)
132     Записывает в Result значение CachedFriends[Idx]
133     Выходит из ближайшего цикла или switch — break;
137 Возвращает Result
```

<a id="sym-537578"></a>

## FOnlineFriendsIOS::IsFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 140 · function

```
bool FOnlineFriendsIOS::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 140–151

```
142 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsIOS::IsFriend()"))
144 Объявляет — TSharedPtr<FOnlineFriend> Friend = GetFriend(LocalUserNum,FriendId,ListName);
145 Если (Friend.IsValid() && Friend->GetInviteStatus() == EInviteStatus::Accepted)
148   Возвращает true
150 Возвращает false
```

<a id="sym-537579"></a>

## FOnlineFriendsIOS::QueryRecentPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 153 · function

```
bool FOnlineFriendsIOS::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

AST · строки 153–160

```
155 Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FOnlineFriendsIOS::QueryRecentPlayers()"))
157 Вызывает TriggerOnQueryRecentPlayersCompleteDelegates(UserId, Namespace, false, TEXT("not implemented"))
159 Возвращает false
```

<a id="sym-537580"></a>

## FOnlineFriendsIOS::GetRecentPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 162 · function

```
bool FOnlineFriendsIOS::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–165

```
164 Возвращает false
```

<a id="sym-537581"></a>

## FOnlineFriendsIOS::DumpRecentPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 167 · function

```
void FOnlineFriendsIOS::DumpRecentPlayers() const
```

AST · строки 167–170

```
168 Пустое тело функции.
```

<a id="sym-537582"></a>

## FOnlineFriendsIOS::BlockPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 172 · function

```
bool FOnlineFriendsIOS::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-537583"></a>

## FOnlineFriendsIOS::UnblockPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 177 · function

```
bool FOnlineFriendsIOS::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-537584"></a>

## FOnlineFriendsIOS::QueryBlockedPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 182 · function

```
bool FOnlineFriendsIOS::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–185

```
184 Возвращает false
```

<a id="sym-537585"></a>

## FOnlineFriendsIOS::GetBlockedPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 187 · function

```
bool FOnlineFriendsIOS::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–190

```
189 Возвращает false
```

<a id="sym-537586"></a>

## FOnlineFriendsIOS::DumpBlockedPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.cpp, строка 192 · function

```
void FOnlineFriendsIOS::DumpBlockedPlayers() const
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-537587"></a>

## FOnlineFriendIOS::GetUserId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 23 · prototype

```
FUniqueNetIdRef FOnlineFriendIOS::GetUserId() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537559)

<a id="sym-537588"></a>

## FOnlineFriendIOS::GetRealName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 24 · prototype

```
FString FOnlineFriendIOS::GetRealName() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537560)

<a id="sym-537589"></a>

## FOnlineFriendIOS::GetDisplayName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 25 · prototype

```
FString FOnlineFriendIOS::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537561)

<a id="sym-537590"></a>

## FOnlineFriendIOS::GetUserAttribute

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 26 · prototype

```
bool FOnlineFriendIOS::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537562)

<a id="sym-537591"></a>

## FOnlineFriendIOS::GetInviteStatus

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 30 · prototype

```
EInviteStatus::Type FOnlineFriendIOS::GetInviteStatus() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537563)

<a id="sym-537592"></a>

## FOnlineFriendIOS::GetPresence

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 31 · prototype

```
const FOnlineUserPresence & FOnlineFriendIOS::GetPresence() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537564)

<a id="sym-537593"></a>

## FOnlineFriendIOS::FOnlineFriendIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 38 · function

```
FOnlineFriendIOS::FOnlineFriendIOS(const FString & InUserId=TEXT (""))
```

AST · строки 38–41

```
39 Инициализирует — : UserId(FUniqueNetIdIOS::Create(InUserId))
40 Пустое тело функции.
```

<a id="sym-537594"></a>

## FOnlineFriendIOS::~FOnlineFriendIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 46 · function

```
FOnlineFriendIOS::~FOnlineFriendIOS()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-537595"></a>

## FOnlineFriendIOS::GetAccountData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 58 · function

```
bool FOnlineFriendIOS::GetAccountData(const FString & Key,FString & OutVal) const
```

AST · строки 58–67

```
60 Объявляет — const FString* FoundVal = AccountData.Find(Key);
61 Если (FoundVal != NULL)
63   Записывает в OutVal значение *FoundVal
64   Возвращает true
66 Возвращает false
```

<a id="sym-537596"></a>

## FOnlineFriendsIOS::ReadFriendsList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 94 · prototype

```
bool FOnlineFriendsIOS::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate=FOnReadFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537566)

<a id="sym-537597"></a>

## FOnlineFriendsIOS::DeleteFriendsList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 95 · prototype

```
bool FOnlineFriendsIOS::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate=FOnDeleteFriendsListComplete ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537567)

<a id="sym-537598"></a>

## FOnlineFriendsIOS::SendInvite

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 96 · prototype

```
bool FOnlineFriendsIOS::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate=FOnSendInviteComplete ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537568)

<a id="sym-537599"></a>

## FOnlineFriendsIOS::AcceptInvite

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 97 · prototype

```
bool FOnlineFriendsIOS::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate=FOnAcceptInviteComplete ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537569)

<a id="sym-537600"></a>

## FOnlineFriendsIOS::RejectInvite

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 98 · prototype

```
bool FOnlineFriendsIOS::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537570)

<a id="sym-537601"></a>

## FOnlineFriendsIOS::SetFriendAlias

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 99 · prototype

```
void FOnlineFriendsIOS::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate=FOnSetFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537571)

<a id="sym-537602"></a>

## FOnlineFriendsIOS::DeleteFriendAlias

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 100 · prototype

```
void FOnlineFriendsIOS::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate=FOnDeleteFriendAliasComplete ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537573)

<a id="sym-537603"></a>

## FOnlineFriendsIOS::DeleteFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 101 · prototype

```
bool FOnlineFriendsIOS::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537575)

<a id="sym-537604"></a>

## FOnlineFriendsIOS::GetFriendsList

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 102 · prototype

```
bool FOnlineFriendsIOS::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

[Разбор связанной реализации](symbols-0538.md#sym-537576)

<a id="sym-537605"></a>

## FOnlineFriendsIOS::GetFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 103 · prototype

```
TSharedPtr<FOnlineFriend> FOnlineFriendsIOS::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537577)

<a id="sym-537606"></a>

## FOnlineFriendsIOS::IsFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 104 · prototype

```
bool FOnlineFriendsIOS::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537578)

<a id="sym-537607"></a>

## FOnlineFriendsIOS::QueryRecentPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 105 · prototype

```
bool FOnlineFriendsIOS::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0538.md#sym-537579)

<a id="sym-537608"></a>

## FOnlineFriendsIOS::GetRecentPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 106 · prototype

```
bool FOnlineFriendsIOS::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

[Разбор связанной реализации](symbols-0538.md#sym-537580)

<a id="sym-537609"></a>

## FOnlineFriendsIOS::DumpRecentPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 107 · prototype

```
void FOnlineFriendsIOS::DumpRecentPlayers() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537581)

<a id="sym-537610"></a>

## FOnlineFriendsIOS::BlockPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 108 · prototype

```
bool FOnlineFriendsIOS::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537582)

<a id="sym-537611"></a>

## FOnlineFriendsIOS::UnblockPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 109 · prototype

```
bool FOnlineFriendsIOS::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537583)

<a id="sym-537612"></a>

## FOnlineFriendsIOS::QueryBlockedPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 110 · prototype

```
bool FOnlineFriendsIOS::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537584)

<a id="sym-537613"></a>

## FOnlineFriendsIOS::GetBlockedPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 111 · prototype

```
bool FOnlineFriendsIOS::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

[Разбор связанной реализации](symbols-0538.md#sym-537585)

<a id="sym-537614"></a>

## FOnlineFriendsIOS::DumpBlockedPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 112 · prototype

```
void FOnlineFriendsIOS::DumpBlockedPlayers() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537586)

<a id="sym-537615"></a>

## FOnlineFriendsIOS::~FOnlineFriendsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineFriendsInterfaceIOS.h, строка 119 · function

```
FOnlineFriendsIOS::~FOnlineFriendsIOS()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-537616"></a>

## FOnlineIdentityIOS::FOnlineIdentityIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 13 · function

```
FOnlineIdentityIOS::FOnlineIdentityIOS()
```

AST · строки 13–16

```
14 Инициализирует — : UniqueNetId(nullptr)
15 Пустое тело функции.
```

<a id="sym-537617"></a>

## FOnlineIdentityIOS::FOnlineIdentityIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 18 · function

```
FOnlineIdentityIOS::FOnlineIdentityIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST · строки 18–22

```
19 Инициализирует — : UniqueNetId(nullptr) , Subsystem(InSubsystem)
21 Пустое тело функции.
```

<a id="sym-537618"></a>

## FOnlineIdentityIOS::GetUserAccount

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 24 · function

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityIOS::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 24–29

```
27 Объявляет — TSharedPtr<FUserOnlineAccount> Result;
28 Возвращает Result
```

<a id="sym-537619"></a>

## FOnlineIdentityIOS::GetAllUserAccounts

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 31 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityIOS::GetAllUserAccounts() const
```

AST · строки 31–36

```
34 Объявляет — TArray<TSharedPtr<FUserOnlineAccount> > Result;
35 Возвращает Result
```

<a id="sym-537620"></a>

## FOnlineIdentityIOS::Login

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 38 · function

```
bool FOnlineIdentityIOS::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST с фрагментами · строки 38–110

```
41 Если (LocalUserNum != 0 || bLoginInProgress)
43   Возвращает false
46 Записывает в bLoginInProgress значение true
49 Вызывает dispatch_async(dispatch_get_main_queue(), ^ { // Game Center state cannot be checked until authenticateHandler is set. Also, when setting authenticateHandler the Game Center // authentication process starts and a login screen may be shown to the user if the device is not logged into Game Center. // This is the reason it is set on the first login call instead of in an Init method or in the constructor // There is no way to show this login screen again from the app if the user discards it // If the device was logged into Game Center it will be shown a welcome message that will fade out after a few seconds // Once the authenticateHandler is set all Game Center status changes will be reported through it including first authentication // result. That is, if the device was already logged into Game Center when we set the authenticateHandler we will receive a notification // on it // The user can move to background at anytime and logout or change identity from device settings. // Logout events are reported as errors in the handler so will have a non nil Error // Login events are reported as non errors so will have a nill Error and [GKLocalPlayer localPlayer].isAuthenticated == YES if ([GKLocalPlayer localPlayer].authenticateHandler == nil) { [GKLocalPlayer localPlayer].authenticateHandler = (^(UIViewController* ViewController, NSError *Error) { if (ViewController == nil) { // Game Center notified a change of state. Identify what happened and handle the change from game thread FGamCenterEvent Event = GetCurrentGameCenterEvent(Error); [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void) { HandleGamCenterEvent(Event, bLoginInProgress); bLoginInProgress = false; return true; }]; } else { // Game Center has provided a view controller for us to fulfill some needed actions, present it from main thread. UE_LOG_ONLINE_IDENTITY(Log, TEXT("Showing Game Center's provided UI for additional actions")); dispatch_async(dispatch_get_main_queue(), ^ { [[IOSAppDelegate GetDelegate].IOSController presentViewController:ViewController animated:YES completion:nil]; }); } })
```

<a id="sym-537621"></a>

## FOnlineIdentityIOS::Logout

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 112 · function

```
bool FOnlineIdentityIOS::Logout(int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–118

```
117 Возвращает false
```

<a id="sym-537622"></a>

## FOnlineIdentityIOS::HandleGamCenterEvent

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 120 · function

```
void FOnlineIdentityIOS::HandleGamCenterEvent(const FGamCenterEvent & Event,bool bTriggerLoginComplete)
```

AST · строки 120–165

```
122 Вызывает check(Event.HasValue() || Event.HasError())
125 Объявляет — FUniqueNetIdIOSPtr PreviousUniqueNetId = MoveTemp(UniqueNetId);
126 Объявляет — bool bWasLoggedIn = PreviousUniqueNetId.IsValid();
128 Если (Event.HasValue())
130   Записывает в UniqueNetId значение Event.GetValue()
132   Если (bTriggerLoginComplete)
134     Вызывает TriggerOnLoginCompleteDelegates(0, true, *UniqueNetId, TEXT(""))
137   Если (!bWasLoggedIn || (*PreviousUniqueNetId != *UniqueNetId))
139     Если (bWasLoggedIn)
141       Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Game Center device session closed for user %s"), *PreviousUniqueNetId->UniqueNetIdStr)
143     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Game Center device session started for user %s"), *UniqueNetId->UniqueNetIdStr)
145     Вызывает TriggerOnLoginStatusChangedDelegates(0, bWasLoggedIn? ELoginStatus::LoggedIn : ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *UniqueNetId)
146     Вызывает TriggerOnLoginChangedDelegates(0)
149 Иначе
151   Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("%s"), *Event.GetError())
153   Если (bTriggerLoginComplete)
155     Вызывает TriggerOnLoginCompleteDelegates(0, false, *FUniqueNetIdIOS::EmptyId(), Event.GetError())
158   Если (bWasLoggedIn)
160     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Game Center device session closed for user %s"), *PreviousUniqueNetId->UniqueNetIdStr)
161     Вызывает TriggerOnLoginStatusChangedDelegates(0, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *FUniqueNetIdIOS::EmptyId())
162     Вызывает TriggerOnLoginChangedDelegates(0)
```

<a id="sym-537623"></a>

## FOnlineIdentityIOS::GetCurrentGameCenterEvent

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 167 · function

```
FOnlineIdentityIOS::FGamCenterEvent FOnlineIdentityIOS::GetCurrentGameCenterEvent(NSError * Error)
```

AST с фрагментами · строки 167–207

```
169 Если (Error)
172   Объявляет — NSString *errstr = [Error localizedDescription]; UE_LOG_ONLINE_IDENTITY(Warning, TEXT("Game Center reported an error: %s]"), *FString(errstr));
175   Возвращает MakeError(TEXT("Game Center reported an authentication error"))
177 Иначе
177   Если ([GKLocalPlayer localPlayer].isAuthenticated == YES)
180     Объявляет — GKLocalPlayer* GKLocalUser = [GKLocalPlayer localPlayer];
182     Если ([GKPlayer respondsToSelector:@selector(scopedIDsArePersistent)] == YES)
185       Возвращает MakeError(TEXT("The user could not be authenticated with a persistent id by Game Center"))
188     Объявляет — NSString* GameCenterPlayerId = FOnlineSubsystemIOS::GetPlayerId(GKLocalUser);
189     Если ([GameCenterPlayerId isEqualToString: @"UnknownID"])
194       Возвращает MakeError(TEXT("UnknownID player id received. If a proper id is not received on following login attempt try logout and login from Game Center from the iOS device settings"))
197     Объявляет — FString PlayerId(GameCenterPlayerId);
198     Вызывает UE_LOG_ONLINE_IDENTITY(Log, TEXT("Active user for Game Center is %s"), *PlayerId)
200     Возвращает MakeValue(FUniqueNetIdIOS::Create(MoveTemp(PlayerId)))
202   Иначе
205     Возвращает MakeError(TEXT("The user could not be authenticated by Game Center"))
```

<a id="sym-537624"></a>

## FOnlineIdentityIOS::AutoLogin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 209 · function

```
bool FOnlineIdentityIOS::AutoLogin(int32 LocalUserNum)
```

AST · строки 209–212

```
211 Возвращает Login( LocalUserNum, FOnlineAccountCredentials() )
```

<a id="sym-537625"></a>

## FOnlineIdentityIOS::GetLoginStatus

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 214 · function

```
ELoginStatus::Type FOnlineIdentityIOS::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 214–223

```
217 Если (LocalUserNum != 0)
219   Возвращает ELoginStatus::NotLoggedIn
222 Возвращает UniqueNetId.IsValid()? ELoginStatus::LoggedIn : ELoginStatus::NotLoggedIn
```

<a id="sym-537626"></a>

## FOnlineIdentityIOS::GetLoginStatus

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 225 · function

```
ELoginStatus::Type FOnlineIdentityIOS::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 225–228

```
227 Возвращает UniqueNetId.IsValid() && UserId == *UniqueNetId? ELoginStatus::LoggedIn : ELoginStatus::NotLoggedIn
```

<a id="sym-537627"></a>

## FOnlineIdentityIOS::GetUniquePlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 230 · function

```
FUniqueNetIdPtr FOnlineIdentityIOS::GetUniquePlayerId(int32 LocalUserNum) const
```

AST · строки 230–239

```
233 Если (LocalUserNum != 0)
235   Возвращает nullptr
238 Возвращает UniqueNetId
```

<a id="sym-537628"></a>

## FOnlineIdentityIOS::CreateUniquePlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 241 · function

```
FUniqueNetIdPtr FOnlineIdentityIOS::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

AST · строки 241–254

```
243 Если (Bytes && Size == sizeof(uint64))
245   Объявляет — int32 StrLen = FCString::Strlen((TCHAR*)Bytes);
246   Если (StrLen > 0)
248     Объявляет — FString StrId((TCHAR*)Bytes);
249     Возвращает FUniqueNetIdIOS::Create(StrId)
253 Возвращает NULL
```

<a id="sym-537629"></a>

## FOnlineIdentityIOS::CreateUniquePlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 256 · function

```
FUniqueNetIdPtr FOnlineIdentityIOS::CreateUniquePlayerId(const FString & Str)
```

Возвращает результат FUniqueNetIdIOS::Create с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает FUniqueNetIdIOS::Create(Str)
```

<a id="sym-537630"></a>

## FOnlineIdentityIOS::GetPlayerNickname

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 261 · function

```
FString FOnlineIdentityIOS::GetPlayerNickname(int32 LocalUserNum) const
```

AST с фрагментами · строки 261–282

```
264 Если (LocalUserNum != 0)
266   Возвращает FString()
269 Объявляет — GKLocalPlayer* LocalPlayer = GetLocalGameCenterUser();
271 Если (LocalPlayer != nil)
273   Объявляет — NSString* PersonaName = [LocalPlayer alias];
275   Если (PersonaName != nil)
277     Возвращает FString(PersonaName)
281 Возвращает FString()
```

<a id="sym-537631"></a>

## FOnlineIdentityIOS::GetPlayerNickname

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 284 · function

```
FString FOnlineIdentityIOS::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 284–292

```
286 Если (UniqueNetId.IsValid() && UserId == *UniqueNetId)
288   Возвращает GetPlayerNickname(0)
291 Возвращает FString()
```

<a id="sym-537632"></a>

## FOnlineIdentityIOS::GetAuthToken

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 294 · function

```
FString FOnlineIdentityIOS::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 294–298

```
296 Объявляет — FString ResultToken;
297 Возвращает ResultToken
```

<a id="sym-537633"></a>

## FOnlineIdentityIOS::RevokeAuthToken

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 300 · function

```
void FOnlineIdentityIOS::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 300–308

```
302 Вызывает UE_LOG_ONLINE_IDENTITY(Display, TEXT("FOnlineIdentityIOS::RevokeAuthToken not implemented"))
303 Объявляет — FUniqueNetIdRef UserIdRef(UserId.AsShared());
304 Вызывает Subsystem->ExecuteNextTick([UserIdRef, Delegate]() { Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented")))); })
```

<a id="sym-537634"></a>

## FOnlineIdentityIOS::RevokeAuthToken::__anon9deeacf80102

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 305 · function

```
FOnlineIdentityIOS::RevokeAuthToken::__anon9deeacf80102()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [UserIdRef, Delegate]
306 Вызывает Delegate.ExecuteIfBound(*UserIdRef, FOnlineError(FString(TEXT("RevokeAuthToken not implemented"))))
```

<a id="sym-537635"></a>

## FOnlineIdentityIOS::GetUserPrivilege

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 310 · function

```
void FOnlineIdentityIOS::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

Текст тела в диапазоне Ctags · строки 310–395

```
312 Условие в исходнике — if (Privilege == EUserPrivileges::CanPlayOnline)
314 Строка реализации — FUniqueNetIdRef SharedUserId = UserId.AsShared();
315 Строка реализации — FOnQueryAppBundleIdResponse completionDelegate = FOnQueryAppBundleIdResponse::CreateLambda([this, SharedUserId, Privilege, Delegate](NSDictionary* ResponseDict)
317 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("GetUserPrivilege Complete"));
319 Строка реализации — uint32 Result = (uint32)EPrivilegeResults::GenericFailure;
320 Условие в исходнике — if (ResponseDict != nil && [ResponseDict[@"resultCount"] integerValue] == 1)
323 Строка реализации — NSDictionary* infoDictionary = [[NSBundle mainBundle] infoDictionary];
324 Строка реализации — FString localAppId = FString(infoDictionary[@"CFBundleIdentifier"]);
325 Строка реализации — FString localVersionString = FString(infoDictionary[@"CFBundleShortVersionString"]);
326 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("Local: %s %s"), *localAppId, *localVersionString);
329 Строка реализации — FString remoteAppId = FString([[[ResponseDict objectForKey:@"results"] objectAtIndex:0] objectForKey:@"bundleId"]);
330 Строка реализации — FString remoteVersionString = FString([[[ResponseDict objectForKey:@"results"] objectAtIndex:0] objectForKey:@"version"]);
331 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("Remote: %s %s"), *remoteAppId, *remoteVersionString);
333 Условие в исходнике — if (localAppId == remoteAppId)
335 Строка реализации — TArray<FString> LocalVersionParts;
336 Строка реализации — localVersionString.ParseIntoArray(LocalVersionParts, TEXT("."));
338 Строка реализации — TArray<FString> RemoteVersionParts;
339 Строка реализации — remoteVersionString.ParseIntoArray(RemoteVersionParts, TEXT("."));
341 Условие в исходнике — if (LocalVersionParts.Num() >= 2 &&
342 Строка реализации — RemoteVersionParts.Num() >= 2)
344 Строка реализации — Result = (uint32)EPrivilegeResults::NoFailures;
346 Условие в исходнике — if (LocalVersionParts[0] != RemoteVersionParts[0] ||
347 Строка реализации — LocalVersionParts[1] != RemoteVersionParts[1])
349 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("Needs Update"));
350 Строка реализации — Result = (uint32)EPrivilegeResults::RequiredPatchAvailable;
352 Альтернативная ветвь — else
354 Строка реализации — const FString LocalHotfixVersion = LocalVersionParts.IsValidIndex(2) ? LocalVersionParts[2] : TEXT("0");
355 Строка реализации — const FString RemoteHotfixVersion = RemoteVersionParts.IsValidIndex(2) ? RemoteVersionParts[2] : TEXT("0");
357 Условие в исходнике — if (LocalHotfixVersion != RemoteHotfixVersion)
359 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("Needs Update"));
360 Строка реализации — Result = (uint32)EPrivilegeResults::RequiredPatchAvailable;
362 Альтернативная ветвь — else
364 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("Does NOT Need Update"));
369 Альтернативная ветвь — else
371 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("BundleId does not match local bundleId"));
374 Альтернативная ветвь — else
376 Строка реализации — UE_LOG_ONLINE_IDENTITY(Log, TEXT("GetUserPrivilege invalid response"));
379 Строка реализации — Subsystem->ExecuteNextTick([Delegate, SharedUserId, Privilege, Result]()
381 Строка реализации — Delegate.ExecuteIfBound(*SharedUserId, Privilege, Result);
382 Строка реализации — });
383 Строка реализации — });
385 Строка реализации — FAppStoreUtils* AppStoreUtils = Subsystem->GetAppStoreUtils();
386 Условие в исходнике — if (AppStoreUtils)
388 Строка реализации — [AppStoreUtils queryAppBundleId: completionDelegate];
391 Альтернативная ветвь — else
393 Строка реализации — Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures);
```

<a id="sym-537636"></a>

## FOnlineIdentityIOS::GetUserPrivilege::__anon9deeacf80202

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 316 · function

```
FOnlineIdentityIOS::GetUserPrivilege::__anon9deeacf80202(NSDictionary* ResponseDict)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-537636)

<a id="sym-537637"></a>

## FOnlineIdentityIOS::GetUserPrivilege::__anon9deeacf80202::__anon9deeacf80302

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 380 · function

```
FOnlineIdentityIOS::GetUserPrivilege::__anon9deeacf80202::__anon9deeacf80302()
```

Передаёт управление Delegate.ExecuteIfBound с аргументами *SharedUserId, Privilege, Result. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 380–382

```
381 Вызывает Delegate.ExecuteIfBound(*SharedUserId, Privilege, Result)
```

<a id="sym-537638"></a>

## FOnlineIdentityIOS::GetPlatformUserIdFromUniqueNetId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 397 · function

```
FPlatformUserId FOnlineIdentityIOS::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & InUniqueNetId) const
```

AST · строки 397–405

```
399 Если (UniqueNetId.IsValid() && (*UniqueNetId == InUniqueNetId))
401   Возвращает GetPlatformUserIdFromLocalUserNum(0)
404 Возвращает PLATFORMUSERID_NONE
```

<a id="sym-537639"></a>

## FOnlineIdentityIOS::GetAuthType

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 407 · function

```
FString FOnlineIdentityIOS::GetAuthType() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает TEXT("")
```

<a id="sym-537640"></a>

## FOnlineIdentityIOS::GetLocalGameCenterUser

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.cpp, строка 412 · function

```
GKLocalPlayer * FOnlineIdentityIOS::GetLocalGameCenterUser() const
```

AST с фрагментами · строки 412–415

```
414 Возвращает UniqueNetId.IsValid() ? [GKLocalPlayer localPlayer] : nil
```

<a id="sym-537641"></a>

## FOnlineIdentityIOS::FOnlineIdentityIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 25 · prototype

```
FOnlineIdentityIOS::FOnlineIdentityIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537616)

<a id="sym-537642"></a>

## FOnlineIdentityIOS::GetCurrentGameCenterEvent

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 29 · prototype

```
FGamCenterEvent FOnlineIdentityIOS::GetCurrentGameCenterEvent(NSError * Error)
```

[Разбор связанной реализации](symbols-0538.md#sym-537623)

<a id="sym-537643"></a>

## FOnlineIdentityIOS::HandleGamCenterEvent

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 30 · prototype

```
void FOnlineIdentityIOS::HandleGamCenterEvent(const FGamCenterEvent & LoginResult,bool bTriggerLoginComplete)
```

[Разбор связанной реализации](symbols-0538.md#sym-537622)

<a id="sym-537644"></a>

## FOnlineIdentityIOS::Login

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 42 · prototype

```
bool FOnlineIdentityIOS::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0538.md#sym-537620)

Комментарий исходника

```
~ Begin IOnlineIdentity Interface
```

<a id="sym-537645"></a>

## FOnlineIdentityIOS::Logout

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 43 · prototype

```
bool FOnlineIdentityIOS::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0538.md#sym-537621)

<a id="sym-537646"></a>

## FOnlineIdentityIOS::AutoLogin

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 44 · prototype

```
bool FOnlineIdentityIOS::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0538.md#sym-537624)

<a id="sym-537647"></a>

## FOnlineIdentityIOS::GetUserAccount

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 45 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityIOS::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537618)

<a id="sym-537648"></a>

## FOnlineIdentityIOS::GetAllUserAccounts

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 46 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityIOS::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537619)

<a id="sym-537649"></a>

## FOnlineIdentityIOS::GetUniquePlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 47 · prototype

```
FUniqueNetIdPtr FOnlineIdentityIOS::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537627)

<a id="sym-537650"></a>

## FOnlineIdentityIOS::CreateUniquePlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 48 · prototype

```
FUniqueNetIdPtr FOnlineIdentityIOS::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0538.md#sym-537628)

<a id="sym-537651"></a>

## FOnlineIdentityIOS::CreateUniquePlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 49 · prototype

```
FUniqueNetIdPtr FOnlineIdentityIOS::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0538.md#sym-537629)

<a id="sym-537652"></a>

## FOnlineIdentityIOS::GetLoginStatus

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 50 · prototype

```
ELoginStatus::Type FOnlineIdentityIOS::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537625)

<a id="sym-537653"></a>

## FOnlineIdentityIOS::GetLoginStatus

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 51 · prototype

```
ELoginStatus::Type FOnlineIdentityIOS::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537626)

<a id="sym-537654"></a>

## FOnlineIdentityIOS::GetPlayerNickname

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 52 · prototype

```
FString FOnlineIdentityIOS::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537630)

<a id="sym-537655"></a>

## FOnlineIdentityIOS::GetPlayerNickname

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 53 · prototype

```
FString FOnlineIdentityIOS::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537631)

<a id="sym-537656"></a>

## FOnlineIdentityIOS::GetAuthToken

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 54 · prototype

```
FString FOnlineIdentityIOS::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537632)

<a id="sym-537657"></a>

## FOnlineIdentityIOS::RevokeAuthToken

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 55 · prototype

```
void FOnlineIdentityIOS::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537633)

<a id="sym-537658"></a>

## FOnlineIdentityIOS::GetUserPrivilege

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 56 · prototype

```
void FOnlineIdentityIOS::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0538.md#sym-537635)

<a id="sym-537659"></a>

## FOnlineIdentityIOS::GetPlatformUserIdFromUniqueNetId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 57 · prototype

```
FPlatformUserId FOnlineIdentityIOS::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537638)

<a id="sym-537660"></a>

## FOnlineIdentityIOS::GetAuthType

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 58 · prototype

```
FString FOnlineIdentityIOS::GetAuthType() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537639)

<a id="sym-537661"></a>

## FOnlineIdentityIOS::~FOnlineIdentityIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 66 · function

```
FOnlineIdentityIOS::~FOnlineIdentityIOS()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-537662"></a>

## FOnlineIdentityIOS::GetLocalGameCenterUser

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineIdentityInterfaceIOS.h, строка 74 · prototype

```
GKLocalPlayer * FOnlineIdentityIOS::GetLocalGameCenterUser() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537640)

Комментарий исходника

```
Get a reference to the GKLocalPlayer

@return - The game center local player
```

<a id="sym-537663"></a>

## FOnlineLeaderboardsIOS::FOnlineLeaderboardsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 17 · function

```
FOnlineLeaderboardsIOS::FOnlineLeaderboardsIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST · строки 17–29

```
19 Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::FOnlineLeaderboardsIOS()"))
22 Записывает в IdentityInterface значение (FOnlineIdentityIOS*)InSubsystem->GetIdentityInterface().Get()
23 Вызывает check(IdentityInterface)
25 Записывает в FriendsInterface значение (FOnlineFriendsIOS*)InSubsystem->GetFriendsInterface().Get()
26 Вызывает check(FriendsInterface)
28 Записывает в UnreportedScores значение nil
```

<a id="sym-537664"></a>

## FOnlineLeaderboardsIOS::~FOnlineLeaderboardsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 32 · function

```
FOnlineLeaderboardsIOS::~FOnlineLeaderboardsIOS()
```

AST с фрагментами · строки 32–52

```
34 Если (UnreportedScores)
36   Фрагмент с неоднозначным синтаксисом — [UnreportedScores release]
36   Операция — ;
37   Записывает в UnreportedScores значение nil
40 Если (CachedLeaderboard)
42   Фрагмент с неоднозначным синтаксисом — [CachedLeaderboard release]
42   Операция — ;
43   Записывает в CachedLeaderboard значение nil
46 Если (LeaderboardPlayer)
48   Фрагмент с неоднозначным синтаксисом — [LeaderboardPlayer release]
48   Операция — ;
49   Записывает в LeaderboardPlayer значение nil
```

<a id="sym-537665"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardCompletionDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 54 · function

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardCompletionDelegate(NSArray * players,FOnlineLeaderboardReadRef & InReadObject)
```

Текст тела в диапазоне Ctags · строки 54–138

```
56 Строка реализации — auto ReadObject = InReadObject;
57 Строка реализации — bool bTriggeredReadRequest = true;
59 Строка реализации — CachedLeaderboard = [GKLeaderboard alloc];
60 Строка реализации — [CachedLeaderboard loadEntriesForPlayers:players timeScope:GKLeaderboardTimeScopeAllTime completionHandler: ^(GKLeaderboardEntry *entries, NSArray<GKLeaderboardEntry *> *scores, NSError *Error)
62 Строка реализации — bReadLeaderboardFinished = true;
64 Строка реализации — bool bWasSuccessful = (Error == nil) && [scores count] > 0;
66 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::loadScoresWithCompletionHandler() - %s"), (bWasSuccessful ? TEXT("Success!") : TEXT("Failed!, no scores retrieved")));
68 Условие в исходнике — if (bWasSuccessful)
70 Строка реализации — bWasSuccessful = [scores count] > 0;
71 Цикл — for (GKLeaderboardEntry *entry in scores)
73 Строка реализации — FString PlayerIDString;
75 Условие в исходнике — if ([entry respondsToSelector:@selector(player)] == YES)
77 Строка реализации — PlayerIDString = FString(FOnlineSubsystemIOS::GetPlayerId(entry.player));
78 Строка реализации — LeaderboardPlayer = entry.player;
81 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("----------------------------------------------------------------"));
82 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("PlayerId: %s"), *PlayerIDString);
83 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("Value: %lld"), entry.score);
84 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("----------------------------------------------------------------"));
86 Строка реализации — FUniqueNetIdRef UserId = FUniqueNetIdIOS::Create(PlayerIDString);
88 Строка реализации — FOnlineStatsRow* UserRow = ReadObject.Get().FindPlayerRecord(UserId.Get());
89 Условие в исходнике — if (UserRow == NULL)
91 Строка реализации — UserRow = new (ReadObject->Rows) FOnlineStatsRow(PlayerIDString, UserId);
94 Цикл — for (int32 StatIdx = 0; StatIdx < ReadObject->ColumnMetadata.Num(); StatIdx++)
96 Строка реализации — const FColumnMetaData& ColumnMeta = ReadObject->ColumnMetadata[StatIdx];
98 Выбор ветви — switch (ColumnMeta.DataType)
100 Ветка — case EOnlineKeyValuePairDataType::Int32:
102 Строка реализации — int32 Value = entry.score;
103 Строка реализации — UserRow->Columns.Add(ColumnMeta.ColumnName, FVariantData(Value));
104 Строка реализации — bWasSuccessful = true;
105 Строка реализации — break;
108 Строка реализации — default:
110 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Unsupported key value pair during retrieval from GameCenter %s"), *ColumnMeta.ColumnName);
111 Строка реализации — break;
117 Альтернативная ветвь — else if (Error)
119 Строка реализации — LeaderboardPlayer = nil;
122 Строка реализации — NSDictionary *userInfo = [Error userInfo];
123 Строка реализации — NSString *errstr = [[userInfo objectForKey : NSUnderlyingErrorKey] localizedDescription];
124 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::loadScoresWithCompletionHandler() - Failed to read leaderboard with error: [%s]"), *FString(errstr));
125 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("You should check that the leaderboard name matches that of one in ITunesConnect"));
129 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
131 Строка реализации — ReadObject->ReadState = bWasSuccessful ? EOnlineAsyncTaskState::Done : EOnlineAsyncTaskState::Failed;
132 Строка реализации — TriggerOnLeaderboardReadCompleteDelegates(bWasSuccessful);
133 Возвращает — return true;
134 Строка реализации — }];
135 Строка реализации — }];
137 Возвращает — return bTriggeredReadRequest;
```

<a id="sym-537666"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboards

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 140 · function

```
bool FOnlineLeaderboardsIOS::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & InReadObject)
```

AST с фрагментами · строки 140–188

```
142 Объявляет — __block FOnlineLeaderboardReadRef ReadObject = InReadObject;
144 Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::ReadLeaderboards()"))
146 Записывает в bReadLeaderboardFinished значение false
147 Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::Failed
148 Вызывает ReadObject->Rows.Empty()
150 Если ((IdentityInterface != nullptr) && (IdentityInterface->GetLocalGameCenterUser() != NULL) && IdentityInterface->GetLocalGameCenterUser().isAuthenticated)
152   Записывает в ReadObject->ReadState значение EOnlineAsyncTaskState::InProgress
155   Объявляет — NSMutableArray* FriendIds = [NSMutableArray arrayWithCapacity: (Players.Num() + 1)];
158   Объявляет — FUniqueNetIdPtr LocalPlayerUID = IdentityInterface->GetUniquePlayerId(0);
159   Вызывает check(LocalPlayerUID.IsValid())
161   Записывает в FriendIds[0] значение [NSString stringWithFString:LocalPlayerUID->ToString()]; // Add the other requested players for (int32 FriendIdx = 0; FriendIdx < Players.Num(); FriendIdx++) { FriendIds[FriendIdx + 1] = [NSString stringWithFString:Players[FriendIdx]->ToString()]; }
170   Объявляет — GKLocalPlayer* GKLocalUser = [GKLocalPlayer localPlayer]; [GKLocalUser loadFriendsWithIdentifiers:(NSArray<NSString *> *)FriendIds completionHandler:^(NSArray<GKPlayer *> *players, NSError *Error) { bool bWasSuccessful = (Error == nil) && [players count] > 0; if (bWasSuccessful) { bWasSuccessful = [players count] > 0; } // even if not successful, need to call the delegate to initialize Leaderboard and LocalPlayer ReadLeaderboardCompletionDelegate(players, ReadObject); }];
182 Иначе
184   Возвращает false
187 Возвращает true
```

<a id="sym-537667"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardsForFriends

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 191 · function

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 191–209

```
193 Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::ReadLeaderboardsForFriends()"))
194 Если ( IdentityInterface->GetLocalGameCenterUser() != NULL && IdentityInterface->GetLocalGameCenterUser().isAuthenticated )
197   Объявляет — TArray< TSharedRef<FOnlineFriend> > Friends;
198   Вызывает FriendsInterface->GetFriendsList( 0, EFriendsLists::ToString(EFriendsLists::Default), Friends )
200   Объявляет — TArray< FUniqueNetIdRef > FriendIds;
201   Цикл — for( int32 Idx = 0; Idx < Friends.Num(); Idx++ )
203     Вызывает FriendIds.Add( Friends[ Idx ]->GetUserId() )
205   Вызывает ReadLeaderboards( FriendIds, ReadObject )
208 Возвращает true
```

<a id="sym-537668"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardsAroundRank

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 211 · function

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 211–215

```
213 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsIOS::ReadLeaderboardsAroundRank is currently not supported."))
214 Возвращает false
```

<a id="sym-537669"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardsAroundUser

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 216 · function

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

AST · строки 216–220

```
218 Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsIOS::ReadLeaderboardsAroundUser is currently not supported."))
219 Возвращает false
```

<a id="sym-537670"></a>

## FOnlineLeaderboardsIOS::FreeStats

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 222 · function

```
void FOnlineLeaderboardsIOS::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

AST · строки 222–226

```
224 Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::FreeStats()"))
```

<a id="sym-537671"></a>

## FOnlineLeaderboardsIOS::WriteLeaderboards

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 229 · function

```
bool FOnlineLeaderboardsIOS::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

AST с фрагментами · строки 229–285

```
231 Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::WriteLeaderboards()"))
232 Объявляет — bool bWroteAnyLeaderboard = false;
235 Если (UnreportedScores == nil)
237   Обновляет UnreportedScores операцией = [[NSMutableArray alloc] initWithCapacity : с WriteObject.Properties.Num()
244 Цикл — for (FStatPropertyArray::TConstIterator It(WriteObject.Properties); It; ++It)
247   Объявляет — const FVariantData& Stat = It.Value();
249   Объявляет — FString LeaderboardName(It.Key());
250   Объявляет — NSString* Category = [NSString stringWithFString:LeaderboardName];
252   Объявляет — bool bIsValidScore = false;
254   Объявляет — int32 Value;
257   Выбор ветви — switch (Stat.GetType())
259     Ветка EOnlineKeyValuePairDataType::Int32
261       Вызывает Stat.GetValue(Value)
263       Записывает в bIsValidScore значение true
264       Выходит из ближайшего цикла или switch — break;
267     Ветка default
269       Вызывает UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("FOnlineLeaderboardsIOS::WriteLeaderboards(Leaderboard: %s) Invalid data type (only Int32 is currently supported)"), *LeaderboardName)
270       Выходит из ближайшего цикла или switch — break;
274   Если (bIsValidScore)
276     Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::WriteLeaderboards() Queued score %d on leaderboard %s"), Value, *LeaderboardName)
278     Фрагмент с неоднозначным синтаксисом — [UnreportedScores addObject:[NSNumber numberWithInteger:Value]]
278     Операция — ;
279     Записывает в bWroteAnyLeaderboard значение true
284 Возвращает bWroteAnyLeaderboard
```

<a id="sym-537672"></a>

## FOnlineLeaderboardsIOS::FlushLeaderboards

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 288 · function

```
bool FOnlineLeaderboardsIOS::FlushLeaderboards(const FName & SessionName)
```

Текст тела в диапазоне Ctags · строки 288–366

```
290 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::FlushLeaderboards()"));
293 Строка реализации — int SleepLimit = 30;
294 Условие цикла — while(!bReadLeaderboardFinished && SleepLimit != 0)
296 Строка реализации — usleep(100000);
297 Строка реализации — --SleepLimit;
299 Условие в исходнике — if (SleepLimit == 0)
301 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Warning, TEXT("Leaderboard Could not be flusshed"));
302 Возвращает — return false;
305 Строка реализации — bool bBeganFlushingScores = false;
307 Условие в исходнике — if ((IdentityInterface->GetLocalGameCenterUser() != NULL) && IdentityInterface->GetLocalGameCenterUser().isAuthenticated)
309 Строка реализации — const int32 UnreportedScoreCount = UnreportedScores.count;
310 Строка реализации — bBeganFlushingScores = UnreportedScoreCount > 0;
312 Условие в исходнике — if (bBeganFlushingScores)
314 Строка реализации — NSMutableArray *ArrayCopy = [[NSMutableArray alloc] initWithArray:UnreportedScores];
316 Строка реализации — [UnreportedScores release];
317 Строка реализации — UnreportedScores = nil;
319 Условие в исходнике — if (LeaderboardPlayer != nil)
321 Строка реализации — dispatch_async(dispatch_get_main_queue(),
322 Строка реализации — ^{
323 Цикл — for (NSNumber* scoreReport in ArrayCopy)
325 Строка реализации — NSInteger ScoreReportInt = [scoreReport integerValue];
327 Строка реализации — [CachedLeaderboard submitScore:ScoreReportInt context:0 player:LeaderboardPlayer completionHandler: ^ (NSError *error)
330 Строка реализации — bool bSucceeded = error == NULL;
331 Условие в исходнике — if (bSucceeded)
333 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("Flushed %d scores to Game Center"), UnreportedScoreCount);
335 Альтернативная ветвь — else
337 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("Error while flushing scores (code %lld)"), [error code]);
341 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
343 Строка реализации — TriggerOnLeaderboardFlushCompleteDelegates(SessionName, bSucceeded);
344 Возвращает — return true;
345 Строка реализации — }];
346 Строка реализации — }];
348 Строка реализации — [ArrayCopy release];
349 Строка реализации — });
351 Альтернативная ветвь — else
353 Строка реализации — [ArrayCopy release];
358 Условие в исходнике — if (!bBeganFlushingScores)
360 Строка реализации — TriggerOnLeaderboardFlushCompleteDelegates(SessionName, false);
361 Строка реализации — UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("Failed to flush scores to leaderboard"));
365 Возвращает — return bBeganFlushingScores;
```

<a id="sym-537673"></a>

## FOnlineLeaderboardsIOS::WriteOnlinePlayerRatings

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.cpp, строка 369 · function

```
bool FOnlineLeaderboardsIOS::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

AST · строки 369–375

```
371 Вызывает UE_LOG_ONLINE_LEADERBOARD(Display, TEXT("FOnlineLeaderboardsIOS::WriteOnlinePlayerRatings()"))
374 Возвращает false
```

<a id="sym-537674"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardCompletionDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 23 · prototype

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardCompletionDelegate(NSArray * players,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537665)

<a id="sym-537675"></a>

## FOnlineLeaderboardsIOS::~FOnlineLeaderboardsIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 31 · prototype

```
FOnlineLeaderboardsIOS::~FOnlineLeaderboardsIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537664)

<a id="sym-537676"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboards

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 34 · prototype

```
bool FOnlineLeaderboardsIOS::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537666)

Комментарий исходника

```
~ Begin IOnlineLeaderboards Interface
```

<a id="sym-537677"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardsForFriends

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 35 · prototype

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537667)

<a id="sym-537678"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardsAroundRank

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 36 · prototype

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537668)

<a id="sym-537679"></a>

## FOnlineLeaderboardsIOS::ReadLeaderboardsAroundUser

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 37 · prototype

```
bool FOnlineLeaderboardsIOS::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537669)

<a id="sym-537680"></a>

## FOnlineLeaderboardsIOS::FreeStats

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 38 · prototype

```
void FOnlineLeaderboardsIOS::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537670)

<a id="sym-537681"></a>

## FOnlineLeaderboardsIOS::WriteLeaderboards

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 39 · prototype

```
bool FOnlineLeaderboardsIOS::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

[Разбор связанной реализации](symbols-0538.md#sym-537671)

<a id="sym-537682"></a>

## FOnlineLeaderboardsIOS::FlushLeaderboards

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 40 · prototype

```
bool FOnlineLeaderboardsIOS::FlushLeaderboards(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537672)

<a id="sym-537683"></a>

## FOnlineLeaderboardsIOS::WriteOnlinePlayerRatings

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineLeaderboardsInterfaceIOS.h, строка 41 · prototype

```
bool FOnlineLeaderboardsIOS::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

[Разбор связанной реализации](symbols-0538.md#sym-537673)

<a id="sym-537684"></a>

## OnlinePurchaseIOSPrivate::ConvertReceiptToString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 40 · function

```
FString OnlinePurchaseIOSPrivate::ConvertReceiptToString()
```

AST с фрагментами · строки 40–57

```
42 Объявляет — FString ReceiptData;
44 Объявляет — NSURL* nsReceiptUrl = [[NSBundle mainBundle] appStoreReceiptURL]; NSData* nsReceiptData = [NSData dataWithContentsOfURL : nsReceiptUrl]; if (nsReceiptData) { NSString* nsEncodedReceiptData = [nsReceiptData base64EncodedStringWithOptions: 0]; ReceiptData = nsEncodedReceiptData; UE_LOG_ONLINE_PURCHASE(VeryVerbose, TEXT("ConvertReceiptToString %s"), *ReceiptData); }
52 Операция — else { UE_LOG_ONLINE_PURCHASE(Log, TEXT("ConvertReceiptToString: No receipt data found for transaction"))
```

<a id="sym-537685"></a>

## OnlinePurchaseIOSPrivate::ConvertReceiptToSharedString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 59 · function

```
TSharedPtr<FString> OnlinePurchaseIOSPrivate::ConvertReceiptToSharedString()
```

AST · строки 59–68

```
61 Объявляет — TSharedPtr<FString> ReceiptSharedData;
62 Объявляет — FString ReceiptData = ConvertReceiptToString();
63 Если (!ReceiptData.IsEmpty())
65   Записывает в ReceiptSharedData значение MakeShared<FString>(MoveTemp(ReceiptData))
67 Возвращает ReceiptSharedData
```

<a id="sym-537686"></a>

## FOnlinePurchaseTransactionIOS::FOnlinePurchaseTransactionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 77 · prototype

```
FOnlinePurchaseTransactionIOS::FOnlinePurchaseTransactionIOS(EPurchaseTransactionState State,SKPaymentTransaction * Transaction,TSharedPtr<FString> NativeReceipt)
```

[Разбор связанной реализации](symbols-0538.md#sym-537695)

<a id="sym-537687"></a>

## FOnlinePurchaseTransactionIOS::ToDebugString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 80 · function

```
FString FOnlinePurchaseTransactionIOS::ToDebugString(bool VeryVerbose) const
```

AST с фрагментами · строки 80–99

```
82 Если (VeryVerbose)
84   Возвращает FString::Printf(TEXT("OfferId: %s TransactionId: %s Date: %s ReceiptData: %s Error:%s"), *OfferId, *TransactionIdentifier, *FString([NSDateFormatter localizedStringFromDate: GetPaymentTransaction().transactionDate dateStyle:NSDateFormatterShortStyle timeStyle:NSDateFormatterShortStyle]), *GetReceiptData(), *ErrorStr)
91 Иначе
93   Возвращает FString::Printf(TEXT("OfferId: %s TransactionId: %s Date: %s Error:%s"), *OfferId, *TransactionIdentifier, *FString([NSDateFormatter localizedStringFromDate: GetPaymentTransaction().transactionDate dateStyle:NSDateFormatterShortStyle timeStyle:NSDateFormatterShortStyle]), *ErrorStr)
```

<a id="sym-537688"></a>

## FOnlinePurchaseTransactionIOS::GetTransactionState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 101 · function

```
EPurchaseTransactionState FOnlinePurchaseTransactionIOS::GetTransactionState() const
```

AST · строки 101–101

```
101 Возвращает TransactionState
```

<a id="sym-537689"></a>

## FOnlinePurchaseTransactionIOS::GetOfferId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 103 · function

```
const FString & FOnlinePurchaseTransactionIOS::GetOfferId() const
```

Границы Ctags · строки 103–103

```
103 Возвращает OfferId
```

<a id="sym-537690"></a>

## FOnlinePurchaseTransactionIOS::GetReceiptData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 105 · function

```
FString FOnlinePurchaseTransactionIOS::GetReceiptData() const
```

AST · строки 105–105

```
105 Возвращает ReceiptData ? *ReceiptData : FString()
```

<a id="sym-537691"></a>

## FOnlinePurchaseTransactionIOS::GetErrorStr

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 107 · function

```
const FString & FOnlinePurchaseTransactionIOS::GetErrorStr() const
```

Границы Ctags · строки 107–107

```
107 Возвращает ErrorStr
```

<a id="sym-537692"></a>

## FOnlinePurchaseTransactionIOS::GetQuantity

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 109 · function

```
int FOnlinePurchaseTransactionIOS::GetQuantity() const
```

AST · строки 109–109

```
109 Возвращает Quantity
```

<a id="sym-537693"></a>

## FOnlinePurchaseTransactionIOS::GetTransactionIdentifier

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 111 · function

```
const FString & FOnlinePurchaseTransactionIOS::GetTransactionIdentifier() const
```

Границы Ctags · строки 111–111

```
111 Возвращает TransactionIdentifier
```

<a id="sym-537694"></a>

## FOnlinePurchaseTransactionIOS::GetPaymentTransaction

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 113 · function

```
SKPaymentTransaction * FOnlinePurchaseTransactionIOS::GetPaymentTransaction() const
```

AST · строки 113–113

```
113 Возвращает static_cast<SKPaymentTransaction*>(PaymentTransaction)
```

<a id="sym-537695"></a>

## FOnlinePurchaseTransactionIOS::FOnlinePurchaseTransactionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 132 · function

```
FOnlinePurchaseTransactionIOS::FOnlinePurchaseTransactionIOS(EPurchaseTransactionState State,SKPaymentTransaction * Transaction,TSharedPtr<FString> NativeReceipt)
```

AST с фрагментами · строки 132–152

```
133 Инициализирует — : ReceiptData(NativeReceipt) , TransactionIdentifier(Transaction.transactionIdentifier) , Quantity(0) , TransactionState(State) , PaymentTransaction(Transaction)
139 Если (Transaction.error)
141   Объявляет — FString ErrorRaw([Transaction.error localizedDescription]);
142   Если (!ErrorRaw.IsEmpty())
144     Объявляет — int32 ErrorCode([Transaction.error code]);
145     Объявляет — FString ErrorDomain([Transaction.error domain]);
146     Записывает в ErrorStr значение FString::Printf(TEXT("%s [%s:%d]"), *ErrorRaw, *ErrorDomain, ErrorCode)
150 Записывает в OfferId значение Transaction.payment.productIdentifier
151 Записывает в Quantity значение Transaction.payment.quantity
```

<a id="sym-537696"></a>

## FOnlinePurchaseInProgressTransactionIOS::FOnlinePurchaseInProgressTransactionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 159 · function

```
FOnlinePurchaseInProgressTransactionIOS::FOnlinePurchaseInProgressTransactionIOS(const FPurchaseCheckoutRequest & InCheckoutRequest,const FOnPurchaseCheckoutComplete InCheckoutCompleteDelegate)
```

AST · строки 159–163

```
160 Инициализирует — : CheckoutRequest(InCheckoutRequest) , CheckoutCompleteDelegate(InCheckoutCompleteDelegate)
162 Пустое тело функции.
```

<a id="sym-537697"></a>

## FOnlinePurchaseInProgressTransactionIOS::HasRequestForProduct

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 165 · function

```
bool FOnlinePurchaseInProgressTransactionIOS::HasRequestForProduct(const FString & ProductId) const
```

AST · строки 165–169

```
167 Объявляет — const TArray<FPurchaseCheckoutRequest::FPurchaseOfferEntry>& Offers = CheckoutRequest.PurchaseOffers;
168 Возвращает (Offers.Num() > 0 ? Offers[0].OfferId == ProductId : false)
```

<a id="sym-537698"></a>

## dispatch_get_main_queue

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 270 · prototype

```
dispatch_async (,^{ ; }) dispatch_get_main_queue()
```

Комментарий исходника

```
Notifications from SKPaymentQueue are received on main thread. Use dispatch_async on main queue to serialize operations
```

<a id="sym-537699"></a>

## dispatch_get_main_queue

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 291 · prototype

```
dispatch_async (,^{ [self NotifySuccessfulQueryReceiptsComplete]; }) dispatch_get_main_queue()
```

Комментарий исходника

```
Notifications from SKPaymentQueue are received on main thread. Use dispatch_async on main queue to serialize operations
```

<a id="sym-537700"></a>

## dispatch_get_main_queue

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 408 · prototype

```
dispatch_async (,^{ ; }) dispatch_get_main_queue()
```

Комментарий исходника

```
Notifications from SKPaymentQueue are received on main thread. Use dispatch_async on main queue to serialize operations
```

<a id="sym-537701"></a>

## dispatch_get_main_queue

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 419 · prototype

```
dispatch_async (,^{ SKMutablePayment* Payment = [SKMutablePayment paymentWithProduct:Product]; Payment.quantity = Quantity; Payment.simulatesAskToBuyInSandbox = bAskToBuy; ; }) dispatch_get_main_queue()
```

Комментарий исходника

```
Notifications from SKPaymentQueue are received on main thread. Use dispatch_async on main queue to serialize operations
```

<a id="sym-537702"></a>

## dispatch_get_main_queue

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 435 · prototype

```
dispatch_async (,^{ ; }) dispatch_get_main_queue()
```

Комментарий исходника

```
Notifications from SKPaymentQueue are received on main thread. Use dispatch_async on main queue to serialize operations
```

<a id="sym-537703"></a>

## FOnlinePurchaseIOS::FOnlinePurchaseIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 443 · function

```
@end FOnlinePurchaseIOS::FOnlinePurchaseIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST с фрагментами · строки 443–449

```
444 Инициализирует — : bQueryingReceipts(false) , Subsystem(InSubsystem)
447 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT( "FOnlinePurchaseIOS::FOnlinePurchaseIOS" ))
448 Операция — StoreKitProxy
```

<a id="sym-537704"></a>

## FOnlinePurchaseIOS::~FOnlinePurchaseIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 454 · function

```
FOnlinePurchaseIOS::~FOnlinePurchaseIOS()
```

AST с фрагментами · строки 454–457

```
456 Фрагмент с неоднозначным синтаксисом — [StoreKitProxy Shutdown]
456 Операция — ;
```

<a id="sym-537705"></a>

## FOnlinePurchaseIOS::DumpAppReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 459 · function

```
void FOnlinePurchaseIOS::DumpAppReceipt()
```

AST · строки 459–464

```
461 Объявляет — FString receiptData = OnlinePurchaseIOSPrivate::ConvertReceiptToString();
462 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseIOS::DumpAppReceipt"))
463 Вызывает UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("%s"), *receiptData)
```

<a id="sym-537706"></a>

## FOnlinePurchaseIOS::GetAppReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 466 · function

```
void FOnlinePurchaseIOS::GetAppReceipt(TFunction<void (const FString &)> OnComplete)
```

AST · строки 466–477

```
468 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [OnComplete]() { FString ReceiptData = OnlinePurchaseIOSPrivate::ConvertReceiptToString(); AsyncTask(ENamedThreads::GameThread, [OnComplete, ReceiptData]() { OnComplete(ReceiptData); }); })
```

<a id="sym-537707"></a>

## FOnlinePurchaseIOS::GetAppReceipt::__anonff3918980102

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 469 · function

```
FOnlinePurchaseIOS::GetAppReceipt::__anonff3918980102()
```

Лямбда AST · строки 469–476

```
468 Захват лямбды — [OnComplete]
470 Объявляет — FString ReceiptData = OnlinePurchaseIOSPrivate::ConvertReceiptToString();
472 Вызывает AsyncTask(ENamedThreads::GameThread, [OnComplete, ReceiptData]() { OnComplete(ReceiptData); })
```

<a id="sym-537708"></a>

## FOnlinePurchaseIOS::GetAppReceipt::__anonff3918980102::__anonff3918980202

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 473 · function

```
FOnlinePurchaseIOS::GetAppReceipt::__anonff3918980102::__anonff3918980202()
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [OnComplete, ReceiptData]
474 Вызывает OnComplete(ReceiptData)
```

<a id="sym-537709"></a>

## FOnlinePurchaseIOS::IsAllowedToPurchase

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 479 · function

```
bool FOnlinePurchaseIOS::IsAllowedToPurchase(const FUniqueNetId &)
```

AST с фрагментами · строки 479–484

```
481 Объявляет — bool bCanMakePurchases = [StoreKitProxy CanMakePayments]; UE_LOG_ONLINE_PURCHASE(Verbose, TEXT("FOnlinePurchaseIOS::IsAllowedToPurchase %s"), *LexToString(bCanMakePurchases));
483 Возвращает bCanMakePurchases
```

<a id="sym-537710"></a>

## FOnlinePurchaseIOS::IsAllowedToPurchase

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 486 · function

```
bool FOnlinePurchaseIOS::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 486–491

```
488 Объявляет — bool bResult = IsAllowedToPurchase(UserId);
489 Записывает в Error значение FOnlineError(bResult ? EOnlineErrorResult::Success : EOnlineErrorResult::Unknown)
490 Возвращает bResult
```

<a id="sym-537711"></a>

## FOnlinePurchaseIOS::Checkout

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 493 · function

```
void FOnlinePurchaseIOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST с фрагментами · строки 493–582

```
495 Объявляет — bool bStarted = false;
496 Объявляет — FText ErrorMessage;
498 Если (IsAllowedToPurchase(UserId))
500   Если (InProgressTransaction == nullptr)
502     Объявляет — FOnlineStoreIOSPtr StoreInterface = StaticCastSharedPtr<FOnlineStoreIOS>(Subsystem->GetStoreV2Interface());
503     Если (StoreInterface.IsValid())
505       Объявляет — int32 NumOffers = CheckoutRequest.PurchaseOffers.Num();
507       Объявляет — SKProduct* Product = nil;
508       Если (NumOffers > 0)
510         Объявляет — const FPurchaseCheckoutRequest::FPurchaseOfferEntry& Offer = CheckoutRequest.PurchaseOffers[0];
511         Если (NumOffers > 1)
513           Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("StoreKit does not support multiple different products in one transaction. Only %s will be requested"), *Offer.OfferId)
515         Записывает в Product значение StoreInterface->GetSKProductByOfferId(Offer.OfferId)
517         Если (Product)
519           Объявляет — bool bAskToBuy = false;
520           Ветка препроцессора — #if !UE_BUILD_SHIPPING
521             Записывает в bAskToBuy значение OnlinePurchaseIOSPrivate::CVarSimluateAskToBuy.GetValueOnGameThread() == 1
523           Записывает в InProgressTransaction значение MakeShared<const FOnlinePurchaseInProgressTransactionIOS>(CheckoutRequest, Delegate)
525           Объявляет — const bool bOfferFinalizing = FinalizingTransactions.ContainsByPredicate( [OfferId = Offer.OfferId](const FKnownTransaction& Transaction) { return OfferId == FString(static_cast<SKPaymentTransaction*>(Transaction.PaymentTransaction).payment.productIdentifier); });
531           Если (bOfferFinalizing)
533             Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Deferring purchase of offer %s until finalization of previous purchase completes."), *Offer.OfferId)
534             Вызывает OnTransactionFinalized.Add(FOnTransactionFinalized::FDelegate::CreateSPLambda(InProgressTransaction.ToSharedRef(), [this, ProductToPurchase = TRetainedObjCInstance<SKProduct*>(Product), OfferId = Offer.OfferId, Quantity = Offer.Quantity, bAskToBuy](const FOnlinePurchaseTransactionIOS& Transaction) { if (Transaction.GetOfferId() == OfferId) { [StoreKitProxy MakePurchase:ProductToPurchase withQuantity:Quantity simulateAskToBuy:bAskToBuy]; OnTransactionFinalized.RemoveAll(InProgressTransaction.Get()); } }))
544           Иначе
546             Фрагмент с неоднозначным синтаксисом — [StoreKitProxy MakePurchase:Product withQuantity:Offer.Quantity simulateAskToBuy:bAskToBuy]
546             Операция — ;
548           Записывает в bStarted значение true
551       Если (!bStarted)
553         Записывает в ErrorMessage значение NSLOCTEXT("IOSPurchase", "ErrorNoOffersSpecified", "Failed to checkout, no valid offers given.")
556     Иначе
558       Записывает в ErrorMessage значение NSLOCTEXT("IOSPurchase", "ErrorPurchaseInvalidInstance", "Failed to checkout, invalid FOnlineStoreIOS instance.")
561   Иначе
563     Записывает в ErrorMessage значение NSLOCTEXT("IOSPurchase", "ErrorTransactionInProgress", "Failed to checkout, user has in progress transaction or is retoring transactions.")
566 Иначе
568   Записывает в ErrorMessage значение NSLOCTEXT("IOSPurchase", "ErrorPurchaseNotAllowed", "Failed to checkout, user not allowed to purchase.")
571 Если (!bStarted)
573   Объявляет — TSharedRef<FPurchaseReceipt> FailReceipt = GenerateFailReceipt(CheckoutRequest);
576   Вызывает Subsystem->ExecuteNextTick([ErrorMessage, FailReceipt = FailReceipt, Delegate]() { FOnlineError Error(ErrorMessage); Delegate.ExecuteIfBound(Error, FailReceipt); })
```

<a id="sym-537712"></a>

## FOnlinePurchaseIOS::Checkout::__anonff3918980302

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 527 · function

```
FOnlinePurchaseIOS::Checkout::__anonff3918980302(const FKnownTransaction& Transaction)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [OfferId = Offer.OfferId]
528 Возвращает OfferId == FString(static_cast<SKPaymentTransaction*>(Transaction.PaymentTransaction).payment.productIdentifier)
```

<a id="sym-537713"></a>

## FOnlinePurchaseIOS::Checkout::__anonff3918980402

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 536 · function

```
FOnlinePurchaseIOS::Checkout::__anonff3918980402(const FOnlinePurchaseTransactionIOS& Transaction)
```

Лямбда AST с фрагментами · строки 536–542

```
535 Захват лямбды — [this, ProductToPurchase = TRetainedObjCInstance<SKProduct*>(Product), OfferId = Offer.OfferId, Quantity = Offer.Quantity, bAskToBuy]
537 Если (Transaction.GetOfferId() == OfferId)
539   Фрагмент с неоднозначным синтаксисом — [StoreKitProxy MakePurchase:ProductToPurchase withQuantity:Quantity simulateAskToBuy:bAskToBuy]
539   Операция — ;
540   Вызывает OnTransactionFinalized.RemoveAll(InProgressTransaction.Get())
```

<a id="sym-537714"></a>

## FOnlinePurchaseIOS::Checkout::__anonff3918980502

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 577 · function

```
FOnlinePurchaseIOS::Checkout::__anonff3918980502()
```

Лямбда AST · строки 577–580

```
576 Захват лямбды — [ErrorMessage, FailReceipt = FailReceipt, Delegate]
578 Объявляет — FOnlineError Error(ErrorMessage);
579 Вызывает Delegate.ExecuteIfBound(Error, FailReceipt)
```

<a id="sym-537715"></a>

## FOnlinePurchaseIOS::Checkout

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 584 · function

```
void FOnlinePurchaseIOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 584–588

```
586 Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlinePurchaseIOS::Checkout (receiptless) is not currently supported"))
587 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-537716"></a>

## FOnlinePurchaseIOS::FinalizePurchase

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 590 · function

```
void FOnlinePurchaseIOS::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

AST с фрагментами · строки 590–613

```
592 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseIOS::FinalizePurchase %s %s"), *UserId.ToString(), *ReceiptId)
594 Объявляет — const int32 TransactionToFinalizeIndex = CachedReceipts.IndexOfByPredicate([&ReceiptId](const FKnownTransaction& Entry) { return Entry.Receipt->TransactionId == ReceiptId; });
595 Если (TransactionToFinalizeIndex != INDEX_NONE)
598   Если (CachedReceipts[TransactionToFinalizeIndex].Receipt->TransactionState != EPurchaseTransactionState::Restored)
600     Фрагмент с неоднозначным синтаксисом — [StoreKitProxy FinalizeTransaction: CachedReceipts[TransactionToFinalizeIndex].PaymentTransaction]
600     Операция — ;
603     Вызывает FinalizingTransactions.Add(MoveTemp(CachedReceipts[TransactionToFinalizeIndex]))
607   Вызывает CachedReceipts.RemoveAt(TransactionToFinalizeIndex)
609 Иначе
611   Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("FOnlinePurchaseIOS::FinalizePurchase transaction not found in CachedReceipts"))
```

<a id="sym-537717"></a>

## FOnlinePurchaseIOS::FinalizePurchase::__anonff3918980602

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 594 · function

```
FOnlinePurchaseIOS::FinalizePurchase::__anonff3918980602(const FKnownTransaction& Entry)
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — [&ReceiptId]
594 Возвращает Entry.Receipt->TransactionId == ReceiptId
```

<a id="sym-537718"></a>

## FOnlinePurchaseIOS::RedeemCode

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 615 · function

```
void FOnlinePurchaseIOS::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 615–619

```
617 Объявляет — FOnlineError Result;
618 Вызывает Delegate.ExecuteIfBound(Result, MakeShared<FPurchaseReceipt>())
```

<a id="sym-537719"></a>

## FOnlinePurchaseIOS::QueryReceipts

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 621 · function

```
void FOnlinePurchaseIOS::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

AST с фрагментами · строки 621–652

```
623 Объявляет — bool bStarted = true;
625 Если (!bQueryingReceipts)
627   Записывает в QueryReceiptsComplete значение Delegate
628   Записывает в bQueryingReceipts значение true
629   Если (bRestoreReceipts)
631     Фрагмент с неоднозначным синтаксисом — [StoreKitProxy RestorePurchases]
631     Операция — ;
633   Иначе
635     Фрагмент с неоднозначным синтаксисом — [StoreKitProxy QueryKnownReceipts:true]
635     Операция — ;
638 Иначе
640   Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseIOS::QueryReceipts already restoring transactions or checkout in progress"))
641   Записывает в bStarted значение false
644 Если (!bStarted)
647   Вызывает Subsystem->ExecuteNextTick([Delegate]() { FOnlineError Result(false); Delegate.ExecuteIfBound(Result); })
```

<a id="sym-537720"></a>

## FOnlinePurchaseIOS::QueryReceipts::__anonff3918980702

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 647 · function

```
FOnlinePurchaseIOS::QueryReceipts::__anonff3918980702()
```

Лямбда AST · строки 647–650

```
647 Захват лямбды — [Delegate]
648 Объявляет — FOnlineError Result(false);
649 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-537721"></a>

## FOnlinePurchaseIOS::GetReceipts

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 654 · function

```
void FOnlinePurchaseIOS::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

AST · строки 654–662

```
656 Вызывает OutReceipts.Empty()
658 Перебор — for (const FKnownTransaction& Transaction: CachedReceipts)
660   Вызывает OutReceipts.Add(*Transaction.Receipt)
```

<a id="sym-537722"></a>

## FOnlinePurchaseIOS::OnUpdatedTransactions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 664 · function

```
void FOnlinePurchaseIOS::OnUpdatedTransactions(const TArray<FOnlinePurchaseTransactionIOS> & Transactions)
```

AST · строки 664–755

```
666 Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("FOnlinePurchaseIOS::OnUpdatedTransactions HasInprogressTransaction: %d IsQueryingReceipts: %d"), InProgressTransaction != nullptr, bQueryingReceipts)
668 Объявляет — bool bExpectingTransactions = InProgressTransaction != nullptr || bQueryingReceipts;
669 Если (InProgressTransaction != nullptr)
671   Операция — struct FCheckoutResult { FOnlineError Result; TSharedPtr<FPurchaseReceipt> Receipt; }
676   Объявляет — TOptional<FCheckoutResult> CheckoutResult;
678   Перебор — for (const FOnlinePurchaseTransactionIOS& Transaction : Transactions)
680     Объявляет — const EPurchaseTransactionState TransactionState = Transaction.GetTransactionState();
682     Если (InProgressTransaction != nullptr && TransactionState != EPurchaseTransactionState::Restored && InProgressTransaction->HasRequestForProduct(Transaction.GetOfferId()))
686       Объявляет — FOnlineError FinalResult;
687       Объявляет — const FString& ErrorStr = Transaction.GetErrorStr();
689       Выбор ветви — switch (TransactionState)
691         Ветка EPurchaseTransactionState::Failed
692           Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.purchase.failure"))
693           Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("IOSTransactionFailed", "TransactionFailed")
694           Выходит из ближайшего цикла или switch — break;
695         Ветка EPurchaseTransactionState::Canceled
696           Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.catalog_helper.user_cancelled"))
697           Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("IOSTransactionCancel", "TransactionCanceled")
698           Выходит из ближайшего цикла или switch — break;
699         Ветка EPurchaseTransactionState::Purchased
700           Записывает в FinalResult.bSucceeded значение true
701           Выходит из ближайшего цикла или switch — break;
702         Ветка EPurchaseTransactionState::Deferred
703           Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.purchase.deferred"))
704           Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("IOSTransactionDeferred", "Transaction awaiting approval.")
705           Выходит из ближайшего цикла или switch — break;
706         Ветка default
707           Вызывает UE_LOG_ONLINE_PURCHASE(Warning, TEXT("Unexpected state after purchase %d"), (int)TransactionState)
708           Вызывает FinalResult.SetFromErrorCode(TEXT("com.epicgames.purchase.unexpected_state"))
709           Записывает в FinalResult.ErrorMessage значение !ErrorStr.IsEmpty() ? FText::FromString(ErrorStr) : LOCTEXT("UnexpectedState", "Unexpected purchase result")
710           Выходит из ближайшего цикла или switch — break;
713       Объявляет — TSharedRef<FPurchaseReceipt> Receipt = GenerateReceipt(InProgressTransaction->CheckoutRequest, Transaction);
715       Если (FinalResult.bSucceeded)
717         Вызывает AddReceiptToCache(CachedReceipts, Receipt, Transaction)
719       Записывает в CheckoutResult значение FCheckoutResult{MoveTemp(FinalResult), MoveTemp(Receipt)}
720       Выходит из ближайшего цикла или switch — break;
724   Если (CheckoutResult)
726     Вызывает InProgressTransaction->CheckoutCompleteDelegate.ExecuteIfBound(CheckoutResult->Result, CheckoutResult->Receipt.ToSharedRef())
727     Вызывает InProgressTransaction.Reset()
729   Иначе
731     Записывает в bExpectingTransactions значение bQueryingReceipts
735 Если (!bExpectingTransactions)
737   Перебор — for (const FOnlinePurchaseTransactionIOS& Transaction : Transactions)
739     Если (Transaction.GetTransactionState() == EPurchaseTransactionState::Purchased)
741       Вызывает UE_LOG_ONLINE_PURCHASE(Log, TEXT("Deferred transaction finished or subscription renewal transaction was received"))
742       Объявляет — TWeakPtr<FOnlinePurchaseIOS> WeakThis = AsShared();
743       Вызывает Subsystem->ExecuteNextTick([WeakThis]() { FOnlinePurchaseIOSPtr StrongThis = WeakThis.Pin(); if (StrongThis.IsValid()) { // No user id for app store StrongThis->TriggerOnUnexpectedPurchaseReceiptDelegates(*FUniqueNetIdIOS::EmptyId()); } })
751       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-537723"></a>

## FOnlinePurchaseIOS::OnUpdatedTransactions::__anonff3918980802

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 743 · function

```
FOnlinePurchaseIOS::OnUpdatedTransactions::__anonff3918980802()
```

Лямбда AST · строки 743–750

```
743 Захват лямбды — [WeakThis]
744 Объявляет — FOnlinePurchaseIOSPtr StrongThis = WeakThis.Pin();
745 Если (StrongThis.IsValid())
748   Вызывает StrongThis->TriggerOnUnexpectedPurchaseReceiptDelegates(*FUniqueNetIdIOS::EmptyId())
```

<a id="sym-537724"></a>

## FOnlinePurchaseIOS::OnRemovedTransactions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 757 · function

```
void FOnlinePurchaseIOS::OnRemovedTransactions(const TArray<FOnlinePurchaseTransactionIOS> & Transactions)
```

AST · строки 757–773

```
759 Перебор — for (const FOnlinePurchaseTransactionIOS& Transaction : Transactions)
761   Объявляет — int32 FinalizingTransactionIndex = FinalizingTransactions.IndexOfByPredicate( [&Transaction](const FKnownTransaction& KnownTransaction) { return KnownTransaction.Receipt->TransactionId == Transaction.GetTransactionIdentifier(); });
767   Если (FinalizingTransactionIndex != INDEX_NONE)
769     Вызывает FinalizingTransactions.RemoveAt(FinalizingTransactionIndex)
770     Вызывает OnTransactionFinalized.Broadcast(Transaction)
```

<a id="sym-537725"></a>

## FOnlinePurchaseIOS::OnRemovedTransactions::__anonff3918980902

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 763 · function

```
FOnlinePurchaseIOS::OnRemovedTransactions::__anonff3918980902(const FKnownTransaction& KnownTransaction)
```

Лямбда AST · строки 763–765

```
762 Захват лямбды — [&Transaction]
764 Возвращает KnownTransaction.Receipt->TransactionId == Transaction.GetTransactionIdentifier()
```

<a id="sym-537726"></a>

## FOnlinePurchaseIOS::AddReceiptToCache

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 775 · function

```
void FOnlinePurchaseIOS::AddReceiptToCache(TArray<FKnownTransaction> & Cache,const TSharedRef<FPurchaseReceipt> & Receipt,const FOnlinePurchaseTransactionIOS & Transaction)
```

AST · строки 775–788

```
777 Объявляет — FKnownTransaction* CachedTransaction = Cache.FindByPredicate([&Transaction](const FKnownTransaction& KnownTransaction) { return KnownTransaction.Receipt->TransactionId == Transaction.GetTransactionIdentifier(); });
780 Если (CachedTransaction)
782   Записывает в CachedTransaction->Receipt значение Receipt
784 Иначе
786   Вызывает Cache.Emplace(Receipt, Transaction.GetPaymentTransaction())
```

<a id="sym-537727"></a>

## FOnlinePurchaseIOS::AddReceiptToCache::__anonff3918980a02

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 777 · function

```
FOnlinePurchaseIOS::AddReceiptToCache::__anonff3918980a02(const FKnownTransaction& KnownTransaction)
```

Лямбда AST · строки 777–779

```
777 Захват лямбды — [&Transaction]
778 Возвращает KnownTransaction.Receipt->TransactionId == Transaction.GetTransactionIdentifier()
```

<a id="sym-537728"></a>

## FOnlinePurchaseIOS::OnQueryReceiptsComplete

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 790 · function

```
void FOnlinePurchaseIOS::OnQueryReceiptsComplete(bool bSuccess,const TSharedPtr<TArray<FOnlinePurchaseTransactionIOS>> & KnownTransactions)
```

AST · строки 790–817

```
792 Объявляет — TArray< FKnownTransaction > IntermediateCachedReceipts;
794 Если (KnownTransactions)
796   Перебор — for (const FOnlinePurchaseTransactionIOS& Transaction: *KnownTransactions)
798     Объявляет — const EPurchaseTransactionState TransactionState = Transaction.GetTransactionState();
799     Если (TransactionState == EPurchaseTransactionState::Restored || TransactionState == EPurchaseTransactionState::Purchased)
801       Объявляет — TSharedRef<FPurchaseReceipt> Receipt = GenerateOfflineReceipt(Transaction);
802       Вызывает AddReceiptToCache(IntermediateCachedReceipts, Receipt, Transaction)
807 Записывает в bQueryingReceipts значение false
808 Если (bSuccess)
810   Записывает в CachedReceipts значение MoveTemp(IntermediateCachedReceipts)
812 Вызывает Subsystem->ExecuteNextTick([this, bSuccess]() { FOnlineError FinalResult(bSuccess); QueryReceiptsComplete.ExecuteIfBound(FinalResult); QueryReceiptsComplete.Unbind(); })
```

<a id="sym-537729"></a>

## FOnlinePurchaseIOS::OnQueryReceiptsComplete::__anonff3918980b02

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 812 · function

```
FOnlinePurchaseIOS::OnQueryReceiptsComplete::__anonff3918980b02()
```

Лямбда AST · строки 812–816

```
812 Захват лямбды — [this, bSuccess]
813 Объявляет — FOnlineError FinalResult(bSuccess);
814 Вызывает QueryReceiptsComplete.ExecuteIfBound(FinalResult)
815 Вызывает QueryReceiptsComplete.Unbind()
```

<a id="sym-537730"></a>

## FOnlinePurchaseIOS::FinalizeReceiptValidationInfo

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 819 · function

```
void FOnlinePurchaseIOS::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

AST · строки 819–823

```
821 Объявляет — FOnlineError DefaultSuccess(true);
822 Вызывает Delegate.ExecuteIfBound(DefaultSuccess, InReceiptValidationInfo)
```

<a id="sym-537731"></a>

## FOnlinePurchaseIOS::GenerateFailReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 825 · function

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseIOS::GenerateFailReceipt(const FPurchaseCheckoutRequest & CheckoutRequest)
```

AST · строки 825–837

```
827 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>();
829 Записывает в Receipt->TransactionState значение EPurchaseTransactionState::Failed
832 Перебор — for(const auto& RequestedOffer : CheckoutRequest.PurchaseOffers)
834   Вызывает Receipt->AddReceiptOffer(RequestedOffer.OfferNamespace, RequestedOffer.OfferId, RequestedOffer.Quantity)
836 Возвращает Receipt
```

<a id="sym-537732"></a>

## FOnlinePurchaseIOS::GenerateOfflineReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 839 · function

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseIOS::GenerateOfflineReceipt(const FOnlinePurchaseTransactionIOS & Transaction)
```

AST · строки 839–862

```
841 Объявляет — const EPurchaseTransactionState TransactionState = Transaction.GetTransactionState();
842 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>();
844 Записывает в Receipt->TransactionState значение TransactionState
845 Записывает в Receipt->TransactionId значение Transaction.GetTransactionIdentifier()
847 Если (TransactionState == EPurchaseTransactionState::Purchased || TransactionState == EPurchaseTransactionState::Restored)
850   Объявляет — FPurchaseReceipt::FReceiptOfferEntry ReceiptEntry(TEXT(""), Transaction.GetOfferId(), Transaction.GetQuantity());
852   Объявляет — FPurchaseReceipt::FLineItemInfo& LineItem = ReceiptEntry.LineItems.Emplace_GetRef();
854   Записывает в LineItem.ItemName значение Transaction.GetOfferId()
855   Записывает в LineItem.UniqueId значение Transaction.GetTransactionIdentifier()
856   Записывает в LineItem.ValidationInfo значение Transaction.GetReceiptData()
858   Вызывает Receipt->AddReceiptOffer(ReceiptEntry)
861 Возвращает Receipt
```

<a id="sym-537733"></a>

## FOnlinePurchaseIOS::GenerateReceipt

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 864 · function

```
TSharedRef<FPurchaseReceipt> FOnlinePurchaseIOS::GenerateReceipt(const FPurchaseCheckoutRequest & CheckoutRequest,const FOnlinePurchaseTransactionIOS & Transaction)
```

AST · строки 864–880

```
866 Объявляет — const EPurchaseTransactionState TransactionState = Transaction.GetTransactionState();
867 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = GenerateOfflineReceipt(Transaction);
869 Если (TransactionState != EPurchaseTransactionState::Purchased && TransactionState != EPurchaseTransactionState::Restored)
873   Перебор — for(const auto& RequestedOffer : CheckoutRequest.PurchaseOffers)
875     Вызывает Receipt->AddReceiptOffer(RequestedOffer.OfferNamespace, RequestedOffer.OfferId, RequestedOffer.Quantity)
879 Возвращает Receipt
```

<a id="sym-537734"></a>

## FOnlinePurchaseIOS::RequestExternalPurchaseToken

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlinePurchaseIOS.cpp, строка 883 · function

```
void FOnlinePurchaseIOS::RequestExternalPurchaseToken(const FOnRequestExternalPurchaseTokenComplete & Delegate) const
```

Передаёт управление FMarketplaceKitModule::RequestCTTokenAsync с аргументами Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 883–886

```
885 Вызывает FMarketplaceKitModule::RequestCTTokenAsync(Delegate)
```

<a id="sym-537735"></a>

## FOnlineSessionIOS::FOnlineSessionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 174 · function

```
@end FOnlineSessionIOS::FOnlineSessionIOS()
```

AST · строки 174–179

```
174 Инициализирует — : IOSSubsystem(NULL), CurrentSessionSearch(NULL)
178 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::FOnlineSessionIOS()"))
```

<a id="sym-537736"></a>

## FOnlineSessionIOS::FOnlineSessionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 182 · function

```
FOnlineSessionIOS::FOnlineSessionIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST · строки 182–187

```
182 Инициализирует — : IOSSubsystem(InSubsystem), CurrentSessionSearch(NULL)
186 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::FOnlineSessionIOS(FOnlineSubsystemIOS* InSubsystem)"))
```

<a id="sym-537737"></a>

## FOnlineSessionIOS::~FOnlineSessionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 190 · function

```
FOnlineSessionIOS::~FOnlineSessionIOS()
```

AST · строки 190–193

```
191 Пустое тело функции.
```

<a id="sym-537738"></a>

## FOnlineSessionIOS::Tick

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 196 · function

```
void FOnlineSessionIOS::Tick(float DeltaTime)
```

AST · строки 196–199

```
197 Пустое тело функции.
```

<a id="sym-537739"></a>

## FOnlineSessionIOS::AddNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 202 · function

```
FNamedOnlineSession * FOnlineSessionIOS::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 202–206

```
204 Объявляет — FScopeLock ScopeLock(&SessionLock);
205 Возвращает new (Sessions) FNamedOnlineSession(SessionName, SessionSettings)
```

<a id="sym-537740"></a>

## FOnlineSessionIOS::AddNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 209 · function

```
FNamedOnlineSession * FOnlineSessionIOS::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 209–213

```
211 Объявляет — FScopeLock ScopeLock(&SessionLock);
212 Возвращает new (Sessions) FNamedOnlineSession(SessionName, Session)
```

<a id="sym-537741"></a>

## FOnlineSessionIOS::CreateSessionIdFromString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 216 · function

```
FUniqueNetIdPtr FOnlineSessionIOS::CreateSessionIdFromString(const FString & SessionIdStr)
```

AST · строки 216–221

```
218 Вызывает ensureMsgf(false, TEXT("NYI"))
219 Объявляет — FUniqueNetIdPtr SessionId;
220 Возвращает SessionId
```

<a id="sym-537742"></a>

## FOnlineSessionIOS::GetNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 223 · function

```
FNamedOnlineSession * FOnlineSessionIOS::GetNamedSession(FName SessionName)
```

AST · строки 223–234

```
225 Объявляет — FScopeLock ScopeLock(&SessionLock);
226 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
228   Если (Sessions[SearchIndex].SessionName == SessionName)
230     Возвращает &Sessions[SearchIndex]
233 Возвращает NULL
```

<a id="sym-537743"></a>

## FOnlineSessionIOS::RemoveNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 237 · function

```
void FOnlineSessionIOS::RemoveNamedSession(FName SessionName)
```

AST · строки 237–248

```
239 Объявляет — FScopeLock ScopeLock(&SessionLock);
240 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
242   Если (Sessions[SearchIndex].SessionName == SessionName)
244     Вызывает Sessions.RemoveAtSwap(SearchIndex)
245     Завершает вызов без значения
```

<a id="sym-537744"></a>

## FOnlineSessionIOS::GetSessionState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 251 · function

```
EOnlineSessionState::Type FOnlineSessionIOS::GetSessionState(FName SessionName) const
```

AST · строки 251–263

```
253 Объявляет — FScopeLock ScopeLock(&SessionLock);
254 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
256   Если (Sessions[SearchIndex].SessionName == SessionName)
258     Возвращает Sessions[SearchIndex].SessionState
262 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-537745"></a>

## FOnlineSessionIOS::HasPresenceSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 266 · function

```
bool FOnlineSessionIOS::HasPresenceSession()
```

AST · строки 266–278

```
268 Объявляет — FScopeLock ScopeLock(&SessionLock);
269 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
271   Если (Sessions[SearchIndex].SessionSettings.bUsesPresence)
273     Возвращает true
277 Возвращает false
```

<a id="sym-537746"></a>

## FOnlineSessionIOS::CreateSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 281 · function

```
bool FOnlineSessionIOS::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

AST с фрагментами · строки 281–320

```
283 Объявляет — bool bSuccessfullyCreatedSession = false;
284 Ветка препроцессора — #if !PLATFORM_TVOS
285   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::CreateSession"))
288   Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
289   Если (Session == NULL)
291     Записывает в Session значение AddNamedSession(SessionName, NewSessionSettings)
292     Записывает в Session->SessionState значение EOnlineSessionState::Pending
293     Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Creating new session."))
296     Объявляет — FGameCenterSessionDelegate* NewGKSession = [FGameCenterSessionDelegate alloc];
297     Если ( NewGKSession != NULL )
299       Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Created session delegate"))
300       Объявляет — NSString* SafeSessionName = [NSString stringWithFString:SessionName.ToString()]; GKSessions.Add(SessionName, NewGKSession);
303     Иначе
305       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to create session delegate"))
308     Записывает в bSuccessfullyCreatedSession значение true
310   Иначе
312     Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("Cannot create session '%s': session already exists."), *SessionName.ToString())
315   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("TriggerOnCreateSessionCompleteDelegates: %s, %d"), *SessionName.ToString(), bSuccessfullyCreatedSession)
316   Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, bSuccessfullyCreatedSession)
319 Возвращает bSuccessfullyCreatedSession
```

<a id="sym-537747"></a>

## FOnlineSessionIOS::CreateSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 323 · function

```
bool FOnlineSessionIOS::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

Возвращает результат CreateSession с аргументами 0, SessionName, NewSessionSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–327

```
326 Возвращает CreateSession(0, SessionName, NewSessionSettings)
```

<a id="sym-537748"></a>

## FOnlineSessionIOS::StartSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 330 · function

```
bool FOnlineSessionIOS::StartSession(FName SessionName)
```

AST с фрагментами · строки 330–361

```
332 Объявляет — bool bSuccessfullyStartedSession = false;
333 Ветка препроцессора — #if !PLATFORM_TVOS
334   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::StartSession"))
337   Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
338   Если (Session != NULL)
341     Объявляет — FGameCenterSessionDelegate* LinkedGKSession = *GKSessions.Find( SessionName );
342     Объявляет — NSString* SafeSessionName = [NSString stringWithFString:SessionName.ToString()]; IOnlineIdentityPtr IdentityInterface = IOSSubsystem->GetIdentityInterface();
345     Объявляет — NSString* Nickname = IdentityInterface->GetPlayerNickname(0).GetNSString();
347     Фрагмент с неоднозначным синтаксисом — [LinkedGKSession initSessionWithName:SafeSessionName andDisplayName: Nickname]
347     Операция — ;
350     Записывает в Session->SessionState значение EOnlineSessionState::InProgress
351     Записывает в bSuccessfullyStartedSession значение true
353   Иначе
355     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to create session delegate"))
358   Вызывает TriggerOnStartSessionCompleteDelegates(SessionName, bSuccessfullyStartedSession)
360 Возвращает bSuccessfullyStartedSession
```

<a id="sym-537749"></a>

## FOnlineSessionIOS::UpdateSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 364 · function

```
bool FOnlineSessionIOS::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData)
```

AST · строки 364–381

```
366 Объявляет — bool bSuccessfullyUpdatedSession = false;
368 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::UpdateSession - not implemented"))
370 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
371 Если (Session)
373   Записывает в Session->SessionSettings значение UpdatedSessionSettings
375   Записывает в bSuccessfullyUpdatedSession значение true
378 Вызывает TriggerOnUpdateSessionCompleteDelegates(SessionName, bSuccessfullyUpdatedSession)
380 Возвращает bSuccessfullyUpdatedSession
```

<a id="sym-537750"></a>

## FOnlineSessionIOS::EndSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 384 · function

```
bool FOnlineSessionIOS::EndSession(FName SessionName)
```

AST · строки 384–393

```
386 Объявляет — bool bSuccessfullyEndedSession = false;
388 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::EndSession - not implemented"))
390 Вызывает TriggerOnEndSessionCompleteDelegates(SessionName, bSuccessfullyEndedSession)
392 Возвращает bSuccessfullyEndedSession
```

<a id="sym-537751"></a>

## FOnlineSessionIOS::DestroySession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 396 · function

```
bool FOnlineSessionIOS::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST с фрагментами · строки 396–419

```
398 Объявляет — bool bSuccessfullyDestroyedSession = false;
399 Ветка препроцессора — #if !PLATFORM_TVOS
401   Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
402   Если (Session != NULL)
404     Объявляет — FGameCenterSessionDelegate* ExistingGKSession = *GKSessions.Find( SessionName );
405     Фрагмент с неоднозначным синтаксисом — [ExistingGKSession shutdownSession]
405     Операция — ;
408     Вызывает RemoveNamedSession( Session->SessionName )
410     Вызывает GKSessions.Remove( SessionName )
412     Записывает в bSuccessfullyDestroyedSession значение true
415   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bSuccessfullyDestroyedSession)
416   Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, bSuccessfullyDestroyedSession)
418 Возвращает bSuccessfullyDestroyedSession
```

<a id="sym-537752"></a>

## FOnlineSessionIOS::IsPlayerInSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 421 · function

```
bool FOnlineSessionIOS::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

Возвращает результат IsPlayerInSessionImpl с аргументами this, SessionName, UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает IsPlayerInSessionImpl(this, SessionName, UniqueId)
```

<a id="sym-537753"></a>

## FOnlineSessionIOS::StartMatchmaking

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 426 · function

```
bool FOnlineSessionIOS::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 426–431

```
428 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("StartMatchmaking is not supported on this platform. Use FindSessions or FindSessionById."))
429 Вызывает TriggerOnMatchmakingCompleteDelegates(SessionName, false)
430 Возвращает false
```

<a id="sym-537754"></a>

## FOnlineSessionIOS::CancelMatchmaking

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 434 · function

```
bool FOnlineSessionIOS::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

AST · строки 434–439

```
436 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CancelMatchmaking is not supported on this platform. Use CancelFindSessions."))
437 Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
438 Возвращает false
```

<a id="sym-537755"></a>

## FOnlineSessionIOS::CancelMatchmaking

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 442 · function

```
bool FOnlineSessionIOS::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

AST · строки 442–447

```
444 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("CancelMatchmaking is not supported on this platform. Use CancelFindSessions."))
445 Вызывает TriggerOnCancelMatchmakingCompleteDelegates(SessionName, false)
446 Возвращает false
```

<a id="sym-537756"></a>

## FOnlineSessionIOS::FindSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 449 · function

```
bool FOnlineSessionIOS::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST с фрагментами · строки 449–467

```
451 Объявляет — bool bSuccessfullyFoundSessions = false;
453 Ветка препроцессора — #if !PLATFORM_TVOS
455   Если (!CurrentSessionSearch.IsValid() && SearchSettings->SearchState != EOnlineAsyncTaskState::InProgress)
457     Цикл — for (TMap< FName, FGameCenterSessionDelegate* >::TConstIterator SessionIt(GKSessions); SessionIt; ++SessionIt)
459       Объявляет — FGameCenterSessionDelegate* GKSession = SessionIt.Value();
460       Операция — bSuccessfullyFoundSessions
464   Вызывает TriggerOnFindSessionsCompleteDelegates(bSuccessfullyFoundSessions)
466 Возвращает bSuccessfullyFoundSessions
```

<a id="sym-537757"></a>

## FOnlineSessionIOS::FindSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 470 · function

```
bool FOnlineSessionIOS::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Возвращает результат FindSessions с аргументами 0, SearchSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–474

```
473 Возвращает FindSessions(0, SearchSettings)
```

<a id="sym-537758"></a>

## FOnlineSessionIOS::FindSessionById

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 476 · function

```
bool FOnlineSessionIOS::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegates)
```

AST · строки 476–481

```
478 Объявляет — FOnlineSessionSearchResult EmptyResult;
479 Вызывает CompletionDelegates.ExecuteIfBound(0, false, EmptyResult)
480 Возвращает true
```

<a id="sym-537759"></a>

## FOnlineSessionIOS::CancelFindSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 483 · function

```
bool FOnlineSessionIOS::CancelFindSessions()
```

AST · строки 483–492

```
485 Объявляет — bool bSuccessfullyCancelledSession = false;
487 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::CancelSession - not implemented"))
489 Вызывает TriggerOnCancelFindSessionsCompleteDelegates(true)
491 Возвращает bSuccessfullyCancelledSession
```

<a id="sym-537760"></a>

## FOnlineSessionIOS::PingSearchResults

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 495 · function

```
bool FOnlineSessionIOS::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

AST · строки 495–502

```
497 Объявляет — bool bSuccessfullyPingedSearchResults = false;
499 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::PingSearchResults - not implemented"))
501 Возвращает bSuccessfullyPingedSearchResults
```

<a id="sym-537761"></a>

## FOnlineSessionIOS::JoinSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 505 · function

```
bool FOnlineSessionIOS::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

AST с фрагментами · строки 505–521

```
507 Объявляет — EOnJoinSessionCompleteResult::Type JoinSessionResult = EOnJoinSessionCompleteResult::UnknownError;
508 Ветка препроцессора — #if !PLATFORM_TVOS
509   Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::JoinSession"))
511   Объявляет — FGameCenterSessionDelegate* SessionDelegate = *GKSessions.Find( SessionName );
512   Если ( SessionDelegate != NULL )
514     Фрагмент с неоднозначным синтаксисом — [SessionDelegate joinSession]
514     Операция — ;
515     Записывает в JoinSessionResult значение EOnJoinSessionCompleteResult::Success
518   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, JoinSessionResult)
520 Возвращает JoinSessionResult == EOnJoinSessionCompleteResult::Success
```

<a id="sym-537762"></a>

## FOnlineSessionIOS::JoinSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 524 · function

```
bool FOnlineSessionIOS::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

Возвращает результат JoinSession с аргументами 0, SessionName, DesiredSession. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–528

```
527 Возвращает JoinSession(0, SessionName, DesiredSession)
```

<a id="sym-537763"></a>

## FOnlineSessionIOS::FindFriendSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 531 · function

```
bool FOnlineSessionIOS::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 531–541

```
533 Если (LocalUserNum == PLATFORMUSERID_NONE)
535   Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
536   Вызывает TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, EmptyResult)
537   Возвращает false
540 Возвращает FindFriendSession(*IOSSubsystem->GetIdentityInterface()->GetUniquePlayerId(LocalUserNum).ToSharedRef(), Friend)
```

<a id="sym-537764"></a>

## FOnlineSessionIOS::FindFriendSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 544 · function

```
bool FOnlineSessionIOS::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 544–549

```
546 Объявляет — TArray<FUniqueNetIdRef> FriendList;
547 Вызывает FriendList.Add(Friend.AsShared())
548 Возвращает FindFriendSession(LocalUserId, FriendList)
```

<a id="sym-537765"></a>

## FOnlineSessionIOS::FindFriendSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 551 · function

```
bool FOnlineSessionIOS::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 551–563

```
553 Объявляет — bool bSuccessfullyJoinedFriendSession = false;
555 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::FindFriendSession - not implemented"))
557 Объявляет — int32 LocalUserNum = IOSSubsystem->GetIdentityInterface()->GetPlatformUserIdFromUniqueNetId(LocalUserId);
559 Объявляет — TArray<FOnlineSessionSearchResult> EmptyResult;
560 Вызывает TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bSuccessfullyJoinedFriendSession, EmptyResult)
562 Возвращает bSuccessfullyJoinedFriendSession
```

<a id="sym-537766"></a>

## FOnlineSessionIOS::SendSessionInviteToFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 565 · function

```
bool FOnlineSessionIOS::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 565–572

```
567 Объявляет — bool bSuccessfullySentSessionInviteToFriend = false;
569 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::SendSessionInviteToFriend - not implemented"))
571 Возвращает bSuccessfullySentSessionInviteToFriend
```

<a id="sym-537767"></a>

## FOnlineSessionIOS::SendSessionInviteToFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 575 · function

```
bool FOnlineSessionIOS::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 575–580

```
577 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::SendSessionInviteToFriend - not implemented"))
579 Возвращает false
```

<a id="sym-537768"></a>

## FOnlineSessionIOS::SendSessionInviteToFriends

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 583 · function

```
bool FOnlineSessionIOS::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 583–590

```
585 Объявляет — bool bSuccessfullySentSessionInviteToFriends = false;
587 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::SendSessionInviteToFriends - not implemented"))
589 Возвращает bSuccessfullySentSessionInviteToFriends
```

<a id="sym-537769"></a>

## FOnlineSessionIOS::SendSessionInviteToFriends

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 593 · function

```
bool FOnlineSessionIOS::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 593–598

```
595 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::SendSessionInviteToFriends - not implemented"))
597 Возвращает false
```

<a id="sym-537770"></a>

## FOnlineSessionIOS::GetResolvedConnectString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 601 · function

```
bool FOnlineSessionIOS::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 601–608

```
603 Объявляет — bool bSuccessfullyGotResolvedConnectString = false;
605 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::GetResolvedConnectString - not implemented"))
607 Возвращает bSuccessfullyGotResolvedConnectString
```

<a id="sym-537771"></a>

## FOnlineSessionIOS::GetResolvedConnectString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 611 · function

```
bool FOnlineSessionIOS::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 611–614

```
613 Возвращает false
```

<a id="sym-537772"></a>

## FOnlineSessionIOS::GetSessionSettings

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 617 · function

```
FOnlineSessionSettings * FOnlineSessionIOS::GetSessionSettings(FName SessionName)
```

AST · строки 617–625

```
619 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
620 Если (Session)
622   Возвращает &Session->SessionSettings
624 Возвращает NULL
```

<a id="sym-537773"></a>

## FOnlineSessionIOS::RegisterPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 628 · function

```
bool FOnlineSessionIOS::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 628–640

```
630 Объявляет — bool bSuccessfullyRegisteredPlayer = false;
632 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::RegisterPlayer - not implemented"))
634 Объявляет — TArray< FUniqueNetIdRef > Players;
635 Вызывает Players.Add(PlayerId.AsShared())
637 Записывает в bSuccessfullyRegisteredPlayer значение RegisterPlayers(SessionName, Players, bWasInvited)
639 Возвращает bSuccessfullyRegisteredPlayer
```

<a id="sym-537774"></a>

## FOnlineSessionIOS::RegisterPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 643 · function

```
bool FOnlineSessionIOS::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 643–655

```
645 Объявляет — bool bSuccessfullyRegisteredPlayers = false;
647 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::RegisterPlayers - not implemented"))
649 Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
651   Вызывает TriggerOnRegisterPlayersCompleteDelegates(SessionName, Players, bSuccessfullyRegisteredPlayers)
654 Возвращает bSuccessfullyRegisteredPlayers
```

<a id="sym-537775"></a>

## FOnlineSessionIOS::UnregisterPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 658 · function

```
bool FOnlineSessionIOS::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 658–669

```
660 Объявляет — bool bSuccessfullyUnregisteredPlayer = false;
662 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::UnregisterPlayer - not implemented"))
664 Объявляет — TArray< FUniqueNetIdRef > Players;
665 Вызывает Players.Add(PlayerId.AsShared())
666 Записывает в bSuccessfullyUnregisteredPlayer значение UnregisterPlayers(SessionName, Players)
668 Возвращает bSuccessfullyUnregisteredPlayer
```

<a id="sym-537776"></a>

## FOnlineSessionIOS::UnregisterPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 672 · function

```
bool FOnlineSessionIOS::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 672–684

```
674 Объявляет — bool bSuccessfullyUnregisteredPlayers = false;
676 Вызывает UE_LOG_ONLINE_SESSION(Display, TEXT("FOnlineSessionIOS::UnregisterPlayers - not implemented"))
678 Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
680   Вызывает TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccessfullyUnregisteredPlayers)
683 Возвращает bSuccessfullyUnregisteredPlayers
```

<a id="sym-537777"></a>

## FOnlineSessionIOS::GetNumSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 687 · function

```
int32 FOnlineSessionIOS::GetNumSessions()
```

AST · строки 687–691

```
689 Объявляет — FScopeLock ScopeLock(&SessionLock);
690 Возвращает Sessions.Num()
```

<a id="sym-537778"></a>

## FOnlineSessionIOS::DumpSessionState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 694 · function

```
void FOnlineSessionIOS::DumpSessionState()
```

AST · строки 694–697

```
695 Пустое тело функции.
```

<a id="sym-537779"></a>

## FOnlineSessionIOS::RegisterLocalPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 699 · function

```
void FOnlineSessionIOS::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, EOnJoinSessionCompleteResult::Success. Сам вызов записан как отдельная инструкция.

AST · строки 699–702

```
701 Вызывает Delegate.ExecuteIfBound(PlayerId, EOnJoinSessionCompleteResult::Success)
```

<a id="sym-537780"></a>

## FOnlineSessionIOS::UnregisterLocalPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.cpp, строка 704 · function

```
void FOnlineSessionIOS::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, true. Сам вызов записан как отдельная инструкция.

AST · строки 704–707

```
706 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-537781"></a>

## FOnlineSessionIOS::FOnlineSessionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 58 · prototype

```
FOnlineSessionIOS::FOnlineSessionIOS()
```

Комментарий исходника

```
Hidden on purpose
```

<a id="sym-537782"></a>

## FOnlineSessionIOS::Tick

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 84 · prototype

```
void FOnlineSessionIOS::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0538.md#sym-537738)

Комментарий исходника

```
Session tick for various background tasks
```

<a id="sym-537783"></a>

## FOnlineSessionIOS::AddNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 88 · prototype

```
class:FNamedOnlineSession * FOnlineSessionIOS::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0538.md#sym-537739)

Комментарий исходника

```
~ Begin IOnlineSession Interface
```

<a id="sym-537784"></a>

## FOnlineSessionIOS::AddNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 90 · prototype

```
class:FNamedOnlineSession * FOnlineSessionIOS::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0538.md#sym-537740)

<a id="sym-537785"></a>

## FOnlineSessionIOS::~FOnlineSessionIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 94 · prototype

```
FOnlineSessionIOS::~FOnlineSessionIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537737)

<a id="sym-537786"></a>

## FOnlineSessionIOS::CreateSessionIdFromString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 96 · prototype

```
FUniqueNetIdPtr FOnlineSessionIOS::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0538.md#sym-537741)

<a id="sym-537787"></a>

## FOnlineSessionIOS::GetNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 98 · prototype

```
FNamedOnlineSession * FOnlineSessionIOS::GetNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537742)

<a id="sym-537788"></a>

## FOnlineSessionIOS::RemoveNamedSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 100 · prototype

```
void FOnlineSessionIOS::RemoveNamedSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537743)

<a id="sym-537789"></a>

## FOnlineSessionIOS::GetSessionState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 102 · prototype

```
EOnlineSessionState::Type FOnlineSessionIOS::GetSessionState(FName SessionName) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537744)

<a id="sym-537790"></a>

## FOnlineSessionIOS::HasPresenceSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 104 · prototype

```
bool FOnlineSessionIOS::HasPresenceSession()
```

[Разбор связанной реализации](symbols-0538.md#sym-537745)

<a id="sym-537791"></a>

## FOnlineSessionIOS::CreateSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 106 · prototype

```
bool FOnlineSessionIOS::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0538.md#sym-537746)

<a id="sym-537792"></a>

## FOnlineSessionIOS::CreateSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 108 · prototype

```
bool FOnlineSessionIOS::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0538.md#sym-537747)

<a id="sym-537793"></a>

## FOnlineSessionIOS::StartSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 110 · prototype

```
bool FOnlineSessionIOS::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537748)

<a id="sym-537794"></a>

## FOnlineSessionIOS::UpdateSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 112 · prototype

```
bool FOnlineSessionIOS::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=false)
```

[Разбор связанной реализации](symbols-0538.md#sym-537749)

<a id="sym-537795"></a>

## FOnlineSessionIOS::EndSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 114 · prototype

```
bool FOnlineSessionIOS::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537750)

<a id="sym-537796"></a>

## FOnlineSessionIOS::DestroySession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 116 · prototype

```
bool FOnlineSessionIOS::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0538.md#sym-537751)

<a id="sym-537797"></a>

## FOnlineSessionIOS::IsPlayerInSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 118 · prototype

```
bool FOnlineSessionIOS::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537752)

<a id="sym-537798"></a>

## FOnlineSessionIOS::StartMatchmaking

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 120 · prototype

```
bool FOnlineSessionIOS::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0538.md#sym-537753)

<a id="sym-537799"></a>

## FOnlineSessionIOS::CancelMatchmaking

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 122 · prototype

```
bool FOnlineSessionIOS::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537754)

<a id="sym-537800"></a>

## FOnlineSessionIOS::CancelMatchmaking

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 124 · prototype

```
bool FOnlineSessionIOS::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537755)

<a id="sym-537801"></a>

## FOnlineSessionIOS::FindSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 126 · prototype

```
bool FOnlineSessionIOS::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0538.md#sym-537756)

<a id="sym-537802"></a>

## FOnlineSessionIOS::FindSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 128 · prototype

```
bool FOnlineSessionIOS::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0538.md#sym-537757)

<a id="sym-537803"></a>

## FOnlineSessionIOS::FindSessionById

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 130 · prototype

```
bool FOnlineSessionIOS::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537758)

<a id="sym-537804"></a>

## FOnlineSessionIOS::CancelFindSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 132 · prototype

```
bool FOnlineSessionIOS::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0538.md#sym-537759)

<a id="sym-537805"></a>

## FOnlineSessionIOS::PingSearchResults

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 134 · prototype

```
bool FOnlineSessionIOS::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0538.md#sym-537760)

<a id="sym-537806"></a>

## FOnlineSessionIOS::JoinSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 136 · prototype

```
bool FOnlineSessionIOS::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0538.md#sym-537761)

<a id="sym-537807"></a>

## FOnlineSessionIOS::JoinSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 138 · prototype

```
bool FOnlineSessionIOS::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0538.md#sym-537762)

<a id="sym-537808"></a>

## FOnlineSessionIOS::FindFriendSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 140 · prototype

```
bool FOnlineSessionIOS::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0538.md#sym-537763)

<a id="sym-537809"></a>

## FOnlineSessionIOS::FindFriendSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 142 · prototype

```
bool FOnlineSessionIOS::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0538.md#sym-537764)

<a id="sym-537810"></a>

## FOnlineSessionIOS::FindFriendSession

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 144 · prototype

```
bool FOnlineSessionIOS::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0538.md#sym-537765)

<a id="sym-537811"></a>

## FOnlineSessionIOS::SendSessionInviteToFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 146 · prototype

```
bool FOnlineSessionIOS::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0538.md#sym-537766)

<a id="sym-537812"></a>

## FOnlineSessionIOS::SendSessionInviteToFriend

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 148 · prototype

```
bool FOnlineSessionIOS::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0538.md#sym-537767)

<a id="sym-537813"></a>

## FOnlineSessionIOS::SendSessionInviteToFriends

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 150 · prototype

```
bool FOnlineSessionIOS::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0538.md#sym-537768)

<a id="sym-537814"></a>

## FOnlineSessionIOS::SendSessionInviteToFriends

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 152 · prototype

```
bool FOnlineSessionIOS::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0538.md#sym-537769)

<a id="sym-537815"></a>

## FOnlineSessionIOS::GetResolvedConnectString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 154 · prototype

```
bool FOnlineSessionIOS::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0538.md#sym-537770)

<a id="sym-537816"></a>

## FOnlineSessionIOS::GetResolvedConnectString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 156 · prototype

```
bool FOnlineSessionIOS::GetResolvedConnectString(const class FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0538.md#sym-537771)

<a id="sym-537817"></a>

## FOnlineSessionIOS::GetSessionSettings

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 158 · prototype

```
FOnlineSessionSettings * FOnlineSessionIOS::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537772)

<a id="sym-537818"></a>

## FOnlineSessionIOS::RegisterPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 160 · prototype

```
bool FOnlineSessionIOS::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0538.md#sym-537773)

<a id="sym-537819"></a>

## FOnlineSessionIOS::RegisterPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 162 · prototype

```
bool FOnlineSessionIOS::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0538.md#sym-537774)

<a id="sym-537820"></a>

## FOnlineSessionIOS::UnregisterPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 164 · prototype

```
bool FOnlineSessionIOS::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0538.md#sym-537775)

<a id="sym-537821"></a>

## FOnlineSessionIOS::UnregisterPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 166 · prototype

```
bool FOnlineSessionIOS::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0538.md#sym-537776)

<a id="sym-537822"></a>

## FOnlineSessionIOS::RegisterLocalPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 168 · prototype

```
void FOnlineSessionIOS::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537779)

<a id="sym-537823"></a>

## FOnlineSessionIOS::UnregisterLocalPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 170 · prototype

```
void FOnlineSessionIOS::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537780)

<a id="sym-537824"></a>

## FOnlineSessionIOS::GetNumSessions

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 172 · prototype

```
int32 FOnlineSessionIOS::GetNumSessions()
```

[Разбор связанной реализации](symbols-0538.md#sym-537777)

<a id="sym-537825"></a>

## FOnlineSessionIOS::DumpSessionState

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSessionInterfaceIOS.h, строка 174 · prototype

```
void FOnlineSessionIOS::DumpSessionState()
```

[Разбор связанной реализации](symbols-0538.md#sym-537778)

<a id="sym-537826"></a>

## FOnlineSharedCloudInterfaceIOS::~FOnlineSharedCloudInterfaceIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 10 · function

```
FOnlineSharedCloudInterfaceIOS::~FOnlineSharedCloudInterfaceIOS()
```

Передаёт управление ClearSharedFiles без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает ClearSharedFiles()
```

<a id="sym-537827"></a>

## FOnlineSharedCloudInterfaceIOS::GetCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 15 · function

```
FCloudFile * FOnlineSharedCloudInterfaceIOS::GetCloudFile(const FString & FileName,bool bCreateIfMissing)
```

AST · строки 15–37

```
17 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
18 Если (FileName.Len() > 0)
20   Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
22     Объявляет — FCloudFile* UserFileData = &CloudFileData[FileIdx];
23     Если (UserFileData && UserFileData->FileName == FileName)
26       Возвращает UserFileData
30   Если (bCreateIfMissing)
32     Возвращает new (CloudFileData)FCloudFile(FileName)
36 Возвращает NULL
```

<a id="sym-537828"></a>

## FOnlineSharedCloudInterfaceIOS::ClearFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 39 · function

```
bool FOnlineSharedCloudInterfaceIOS::ClearFiles()
```

AST · строки 39–51

```
41 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
43 Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
45   Вызывает CloudFileData[FileIdx].Data.Empty()
49 Вызывает CloudFileData.Empty()
50 Возвращает true
```

<a id="sym-537829"></a>

## FOnlineSharedCloudInterfaceIOS::ClearCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 53 · function

```
bool FOnlineSharedCloudInterfaceIOS::ClearCloudFile(const FString & FileName)
```

AST · строки 53–79

```
55 Объявляет — FScopeLock ScopeLock(&CloudDataLock);
56 Объявляет — int32 FoundIndex = INDEX_NONE;
57 Цикл — for (int32 FileIdx = 0; FileIdx < CloudFileData.Num(); FileIdx++)
59   Объявляет — FCloudFile* UserFileData = &CloudFileData[FileIdx];
60   Если (UserFileData->FileName == FileName)
63     Если (UserFileData->AsyncState == EOnlineAsyncTaskState::InProgress)
65       Возвращает false
68     Вызывает UserFileData->Data.Empty()
69     Записывает в FoundIndex значение FileIdx
70     Выходит из ближайшего цикла или switch — break;
74 Если (FoundIndex != INDEX_NONE)
76   Вызывает CloudFileData.RemoveAtSwap(FoundIndex)
78 Возвращает true
```

<a id="sym-537830"></a>

## FOnlineSharedCloudInterfaceIOS::GetSharedFileContents

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 81 · function

```
bool FOnlineSharedCloudInterfaceIOS::GetSharedFileContents(const FSharedContentHandle & SharedHandle,TArray<uint8> & FileContents)
```

AST · строки 81–90

```
83 Объявляет — FCloudFile* CloudFile = GetCloudFile(SharedHandle.ToString());
84 Если (CloudFile && CloudFile->AsyncState == EOnlineAsyncTaskState::Done && CloudFile->Data.Num() > 0)
86   Записывает в FileContents значение CloudFile->Data
87   Возвращает true
89 Возвращает false
```

<a id="sym-537831"></a>

## FOnlineSharedCloudInterfaceIOS::ClearSharedFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 92 · function

```
bool FOnlineSharedCloudInterfaceIOS::ClearSharedFiles()
```

AST · строки 92–98

```
96 Вызывает ClearFiles()
97 Возвращает true
```

<a id="sym-537832"></a>

## FOnlineSharedCloudInterfaceIOS::ClearSharedFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 100 · function

```
bool FOnlineSharedCloudInterfaceIOS::ClearSharedFile(const FSharedContentHandle & SharedHandle)
```

AST · строки 100–106

```
104 Вызывает ClearCloudFile(SharedHandle.ToString())
105 Возвращает true
```

<a id="sym-537833"></a>

## FOnlineSharedCloudInterfaceIOS::ReadSharedFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 108 · function

```
bool FOnlineSharedCloudInterfaceIOS::ReadSharedFile(const FSharedContentHandle & SharedHandle)
```

AST с фрагментами · строки 108–143

```
110 Объявляет — FCloudFile* CloudFile = GetCloudFile(SharedHandle.ToString());
111 Если (CloudFile)
113   Записывает в CloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
114   Объявляет — __block FSharedContentHandleIOS NewHandle = *((FSharedContentHandleIOS*)&SharedHandle);
115   Возвращает [[IOSCloudStorage cloudStorage] readFile:SharedHandle.ToString().GetNSString()
115   Операция — sharedDB : true completionHandler : ^ (CKRecord *record, NSError *error) { FScopeLock ScopeLock(&CloudDataLock); FCloudFile* File = GetCloudFile(NewHandle.ToString()); if (error) { // TODO: record is potentially not found File->AsyncState = EOnlineAsyncTaskState::Failed; TriggerOnReadSharedFileCompleteDelegates(false, NewHandle); NSLog(@"Error: %@", error); } else { // store the contents in the memory record database NSData* data = (NSData*)record[@"contents"]; File->Data.Empty(); File->Data.Append((uint8*)data.bytes, data.length); File->AsyncState = EOnlineAsyncTaskState::Done; TriggerOnReadSharedFileCompleteDelegates(true, NewHandle); NSLog(@"Record Read!"); } }
136   Фрагмент с неоднозначным синтаксисом — ]
136   Операция — ;
138 Иначе
140   Вызывает TriggerOnReadSharedFileCompleteDelegates(false, SharedHandle)
142 Возвращает false
```

<a id="sym-537834"></a>

## FOnlineSharedCloudInterfaceIOS::WriteSharedFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 145 · function

```
bool FOnlineSharedCloudInterfaceIOS::WriteSharedFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

AST с фрагментами · строки 145–181

```
147 Объявляет — FCloudFile* CloudFile = GetCloudFile(FileName, true);
148 Если (CloudFile)
150   Записывает в CloudFile->AsyncState значение EOnlineAsyncTaskState::InProgress
151   Объявляет — __block FString NewFile = FileName;
152   Объявляет — __block TArray<uint8> DataContents = FileContents;
153   Возвращает [[IOSCloudStorage cloudStorage] writeFile:FileName.GetNSString()
153   Операция — contents : [[NSData alloc] initWithBytes:FileContents.GetData() length : FileContents.Num()] sharedDB : true completionHandler : ^ (CKRecord *record, NSError *error)
155   Объявляет — FScopeLock ScopeLock(&CloudDataLock);
156   Объявляет — FCloudFile* File = GetCloudFile(NewFile);
157   Если (error)
160     Записывает в File->AsyncState значение EOnlineAsyncTaskState::Failed
161     Объявляет — TSharedRef<FSharedContentHandle> SharedHandle = MakeShareable(new FSharedContentHandleIOS());
162     Вызывает TriggerOnWriteSharedFileCompleteDelegates(false, UserId, NewFile, SharedHandle)
163     Вызывает NSLog(@"Error: %@", error)
165   Иначе
167     Записывает в File->Data значение DataContents
168     Записывает в File->AsyncState значение EOnlineAsyncTaskState::Done
169     Объявляет — TSharedRef<FSharedContentHandle> SharedHandle = MakeShareable(new FSharedContentHandleIOS(NewFile));
170     Вызывает TriggerOnWriteSharedFileCompleteDelegates(true, UserId, NewFile, SharedHandle)
171     Вызывает NSLog(@"Record Saved!")
173   Фрагмент с неоднозначным синтаксисом — ]
173   Операция — ;
175 Иначе
177   Объявляет — TSharedRef<FSharedContentHandle> SharedHandle = MakeShareable(new FSharedContentHandleIOS());
178   Вызывает TriggerOnWriteSharedFileCompleteDelegates(false, UserId, FileName, SharedHandle)
180 Возвращает false
```

<a id="sym-537835"></a>

## FOnlineSharedCloudInterfaceIOS::GetDummySharedHandlesForTest

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.cpp, строка 183 · function

```
void FOnlineSharedCloudInterfaceIOS::GetDummySharedHandlesForTest(TArray<TSharedRef<FSharedContentHandle>> & OutHandles)
```

AST · строки 183–190

```
185 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleIOS(TEXT("TestData1"))))
186 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleIOS(TEXT("TestData2"))))
187 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleIOS(TEXT("TestData3"))))
188 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleIOS(TEXT("TestData4"))))
189 Вызывает OutHandles.Add(MakeShareable(new FSharedContentHandleIOS(TEXT("TestData5"))))
```

<a id="sym-537836"></a>

## FSharedContentHandleIOS::FSharedContentHandleIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 21 · function

```
FSharedContentHandleIOS::FSharedContentHandleIOS()
```

AST · строки 21–24

```
22 Инициализирует — : SharedContentHandle()
23 Пустое тело функции.
```

<a id="sym-537837"></a>

## FSharedContentHandleIOS::FSharedContentHandleIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 31 · function

```
FSharedContentHandleIOS::FSharedContentHandleIOS(const FString & InSharedContentHandle)
```

AST · строки 31–34

```
31 Инициализирует — : SharedContentHandle(InSharedContentHandle)
33 Пустое тело функции.
```

<a id="sym-537838"></a>

## FSharedContentHandleIOS::operator ==

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 39 · function

```
bool FSharedContentHandleIOS::operator ==(const FSharedContentHandleIOS & Other) const
```

AST · строки 39–42

```
41 Возвращает (SharedContentHandle == Other.SharedContentHandle)
```

<a id="sym-537839"></a>

## FSharedContentHandleIOS::GetBytes

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 50 · function

```
const uint8 * FSharedContentHandleIOS::GetBytes() const
```

AST · строки 50–53

```
52 Возвращает (uint8*)(&SharedContentHandle)
```

<a id="sym-537840"></a>

## FSharedContentHandleIOS::GetSize

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 60 · function

```
int32 FSharedContentHandleIOS::GetSize() const
```

Возвращает результат SharedContentHandle.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает SharedContentHandle.GetAllocatedSize()
```

<a id="sym-537841"></a>

## FSharedContentHandleIOS::IsValid

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 70 · function

```
bool FSharedContentHandleIOS::IsValid() const
```

AST · строки 70–73

```
72 Возвращает SharedContentHandle != FString()
```

<a id="sym-537842"></a>

## FSharedContentHandleIOS::ToString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 80 · function

```
FString FSharedContentHandleIOS::ToString() const
```

AST · строки 80–83

```
82 Возвращает SharedContentHandle
```

<a id="sym-537843"></a>

## FSharedContentHandleIOS::ToDebugString

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 91 · function

```
FString FSharedContentHandleIOS::ToDebugString() const
```

AST · строки 91–94

```
93 Возвращает SharedContentHandle
```

<a id="sym-537844"></a>

## FOnlineSharedCloudInterfaceIOS::GetCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 104 · prototype

```
FCloudFile * FOnlineSharedCloudInterfaceIOS::GetCloudFile(const FString & FileName,bool bCreateIfMissing=false)
```

[Разбор связанной реализации](symbols-0538.md#sym-537827)

<a id="sym-537845"></a>

## FOnlineSharedCloudInterfaceIOS::ClearFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 105 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::ClearFiles()
```

[Разбор связанной реализации](symbols-0538.md#sym-537828)

<a id="sym-537846"></a>

## FOnlineSharedCloudInterfaceIOS::ClearCloudFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 106 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::ClearCloudFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0538.md#sym-537829)

<a id="sym-537847"></a>

## FOnlineSharedCloudInterfaceIOS::~FOnlineSharedCloudInterfaceIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 116 · prototype

```
FOnlineSharedCloudInterfaceIOS::~FOnlineSharedCloudInterfaceIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537826)

<a id="sym-537848"></a>

## FOnlineSharedCloudInterfaceIOS::GetSharedFileContents

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 119 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::GetSharedFileContents(const FSharedContentHandle & SharedHandle,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0538.md#sym-537830)

Комментарий исходника

```
IOnlineSharedCloud
```

<a id="sym-537849"></a>

## FOnlineSharedCloudInterfaceIOS::ClearSharedFiles

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 120 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::ClearSharedFiles()
```

[Разбор связанной реализации](symbols-0538.md#sym-537831)

<a id="sym-537850"></a>

## FOnlineSharedCloudInterfaceIOS::ClearSharedFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 121 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::ClearSharedFile(const FSharedContentHandle & SharedHandle)
```

[Разбор связанной реализации](symbols-0538.md#sym-537832)

<a id="sym-537851"></a>

## FOnlineSharedCloudInterfaceIOS::ReadSharedFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 122 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::ReadSharedFile(const FSharedContentHandle & SharedHandle)
```

[Разбор связанной реализации](symbols-0538.md#sym-537833)

<a id="sym-537852"></a>

## FOnlineSharedCloudInterfaceIOS::WriteSharedFile

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 123 · prototype

```
bool FOnlineSharedCloudInterfaceIOS::WriteSharedFile(const FUniqueNetId & UserId,const FString & Filename,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0538.md#sym-537834)

<a id="sym-537853"></a>

## FOnlineSharedCloudInterfaceIOS::GetDummySharedHandlesForTest

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSharedCloudInterfaceIOS.h, строка 124 · prototype

```
void FOnlineSharedCloudInterfaceIOS::GetDummySharedHandlesForTest(TArray<TSharedRef<FSharedContentHandle>> & OutHandles)
```

[Разбор связанной реализации](symbols-0538.md#sym-537835)

<a id="sym-537854"></a>

## FOnlineStoreIOS::FOnlineStoreIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 129 · function

```
@end FOnlineStoreIOS::FOnlineStoreIOS(FOnlineSubsystemIOS * InSubsystem)
```

AST с фрагментами · строки 129–135

```
130 Инициализирует — : bIsQueryInFlight(false) , Subsystem(InSubsystem)
133 Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT( "FOnlineStoreIOS::FOnlineStoreIOS" ))
134 Операция — StoreKitProxy
```

<a id="sym-537855"></a>

## FOnlineStoreIOS::~FOnlineStoreIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 137 · function

```
FOnlineStoreIOS::~FOnlineStoreIOS()
```

AST с фрагментами · строки 137–140

```
139 Фрагмент с неоднозначным синтаксисом — [StoreKitProxy Shutdown]
139 Операция — ;
```

<a id="sym-537856"></a>

## FOnlineStoreIOS::QueryCategories

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 142 · function

```
void FOnlineStoreIOS::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 142–145

```
144 Вызывает Delegate.ExecuteIfBound(false, TEXT("No CatalogService"))
```

<a id="sym-537857"></a>

## FOnlineStoreIOS::GetCategories

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 147 · function

```
void FOnlineStoreIOS::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Передаёт управление OutCategories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает OutCategories.Empty()
```

<a id="sym-537858"></a>

## FOnlineStoreIOS::QueryOffersByFilter

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 152 · function

```
void FOnlineStoreIOS::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 152–155

```
154 Вызывает Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), TEXT("No CatalogService"))
```

<a id="sym-537859"></a>

## FOnlineStoreIOS::OffersNotAllowedInLocale

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 157 · function

```
bool FOnlineStoreIOS::OffersNotAllowedInLocale(const FString & InLocale)
```

AST · строки 157–173

```
159 Вызывает UE_LOG_ONLINE_STOREV2(Log, TEXT("Locale: %s"), *InLocale)
161 Объявляет — TArray<FString> BannedLocales;
162 Вызывает GConfig->GetArray(TEXT("OnlineSubsystemIOS.Store"), TEXT("BannedLocales"), BannedLocales, GEngineIni)
163 Если (BannedLocales.Num() == 0)
166   Возвращает false
169 Объявляет — TArray<FString> LocaleData;
170 Вызывает InLocale.ParseIntoArray(LocaleData, TEXT("-"))
171 Объявляет — FString Locale = LocaleData.Num() > 1 ? LocaleData[1] : LocaleData[0];
172 Возвращает BannedLocales.Contains(Locale)
```

<a id="sym-537860"></a>

## FOnlineStoreIOS::QueryOffersById

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 175 · function

```
void FOnlineStoreIOS::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

Текст тела в диапазоне Ctags · строки 175–206

```
177 Строка реализации — UE_LOG_ONLINE_STOREV2(Verbose, TEXT("FOnlineStoreIOS::QueryOffersById"));
179 Условие в исходнике — if (bIsQueryInFlight)
181 Строка реализации — Delegate.ExecuteIfBound(false, OfferIds, TEXT("Request already in flight"));
183 Альтернативная ветвь — else if (OfferIds.Num() == 0)
185 Строка реализации — Delegate.ExecuteIfBound(false, OfferIds, TEXT("No offers to query for"));
187 Альтернативная ветвь — else if (OffersNotAllowedInLocale(FPlatformMisc::GetDefaultLocale()))
189 Строка реализации — TArray<FUniqueOfferId> OfferedIds;
190 Строка реализации — Delegate.ExecuteIfBound(true, OfferedIds, TEXT(""));
192 Альтернативная ветвь — else
195 Строка реализации — NSMutableSet* ProductSet = [NSMutableSet setWithCapacity:OfferIds.Num()];
196 Цикл — for (int32 OfferIdx = 0; OfferIdx < OfferIds.Num(); OfferIdx++)
198 Строка реализации — NSString* ID = [NSString stringWithFString:OfferIds[OfferIdx]];
200 Строка реализации — [ProductSet addObject:ID];
203 Строка реализации — [StoreKitProxy requestProductData:ProductSet WithDelegate:Delegate];
204 Строка реализации — bIsQueryInFlight = true;
```

<a id="sym-537861"></a>

## ConvertProductToStoreOffer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 216 · function

```
TSharedPtr<FOnlineStoreOffer> ConvertProductToStoreOffer(SKProduct * Product)
```

AST с фрагментами · строки 216–243

```
218 Объявляет — TSharedPtr<FOnlineStoreOffer> NewProductInfo = MakeShared<FOnlineStoreOffer>();
220 Обновляет NewProductInfo->OfferId операцией = [Product productIdentifier]; с NewProductInfo->Title = FText::FromString([Product localizedTitle])
223 Записывает в NewProductInfo->Description значение FText::FromString([Product localizedDescription])
225 Обновляет NewProductInfo->CurrencyCode операцией = [Product.priceLocale objectForKey : NSLocaleCurrencyCode]; // Convert the backend stated price into its base units с FInternationalization& I18N = FInternationalization::Get()
229 Объявляет — const FCulture& Culture = *I18N.GetCurrentCulture();
231 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(NewProductInfo->CurrencyCode);
232 Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
233 Объявляет — double Val = static_cast<double>([Product.price doubleValue]) * static_cast<double>(FMath::Pow(10.0f, FormattingOptions.MaximumFractionalDigits));
234 Записывает в NewProductInfo->NumericPrice значение FMath::TruncToInt(Val + 0.5)
237 Записывает в NewProductInfo->ReleaseDate значение FDateTime::MinValue()
238 Записывает в NewProductInfo->ExpirationDate значение FDateTime::MaxValue()
240 Записывает в NewProductInfo->PriceText значение FText::AsCurrencyBase(NewProductInfo->NumericPrice, NewProductInfo->CurrencyCode)
242 Возвращает NewProductInfo
```

<a id="sym-537862"></a>

## FOnlineStoreIOS::OnProductsRequestResponse

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 245 · function

```
void FOnlineStoreIOS::OnProductsRequestResponse(SKProductsResponse * Response,const FOnQueryOnlineStoreOffersComplete & CompletionDelegate)
```

AST с фрагментами · строки 245–277

```
247 Если (bIsQueryInFlight)
249   Объявляет — TArray<FUniqueOfferId> OfferIds;
250   Объявляет — bool bWasSuccessful = (Response != nil);
251   Если (bWasSuccessful)
253     Фрагмент с неоднозначным синтаксисом — for (SKProduct* Product in Response.products) { FOnlineStoreOfferIOS NewProductOffer(Product, ConvertProductToStoreOffer(Product)); AddOffer(NewProductOffer); OfferIds.Add(NewProductOffer.Offer->OfferId); UE_LOG_ONLINE_STOREV2(Log, TEXT("Product Identifier: %s, Name: %s, Desc: %s, Long Desc: %s, Price: %s IntPrice: %lld"), *NewProductOffer.Offer->OfferId, *NewProductOffer.Offer->Title.ToString(), *NewProductOffer.Offer->Description.ToString(), *NewProductOffer.Offer->LongDescription.ToString(), *NewProductOffer.Offer->PriceText.ToString(), NewProductOffer.Offer->NumericPrice); } for (NSString *invalidProduct in Response.invalidProductIdentifiers) { UE_LOG_ONLINE_STOREV2(Warning, TEXT("Problem in iTunes connect configuration for product: %s"), *FString(invalidProduct)); } } CompletionDelegate.ExecuteIfBound(bWasSuccessful, OfferIds, TEXT("")); bIsQueryInFlight = false;
```

<a id="sym-537863"></a>

## FOnlineStoreIOS::AddOffer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 279 · function

```
void FOnlineStoreIOS::AddOffer(const FOnlineStoreOfferIOS & NewOffer)
```

AST · строки 279–293

```
281 Если (NewOffer.IsValid())
283   Объявляет — FOnlineStoreOfferIOS* Existing = CachedOffers.Find(NewOffer.Offer->OfferId);
284   Если (Existing != nullptr)
286     Записывает в *Existing значение NewOffer
288   Иначе
290     Вызывает CachedOffers.Add(NewOffer.Offer->OfferId, NewOffer)
```

<a id="sym-537864"></a>

## FOnlineStoreIOS::GetOffers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 295 · function

```
void FOnlineStoreIOS::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

AST · строки 295–302

```
297 Перебор — for (const auto& CachedEntry : CachedOffers)
299   Объявляет — const FOnlineStoreOfferIOS& CachedOffer = CachedEntry.Value;
300   Вызывает OutOffers.Add(CachedOffer.Offer.ToSharedRef())
```

<a id="sym-537865"></a>

## FOnlineStoreIOS::GetOffer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 304 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreIOS::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 304–315

```
306 Объявляет — TSharedPtr<FOnlineStoreOffer> Result;
308 Объявляет — const FOnlineStoreOfferIOS* Existing = CachedOffers.Find(OfferId);
309 Если (Existing != nullptr)
311   Записывает в Result значение Existing->Offer
314 Возвращает Result
```

<a id="sym-537866"></a>

## FOnlineStoreIOS::GetSKProductByOfferId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 317 · function

```
SKProduct * FOnlineStoreIOS::GetSKProductByOfferId(const FUniqueOfferId & OfferId)
```

AST · строки 317–326

```
319 Объявляет — const FOnlineStoreOfferIOS* Existing = CachedOffers.Find(OfferId);
320 Если (Existing != nullptr)
322   Возвращает Existing->Product
325 Возвращает nil
```

<a id="sym-537867"></a>

## FOnlineStoreIOS::QueryStoreCountry

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 328 · function

```
void FOnlineStoreIOS::QueryStoreCountry()
```

AST с фрагментами · строки 328–342

```
330 Объявляет — TWeakPtr<FOnlineStoreIOS> WeakThis = AsWeak();
331 Фрагмент с неоднозначным синтаксисом — [StoreKit2 getCountry: ^ (NSString* _Nonnull Country) {
333 Если (TSharedPtr<FOnlineStoreIOS> SharedThis = WeakThis.Pin())
335   Объявляет — const FString CountryString(Country);
336   Записывает в SharedThis->StoreCountry значение CountryString
337   Вызывает SharedThis->bIsStoreCountryInitialized.Store(true)
339   Вызывает UE_LOG_ONLINE_STOREV2(Verbose, TEXT("Obtained store country: %s"), *CountryString)
```

<a id="sym-537868"></a>

## FOnlineStoreIOS::GetStoreCountry

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 344 · function

```
FString FOnlineStoreIOS::GetStoreCountry() const
```

AST · строки 344–353

```
346 Если (bIsStoreCountryInitialized.Load())
348   Возвращает StoreCountry
351 Вызывает UE_LOG_ONLINE_STOREV2(Warning, TEXT("Attempting to get store country before it is initialized!"))
352 Возвращает ""
```

<a id="sym-537869"></a>

## FStoreExec::Exec_Dev

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineStoreIOS.cpp, строка 358 · function

```
bool FStoreExec::Exec_Dev(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 358–378

```
360 Если (!FParse::Command(&Cmd, TEXT("ASC")))
362   Возвращает false
365 Если (FParse::Command(&Cmd, TEXT("REFUND")))
367   Объявляет — TCHAR TransIdStr[256];
368   Если (FParse::Token(Cmd, TransIdStr, UE_ARRAY_COUNT(TransIdStr), true))
370     Объявляет — uint64 TransactionId = FCString::Atoi64(TransIdStr);
371     Фрагмент с неоднозначным синтаксисом — [StoreKit2 testRefund:TransactionId inScene:[IOSAppDelegate GetDelegate].
371     Операция — window.windowScene
374   Возвращает true
377 Возвращает false
```

<a id="sym-537870"></a>

## FOnlineSubsystemIOS::FOnlineSubsystemIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 13 · function

```
FOnlineSubsystemIOS::FOnlineSubsystemIOS(FName InInstanceName)
```

AST · строки 13–17

```
14 Инициализирует — : FOnlineSubsystemImpl(IOS_SUBSYSTEM, InInstanceName) , AppStoreHelper(nil)
16 Пустое тело функции.
```

<a id="sym-537871"></a>

## FOnlineSubsystemIOS::GetSessionInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 19 · function

```
IOnlineSessionPtr FOnlineSubsystemIOS::GetSessionInterface() const
```

AST · строки 19–22

```
21 Возвращает SessionInterface
```

<a id="sym-537872"></a>

## FOnlineSubsystemIOS::GetFriendsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 24 · function

```
IOnlineFriendsPtr FOnlineSubsystemIOS::GetFriendsInterface() const
```

AST · строки 24–27

```
26 Возвращает FriendsInterface
```

<a id="sym-537873"></a>

## FOnlineSubsystemIOS::GetPartyInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 29 · function

```
IOnlinePartyPtr FOnlineSubsystemIOS::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–32

```
31 Возвращает nullptr
```

<a id="sym-537874"></a>

## FOnlineSubsystemIOS::GetGroupsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 34 · function

```
IOnlineGroupsPtr FOnlineSubsystemIOS::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-537875"></a>

## FOnlineSubsystemIOS::GetSharedCloudInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 39 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemIOS::GetSharedCloudInterface() const
```

AST · строки 39–42

```
41 Возвращает SharedCloudInterface
```

<a id="sym-537876"></a>

## FOnlineSubsystemIOS::GetUserCloudInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 44 · function

```
IOnlineUserCloudPtr FOnlineSubsystemIOS::GetUserCloudInterface() const
```

AST · строки 44–47

```
46 Возвращает UserCloudInterface
```

<a id="sym-537877"></a>

## FOnlineSubsystemIOS::GetLeaderboardsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 49 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemIOS::GetLeaderboardsInterface() const
```

AST · строки 49–52

```
51 Возвращает LeaderboardsInterface
```

<a id="sym-537878"></a>

## FOnlineSubsystemIOS::GetVoiceInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 54 · function

```
IOnlineVoicePtr FOnlineSubsystemIOS::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–57

```
56 Возвращает nullptr
```

<a id="sym-537879"></a>

## FOnlineSubsystemIOS::GetExternalUIInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 59 · function

```
IOnlineExternalUIPtr FOnlineSubsystemIOS::GetExternalUIInterface() const
```

AST · строки 59–62

```
61 Возвращает ExternalUIInterface
```

<a id="sym-537880"></a>

## FOnlineSubsystemIOS::GetTimeInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 64 · function

```
IOnlineTimePtr FOnlineSubsystemIOS::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–67

```
66 Возвращает nullptr
```

<a id="sym-537881"></a>

## FOnlineSubsystemIOS::GetIdentityInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 69 · function

```
IOnlineIdentityPtr FOnlineSubsystemIOS::GetIdentityInterface() const
```

AST · строки 69–72

```
71 Возвращает IdentityInterface
```

<a id="sym-537882"></a>

## FOnlineSubsystemIOS::GetTitleFileInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 74 · function

```
IOnlineTitleFilePtr FOnlineSubsystemIOS::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 74–77

```
76 Возвращает nullptr
```

<a id="sym-537883"></a>

## FOnlineSubsystemIOS::GetEntitlementsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 79 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemIOS::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–82

```
81 Возвращает nullptr
```

<a id="sym-537884"></a>

## FOnlineSubsystemIOS::GetStoreV2Interface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 84 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemIOS::GetStoreV2Interface() const
```

AST · строки 84–91

```
86 Ветка препроцессора — #if UE_WITH_STORE_KIT
87   Возвращает StoreV2Interface
88   Ветка препроцессора — #else
89     Возвращает nullptr
```

<a id="sym-537885"></a>

## FOnlineSubsystemIOS::GetPurchaseInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 93 · function

```
IOnlinePurchasePtr FOnlineSubsystemIOS::GetPurchaseInterface() const
```

AST · строки 93–100

```
95 Ветка препроцессора — #if UE_WITH_STORE_KIT
96   Возвращает PurchaseInterface
97   Ветка препроцессора — #else
98     Возвращает nullptr
```

<a id="sym-537886"></a>

## FOnlineSubsystemIOS::GetEventsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 102 · function

```
IOnlineEventsPtr FOnlineSubsystemIOS::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 102–105

```
104 Возвращает nullptr
```

<a id="sym-537887"></a>

## FOnlineSubsystemIOS::GetAchievementsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 107 · function

```
IOnlineAchievementsPtr FOnlineSubsystemIOS::GetAchievementsInterface() const
```

AST · строки 107–110

```
109 Возвращает AchievementsInterface
```

<a id="sym-537888"></a>

## FOnlineSubsystemIOS::GetSharingInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 112 · function

```
IOnlineSharingPtr FOnlineSubsystemIOS::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 112–115

```
114 Возвращает nullptr
```

<a id="sym-537889"></a>

## FOnlineSubsystemIOS::GetUserInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 117 · function

```
IOnlineUserPtr FOnlineSubsystemIOS::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 117–120

```
119 Возвращает nullptr
```

<a id="sym-537890"></a>

## FOnlineSubsystemIOS::GetMessageInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 122 · function

```
IOnlineMessagePtr FOnlineSubsystemIOS::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–125

```
124 Возвращает nullptr
```

<a id="sym-537891"></a>

## FOnlineSubsystemIOS::GetPresenceInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 127 · function

```
IOnlinePresencePtr FOnlineSubsystemIOS::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 127–130

```
129 Возвращает nullptr
```

<a id="sym-537892"></a>

## FOnlineSubsystemIOS::GetChatInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 132 · function

```
IOnlineChatPtr FOnlineSubsystemIOS::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–135

```
134 Возвращает nullptr
```

<a id="sym-537893"></a>

## FOnlineSubsystemIOS::GetStatsInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 137 · function

```
IOnlineStatsPtr FOnlineSubsystemIOS::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 137–140

```
139 Возвращает nullptr
```

<a id="sym-537894"></a>

## FOnlineSubsystemIOS::GetTurnBasedInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 142 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemIOS::GetTurnBasedInterface() const
```

AST · строки 142–145

```
144 Возвращает TurnBasedInterface
```

<a id="sym-537895"></a>

## FOnlineSubsystemIOS::GetTournamentInterface

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 147 · function

```
IOnlineTournamentPtr FOnlineSubsystemIOS::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 147–150

```
149 Возвращает nullptr
```

<a id="sym-537896"></a>

## FOnlineSubsystemIOS::Init

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 152 · function

```
bool FOnlineSubsystemIOS::Init()
```

AST с фрагментами · строки 152–215

```
154 Объявляет — bool bSuccessfullyStartedUp = true;
155 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemIOS::Init()"))
157 Если ( !IsEnabled() )
159   Вызывает UE_LOG_ONLINE(Warning, TEXT("All iOS online features have been disabled in the system settings"))
160   Записывает в bSuccessfullyStartedUp значение false
162 Иначе
164   Записывает в SessionInterface значение MakeShareable(new FOnlineSessionIOS(this))
165   Записывает в IdentityInterface значение MakeShareable(new FOnlineIdentityIOS(this))
167   Если (IsGameCenterEnabled())
169     Записывает в FriendsInterface значение MakeShareable(new FOnlineFriendsIOS(this))
170     Записывает в LeaderboardsInterface значение MakeShareable(new FOnlineLeaderboardsIOS(this))
171     Записывает в AchievementsInterface значение MakeShareable(new FOnlineAchievementsIOS(this))
172     Записывает в ExternalUIInterface значение MakeShareable(new FOnlineExternalUIIOS(this))
173     Записывает в TurnBasedInterface значение MakeShareable(new FOnlineTurnBasedIOS())
176   Записывает в UserCloudInterface значение MakeShareable(new FOnlineUserCloudInterfaceIOS())
177   Записывает в SharedCloudInterface значение MakeShareable(new FOnlineSharedCloudInterfaceIOS())
179   Ветка препроцессора — #if UE_WITH_STORE_KIT
180     Если (IsInAppPurchasingEnabled())
182       Ветка препроцессора — #if !PLATFORM_TVOS && !PLATFORM_VISIONOS // tvOS & VisionOS ONLY support AppStore
183         Объявляет — EMarketplaceType CurrentMarketplace = FMarketplaceKitModule::GetCurrentTypeStatic();
184         Если (CurrentMarketplace == EMarketplaceType::AppStore || CurrentMarketplace == EMarketplaceType::TestFlight || CurrentMarketplace == EMarketplaceType::Marketplace)
186           Операция — 
189       Записывает в StoreV2Interface значение MakeShareable(new FOnlineStoreIOS(this))
190       Записывает в PurchaseInterface значение MakeShareable(new FOnlinePurchaseIOS(this))
194   Если (UserCloudInterface && IsCloudKitEnabled())
196     Объявляет — FString IOSCloudKitSyncStrategy = "";
197     Вызывает GConfig->GetString(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("IOSCloudKitSyncStrategy"), IOSCloudKitSyncStrategy, GEngineIni)
199     Если (!IOSCloudKitSyncStrategy.Equals("None"))
201       Вызывает UserCloudInterface->InitCloudSave(IOSCloudKitSyncStrategy.Equals("Always"))
205   Вызывает InitAppStoreHelper()
207   Если (StoreV2Interface)
210     Вызывает StoreV2Interface->QueryStoreCountry()
214 Возвращает bSuccessfullyStartedUp
```

<a id="sym-537897"></a>

## FOnlineSubsystemIOS::InitAppStoreHelper

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 217 · function

```
void FOnlineSubsystemIOS::InitAppStoreHelper()
```

AST с фрагментами · строки 217–220

```
219 Операция — AppStoreHelper
219 Фрагмент с неоднозначным синтаксисом — = [[FAppStoreUtils alloc] init]
```

<a id="sym-537898"></a>

## FOnlineSubsystemIOS::CleanupAppStoreHelper

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 222 · function

```
void FOnlineSubsystemIOS::CleanupAppStoreHelper()
```

AST с фрагментами · строки 222–226

```
224 Фрагмент с неоднозначным синтаксисом — [AppStoreHelper release]
224 Операция — ;
225 Записывает в AppStoreHelper значение nil
```

<a id="sym-537899"></a>

## FOnlineSubsystemIOS::GetAppStoreUtils

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 228 · function

```
FAppStoreUtils * FOnlineSubsystemIOS::GetAppStoreUtils()
```

AST · строки 228–231

```
230 Возвращает AppStoreHelper
```

<a id="sym-537900"></a>

## FOnlineSubsystemIOS::Tick

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 233 · function

```
bool FOnlineSubsystemIOS::Tick(float DeltaTime)
```

AST · строки 233–247

```
235 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOnlineSubsystemIOS_Tick)
237 Если (!FOnlineSubsystemImpl::Tick(DeltaTime))
239   Возвращает false
242 Если (SessionInterface.IsValid())
244   Вызывает SessionInterface->Tick(DeltaTime)
246 Возвращает true
```

<a id="sym-537901"></a>

## FOnlineSubsystemIOS::GetOnlineServiceName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 249 · function

```
FText FOnlineSubsystemIOS::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemIOS", "OnlineServiceName", "Game Center". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает NSLOCTEXT("OnlineSubsystemIOS", "OnlineServiceName", "Game Center")
```

<a id="sym-537902"></a>

## FOnlineSubsystemIOS::Shutdown

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 254 · function

```
bool FOnlineSubsystemIOS::Shutdown()
```

AST · строки 254–289

```
256 Объявляет — bool bSuccessfullyShutdown = true;
257 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemIOS::Shutdown()"))
259 Записывает в bSuccessfullyShutdown значение FOnlineSubsystemImpl::Shutdown()
261 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ UE_LOG_ONLINE(Display, TEXT(#Interface));\ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
269 Вызывает DESTRUCT_INTERFACE(SessionInterface)
270 Вызывает DESTRUCT_INTERFACE(IdentityInterface)
271 Вызывает DESTRUCT_INTERFACE(FriendsInterface)
272 Вызывает DESTRUCT_INTERFACE(LeaderboardsInterface)
273 Вызывает DESTRUCT_INTERFACE(AchievementsInterface)
274 Вызывает DESTRUCT_INTERFACE(ExternalUIInterface)
275 Вызывает DESTRUCT_INTERFACE(TurnBasedInterface)
276 Вызывает DESTRUCT_INTERFACE(UserCloudInterface)
277 Вызывает DESTRUCT_INTERFACE(SharedCloudInterface)
278 Ветка препроцессора — #if UE_WITH_STORE_KIT
279   Вызывает DESTRUCT_INTERFACE(StoreV2Interface)
280   Вызывает DESTRUCT_INTERFACE(PurchaseInterface)
283 Операция — #undef DESTRUCT_INTERFACE
286 Вызывает CleanupAppStoreHelper()
288 Возвращает bSuccessfullyShutdown
```

<a id="sym-537903"></a>

## FOnlineSubsystemIOS::GetAppId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 291 · function

```
FString FOnlineSubsystemIOS::GetAppId() const
```

Возвращает результат TEXT с аргументами  "" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает TEXT( "" )
```

<a id="sym-537904"></a>

## FOnlineSubsystemIOS::Exec

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 296 · function

```
bool FOnlineSubsystemIOS::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 296–312

```
298 Объявляет — bool bWasHandled = false;
299 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
301   Записывает в bWasHandled значение true
303 Иначе
305   Если (FParse::Command(&Cmd, TEXT("PURCHASE")))
307     Записывает в bWasHandled значение HandlePurchaseExecCommands(InWorld, Cmd, Ar)
311 Возвращает bWasHandled
```

<a id="sym-537905"></a>

## FOnlineSubsystemIOS::HandlePurchaseExecCommands

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 314 · function

```
bool FOnlineSubsystemIOS::HandlePurchaseExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 314–326

```
316 Объявляет — bool bWasHandled = false;
318 Ветка препроцессора — #if UE_WITH_STORE_KIT
319   Если (FParse::Command(&Cmd, TEXT("DUMPAPPRECEIPT")))
321     Вызывает PurchaseInterface->DumpAppReceipt()
322     Записывает в bWasHandled значение true
325 Возвращает bWasHandled
```

<a id="sym-537906"></a>

## FOnlineSubsystemIOS::IsEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 328 · function

```
bool FOnlineSubsystemIOS::IsEnabled() const
```

AST · строки 328–338

```
330 Объявляет — bool bEnableGameCenter = IsGameCenterEnabled();
332 Объявляет — const bool bEnableCloudKit = IsCloudKitEnabled();
334 Объявляет — const bool bIsInAppPurchasingEnabled = IsInAppPurchasingEnabled();
335 Объявляет — const bool bIsEnabledByConfig = FOnlineSubsystemImpl::IsEnabled();
337 Возвращает bEnableGameCenter || bEnableCloudKit || bIsInAppPurchasingEnabled || bIsEnabledByConfig
```

<a id="sym-537907"></a>

## FOnlineSubsystemIOS::IsGameCenterEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 340 · function

```
bool FOnlineSubsystemIOS::IsGameCenterEnabled()
```

AST · строки 340–346

```
342 Объявляет — bool bEnableGameCenter = false;
343 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bEnableGameCenterSupport"), bEnableGameCenter, GEngineIni)
345 Возвращает bEnableGameCenter
```

<a id="sym-537908"></a>

## FOnlineSubsystemIOS::IsCloudKitEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 348 · function

```
bool FOnlineSubsystemIOS::IsCloudKitEnabled()
```

AST · строки 348–354

```
350 Объявляет — bool bEnableCloudKit;
351 Вызывает GConfig->GetBool(TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings"), TEXT("bEnableCloudKitSupport"), bEnableCloudKit, GEngineIni)
353 Возвращает bEnableCloudKit
```

<a id="sym-537909"></a>

## FOnlineSubsystemIOS::IsInAppPurchasingEnabled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 356 · function

```
bool FOnlineSubsystemIOS::IsInAppPurchasingEnabled()
```

AST · строки 356–367

```
358 Объявляет — bool bEnableIAP = false;
359 Вызывает GConfig->GetBool(TEXT("OnlineSubsystemIOS.Store"), TEXT("bSupportsInAppPurchasing"), bEnableIAP, GEngineIni)
361 Объявляет — bool bEnableIAP1 = false;
362 Если (GConfig->GetBool(TEXT("OnlineSubsystemIOS.Store"), TEXT("bSupportInAppPurchasing"), bEnableIAP1, GEngineIni))
364   Вызывает UE_LOG_ONLINE(Warning, TEXT("Deprecated use of bSupportInAppPurchasing setting in OnlineSubsystemIOS.Store. Use bSupportsInAppPurchasing instead"))
366 Возвращает UE_WITH_STORE_KIT && (bEnableIAP || bEnableIAP1)
```

<a id="sym-537910"></a>

## FOnlineSubsystemIOS::GetPlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 369 · function

```
NSString * FOnlineSubsystemIOS::GetPlayerId(GKPlayer * Player)
```

AST · строки 369–372

```
371 Возвращает Player.gamePlayerID
```

<a id="sym-537911"></a>

## FOnlineSubsystemIOS::GetPlayerId

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOS.cpp, строка 374 · function

```
NSString * FOnlineSubsystemIOS::GetPlayerId(GKLocalPlayer * Player)
```

AST · строки 374–377

```
376 Возвращает Player.gamePlayerID
```

<a id="sym-537912"></a>

## IMPLEMENT_MODULE

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemIOSModule,OnlineSubsystemIOS)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-537913"></a>

## FOnlineFactoryIOS::DestroySubsystem

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 21 · function

```
void FOnlineFactoryIOS::DestroySubsystem()
```

AST · строки 21–28

```
23 Если (IOSSingleton.IsValid())
25   Вызывает IOSSingleton->Shutdown()
26   Записывает в IOSSingleton значение NULL
```

<a id="sym-537914"></a>

## FOnlineFactoryIOS::FOnlineFactoryIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 32 · function

```
FOnlineFactoryIOS::FOnlineFactoryIOS()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-537915"></a>

## FOnlineFactoryIOS::~FOnlineFactoryIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 33 · function

```
FOnlineFactoryIOS::~FOnlineFactoryIOS()
```

Передаёт управление DestroySubsystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает DestroySubsystem()
```

<a id="sym-537916"></a>

## FOnlineFactoryIOS::CreateSubsystem

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 38 · function

```
IOnlineSubsystemPtr FOnlineFactoryIOS::CreateSubsystem(FName InstanceName)
```

AST · строки 38–62

```
40 Если (!IOSSingleton.IsValid())
42   Записывает в IOSSingleton значение MakeShared<FOnlineSubsystemIOS, ESPMode::ThreadSafe>(InstanceName)
43   Если (IOSSingleton->IsEnabled())
45     Если (!IOSSingleton->Init())
47       Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineSubsystemIOSModule failed to initialize!"))
48       Вызывает DestroySubsystem()
51   Иначе
53     Вызывает UE_LOG_ONLINE(Warning, TEXT("FOnlineSubsystemIOSModule was disabled"))
54     Вызывает DestroySubsystem()
57   Возвращает IOSSingleton
60 Вызывает UE_LOG_ONLINE(Warning, TEXT("Can't create more than one instance of IOS online subsystem!"))
61 Возвращает NULL
```

<a id="sym-537917"></a>

## FOnlineSubsystemIOSModule::StartupModule

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 67 · function

```
void FOnlineSubsystemIOSModule::StartupModule()
```

AST · строки 67–80

```
69 Вызывает SCOPED_BOOT_TIMING("FOnlineSubsystemIOSModule::StartupModule")
71 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemIOSModule::StartupModule()"))
73 Вызывает FHttpModule::Get()
75 Записывает в IOSFactory значение new FOnlineFactoryIOS()
78 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
79 Вызывает OSS.RegisterPlatformService(IOS_SUBSYSTEM, IOSFactory)
```

<a id="sym-537918"></a>

## FOnlineSubsystemIOSModule::ShutdownModule

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSModule.cpp, строка 83 · function

```
void FOnlineSubsystemIOSModule::ShutdownModule()
```

AST · строки 83–89

```
85 Вызывает UE_LOG_ONLINE(Display, TEXT("FOnlineSubsystemIOSModule::ShutdownModule()"))
87 Операция — delete IOSFactory
88 Записывает в IOSFactory значение NULL
```

<a id="sym-537919"></a>

## TEMP_UNIQUENETIDSTRING_SUBCLASS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineSubsystemIOSTypes.h, строка 11 · prototype

```
TEMP_UNIQUENETIDSTRING_SUBCLASS(FUniqueNetIdIOS,IOS_SUBSYSTEM)
```

[Одноимённые определения макроса](macros.md#macro-1858)

Комментарий исходника

```
from OnlineSubsystemTypes.h
```

<a id="sym-537920"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTurnBasedInterfaceIOS,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-537921"></a>

## FTurnBasedMatchIOS::FTurnBasedMatchIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 20 · function

```
FTurnBasedMatchIOS::FTurnBasedMatchIOS(GKTurnBasedMatch * _Match,NSArray * PlayerArray)
```

Границы Ctags с фрагментами · строки 20–33

```
24 Если (!Match)
26   Вызывает UE_LOGF(LogTurnBasedInterfaceIOS, Error, "GKTurnBasedMatch required to create a FTurnBasedMatchIOS")
29 Фрагмент с неоднозначным синтаксисом — for (GKPlayer* player in PlayerArray) { PlayerAliasArray.Add(UTF8_TO_TCHAR(player.displayName.UTF8String)); }
```

<a id="sym-537922"></a>

## FTurnBasedMatchIOS::~FTurnBasedMatchIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 35 · function

```
FTurnBasedMatchIOS::~FTurnBasedMatchIOS()
```

AST с фрагментами · строки 35–38

```
37 Фрагмент с неоднозначным синтаксисом — [Match release]
37 Операция — ;
```

<a id="sym-537923"></a>

## FTurnBasedMatchIOS::GetNumberOfPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 40 · function

```
int32 FTurnBasedMatchIOS::GetNumberOfPlayers() const
```

AST · строки 40–43

```
42 Возвращает Match.participants.count
```

<a id="sym-537924"></a>

## FTurnBasedMatchIOS::GetPlayerDisplayName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 45 · function

```
bool FTurnBasedMatchIOS::GetPlayerDisplayName(int32 PlayerIndex,FString & Name) const
```

AST · строки 45–54

```
47 Если (PlayerIndex >= PlayerAliasArray.Num() || PlayerIndex < 0)
49   Возвращает FTurnBasedMatch::GetPlayerDisplayName(PlayerIndex, Name)
52 Записывает в Name значение PlayerAliasArray[PlayerIndex]
53 Возвращает true
```

<a id="sym-537925"></a>

## FTurnBasedMatchIOS::ReloadMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 56 · function

```
void FTurnBasedMatchIOS::ReloadMatchData(FDownloadMatchDataSignature DownloadCallback)
```

AST с фрагментами · строки 56–65

```
58 Фрагмент с неоднозначным синтаксисом — [Match loadMatchDataWithCompletionHandler : ^ (NSData* data, NSError* error)
60 Если (DownloadCallback.IsBound())
62   Вызывает DownloadCallback.Execute(GetMatchID(), error == nil)
64 Фрагмент с неоднозначным синтаксисом — ]
64 Операция — ;
```

<a id="sym-537926"></a>

## FTurnBasedMatchIOS::HasMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 67 · function

```
bool FTurnBasedMatchIOS::HasMatchData() const
```

AST · строки 67–70

```
69 Возвращает Match.matchData != nil && Match.matchData.length != 0
```

<a id="sym-537927"></a>

## FTurnBasedMatchIOS::GetMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 72 · function

```
bool FTurnBasedMatchIOS::GetMatchData(TArray<uint8> & OutMatchData) const
```

AST · строки 72–84

```
74 Если (!HasMatchData())
76   Возвращает false
79 Объявляет — int32 dataSize = Match.matchData.length;
80 Вызывает OutMatchData.Empty(dataSize)
81 Вызывает OutMatchData.AddUninitialized(dataSize - OutMatchData.Num())
82 Вызывает FMemory::Memcpy(OutMatchData.GetData(), Match.matchData.bytes, dataSize)
83 Возвращает true
```

<a id="sym-537928"></a>

## FTurnBasedMatchIOS::SetMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 86 · function

```
void FTurnBasedMatchIOS::SetMatchData(const TArray<uint8> & NewMatchData,FUploadMatchDataSignature UploadCallback)
```

AST с фрагментами · строки 86–92

```
88 Фрагмент с неоднозначным синтаксисом — [Match saveCurrentTurnWithMatchData : [NSData dataWithBytes : NewMatchData.GetData() length : NewMatchData.Num()] completionHandler : ^ (NSError* error) { UploadCallback.Execute(GetMatchID(), error == nil); }]
91 Операция — ;
```

<a id="sym-537929"></a>

## FTurnBasedMatchIOS::GetMatchID

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 94 · function

```
FString FTurnBasedMatchIOS::GetMatchID() const
```

AST · строки 94–101

```
96 Если (!Match)
98   Возвращает FTurnBasedMatch::GetMatchID()
100 Возвращает FString::Printf(TEXT("%s"), UTF8_TO_TCHAR(Match.matchID.UTF8String))
```

<a id="sym-537930"></a>

## FTurnBasedMatchIOS::GetLocalPlayerIndex

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 103 · function

```
int32 FTurnBasedMatchIOS::GetLocalPlayerIndex() const
```

AST с фрагментами · строки 103–132

```
105 Объявляет — IOnlineSubsystem* OSS = IOnlineSubsystem::Get();
106 Объявляет — IOnlineIdentityPtr IdentityInterface = OSS ? OSS->GetIdentityInterface() : NULL;
107 Если (!IdentityInterface.IsValid())
109   Вызывает UE_LOGF(LogTurnBasedInterfaceIOS, Warning, "No Online Identity")
110   Возвращает 0
113 Объявляет — FUniqueNetIdPtr NetID = IdentityInterface->GetUniquePlayerId(0);
114 Объявляет — NSString* playerID = [NSString stringWithFormat : @"%s", TCHAR_TO_UTF8(*(NetID->ToString()))];
116 Объявляет — int32 PlayerIndex = 0;
117 Объявляет — NSArray* participantArray = Match.participants;
118 Цикл — for (GKTurnBasedParticipant* participant in participantArray) { NSString* PlayerIDString = nil; if ([GKTurnBasedParticipant respondsToSelector:@selector(player)] == YES) { PlayerIDString = FOnlineSubsystemIOS::GetPlayerId(participant.player); } if ([playerID isEqualToString : PlayerIDString])
127   Возвращает PlayerIndex
129 Операция — ++PlayerIndex
```

<a id="sym-537931"></a>

## FTurnBasedMatchIOS::GetCurrentPlayerIndex

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 134 · function

```
int32 FTurnBasedMatchIOS::GetCurrentPlayerIndex() const
```

AST с фрагментами · строки 134–143

```
136 Объявляет — GKTurnBasedParticipant* currentParticipant = Match.currentParticipant;
137 Если (!currentParticipant)
139   Возвращает 0
142 Возвращает [Match.participants indexOfObject : currentParticipant]
```

<a id="sym-537932"></a>

## FTurnBasedMatchIOS::GetMatchOutcomeForPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 145 · function

```
EMPMatchOutcome::Outcome FTurnBasedMatchIOS::GetMatchOutcomeForPlayer(int32 PlayerIndex) const
```

AST · строки 145–155

```
147 Если (PlayerIndex >= Match.participants.count)
149   Возвращает EMPMatchOutcome::None
152 Объявляет — GKTurnBasedParticipant* participant = Match.participants[PlayerIndex];
153 Объявляет — GKTurnBasedMatchOutcome GKOutcome = participant.matchOutcome;
154 Возвращает GetMatchOutcomeFromGKTurnBasedMatchOutcome(GKOutcome)
```

<a id="sym-537933"></a>

## FTurnBasedMatchIOS::GetPlayerIndexForPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 157 · function

```
int32 FTurnBasedMatchIOS::GetPlayerIndexForPlayer(NSString * PlayerID) const
```

AST с фрагментами · строки 157–174

```
159 Объявляет — int32 playerIndex = 0;
160 Цикл — for (GKTurnBasedParticipant* participant in Match.participants) { NSString* PlayerIDString = nil; if ([GKTurnBasedParticipant respondsToSelector:@selector(player)] == YES) { PlayerIDString = FOnlineSubsystemIOS::GetPlayerId(participant.player); } if ([PlayerIDString isEqualToString : PlayerID])
169   Возвращает playerIndex
```

<a id="sym-537934"></a>

## FTurnBasedMatchIOS::IsGKTurnBasedMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 176 · function

```
bool FTurnBasedMatchIOS::IsGKTurnBasedMatch(GKTurnBasedMatch * Comparison) const
```

AST с фрагментами · строки 176–184

```
178 Если (!Comparison || !Match)
180   Возвращает false
183 Возвращает [Comparison.matchID isEqualToString : Match.matchID]
```

<a id="sym-537935"></a>

## FTurnBasedMatchIOS::EndTurnWithMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 186 · function

```
void FTurnBasedMatchIOS::EndTurnWithMatchData(const TArray<uint8> & MatchData,int32 TurnTimeoutInSeconds,FUploadMatchDataSignature UploadCallback)
```

AST с фрагментами · строки 186–199

```
188 Объявляет — NSArray* participantArray = GetNextParticipantArray(INCLUDE_LOCAL_PLAYER);
189 Фрагмент с неоднозначным синтаксисом — [Match endTurnWithNextParticipants : participantArray turnTimeout : TurnTimeoutInSeconds matchData : [NSData dataWithBytes : MatchData.GetData()
191 Операция — length : MatchData.Num()] completionHandler : ^ (NSError* error) { if (UploadCallback.IsBound()) { UploadCallback.Execute(GetMatchID(), error == nil); } }
198 Фрагмент с неоднозначным синтаксисом — ]
198 Операция — ;
```

<a id="sym-537936"></a>

## FTurnBasedMatchIOS::QuitMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 201 · function

```
void FTurnBasedMatchIOS::QuitMatch(EMPMatchOutcome::Outcome Outcome,int32 TurnTimeoutInSeconds,FQuitMatchSignature QuitMatchCallback)
```

AST · строки 201–222

```
203 Объявляет — int32 localPlayerIndex = GetLocalPlayerIndex();
204 Если (localPlayerIndex < Match.participants.count)
206   Объявляет — GKTurnBasedParticipant* localParticipant = Match.participants[localPlayerIndex];
207   Если (localParticipant.matchOutcome != GKTurnBasedMatchOutcomeNone)
209     Завершает вызов без значения
213 Объявляет — GKTurnBasedMatchOutcome GKOutcome = GetGKTurnBasedMatchOutcomeFromMatchOutcome(Outcome);
214 Если (localPlayerIndex == GetCurrentPlayerIndex())
216   Вызывает QuitMatchInTurn(GKOutcome, TurnTimeoutInSeconds, QuitMatchCallback)
218 Иначе
220   Вызывает QuitMatchOutOfTurn(GKOutcome, QuitMatchCallback)
```

<a id="sym-537937"></a>

## FTurnBasedMatchIOS::QuitMatchInTurn

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 224 · function

```
void FTurnBasedMatchIOS::QuitMatchInTurn(GKTurnBasedMatchOutcome Outcome,int32 TurnTimeoutInSeconds,FQuitMatchSignature QuitMatchCallback)
```

AST с фрагментами · строки 224–235

```
226 Объявляет — FString MatchID = GetMatchID();
227 Объявляет — NSArray* participantArray = GetNextParticipantArray(DO_NOT_INCLUDE_LOCAL_PLAYER);
228 Фрагмент с неоднозначным синтаксисом — [Match participantQuitInTurnWithOutcome : Outcome nextParticipants : participantArray turnTimeout : TurnTimeoutInSeconds matchData : Match.matchData completionHandler : ^ (NSError* error)
230 Если (QuitMatchCallback.IsBound())
232   Вызывает QuitMatchCallback.Execute(MatchID, error == nil)
234 Фрагмент с неоднозначным синтаксисом — ]
234 Операция — ;
```

<a id="sym-537938"></a>

## FTurnBasedMatchIOS::QuitMatchOutOfTurn

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 237 · function

```
void FTurnBasedMatchIOS::QuitMatchOutOfTurn(GKTurnBasedMatchOutcome Outcome,FQuitMatchSignature QuitMatchCallback)
```

AST с фрагментами · строки 237–247

```
239 Объявляет — FString MatchID = GetMatchID();
240 Фрагмент с неоднозначным синтаксисом — [Match participantQuitOutOfTurnWithOutcome : Outcome withCompletionHandler : ^ (NSError* error)
242 Если (QuitMatchCallback.IsBound())
244   Вызывает QuitMatchCallback.Execute(MatchID, error == nil)
246 Фрагмент с неоднозначным синтаксисом — ]
246 Операция — ;
```

<a id="sym-537939"></a>

## FTurnBasedMatchIOS::GetNextParticipantArray

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 249 · function

```
NSArray * FTurnBasedMatchIOS::GetNextParticipantArray(bool IncludeLocalPlayer) const
```

AST с фрагментами · строки 249–268

```
251 Объявляет — NSArray* participantArray = Match.participants;
253 Объявляет — int32 localPlayerIndex = GetLocalPlayerIndex();
254 Объявляет — int32 nextPlayerIndex = (localPlayerIndex + 1) % participantArray.count;
255 Объявляет — NSMutableArray* nextParticipantArray = [NSMutableArray array];
256 Цикл с условием — while (nextPlayerIndex != localPlayerIndex)
258   Фрагмент с неоднозначным синтаксисом — [nextParticipantArray addObject : [participantArray objectAtIndex : nextPlayerIndex]]
258   Операция — ;
259   Записывает в nextPlayerIndex значение (nextPlayerIndex + 1) % participantArray.count
262 Если (IncludeLocalPlayer)
264   Фрагмент с неоднозначным синтаксисом — [nextParticipantArray addObject : [participantArray objectAtIndex : localPlayerIndex]]
264   Операция — ;
267 Возвращает nextParticipantArray
```

<a id="sym-537940"></a>

## FTurnBasedMatchIOS::GetGKTurnBasedMatchOutcomeFromMatchOutcome

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 270 · function

```
GKTurnBasedMatchOutcome FTurnBasedMatchIOS::GetGKTurnBasedMatchOutcomeFromMatchOutcome(EMPMatchOutcome::Outcome Outcome) const
```

AST · строки 270–286

```
272 Выбор ветви — switch (Outcome)
274   Ветка default
275   Ветка EMPMatchOutcome::None
275     Возвращает GKTurnBasedMatchOutcomeNone
276   Ветка EMPMatchOutcome::Quit
276     Возвращает GKTurnBasedMatchOutcomeQuit
277   Ветка EMPMatchOutcome::Won
277     Возвращает GKTurnBasedMatchOutcomeWon
278   Ветка EMPMatchOutcome::Lost
278     Возвращает GKTurnBasedMatchOutcomeLost
279   Ветка EMPMatchOutcome::Tied
279     Возвращает GKTurnBasedMatchOutcomeTied
280   Ветка EMPMatchOutcome::TimeExpired
280     Возвращает GKTurnBasedMatchOutcomeTimeExpired
281   Ветка EMPMatchOutcome::First
281     Возвращает GKTurnBasedMatchOutcomeFirst
282   Ветка EMPMatchOutcome::Second
282     Возвращает GKTurnBasedMatchOutcomeSecond
283   Ветка EMPMatchOutcome::Third
283     Возвращает GKTurnBasedMatchOutcomeThird
284   Ветка EMPMatchOutcome::Fourth
284     Возвращает GKTurnBasedMatchOutcomeFourth
```

<a id="sym-537941"></a>

## FTurnBasedMatchIOS::GetMatchOutcomeFromGKTurnBasedMatchOutcome

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 288 · function

```
EMPMatchOutcome::Outcome FTurnBasedMatchIOS::GetMatchOutcomeFromGKTurnBasedMatchOutcome(GKTurnBasedMatchOutcome GKOutcome) const
```

AST · строки 288–304

```
290 Выбор ветви — switch (GKOutcome)
292   Ветка default
293   Ветка GKTurnBasedMatchOutcomeNone
293     Возвращает EMPMatchOutcome::None
294   Ветка GKTurnBasedMatchOutcomeQuit
294     Возвращает EMPMatchOutcome::Quit
295   Ветка GKTurnBasedMatchOutcomeWon
295     Возвращает EMPMatchOutcome::Won
296   Ветка GKTurnBasedMatchOutcomeLost
296     Возвращает EMPMatchOutcome::Lost
297   Ветка GKTurnBasedMatchOutcomeTied
297     Возвращает EMPMatchOutcome::Tied
298   Ветка GKTurnBasedMatchOutcomeTimeExpired
298     Возвращает EMPMatchOutcome::TimeExpired
299   Ветка GKTurnBasedMatchOutcomeFirst
299     Возвращает EMPMatchOutcome::First
300   Ветка GKTurnBasedMatchOutcomeSecond
300     Возвращает EMPMatchOutcome::Second
301   Ветка GKTurnBasedMatchOutcomeThird
301     Возвращает EMPMatchOutcome::Third
302   Ветка GKTurnBasedMatchOutcomeFourth
302     Возвращает EMPMatchOutcome::Fourth
```

<a id="sym-537942"></a>

## FTurnBasedMatchIOS::SetGKMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 306 · function

```
void FTurnBasedMatchIOS::SetGKMatch(GKTurnBasedMatch * GKMatch)
```

AST с фрагментами · строки 306–310

```
308 Фрагмент с неоднозначным синтаксисом — [Match release]
308 Операция — ;
309 Операция — Match
```

<a id="sym-537943"></a>

## FTurnBasedMatchIOS::EndMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 312 · function

```
void FTurnBasedMatchIOS::EndMatch(FEndMatchSignature EndMatchCallback,EMPMatchOutcome::Outcome LocalPlayerOutcome,EMPMatchOutcome::Outcome OtherPlayersOutcome)
```

AST с фрагментами · строки 312–341

```
314 Объявляет — FString MatchID = GetMatchID();
316 Цикл — for (int32 i = 0; i < Match.participants.count; ++i)
318   Объявляет — GKTurnBasedParticipant* participant = Match.participants[i];
319   Объявляет — GKTurnBasedMatchOutcome GKOutcome = participant.matchOutcome;
320   Если (GKOutcome == GKTurnBasedMatchOutcomeNone)
322     Если (GetLocalPlayerIndex() == i)
324       Записывает в participant.matchOutcome значение GetGKTurnBasedMatchOutcomeFromMatchOutcome(LocalPlayerOutcome)
326     Иначе
328       Записывает в participant.matchOutcome значение GetGKTurnBasedMatchOutcomeFromMatchOutcome(OtherPlayersOutcome)
334 Фрагмент с неоднозначным синтаксисом — [Match endMatchInTurnWithMatchData : Match.matchData completionHandler : ^ (NSError* error)
336 Если (EndMatchCallback.IsBound())
338   Вызывает EndMatchCallback.Execute(MatchID, error == nil)
340 Фрагмент с неоднозначным синтаксисом — ]
340 Операция — ;
```

<a id="sym-537944"></a>

## FOnlineTurnBasedIOS::FOnlineTurnBasedIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 343 · function

```
FOnlineTurnBasedIOS::FOnlineTurnBasedIOS()
```

AST с фрагментами · строки 343–353

```
344 Инициализирует — : IOnlineTurnBased() , FTurnBasedMatchmakerDelegate() , Matchmaker(*this) , MatchmakerDelegate(nullptr) , EventListener(nil) , EventDelegate(nullptr) , NumberOfMatchesBeingLoaded(0)
352 Операция — EventListener = [[FTurnBasedEventListenerIOS alloc] initWithOwner:*this];
```

<a id="sym-537945"></a>

## FOnlineTurnBasedIOS::~FOnlineTurnBasedIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 355 · function

```
FOnlineTurnBasedIOS::~FOnlineTurnBasedIOS()
```

AST с фрагментами · строки 355–358

```
357 Фрагмент с неоднозначным синтаксисом — [EventListener release]
357 Операция — ;
```

<a id="sym-537946"></a>

## FOnlineTurnBasedIOS::SetMatchmakerDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 360 · function

```
void FOnlineTurnBasedIOS::SetMatchmakerDelegate(FTurnBasedMatchmakerDelegatePtr Delegate)
```

Выполняет присваивание MatchmakerDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–363

```
362 Записывает в MatchmakerDelegate значение Delegate
```

<a id="sym-537947"></a>

## FOnlineTurnBasedIOS::ShowMatchmaker

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 365 · function

```
void FOnlineTurnBasedIOS::ShowMatchmaker(const FTurnBasedMatchRequest & MatchRequest)
```

Передаёт управление Matchmaker.ShowWithMatchRequest с аргументами MatchRequest. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает Matchmaker.ShowWithMatchRequest(MatchRequest)
```

<a id="sym-537948"></a>

## FOnlineTurnBasedIOS::SetEventDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 370 · function

```
void FOnlineTurnBasedIOS::SetEventDelegate(FTurnBasedEventDelegateWeakPtr Delegate)
```

AST с фрагментами · строки 370–382

```
372 Записывает в EventDelegate значение Delegate
373 Если (!EventListener && Delegate.IsValid())
375   Операция — EventListener = [[FTurnBasedEventListenerIOS alloc] initWithOwner:*this];
377 Иначе
377   Если (EventListener && !Delegate.IsValid())
379     Фрагмент с неоднозначным синтаксисом — [EventListener release]
379     Операция — ;
380     Записывает в EventListener значение nil
```

<a id="sym-537949"></a>

## FOnlineTurnBasedIOS::GetEventDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 384 · function

```
FTurnBasedEventDelegateWeakPtr FOnlineTurnBasedIOS::GetEventDelegate() const
```

AST · строки 384–387

```
386 Возвращает EventDelegate
```

<a id="sym-537950"></a>

## FOnlineTurnBasedIOS::LoadAllMatches

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 389 · function

```
void FOnlineTurnBasedIOS::LoadAllMatches(FLoadTurnBasedMatchesSignature MatchesLoadedCallback)
```

AST с фрагментами · строки 389–427

```
391 Если (NumberOfMatchesBeingLoaded > 0)
393   Вызывает UE_LOGF(LogTurnBasedInterfaceIOS, Warning, "Requesting load all matches whilst we are still loading matches")
394   Завершает вызов без значения
397 Фрагмент с неоднозначным синтаксисом — [GKTurnBasedMatch loadMatchesWithCompletionHandler : ^ (NSArray* matches, NSError* error) {
399 Вызывает MatchArray.Empty()
401 Записывает в NumberOfMatchesBeingLoaded значение matches.count
402 Фрагмент с неоднозначным синтаксисом — for (GKTurnBasedMatch* match in matches) { NSArray* playerIdentifierArray = FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch(match); GKLocalPlayer* GKLocalUser = [GKLocalPlayer localPlayer]; [GKLocalUser loadFriendsWithIdentifiers:(NSArray<NSString *> *)playerIdentifierArray completionHandler:^(NSArray<GKPlayer *> *players, NSError *nameLoadError) { if (!nameLoadError) { MatchArray.Add(MakeShareable(new FTurnBasedMatchIOS(match, players))); } --NumberOfMatchesBeingLoaded; if (NumberOfMatchesBeingLoaded == 0) { TArray<FString> MatchIDArray; for (TArray<FTurnBasedMatchRef>::TConstIterator It = MatchArray.CreateConstIterator(); It; ++It) { MatchIDArray.Add((*It)->GetMatchID()); } MatchesLoadedCallback.ExecuteIfBound(MatchIDArray, error == nil); } }]; } }];
```

<a id="sym-537951"></a>

## FOnlineTurnBasedIOS::LoadMatchWithID

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 429 · function

```
void FOnlineTurnBasedIOS::LoadMatchWithID(FString MatchID,FLoadTurnBasedMatchWithIDSignature MatchLoadedCallback)
```

AST с фрагментами · строки 429–464

```
431 Объявляет — NSString* IDString = [NSString stringWithUTF8String : TCHAR_TO_UTF8(*MatchID)];
432 Фрагмент с неоднозначным синтаксисом — [GKTurnBasedMatch loadMatchWithID : IDString withCompletionHandler : ^ (GKTurnBasedMatch* match, NSError* error)
435 Если (!error)
437   Объявляет — NSArray* playerIdentifierArray = FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch(match);
438   Объявляет — GKLocalPlayer* GKLocalUser = [GKLocalPlayer localPlayer]; [GKLocalUser loadFriendsWithIdentifiers:(NSArray<NSString *> *)playerIdentifierArray completionHandler:^(NSArray<GKPlayer *> *players, NSError *nameLoadError) { if (!nameLoadError) { FTurnBasedMatchPtr PreviousMatchPtr = GetMatchWithID(MatchID); if (PreviousMatchPtr.IsValid()) { MatchArray.Remove(PreviousMatchPtr.ToSharedRef()); } FTurnBasedMatchRef NewMatch = MakeShareable(new FTurnBasedMatchIOS(match, players)); MatchArray.Add(NewMatch); MatchLoadedCallback.ExecuteIfBound(NewMatch->GetMatchID(), true); } else { MatchLoadedCallback.ExecuteIfBound(TEXT(""), false); } }];
459 Иначе
461   Вызывает MatchLoadedCallback.ExecuteIfBound(TEXT(""), false)
463 Фрагмент с неоднозначным синтаксисом — ]
463 Операция — ;
```

<a id="sym-537952"></a>

## FOnlineTurnBasedIOS::GetMatchWithID

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 466 · function

```
FTurnBasedMatchPtr FOnlineTurnBasedIOS::GetMatchWithID(FString MatchID) const
```

AST · строки 466–477

```
468 Цикл — for (TArray<FTurnBasedMatchRef>::TConstIterator It = MatchArray.CreateConstIterator(); It; ++It)
470   Объявляет — FTurnBasedMatch& Match = (*It).Get();
471   Если (Match.GetMatchID().Compare(MatchID) == 0)
473     Возвращает *It
476 Возвращает nullptr
```

<a id="sym-537953"></a>

## FOnlineTurnBasedIOS::RemoveMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 479 · function

```
void FOnlineTurnBasedIOS::RemoveMatch(FTurnBasedMatchRef Match,FRemoveMatchSignature RemoveMatchCallback)
```

AST с фрагментами · строки 479–492

```
481 Объявляет — FTurnBasedMatchIOS& MatchIOS = static_cast<FTurnBasedMatchIOS&>(Match.Get());
483 Объявляет — FString MatchID = MatchIOS.GetMatchID();
484 Фрагмент с неоднозначным синтаксисом — [MatchIOS.GetGKMatch()
484 Операция — removeWithCompletionHandler:^ (NSError* error) { MatchArray.Remove(Match); if (RemoveMatchCallback.IsBound()) { RemoveMatchCallback.Execute(MatchID, error == nil); } }
491 Фрагмент с неоднозначным синтаксисом — ]
491 Операция — ;
```

<a id="sym-537954"></a>

## FOnlineTurnBasedIOS::OnMatchmakerCancelled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 494 · function

```
void FOnlineTurnBasedIOS::OnMatchmakerCancelled()
```

AST · строки 494–500

```
496 Если (MatchmakerDelegate.IsValid())
498   Вызывает MatchmakerDelegate.Pin()->OnMatchmakerCancelled()
```

<a id="sym-537955"></a>

## FOnlineTurnBasedIOS::OnMatchmakerFailed

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 502 · function

```
void FOnlineTurnBasedIOS::OnMatchmakerFailed()
```

AST · строки 502–508

```
504 Если (!MatchmakerDelegate.IsValid())
506   Вызывает MatchmakerDelegate.Pin()->OnMatchmakerFailed()
```

<a id="sym-537956"></a>

## FOnlineTurnBasedIOS::OnMatchFound

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 510 · function

```
void FOnlineTurnBasedIOS::OnMatchFound(FTurnBasedMatchRef Match)
```

Текст тела в диапазоне Ctags · строки 510–526

```
512 Строка реализации — MatchArray.Add(Match);
514 Условие в исходнике — if (MatchmakerDelegate.IsValid())
516 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
518 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
520 Строка реализации — MatchmakerDelegate.Pin()->OnMatchFound(Match);
521 Возвращает — return true;
522 Строка реализации — }];
524 Строка реализации — });
```

<a id="sym-537957"></a>

## FOnlineTurnBasedIOS::OnMatchEnded

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 528 · function

```
void FOnlineTurnBasedIOS::OnMatchEnded(FString MatchID)
```

Текст тела в диапазоне Ctags · строки 528–545

```
530 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
532 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
534 Условие в исходнике — if (TurnBasedMatchInterfaceObject)
536 Строка реализации — ITurnBasedMatchInterface::Execute_OnMatchEnded(TurnBasedMatchInterfaceObject, MatchID);
538 Условие в исходнике — if (EventDelegate.IsValid())
540 Строка реализации — EventDelegate.Pin()->OnMatchEnded(MatchID);
542 Возвращает — return true;
543 Строка реализации — }];
544 Строка реализации — });
```

<a id="sym-537958"></a>

## FOnlineTurnBasedIOS::OnMatchReceivedTurnEvent

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 547 · function

```
void FOnlineTurnBasedIOS::OnMatchReceivedTurnEvent(FString MatchID,bool BecameActive,void * Match)
```

Текст тела в диапазоне Ctags · строки 547–590

```
549 Строка реализации — GKTurnBasedMatch* IOSTurnBasedMatch = (GKTurnBasedMatch*)Match;
551 Строка реализации — NSArray* PlayerIdentifierArray = FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch(IOSTurnBasedMatch);
552 Строка реализации — GKLocalPlayer* GKLocalUser = [GKLocalPlayer localPlayer];
553 Строка реализации — [GKLocalUser loadFriendsWithIdentifiers:(NSArray<NSString *> *)PlayerIdentifierArray completionHandler:^(NSArray<GKPlayer *> *Players, NSError *NameLoadError)
555 Условие в исходнике — if (!NameLoadError)
557 Строка реализации — FTurnBasedMatchPtr PreviousMatchPtr = GetMatchWithID(MatchID);
558 Условие в исходнике — if (PreviousMatchPtr.IsValid())
560 Строка реализации — MatchArray.Remove(PreviousMatchPtr.ToSharedRef());
563 Строка реализации — FTurnBasedMatchRef NewMatch = MakeShareable(new FTurnBasedMatchIOS(IOSTurnBasedMatch, Players));
564 Строка реализации — MatchArray.Add(NewMatch);
565 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
567 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
569 Условие в исходнике — if (TurnBasedMatchInterfaceObject)
571 Строка реализации — TArray<uint8> MatchData;
572 Условие в исходнике — if (GetMatchWithID(MatchID)->GetMatchData(MatchData))
575 Строка реализации — FBitReader Reader(MatchData.GetData(), MATCH_DATA_SIZE);
576 Строка реализации — FRepLayout::CreateFromClass(TurnBasedMatchInterfaceObject->GetClass())->SerializeObjectReplicatedProperties(TurnBasedMatchInterfaceObject, Reader);
578 Строка реализации — ITurnBasedMatchInterface::Execute_OnMatchReceivedTurn(TurnBasedMatchInterfaceObject, MatchID, BecameActive);
580 Условие в исходнике — if (EventDelegate.IsValid())
582 Строка реализации — EventDelegate.Pin()->OnMatchReceivedTurnEvent(MatchID, BecameActive, Match);
584 Возвращает — return true;
585 Строка реализации — }];
587 Строка реализации — });
589 Строка реализации — }];
```

<a id="sym-537959"></a>

## FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 592 · function

```
NSArray * FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch(GKTurnBasedMatch * match)
```

AST с фрагментами · строки 592–609

```
594 Объявляет — NSMutableArray* result = [NSMutableArray array];
595 Фрагмент с неоднозначным синтаксисом — for (GKTurnBasedParticipant* participant in match.participants) { NSString* PlayerIDString = nil; if ([GKTurnBasedParticipant respondsToSelector:@selector(player)] == YES) { PlayerIDString = FOnlineSubsystemIOS::GetPlayerId(participant.player); } if (!PlayerIDString) { break; } [result addObject : PlayerIDString]; } return result;
```

<a id="sym-537960"></a>

## FOnlineTurnBasedIOS::RegisterTurnBasedMatchInterfaceObject

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.cpp, строка 611 · function

```
void FOnlineTurnBasedIOS::RegisterTurnBasedMatchInterfaceObject(UObject * Object)
```

AST · строки 611–617

```
613 Если (Object != nullptr && Object->GetClass()->ImplementsInterface(UTurnBasedMatchInterface::StaticClass()))
615   Записывает в TurnBasedMatchInterfaceObject значение Object
```

<a id="sym-537961"></a>

## FTurnBasedMatchIOS::FTurnBasedMatchIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 15 · prototype

```
FTurnBasedMatchIOS::FTurnBasedMatchIOS(GKTurnBasedMatch * _Match,NSArray * PlayerArray)
```

[Разбор связанной реализации](symbols-0538.md#sym-537921)

<a id="sym-537962"></a>

## FTurnBasedMatchIOS::~FTurnBasedMatchIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 16 · prototype

```
FTurnBasedMatchIOS::~FTurnBasedMatchIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537922)

<a id="sym-537963"></a>

## FTurnBasedMatchIOS::GetNumberOfPlayers

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 19 · prototype

```
int32 FTurnBasedMatchIOS::GetNumberOfPlayers() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537923)

Комментарий исходника

```
Returns the number of players currently participating in a match
```

<a id="sym-537964"></a>

## FTurnBasedMatchIOS::GetPlayerDisplayName

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 23 · prototype

```
bool FTurnBasedMatchIOS::GetPlayerDisplayName(int32 PlayerIndex,FString & Name) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537924)

Комментарий исходника

```
Takes the index of a player PlayerIndex, and sets the name of that player in Name.
Return true if the PlayerIndex is valid, false if not.
```

<a id="sym-537965"></a>

## FTurnBasedMatchIOS::ReloadMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 26 · prototype

```
void FTurnBasedMatchIOS::ReloadMatchData(FDownloadMatchDataSignature DownloadCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537925)

Комментарий исходника

```
Reloads the custom data for this match.
```

<a id="sym-537966"></a>

## FTurnBasedMatchIOS::HasMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 30 · prototype

```
bool FTurnBasedMatchIOS::HasMatchData() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537926)

Комментарий исходника

```
Accessors for the custom data of this match. Custom match data is application specific and can be anything,
up to 8k.
```

<a id="sym-537967"></a>

## FTurnBasedMatchIOS::GetMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 31 · prototype

```
bool FTurnBasedMatchIOS::GetMatchData(TArray<uint8> & OutMatchData) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537927)

<a id="sym-537968"></a>

## FTurnBasedMatchIOS::SetMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 32 · prototype

```
void FTurnBasedMatchIOS::SetMatchData(const TArray<uint8> & NewMatchData,FUploadMatchDataSignature UploadCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537928)

<a id="sym-537969"></a>

## FTurnBasedMatchIOS::GetMatchID

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 35 · prototype

```
FString FTurnBasedMatchIOS::GetMatchID() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537929)

Комментарий исходника

```
Returns the GUID of this match as an FString.
```

<a id="sym-537970"></a>

## FTurnBasedMatchIOS::GetLocalPlayerIndex

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 38 · prototype

```
int32 FTurnBasedMatchIOS::GetLocalPlayerIndex() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537930)

Комментарий исходника

```
Get the index of the local player in the participants array of this match.
```

<a id="sym-537971"></a>

## FTurnBasedMatchIOS::GetCurrentPlayerIndex

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 41 · prototype

```
int32 FTurnBasedMatchIOS::GetCurrentPlayerIndex() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537931)

Комментарий исходника

```
Get the index of the active player in the participants array of this match.
```

<a id="sym-537972"></a>

## FTurnBasedMatchIOS::GetMatchOutcomeForPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 44 · prototype

```
EMPMatchOutcome::Outcome FTurnBasedMatchIOS::GetMatchOutcomeForPlayer(int32 PlayerIndex) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537932)

Комментарий исходника

```
Gets the match outcome for a player (win/loss/quit/etc.)
```

<a id="sym-537973"></a>

## FTurnBasedMatchIOS::GetPlayerIndexForPlayer

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 47 · prototype

```
int32 FTurnBasedMatchIOS::GetPlayerIndexForPlayer(NSString * PlayerID) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537933)

Комментарий исходника

```
Gets the player index in the participants array of the player with PlayerID.
```

<a id="sym-537974"></a>

## FTurnBasedMatchIOS::IsGKTurnBasedMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 50 · prototype

```
bool FTurnBasedMatchIOS::IsGKTurnBasedMatch(GKTurnBasedMatch * Comparison) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537934)

Комментарий исходника

```
Returns true if the match stored in this FTurnBasedMatchIOS object is the same as Comparison.
```

<a id="sym-537975"></a>

## FTurnBasedMatchIOS::EndTurnWithMatchData

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 54 · prototype

```
void FTurnBasedMatchIOS::EndTurnWithMatchData(const TArray<uint8> & MatchData,int32 TurnTimeoutInSeconds,FUploadMatchDataSignature UploadCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537935)

Комментарий исходника

```
Ends the turn for the current player with updated MatchData. TurnTimeoutInSeconds is how long the next player has for their turn, and
UploadCallback will be called when the GameCenter call finishes.
```

<a id="sym-537976"></a>

## FTurnBasedMatchIOS::QuitMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 58 · prototype

```
void FTurnBasedMatchIOS::QuitMatch(EMPMatchOutcome::Outcome Outcome,int32 TurnTimeoutInSeconds,FQuitMatchSignature QuitMatchCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537936)

Комментарий исходника

```
Quits this match with the passed in Outcome. TurnTimeoutInSeconds is how long the next player will have (if the player is quitting early
and the match isn't over).
```

<a id="sym-537977"></a>

## FTurnBasedMatchIOS::GetGKMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 61 · function

```
GKTurnBasedMatch * FTurnBasedMatchIOS::GetGKMatch() const
```

AST · строки 61–61

```
61 Возвращает Match
```

<a id="sym-537978"></a>

## FTurnBasedMatchIOS::SetGKMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 62 · prototype

```
void FTurnBasedMatchIOS::SetGKMatch(GKTurnBasedMatch * GKMatch)
```

[Разбор связанной реализации](symbols-0538.md#sym-537942)

<a id="sym-537979"></a>

## FTurnBasedMatchIOS::EndMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 65 · prototype

```
void FTurnBasedMatchIOS::EndMatch(FEndMatchSignature QuitMatchCallback,EMPMatchOutcome::Outcome LocalPlayerOutcome,EMPMatchOutcome::Outcome OtherPlayersOutcome)
```

[Разбор связанной реализации](symbols-0538.md#sym-537943)

Комментарий исходника

```
Ends the match
```

<a id="sym-537980"></a>

## FTurnBasedMatchIOS::QuitMatchInTurn

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 70 · prototype

```
void FTurnBasedMatchIOS::QuitMatchInTurn(GKTurnBasedMatchOutcome Outcome,int32 TurnTimeoutInSeconds,FQuitMatchSignature QuitMatchCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537937)

Комментарий исходника

```
Helper functions for QuitMatch, depending on whether it is the current player's turn or not.
```

<a id="sym-537981"></a>

## FTurnBasedMatchIOS::QuitMatchOutOfTurn

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 71 · prototype

```
void FTurnBasedMatchIOS::QuitMatchOutOfTurn(GKTurnBasedMatchOutcome Outcome,FQuitMatchSignature QuitMatchCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537938)

<a id="sym-537982"></a>

## FTurnBasedMatchIOS::GetNextParticipantArray

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 74 · prototype

```
NSArray * FTurnBasedMatchIOS::GetNextParticipantArray(bool IncludeLocalPlayer) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537939)

Комментарий исходника

```
Gets a list of players, if IncludeLocalPlayer is true, this player will be in the array
```

<a id="sym-537983"></a>

## FTurnBasedMatchIOS::GetGKTurnBasedMatchOutcomeFromMatchOutcome

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 77 · prototype

```
GKTurnBasedMatchOutcome FTurnBasedMatchIOS::GetGKTurnBasedMatchOutcomeFromMatchOutcome(EMPMatchOutcome::Outcome Outcome) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537940)

Комментарий исходника

```
Conversion functions between EMPMatchOutcome::Outcome and GKTurnBasedMatchOutcome enums.
```

<a id="sym-537984"></a>

## FTurnBasedMatchIOS::GetMatchOutcomeFromGKTurnBasedMatchOutcome

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 78 · prototype

```
EMPMatchOutcome::Outcome FTurnBasedMatchIOS::GetMatchOutcomeFromGKTurnBasedMatchOutcome(GKTurnBasedMatchOutcome GKOutcome) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537941)

<a id="sym-537985"></a>

## FOnlineTurnBasedIOS::FOnlineTurnBasedIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 93 · prototype

```
FOnlineTurnBasedIOS::FOnlineTurnBasedIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537944)

<a id="sym-537986"></a>

## FOnlineTurnBasedIOS::~FOnlineTurnBasedIOS

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 94 · prototype

```
FOnlineTurnBasedIOS::~FOnlineTurnBasedIOS()
```

[Разбор связанной реализации](symbols-0538.md#sym-537945)

<a id="sym-537987"></a>

## FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 96 · prototype

```
NSArray * FOnlineTurnBasedIOS::GetPlayerIdentifierArrayForMatch(GKTurnBasedMatch * match)
```

[Разбор связанной реализации](symbols-0538.md#sym-537959)

<a id="sym-537988"></a>

## FOnlineTurnBasedIOS::SetMatchmakerDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 99 · prototype

```
void FOnlineTurnBasedIOS::SetMatchmakerDelegate(FTurnBasedMatchmakerDelegatePtr Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537946)

Комментарий исходника

```
IOnlineTurnBased
```

<a id="sym-537989"></a>

## FOnlineTurnBasedIOS::ShowMatchmaker

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 100 · prototype

```
void FOnlineTurnBasedIOS::ShowMatchmaker(const FTurnBasedMatchRequest & MatchRequest)
```

[Разбор связанной реализации](symbols-0538.md#sym-537947)

<a id="sym-537990"></a>

## FOnlineTurnBasedIOS::SetEventDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 102 · prototype

```
void FOnlineTurnBasedIOS::SetEventDelegate(FTurnBasedEventDelegateWeakPtr Delegate)
```

[Разбор связанной реализации](symbols-0538.md#sym-537948)

<a id="sym-537991"></a>

## FOnlineTurnBasedIOS::GetEventDelegate

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 103 · prototype

```
FTurnBasedEventDelegateWeakPtr FOnlineTurnBasedIOS::GetEventDelegate() const
```

[Разбор связанной реализации](symbols-0538.md#sym-537949)

<a id="sym-537992"></a>

## FOnlineTurnBasedIOS::LoadAllMatches

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 105 · prototype

```
void FOnlineTurnBasedIOS::LoadAllMatches(FLoadTurnBasedMatchesSignature MatchesLoadedCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537950)

<a id="sym-537993"></a>

## FOnlineTurnBasedIOS::LoadMatchWithID

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 106 · prototype

```
void FOnlineTurnBasedIOS::LoadMatchWithID(FString MatchID,FLoadTurnBasedMatchWithIDSignature MatchesLoadedCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537951)

<a id="sym-537994"></a>

## FOnlineTurnBasedIOS::GetMatchWithID

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 108 · prototype

```
FTurnBasedMatchPtr FOnlineTurnBasedIOS::GetMatchWithID(FString MatchID) const
```

[Разбор связанной реализации](symbols-0538.md#sym-537952)

<a id="sym-537995"></a>

## FOnlineTurnBasedIOS::RemoveMatch

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 110 · prototype

```
void FOnlineTurnBasedIOS::RemoveMatch(FTurnBasedMatchRef Match,FRemoveMatchSignature RemoveMatchCallback)
```

[Разбор связанной реализации](symbols-0538.md#sym-537953)

<a id="sym-537996"></a>

## FOnlineTurnBasedIOS::OnMatchmakerCancelled

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 113 · prototype

```
void FOnlineTurnBasedIOS::OnMatchmakerCancelled()
```

[Разбор связанной реализации](symbols-0538.md#sym-537954)

Комментарий исходника

```
FTurnBasedMatchmakerDelegate
```

<a id="sym-537997"></a>

## FOnlineTurnBasedIOS::OnMatchmakerFailed

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 114 · prototype

```
void FOnlineTurnBasedIOS::OnMatchmakerFailed()
```

[Разбор связанной реализации](symbols-0538.md#sym-537955)

<a id="sym-537998"></a>

## FOnlineTurnBasedIOS::OnMatchFound

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 115 · prototype

```
void FOnlineTurnBasedIOS::OnMatchFound(FTurnBasedMatchRef Match)
```

[Разбор связанной реализации](symbols-0538.md#sym-537956)

<a id="sym-537999"></a>

## FOnlineTurnBasedIOS::OnMatchEnded

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 118 · prototype

```
void FOnlineTurnBasedIOS::OnMatchEnded(FString MatchID)
```

[Разбор связанной реализации](symbols-0538.md#sym-537957)

Комментарий исходника

```
FTurnBasedEventDelegate
```

<a id="sym-538000"></a>

## FOnlineTurnBasedIOS::OnMatchReceivedTurnEvent

Plugins/Online/IOS/OnlineSubsystemIOS/Source/Private/OnlineTurnBasedInterfaceIOS.h, строка 119 · prototype

```
void FOnlineTurnBasedIOS::OnMatchReceivedTurnEvent(FString MatchID,bool BecameActive,void * Match)
```

[Разбор связанной реализации](symbols-0538.md#sym-537958)

