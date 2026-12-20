# Записи 1497001–1498000

[По модулям](README.md) · [Предыдущий том](symbols-1497.md) · [Следующий том](symbols-1499.md)

<a id="sym-1497001"></a>

## IBackgroundHttpManager::CleanUpDataAfterCompletingRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 88 · prototype

```
void IBackgroundHttpManager::CleanUpDataAfterCompletingRequest(const FBackgroundHttpRequestPtr Request)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497002"></a>

## IBackgroundHttpManager::SetCellularPreference

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 93 · prototype

```
void IBackgroundHttpManager::SetCellularPreference(int32 Value)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497003"></a>

## IBackgroundHttpManager::SetLimitedDataPreference

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 98 · prototype

```
void IBackgroundHttpManager::SetLimitedDataPreference(int32 Value)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497004"></a>

## IBackgroundHttpManager::GetActiveDownloadRequestIDs

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 105 · function

```
void IBackgroundHttpManager::GetActiveDownloadRequestIDs(TSet<FString> & OutActiveIDs) const
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1497005"></a>

## IBackgroundHttpManager::AssociateWithAnyExistingRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpManager.h, строка 117 · prototype

```
bool IBackgroundHttpManager::AssociateWithAnyExistingRequest(const FBackgroundHttpRequestPtr Request)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497006"></a>

## IBackgroundHttpModularFeature::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpModularFeature.h, строка 26 · prototype

```
void IBackgroundHttpModularFeature::Initialize()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497007"></a>

## IBackgroundHttpModularFeature::Shutdown

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpModularFeature.h, строка 27 · prototype

```
void IBackgroundHttpModularFeature::Shutdown()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497008"></a>

## IBackgroundHttpModularFeature::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpModularFeature.h, строка 28 · prototype

```
FBackgroundHttpManagerPtr IBackgroundHttpModularFeature::CreatePlatformBackgroundHttpManager()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497009"></a>

## IBackgroundHttpModularFeature::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpModularFeature.h, строка 29 · prototype

```
FBackgroundHttpRequestPtr IBackgroundHttpModularFeature::ConstructBackgroundRequest()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497010"></a>

## IBackgroundHttpModularFeature::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpModularFeature.h, строка 30 · prototype

```
FBackgroundHttpResponsePtr IBackgroundHttpModularFeature::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497011"></a>

## IBackgroundHttpModularFeature::GetDebugModuleName

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpModularFeature.h, строка 33 · prototype

```
FString IBackgroundHttpModularFeature::GetDebugModuleName() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497012"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 26 · prototype

```
DECLARE_DELEGATE_TwoParams(FBackgroundHttpRequestCompleteDelegate,FBackgroundHttpRequestPtr,bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FBackgroundHttpRequestCompleteDelegate,FBackgroundHttpRequestPtr,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1497013"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 35 · prototype

```
DECLARE_DELEGATE_ThreeParams(FBackgroundHttpProgressUpdateDelegate,FBackgroundHttpRequestPtr,int32,int32)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FBackgroundHttpProgressUpdateDelegate,FBackgroundHttpRequestPtr,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1497014"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 43 · prototype

```
DECLARE_DELEGATE_ThreeParams(FBackgroundHttpRequestMetricsDelegate,FBackgroundHttpRequestPtr,int32,float)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FBackgroundHttpRequestMetricsDelegate,FBackgroundHttpRequestPtr,int32,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1497015"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 50 · prototype

```
DECLARE_DELEGATE_TwoParams(FBackgroundHttpRequestMetricsExtendedDelegate,FBackgroundHttpRequestPtr,FBackgroundHttpRequestMetricsExtended)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FBackgroundHttpRequestMetricsExtendedDelegate,FBackgroundHttpRequestPtr,FBackgroundHttpRequestMetricsExtended). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1497016"></a>

## LexToString

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 64 · function

```
const TCHAR * LexToString(EBackgroundHTTPPriority InType)
```

AST · строки 64–81

```
66 Выбор ветви — switch (InType)
68   Ветка EBackgroundHTTPPriority::High
69     Возвращает TEXT("High")
70   Ветка EBackgroundHTTPPriority::Normal
71     Возвращает TEXT("Normal")
72   Ветка EBackgroundHTTPPriority::Low
73     Возвращает TEXT("Low")
74   Ветка EBackgroundHTTPPriority::Num
75     Возвращает TEXT("INVALID(Num)")
77   Ветка default
78     Выходит из ближайшего цикла или switch — break;
80 Возвращает TEXT("<Unknown EBackgroundHTTPPriority>")
```

<a id="sym-1497017"></a>

## LexTryParseString

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 83 · function

```
bool LexTryParseString(EBackgroundHTTPPriority & OutMode,const TCHAR * InBuffer)
```

AST · строки 83–101

```
85 Если (FCString::Stricmp(InBuffer, TEXT("High")) == 0)
87   Записывает в OutMode значение EBackgroundHTTPPriority::High
88   Возвращает true
90 Если (FCString::Stricmp(InBuffer, TEXT("Normal")) == 0)
92   Записывает в OutMode значение EBackgroundHTTPPriority::Normal
93   Возвращает true
95 Если (FCString::Stricmp(InBuffer, TEXT("Low")) == 0)
97   Записывает в OutMode значение EBackgroundHTTPPriority::Low
98   Возвращает true
100 Возвращает false
```

<a id="sym-1497018"></a>

## IBackgroundHttpRequest::SetURLAsList

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 118 · prototype

```
void IBackgroundHttpRequest::SetURLAsList(const TArray<FString> & URLs,int NumRetriesToAttempt)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497019"></a>

## IBackgroundHttpRequest::GetURLList

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 126 · prototype

```
const TArray<FString> & IBackgroundHttpRequest::GetURLList() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497020"></a>

## IBackgroundHttpRequest::SetExpectedResultSize

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 136 · function

```
void IBackgroundHttpRequest::SetExpectedResultSize(const uint64 ExpectedSize)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1497021"></a>

## IBackgroundHttpRequest::GetExpectedResultSize

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 144 · function

```
uint64 IBackgroundHttpRequest::GetExpectedResultSize() const
```

AST · строки 144–144

```
144 Возвращает 0
```

<a id="sym-1497022"></a>

## IBackgroundHttpRequest::SetCompleteNotification

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 156 · prototype

```
void IBackgroundHttpRequest::SetCompleteNotification(FBackgroundHttpNotificationObjectPtr DownloadCompleteNotificationObject)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497023"></a>

## IBackgroundHttpRequest::CompleteWithExistingResponseData

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 163 · prototype

```
void IBackgroundHttpRequest::CompleteWithExistingResponseData(FBackgroundHttpResponsePtr BackgroundResponse)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497024"></a>

## IBackgroundHttpRequest::OnProcessRequestComplete

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 168 · prototype

```
FBackgroundHttpRequestCompleteDelegate & IBackgroundHttpRequest::OnProcessRequestComplete()
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497025"></a>

## IBackgroundHttpRequest::OnProgressUpdated

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 173 · prototype

```
FBackgroundHttpProgressUpdateDelegate & IBackgroundHttpRequest::OnProgressUpdated()
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497026"></a>

## IBackgroundHttpRequest::OnRequestMetrics

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 179 · prototype

```
FBackgroundHttpRequestMetricsDelegate & IBackgroundHttpRequest::OnRequestMetrics()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497027"></a>

## IBackgroundHttpRequest::OnRequestMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 184 · prototype

```
FBackgroundHttpRequestMetricsExtendedDelegate & IBackgroundHttpRequest::OnRequestMetricsExtended()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497028"></a>

## IBackgroundHttpRequest::SetMetrics

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 191 · function

```
void IBackgroundHttpRequest::SetMetrics(const int32 TotalBytesDownloaded,const float DownloadDuration)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1497029"></a>

## IBackgroundHttpRequest::SetMetricsExtended

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 196 · function

```
void IBackgroundHttpRequest::SetMetricsExtended(const FBackgroundHttpRequestMetricsExtended ExtendedMetrics)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1497030"></a>

## IBackgroundHttpRequest::ProcessRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 206 · prototype

```
bool IBackgroundHttpRequest::ProcessRequest()
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497031"></a>

## IBackgroundHttpRequest::HandleDelayedProcess

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 216 · prototype

```
bool IBackgroundHttpRequest::HandleDelayedProcess()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497032"></a>

## IBackgroundHttpRequest::CancelRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 221 · prototype

```
void IBackgroundHttpRequest::CancelRequest()
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497033"></a>

## IBackgroundHttpRequest::RequeueRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 227 · function

```
void IBackgroundHttpRequest::RequeueRequest()
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1497034"></a>

## IBackgroundHttpRequest::PauseRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 232 · prototype

```
void IBackgroundHttpRequest::PauseRequest()
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497035"></a>

## IBackgroundHttpRequest::ResumeRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 237 · prototype

```
void IBackgroundHttpRequest::ResumeRequest()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497036"></a>

## IBackgroundHttpRequest::GetResponse

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 244 · prototype

```
const FBackgroundHttpResponsePtr IBackgroundHttpRequest::GetResponse() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497037"></a>

## IBackgroundHttpRequest::GetRequestID

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 251 · prototype

```
const FString & IBackgroundHttpRequest::GetRequestID() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497038"></a>

## IBackgroundHttpRequest::SetRequestID

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 259 · prototype

```
void IBackgroundHttpRequest::SetRequestID(const FString & NewRequestID)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497039"></a>

## IBackgroundHttpRequest::GetRequestPriority

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 266 · prototype

```
EBackgroundHTTPPriority IBackgroundHttpRequest::GetRequestPriority() const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497040"></a>

## IBackgroundHttpRequest::SetRequestPriority

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 273 · prototype

```
void IBackgroundHttpRequest::SetRequestPriority(EBackgroundHTTPPriority NewPriority)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497041"></a>

## IBackgroundHttpRequest::~IBackgroundHttpRequest

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 278 · prototype

```
IBackgroundHttpRequest::~IBackgroundHttpRequest()
```

Явное объявление · строки 278–278

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1497042"></a>

## IBackgroundHttpRequest::HasSeenOutOfDiskSpaceError

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 283 · function

```
bool IBackgroundHttpRequest::HasSeenOutOfDiskSpaceError() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 283–283

```
283 Возвращает false
```

<a id="sym-1497043"></a>

## IBackgroundHttpRequest::GetDebugText

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpRequest.h, строка 289 · function

```
void IBackgroundHttpRequest::GetDebugText(TArray<FString> & Output)
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-1497044"></a>

## IBackgroundHttpResponse::GetResponseCode

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpResponse.h, строка 19 · prototype

```
int32 IBackgroundHttpResponse::GetResponseCode() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497045"></a>

## IBackgroundHttpResponse::GetTempContentFilePath

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpResponse.h, строка 27 · prototype

```
const FString & IBackgroundHttpResponse::GetTempContentFilePath() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497046"></a>

## IBackgroundHttpResponse::~IBackgroundHttpResponse

Source/Runtime/Online/BackgroundHTTP/Public/Interfaces/IBackgroundHttpResponse.h, строка 32 · prototype

```
IBackgroundHttpResponse::~IBackgroundHttpResponse()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1497047"></a>

## FModularFeaturePlatformBackgroundHttp::Initialize

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 26 · prototype

```
void FModularFeaturePlatformBackgroundHttp::Initialize()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496852)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1497048"></a>

## FModularFeaturePlatformBackgroundHttp::Shutdown

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 31 · prototype

```
void FModularFeaturePlatformBackgroundHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496853)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1497049"></a>

## FModularFeaturePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 37 · prototype

```
FBackgroundHttpManagerPtr FModularFeaturePlatformBackgroundHttp::CreatePlatformBackgroundHttpManager()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496854)

Комментарий исходника

```
Creates a platform-specific Background HTTP manager.
Un-implemented platforms should create a FGenericPlatformBackgroundHttpManager
```

<a id="sym-1497050"></a>

## FModularFeaturePlatformBackgroundHttp::ConstructBackgroundRequest

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 45 · prototype

```
FBackgroundHttpRequestPtr FModularFeaturePlatformBackgroundHttp::ConstructBackgroundRequest()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496855)

Комментарий исходника

```
Creates a new Background Http request instance for the current platform
that will continue to download when the application is in the background

@return request object
```

<a id="sym-1497051"></a>

## FModularFeaturePlatformBackgroundHttp::ConstructBackgroundResponse

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 53 · prototype

```
FBackgroundHttpResponsePtr FModularFeaturePlatformBackgroundHttp::ConstructBackgroundResponse(int32 ResponseCode,const FString & TempFilePath)
```

[Разбор связанной реализации](symbols-1497.md#sym-1496856)

Комментарий исходника

```
Creates a new Background Http Response instance for the current platform
This normally is called by the request and associated with itself.

@return response object
```

<a id="sym-1497052"></a>

## FModularFeaturePlatformBackgroundHttp::GetModularFeatureName

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 56 · prototype

```
FName FModularFeaturePlatformBackgroundHttp::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496857)

<a id="sym-1497053"></a>

## FModularFeaturePlatformBackgroundHttp::CacheModularFeature

Source/Runtime/Online/BackgroundHTTP/Public/PlatformWithModularFeature/ModularFeaturePlatformBackgroundHttp.h, строка 59 · prototype

```
void FModularFeaturePlatformBackgroundHttp::CacheModularFeature()
```

[Разбор связанной реализации](symbols-1497.md#sym-1496858)

<a id="sym-1497054"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogBackgroundHttpFileHash)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497055"></a>

## FURLTempFileMapping::ToString

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 18 · function

```
FString FURLTempFileMapping::ToString() const
```

AST · строки 18–22

```
21 Возвращает FString::Printf(TEXT("-URL=%s -TempFilename=%s"), *URL, *TempFilename)
```

<a id="sym-1497056"></a>

## FURLTempFileMapping::InitFromString

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 24 · function

```
bool FURLTempFileMapping::InitFromString(const FString & StringIn)
```

AST · строки 24–42

```
26 Объявляет — FURLTempFileMapping ReturnedMapping;
28 Объявляет — FString URLIn;
29 Объявляет — FString TempFilenameIn;
31 Объявляет — const bool bDidSuccessfullyParse = FParse::Value(*StringIn, TEXT("-URL="), URLIn) && FParse::Value(*StringIn, TEXT("-TempFilename="), TempFilenameIn);
35 Если (bDidSuccessfullyParse)
37   Записывает в URL значение URLIn
38   Записывает в TempFilename значение TempFilenameIn
41 Возвращает bDidSuccessfullyParse
```

<a id="sym-1497057"></a>

## FBackgroundHttpFileHashHelper::LoadData

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 44 · function

```
void FBackgroundHttpFileHashHelper::LoadData()
```

AST · строки 44–60

```
46 Объявляет — FWriteScopeLock _(URLFileMappingsLock);
49 Если (!bHasLoadedURLData)
51   Объявляет — FString FileContents;
52   Объявляет — const bool bLoadedFile = FFileHelper::LoadFileToString(FileContents, *GetURLMappingFilePathNoLock());
53   Если (bLoadedFile)
55     Вызывает InitFromStringNoLock(FileContents)
59 Записывает в bHasLoadedURLData значение true
```

<a id="sym-1497058"></a>

## FBackgroundHttpFileHashHelper::SaveData

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 62 · function

```
void FBackgroundHttpFileHashHelper::SaveData()
```

AST · строки 62–76

```
64 Объявляет — FWriteScopeLock _(URLFileMappingsLock);
66 Если (!bIsDirty.exchange(false))
68   Завершает вызов без значения
72 Если (ensureAlwaysMsgf(bHasLoadedURLData, TEXT("Attempt to Save URL Mapping Data before calling LoadData! Skipping as otherwise we would overwrite our persistent data!")))
74   Вызывает FFileHelper::SaveStringToFile(ToStringNoLock(), *GetURLMappingFilePathNoLock())
```

<a id="sym-1497059"></a>

## FBackgroundHttpFileHashHelper::GetTemporaryRootPath

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 78 · function

```
const FString & FBackgroundHttpFileHashHelper::GetTemporaryRootPath()
```

Границы Ctags · строки 78–82

```
80 Объявляет — static FString BackgroundHttpDir = FPaths::Combine(FPlatformMisc::GamePersistentDownloadDir(), TEXT("BackgroundHttp"));
81 Возвращает BackgroundHttpDir
```

<a id="sym-1497060"></a>

## FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 84 · function

```
const FString & FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath()
```

Границы Ctags · строки 84–92

```
86 Ветка препроцессора — #if PLATFORM_ANDROID || PLATFORM_IOS
87   Объявляет — static FString DownloadDir = FPaths::Combine(GetTemporaryRootPath(), BuildSettings::GetBranchName());
88   Возвращает DownloadDir
89   Ветка препроцессора — #else
90     Возвращает GetTemporaryRootPath()
```

<a id="sym-1497061"></a>

## FBackgroundHttpFileHashHelper::GetTempFileExtension

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 94 · function

```
const FString & FBackgroundHttpFileHashHelper::GetTempFileExtension()
```

Границы Ctags · строки 94–98

```
96 Объявляет — static FString TempExtension = ".tmp";
97 Возвращает TempExtension
```

<a id="sym-1497062"></a>

## FBackgroundHttpFileHashHelper::GetURLMappingFilePathNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 100 · function

```
const FString & FBackgroundHttpFileHashHelper::GetURLMappingFilePathNoLock()
```

Границы Ctags · строки 100–104

```
102 Объявляет — static FString URLMappingFilePath = FPaths::Combine(GetTemporaryRootPath(), TEXT("URLMap"), TEXT("TempFileURLMappings.urlmap"));
103 Возвращает URLMappingFilePath
```

<a id="sym-1497063"></a>

## FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 106 · function

```
FString FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(const FString & TempFilename)
```

AST · строки 106–111

```
109 Объявляет — FString FullFileName = FPaths::SetExtension(FPaths::GetCleanFilename(TempFilename), GetTempFileExtension());
110 Возвращает FPaths::Combine(GetTemporaryDownloadPath(), FullFileName)
```

<a id="sym-1497064"></a>

## FBackgroundHttpFileHashHelper::ToString

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 113 · function

```
FString FBackgroundHttpFileHashHelper::ToString() const
```

AST · строки 113–117

```
115 Объявляет — FReadScopeLock _(URLFileMappingsLock);
116 Возвращает ToStringNoLock()
```

<a id="sym-1497065"></a>

## FBackgroundHttpFileHashHelper::ToStringNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 119 · function

```
FString FBackgroundHttpFileHashHelper::ToStringNoLock() const
```

AST · строки 119–133

```
121 Объявляет — FString ReturnedString;
122 Перебор — for(const TPair<FString, FURLTempFileMapping>& URLMapPair : URLFileMappings)
124   Объявляет — const FURLTempFileMapping& URLMapping = URLMapPair.Value;
125   Вызывает ReturnedString.Append(URLMapping.ToString())
129   Вызывает ReturnedString.Append(TEXT("\r\n"))
132 Возвращает MoveTemp(ReturnedString)
```

<a id="sym-1497066"></a>

## FBackgroundHttpFileHashHelper::InitFromString

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 135 · function

```
bool FBackgroundHttpFileHashHelper::InitFromString(const FString & StringIn)
```

AST · строки 135–139

```
137 Объявляет — FWriteScopeLock _(URLFileMappingsLock);
138 Возвращает InitFromStringNoLock(StringIn)
```

<a id="sym-1497067"></a>

## FBackgroundHttpFileHashHelper::InitFromStringNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 141 · function

```
bool FBackgroundHttpFileHashHelper::InitFromStringNoLock(const FString & StringIn)
```

AST · строки 141–181

```
144 Объявляет — FString CurrentLine;
145 Объявляет — FString RestOfString = StringIn;
147 Объявляет — bool bInitSuccess = true;
150 Объявляет — bool bStillHasMoreToParse = !RestOfString.IsEmpty();
151 Цикл с условием — while (bStillHasMoreToParse)
154   Вызывает RestOfString.Split("\r\n", &CurrentLine, &RestOfString)
157   Если (!CurrentLine.IsEmpty())
159     Объявляет — FURLTempFileMapping NewMapping;
160     Объявляет — const bool bParsedSuccessfully = NewMapping.InitFromString(CurrentLine);
162     Если (ensureAlwaysMsgf(bParsedSuccessfully, TEXT("Invalid data found in supplied string! Invalid Line: %s"), *CurrentLine))
165       Объявляет — FString HashForMap = NewMapping.TempFilename;
168       Вызывает URLFileMappings.Add(HashForMap, MoveTemp(NewMapping))
170     Иначе
172       Записывает в bInitSuccess значение false
176   Записывает в bStillHasMoreToParse значение !RestOfString.IsEmpty()
179 Записывает в bIsDirty значение true
180 Возвращает bInitSuccess
```

<a id="sym-1497068"></a>

## FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 183 · function

```
bool FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL(const FString & URL,const FString & RequestID,FString & OutTempFilename) const
```

AST · строки 183–195

```
185 Объявляет — FReadScopeLock _(URLFileMappingsLock);
187 Объявляет — const FURLTempFileMapping* FoundMapping = FindMappingForURLNoLock(URL, RequestID);
188 Если (nullptr != FoundMapping)
190   Записывает в OutTempFilename значение FoundMapping->TempFilename
191   Возвращает true
194 Возвращает false
```

<a id="sym-1497069"></a>

## FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 197 · function

```
const FString * FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL(const FString & URL) const
```

AST · строки 197–208

```
199 Объявляет — FReadScopeLock _(URLFileMappingsLock);
201 Объявляет — const FURLTempFileMapping* FoundMapping = FindMappingForURLNoLock(URL, {});
202 Если (nullptr != FoundMapping)
204   Возвращает &FoundMapping->TempFilename
207 Возвращает nullptr
```

<a id="sym-1497070"></a>

## FBackgroundHttpFileHashHelper::FindOrAddTempFilenameMappingForURL

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 210 · function

```
const FString & FBackgroundHttpFileHashHelper::FindOrAddTempFilenameMappingForURL(const FString & URL,const FString & RequestID)
```

Границы Ctags · строки 210–228

```
212 Объявляет — FWriteScopeLock _(URLFileMappingsLock);
214 Объявляет — const FURLTempFileMapping* FoundMapping = FindMappingForURLNoLock(URL, RequestID);
215 Если (nullptr != FoundMapping)
217   Возвращает (FoundMapping->TempFilename)
221 Объявляет — FString Hash = FindValidFilenameHashForURLNoLock(URL, RequestID);
222 Объявляет — FURLTempFileMapping& NewMapping = URLFileMappings.FindOrAdd(Hash);
223 Записывает в NewMapping.URL значение URL
224 Записывает в NewMapping.TempFilename значение Hash
226 Записывает в bIsDirty значение true
227 Возвращает NewMapping.TempFilename
```

<a id="sym-1497071"></a>

## FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 230 · function

```
bool FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename(const FString & TempFilename,FString & OutMappedURL) const
```

AST · строки 230–247

```
233 Объявляет — FString BaseFilename = FPaths::GetBaseFilename(TempFilename);
235 Объявляет — FReadScopeLock _(URLFileMappingsLock);
237 Объявляет — const FURLTempFileMapping* FoundMapping = URLFileMappings.Find(BaseFilename);
238 Если (nullptr != FoundMapping)
240   Записывает в OutMappedURL значение FoundMapping->URL
241   Возвращает true
243 Иначе
245   Возвращает false
```

<a id="sym-1497072"></a>

## FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 249 · function

```
const FString * FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename(const FString & TempFilename) const
```

AST · строки 249–258

```
252 Объявляет — FString BaseFilename = FPaths::GetBaseFilename(TempFilename);
254 Объявляет — FReadScopeLock _(URLFileMappingsLock);
256 Объявляет — const FURLTempFileMapping* FoundMapping = URLFileMappings.Find(BaseFilename);
257 Возвращает (nullptr != FoundMapping) ? &(FoundMapping->URL) : nullptr
```

<a id="sym-1497073"></a>

## FBackgroundHttpFileHashHelper::FindMappingForURLNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 260 · function

```
const FURLTempFileMapping * FBackgroundHttpFileHashHelper::FindMappingForURLNoLock(const FString & URL,const FString & RequestID) const
```

AST · строки 260–276

```
262 Объявляет — FString Hash = FindValidFilenameHashForURLNoLock(URL, RequestID);
263 Объявляет — const FURLTempFileMapping* FoundMapping = URLFileMappings.Find(Hash);
266 Если (nullptr != FoundMapping)
269   Если (ensureAlwaysMsgf(URL.Equals(FoundMapping->URL, ESearchCase::IgnoreCase), TEXT("Unexpected result from FindValidFilenameHashForURL! Did not match the existing URL! Found:%s , Expected:%s!"), *URL, *(FoundMapping->URL)))
271     Возвращает FoundMapping
275 Возвращает nullptr
```

<a id="sym-1497074"></a>

## FBackgroundHttpFileHashHelper::FindValidFilenameHashForURLNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 278 · function

```
FString FBackgroundHttpFileHashHelper::FindValidFilenameHashForURLNoLock(const FString & URL,const FString & RequestID) const
```

AST · строки 278–335

```
280 Объявляет — FString HashToReturn;
284 Объявляет — const uint32 MaxCollisionsToTry = 200;
285 Объявляет — uint32 CollisionCount = 0;
289 Цикл с условием — while (CollisionCount < MaxCollisionsToTry)
291   Объявляет — const FString Hash = GenerateHashedFilenameForURLNoLock(URL, RequestID, CollisionCount);
292   Объявляет — const FURLTempFileMapping* FoundMapping = URLFileMappings.Find(Hash);
293   Объявляет — const bool bFoundValidMapping = (nullptr != FoundMapping);
296   Если (bFoundValidMapping)
299     Если (FoundMapping->URL.Equals(URL, ESearchCase::IgnoreCase))
301       Вызывает UE_LOGF(LogBackgroundHttpFileHash, VeryVerbose, "Found valid existing URL Temp File Mapping for %ls and %ls at %ls", *URL, *RequestID, *Hash)
303       Записывает в HashToReturn значение Hash
304       Выходит из ближайшего цикла или switch — break;
307     Иначе
309       Вызывает UE_LOGF(LogBackgroundHttpFileHash, Log, "Collision for URL Mapping for %ls and %ls with %ls with hash %ls", *URL, *RequestID, *(FoundMapping->URL), *Hash)
313   Иначе
315     Вызывает UE_LOGF(LogBackgroundHttpFileHash, Verbose, "Found valid unused URL Temp File Mapping for %ls and %ls at %ls", *URL, *RequestID, *Hash)
316     Записывает в HashToReturn значение Hash
319     Выходит из ближайшего цикла или switch — break;
322   Операция — ++CollisionCount
326 Если (HashToReturn.IsEmpty())
328   Объявляет — const FString TempFilename = FPaths::MakeValidFileName(URL + RequestID);
329   Вызывает UE_LOGF(LogBackgroundHttpFileHash, Error, "Unable to find valid temp filename after max collisions for %ls and %ls! Falling back to using sanitized URL %ls. This shouldn't ever be required!", *URL, *RequestID, *TempFilename)
331   Записывает в HashToReturn значение TempFilename
334 Возвращает MoveTemp(HashToReturn)
```

<a id="sym-1497075"></a>

## FBackgroundHttpFileHashHelper::GenerateHashedFilenameForURLNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 337 · function

```
FString FBackgroundHttpFileHashHelper::GenerateHashedFilenameForURLNoLock(const FString & URL,const FString & RequestID,uint32 CollisionCount)
```

AST · строки 337–343

```
339 Объявляет — const FString CompleteString = FString::Printf(TEXT("%s|%s"), *URL, *RequestID);
340 Объявляет — const TArray<TCHAR, FString::AllocatorType>& UnderlyingCharData = CompleteString.GetCharArray();
341 Объявляет — const uint32 Hash = CityHash32(reinterpret_cast<const char*>(UnderlyingCharData.GetData()), (UnderlyingCharData.Num() * sizeof(TCHAR)));
342 Возвращает FPaths::MakeValidFileName(FString::Printf(TEXT("%d%d"), Hash, CollisionCount))
```

<a id="sym-1497076"></a>

## FBackgroundHttpFileHashHelper::DeleteURLMappingsWithoutTempFiles

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 345 · function

```
void FBackgroundHttpFileHashHelper::DeleteURLMappingsWithoutTempFiles()
```

AST · строки 345–366

```
347 Объявляет — FWriteScopeLock _(URLFileMappingsLock);
349 Объявляет — TArray<FString> MappingsToRemove;
351 Перебор — for (const TPair<FString, FURLTempFileMapping>& Entry : URLFileMappings)
353   Объявляет — const FString FullFilePathForEntry = GetFullPathOfTempFilename(Entry.Value.TempFilename);
354   Если (!FPaths::FileExists(FullFilePathForEntry))
356     Вызывает MappingsToRemove.Add(Entry.Key)
360 Перебор — for (const FString& Key : MappingsToRemove)
362   Вызывает URLFileMappings.Remove(Key)
365 Записывает в bIsDirty значение true
```

<a id="sym-1497077"></a>

## FBackgroundHttpFileHashHelper::RemoveURLMapping

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashHelper.cpp, строка 368 · function

```
void FBackgroundHttpFileHashHelper::RemoveURLMapping(const FString & URL,const FString & RequestID)
```

AST · строки 368–376

```
370 Объявляет — FWriteScopeLock _(URLFileMappingsLock);
372 Объявляет — const FString Hash = FindValidFilenameHashForURLNoLock(URL, RequestID);
373 Вызывает URLFileMappings.Remove(Hash)
375 Записывает в bIsDirty значение true
```

<a id="sym-1497078"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,BackgroundHTTPFileHash)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1497079"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BackgroundHTTPFileHash/Private/BackgroundHttpFileHashPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBackgroundHttpFileHash,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497080"></a>

## FURLTempFileMapping::FURLTempFileMapping

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 17 · function

```
FURLTempFileMapping::FURLTempFileMapping()
```

AST · строки 17–21

```
18 Инициализирует — : URL() , TempFilename()
20 Пустое тело функции.
```

<a id="sym-1497081"></a>

## FURLTempFileMapping::FURLTempFileMapping

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 23 · function

```
FURLTempFileMapping::FURLTempFileMapping(const FString & URLIn,const FString & TempFilenameIn)
```

AST · строки 23–27

```
24 Инициализирует — : URL(URLIn) , TempFilename(TempFilenameIn)
26 Пустое тело функции.
```

<a id="sym-1497082"></a>

## FURLTempFileMapping::ToString

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 30 · prototype

```
FString FURLTempFileMapping::ToString() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497055)

Комментарий исходника

```
Creates an FString representation of this FURLTempFileMapping
```

<a id="sym-1497083"></a>

## FURLTempFileMapping::InitFromString

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 34 · prototype

```
bool FURLTempFileMapping::InitFromString(const FString & StringIn)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497056)

Комментарий исходника

```
Sets the values of this FURLTempFileMapping from the string representation
Returns if the parse was successful or not
```

<a id="sym-1497084"></a>

## FBackgroundHttpFileHashHelper::FBackgroundHttpFileHashHelper

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 47 · function

```
FBackgroundHttpFileHashHelper::FBackgroundHttpFileHashHelper()
```

AST · строки 47–53

```
48 Инициализирует — : bHasLoadedURLData(false) , bIsDirty(false) , URLFileMappings() , URLFileMappingsLock()
52 Пустое тело функции.
```

<a id="sym-1497085"></a>

## FBackgroundHttpFileHashHelper::LoadData

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 56 · prototype

```
void FBackgroundHttpFileHashHelper::LoadData()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497057)

Комментарий исходника

```
Handles loading URL Mapping data from disk. No operation if data has previously been loaded.
```

<a id="sym-1497086"></a>

## FBackgroundHttpFileHashHelper::SaveData

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 59 · prototype

```
void FBackgroundHttpFileHashHelper::SaveData()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497058)

Комментарий исходника

```
Handles saving URL Mapping data to disk. No operation if data isn't dirty
```

<a id="sym-1497087"></a>

## FBackgroundHttpFileHashHelper::ToString

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 62 · prototype

```
FString FBackgroundHttpFileHashHelper::ToString() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497064)

Комментарий исходника

```
Creates an FString representation of this FBackgroundHttpFileHashHelper's URL mappings. Used for serializing to/from disk
```

<a id="sym-1497088"></a>

## FBackgroundHttpFileHashHelper::InitFromString

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 66 · prototype

```
bool FBackgroundHttpFileHashHelper::InitFromString(const FString & StringIn)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497066)

Комментарий исходника

```
Sets the values of this FBackgroundHttpFileHashHelper from the string representation
Returns if the parse was successful or not
```

<a id="sym-1497089"></a>

## FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 69 · prototype

```
bool FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL(const FString & URL,const FString & RequestID,FString & OutTempFilename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497068)

Комментарий исходника

```
Looks for a temp filename mapping for the given URL. If one isn't found returns false and does NOT generate one.
```

<a id="sym-1497090"></a>

## FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 71 · prototype

```
const FString * FBackgroundHttpFileHashHelper::FindTempFilenameMappingForURL(const FString & URL) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497069)

<a id="sym-1497091"></a>

## FBackgroundHttpFileHashHelper::FindOrAddTempFilenameMappingForURL

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 74 · prototype

```
const FString & FBackgroundHttpFileHashHelper::FindOrAddTempFilenameMappingForURL(const FString & URL,const FString & RequestID)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497070)

Комментарий исходника

```
Looks for a temp filename mapping for the given URL. If one isn't found a new one is generated and returned.
```

<a id="sym-1497092"></a>

## FBackgroundHttpFileHashHelper::RemoveURLMapping

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 77 · prototype

```
void FBackgroundHttpFileHashHelper::RemoveURLMapping(const FString & URL,const FString & RequestID)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497077)

Комментарий исходника

```
Removes URL mapping
```

<a id="sym-1497093"></a>

## FBackgroundHttpFileHashHelper::RemoveURLMapping

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 79 · function

```
void FBackgroundHttpFileHashHelper::RemoveURLMapping(const FString & URL)
```

Передаёт управление RemoveURLMapping с аргументами URL, {}. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает RemoveURLMapping(URL, {})
```

<a id="sym-1497094"></a>

## FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 82 · prototype

```
bool FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename(const FString & TempFilename,FString & OutMappedURL) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497071)

Комментарий исходника

```
Looks for a URL mapped to the supplied TempFilename. Nullptr returned if one isn't found
```

<a id="sym-1497095"></a>

## FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 85 · prototype

```
const FString * FBackgroundHttpFileHashHelper::FindMappedURLForTempFilename(const FString & TempFilename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497072)

<a id="sym-1497096"></a>

## FBackgroundHttpFileHashHelper::DeleteURLMappingsWithoutTempFiles

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 88 · prototype

```
void FBackgroundHttpFileHashHelper::DeleteURLMappingsWithoutTempFiles()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497076)

Комментарий исходника

```
Deletes any URLMapping that doesn't have a corresponding Temp file actually on disk.
```

<a id="sym-1497097"></a>

## FBackgroundHttpFileHashHelper::GetTemporaryRootPath

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 91 · prototype

```
const FString & FBackgroundHttpFileHashHelper::GetTemporaryRootPath()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497059)

Комментарий исходника

```
Get our base directory used to store Temp files
```

<a id="sym-1497098"></a>

## FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 94 · prototype

```
const FString & FBackgroundHttpFileHashHelper::GetTemporaryDownloadPath()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497060)

Комментарий исходника

```
Get temporary download path
```

<a id="sym-1497099"></a>

## FBackgroundHttpFileHashHelper::GetTempFileExtension

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 97 · prototype

```
const FString & FBackgroundHttpFileHashHelper::GetTempFileExtension()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497061)

Комментарий исходника

```
Helper function that returns the file extension used by our BackgroundHTTP temp files
```

<a id="sym-1497100"></a>

## FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 100 · prototype

```
FString FBackgroundHttpFileHashHelper::GetFullPathOfTempFilename(const FString & TempFilename)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497063)

Комментарий исходника

```
Helper function that returns a full path representation of the given TempFilename
```

<a id="sym-1497101"></a>

## FBackgroundHttpFileHashHelper::ToStringNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 104 · prototype

```
FString FBackgroundHttpFileHashHelper::ToStringNoLock() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497065)

Комментарий исходника

```
Same as ToString but doesn't take a lock
```

<a id="sym-1497102"></a>

## FBackgroundHttpFileHashHelper::InitFromStringNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 107 · prototype

```
bool FBackgroundHttpFileHashHelper::InitFromStringNoLock(const FString & StringIn)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497067)

Комментарий исходника

```
Same as InitFromString but doesn't take a lock
```

<a id="sym-1497103"></a>

## FBackgroundHttpFileHashHelper::GetURLMappingFilePathNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 110 · prototype

```
const FString & FBackgroundHttpFileHashHelper::GetURLMappingFilePathNoLock()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497062)

Комментарий исходника

```
Helper function that just returns the filepath we use to save/load our URL mapping data
```

<a id="sym-1497104"></a>

## FBackgroundHttpFileHashHelper::FindMappingForURLNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 113 · prototype

```
const FURLTempFileMapping * FBackgroundHttpFileHashHelper::FindMappingForURLNoLock(const FString & URL,const FString & RequestID) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497073)

Комментарий исходника

```
Looks for a temp filename mapping for the given URL. If one isn't found returns nullptr an does NOT generate one.
```

<a id="sym-1497105"></a>

## FBackgroundHttpFileHashHelper::FindValidFilenameHashForURLNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 117 · prototype

```
FString FBackgroundHttpFileHashHelper::FindValidFilenameHashForURLNoLock(const FString & URL,const FString & RequestID) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497074)

Комментарий исходника

```
Finds the hash that should be used to refer to this URL+RequestID. Either finds the hash used in the map to reference the
URLFileMappings entry for this URL+RequestID or returns the hash we should use (the next valid hash entry) without inserting it into the map.
```

<a id="sym-1497106"></a>

## FBackgroundHttpFileHashHelper::GenerateHashedFilenameForURLNoLock

Source/Runtime/Online/BackgroundHTTPFileHash/Public/BackgroundHttpFileHashHelper.h, строка 120 · prototype

```
FString FBackgroundHttpFileHashHelper::GenerateHashedFilenameForURLNoLock(const FString & URL,const FString & RequestID,uint32 CollisionCount)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497075)

Комментарий исходника

```
Creates a hashed Filename with a modifier for the given collision count.
```

<a id="sym-1497107"></a>

## BuildPatchServices::GetChunkDeltaFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchDelta.cpp, строка 7 · function

```
FString BuildPatchServices::GetChunkDeltaFilename(const IBuildManifestRef & SourceManifest,const IBuildManifestRef & DestinationManifest,const FString & FilenameTrailer)
```

AST · строки 7–10

```
9 Возвращает FBuildPatchUtils::GetChunkDeltaFilename(StaticCastSharedRef<FBuildPatchAppManifest>(SourceManifest).Get(), StaticCastSharedRef<FBuildPatchAppManifest>(DestinationManifest).Get(), FilenameTrailer)
```

<a id="sym-1497108"></a>

## BuildPatchServices::MergeDeltaManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchDelta.cpp, строка 12 · function

```
IBuildManifestPtr BuildPatchServices::MergeDeltaManifest(const IBuildManifestRef & Manifest,const IBuildManifestRef & Delta)
```

Границы Ctags · строки 12–15

```
14 Возвращает FBuildMergeManifests::MergeDeltaManifest(StaticCastSharedRef<FBuildPatchAppManifest>(Manifest).Get(), StaticCastSharedRef<FBuildPatchAppManifest>(Delta).Get())
```

<a id="sym-1497109"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 43 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBuildPatchFileConstructor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497110"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY(LogBuildPatchFileConstructor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497111"></a>

## FileConstructorHelpers::WaitWhilePaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 80 · function

```
void FileConstructorHelpers::WaitWhilePaused(FThreadSafeBool & bIsPaused,FThreadSafeBool & bShouldAbort)
```

AST · строки 80–87

```
83 Цикл с условием — while (bIsPaused && !bShouldAbort)
85   Вызывает FPlatformProcess::Sleep(0.5f)
```

<a id="sym-1497112"></a>

## FileConstructorHelpers::GetRemainingDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 89 · function

```
TOptional<FDiskSpaceInfo> FileConstructorHelpers::GetRemainingDiskSpace(const FString & InstallDirectory,uint64 RemainingBytesRequired)
```

AST · строки 89–99

```
91 Объявляет — bool bContinueConstruction = true;
92 Объявляет — uint64 TotalSize = 0;
93 Объявляет — uint64 AvailableDiskSpace = 0;
94 Если (!FPlatformMisc::GetDiskTotalAndFreeSpace(InstallDirectory, TotalSize, AvailableDiskSpace))
96   Возвращает TOptional<FDiskSpaceInfo>{}
98 Возвращает TOptional<FDiskSpaceInfo>{FDiskSpaceInfo{ AvailableDiskSpace, AvailableDiskSpace >= RemainingBytesRequired }}
```

<a id="sym-1497113"></a>

## FileConstructorHelpers::CalculateRequiredDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 101 · function

```
uint64 FileConstructorHelpers::CalculateRequiredDiskSpace(const FBuildPatchAppManifestPtr & CurrentManifest,const FBuildPatchAppManifestRef & BuildManifest,const EInstallMode & InstallMode,const TSet<FString> & InInstallTags)
```

AST · строки 101–144

```
104 Объявляет — TSet<FString> InstallTags = InInstallTags;
105 Если (InstallTags.Num() == 0)
107   Вызывает BuildManifest->GetFileTagList(InstallTags)
109 Вызывает InstallTags.Add(TEXT(""))
111 Объявляет — TSet<FString> TaggedFiles;
112 Вызывает BuildManifest->GetTaggedFileList(InstallTags, TaggedFiles)
113 Объявляет — FString DummyString;
114 Объявляет — TSet<FString> FilesToConstruct;
115 Вызывает BuildManifest->GetOutdatedFiles(CurrentManifest.Get(), DummyString, TaggedFiles, FilesToConstruct)
117 Объявляет — int64 DiskSpaceDeltaPeak = 0;
118 Если (InstallMode == EInstallMode::DestructiveInstall && CurrentManifest.IsValid())
121   Объявляет — int64 DiskSpaceDelta = 0;
126   Перебор — for (const FString& FileToConstruct : FilesToConstruct)
129     Обновляет DiskSpaceDelta операцией += с BuildManifest->GetFileSize(FileToConstruct)
130     Если (DiskSpaceDeltaPeak < DiskSpaceDelta)
132       Записывает в DiskSpaceDeltaPeak значение DiskSpaceDelta
135     Обновляет DiskSpaceDelta операцией -= с CurrentManifest->GetFileSize(FileToConstruct)
138 Иначе
141   Записывает в DiskSpaceDeltaPeak значение BuildManifest->GetFileSize(FilesToConstruct)
143 Возвращает FMath::Max<int64>(DiskSpaceDeltaPeak, 0)
```

<a id="sym-1497114"></a>

## FileConstructorHelpers::ReadRWDurationThresholdSec

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 146 · function

```
float FileConstructorHelpers::ReadRWDurationThresholdSec()
```

AST · строки 146–151

```
148 Объявляет — float RWDurationThresholdSec = 4.0;
149 Вызывает GConfig->GetFloat(TEXT("BuildPatchServices"), TEXT("ConstructionRWDurationThresholdSec"), RWDurationThresholdSec, GEngineIni)
150 Возвращает RWDurationThresholdSec
```

<a id="sym-1497115"></a>

## FileConstructorHelpers::LogLowRWDurationTime

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 153 · function

```
void FileConstructorHelpers::LogLowRWDurationTime(const ISpeedRecorder::FRecord & ActivityRecord,const TCHAR * ProcedureType)
```

AST · строки 153–162

```
156 Объявляет — static const double RWDurationThresholdSec = ReadRWDurationThresholdSec();
157 Объявляет — const double Duration = FStatsCollector::CyclesToSeconds(ActivityRecord.CyclesEnd - ActivityRecord.CyclesStart);
158 Если (Duration > RWDurationThresholdSec)
160   Вызывает UE_LOGF(LogBuildPatchServices, Warning, "FBuildPatchFileConstructor: %ls time of %.3f seconds (%lld bytes)", ProcedureType, Duration, ActivityRecord.Size)
```

<a id="sym-1497116"></a>

## FAdministrationScope::FAdministrationScope

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 170 · function

```
FAdministrationScope::FAdministrationScope(IFileConstructorStat * InFileConstructorStat)
```

AST · строки 170–175

```
172 Записывает в FileConstructorStat значение InFileConstructorStat
173 Вызывает FileConstructorStat->OnBeforeAdminister()
174 Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
```

<a id="sym-1497117"></a>

## FAdministrationScope::~FAdministrationScope

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 176 · function

```
FAdministrationScope::~FAdministrationScope()
```

AST · строки 176–181

```
178 Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
179 Записывает в ActivityRecord.Size значение 0
180 Вызывает FileConstructorStat->OnAfterAdminister(ActivityRecord)
```

<a id="sym-1497118"></a>

## FReadScope::FReadScope

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 189 · function

```
FReadScope::FReadScope(IFileConstructorStat * InFileConstructorStat,int64 Size,const TCHAR * InLogDetails)
```

AST · строки 189–196

```
191 Записывает в LogDetails значение InLogDetails
192 Записывает в FileConstructorStat значение InFileConstructorStat
193 Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
194 Записывает в ActivityRecord.Size значение Size
195 Вызывает FileConstructorStat->OnBeforeRead()
```

<a id="sym-1497119"></a>

## FReadScope::~FReadScope

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 197 · function

```
FReadScope::~FReadScope()
```

AST · строки 197–202

```
199 Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
200 Вызывает FileConstructorHelpers::LogLowRWDurationTime(ActivityRecord, LogDetails)
201 Вызывает FileConstructorStat->OnAfterRead(ActivityRecord)
```

<a id="sym-1497120"></a>

## FFileConstructionState::FFileConstructionState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 272 · function

```
FFileConstructionState::FFileConstructionState(const FFileManifest * InFileManifest,const FString & InBuildFilename,FString && InNewFilename)
```

AST · строки 272–282

```
273 Инициализирует — : FileManifest(InFileManifest) , BuildFilename(InBuildFilename) , NewFilename(InNewFilename)
277 Если (!InFileManifest)
279   Записывает в bSuccess значение false
280   Записывает в ConstructionError значение EConstructionError::MissingFileInfo
```

<a id="sym-1497121"></a>

## FFileConstructionState::SetAttributes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 284 · function

```
void FFileConstructionState::SetAttributes()
```

AST · строки 284–309

```
286 Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
287   Если (bSuccess && EnumHasAllFlags(FileManifest->FileMetaFlags, EFileMetaFlags::UnixExecutable))
291     Объявляет — struct stat FileInfo;
292     Если (stat(TCHAR_TO_UTF8(*NewFilename), &FileInfo) == 0)
294       Записывает в bSuccess значение chmod(TCHAR_TO_UTF8(*NewFilename), FileInfo.st_mode | S_IXUSR | S_IXGRP | S_IXOTH) == 0
295       Если (!bSuccess)
297         Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Failed to set exec bit %ls", *BuildFilename)
303 Ветка препроцессора — #if PLATFORM_ANDROID
304   Если (bSuccess)
306     Вызывает IFileManager::Get().SetTimeStamp(*NewFilename, FDateTime::UtcNow())
```

<a id="sym-1497122"></a>

## FResumeData::FResumeData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 346 · function

```
FResumeData::FResumeData(IFileSystem * InFileSystem,IBuildManifestSet * InManifestSet,const FString & InStagingDir,const FString & InResumeDataFilename)
```

AST · строки 346–353

```
347 Инициализирует — : FileSystem(InFileSystem) , ManifestSet(InManifestSet) , StagingDir(InStagingDir) , ResumeDataFilename(InResumeDataFilename)
351 Пустое тело функции.
```

<a id="sym-1497123"></a>

## FResumeData::InitResume

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 355 · function

```
void FResumeData::InitResume()
```

AST · строки 355–387

```
357 Записывает в bResumeEnabled значение true
360 Записывает в bHasResumeData значение FileSystem->FileExists(*ResumeDataFilename)
361 Вызывает GLog->Logf(TEXT("BuildPatchResumeData file found: %s"), bHasResumeData ? TEXT("true") : TEXT("false"))
362 Если (bHasResumeData)
365   Объявляет — const bool bCullEmptyLines = true;
366   Объявляет — FString PrevResumeData;
367   Объявляет — TArray<FString> PrevResumeDataLines;
368   Вызывает FileSystem->LoadFileToString(*ResumeDataFilename, PrevResumeData)
369   Вызывает PrevResumeData.ParseIntoArrayLines(PrevResumeDataLines, bCullEmptyLines)
371   Объявляет — const bool bCheckLegacyIds = true;
372   Объявляет — TSet<FString> NewResumeIds;
373   Вызывает ManifestSet->GetInstallResumeIds(NewResumeIds, bCheckLegacyIds)
374   Вызывает LoadedResumeIds.Reserve(PrevResumeDataLines.Num())
376   Перебор — for (FString& PrevResumeDataLine : PrevResumeDataLines)
378     Вызывает PrevResumeDataLine.TrimStartAndEndInline()
379     Вызывает LoadedResumeIds.Add(PrevResumeDataLine)
380     Если (NewResumeIds.Contains(PrevResumeDataLine))
382       Записывает в bHasResumeData значение true
383       Вызывает GLog->Logf(TEXT("BuildPatchResumeData version matched %s"), *PrevResumeDataLine)
```

<a id="sym-1497124"></a>

## FResumeData::SaveOut

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 392 · function

```
void FResumeData::SaveOut(const TSet<FString> & ResumeIds)
```

AST · строки 392–399

```
395 Если (bResumeEnabled)
397   Вызывает FileSystem->SaveStringToFile(*ResumeDataFilename, FString::Join(ResumeIds, TEXT("\n")))
```

<a id="sym-1497125"></a>

## FResumeData::RemoveResumeData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 404 · function

```
void FResumeData::RemoveResumeData()
```

AST · строки 404–411

```
406 Если (bResumeEnabled)
408   Записывает в bHasResumeData значение false
409   Вызывает FileSystem->DeleteFile(*ResumeDataFilename)
```

<a id="sym-1497126"></a>

## FResumeData::CheckFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 418 · function

```
bool FResumeData::CheckFile(const FString & Filename)
```

AST · строки 418–456

```
421 Если (bHasResumeData)
423   Объявляет — int64 DiskFileSize;
424   Объявляет — const FString FullFilename = StagingDir / Filename;
425   Объявляет — const bool bFileExists = FileSystem->GetFileSize(*FullFilename, DiskFileSize);
426   Объявляет — const bool bCheckLegacyIds = true;
427   Объявляет — TSet<FString> FileResumeIds;
428   Вызывает ManifestSet->GetInstallResumeIdsForFile(Filename, FileResumeIds, bCheckLegacyIds)
429   Если (LoadedResumeIds.Intersect(FileResumeIds).Num() > 0)
431     Объявляет — const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(Filename);
432     Если (NewFileManifest && bFileExists)
434       Объявляет — const uint64 UnsignedDiskFileSize = DiskFileSize;
435       Если (UnsignedDiskFileSize == NewFileManifest->FileSize)
437         Вызывает FilesStage.Add(Filename, EFileStage::Complete)
439       Иначе
439         Если (UnsignedDiskFileSize > 0 && UnsignedDiskFileSize < NewFileManifest->FileSize)
441           Вызывает FilesStage.Add(Filename, EFileStage::Incomplete)
443         Иначе
443           Если (UnsignedDiskFileSize > NewFileManifest->FileSize)
445             Возвращает true
450   Иначе
450     Если (bFileExists)
452       Возвращает true
455 Возвращает false
```

<a id="sym-1497127"></a>

## FormatNumber

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 459 · function

```
FString FormatNumber(uint64 Value)
```

AST · строки 459–459

```
459 Возвращает FText::AsNumber(Value).ToString()
```

<a id="sym-1497128"></a>

## FChunkBackingStore::FBackingStoreFreeSpan::Size

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 513 · function

```
uint64 FChunkBackingStore::FBackingStoreFreeSpan::Size() const
```

AST · строки 513–513

```
513 Возвращает EntryCount() << BitsPerEntry
```

<a id="sym-1497129"></a>

## FChunkBackingStore::FBackingStoreFreeSpan::Offset

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 514 · function

```
uint64 FChunkBackingStore::FBackingStoreFreeSpan::Offset() const
```

AST · строки 514–514

```
514 Возвращает (uint64)StartEntryIndex << BitsPerEntry
```

<a id="sym-1497130"></a>

## FChunkBackingStore::FBackingStoreFreeSpan::EntryCount

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 515 · function

```
uint64 FChunkBackingStore::FBackingStoreFreeSpan::EntryCount() const
```

AST · строки 515–515

```
515 Возвращает EndEntryIndex - StartEntryIndex
```

<a id="sym-1497131"></a>

## FChunkBackingStore::FBackingStoreUsedSpan::ReservedSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 523 · function

```
uint64 FChunkBackingStore::FBackingStoreUsedSpan::ReservedSize() const
```

AST · строки 523–523

```
523 Возвращает EntryCount() << BitsPerEntry
```

<a id="sym-1497132"></a>

## FChunkBackingStore::FBackingStoreUsedSpan::Offset

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 524 · function

```
uint64 FChunkBackingStore::FBackingStoreUsedSpan::Offset() const
```

AST · строки 524–524

```
524 Возвращает (uint64)StartEntryIndex << BitsPerEntry
```

<a id="sym-1497133"></a>

## FChunkBackingStore::FBackingStoreUsedSpan::EntryCount

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 525 · function

```
uint64 FChunkBackingStore::FBackingStoreUsedSpan::EntryCount() const
```

AST · строки 525–525

```
525 Возвращает EndEntryIndex - StartEntryIndex
```

<a id="sym-1497134"></a>

## FChunkBackingStore::CurrentDiskLoad

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 534 · function

```
uint64 FChunkBackingStore::CurrentDiskLoad() const
```

AST · строки 534–534

```
534 Возвращает (uint64)(BackingStoreEntryCount) << BitsPerEntry
```

<a id="sym-1497135"></a>

## FChunkBackingStore::DumpFreeDiskSpans

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 539 · function

```
void FChunkBackingStore::DumpFreeDiskSpans()
```

AST · строки 539–548

```
541 Вызывает UE_LOGF(LogBuildPatchServices, Display, "Backing Store (Entries / Max): %d / %d", BackingStoreEntryCount, BackingStoreMaxEntries)
542 Вызывает UE_LOGF(LogBuildPatchServices, Display, "Dumping Free Disk Spans...")
544 Цикл — for (int32 FreeIndex = 0; FreeIndex < FreeDiskSpans.Num(); FreeIndex++)
546   Вызывает UE_LOGF(LogBuildPatchServices, Display, "   %d/%d: %d - %d", FreeIndex, FreeDiskSpans.Num(), FreeDiskSpans[FreeIndex].StartEntryIndex, FreeDiskSpans[FreeIndex].EndEntryIndex)
```

<a id="sym-1497136"></a>

## FChunkBackingStore::ConsistencyCheck

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 550 · function

```
bool FChunkBackingStore::ConsistencyCheck()
```

AST · строки 550–624

```
552 Объявляет — bool bSuccess = true;
554 Объявляет — uint64 UsedEntryReservedBytes = 0;
555 Объявляет — uint64 UsedEntryUsedBytes = 0;
556 Перебор — for (TPair<FGuid, FBackingStoreUsedSpan>& Pair : UsedDiskSpans)
558   Объявляет — FBackingStoreUsedSpan& Span = Pair.Value;
559   Обновляет UsedEntryReservedBytes операцией += с Span.ReservedSize()
560   Обновляет UsedEntryUsedBytes операцией += с Span.UsedBytes
563 Объявляет — uint64 FreeBytes = 0;
565 Цикл — for (int32 FreeIndex = 0; FreeIndex < FreeDiskSpans.Num(); FreeIndex++)
567   Объявляет — FBackingStoreFreeSpan& Span = FreeDiskSpans[FreeIndex];
569   Обновляет FreeBytes операцией += с Span.Size()
571   Если (Span.Size() == 0)
573     Вызывает UE_LOGF(LogBuildPatchServices, Error, "BackingStore FreeList Merge Fail: empty entry failed to get deleted")
574     Записывает в bSuccess значение false
576   Если (Span.EndEntryIndex > BackingStoreEntryCount)
578     Вызывает UE_LOGF(LogBuildPatchServices, Error, "BackingStore FreeList Merge Fail: entry exceeds backing store size")
579     Записывает в bSuccess значение false
581   Если (Span.StartEntryIndex > Span.EndEntryIndex)
583     Вызывает UE_LOGF(LogBuildPatchServices, Error, "BackingStore FreeList Merge Fail: negative sized entry")
584     Записывает в bSuccess значение false
587   Если (FreeIndex)
589     Если (Span.StartEntryIndex == FreeDiskSpans[FreeIndex-1].EndEntryIndex)
591       Вызывает UE_LOGF(LogBuildPatchServices, Error, "BackingStore FreeList Merge Fail: adjacent entries failed to merge")
592       Записывает в bSuccess значение false
594     Если (Span.StartEntryIndex < FreeDiskSpans[FreeIndex-1].EndEntryIndex)
596       Вызывает UE_LOGF(LogBuildPatchServices, Error, "BackingStore FreeList Merge Fail: adjacent entries overlap or are out of order")
597       Записывает в bSuccess значение false
602 Если (!bSuccess)
604   Вызывает DumpFreeDiskSpans()
607 Если (UsedEntryReservedBytes != (BackingStoreUsedSpace + BackingStoreWastedSpace) || UsedEntryUsedBytes != BackingStoreUsedSpace || CurrentDiskLoad() - UsedEntryReservedBytes != FreeBytes)
611   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Disk Backing Store Consistency Fail:")
612   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Actual:")
613   Вызывает UE_LOGF(LogBuildPatchServices, Error, "    ReservedBytes: %ls", *FormatNumber(UsedEntryReservedBytes))
614   Вызывает UE_LOGF(LogBuildPatchServices, Error, "    WastedBytes: %ls", *FormatNumber(UsedEntryReservedBytes - UsedEntryUsedBytes))
615   Вызывает UE_LOGF(LogBuildPatchServices, Error, "    FreeBytes: %ls", *FormatNumber(FreeBytes))
616   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Expected:")
617   Вызывает UE_LOGF(LogBuildPatchServices, Error, "    ReservedBytes: %ls", *FormatNumber(BackingStoreUsedSpace + BackingStoreWastedSpace))
618   Вызывает UE_LOGF(LogBuildPatchServices, Error, "    WastedBytes: %ls", *FormatNumber(BackingStoreWastedSpace))
619   Вызывает UE_LOGF(LogBuildPatchServices, Error, "    FreeBytes: %ls", *FormatNumber(CurrentDiskLoad() - BackingStoreUsedSpace - BackingStoreWastedSpace))
620   Записывает в bSuccess значение false
623 Возвращает bSuccess
```

<a id="sym-1497137"></a>

## FChunkBackingStore::PageOut

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 628 · function

```
bool FChunkBackingStore::PageOut(const FGuid & InGuid)
```

AST · строки 628–797

```
630 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BackingStore_PageOut)
633 Объявляет — FStoredChunk& InChunk = StoredChunks[InGuid];
637 Если (InChunk.bBackedByDisk)
639   Вызывает InChunk.ChunkData.Empty()
640   Обновляет CurrentMemoryLoad операцией -= с InChunk.ChunkSize
641   Вызывает ParentConstructor->SetChunkLocation(InGuid, EConstructorChunkLocation::DiskOverflow)
642   Возвращает true
645 Вызывает UE_LOGF(LogBuildPatchServices, VeryVerbose, "Paging out: %ls", *WriteToString<40>(InGuid))
647 Объявляет — uint32 EntriesRequired = Align(InChunk.ChunkSize, (1 << BitsPerEntry)) >> BitsPerEntry;
649 Объявляет — int32 SpanIndex = 0;
650 Цикл с условием — while (SpanIndex < FreeDiskSpans.Num() && FreeDiskSpans[SpanIndex].EntryCount() < EntriesRequired)
653   Операция — SpanIndex++
656 Объявляет — bool bAppendingToFile = false;
657 Если (SpanIndex == FreeDiskSpans.Num())
660   Объявляет — uint64 UseMaxDiskSpaceBytes = MaxDiskSpaceBytes;
666   Если (InstallationFreeSpaceRequired || AdditionalDiskSpaceHeadroomBytes)
668     Объявляет — uint64 TotalDiskBytes, FreeDiskBytes;
669     Если (!FPlatformMisc::GetDiskTotalAndFreeSpace(InstallDirectory, TotalDiskBytes, FreeDiskBytes))
673       Записывает в InstallationFreeSpaceRequired значение 0
674       Записывает в AdditionalDiskSpaceHeadroomBytes значение 0
676     Иначе
679       Объявляет — uint64 FreeSizeBytesWithoutBackingStore = FreeDiskBytes + CurrentDiskLoad();
681       Объявляет — uint64 HeadroomRequiredBytes = InstallationFreeSpaceRequired + AdditionalDiskSpaceHeadroomBytes;
684       Объявляет — uint64 HeadroomRestrictedMaxDiskSpace = 0;
687       Если (FreeSizeBytesWithoutBackingStore > HeadroomRequiredBytes)
689         Записывает в HeadroomRestrictedMaxDiskSpace значение FreeSizeBytesWithoutBackingStore - HeadroomRequiredBytes
690         Если (UseMaxDiskSpaceBytes == 0 || // Note if UseMaxDiskSpaceBytes is 0 then we they have no other limitation. HeadroomRestrictedMaxDiskSpace < UseMaxDiskSpaceBytes)
693           Записывает в UseMaxDiskSpaceBytes значение HeadroomRestrictedMaxDiskSpace
700   Если (BackingStoreFileHandle == nullptr || (UseMaxDiskSpaceBytes && (((uint64)BackingStoreEntryCount + EntriesRequired) << BitsPerEntry) > UseMaxDiskSpaceBytes))
704     Операция — Stats.DiskLostChunkCount++
705     Вызывает ParentConstructor->SetChunkLocation(InGuid, EConstructorChunkLocation::Cloud)
706     Обновляет CurrentMemoryLoad операцией -= с InChunk.ChunkSize
707     Вызывает InChunk.ChunkData.Empty()
708     Вызывает StoredChunks.Remove(InGuid)
709     Возвращает true
712   Объявляет — FBackingStoreFreeSpan& NewSpan = FreeDiskSpans.AddDefaulted_GetRef();
713   Записывает в NewSpan.StartEntryIndex значение BackingStoreEntryCount
714   Обновляет BackingStoreEntryCount операцией += с EntriesRequired
715   Если (BackingStoreEntryCount > BackingStoreMaxEntries)
717     Записывает в BackingStoreMaxEntries значение BackingStoreEntryCount
719   Записывает в NewSpan.EndEntryIndex значение NewSpan.StartEntryIndex + EntriesRequired
720   Записывает в bAppendingToFile значение true
722   Записывает в Stats.DiskPeakUsageBytes значение CurrentDiskLoad()
726 Объявляет — FBackingStoreFreeSpan& FreeSpan = FreeDiskSpans[SpanIndex];
727 Объявляет — FBackingStoreUsedSpan& UsedSpan = UsedDiskSpans.FindOrAdd(InGuid);
728 Если (!UsedSpan.Hash.IsZero())
731   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency failure: Backing store used entry already existed for %ls", *WriteToString<40>(InGuid))
732   Возвращает false
735 Записывает в UsedSpan.StartEntryIndex значение FreeSpan.StartEntryIndex
736 Записывает в UsedSpan.EndEntryIndex значение UsedSpan.StartEntryIndex + EntriesRequired
737 Записывает в UsedSpan.UsedBytes значение InChunk.ChunkSize
739 Обновляет FreeSpan.StartEntryIndex операцией += с EntriesRequired
743 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BSPO_Hash)
744 Записывает в UsedSpan.Hash значение FXxHash64::HashBuffer(InChunk.ChunkData.GetData(), InChunk.ChunkData.Num())
747 Если (FreeSpan.EndEntryIndex == FreeSpan.StartEntryIndex)
749   Вызывает FreeDiskSpans.RemoveAt(SpanIndex)
754 Операция — WriteCount++
756 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BSPO_Write)
757 Если (!BackingStoreFileHandle->Seek(UsedSpan.Offset()))
759   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to seek disk backing store to %llu", UsedSpan.Offset())
760   Возвращает false
763 Если (!BackingStoreFileHandle->Write(InChunk.ChunkData.GetData(), InChunk.ChunkData.Num()))
765   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to write %u bytes to disk backing store at %llu", InChunk.ChunkData.Num(), UsedSpan.Offset())
766   Возвращает false
770 Объявляет — uint64 Wastage = UsedSpan.ReservedSize() - InChunk.ChunkData.Num();
774 Если (bAppendingToFile)
779   Объявляет — TArray<uint8, TInlineAllocator<128>> Zeroes;
780   Вызывает Zeroes.AddZeroed(Wastage)
781   Если (!BackingStoreFileHandle->Write(Zeroes.GetData(), Zeroes.Num()))
783     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to write %u bytes of zeroes to disk backing store at %llu", Zeroes.Num(), UsedSpan.Offset())
784     Возвращает false
789 Обновляет CurrentMemoryLoad операцией -= с InChunk.ChunkSize
790 Обновляет BackingStoreUsedSpace операцией += с InChunk.ChunkSize
791 Обновляет BackingStoreWastedSpace операцией += с Wastage
792 Вызывает InChunk.ChunkData.Empty()
793 Записывает в InChunk.bBackedByDisk значение true
794 Вызывает ParentConstructor->SetChunkLocation(InGuid, EConstructorChunkLocation::DiskOverflow)
796 Возвращает ConsistencyCheck()
```

<a id="sym-1497138"></a>

## FChunkBackingStore::ReleaseBackingStoreEntry

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 800 · function

```
bool FChunkBackingStore::ReleaseBackingStoreEntry(const FGuid & InGuid,FStoredChunk & InChunk)
```

AST · строки 800–884

```
803 Объявляет — FBackingStoreFreeSpan NewFreeSpan;
804 Объявляет — int32 FreeSpanIndex;
806 Объявляет — FBackingStoreUsedSpan& UsedEntry = UsedDiskSpans[InGuid];
808 Обновляет BackingStoreUsedSpace операцией -= с InChunk.ChunkSize
809 Обновляет BackingStoreWastedSpace операцией -= с UsedEntry.ReservedSize() - InChunk.ChunkSize
811 Записывает в FreeSpanIndex значение Algo::LowerBoundBy(FreeDiskSpans, UsedEntry.StartEntryIndex, &FBackingStoreFreeSpan::StartEntryIndex)
813 Записывает в NewFreeSpan.StartEntryIndex значение UsedEntry.StartEntryIndex
814 Записывает в NewFreeSpan.EndEntryIndex значение UsedEntry.EndEntryIndex
816 Записывает в InChunk.bBackedByDisk значение false
818 Вызывает UsedDiskSpans.Remove(InGuid)
823 Объявляет — bool bMerged = false;
824 Если (FreeSpanIndex < FreeDiskSpans.Num())
826   Если (NewFreeSpan.EndEntryIndex == FreeDiskSpans[FreeSpanIndex].StartEntryIndex)
829     Записывает в FreeDiskSpans[FreeSpanIndex].StartEntryIndex значение NewFreeSpan.StartEntryIndex
830     Записывает в bMerged значение true
833     Если (FreeSpanIndex > 0)
835       Если (FreeDiskSpans[FreeSpanIndex - 1].EndEntryIndex == FreeDiskSpans[FreeSpanIndex].StartEntryIndex)
838         Записывает в FreeDiskSpans[FreeSpanIndex - 1].EndEntryIndex значение FreeDiskSpans[FreeSpanIndex].EndEntryIndex
839         Вызывает FreeDiskSpans.RemoveAt(FreeSpanIndex)
845 Если (!bMerged && FreeSpanIndex > 0)
847   Если (FreeDiskSpans[FreeSpanIndex - 1].EndEntryIndex == NewFreeSpan.StartEntryIndex)
850     Записывает в FreeDiskSpans[FreeSpanIndex - 1].EndEntryIndex значение NewFreeSpan.EndEntryIndex
851     Записывает в bMerged значение true
854     Если (FreeSpanIndex < FreeDiskSpans.Num())
856       Если (FreeDiskSpans[FreeSpanIndex - 1].EndEntryIndex == FreeDiskSpans[FreeSpanIndex].StartEntryIndex)
858         Записывает в FreeDiskSpans[FreeSpanIndex - 1].EndEntryIndex значение FreeDiskSpans[FreeSpanIndex].EndEntryIndex
859         Вызывает FreeDiskSpans.RemoveAt(FreeSpanIndex)
866 Если (!bMerged)
868   Вызывает FreeDiskSpans.Insert(NewFreeSpan, FreeSpanIndex)
873 Если (FreeDiskSpans.Top().EndEntryIndex == BackingStoreEntryCount)
875   Объявляет — uint64 TruncateToSize = (uint64)FreeDiskSpans.Top().StartEntryIndex << BitsPerEntry;
876   Если (BackingStoreFileHandle->Truncate(TruncateToSize))
878     Записывает в BackingStoreEntryCount значение FreeDiskSpans.Top().StartEntryIndex
879     Вызывает FreeDiskSpans.Pop()
883 Возвращает ConsistencyCheck()
```

<a id="sym-1497139"></a>

## FChunkBackingStore::ReleaseEntryInternal

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 886 · function

```
bool FChunkBackingStore::ReleaseEntryInternal(const FGuid & InGuid,FStoredChunk * InStoredChunk)
```

AST · строки 886–898

```
888 Если (InStoredChunk->LockCount == 0)
890   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Releasing memory entry that isn't locked! %ls", *WriteToString<40>(InGuid))
891   Возвращает false
893 Иначе
895   Операция — InStoredChunk->LockCount--
896   Возвращает true
```

<a id="sym-1497140"></a>

## FChunkBackingStore::FChunkBackingStore

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 902 · function

```
FChunkBackingStore::FChunkBackingStore(FBuildPatchFileConstructor * InParentConstructor,const FString & InInstallDirectory,FBuildPatchFileConstructor::FBackingStoreStats & InStats)
```

AST · строки 902–1081

```
903 Инициализирует — : ParentConstructor(InParentConstructor) , InstallDirectory(InInstallDirectory) , Stats(InStats)
907 Записывает в BackingStoreFileName значение InParentConstructor->Configuration.BackingStoreDirectory / TEXT("backingstore")
909 Объявляет — bool bUseDiskOverflowStore = true;
910 Вызывает GConfig->GetBool(TEXT("BuildPatchServices"), TEXT("bEnableDiskOverflowStore"), bUseDiskOverflowStore, GEngineIni)
912 Если (ParentConstructor->Configuration.bInstallToMemory)
914   Вызывает UE_LOGF(LogBuildPatchServices, Display, "Disabling backing store due to InstallToMemory")
915   Записывает в bUseDiskOverflowStore значение false
921 Объявляет — int64 MaxDiskMB = 0;
922 Вызывает GConfig->GetInt64(TEXT("BuildPatchServices"), TEXT("DiskOverflowStoreLimitMB"), MaxDiskMB, GEngineIni)
923 Если (MaxDiskMB < 0)
925   Записывает в MaxDiskSpaceBytes значение TNumericLimits<int64>::Max()
927 Иначе
929   Записывает в MaxDiskSpaceBytes значение MaxDiskMB << 20
937 Объявляет — int64 AdditionalDiskSpaceHeadroomMB = 0;
938 Вызывает GConfig->GetInt64(TEXT("BuildPatchServices"), TEXT("DiskOverflowStoreAdditionalHeadroomMB"), AdditionalDiskSpaceHeadroomMB, GEngineIni)
939 Если (AdditionalDiskSpaceHeadroomMB >= 0)
941   Записывает в AdditionalDiskSpaceHeadroomBytes значение AdditionalDiskSpaceHeadroomMB << 20
944 Если (bUseDiskOverflowStore)
946   Вызывает IFileManager::Get().MakeDirectory(*InParentConstructor->Configuration.BackingStoreDirectory, true)
947   Вызывает BackingStoreFileHandle.Reset(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*BackingStoreFileName, false, true))
950 Если (!BackingStoreFileHandle)
953   Вызывает UE_CLOGF(bUseDiskOverflowStore, LogBuildPatchServices, Warning, "Unable to open disk backing store at %ls", *BackingStoreFileName)
954   Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Disk backing store will be disabled")
955   Записывает в MaxDiskSpaceBytes значение 0
958 Вызывает UE_LOGF(LogBuildPatchServices, Display, "DiskOverflowStore is: %ls - MaxSize = %ls, Additional Headroom = %ls", BackingStoreFileHandle ? TEXT("Enabled") : TEXT("Disabled"), *FormatNumber(MaxDiskSpaceBytes), *FormatNumber(AdditionalDiskSpaceHeadroomBytes) )
966 Объявляет — uint64 ChunkStoreMemoryLimit = 0;
970 Объявляет — int32 ChunkStoreMemorySizeChunks;
971 Объявляет — const bool bLoadedStoreSize = GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkStoreMemorySize"), ChunkStoreMemorySizeChunks, GEngineIni);
972 Если (bLoadedStoreSize)
974   Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Outdated memory size limitation found: ChunkStoreMemorySize. Assuming chunk size is 1MB, use ChunkStoreMemorySizeMB instead.")
975   Записывает в ChunkStoreMemoryLimit значение (uint64)FMath::Max(ChunkStoreMemorySizeChunks, 0) << 20
978 Объявляет — int32 CloudChunkStoreMemorySizeChunks = 0;
979 Объявляет — int32 InstallChunkStoreMemorySizeChunks = 0;
980 Объявляет — const bool bLoadedCloudSize = GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("CloudChunkStoreMemorySize"), CloudChunkStoreMemorySizeChunks, GEngineIni);
981 Объявляет — const bool bLoadedInstallSize = GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("InstallChunkStoreMemorySize"), InstallChunkStoreMemorySizeChunks, GEngineIni);
982 Если (bLoadedCloudSize || bLoadedInstallSize)
984   Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Outdated memory size limitations found: CloudChunkStoreMemorySize or InstallChunkStoreMemorySize. Assuming chunk size is 1MB.")
985   Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Use ChunkStoreMemorySizeMB and/or ChunkStoreMemoryHeadRoomMB.")
986   Объявляет — uint64 OldMemoryLimit = FMath::Max(CloudChunkStoreMemorySizeChunks + InstallChunkStoreMemorySizeChunks, 0);
987   Обновляет OldMemoryLimit операцией <<= с 20
988   Записывает в ChunkStoreMemoryLimit значение OldMemoryLimit
995 Объявляет — int32 ChunkStoreMemoryLimitMB = 0;
996 Если (GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkStoreMemorySizeMB"), ChunkStoreMemoryLimitMB, GEngineIni))
1000   Если (ChunkStoreMemoryLimitMB < 0)
1002     Записывает в ChunkStoreMemoryLimit значение ChunkStoreMemoryLimitDisabledSentinel
1004   Иначе
1006     Записывает в ChunkStoreMemoryLimit значение (uint64)ChunkStoreMemoryLimitMB << 20
1013 Объявляет — int32 ChunkStoreMemoryHeadRoomMB = 2000;
1014 Если (GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkStoreMemoryHeadRoomMB"), ChunkStoreMemoryHeadRoomMB, GEngineIni))
1016   Если (ChunkStoreMemoryHeadRoomMB < 0)
1019     Записывает в ChunkStoreMemoryHeadRoomMB значение -1
1021   Иначе
1021     Если (ChunkStoreMemoryHeadRoomMB < 500)
1023       Вызывает UE_LOGF(LogBuildPatchServices, Warning, "ChunkStoreMemoryHeadRoomMB too low (%d), using min (500)", ChunkStoreMemoryHeadRoomMB)
1024       Записывает в ChunkStoreMemoryHeadRoomMB значение 500
1030 Объявляет — FPlatformMemoryStats MemoryStats = FPlatformMemory::GetStats();
1031 Объявляет — uint64 AvailableMem = MemoryStats.AvailablePhysical;
1032 Если (ChunkStoreMemoryHeadRoomMB >= 0)
1034   Объявляет — uint64 RequestedHeadRoom = ((uint64)ChunkStoreMemoryHeadRoomMB << 20);
1036   Объявляет — uint64 ProposedChunkStoreMemoryLimit = ChunkStoreMemoryLimit;
1038   Если (RequestedHeadRoom < AvailableMem)
1040     Объявляет — uint64 MemoryStoreMem = AvailableMem - RequestedHeadRoom;
1041     Записывает в ProposedChunkStoreMemoryLimit значение MemoryStoreMem
1043   Иначе
1046     Если (ProposedChunkStoreMemoryLimit > AvailableMem)
1048       Записывает в ProposedChunkStoreMemoryLimit значение AvailableMem
1054   Если (ChunkStoreMemoryLimit != ChunkStoreMemoryLimitDisabledSentinel)
1056     Записывает в ChunkStoreMemoryLimit значение FMath::Max(ChunkStoreMemoryLimit, ProposedChunkStoreMemoryLimit)
1058   Иначе
1060     Записывает в ChunkStoreMemoryLimit значение ProposedChunkStoreMemoryLimit
1064 Если (ChunkStoreMemoryLimit == ChunkStoreMemoryLimitDisabledSentinel)
1066   Вызывает UE_LOGF(LogBuildPatchServices, Display, "ChunkStoreMemoryLimits are disabled")
1068 Иначе
1070   Вызывает UE_LOGF(LogBuildPatchServices, Display, "ChunkStoreMemoryLimits: %ls using headroom of %ls (%ls available memory, %ls used physical, %ls used virtual)", *FormatNumber(ChunkStoreMemoryLimit), ChunkStoreMemoryHeadRoomMB >= 0 ? *FormatNumber((uint64)ChunkStoreMemoryHeadRoomMB << 20) : TEXT("<disabled>"), *FormatNumber(AvailableMem), *FormatNumber(MemoryStats.UsedPhysical), *FormatNumber(MemoryStats.UsedVirtual) )
1079 Записывает в MaxMemoryBytes значение ChunkStoreMemoryLimit
1080 Записывает в Stats.MemoryLimitBytes значение MaxMemoryBytes
```

<a id="sym-1497141"></a>

## FChunkBackingStore::~FChunkBackingStore

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1083 · function

```
FChunkBackingStore::~FChunkBackingStore()
```

AST · строки 1083–1094

```
1085 Если (BackingStoreFileHandle.IsValid())
1087   Вызывает BackingStoreFileHandle.Reset()
1088   Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*BackingStoreFileName))
1090     Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Unable to delete disk backing store: %ls", *BackingStoreFileName)
1092   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "BackingStore Reads: %d Writes: %d", ReadCount, WriteCount)
```

<a id="sym-1497142"></a>

## FChunkBackingStore::SetDynamicDiskSpaceHeadroom

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1098 · function

```
void FChunkBackingStore::SetDynamicDiskSpaceHeadroom(uint64 InInstallationFreeSpaceRequired)
```

Выполняет присваивание InstallationFreeSpaceRequired из InInstallationFreeSpaceRequired. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1098–1101

```
1100 Записывает в InstallationFreeSpaceRequired значение InInstallationFreeSpaceRequired
```

<a id="sym-1497143"></a>

## FChunkBackingStore::DereserveHarvestingEntry

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1105 · function

```
bool FChunkBackingStore::DereserveHarvestingEntry(const FGuid & InGuid)
```

AST · строки 1105–1127

```
1107 Объявляет — FStoredChunk* StoredChunk = StoredChunks.Find(InGuid);
1108 Если (StoredChunk)
1110   Если (StoredChunk->bCommitted || StoredChunk->bBackedByDisk)
1112     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: deserve memory entry that's uncommitted or paged out! %ls, paged out = %d committed = %d", *WriteToString<40>(InGuid), StoredChunk->bBackedByDisk, StoredChunk->bCommitted)
1115     Возвращает false
1118   Обновляет CurrentMemoryLoad операцией -= с StoredChunk->ChunkData.Num()
1119   Вызывает StoredChunks.Remove(InGuid)
1121 Иначе
1123   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Cleared memory entry that doesn't exist! %ls", *WriteToString<40>(InGuid))
1124   Возвращает false
1126 Возвращает true
```

<a id="sym-1497144"></a>

## FChunkBackingStore::ReleaseEntry

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1131 · function

```
bool FChunkBackingStore::ReleaseEntry(const FGuid & InGuid)
```

AST · строки 1131–1143

```
1133 Объявляет — FStoredChunk* StoredChunk = StoredChunks.Find(InGuid);
1134 Если (StoredChunk)
1136   Возвращает ReleaseEntryInternal(InGuid, StoredChunk)
1138 Иначе
1140   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Releasing memory entry that doesn't exist! %ls", *WriteToString<40>(InGuid))
1141   Возвращает false
```

<a id="sym-1497145"></a>

## FChunkBackingStore::CommitAndReleaseEntry

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1147 · function

```
bool FChunkBackingStore::CommitAndReleaseEntry(const FGuid & InGuid)
```

AST · строки 1147–1165

```
1149 Объявляет — FStoredChunk* StoredChunk = StoredChunks.Find(InGuid);
1150 Если (StoredChunk)
1152   Если (StoredChunk->bCommitted)
1154     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Committing memory entry that is already committed! %ls", *WriteToString<40>(InGuid))
1155     Возвращает false
1157   Записывает в StoredChunk->bCommitted значение true
1158   Возвращает ReleaseEntryInternal(InGuid, StoredChunk)
1160 Иначе
1162   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Committed memory entry that doesn't exist! %ls", *WriteToString<40>(InGuid))
1163   Возвращает false
```

<a id="sym-1497146"></a>

## FChunkBackingStore::LockEntry

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1169 · function

```
bool FChunkBackingStore::LockEntry(const FGuid & InGuid)
```

AST · строки 1169–1182

```
1171 Объявляет — FStoredChunk* StoredChunk = StoredChunks.Find(InGuid);
1172 Если (!StoredChunk)
1174   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: locking memory entry that doesn't exist! %ls", *WriteToString<40>(InGuid))
1175   Возвращает false
1177 Иначе
1179   Операция — StoredChunk->LockCount++
1181 Возвращает true
```

<a id="sym-1497147"></a>

## FChunkBackingStore::ReserveAndLockEntry

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1186 · function

```
FMutableMemoryView FChunkBackingStore::ReserveAndLockEntry(const FGuid & InGuid,uint32 InChunkSize,int32 LastUsageIndex)
```

AST · строки 1186–1288

```
1192 Объявляет — int32 CurrentUsageIndex = ParentConstructor->ChunkReferenceTracker->GetCurrentUsageIndex();
1194 Если (MaxMemoryBytes != ChunkStoreMemoryLimitDisabledSentinel)
1196   Цикл с условием — while (CurrentMemoryLoad + InChunkSize > MaxMemoryBytes)
1203     Объявляет — int32 FarthestNextUsage = -1;
1204     Объявляет — FGuid EvictGuid;
1205     Перебор — for (TPair<FGuid, FStoredChunk>& Pair : StoredChunks)
1207       Объявляет — FStoredChunk& Chunk = Pair.Value;
1209       Если (Chunk.LockCount || // Actively in use - don't evict. !Chunk.ChunkData.Num())
1212         Переходит к следующей итерации — continue;
1215       Если (Chunk.NextUsageIndex < CurrentUsageIndex)
1217         Записывает в Chunk.NextUsageIndex значение ParentConstructor->ChunkReferenceTracker->GetNextUsageForChunk(Pair.Key, Chunk.LastUsageIndex)
1220       Если (Chunk.NextUsageIndex > FarthestNextUsage)
1222         Записывает в FarthestNextUsage значение Pair.Value.NextUsageIndex
1223         Записывает в EvictGuid значение Pair.Key
1227     Если (FarthestNextUsage == -1)
1249       Выходит из ближайшего цикла или switch — break;
1251     Иначе
1253       Если (!PageOut(EvictGuid))
1255         Возвращает FMutableMemoryView()
1260 Объявляет — FStoredChunk& StoredChunk = StoredChunks.FindOrAdd(InGuid);
1266 Если (StoredChunk.ChunkData.Num())
1268   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency failure: Reserving read space for a chunk already in memory: %ls", *WriteToString<40>(InGuid))
1269   Возвращает FMutableMemoryView()
1271 Иначе
1273   Записывает в StoredChunk.LastUsageIndex значение LastUsageIndex
1274   Записывает в StoredChunk.bCommitted значение false
1275   Вызывает StoredChunk.ChunkData.AddUninitialized(InChunkSize)
1276   Записывает в StoredChunk.ChunkSize значение InChunkSize
1277   Записывает в StoredChunk.LockCount значение 1
1278   Обновляет CurrentMemoryLoad операцией += с InChunkSize
1279   Если (CurrentMemoryLoad > PeakMemoryLoad)
1281     Записывает в PeakMemoryLoad значение CurrentMemoryLoad
1282     Записывает в Stats.MemoryPeakUsageBytes значение PeakMemoryLoad
1286 Объявляет — FMutableMemoryView ChunkBuffer(StoredChunk.ChunkData.GetData(), StoredChunk.ChunkData.Num());
1287 Возвращает ChunkBuffer
```

<a id="sym-1497148"></a>

## FChunkBackingStore::CheckRetirements

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1292 · function

```
bool FChunkBackingStore::CheckRetirements(int32 CurrentUsageIndex)
```

AST · строки 1292–1340

```
1296 Объявляет — TArray<FGuid, TInlineAllocator<6>> GuidsToDelete;
1298 Перебор — for (TPair<FGuid, FStoredChunk>& Pair : StoredChunks)
1300   Если (Pair.Value.LastUsageIndex < CurrentUsageIndex)
1302     Вызывает GuidsToDelete.Add(Pair.Key)
1306 Перебор — for (FGuid& ToDelete : GuidsToDelete)
1308   Объявляет — FStoredChunk* Chunk = StoredChunks.Find(ToDelete);
1309   Если (Chunk->bBackedByDisk)
1311     Если (!ReleaseBackingStoreEntry(ToDelete, *Chunk))
1313       Возвращает false
1317   Если (Chunk->LockCount)
1319     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Retiring memory entry with lock count! %ls %d", *WriteToString<40>(ToDelete), Chunk->LockCount)
1320     Возвращает false
1323   Если (Chunk->ChunkData.Num())
1325     Если (!Chunk->bCommitted)
1327       Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Retiring memory entry that never got committed! %ls", *WriteToString<40>(ToDelete))
1328       Возвращает false
1331     Обновляет CurrentMemoryLoad операцией -= с Chunk->ChunkSize
1334   Вызывает StoredChunks.Remove(ToDelete)
1336   Вызывает ParentConstructor->SetChunkLocation(ToDelete, EConstructorChunkLocation::Retired)
1339 Возвращает true
```

<a id="sym-1497149"></a>

## FChunkBackingStore::CreateRequest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1346 · function

```
FRequestProcessFn FChunkBackingStore::CreateRequest(const FGuid & DataId,FMutableMemoryView DestinationBuffer,void * UserPtr,FChunkRequestCompleteDelegate CompleteFn)
```

AST · строки 1346–1403

```
1349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BackingStoreRead)
1351 Объявляет — bool bSuccess = true;
1354 Объявляет — FStoredChunk* StoredChunk = StoredChunks.Find(DataId);
1355 Записывает в bSuccess значение StoredChunk != nullptr
1357 Если (bSuccess && !StoredChunk->bBackedByDisk)
1359   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Trying to page in a chunk that isn't paged out! %ls", *WriteToString<40>(DataId))
1360   Записывает в bSuccess значение false
1363 Объявляет — FBackingStoreUsedSpan* UsedEntry = nullptr;
1364 Если (bSuccess)
1366   Записывает в UsedEntry значение UsedDiskSpans.Find(DataId)
1367   Если (!UsedEntry)
1369     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Backing store entry not found for paged out chunk! %ls", *WriteToString<40>(DataId))
1370     Записывает в bSuccess значение false
1374 Если (bSuccess)
1376   Операция — ReadCount++
1377   Вызывает BackingStoreFileHandle->Seek(UsedEntry->Offset())
1378   Если (!BackingStoreFileHandle->Read((uint8*)DestinationBuffer.GetData(), DestinationBuffer.GetSize()))
1380     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Backing store page-in failed read! %ls", *WriteToString<40>(DataId))
1381     Записывает в bSuccess значение false
1385 Если (bSuccess)
1387   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BSR_Hash)
1388   Если (FXxHash64::HashBuffer(DestinationBuffer) != UsedEntry->Hash)
1390     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency Failure: Backing store page-in failed hash check! %ls", *WriteToString<40>(DataId))
1391     Записывает в bSuccess значение false
1395 Если (!bSuccess)
1397   Операция — Stats.DiskLoadFailureCount++
1400 Операция — Stats.DiskChunkLoadCount++
1401 Вызывает CompleteFn.Execute(DataId, false, !bSuccess, UserPtr)
1402 Возвращает [](bool) { return; }
```

<a id="sym-1497150"></a>

## FChunkBackingStore::CreateRequest::__anon54c3c6a00102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1402 · function

```
FChunkBackingStore::CreateRequest::__anon54c3c6a00102(bool)
```

Лямбда AST · строки 1402–1402

```
1402 Захват лямбды — []
1402 Завершает вызов без значения
```

<a id="sym-1497151"></a>

## FChunkBackingStore::CheckNoLocks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1407 · function

```
bool FChunkBackingStore::CheckNoLocks(bool bIsHarvest)
```

AST · строки 1407–1427

```
1409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BackingStore_CheckNoLocks)
1411 Объявляет — bool bSuccess = true;
1412 Перебор — for (TPair<FGuid, FStoredChunk>& Chunk : StoredChunks)
1414   Если (Chunk.Value.LockCount)
1416     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Chunk %ls locked with count %d after %ls!", *WriteToString<40>(Chunk.Key), Chunk.Value.LockCount, bIsHarvest ? TEXT("harvest") : TEXT("file completion"))
1417     Записывает в bSuccess значение false
1421 Если (bSuccess)
1423   Записывает в bSuccess значение ConsistencyCheck()
1426 Возвращает bSuccess
```

<a id="sym-1497152"></a>

## FChunkBackingStore::GetChunkUnavailableAt

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1431 · function

```
int32 FChunkBackingStore::GetChunkUnavailableAt(const FGuid & DataId) const
```

AST · строки 1431–1431

```
1431 Возвращает TNumericLimits<int32>::Max()
```

<a id="sym-1497153"></a>

## FChunkBackingStore::GetViewForChunk

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1433 · function

```
FMemoryView FChunkBackingStore::GetViewForChunk(const FGuid & DataId) const
```

AST · строки 1433–1442

```
1435 Объявляет — FStoredChunk const* StoredChunk = StoredChunks.Find(DataId);
1436 Если (!StoredChunk)
1438   Возвращает FMemoryView()
1441 Возвращает FMemoryView(StoredChunk->ChunkData.GetData(), StoredChunk->ChunkData.Num())
```

<a id="sym-1497154"></a>

## FBuildPatchFileConstructor::FBuildPatchFileConstructor

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1447 · function

```
FBuildPatchFileConstructor::FBuildPatchFileConstructor(FFileConstructorConfig InConfiguration,IFileSystem * InFileSystem,IConstructorChunkDbChunkSource * InChunkDbChunkSource,IConstructorCloudChunkSource * InCloudChunkSource,IConstructorInstallChunkSource * InInstallChunkSource,IChunkReferenceTracker * InChunkReferenceTracker,IInstallerError * InInstallerError,IInstallerAnalytics * InInstallerAnalytics,IMessagePump * InMessagePump,IFileConstructorStat * InFileConstructorStat,TMap<FGuid,EConstructorChunkLocation> && InChunkLocations)
```

AST · строки 1447–1676

```
1452 Инициализирует — : Configuration(MoveTemp(InConfiguration)) , bIsDownloadStarted(false) , bInitialDiskSizeCheck(false) , bIsPaused(false) , bShouldAbort(false) , FileSystem(InFileSystem) , ChunkDbSource(InChunkDbChunkSource) , InstallSource(InInstallChunkSource) , CloudSource(InCloudChunkSource) , ChunkLocations(MoveTemp(InChunkLocations)) , ChunkReferenceTracker(InChunkReferenceTracker) , InstallerError(InInstallerError) , InstallerAnalytics(InInstallerAnalytics) , MessagePump(InMessagePump) , FileConstructorStat(InFileConstructorStat) , TotalJobSize(0) , ByteProcessed(0) , RequiredDiskSpace(0) , AvailableDiskSpace(0)
1472 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileConstructor_ctor)
1474 Записывает в bStallWhenFileSystemThrottled значение bCVarStallWhenFileSystemThrottled
1475 Если (Configuration.StallWhenFileSystemThrottled.IsSet())
1477   Вызывает UE_LOGF(LogBuildPatchServices, Display, "Overridding StallWhenFileSystemThrottled to: %d, cvar was %d", Configuration.StallWhenFileSystemThrottled.GetValue(), bStallWhenFileSystemThrottled)
1478   Записывает в bStallWhenFileSystemThrottled значение Configuration.StallWhenFileSystemThrottled.GetValue()
1481 Записывает в bAllowMultipleFilesInFlight значение bCVarAllowMultipleFilesInFlight
1483 Вызывает BackingStore.Reset(new FChunkBackingStore(this, Configuration.InstallDirectory, BackingStoreStats))
1486 Вызывает ConstructionList.Reserve(Configuration.ConstructList.Num())
1489 Объявляет — int32 CurrentPosition = 0;
1490 Вызывает FileCompletionPositions.Reserve(Configuration.ConstructList.Num())
1495 Объявляет — TMap<FString, int32> FileRetirementPositions;
1497 Перебор — for (const FString& FileToConstructName : Configuration.ConstructList)
1499   Объявляет — const FFileManifest* FileManifest = Configuration.ManifestSet->GetNewFileManifest(FileToConstructName);
1501   Объявляет — FFileToConstruct FileToConstruct;
1502   Записывает в FileToConstruct.FileManifest значение FileManifest
1509   Если (FileManifest)
1511     Если (Configuration.bUseSHA1StageFilenames)
1513       Вызывает FBuildPatchUtils::SHAToBase32(FileManifest->SHA1Hash, FileToConstruct.StagingFilename)
1515     Иначе
1517       Записывает в FileToConstruct.StagingFilename значение FileToConstructName
1519     Обновляет TotalJobSize операцией += с FileManifest->FileSize
1522     Объявляет — int32 AdvanceCount = FileManifest->ChunkParts.Num();
1523     Обновляет CurrentPosition операцией += с AdvanceCount
1526   Вызывает FileCompletionPositions.Add(CurrentPosition)
1527   Вызывает FileRetirementPositions.Add(FileToConstructName, CurrentPosition)
1528   Вызывает ConstructionList.Add(MoveTemp(FileToConstruct))
1532 Объявляет — bool bHasInstallSource = false;
1533 Если (InstallSource)
1535   Вызывает InstallSource->SetFileRetirementPositions(MoveTemp(FileRetirementPositions))
1537   Если (InstallSource->GetAvailableChunks().Num() != 0)
1539     Записывает в bHasInstallSource значение true
1549     Объявляет — TMap<FStringView, int32> FileToIndexMap;
1550     Вызывает FileToIndexMap.Reserve(Configuration.ConstructList.Num())
1551     Цикл — for (int32 FileConstructIndex = 0; FileConstructIndex < Configuration.ConstructList.Num(); FileConstructIndex++)
1554       Вызывает FileToIndexMap.Add(Configuration.ConstructList[FileConstructIndex], FileConstructIndex)
1557     Цикл — for (int32 FileConstructIndex = 0; FileConstructIndex < Configuration.ConstructList.Num(); FileConstructIndex++)
1559       Объявляет — FFileToConstruct& FileToConstruct = ConstructionList[FileConstructIndex];
1560       Если (!FileToConstruct.FileManifest)
1562         Переходит к следующей итерации — continue;
1565       Перебор — for (const FChunkPart& ChunkPart : FileToConstruct.FileManifest->ChunkParts)
1567         Объявляет — EConstructorChunkLocation ChunkLocation = ChunkLocations[ChunkPart.Guid];
1568         Если (ChunkLocation == EConstructorChunkLocation::Install)
1570           Вызывает InstallSource->EnumerateFilesForChunk(ChunkPart.Guid, [FileConstructIndex, &FileToIndexMap, &FileToConstruct, NormalizedInstallDirectory = &Configuration.InstallDirectory](const FString& ChunkNormalizedInstallDirectory, const FString& NormalizedFilenameContainingChunk) { if (*NormalizedInstallDirectory != ChunkNormalizedInstallDirectory) { // We aren't affecting that install source so it's not a dependency. return; } const int32* DependentFileIndexPtr = FileToIndexMap.Find(NormalizedFilenameContainingChunk); if (DependentFileIndexPtr) { int32 DependentFileIndex = *DependentFileIndexPtr; // If the file is constructed before us then we can't start until it's ready. // We only care about the latest file. if (DependentFileIndex < FileConstructIndex) { FileToConstruct.LatestDependentInstallSource = FMath::Max(FileToConstruct.LatestDependentInstallSource, DependentFileIndex); } } } )
1595       Если (FileToConstruct.LatestDependentInstallSource >= 0)
1597         Вызывает UE_LOGF(LogBuildPatchServices, Display, "File: %ls can't start until %ls finishes", *Configuration.ConstructList[FileConstructIndex], *Configuration.ConstructList[FileToConstruct.LatestDependentInstallSource])
1608 Записывает в bHasChunkDbSource значение ChunkDbSource->GetAvailableChunks().Num() != 0
1611 Перебор — for (int8& ThreadAssignment : ThreadAssignments)
1613   Записывает в ThreadAssignment значение -1
1615 Записывает в WriteThreadIndex значение -1
1617 Объявляет — bool bSpawnAdditionalIOThreads = Configuration.bDefaultSpawnAdditionalIOThreads;
1618 Если (GConfig->GetBool(TEXT("Portal.BuildPatch"), TEXT("ConstructorSpawnAdditionalIOThreads"), bSpawnAdditionalIOThreads, GEngineIni))
1620   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Got INI ConstructorSpawnAdditionalIOThreads = %d", bSpawnAdditionalIOThreads)
1623 Если (Configuration.SpawnAdditionalIOThreads.IsSet())
1625   Записывает в bSpawnAdditionalIOThreads значение Configuration.SpawnAdditionalIOThreads.Get(bSpawnAdditionalIOThreads)
1626   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Got override ConstructorSpawnAdditionalIOThreads = %d", bSpawnAdditionalIOThreads)
1633 Объявляет — int32 ThreadCount = 0;
1634 Если (bSpawnAdditionalIOThreads)
1636   Если (!Configuration.bInstallToMemory && !Configuration.bConstructInMemory)
1638     Записывает в WriteThreadIndex значение 0
1639     Операция — ThreadCount++
1642   Если (bHasInstallSource)
1644     Записывает в ThreadAssignments[EConstructorChunkLocation::Install] значение ThreadCount
1645     Операция — ThreadCount++
1647   Если (bHasChunkDbSource)
1649     Записывает в ThreadAssignments[EConstructorChunkLocation::ChunkDb] значение ThreadCount
1650     Операция — ThreadCount++
1654 Записывает в WakeUpDispatchThreadEvent значение FPlatformProcess::GetSynchEventFromPool()
1655 Вызывает CloudSource->SetWakeupFunction([WakeUpDispatchThreadEvent = WakeUpDispatchThreadEvent]() { WakeUpDispatchThreadEvent->Trigger(); } )
1662 Вызывает Threads.SetNum(ThreadCount)
1663 Вызывает ThreadWakeups.SetNum(ThreadCount)
1664 Вызывает ThreadCompleteEvents.SetNum(ThreadCount)
1665 Вызывает ThreadJobPostingLocks.SetNum(ThreadCount)
1666 Вызывает ThreadJobPostings.SetNum(ThreadCount)
1668 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < ThreadCount; ThreadIndex++)
1670   Записывает в Threads[ThreadIndex] значение Configuration.SharedContext->CreateThread()
1671   Записывает в ThreadWakeups[ThreadIndex] значение FPlatformProcess::GetSynchEventFromPool()
1672   Записывает в ThreadCompleteEvents[ThreadIndex] значение FPlatformProcess::GetSynchEventFromPool()
1674   Вызывает Threads[ThreadIndex]->RunTask([this, ThreadIndex]() { GenericThreadFn(ThreadIndex); })
```

<a id="sym-1497155"></a>

## FBuildPatchFileConstructor::FBuildPatchFileConstructor::__anon54c3c6a00202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1571 · function

```
FBuildPatchFileConstructor::FBuildPatchFileConstructor::__anon54c3c6a00202(const FString& ChunkNormalizedInstallDirectory, const FString& NormalizedFilenameContainingChunk)
```

Лямбда AST · строки 1571–1590

```
1570 Захват лямбды — [FileConstructIndex, &FileToIndexMap, &FileToConstruct, NormalizedInstallDirectory = &Configuration.InstallDirectory]
1572 Если (*NormalizedInstallDirectory != ChunkNormalizedInstallDirectory)
1575   Завершает вызов без значения
1578 Объявляет — const int32* DependentFileIndexPtr = FileToIndexMap.Find(NormalizedFilenameContainingChunk);
1579 Если (DependentFileIndexPtr)
1581   Объявляет — int32 DependentFileIndex = *DependentFileIndexPtr;
1585   Если (DependentFileIndex < FileConstructIndex)
1587     Записывает в FileToConstruct.LatestDependentInstallSource значение FMath::Max(FileToConstruct.LatestDependentInstallSource, DependentFileIndex)
```

<a id="sym-1497156"></a>

## FBuildPatchFileConstructor::FBuildPatchFileConstructor::__anon54c3c6a00302

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1656 · function

```
FBuildPatchFileConstructor::FBuildPatchFileConstructor::__anon54c3c6a00302()
```

Лямбда AST · строки 1656–1658

```
1655 Захват лямбды — [WakeUpDispatchThreadEvent = WakeUpDispatchThreadEvent]
1657 Вызывает WakeUpDispatchThreadEvent->Trigger()
```

<a id="sym-1497157"></a>

## FBuildPatchFileConstructor::FBuildPatchFileConstructor::__anon54c3c6a00402

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1674 · function

```
FBuildPatchFileConstructor::FBuildPatchFileConstructor::__anon54c3c6a00402()
```

Лямбда AST · строки 1674–1674

```
1674 Захват лямбды — [this, ThreadIndex]
1674 Вызывает GenericThreadFn(ThreadIndex)
```

<a id="sym-1497158"></a>

## FBuildPatchFileConstructor::~FBuildPatchFileConstructor

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1678 · function

```
FBuildPatchFileConstructor::~FBuildPatchFileConstructor()
```

AST · строки 1678–1698

```
1681 Вызывает Abort()
1684 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < Threads.Num(); ThreadIndex++)
1686   Вызывает ThreadCompleteEvents[ThreadIndex]->Wait()
1689 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < Threads.Num(); ThreadIndex++)
1691   Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadWakeups[ThreadIndex])
1692   Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadCompleteEvents[ThreadIndex])
1693   Вызывает Configuration.SharedContext->ReleaseThread(Threads[ThreadIndex])
1696 Вызывает FPlatformProcess::ReturnSynchEventToPool(WakeUpDispatchThreadEvent)
1697 Записывает в WakeUpDispatchThreadEvent значение nullptr
```

<a id="sym-1497159"></a>

## FBuildPatchFileConstructor::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1700 · function

```
void FBuildPatchFileConstructor::SetPaused(bool bInIsPaused)
```

AST · строки 1700–1709

```
1702 Объявляет — bool bWasPaused = bIsPaused.AtomicSet(bInIsPaused);
1703 Если (bWasPaused && !bInIsPaused)
1707   Вызывает WakeUpDispatchThreadEvent->Trigger()
```

<a id="sym-1497160"></a>

## FBuildPatchFileConstructor::Abort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1711 · function

```
void FBuildPatchFileConstructor::Abort()
```

AST с фрагментами · строки 1711–1730

```
1713 Объявляет — bool bAlreadyAborted = bShouldAbort.AtomicSet(true);
1715 Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Issuing abort (previously aborted: %d)", bAlreadyAborted)
1717 Если (bAlreadyAborted)
1719   Завершает вызов без значения
1723 Вызывает WakeUpDispatchThreadEvent->Trigger()
1725 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < Threads.Num(); ThreadIndex++)
1727   Вызывает ThreadWakeups[ThreadIndex]->Trigger()
```

<a id="sym-1497161"></a>

## FBuildPatchFileConstructor::SetChunkLocation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1732 · function

```
void FBuildPatchFileConstructor::SetChunkLocation(const FGuid & InGuid,EConstructorChunkLocation InNewLocation)
```

AST · строки 1732–1763

```
1742 Объявляет — FRWScopeLock ChunkLock(ChunkLocationsLock, SLT_Write);
1743 Объявляет — EConstructorChunkLocation* Location = ChunkLocations.Find(InGuid);
1744 Если (!Location)
1746   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Consistency failure: setting chunk location for non existent chunk %ls", *WriteToString<40>(InGuid))
1748 Иначе
1750   Если (*Location != EConstructorChunkLocation::Cloud && InNewLocation == EConstructorChunkLocation::Cloud)
1753     Объявляет — uint64 ChunkSize = Configuration.ManifestSet->GetDownloadSize(InGuid);
1755     Вызывает UE_LOGF(LogBuildPatchServices, VeryVerbose, "Migrating chunk to cloud: %ls, %llu bytes", *WriteToString<40>(InGuid), ChunkSize)
1757     Обновляет DownloadRequirement операцией += с ChunkSize
1758     Вызывает CloudSource->PostRequiredByteCount(DownloadRequirement)
1761   Записывает в *Location значение InNewLocation
```

<a id="sym-1497162"></a>

## FBuildPatchFileConstructor::QueueGenericThreadTask

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1765 · function

```
void FBuildPatchFileConstructor::QueueGenericThreadTask(int32 ThreadIndex,IConstructorChunkSource::FRequestProcessFn && Task)
```

AST · строки 1765–1790

```
1768 Если (ThreadIndex == -1 || ThreadIndex >= Threads.Num())
1770   Вызывает Task(false)
1771   Вызывает WakeUpDispatchThreadEvent->Trigger()
1772   Завершает вызов без значения
1775 Объявляет — bool bPosted = false;
1776 Вызывает ThreadJobPostingLocks[ThreadIndex].Lock()
1777 Если (!bShouldAbort)
1779   Вызывает ThreadJobPostings[ThreadIndex].Add(MoveTemp(Task))
1780   Записывает в bPosted значение true
1782 Вызывает ThreadJobPostingLocks[ThreadIndex].Unlock()
1783 Вызывает ThreadWakeups[ThreadIndex]->Trigger()
1785 Если (!bPosted)
1788   Вызывает Task(true)
```

<a id="sym-1497163"></a>

## FBuildPatchFileConstructor::GenericThreadFn

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1793 · function

```
void FBuildPatchFileConstructor::GenericThreadFn(int32 ThreadIndex)
```

AST · строки 1793–1816

```
1795 Объявляет — bool bLastShouldAbort = false;
1796 Тело цикла — do
1798   Вызывает ThreadWakeups[ThreadIndex]->Wait()
1800   Объявляет — TArray<IConstructorChunkSource::FRequestProcessFn> GrabbedJobs;
1802   Объявляет — const UE::TScopeLock Lock(ThreadJobPostingLocks[ThreadIndex]);
1803   Записывает в GrabbedJobs значение MoveTemp(ThreadJobPostings[ThreadIndex])
1806   Записывает в bLastShouldAbort значение bShouldAbort
1807   Перебор — for (const IConstructorChunkSource::FRequestProcessFn& Job : GrabbedJobs)
1809     Вызывает Job(bLastShouldAbort)
1812   Вызывает WakeUpDispatchThreadEvent->Trigger()
1796 Условие продолжения — (!bLastShouldAbort)
1815 Вызывает ThreadCompleteEvents[ThreadIndex]->Trigger()
```

<a id="sym-1497164"></a>

## FBuildPatchFileConstructor::ChunkHarvestCompletedFn

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1827 · function

```
void FBuildPatchFileConstructor::ChunkHarvestCompletedFn(const FGuid & Guid,bool bAborted,bool bFailedToRead,void * UserPtr)
```

AST · строки 1827–1841

```
1829 Если (bFailedToRead)
1833   Вызывает SetChunkLocation(Guid, EConstructorChunkLocation::Cloud)
1836 Объявляет — FChunkHarvestContext* HarvestContext = (FChunkHarvestContext*)UserPtr;
1837 Если (HarvestContext->PendingHarvestRequests.fetch_add(-1, std::memory_order_acq_rel) == 1)
1839   Вызывает HarvestContext->HarvestsCompleteLock.Unlock()
```

<a id="sym-1497165"></a>

## FBuildPatchFileConstructor::HarvestChunksForCompletedFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 1843 · function

```
bool FBuildPatchFileConstructor::HarvestChunksForCompletedFile(const FString & InstallationDirectory,const FString & FilenameInManifest)
```

AST · строки 1843–2001

```
1845 Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Harvesting source: %ls / %ls", *InstallationDirectory, *FilenameInManifest)
1847 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Harvest)
1851 Объявляет — TSet<FGuid> FileChunks;
1852 Вызывает InstallSource->GetChunksForFile(InstallationDirectory, FilenameInManifest, FileChunks)
1854 Операция — struct FNeededChunk { FGuid Id; int32 LastUsageIndex; int32 NextUsageIndex; int32 ChunkSize; }
1862 Объявляет — TArray<FNeededChunk> ChunksFromFileWeNeed;
1865 Объявляет — FRWScopeLock ChunkLock(ChunkLocationsLock, SLT_ReadOnly);
1868 Объявляет — int32 CurrentUsageIndex = ChunkReferenceTracker->GetCurrentUsageIndex();
1869 Перебор — for (const FGuid& FileChunk : FileChunks)
1871   Объявляет — EConstructorChunkLocation* Location = ChunkLocations.Find(FileChunk);
1872   Если (Location && *Location == EConstructorChunkLocation::Install)
1874     Объявляет — int32 LastUsageIndex = 0;
1875     Объявляет — int32 NextUsageIndex = ChunkReferenceTracker->GetNextUsageForChunk(FileChunk, LastUsageIndex);
1877     Если (NextUsageIndex == -1 || LastUsageIndex < CurrentUsageIndex)
1881       Записывает в *Location значение EConstructorChunkLocation::Retired
1882       Переходит к следующей итерации — continue;
1885     Объявляет — int32 ChunkSize = Configuration.ManifestSet->GetChunkInfo(FileChunk)->DataSizeUncompressed;
1887     Вызывает ChunksFromFileWeNeed.Add({FileChunk, LastUsageIndex, NextUsageIndex, ChunkSize})
1892 Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "    Chunks Needed: %d", ChunksFromFileWeNeed.Num())
1893 Если (ChunksFromFileWeNeed.Num() == 0)
1895   Возвращает true
1910 Вызывает Algo::SortBy(ChunksFromFileWeNeed, &FNeededChunk::NextUsageIndex, TGreater<int32>())
1912 Объявляет — constexpr int32 HarvestBatchSize = 16 << 20;
1914 Объявляет — bool bHarvestSuccess = true;
1915 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < ChunksFromFileWeNeed.Num();)
1917   Объявляет — int32 BatchSize = 0;
1918   Объявляет — int32 ChunkEndIndex = ChunkIndex + 1;
1919   Цикл — for (; ChunkEndIndex < ChunksFromFileWeNeed.Num(); ChunkEndIndex++)
1921     Если (BatchSize + ChunksFromFileWeNeed[ChunkEndIndex].ChunkSize > HarvestBatchSize)
1923       Выходит из ближайшего цикла или switch — break;
1925     Обновляет BatchSize операцией += с ChunksFromFileWeNeed[ChunkEndIndex].ChunkSize
1928   Объявляет — FChunkHarvestContext ChunkHarvestContext;
1929   Вызывает ChunkHarvestContext.HarvestsCompleteLock.Lock()
1930   Вызывает ChunkHarvestContext.PendingHarvestRequests.store(ChunkEndIndex - ChunkIndex, std::memory_order_release)
1931   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "    Harvesting %d chunks", ChunkEndIndex - ChunkIndex)
1932   Цикл — for (int32 DispatchIndex = ChunkIndex; DispatchIndex < ChunkEndIndex; DispatchIndex++)
1934     Объявляет — FNeededChunk& Chunk = ChunksFromFileWeNeed[DispatchIndex];
1936     Вызывает SetChunkLocation(Chunk.Id, EConstructorChunkLocation::Memory)
1938     Объявляет — FMutableMemoryView Destination = BackingStore->ReserveAndLockEntry(Chunk.Id, Chunk.ChunkSize, Chunk.LastUsageIndex);
1939     Если (Destination.GetSize() == 0)
1943       Вызывает ChunkHarvestCompletedFn(Chunk.Id, false, false, &ChunkHarvestContext)
1944       Записывает в bHarvestSuccess значение false
1947     Объявляет — IConstructorChunkSource::FRequestProcessFn HarvestFn = InstallSource->CreateRequest(Chunk.Id, Destination, &ChunkHarvestContext, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateRaw(this, &FBuildPatchFileConstructor::ChunkHarvestCompletedFn));
1950     Вызывает HarvestFn(false)
1955   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HarvestWait)
1956   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "    Waiting...")
1957   Вызывает ChunkHarvestContext.HarvestsCompleteLock.Lock()
1958   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "    Done.")
1961   Если (bHarvestSuccess)
1964     Объявляет — FRWScopeLock ChunkLock(ChunkLocationsLock, SLT_ReadOnly);
1966     Цикл — for (int32 DispatchIndex = ChunkIndex; DispatchIndex < ChunkEndIndex; DispatchIndex++)
1970       Если (ChunkLocations[ChunksFromFileWeNeed[DispatchIndex].Id] == EConstructorChunkLocation::Cloud)
1972         Если (!BackingStore->DereserveHarvestingEntry(ChunksFromFileWeNeed[DispatchIndex].Id))
1974           Записывает в bHarvestSuccess значение false
1977       Иначе
1979         Если (!BackingStore->CommitAndReleaseEntry(ChunksFromFileWeNeed[DispatchIndex].Id))
1981           Записывает в bHarvestSuccess значение false
1987   Если (bHarvestSuccess && !bAllowMultipleFilesInFlight)
1989     Записывает в bHarvestSuccess значение BackingStore->CheckNoLocks(true)
1992   Записывает в ChunkIndex значение ChunkEndIndex
1994   Если (bShouldAbort || !bHarvestSuccess)
1996     Выходит из ближайшего цикла или switch — break;
2000 Возвращает bHarvestSuccess
```

<a id="sym-1497166"></a>

## FBuildPatchFileConstructor::Run

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2003 · function

```
void FBuildPatchFileConstructor::Run()
```

AST · строки 2003–2144

```
2005 Вызывает FileConstructorStat->OnTotalRequiredUpdated(TotalJobSize)
2011 Объявляет — TMap<uint32, int32> WindowSizes;
2014 Записывает в DownloadRequirement значение 0
2015 Перебор — for (const TPair<FGuid, EConstructorChunkLocation>& ChunkLocation : ChunkLocations)
2017   Объявляет — FChunkInfo const* ChunkInfo = Configuration.ManifestSet->GetChunkInfo(ChunkLocation.Key);
2018   Операция — WindowSizes.FindOrAdd(ChunkInfo->DataSizeUncompressed)++
2020   Если (ChunkLocation.Value == EConstructorChunkLocation::Cloud)
2022     Обновляет DownloadRequirement операцией += с ChunkInfo->FileSize
2025 Вызывает CloudSource->PostRequiredByteCount(DownloadRequirement)
2028 Записывает в ExpectedChunkSize значение 0
2029 Объявляет — int32 LargestWindowCount = 0;
2030 Перебор — for (TPair<uint32, int32>& Entry : WindowSizes)
2032   Если (Entry.Value > LargestWindowCount)
2034     Записывает в LargestWindowCount значение Entry.Value
2035     Записывает в ExpectedChunkSize значение Entry.Key
2039 Если (ExpectedChunkSize)
2041   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Expected chunk size: %d count %d", ExpectedChunkSize, LargestWindowCount)
2043 Иначе
2045   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Can't find largest chunk size, using 1MB")
2046   Записывает в ExpectedChunkSize значение 1 << 20
2052 Объявляет — bool bResumeEnabled = true;
2053 Если (!Configuration.ManifestSet->ContainsUpdate())
2055   Объявляет — int64 DisableResumeBelowBytes = ((int64)Configuration.DisableResumeBelowMB.Get(CVarDisableResumeBelowMB)) << 20;
2056   Если (DisableResumeBelowBytes > TotalJobSize)
2058     Вызывает UE_LOGF(LogBuildPatchServices, Log, "Disabling resume: JobSize = %ls, Disable = %ls, from %ls", *FormatNumber(TotalJobSize), *FormatNumber(DisableResumeBelowBytes), Configuration.DisableResumeBelowMB.IsSet() ? TEXT("config") : TEXT("cvar"))
2059     Записывает в bResumeEnabled значение false
2063 Если (Configuration.bInstallToMemory)
2065   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Disabling resume: install to memory")
2066   Записывает в bResumeEnabled значение false
2069 Объявляет — const FString ResumeDataFilename = Configuration.MetaDirectory / TEXT("$resumeData");
2070 Объявляет — FResumeData ResumeData(FileSystem, Configuration.ManifestSet, Configuration.StagingDirectory, ResumeDataFilename);
2072 Если (bResumeEnabled)
2074   Вызывает IFileManager::Get().MakeDirectory(*Configuration.MetaDirectory)
2077   Объявляет — const FString LegacyResumeDataFilename = Configuration.StagingDirectory / TEXT("$resumeData");
2078   Объявляет — const bool bHasLegacyResumeData = FileSystem->FileExists(*LegacyResumeDataFilename);
2080   Если (bHasLegacyResumeData)
2082     Вызывает FileSystem->MoveFile(*ResumeDataFilename, *LegacyResumeDataFilename)
2085   Вызывает ResumeData.InitResume()
2088   Если (ResumeData.bHasResumeData)
2090     Если (!Configuration.bUseSHA1StageFilenames)
2092       Перебор — for (const FString& FileToConstruct : Configuration.ConstructList)
2094         Объявляет — const bool bFileIncompatible = ResumeData.CheckFile(FileToConstruct);
2095         Если (bFileIncompatible)
2097           Вызывает UE_LOGF(LogBuildPatchFileConstructor, Log, "Deleting incompatible stage file %ls", *FileToConstruct)
2098           Вызывает FileSystem->DeleteFile(*(Configuration.StagingDirectory / FileToConstruct))
2103     Если (Configuration.bConstructInMemory)
2105       Вызывает UE_LOGF(LogBuildPatchServices, Log, "Removing incomplete entries from resume data: construct in memory")
2106       Записывает в ResumeData.FilesStage значение ResumeData.FilesStage.FilterByPredicate([](const TPair<FString, EFileStage>& Entry) { return Entry.Value != EFileStage::Incomplete; })
2110     Объявляет — const bool bIsUninstall = Configuration.ConstructList.IsEmpty();
2111     Если (!bIsUninstall)
2114       Вызывает RemoveUnnecessaryStagedFiles(Configuration.StagingDirectory)
2119   Объявляет — TSet<FString> ResumeIds;
2120   Объявляет — const bool bCheckLegacyIds = false;
2122   Вызывает Configuration.ManifestSet->GetInstallResumeIds(ResumeIds, bCheckLegacyIds)
2123   Вызывает ResumeData.SaveOut(ResumeIds)
2127 Вызывает FileConstructorStat->OnResumeStarted()
2130 Вызывает ConstructFiles(ResumeData)
2133 Если (!bIsDownloadStarted)
2135   Вызывает FileConstructorStat->OnResumeCompleted()
2138 Если (InstallerError->HasError() == false)
2140   Вызывает ResumeData.RemoveResumeData()
2143 Вызывает FileConstructorStat->OnConstructionCompleted()
```

<a id="sym-1497167"></a>

## FBuildPatchFileConstructor::Run::__anon54c3c6a00502

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2106 · function

```
FBuildPatchFileConstructor::Run::__anon54c3c6a00502(const TPair<FString, EFileStage>& Entry)
```

Лямбда AST · строки 2106–2106

```
2106 Захват лямбды — []
2106 Возвращает Entry.Value != EFileStage::Incomplete
```

<a id="sym-1497168"></a>

## FBuildPatchFileConstructor::GetRequiredDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2146 · function

```
uint64 FBuildPatchFileConstructor::GetRequiredDiskSpace()
```

Возвращает результат RequiredDiskSpace.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2146–2149

```
2148 Возвращает RequiredDiskSpace.load(std::memory_order_relaxed)
```

<a id="sym-1497169"></a>

## FBuildPatchFileConstructor::GetAvailableDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2151 · function

```
uint64 FBuildPatchFileConstructor::GetAvailableDiskSpace()
```

Возвращает результат AvailableDiskSpace.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2151–2154

```
2153 Возвращает AvailableDiskSpace.load(std::memory_order_relaxed)
```

<a id="sym-1497170"></a>

## FBuildPatchFileConstructor::HasCorruptFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2156 · function

```
bool FBuildPatchFileConstructor::HasCorruptFiles() const
```

AST · строки 2156–2159

```
2158 Возвращает !CorruptFiles.IsEmpty()
```

<a id="sym-1497171"></a>

## FBuildPatchFileConstructor::OnBeforeDeleteFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2161 · function

```
FBuildPatchFileConstructor::FOnBeforeDeleteFile & FBuildPatchFileConstructor::OnBeforeDeleteFile()
```

Границы Ctags · строки 2161–2164

```
2163 Возвращает BeforeDeleteFileEvent
```

<a id="sym-1497172"></a>

## FBuildPatchFileConstructor::OnFileIsStaged

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2166 · function

```
FBuildPatchFileConstructor::FOnFileIsStaged & FBuildPatchFileConstructor::OnFileIsStaged()
```

Границы Ctags · строки 2166–2169

```
2168 Возвращает FileIsStagedEvent
```

<a id="sym-1497173"></a>

## FBuildPatchFileConstructor::CountBytesProcessed

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2171 · function

```
void FBuildPatchFileConstructor::CountBytesProcessed(const int64 & ByteCount)
```

AST · строки 2171–2175

```
2173 Обновляет ByteProcessed операцией += с ByteCount
2174 Вызывает FileConstructorStat->OnProcessedDataUpdated(ByteProcessed)
```

<a id="sym-1497174"></a>

## FBuildPatchFileConstructor::GetRemainingBytes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2177 · function

```
int64 FBuildPatchFileConstructor::GetRemainingBytes()
```

AST · строки 2177–2196

```
2184 Объявляет — int32 LocalNextIndexToConstruct = NextIndexToConstruct.load(std::memory_order_acquire);
2186 Объявляет — uint64 RemainingBytes = 0;
2187 Цикл — for (int32 ConstructIndex = LocalNextIndexToConstruct; ConstructIndex < ConstructionList.Num(); ConstructIndex++)
2189   Если (ConstructionList[ConstructIndex].FileManifest)
2191     Обновляет RemainingBytes операцией += с ConstructionList[ConstructIndex].FileManifest->FileSize
2195 Возвращает RemainingBytes
```

<a id="sym-1497175"></a>

## FBuildPatchFileConstructor::CalculateInProgressDiskSpaceRequired

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2198 · function

```
uint64 FBuildPatchFileConstructor::CalculateInProgressDiskSpaceRequired(const FFileManifest & InProgressFileManifest,uint64 InProgressFileAmountWritten)
```

AST · строки 2198–2258

```
2200 Если (Configuration.InstallMode == EInstallMode::DestructiveInstall)
2202   Объявляет — TSet<FString> MissedCurrentFiles;
2203   Вызывает Configuration.ManifestSet->GetMissedFiles(Configuration.InstallDirectory, MissedCurrentFiles)
2208   Объявляет — uint64 RemainingThisFileSpace = InProgressFileManifest.FileSize - InProgressFileAmountWritten;
2210   Объявляет — int64 DiskSpaceDeltaPeak = RemainingThisFileSpace;
2211   Объявляет — int64 DiskSpaceDelta = RemainingThisFileSpace;
2215   Объявляет — const FFileManifest* OldFileManifest = Configuration.ManifestSet->GetCurrentFileManifest(InProgressFileManifest.Filename);
2216   Если (OldFileManifest)
2218     Обновляет DiskSpaceDelta операцией -= с OldFileManifest->FileSize
2226   Объявляет — int32 LocalNextIndexToConstruct = NextIndexToConstruct.load(std::memory_order_acquire);
2227   Цикл — for (int32 ConstructionIndex = LocalNextIndexToConstruct; ConstructionIndex < ConstructionList.Num(); ConstructionIndex++)
2229     Объявляет — const FFileManifest* NewFileManifest = ConstructionList[ConstructionIndex].FileManifest;
2230     Если (!NewFileManifest)
2232       Переходит к следующей итерации — continue;
2235     Объявляет — const FFileManifest* OldFileManifest = Configuration.ManifestSet->GetCurrentFileManifest(Configuration.ConstructList[ConstructionIndex]);
2238     Обновляет DiskSpaceDelta операцией += с NewFileManifest->FileSize
2239     Если (DiskSpaceDeltaPeak < DiskSpaceDelta)
2241       Записывает в DiskSpaceDeltaPeak значение DiskSpaceDelta
2244     Если (OldFileManifest && !MissedCurrentFiles.Contains(Configuration.ConstructList[ConstructionIndex]))
2246       Обновляет DiskSpaceDelta операцией -= с OldFileManifest->FileSize
2249   Возвращает DiskSpaceDeltaPeak
2251 Иначе
2254   Объявляет — uint64 RemainingFilesSpace = GetRemainingBytes();
2255   Объявляет — uint64 RemainingThisFileSpace = InProgressFileManifest.FileSize - InProgressFileAmountWritten;
2256   Возвращает RemainingFilesSpace + RemainingThisFileSpace
```

<a id="sym-1497176"></a>

## FBuildPatchFileConstructor::CalculateDiskSpaceRequirementsWithDeleteDuringInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2260 · function

```
uint64 FBuildPatchFileConstructor::CalculateDiskSpaceRequirementsWithDeleteDuringInstall(int64 InProgressFileSize)
```

AST · строки 2260–2290

```
2262 Вызывает checkf(ChunkDbSource, TEXT("CalculateDiskSpaceRequirementsWithDeleteDuringInstall can't be called without valid ChunkDbSource"))
2266 Объявляет — TArray<uint64> ChunkDbSizesAtPosition;
2267 Вызывает ChunkDbSizesAtPosition.Reserve(FileCompletionPositions.Num())
2268 Объявляет — const uint64 TotalChunkDbSize = ChunkDbSource->GetChunkDbSizesAtIndexes(FileCompletionPositions, ChunkDbSizesAtPosition);
2270 Объявляет — int32 CompletedFileCount = NextIndexToConstruct.load(std::memory_order_acquire);
2273 Вызывает check(CompletedFileCount > 0)
2274 Если (CompletedFileCount > 0)
2276   Операция — CompletedFileCount--
2278 Объявляет — const uint64 MaxDiskSize = FBuildPatchUtils::CalculateDiskSpaceRequirementsWithDeleteDuringInstall( Configuration.ConstructList, CompletedFileCount, InProgressFileSize, Configuration.ManifestSet, ChunkDbSizesAtPosition, Configuration.InstallDirectory, Configuration.InstallMode);
2283 Объявляет — uint64 PostDlSize = 0;
2284 Если (MaxDiskSize > TotalChunkDbSize)
2286   Записывает в PostDlSize значение MaxDiskSize - TotalChunkDbSize
2289 Возвращает PostDlSize
```

<a id="sym-1497177"></a>

## FBatchState::FBatchState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2372 · function

```
FBatchState::FBatchState()
```

AST · строки 2372–2376

```
2374 Объявляет — static std::atomic_int32_t UniqueBatchId = 1;
2375 Записывает в BatchId значение UniqueBatchId.fetch_add(1)
```

<a id="sym-1497178"></a>

## FBuildPatchFileConstructor::RequestCompletedFn

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2380 · function

```
void FBuildPatchFileConstructor::RequestCompletedFn(const FGuid & Guid,bool bAborted,bool bFailedToRead,void * UserPtr)
```

AST · строки 2380–2472

```
2382 Объявляет — FRequestInfo* Request = (FRequestInfo*)UserPtr;
2383 Записывает в Request->bAborted значение bAborted
2384 Записывает в Request->bFailedToRead значение bFailedToRead
2387 Если (!bAborted && bFailedToRead && !Request->bLaunchedFallback)
2389   Записывает в Request->bLaunchedFallback значение true
2390   Записывает в Request->bFailedToRead значение false
2399   Если (!Request->bReadIntoMemoryStore)
2401     Вызывает SetChunkLocation(Request->Guid, EConstructorChunkLocation::Cloud)
2403   Иначе
2408     Объявляет — uint64 ChunkSize = Configuration.ManifestSet->GetDownloadSize(Guid);
2410     Вызывает ChunkLocationsLock.WriteLock()
2411     Обновляет DownloadRequirement операцией += с ChunkSize
2412     Вызывает CloudSource->PostRequiredByteCount(DownloadRequirement)
2413     Вызывает ChunkLocationsLock.WriteUnlock()
2417   Если (bHasChunkDbSource)
2421     Вызывает MessagePump->SendMessage({FGenericMessage::EType::CloudSourceUsed, Guid})
2424   Вызывает QueueGenericThreadTask(ThreadAssignments[EConstructorChunkLocation::Cloud], CloudSource->CreateRequest( Request->Guid, Request->ReadBuffer, Request, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateRaw(this, &FBuildPatchFileConstructor::RequestCompletedFn)))
2430 Иначе
2432   Если (bFailedToRead)
2434     Записывает в Request->Batch->ErrorContextGuid значение Guid
2435     Вызывает Request->Batch->FailedRequestCount.fetch_add(1, std::memory_order_relaxed)
2437   Иначе
2437     Если (!bAborted)
2439       Объявляет — uint64 TotalToDestinationBuffer = 0;
2441       Если (Request->bReadIntoMemoryStore)
2445         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_Splats)
2446         Перебор — for (const FRequestInfo::FRequestSplat& Splat : Request->Splats)
2448           Вызывает FMemory::Memcpy( (uint8*)Request->DestinationBuffer.GetData() + Splat.DestinationOffset, (uint8*)Request->ReadBuffer.GetData() + Splat.OffsetInChunk, Splat.BytesToCopy)
2452           Обновляет TotalToDestinationBuffer операцией += с Splat.BytesToCopy
2455       Иначе
2458         Обновляет TotalToDestinationBuffer операцией += с Request->Splats[0].BytesToCopy
2461       Вызывает Request->File->ProgressLock.Lock()
2462       Обновляет Request->File->Progress операцией += с TotalToDestinationBuffer
2463       Вызывает Request->File->ProgressLock.Unlock()
2465   Вызывает Request->Batch->RemainingChunkCount.store(RemainingChunkCount, std::memory_order_relaxed)
2466   Если (Request->Batch->PendingRequestCount.fetch_add(-1, std::memory_order_relaxed) == 1)
2468     Вызывает Request->Batch->bIsFinished.store(true, std::memory_order_release)
2469     Вызывает WakeUpDispatchThreadEvent->Trigger()
```

<a id="sym-1497179"></a>

## FBuildPatchFileConstructor::CreateWriteRequest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2475 · function

```
IConstructorChunkSource::FRequestProcessFn FBuildPatchFileConstructor::CreateWriteRequest(FArchive * File,FBatchState & Batch)
```

AST с фрагментами · строки 2475–2525

```
2477 Возвращает [this, File, Batch = &Batch](bool bIsAbort) { if (bIsAbort) { // Report the batch finished otherwise we hard lock. This happens if we abort after the write thread grabs the jobs // but before we pass the abort check in the generic thread dispatch. Batch->bIsFinished.store(true, std::memory_order_release); return; } // Has to be mutable because of the serialize call. FMutableMemoryView WriteBuffer = Batch->BatchBuffer; // Manage write limits. if (bStallWhenFileSystemThrottled) { uint64 AvailableBytes = FileSystem->GetAllowedBytesToWriteThrottledStorage(*File->GetArchiveName()); while (WriteBuffer.GetSize() > AvailableBytes) { UE_LOGF(LogBuildPatchServices, Display, "Avaliable write bytes to write throttled storage exhausted (%ls).  Sleeping %ds.  Bytes needed: %llu, bytes available: %llu" , *File->GetArchiveName(), SleepTimeWhenFileSystemThrottledSeconds, WriteBuffer.GetSize(), AvailableBytes); FPlatformProcess::Sleep(SleepTimeWhenFileSystemThrottledSeconds); AvailableBytes = FileSystem->GetAllowedBytesToWriteThrottledStorage(*File->GetArchiveName()); if (bShouldAbort) { return; } } } FileConstructorStat->OnBeforeWrite(); ISpeedRecorder::FRecord ActivityRecord; ActivityRecord.CyclesStart = FStatsCollector::GetCycles(); { TRACE_CPUPROFILER_EVENT_SCOPE(WriteThread_Serialize) File->Serialize(WriteBuffer.GetData(), WriteBuffer.GetSize()); } ActivityRecord.Size = WriteBuffer.GetSize(); ActivityRecord.CyclesEnd = FStatsCollector::GetCycles(); FileConstructorHelpers::LogLowRWDurationTime(ActivityRecord, TEXT("Write")); FileConstructorStat->OnAfterWrite(ActivityRecord); Batch->bIsFinished.store(true, std::memory_order_release); }
```

<a id="sym-1497180"></a>

## FBuildPatchFileConstructor::CreateWriteRequest::__anon54c3c6a00602

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2478 · function

```
FBuildPatchFileConstructor::CreateWriteRequest::__anon54c3c6a00602(bool bIsAbort)
```

Лямбда AST с фрагментами · строки 2478–2524

```
2477 Захват лямбды — [this, File, Batch = &Batch]
2479 Если (bIsAbort)
2483   Вызывает Batch->bIsFinished.store(true, std::memory_order_release)
2484   Завершает вызов без значения
2488 Объявляет — FMutableMemoryView WriteBuffer = Batch->BatchBuffer;
2491 Если (bStallWhenFileSystemThrottled)
2493   Объявляет — uint64 AvailableBytes = FileSystem->GetAllowedBytesToWriteThrottledStorage(*File->GetArchiveName());
2494   Цикл с условием — while (WriteBuffer.GetSize() > AvailableBytes)
2496     Вызывает UE_LOGF(LogBuildPatchServices, Display, "Avaliable write bytes to write throttled storage exhausted (%ls).  Sleeping %ds.  Bytes needed: %llu, bytes available: %llu" , *File->GetArchiveName(), SleepTimeWhenFileSystemThrottledSeconds, WriteBuffer.GetSize(), AvailableBytes)
2498     Вызывает FPlatformProcess::Sleep(SleepTimeWhenFileSystemThrottledSeconds)
2499     Записывает в AvailableBytes значение FileSystem->GetAllowedBytesToWriteThrottledStorage(*File->GetArchiveName())
2501     Если (bShouldAbort)
2503       Завершает вызов без значения
2508 Вызывает FileConstructorStat->OnBeforeWrite()
2509 Объявляет — ISpeedRecorder::FRecord ActivityRecord;
2510 Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
2513 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(WriteThread_Serialize) File->Serialize(WriteBuffer.GetData(), WriteBuffer.GetSize())
2517 Записывает в ActivityRecord.Size значение WriteBuffer.GetSize()
2518 Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
2519 Вызывает FileConstructorHelpers::LogLowRWDurationTime(ActivityRecord, TEXT("Write"))
2521 Вызывает FileConstructorStat->OnAfterWrite(ActivityRecord)
2523 Вызывает Batch->bIsFinished.store(true, std::memory_order_release)
```

<a id="sym-1497181"></a>

## FBuildPatchFileConstructor::CompleteReadBatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2529 · function

```
void FBuildPatchFileConstructor::CompleteReadBatch(const FFileManifest & FileManifest,FBatchState & Batch)
```

AST · строки 2529–2622

```
2531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_CompleteRead)
2533 Если (Batch.Error == EConstructionError::None && Batch.FailedRequestCount.load(std::memory_order_acquire))
2535   Записывает в Batch.Error значение EConstructionError::MissingChunk
2538 Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Completing ReadBatch: %d", Batch.BatchId)
2545 Если (Batch.Error == EConstructionError::None)
2547   Перебор — for (TPair<FGuid, FRequestInfo>& RequestPair : Batch.Requests)
2549     Объявляет — FRequestInfo& Request = RequestPair.Value;
2551     Если (Request.bSourceIsMemoryStore)
2553       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_DirectCopy)
2555       Объявляет — FMemoryView ChunkData = BackingStore->GetViewForChunk(Request.Guid);
2556       Объявляет — bool bFailedToGetChunk = ChunkData.GetSize() == 0;
2558       Если (!bFailedToGetChunk)
2560         Объявляет — uint64 TotalToDestinationBuffer = 0;
2561         Перебор — for (const FRequestInfo::FRequestSplat& Splat : Request.Splats)
2563           Вызывает FMemory::Memcpy( (uint8*)Request.DestinationBuffer.GetData() + Splat.DestinationOffset, (uint8*)ChunkData.GetData() + Splat.OffsetInChunk, Splat.BytesToCopy)
2567           Обновляет TotalToDestinationBuffer операцией += с Splat.BytesToCopy
2570         Вызывает Request.File->ProgressLock.Lock()
2571         Обновляет Request.File->Progress операцией += с TotalToDestinationBuffer
2572         Вызывает Request.File->ProgressLock.Unlock()
2574       Иначе
2576         Записывает в Batch.Error значение EConstructionError::MissingChunk
2577         Записывает в Batch.ErrorContextGuid значение Request.Guid
2581       Если (!BackingStore->ReleaseEntry(Request.Guid))
2583         Записывает в Batch.Error значение EConstructionError::InternalConsistencyError
2584         Записывает в Batch.ErrorContextGuid значение Request.Guid
2587     Иначе
2587       Если (Request.bReadIntoMemoryStore)
2590         Если (!BackingStore->CommitAndReleaseEntry(Request.Guid))
2592           Записывает в Batch.Error значение EConstructionError::InternalConsistencyError
2593           Записывает в Batch.ErrorContextGuid значение Request.Guid
2599 Если (Batch.Error == EConstructionError::None)
2602   Цикл — for (int32 i = 0; i < Batch.ChunkCount; i++)
2604     Если (!ChunkReferenceTracker->PopReference(FileManifest.ChunkParts[Batch.StartChunkPartIndex + i].Guid))
2606       Записывает в Batch.Error значение EConstructionError::TrackingError
2607       Записывает в Batch.ErrorContextGuid значение FileManifest.ChunkParts[Batch.StartChunkPartIndex + i].Guid
2610   Записывает в RemainingChunkCount значение ChunkReferenceTracker->GetRemainingChunkCount()
2613 Если (Batch.Error == EConstructionError::None)
2615   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_MemRetire)
2617   Если (!BackingStore->CheckRetirements(ChunkReferenceTracker->GetCurrentUsageIndex()))
2619     Записывает в Batch.Error значение EConstructionError::InternalConsistencyError
```

<a id="sym-1497182"></a>

## FBuildPatchFileConstructor::StartReadBatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2629 · function

```
void FBuildPatchFileConstructor::StartReadBatch(FFileConstructionState & CurrentFile,FBatchState & Batch)
```

AST · строки 2629–2813

```
2631 Операция — CurrentFile.OutstandingBatches++
2632 Вызывает Batch.Requests.Reset()
2633 Записывает в Batch.StartChunkPartIndex значение CurrentFile.NextChunkPartToRead
2635 Объявляет — int32 EndChunkIdx = Batch.StartChunkPartIndex;
2637 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_Count)
2638 Объявляет — uint64 BufferFillLevel = 0;
2639 Цикл — for (; EndChunkIdx < CurrentFile.FileManifest->ChunkParts.Num(); ++EndChunkIdx)
2641   Объявляет — const FChunkPart& ChunkPart = CurrentFile.FileManifest->ChunkParts[EndChunkIdx];
2642   Если (ChunkPart.Size + BufferFillLevel > Batch.BatchBuffer.GetSize())
2644     Выходит из ближайшего цикла или switch — break;
2647   Объявляет — FRequestInfo& Request = Batch.Requests.FindOrAdd(ChunkPart.Guid);
2648   Записывает в Request.Guid значение ChunkPart.Guid
2649   Записывает в Request.Batch значение &Batch
2650   Записывает в Request.ChunkSize значение Configuration.ManifestSet->GetChunkInfo(ChunkPart.Guid)->DataSizeUncompressed
2651   Записывает в Request.File значение &CurrentFile
2652   Записывает в Request.ChunkIndexInFile значение EndChunkIdx
2654   Объявляет — FRequestInfo::FRequestSplat& Splat = Request.Splats.AddDefaulted_GetRef();
2655   Записывает в Splat.DestinationOffset значение BufferFillLevel
2656   Записывает в Splat.OffsetInChunk значение ChunkPart.Offset
2657   Записывает в Splat.BytesToCopy значение ChunkPart.Size
2659   Обновляет BufferFillLevel операцией += с ChunkPart.Size
2663 Вызывает Batch.BatchBuffer.LeftInline(BufferFillLevel)
2666 Записывает в Batch.ChunkCount значение EndChunkIdx - Batch.StartChunkPartIndex
2667 Записывает в Batch.PendingRequestCount значение Batch.Requests.Num()
2668 Записывает в Batch.FailedRequestCount значение 0
2678 Перебор — for (TPair<FGuid, FRequestInfo>& RequestPair : Batch.Requests)
2699   Объявляет — FRequestInfo& Request = RequestPair.Value;
2700   Записывает в Request.DestinationBuffer значение Batch.BatchBuffer
2703   Объявляет — const EConstructorChunkLocation* ChunkLocationPtr = ChunkLocations.Find(Request.Guid);
2704   Если (ChunkLocationPtr == nullptr)
2706     Записывает в Batch.Error значение EConstructionError::InternalConsistencyError
2707     Вызывает RequestCompletedFn(Request.Guid, true, false, &Request)
2708     Переходит к следующей итерации — continue;
2710   Объявляет — EConstructorChunkLocation ChunkLocation = *ChunkLocationPtr;
2712   Записывает в Request.bSourceIsMemoryStore значение ChunkLocation == EConstructorChunkLocation::Memory
2713   Если (Request.bSourceIsMemoryStore)
2717     Если (!BackingStore->LockEntry(Request.Guid))
2719       Записывает в Batch.Error значение EConstructionError::InternalConsistencyError
2720       Вызывает RequestCompletedFn(Request.Guid, true, false, &Request)
2721       Переходит к следующей итерации — continue;
2723     Вызывает RequestCompletedFn(Request.Guid, false, false, &Request)
2725   Иначе
2727     Объявляет — IConstructorChunkSource* ThisChunkSource = nullptr;
2728     Выбор ветви — switch (ChunkLocation)
2730       Ветка EConstructorChunkLocation::Install
2730         Записывает в ThisChunkSource значение InstallSource
2730         Выходит из ближайшего цикла или switch — break;
2731       Ветка EConstructorChunkLocation::Cloud
2731         Записывает в ThisChunkSource значение CloudSource
2731         Выходит из ближайшего цикла или switch — break;
2732       Ветка EConstructorChunkLocation::ChunkDb
2732         Записывает в ThisChunkSource значение ChunkDbSource
2732         Выходит из ближайшего цикла или switch — break;
2733       Ветка EConstructorChunkLocation::Memory
2733         Выходит из ближайшего цикла или switch — break;
2734       Ветка EConstructorChunkLocation::DiskOverflow
2734         Записывает в ThisChunkSource значение (IConstructorChunkSource*)BackingStore.Get()
2734         Выходит из ближайшего цикла или switch — break;
2737     Если (ThisChunkSource == CloudSource)
2741       Записывает в Request.bLaunchedFallback значение true
2743       Если (bHasChunkDbSource)
2747         Вызывает MessagePump->SendMessage({FGenericMessage::EType::CloudSourceUsed, RequestPair.Value.Guid})
2753     Объявляет — int32 LastUsageIndex = 0;
2754     Вызывает ChunkReferenceTracker->GetNextUsageForChunk(Request.Guid, LastUsageIndex)
2755     Записывает в Request.ChunkUnavailableAt значение ThisChunkSource->GetChunkUnavailableAt(Request.Guid)
2757     Объявляет — const bool bNeedsEntireChunk = Request.Splats.Num() == 1 && Request.Splats[0].BytesToCopy == Request.ChunkSize && Request.Splats[0].OffsetInChunk == 0;
2759     Объявляет — int32 ThisUsageIndex = CurrentFile.BaseReferenceIndex + Request.ChunkIndexInFile;
2763     Объявляет — const bool bNeededAfterRetirement = (LastUsageIndex > ThisUsageIndex) && LastUsageIndex >= Request.ChunkUnavailableAt;
2765     Если (bNeedsEntireChunk && !bNeededAfterRetirement)
2768       Записывает в Request.ReadBuffer значение MakeMemoryView((uint8*)Request.DestinationBuffer.GetData() + Request.Splats[0].DestinationOffset, Request.Splats[0].BytesToCopy)
2770     Иначе
2773       Записывает в Request.ReadBuffer значение BackingStore->ReserveAndLockEntry(Request.Guid, Request.ChunkSize, LastUsageIndex)
2774       Если (Request.ReadBuffer.GetSize() == 0)
2776         Записывает в Batch.Error значение EConstructionError::InternalConsistencyError
2777         Вызывает RequestCompletedFn(Request.Guid, true, false, &Request)
2778         Переходит к следующей итерации — continue;
2780       Записывает в Request.bReadIntoMemoryStore значение true
2785       Вызывает SetChunkLocation(RequestPair.Value.Guid, EConstructorChunkLocation::Memory)
2789     Объявляет — IConstructorChunkSource::FRequestProcessFn RequestProcess = ThisChunkSource->CreateRequest( Request.Guid, Request.ReadBuffer, (void*)&Request, IConstructorChunkSource::FChunkRequestCompleteDelegate::CreateRaw(this, &FBuildPatchFileConstructor::RequestCompletedFn));
2795     Вызывает QueueGenericThreadTask(ThreadAssignments[ChunkLocation], MoveTemp(RequestProcess))
2797     Если (ThisChunkSource == ChunkDbSource)
2799       Объявляет — IConstructorChunkSource::FRequestProcessFn TruncateTask = [this](bool bIsAborted) { if (!bIsAborted) { ChunkDbSource->TryTruncateFiles(RemainingChunkCount); } };
2806       Вызывает QueueGenericThreadTask(ThreadAssignments[ChunkLocation], MoveTemp(TruncateTask))
2812 Записывает в CurrentFile.NextChunkPartToRead значение EndChunkIdx
```

<a id="sym-1497183"></a>

## FBuildPatchFileConstructor::StartReadBatch::__anon54c3c6a00702

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2799 · function

```
FBuildPatchFileConstructor::StartReadBatch::__anon54c3c6a00702(bool bIsAborted)
```

Лямбда AST · строки 2799–2804

```
2799 Захват лямбды — [this]
2800 Если (!bIsAborted)
2802   Вызывает ChunkDbSource->TryTruncateFiles(RemainingChunkCount)
```

<a id="sym-1497184"></a>

## FBuildPatchFileConstructor::StartTruncateChunkDbForCompletedBatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2816 · function

```
void FBuildPatchFileConstructor::StartTruncateChunkDbForCompletedBatch(const FBatchState & Batch)
```

AST · строки 2816–2851

```
2818 Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Starting async truncating request")
2819 Вызывает checkf(Batch.bIsWriting && Batch.bIsFinished || Batch.bIsEmptyFileSentinel, TEXT("Batch must be finished or be an empty file sentinel before truncating chunkdb"))
2820 Перебор — for (const TPair<FGuid, FRequestInfo>& RequestPair : Batch.Requests)
2822   Объявляет — const FRequestInfo& Request = RequestPair.Value;
2823   Если (Request.bSourceIsMemoryStore)
2826     Переходит к следующей итерации — continue;
2829   Объявляет — const EConstructorChunkLocation* ChunkLocationPtr = ChunkLocations.Find(Request.Guid);
2830   Если (ChunkLocationPtr == nullptr)
2832     Переходит к следующей итерации — continue;
2835   Объявляет — EConstructorChunkLocation ChunkLocation = *ChunkLocationPtr;
2836   Если (*ChunkLocationPtr != EConstructorChunkLocation::ChunkDb)
2838     Переходит к следующей итерации — continue;
2842   Объявляет — IConstructorChunkSource::FRequestProcessFn TruncateTask = [this, BatchRemainingChunkCount = Batch.RemainingChunkCount.load(std::memory_order_acquire)](bool bIsAborted) { if (!bIsAborted) { ChunkDbSource->TryTruncateFiles(BatchRemainingChunkCount); } };
2849   Вызывает QueueGenericThreadTask(ThreadAssignments[ChunkLocation], MoveTemp(TruncateTask))
```

<a id="sym-1497185"></a>

## FBuildPatchFileConstructor::StartTruncateChunkDbForCompletedBatch::__anon54c3c6a00802

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2842 · function

```
FBuildPatchFileConstructor::StartTruncateChunkDbForCompletedBatch::__anon54c3c6a00802(bool bIsAborted)
```

Лямбда AST · строки 2842–2847

```
2842 Захват лямбды — [this, BatchRemainingChunkCount = Batch.RemainingChunkCount.load(std::memory_order_acquire)]
2843 Если (!bIsAborted)
2845   Вызывает ChunkDbSource->TryTruncateFiles(BatchRemainingChunkCount)
```

<a id="sym-1497186"></a>

## FBuildPatchFileConstructor::WakeUpDispatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2853 · function

```
void FBuildPatchFileConstructor::WakeUpDispatch()
```

Передаёт управление WakeUpDispatchThreadEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2853–2856

```
2855 Вызывает WakeUpDispatchThreadEvent->Trigger()
```

<a id="sym-1497187"></a>

## FBuildPatchFileConstructor::GetFileStage

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2858 · function

```
EFileStage FBuildPatchFileConstructor::GetFileStage(const FFileConstructionState & CurrentFile,const FResumeData & ResumeData) const
```

AST · строки 2858–2900

```
2860 Если (!CurrentFile.bSuccess)
2862   Возвращает EFileStage::Unknown
2865 Если (Configuration.bUseSHA1StageFilenames)
2868   Объявляет — int64 DiskFileSize;
2869   Если (const bool bFileExists = FileSystem->GetFileSize(*CurrentFile.NewFilename, DiskFileSize))
2871     Объявляет — const uint64 UnsignedDiskFileSize = DiskFileSize;
2872     Если (UnsignedDiskFileSize == CurrentFile.FileManifest->FileSize)
2874       Возвращает EFileStage::Complete
2877     Если (UnsignedDiskFileSize > 0 && UnsignedDiskFileSize < CurrentFile.FileManifest->FileSize)
2879       Возвращает EFileStage::Incomplete
2882     Если (UnsignedDiskFileSize > CurrentFile.FileManifest->FileSize)
2884       Вызывает UE_LOGF(LogBuildPatchFileConstructor, Log, "Deleting incompatible stage file %ls (%ls)", *CurrentFile.BuildFilename, *CurrentFile.NewFilename)
2885       Вызывает FileSystem->DeleteFile(*CurrentFile.NewFilename)
2890 Иначе
2890   Если (const EFileStage * StagePtr = ResumeData.FilesStage.Find(CurrentFile.BuildFilename))
2893     Объявляет — const EFileStage Stage = *StagePtr;
2894     Вызывает ensure((Stage == EFileStage::Complete) || (Stage == EFileStage::Incomplete))
2895     Возвращает Stage
2899 Возвращает EFileStage::New
```

<a id="sym-1497188"></a>

## FBuildPatchFileConstructor::InitFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2902 · function

```
void FBuildPatchFileConstructor::InitFile(FFileConstructionState & CurrentFile,const FResumeData & ResumeData)
```

AST · строки 2902–2957

```
2904 Если (!CurrentFile.bSuccess)
2906   Завершает вызов без значения
2910 Если (CurrentFile.Stage == EFileStage::Complete)
2912   Объявляет — const int64 FileSize = CurrentFile.FileManifest->FileSize;
2913   Вызывает CountBytesProcessed(FileSize)
2915   Вызывает UE_LOGF(LogBuildPatchServices, Display, "Skipping completed file %ls", *CurrentFile.BuildFilename)
2917   Перебор — for (const FChunkPart& ChunkPart : CurrentFile.FileManifest->ChunkParts)
2919     Если (!ChunkReferenceTracker->PopReference(ChunkPart.Guid))
2921       Записывает в CurrentFile.bSuccess значение false
2922       Записывает в CurrentFile.ConstructionError значение EConstructionError::TrackingError
2923       Выходит из ближайшего цикла или switch — break;
2926   Записывает в RemainingChunkCount значение ChunkReferenceTracker->GetRemainingChunkCount()
2929   Записывает в CurrentFile.bSkippedConstruction значение CurrentFile.bSuccess
2930   Завершает вызов без значения
2933 Если (CurrentFile.bSuccess && !CurrentFile.FileManifest->SymlinkTarget.IsEmpty())
2937   Если (Configuration.bRejectSymlinks)
2939     Записывает в CurrentFile.bSuccess значение false
2940     Записывает в CurrentFile.ConstructionError значение EConstructionError::InvalidSymlink
2944   Записывает в CurrentFile.bSkippedConstruction значение CurrentFile.bSuccess
2945   Завершает вызов без значения
2948 Если (Configuration.bInstallToMemory || Configuration.bConstructInMemory)
2952   Объявляет — TArray64<uint8> OutputFile;
2953   Вызывает OutputFile.SetNumUninitialized(CurrentFile.FileManifest->FileSize)
2955   Вызывает MemoryOutputFiles.Add(CurrentFile.BuildFilename, MoveTemp(OutputFile))
```

<a id="sym-1497189"></a>

## FBuildPatchFileConstructor::HandleInitialDiskSizeCheck

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 2959 · function

```
bool FBuildPatchFileConstructor::HandleInitialDiskSizeCheck(const FFileManifest & FileManifest,int64 StartPosition)
```

AST · строки 2959–3017

```
2961 Если (Configuration.bInstallToMemory || Configuration.bSkipInitialDiskSizeCheck)
2963   Записывает в bInitialDiskSizeCheck значение true
2964   Возвращает true
2968 Если (!bInitialDiskSizeCheck)
2970   Записывает в bInitialDiskSizeCheck значение true
2972   Если (Configuration.bInstallToMemory || Configuration.bSkipInitialDiskSizeCheck)
2974     Вызывает UE_LOGF(LogBuildPatchServices, Log, "Initial Disk Size check skipped due to the flags: bInstallToMemory: %ls, bSkipInitialDiskSizeCheck: %ls", *LexToString(Configuration.bInstallToMemory), *LexToString(Configuration.bSkipInitialDiskSizeCheck))
2975     Возвращает true
2979   Объявляет — uint64 LocalDiskSpaceRequired = 0;
2983   Если (Configuration.bDeleteChunkDBFilesAfterUse && ChunkDbSource)
2985     Записывает в LocalDiskSpaceRequired значение CalculateDiskSpaceRequirementsWithDeleteDuringInstall(StartPosition)
2987   Иначе
2990     Записывает в LocalDiskSpaceRequired значение CalculateInProgressDiskSpaceRequired(FileManifest, StartPosition)
2993   Объявляет — const TOptional<FileConstructorHelpers::FDiskSpaceInfo> DiskSpaceInfo = FileConstructorHelpers::GetRemainingDiskSpace(Configuration.InstallDirectory, LocalDiskSpaceRequired);
2994   Если (DiskSpaceInfo.IsSet())
2996     Вызывает BackingStore->SetDynamicDiskSpaceHeadroom(LocalDiskSpaceRequired)
2998   Вызывает UE_LOGF(LogBuildPatchServices, Display, "Initial Disk Sizes: Required: %ls Available: %ls", *FormatNumber(LocalDiskSpaceRequired), DiskSpaceInfo.IsSet() ? *FormatNumber(DiskSpaceInfo->AvailableDiskSpace) : TEXT("<failed>"))
3000   Объявляет — const uint64 LocalDiskSpaceAvailable = DiskSpaceInfo.IsSet() ? DiskSpaceInfo->AvailableDiskSpace : 0;
3001   Вызывает AvailableDiskSpace.store(LocalDiskSpaceAvailable, std::memory_order_release)
3002   Вызывает RequiredDiskSpace.store(LocalDiskSpaceRequired, std::memory_order_release)
3004   Если (!DiskSpaceInfo.IsSet() || !DiskSpaceInfo->bHaveSufficientFreeSpace)
3006     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Insufficient disk space on initial check.")
3007     Вызывает InstallerError->SetError( EBuildPatchInstallError::OutOfDiskSpace, StartPosition != 0 ? DiskSpaceErrorCodes::DuringInstallation : DiskSpaceErrorCodes::InitialSpaceCheck, 0, BuildPatchServices::GetDiskSpaceMessage(Configuration.InstallDirectory, LocalDiskSpaceRequired, LocalDiskSpaceAvailable))
3012     Возвращает false
3016 Возвращает true
```

<a id="sym-1497190"></a>

## FBuildPatchFileConstructor::ResumeFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 3019 · function

```
void FBuildPatchFileConstructor::ResumeFile(FFileConstructionState & FileToResume)
```

AST · строки 3019–3093

```
3021 Если (!FileToResume.bSuccess || FileToResume.bSkippedConstruction)
3023   Завершает вызов без значения
3026 Вызывает check(!Configuration.bInstallToMemory)
3027 Вызывает check(!Configuration.bConstructInMemory)
3030 Объявляет — TUniquePtr<FArchive> NewFileReader(IFileManager::Get().CreateFileReader(*FileToResume.NewFilename));
3031 Если (!NewFileReader.IsValid())
3036   Завершает вызов без значения
3039 Объявляет — const int32 ReadBufferSize = 4 * 1024 * 1024;
3041 Объявляет — TArray<uint8> ReadBuffer;
3042 Вызывает ReadBuffer.SetNumUninitialized(ReadBufferSize)
3046 Объявляет — int64 OnDiskSize = NewFileReader->TotalSize();
3047 Объявляет — int64 ByteCounter = 0;
3048 Цикл — for (int32 ChunkPartIdx = 0; ChunkPartIdx < FileToResume.FileManifest->ChunkParts.Num() && !bShouldAbort; ++ChunkPartIdx)
3050   Объявляет — const FChunkPart& ChunkPart = FileToResume.FileManifest->ChunkParts[ChunkPartIdx];
3051   Объявляет — const int64 NextBytePosition = ByteCounter + ChunkPart.Size;
3052   Записывает в ByteCounter значение NextBytePosition
3053   Если (NextBytePosition <= OnDiskSize)
3056     Вызывает ReadBuffer.SetNumUninitialized(ChunkPart.Size, EAllowShrinking::No)
3059     Объявляет — FReadScope _(FileConstructorStat, ChunkPart.Size, TEXT("ReadResume"));
3060     Вызывает NewFileReader->Serialize(ReadBuffer.GetData(), ChunkPart.Size)
3063     Вызывает FileToResume.HashState.Update(ReadBuffer.GetData(), ChunkPart.Size)
3066     Записывает в FileToResume.StartPosition значение NextBytePosition
3067     Записывает в FileToResume.NextChunkPartToRead значение ChunkPartIdx + 1
3070     Если (!ChunkReferenceTracker->PopReference(ChunkPart.Guid))
3072       Записывает в FileToResume.bSuccess значение false
3073       Записывает в FileToResume.ConstructionError значение EConstructionError::TrackingError
3074       Записывает в FileToResume.ErrorContextGuid значение ChunkPart.Guid
3075       Выходит из ближайшего цикла или switch — break;
3078     Вызывает CountBytesProcessed(ChunkPart.Size)
3079     Вызывает FileConstructorStat->OnFileProgress(FileToResume.BuildFilename, NewFileReader->Tell())
3081     Вызывает FileConstructorHelpers::WaitWhilePaused(bIsPaused, bShouldAbort)
3083   Иначе
3086     Выходит из ближайшего цикла или switch — break;
3089 Записывает в RemainingChunkCount значение ChunkReferenceTracker->GetRemainingChunkCount()
3091 Вызывает NewFileReader->Close()
3092 Записывает в FileToResume.bIsResumedFile значение true
```

<a id="sym-1497191"></a>

## FBuildPatchFileConstructor::OpenFileToConstruct

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 3095 · function

```
void FBuildPatchFileConstructor::OpenFileToConstruct(FFileConstructionState & CurrentFile)
```

AST · строки 3095–3129

```
3097 Если (!CurrentFile.bSuccess || CurrentFile.bSkippedConstruction || Configuration.bInstallToMemory || Configuration.bConstructInMemory)
3099   Завершает вызов без значения
3104 Объявляет — FAdministrationScope _(FileConstructorStat);
3105 Записывает в CurrentFile.NewFile значение FileSystem->CreateFileWriter(*CurrentFile.NewFilename, CurrentFile.bIsResumedFile ? EWriteFlags::Append : EWriteFlags::None)
3106 Записывает в CurrentFile.CreateFilePlatformLastError значение FPlatformMisc::GetLastError()
3109 Записывает в CurrentFile.bSuccess значение CurrentFile.NewFile != nullptr
3110 Если (!CurrentFile.bSuccess)
3112   Записывает в CurrentFile.ConstructionError значение EConstructionError::CannotCreateFile
3113   Завершает вызов без значения
3117 Если (CurrentFile.NewFile->Tell() != CurrentFile.StartPosition)
3119   Объявляет — FAdministrationScope _(FileConstructorStat);
3124   Вызывает CurrentFile.NewFile->Seek(CurrentFile.StartPosition)
3127 Записывает в CurrentFile.Progress значение CurrentFile.StartPosition
3128 Записывает в CurrentFile.LastSeenProgress значение CurrentFile.Progress
```

<a id="sym-1497192"></a>

## FBuildPatchFileConstructor::CompleteConstructedFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 3132 · function

```
void FBuildPatchFileConstructor::CompleteConstructedFile(FFileConstructionState & CurrentFile,FResumeData & ResumeData)
```

AST с фрагментами · строки 3132–3513

```
3134 Вызывает UE_LOGF(LogBuildPatchServices, Display, "Completing: %ls", *CurrentFile.BuildFilename)
3135 Записывает в bShouldLogNextDependencyWait значение true
3137 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Constructor_CompleteFile)
3138 Если (!CurrentFile.bSkippedConstruction)
3140   Если (CurrentFile.NewFile)
3142     Если (CurrentFile.bSuccess && CurrentFile.NewFile->IsError())
3145       Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Got serialize error during CompleteConstructedFile! Should have already been caught.")
3146       Записывает в CurrentFile.ConstructionError значение EConstructionError::SerializeError
3147       Записывает в CurrentFile.bSuccess значение false
3150     Если (CurrentFile.bSuccess)
3153       Объявляет — bool bArchiveSuccess = false;
3155       Объявляет — FAdministrationScope _(FileConstructorStat);
3156       Записывает в bArchiveSuccess значение CurrentFile.NewFile->Close()
3157       Вызывает CurrentFile.NewFile.Reset()
3161       Если (CurrentFile.bSuccess && !bArchiveSuccess)
3163         Записывает в CurrentFile.ConstructionError значение EConstructionError::CloseError
3164         Записывает в CurrentFile.bSuccess значение false
3171   Если (CurrentFile.bSuccess && !bAllowMultipleFilesInFlight)
3173     Если (!BackingStore->CheckNoLocks(false))
3175       Записывает в CurrentFile.bSuccess значение false
3176       Записывает в CurrentFile.ConstructionError значение EConstructionError::InternalConsistencyError
3181   Если (CurrentFile.bSuccess)
3183     Вызывает CurrentFile.HashState.Final()
3185     Объявляет — FSHAHash HashValue;
3186     Вызывает CurrentFile.HashState.GetHash(HashValue.Hash)
3187     Записывает в CurrentFile.bSuccess значение HashValue == CurrentFile.FileManifest->SHA1Hash
3188     Если (!CurrentFile.bSuccess)
3190       Записывает в CurrentFile.ConstructionError значение EConstructionError::OutboundDataError
3194   Если (!Configuration.bInstallToMemory && !Configuration.bConstructInMemory)
3196     Вызывает CurrentFile.SetAttributes()
3202 Если (CurrentFile.bSuccess && Configuration.InstallMode == EInstallMode::DestructiveInstall && !Configuration.bInstallToMemory)
3206   Объявляет — TMap<FString, FString> EmptyPerFileSubdirectories;
3207   Объявляет — FString FileToDelete = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, Configuration.PerFileSubdirectories ? *Configuration.PerFileSubdirectories : EmptyPerFileSubdirectories, CurrentFile.BuildFilename);
3209   Вызывает FPaths::NormalizeFilename(FileToDelete)
3210   Вызывает FPaths::CollapseRelativeDirectories(FileToDelete)
3211   Если (FileSystem->FileExists(*FileToDelete))
3213     Если (InstallSource && !HarvestChunksForCompletedFile(Configuration.InstallDirectory, CurrentFile.BuildFilename))
3215       Записывает в CurrentFile.bSuccess значение false
3216       Записывает в CurrentFile.ConstructionError значение EConstructionError::InternalConsistencyError
3219     Вызывает OnBeforeDeleteFile().Broadcast(FileToDelete)
3223     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Delete)
3224     Объявляет — const bool bRequireExists = false;
3225     Объявляет — const bool bEvenReadOnly = true;
3226     Вызывает IFileManager::Get().Delete(*FileToDelete, bRequireExists, bEvenReadOnly)
3231 Если (CurrentFile.bSuccess && Configuration.bConstructInMemory)
3242   Объявляет — FAdministrationScope _(FileConstructorStat);
3243   Записывает в CurrentFile.NewFile значение FileSystem->CreateFileWriter(*CurrentFile.NewFilename, EWriteFlags::None)
3244   Записывает в CurrentFile.CreateFilePlatformLastError значение FPlatformMisc::GetLastError()
3247   Записывает в CurrentFile.bSuccess значение CurrentFile.NewFile != nullptr
3248   Если (!CurrentFile.bSuccess)
3250     Записывает в CurrentFile.ConstructionError значение EConstructionError::CannotCreateFile
3252   Иначе
3254     Объявляет — TArray64<uint8>& Data = MemoryOutputFiles[CurrentFile.BuildFilename];
3257     Вызывает FileConstructorStat->OnBeforeWrite()
3258     Объявляет — ISpeedRecorder::FRecord ActivityRecord;
3259     Записывает в ActivityRecord.CyclesStart значение FStatsCollector::GetCycles()
3262     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MemoryConstruction_Write)
3263     Объявляет — int64 WritePosition = 0;
3264     Цикл — for (;;)
3266       Если (WritePosition == Data.Num())
3268         Выходит из ближайшего цикла или switch — break;
3270       Объявляет — int64 WriteAmount = 4 << 20;
3271       Если (WritePosition + WriteAmount > Data.Num())
3273         Записывает в WriteAmount значение Data.Num() - WritePosition
3276       Вызывает CurrentFile.NewFile->Serialize(Data.GetData() + WritePosition, WriteAmount)
3278       Обновляет WritePosition операцией += с WriteAmount
3282     Записывает в ActivityRecord.Size значение Data.Num()
3283     Записывает в ActivityRecord.CyclesEnd значение FStatsCollector::GetCycles()
3284     Вызывает FileConstructorStat->OnAfterWrite(ActivityRecord)
3287     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MemoryConstruction_WriteFree) Data.Empty()
3291     Если (CurrentFile.NewFile->IsError())
3293       Записывает в CurrentFile.bSuccess значение false
3294       Записывает в CurrentFile.ConstructionError значение EConstructionError::SerializeError
3297     Объявляет — bool bArchiveSuccess = true;
3299     Объявляет — FAdministrationScope _(FileConstructorStat);
3300     Записывает в bArchiveSuccess значение CurrentFile.NewFile->Close()
3301     Вызывает CurrentFile.NewFile.Reset()
3305     Если (CurrentFile.bSuccess && !bArchiveSuccess)
3307       Записывает в CurrentFile.ConstructionError значение EConstructionError::SerializeError
3308       Записывает в CurrentFile.bSuccess значение false
3312   Вызывает CurrentFile.SetAttributes()
3315 Записывает в RemainingChunkCount значение ChunkReferenceTracker->GetRemainingChunkCount()
3316 Если (CurrentFile.bSuccess && ChunkDbSource)
3318   Вызывает ChunkDbSource->ReportFileCompletion(RemainingChunkCount)
3321 Вызывает FileConstructorStat->OnFileCompleted(CurrentFile.BuildFilename, CurrentFile.bSuccess)
3324 Если (!CurrentFile.bSuccess)
3326   Объявляет — const bool bReportAnalytic = InstallerError->HasError() == false;
3327   Выбор ветви — switch (CurrentFile.ConstructionError)
3329     Ветка EConstructionError::OutboundDataError
3331       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Verify failed after constructing %ls", *CurrentFile.BuildFilename)
3332       Вызывает CorruptFiles.Add(CurrentFile.BuildFilename)
3333       Выходит из ближайшего цикла или switch — break;
3335     Ветка EConstructionError::FailedWrite
3344       Объявляет — uint64 LocalDiskSpaceRequired;
3345       Если (Configuration.bDeleteChunkDBFilesAfterUse && ChunkDbSource)
3347         Записывает в LocalDiskSpaceRequired значение CalculateDiskSpaceRequirementsWithDeleteDuringInstall(CurrentFile.Progress)
3349       Иначе
3351         Записывает в LocalDiskSpaceRequired значение CalculateInProgressDiskSpaceRequired(*CurrentFile.FileManifest, CurrentFile.Progress)
3354       Объявляет — const TOptional<FileConstructorHelpers::FDiskSpaceInfo> DiskSpaceInfo = FileConstructorHelpers::GetRemainingDiskSpace(Configuration.InstallDirectory, LocalDiskSpaceRequired);
3355       Вызывает UE_LOGF(LogBuildPatchServices, Error, "Write failure during installation. Required: %ls Available: %ls", *FormatNumber(LocalDiskSpaceRequired), DiskSpaceInfo.IsSet() ? *FormatNumber(DiskSpaceInfo->AvailableDiskSpace) : TEXT("<failed>"))
3357       Объявляет — const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
3360       Объявляет — FFormatNamedArguments Arguments;
3361       Вызывает Arguments.Emplace(TEXT("RequiredBytes"), FText::AsMemory(LocalDiskSpaceRequired, &FormatOptions, nullptr, EMemoryUnitStandard::SI))
3362       Объявляет — FText OutOfDiskSpaceDuringInstall = FText::Format(NSLOCTEXT("BuildPatchInstallError", "InstallationWriteFailed", "Low-level failure to write files to disk during installation. Verify there is sufficient disk space. {RequiredBytes} more is required."), Arguments);
3366       Вызывает InstallerError->SetError( EBuildPatchInstallError::OutOfDiskSpace, DiskSpaceErrorCodes::DuringInstallation, 0, MoveTemp(OutOfDiskSpaceDuringInstall))
3371       Выходит из ближайшего цикла или switch — break;
3373     Ветка EConstructionError::CannotCreateFile
3375       Если (bReportAnalytic)
3377         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, CurrentFile.CreateFilePlatformLastError, TEXT("Could Not Create File"))
3379       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Could not create %ls (LastError=%d)", *CurrentFile.BuildFilename, CurrentFile.CreateFilePlatformLastError)
3380       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::FileCreateFail, CurrentFile.CreateFilePlatformLastError)
3381       Выходит из ближайшего цикла или switch — break;
3383     Ветка EConstructionError::CloseError
3385       Если (bReportAnalytic)
3387         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Could Not Close File"))
3389       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Could not close %ls", *CurrentFile.BuildFilename)
3390       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::CloseFileError)
3391       Выходит из ближайшего цикла или switch — break;
3393     Ветка EConstructionError::MissingChunk
3395       Если (bReportAnalytic)
3397         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Missing Chunk"))
3400       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Failed %ls due to missing chunk %ls (can be 0000 if unknown)", *CurrentFile.BuildFilename, *WriteToString<64>(CurrentFile.ErrorContextGuid))
3401       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::MissingChunkData)
3402       Выходит из ближайшего цикла или switch — break;
3404     Ветка EConstructionError::SerializeError
3406       Если (bReportAnalytic)
3408         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Serialization Error"))
3410       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Failed %ls due to serialization error", *CurrentFile.BuildFilename)
3411       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::SerializationError)
3412       Выходит из ближайшего цикла или switch — break;
3414     Ветка EConstructionError::TrackingError
3416       Если (bReportAnalytic)
3418         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Tracking Error"))
3420       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Failed %ls due to untracked chunk %ls (can be 0000 if unknown)", *CurrentFile.BuildFilename, *WriteToString<64>(CurrentFile.ErrorContextGuid))
3421       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::TrackingError)
3422       Выходит из ближайшего цикла или switch — break;
3424     Ветка EConstructionError::InvalidSymlink
3426       Если (bReportAnalytic)
3428         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Symlink present when not allowed"))
3430       Вызывает UE_LOGF(LogBuildPatchFileConstructor, Error, "File manifest includes symlinks when they are forbidden %ls", *CurrentFile.BuildFilename)
3431       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::SymlinkCreateForbidden)
3432       Выходит из ближайшего цикла или switch — break;
3434     Ветка EConstructionError::InternalConsistencyError
3436       Если (bReportAnalytic)
3438         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Internal Consistency Error"))
3440       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Failed %ls due to internal consistency checking failure", *CurrentFile.BuildFilename)
3441       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::InternalConsistencyFailure)
3442       Выходит из ближайшего цикла или switch — break;
3444     Ветка EConstructionError::MissingFileInfo
3446       Если (bReportAnalytic)
3448         Вызывает InstallerAnalytics->RecordConstructionError(CurrentFile.BuildFilename, INDEX_NONE, TEXT("Missing File Manifest"))
3450       Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: Missing file manifest for %ls", *CurrentFile.BuildFilename)
3451       Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::MissingFileInfo)
3452       Выходит из ближайшего цикла или switch — break;
3454     Ветка EConstructionError::FailedInitialSizeCheck
3461       Если (CurrentFile.ConstructionIndex == 0 && CurrentFile.StartPosition == 0)
3464         Вызывает ResumeData.RemoveResumeData()
3466       Выходит из ближайшего цикла или switch — break;
3468     Ветка EConstructionError::Aborted
3471       Выходит из ближайшего цикла или switch — break;
3476   Выбор ветви — switch (CurrentFile.ConstructionError)
3479     Ветка EConstructionError::FailedWrite
3480     Ветка EConstructionError::MissingChunk
3481     Ветка EConstructionError::Aborted
3483       Выходит из ближайшего цикла или switch — break;
3487     Ветка EConstructionError::CannotCreateFile
3488     Ветка EConstructionError::CloseError
3489     Ветка EConstructionError::SerializeError
3490     Ветка EConstructionError::TrackingError
3491     Ветка EConstructionError::OutboundDataError
3492     Ветка EConstructionError::InternalConsistencyError
3494       Если (!FileSystem->DeleteFile(*CurrentFile.NewFilename))
3496         Вызывает UE_LOGF(LogBuildPatchServices, Warning, "FBuildPatchFileConstructor: Error deleting file: %ls (Error Code %i)", *CurrentFile.NewFilename, FPlatformMisc::GetLastError())
3498       Выходит из ближайшего цикла или switch — break;
3503   Если (CurrentFile.ConstructionError != EConstructionError::OutboundDataError)
3506     Вызывает Abort()
3509 Иначе
3511   Вызывает OnFileIsStaged().Broadcast(CurrentFile.BuildFilename)
```

<a id="sym-1497193"></a>

## FBuildPatchFileConstructor::StartFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 3515 · function

```
void FBuildPatchFileConstructor::StartFile(FFileConstructionState & CurrentFile,const FResumeData & ResumeData)
```

AST · строки 3515–3569

```
3517 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Constructor_StartFile)
3519 Вызывает InitFile(CurrentFile, ResumeData)
3521 Если (CurrentFile.bSkippedConstruction)
3523   Завершает вызов без значения
3526 Если (CurrentFile.Stage == EFileStage::Incomplete && CurrentFile.bSuccess)
3528   Вызывает ResumeFile(CurrentFile)
3536   Объявляет — TSet<FGuid> RemainingNeededChunks = ChunkReferenceTracker->GetReferencedChunks();
3538   Объявляет — uint64 NewDownloadRequirement = 0;
3539   Объявляет — FRWScopeLock ChunkLock(ChunkLocationsLock, SLT_Write);
3540   Перебор — for (FGuid& NeededChunk : RemainingNeededChunks)
3542     Объявляет — EConstructorChunkLocation* LocationPtr = ChunkLocations.Find(NeededChunk);
3543     Если (LocationPtr && *LocationPtr == EConstructorChunkLocation::Cloud)
3545       Обновляет NewDownloadRequirement операцией += с Configuration.ManifestSet->GetChunkInfo(NeededChunk)->FileSize
3549   Записывает в DownloadRequirement значение NewDownloadRequirement
3550   Вызывает CloudSource->PostRequiredByteCount(DownloadRequirement)
3555 Если (!HandleInitialDiskSizeCheck(*CurrentFile.FileManifest, CurrentFile.StartPosition))
3557   Записывает в CurrentFile.bSuccess значение false
3558   Записывает в CurrentFile.ConstructionError значение EConstructionError::FailedInitialSizeCheck
3561 Если (!bIsDownloadStarted)
3563   Записывает в bIsDownloadStarted значение true
3564   Вызывает FileConstructorStat->OnResumeCompleted()
3567 Вызывает OpenFileToConstruct(CurrentFile)
```

<a id="sym-1497194"></a>

## FBuildPatchFileConstructor::ConstructFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 3571 · function

```
void FBuildPatchFileConstructor::ConstructFiles(FResumeData & ResumeData)
```

AST · строки 3571–4366

```
3573 Записывает в MaxWriteBatchSize значение FFileConstructorConfig::DefaultIOBatchSizeMB
3574 Если (GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ConstructorIOBatchSizeMB"), (int32&)MaxWriteBatchSize, GEngineIni))
3576   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Got INI ConstructorIOBatchSizeMB = %d", MaxWriteBatchSize)
3578 Если (Configuration.IOBatchSizeMB.IsSet())
3580   Записывает в MaxWriteBatchSize значение FMath::Max(1, Configuration.IOBatchSizeMB.Get(MaxWriteBatchSize))
3581   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Got override ConstructorIOBatchSizeMB = %d", MaxWriteBatchSize)
3583 Обновляет MaxWriteBatchSize операцией <<= с 20
3585 Записывает в IOBufferSize значение FFileConstructorConfig::DefaultIOBufferSizeMB
3586 Если (GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ConstructorIOBufferSizeMB"), (int32&)IOBufferSize, GEngineIni))
3588   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Got INI ConstructorIOBufferSizeMB = %d", IOBufferSize)
3590 Если (Configuration.IOBufferSizeMB.IsSet())
3592   Записывает в IOBufferSize значение FMath::Max(1, Configuration.IOBufferSizeMB.Get(IOBufferSize))
3593   Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Got override ConstructorIOBufferSizeMB = %d", IOBufferSize)
3595 Обновляет IOBufferSize операцией <<= с 20
3599 Объявляет — TArray<uint8> IOBuffer;
3602 Если (!Configuration.bInstallToMemory && !Configuration.bConstructInMemory)
3605   Объявляет — uint32 LargestChunkSize = 0;
3606   Перебор — for (const FFileToConstruct& FileToConstruct : ConstructionList)
3608     Если (FileToConstruct.FileManifest)
3610       Перебор — for (const FChunkPart& ChunkPart : FileToConstruct.FileManifest->ChunkParts)
3612         Если (ChunkPart.Size > LargestChunkSize)
3614           Записывает в LargestChunkSize значение ChunkPart.Size
3620   Если (LargestChunkSize > MaxWriteBatchSize)
3622     Записывает в MaxWriteBatchSize значение LargestChunkSize
3623     Вызывает UE_LOGF(LogBuildPatchServices, Display, "Increasing batch size to fit any chunk size: %u bytes", MaxWriteBatchSize)
3625     Если (MaxWriteBatchSize > IOBufferSize)
3627       Записывает в IOBufferSize значение MaxWriteBatchSize
3628       Вызывает UE_LOGF(LogBuildPatchServices, Display, "Increasing IO buffer size to fit batch size: %u bytes", IOBufferSize)
3632   Вызывает IOBuffer.SetNumUninitialized(IOBufferSize)
3635 Объявляет — uint64 ConstructStartCycles = FPlatformTime::Cycles64();
3636 Объявляет — uint64 WriteDoneCycles = 0;
3637 Объявляет — uint64 ReadDoneCycles = 0;
3638 Объявляет — uint64 ReadCheckCycles = 0;
3639 Объявляет — uint64 CloudTickCycles = 0;
3640 Объявляет — uint64 HashCycles = 0;
3641 Объявляет — uint64 WaitCycles = 0;
3642 Объявляет — uint64 WriteStartCycles = 0;
3646 Объявляет — TArray<TUniquePtr<FFileConstructionState>> ActiveFiles;
3649 Объявляет — TArray<TUniquePtr<FBatchState>> Batches;
3651 Операция — struct Range { uint64 Start=0, End=0; }
3655 Объявляет — TArray<Range, TInlineAllocator<3>> IOBufferFreeBlockList;
3656 Вызывает IOBufferFreeBlockList.Add({0, (uint64)IOBuffer.Num()})
3658 Объявляет — auto SortAndCoalesceFreeList = [](TArray<Range, TInlineAllocator<3>>& FreeList) { // Sort the list on Start. Algo::SortBy(FreeList, &Range::Start, TLess<uint64>()); // go over everything and coalesce anything that's adjacent. for (int32 i=0; i<FreeList.Num() - 1; i++) { if (FreeList[i].End == FreeList[i+1].Start) { // Extend us. FreeList[i].End = FreeList[i+1].End; // Remove them. FreeList.RemoveAt(i+1); // Recheck us. i--; } } };
3687 Объявляет — bool bStillProcessingFiles = true;
3688 Цикл — for (;bStillProcessingFiles;)
3690   Объявляет — bool bHasAnyFileFailed = false;
3695   Если (Batches.Num() && ((Batches[0]->bIsWriting && Batches[0]->bIsFinished.load(std::memory_order_acquire)) || Batches[0]->bIsEmptyFileSentinel))
3698     Объявляет — uint64 WriteDoneStartCycles = FPlatformTime::Cycles64();
3700     Объявляет — FFileConstructionState* File = Batches[0]->OwningFile;
3701     Операция — File->OutstandingBatches--
3703     Если (!Configuration.bInstallToMemory && !Configuration.bConstructInMemory)
3707       Если (Batches[0]->BatchBuffer.GetSize())
3709         Объявляет — uint64 BufferBase = (uint64)((uint8*)Batches[0]->BatchBuffer.GetData() - (uint8*)IOBuffer.GetData());
3711         Вызывает IOBufferFreeBlockList.Add({BufferBase, BufferBase + Batches[0]->BatchBuffer.GetSize()})
3712         Вызывает SortAndCoalesceFreeList(IOBufferFreeBlockList)
3715       Если (File->NewFile->IsError())
3717         Записывает в File->bSuccess значение false
3723         Записывает в File->ConstructionError значение EConstructionError::FailedWrite
3725       Иначе
3727         Вызывает StartTruncateChunkDbForCompletedBatch(*Batches[0])
3731     Вызывает Batches.RemoveAt(0)
3735     Если (File->NextChunkPartToRead == File->FileManifest->ChunkParts.Num() && File->OutstandingBatches == 0)
3738       Вызывает CompleteConstructedFile(*File, ResumeData)
3740       Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Completed file: %ls, New ActiveFileCount = %d", *File->BuildFilename, ActiveFiles.Num() - 1)
3743       Вызывает check (ActiveFiles[0].Get() == File)
3746       Вызывает ActiveFiles.RemoveAt(0)
3750       Если (ActiveFiles.Num())
3752         Вызывает FileConstructorStat->OnFileStarted(ActiveFiles[0]->BuildFilename, ActiveFiles[0]->FileManifest->FileSize)
3756     Обновляет WriteDoneCycles операцией += с FPlatformTime::Cycles64() - WriteDoneStartCycles
3760   Если (Batches.Num())
3762     Объявляет — uint64 ReadDoneStartCycles = FPlatformTime::Cycles64();
3768     Перебор — for (TUniquePtr<FBatchState>& Batch : Batches)
3770       Если (Batch->bIsReading)
3772         Если (Batch->bIsFinished.load(std::memory_order_acquire))
3774           Объявляет — FFileConstructionState* File = Batch->OwningFile;
3776           Вызывает CompleteReadBatch(*File->FileManifest, *Batch.Get())
3777           Записывает в Batch->bIsReading значение false
3778           Записывает в Batch->bNeedsWrite значение true
3782           Если (File->ConstructionError == EConstructionError::None && Batch->Error != EConstructionError::None)
3785             Записывает в File->ErrorContextGuid значение Batch->ErrorContextGuid
3786             Записывает в File->ConstructionError значение Batch->Error
3787             Записывает в File->bSuccess значение false
3790         Иначе
3793           Выходит из ближайшего цикла или switch — break;
3799     Обновляет ReadDoneCycles операцией += с FPlatformTime::Cycles64() - ReadDoneStartCycles
3803   Перебор — for (TUniquePtr<FFileConstructionState>& File : ActiveFiles)
3805     Если (File->bSuccess && bShouldAbort)
3808       Записывает в File->ConstructionError значение EConstructionError::Aborted
3809       Записывает в File->bSuccess значение false
3812     Обновляет bHasAnyFileFailed операцией |= с !File->bSuccess
3818   Если (bHasAnyFileFailed)
3820     Вызывает CloudSource->Abort()
3823   Если (!bIsPaused && !bHasAnyFileFailed)
3829     Объявляет — bool bCheckForAnotherRead = true;
3830     Цикл с условием — while (bCheckForAnotherRead)
3832       Объявляет — double ReadCheckStartCycles = FPlatformTime::Cycles64();
3834       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_ReadCheck)
3837       Записывает в bCheckForAnotherRead значение false
3839       Объявляет — bool bNeedsIoBufferSpace = !Configuration.bInstallToMemory && !Configuration.bConstructInMemory;
3841       Объявляет — int32 BiggestFreeBlockSize = 0;
3842       Объявляет — int32 BiggestFreeBlockSlotIndex = 0;
3843       Если (bNeedsIoBufferSpace)
3845         Цикл — for (int32 Slot = 0; Slot < IOBufferFreeBlockList.Num(); Slot++)
3847           Если (IOBufferFreeBlockList[Slot].End - IOBufferFreeBlockList[Slot].Start > BiggestFreeBlockSize)
3849             Записывает в BiggestFreeBlockSize значение IOBufferFreeBlockList[Slot].End - IOBufferFreeBlockList[Slot].Start
3850             Записывает в BiggestFreeBlockSlotIndex значение Slot
3855       Если (!bNeedsIoBufferSpace || BiggestFreeBlockSize > 0)
3858         Объявляет — FFileConstructionState* FileToStart = nullptr;
3859         Объявляет — int32 ActiveFileCount = ActiveFiles.Num();
3860         Если (ActiveFileCount && ActiveFiles[ActiveFileCount-1]->NextChunkPartToRead < ActiveFiles[ActiveFileCount-1]->FileManifest->ChunkParts.Num())
3862           Записывает в FileToStart значение ActiveFiles[ActiveFileCount-1].Get()
3866         Если (!FileToStart)
3870           Объявляет — int32 IndexToConstruct = NextIndexToConstruct.load(std::memory_order_acquire);
3871           Объявляет — bool bAnotherFileExists = IndexToConstruct < ConstructionList.Num();
3873           Объявляет — bool bAllowAnotherFile = ActiveFiles.Num() == 0;
3874           Если (!bAllowAnotherFile && bAnotherFileExists)
3876             Если (bAllowMultipleFilesInFlight)
3878               Записывает в bAllowAnotherFile значение true
3884               Если (Configuration.bInstallToMemory || Configuration.bConstructInMemory)
3893                 Объявляет — uint64 TotalActiveData = 0;
3894                 Перебор — for (const TUniquePtr<FFileConstructionState>& ActiveFile : ActiveFiles)
3896                   Объявляет — const TArray64<uint8>& Data = MemoryOutputFiles[ActiveFile->BuildFilename];
3897                   Обновляет TotalActiveData операцией += с Data.Num()
3902                 Объявляет — uint64 NeededData = ConstructionList[IndexToConstruct].FileManifest->FileSize;
3904                 Записывает в bAllowAnotherFile значение (TotalActiveData + NeededData) < IOBufferSize
3910           Если (bAllowAnotherFile && bAnotherFileExists)
3914             Объявляет — bool bDelayForDependencies = false;
3915             Если (ConstructionList[IndexToConstruct].LatestDependentInstallSource != -1)
3919               Если (ActiveFileCount && ActiveFiles[0]->ConstructionIndex <= ConstructionList[IndexToConstruct].LatestDependentInstallSource)
3921                 Если (bShouldLogNextDependencyWait)
3923                   Записывает в bShouldLogNextDependencyWait значение false
3925                   Вызывает UE_LOGF(LogBuildPatchServices, Display, "Delaying %ls, active head is %ls, waiting for %ls %d/%d", *Configuration.ConstructList[IndexToConstruct], *Configuration.ConstructList[ActiveFiles[0]->ConstructionIndex], *Configuration.ConstructList[ConstructionList[IndexToConstruct].LatestDependentInstallSource], ActiveFiles[0]->ConstructionIndex, ConstructionList[IndexToConstruct].LatestDependentInstallSource )
3934                 Записывает в bDelayForDependencies значение true
3938             Если (!bDelayForDependencies)
3940               Объявляет — const FString &StagingFileName = ConstructionList[IndexToConstruct].StagingFilename;
3941               Объявляет — TUniquePtr<FFileConstructionState> AnotherFileCandidate = MakeUnique<FFileConstructionState>( ConstructionList[IndexToConstruct].FileManifest, Configuration.ConstructList[IndexToConstruct], Configuration.StagingDirectory / StagingFileName);
3946               Записывает в AnotherFileCandidate->Stage значение GetFileStage(*AnotherFileCandidate, ResumeData)
3949               Объявляет — const bool bDelayForCompleteFile = AnotherFileCandidate->Stage == EFileStage::Complete && ActiveFiles.Num() > 0;
3951               Если (!bDelayForCompleteFile)
3954                 Вызывает NextIndexToConstruct.fetch_add(1, std::memory_order_acq_rel)
3957                 Вызывает UE_LOGF(LogBuildPatchFileConstructor, Log, "Constructing file %ls (%ls)", *Configuration.ConstructList[IndexToConstruct], *StagingFileName)
3959                 Объявляет — TUniquePtr<FFileConstructionState> AnotherFile = MoveTemp(AnotherFileCandidate);
3961                 Записывает в AnotherFile->BaseReferenceIndex значение 0
3962                 Если (IndexToConstruct)
3964                   Записывает в AnotherFile->BaseReferenceIndex значение FileCompletionPositions[IndexToConstruct - 1]
3967                 Записывает в AnotherFile->ConstructionIndex значение IndexToConstruct
3969                 Вызывает TRACE_BOOKMARK(TEXT("Starting File: %s [%u]"), *AnotherFile->BuildFilename, AnotherFile->FileManifest->ChunkParts.Num())
3971                 Вызывает UE_LOGF(LogBuildPatchServices, Display, "Starting File: %ls [%ls bytes, %d chunks], New ActiveFileCount = %d", *AnotherFile->BuildFilename, *FormatNumber(AnotherFile->FileManifest->FileSize), AnotherFile->FileManifest->ChunkParts.Num(), ActiveFiles.Num() + 1)
3977                 Вызывает StartFile(*AnotherFile.Get(), ResumeData)
3979                 Если (AnotherFile->bSkippedConstruction)
3982                   Записывает в bCheckForAnotherRead значение true
3984                 Иначе
3988                   Если (ActiveFileCount == 0)
3990                     Вызывает FileConstructorStat->OnFileStarted(AnotherFile->BuildFilename, AnotherFile->FileManifest->FileSize)
3993                   Записывает в FileToStart значение AnotherFile.Get()
3994                   Вызывает ActiveFiles.Push(MoveTemp(AnotherFile))
3997               Иначе
3999                 Вызывает UE_LOGF(LogBuildPatchServices, Verbose, "Delaying %ls due to it complete and should be processed after active files.", *Configuration.ConstructList[IndexToConstruct])
4006           Иначе
4010             Если (ActiveFiles.Num() == 0)
4012               Записывает в bStillProcessingFiles значение false
4019         Если (FileToStart && !FileToStart->bSuccess)
4021           Записывает в bHasAnyFileFailed значение true
4024         Если (FileToStart && FileToStart->bSuccess)
4026           Если (FileToStart->FileManifest->ChunkParts.Num() == 0)
4031             Объявляет — TUniquePtr<FBatchState> Batch = MakeUnique<FBatchState>();
4032             Записывает в Batch->bNeedsWrite значение false
4033             Записывает в Batch->bIsReading значение false
4034             Записывает в Batch->OwningFile значение FileToStart
4035             Записывает в Batch->bIsEmptyFileSentinel значение true
4036             Вызывает Batch->bIsFinished.store(false, std::memory_order_release)
4037             Операция — FileToStart->OutstandingBatches++
4039             Вызывает Batches.Add(MoveTemp(Batch))
4041             Записывает в bCheckForAnotherRead значение true
4043           Иначе
4043             Если (Configuration.bInstallToMemory || Configuration.bConstructInMemory)
4046               Объявляет — TArray64<uint8>& Output = MemoryOutputFiles[FileToStart->BuildFilename];
4051               Объявляет — TUniquePtr<FBatchState> Batch = MakeUnique<FBatchState>();
4052               Записывает в Batch->bNeedsWrite значение true
4053               Записывает в Batch->bIsReading значение true
4054               Записывает в Batch->OwningFile значение FileToStart
4055               Вызывает Batch->bIsFinished.store(false, std::memory_order_release)
4057               Записывает в Batch->BatchBuffer значение FMutableMemoryView(Output.GetData(), FileToStart->FileManifest->FileSize)
4059               Вызывает StartReadBatch(*FileToStart, *Batch.Get())
4062               Если (Batch->BatchBuffer.GetSize() != FileToStart->FileManifest->FileSize)
4064                 Записывает в FileToStart->bSuccess значение false
4065                 Записывает в FileToStart->ConstructionError значение EConstructionError::InternalConsistencyError
4066                 Записывает в bHasAnyFileFailed значение true
4068                 Вызывает UE_LOGF(LogBuildPatchServices, Error, "Memory construction setup failed - batch buffer didn't fill entirely: Expected %llu, got %llu. File %ls", FileToStart->FileManifest->FileSize, Batch->BatchBuffer.GetSize(), *FileToStart->BuildFilename)
4073               Иначе
4075                 Записывает в bCheckForAnotherRead значение true
4076                 Вызывает Batches.Push(MoveTemp(Batch))
4079             Иначе
4081               Объявляет — uint32 MaxBufferSize = BiggestFreeBlockSize;
4082               Если (MaxBufferSize > MaxWriteBatchSize)
4084                 Записывает в MaxBufferSize значение MaxWriteBatchSize
4091               Объявляет — uint32 MaxFileBatchSize = 0;
4092               Объявляет — const TArray<FChunkPart>& FileChunkParts = FileToStart->FileManifest->ChunkParts;
4093               Объявляет — uint32 NextChunkSize = FileChunkParts[FileToStart->NextChunkPartToRead].Size;
4095               Цикл — for (int32 ChunkPartIndex = FileToStart->NextChunkPartToRead; ChunkPartIndex < FileChunkParts.Num(); ChunkPartIndex++)
4099                 Обновляет MaxFileBatchSize операцией += с FileChunkParts[ChunkPartIndex].Size
4100                 Если (MaxFileBatchSize >= MaxWriteBatchSize)
4103                   Записывает в MaxFileBatchSize значение MaxWriteBatchSize
4104                   Выходит из ближайшего цикла или switch — break;
4111               Если (NextChunkSize > MaxBufferSize && Batches.Num() == 0)
4114                 Записывает в FileToStart->bSuccess значение false
4115                 Записывает в FileToStart->ConstructionError значение EConstructionError::InternalConsistencyError
4116                 Вызывает UE_LOGF(LogBuildPatchServices, Error, "Chunk size encountered larger than batch buffer size! %u vs %u", NextChunkSize, MaxBufferSize)
4117                 Записывает в bHasAnyFileFailed значение true
4122               Если (MaxBufferSize >= MaxFileBatchSize)
4124                 Объявляет — TUniquePtr<FBatchState> Batch = MakeUnique<FBatchState>();
4125                 Записывает в Batch->bNeedsWrite значение true
4126                 Записывает в Batch->bIsReading значение true
4127                 Записывает в Batch->OwningFile значение FileToStart
4128                 Записывает в Batch->BatchBuffer значение FMutableMemoryView(IOBuffer.GetData() + IOBufferFreeBlockList[BiggestFreeBlockSlotIndex].Start, MaxBufferSize)
4129                 Вызывает Batch->bIsFinished.store(false, std::memory_order_release)
4130                 Вызывает StartReadBatch(*FileToStart, *Batch.Get())
4134                 Обновляет IOBufferFreeBlockList[BiggestFreeBlockSlotIndex].Start операцией += с Batch->BatchBuffer.GetSize()
4135                 Если (IOBufferFreeBlockList[BiggestFreeBlockSlotIndex].Start == IOBufferFreeBlockList[BiggestFreeBlockSlotIndex].End)
4138                   Вызывает IOBufferFreeBlockList.RemoveAt(BiggestFreeBlockSlotIndex)
4139                   Вызывает SortAndCoalesceFreeList(IOBufferFreeBlockList)
4142                 Записывает в bCheckForAnotherRead значение true
4144                 Вызывает UE_LOGF(LogBuildPatchServices, VeryVerbose, "Starting ReadBatch: %d, Chunks=%d, Bytes=%ls, Batches=%d", Batch->BatchId, Batch->ChunkCount, *FormatNumber(Batch->BatchBuffer.GetSize()), Batches.Num() + 1 )
4151                 Вызывает Batches.Push(MoveTemp(Batch))
4157       Обновляет ReadCheckCycles операцией += с FPlatformTime::Cycles64() - ReadCheckStartCycles
4163     Если (Batches.Num() && Batches[0]->bNeedsWrite && !Batches[0]->bIsReading)
4165       Объявляет — uint64 WriteStartStartCycles = FPlatformTime::Cycles64();
4167       Объявляет — FFileConstructionState* FirstFile = ActiveFiles[0].Get();
4168       Если (Configuration.bInstallToMemory || Configuration.bConstructInMemory)
4173         Записывает в Batches[0]->bNeedsWrite значение false
4174         Записывает в Batches[0]->bIsWriting значение true
4175         Вызывает Batches[0]->bIsFinished.store(true, std::memory_order_release)
4176         Вызывает WakeUpDispatchThreadEvent->Trigger()
4178       Иначе
4180         Записывает в Batches[0]->bNeedsWrite значение false
4181         Записывает в Batches[0]->bIsWriting значение true
4182         Вызывает Batches[0]->bIsFinished.store(false, std::memory_order_release)
4185         Вызывает UE_LOGF(LogBuildPatchServices, VeryVerbose, "Writing Batch: %d, file %ls [%d - %d]", Batches[0]->BatchId, *FirstFile->BuildFilename, Batches[0]->StartChunkPartIndex, Batches[0]->StartChunkPartIndex + Batches[0]->ChunkCount )
4192         Объявляет — IConstructorChunkSource::FRequestProcessFn WriteFn = CreateWriteRequest(FirstFile->NewFile.Get(), *Batches[0].Get());
4193         Вызывает QueueGenericThreadTask(WriteThreadIndex, MoveTemp(WriteFn))
4196       Объявляет — uint64 HashStartCycles = FPlatformTime::Cycles64();
4197       Обновляет WriteStartCycles операцией += с HashStartCycles - WriteStartStartCycles
4200       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_Hash)
4201       Вызывает FirstFile->HashState.Update((const uint8*)Batches[0]->BatchBuffer.GetData(), Batches[0]->BatchBuffer.GetSize())
4203       Обновляет HashCycles операцией += с FPlatformTime::Cycles64() - HashStartCycles
4217   Если (ActiveFiles.Num())
4222     Объявляет — FFileConstructionState* File = ActiveFiles[0].Get();
4224     Объявляет — uint64 CurrentFileProgress;
4225     Вызывает File->ProgressLock.Lock()
4226     Записывает в CurrentFileProgress значение File->Progress
4227     Вызывает File->ProgressLock.Unlock()
4229     Если (CurrentFileProgress != File->LastSeenProgress)
4232       Вызывает CountBytesProcessed(CurrentFileProgress - File->LastSeenProgress)
4233       Записывает в File->LastSeenProgress значение CurrentFileProgress
4234       Вызывает FileConstructorStat->OnFileProgress(File->BuildFilename, CurrentFileProgress)
4238   Объявляет — uint32 WaitTimeMs = TNumericLimits<uint32>::Max();
4240   Объявляет — uint64 CloudTickStartCycles = FPlatformTime::Cycles64();
4242   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_TickCloud)
4254   Объявляет — uint32 MaxDownloads = FMath::Max(1U, FMath::DivideAndRoundUp(MaxWriteBatchSize, ExpectedChunkSize));
4259   Если (Configuration.bInstallToMemory || Configuration.bConstructInMemory)
4261     Записывает в MaxDownloads значение FMath::Max(1U, FMath::DivideAndRoundUp(IOBufferSize, ExpectedChunkSize))
4266   Вызывает CloudSource->Tick(!bIsPaused && !bHasAnyFileFailed, WaitTimeMs, MaxDownloads)
4268   Обновляет CloudTickCycles операцией += с FPlatformTime::Cycles64() - CloudTickStartCycles
4271   Объявляет — int32 ActiveReadBatches = 0;
4272   Объявляет — int32 ActiveWriteBatches = 0;
4273   Объявляет — int32 EmptyFileBatches = 0;
4274   Перебор — for (const TUniquePtr<FBatchState>& _Batch : Batches)
4276     Обновляет EmptyFileBatches операцией += с _Batch->bIsEmptyFileSentinel ? 1 : 0
4277     Обновляет ActiveReadBatches операцией += с _Batch->bIsReading ? 1 : 0
4278     Обновляет ActiveWriteBatches операцией += с _Batch->bIsWriting ? 1 : 0
4282   Объявляет — bool bAsyncJobExists = ActiveReadBatches || ActiveWriteBatches;
4284   Если (bHasAnyFileFailed)
4287     Если (!bAsyncJobExists)
4289       Выходит из ближайшего цикла или switch — break;
4293   Вызывает TRACE_INT_VALUE(TEXT("BPS.FC.ActiveFiles"), ActiveFiles.Num())
4294   Вызывает TRACE_INT_VALUE(TEXT("BPS.FC.ActiveReadBatches"), ActiveReadBatches)
4296   Если (bStillProcessingFiles && bAsyncJobExists)
4299     Если (WaitTimeMs == TNumericLimits<uint32>::Max())
4301       Записывает в WaitTimeMs значение 15*1000
4304     Объявляет — uint64 WaitStartCycles = FPlatformTime::Cycles64();
4305     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CFFC_Waiting)
4307     Вызывает WakeUpDispatchThreadEvent->Wait(WaitTimeMs)
4309     Обновляет WaitCycles операцией += с FPlatformTime::Cycles64() - WaitStartCycles
4317 Если (ActiveFiles.Num())
4319   Перебор — for (TUniquePtr<FFileConstructionState>& File : ActiveFiles)
4321     Если (!File->bSuccess && File->ConstructionError != EConstructionError::Aborted)
4323       Вызывает CompleteConstructedFile(*File.Get(), ResumeData)
4328   Перебор — for (TUniquePtr<FFileConstructionState>& File : ActiveFiles)
4330     Если (!File->bSuccess && File->ConstructionError != EConstructionError::Aborted)
4332       Переходит к следующей итерации — continue;
4335     Если (File->bSuccess)
4337       Записывает в File->bSuccess значение false
4338       Записывает в File->ConstructionError значение EConstructionError::Aborted
4340     Вызывает CompleteConstructedFile(*File.Get(), ResumeData)
4344 Если (CorruptFiles.Num() > 0)
4346   Вызывает Abort()
4347   Вызывает UE_LOGF(LogBuildPatchServices, Error, "FBuildPatchFileConstructor: The %d files are corrupt.", CorruptFiles.Num())
4348   Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::OutboundCorrupt)
4351 Объявляет — uint64 ConstructCycles = FPlatformTime::Cycles64() - ConstructStartCycles;
4352 Объявляет — uint64 UnaccountedForCycles = ConstructCycles - HashCycles - WaitCycles - ReadCheckCycles - ReadDoneCycles - WriteStartCycles - WriteDoneCycles - CloudTickCycles;
4354 Объявляет — double ConstructSec = FPlatformTime::ToSeconds64(ConstructCycles);
4355 Вызывает UE_LOGF(LogBuildPatchServices, Display, "Construction done: %.2f sec. Hash %.1f%% Wait %.1f%% ReadCheck %.1f%% WriteStart %.1f%% ReadDone %.1f%% WriteDone %.1f%% CloudTick %.1f%% Unaccounted %.1f%%", ConstructSec, 100.0 * HashCycles / ConstructCycles, 100.0 * WaitCycles / ConstructCycles, 100.0 * ReadCheckCycles / ConstructCycles, 100.0 * WriteStartCycles / ConstructCycles, 100.0 * ReadDoneCycles / ConstructCycles, 100.0 * WriteDoneCycles / ConstructCycles, 100.0 * CloudTickCycles / ConstructCycles, 100.0 * UnaccountedForCycles / ConstructCycles )
```

<a id="sym-1497195"></a>

## FBuildPatchFileConstructor::ConstructFiles::__anon54c3c6a00902

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 3659 · function

```
FBuildPatchFileConstructor::ConstructFiles::__anon54c3c6a00902(TArray<Range, TInlineAllocator<3>>& FreeList)
```

Лямбда AST · строки 3659–3678

```
3658 Захват лямбды — []
3661 Вызывает Algo::SortBy(FreeList, &Range::Start, TLess<uint64>())
3664 Цикл — for (int32 i=0; i<FreeList.Num() - 1; i++)
3666   Если (FreeList[i].End == FreeList[i+1].Start)
3669     Записывает в FreeList[i].End значение FreeList[i+1].End
3672     Вызывает FreeList.RemoveAt(i+1)
3675     Операция — i--
```

<a id="sym-1497196"></a>

## FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 4368 · function

```
void FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles(const FString & StagingDirectory) const
```

AST · строки 4368–4393

```
4371 Объявляет — TSet<FString> AllStagedFiles;
4372 Вызывает IFileManager::Get().IterateDirectory(*StagingDirectory, [&AllStagedFiles, StagingDirectory](const TCHAR* Filename, bool) { AllStagedFiles.Add(FString(Filename).Mid(StagingDirectory.Len() + 1)); // get relative path. return true; })
4378 Объявляет — TSet<FString> NecessaryStagedFiles;
4379 Вызывает Algo::Transform(ConstructionList, NecessaryStagedFiles, [](const FFileToConstruct& FileToConstruct) { return FileToConstruct.StagingFilename; })
4384 Объявляет — const TSet<FString> UnnecessaryFiles = AllStagedFiles.Difference(NecessaryStagedFiles);
4385 Перебор — for (const FString& Filename : UnnecessaryFiles)
4387   Вызывает UE_LOGF(LogBuildPatchFileConstructor, Log, "RemoveUnnecessaryStagedFiles: Deleting unnecessary staged file %ls", *Filename)
4388   Если (!FileSystem->DeleteFile(*(StagingDirectory / Filename)))
4390     Вызывает UE_LOGF(LogBuildPatchServices, Error, "RemoveUnnecessaryStagedFiles: Error deleting file: %ls (Error Code %i)", *Filename, FPlatformMisc::GetLastError())
```

<a id="sym-1497197"></a>

## FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles::__anon54c3c6a00a02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 4372 · function

```
FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles::__anon54c3c6a00a02(const TCHAR* Filename, bool)
```

Лямбда AST · строки 4372–4375

```
4372 Захват лямбды — [&AllStagedFiles, StagingDirectory]
4373 Вызывает AllStagedFiles.Add(FString(Filename).Mid(StagingDirectory.Len() + 1))
4374 Возвращает true
```

<a id="sym-1497198"></a>

## FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles::__anon54c3c6a00b02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.cpp, строка 4380 · function

```
FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles::__anon54c3c6a00b02(const FFileToConstruct& FileToConstruct)
```

Лямбда AST · строки 4380–4382

```
4379 Захват лямбды — []
4381 Возвращает FileToConstruct.StagingFilename
```

<a id="sym-1497199"></a>

## BuildPatchServices::FBuildPatchFileConstructor::FBuildPatchFileConstructor

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 130 · prototype

```
BuildPatchServices::FBuildPatchFileConstructor::FBuildPatchFileConstructor(FFileConstructorConfig Configuration,IFileSystem * FileSystem,IConstructorChunkDbChunkSource * ChunkDbChunkSource,IConstructorCloudChunkSource * CloudChunkSource,IConstructorInstallChunkSource * InstallChunkSource,IChunkReferenceTracker * ChunkReferenceTracker,IInstallerError * InstallerError,IInstallerAnalytics * InstallerAnalytics,IMessagePump * MessagePump,IFileConstructorStat * FileConstructorStat,TMap<FGuid,EConstructorChunkLocation> && ChunkLocations)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497154)

Комментарий исходника

```
Constructor
@param Configuration             The configuration for the constructor.
@param FileSystem                The service used to open files.
@param ChunkSource               Pointer to the chunk source.
@param ChunkReferenceTracker     Pointer to the chunk reference tracker.
@param InstallerError            Pointer to the installer error class for reporting fatal errors.
@param InstallerAnalytics        Pointer to the installer analytics handler for reporting events.
@param FileConstructorStat       Pointer to the stat class for receiving updates.
```

<a id="sym-1497200"></a>

## BuildPatchServices::FBuildPatchFileConstructor::~FBuildPatchFileConstructor

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 139 · prototype

```
BuildPatchServices::FBuildPatchFileConstructor::~FBuildPatchFileConstructor()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497158)

Комментарий исходника

```
Default Destructor, will delete the allocated Thread
```

<a id="sym-1497201"></a>

## BuildPatchServices::FBuildPatchFileConstructor::Run

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 141 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::Run()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497166)

<a id="sym-1497202"></a>

## BuildPatchServices::FBuildPatchFileConstructor::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 144 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::SetPaused(bool bInIsPaused)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497159)

Комментарий исходника

```
IControllable interface begin.
```

<a id="sym-1497203"></a>

## BuildPatchServices::FBuildPatchFileConstructor::Abort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 145 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::Abort()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497160)

<a id="sym-1497204"></a>

## BuildPatchServices::FBuildPatchFileConstructor::Reset

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 147 · function

```
void BuildPatchServices::FBuildPatchFileConstructor::Reset()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 147–151

```
150 Вызывает check(false)
```

<a id="sym-1497205"></a>

## BuildPatchServices::FBuildPatchFileConstructor::WakeUpDispatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 154 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::WakeUpDispatch()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497186)

<a id="sym-1497206"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GetRequiredDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 164 · prototype

```
uint64 BuildPatchServices::FBuildPatchFileConstructor::GetRequiredDiskSpace()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497168)

Комментарий исходника

```
Get the disk space that was required to perform the installation. This can change over time and indicates the required
space to _finish_ the installation from the current state. It is not initialized until after resume is processed and returns
zero until that time. Note that since this and GetAvailableDiskSpace are separate accessors there's no guarantee that they
match - e.g. if you call GetRequiredDiskSpace and then GetAvailableDiskSpace immediately afterwards, it's possible the Available
Disk Space value is from a later call. This is highly unlikely due to how rare these updates are, but it's possible. Use these
for UI purposes only.
```

<a id="sym-1497207"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GetAvailableDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 171 · prototype

```
uint64 BuildPatchServices::FBuildPatchFileConstructor::GetAvailableDiskSpace()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497169)

Комментарий исходника

```
Get the disk space that was available when last updating RequiredDiskSpace. See notes with GetRequiredDiskSpace.
It's possible for this to return 0 due to the underlying operating system being unable to report a value in cases of
e.g. the drive being disconnected.
```

<a id="sym-1497208"></a>

## BuildPatchServices::FBuildPatchFileConstructor::HasCorruptFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 177 · prototype

```
bool BuildPatchServices::FBuildPatchFileConstructor::HasCorruptFiles() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497170)

Комментарий исходника

```
Gets flag indicating that at least one file is corrupt due to invalid hash sum.
@return	true if at least one file is corrupt.
```

<a id="sym-1497209"></a>

## BuildPatchServices::FBuildPatchFileConstructor::DECLARE_EVENT_OneParam

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 183 · prototype

```
BuildPatchServices::FBuildPatchFileConstructor::DECLARE_EVENT_OneParam(FBuildPatchFileConstructor,FOnBeforeDeleteFile,const FString &)
```

Явное объявление · строки 183–183

```
Объявляет событие. Аргументы объявления — (FBuildPatchFileConstructor,FOnBeforeDeleteFile,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1497210"></a>

## BuildPatchServices::FBuildPatchFileConstructor::OnBeforeDeleteFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 184 · prototype

```
FOnBeforeDeleteFile & BuildPatchServices::FBuildPatchFileConstructor::OnBeforeDeleteFile()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497171)

<a id="sym-1497211"></a>

## BuildPatchServices::FBuildPatchFileConstructor::DECLARE_EVENT_OneParam

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 190 · prototype

```
BuildPatchServices::FBuildPatchFileConstructor::DECLARE_EVENT_OneParam(FBuildPatchFileConstructor,FOnFileIsStaged,const FString &)
```

Явное объявление · строки 190–190

```
Объявляет событие. Аргументы объявления — (FBuildPatchFileConstructor,FOnFileIsStaged,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1497212"></a>

## BuildPatchServices::FBuildPatchFileConstructor::OnFileIsStaged

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 191 · prototype

```
FOnFileIsStaged & BuildPatchServices::FBuildPatchFileConstructor::OnFileIsStaged()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497172)

<a id="sym-1497213"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GrabFilesInstalledToMemory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 193 · function

```
void BuildPatchServices::FBuildPatchFileConstructor::GrabFilesInstalledToMemory(TMap<FString,TArray64<uint8>> & OutFilesInstalledToMemory)
```

AST · строки 193–196

```
195 Записывает в OutFilesInstalledToMemory значение MoveTemp(MemoryOutputFiles)
```

<a id="sym-1497214"></a>

## BuildPatchServices::FBuildPatchFileConstructor::SetChunkLocation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 200 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::SetChunkLocation(const FGuid & InGuid,EConstructorChunkLocation InNewLocation)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497161)

<a id="sym-1497215"></a>

## BuildPatchServices::FBuildPatchFileConstructor::CountBytesProcessed

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 206 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::CountBytesProcessed(const int64 & ByteCount)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497173)

Комментарий исходника

```
Count additional bytes processed, and set new install progress value
@param ByteCount		Number of bytes to increment by
```

<a id="sym-1497216"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GetRemainingBytes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 211 · prototype

```
int64 BuildPatchServices::FBuildPatchFileConstructor::GetRemainingBytes()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497174)

Комментарий исходника

```
@return the total bytes size of files not yet started construction
```

<a id="sym-1497217"></a>

## BuildPatchServices::FBuildPatchFileConstructor::CalculateInProgressDiskSpaceRequired

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 219 · prototype

```
uint64 BuildPatchServices::FBuildPatchFileConstructor::CalculateInProgressDiskSpaceRequired(const FFileManifest & InProgressFileManifest,uint64 InProgressFileSize)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497175)

Комментарий исходника

```
Calculates the minimum required disk space for the remaining work to be completed, based on a current file, and the list of files left in ConstructionStack.
@param InProgressFileManifest	The manifest for the file currently being constructed.
@param InProgressFileSize		The remaining size required for the file currently being constructed.
@return the number of bytes required on disk to complete the installation.
```

<a id="sym-1497218"></a>

## BuildPatchServices::FBuildPatchFileConstructor::CalculateDiskSpaceRequirementsWithDeleteDuringInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 226 · prototype

```
uint64 BuildPatchServices::FBuildPatchFileConstructor::CalculateDiskSpaceRequirementsWithDeleteDuringInstall(int64 InProgressFileSize)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497176)

Комментарий исходника

```
Calculates the amount of disk space we need to finish the install, needs to be called on file boundaries on the construct thread.
@param InProgressFileSize		The remaining size required for the file currently being constructed.
@return Number of bytes needed to complete the installation, or zero if space will be freed by removing chunks.
```

<a id="sym-1497219"></a>

## BuildPatchServices::FBuildPatchFileConstructor::ConstructFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 232 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::ConstructFiles(FResumeData & ResumeData)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497194)

Комментарий исходника

```
Sequentially build the files required, potentially skipping already created files or resuming partial
files.
```

<a id="sym-1497220"></a>

## BuildPatchServices::FBuildPatchFileConstructor::QueueGenericThreadTask

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 356 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::QueueGenericThreadTask(int32 ThreadIndex,TUniqueFunction<void (bool)> && Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1497221"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GenericThreadFn

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 357 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::GenericThreadFn(int32 ThreadIndex)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497163)

<a id="sym-1497222"></a>

## BuildPatchServices::FBuildPatchFileConstructor::CreateWriteRequest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 366 · prototype

```
IConstructorChunkSource::FRequestProcessFn BuildPatchServices::FBuildPatchFileConstructor::CreateWriteRequest(FArchive * File,FBatchState & Batch)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497179)

<a id="sym-1497223"></a>

## BuildPatchServices::FBuildPatchFileConstructor::StartReadBatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 371 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::StartReadBatch(FFileConstructionState & CurrentFile,FBatchState & Buffer)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497182)

<a id="sym-1497224"></a>

## BuildPatchServices::FBuildPatchFileConstructor::CompleteReadBatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 372 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::CompleteReadBatch(const FFileManifest & FileManifest,FBatchState & Buffer)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497181)

<a id="sym-1497225"></a>

## BuildPatchServices::FBuildPatchFileConstructor::RequestCompletedFn

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 373 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::RequestCompletedFn(const FGuid & Guid,bool bAborted,bool bFailedToRead,void * UserPtr)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497178)

<a id="sym-1497226"></a>

## BuildPatchServices::FBuildPatchFileConstructor::ChunkHarvestCompletedFn

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 375 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::ChunkHarvestCompletedFn(const FGuid & Guid,bool bAborted,bool bFailedToRead,void * UserPtr)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497164)

<a id="sym-1497227"></a>

## BuildPatchServices::FBuildPatchFileConstructor::StartFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 377 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::StartFile(FFileConstructionState & CurrentFile,const FResumeData & ResumeData)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497193)

<a id="sym-1497228"></a>

## BuildPatchServices::FBuildPatchFileConstructor::ResumeFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 378 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::ResumeFile(FFileConstructionState & FileToResume)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497190)

<a id="sym-1497229"></a>

## BuildPatchServices::FBuildPatchFileConstructor::OpenFileToConstruct

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 379 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::OpenFileToConstruct(FFileConstructionState & CurrentFile)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497191)

<a id="sym-1497230"></a>

## BuildPatchServices::FBuildPatchFileConstructor::HandleInitialDiskSizeCheck

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 380 · prototype

```
bool BuildPatchServices::FBuildPatchFileConstructor::HandleInitialDiskSizeCheck(const FFileManifest & CurrentFileManifest,int64 BytesInToCurrentFile)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497189)

<a id="sym-1497231"></a>

## BuildPatchServices::FBuildPatchFileConstructor::HarvestChunksForCompletedFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 381 · prototype

```
bool BuildPatchServices::FBuildPatchFileConstructor::HarvestChunksForCompletedFile(const FString & InstallationDirectory,const FString & FilenameInManifest)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497165)

<a id="sym-1497232"></a>

## BuildPatchServices::FBuildPatchFileConstructor::StartTruncateChunkDbForCompletedBatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 383 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::StartTruncateChunkDbForCompletedBatch(const FBatchState & Batch)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497184)

Комментарий исходника

```
Starts an asynchronous truncation task in the chunk reading thread, which guarantees single-threaded access to chunkdb.
```

<a id="sym-1497233"></a>

## BuildPatchServices::FBuildPatchFileConstructor::CompleteConstructedFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 385 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::CompleteConstructedFile(FFileConstructionState & CurrentFile,FResumeData & ResumeData)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497192)

<a id="sym-1497234"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GetFileStage

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 388 · prototype

```
EFileStage BuildPatchServices::FBuildPatchFileConstructor::GetFileStage(const FFileConstructionState & CurrentFile,const FResumeData & ResumeData) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497187)

Комментарий исходника

```
Determine and return the file stage based on its existence and file size.
```

<a id="sym-1497235"></a>

## BuildPatchServices::FBuildPatchFileConstructor::InitFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 391 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::InitFile(FFileConstructionState & CurrentFile,const FResumeData & ResumeData)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497188)

Комментарий исходника

```
Initialize and validate.
```

<a id="sym-1497236"></a>

## BuildPatchServices::FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 394 · prototype

```
void BuildPatchServices::FBuildPatchFileConstructor::RemoveUnnecessaryStagedFiles(const FString & StagingDirectory) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497196)

Комментарий исходника

```
Removes staged files that are no longer required for the current operation.
```

<a id="sym-1497237"></a>

## BuildPatchServices::FBuildPatchFileConstructor::GetBackingStoreStats

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 411 · function

```
FBackingStoreStats BuildPatchServices::FBuildPatchFileConstructor::GetBackingStoreStats()
```

AST · строки 411–414

```
413 Возвращает BackingStoreStats
```

<a id="sym-1497238"></a>

## BuildPatchServices::IFileConstructorStat::~IFileConstructorStat

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 427 · prototype

```
BuildPatchServices::IFileConstructorStat::~IFileConstructorStat()
```

Явное объявление · строки 427–427

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1497239"></a>

## BuildPatchServices::IFileConstructorStat::OnResumeStarted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 432 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnResumeStarted()
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497240"></a>

## BuildPatchServices::IFileConstructorStat::OnResumeCompleted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 437 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnResumeCompleted()
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497241"></a>

## BuildPatchServices::IFileConstructorStat::OnChunkGet

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 443 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnChunkGet(const FGuid & ChunkId)
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497242"></a>

## BuildPatchServices::IFileConstructorStat::OnFileStarted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 450 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnFileStarted(const FString & Filename,int64 FileSize)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497243"></a>

## BuildPatchServices::IFileConstructorStat::OnFileProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 457 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnFileProgress(const FString & Filename,int64 TotalBytes)
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497244"></a>

## BuildPatchServices::IFileConstructorStat::OnFileCompleted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 464 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnFileCompleted(const FString & Filename,bool bSuccess)
```

Явное объявление · строки 464–464

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497245"></a>

## BuildPatchServices::IFileConstructorStat::OnConstructionCompleted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 469 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnConstructionCompleted()
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497246"></a>

## BuildPatchServices::IFileConstructorStat::OnProcessedDataUpdated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 475 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnProcessedDataUpdated(int64 TotalBytes)
```

Явное объявление · строки 475–475

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497247"></a>

## BuildPatchServices::IFileConstructorStat::OnTotalRequiredUpdated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 481 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnTotalRequiredUpdated(int64 TotalBytes)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497248"></a>

## BuildPatchServices::IFileConstructorStat::OnBeforeAdminister

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 486 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnBeforeAdminister()
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497249"></a>

## BuildPatchServices::IFileConstructorStat::OnAfterAdminister

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 492 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnAfterAdminister(const ISpeedRecorder::FRecord & Record)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497250"></a>

## BuildPatchServices::IFileConstructorStat::OnBeforeRead

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 497 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnBeforeRead()
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497251"></a>

## BuildPatchServices::IFileConstructorStat::OnAfterRead

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 503 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnAfterRead(const ISpeedRecorder::FRecord & Record)
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497252"></a>

## BuildPatchServices::IFileConstructorStat::OnBeforeWrite

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 508 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnBeforeWrite()
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497253"></a>

## BuildPatchServices::IFileConstructorStat::OnAfterWrite

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 514 · prototype

```
void BuildPatchServices::IFileConstructorStat::OnAfterWrite(const ISpeedRecorder::FRecord & Record)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1497254"></a>

## FileConstructorHelpers::CalculateRequiredDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 523 · prototype

```
uint64 FileConstructorHelpers::CalculateRequiredDiskSpace(const FBuildPatchAppManifestPtr & CurrentManifest,const FBuildPatchAppManifestRef & BuildManifest,const BuildPatchServices::EInstallMode & InstallMode,const TSet<FString> & InstallTags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 9](symbols-1498.md#sym-1497336)

<a id="sym-1497255"></a>

## FileConstructorHelpers::GetRemainingDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchFileConstructor.h, строка 529 · prototype

```
TOptional<FDiskSpaceInfo> FileConstructorHelpers::GetRemainingDiskSpace(const FString & InstallDirectory,uint64 RemainingBytesRequired)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497112)

<a id="sym-1497256"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 38 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPatchGeneration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497257"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogPatchGeneration)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497258"></a>

## BuildPatchServices::FScannerDetails::FScannerDetails

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 46 · function

```
BuildPatchServices::FScannerDetails::FScannerDetails(int32 InLayer,uint64 InLayerOffset,bool bInIsFinalScanner,uint64 InPaddingSize,TArray<uint8> InData,FBlockStructure InStructure,const TArray<uint32> & ChunkWindowSizes,const ICloudEnumeration * CloudEnumeration,FStatsCollector * StatsCollector)
```

AST · строки 46–54

```
47 Инициализирует — : Layer(InLayer) , LayerOffset(InLayerOffset) , bIsFinalScanner(bInIsFinalScanner) , PaddingSize(InPaddingSize) , Data(MoveTemp(InData)) , Structure(MoveTemp(InStructure)) , Scanner(FDataScannerFactory::Create(ChunkWindowSizes, Data, CloudEnumeration, StatsCollector, Structure.GetHead()->GetOffset()))
54 Пустое тело функции.
```

<a id="sym-1497259"></a>

## PatchGenerationHelpers::Normalize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 69 · function

```
FDirectoryChunkerConfiguration & PatchGenerationHelpers::Normalize(FDirectoryChunkerConfiguration & Configuration)
```

Границы Ctags · строки 69–73

```
71 Вызывает FPaths::NormalizeDirectoryName(Configuration.RootDirectory)
72 Возвращает Configuration
```

<a id="sym-1497260"></a>

## PatchGenerationHelpers::GetMaxScannerBacklogCount

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 74 · function

```
int32 PatchGenerationHelpers::GetMaxScannerBacklogCount()
```

AST · строки 74–80

```
76 Объявляет — int32 MaxScannerBacklogCount = 75;
77 Вызывает GConfig->GetInt(TEXT("BuildPatchServices"), TEXT("MaxScannerBacklog"), MaxScannerBacklogCount, GEngineIni)
78 Записывает в MaxScannerBacklogCount значение FMath::Clamp<int32>(MaxScannerBacklogCount, 5, 500)
79 Возвращает MaxScannerBacklogCount
```

<a id="sym-1497261"></a>

## PatchGenerationHelpers::ScannerArrayFull

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 82 · function

```
bool PatchGenerationHelpers::ScannerArrayFull(const TArray<TUniquePtr<FScannerDetails>> & Scanners)
```

AST · строки 82–86

```
84 Объявляет — static int32 MaxScannerBacklogCount = GetMaxScannerBacklogCount();
85 Возвращает (FDataScannerCounter::GetNumIncompleteScanners() > FDataScannerCounter::GetNumRunningScanners()) || (Scanners.Num() >= MaxScannerBacklogCount)
```

<a id="sym-1497262"></a>

## PatchGenerationHelpers::GetShaForDataSet

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 88 · function

```
FSHAHash PatchGenerationHelpers::GetShaForDataSet(const uint8 * DataSet,uint32 DataSize)
```

AST · строки 88–93

```
90 Объявляет — FSHAHash SHAHash;
91 Вызывает FSHA1::HashBuffer(DataSet, DataSize, SHAHash.Hash)
92 Возвращает SHAHash
```

<a id="sym-1497263"></a>

## PatchGenerationHelpers::ReadFileLines

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 95 · function

```
TArray<FString> PatchGenerationHelpers::ReadFileLines(const FString & Filename)
```

AST · строки 95–104

```
97 Объявляет — TArray<FString> Result;
98 Объявляет — FString FileData = TEXT("");
99 Если (FFileHelper::LoadFileToString(FileData, *Filename))
101   Вызывает FileData.ParseIntoArrayLines(Result, true)
103 Возвращает Result
```

<a id="sym-1497264"></a>

## PatchGenerationHelpers::ReadInputFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 106 · function

```
void PatchGenerationHelpers::ReadInputFileList(const FString & InputListFile,const FString & BuildRoot,TArray<FString> & EnumeratedFiles)
```

AST · строки 106–119

```
108 Объявляет — TArray<FString> InputFiles = ReadFileLines(InputListFile);
109 Перебор — for (FString& InputFile : InputFiles)
111   Записывает в InputFile значение InputFile.TrimStartAndEnd().TrimQuotes()
112   Если (InputFile.Len() > 0)
114     Объявляет — FString FullInputFile = BuildRoot / InputFile;
115     Вызывает FPaths::NormalizeFilename(FullInputFile)
116     Вызывает EnumeratedFiles.Add(FullInputFile)
```

<a id="sym-1497265"></a>

## PatchGenerationHelpers::ReadIgnoreFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 121 · function

```
void PatchGenerationHelpers::ReadIgnoreFileList(const FString & IgnoreFile,const FString & BuildRoot,TSet<FString> & IgnoreFiles,TSet<FString> & IgnorePatterns)
```

AST · строки 121–151

```
123 Объявляет — TArray<FString> LinesIgnoreFiles = ReadFileLines(IgnoreFile);
124 Перебор — for (FString& Filename : LinesIgnoreFiles)
126   Объявляет — int32 TabLocation = Filename.Find(TEXT("\t"));
127   Если (TabLocation != INDEX_NONE)
130     Записывает в Filename значение Filename.Left(TabLocation)
132   Записывает в Filename значение Filename.TrimStartAndEnd()
133   Если (FRegexFinder::StartsLikePattern(Filename))
135     Если (FRegexFinder::EndsWithQuote(Filename))
137       Вызывает IgnorePatterns.Add(MoveTemp(Filename))
138       Переходит к следующей итерации — continue;
140     Иначе
142       Вызывает UE_LOGF(LogPatchGeneration, Warning, "Did not find an ending quote for a regex. Regexes must be quoted: R\"<>\"")
143       Вызывает UE_LOGF(LogPatchGeneration, Warning, "Item is considered as a filename %ls.", *Filename)
147   Записывает в Filename значение BuildRoot / Filename.TrimQuotes()
148   Вызывает FPaths::NormalizeFilename(Filename)
149   Вызывает IgnoreFiles.Add(MoveTemp(Filename))
```

<a id="sym-1497266"></a>

## PatchGenerationHelpers::NormalizeFilenames

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 153 · function

```
void PatchGenerationHelpers::NormalizeFilenames(TArray<FString> & AllFiles)
```

AST · строки 153–159

```
155 Перебор — for (FString& Filename : AllFiles)
157   Вызывает FPaths::NormalizeFilename(Filename)
```

<a id="sym-1497267"></a>

## PatchGenerationHelpers::StripIgnoredFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 161 · function

```
void PatchGenerationHelpers::StripIgnoredFiles(const TSet<FString> & IgnoreFiles,const TSet<FString> & IgnorePatterns,TArray<FString> & AllFiles)
```

AST · строки 161–188

```
163 Операция — struct FRemoveMatchingStrings { const TSet<FString>& IgnoreFiles; const TSet<FString>& IgnorePatterns; bool operator()(const FString& RemovalCandidate) const { const bool bRemove = IgnoreFiles.Contains(RemovalCandidate) || FRegexFinder::Match(RemovalCandidate, IgnorePatterns); if (bRemove) { UE_LOGF(LogPatchGeneration, Log, "    - %ls", *RemovalCandidate); } return bRemove; } }
179 Вызывает UE_LOGF(LogPatchGeneration, Log, "Stripping ignorable files")
180 Объявляет — const int32 OriginalNumFiles = AllFiles.Num();
183 Объявляет — FRemoveMatchingStrings FileFilter{ IgnoreFiles, IgnorePatterns };
184 Вызывает AllFiles.RemoveAll(FileFilter)
186 Объявляет — const int32 NewNumFiles = AllFiles.Num();
187 Вызывает UE_LOGF(LogPatchGeneration, Log, "Stripped %d ignorable file(s)", (OriginalNumFiles - NewNumFiles))
```

<a id="sym-1497268"></a>

## PatchGenerationHelpers::StripIgnoredFiles::FRemoveMatchingStrings::operator ()

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 168 · function

```
bool PatchGenerationHelpers::StripIgnoredFiles::FRemoveMatchingStrings::operator ()(const FString & RemovalCandidate) const
```

AST · строки 168–176

```
170 Объявляет — const bool bRemove = IgnoreFiles.Contains(RemovalCandidate) || FRegexFinder::Match(RemovalCandidate, IgnorePatterns);
171 Если (bRemove)
173   Вызывает UE_LOGF(LogPatchGeneration, Log, "    - %ls", *RemovalCandidate)
175 Возвращает bRemove
```

<a id="sym-1497269"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::FChunkWriterEventsHandler

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 193 · function

```
PatchGenerationHelpers::FChunkWriterEventsHandler::FChunkWriterEventsHandler(IParallelChunkWriter * InChunkWriter)
```

AST · строки 193–197

```
194 Инициализирует — : ChunkWriter(InChunkWriter)
196 Вызывает check(ChunkWriter)
```

<a id="sym-1497270"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::~FChunkWriterEventsHandler

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 199 · function

```
PatchGenerationHelpers::FChunkWriterEventsHandler::~FChunkWriterEventsHandler()
```

Передаёт управление RemoveTicker без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает RemoveTicker()
```

<a id="sym-1497271"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::RegisterTicker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 204 · function

```
void PatchGenerationHelpers::FChunkWriterEventsHandler::RegisterTicker()
```

AST · строки 204–217

```
206 Если (!ChunkWriterPumpHandle.IsValid())
208   Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this]() { ChunkWriterPumpHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([&](float) { ChunkWriter->PumpEvents(); return true; })); }).Wait()
```

<a id="sym-1497272"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::RegisterTicker::__anon2681ac260102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 209 · function

```
PatchGenerationHelpers::FChunkWriterEventsHandler::RegisterTicker::__anon2681ac260102()
```

Лямбда AST · строки 209–215

```
208 Захват лямбды — [this]
210 Записывает в ChunkWriterPumpHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([&](float) { ChunkWriter->PumpEvents(); return true; }))
```

<a id="sym-1497273"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::RegisterTicker::__anon2681ac260102::__anon2681ac260202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 211 · function

```
PatchGenerationHelpers::FChunkWriterEventsHandler::RegisterTicker::__anon2681ac260102::__anon2681ac260202(float)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [&]
212 Вызывает ChunkWriter->PumpEvents()
213 Возвращает true
```

<a id="sym-1497274"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::RemoveTicker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 219 · function

```
void PatchGenerationHelpers::FChunkWriterEventsHandler::RemoveTicker()
```

AST · строки 219–232

```
221 Если (ChunkWriterPumpHandle.IsValid())
224   Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this]() { FTSTicker::GetCoreTicker().RemoveTicker(ChunkWriterPumpHandle); ChunkWriter->PumpEvents(); }).Wait()
230   Вызывает ChunkWriterPumpHandle.Reset()
```

<a id="sym-1497275"></a>

## PatchGenerationHelpers::FChunkWriterEventsHandler::RemoveTicker::__anon2681ac260302

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 225 · function

```
PatchGenerationHelpers::FChunkWriterEventsHandler::RemoveTicker::__anon2681ac260302()
```

Лямбда AST · строки 225–228

```
224 Захват лямбды — [this]
226 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(ChunkWriterPumpHandle)
227 Вызывает ChunkWriter->PumpEvents()
```

<a id="sym-1497276"></a>

## BuildPatchServices::FDirectoryChunker::FDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 246 · prototype

```
BuildPatchServices::FDirectoryChunker::FDirectoryChunker(FDirectoryChunkerConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497287)

<a id="sym-1497277"></a>

## BuildPatchServices::FDirectoryChunker::~FDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 247 · prototype

```
BuildPatchServices::FDirectoryChunker::~FDirectoryChunker()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497288)

<a id="sym-1497278"></a>

## BuildPatchServices::FDirectoryChunker::OnBuildFilesEnumerated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 250 · prototype

```
FOnBuildFilesEnumerated & BuildPatchServices::FDirectoryChunker::OnBuildFilesEnumerated()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497289)

Комментарий исходника

```
IChunkDeltaOptimiser interface begin.
```

<a id="sym-1497279"></a>

## BuildPatchServices::FDirectoryChunker::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 251 · prototype

```
FOnChunkFileWritten & BuildPatchServices::FDirectoryChunker::OnChunkFileWritten()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497290)

<a id="sym-1497280"></a>

## BuildPatchServices::FDirectoryChunker::OnChunkMatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 252 · prototype

```
FOnChunkMatch & BuildPatchServices::FDirectoryChunker::OnChunkMatch()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497291)

<a id="sym-1497281"></a>

## BuildPatchServices::FDirectoryChunker::OnManifestGenerated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 253 · prototype

```
FOnManifestGenerated & BuildPatchServices::FDirectoryChunker::OnManifestGenerated()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497292)

<a id="sym-1497282"></a>

## BuildPatchServices::FDirectoryChunker::OnManifestGeneratedDecrypted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 254 · prototype

```
FOnManifestGenerated & BuildPatchServices::FDirectoryChunker::OnManifestGeneratedDecrypted()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497293)

<a id="sym-1497283"></a>

## BuildPatchServices::FDirectoryChunker::OnManifestFileWritten

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 255 · prototype

```
FOnManifestFileWritten & BuildPatchServices::FDirectoryChunker::OnManifestFileWritten()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497294)

<a id="sym-1497284"></a>

## BuildPatchServices::FDirectoryChunker::Run

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 256 · prototype

```
bool BuildPatchServices::FDirectoryChunker::Run()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497295)

<a id="sym-1497285"></a>

## BuildPatchServices::FDirectoryChunker::Abort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 257 · prototype

```
void BuildPatchServices::FDirectoryChunker::Abort()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497308)

<a id="sym-1497286"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 261 · prototype

```
bool BuildPatchServices::FDirectoryChunker::RunAsync()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497297)

<a id="sym-1497287"></a>

## BuildPatchServices::FDirectoryChunker::FDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 274 · function

```
BuildPatchServices::FDirectoryChunker::FDirectoryChunker(FDirectoryChunkerConfiguration InConfiguration)
```

AST · строки 274–278

```
275 Инициализирует — : Configuration(MoveTemp(PatchGenerationHelpers::Normalize(InConfiguration))) , bShouldAbort(false)
277 Пустое тело функции.
```

<a id="sym-1497288"></a>

## BuildPatchServices::FDirectoryChunker::~FDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 280 · function

```
BuildPatchServices::FDirectoryChunker::~FDirectoryChunker()
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-1497289"></a>

## BuildPatchServices::FDirectoryChunker::OnBuildFilesEnumerated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 284 · function

```
IDirectoryChunker::FOnBuildFilesEnumerated & BuildPatchServices::FDirectoryChunker::OnBuildFilesEnumerated()
```

Границы Ctags · строки 284–287

```
286 Возвращает BuildFilesEnumeratedEvent
```

<a id="sym-1497290"></a>

## BuildPatchServices::FDirectoryChunker::OnChunkFileWritten

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 289 · function

```
IDirectoryChunker::FOnChunkFileWritten & BuildPatchServices::FDirectoryChunker::OnChunkFileWritten()
```

Границы Ctags · строки 289–292

```
291 Возвращает ChunkFileWrittenEvent
```

<a id="sym-1497291"></a>

## BuildPatchServices::FDirectoryChunker::OnChunkMatch

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 294 · function

```
IDirectoryChunker::FOnChunkMatch & BuildPatchServices::FDirectoryChunker::OnChunkMatch()
```

Границы Ctags · строки 294–297

```
296 Возвращает ChunkMatchEvent
```

<a id="sym-1497292"></a>

## BuildPatchServices::FDirectoryChunker::OnManifestGenerated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 299 · function

```
IDirectoryChunker::FOnManifestGenerated & BuildPatchServices::FDirectoryChunker::OnManifestGenerated()
```

Границы Ctags · строки 299–302

```
301 Возвращает ManifestGeneratedEvent
```

<a id="sym-1497293"></a>

## BuildPatchServices::FDirectoryChunker::OnManifestGeneratedDecrypted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 304 · function

```
IDirectoryChunker::FOnManifestGenerated & BuildPatchServices::FDirectoryChunker::OnManifestGeneratedDecrypted()
```

Границы Ctags · строки 304–307

```
306 Возвращает ManifestGeneratedDecryptedEvent
```

<a id="sym-1497294"></a>

## BuildPatchServices::FDirectoryChunker::OnManifestFileWritten

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 309 · function

```
IDirectoryChunker::FOnManifestFileWritten & BuildPatchServices::FDirectoryChunker::OnManifestFileWritten()
```

Границы Ctags · строки 309–312

```
311 Возвращает ManifestFileWrittenEvent
```

<a id="sym-1497295"></a>

## BuildPatchServices::FDirectoryChunker::Run

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 314 · function

```
bool BuildPatchServices::FDirectoryChunker::Run()
```

AST · строки 314–355

```
316 Если (!IsInGameThread())
318   Возвращает RunAsync()
322 Объявляет — TFuture<bool> Future = Async(EAsyncExecution::Thread, [this]() { return RunAsync(); });
324 Объявляет — float MainsFramerate = 60.0f;
325 Объявляет — float BatteryFramerate = 30.0f;
326 Объявляет — const float MainsFrameTime = 1.0f / MainsFramerate;
327 Объявляет — const float BatteryFrameTime = 1.0f / BatteryFramerate;
329 Объявляет — double DeltaTime = 0.0;
330 Объявляет — double LastTime = FPlatformTime::Seconds();
332 Цикл с условием — while (!Future.IsReady())
335   Операция — GFrameCounter++
338   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
339   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
341   Вызывает GLog->FlushThreadedLogs()
344   Объявляет — const bool bIsOnBattery = FPlatformMisc::IsRunningOnBattery();
345   Объявляет — const float FrameTime = bIsOnBattery ? BatteryFrameTime : MainsFrameTime;
346   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, FrameTime - (FPlatformTime::Seconds() - LastTime)))
349   Объявляет — const double AppTime = FPlatformTime::Seconds();
350   Записывает в DeltaTime значение AppTime - LastTime
351   Записывает в LastTime значение AppTime
354 Возвращает Future.Get()
```

<a id="sym-1497296"></a>

## BuildPatchServices::FDirectoryChunker::Run::__anon2681ac260402

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 322 · function

```
BuildPatchServices::FDirectoryChunker::Run::__anon2681ac260402()
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — [this]
322 Возвращает RunAsync()
```

<a id="sym-1497297"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 357 · function

```
bool BuildPatchServices::FDirectoryChunker::RunAsync()
```

AST · строки 357–1272

```
359 Объявляет — const uint64 StartTime = FStatsCollector::GetCycles();
362 Если (Configuration.OutputFilename.IsEmpty())
364   Вызывает UE_LOGF(LogPatchGeneration, Error, "Manifest OutputFilename was not provided")
365   Возвращает false
369 Ветка препроцессора — #if !BPS_WITH_OPENSSL
370   Если (Configuration.FeatureLevel >= EFeatureLevel::StoresFileSHA256Hashes)
372     Вызывает UE_LOGF(LogPatchGeneration, Error, "Platforms without OPENSSL support cannot generate output as %ls. Please use feature level EFeatureLevel::StoresFileMIMEType or lower.", LexToString(Configuration.FeatureLevel))
373     Возвращает false
378 Вызывает IFileManager::Get().MakeDirectory(*Configuration.CloudDirectory, true)
379 Если (!IFileManager::Get().DirectoryExists(*Configuration.CloudDirectory))
381   Вызывает UE_LOGF(LogPatchGeneration, Error, "Unable to create specified cloud directory %ls", *Configuration.CloudDirectory)
382   Возвращает false
386 Объявляет — double LastProgressLog = FPlatformTime::Seconds();
387 Объявляет — const double TimeGenStarted = LastProgressLog;
390 Объявляет — float GenerationScannerSizeMegabytes = 32.5f;
391 Объявляет — float StatsLoggerTimeSeconds = 10.0f;
392 Вызывает GConfig->GetFloat(TEXT("BuildPatchServices"), TEXT("GenerationScannerSizeMegabytes"), GenerationScannerSizeMegabytes, GEngineIni)
393 Вызывает GConfig->GetFloat(TEXT("BuildPatchServices"), TEXT("StatsLoggerTimeSeconds"), StatsLoggerTimeSeconds, GEngineIni)
394 Записывает в GenerationScannerSizeMegabytes значение FMath::Clamp<float>(GenerationScannerSizeMegabytes, 10.0f, 500.0f)
395 Записывает в StatsLoggerTimeSeconds значение FMath::Clamp<float>(StatsLoggerTimeSeconds, 1.0f, 60.0f)
396 Объявляет — const uint64 ScannerDataSize = GenerationScannerSizeMegabytes * 1048576;
399 Объявляет — TUniquePtr<FStatsCollector> StatsCollector(FStatsCollectorFactory::Create());
402 Объявляет — volatile int64* StatTotalTime = StatsCollector->CreateStat(TEXT("Generation: Total Time"), EStatFormat::Timer);
403 Объявляет — volatile int64* StatLayers = StatsCollector->CreateStat(TEXT("Generation: Layers"), EStatFormat::Value);
404 Объявляет — volatile int64* StatNumScanners = StatsCollector->CreateStat(TEXT("Generation: Scanner Backlog"), EStatFormat::Value);
405 Объявляет — volatile int64* StatUnknownDataAlloc = StatsCollector->CreateStat(TEXT("Generation: Unmatched Buffers Allocation"), EStatFormat::DataSize);
406 Объявляет — volatile int64* StatUnknownDataNum = StatsCollector->CreateStat(TEXT("Generation: Unmatched Buffers Use"), EStatFormat::DataSize);
407 Объявляет — int64 MaxLayer = 0;
410 Объявляет — TUniquePtr<IFileSystem> FileSystem(FFileSystemFactory::Create());
411 Объявляет — TUniquePtr<ICrypto> Crypto(FCryptoFactory::Create());
412 Объявляет — TMap<FGuid, TArray<uint8>> EncryptionSecrets;
413 Объявляет — const bool bEncryptNewData = Configuration.FeatureLevel >= EFeatureLevel::ChunkEncryptionSupport && Configuration.EncryptionSecretId.IsValid();
414 Если (bEncryptNewData)
416   Вызывает EncryptionSecrets.Add(Configuration.EncryptionSecretId, Configuration.EncryptionSecretKey)
418 Объявляет — TUniquePtr<ICloudChunkSourceStat> CloudChunkSourceStat(FCloudChunkSourceStatFactory::Create(StatsCollector.Get()));
419 Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerialization(FChunkDataSerializationFactory::Create(FileSystem.Get(), Crypto.Get(), { Configuration.FeatureLevel, MoveTemp(EncryptionSecrets), Configuration.EncryptionSecretId /* UE5 MERGE TODO : , CloudChunkSourceStatistics.Get()*/ }));
420 Объявляет — TUniquePtr<IParallelChunkWriter> ChunkWriter(FParallelChunkWriterFactory::Create({ 5, 5, 50, 8, Configuration.bResaveExistingChunks, Configuration.CloudDirectory, Configuration.FeatureLevel }, FileSystem.Get(), ChunkDataSerialization.Get(), StatsCollector.Get()));
422 Объявляет — PatchGenerationHelpers::FChunkWriterEventsHandler ChunkWriterEventsHandler(ChunkWriter.Get());
423 Вызывает ChunkWriterEventsHandler.RegisterTicker()
424 Если (OnChunkFileWritten().IsBound())
426   Вызывает ChunkWriter->OnChunkFileWritten().AddLambda([this](const FString& FullFilePath, const FMD5Hash& MD5Hash, const FSHAHash& SHA1Hash) { OnChunkFileWritten().Broadcast(FullFilePath, MD5Hash); })
432 Вызывает ChunkWriter->OnChunkFileWriteFailed().AddLambda([this, ChunkWriterPtr = ChunkWriter.Get()](const FString& FullFilePath) { ChunkWriterPtr->Abort(); bShouldAbort = true; UE_LOGF(LogPatchGeneration, Error, "Chunk writer aborted"); })
439 Объявляет — FManifestDetails ManifestDetails;
440 Записывает в ManifestDetails.FeatureLevel значение Configuration.FeatureLevel
441 Записывает в ManifestDetails.AppId значение Configuration.AppId
442 Записывает в ManifestDetails.AppName значение Configuration.AppName
443 Записывает в ManifestDetails.BuildVersion значение Configuration.BuildVersion
444 Записывает в ManifestDetails.LaunchExe значение Configuration.LaunchExe
445 Записывает в ManifestDetails.LaunchCommand значение Configuration.LaunchCommand
446 Записывает в ManifestDetails.PrereqIds значение Configuration.PrereqIds
447 Записывает в ManifestDetails.PrereqName значение Configuration.PrereqName
448 Записывает в ManifestDetails.PrereqPath значение Configuration.PrereqPath
449 Записывает в ManifestDetails.PrereqArgs значение Configuration.PrereqArgs
450 Записывает в ManifestDetails.UninstallActionPath значение Configuration.UninstallActionPath
451 Записывает в ManifestDetails.UninstallActionArgs значение Configuration.UninstallActionArgs
452 Записывает в ManifestDetails.CustomFields значение Configuration.CustomFields
453 Записывает в ManifestDetails.EncryptionSecretKey значение Configuration.EncryptionSecretKey
454 Записывает в ManifestDetails.EncryptionSecretId значение Configuration.EncryptionSecretId
457 Если (!Configuration.AttributeListFile.IsEmpty())
459   Объявляет — FFileAttributesParserRef FileAttributesParser = FFileAttributesParserFactory::Create();
460   Объявляет — TMap<FString, FFileAttributes> FileAttributes;
461   Если (!FileAttributesParser->ParseFileAttributes(Configuration.AttributeListFile, FileAttributes))
463     Вызывает UE_LOGF(LogPatchGeneration, Error, "Attributes list file did not parse %ls", *Configuration.AttributeListFile)
464     Возвращает false
466   Вызывает ManifestDetails.FileAttributesMap.Emplace(MoveTemp(FileAttributes))
470 Объявляет — auto EnsureExecutableBitSetLambda = [&ManifestDetails](const FString& ExecutablePath) { if (!ExecutablePath.IsEmpty()) { ManifestDetails.FileAttributesMap.FindExactOrAdd(ExecutablePath).bUnixExecutable = true; } };
479 Вызывает EnsureExecutableBitSetLambda(Configuration.LaunchExe)
480 Вызывает EnsureExecutableBitSetLambda(Configuration.PrereqPath)
481 Вызывает EnsureExecutableBitSetLambda(Configuration.UninstallActionPath)
484 Объявляет — TArray<FString> EnumeratedFiles;
485 Объявляет — uint32 FileEnumerationStart = FStatsCollector::GetCycles();
486 Если (Configuration.InputListFile.IsEmpty())
489   Объявляет — const TCHAR* const FileExtension = nullptr;
490   Вызывает FileSystem->FindFilesRecursively(EnumeratedFiles, *Configuration.RootDirectory, FileExtension, Configuration.bFollowSymlinks)
492 Иначе
494   Вызывает PatchGenerationHelpers::ReadInputFileList(Configuration.InputListFile, Configuration.RootDirectory, EnumeratedFiles)
497 Вызывает PatchGenerationHelpers::NormalizeFilenames(EnumeratedFiles)
498 Объявляет — uint32 FileEnumerationEnd = FStatsCollector::GetCycles();
499 Объявляет — uint32 FileEnumerationTime = FileEnumerationEnd - FileEnumerationStart;
500 Вызывает UE_LOGF(LogPatchGeneration, Log, "Enumerated %d files in %ls", EnumeratedFiles.Num(), *FPlatformTime::PrettyTime(FStatsCollector::CyclesToSeconds(FileEnumerationTime)))
503 Если (!Configuration.IgnoreListFile.IsEmpty())
505   Объявляет — TSet<FString> IgnoreFiles, IgnorePatterns;
506   Вызывает PatchGenerationHelpers::ReadIgnoreFileList(Configuration.IgnoreListFile, Configuration.RootDirectory, IgnoreFiles, IgnorePatterns)
507   Вызывает PatchGenerationHelpers::StripIgnoredFiles(IgnoreFiles, IgnorePatterns, EnumeratedFiles)
511 Объявляет — TArray<FString> BuildFiles;
512 Объявляет — const int32 RootDirectoryLength = Configuration.RootDirectory.Len();
513 Вызывает Algo::Transform(EnumeratedFiles, BuildFiles, [RootDirectoryLength](const FString& EnumeratedFile) { FString Result = EnumeratedFile.RightChop(RootDirectoryLength); Result.RemoveFromStart(TEXT("/"), ESearchCase::CaseSensitive); return Result; })
516 Если (!Configuration.LaunchExe.IsEmpty() && !BuildFiles.Contains(Configuration.LaunchExe))
518   Вызывает UE_LOGF(LogPatchGeneration, Error, "Provided launch executable file was not found within the build root. %ls", *Configuration.LaunchExe)
519   Возвращает false
523 Если (!Configuration.PrereqPath.IsEmpty() && !BuildFiles.Contains(Configuration.PrereqPath))
525   Вызывает UE_LOGF(LogPatchGeneration, Error, "Provided prerequisite executable file was not found within the build root. %ls", *Configuration.PrereqPath)
526   Возвращает false
530 Если (!Configuration.UninstallActionPath.IsEmpty() && !BuildFiles.Contains(Configuration.UninstallActionPath))
532   Вызывает UE_LOGF(LogPatchGeneration, Error, "Provided uninstall action executable file was not found within the build root. %ls", *Configuration.UninstallActionPath)
533   Возвращает false
537 Объявляет — const FDateTime Cutoff = Configuration.bShouldHonorReuseThreshold ? FDateTime::UtcNow() - FTimespan::FromDays(Configuration.DataAgeThreshold) : FDateTime::MinValue();
538 Объявляет — TUniquePtr<ICloudEnumeration> CloudEnumeration(FCloudEnumerationFactory::Create(Configuration.CloudDirectory, Cutoff, Configuration.ReuseManifestPredicate, Configuration.FeatureLevel, StatsCollector.Get()));
541 Операция — static_assert((int32)EFileSortOrder::InvalidOrMax == 2, "Please implement additional file sort orders.");
542 Выбор ветви — switch (Configuration.FileSortOrder)
544   Ветка EFileSortOrder::AlphabeticalFilename
545     Вызывает BuildFiles.Sort()
546     Выходит из ближайшего цикла или switch — break;
547   Ветка EFileSortOrder::AlphabeticalTagThenFilename
548     Вызывает Algo::Sort(BuildFiles, [&ManifestDetails](const FString& FileA, const FString& FileB) { FFileAttributes FileAttributesA = ManifestDetails.FileAttributesMap.Find(FileA); FFileAttributes FileAttributesB = ManifestDetails.FileAttributesMap.Find(FileB); const FString& FirstTagA = FileAttributesA.InstallTags.Num() > 0 ? *FileAttributesA.InstallTags.CreateConstIterator() : FString(); const FString& FirstTagB = FileAttributesB.InstallTags.Num() > 0 ? *FileAttributesB.InstallTags.CreateConstIterator() : FString(); // Sort by first tag if not the same. if (FirstTagA != FirstTagB) { return FirstTagA < FirstTagB; } // Otherwise alphabetical filename. return FileA < FileB; })
562     Выходит из ближайшего цикла или switch — break;
566 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this, EnumeratedFiles]() { OnBuildFilesEnumerated().Broadcast(EnumeratedFiles); }).Wait()
572 Объявляет — const bool bDetectMimeType = Configuration.FeatureLevel >= BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType;
573 Объявляет — const bool bCalculateMD5 = !Configuration.bSHA1Only && Configuration.FeatureLevel >= BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType;
574 Объявляет — const bool bCalculateSHA256 = !Configuration.bSHA1Only && Configuration.FeatureLevel >= BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes;
575 Объявляет — FDirectoryBuildStreamerConfig BuildStreamConfig({ Configuration.RootDirectory, BuildFiles, Configuration.bFollowSymlinks, bDetectMimeType, bCalculateMD5, bCalculateSHA256 });
576 Объявляет — FDirectoryBuildStreamerDependencies BuildStreamDependencies({ StatsCollector.Get(), FileSystem.Get() });
577 Объявляет — TUniquePtr<IDirectoryBuildStreamer> BuildStream(FBuildStreamerFactory::Create(MoveTemp(BuildStreamConfig), MoveTemp(BuildStreamDependencies)));
580 Цикл с условием — while (!bShouldAbort && CloudEnumeration->IsComplete() == false)
582   Вызывает FStatsCollector::Set(StatTotalTime, FStatsCollector::GetCycles() - StartTime)
583   Вызывает StatsCollector->LogStats(StatsLoggerTimeSeconds)
586   Вызывает FPlatformProcess::Sleep(0.01f)
589 Если (bShouldAbort)
591   Вызывает UE_LOGF(LogPatchGeneration, Error, "Aborting chunk generation process.")
592   Возвращает false
595 Если (CloudEnumeration->GetUnsupportedFeatureLevelBuilds().Num() > 0)
597   Объявляет — const TArray<FString>& IncompartibleBuilds = CloudEnumeration->GetUnsupportedFeatureLevelBuilds();
598   Вызывает UE_LOGF(LogPatchGeneration, Error, "Incompatible build(s) detected. Please download and use the latest version of BPT to ensure data consistency. The following %d build(s) were generated by a newer version of BPT: \n\t\"%ls\"", IncompartibleBuilds.Num(), *FString::Join(IncompartibleBuilds, TEXT("\"\n\t\"")))
599   Возвращает false
603 Объявляет — TArray<uint32> WindowSizes;
604 Если (Configuration.bShouldMatchAnyWindowSize)
606   Вызывает WindowSizes.Append(CloudEnumeration->GetUniqueWindowSizes().Array())
608 Иначе
610   Вызывает WindowSizes.Add(Configuration.OutputChunkWindowSize)
612 Вызывает Algo::Sort(WindowSizes, TGreater<uint32>())
613 Объявляет — const uint32 LargestWindowSize = FMath::Max<uint32>(Configuration.OutputChunkWindowSize, WindowSizes.Num() > 0 ? WindowSizes[0] : 0);
614 Объявляет — const uint64 ScannerOverlapSize = LargestWindowSize - 1;
617 Объявляет — TUniquePtr<IChunkMatchProcessor> ChunkMatchProcessor(FChunkMatchProcessorFactory::Create());
620 Объявляет — TMap<uint64, TSet<FGuid>> ChunkInventory;
621 Объявляет — TMap<FGuid, FSHAHash> ChunkShaHashes;
622 Объявляет — TMap<FGuid, FAESAuthTag> ChunkAuthTags;
625 Объявляет — TMap<int32, uint64> LayerToScannerCount;
626 Объявляет — TMap<int32, FBlockStructure> LayerToBuildSpaceStructure;
627 Объявляет — TMap<int32, uint64> LayerToCreatedScannerOffset;
628 Объявляет — TMap<int32, uint64> LayerToScannedSize;
629 Объявляет — TMap<int32, uint64> LayerToTotalDataSize;
630 Объявляет — TMap<int32, FBlockStructure> LayerToUnknownLayerSpaceStructure;
631 Объявляет — TMap<int32, FBlockStructure> LayerToUnknownBuildSpaceStructure;
632 Объявляет — TMap<int32, TBlockData<uint8>> LayerToLayerSpaceBlockData;
635 Объявляет — TMap<FGuid, uint32> OriginalWindowSizes;
638 Объявляет — FManifestBuilderConfig ManifestBuilderConfig;
639 Записывает в ManifestBuilderConfig.bAllowEmptyBuilds значение Configuration.bAllowEmptyBuild
640 Объявляет — IManifestBuilderRef ManifestBuilder = FManifestBuilderFactory::Create(FileSystem.Get(), ManifestBuilderConfig, ManifestDetails);
642 Объявляет — FBlockStructure AcceptedBuildSpaceMatches;
643 Объявляет — FBlockStructure CreatedBuildSpaceMatches;
644 Объявляет — TSet<FGuid> NewCreatedChunks;
645 Объявляет — TMap<int32, FBlockStructure> LayerCreatingScannersTest;
646 Объявляет — TMap<int32, FBlockStructure> LayerCreatingScannersLayerSpaceTest;
647 Объявляет — TMap<int32, FBlockStructure> LayerCreatingChunksTest;
648 Объявляет — TMap<int32, bool> LayerCreatingFinalTest;
651 Объявляет — TArray<uint8> DataBuffer;
652 Объявляет — uint64 DataBufferFirstIdx = 0;
653 Объявляет — uint32 ReadLen = 0;
654 Объявляет — TArray<TUniquePtr<FScannerDetails>> Scanners;
655 Объявляет — bool bHasUnknownData = true;
656 Цикл с условием — while (!bShouldAbort && !BuildStream->HasAborted() && (!BuildStream->IsEndOfData() || Scanners.Num() > 0 || bHasUnknownData))
659   Если (Scanners.Num() > 0 && Scanners[0]->Scanner->IsComplete())
661     Объявляет — FScannerDetails& ScannerDetails = *Scanners[0];
662     Объявляет — TArray<FChunkMatch> ChunkMatches = ScannerDetails.Scanner->GetResultWhenComplete();
663     Перебор — for (FChunkMatch& ChunkMatch : ChunkMatches)
666       Объявляет — FBlockStructure BuildSpaceChunkStructure;
667       Объявляет — const uint64 BytesFound = ScannerDetails.Structure.SelectSerialBytes(ChunkMatch.DataOffset, ChunkMatch.WindowSize, BuildSpaceChunkStructure);
668       Объявляет — const bool bFoundOk = ScannerDetails.bIsFinalScanner || BytesFound == ChunkMatch.WindowSize;
669       Если (!bFoundOk)
672         Вызывает UE_LOGF(LogPatchGeneration, Error, "Chunk match was not within scanner's data structure.")
673         Возвращает false
676       Обновляет ChunkMatch.DataOffset операцией += с ScannerDetails.LayerOffset
677       Если (ChunkMatch.WindowSize != BytesFound)
679         Вызывает OriginalWindowSizes.Add(ChunkMatch.ChunkGuid, ChunkMatch.WindowSize)
681       Записывает в ChunkMatch.WindowSize значение BytesFound
683       Вызывает ChunkMatchProcessor->ProcessMatch(ScannerDetails.Layer, ChunkMatch, MoveTemp(BuildSpaceChunkStructure))
686     Объявляет — FBlockStructure OverlapStructure = LayerToBuildSpaceStructure.FindOrAdd(ScannerDetails.Layer).Intersect(ScannerDetails.Structure);
687     Объявляет — uint64 OverlapBytes = BlockStructureHelpers::CountSize(OverlapStructure);
688     Вызывает check(OverlapBytes == ScannerOverlapSize || ScannerDetails.LayerOffset == 0)
691     Вызывает LayerToBuildSpaceStructure.FindOrAdd(ScannerDetails.Layer).Add(ScannerDetails.Structure)
694     Объявляет — const uint64 LayerDataStartIndex = ScannerDetails.LayerOffset == 0 ? 0 : ScannerOverlapSize;
695     Объявляет — const uint64 LayerDataSize = ScannerDetails.LayerOffset == 0 ? ScannerDetails.Data.Num() : ScannerDetails.Data.Num() - ScannerOverlapSize;
696     Объявляет — TBlockData<uint8>& LayerSpaceBlockData = LayerToLayerSpaceBlockData.FindOrAdd(ScannerDetails.Layer);
697     Вызывает LayerSpaceBlockData.AddData(FBlockStructure(ScannerDetails.LayerOffset + LayerDataStartIndex, LayerDataSize), ScannerDetails.Data.GetData() + LayerDataStartIndex, LayerDataSize)
700     Вызывает check(ScannerDetails.PaddingSize == 0 || ScannerDetails.bIsFinalScanner)
701     Объявляет — const FBlockRange ScannerRange = FBlockRange::FromFirstAndSize(ScannerDetails.LayerOffset, ScannerDetails.Data.Num() - ScannerDetails.PaddingSize);
702     Объявляет — const uint64 SafeFlushSize = ScannerDetails.bIsFinalScanner ? ScannerRange.GetLast() + 1 : ScannerRange.GetLast() - ScannerOverlapSize;
703     Вызывает ChunkMatchProcessor->FlushLayer(ScannerDetails.Layer, SafeFlushSize)
704     Если (ScannerDetails.bIsFinalScanner)
706       Вызывает LayerToTotalDataSize.Add(ScannerDetails.Layer, SafeFlushSize)
710     Операция — LayerToScannerCount.FindOrAdd(ScannerDetails.Layer)--
711     Вызывает Scanners.RemoveAt(0)
715   Цикл — for (int32 LayerIdx = 0; LayerIdx <= MaxLayer; ++LayerIdx)
717     Объявляет — TArray<FMatchEntry> AcceptedChunkMatches;
718     Объявляет — const FBlockStructure& LayerBuildSpaceStructure = LayerToBuildSpaceStructure.FindOrAdd(LayerIdx);
719     Объявляет — uint64& LayerScannedSize = LayerToScannedSize.FindOrAdd(LayerIdx);
720     Объявляет — const FBlockRange CollectionRange = ChunkMatchProcessor->CollectLayer(LayerIdx, AcceptedChunkMatches);
721     Если (CollectionRange.GetSize() > 0)
724       Объявляет — TBlockData<uint8>& LayerSpaceBlockData = LayerToLayerSpaceBlockData.FindOrAdd(LayerIdx);
725       Объявляет — FBlockStructure BlockDataToRemove;
726       Объявляет — FBlockStructure NewUnknownLayerSpaceStructure(CollectionRange.GetFirst(), CollectionRange.GetSize());
727       Объявляет — FBlockStructure NewUnknownBuildSpaceStructure;
728       Объявляет — const uint64 BytesFound = LayerBuildSpaceStructure.SelectSerialBytes(CollectionRange.GetFirst(), CollectionRange.GetSize(), NewUnknownBuildSpaceStructure);
729       Вызывает checkSlow(BytesFound == CollectionRange.GetSize())
730       Объявляет — const uint64 BeforeDataCount = LayerSpaceBlockData.GetDataCount();
731       Объявляет — const uint64 BeforeStructureCount = CollectionRange.GetSize();
732       Перебор — for (FMatchEntry& AcceptedChunkMatch : AcceptedChunkMatches)
734         Объявляет — const FChunkMatch& ChunkMatch = AcceptedChunkMatch.ChunkMatch;
735         Объявляет — const FBlockStructure& BlockStructure = AcceptedChunkMatch.BlockStructure;
736         Объявляет — const FBlockStructure LayerSpaceStructure(ChunkMatch.DataOffset, ChunkMatch.WindowSize);
738         Вызывает check(BlockStructureHelpers::CountSize(LayerSpaceStructure.Intersect(NewUnknownLayerSpaceStructure)) == ChunkMatch.WindowSize)
739         Вызывает check(BlockStructureHelpers::CountSize(LayerSpaceStructure.Intersect(BlockDataToRemove)) == 0)
740         Вызывает check(BlockStructureHelpers::CountSize(NewUnknownBuildSpaceStructure.Intersect(BlockStructure)) == ChunkMatch.WindowSize)
741         Вызывает checkf(CreatedBuildSpaceMatches.Intersect(BlockStructure).GetHead() == nullptr, TEXT("ACCEPTEDCHUNK Overlap %llu bytes with created struct!"), BlockStructureHelpers::CountSize(CreatedBuildSpaceMatches.Intersect(BlockStructure)))
742         Вызывает checkf(AcceptedBuildSpaceMatches.Intersect(BlockStructure).GetHead() == nullptr, TEXT("ACCEPTEDCHUNK Overlap %llu bytes with accepted struct!"), BlockStructureHelpers::CountSize(AcceptedBuildSpaceMatches.Intersect(BlockStructure)))
744         Вызывает AcceptedBuildSpaceMatches.Add(BlockStructure)
745         Вызывает NewUnknownBuildSpaceStructure.Remove(BlockStructure)
746         Вызывает ManifestBuilder->AddChunkMatch(ChunkMatch.ChunkGuid, BlockStructure)
748         Объявляет — const bool bNeedsFeatureLevelUpgrade = !CloudEnumeration->IsChunkFeatureLevelMatch(ChunkMatch.ChunkGuid);
749         Если (Configuration.bResaveKnownChunks || bNeedsFeatureLevelUpgrade)
752           Объявляет — TArray<uint8> ChunkDataArray;
753           Вызывает LayerSpaceBlockData.CopyTo(ChunkDataArray, LayerSpaceStructure)
754           Вызывает check(ChunkDataArray.Num() == ChunkMatch.WindowSize)
756           Объявляет — const uint32 TrueWindowSize = OriginalWindowSizes.Contains(ChunkMatch.ChunkGuid) ? OriginalWindowSizes[ChunkMatch.ChunkGuid] : ChunkMatch.WindowSize;
757           Вызывает ChunkDataArray.SetNumZeroed(TrueWindowSize)
760           Объявляет — const uint64& ChunkHash = CloudEnumeration->GetChunkHash(ChunkMatch.ChunkGuid);
761           Объявляет — const FSHAHash& ChunkSha = CloudEnumeration->GetChunkShaHash(ChunkMatch.ChunkGuid);
762           Вызывает check(ChunkHash == FRollingHash::GetHashForDataSet(ChunkDataArray.GetData(), TrueWindowSize))
763           Вызывает check(ChunkSha == PatchGenerationHelpers::GetShaForDataSet(ChunkDataArray.GetData(), TrueWindowSize))
764           Если (!ChunkWriter->AddChunkData(MoveTemp(ChunkDataArray), ChunkMatch.ChunkGuid, ChunkHash, ChunkSha))
766             Возвращает false
769         Если (!bNeedsFeatureLevelUpgrade)
772           Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this, ChunkGuid = ChunkMatch.ChunkGuid]() { OnChunkMatch().Broadcast(ChunkGuid); })
777         Вызывает NewUnknownLayerSpaceStructure.Remove(LayerSpaceStructure)
778         Вызывает BlockDataToRemove.Add(LayerSpaceStructure)
780       Объявляет — const uint64 BlockDataToRemoveSize = BlockStructureHelpers::CountSize(BlockDataToRemove);
781       Вызывает LayerSpaceBlockData.RemoveData(BlockDataToRemove)
782       Объявляет — const uint64 AfterDataCount = LayerSpaceBlockData.GetDataCount();
783       Объявляет — const uint64 AfterStructureCount = BlockStructureHelpers::CountSize(NewUnknownLayerSpaceStructure);
784       Объявляет — const uint64 RemovedDataCount = BeforeDataCount - AfterDataCount;
785       Объявляет — const uint64 RemovedStructureCount = BeforeStructureCount - AfterStructureCount;
786       Вызывает check(BeforeDataCount >= AfterDataCount)
787       Вызывает check(BeforeStructureCount >= AfterStructureCount)
788       Вызывает check(RemovedDataCount == RemovedStructureCount)
789       Вызывает check(RemovedDataCount == BlockDataToRemoveSize)
791       Вызывает check(BlockStructureHelpers::CountSize(NewUnknownLayerSpaceStructure) == BlockStructureHelpers::CountSize(NewUnknownBuildSpaceStructure))
794       Объявляет — FBlockStructure& UnknownLayerSpaceStructure = LayerToUnknownLayerSpaceStructure.FindOrAdd(LayerIdx);
795       Объявляет — FBlockStructure& UnknownBuildSpaceStructure = LayerToUnknownBuildSpaceStructure.FindOrAdd(LayerIdx);
798       Вызывает check(!BlockStructureHelpers::HasIntersection(UnknownLayerSpaceStructure, NewUnknownLayerSpaceStructure))
799       Вызывает check(!BlockStructureHelpers::HasIntersection(UnknownBuildSpaceStructure, NewUnknownBuildSpaceStructure))
802       Вызывает UnknownLayerSpaceStructure.Add(NewUnknownLayerSpaceStructure)
803       Вызывает UnknownBuildSpaceStructure.Add(NewUnknownBuildSpaceStructure)
804       Вызывает check(BlockStructureHelpers::CountSize(UnknownLayerSpaceStructure) == BlockStructureHelpers::CountSize(UnknownBuildSpaceStructure))
807       Записывает в LayerScannedSize значение CollectionRange.GetLast() + 1
812   Цикл — for (int32 LayerIdx = 0; LayerIdx <= MaxLayer; ++LayerIdx)
814     Объявляет — FBlockStructure& UnknownLayerSpaceStructure = LayerToUnknownLayerSpaceStructure.FindOrAdd(LayerIdx);
815     Объявляет — FBlockStructure& UnknownBuildSpaceStructure = LayerToUnknownBuildSpaceStructure.FindOrAdd(LayerIdx);
817     Вызывает check(BlockStructureHelpers::CountSize(UnknownLayerSpaceStructure) == BlockStructureHelpers::CountSize(UnknownBuildSpaceStructure))
819     Объявляет — const uint64& LayerScannedSize = LayerToScannedSize.FindOrAdd(LayerIdx);
820     Объявляет — const bool bLayerComplete = LayerToTotalDataSize.Contains(LayerIdx) && (LayerScannedSize >= LayerToTotalDataSize[LayerIdx]);
822     Объявляет — FBlockStructure ChunkedLayerSpaceStructure;
823     Объявляет — FBlockStructure ChunkedBuildSpaceStructure;
824     Объявляет — const FBlockEntry* UnknownLayerBlock = UnknownLayerSpaceStructure.GetHead();
825     Объявляет — const bool bIsFinalSingleBlock = bLayerComplete && UnknownLayerBlock != nullptr && UnknownLayerBlock == UnknownLayerSpaceStructure.GetTail();
826     Объявляет — uint64 UnknownBlockByteCount = 0;
828     Если (UnknownLayerBlock != nullptr)
830       Вызывает UE_LOGF(LogPatchGeneration, VeryVerbose, "Unknown layer[%d] data at %llu bytes", LayerIdx, BlockStructureHelpers::CountSize(UnknownLayerSpaceStructure))
833     Объявляет — TBlockData<uint8>& LayerSpaceBlockData = LayerToLayerSpaceBlockData.FindOrAdd(LayerIdx);
834     Объявляет — FBlockStructure BlockDataToRemove;
835     Цикл с условием — while (!bShouldAbort && UnknownLayerBlock != nullptr)
837       Объявляет — uint64 UnknownBlockOffset = UnknownLayerBlock->GetOffset();
838       Объявляет — uint64 UnknownBlockSize = UnknownLayerBlock->GetSize();
839       Объявляет — bool bFinalLayerChunk = false;
840       Цикл с условием — while (!bShouldAbort && (UnknownBlockSize >= LargestWindowSize || (bIsFinalSingleBlock && !bFinalLayerChunk)))
843         Объявляет — FBlockStructure NewChunkLayerSpace(UnknownBlockOffset, FMath::Min<uint64>(Configuration.OutputChunkWindowSize, UnknownBlockSize));
844         Вызывает checkf((BlockStructureHelpers::CountSize(NewChunkLayerSpace) == Configuration.OutputChunkWindowSize) || bIsFinalSingleBlock, TEXT("Expected correct chunk size! (%llu == %u) || %d"), BlockStructureHelpers::CountSize(NewChunkLayerSpace), Configuration.OutputChunkWindowSize, bIsFinalSingleBlock)
845         Объявляет — TArray<uint8> NewChunkDataArray;
846         Вызывает LayerSpaceBlockData.CopyTo(NewChunkDataArray, NewChunkLayerSpace)
847         Вызывает check(bIsFinalSingleBlock || NewChunkDataArray.Num() == Configuration.OutputChunkWindowSize)
848         Вызывает check(!bIsFinalSingleBlock || NewChunkDataArray.Num() == FMath::Min<uint64>(Configuration.OutputChunkWindowSize, UnknownBlockSize))
850         Вызывает NewChunkDataArray.SetNumZeroed(Configuration.OutputChunkWindowSize)
853         Объявляет — const FGuid NewChunkGuid = FGuid::NewGuid();
854         Объявляет — const uint64 NewChunkHash = FRollingHash::GetHashForDataSet(NewChunkDataArray.GetData(), Configuration.OutputChunkWindowSize);
855         Объявляет — const FSHAHash NewChunkSha = PatchGenerationHelpers::GetShaForDataSet(NewChunkDataArray.GetData(), Configuration.OutputChunkWindowSize);
858         Если (!ChunkWriter->AddChunkData(MoveTemp(NewChunkDataArray), NewChunkGuid, NewChunkHash, NewChunkSha))
860           Возвращает false
862         Вызывает ChunkShaHashes.Add(NewChunkGuid, NewChunkSha)
863         Вызывает ChunkInventory.FindOrAdd(NewChunkHash).Add(NewChunkGuid)
864         Вызывает BlockDataToRemove.Add(NewChunkLayerSpace)
866         Вызывает UE_LOGF(LogPatchGeneration, Verbose, "Created layer[%d] chunk @ %llu for %d out of %llu", LayerIdx, UnknownBlockOffset, Configuration.OutputChunkWindowSize, UnknownBlockSize)
869         Объявляет — FBlockStructure BuildSpaceChunkStructure;
870         Объявляет — const uint64 ChunkBuildSize = UnknownBuildSpaceStructure.SelectSerialBytes(UnknownBlockByteCount, Configuration.OutputChunkWindowSize, BuildSpaceChunkStructure);
871         Записывает в bFinalLayerChunk значение bIsFinalSingleBlock && (UnknownBlockSize == ChunkBuildSize)
874         Вызывает check(bIsFinalSingleBlock || ChunkBuildSize == Configuration.OutputChunkWindowSize)
875         Вызывает check(!bIsFinalSingleBlock || ChunkBuildSize == FMath::Min<uint64>(Configuration.OutputChunkWindowSize, UnknownBlockSize))
878         Вызывает check(CreatedBuildSpaceMatches.Intersect(BuildSpaceChunkStructure).GetHead() == nullptr)
879         Вызывает check(AcceptedBuildSpaceMatches.Intersect(BuildSpaceChunkStructure).GetHead() == nullptr)
881         Вызывает CreatedBuildSpaceMatches.Add(BuildSpaceChunkStructure)
882         Вызывает NewCreatedChunks.Add(NewChunkGuid)
884         Вызывает LayerCreatingChunksTest.FindOrAdd(LayerIdx).Add(BuildSpaceChunkStructure)
885         Вызывает ManifestBuilder->AddChunkMatch(NewChunkGuid, BuildSpaceChunkStructure)
888         Вызывает ChunkedLayerSpaceStructure.Add(UnknownBlockOffset, ChunkBuildSize)
889         Вызывает ChunkedBuildSpaceStructure.Add(BuildSpaceChunkStructure)
891         Вызывает check(BlockStructureHelpers::CountSize(ChunkedLayerSpaceStructure) == BlockStructureHelpers::CountSize(ChunkedBuildSpaceStructure))
893         Обновляет UnknownBlockOffset операцией += с ChunkBuildSize
894         Обновляет UnknownBlockSize операцией -= с ChunkBuildSize
895         Обновляет UnknownBlockByteCount операцией += с ChunkBuildSize
896         Вызывает check(!bFinalLayerChunk || UnknownBlockSize == 0)
898       Обновляет UnknownBlockByteCount операцией += с UnknownBlockSize
899       Записывает в UnknownLayerBlock значение UnknownLayerBlock->GetNext()
900       Вызывает check(!bFinalLayerChunk || UnknownLayerBlock == nullptr)
902     Вызывает UnknownLayerSpaceStructure.Remove(ChunkedLayerSpaceStructure)
903     Вызывает UnknownBuildSpaceStructure.Remove(ChunkedBuildSpaceStructure)
904     Вызывает LayerSpaceBlockData.RemoveData(BlockDataToRemove)
907   Если (bShouldAbort)
909     Вызывает UE_LOGF(LogPatchGeneration, Error, "Aborting chunk generation process.")
910     Возвращает false
914   Цикл с условием — while (!bShouldAbort && !PatchGenerationHelpers::ScannerArrayFull(Scanners))
916     Объявляет — bool bScannerCreated = false;
917     Цикл — for (int32 LayerIdx = 0; LayerIdx <= MaxLayer; ++LayerIdx)
920       Объявляет — const int32 NextLayer = LayerIdx + 1;
921       Объявляет — const uint64 NextLayerSpaceBlockCount = LayerToLayerSpaceBlockData.FindOrAdd(NextLayer).GetDataCount();
922       Объявляет — const int32 OneGigabyte = 1073741824;
923       Объявляет — const bool bQueuedDataFull = NextLayerSpaceBlockCount > OneGigabyte;
924       Если (bQueuedDataFull)
926         Вызывает UE_LOGF(LogPatchGeneration, Verbose, "Not making new scanners on next layer %d due to current backlog %llu bytes", NextLayer, NextLayerSpaceBlockCount)
927         Выходит из ближайшего цикла или switch — break;
930       Объявляет — FBlockStructure& UnknownLayerSpaceStructure = LayerToUnknownLayerSpaceStructure.FindOrAdd(LayerIdx);
931       Объявляет — FBlockStructure& UnknownBuildSpaceStructure = LayerToUnknownBuildSpaceStructure.FindOrAdd(LayerIdx);
932       Объявляет — TBlockData<uint8>& LayerSpaceBlockData = LayerToLayerSpaceBlockData.FindOrAdd(LayerIdx);
933       Объявляет — const uint64& LayerScannedSize = LayerToScannedSize.FindOrAdd(LayerIdx);
934       Объявляет — const bool bLayerComplete = LayerToTotalDataSize.Contains(LayerIdx) && (LayerScannedSize >= LayerToTotalDataSize[LayerIdx]);
936       Объявляет — FBlockStructure NewScannerBuildSpaceStructure;
937       Объявляет — FBlockStructure NewScannerLayerSpaceStructure;
938       Объявляет — const uint64 SelectedBuildSpaceSize = UnknownBuildSpaceStructure.SelectSerialBytes(0, ScannerDataSize, NewScannerBuildSpaceStructure);
939       Объявляет — const uint64 UnknownDataSize = BlockStructureHelpers::CountSize(UnknownBuildSpaceStructure);
943       Объявляет — const uint64 RequiredScannerBytes = ScannerDataSize + LargestWindowSize;
944       Объявляет — const bool bHasEnoughData = bLayerComplete || UnknownDataSize > RequiredScannerBytes;
946       Если (bHasEnoughData && (SelectedBuildSpaceSize == ScannerDataSize || (bLayerComplete && SelectedBuildSpaceSize > 0)))
948         Вызывает check(bHasEnoughData || bLayerComplete)
950         Объявляет — const uint64 SelectedLayerSpaceSize = UnknownLayerSpaceStructure.SelectSerialBytes(0, ScannerDataSize, NewScannerLayerSpaceStructure);
951         Вызывает check(SelectedBuildSpaceSize == SelectedLayerSpaceSize)
952         Записывает в bScannerCreated значение true
953         Операция — LayerToScannerCount.FindOrAdd(NextLayer)++
954         Записывает в MaxLayer значение FMath::Max<int64>(MaxLayer, NextLayer)
955         Вызывает FStatsCollector::Set(StatLayers, MaxLayer)
957         Объявляет — uint64& NextLayerScannerOffset = LayerToCreatedScannerOffset.FindOrAdd(NextLayer);
958         Объявляет — TArray<uint8> ScannerData;
959         Вызывает LayerSpaceBlockData.CopyTo(ScannerData, NewScannerLayerSpaceStructure)
960         Вызывает check(ScannerData.Num() == SelectedLayerSpaceSize)
962         Объявляет — const bool bIsFinalScanner = bLayerComplete && UnknownDataSize <= SelectedBuildSpaceSize;
963         Объявляет — const uint64 PadSize = bIsFinalScanner ? ScannerOverlapSize : 0;
964         Вызывает ScannerData.AddZeroed(PadSize)
967         Объявляет — FBlockStructure OverlapStructure = LayerCreatingScannersTest.FindOrAdd(NextLayer).Intersect(NewScannerBuildSpaceStructure);
968         Объявляет — uint64 OverlapBytes = BlockStructureHelpers::CountSize(OverlapStructure);
969         Объявляет — FBlockStructure OverlapLayerSpaceStructure = LayerCreatingScannersLayerSpaceTest.FindOrAdd(NextLayer).Intersect(NewScannerLayerSpaceStructure);
970         Объявляет — uint64 OverlapLayerSpaceBytes = BlockStructureHelpers::CountSize(OverlapLayerSpaceStructure);
971         Вызывает check(OverlapLayerSpaceBytes == ScannerOverlapSize || NextLayerScannerOffset == 0)
972         Вызывает check(OverlapBytes == ScannerOverlapSize || NextLayerScannerOffset == 0)
973         Вызывает LayerCreatingScannersTest.FindOrAdd(NextLayer).Add(NewScannerBuildSpaceStructure)
974         Вызывает LayerCreatingScannersLayerSpaceTest.FindOrAdd(NextLayer).Add(NewScannerLayerSpaceStructure)
977         Если (bIsFinalScanner)
979           Вызывает check(LayerCreatingFinalTest.Contains(NextLayer) == false)
980           Вызывает LayerCreatingFinalTest.Add(NextLayer, true)
983         Вызывает UE_LOGF(LogPatchGeneration, Verbose, "Creating scanner on layer %d at %llu. IsFinal:%d. Mapping:%ls, BuildMapping:%ls", NextLayer, NextLayerScannerOffset, bIsFinalScanner, *NewScannerLayerSpaceStructure.ToString(), *NewScannerBuildSpaceStructure.ToString())
984         Вызывает Scanners.Emplace(new FScannerDetails(NextLayer, NextLayerScannerOffset, bIsFinalScanner, PadSize, MoveTemp(ScannerData), NewScannerBuildSpaceStructure, WindowSizes, CloudEnumeration.Get(), StatsCollector.Get()))
985         Обновляет NextLayerScannerOffset операцией += с ScannerDataSize - ScannerOverlapSize
988         Вызывает NewScannerBuildSpaceStructure.Empty()
989         Вызывает NewScannerLayerSpaceStructure.Empty()
990         Объявляет — const uint64 SerialBytesToSelect = bIsFinalScanner ? ScannerDataSize : ScannerDataSize - ScannerOverlapSize;
991         Объявляет — const uint64 SizeBuildRemoving = UnknownBuildSpaceStructure.SelectSerialBytes(0, SerialBytesToSelect, NewScannerBuildSpaceStructure);
992         Объявляет — const uint64 SizeLayerRemoving = UnknownLayerSpaceStructure.SelectSerialBytes(0, SerialBytesToSelect, NewScannerLayerSpaceStructure);
993         Вызывает UnknownBuildSpaceStructure.Remove(NewScannerBuildSpaceStructure)
994         Вызывает UnknownLayerSpaceStructure.Remove(NewScannerLayerSpaceStructure)
995         Вызывает LayerSpaceBlockData.RemoveData(NewScannerLayerSpaceStructure)
996         Вызывает check(SizeBuildRemoving == SizeLayerRemoving)
997         Вызывает check(SizeBuildRemoving == SerialBytesToSelect || SizeBuildRemoving == UnknownDataSize)
998         Вызывает check(!bIsFinalScanner || BlockStructureHelpers::CountSize(UnknownBuildSpaceStructure) == 0)
999         Вызывает check(!bIsFinalScanner || BlockStructureHelpers::CountSize(UnknownLayerSpaceStructure) == 0)
1001       Иначе
1003         Вызывает UE_LOGF(LogPatchGeneration, Verbose, "Not making Layer[%d] unknown data scanners.. RequiredScannerBytes:%llu UnknownDataSize:%llu", LayerIdx, RequiredScannerBytes, UnknownDataSize)
1007     Если (!bScannerCreated)
1009       Выходит из ближайшего цикла или switch — break;
1013   Если (bShouldAbort)
1015     Вызывает UE_LOGF(LogPatchGeneration, Error, "Aborting chunk generation process.")
1016     Возвращает false
1020   Если (!PatchGenerationHelpers::ScannerArrayFull(Scanners))
1023     Объявляет — const uint64 BottomLayerSpaceBlockCount = LayerToLayerSpaceBlockData.FindOrAdd(0).GetDataCount();
1024     Объявляет — const int32 OneGigabyte = 1073741824;
1025     Объявляет — const bool bQueuedDataFull = BottomLayerSpaceBlockCount > OneGigabyte;
1026     Если (bQueuedDataFull)
1028       Вызывает UE_LOGF(LogPatchGeneration, Verbose, "Not making new scanners on layer 0 due to current backlog %llu bytes.", BottomLayerSpaceBlockCount)
1030     Иначе
1033       Если (!BuildStream->IsEndOfData())
1036         Объявляет — int32 PreviousSize = DataBuffer.Num();
1037         Если (PreviousSize > 0)
1039           Вызывает check(PreviousSize > ScannerOverlapSize)
1040           Объявляет — uint8* CopyTo = DataBuffer.GetData();
1041           Объявляет — uint8* CopyFrom = CopyTo + (PreviousSize - ScannerOverlapSize);
1042           Вызывает FMemory::Memcpy(CopyTo, CopyFrom, ScannerOverlapSize)
1043           Вызывает DataBuffer.SetNum(ScannerOverlapSize, EAllowShrinking::Yes)
1044           Обновляет DataBufferFirstIdx операцией += с (PreviousSize - ScannerOverlapSize)
1048         Записывает в PreviousSize значение DataBuffer.Num()
1049         Вызывает DataBuffer.SetNumUninitialized(ScannerDataSize)
1050         Объявляет — const bool bWaitForData = true;
1051         Записывает в ReadLen значение BuildStream->DequeueData(DataBuffer.GetData() + PreviousSize, ScannerDataSize - PreviousSize, bWaitForData)
1052         Вызывает DataBuffer.SetNum(PreviousSize + ReadLen, EAllowShrinking::Yes)
1055         Если (ReadLen > 0)
1058           Объявляет — uint64 PadSize = BuildStream->IsEndOfData() ? ScannerOverlapSize : 0;
1059           Вызывает DataBuffer.AddZeroed(PadSize)
1062           Объявляет — const bool bIsFinalScanner = BuildStream->IsEndOfData();
1063           Объявляет — FBlockStructure Structure;
1064           Вызывает Structure.Add(DataBufferFirstIdx, DataBuffer.Num() - PadSize)
1067           Объявляет — FBlockStructure OverlapStructure = LayerCreatingScannersTest.FindOrAdd(0).Intersect(Structure);
1068           Объявляет — FBlockStructure OverlapLayerSpaceStructure = LayerCreatingScannersLayerSpaceTest.FindOrAdd(0).Intersect(Structure);
1069           Объявляет — uint64 OverlapBytes = BlockStructureHelpers::CountSize(OverlapStructure);
1070           Объявляет — uint64 OverlapLayerSpaceBytes = BlockStructureHelpers::CountSize(OverlapLayerSpaceStructure);
1071           Вызывает check(OverlapBytes == ScannerOverlapSize || DataBufferFirstIdx == 0)
1072           Вызывает check(OverlapLayerSpaceBytes == ScannerOverlapSize || DataBufferFirstIdx == 0)
1073           Вызывает LayerCreatingScannersTest.FindOrAdd(0).Add(Structure)
1074           Вызывает LayerCreatingScannersLayerSpaceTest.FindOrAdd(0).Add(Structure)
1077           Если (bIsFinalScanner)
1079             Вызывает check(LayerCreatingFinalTest.Contains(0) == false)
1080             Вызывает LayerCreatingFinalTest.Add(0, true)
1083           Вызывает UE_LOGF(LogPatchGeneration, Verbose, "Creating scanner on layer 0 at %llu. IsFinal:%d. Mapping:%ls", DataBufferFirstIdx, BuildStream->IsEndOfData(), *Structure.ToString())
1084           Вызывает Scanners.Emplace(new FScannerDetails(0, DataBufferFirstIdx, BuildStream->IsEndOfData(), PadSize, DataBuffer, MoveTemp(Structure), WindowSizes, CloudEnumeration.Get(), StatsCollector.Get()))
1085           Операция — LayerToScannerCount.FindOrAdd(0)++
1092   Записывает в bHasUnknownData значение false
1093   Перебор — for (const TPair<int32, FBlockStructure>& UnknownBuildSpaceStructurePair : LayerToUnknownBuildSpaceStructure)
1095     Если (UnknownBuildSpaceStructurePair.Value.GetHead() != nullptr)
1097       Записывает в bHasUnknownData значение true
1098       Выходит из ближайшего цикла или switch — break;
1103   Объявляет — int64 UnknownDataAlloc = 0;
1104   Объявляет — int64 UnknownDataNum = 0;
1105   Перебор — for (const TPair<int32, TBlockData<uint8>>& LayerToLayerSpaceBlockDataPair : LayerToLayerSpaceBlockData)
1107     Обновляет UnknownDataNum операцией += с LayerToLayerSpaceBlockDataPair.Value.GetDataCount()
1108     Обновляет UnknownDataAlloc операцией += с LayerToLayerSpaceBlockDataPair.Value.GetAllocatedSize()
1110   Вызывает FStatsCollector::Set(StatUnknownDataAlloc, UnknownDataAlloc)
1111   Вызывает FStatsCollector::Set(StatUnknownDataNum, UnknownDataNum)
1112   Вызывает FStatsCollector::Set(StatNumScanners, Scanners.Num())
1114   Вызывает FStatsCollector::Set(StatTotalTime, FStatsCollector::GetCycles() - StartTime)
1115   Вызывает StatsCollector->LogStats(StatsLoggerTimeSeconds)
1118 Если (BuildStream->HasAborted())
1120   Вызывает UE_LOGF(LogPatchGeneration, Error, "Directory Build Streamer aborted")
1121   Возвращает false
1125 Объявляет — FParallelChunkWriterSummaries ChunkWriterSummaries = ChunkWriter->OnProcessComplete();
1128 Вызывает ChunkWriterEventsHandler.RemoveTicker()
1131 Объявляет — const uint64 EndTime = FStatsCollector::GetCycles();
1132 Вызывает FStatsCollector::Set(StatTotalTime, EndTime - StartTime)
1133 Вызывает StatsCollector->LogStats()
1135 Если (ChunkWriter->HasAborted())
1137   Возвращает false
1141 Объявляет — TMap<FGuid, int64> ChunkFileSizes = CloudEnumeration->GetChunkFileSizes();
1142 Вызывает ChunkFileSizes.Append(ChunkWriterSummaries.ChunkOutputFileSizes)
1143 Объявляет — TMap<FGuid, int64> ChunkCompressedSizes = CloudEnumeration->GetChunkCompressedSizes();
1144 Вызывает ChunkCompressedSizes.Append(ChunkWriterSummaries.ChunkOutputCompressedSizes)
1145 Объявляет — TMap<FGuid, uint32> ChunkWindowSizes = CloudEnumeration->GetChunkWindowSizes();
1146 Вызывает ChunkShaHashes.Append(CloudEnumeration->GetChunkShaHashes())
1147 Объявляет — TMap<FGuid, FGuid> ChunkSecretIds = CloudEnumeration->GetChunkSecretIds();
1148 Перебор — for (const TPair<FGuid, FGuid>& EncryptedChunk : ChunkWriterSummaries.ChunkOutputSecretIds)
1150   Записывает в ChunkSecretIds.FindOrAdd(EncryptedChunk.Key) значение EncryptedChunk.Value
1152 Объявляет — TMap<FGuid, FAESAuthTag> ChunkAESAuthTags = CloudEnumeration->GetChunkAESAuthTags();
1153 Перебор — for (const TPair<FGuid, FAESAuthTag>& EncryptedChunk : ChunkWriterSummaries.ChunkOutputAuthTags)
1155   Записывает в ChunkAESAuthTags.FindOrAdd(EncryptedChunk.Key) значение EncryptedChunk.Value
1157 Если (!bEncryptNewData)
1159   Вызывает check(ChunkWriterSummaries.ChunkOutputSecretIds.Num() == 0)
1160   Вызывает check(ChunkWriterSummaries.ChunkOutputAuthTags.Num() == 0)
1162 Перебор — for (const TPair<uint64, TSet<FGuid>>& ChunkInventoryPair : CloudEnumeration->GetChunkInventory())
1164   Объявляет — TSet<FGuid>& ChunkSet = ChunkInventory.FindOrAdd(ChunkInventoryPair.Key);
1165   Записывает в ChunkSet значение ChunkSet.Union(ChunkInventoryPair.Value)
1168 Объявляет — TMap<FGuid, FChunkInfo> ChunkInfoMap;
1169 Перебор — for (const TPair<uint64, TSet<FGuid>>& ChunkInventoryPair : ChunkInventory)
1171   Перебор — for (const FGuid& ChunkGuid : ChunkInventoryPair.Value)
1173     Если (ChunkShaHashes.Contains(ChunkGuid) && ChunkFileSizes.Contains(ChunkGuid))
1175       Объявляет — FChunkInfo& ChunkInfo = ChunkInfoMap.FindOrAdd(ChunkGuid);
1176       Записывает в ChunkInfo.Guid значение ChunkGuid
1177       Записывает в ChunkInfo.Hash значение ChunkInventoryPair.Key
1178       Вызывает FMemory::Memcpy(ChunkInfo.ShaHash.Hash, ChunkShaHashes[ChunkGuid].Hash, FSHA1::DigestSize)
1179       Записывает в ChunkInfo.FileSize значение ChunkFileSizes[ChunkGuid]
1180       Записывает в ChunkInfo.GroupNumber значение FCrc::MemCrc32(&ChunkGuid, sizeof(FGuid)) % 100
1181       Записывает в ChunkInfo.DataSizeCompressed значение ChunkCompressedSizes.FindRef(ChunkGuid)
1182       Записывает в ChunkInfo.DataSizeUncompressed значение ChunkWindowSizes.Contains(ChunkGuid) ? ChunkWindowSizes[ChunkGuid] : Configuration.OutputChunkWindowSize
1183       Записывает в ChunkInfo.EncryptionSecretId значение ChunkSecretIds.FindRef(ChunkGuid)
1184       Записывает в ChunkInfo.AESAuthTag значение ChunkAESAuthTags.FindRef(ChunkGuid)
1189 Если (bShouldAbort)
1191   Вызывает UE_LOGF(LogPatchGeneration, Error, "Aborting manifest finalization.")
1192   Возвращает false
1196 Объявляет — TArray<FChunkInfo> ChunkInfoList;
1197 Вызывает ChunkInfoMap.GenerateValueArray(ChunkInfoList)
1199 Объявляет — TArray<FFileSpan> FileSpans = BuildStream->GetAllFiles();
1201 Объявляет — bool bSkipWindowsFilenameLengthCheckSpecified = FParse::Param(FCommandLine::Get(), TEXT("SkipWindowsFilenameLengthCheck"));
1202 Если (!bSkipWindowsFilenameLengthCheckSpecified)
1204   Объявляет — int32 WindowsFileLengthWarning = 220;
1205   Вызывает GConfig->GetInt(TEXT("BuildPatchServices"), TEXT("WindowsFileLengthWarning"), WindowsFileLengthWarning, GEngineIni)
1207   Объявляет — TArray<FString> TooLongFilenames;
1208   Перебор — for (const FFileSpan& FileSpan : FileSpans)
1210     Если (FileSpan.Filename.Len() >= WindowsFileLengthWarning)
1212       Вызывает TooLongFilenames.Add(FileSpan.Filename)
1216   Если (TooLongFilenames.Num() > 0)
1218     Объявляет — FString WarningMsgText = FString::Format(TEXT("The following filenames are over {0} in length, which may cause issues for some users on Windows who use the default install location:"), { WindowsFileLengthWarning });
1219     Обновляет WarningMsgText операцией += с "\n         (This warning can be suppressed with the -SkipWindowsFilenameLengthCheck command line arg)"
1220     Перебор — for (const FString& Filename : TooLongFilenames)
1222       Обновляет WarningMsgText операцией += с "\n         " + Filename
1224     Вызывает UE_LOGF(LogPatchGeneration, Warning, "%ls", *WarningMsgText)
1228 Если (ManifestBuilder->FinalizeData(FileSpans, MoveTemp(ChunkInfoList)) == false)
1230   Вызывает UE_LOGF(LogPatchGeneration, Error, "Finalizing manifest failed.")
1231   Возвращает false
1233 Объявляет — uint64 NewChunkBytes = 0;
1234 Перебор — for (const FGuid& NewChunk : NewCreatedChunks)
1236   Обновляет NewChunkBytes операцией += с ChunkWriterSummaries.ChunkOutputFileSizes[NewChunk]
1238 Вызывает UE_LOGF(LogPatchGeneration, Log, "Created %d chunks (%llu build bytes) (%llu compressed bytes)", NewCreatedChunks.Num(), BlockStructureHelpers::CountSize(CreatedBuildSpaceMatches), NewChunkBytes)
1239 Вызывает UE_LOGF(LogPatchGeneration, Log, "Completed in %ls.", *FPlatformTime::PrettyTime(FStatsCollector::CyclesToSeconds(*StatTotalTime)))
1241 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this, &ManifestBuilder]() { OnManifestGenerated().Broadcast(ManifestBuilder->GetManifest()); }).Wait()
1247 Объявляет — FMD5Hash MD5Hash;
1248 Объявляет — FSHAHash SHAHash;
1249 Объявляет — const FString OutputFilename = Configuration.CloudDirectory / Configuration.OutputFilename;
1250 Если (ManifestBuilder->SaveToFile(OutputFilename, &SHAHash, &MD5Hash) == false)
1252   Вызывает UE_LOGF(LogPatchGeneration, Error, "Saving manifest failed.")
1253   Возвращает false
1255 Вызывает UE_LOGF(LogPatchGeneration, Log, "Saved manifest to %ls.", *OutputFilename)
1257 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this, OutputFilename, MD5Hash, SHAHash]() { OnManifestFileWritten().Broadcast(OutputFilename, MD5Hash, SHAHash); }).Wait()
1262 Объявляет — TMap<FGuid, TArray<uint8>> EncryptionSecret;
1263 Вызывает EncryptionSecret.Add(Configuration.EncryptionSecretId, Configuration.EncryptionSecretKey)
1264 Объявляет — FBuildPatchAppManifest& Manifest = ManifestBuilder->GetManifest();
1265 Вызывает Manifest.DecryptData(EncryptionSecret)
1266 Вызывает AsyncHelpers::ExecuteOnGameThread<void>([this, &Manifest]() { OnManifestGeneratedDecrypted().Broadcast(Manifest); }).Wait()
1271 Возвращает true
```

<a id="sym-1497298"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260502

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 427 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260502(const FString& FullFilePath, const FMD5Hash& MD5Hash, const FSHAHash& SHA1Hash)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [this]
428 Вызывает OnChunkFileWritten().Broadcast(FullFilePath, MD5Hash)
```

<a id="sym-1497299"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260602

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 432 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260602(const FString& FullFilePath)
```

Лямбда AST · строки 432–436

```
432 Захват лямбды — [this, ChunkWriterPtr = ChunkWriter.Get()]
433 Вызывает ChunkWriterPtr->Abort()
434 Записывает в bShouldAbort значение true
435 Вызывает UE_LOGF(LogPatchGeneration, Error, "Chunk writer aborted")
```

<a id="sym-1497300"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260702

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 471 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260702(const FString& ExecutablePath)
```

Лямбда AST · строки 471–476

```
470 Захват лямбды — [&ManifestDetails]
472 Если (!ExecutablePath.IsEmpty())
474   Записывает в ManifestDetails.FileAttributesMap.FindExactOrAdd(ExecutablePath).bUnixExecutable значение true
```

<a id="sym-1497301"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260802

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 513 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260802(const FString& EnumeratedFile)
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [RootDirectoryLength]
513 Объявляет — FString Result = EnumeratedFile.RightChop(RootDirectoryLength);
513 Вызывает Result.RemoveFromStart(TEXT("/"), ESearchCase::CaseSensitive)
513 Возвращает Result
```

<a id="sym-1497302"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260902

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 549 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260902(const FString& FileA, const FString& FileB)
```

Лямбда AST · строки 549–561

```
548 Захват лямбды — [&ManifestDetails]
550 Объявляет — FFileAttributes FileAttributesA = ManifestDetails.FileAttributesMap.Find(FileA);
551 Объявляет — FFileAttributes FileAttributesB = ManifestDetails.FileAttributesMap.Find(FileB);
552 Объявляет — const FString& FirstTagA = FileAttributesA.InstallTags.Num() > 0 ? *FileAttributesA.InstallTags.CreateConstIterator() : FString();
553 Объявляет — const FString& FirstTagB = FileAttributesB.InstallTags.Num() > 0 ? *FileAttributesB.InstallTags.CreateConstIterator() : FString();
555 Если (FirstTagA != FirstTagB)
557   Возвращает FirstTagA < FirstTagB
560 Возвращает FileA < FileB
```

<a id="sym-1497303"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260a02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 567 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260a02()
```

Лямбда AST · строки 567–569

```
566 Захват лямбды — [this, EnumeratedFiles]
568 Вызывает OnBuildFilesEnumerated().Broadcast(EnumeratedFiles)
```

<a id="sym-1497304"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260b02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 773 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260b02()
```

Лямбда AST · строки 773–775

```
772 Захват лямбды — [this, ChunkGuid = ChunkMatch.ChunkGuid]
774 Вызывает OnChunkMatch().Broadcast(ChunkGuid)
```

<a id="sym-1497305"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260c02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 1242 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260c02()
```

Лямбда AST · строки 1242–1244

```
1241 Захват лямбды — [this, &ManifestBuilder]
1243 Вызывает OnManifestGenerated().Broadcast(ManifestBuilder->GetManifest())
```

<a id="sym-1497306"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260d02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 1258 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260d02()
```

Лямбда AST · строки 1258–1260

```
1257 Захват лямбды — [this, OutputFilename, MD5Hash, SHAHash]
1259 Вызывает OnManifestFileWritten().Broadcast(OutputFilename, MD5Hash, SHAHash)
```

<a id="sym-1497307"></a>

## BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260e02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 1267 · function

```
BuildPatchServices::FDirectoryChunker::RunAsync::__anon2681ac260e02()
```

Лямбда AST · строки 1267–1269

```
1266 Захват лямбды — [this, &Manifest]
1268 Вызывает OnManifestGeneratedDecrypted().Broadcast(Manifest)
```

<a id="sym-1497308"></a>

## BuildPatchServices::FDirectoryChunker::Abort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 1274 · function

```
void BuildPatchServices::FDirectoryChunker::Abort()
```

Выполняет присваивание bShouldAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1274–1277

```
1276 Записывает в bShouldAbort значение true
```

<a id="sym-1497309"></a>

## BuildPatchServices::FDirectoryChunkerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.cpp, строка 1279 · function

```
IDirectoryChunker * BuildPatchServices::FDirectoryChunkerFactory::Create(FDirectoryChunkerConfiguration Configuration)
```

AST · строки 1279–1282

```
1281 Возвращает new FDirectoryChunker(MoveTemp(Configuration))
```

<a id="sym-1497310"></a>

## BuildPatchServices::FDirectoryChunkerFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchGeneration.h, строка 14 · prototype

```
IDirectoryChunker * BuildPatchServices::FDirectoryChunkerFactory::Create(FDirectoryChunkerConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497309)

<a id="sym-1497311"></a>

## FRollingHashConst::Init

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 14 · function

```
void FRollingHashConst::Init()
```

AST · строки 14–33

```
16 Цикл — for( uint32 TableIdx = 0; TableIdx < 256; ++TableIdx )
18   Объявляет — uint64 val = TableIdx;
19   Цикл — for( uint32 ShiftCount = 0; ShiftCount < 8; ++ShiftCount )
21     Если ( ( val & 1 ) == 1 )
23       Обновляет val операцией >>= с 1
24       Обновляет val операцией ^= с HashPoly64
26     Иначе
28       Обновляет val операцией >>= с 1
31   Записывает в HashTable[ TableIdx ] значение val
```

<a id="sym-1497312"></a>

## FRollingHash::Clear

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 35 · function

```
void FRollingHash::Clear()
```

AST · строки 35–40

```
37 Записывает в HashState значение 0
38 Записывает в NumBytesConsumed значение 0
39 Вызывает WindowData.Empty()
```

<a id="sym-1497313"></a>

## FRollingHash::GetWindowHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 42 · function

```
const uint64 FRollingHash::GetWindowHash() const
```

AST · строки 42–47

```
45 Вызывает check(NumBytesConsumed == WindowSize)
46 Возвращает HashState
```

<a id="sym-1497314"></a>

## FRollingHash::GetWindowData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 49 · function

```
const TRingBuffer<uint8> & FRollingHash::GetWindowData() const
```

Границы Ctags · строки 49–52

```
51 Возвращает WindowData
```

<a id="sym-1497315"></a>

## FRollingHash::GetWindowSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 54 · function

```
const uint32 FRollingHash::GetWindowSize() const
```

AST · строки 54–57

```
56 Возвращает WindowSize
```

<a id="sym-1497316"></a>

## FRollingHash::GetNumDataNeeded

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 59 · function

```
const uint32 FRollingHash::GetNumDataNeeded() const
```

AST · строки 59–62

```
61 Возвращает WindowSize - NumBytesConsumed
```

<a id="sym-1497317"></a>

## FRollingHash::ConsumeBytes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 64 · function

```
void FRollingHash::ConsumeBytes(const uint8 * NewBytes,const uint32 & NumBytes)
```

AST · строки 64–70

```
66 Цикл — for (uint32 i = 0; i < NumBytes; ++i)
68   Вызывает ConsumeByte(NewBytes[i])
```

<a id="sym-1497318"></a>

## FRollingHash::RollForward

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 72 · function

```
void FRollingHash::RollForward(const uint8 & NewByte)
```

AST · строки 72–85

```
75 Вызывает check(NumBytesConsumed == WindowSize)
76 Объявляет — uint8 OldByte = 0;
77 Вызывает WindowData.Dequeue(OldByte)
78 Вызывает WindowData.Enqueue(NewByte)
80 Объявляет — uint64 OldTerm = FRollingHashConst::HashTable[OldByte];
81 Вызывает ROTLEFT_64B(OldTerm, WindowSize)
82 Вызывает ROTLEFT_64B(HashState, 1)
83 Обновляет HashState операцией ^= с OldTerm
84 Обновляет HashState операцией ^= с FRollingHashConst::HashTable[NewByte]
```

<a id="sym-1497319"></a>

## FRollingHash::GetHashForDataSet

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 87 · function

```
uint64 FRollingHash::GetHashForDataSet(const uint8 * DataSet,uint32 WindowSize)
```

AST · строки 87–96

```
89 Объявляет — uint64 HashState = 0;
90 Цикл — for (uint32 i = 0; i < WindowSize; ++i)
92   Вызывает ROTLEFT_64B(HashState, 1)
93   Обновляет HashState операцией ^= с FRollingHashConst::HashTable[DataSet[i]]
95 Возвращает HashState
```

<a id="sym-1497320"></a>

## FRollingHash::FRollingHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 98 · function

```
FRollingHash::FRollingHash(uint32 InWindowSize)
```

AST · строки 98–102

```
99 Инициализирует — : WindowSize(InWindowSize) , WindowData(WindowSize)
101 Пустое тело функции.
```

<a id="sym-1497321"></a>

## FRollingHash::FRollingHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 104 · function

```
FRollingHash::FRollingHash()
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1497322"></a>

## FRollingHash::ConsumeByte

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.cpp, строка 108 · function

```
void FRollingHash::ConsumeByte(const uint8 & NewByte)
```

AST · строки 108–119

```
111 Вызывает check(NumBytesConsumed < WindowSize)
112 Операция — ++NumBytesConsumed
115 Вызывает WindowData.Enqueue(NewByte)
117 Вызывает ROTLEFT_64B(HashState, 1)
118 Обновляет HashState операцией ^= с FRollingHashConst::HashTable[NewByte]
```

<a id="sym-1497323"></a>

## FRollingHashConst::Init

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 30 · prototype

```
void FRollingHashConst::Init()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497311)

Комментарий исходника

```
Builds the hash table for use when hashing. Must be called before using FRollingHash.
```

<a id="sym-1497324"></a>

## FRollingHash::FRollingHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 45 · prototype

```
FRollingHash::FRollingHash(uint32 WindowSize)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497320)

Комментарий исходника

```
Constructor
```

<a id="sym-1497325"></a>

## FRollingHash::ConsumeByte

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 51 · prototype

```
void FRollingHash::ConsumeByte(const uint8 & NewByte)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497322)

Комментарий исходника

```
Pass this function the initial data set to start the Rolling Hash with.
@param NewByte		The byte to add to the hash state
```

<a id="sym-1497326"></a>

## FRollingHash::ConsumeBytes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 58 · prototype

```
void FRollingHash::ConsumeBytes(const uint8 * NewBytes,const uint32 & NumBytes)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497317)

Комментарий исходника

```
Helper to consume from a byte array
@param NewBytes		The byte array
@param NumBytes		The number of bytes to consume
```

<a id="sym-1497327"></a>

## FRollingHash::RollForward

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 64 · prototype

```
void FRollingHash::RollForward(const uint8 & NewByte)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497318)

Комментарий исходника

```
Rolls the window by one byte forwards.
@param NewByte		The byte that will be added to the front of the window
```

<a id="sym-1497328"></a>

## FRollingHash::Clear

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 69 · prototype

```
void FRollingHash::Clear()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497312)

Комментарий исходника

```
Clears all data ready for a new entire data set
```

<a id="sym-1497329"></a>

## FRollingHash::GetWindowHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 75 · prototype

```
const uint64 FRollingHash::GetWindowHash() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497313)

Комментарий исходника

```
Get the HashState for the current window
@return		The hash state
```

<a id="sym-1497330"></a>

## FRollingHash::GetWindowData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 81 · prototype

```
const HashRingBuffer & FRollingHash::GetWindowData() const
```

Комментарий исходника

```
Get the Ring Buffer for the current window
@return		The ring buffer
```

<a id="sym-1497331"></a>

## FRollingHash::GetNumDataNeeded

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 87 · prototype

```
const uint32 FRollingHash::GetNumDataNeeded() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497316)

Комментарий исходника

```
Get how many DataValueType values we still need to consume until our window is full 
@return		The number of DataValueType we still need
```

<a id="sym-1497332"></a>

## FRollingHash::GetWindowSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 92 · prototype

```
const uint32 FRollingHash::GetWindowSize() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497315)

Комментарий исходника

```
@return the size of our window
```

<a id="sym-1497333"></a>

## FRollingHash::GetHashForDataSet

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 100 · prototype

```
uint64 FRollingHash::GetHashForDataSet(const uint8 * DataSet,uint32 WindowSize)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497319)

Комментарий исходника

```
Static function to simply return the hash for a given data range.
@param DataSet     The buffer to the data.
@param WindowSize  The buffer of length.
@return The hash state for the provided data
```

<a id="sym-1497334"></a>

## FRollingHash::FRollingHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 103 · prototype

```
FRollingHash::FRollingHash()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497321)

<a id="sym-1497335"></a>

## CheckRollingHashAlgorithm

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchHash.h, строка 117 · function

```
bool CheckRollingHashAlgorithm()
```

AST · строки 117–155

```
119 Объявляет — bool bCheckOk = true;
121 Объявляет — FString IndivWords[6];
122 Записывает в IndivWords[0] значение "123456"
122 Записывает в IndivWords[1] значение "7890-="
122 Записывает в IndivWords[2] значение "qwerty"
122 Записывает в IndivWords[3] значение "uiop[]"
122 Записывает в IndivWords[4] значение "asdfgh"
122 Записывает в IndivWords[5] значение "jkl;'#"
123 Объявляет — FString DataToRollOver = FString::Printf( TEXT( "%s%s%s%s%s%s" ), *IndivWords[0], *IndivWords[1], *IndivWords[2], *IndivWords[3], *IndivWords[4], *IndivWords[5] );
124 Объявляет — uint64 IndivHashes[6];
125 Цикл — for (uint32 idx = 0; idx < 6; ++idx )
127   Объявляет — uint8 Converted[6];
128   Цикл — for (uint32 iChar = 0; iChar < 6; ++iChar )
129     Записывает в Converted[iChar] значение IndivWords[idx][iChar]
130   Записывает в IndivHashes[idx] значение FRollingHash::GetHashForDataSet( Converted, 6 )
133 Объявляет — FRollingHash RollingHash(6);
134 Объявляет — uint32 StrIdx = 0;
135 Цикл — for (uint32 k=0; k<6; ++k)
136   Вызывает RollingHash.ConsumeByte( DataToRollOver[ StrIdx++ ] )
137 Записывает в bCheckOk значение bCheckOk && IndivHashes[0] == RollingHash.GetWindowHash()
138 Цикл — for (uint32 k=0; k<6; ++k)
139   Вызывает RollingHash.RollForward( DataToRollOver[ StrIdx++ ] )
140 Записывает в bCheckOk значение bCheckOk && IndivHashes[1] == RollingHash.GetWindowHash()
141 Цикл — for (uint32 k=0; k<6; ++k)
142   Вызывает RollingHash.RollForward( DataToRollOver[ StrIdx++ ] )
143 Записывает в bCheckOk значение bCheckOk && IndivHashes[2] == RollingHash.GetWindowHash()
144 Цикл — for (uint32 k=0; k<6; ++k)
145   Вызывает RollingHash.RollForward( DataToRollOver[ StrIdx++ ] )
146 Записывает в bCheckOk значение bCheckOk && IndivHashes[3] == RollingHash.GetWindowHash()
147 Цикл — for (uint32 k=0; k<6; ++k)
148   Вызывает RollingHash.RollForward( DataToRollOver[ StrIdx++ ] )
149 Записывает в bCheckOk значение bCheckOk && IndivHashes[4] == RollingHash.GetWindowHash()
150 Цикл — for (uint32 k=0; k<6; ++k)
151   Вызывает RollingHash.RollForward( DataToRollOver[ StrIdx++ ] )
152 Записывает в bCheckOk значение bCheckOk && IndivHashes[5] == RollingHash.GetWindowHash()
154 Возвращает bCheckOk
```

<a id="sym-1497336"></a>

## BuildPatchServices::CalculateRequiredDiskSpace

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstall.cpp, строка 7 · function

```
uint64 BuildPatchServices::CalculateRequiredDiskSpace(const IBuildManifestPtr & CurrentManifest,const IBuildManifestRef & BuildManifest,const BuildPatchServices::EInstallMode & InstallMode,const TSet<FString> & InstallTags)
```

AST · строки 7–10

```
9 Возвращает FileConstructorHelpers::CalculateRequiredDiskSpace(StaticCastSharedPtr<FBuildPatchAppManifest>(CurrentManifest), StaticCastSharedRef<FBuildPatchAppManifest>(BuildManifest), InstallMode, InstallTags)
```

<a id="sym-1497337"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 70 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBPSInstallerConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497338"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 71 · prototype

```
DEFINE_LOG_CATEGORY(LogBPSInstallerConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497339"></a>

## ConfigHelpers::LoadNumFileMoveRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 77 · function

```
int32 ConfigHelpers::LoadNumFileMoveRetries()
```

AST · строки 77–82

```
79 Объявляет — int32 MoveRetries = 5;
80 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("NumFileMoveRetries"), MoveRetries, GEngineIni)
81 Возвращает FMath::Clamp<int32>(MoveRetries, 1, 50)
```

<a id="sym-1497340"></a>

## ConfigHelpers::LoadNumInstallerRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 84 · function

```
int32 ConfigHelpers::LoadNumInstallerRetries()
```

AST · строки 84–89

```
86 Объявляет — int32 InstallerRetries = 5;
87 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("NumInstallerRetries"), InstallerRetries, GEngineIni)
88 Возвращает FMath::Clamp<int32>(InstallerRetries, 1, 50)
```

<a id="sym-1497341"></a>

## ConfigHelpers::LoadDownloadSpeedAverageTime

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 91 · function

```
float ConfigHelpers::LoadDownloadSpeedAverageTime()
```

AST · строки 91–96

```
93 Объявляет — float AverageTime = 10.0;
94 Вызывает GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("DownloadSpeedAverageTime"), AverageTime, GEngineIni)
95 Возвращает FMath::Clamp<float>(AverageTime, 1.0f, 30.0f)
```

<a id="sym-1497342"></a>

## ConfigHelpers::LoadDownloadSpeedAverageTime_Throttled

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 98 · function

```
float ConfigHelpers::LoadDownloadSpeedAverageTime_Throttled()
```

AST · строки 98–103

```
100 Объявляет — float AverageTime = 10.0;
101 Вызывает GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("DownloadSpeedAverageTime_Throttled"), AverageTime, GEngineIni)
102 Возвращает FMath::Clamp<float>(AverageTime, 1.0f, 30.0f)
```

<a id="sym-1497343"></a>

## ConfigHelpers::LoadPreloadMaxChunkDbSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 105 · function

```
uint64 ConfigHelpers::LoadPreloadMaxChunkDbSize()
```

AST · строки 105–110

```
107 Объявляет — int32 PreloadMaxChunkDbSizeMB = 3000;
108 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("PreloadMaxChunkDbSizeMB"), PreloadMaxChunkDbSizeMB, GEngineIni)
109 Возвращает uint64(FMath::Clamp<int32>(PreloadMaxChunkDbSizeMB, 1, TNumericLimits<int32>::Max())) * 1000 * 1000
```

<a id="sym-1497344"></a>

## ConfigHelpers::DownloadSpeedAverageTime

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 112 · function

```
float ConfigHelpers::DownloadSpeedAverageTime(bool bIsThrottlingDownload)
```

AST · строки 112–117

```
114 Объявляет — static float AverageTime = LoadDownloadSpeedAverageTime();
115 Объявляет — static float AverageTimeThrottled = LoadDownloadSpeedAverageTime_Throttled();
116 Возвращает bIsThrottlingDownload ? AverageTimeThrottled : AverageTime
```

<a id="sym-1497345"></a>

## ConfigHelpers::NumFileMoveRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 119 · function

```
int32 ConfigHelpers::NumFileMoveRetries()
```

AST · строки 119–123

```
121 Объявляет — static int32 MoveRetries = LoadNumFileMoveRetries();
122 Возвращает MoveRetries
```

<a id="sym-1497346"></a>

## ConfigHelpers::NumInstallerRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 125 · function

```
int32 ConfigHelpers::NumInstallerRetries()
```

AST · строки 125–129

```
127 Объявляет — static int32 InstallerRetries = LoadNumInstallerRetries();
128 Возвращает InstallerRetries
```

<a id="sym-1497347"></a>

## ConfigHelpers::BuildOptimisedDeltaConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 131 · function

```
FOptimisedDeltaConfiguration ConfigHelpers::BuildOptimisedDeltaConfig(const FBuildInstallerConfiguration & Config,const FBuildPatchInstallerAction & InstallerAction,const int32_t RetriesNumber)
```

AST · строки 131–142

```
133 Вызывает check(InstallerAction.IsUpdate())
135 Объявляет — FOptimisedDeltaConfiguration OptimisedDeltaConfiguration(InstallerAction.GetSharedInstallOrCurrentManifest());
136 Записывает в OptimisedDeltaConfiguration.SourceManifest значение InstallerAction.TryGetSharedCurrentManifest()
137 Записывает в OptimisedDeltaConfiguration.DeltaPolicy значение Config.DeltaPolicy
138 Записывает в OptimisedDeltaConfiguration.InstallMode значение Config.InstallMode
139 Записывает в OptimisedDeltaConfiguration.RetriesNumber значение RetriesNumber
140 Записывает в OptimisedDeltaConfiguration.DeltaFilenameTrailer значение Config.DeltaFilenameTrailer
141 Возвращает OptimisedDeltaConfiguration
```

<a id="sym-1497348"></a>

## ConfigHelpers::EnumeratePreloadChunkDbs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 144 · function

```
TArray<FString> ConfigHelpers::EnumeratePreloadChunkDbs(const TCHAR * SearchPath)
```

AST · строки 144–149

```
146 Объявляет — TArray<FString> ChunkDbResults;
147 Вызывает IFileManager::Get().FindFiles(ChunkDbResults, SearchPath, TEXT("chunkdb"))
148 Возвращает ChunkDbResults
```

<a id="sym-1497349"></a>

## InstallerHelpers::LogBuildStatInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 156 · function

```
void InstallerHelpers::LogBuildStatInfo(const FBuildInstallStats & BuildStats,const FGuid & InstallerId)
```

AST · строки 156–228

```
158 Объявляет — using namespace BuildPatchServices;
159 Объявляет — static FCriticalSection DoNotInterleaveLogs;
160 Объявляет — FScopeLock ScopeLock(&DoNotInterleaveLogs);
161 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: InstallerId: %ls", *InstallerId.ToString())
162 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumFilesInBuild: %u", BuildStats.NumFilesInBuild)
163 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumFilesOutdated: %u", BuildStats.NumFilesOutdated)
164 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumFilesToRemove: %u", BuildStats.NumFilesToRemove)
165 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumChunksRequired: %u", BuildStats.NumChunksRequired)
166 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ChunksQueuedForDownload: %u", BuildStats.ChunksQueuedForDownload)
167 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ChunksLocallyAvailable: %u", BuildStats.ChunksLocallyAvailable)
168 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ChunksInChunkDbs: %u", BuildStats.ChunksInChunkDbs)
169 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumChunksDownloaded: %u", BuildStats.NumChunksDownloaded)
170 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumChunksRecycled: %u", BuildStats.NumChunksRecycled)
171 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumChunksReadFromChunkDbs: %u", BuildStats.NumChunksReadFromChunkDbs)
172 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumFailedDownloads: %u", BuildStats.NumFailedDownloads)
173 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumBadDownloads: %u", BuildStats.NumBadDownloads)
174 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumAbortedDownloads: %u", BuildStats.NumAbortedDownloads)
175 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumRecycleFailures: %u", BuildStats.NumRecycleFailures)
176 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumDriveStoreLostChunks: %u", BuildStats.NumDriveStoreLostChunks)
177 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumDriveStoreChunkLoads: %u", BuildStats.NumDriveStoreChunkLoads)
178 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumDriveStoreLoadFailures: %u", BuildStats.NumDriveStoreLoadFailures)
179 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumChunkDbChunksFailed: %u", BuildStats.NumChunkDbChunksFailed)
180 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: TotalDownloadedData: %llu", BuildStats.TotalDownloadedData)
181 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ActiveRequestCountPeak : %u", BuildStats.ActiveRequestCountPeak)
182 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: AverageDownloadSpeed: %ls bytes (%ls, %ls) /sec", *FText::AsNumber(BuildStats.AverageDownloadSpeed).ToString(), *FText::AsMemory(BuildStats.AverageDownloadSpeed, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildStats.AverageDownloadSpeed, EMemoryUnitStandard::IEC).ToString())
183 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: PeakDownloadSpeed: %ls bytes (%ls, %ls) /sec", *FText::AsNumber(BuildStats.PeakDownloadSpeed).ToString(), *FText::AsMemory(BuildStats.PeakDownloadSpeed, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildStats.PeakDownloadSpeed, EMemoryUnitStandard::IEC).ToString())
184 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: TotalReadData: %ls", *FText::AsNumber(BuildStats.TotalReadData).ToString())
185 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: AverageDiskReadSpeed: %ls bytes (%ls, %ls) /sec", *FText::AsNumber(BuildStats.AverageDiskReadSpeed).ToString(), *FText::AsMemory(BuildStats.AverageDiskReadSpeed, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildStats.AverageDiskReadSpeed, EMemoryUnitStandard::IEC).ToString())
186 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: PeakDiskReadSpeed: %ls bytes (%ls, %ls) /sec", *FText::AsNumber(BuildStats.PeakDiskReadSpeed).ToString(), *FText::AsMemory(BuildStats.PeakDiskReadSpeed, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildStats.PeakDiskReadSpeed, EMemoryUnitStandard::IEC).ToString())
187 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: TotalWrittenData: %ls", *FText::AsNumber(BuildStats.TotalWrittenData).ToString())
188 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: AverageDiskWriteSpeed: %ls bytes (%ls, %ls) /sec", *FText::AsNumber(BuildStats.AverageDiskWriteSpeed).ToString(), *FText::AsMemory(BuildStats.AverageDiskWriteSpeed, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildStats.AverageDiskWriteSpeed, EMemoryUnitStandard::IEC).ToString())
189 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: PeakDiskWriteSpeed: %ls bytes (%ls, %ls) /sec", *FText::AsNumber(BuildStats.PeakDiskWriteSpeed).ToString(), *FText::AsMemory(BuildStats.PeakDiskWriteSpeed, EMemoryUnitStandard::SI).ToString(), *FText::AsMemory(BuildStats.PeakDiskWriteSpeed, EMemoryUnitStandard::IEC).ToString())
190 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumFilesConstructed: %u", BuildStats.NumFilesConstructed)
191 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: InitializeTime: %ls", *FPlatformTime::PrettyTime(BuildStats.InitializeTime))
192 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: TheoreticalDownloadTime: %ls", *FPlatformTime::PrettyTime(BuildStats.TheoreticalDownloadTime))
193 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ConstructTime: %ls", *FPlatformTime::PrettyTime(BuildStats.ConstructTime))
194 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: TotalDecryptTime: %ls", *FPlatformTime::PrettyTime(BuildStats.TotalDecryptTime))
195 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: UninstallActionTime: %ls", *FPlatformTime::PrettyTime(BuildStats.UninstallActionTime))
196 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: MoveFromStageTime: %ls", *FPlatformTime::PrettyTime(BuildStats.MoveFromStageTime))
197 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: FileAttributesTime: %ls", *FPlatformTime::PrettyTime(BuildStats.FileAttributesTime))
198 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: VerifyTime: %ls", *FPlatformTime::PrettyTime(BuildStats.VerifyTime))
199 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: CleanUpTime: %ls", *FPlatformTime::PrettyTime(BuildStats.CleanUpTime))
200 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: PrereqTime: %ls", *FPlatformTime::PrettyTime(BuildStats.PrereqTime))
201 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ProcessPausedTime: %ls", *FPlatformTime::PrettyTime(BuildStats.ProcessPausedTime))
202 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ProcessActiveTime: %ls", *FPlatformTime::PrettyTime(BuildStats.ProcessActiveTime))
203 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ProcessExecuteTime: %ls", *FPlatformTime::PrettyTime(BuildStats.ProcessExecuteTime))
204 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ProcessSuccess: %ls", BuildStats.ProcessSuccess ? TEXT("TRUE") : TEXT("FALSE"))
205 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ErrorCode: %ls", *BuildStats.ErrorCode)
206 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: FailureReasonText: %ls", *BuildStats.FailureReasonText.BuildSourceString())
207 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: FailureType: %ls", LexToString(BuildStats.FailureType))
208 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: NumInstallRetries: %u", BuildStats.NumInstallRetries)
209 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: MaxDiskSpaceNeededWhenDeletingChunkDbsIfRequested: %ls", *FText::AsNumber(BuildStats.MaxDiskSpaceNeededWhenDeletingChunkDbsIfRequested).ToString())
210 Вызывает check(BuildStats.NumInstallRetries == BuildStats.RetryFailureTypes.Num() && BuildStats.NumInstallRetries == BuildStats.RetryErrorCodes.Num())
211 Цикл — for (uint32 RetryIdx = 0; RetryIdx < BuildStats.NumInstallRetries; ++RetryIdx)
213   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: RetryFailureType %u: %ls", RetryIdx, LexToString(BuildStats.RetryFailureTypes[RetryIdx]))
214   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: RetryErrorCodes %u: %ls", RetryIdx, *BuildStats.RetryErrorCodes[RetryIdx])
216 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: FinalProgressValue: %f", BuildStats.FinalProgress)
217 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: OverallRequestSuccessRate: %f", BuildStats.OverallRequestSuccessRate)
218 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ExcellentDownloadHealthTime: %ls", *FPlatformTime::PrettyTime(BuildStats.ExcellentDownloadHealthTime))
219 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: GoodDownloadHealthTime: %ls", *FPlatformTime::PrettyTime(BuildStats.GoodDownloadHealthTime))
220 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: OkDownloadHealthTime: %ls", *FPlatformTime::PrettyTime(BuildStats.OkDownloadHealthTime))
221 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: PoorDownloadHealthTime: %ls", *FPlatformTime::PrettyTime(BuildStats.PoorDownloadHealthTime))
222 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: DisconnectedDownloadHealthTime: %ls", *FPlatformTime::PrettyTime(BuildStats.DisconnectedDownloadHealthTime))
223 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: DriveStorePeakBytes: %u", BuildStats.DriveStorePeakBytes)
224 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: MemoryStoreSizePeakBytes: %ls", *FText::AsNumber(BuildStats.MemoryStoreSizePeakBytes).ToString())
225 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: MemoryStoreSizeLimitBytes: %ls", *FText::AsNumber(BuildStats.MemoryStoreSizeLimitBytes).ToString())
226 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ProcessRequiredDiskSpace: %ls", *FText::AsNumber(BuildStats.ProcessRequiredDiskSpace).ToString())
227 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Stat: ProcessAvailableDiskSpace: %ls", *FText::AsNumber(BuildStats.ProcessAvailableDiskSpace).ToString())
```

<a id="sym-1497350"></a>

## InstallerHelpers::GetActionTypeLog

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 230 · function

```
const TCHAR * InstallerHelpers::GetActionTypeLog(const FInstallerAction & InstallerAction)
```

AST · строки 230–253

```
232 Если (InstallerAction.IsInstall())
234   Возвращает TEXT("Install")
236 Иначе
236   Если (InstallerAction.IsUpdate())
238     Возвращает TEXT("Update")
240   Иначе
240     Если (InstallerAction.IsRepair())
242       Возвращает TEXT("Repair")
244     Иначе
244       Если (InstallerAction.IsVerifyOnly())
246         Возвращает TEXT("VerifyOnly")
248       Иначе
248         Если (InstallerAction.IsUninstall())
250           Возвращает TEXT("Uninstall")
252 Возвращает TEXT("Invalid")
```

<a id="sym-1497351"></a>

## InstallerHelpers::GetManifestLog

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 255 · function

```
FString InstallerHelpers::GetManifestLog(const FBuildPatchAppManifestPtr & Manifest)
```

AST · строки 255–265

```
257 Если (Manifest.IsValid())
259   Возвращает FString::Printf(TEXT("%s %s (%s)"), *Manifest->GetAppName(), *Manifest->GetVersionString(), *Manifest->GetBuildId())
261 Иначе
263   Возвращает TEXT("NULL")
```

<a id="sym-1497352"></a>

## InstallerHelpers::LogBuildConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 267 · function

```
void InstallerHelpers::LogBuildConfiguration(const BuildPatchServices::FBuildInstallerConfiguration & InstallerConfiguration,const FGuid & InstallerId)
```

AST · строки 267–337

```
269 Если (!UE_LOG_ACTIVE(LogBPSInstallerConfig, Log))
270   Завершает вызов без значения
272 Объявляет — using namespace BuildPatchServices;
273 Объявляет — static FCriticalSection DoNotInterleaveLogs;
274 Объявляет — FScopeLock ScopeLock(&DoNotInterleaveLogs);
275 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: InstallerId: %ls", *InstallerId.ToString())
276 Перебор — for (const FInstallerAction& InstallerAction : InstallerConfiguration.InstallerActions)
278   Объявляет — FBuildPatchAppManifestPtr CurrentManifest = StaticCastSharedPtr<FBuildPatchAppManifest>(InstallerAction.TryGetCurrentManifest());
279   Объявляет — FBuildPatchAppManifestPtr InstallManifest = StaticCastSharedPtr<FBuildPatchAppManifest>(InstallerAction.TryGetInstallManifest());
280   Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: ActionType: %ls", GetActionTypeLog(InstallerAction))
281   Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: CurrentManifest: %ls", *GetManifestLog(CurrentManifest))
282   Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: InstallManifest: %ls", *GetManifestLog(InstallManifest))
283   Объявляет — TSet<FGuid> NecessarySecrets = InstallManifest.IsValid() ? InstallManifest->GetNecessaryEncryptionSecretIds() : TSet<FGuid>();
284   Перебор — for (const FGuid& NecessarySecret : NecessarySecrets)
286     Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: InstallManifest: NecessarySecret: %ls", *LexToString(NecessarySecret))
288   Перебор — for (const FString& Tag : InstallerAction.GetInstallTags())
290     Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: InstallTags: %ls", *Tag)
292   Объявляет — TSet<FString> ValidTags;
293   Вызывает InstallerAction.GetInstallOrCurrentManifest()->GetFileTagList(ValidTags)
294   Перебор — for (const FString& Tag : ValidTags)
296     Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: ValidTags: %ls", *Tag)
298   Если (!InstallerAction.GetInstallSubdirectory().IsEmpty())
300     Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Config: InstallSubdirectory: %ls", *InstallerAction.GetInstallSubdirectory())
302   Если (!InstallerAction.GetCloudSubdirectory().IsEmpty())
304     Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Config: CloudSubdirectory: %ls", *InstallerAction.GetCloudSubdirectory())
308 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: InstallDirectory: %ls", *InstallerConfiguration.InstallDirectory)
309 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: StagingDirectory: %ls", *InstallerConfiguration.StagingDirectory)
310 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: BackupDirectory: %ls", *InstallerConfiguration.BackupDirectory)
312 Перебор — for (const FString& DatabaseFile : InstallerConfiguration.ChunkDatabaseFiles)
314   Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: ChunkDatabaseFile: %ls", *DatabaseFile)
317 Перебор — for (const FString& CloudDirectory : InstallerConfiguration.CloudDirectories)
319   Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: CloudDirectories: %ls", *CloudDirectory)
322 Перебор — for (const TPair<FGuid, TArray<uint8>>& EncryptionSecret : InstallerConfiguration.EncryptionSecrets)
324   Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: AvailableSecretId: %ls", *EncryptionSecret.Key.ToString())
327 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: InstallMode: %ls", LexToString(InstallerConfiguration.InstallMode))
328 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: VerifyMode: %ls", LexToString(InstallerConfiguration.VerifyMode))
329 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: DeltaPolicy: %ls", LexToString(InstallerConfiguration.DeltaPolicy))
330 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: bRunRequiredPrereqs: %ls", *LexToString(InstallerConfiguration.bRunRequiredPrereqs))
331 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: bAllowConcurrentExecution: %ls", *LexToString(InstallerConfiguration.bAllowConcurrentExecution))
332 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: DownloadRateLimitBps: %llu", InstallerConfiguration.DownloadRateLimitBps)
333 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: bRejectSymlinks: %ls", *LexToString(InstallerConfiguration.bRejectSymlinks))
334 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: bConstructFilesInMemory: %ls", *LexToString(InstallerConfiguration.bConstructFilesInMemory))
335 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: bInstallToMemory: %ls", *LexToString(InstallerConfiguration.bInstallToMemory))
336 Вызывает UE_LOGF(LogBPSInstallerConfig, Log, "Build Config: bSkipInitialDiskSizeCheck: %ls", *LexToString(InstallerConfiguration.bSkipInitialDiskSizeCheck))
```

<a id="sym-1497353"></a>

## InstallerHelpers::GetMultipleReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 339 · function

```
TSet<FGuid> InstallerHelpers::GetMultipleReferencedChunks(IBuildManifestSet * ManifestSet)
```

AST · строки 339–365

```
341 Объявляет — using namespace BuildPatchServices;
342 Объявляет — TSet<FGuid> MultipleReferencedChunks;
343 Объявляет — TSet<FGuid> AllReferencedChunks;
344 Объявляет — TSet<FString> ExpectedFiles;
345 Вызывает ManifestSet->GetExpectedFiles(ExpectedFiles)
346 Перебор — for (const FString& File : ExpectedFiles)
348   Объявляет — const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(File);
349   Если (NewFileManifest != nullptr)
351     Перебор — for (const FChunkPart& ChunkPart : NewFileManifest->ChunkParts)
353       Если (AllReferencedChunks.Contains(ChunkPart.Guid))
355         Вызывает MultipleReferencedChunks.Add(ChunkPart.Guid)
357       Иначе
359         Вызывает AllReferencedChunks.Add(ChunkPart.Guid)
364 Возвращает MultipleReferencedChunks
```

<a id="sym-1497354"></a>

## InstallerHelpers::GetVerifyErrorCode

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 367 · function

```
const TCHAR * InstallerHelpers::GetVerifyErrorCode(const BuildPatchServices::EVerifyResult & VerifyResult)
```

AST · строки 367–379

```
369 Объявляет — using namespace BuildPatchServices;
370 Выбор ветви — switch (VerifyResult)
372   Ветка EVerifyResult::FileMissing
372     Возвращает VerifyErrorCodes::FileMissing
373   Ветка EVerifyResult::OpenFileFailed
373     Возвращает VerifyErrorCodes::OpenFileFailed
374   Ветка EVerifyResult::HashCheckFailed
374     Возвращает VerifyErrorCodes::HashCheckFailed
375   Ветка EVerifyResult::FileSizeFailed
375     Возвращает VerifyErrorCodes::FileSizeFailed
378 Возвращает VerifyErrorCodes::UnknownFail
```

<a id="sym-1497355"></a>

## InstallerHelpers::LogAdditionalVerifyErrors

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 381 · function

```
void InstallerHelpers::LogAdditionalVerifyErrors(BuildPatchServices::EVerifyError Error,int32 Count)
```

AST · строки 381–391

```
383 Объявляет — using namespace BuildPatchServices;
384 Объявляет — EVerifyResult VerifyResult;
385 Если (TryConvertToVerifyResult(Error, VerifyResult))
387   Объявляет — FString Prefix = InstallErrorPrefixes::ErrorTypeStrings[static_cast<int32>(EBuildPatchInstallError::BuildVerifyFail)];
388   Объявляет — FString Suffix = InstallerHelpers::GetVerifyErrorCode(VerifyResult);
389   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build verification error encountered: %ls: %d", *(Prefix + Suffix), Count)
```

<a id="sym-1497356"></a>

## InstallerHelpers::BuildOptimisedDeltaDependencies

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 393 · function

```
FOptimisedDeltaDependencies InstallerHelpers::BuildOptimisedDeltaDependencies(const TUniquePtr<IDownloadService> & DownloadService,TSharedRef<IUriProvider,ESPMode::ThreadSafe> UriProvider)
```

AST · строки 393–398

```
395 Объявляет — FOptimisedDeltaDependencies OptimisedDeltaDependencies(MoveTemp(UriProvider));
396 Записывает в OptimisedDeltaDependencies.DownloadService значение DownloadService.Get()
397 Возвращает OptimisedDeltaDependencies
```

<a id="sym-1497357"></a>

## BuildPatchServices::FScopedControllables::FScopedControllables

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 406 · function

```
BuildPatchServices::FScopedControllables::FScopedControllables(FCriticalSection * InSyncObject,TArray<IControllable * > & InRegistrationArray,bool & bInIsPaused,bool & bInShouldAbort)
```

AST · строки 406–412

```
407 Инициализирует — : SyncObject(InSyncObject) , RegistrationArray(InRegistrationArray) , bIsPaused(bInIsPaused) , bShouldAbort(bInShouldAbort)
411 Пустое тело функции.
```

<a id="sym-1497358"></a>

## BuildPatchServices::FScopedControllables::~FScopedControllables

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 414 · function

```
BuildPatchServices::FScopedControllables::~FScopedControllables()
```

AST · строки 414–421

```
416 Объявляет — FScopeLock ScopeLock(SyncObject);
417 Перебор — for (IControllable* Controllable : RegisteredArray)
419   Вызывает RegistrationArray.Remove(Controllable)
```

<a id="sym-1497359"></a>

## BuildPatchServices::FScopedControllables::Register

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 423 · function

```
void BuildPatchServices::FScopedControllables::Register(IControllable * Controllable)
```

AST · строки 423–436

```
425 Объявляет — FScopeLock ScopeLock(SyncObject);
426 Вызывает RegistrationArray.Add(Controllable)
427 Вызывает RegisteredArray.Add(Controllable)
428 Если (bShouldAbort)
430   Вызывает Controllable->Abort()
432 Иначе
434   Вызывает Controllable->SetPaused(bIsPaused)
```

<a id="sym-1497360"></a>

## BuildPatchServices::FBuildPatchDownloadRecord::FBuildPatchDownloadRecord

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 452 · function

```
BuildPatchServices::FBuildPatchDownloadRecord::FBuildPatchDownloadRecord()
```

AST · строки 452–456

```
453 Инициализирует — : StartTime(0) , EndTime(0) , DownloadSize(0)
456 Пустое тело функции.
```

<a id="sym-1497361"></a>

## BuildPatchServices::operator <

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 458 · function

```
bool BuildPatchServices::operator <(const FBuildPatchDownloadRecord & Lhs,const FBuildPatchDownloadRecord & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.StartTime и правого операнда Rhs.StartTime.

AST · строки 458–461

```
460 Возвращает Lhs.StartTime < Rhs.StartTime
```

<a id="sym-1497362"></a>

## BuildPatchServices::DetermineInstallMaxDiskSizeIfDeletingChunkDbs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 464 · prototype

```
uint64 BuildPatchServices::DetermineInstallMaxDiskSizeIfDeletingChunkDbs(const TArray<FString> & ChunkDbFiles,IBuildManifestSet * ManifestSet,IFileSystem * FileSystem,const FString & InstallDirectory,const TArray<FString> & CorruptFiles,EInstallMode InstallMode)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497406)

<a id="sym-1497363"></a>

## BuildPatchServices::FormatNumber

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 466 · function

```
FString BuildPatchServices::FormatNumber(uint64 Value)
```

AST · строки 466–466

```
466 Возвращает FText::AsNumber(Value).ToString()
```

<a id="sym-1497364"></a>

## BuildPatchServices::ConstructionHelpers::ProcessOverrides

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 470 · function

```
FBuildInstallerConfiguration && BuildPatchServices::ConstructionHelpers::ProcessOverrides(FBuildInstallerConfiguration && Configuration)
```

Границы Ctags · строки 470–501

```
473 Вызывает FPaths::NormalizeDirectoryName(Configuration.InstallDirectory)
474 Вызывает FPaths::CollapseRelativeDirectories(Configuration.InstallDirectory)
475 Вызывает FPaths::NormalizeDirectoryName(Configuration.StagingDirectory)
476 Вызывает FPaths::CollapseRelativeDirectories(Configuration.StagingDirectory)
477 Вызывает FPaths::NormalizeDirectoryName(Configuration.BackupDirectory)
478 Вызывает FPaths::CollapseRelativeDirectories(Configuration.BackupDirectory)
481 Объявляет — IFileManager& FileManager = IFileManager::Get();
482 Объявляет — const FString LegacyDataStagingDir(Configuration.StagingDirectory / TEXT("PatchData"));
483 Объявляет — const FString LegacyInstallStagingDir(Configuration.StagingDirectory / TEXT("Install"));
484 Объявляет — const FString LegacyMetaStagingDir(Configuration.StagingDirectory / TEXT("Meta"));
485 Записывает в Configuration.bStageWithRawFilenames значение Configuration.bStageWithRawFilenames || FileManager.DirectoryExists(*LegacyDataStagingDir) || FileManager.DirectoryExists(*LegacyInstallStagingDir) || FileManager.DirectoryExists(*LegacyMetaStagingDir)
491 Если (!Configuration.SharedContext)
493   Записывает в Configuration.SharedContext значение FBuildInstallerSharedContextFactory::Create(TEXT("BuildPatchInstaller"))
494   Объявляет — const bool bUseChunkDBs = !Configuration.ChunkDatabaseFiles.IsEmpty();
495   Объявляет — const bool bHasCurrentManifest = Algo::AnyOf(Configuration.InstallerActions, [](const FBuildPatchInstallerAction& Elem) { return Elem.TryGetCurrentManifest() != nullptr; });
496   Объявляет — const uint32 NumExpectedThreads = Configuration.SharedContext->NumThreadsPerInstaller(bUseChunkDBs, bHasCurrentManifest);
497   Вызывает Configuration.SharedContext->PreallocateThreads(NumExpectedThreads)
500 Возвращает MoveTemp(Configuration)
```

<a id="sym-1497365"></a>

## BuildPatchServices::ConstructionHelpers::ProcessOverrides::__anon7eb8a4080102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 495 · function

```
BuildPatchServices::ConstructionHelpers::ProcessOverrides::__anon7eb8a4080102(const FBuildPatchInstallerAction& Elem)
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — []
495 Возвращает Elem.TryGetCurrentManifest() != nullptr
```

<a id="sym-1497366"></a>

## BuildPatchServices::ConstructionHelpers::GetDataStagingDir

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 503 · function

```
FString BuildPatchServices::ConstructionHelpers::GetDataStagingDir(const FBuildInstallerConfiguration & Configuration)
```

AST · строки 503–517

```
505 Объявляет — FString DataStagingDir;
506 Если (Configuration.bStageWithRawFilenames)
508   Записывает в DataStagingDir значение Configuration.StagingDirectory / TEXT("PatchData")
510 Иначе
512   Записывает в DataStagingDir значение Configuration.StagingDirectory / TEXT("c")
514 Вызывает FPaths::NormalizeDirectoryName(DataStagingDir)
515 Вызывает FPaths::CollapseRelativeDirectories(DataStagingDir)
516 Возвращает DataStagingDir
```

<a id="sym-1497367"></a>

## BuildPatchServices::ConstructionHelpers::GetInstallStagingDir

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 519 · function

```
FString BuildPatchServices::ConstructionHelpers::GetInstallStagingDir(const FBuildInstallerConfiguration & Configuration)
```

AST · строки 519–533

```
521 Объявляет — FString InstallStagingDir;
522 Если (Configuration.bStageWithRawFilenames)
524   Записывает в InstallStagingDir значение Configuration.StagingDirectory / TEXT("Install")
526 Иначе
528   Записывает в InstallStagingDir значение Configuration.StagingDirectory / TEXT("f")
530 Вызывает FPaths::NormalizeDirectoryName(InstallStagingDir)
531 Вызывает FPaths::CollapseRelativeDirectories(InstallStagingDir)
532 Возвращает InstallStagingDir
```

<a id="sym-1497368"></a>

## BuildPatchServices::ConstructionHelpers::GetMetaStagingDir

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 535 · function

```
FString BuildPatchServices::ConstructionHelpers::GetMetaStagingDir(const FBuildInstallerConfiguration & Configuration)
```

AST · строки 535–549

```
537 Объявляет — FString MetaStagingDir;
538 Если (Configuration.bStageWithRawFilenames)
540   Записывает в MetaStagingDir значение Configuration.StagingDirectory / TEXT("Meta")
542 Иначе
544   Записывает в MetaStagingDir значение Configuration.StagingDirectory / TEXT("m")
546 Вызывает FPaths::NormalizeDirectoryName(MetaStagingDir)
547 Вызывает FPaths::CollapseRelativeDirectories(MetaStagingDir)
548 Возвращает MetaStagingDir
```

<a id="sym-1497369"></a>

## BuildPatchServices::ConstructionHelpers::UpCastInstallerActions

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 551 · function

```
TArray<FBuildPatchInstallerAction> BuildPatchServices::ConstructionHelpers::UpCastInstallerActions(const TArray<FInstallerAction> & InInstallerActions)
```

AST · строки 551–559

```
553 Объявляет — TArray<FBuildPatchInstallerAction> InstallerActions;
554 Перебор — for (const FInstallerAction& InstallerAction : InInstallerActions)
556   Вызывает InstallerActions.Emplace(InstallerAction)
558 Возвращает InstallerActions
```

<a id="sym-1497370"></a>

## BuildPatchServices::ConstructionHelpers::AppendInstallationInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 561 · function

```
TMultiMap<FString,FBuildPatchAppManifestRef> && BuildPatchServices::ConstructionHelpers::AppendInstallationInfo(TMultiMap<FString,FBuildPatchAppManifestRef> && InstallationInfo,TArray<FBuildPatchInstallerAction> & InstallerActions,const FBuildInstallerConfiguration & Configuration)
```

Границы Ctags · строки 561–573

```
563 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
566   Объявляет — FBuildPatchAppManifestPtr CurrentManifest = InstallerAction.TryGetSharedCurrentManifest();
567   Если (CurrentManifest.IsValid())
569     Вызывает InstallationInfo.Add(Configuration.InstallDirectory / InstallerAction.GetInstallSubdirectory(), CurrentManifest.ToSharedRef())
572 Возвращает MoveTemp(InstallationInfo)
```

<a id="sym-1497371"></a>

## BuildPatchServices::ConstructionHelpers::ToManifestArray

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 575 · function

```
TArray<FBuildPatchAppManifestPtr> BuildPatchServices::ConstructionHelpers::ToManifestArray(const TArray<FBuildPatchInstallerAction> & InstallerActions)
```

AST · строки 575–584

```
577 Объявляет — TArray<FBuildPatchAppManifestPtr> ManifestAraray;
578 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
580   Вызывает ManifestAraray.AddUnique(InstallerAction.TryGetSharedCurrentManifest())
581   Вызывает ManifestAraray.AddUnique(InstallerAction.TryGetSharedInstallManifest())
583 Возвращает ManifestAraray
```

<a id="sym-1497372"></a>

## BuildPatchServices::FBuildPatchInstaller::FBuildPatchInstaller

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 589 · function

```
BuildPatchServices::FBuildPatchInstaller::FBuildPatchInstaller(FBuildInstallerConfiguration InConfiguration,TMultiMap<FString,FBuildPatchAppManifestRef> InInstallationInfo,const FString & InLocalMachineConfigFile,TSharedPtr<IAnalyticsProvider> InAnalytics,FBuildPatchInstallerDelegate InStartDelegate,FBuildPatchInstallerDelegate InCompleteDelegate)
```

AST · строки 589–643

```
590 Инициализирует — : Configuration(ConstructionHelpers::ProcessOverrides(MoveTemp(InConfiguration))) , SessionId(FGuid::NewGuid()) , StartDelegate(InStartDelegate) , CompleteDelegate(InCompleteDelegate) , InstallerActions(ConstructionHelpers::UpCastInstallerActions(Configuration.InstallerActions)) , DataStagingDir(ConstructionHelpers::GetDataStagingDir(Configuration)) , InstallStagingDir(ConstructionHelpers::GetInstallStagingDir(Configuration)) , MetaStagingDir(ConstructionHelpers::GetMetaStagingDir(Configuration)) , PreviousMoveMarker(Configuration.InstallDirectory / TEXT("$movedMarker")) , HddSpaceReservationFile(DataStagingDir / TEXT("reserve")) , InstallationInfo(ConstructionHelpers::AppendInstallationInfo(MoveTemp(InInstallationInfo), InstallerActions, Configuration)) , ThreadLock() , Thread(nullptr) , bSuccess(false) , bIsRunning(false) , bIsInited(false) , bFirstInstallIteration(true) , PreviousTotalDownloadRequired(0) , bAreResultsEncrypted(false) , BuildStats() , BuildProgress() , bIsPaused(false) , bShouldAbort(false) , FilesInstalled() , TaggedFiles() , FilesToConstruct() , LocalMachineConfigFile(InLocalMachineConfigFile) , HttpManager(FHttpManagerFactory::Create()) , FileSystem(FFileSystemFactory::Create()) , Crypto(FCryptoFactory::Create()) , Platform(FPlatformFactory::Create()) , InstallerError(FInstallerErrorFactory::Create()) , Analytics(MoveTemp(InAnalytics)) , InstallerAnalytics(FInstallerAnalyticsFactory::Create(Analytics.Get())) , InstallActionStatistics(FInstallActionStatisticsFactory::Create(InstallerActions)) , FileOperationTracker(Configuration.bTrackFileOperations ? FFileOperationTrackerFactory::Create(FTSTicker::GetCoreTicker()) : FFileOperationTrackerFactory::CreateNull()) , DownloadSpeedRecorder(FSpeedRecorderFactory::Create()) , DiskReadSpeedRecorder(FSpeedRecorderFactory::Create()) , DiskWriteSpeedRecorder(FSpeedRecorderFactory::Create()) , ChunkDataSizeProvider(FChunkDataSizeProviderFactory::Create(ConstructionHelpers::ToManifestArray(InstallerActions))) , DownloadServiceStatistics(FDownloadServiceStatisticsFactory::Create(DownloadSpeedRecorder, ChunkDataSizeProvider, InstallerAnalytics)) , ChunkDbChunkSourceStatistics(FChunkDbChunkSourceStatisticsFactory::Create(DiskReadSpeedRecorder.Get(), FileOperationTracker.Get())) , InstallChunkSourceStatistics(FInstallChunkSourceStatisticsFactory::Create(DiskReadSpeedRecorder.Get(), InstallerAnalytics.Get(), InstallActionStatistics.Get(), FileOperationTracker.Get())) , CloudChunkSourceStatistics(FCloudChunkSourceStatisticsFactory::Create(InstallerAnalytics.Get(), &BuildProgress, FileOperationTracker.Get())) , FileConstructorStatistics(FFileConstructorStatisticsFactory::Create(DiskReadSpeedRecorder.Get(), DiskWriteSpeedRecorder.Get(), &BuildProgress, FileOperationTracker.Get())) , VerifierStatistics(FVerifierStatisticsFactory::Create(DiskReadSpeedRecorder.Get(), &BuildProgress, FileOperationTracker.Get())) , DownloadService(FDownloadServiceFactory::Create(HttpManager, FileSystem, DownloadServiceStatistics, InstallerAnalytics)) , MessagePump(FMessagePumpFactory::Create()) , Controllables() , DownloadRateLimitBps(Configuration.DownloadRateLimitBps)
641 Вызывает InstallerError->RegisterForErrors([this]() { CancelInstall(); })
642 Вызывает Controllables.Add(&BuildProgress)
```

<a id="sym-1497373"></a>

## BuildPatchServices::FBuildPatchInstaller::FBuildPatchInstaller::__anon7eb8a4080202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 641 · function

```
BuildPatchServices::FBuildPatchInstaller::FBuildPatchInstaller::__anon7eb8a4080202()
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — [this]
641 Вызывает CancelInstall()
```

<a id="sym-1497374"></a>

## BuildPatchServices::FBuildPatchInstaller::~FBuildPatchInstaller

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 645 · function

```
BuildPatchServices::FBuildPatchInstaller::~FBuildPatchInstaller()
```

Передаёт управление PreExit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает PreExit()
```

<a id="sym-1497375"></a>

## BuildPatchServices::FBuildPatchInstaller::PreExit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 650 · function

```
void BuildPatchServices::FBuildPatchInstaller::PreExit()
```

AST · строки 650–664

```
653 Если (bIsRunning)
655   Вызывает InstallerError->SetError(EBuildPatchInstallError::ApplicationClosing, ApplicationClosedErrorCodes::ApplicationClosed)
658 Вызывает CleanupThread()
660 Если (InstallerAnalytics.IsValid())
662   Вызывает InstallerAnalytics->Flush()
```

<a id="sym-1497376"></a>

## BuildPatchServices::FBuildPatchInstaller::Tick

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 666 · function

```
bool BuildPatchServices::FBuildPatchInstaller::Tick()
```

AST · строки 666–677

```
668 Объявляет — bool bStillTicking = true;
669 Вызывает PumpMessages()
670 Если (IsComplete())
672   Вызывает ExecuteCompleteDelegate()
673   Вызывает CleanupThread()
674   Записывает в bStillTicking значение false
676 Возвращает bStillTicking
```

<a id="sym-1497377"></a>

## BuildPatchServices::FBuildPatchInstaller::GetFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 679 · function

```
const IFileOperationTracker * BuildPatchServices::FBuildPatchInstaller::GetFileOperationTracker() const
```

Возвращает результат FileOperationTracker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает FileOperationTracker.Get()
```

<a id="sym-1497378"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 684 · function

```
const ISpeedRecorder * BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedRecorder() const
```

AST · строки 684–688

```
686 Вызывает check(DownloadSpeedRecorder.IsValid())
687 Возвращает DownloadSpeedRecorder.Get()
```

<a id="sym-1497379"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDiskReadSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 690 · function

```
const ISpeedRecorder * BuildPatchServices::FBuildPatchInstaller::GetDiskReadSpeedRecorder() const
```

AST · строки 690–694

```
692 Вызывает check(DiskReadSpeedRecorder.IsValid())
693 Возвращает DiskReadSpeedRecorder.Get()
```

<a id="sym-1497380"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDiskWriteSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 696 · function

```
const ISpeedRecorder * BuildPatchServices::FBuildPatchInstaller::GetDiskWriteSpeedRecorder() const
```

AST · строки 696–700

```
698 Вызывает check(DiskWriteSpeedRecorder.IsValid())
699 Возвращает DiskWriteSpeedRecorder.Get()
```

<a id="sym-1497381"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadServiceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 702 · function

```
const IDownloadServiceStatistics * BuildPatchServices::FBuildPatchInstaller::GetDownloadServiceStatistics() const
```

AST · строки 702–706

```
704 Вызывает check(DownloadServiceStatistics.IsValid())
705 Возвращает DownloadServiceStatistics.Get()
```

<a id="sym-1497382"></a>

## BuildPatchServices::FBuildPatchInstaller::GetInstallChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 708 · function

```
const IInstallChunkSourceStatistics * BuildPatchServices::FBuildPatchInstaller::GetInstallChunkSourceStatistics() const
```

Возвращает результат InstallChunkSourceStatistics.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает InstallChunkSourceStatistics.Get()
```

<a id="sym-1497383"></a>

## BuildPatchServices::FBuildPatchInstaller::GetCloudChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 713 · function

```
const ICloudChunkSourceStatistics * BuildPatchServices::FBuildPatchInstaller::GetCloudChunkSourceStatistics() const
```

Возвращает результат CloudChunkSourceStatistics.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает CloudChunkSourceStatistics.Get()
```

<a id="sym-1497384"></a>

## BuildPatchServices::FBuildPatchInstaller::GetFileConstructorStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 718 · function

```
const IFileConstructorStatistics * BuildPatchServices::FBuildPatchInstaller::GetFileConstructorStatistics() const
```

Возвращает результат FileConstructorStatistics.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает FileConstructorStatistics.Get()
```

<a id="sym-1497385"></a>

## BuildPatchServices::FBuildPatchInstaller::GetChunkDbChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 723 · function

```
const IChunkDbChunkSourceStatistics * BuildPatchServices::FBuildPatchInstaller::GetChunkDbChunkSourceStatistics() const
```

Возвращает результат ChunkDbChunkSourceStatistics.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает ChunkDbChunkSourceStatistics.Get()
```

<a id="sym-1497386"></a>

## BuildPatchServices::FBuildPatchInstaller::GetVerifierStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 728 · function

```
const IVerifierStatistics * BuildPatchServices::FBuildPatchInstaller::GetVerifierStatistics() const
```

Возвращает результат VerifierStatistics.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает VerifierStatistics.Get()
```

<a id="sym-1497387"></a>

## BuildPatchServices::FBuildPatchInstaller::GetConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 733 · function

```
const FBuildInstallerConfiguration & BuildPatchServices::FBuildPatchInstaller::GetConfiguration() const
```

Границы Ctags · строки 733–736

```
735 Возвращает Configuration
```

<a id="sym-1497388"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDebugText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 739 · function

```
void BuildPatchServices::FBuildPatchInstaller::GetDebugText(TArray<FString> & Output)
```

AST · строки 739–755

```
741 Если (!DownloadServiceStatistics.IsValid())
743   Завершает вызов без значения
746 Объявляет — TArray<FDownload> Downloads = DownloadServiceStatistics->GetCurrentDownloads();
747 Перебор — for (const FDownload& Download : Downloads)
749   Вызывает Output.Add(FString::Printf(TEXT("BPI %s downloaded %.2f MBytes / %.2f MBytes"), *Download.Data, (double)Download.Received / (1024.0 * 1024.0), (double)Download.Size / (1024.0 * 1024.0) ))
```

<a id="sym-1497389"></a>

## BuildPatchServices::FBuildPatchInstaller::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 758 · function

```
void BuildPatchServices::FBuildPatchInstaller::SetDownloadBytesPerSecondLimit(uint64 InDownloadRateLimitBps)
```

AST · строки 758–775

```
760 Объявляет — UE::TUniqueLock _(DownloadRateLimitLock);
763 Если (InDownloadRateLimitBps != DownloadRateLimitBps)
765   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Build Config: InstallerId: %ls: SetDownloadRateLimit: %llu", *SessionId.ToString(), InDownloadRateLimitBps)
766   Записывает в DownloadRateLimitBps значение InDownloadRateLimitBps
768   Если (DownloadRateUpdatedFn)
770     Вызывает DownloadRateUpdatedFn(DownloadRateLimitBps)
```

<a id="sym-1497390"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 777 · function

```
uint64 BuildPatchServices::FBuildPatchInstaller::GetDownloadBytesPerSecondLimit() const
```

AST · строки 777–786

```
779 Объявляет — uint64 ReturnRate;
781 Объявляет — UE::TUniqueLock _(const_cast<UE::FMutex&>(DownloadRateLimitLock));
782 Записывает в ReturnRate значение DownloadRateLimitBps
785 Возвращает ReturnRate
```

<a id="sym-1497391"></a>

## BuildPatchServices::FBuildPatchInstaller::StartInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 788 · function

```
bool BuildPatchServices::FBuildPatchInstaller::StartInstallation()
```

AST · строки 788–800

```
790 Если (Thread == nullptr)
793   Вызывает check(Configuration.SharedContext)
794   Записывает в Thread значение Configuration.SharedContext->CreateThread()
795   Вызывает Thread->RunTask([this] { Run(); })
797   Вызывает StartDelegate.ExecuteIfBound(AsShared())
799 Возвращает Thread != nullptr
```

<a id="sym-1497392"></a>

## BuildPatchServices::FBuildPatchInstaller::StartInstallation::__anon7eb8a4080302

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 795 · function

```
BuildPatchServices::FBuildPatchInstaller::StartInstallation::__anon7eb8a4080302
```

Лямбда AST · строки 795–795

```
795 Захват лямбды — [this]
795 Вызывает Run()
```

<a id="sym-1497393"></a>

## BuildPatchServices::WaitForResultOrAbort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 803 · function

```
bool BuildPatchServices::WaitForResultOrAbort(T & DataToWait,bool & bShouldAbort,float PeriodToCheckSeconds=0.05)
```

AST · строки 803–814

```
805 Цикл с условием — while (!DataToWait.IsReady())
807   Вызывает FPlatformProcess::Sleep(PeriodToCheckSeconds)
808   Если (bShouldAbort)
810     Возвращает false
813 Возвращает true
```

<a id="sym-1497394"></a>

## BuildPatchServices::FBuildPatchInstaller::Initialize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 816 · function

```
bool BuildPatchServices::FBuildPatchInstaller::Initialize()
```

AST · строки 816–1102

```
818 Объявляет — bool bInstallerInitSuccess = true;
819 Вызывает InstallerHelpers::LogBuildConfiguration(Configuration, SessionId)
822 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
824   Объявляет — TSet<FString> ValidTags;
825   Вызывает InstallerAction.GetInstallOrCurrentManifest().GetFileTagList(ValidTags)
826   Вызывает ValidTags.Add(TEXT(""))
827   Объявляет — TSet<FString> InvalidTags = InstallerAction.GetInstallTags().Difference(ValidTags);
828   Если (InvalidTags.Num() > 0)
830     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Invalid InstallTags provided: %ls", *FString::Join(InvalidTags, TEXT(",")))
831     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::InvalidInstallTags, 0, NSLOCTEXT("BuildPatchInstallError", "InvalidInstallTags", "This installation could not continue due to a configuration issue. Please contact support."))
833     Записывает в bInstallerInitSuccess значение false
834     Выходит из ближайшего цикла или switch — break;
839 Объявляет — bool bHasVerifyOnly = false;
840 Объявляет — bool bHasOtherActionType = false;
841 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
843   Если (InstallerAction.IsVerifyOnly())
845     Записывает в bHasVerifyOnly значение true
847   Иначе
849     Записывает в bHasOtherActionType значение true
852 Если (bHasVerifyOnly && bHasOtherActionType)
854   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Verify only actions must not be mixed with others.")
855   Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::VerifyOnlyActionMixedWithOtherActions, 0, NSLOCTEXT("BuildPatchInstallError", "VerifyOnlyActionMixed", "This installation could not continue due to a configuration issue. Please contact support."))
857   Записывает в bInstallerInitSuccess значение false
860 Если (!bHasVerifyOnly && !Configuration.CloudDirectories.Num())
862   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Cloud directories are missing.")
863   Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::EmptyCloudDirectories, 0, NSLOCTEXT("BuildPatchInstallError", "EmptyCloudDirectories", "This installation could not continue due to a configuration issue. Please contact support."))
865   Записывает в bInstallerInitSuccess значение false
867   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Cloud Directories is empty.")
868   Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::EmptyCloudDirectories)
869   Возвращает false
872 Если (Configuration.bInstallToMemory && Configuration.bConstructFilesInMemory)
874   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Can't construct in memory and install to memory.")
875   Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::InvalidMemoryConstructionConfig, 0, NSLOCTEXT("BuildPatchInstallError", "InvalidMemoryConstructionConfig", "This installation could not continue due to a configuration issue. Please contact support."))
877   Записывает в bInstallerInitSuccess значение false
881 Если (Configuration.bInstallToMemory)
883   Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
885     Если (!InstallerAction.IsInstall())
887       Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Installation to memory only supports installs (e.g. no updates/repairs).")
888       Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::InvalidInstallToMemory, 0, NSLOCTEXT("BuildPatchInstallError", "InvalidInstallToMemory", "This installation could not continue due to a configuration issue. Please contact support."))
890       Записывает в bInstallerInitSuccess значение false
891       Выходит из ближайшего цикла или switch — break;
897 Если (!CompleteDelegate.IsBound())
899   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer configuration: Completion delegate not provided.")
900   Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::MissingCompleteDelegate)
901   Записывает в bInstallerInitSuccess значение false
905 Если (!Configuration.bInstallToMemory)
907   Вызывает IFileManager::Get().MakeDirectory(*Configuration.InstallDirectory, true)
908   Если (!IFileManager::Get().DirectoryExists(*Configuration.InstallDirectory))
910     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: Inability to create InstallDirectory %ls.", *Configuration.InstallDirectory)
911     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::MissingInstallDirectory, 0, FText::Format(NSLOCTEXT("BuildPatchInstallError", "MissingInstallDirectory", "The installation directory could not be created.\n{0}"), FText::FromString(Configuration.InstallDirectory)))
913     Записывает в bInstallerInitSuccess значение false
917   Вызывает IFileManager::Get().MakeDirectory(*Configuration.StagingDirectory, true)
918   Если (!IFileManager::Get().DirectoryExists(*Configuration.StagingDirectory))
920     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: Inability to create StagingDirectory %ls.", *Configuration.StagingDirectory)
921     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::MissingStageDirectory, 0, FText::Format(NSLOCTEXT("BuildPatchInstallError", "MissingStageDirectory", "The following directory could not be created.\n{0}"), FText::FromString(Configuration.StagingDirectory)))
923     Записывает в bInstallerInitSuccess значение false
928 Если (Configuration.InstallMode == EInstallMode::PrereqOnly)
930   Объявляет — bool bMissingPrereqPath = true;
931   Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
933     Если (!InstallerAction.GetInstallOrCurrentManifest().GetPrereqPath().IsEmpty())
935       Записывает в bMissingPrereqPath значение false
936       Выходит из ближайшего цикла или switch — break;
939   Если (bMissingPrereqPath)
941     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: PrereqOnly install selected for manifest with no prereq.")
942     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::MissingPrereqForPrereqOnlyInstall, 0, NSLOCTEXT("BuildPatchInstallError", "MissingPrereqForPrereqOnlyInstall", "This installation could not continue due to a prerequisite configuration issue. Please contact support."))
944     Записывает в bInstallerInitSuccess значение false
949 Если (Configuration.InstallMode != EInstallMode::Preload)
951   Объявляет — TSet<FGuid> NecessarySecrets;
952   Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
956     Объявляет — const FBuildPatchAppManifest* InstallManifest = InstallerAction.TryGetInstallManifest();
957     Если (InstallManifest && InstallManifest->GetFeatureLevel() >= EFeatureLevel::ChunkEncryptionSupport)
959       Вызывает NecessarySecrets.Append(InstallManifest->GetNecessaryEncryptionSecretIds())
962   Объявляет — TSet<FGuid> AvailableSecrets;
963   Объявляет — TSet<FGuid> InvalidSecrets;
964   Перебор — for (const TPair<FGuid, TArray<uint8>>& EncryptionSecret : Configuration.EncryptionSecrets)
966     Вызывает AvailableSecrets.Add(EncryptionSecret.Key)
967     Если (!Crypto->IsValidKey_AES_256_GCM(EncryptionSecret.Value))
969       Вызывает InvalidSecrets.Add(EncryptionSecret.Key)
972   Если (InvalidSecrets.Num() > 0)
974     Объявляет — TArray<FString> InvalidSecretsIds;
975     Вызывает Algo::Transform(InvalidSecrets, InvalidSecretsIds, [](const FGuid& Id) { return Id.ToString(); })
976     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: Installation cannot complete, invalid encryption secret(s) provided for id(s) %ls", *FString::Join(InvalidSecretsIds, TEXT(", ")))
977     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::InvalidEncryptionKeyForNonPreload, 0, NSLOCTEXT("BuildPatchInstallError", "InvalidEncryptionKeyForNonPreload", "This installation could not continue as the required decryption data is not valid. Please contact support."))
979     Записывает в bInstallerInitSuccess значение false
981   Объявляет — bool bMissingSecrets = NecessarySecrets.Difference(AvailableSecrets).Num() > 0;
982   Если (bMissingSecrets)
984     Объявляет — TArray<FString> AvailableSecretsIds;
985     Вызывает Algo::Transform(AvailableSecrets, AvailableSecretsIds, [](const FGuid& Id) { return Id.ToString(); })
986     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: Installation cannot complete without all necessary encryption secrets. Available %d of %d: %ls", AvailableSecretsIds.Num(), NecessarySecrets.Num(), *FString::Join(AvailableSecretsIds, TEXT(", ")))
987     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::MissingEncryptionKeyForNonPreload, 0, NSLOCTEXT("BuildPatchInstallError", "MissingEncryptionKeyForNonPreload", "This installation could not continue as the required decryption data is missing. Please contact support."))
989     Записывает в bInstallerInitSuccess значение false
994 Операция — typedef TTuple<FBuildPatchInstallerAction&, TSharedRef<IOptimisedDelta>> FManifestInfoDeltaPair;
995 Объявляет — TArray<FManifestInfoDeltaPair> RunningOptimisedDeltas;
996 Перебор — for (FBuildPatchInstallerAction& InstallerAction : InstallerActions)
998   Если (InstallerAction.IsUpdate())
1000     Объявляет — TArray<FString> CloudDirectories = Configuration.CloudDirectories;
1001     Если (!InstallerAction.GetCloudSubdirectory().IsEmpty())
1003       Перебор — for (FString& CloudDirectory : CloudDirectories)
1005         Обновляет CloudDirectory операцией /= с InstallerAction.GetCloudSubdirectory()
1008     Объявляет — const int32_t NumberOfDirectories = CloudDirectories.Num();
1010     Объявляет — TSharedRef<IUriProvider, ESPMode::ThreadSafe> UriProvider = FUriProviderFactory::Create(MessagePump.Get(), MoveTemp(CloudDirectories));
1011     Объявляет — FOptimisedDeltaDependencies OptimisedDeltaDependencies = InstallerHelpers::BuildOptimisedDeltaDependencies(DownloadService, MoveTemp(UriProvider));
1012     Объявляет — TSharedRef<IOptimisedDelta> OptimisedDelta = FOptimisedDeltaFactory::Create(ConfigHelpers::BuildOptimisedDeltaConfig(Configuration, InstallerAction, NumberOfDirectories), MoveTemp(OptimisedDeltaDependencies));
1013     Вызывает RunningOptimisedDeltas.Add(FManifestInfoDeltaPair{ InstallerAction, MoveTemp(OptimisedDelta) })
1016 Перебор — for (FManifestInfoDeltaPair& RunningOptimisedDelta : RunningOptimisedDeltas)
1018   Объявляет — FBuildPatchInstallerAction& InstallerAction = RunningOptimisedDelta.Get<0>();
1019   Объявляет — TSharedRef<IOptimisedDelta> OptimisedDelta = RunningOptimisedDelta.Get<1>();
1020   Если (WaitForResultOrAbort(*OptimisedDelta, bShouldAbort))
1022     Объявляет — const IOptimisedDelta::FResultValueOrError& OptimisedDeltaResult = OptimisedDelta->GetResult();
1023     Обновляет PreviousTotalDownloadRequired операцией += с OptimisedDelta->GetMetaDownloadSize()
1025     Если (!OptimisedDeltaResult.IsValid())
1027       Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: Destination manifest could not be obtained.")
1028       Вызывает InstallerError->SetError(EBuildPatchInstallError::DownloadError, *OptimisedDeltaResult.GetError())
1029       Записывает в bInstallerInitSuccess значение false
1030       Выходит из ближайшего цикла или switch — break;
1032     Иначе
1034       Вызывает InstallerAction.SetDeltaManifest(OptimisedDeltaResult.GetValue().ToSharedRef())
1037     Вызывает InstallActionStatistics->OnUsedOptimizedDelta(InstallerAction, true, OptimisedDelta->GetDownloadResponseCode())
1039   Иначе
1041     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup is aborted.")
1042     Вызывает InstallerError->SetError(EBuildPatchInstallError::UserCanceled, UserCancelErrorCodes::UserRequested)
1043     Записывает в bInstallerInitSuccess значение false
1044     Выходит из ближайшего цикла или switch — break;
1049 Вызывает ManifestSet.Reset(FBuildManifestSetFactory::Create(InstallerActions))
1050 Вызывает Verifier.Reset(FVerifierFactory::Create(FileSystem.Get(), VerifierStatistics.Get(), Configuration.VerifyMode, Configuration.SharedContext, ManifestSet.Get(), Configuration.InstallDirectory, Configuration.InstallMode == EInstallMode::StageFiles ? InstallStagingDir : FString(), !Configuration.bStageWithRawFilenames, NewPerFileSubdirectories))
1056 Объявляет — FScopeLock Lock(&ThreadLock);
1057 Вызывает Controllables.Add(Verifier.Get())
1061 Если (bInstallerInitSuccess)
1063   Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
1065     Вызывает ChunkDataSizeProvider->AddManifestData(InstallerAction.TryGetSharedInstallManifest())
1071 Объявляет — FScopeLock Lock(&ThreadLock);
1072 Записывает в BuildStats.NumFilesInBuild значение ManifestSet->GetNumExpectedFiles()
1073 Записывает в BuildStats.ProcessSuccess значение bInstallerInitSuccess
1074 Записывает в BuildStats.ErrorCode значение InstallerError->GetErrorCode()
1075 Записывает в BuildStats.FailureReasonText значение InstallerError->GetErrorText()
1076 Записывает в BuildStats.FailureType значение InstallerError->GetErrorType()
1080 Объявляет — FString InstallDirectoryWithSlash = Configuration.InstallDirectory;
1081 Вызывает FPaths::NormalizeDirectoryName(InstallDirectoryWithSlash)
1082 Вызывает FPaths::CollapseRelativeDirectories(InstallDirectoryWithSlash)
1083 Обновляет InstallDirectoryWithSlash операцией /= с TEXT("/")
1084 Объявляет — TSet<FString> ExpectedFiles;
1085 Вызывает ManifestSet->GetExpectedFiles(ExpectedFiles)
1086 Перебор — for (const FString& ExpectedFile : ExpectedFiles)
1091   Объявляет — const FString InstallConstructionFile = FPaths::ConvertRelativePathToFull(Configuration.InstallDirectory, ExpectedFile);
1092   Если (!InstallConstructionFile.StartsWith(InstallDirectoryWithSlash))
1094     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Installer setup: Filepath in manifest escaped install directory. %ls -> %ls", *ExpectedFile, *InstallConstructionFile)
1095     Вызывает InstallerError->SetError(EBuildPatchInstallError::InitializationError, InitializationErrorCodes::InvalidDataInManifest)
1096     Записывает в bInstallerInitSuccess значение false
1100 Записывает в bIsInited значение true
1101 Возвращает bInstallerInitSuccess
```

<a id="sym-1497395"></a>

## BuildPatchServices::FBuildPatchInstaller::Initialize::__anon7eb8a4080402

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 975 · function

```
BuildPatchServices::FBuildPatchInstaller::Initialize::__anon7eb8a4080402(const FGuid& Id)
```

Лямбда AST · строки 975–975

```
975 Захват лямбды — []
975 Возвращает Id.ToString()
```

<a id="sym-1497396"></a>

## BuildPatchServices::FBuildPatchInstaller::Initialize::__anon7eb8a4080502

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 985 · function

```
BuildPatchServices::FBuildPatchInstaller::Initialize::__anon7eb8a4080502(const FGuid& Id)
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — []
985 Возвращает Id.ToString()
```

<a id="sym-1497397"></a>

## BuildPatchServices::FBuildPatchInstaller::Run

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1104 · function

```
uint32 BuildPatchServices::FBuildPatchInstaller::Run()
```

AST · строки 1104–1329

```
1106 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildPatchInstaller::Run)
1109 Объявляет — static FCriticalSection SingletonFunctionLockCS;
1110 Объявляет — const bool bShouldLock = !Configuration.bAllowConcurrentExecution;
1111 Если (bShouldLock)
1113   Вызывает SingletonFunctionLockCS.Lock()
1115 Записывает в bIsRunning значение true
1116 Вызывает ProcessExecuteTimer.Start()
1117 Вызывает ProcessActiveTimer.Start()
1120 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Queued, 1.0f)
1123 Объявляет — const FString LegacyResumeDataFilename = InstallStagingDir / TEXT("$resumeData");
1124 Объявляет — const FString ResumeDataFilename = MetaStagingDir / TEXT("$resumeData");
1125 Объявляет — const bool bHasResumeData = FileSystem->FileExists(*ResumeDataFilename) || FileSystem->FileExists(*LegacyResumeDataFilename);
1126 Если (bHasResumeData)
1128   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
1132 Объявляет — bool bHasPrereqPath = false;
1133 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
1135   Если (!InstallerAction.GetInstallOrCurrentManifest().GetPrereqPath().IsEmpty())
1137     Записывает в bHasPrereqPath значение true
1138     Выходит из ближайшего цикла или switch — break;
1141 Объявляет — const bool bInstallPrereqs = Configuration.bRunRequiredPrereqs && bHasPrereqPath;
1142 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::PrerequisitesInstall, bInstallPrereqs ? 0.0f : 1.0f)
1145 Вызывает InitializeTimer.Start()
1146 Объявляет — bool bProcessSuccess = Initialize();
1148 Объявляет — uint64 MaxDiskSpaceNeededWhenDeletingChunkDbsIfRequested = 0;
1149 Если (Configuration.bCalculateDeleteChunkDbMaxDiskSpaceAndExit)
1151   Если (bProcessSuccess)
1153     Записывает в MaxDiskSpaceNeededWhenDeletingChunkDbsIfRequested значение DetermineInstallMaxDiskSizeIfDeletingChunkDbs(Configuration.ChunkDatabaseFiles, ManifestSet.Get(), FileSystem.Get(), Configuration.InstallDirectory, {}, Configuration.InstallMode)
1156 Иначе
1159   Если (bProcessSuccess)
1162     Объявляет — TArray<FString> CorruptFiles;
1165     Записывает в bProcessSuccess значение false
1166     Объявляет — bool bInstallSuccess = false;
1167     Объявляет — bool bCanRetry = true;
1168     Объявляет — bool bWillRetry = false;
1169     Объявляет — int32 InstallRetries = ConfigHelpers::NumInstallerRetries();
1170     Цикл с условием — while (!bProcessSuccess && bCanRetry)
1172       Записывает в bLastInstallIteration значение 1 == InstallRetries
1174       Вызывает FileOperationTracker->OnManifestSelection(ManifestSet.Get())
1176       Если (Configuration.InstallMode == EInstallMode::Preload)
1179         Записывает в bInstallSuccess значение bProcessSuccess = RunPreload()
1181       Иначе
1184         Записывает в bInstallSuccess значение RunInstallation(CorruptFiles)
1187         Записывает в bInstallSuccess значение bInstallSuccess && RunCustomUninstallAction()
1190         Записывает в bInstallSuccess значение bInstallSuccess && RunBackupAndMove()
1193         Записывает в bInstallSuccess значение bInstallSuccess && RunFileAttributes()
1196         Вызывает CorruptFiles.Empty()
1197         Записывает в bProcessSuccess значение bInstallSuccess && RunVerification(CorruptFiles)
1201       Операция — --InstallRetries
1202       Записывает в bCanRetry значение InstallRetries > 0 && !InstallerError->IsCancelled() && InstallerError->CanRetry() && !ManifestSet->IsExclusivelyVerifying()
1203       Записывает в bWillRetry значение !bProcessSuccess && bCanRetry
1206       Объявляет — const bool bShouldClean = bInstallSuccess && !Configuration.bInstallToMemory && Configuration.InstallMode != EInstallMode::Preload;
1207       Если (bShouldClean)
1209         Вызывает CleanUpTimer.Start()
1210         Если (Configuration.InstallMode == EInstallMode::StageFiles || bAreResultsEncrypted)
1212           Вызывает UE_LOGF(LogBuildPatchServices, Log, "Deleting litter from staging area.")
1213           Вызывает IFileManager::Get().DeleteDirectory(*DataStagingDir, false, true)
1215         Иначе
1217           Вызывает UE_LOGF(LogBuildPatchServices, Log, "Deleting staging area.")
1218           Вызывает IFileManager::Get().DeleteDirectory(*Configuration.StagingDirectory, false, true)
1219           Если (!bWillRetry)
1221             Вызывает CleanupEmptyDirectories(Configuration.InstallDirectory)
1224         Вызывает CleanUpTimer.Stop()
1226       Вызывает BuildProgress.SetStateProgress(EBuildPatchState::CleanUp, 1.0f)
1229       Если (!Configuration.bInstallToMemory)
1231         Если (bProcessSuccess || bCanRetry)
1233           Вызывает UE_LOGF(LogBuildPatchServices, Log, "Reset MM.")
1234           Вызывает IFileManager::Get().Delete(*PreviousMoveMarker, false, true)
1239       Записывает в bFirstInstallIteration значение false
1240       Объявляет — float TempFinalProgress = BuildProgress.GetProgressNoMarquee();
1242       Объявляет — FScopeLock Lock(&ThreadLock);
1243       Объявляет — const uint32 NumInstallRetries = ConfigHelpers::NumInstallerRetries() - (InstallRetries + 1);
1244       Записывает в BuildStats.NumInstallRetries значение NumInstallRetries
1245       Записывает в BuildStats.FinalProgress значение TempFinalProgress
1246       Записывает в BuildStats.NumInstallRetries значение NumInstallRetries
1248       Если (bWillRetry)
1250         Вызывает BuildStats.RetryFailureTypes.Add(InstallerError->GetErrorType())
1251         Вызывает BuildStats.RetryErrorCodes.Add(InstallerError->GetErrorCode())
1252         Записывает в bShouldAbort значение false
1257       Если (bWillRetry)
1259         Вызывает InitializeTimer.Start()
1260         Вызывает Verifier->Reset()
1261         Вызывает BuildProgress.Reset()
1262         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 0.0f)
1263         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Resuming, 0.0f)
1264         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Downloading, 0.0f)
1265         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, 0.0f)
1266         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 0.0f)
1267         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::SettingAttributes, 0.0f)
1268         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::BuildVerification, 0.0f)
1269         Вызывает BuildProgress.SetStateProgress(EBuildPatchState::CleanUp, 0.0f)
1274   Если (bProcessSuccess)
1277     Если (bInstallPrereqs)
1279       Вызывает PrereqTimer.Start()
1280       Обновляет bProcessSuccess операцией &= с RunPrerequisites()
1281       Вызывает PrereqTimer.Stop()
1287 Вызывает InitializeTimer.Stop()
1288 Вызывает ConstructTimer.Stop()
1289 Вызывает UninstallActionTimer.Stop()
1290 Вызывает MoveFromStageTimer.Stop()
1291 Вызывает FileAttributesTimer.Stop()
1292 Вызывает VerifyTimer.Stop()
1293 Вызывает CleanUpTimer.Stop()
1294 Вызывает PrereqTimer.Stop()
1295 Вызывает ProcessPausedTimer.Stop()
1296 Вызывает ProcessActiveTimer.Stop()
1297 Вызывает ProcessExecuteTimer.Stop()
1300 Записывает в bSuccess значение bProcessSuccess
1302 Объявляет — FScopeLock Lock(&ThreadLock);
1303 Записывает в BuildStats.InitializeTime значение InitializeTimer.GetSeconds()
1304 Записывает в BuildStats.ConstructTime значение ConstructTimer.GetSeconds()
1305 Записывает в BuildStats.UninstallActionTime значение UninstallActionTimer.GetSeconds()
1306 Записывает в BuildStats.MoveFromStageTime значение MoveFromStageTimer.GetSeconds()
1307 Записывает в BuildStats.FileAttributesTime значение FileAttributesTimer.GetSeconds()
1308 Записывает в BuildStats.VerifyTime значение VerifyTimer.GetSeconds()
1309 Записывает в BuildStats.CleanUpTime значение CleanUpTimer.GetSeconds()
1310 Записывает в BuildStats.PrereqTime значение PrereqTimer.GetSeconds()
1311 Записывает в BuildStats.ProcessPausedTime значение ProcessPausedTimer.GetSeconds()
1312 Записывает в BuildStats.ProcessActiveTime значение ProcessActiveTimer.GetSeconds()
1313 Записывает в BuildStats.ProcessExecuteTime значение ProcessExecuteTimer.GetSeconds()
1314 Записывает в BuildStats.ProcessSuccess значение bProcessSuccess
1315 Записывает в BuildStats.ErrorCode значение InstallerError->GetErrorCode()
1316 Записывает в BuildStats.FailureReasonText значение InstallerError->GetErrorText()
1317 Записывает в BuildStats.FailureType значение InstallerError->GetErrorType()
1318 Записывает в BuildStats.MaxDiskSpaceNeededWhenDeletingChunkDbsIfRequested значение MaxDiskSpaceNeededWhenDeletingChunkDbsIfRequested
1319 Записывает в BuildStats.ActionsStats значение InstallActionStatistics->GetAllStats()
1323 Записывает в bIsRunning значение false
1324 Если (bShouldLock)
1326   Вызывает SingletonFunctionLockCS.Unlock()
1328 Возвращает bSuccess ? 0 : 1
```

<a id="sym-1497398"></a>

## BuildPatchServices::FBuildPatchInstaller::CheckForExternallyInstalledFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1331 · function

```
bool BuildPatchServices::FBuildPatchInstaller::CheckForExternallyInstalledFiles(const TSet<FString> & FilesToCheck)
```

AST · строки 1331–1355

```
1334 Если (FileSystem->FileExists(*PreviousMoveMarker))
1336   Возвращает true
1340 Если (ManifestSet->ContainsUpdate())
1342   Возвращает false
1346 Перебор — for (const FString& FileToCheck : FilesToCheck)
1348   Объявляет — const FString DiskFileName = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, NewPerFileSubdirectories, FileToCheck);
1349   Если (FileSystem->FileExists(*DiskFileName))
1351     Возвращает true
1354 Возвращает false
```

<a id="sym-1497399"></a>

## BuildPatchServices::BuildChunkDbSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1357 · function

```
FChunkDbSourceConfig BuildPatchServices::BuildChunkDbSourceConfig(const FBuildInstallerConfiguration & Configuration,const FString & DataStagingDir)
```

AST · строки 1357–1365

```
1359 Объявляет — TArray<FString> ChunkDatabaseFiles = Configuration.ChunkDatabaseFiles;
1360 Вызывает Algo::Transform(ConfigHelpers::EnumeratePreloadChunkDbs(*DataStagingDir), ChunkDatabaseFiles, [&DataStagingDir](const FString& ChunkDbFile) {return DataStagingDir / ChunkDbFile; })
1361 Объявляет — FChunkDbSourceConfig ChunkDbSourceConfig(MoveTemp(ChunkDatabaseFiles));
1362 Записывает в ChunkDbSourceConfig.bDeleteChunkDBAfterUse значение Configuration.bDeleteChunkDbFilesAfterUse
1363 Записывает в ChunkDbSourceConfig.bTruncateChunkDbs значение Configuration.bTruncateChunkDbFilesAsUsed
1364 Возвращает ChunkDbSourceConfig
```

<a id="sym-1497400"></a>

## BuildPatchServices::BuildChunkDbSourceConfig::__anon7eb8a4080602

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1360 · function

```
BuildPatchServices::BuildChunkDbSourceConfig::__anon7eb8a4080602(const FString& ChunkDbFile)
```

Лямбда AST · строки 1360–1360

```
1360 Захват лямбды — [&DataStagingDir]
1360 Возвращает DataStagingDir / ChunkDbFile
```

<a id="sym-1497401"></a>

## BuildPatchServices::BuildConstructorCloudSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1367 · function

```
FConstructorCloudChunkSourceConfig BuildPatchServices::BuildConstructorCloudSourceConfig(const FBuildInstallerConfiguration & InConfiguration)
```

AST · строки 1367–1419

```
1369 Объявляет — FConstructorCloudChunkSourceConfig CloudSourceConfig(InConfiguration.CloudDirectories);
1372 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkRetries"), CloudSourceConfig.MaxRetryCount, GEngineIni)
1373 Записывает в CloudSourceConfig.MaxRetryCount значение FMath::Clamp<int32>(CloudSourceConfig.MaxRetryCount, -1, 1000)
1376 Объявляет — TArray<FString> ConfigStrings;
1377 Вызывает GConfig->GetArray(TEXT("Portal.BuildPatch"), TEXT("RetryTimes"), ConfigStrings, GEngineIni)
1378 Объявляет — bool bReadArraySuccess = ConfigStrings.Num() > 0;
1379 Объявляет — TArray<float> RetryDelayTimes;
1380 Вызывает RetryDelayTimes.AddZeroed(ConfigStrings.Num())
1381 Цикл — for (int32 TimeIdx = 0; TimeIdx < ConfigStrings.Num() && bReadArraySuccess; ++TimeIdx)
1383   Объявляет — float TimeValue = FPlatformString::Atof(*ConfigStrings[TimeIdx]);
1385   Если (TimeValue > 0.0f)
1387     Записывает в RetryDelayTimes[TimeIdx] значение FMath::Clamp<float>(TimeValue, 0.5f, 300.0f)
1389   Иначе
1391     Записывает в bReadArraySuccess значение false
1395 Если (bReadArraySuccess)
1397   Записывает в CloudSourceConfig.RetryDelayTimes значение MoveTemp(RetryDelayTimes)
1402 Вызывает check((int32)EBuildPatchDownloadHealth::NUM_Values == 5)
1403 Объявляет — TArray<float> HealthPercentages;
1404 Вызывает HealthPercentages.AddZeroed((int32)EBuildPatchDownloadHealth::NUM_Values)
1405 Если (GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("OKHealth"), HealthPercentages[(int32)EBuildPatchDownloadHealth::OK], GEngineIni) && GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("GoodHealth"), HealthPercentages[(int32)EBuildPatchDownloadHealth::Good], GEngineIni) && GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("ExcellentHealth"), HealthPercentages[(int32)EBuildPatchDownloadHealth::Excellent], GEngineIni))
1409   Записывает в CloudSourceConfig.HealthPercentages значение MoveTemp(HealthPercentages)
1413 Вызывает GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("DisconnectedDelay"), CloudSourceConfig.DisconnectedDelay, GEngineIni)
1414 Записывает в CloudSourceConfig.DisconnectedDelay значение FMath::Clamp<float>(CloudSourceConfig.DisconnectedDelay, 1.0f, 30.0f)
1416 Записывает в CloudSourceConfig.DownloadRateLimitBps значение InConfiguration.DownloadRateLimitBps
1418 Возвращает CloudSourceConfig
```

<a id="sym-1497402"></a>

## BuildPatchServices::FBuildPatchInstaller::BuildCloudSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1421 · function

```
FCloudSourceConfig BuildPatchServices::FBuildPatchInstaller::BuildCloudSourceConfig()
```

AST · строки 1421–1486

```
1423 Объявляет — FCloudSourceConfig CloudSourceConfig(Configuration.CloudDirectories);
1424 Записывает в CloudSourceConfig.SharedContext значение Configuration.SharedContext.Get()
1425 Записывает в CloudSourceConfig.DownloadRateLimitBps значение Configuration.DownloadRateLimitBps
1428 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkRetries"), CloudSourceConfig.MaxRetryCount, GEngineIni)
1429 Записывает в CloudSourceConfig.MaxRetryCount значение FMath::Clamp<int32>(CloudSourceConfig.MaxRetryCount, -1, 1000)
1432 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("RetriesToEnableVerbose"), CloudSourceConfig.RetriesToEnableVerbose, GEngineIni)
1433 Записывает в CloudSourceConfig.RetriesToEnableVerbose значение FMath::Clamp<int32>(CloudSourceConfig.RetriesToEnableVerbose, 0, 1000)
1436 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("CloudSourcePreFetchMinimum"), CloudSourceConfig.PreFetchMinimum, GEngineIni)
1437 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("CloudSourcePreFetchMaximum"), CloudSourceConfig.PreFetchMaximum, GEngineIni)
1438 Записывает в CloudSourceConfig.PreFetchMinimum значение FMath::Clamp<int32>(CloudSourceConfig.PreFetchMinimum, 1, 1000)
1439 Записывает в CloudSourceConfig.PreFetchMaximum значение FMath::Clamp<int32>(CloudSourceConfig.PreFetchMaximum, CloudSourceConfig.PreFetchMinimum, 1000)
1442 Объявляет — TArray<FString> ConfigStrings;
1443 Вызывает GConfig->GetArray(TEXT("Portal.BuildPatch"), TEXT("RetryTimes"), ConfigStrings, GEngineIni)
1444 Объявляет — bool bReadArraySuccess = ConfigStrings.Num() > 0;
1445 Объявляет — TArray<float> RetryDelayTimes;
1446 Вызывает RetryDelayTimes.AddZeroed(ConfigStrings.Num())
1447 Цикл — for (int32 TimeIdx = 0; TimeIdx < ConfigStrings.Num() && bReadArraySuccess; ++TimeIdx)
1449   Объявляет — float TimeValue = FPlatformString::Atof(*ConfigStrings[TimeIdx]);
1451   Если (TimeValue > 0.0f)
1453     Записывает в RetryDelayTimes[TimeIdx] значение FMath::Clamp<float>(TimeValue, 0.5f, 300.0f)
1455   Иначе
1457     Записывает в bReadArraySuccess значение false
1461 Если (bReadArraySuccess)
1463   Записывает в CloudSourceConfig.RetryDelayTimes значение MoveTemp(RetryDelayTimes)
1468 Вызывает check((int32)EBuildPatchDownloadHealth::NUM_Values == 5)
1469 Объявляет — TArray<float> HealthPercentages;
1470 Вызывает HealthPercentages.AddZeroed((int32)EBuildPatchDownloadHealth::NUM_Values)
1471 Если (GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("OKHealth"), HealthPercentages[(int32)EBuildPatchDownloadHealth::OK], GEngineIni) && GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("GoodHealth"), HealthPercentages[(int32)EBuildPatchDownloadHealth::Good], GEngineIni) && GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("ExcellentHealth"), HealthPercentages[(int32)EBuildPatchDownloadHealth::Excellent], GEngineIni))
1475   Записывает в CloudSourceConfig.HealthPercentages значение MoveTemp(HealthPercentages)
1479 Вызывает GConfig->GetFloat(TEXT("Portal.BuildPatch"), TEXT("DisconnectedDelay"), CloudSourceConfig.DisconnectedDelay, GEngineIni)
1480 Записывает в CloudSourceConfig.DisconnectedDelay значение FMath::Clamp<float>(CloudSourceConfig.DisconnectedDelay, 1.0f, 30.0f)
1483 Записывает в CloudSourceConfig.bBeginDownloadsOnFirstGet значение true
1485 Возвращает CloudSourceConfig
```

<a id="sym-1497403"></a>

## BuildPatchServices::FBuildPatchInstaller::BuildConnectionCountConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1488 · function

```
FDownloadConnectionCountConfig BuildPatchServices::FBuildPatchInstaller::BuildConnectionCountConfig()
```

AST · строки 1488–1553

```
1490 Объявляет — FDownloadConnectionCountConfig ConnectionCountConfiguration;
1493 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloads"), (int32&)ConnectionCountConfiguration.FallbackCount, GEngineIni)
1494 Записывает в ConnectionCountConfiguration.FallbackCount значение FMath::Clamp<uint32>(ConnectionCountConfiguration.FallbackCount, 1, 100)
1497 Вызывает GConfig->GetBool(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsDisableConnectionScaling"), ConnectionCountConfiguration.bDisableConnectionScaling, GEngineIni)
1498 Записывает в ConnectionCountConfiguration.bDisableConnectionScaling значение ConnectionCountConfiguration.bDisableConnectionScaling || DownloadRateLimitBps != 0
1500 Объявляет — uint32 MaxLibCurlConnections = 0;
1501 Объявляет — uint32 MaxDownloadCount = ConnectionCountConfiguration.MaxLimit;
1502 Если (!GConfig->GetInt(TEXT("HTTP"), TEXT("HttpMaxConnectionsPerServer"), (int32&)MaxLibCurlConnections, GEngineIni))
1504   Записывает в MaxDownloadCount значение 16
1505   Вызывает UE_LOGF(LogBuildPatchServices, Warning, "HttpMaxConnectionsPerServer=0 is not set in the Engine.ini [HTTP] section. Simultaneous downloads will be limited to %d", MaxDownloadCount)
1507 Иначе
1509   Если (0 != MaxLibCurlConnections)
1511     Записывает в MaxDownloadCount значение MaxLibCurlConnections
1512     Вызывает UE_LOGF(LogBuildPatchServices, Warning, "HttpMaxConnectionsPerServer is set to a non-zero value in the Engine.ini [HTTP] section. Simultaneous downloads will be limited to %d", MaxDownloadCount)
1516 Объявляет — uint32 MinLimit = ConnectionCountConfiguration.MinLimit;
1517 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsLowerLimit"), (int32&)ConnectionCountConfiguration.MinLimit, GEngineIni)
1518 Записывает в ConnectionCountConfiguration.MinLimit значение FMath::Clamp<uint32>(ConnectionCountConfiguration.MinLimit, FMath::Min(MinLimit, MaxDownloadCount - 2), FMath::Min(32U, MaxDownloadCount - 2))
1523 Объявляет — const FString UserId = FPlatformMisc::GetEpicAccountId();
1524 Объявляет — const FString Variant = Experiments::GetVariant(Experiments::DownloadSpeed(), UserId);
1526 Если (Variant == TEXT("Connection_Floor_16"))
1528   Записывает в ConnectionCountConfiguration.MinLimit значение 16
1531 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsUpperLimit"), (int32&)ConnectionCountConfiguration.MaxLimit, GEngineIni)
1532 Записывает в ConnectionCountConfiguration.MaxLimit значение FMath::Clamp<uint32>(ConnectionCountConfiguration.MaxLimit, ConnectionCountConfiguration.MinLimit + 2, MaxDownloadCount)
1534 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsSlowdownHysteresis"), (int32&)ConnectionCountConfiguration.NegativeHysteresis, GEngineIni)
1535 Записывает в ConnectionCountConfiguration.NegativeHysteresis значение FMath::Clamp<uint32>(ConnectionCountConfiguration.NegativeHysteresis, 1, 256)
1537 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsSpeedupHysteresis"), (int32&)ConnectionCountConfiguration.PositiveHysteresis, GEngineIni)
1538 Записывает в ConnectionCountConfiguration.PositiveHysteresis значение FMath::Clamp<uint32>(ConnectionCountConfiguration.PositiveHysteresis, 1, 256)
1540 Вызывает GConfig->GetDouble(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsLowBandwidthFactor"), ConnectionCountConfiguration.LowBandwidthFactor, GEngineIni)
1541 Записывает в ConnectionCountConfiguration.LowBandwidthFactor значение FMath::Clamp<double>(ConnectionCountConfiguration.LowBandwidthFactor, 0.2L, 0.8L)
1543 Вызывает GConfig->GetDouble(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsHighBandwidthFactor"), ConnectionCountConfiguration.HighBandwidthFactor, GEngineIni)
1544 Записывает в ConnectionCountConfiguration.HighBandwidthFactor значение FMath::Clamp<double>(ConnectionCountConfiguration.HighBandwidthFactor, ConnectionCountConfiguration.LowBandwidthFactor + 0.1L, 1.0L)
1546 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsAverageMinCount"), (int32&)ConnectionCountConfiguration.AverageSpeedMinCount, GEngineIni)
1547 Записывает в ConnectionCountConfiguration.AverageSpeedMinCount значение FMath::Clamp<uint32>(ConnectionCountConfiguration.AverageSpeedMinCount, 1, 32)
1549 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkDownloadsHealthHysteresis"), (int32&)ConnectionCountConfiguration.HealthHysteresis, GEngineIni)
1550 Записывает в ConnectionCountConfiguration.HealthHysteresis значение FMath::Clamp<uint32>(ConnectionCountConfiguration.HealthHysteresis, 1, 256)
1552 Возвращает ConnectionCountConfiguration
```

<a id="sym-1497404"></a>

## BuildPatchServices::FBuildPatchInstaller::GetSHA1Filename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1555 · function

```
FString BuildPatchServices::FBuildPatchInstaller::GetSHA1Filename(const FFileManifest & FileManifest)
```

AST · строки 1555–1561

```
1557 Объявляет — FString FileHashStringValue;
1558 Вызывает FBuildPatchUtils::SHAToBase32(FileManifest.SHA1Hash, FileHashStringValue)
1560 Возвращает FileHashStringValue
```

<a id="sym-1497405"></a>

## BuildPatchServices::GenerateFilesToConstruct

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1563 · function

```
void BuildPatchServices::GenerateFilesToConstruct(TSet<FString> & FilesToConstruct,IBuildManifestSet * ManifestSet,const TArray<FString> & CorruptFiles,const TSet<FString> & TaggedFiles,const TSet<FString> & OutdatedFiles,bool bIsPrereqOnly)
```

AST · строки 1563–1586

```
1566 Вызывает FilesToConstruct.Empty()
1567 Если (CorruptFiles.Num())
1569   Вызывает FilesToConstruct.Append(CorruptFiles)
1571 Иначе
1571   Если (bIsPrereqOnly)
1573     Объявляет — TArray<FPreReqInfo> PreReqInfos;
1574     Вызывает ManifestSet->GetPreReqInfo(PreReqInfos)
1575     Перебор — for (FPreReqInfo PreReqInfo : PreReqInfos)
1577       Вызывает FilesToConstruct.Add(PreReqInfo.Path)
1580   Иначе
1582     Записывает в FilesToConstruct значение OutdatedFiles.Intersect(TaggedFiles)
```

<a id="sym-1497406"></a>

## BuildPatchServices::DetermineInstallMaxDiskSizeIfDeletingChunkDbs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1598 · function

```
uint64 BuildPatchServices::DetermineInstallMaxDiskSizeIfDeletingChunkDbs(const TArray<FString> & ChunkDbFiles,IBuildManifestSet * ManifestSet,IFileSystem * FileSystem,const FString & InstallDirectory,const TArray<FString> & CorruptFiles,EInstallMode InstallMode)
```

AST · строки 1598–1666

```
1600 Объявляет — TSet<FString> FilesToConstructSet;
1602 Объявляет — TSet<FString> TaggedFiles;
1603 Вызывает ManifestSet->GetExpectedFiles(TaggedFiles)
1604 Объявляет — TSet<FString> OutdatedFiles;
1605 Вызывает ManifestSet->GetOutdatedFiles(InstallDirectory, OutdatedFiles)
1607 Вызывает GenerateFilesToConstruct(FilesToConstructSet, ManifestSet, CorruptFiles, TaggedFiles, OutdatedFiles, InstallMode == EInstallMode::PrereqOnly)
1610 Объявляет — TUniquePtr<IChunkReferenceTracker> ChunkReferenceTracker(FChunkReferenceTrackerFactory::Create( ManifestSet, FilesToConstructSet));
1613 Объявляет — TArray<FGuid> ReferenceChain;
1614 Вызывает ChunkReferenceTracker->CopyOutOrderedUseList(ReferenceChain)
1616 Объявляет — TArray<FString> FilesToConstruct = FilesToConstructSet.Array();
1638 Объявляет — int32 CurrentPosition = 0;
1640 Объявляет — TArray<int32> FileCompletionPositions;
1641 Перебор — for (const FString& FileToConstruct : FilesToConstruct)
1643   Объявляет — const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(FileToConstruct);
1644   Если (!FileManifest)
1647     Переходит к следующей итерации — continue;
1651   Объявляет — int32 AdvanceCount = FileManifest->ChunkParts.Num();
1653   Обновляет CurrentPosition операцией += с AdvanceCount
1655   Вызывает FileCompletionPositions.Add(CurrentPosition)
1658 Объявляет — TArray<uint64> ChunkDbSizesAtPosition;
1659 Вызывает IConstructorChunkDbChunkSource::GetChunkDbSizesAtIndexes(ChunkDbFiles, FileSystem, ReferenceChain, FileCompletionPositions, ChunkDbSizesAtPosition)
1661 Объявляет — uint64 MaxDiskSize = FBuildPatchUtils::CalculateDiskSpaceRequirementsWithDeleteDuringInstall( FilesToConstruct, 0, 0, ManifestSet, ChunkDbSizesAtPosition, InstallDirectory, InstallMode);
1665 Возвращает MaxDiskSize
```

<a id="sym-1497407"></a>

## BuildPatchServices::FBuildPatchInstaller::RunInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1668 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunInstallation(TArray<FString> & CorruptFiles)
```

AST · строки 1668–2108

```
1671 Вызывает InstallerError->ResetError(true /*bPreserveCancelled*/)
1674 Если (ManifestSet->IsExclusivelyVerifying())
1676   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Skipping installation for VerifyOnly action")
1678   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Downloading, 0.0f)
1679   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Installing, 0.0f)
1680   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::MovingToInstall, 0.0f)
1681   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::SettingAttributes, 0.0f)
1682   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::BuildVerification, 1.0f)
1684   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
1685   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Resuming, 1.0f)
1686   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Downloading, 1.0f)
1687   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, 1.0f)
1688   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 1.0f)
1689   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::SettingAttributes, 1.0f)
1691   Вызывает InitializeTimer.Stop()
1692   Возвращает true
1694 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Starting Installation")
1697 Вызывает TaggedFiles.Empty()
1698 Вызывает ManifestSet->GetExpectedFiles(TaggedFiles)
1699 Вызывает OutdatedFiles.Empty()
1701 Если (Configuration.bInstallToMemory)
1705   Записывает в OutdatedFiles значение TaggedFiles
1707 Иначе
1713   Вызывает ManifestSet->GetOutdatedFiles(NewPerFileSubdirectories.Num() ? FString() : Configuration.InstallDirectory, OutdatedFiles)
1716 Объявляет — const bool bIsPrereqOnly = Configuration.InstallMode == EInstallMode::PrereqOnly;
1717 Объявляет — const bool bHasCorruptFiles = CorruptFiles.Num() > 0;
1719 Вызывает GenerateFilesToConstruct(FilesToConstruct, ManifestSet.Get(), CorruptFiles, TaggedFiles, OutdatedFiles, bIsPrereqOnly)
1720 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Requiring %d files", FilesToConstruct.Num())
1724 Если (!Configuration.bInstallToMemory && !bHasCorruptFiles && (bIsPrereqOnly || CheckForExternallyInstalledFiles(FilesToConstruct)))
1728   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Detected previous staging completed, or existing files in target directory")
1730   Вызывает Verifier->AddTouchedFiles(FilesToConstruct)
1732   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Downloading, 0.0f)
1733   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Installing, 0.0f)
1734   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::MovingToInstall, 0.0f)
1735   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::SettingAttributes, 0.2f)
1736   Вызывает BuildProgress.SetStateWeight(EBuildPatchState::BuildVerification, 1.0f)
1738   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
1739   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Resuming, 1.0f)
1740   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Downloading, 1.0f)
1741   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, 1.0f)
1743   Вызывает InitializeTimer.Stop()
1744   Возвращает true
1747 Если (!bHasCorruptFiles)
1749   Объявляет — FScopeLock Lock(&ThreadLock);
1750   Записывает в BuildStats.NumFilesOutdated значение FilesToConstruct.Num()
1754 Если (!Configuration.bInstallToMemory)
1758   Объявляет — int32 StagedConstructionFilePathLen = InstallStagingDir.Len() + 1 + BuildPatchConstants::SHAToBase32StringLength;
1760   Если (StagedConstructionFilePathLen >= FPlatformMisc::GetMaxPathLength())
1762     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Staged filenames (length %d) will exceed maximum path length when saved to %ls", BuildPatchConstants::SHAToBase32StringLength, *InstallStagingDir)
1763     Вызывает InstallerError->SetError(EBuildPatchInstallError::PathLengthExceeded, PathLengthErrorCodes::StagingDirectory)
1764     Возвращает false
1767   Перебор — for (const FString& FileToConstruct : FilesToConstruct)
1769     Объявляет — const FString InstallConstructionFile = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, NewPerFileSubdirectories, FileToConstruct);
1771     Если (InstallConstructionFile.Len() >= FPlatformMisc::GetMaxPathLength())
1773       Вызывает UE_LOGF(LogBuildPatchServices, Error, "Could not create new file due to exceeding maximum path length %ls", *InstallConstructionFile)
1774       Вызывает InstallerError->SetError(EBuildPatchInstallError::PathLengthExceeded, PathLengthErrorCodes::InstallDirectory)
1775       Возвращает false
1778     Если (Configuration.bStageWithRawFilenames)
1780       Объявляет — FString StagedConstructionFile = InstallStagingDir / FileToConstruct;
1782       Если (StagedConstructionFile.Len() >= FPlatformMisc::GetMaxPathLength())
1784         Вызывает UE_LOGF(LogBuildPatchServices, Error, "Could not create new file due to exceeding maximum path length %ls", *StagedConstructionFile)
1785         Вызывает InstallerError->SetError(EBuildPatchInstallError::PathLengthExceeded, PathLengthErrorCodes::StagingDirectory)
1786         Возвращает false
1793 Объявляет — const bool bVerifyAllFiles = Configuration.VerifyMode == EVerifyMode::ShaVerifyAllFiles || Configuration.VerifyMode == EVerifyMode::FileSizeCheckAllFiles;
1794 Объявляет — const EFileOperationState UntouchedFileState = bVerifyAllFiles ? EFileOperationState::Installed : EFileOperationState::Complete;
1795 Перебор — for (const FString& TaggedFile : TaggedFiles)
1797   Если (!FilesToConstruct.Contains(TaggedFile))
1799     Вызывает FileOperationTracker->OnFileStateUpdate(TaggedFile, UntouchedFileState)
1804 Обновляет PreviousTotalDownloadRequired операцией += с CloudChunkSourceStatistics->GetDownloadedBytes()
1806 Вызывает CloudChunkSourceStatistics->OnRequiredDataUpdated(0)
1807 Вызывает CloudChunkSourceStatistics->OnReceivedDataUpdated(0)
1810 Объявляет — TSet<FString> DeDupedFilesToConstruct;
1811 Если (!Configuration.bStageWithRawFilenames)
1813   Объявляет — TSet<FSHAHash> FileShaReferences;
1814   Перебор — for (const FString& File : FilesToConstruct)
1816     Объявляет — const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(File);
1817     Если (NewFileManifest != nullptr && !FileShaReferences.Contains(NewFileManifest->SHA1Hash))
1819       Вызывает FileShaReferences.Add(NewFileManifest->SHA1Hash)
1820       Вызывает DeDupedFilesToConstruct.Add(File)
1826 Вызывает FileSystem->DeleteFile(*HddSpaceReservationFile)
1830 Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerialization(FChunkDataSerializationFactory::Create( FileSystem.Get(), Crypto.Get(), { EFeatureLevel::Latest, Configuration.EncryptionSecrets, FGuid() /* UE5 MERGE TODO : , CloudChunkSourceStatistics.Get()*/}));
1834 Объявляет — TUniquePtr<IChunkReferenceTracker> ChunkReferenceTracker(FChunkReferenceTrackerFactory::Create( ManifestSet.Get(), Configuration.bStageWithRawFilenames ? FilesToConstruct : DeDupedFilesToConstruct));
1837 Объявляет — TSet<FGuid> ReferencedChunks = ChunkReferenceTracker->GetReferencedChunks();
1840 Объявляет — TArray<FGuid> ChunkAccessOrderedList;
1841 Вызывает ChunkReferenceTracker->CopyOutOrderedUseList(ChunkAccessOrderedList)
1842 Объявляет — TUniquePtr<IConstructorChunkDbChunkSource> ChunkDbChunkSource(IConstructorChunkDbChunkSource::CreateChunkDbSource( BuildChunkDbSourceConfig(Configuration, DataStagingDir), FileSystem.Get(), ChunkAccessOrderedList, ChunkDataSerialization.Get(), ChunkDbChunkSourceStatistics.Get()));
1851 Объявляет — TUniquePtr<IConstructorInstallChunkSource> InstallChunkSource;
1853 Объявляет — TSet<FGuid> EmptySet;
1854 Если (!Configuration.bInstallToMemory)
1856   Вызывает InstallChunkSource.Reset(IConstructorInstallChunkSource::CreateInstallSource( FileSystem.Get(), InstallChunkSourceStatistics.Get(), InstallationInfo, ReferencedChunks, false, OldPerFileSubdirectories ))
1867 Объявляет — const TSet<FGuid>& ChunkDbChunksAvailable = ChunkDbChunkSource->GetAvailableChunks();
1868 Объявляет — const TSet<FGuid>& InstallChunksAvailable = InstallChunkSource.IsValid() ? InstallChunkSource->GetAvailableChunks() : EmptySet;
1870 Объявляет — TSet<FGuid> CloudChunks = ReferencedChunks.Difference(InstallChunksAvailable).Difference(ChunkDbChunksAvailable);
1871 Объявляет — TSet<FGuid> ChunkDbChunks = ReferencedChunks.Intersect(ChunkDbChunksAvailable);
1874 Объявляет — TSet<FGuid> InstallChunks = ReferencedChunks.Intersect(InstallChunksAvailable).Difference(ChunkDbChunksAvailable);
1876 Если (InstallChunks.Num() == 0)
1878   Вызывает InstallChunkSource.Reset()
1882 Вызывает InstallActionStatistics->CalculateChunkStatistics(InstallChunks)
1885 Объявляет — int32 DownloadChunkCount = CloudChunks.Num();
1886 Объявляет — TMap<FGuid, EConstructorChunkLocation> ChunkLocations;
1887 Объявляет — uint64 InstallBytes = 0;
1888 Объявляет — uint64 ChunkDbBytes = 0;
1889 Объявляет — uint64 CloudBytes = 0;
1891 Перебор — for (const FGuid& InstallChunk : InstallChunks)
1893   Вызывает ChunkLocations.Add(InstallChunk, EConstructorChunkLocation::Install)
1894   Обновляет InstallBytes операцией += с ManifestSet->GetDownloadSize(InstallChunk)
1896 Перебор — for (const FGuid& ChunkDbChunk : ChunkDbChunks)
1898   Вызывает ChunkLocations.Add(ChunkDbChunk, EConstructorChunkLocation::ChunkDb)
1899   Обновляет ChunkDbBytes операцией += с ManifestSet->GetDownloadSize(ChunkDbChunk)
1901 Перебор — for (const FGuid& CloudChunk : CloudChunks)
1903   Вызывает ChunkLocations.Add(CloudChunk, EConstructorChunkLocation::Cloud)
1904   Обновляет CloudBytes операцией += с ManifestSet->GetDownloadSize(CloudChunk)
1908 Вызывает FileOperationTracker->OnDataStateUpdate(ChunkDbChunks, EFileOperationState::PendingLocalChunkDbData)
1909 Вызывает FileOperationTracker->OnDataStateUpdate(InstallChunks, EFileOperationState::PendingLocalInstallData)
1910 Вызывает FileOperationTracker->OnDataStateUpdate(CloudChunks, EFileOperationState::PendingRemoteCloudData)
1913 Объявляет — TUniquePtr<IDownloadConnectionCount> DownloadConnectionCount(FDownloadConnectionCountFactory::Create(BuildConnectionCountConfig(), DownloadServiceStatistics.Get()));
1915 Объявляет — TUniquePtr<IConstructorCloudChunkSource> CloudChunkSource( IConstructorCloudChunkSource::CreateCloudSource( BuildConstructorCloudSourceConfig(Configuration), DownloadService.Get(), ChunkDataSerialization.Get(), DownloadConnectionCount.Get(), MessagePump.Get(), CloudChunkSourceStatistics.Get(), ManifestSet.Get()) );
1927 Объявляет — FFileConstructorConfig FCC;
1928 Записывает в FCC.bInstallToMemory значение Configuration.bInstallToMemory
1929 Записывает в FCC.bConstructInMemory значение Configuration.bConstructFilesInMemory
1930 Записывает в FCC.bSkipInitialDiskSizeCheck значение Configuration.bSkipInitialDiskSizeCheck
1931 Записывает в FCC.ConstructList значение (!Configuration.bStageWithRawFilenames ? DeDupedFilesToConstruct : FilesToConstruct).Array()
1932 Записывает в FCC.InstallDirectory значение Configuration.InstallDirectory
1933 Вызывает FPaths::NormalizeDirectoryName(FCC.InstallDirectory)
1934 Записывает в FCC.InstallMode значение Configuration.InstallMode
1935 Записывает в FCC.PerFileSubdirectories значение &NewPerFileSubdirectories
1936 Записывает в FCC.ManifestSet значение ManifestSet.Get()
1937 Записывает в FCC.MetaDirectory значение MetaStagingDir
1938 Записывает в FCC.SharedContext значение Configuration.SharedContext.Get()
1939 Записывает в FCC.StagingDirectory значение InstallStagingDir
1940 Записывает в FCC.bDeleteChunkDBFilesAfterUse значение Configuration.bDeleteChunkDbFilesAfterUse
1941 Записывает в FCC.BackingStoreDirectory значение DataStagingDir
1942 Записывает в FCC.SpawnAdditionalIOThreads значение Configuration.ConstructorSpawnAdditionalIOThreads
1943 Записывает в FCC.IOBufferSizeMB значение Configuration.ConstructorIOBufferSizeMB
1944 Записывает в FCC.IOBatchSizeMB значение Configuration.ConstructorIOBatchSizeMB
1945 Записывает в FCC.StallWhenFileSystemThrottled значение Configuration.ConstructorStallWhenFileSystemThrottled
1946 Записывает в FCC.DisableResumeBelowMB значение Configuration.ConstructorDisableResumeBelowMB
1947 Записывает в FCC.bUseSHA1StageFilenames значение !Configuration.bStageWithRawFilenames
1948 Записывает в FCC.bRejectSymlinks значение Configuration.bRejectSymlinks
1950 Объявляет — TUniquePtr<FBuildPatchFileConstructor> FileConstructor( new FBuildPatchFileConstructor( FCC, FileSystem.Get(), ChunkDbChunkSource.Get(), CloudChunkSource.Get(), InstallChunkSource.Get(), ChunkReferenceTracker.Get(), InstallerError.Get(), InstallerAnalytics.Get(), MessagePump.Get(), FileConstructorStatistics.Get(), MoveTemp(ChunkLocations) ) );
1966 Объявляет — FDelegateHandle OnBeforeDeleteFileHandle;
1967 Если (InstallChunkSource)
1969   Записывает в OnBeforeDeleteFileHandle значение FileConstructor->OnBeforeDeleteFile().AddLambda([this, &InstallChunkSource](const FString& FilePath) { FString BuildRelativeFilename = FilePath; BuildRelativeFilename.RemoveFromStart(Configuration.InstallDirectory); BuildRelativeFilename.RemoveFromStart(TEXT("/")); OldFilesRemovedBySystem.Add(BuildRelativeFilename); InstallChunkSource->OnBeforeDeleteFile(FilePath); })
1978 Объявляет — FDelegateHandle OnFileIsStagedHandle = FileConstructor->OnFileIsStaged().AddLambda([this](const FString& FilePath) { MessagePump->SendMessage(FInstallationFileAction{ FInstallationFileAction::EType::Staged, FilePath }); });
1983 Объявляет — FScopedControllables ScopedControllables(&ThreadLock, Controllables, bIsPaused, bShouldAbort);
1984 Вызывает ScopedControllables.Register(FileConstructor.Get())
1987 Если (!bHasCorruptFiles)
1989   Объявляет — FScopeLock Lock(&ThreadLock);
1990   Записывает в BuildStats.NumChunksRequired значение ReferencedChunks.Num()
1991   Записывает в BuildStats.ChunksQueuedForDownload значение CloudChunks.Num()
1992   Записывает в BuildStats.ChunksLocallyAvailable значение InstallChunks.Num()
1993   Записывает в BuildStats.ChunksInChunkDbs значение ChunkDbChunks.Num()
1994   Вызывает UE_LOGF(LogBPSInstallerConfig, Display, "Chunk Locations: Cloud %d (%ls bytes) Install %d (%ls bytes) ChunkDb %d (%ls bytes)", BuildStats.ChunksQueuedForDownload, *FText::AsNumber(CloudBytes).ToString(), BuildStats.ChunksLocallyAvailable, *FText::AsNumber(InstallBytes).ToString(), BuildStats.ChunksInChunkDbs, *FText::AsNumber(ChunkDbBytes).ToString())
2001 Объявляет — const bool bExclusivelyRepairing = ManifestSet->IsExclusivelyRepairing() && FilesToConstruct.Num() == 0;
2002 Объявляет — const float NumRequiredChunksFloat = ReferencedChunks.Num();
2003 Объявляет — const bool bHasFileAttributes = ManifestSet->HasFileAttributes();
2004 Объявляет — const float AttributesWeight = bHasFileAttributes ? bExclusivelyRepairing ? 1.0f / 50.0f : 1.0f / 20.0f : 0.0f;
2005 Объявляет — const float VerifyWeight = Configuration.VerifyMode == EVerifyMode::ShaVerifyAllFiles || Configuration.VerifyMode == EVerifyMode::ShaVerifyTouchedFiles ? 1.1f / 9.0f : 0.3f / 9.0f;
2006 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Downloading, 0.0f)
2007 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::MovingToInstall, 0.05f)
2008 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Installing, FilesToConstruct.Num() > 0 ? 1.0f : 0.0f)
2009 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::SettingAttributes, AttributesWeight)
2010 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::BuildVerification, VerifyWeight)
2013 Если (bExclusivelyRepairing)
2015   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Performing a repair operation")
2016   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Downloading, 1.0f)
2017   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, 1.0f)
2018   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 1.0f)
2022 Если (FilesToConstruct.Num() > 0)
2024   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
2025   Вызывает InitializeTimer.Stop()
2031 Объявляет — auto DLRateLambda = [&DownloadConnectionCount, &CloudChunkSource](uint64 NewDownloadRateLimitBps) { CloudChunkSource->SetDownloadBytesPerSecondLimit(NewDownloadRateLimitBps); DownloadConnectionCount->SetConnectionScaling(NewDownloadRateLimitBps == 0); };
2038 Объявляет — UE::TUniqueLock _(DownloadRateLimitLock);
2039 Записывает в DownloadRateUpdatedFn значение DLRateLambda
2043 Вызывает ConstructTimer.Start()
2044 Вызывает FileConstructor->Run()
2045 Вызывает ConstructTimer.Stop()
2046 Вызывает FileConstructor->OnFileIsStaged().Remove(OnFileIsStagedHandle)
2049 Объявляет — UE::TUniqueLock _(DownloadRateLimitLock);
2050 Вызывает DownloadRateUpdatedFn.Reset()
2053 Если (OnBeforeDeleteFileHandle.IsValid())
2055   Вызывает FileConstructor->OnBeforeDeleteFile().Remove(OnBeforeDeleteFileHandle)
2057 Объявляет — const bool bReportAnalytic = InstallerError->HasError() == false;
2058 Если (bReportAnalytic && bLastInstallIteration && InstallerAnalytics.IsValid() && FileConstructor->HasCorruptFiles())
2060   Вызывает InstallerAnalytics->RecordConstructionError({}, INDEX_NONE, TEXT("Serialised Verify Fail"))
2063 Вызывает UE_LOGF(LogBuildPatchServices, Log, "File construction complete")
2065 Если (Configuration.bInstallToMemory)
2067   Вызывает FileConstructor->GrabFilesInstalledToMemory(FilesInstalledToMemory)
2072 Объявляет — FScopeLock Lock(&ThreadLock);
2073 Записывает в BuildStats.ProcessRequiredDiskSpace значение FileConstructor->GetRequiredDiskSpace()
2074 Записывает в BuildStats.ProcessAvailableDiskSpace значение FileConstructor->GetAvailableDiskSpace()
2076 Объявляет — FBuildPatchFileConstructor::FBackingStoreStats BackingStoreStats = FileConstructor->GetBackingStoreStats();
2078 Записывает в BuildStats.DriveStorePeakBytes значение BackingStoreStats.DiskPeakUsageBytes
2079 Записывает в BuildStats.NumDriveStoreLoadFailures значение BackingStoreStats.DiskLoadFailureCount
2080 Записывает в BuildStats.NumDriveStoreLostChunks значение BackingStoreStats.DiskLostChunkCount
2081 Записывает в BuildStats.NumDriveStoreChunkLoads значение BackingStoreStats.DiskChunkLoadCount
2083 Записывает в BuildStats.MemoryStoreSizePeakBytes значение BackingStoreStats.MemoryPeakUsageBytes
2084 Записывает в BuildStats.MemoryStoreSizeLimitBytes значение BackingStoreStats.MemoryLimitBytes
2088 Вызывает Verifier->AddTouchedFiles(FilesToConstruct)
2092 Вызывает SetFinalInstallStats()
2094 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Staged install complete")
2095 Объявляет — const bool bReturnInstallationSuccess = !InstallerError->HasError();
2098 Если (bReturnInstallationSuccess)
2100   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
2101   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Resuming, 1.0f)
2102   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Downloading, 1.0f)
2103   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, 1.0f)
2104   Вызывает InitializeTimer.Stop()
2107 Возвращает bReturnInstallationSuccess
```

<a id="sym-1497408"></a>

## BuildPatchServices::FBuildPatchInstaller::RunInstallation::__anon7eb8a4080702

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1970 · function

```
BuildPatchServices::FBuildPatchInstaller::RunInstallation::__anon7eb8a4080702(const FString& FilePath)
```

Лямбда AST · строки 1970–1976

```
1969 Захват лямбды — [this, &InstallChunkSource]
1971 Объявляет — FString BuildRelativeFilename = FilePath;
1972 Вызывает BuildRelativeFilename.RemoveFromStart(Configuration.InstallDirectory)
1973 Вызывает BuildRelativeFilename.RemoveFromStart(TEXT("/"))
1974 Вызывает OldFilesRemovedBySystem.Add(BuildRelativeFilename)
1975 Вызывает InstallChunkSource->OnBeforeDeleteFile(FilePath)
```

<a id="sym-1497409"></a>

## BuildPatchServices::FBuildPatchInstaller::RunInstallation::__anon7eb8a4080802

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 1979 · function

```
BuildPatchServices::FBuildPatchInstaller::RunInstallation::__anon7eb8a4080802(const FString& FilePath)
```

Лямбда AST · строки 1979–1981

```
1978 Захват лямбды — [this]
1980 Вызывает MessagePump->SendMessage(FInstallationFileAction{ FInstallationFileAction::EType::Staged, FilePath })
```

<a id="sym-1497410"></a>

## BuildPatchServices::FBuildPatchInstaller::RunInstallation::__anon7eb8a4080902

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2032 · function

```
BuildPatchServices::FBuildPatchInstaller::RunInstallation::__anon7eb8a4080902(uint64 NewDownloadRateLimitBps)
```

Лямбда AST · строки 2032–2035

```
2031 Захват лямбды — [&DownloadConnectionCount, &CloudChunkSource]
2033 Вызывает CloudChunkSource->SetDownloadBytesPerSecondLimit(NewDownloadRateLimitBps)
2034 Вызывает DownloadConnectionCount->SetConnectionScaling(NewDownloadRateLimitBps == 0)
```

<a id="sym-1497411"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPreload

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2110 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunPreload()
```

AST · строки 2110–2384

```
2113 Вызывает InstallerError->ResetError(true /*bPreserveCancelled*/)
2116 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Starting Preload")
2119 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Resuming, 0.0f)
2120 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Downloading, 1.0f)
2121 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::Installing, 1.0f)
2122 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::MovingToInstall, 0.0f)
2123 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::SettingAttributes, 0.0f)
2124 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::BuildVerification, 0.0f)
2125 Вызывает BuildProgress.SetStateWeight(EBuildPatchState::RunningCustomUninstallAction, 0.0f)
2128 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Resuming, 1.0f)
2129 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 1.0f)
2130 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::SettingAttributes, 1.0f)
2131 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::BuildVerification, 1.0f)
2132 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::RunningCustomUninstallAction, 1.0f)
2136 Объявляет — TArray<FGuid> ReferencedChunks;
2137 Вызывает ManifestSet->GetReferencedChunks(ReferencedChunks)
2138 Вызывает Algo::Reverse(ReferencedChunks)
2141 Объявляет — int32 ChunkStoreMemorySize = 500;
2143 Вызывает GConfig->GetInt(TEXT("Portal.BuildPatch"), TEXT("ChunkStoreMemorySize"), ChunkStoreMemorySize, GEngineIni)
2145 Записывает в ChunkStoreMemorySize значение FMath::Clamp<int32>(ChunkStoreMemorySize, 64, 2048)
2147 Обновляет PreviousTotalDownloadRequired операцией += с CloudChunkSourceStatistics->GetDownloadedBytes()
2149 Вызывает CloudChunkSourceStatistics->OnRequiredDataUpdated(0)
2150 Вызывает CloudChunkSourceStatistics->OnReceivedDataUpdated(0)
2151 Записывает в bAreResultsEncrypted значение true
2155 Объявляет — TUniquePtr<IChunkDataSerialization> ChunkDataSerialization(FChunkDataSerializationFactory::Create( FileSystem.Get(), Crypto.Get(), { EFeatureLevel::Latest, Configuration.EncryptionSecrets, FGuid() /* UE5 MERGE TODO : , CloudChunkSourceStatistics.Get()*/ }));
2158 Объявляет — const TSet<FGuid> ReferencedChunksSet{ ReferencedChunks };
2161 Объявляет — const TSet<FGuid> AlreadyFetchedChunks = [&]() { TUniquePtr<IConstructorChunkDbChunkSource> ChunkDbChunkSource(IConstructorChunkDbChunkSource::CreateChunkDbSource( BuildChunkDbSourceConfig(Configuration, DataStagingDir), FileSystem.Get(), ReferencedChunks, ChunkDataSerialization.Get(), ChunkDbChunkSourceStatistics.Get())); return ChunkDbChunkSource->GetAvailableChunks(); }();
2171 Объявляет — const TSet<FGuid> InitialDownloadChunks = ReferencedChunksSet.Difference(AlreadyFetchedChunks);
2175 Объявляет — FScopeLock Lock(&ThreadLock);
2176 Записывает в BuildStats.NumChunksRequired значение ReferencedChunks.Num()
2177 Записывает в BuildStats.ChunksQueuedForDownload значение InitialDownloadChunks.Num()
2178 Записывает в BuildStats.ChunksLocallyAvailable значение AlreadyFetchedChunks.Num()
2179 Записывает в BuildStats.ChunksInChunkDbs значение AlreadyFetchedChunks.Num()
2183 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
2184 Вызывает FileConstructorStatistics->OnResumeCompleted()
2185 Вызывает InitializeTimer.Stop()
2188 Объявляет — TAtomic<bool> bChunkDbSuccess(true);
2189 Если (InitialDownloadChunks.Num() > 0)
2191   Объявляет — TArray<FGuid> OrderedRequiredChunks;
2192   Объявляет — TArray<FChunkDatabaseFile> ChunkDbFiles;
2193   Записывает в bChunkDbSuccess значение false
2195   Объявляет — const uint64 ChunkDbHeaderSize = ChunkDbHelpers::GetChunkDbHeaderSize();
2196   Объявляет — const uint64 PerEntryHeaderSize = ChunkDbHelpers::GetPerChunkEntryHeaderSize();
2197   Объявляет — const uint64 ChunkDbMaxSize = ConfigHelpers::LoadPreloadMaxChunkDbSize();
2198   Объявляет — uint64 RequiredDiskSpace = 0;
2199   Объявляет — uint64 AvailableFileSize = 0;
2200   Объявляет — int32 ChunkDbFileIdx = 0;
2201   Вызывает OrderedRequiredChunks.Reserve(ReferencedChunks.Num())
2202   Перебор — for (const FGuid& DataId : ReferencedChunks)
2204     Если (!AlreadyFetchedChunks.Contains(DataId))
2206       Вызывает OrderedRequiredChunks.Add(DataId)
2207       Объявляет — const uint64 DataSize = ManifestSet->GetDownloadSize(DataId) + PerEntryHeaderSize;
2208       Обновляет RequiredDiskSpace операцией += с DataSize
2209       Если (AvailableFileSize < DataSize)
2211         Записывает в ChunkDbFileIdx значение ChunkDbFiles.AddDefaulted()
2212         Записывает в AvailableFileSize значение ChunkDbMaxSize - ChunkDbHeaderSize
2213         Обновляет RequiredDiskSpace операцией += с ChunkDbHeaderSize
2216       Вызывает ChunkDbFiles[ChunkDbFileIdx].DataList.Add(DataId)
2217       Обновляет AvailableFileSize операцией -= с DataSize
2222   Объявляет — TArray<FString> PreExistingChunkDbs = ConfigHelpers::EnumeratePreloadChunkDbs(*DataStagingDir);
2226   Объявляет — const int32 NumDigitsForParts = FString::Printf(TEXT("%d"), ChunkDbFiles.Num() + PreExistingChunkDbs.Num()).Len();
2227   Цикл — for (ChunkDbFileIdx = 0; ChunkDbFileIdx < ChunkDbFiles.Num(); ++ChunkDbFileIdx)
2229     Записывает в ChunkDbFiles[ChunkDbFileIdx].DatabaseFilename значение DataStagingDir / FString::Printf(TEXT("clouddata.part%0*d.chunkdb"), NumDigitsForParts, ChunkDbFileIdx + 1 + PreExistingChunkDbs.Num())
2234   Объявляет — FScopeLock Lock(&ThreadLock);
2235   Записывает в BuildStats.NumFilesInBuild значение PreExistingChunkDbs.Num() + ChunkDbFiles.Num()
2236   Записывает в BuildStats.NumFilesOutdated значение ChunkDbFiles.Num()
2240   Объявляет — const TOptional<FileConstructorHelpers::FDiskSpaceInfo> DiskSpaceInfo = FileConstructorHelpers::GetRemainingDiskSpace(Configuration.InstallDirectory, RequiredDiskSpace);
2241   Если (!DiskSpaceInfo.IsSet() || !DiskSpaceInfo->bHaveSufficientFreeSpace)
2243     Вызывает UE_LOGF(LogBuildPatchServices, Display, "Preload: Initial Disk Sizes: Required: %ls Available: %ls", *FormatNumber(RequiredDiskSpace), DiskSpaceInfo.IsSet() ? *FormatNumber(DiskSpaceInfo->AvailableDiskSpace) : TEXT("<failed>"))
2244     Вызывает InstallerError->SetError( EBuildPatchInstallError::OutOfDiskSpace, PreExistingChunkDbs.Num() > 0 ? DiskSpaceErrorCodes::DuringInstallation : DiskSpaceErrorCodes::InitialSpaceCheck, 0, BuildPatchServices::GetDiskSpaceMessage(Configuration.InstallDirectory, RequiredDiskSpace, DiskSpaceInfo.IsSet() ? DiskSpaceInfo->AvailableDiskSpace : 0))
2249     Записывает в bChunkDbSuccess значение false
2251   Иначе
2253     Вызывает ConstructTimer.Start()
2255     Объявляет — TUniquePtr<IDownloadConnectionCount> DownloadConnectionCount(FDownloadConnectionCountFactory::Create(BuildConnectionCountConfig(), DownloadServiceStatistics.Get()));
2256     Объявляет — TUniquePtr<IChunkReferenceTracker> ChunkReferenceTracker(FChunkReferenceTrackerFactory::Create(OrderedRequiredChunks));
2257     Объявляет — TUniquePtr<IChunkEvictionPolicy> MemoryEvictionPolicy(FChunkEvictionPolicyFactory::Create( ChunkReferenceTracker.Get()));
2259     Объявляет — TUniquePtr<IMemoryChunkStoreStatistics> MemoryChunkStoreStatistics(FMemoryChunkStoreStatisticsFactory::Create(FileOperationTracker.Get()));
2260     Объявляет — TUniquePtr<IMemoryChunkStore> CloudChunkStore(FMemoryChunkStoreFactory::Create( ChunkStoreMemorySize, MemoryEvictionPolicy.Get(), nullptr, MemoryChunkStoreStatistics.Get(), ChunkReferenceTracker.Get()));
2266     Объявляет — FCloudSourceConfig CloudSourceConfig = BuildCloudSourceConfig();
2267     Объявляет — TUniquePtr<ICloudChunkSource> CloudChunkSource(FCloudChunkSourceFactory::Create( MoveTemp(CloudSourceConfig), Platform.Get(), CloudChunkStore.Get(), DownloadService.Get(), ChunkReferenceTracker.Get(), ChunkDataSerialization.Get(), MessagePump.Get(), InstallerError.Get(), DownloadConnectionCount.Get(), CloudChunkSourceStatistics.Get(), ManifestSet.Get(), InitialDownloadChunks));
2282     Объявляет — FEvent* CompletionTrigger = FPlatformProcess::GetSynchEventFromPool(true);
2283     Объявляет — FChunkDbWriterConfig ChunkDbWriterConfig(ChunkDbFiles);
2284     Записывает в ChunkDbWriterConfig.bUseTempFile значение false
2285     Записывает в ChunkDbWriterConfig.HeaderUpdateFrequency значение 5.0f
2286     Записывает в ChunkDbWriterConfig.bReserialise значение false
2287     Записывает в ChunkDbWriterConfig.bDeleteFilesOnFailure значение false
2288     Записывает в ChunkDbWriterConfig.bCallbackOnMainThread значение false
2289     Объявляет — TUniquePtr<IChunkDatabaseWriter> ChunkDatabaseWriter(FChunkDatabaseWriterFactory::Create( ChunkDbWriterConfig, CloudChunkSource.Get(), FileSystem.Get(), InstallerError.Get(), ChunkReferenceTracker.Get(), ChunkDataSerialization.Get(), FileConstructorStatistics.Get(), [this](float Progress) { BuildProgress.SetStateProgress(EBuildPatchState::Installing, Progress); }, [&bChunkDbSuccess, CompletionTrigger](bool bInSuccess) { bChunkDbSuccess = bInSuccess; CompletionTrigger->Trigger(); }));
2301     Объявляет — FScopedControllables ScopedControllables(&ThreadLock, Controllables, bIsPaused, bShouldAbort);
2302     Вызывает ScopedControllables.Register(CloudChunkSource.Get())
2303     Вызывает ScopedControllables.Register(ChunkDatabaseWriter.Get())
2308     Объявляет — auto DLRateLambda = [&DownloadConnectionCount, &CloudChunkSource](uint64 NewDownloadRateLimitBps) { CloudChunkSource->SetDownloadBytesPerSecondLimit(NewDownloadRateLimitBps); DownloadConnectionCount->SetConnectionScaling(NewDownloadRateLimitBps == 0); };
2316     Объявляет — UE::TUniqueLock _(DownloadRateLimitLock);
2317     Записывает в DownloadRateUpdatedFn значение DLRateLambda
2321     Вызывает CompletionTrigger->Wait()
2322     Вызывает FPlatformProcess::ReturnSynchEventToPool(CompletionTrigger)
2323     Вызывает ConstructTimer.Stop()
2326     Объявляет — UE::TUniqueLock _(DownloadRateLimitLock);
2327     Вызывает DownloadRateUpdatedFn.Reset()
2333   Объявляет — FScopeLock Lock(&ThreadLock);
2334   Записывает в BuildStats.NumFilesConstructed значение FileConstructorStatistics->GetFilesConstructed()
2335   Записывает в BuildStats.ProcessRequiredDiskSpace значение RequiredDiskSpace
2336   Записывает в BuildStats.ProcessAvailableDiskSpace значение DiskSpaceInfo.IsSet() ? DiskSpaceInfo->AvailableDiskSpace : 0
2340   Вызывает SetFinalInstallStats()
2343 Если (!bChunkDbSuccess)
2346   Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::UnknownFail)
2348 Иначе
2351   Объявляет — TArray<FString> AllChunkDbs = ConfigHelpers::EnumeratePreloadChunkDbs(*DataStagingDir);
2352   Объявляет — uint64 ChunkDbSize = 0;
2353   Перебор — for (const FString& ChunkDbFile : AllChunkDbs)
2355     Объявляет — int64 FileSize = 0;
2356     Вызывает FileSystem->GetFileSize(*ChunkDbFile, FileSize)
2357     Обновляет ChunkDbSize операцией += с FileSize
2359   Объявляет — TSet<FString> ExpectedFiles;
2360   Вызывает ManifestSet->GetExpectedFiles(ExpectedFiles)
2361   Объявляет — const uint64 InstallSize = ManifestSet->GetTotalNewFileSize(ExpectedFiles);
2362   Если (InstallSize > ChunkDbSize)
2364     Объявляет — const uint64 ReserveSize = InstallSize - ChunkDbSize;
2365     Вызывает FileSystem->SetFileSize(*HddSpaceReservationFile, ReserveSize)
2370 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Preload complete")
2371 Объявляет — const bool bReturnPreloadSuccess = !InstallerError->HasError();
2374 Если (bReturnPreloadSuccess)
2376   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Initializing, 1.0f)
2377   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Resuming, 1.0f)
2378   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Downloading, 1.0f)
2379   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, 1.0f)
2380   Вызывает InitializeTimer.Stop()
2383 Возвращает bReturnPreloadSuccess
```

<a id="sym-1497412"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080a02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2162 · function

```
BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080a02()
```

Лямбда AST · строки 2162–2170

```
2161 Захват лямбды — [&]
2163 Объявляет — TUniquePtr<IConstructorChunkDbChunkSource> ChunkDbChunkSource(IConstructorChunkDbChunkSource::CreateChunkDbSource( BuildChunkDbSourceConfig(Configuration, DataStagingDir), FileSystem.Get(), ReferencedChunks, ChunkDataSerialization.Get(), ChunkDbChunkSourceStatistics.Get()));
2169 Возвращает ChunkDbChunkSource->GetAvailableChunks()
```

<a id="sym-1497413"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080b02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2297 · function

```
BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080b02(float Progress)
```

Лямбда AST · строки 2297–2297

```
2297 Захват лямбды — [this]
2297 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::Installing, Progress)
```

<a id="sym-1497414"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080c02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2298 · function

```
BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080c02(bool bInSuccess)
```

Лямбда AST · строки 2298–2298

```
2298 Захват лямбды — [&bChunkDbSuccess, CompletionTrigger]
2298 Записывает в bChunkDbSuccess значение bInSuccess
2298 Вызывает CompletionTrigger->Trigger()
```

<a id="sym-1497415"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080d02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2309 · function

```
BuildPatchServices::FBuildPatchInstaller::RunPreload::__anon7eb8a4080d02(uint64 NewDownloadRateLimitBps)
```

Лямбда AST · строки 2309–2312

```
2308 Захват лямбды — [&DownloadConnectionCount, &CloudChunkSource]
2310 Вызывает CloudChunkSource->SetDownloadBytesPerSecondLimit(NewDownloadRateLimitBps)
2311 Вызывает DownloadConnectionCount->SetConnectionScaling(NewDownloadRateLimitBps == 0)
```

<a id="sym-1497416"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPrerequisites

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2386 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunPrerequisites()
```

AST · строки 2386–2397

```
2388 Объявляет — TUniquePtr<IMachineConfig> MachineConfig(FMachineConfigFactory::Create(LocalMachineConfigFile, true));
2389 Объявляет — TUniquePtr<IPrerequisites> Prerequisites(FPrerequisitesFactory::Create( MachineConfig.Get(), InstallerAnalytics.Get(), InstallerError.Get(), FileSystem.Get(), Platform.Get()));
2396 Возвращает Prerequisites->RunPrereqs(ManifestSet.Get(), Configuration, InstallStagingDir, BuildProgress)
```

<a id="sym-1497417"></a>

## BuildPatchServices::FBuildPatchInstaller::SetFinalInstallStats

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2399 · function

```
void BuildPatchServices::FBuildPatchInstaller::SetFinalInstallStats()
```

AST · строки 2399–2425

```
2401 Объявляет — FScopeLock Lock(&ThreadLock);
2402 Записывает в BuildStats.NumChunksDownloaded значение DownloadServiceStatistics->GetNumSuccessfulChunkDownloads()
2403 Записывает в BuildStats.NumFailedDownloads значение DownloadServiceStatistics->GetNumFailedChunkDownloads()
2404 Записывает в BuildStats.NumBadDownloads значение CloudChunkSourceStatistics->GetNumCorruptChunkDownloads()
2405 Записывает в BuildStats.NumAbortedDownloads значение CloudChunkSourceStatistics->GetNumAbortedChunkDownloads()
2406 Записывает в BuildStats.OverallRequestSuccessRate значение CloudChunkSourceStatistics->GetDownloadSuccessRate()
2407 Записывает в BuildStats.NumChunksRecycled значение InstallChunkSourceStatistics->GetNumSuccessfulChunkRecycles()
2408 Записывает в BuildStats.NumChunksReadFromChunkDbs значение ChunkDbChunkSourceStatistics->GetNumSuccessfulLoads()
2409 Записывает в BuildStats.NumRecycleFailures значение InstallChunkSourceStatistics->GetNumFailedChunkRecycles()
2410 Записывает в BuildStats.NumChunkDbChunksFailed значение ChunkDbChunkSourceStatistics->GetNumFailedLoads()
2411 Объявляет — TArray<float> HealthTimers = CloudChunkSourceStatistics->GetDownloadHealthTimers();
2412 Записывает в BuildStats.ExcellentDownloadHealthTime значение HealthTimers[(int32)EBuildPatchDownloadHealth::Excellent]
2413 Записывает в BuildStats.GoodDownloadHealthTime значение HealthTimers[(int32)EBuildPatchDownloadHealth::Good]
2414 Записывает в BuildStats.OkDownloadHealthTime значение HealthTimers[(int32)EBuildPatchDownloadHealth::OK]
2415 Записывает в BuildStats.PoorDownloadHealthTime значение HealthTimers[(int32)EBuildPatchDownloadHealth::Poor]
2416 Записывает в BuildStats.DisconnectedDownloadHealthTime значение HealthTimers[(int32)EBuildPatchDownloadHealth::Disconnected]
2417 Записывает в BuildStats.ActiveRequestCountPeak значение CloudChunkSourceStatistics->GetPeakRequestCount()
2418 Записывает в BuildStats.ActiveRequestCountAvg значение CloudChunkSourceStatistics->GetAvgRequestCount()
2419 Объявляет — const FString UserId = FPlatformMisc::GetEpicAccountId();
2420 Объявляет — const FString Variant = Experiments::GetVariant(Experiments::DownloadSpeed(), UserId);
2421 Записывает в BuildStats.ExperimentName значение FString(Experiments::DownloadSpeed().ExperimentName)
2422 Записывает в BuildStats.ExerimentVariantName значение *Variant
2423 Записывает в BuildStats.TotalDecryptTime значение CloudChunkSourceStatistics->GetTotalDecryptTime()
2424 Записывает в BuildStats.CloudDirectoryStats значение CloudChunkSourceStatistics->GetCloudDirectoryStats()
```

<a id="sym-1497418"></a>

## BuildPatchServices::FParallelCleanUpDirectoryEnumerator::FParallelCleanUpDirectoryEnumerator

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2430 · function

```
BuildPatchServices::FParallelCleanUpDirectoryEnumerator::FParallelCleanUpDirectoryEnumerator(const FString & InRootDirectory)
```

AST · строки 2430–2430

```
2430 Инициализирует — : RootDirectory(InRootDirectory)
2430 Пустое тело функции.
```

<a id="sym-1497419"></a>

## BuildPatchServices::FParallelCleanUpDirectoryEnumerator::Visit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2432 · function

```
bool BuildPatchServices::FParallelCleanUpDirectoryEnumerator::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 2432–2454

```
2434 Если (bIsDirectory)
2436   Объявляет — FString Directory = FilenameOrDirectory;
2437   Вызывает DirectoryFutures.Enqueue(Async(EAsyncExecution::ThreadPool, [this, Directory = MoveTemp(Directory)]() { struct FEmptyDirVisitor : public IPlatformFile::FDirectoryVisitor { // Once visited means either a folder or a file exists inside of the dir virtual bool Visit(const TCHAR*, bool) override { return false; } }; static FEmptyDirVisitor EmptyDirVisitor; if (IFileManager::Get().IterateDirectory(*Directory, EmptyDirVisitor)) { return Directory; } IFileManager::Get().IterateDirectory(*Directory, *this); return FString(); }))
2453 Возвращает true
```

<a id="sym-1497420"></a>

## BuildPatchServices::FParallelCleanUpDirectoryEnumerator::Visit::__anon7eb8a4080e02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2438 · function

```
BuildPatchServices::FParallelCleanUpDirectoryEnumerator::Visit::__anon7eb8a4080e02()
```

Лямбда AST · строки 2438–2451

```
2437 Захват лямбды — [this, Directory = MoveTemp(Directory)]
2439 Операция — struct FEmptyDirVisitor : public IPlatformFile::FDirectoryVisitor { // Once visited means either a folder or a file exists inside of the dir virtual bool Visit(const TCHAR*, bool) override { return false; } }
2444 Объявляет — static FEmptyDirVisitor EmptyDirVisitor;
2445 Если (IFileManager::Get().IterateDirectory(*Directory, EmptyDirVisitor))
2447   Возвращает Directory
2449 Вызывает IFileManager::Get().IterateDirectory(*Directory, *this)
2450 Возвращает FString()
```

<a id="sym-1497421"></a>

## BuildPatchServices::FParallelCleanUpDirectoryEnumerator::Visit::__anon7eb8a4080e02::FEmptyDirVisitor::Visit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2442 · function

```
bool BuildPatchServices::FParallelCleanUpDirectoryEnumerator::Visit::__anon7eb8a4080e02::FEmptyDirVisitor::Visit(const TCHAR *,bool)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2442–2442

```
2442 Возвращает false
```

<a id="sym-1497422"></a>

## BuildPatchServices::FParallelCleanUpDirectoryEnumerator::GetCleanUpFolders

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2456 · function

```
void BuildPatchServices::FParallelCleanUpDirectoryEnumerator::GetCleanUpFolders(TSet<FString> & Results)
```

AST · строки 2456–2467

```
2458 Объявляет — TFuture<FString> Future;
2459 Цикл с условием — while (DirectoryFutures.Dequeue(Future))
2461   Объявляет — FString Dir = Future.Get();
2462   Если (!Dir.IsEmpty())
2464     Вызывает Results.Add(MoveTemp(Dir))
```

<a id="sym-1497423"></a>

## BuildPatchServices::FParallelCleanUpDirectoryEnumerator::IsSlashOrBackslash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2471 · function

```
bool BuildPatchServices::FParallelCleanUpDirectoryEnumerator::IsSlashOrBackslash(TCHAR C)
```

AST · строки 2471–2474

```
2473 Возвращает C == TEXT('/') || C == TEXT('\\')
```

<a id="sym-1497424"></a>

## BuildPatchServices::CleanupEmptyDirectoriesImpl

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2481 · function

```
void BuildPatchServices::CleanupEmptyDirectoriesImpl(const FString & RootDirectory,TSet<FString> HandledFolders={})
```

AST · строки 2481–2507

```
2483 Объявляет — TSet<FString> CleanUpFolders;
2484 Объявляет — FParallelCleanUpDirectoryEnumerator DirectoryEnumerator(RootDirectory);
2485 Вызывает IFileManager::Get().IterateDirectory(*RootDirectory, DirectoryEnumerator)
2486 Вызывает DirectoryEnumerator.GetCleanUpFolders(CleanUpFolders)
2488 Записывает в CleanUpFolders значение CleanUpFolders.Difference(HandledFolders)
2490 Перебор — for (const FString& FolderToDelete : CleanUpFolders)
2492   Ветка препроцессора — #if PLATFORM_MAC
2494     Вызывает IFileManager::Get().Delete(*(FolderToDelete / TEXT(".DS_Store")), false, true)
2497   Объявляет — bool bDeleteSuccess = IFileManager::Get().DeleteDirectory(*FolderToDelete, false, true);
2498   Объявляет — const uint32 LastError = FPlatformMisc::GetLastError();
2499   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Deleted Empty Folder (%u,%u) %ls", bDeleteSuccess ? 1 : 0, LastError, *FolderToDelete)
2500   Вызывает HandledFolders.Add(FolderToDelete)
2503 Если (CleanUpFolders.Num() > 0)
2505   Вызывает CleanupEmptyDirectoriesImpl(RootDirectory, MoveTemp(HandledFolders))
```

<a id="sym-1497425"></a>

## BuildPatchServices::FBuildPatchInstaller::CleanupEmptyDirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2509 · function

```
void BuildPatchServices::FBuildPatchInstaller::CleanupEmptyDirectories(const FString & RootDirectory)
```

Передаёт управление CleanupEmptyDirectoriesImpl с аргументами RootDirectory. Сам вызов записан как отдельная инструкция.

AST · строки 2509–2512

```
2511 Вызывает CleanupEmptyDirectoriesImpl(RootDirectory)
```

<a id="sym-1497426"></a>

## BuildPatchServices::FBuildPatchInstaller::FilterToExistingFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2514 · function

```
void BuildPatchServices::FBuildPatchInstaller::FilterToExistingFiles(const FString & RootDirectory,const TMap<FString,FString> & PerFileSubdirectories,TSet<FString> & Files,bool bResolveInstallationFileName)
```

AST · строки 2514–2526

```
2516 Цикл — for (auto FilesIt = Files.CreateIterator(); FilesIt; ++FilesIt)
2518   Объявляет — const FString DiskFileName = bResolveInstallationFileName ? FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, PerFileSubdirectories, *FilesIt) : (RootDirectory / *FilesIt);
2521   Если (!FileSystem->FileExists(*DiskFileName))
2523     Вызывает FilesIt.RemoveCurrent()
```

<a id="sym-1497427"></a>

## BuildPatchServices::FBuildPatchInstaller::RemoveFileWithRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2528 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RemoveFileWithRetries(const FString & FullFilename,uint32 & ErrorCode)
```

AST · строки 2528–2548

```
2530 Объявляет — int32 DeleteRetries = ConfigHelpers::NumFileMoveRetries();
2531 Объявляет — bool bDeleteSuccess = false;
2532 Записывает в ErrorCode значение 0
2533 Цикл с условием — while (DeleteRetries >= 0 && !bDeleteSuccess)
2535   Записывает в bDeleteSuccess значение FileSystem->DeleteFile(*FullFilename)
2536   Записывает в ErrorCode значение FPlatformMisc::GetLastError()
2537   Если (!bDeleteSuccess && (--DeleteRetries) >= 0)
2539     Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Failed to delete file %ls (%d), retying after 0.5 sec..", *FullFilename, ErrorCode)
2540     Вызывает FPlatformProcess::Sleep(0.5f)
2543 Если (!bDeleteSuccess)
2545   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to delete file %ls (%d), installer will exit.", *FullFilename, ErrorCode)
2547 Возвращает bDeleteSuccess
```

<a id="sym-1497428"></a>

## BuildPatchServices::FBuildPatchInstaller::RelocateFileWithRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2550 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RelocateFileWithRetries(const FString & ToFullFilename,const FString & FromFullFilename,uint32 & RenameErrorCode,uint32 & CopyErrorCode)
```

AST · строки 2550–2591

```
2552 Объявляет — int32 RelocateRetries = ConfigHelpers::NumFileMoveRetries();
2553 Объявляет — bool bRelocateSuccess = false;
2554 Записывает в RenameErrorCode значение 0
2555 Записывает в CopyErrorCode значение 0
2556 Цикл с условием — while (RelocateRetries >= 0 && !bRelocateSuccess)
2558   Объявляет — const bool bIsDirectory = FileSystem->DirectoryExists(*ToFullFilename);
2559   Если (bIsDirectory)
2561     Объявляет — const bool bDeleteDirSuccess = FileSystem->DeleteDirectoryRecursively(*ToFullFilename);
2562     Если (!bDeleteDirSuccess)
2564       Объявляет — const uint32 ErrorCode = FPlatformMisc::GetLastError();
2565       Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Failed to delete directory %ls (%d), trying move anyway..", *ToFullFilename, ErrorCode)
2568   Записывает в bRelocateSuccess значение FileSystem->MoveFile(*ToFullFilename, *FromFullFilename)
2569   Записывает в RenameErrorCode значение FPlatformMisc::GetLastError()
2570   Если (!bRelocateSuccess)
2572     Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Failed to move file %ls (%d), trying copy..", *FromFullFilename, RenameErrorCode)
2573     Записывает в bRelocateSuccess значение FileSystem->CopyFile(*ToFullFilename, *FromFullFilename)
2574     Записывает в CopyErrorCode значение FPlatformMisc::GetLastError()
2575     Если (bRelocateSuccess)
2577       Вызывает FileSystem->DeleteFile(*FromFullFilename)
2579     Иначе
2579       Если ((--RelocateRetries) >= 0)
2581         Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Failed to copy too (%d), retying after 0.5 sec..", CopyErrorCode)
2582         Вызывает FPlatformProcess::Sleep(0.5f)
2586 Если (!bRelocateSuccess)
2588   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to relocated file %ls (%d-%d), installer will exit.", *FromFullFilename, RenameErrorCode, CopyErrorCode)
2590 Возвращает bRelocateSuccess
```

<a id="sym-1497429"></a>

## BuildPatchServices::FBuildPatchInstaller::CopyFileWithRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2593 · function

```
bool BuildPatchServices::FBuildPatchInstaller::CopyFileWithRetries(const FString & ToFullFilename,const FString & FromFullFilename,uint32 & CopyErrorCode)
```

AST · строки 2593–2613

```
2595 Объявляет — int32 RelocateRetries = ConfigHelpers::NumFileMoveRetries();
2596 Объявляет — bool bRelocateSuccess = false;
2597 Записывает в CopyErrorCode значение 0
2598 Цикл с условием — while (RelocateRetries >= 0 && !bRelocateSuccess)
2600   Записывает в bRelocateSuccess значение FileSystem->CopyFile(*ToFullFilename, *FromFullFilename)
2601   Записывает в CopyErrorCode значение FPlatformMisc::GetLastError()
2602   Если (!bRelocateSuccess && (--RelocateRetries) >= 0)
2604     Вызывает UE_LOGF(LogBuildPatchServices, Warning, "Failed to copy file %ls (%d), retying after 0.5 sec..", *FromFullFilename, CopyErrorCode)
2605     Вызывает FPlatformProcess::Sleep(0.5f)
2608 Если (!bRelocateSuccess)
2610   Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to copy file %ls (%d), installer will exit.", *FromFullFilename, CopyErrorCode)
2612 Возвращает bRelocateSuccess
```

<a id="sym-1497430"></a>

## BuildPatchServices::FBuildPatchInstaller::RunCustomUninstallAction

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2615 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunCustomUninstallAction()
```

AST · строки 2615–2636

```
2617 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::RunningCustomUninstallAction, 0.0f)
2619 Объявляет — const bool bSkipThisStep = Configuration.InstallMode == EInstallMode::PrereqOnly || InstallerError->HasError() || InstallerError->IsCancelled();
2623 Если (bSkipThisStep)
2625   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Skipping custom uninstall action")
2626   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::RunningCustomUninstallAction, 1.0f)
2627   Возвращает true
2630 Вызывает UninstallActionTimer.Start()
2631 Объявляет — TUniquePtr<ICustomUninstallAction> CustomUninstallAction(FCustomUninstallActionFactory::Create(InstallerError.Get(), FileSystem.Get(), Platform.Get()));
2632 Объявляет — bool bRunSuccessfull = CustomUninstallAction->RunAction(ManifestSet.Get(), Configuration, InstallStagingDir, BuildProgress);
2633 Вызывает UninstallActionTimer.Stop()
2635 Возвращает bRunSuccessfull
```

<a id="sym-1497431"></a>

## BuildPatchServices::FBuildPatchInstaller::RunBackupAndMove

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2638 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunBackupAndMove()
```

AST · строки 2638–2881

```
2640 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 0.0f)
2642 Объявляет — bool bRunBackupAndMoveSuccess = true;
2643 Если (Configuration.InstallMode == EInstallMode::StageFiles || (bFirstInstallIteration && Configuration.InstallMode == EInstallMode::PrereqOnly) || ManifestSet->IsExclusivelyVerifying() || bAreResultsEncrypted || Configuration.bInstallToMemory)
2649   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Skipping backup and stage relocation")
2650   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 1.0f)
2652 Иначе
2654   Вызывает MoveFromStageTimer.Start()
2655   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Running backup and stage relocation")
2657   Записывает в bRunBackupAndMoveSuccess значение InstallerError->HasError() == false
2658   Если (bRunBackupAndMoveSuccess)
2661     Объявляет — TSet<FString> FilesToRelocate;
2662     Вызывает ManifestSet->GetExpectedFiles(FilesToRelocate)
2665     Объявляет — TSet<FString> SymlinksToCreate;
2666     Цикл — for (auto FilesIt = FilesToRelocate.CreateIterator(); FilesIt; ++FilesIt)
2668       Объявляет — const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(**FilesIt);
2669       Если (FileManifest != nullptr && !FileManifest->SymlinkTarget.IsEmpty())
2671         Вызывает SymlinksToCreate.Add(*FilesIt)
2672         Вызывает FilesIt.RemoveCurrent()
2676     Объявляет — TMap<FSHAHash, uint32> FileHashToCountMap;
2677     Если (!Configuration.bStageWithRawFilenames)
2680       Цикл — for (auto FilesIt = FilesToRelocate.CreateIterator(); FilesIt; ++FilesIt)
2682         Если (const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(**FilesIt))
2684           Объявляет — FString FileToRelocateHashStringValue = GetSHA1Filename(*FileManifest);
2686           Если (!FileSystem->FileExists(*(InstallStagingDir / *FileToRelocateHashStringValue)))
2688             Вызывает FilesIt.RemoveCurrent()
2689             Переходит к следующей итерации — continue;
2693           Операция — FileHashToCountMap.FindOrAdd(FileManifest->SHA1Hash)++
2697     Иначе
2699       Вызывает FilterToExistingFiles(InstallStagingDir, NewPerFileSubdirectories, FilesToRelocate, false)
2701     Вызывает FilesToRelocate.Sort(TLess<FString>())
2704     Объявляет — TSet<FString> FilesToRemove;
2705     Вызывает ManifestSet->GetRemovableFiles(FilesToRemove)
2707     Вызывает FilterToExistingFiles(Configuration.InstallDirectory, OldPerFileSubdirectories, FilesToRemove, true)
2708     Вызывает FilesToRemove.Sort(TLess<FString>())
2711     Объявляет — float NumOperationsFloat = FilesToRelocate.Num() + FilesToRemove.Num() + SymlinksToCreate.Num();
2712     Объявляет — float PerformedOperationsFloat = 0;
2715     Вызывает ThreadLock.Lock()
2716     Записывает в BuildStats.NumFilesToRemove значение FilesToRemove.Num()
2717     Вызывает ThreadLock.Unlock()
2719     Если (NumOperationsFloat > 0.0f)
2721       Вызывает UE_LOGF(LogBuildPatchServices, Log, "Create MM")
2722       Объявляет — TUniquePtr<FArchive> MoveMarkerFile = FileSystem->CreateFileWriter(*PreviousMoveMarker, EWriteFlags::EvenIfReadOnly);
2726     Цикл — for (auto FileToRemove = FilesToRemove.CreateConstIterator(); FileToRemove && !InstallerError->HasError(); ++FileToRemove)
2728       Вызывает BackupFileIfNecessary(*FileToRemove, OldPerFileSubdirectories)
2729       Объявляет — const FString FullFilename = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, OldPerFileSubdirectories, *FileToRemove);
2730       Объявляет — uint32 ErrorCode = 0;
2731       Объявляет — bool bDeleteSuccess = RemoveFileWithRetries(FullFilename, ErrorCode);
2732       Если (bDeleteSuccess)
2734         Вызывает MessagePump->SendMessage(FInstallationFileAction{ FInstallationFileAction::EType::Removed, *FileToRemove })
2736       Иначе
2738         Вызывает InstallerError->SetError(EBuildPatchInstallError::MoveFileToInstall, MoveErrorCodes::DeleteOldFileFailed, ErrorCode)
2739         Записывает в bRunBackupAndMoveSuccess значение false
2740         Выходит из ближайшего цикла или switch — break;
2742       Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, PerformedOperationsFloat / NumOperationsFloat)
2743       Обновляет PerformedOperationsFloat операцией += с 1.0f
2747     Цикл — for (auto FileToRelocate = FilesToRelocate.CreateConstIterator(); FileToRelocate && !InstallerError->HasError(); ++FileToRelocate)
2749       Объявляет — const FString DestFilename = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, NewPerFileSubdirectories, *FileToRelocate);
2750       Объявляет — const bool bOldDirectoryExists = FileSystem->DirectoryExists(*DestFilename);
2751       Объявляет — const bool bOldFileExists = FileSystem->FileExists(*DestFilename);
2752       Если (bOldDirectoryExists)
2754         Вызывает CleanupEmptyDirectories(DestFilename)
2756       Если (bOldFileExists)
2758         Вызывает BackupFileIfNecessary(*FileToRelocate, NewPerFileSubdirectories)
2759         Объявляет — uint32 ErrorCode = 0;
2760         Объявляет — bool bDeleteSuccess = RemoveFileWithRetries(DestFilename, ErrorCode);
2761         Если (!bDeleteSuccess)
2763           Вызывает InstallerError->SetError(EBuildPatchInstallError::MoveFileToInstall, MoveErrorCodes::DeletePrevFileFailed, ErrorCode)
2764           Записывает в bRunBackupAndMoveSuccess значение false
2765           Выходит из ближайшего цикла или switch — break;
2768       Объявляет — uint32 RenameErrorCode = 0;
2769       Объявляет — uint32 CopyErrorCode = 0;
2771       Объявляет — bool bRelocateSuccess = false;
2773       Если (!Configuration.bStageWithRawFilenames)
2775         Если (const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(*FileToRelocate))
2777           Объявляет — FString FileHashStringValue = GetSHA1Filename(*FileManifest);
2779           Объявляет — const FString SrcFilename = InstallStagingDir / *FileHashStringValue;
2784           Объявляет — uint32* Count = FileHashToCountMap.Find(FileManifest->SHA1Hash);
2785           Если (*Count == 1)
2787             Записывает в bRelocateSuccess значение RelocateFileWithRetries(DestFilename, SrcFilename, RenameErrorCode, CopyErrorCode)
2789           Иначе
2791             Записывает в bRelocateSuccess значение CopyFileWithRetries(DestFilename, SrcFilename, CopyErrorCode)
2792             Записывает в *Count значение *Count - 1
2795         Иначе
2797           Вызывает UE_LOGF(LogBuildPatchServices, Error, "Unable to find a manifest for a file %ls", **FileToRelocate)
2800       Иначе
2802         Объявляет — const FString SrcFilename = InstallStagingDir / *FileToRelocate;
2803         Записывает в bRelocateSuccess значение RelocateFileWithRetries(DestFilename, SrcFilename, RenameErrorCode, CopyErrorCode)
2806       Если (bRelocateSuccess)
2808         Вызывает FilesInstalled.Add(*FileToRelocate)
2809         Вызывает FileOperationTracker->OnFileStateUpdate(*FileToRelocate, EFileOperationState::Installed)
2810         Объявляет — FInstallationFileAction::EType Action = OldFilesRemovedBySystem.Contains(*FileToRelocate) || bOldFileExists ? FInstallationFileAction::EType::Updated : FInstallationFileAction::EType::Added;
2811         Вызывает MessagePump->SendMessage(FInstallationFileAction{ Action, *FileToRelocate })
2813       Иначе
2815         Объявляет — FString ErrorString = FString::Printf(TEXT("%s-%u-%u"), MoveErrorCodes::StageToInstall, RenameErrorCode, CopyErrorCode);
2816         Вызывает InstallerError->SetError(EBuildPatchInstallError::MoveFileToInstall, (RenameErrorCode != 0 || CopyErrorCode != 0) ? *ErrorString : MoveErrorCodes::StageToInstall)
2817         Записывает в bRunBackupAndMoveSuccess значение false
2818         Выходит из ближайшего цикла или switch — break;
2820       Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, PerformedOperationsFloat / NumOperationsFloat)
2821       Обновляет PerformedOperationsFloat операцией += с 1.0f
2825     Цикл — for (auto SymlinkToCreate = SymlinksToCreate.CreateConstIterator(); SymlinkToCreate && !InstallerError->HasError(); ++SymlinkToCreate)
2827       Объявляет — const FString SymlinkFilename = Configuration.InstallDirectory / *SymlinkToCreate;
2829       Объявляет — const bool bOldFileExists = FileSystem->FileExists(*SymlinkFilename);
2830       Если (bOldFileExists)
2832         Объявляет — uint32 ErrorCode = 0;
2833         Объявляет — bool bDeleteSuccess = RemoveFileWithRetries(SymlinkFilename, ErrorCode);
2834         Если (!bDeleteSuccess)
2836           Вызывает InstallerError->SetError(EBuildPatchInstallError::MoveFileToInstall, MoveErrorCodes::DeletePrevFileFailed, ErrorCode)
2837           Записывает в bRunBackupAndMoveSuccess значение false
2838           Выходит из ближайшего цикла или switch — break;
2842       Объявляет — bool bCreateSuccess = false;
2843       Объявляет — uint32 ErrorCode = 0;
2845       Объявляет — const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(*SymlinkToCreate);
2846       Вызывает FileSystem->MakeDirectory(*FPaths::GetPath(SymlinkFilename))
2848       Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
2849         Вызывает unlink(TCHAR_TO_UTF8(*SymlinkFilename))
2850         Записывает в bCreateSuccess значение symlink(TCHAR_TO_UTF8(*FileManifest->SymlinkTarget), TCHAR_TO_UTF8(*SymlinkFilename)) == 0
2851         Записывает в ErrorCode значение errno
2854       Если (!bCreateSuccess)
2857         Вызывает InstallerError->SetError(EBuildPatchInstallError::FileConstructionFail, ConstructionErrorCodes::SymlinkCreateFail, ErrorCode)
2858         Записывает в bRunBackupAndMoveSuccess значение false
2859         Выходит из ближайшего цикла или switch — break;
2862       Вызывает FilesInstalled.Add(*SymlinkToCreate)
2863       Вызывает FileOperationTracker->OnFileStateUpdate(*SymlinkToCreate, EFileOperationState::Installed)
2864       Объявляет — FInstallationFileAction::EType Action = OldFilesRemovedBySystem.Contains(*SymlinkToCreate) || bOldFileExists ? FInstallationFileAction::EType::Updated : FInstallationFileAction::EType::Added;
2865       Вызывает MessagePump->SendMessage(FInstallationFileAction{ Action, *SymlinkToCreate })
2867       Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, PerformedOperationsFloat / NumOperationsFloat)
2868       Обновляет PerformedOperationsFloat операцией += с 1.0f
2871     Записывает в bRunBackupAndMoveSuccess значение bRunBackupAndMoveSuccess && (InstallerError->HasError() == false)
2872     Если (bRunBackupAndMoveSuccess)
2874       Вызывает BuildProgress.SetStateProgress(EBuildPatchState::MovingToInstall, 1.0f)
2877   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Relocation complete %d", bRunBackupAndMoveSuccess ? 1 : 0)
2878   Вызывает MoveFromStageTimer.Stop()
2880 Возвращает bRunBackupAndMoveSuccess
```

<a id="sym-1497432"></a>

## BuildPatchServices::FBuildPatchInstaller::RunFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2883 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunFileAttributes()
```

AST · строки 2883–2904

```
2885 Если (ManifestSet->IsExclusivelyVerifying() || bAreResultsEncrypted || Configuration.bInstallToMemory)
2887   Возвращает true
2891 Объявляет — FString EmptyString;
2892 Объявляет — const FString& OptionalStageDirectory = Configuration.InstallMode == EInstallMode::StageFiles ? InstallStagingDir : EmptyString;
2895 Вызывает FileAttributesTimer.Start()
2896 Объявляет — TUniquePtr<IFileAttribution> Attributes(FFileAttributionFactory::Create(FileSystem.Get(), ManifestSet.Get(), FilesToConstruct, Configuration.InstallDirectory, OptionalStageDirectory, &BuildProgress, NewPerFileSubdirectories));
2897 Объявляет — FScopedControllables ScopedControllables(&ThreadLock, Controllables, bIsPaused, bShouldAbort);
2898 Вызывает ScopedControllables.Register(Attributes.Get())
2899 Вызывает Attributes->ApplyAttributes()
2900 Вызывает FileAttributesTimer.Stop()
2903 Возвращает true
```

<a id="sym-1497433"></a>

## BuildPatchServices::FBuildPatchInstaller::RunVerification

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 2906 · function

```
bool BuildPatchServices::FBuildPatchInstaller::RunVerification(TArray<FString> & CorruptFiles)
```

AST · строки 2906–3022

```
2908 Если (Configuration.bInstallToMemory)
2912   Возвращает true
2916 Если (bAreResultsEncrypted)
2918   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Verify stage skipping due to preloading encrypted data.")
2919   Вызывает BuildProgress.SetStateProgress(EBuildPatchState::BuildVerification, 1.0f)
2920   Возвращает true
2924 Объявляет — static FCriticalSection SingletonFunctionLockCS;
2925 Объявляет — const bool bShouldLock = !Configuration.bAllowConcurrentExecution;
2926 Если (bShouldLock)
2928   Вызывает SingletonFunctionLockCS.Lock()
2931 Вызывает VerifyTimer.Start()
2932 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::BuildVerification, 0.0f)
2935 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Verifying install")
2936 Вызывает CorruptFiles.Empty()
2939 Объявляет — EVerifyResult VerifyResult = Verifier->Verify(CorruptFiles);
2940 Объявляет — bool bVerifySuccessful = VerifyResult == EVerifyResult::Success;
2941 Если (!bVerifySuccessful)
2943   Если (VerifyResult == EVerifyResult::Aborted)
2945     Вызывает UE_LOGF(LogBuildPatchServices, Error, "User aborted verification")
2946     Вызывает InstallerError->SetError(EBuildPatchInstallError::UserCanceled, UserCancelErrorCodes::UserRequested)
2948   Иначе
2950     Вызывает UE_LOGF(LogBuildPatchServices, Error, "Build verification failed on %u file(s)", CorruptFiles.Num())
2951     Вызывает InstallerError->SetError(EBuildPatchInstallError::BuildVerifyFail, InstallerHelpers::GetVerifyErrorCode(VerifyResult))
2954 Объявляет — TMap<EVerifyError, int32> VerifyErrorCounts = VerifierStatistics->GetVerifyErrorCounts();
2955 Перебор — for (const TPair<EVerifyError, int32>& VerifyErrorCount : VerifyErrorCounts)
2957   Объявляет — const int32 CachedCount = CachedVerifyErrorCounts.FindRef(VerifyErrorCount.Key);
2958   Если (CachedCount < VerifyErrorCount.Value)
2960     Вызывает InstallerHelpers::LogAdditionalVerifyErrors(VerifyErrorCount.Key, VerifyErrorCount.Value - CachedCount)
2963 Записывает в CachedVerifyErrorCounts значение MoveTemp(VerifyErrorCounts)
2965 Вызывает BuildProgress.SetStateProgress(EBuildPatchState::BuildVerification, 1.0f)
2968 Если (!InstallerError->IsCancelled())
2970   Перебор — for (const FString& CorruptFile : CorruptFiles)
2973     Объявляет — FString StagedFilenameToUse;
2974     Если (!Configuration.bStageWithRawFilenames)
2976       Объявляет — const FFileManifest* FileManifest = ManifestSet->GetNewFileManifest(CorruptFile);
2977       Если (FileManifest == nullptr)
2979         Вызывает UE_LOGF(LogBuildPatchServices, Error, "Can't get manifest for file %ls", *CorruptFile)
2980         Переходит к следующей итерации — continue;
2983       Записывает в StagedFilenameToUse значение GetSHA1Filename(*FileManifest)
2985     Иначе
2987       Записывает в StagedFilenameToUse значение CorruptFile
2991     Объявляет — FString StagingPathToUse = InstallStagingDir / StagedFilenameToUse;
2992     Если (!FileSystem->DeleteFile(*StagingPathToUse))
2994       Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
2995       Вызывает UE_LOGF(LogBuildPatchServices, Error, "Failed to delete corrupted file %ls with error code %d", *StagingPathToUse, ErrorCode)
2996       Вызывает InstallerError->SetError(EBuildPatchInstallError::BuildVerifyFail, VerifyErrorCodes::DeleteCorruptedFileFailed, ErrorCode)
2997       Записывает в bVerifySuccessful значение false
3001     Если (Configuration.InstallMode != EInstallMode::StageFiles)
3003       Объявляет — FString InstalledFile = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, NewPerFileSubdirectories, CorruptFile);
3004       Если (FileSystem->FileExists(*InstalledFile))
3006         Вызывает BackupFileIfNecessary(CorruptFile, NewPerFileSubdirectories, true)
3007         Вызывает FileSystem->DeleteFile(*InstalledFile)
3008         Вызывает OldFilesRemovedBySystem.Add(CorruptFile)
3014 Вызывает UE_LOGF(LogBuildPatchServices, Log, "Verify stage complete %d", bVerifySuccessful ? 1 : 0)
3016 Вызывает VerifyTimer.Stop()
3017 Если (bShouldLock)
3019   Вызывает SingletonFunctionLockCS.Unlock()
3021 Возвращает bVerifySuccessful
```

<a id="sym-1497434"></a>

## BuildPatchServices::FBuildPatchInstaller::BackupFileIfNecessary

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3024 · function

```
bool BuildPatchServices::FBuildPatchInstaller::BackupFileIfNecessary(const FString & Filename,const TMap<FString,FString> & PerFileSubdirectories,bool bDiscoveredByVerification)
```

AST · строки 3024–3082

```
3026 Объявляет — const FString InstalledFilename = FBuildPatchUtils::ResolveInstallationFileName(Configuration.InstallDirectory, PerFileSubdirectories, Filename);
3027 Объявляет — const FString BackupFilename = Configuration.BackupDirectory / Filename;
3028 Объявляет — const bool bBackupOriginals = !Configuration.BackupDirectory.IsEmpty();
3030 Если (!bBackupOriginals)
3032   Возвращает true
3035 Объявляет — const bool bInstalledFileExists = FPlatformFileManager::Get().GetPlatformFile().FileExists(*InstalledFilename);
3036 Если (!bInstalledFileExists)
3038   Возвращает true
3041 Объявляет — const bool bAlreadyBackedUp = FPlatformFileManager::Get().GetPlatformFile().FileExists(*BackupFilename);
3042 Если (bAlreadyBackedUp)
3044   Возвращает true
3047 Объявляет — const bool bAlreadyInstalled = FilesInstalled.Contains(Filename);
3048 Если (bAlreadyInstalled)
3050   Возвращает true
3054 Если (bDiscoveredByVerification && !OutdatedFiles.Contains(Filename))
3056   Возвращает IFileManager::Get().Move(*BackupFilename, *InstalledFilename, true, true, true)
3058 Объявляет — bool bUserEditedFile = bDiscoveredByVerification;
3059 Объявляет — const bool bCheckFileChanges = !bDiscoveredByVerification;
3060 Если (bCheckFileChanges)
3062   Объявляет — const FFileManifest* OldFileManifest = ManifestSet->GetCurrentFileManifest(Filename);
3063   Объявляет — const FFileManifest* NewFileManifest = ManifestSet->GetNewFileManifest(Filename);
3064   Объявляет — const int64 InstalledFilesize = IFileManager::Get().FileSize(*InstalledFilename);
3065   Объявляет — const int64 OriginalFileSize = OldFileManifest ? OldFileManifest->FileSize : INDEX_NONE;
3066   Объявляет — const int64 NewFileSize = NewFileManifest ? NewFileManifest->FileSize : INDEX_NONE;
3067   Объявляет — const FSHAHash HashZero;
3068   Объявляет — const FSHAHash& HashOld = OldFileManifest ? OldFileManifest->SHA1Hash : HashZero;
3069   Объявляет — const FSHAHash& HashNew = NewFileManifest ? NewFileManifest->SHA1Hash : HashZero;
3070   Объявляет — const bool bFileSizeDiffers = OriginalFileSize != InstalledFilesize && NewFileSize != InstalledFilesize;
3071   Записывает в bUserEditedFile значение bFileSizeDiffers || FBuildPatchUtils::VerifyFile(FileSystem.Get(), InstalledFilename, HashOld, HashNew) == 0
3074 Объявляет — const bool bNeedBackup = bUserEditedFile;
3075 Объявляет — bool bBackupSuccess = true;
3076 Если (bNeedBackup)
3078   Вызывает UE_LOGF(LogBuildPatchServices, Log, "Backing up %ls", *Filename)
3079   Записывает в bBackupSuccess значение IFileManager::Get().Move(*BackupFilename, *InstalledFilename, true, true, true)
3081 Возвращает bBackupSuccess
```

<a id="sym-1497435"></a>

## BuildPatchServices::FBuildPatchInstaller::CleanupThread

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3084 · function

```
void BuildPatchServices::FBuildPatchInstaller::CleanupThread()
```

AST · строки 3084–3088

```
3086 Вызывает Configuration.SharedContext->ReleaseThread(Thread)
3087 Записывает в Thread значение nullptr
```

<a id="sym-1497436"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeed

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3090 · function

```
double BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeed() const
```

AST · строки 3090–3094

```
3092 Объявляет — const bool bThrottlingEnabled = DownloadRateLimitBps != 0;
3093 Возвращает DownloadSpeedRecorder->GetAverageSpeed(ConfigHelpers::DownloadSpeedAverageTime(bThrottlingEnabled), bThrottlingEnabled)
```

<a id="sym-1497437"></a>

## BuildPatchServices::FBuildPatchInstaller::GetTotalDownloadRequired

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3096 · function

```
int64 BuildPatchServices::FBuildPatchInstaller::GetTotalDownloadRequired() const
```

AST · строки 3096–3099

```
3098 Возвращает CloudChunkSourceStatistics->GetRequiredDownloadSize() + PreviousTotalDownloadRequired
```

<a id="sym-1497438"></a>

## BuildPatchServices::FBuildPatchInstaller::GetTotalDownloaded

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3101 · function

```
int64 BuildPatchServices::FBuildPatchInstaller::GetTotalDownloaded() const
```

Возвращает результат DownloadServiceStatistics->GetBytesDownloaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3101–3104

```
3103 Возвращает DownloadServiceStatistics->GetBytesDownloaded()
```

<a id="sym-1497439"></a>

## BuildPatchServices::FBuildPatchInstaller::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3106 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsComplete() const
```

AST · строки 3106–3109

```
3108 Возвращает !bIsRunning && bIsInited
```

<a id="sym-1497440"></a>

## BuildPatchServices::FBuildPatchInstaller::IsCanceled

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3111 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsCanceled() const
```

Возвращает результат InstallerError->IsCancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3111–3114

```
3113 Возвращает InstallerError->IsCancelled()
```

<a id="sym-1497441"></a>

## BuildPatchServices::FBuildPatchInstaller::IsPaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3116 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsPaused() const
```

AST · строки 3116–3120

```
3118 Объявляет — FScopeLock Lock(&ThreadLock);
3119 Возвращает bIsPaused
```

<a id="sym-1497442"></a>

## BuildPatchServices::FBuildPatchInstaller::IsResumable

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3122 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsResumable() const
```

AST · строки 3122–3130

```
3124 Объявляет — FScopeLock Lock(&ThreadLock);
3125 Если (BuildStats.FailureType == EBuildPatchInstallError::PathLengthExceeded)
3127   Возвращает false
3129 Возвращает !BuildStats.ProcessSuccess
```

<a id="sym-1497443"></a>

## BuildPatchServices::FBuildPatchInstaller::IsUpdate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3132 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsUpdate() const
```

AST · строки 3132–3142

```
3134 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
3136   Если (InstallerAction.IsUpdate())
3138     Возвращает true
3141 Возвращает false
```

<a id="sym-1497444"></a>

## BuildPatchServices::FBuildPatchInstaller::IsRepair

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3144 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsRepair() const
```

AST · строки 3144–3154

```
3146 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
3148   Если (InstallerAction.IsRepair())
3150     Возвращает true
3153 Возвращает false
```

<a id="sym-1497445"></a>

## BuildPatchServices::FBuildPatchInstaller::IsVerifyOnly

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3156 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsVerifyOnly() const
```

AST · строки 3156–3166

```
3158 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
3160   Если (InstallerAction.IsVerifyOnly())
3162     Возвращает true
3165 Возвращает false
```

<a id="sym-1497446"></a>

## BuildPatchServices::FBuildPatchInstaller::IsUninstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3168 · function

```
bool BuildPatchServices::FBuildPatchInstaller::IsUninstall() const
```

AST · строки 3168–3178

```
3170 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
3172   Если (!InstallerAction.IsUninstall())
3174     Возвращает false
3177 Возвращает true
```

<a id="sym-1497447"></a>

## BuildPatchServices::FBuildPatchInstaller::CompletedSuccessfully

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3180 · function

```
bool BuildPatchServices::FBuildPatchInstaller::CompletedSuccessfully() const
```

AST · строки 3180–3183

```
3182 Возвращает IsComplete() && bSuccess
```

<a id="sym-1497448"></a>

## BuildPatchServices::FBuildPatchInstaller::HasError

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3185 · function

```
bool BuildPatchServices::FBuildPatchInstaller::HasError() const
```

AST · строки 3185–3193

```
3187 Объявляет — FScopeLock Lock(&ThreadLock);
3188 Если (BuildStats.FailureType == EBuildPatchInstallError::UserCanceled)
3190   Возвращает false
3192 Возвращает !BuildStats.ProcessSuccess
```

<a id="sym-1497449"></a>

## BuildPatchServices::FBuildPatchInstaller::GetErrorType

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3195 · function

```
EBuildPatchInstallError BuildPatchServices::FBuildPatchInstaller::GetErrorType() const
```

AST · строки 3195–3199

```
3197 Объявляет — FScopeLock Lock(&ThreadLock);
3198 Возвращает BuildStats.FailureType
```

<a id="sym-1497450"></a>

## BuildPatchServices::FBuildPatchInstaller::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3201 · function

```
FString BuildPatchServices::FBuildPatchInstaller::GetErrorCode() const
```

AST · строки 3201–3205

```
3203 Объявляет — FScopeLock Lock(&ThreadLock);
3204 Возвращает BuildStats.ErrorCode
```

<a id="sym-1497451"></a>

## BuildPatchServices::FBuildPatchInstaller::GetFilesInstalledToMemory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3207 · function

```
TMap<FString,TArray64<uint8>> & BuildPatchServices::FBuildPatchInstaller::GetFilesInstalledToMemory()
```

Границы Ctags · строки 3207–3210

```
3209 Возвращает FilesInstalledToMemory
```

<a id="sym-1497452"></a>

## BuildPatchServices::FBuildPatchInstaller::SetPerFileSubdirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3212 · function

```
void BuildPatchServices::FBuildPatchInstaller::SetPerFileSubdirectories(TMap<FString,FString> && InOldPerFileSubdirectories,TMap<FString,FString> && InNewPerFileSubdirectories)
```

AST · строки 3212–3216

```
3214 Записывает в NewPerFileSubdirectories значение MoveTemp(InNewPerFileSubdirectories)
3215 Записывает в OldPerFileSubdirectories значение MoveTemp(InOldPerFileSubdirectories)
```

<a id="sym-1497453"></a>

## BuildPatchServices::FBuildPatchInstaller::GetPercentageText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3219 · function

```
FText BuildPatchServices::FBuildPatchInstaller::GetPercentageText() const
```

AST · строки 3219–3236

```
3221 Объявляет — static const FText PleaseWait = NSLOCTEXT("BuildPatchInstaller", "BuildPatchInstaller_GenericProgress", "Please Wait");
3223 Объявляет — FScopeLock Lock(&ThreadLock);
3225 Объявляет — float Progress = GetUpdateProgress() * 100.0f;
3226 Если (Progress <= 0.0f)
3228   Возвращает PleaseWait
3231 Объявляет — FNumberFormattingOptions PercentFormattingOptions;
3232 Записывает в PercentFormattingOptions.MaximumFractionalDigits значение 0
3233 Записывает в PercentFormattingOptions.MinimumFractionalDigits значение 0
3235 Возвращает FText::AsPercent(GetUpdateProgress(), &PercentFormattingOptions)
```

<a id="sym-1497454"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3239 · function

```
FText BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedText() const
```

AST · строки 3239–3263

```
3241 Объявляет — static const FText DownloadSpeedFormat = NSLOCTEXT("BuildPatchInstaller", "BuildPatchInstaller_DownloadSpeedFormat", "{Current} / {Total} ({Speed}/sec)");
3243 Объявляет — FScopeLock Lock(&ThreadLock);
3244 Объявляет — FText SpeedDisplayedText;
3245 Объявляет — double DownloadSpeed = GetDownloadSpeed();
3246 Объявляет — double InitialDownloadSize = GetTotalDownloadRequired();
3247 Объявляет — double TotalDownloaded = GetTotalDownloaded();
3248 Если (DownloadSpeed >= 0)
3250   Объявляет — FNumberFormattingOptions FormattingOptions;
3251   Записывает в FormattingOptions.MaximumFractionalDigits значение 1
3252   Записывает в FormattingOptions.MinimumFractionalDigits значение 1
3254   Объявляет — FFormatNamedArguments Args;
3255   Вызывает Args.Add(TEXT("Speed"), FText::AsMemory(DownloadSpeed, &FormattingOptions))
3256   Вызывает Args.Add(TEXT("Total"), FText::AsMemory(InitialDownloadSize, &FormattingOptions))
3257   Вызывает Args.Add(TEXT("Current"), FText::AsMemory(TotalDownloaded, &FormattingOptions))
3259   Возвращает FText::Format(DownloadSpeedFormat, Args)
3262 Возвращает FText()
```

<a id="sym-1497455"></a>

## BuildPatchServices::FBuildPatchInstaller::GetState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3265 · function

```
EBuildPatchState BuildPatchServices::FBuildPatchInstaller::GetState() const
```

Возвращает результат BuildProgress.GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3265–3268

```
3267 Возвращает BuildProgress.GetState()
```

<a id="sym-1497456"></a>

## BuildPatchServices::FBuildPatchInstaller::GetStatusText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3271 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText BuildPatchServices::FBuildPatchInstaller::GetStatusText() const
```

AST · строки 3271–3274

```
3273 Возвращает BuildPatchServices::StateToText(GetState())
```

<a id="sym-1497457"></a>

## BuildPatchServices::FBuildPatchInstaller::GetUpdateProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3277 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS float BuildPatchServices::FBuildPatchInstaller::GetUpdateProgress() const
```

Возвращает результат BuildProgress.GetProgress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3277–3280

```
3279 Возвращает BuildProgress.GetProgress()
```

<a id="sym-1497458"></a>

## BuildPatchServices::FBuildPatchInstaller::GetBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3282 · function

```
FBuildInstallStats BuildPatchServices::FBuildPatchInstaller::GetBuildStatistics() const
```

AST · строки 3282–3296

```
3284 Объявляет — FScopeLock Lock(&ThreadLock);
3285 Объявляет — FBuildInstallStats CurrentStats(BuildStats);
3287 Если (!IsComplete())
3289   Записывает в CurrentStats.AverageDownloadSpeed значение DownloadSpeedRecorder->GetAverageSpeed(TNumericLimits<float>::Max())
3290   Записывает в CurrentStats.PeakDownloadSpeed значение DownloadSpeedRecorder->GetPeakSpeed()
3291   Записывает в CurrentStats.NumChunksDownloaded значение DownloadServiceStatistics->GetNumSuccessfulChunkDownloads()
3292   Записывает в CurrentStats.NumFailedDownloads значение DownloadServiceStatistics->GetNumFailedChunkDownloads()
3295 Возвращает CurrentStats
```

<a id="sym-1497459"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3298 · function

```
EBuildPatchDownloadHealth BuildPatchServices::FBuildPatchInstaller::GetDownloadHealth() const
```

Возвращает результат CloudChunkSourceStatistics->GetDownloadHealth без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3298–3301

```
3300 Возвращает CloudChunkSourceStatistics->GetDownloadHealth()
```

<a id="sym-1497460"></a>

## BuildPatchServices::FBuildPatchInstaller::GetErrorText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3303 · function

```
FText BuildPatchServices::FBuildPatchInstaller::GetErrorText() const
```

Возвращает результат InstallerError->GetErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3303–3306

```
3305 Возвращает InstallerError->GetErrorText()
```

<a id="sym-1497461"></a>

## BuildPatchServices::FBuildPatchInstaller::CancelInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3308 · function

```
void BuildPatchServices::FBuildPatchInstaller::CancelInstall()
```

AST · строки 3308–3326

```
3310 Вызывает InstallerError->SetError(EBuildPatchInstallError::UserCanceled, UserCancelErrorCodes::UserRequested)
3313 Если (IsPaused())
3315   Вызывает TogglePauseInstall()
3319 Вызывает ThreadLock.Lock()
3320 Записывает в bShouldAbort значение true
3321 Перебор — for (IControllable* Controllable : Controllables)
3323   Вызывает Controllable->Abort()
3325 Вызывает ThreadLock.Unlock()
```

<a id="sym-1497462"></a>

## BuildPatchServices::FBuildPatchInstaller::TogglePauseInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3328 · function

```
bool BuildPatchServices::FBuildPatchInstaller::TogglePauseInstall()
```

AST · строки 3328–3358

```
3330 Объявляет — FScopeLock Lock(&ThreadLock);
3332 Объявляет — const bool bShouldBePaused = !bIsPaused && !InstallerError->HasError();
3333 Если (bIsPaused)
3336   Вызывает ProcessPausedTimer.Stop()
3338 Иначе
3338   Если (bShouldBePaused)
3341     Вызывает ProcessPausedTimer.Start()
3343 Записывает в bIsPaused значение bShouldBePaused
3345 Перебор — for (IControllable* Controllable : Controllables)
3347   Вызывает Controllable->SetPaused(bShouldBePaused)
3350 Вызывает ConstructTimer.SetPause(bIsPaused)
3351 Вызывает UninstallActionTimer.SetPause(bIsPaused)
3352 Вызывает MoveFromStageTimer.SetPause(bIsPaused)
3353 Вызывает FileAttributesTimer.SetPause(bIsPaused)
3354 Вызывает VerifyTimer.SetPause(bIsPaused)
3355 Вызывает CleanUpTimer.SetPause(bIsPaused)
3356 Вызывает ProcessActiveTimer.SetPause(bIsPaused)
3357 Возвращает bShouldBePaused
```

<a id="sym-1497463"></a>

## BuildPatchServices::FBuildPatchInstaller::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3360 · function

```
void BuildPatchServices::FBuildPatchInstaller::RegisterMessageHandler(FMessageHandler * MessageHandler)
```

AST · строки 3360–3365

```
3362 Вызывает check(IsInGameThread())
3363 Вызывает check(MessageHandler != nullptr)
3364 Вызывает MessagePump->RegisterMessageHandler(MessageHandler)
```

<a id="sym-1497464"></a>

## BuildPatchServices::FBuildPatchInstaller::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3367 · function

```
void BuildPatchServices::FBuildPatchInstaller::UnregisterMessageHandler(FMessageHandler * MessageHandler)
```

AST · строки 3367–3371

```
3369 Вызывает check(IsInGameThread())
3370 Вызывает MessagePump->UnregisterMessageHandler(MessageHandler)
```

<a id="sym-1497465"></a>

## BuildPatchServices::FBuildPatchInstaller::ExecuteCompleteDelegate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3373 · function

```
void BuildPatchServices::FBuildPatchInstaller::ExecuteCompleteDelegate()
```

AST · строки 3373–3398

```
3376 Вызывает check(IsInGameThread())
3377 Вызывает check(IsComplete())
3380 Объявляет — FScopeLock Lock(&ThreadLock);
3381 Записывает в BuildStats.FinalDownloadSpeed значение GetDownloadSpeed()
3382 Записывает в BuildStats.AverageDownloadSpeed значение DownloadSpeedRecorder->GetAverageSpeed(TNumericLimits<float>::Max())
3383 Записывает в BuildStats.PeakDownloadSpeed значение DownloadSpeedRecorder->GetPeakSpeed()
3384 Записывает в BuildStats.AverageDiskReadSpeed значение DiskReadSpeedRecorder->GetAverageSpeed(TNumericLimits<float>::Max())
3385 Записывает в BuildStats.PeakDiskReadSpeed значение DiskReadSpeedRecorder->GetPeakSpeed()
3386 Записывает в BuildStats.AverageDiskWriteSpeed значение DiskWriteSpeedRecorder->GetAverageSpeed(TNumericLimits<float>::Max())
3387 Записывает в BuildStats.PeakDiskWriteSpeed значение DiskWriteSpeedRecorder->GetPeakSpeed()
3388 Записывает в BuildStats.TotalDownloadedData значение DownloadServiceStatistics->GetBytesDownloaded()
3389 Записывает в BuildStats.TotalReadData значение InstallChunkSourceStatistics->GetBytesRead()
3390 Обновляет BuildStats.TotalReadData операцией += с VerifierStatistics->GetBytesVerified()
3391 Записывает в BuildStats.TotalWrittenData значение FileConstructorStatistics->GetBytesConstructed()
3392 Записывает в BuildStats.NumFilesConstructed значение FileConstructorStatistics->GetFilesConstructed()
3393 Записывает в BuildStats.TheoreticalDownloadTime значение BuildStats.AverageDownloadSpeed > 0 ? BuildStats.TotalDownloadedData / BuildStats.AverageDownloadSpeed : 0
3394 Вызывает InstallerHelpers::LogBuildStatInfo(BuildStats, SessionId)
3397 Вызывает CompleteDelegate.ExecuteIfBound(AsShared())
```

<a id="sym-1497466"></a>

## BuildPatchServices::FBuildPatchInstaller::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.cpp, строка 3400 · function

```
void BuildPatchServices::FBuildPatchInstaller::PumpMessages()
```

AST · строки 3400–3404

```
3402 Вызывает check(IsInGameThread())
3403 Вызывает MessagePump->PumpMessages()
```

<a id="sym-1497467"></a>

## BuildPatchServices::FBuildPatchInstaller::FBuildPatchInstaller

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 256 · prototype

```
BuildPatchServices::FBuildPatchInstaller::FBuildPatchInstaller(FBuildInstallerConfiguration Configuration,TMultiMap<FString,FBuildPatchAppManifestRef> InstallationInfo,const FString & LocalMachineConfigFile,TSharedPtr<IAnalyticsProvider> Analytics,FBuildPatchInstallerDelegate StartDelegate,FBuildPatchInstallerDelegate CompleteDelegate)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497372)

Комментарий исходника

```
Constructor takes configuration and dependencies.
@param Configuration             The installer configuration structure.
@param InstallationInfo          Map of locally installed apps for use as chunk sources.
@param LocalMachineConfigFile    Filename for the local machine's config. This is used for per-machine configuration rather than shipped or user config.
@param Analytics                 Optionally valid ptr to an analytics provider for sending events.
@param StartDelegate             Delegate for when the process has started.
@param CompleteDelegate          Delegate for when the process has completed.
```

<a id="sym-1497468"></a>

## BuildPatchServices::FBuildPatchInstaller::~FBuildPatchInstaller

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 261 · prototype

```
BuildPatchServices::FBuildPatchInstaller::~FBuildPatchInstaller()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497374)

Комментарий исходника

```
Default Destructor, will delete the allocated Thread.
```

<a id="sym-1497469"></a>

## BuildPatchServices::FBuildPatchInstaller::Run

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 264 · prototype

```
uint32 BuildPatchServices::FBuildPatchInstaller::Run()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497397)

Комментарий исходника

```
FRunnable interface begin.
```

<a id="sym-1497470"></a>

## BuildPatchServices::FBuildPatchInstaller::StartInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 268 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::StartInstallation()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497391)

Комментарий исходника

```
IBuildInstaller interface begin.
```

<a id="sym-1497471"></a>

## BuildPatchServices::FBuildPatchInstaller::IsComplete

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 269 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsComplete() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497439)

<a id="sym-1497472"></a>

## BuildPatchServices::FBuildPatchInstaller::IsCanceled

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 270 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsCanceled() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497440)

<a id="sym-1497473"></a>

## BuildPatchServices::FBuildPatchInstaller::IsPaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 271 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsPaused() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497441)

<a id="sym-1497474"></a>

## BuildPatchServices::FBuildPatchInstaller::IsResumable

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 272 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsResumable() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497442)

<a id="sym-1497475"></a>

## BuildPatchServices::FBuildPatchInstaller::IsUpdate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 273 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsUpdate() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497443)

<a id="sym-1497476"></a>

## BuildPatchServices::FBuildPatchInstaller::IsRepair

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 274 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsRepair() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497444)

<a id="sym-1497477"></a>

## BuildPatchServices::FBuildPatchInstaller::IsVerifyOnly

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 275 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsVerifyOnly() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497445)

<a id="sym-1497478"></a>

## BuildPatchServices::FBuildPatchInstaller::IsUninstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 276 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::IsUninstall() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497446)

<a id="sym-1497479"></a>

## BuildPatchServices::FBuildPatchInstaller::CompletedSuccessfully

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 277 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::CompletedSuccessfully() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497447)

<a id="sym-1497480"></a>

## BuildPatchServices::FBuildPatchInstaller::HasError

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 278 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::HasError() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497448)

<a id="sym-1497481"></a>

## BuildPatchServices::FBuildPatchInstaller::GetErrorType

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 279 · prototype

```
EBuildPatchInstallError BuildPatchServices::FBuildPatchInstaller::GetErrorType() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497449)

<a id="sym-1497482"></a>

## BuildPatchServices::FBuildPatchInstaller::GetErrorCode

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 280 · prototype

```
FString BuildPatchServices::FBuildPatchInstaller::GetErrorCode() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497450)

<a id="sym-1497483"></a>

## BuildPatchServices::FBuildPatchInstaller::GetPercentageText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 282 · prototype

```
FText BuildPatchServices::FBuildPatchInstaller::GetPercentageText() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497453)

Комментарий исходника

```
@todo this is deprecated and shouldn't be used anymore [6/4/2014 justin.sargent]
```

<a id="sym-1497484"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 284 · prototype

```
FText BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedText() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497454)

Комментарий исходника

```
@todo this is deprecated and shouldn't be used anymore [6/4/2014 justin.sargent]
```

<a id="sym-1497485"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeed

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 285 · prototype

```
double BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeed() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497436)

<a id="sym-1497486"></a>

## BuildPatchServices::FBuildPatchInstaller::GetTotalDownloadRequired

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 286 · prototype

```
int64 BuildPatchServices::FBuildPatchInstaller::GetTotalDownloadRequired() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497437)

<a id="sym-1497487"></a>

## BuildPatchServices::FBuildPatchInstaller::GetTotalDownloaded

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 287 · prototype

```
int64 BuildPatchServices::FBuildPatchInstaller::GetTotalDownloaded() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497438)

<a id="sym-1497488"></a>

## BuildPatchServices::FBuildPatchInstaller::GetState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 288 · prototype

```
EBuildPatchState BuildPatchServices::FBuildPatchInstaller::GetState() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497455)

<a id="sym-1497489"></a>

## BuildPatchServices::FBuildPatchInstaller::GetStatusText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 289 · prototype

```
FText BuildPatchServices::FBuildPatchInstaller::GetStatusText() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497456)

<a id="sym-1497490"></a>

## BuildPatchServices::FBuildPatchInstaller::GetUpdateProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 290 · prototype

```
float BuildPatchServices::FBuildPatchInstaller::GetUpdateProgress() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497457)

<a id="sym-1497491"></a>

## BuildPatchServices::FBuildPatchInstaller::GetBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 291 · prototype

```
FBuildInstallStats BuildPatchServices::FBuildPatchInstaller::GetBuildStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497458)

<a id="sym-1497492"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadHealth

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 292 · prototype

```
EBuildPatchDownloadHealth BuildPatchServices::FBuildPatchInstaller::GetDownloadHealth() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497459)

<a id="sym-1497493"></a>

## BuildPatchServices::FBuildPatchInstaller::GetErrorText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 293 · prototype

```
FText BuildPatchServices::FBuildPatchInstaller::GetErrorText() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497460)

<a id="sym-1497494"></a>

## BuildPatchServices::FBuildPatchInstaller::CancelInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 294 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::CancelInstall()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497461)

<a id="sym-1497495"></a>

## BuildPatchServices::FBuildPatchInstaller::TogglePauseInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 295 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::TogglePauseInstall()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497462)

<a id="sym-1497496"></a>

## BuildPatchServices::FBuildPatchInstaller::RegisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 296 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::RegisterMessageHandler(FMessageHandler * MessageHandler)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497463)

<a id="sym-1497497"></a>

## BuildPatchServices::FBuildPatchInstaller::UnregisterMessageHandler

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 297 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::UnregisterMessageHandler(FMessageHandler * MessageHandler)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497464)

<a id="sym-1497498"></a>

## BuildPatchServices::FBuildPatchInstaller::GetConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 298 · prototype

```
const FBuildInstallerConfiguration & BuildPatchServices::FBuildPatchInstaller::GetConfiguration() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497387)

<a id="sym-1497499"></a>

## BuildPatchServices::FBuildPatchInstaller::SetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 299 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::SetDownloadBytesPerSecondLimit(uint64 InDownloadRateLimitBps)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497389)

<a id="sym-1497500"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadBytesPerSecondLimit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 300 · prototype

```
uint64 BuildPatchServices::FBuildPatchInstaller::GetDownloadBytesPerSecondLimit() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497390)

<a id="sym-1497501"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDebugText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 302 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::GetDebugText(TArray<FString> & Output)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497388)

<a id="sym-1497502"></a>

## BuildPatchServices::FBuildPatchInstaller::GetFilesInstalledToMemory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 304 · prototype

```
TMap<FString,TArray64<uint8>> & BuildPatchServices::FBuildPatchInstaller::GetFilesInstalledToMemory()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497451)

<a id="sym-1497503"></a>

## BuildPatchServices::FBuildPatchInstaller::SetPerFileSubdirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 305 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::SetPerFileSubdirectories(TMap<FString,FString> && InOldPerFileSubdirectories,TMap<FString,FString> && InNewPerFileSubdirectories)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497452)

<a id="sym-1497504"></a>

## BuildPatchServices::FBuildPatchInstaller::Tick

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 311 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::Tick()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497376)

Комментарий исходника

```
Tick function called from the module to give us game thread time.
```

<a id="sym-1497505"></a>

## BuildPatchServices::FBuildPatchInstaller::PreExit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 316 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::PreExit()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497375)

Комментарий исходника

```
Called by the module during shutdown.
```

<a id="sym-1497506"></a>

## BuildPatchServices::FBuildPatchInstaller::GetFileOperationTracker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 321 · prototype

```
const IFileOperationTracker * BuildPatchServices::FBuildPatchInstaller::GetFileOperationTracker() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497377)

Комментарий исходника

```
@return the file operation tracker for granular data progress states.
```

<a id="sym-1497507"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 326 · prototype

```
const ISpeedRecorder * BuildPatchServices::FBuildPatchInstaller::GetDownloadSpeedRecorder() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497378)

Комментарий исходника

```
@return the speed recorder for download speed.
```

<a id="sym-1497508"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDiskReadSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 331 · prototype

```
const ISpeedRecorder * BuildPatchServices::FBuildPatchInstaller::GetDiskReadSpeedRecorder() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497379)

Комментарий исходника

```
@return the speed recorder for disk read speed.
```

<a id="sym-1497509"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDiskWriteSpeedRecorder

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 336 · prototype

```
const ISpeedRecorder * BuildPatchServices::FBuildPatchInstaller::GetDiskWriteSpeedRecorder() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497380)

Комментарий исходника

```
@return the speed recorder for disk write speed.
```

<a id="sym-1497510"></a>

## BuildPatchServices::FBuildPatchInstaller::GetDownloadServiceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 341 · prototype

```
const IDownloadServiceStatistics * BuildPatchServices::FBuildPatchInstaller::GetDownloadServiceStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497381)

Комментарий исходника

```
@return the download service statistics interface.
```

<a id="sym-1497511"></a>

## BuildPatchServices::FBuildPatchInstaller::GetInstallChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 346 · prototype

```
const IInstallChunkSourceStatistics * BuildPatchServices::FBuildPatchInstaller::GetInstallChunkSourceStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497382)

Комментарий исходника

```
@return the install chunk source statistics interface.
```

<a id="sym-1497512"></a>

## BuildPatchServices::FBuildPatchInstaller::GetCloudChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 351 · prototype

```
const ICloudChunkSourceStatistics * BuildPatchServices::FBuildPatchInstaller::GetCloudChunkSourceStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497383)

Комментарий исходника

```
@return the cloud chunk source statistics interface.
```

<a id="sym-1497513"></a>

## BuildPatchServices::FBuildPatchInstaller::GetFileConstructorStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 356 · prototype

```
const IFileConstructorStatistics * BuildPatchServices::FBuildPatchInstaller::GetFileConstructorStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497384)

Комментарий исходника

```
@return the file constructor statistics interface.
```

<a id="sym-1497514"></a>

## BuildPatchServices::FBuildPatchInstaller::GetChunkDbChunkSourceStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 358 · prototype

```
const IChunkDbChunkSourceStatistics * BuildPatchServices::FBuildPatchInstaller::GetChunkDbChunkSourceStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497385)

<a id="sym-1497515"></a>

## BuildPatchServices::FBuildPatchInstaller::GetVerifierStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 363 · prototype

```
const IVerifierStatistics * BuildPatchServices::FBuildPatchInstaller::GetVerifierStatistics() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497386)

Комментарий исходника

```
@return the verifier statistics interface.
```

<a id="sym-1497516"></a>

## BuildPatchServices::FBuildPatchInstaller::Initialize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 372 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::Initialize()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497394)

Комментарий исходника

```
Initialize the installer.
@return Whether initialization was successful.
```

<a id="sym-1497517"></a>

## BuildPatchServices::FBuildPatchInstaller::ExecuteCompleteDelegate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 378 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::ExecuteCompleteDelegate()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497465)

Комментарий исходника

```
Executes the on complete delegate. This should only be called when completed, and is separated out
to allow control to make this call on the main thread.
```

<a id="sym-1497518"></a>

## BuildPatchServices::FBuildPatchInstaller::PumpMessages

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 383 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::PumpMessages()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497466)

Комментарий исходника

```
Pumps all queued messages to registered handlers.
```

<a id="sym-1497519"></a>

## BuildPatchServices::FBuildPatchInstaller::CheckForExternallyInstalledFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 392 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::CheckForExternallyInstalledFiles(const TSet<FString> & FilesToCheck)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497398)

Комментарий исходника

```
Checks the installation directory for any already existing files of the correct size, with may account for manual
installation. Should be used for new installation detecting existing files.
NB: Not useful for patches, where we'd expect existing files anyway.
@param FilesToCheck      The list of files that we would expect to not exist yet.
@return    Returns true if there were potentially already installed files.
```

<a id="sym-1497520"></a>

## BuildPatchServices::FBuildPatchInstaller::RunInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 399 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunInstallation(TArray<FString> & CorruptFiles)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497407)

Комментарий исходника

```
Runs the installation process.
@param   CorruptFiles    A list of files that were corrupt, to only install those.
@return  Returns true if there were no errors blocking installation.
```

<a id="sym-1497521"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPreload

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 405 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunPreload()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497411)

Комментарий исходника

```
Runs the preload download process.
@return  Returns true if there were no errors blocking the preload.
```

<a id="sym-1497522"></a>

## BuildPatchServices::FBuildPatchInstaller::RunPrerequisites

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 410 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunPrerequisites()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497416)

Комментарий исходника

```
Runs the prerequisite installation process.
```

<a id="sym-1497523"></a>

## BuildPatchServices::FBuildPatchInstaller::SetFinalInstallStats

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 415 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::SetFinalInstallStats()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497417)

Комментарий исходника

```
Sets installation stats from various systems.
```

<a id="sym-1497524"></a>

## BuildPatchServices::FBuildPatchInstaller::RunCustomUninstallAction

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 421 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunCustomUninstallAction()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497430)

Комментарий исходника

```
Runs the custom uninstall action if specified.
@return    Returns true if there were no errors.
```

<a id="sym-1497525"></a>

## BuildPatchServices::FBuildPatchInstaller::RunBackupAndMove

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 427 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunBackupAndMove()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497431)

Комментарий исходника

```
Runs the backup process for locally changed files, and then moves new files into installation directory.
@return    Returns true if there were no errors.
```

<a id="sym-1497526"></a>

## BuildPatchServices::FBuildPatchInstaller::RunFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 433 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunFileAttributes()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497432)

Комментарий исходника

```
Runs the process to setup all file attributes required.
@return    Returns true if there were no errors.
```

<a id="sym-1497527"></a>

## BuildPatchServices::FBuildPatchInstaller::RunVerification

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 440 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RunVerification(TArray<FString> & CorruptFiles)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497433)

Комментарий исходника

```
Runs the verification process.
@param CorruptFiles  OUT     Receives the list of files that failed verification.
@return    Returns true if there were no corrupt files.
```

<a id="sym-1497528"></a>

## BuildPatchServices::FBuildPatchInstaller::BackupFileIfNecessary

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 449 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::BackupFileIfNecessary(const FString & Filename,const TMap<FString,FString> & PerFileSubdirectories,bool bDiscoveredByVerification=false)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497434)

Комментарий исходника

```
Checks a particular file in the install directory to see if it needs backing up, and does so if necessary.
@param Filename                      The filename to check, which should match a filename in a manifest.
@param PerFileSubdirectories         Per-file subdirectory mapping to use when resolving paths
@param bDiscoveredByVerification     Optional, whether the file was detected changed already by verification stage. Default: false.
@return    Returns true if there were no errors.
```

<a id="sym-1497529"></a>

## BuildPatchServices::FBuildPatchInstaller::CleanupEmptyDirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 455 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::CleanupEmptyDirectories(const FString & RootDirectory)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497425)

Комментарий исходника

```
Delete empty directories from an installation.
@param RootDirectory     Root Directory for search.
```

<a id="sym-1497530"></a>

## BuildPatchServices::FBuildPatchInstaller::FilterToExistingFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 464 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::FilterToExistingFiles(const FString & RootDirectory,const TMap<FString,FString> & PerFileSubdirectories,TSet<FString> & Files,bool bResolveInstallationFileName)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497426)

Комментарий исходника

```
Remove from the set any files that do not exist.
@param RootDirectory             Root Directory for search.
@param PerFileSubdirectories     Per-file subdirectory mapping to use when resolving paths
@param Files                     Set of files to filter.
@param bResolveInstallationFileName If true, instead of appending the RootDirectory / FilesName, call ResolveInstallationFileName on the file.
```

<a id="sym-1497531"></a>

## BuildPatchServices::FBuildPatchInstaller::RemoveFileWithRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 472 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RemoveFileWithRetries(const FString & FullFilename,uint32 & ErrorCode)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497427)

Комментарий исходника

```
Attempt to remove a file, using configured retries.
@param FullFilename      The full filename to remove.
@param ErrorCode     OUT The error code if failed.
@return true if the file was removed.
```

<a id="sym-1497532"></a>

## BuildPatchServices::FBuildPatchInstaller::RelocateFileWithRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 482 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::RelocateFileWithRetries(const FString & ToFullFilename,const FString & FromFullFilename,uint32 & RenameErrorCode,uint32 & CopyErrorCode)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497428)

Комментарий исходника

```
Attempt to relocate a file by move or copy, using configured retries
@param ToFullFilename          The full filename of the destination.
@param FromFullFilename        The full filename of the source.
@param RenameErrorCode     OUT The move/rename error code if failed.
@param CopyErrorCode       OUT The copy error code if failed.
@return true if the file was relocated.
```

<a id="sym-1497533"></a>

## BuildPatchServices::FBuildPatchInstaller::CopyFileWithRetries

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 491 · prototype

```
bool BuildPatchServices::FBuildPatchInstaller::CopyFileWithRetries(const FString & ToFullFilename,const FString & FromFullFilename,uint32 & CopyErrorCode)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497429)

Комментарий исходника

```
Attempt to copy a file using configured retries
@param ToFullFilename          The full filename of the destination.
@param FromFullFilename        The full filename of the source.
@param CopyErrorCode       OUT The copy error code if failed.
@return true if the file was copied.
```

<a id="sym-1497534"></a>

## BuildPatchServices::FBuildPatchInstaller::BuildCloudSourceConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 496 · prototype

```
FCloudSourceConfig BuildPatchServices::FBuildPatchInstaller::BuildCloudSourceConfig()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497402)

Комментарий исходника

```
Builds the cloud source configuration struct.
```

<a id="sym-1497535"></a>

## BuildPatchServices::FBuildPatchInstaller::BuildConnectionCountConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 501 · prototype

```
FDownloadConnectionCountConfig BuildPatchServices::FBuildPatchInstaller::BuildConnectionCountConfig()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497403)

Комментарий исходника

```
Builds the cloud source configuration struct.
```

<a id="sym-1497536"></a>

## BuildPatchServices::FBuildPatchInstaller::GetSHA1Filename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 508 · prototype

```
FString BuildPatchServices::FBuildPatchInstaller::GetSHA1Filename(const FFileManifest & FileManifest)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497404)

Комментарий исходника

```
Get the filename as SHA string value.
@param FileManifest    The FFileManifest for the file.
@return filename as SHA string value.
```

<a id="sym-1497537"></a>

## BuildPatchServices::FBuildPatchInstaller::CleanupThread

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchInstaller.h, строка 513 · prototype

```
void BuildPatchServices::FBuildPatchInstaller::CleanupThread()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497435)

Комментарий исходника

```
Destroys the internal worker thread
```

<a id="sym-1497538"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBuildPatchManifest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497539"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogBuildPatchManifest)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497540"></a>

## FromStringBlob

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 40 · function

```
bool FromStringBlob(const FString & StringBlob,DataType & ValueOut)
```

AST · строки 40–44

```
42 Объявляет — void* AsBuffer = &ValueOut;
43 Возвращает FString::ToBlob( StringBlob, static_cast< uint8* >( AsBuffer ), sizeof( DataType ) )
```

<a id="sym-1497541"></a>

## ToStringBlob

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 46 · function

```
FString ToStringBlob(const DataType & DataVal)
```

AST · строки 46–50

```
48 Объявляет — const void* AsBuffer = &DataVal;
49 Возвращает FString::FromBlob( static_cast<const uint8*>( AsBuffer ), sizeof( DataType ) )
```

<a id="sym-1497542"></a>

## FromHexString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 52 · function

```
bool FromHexString(const FString & HexString,DataType & ValueOut)
```

AST · строки 52–61

```
54 Объявляет — void* AsBuffer = &ValueOut;
55 Если (HexString.Len() == (sizeof(DataType)* 2))
57   Вызывает HexToBytes(HexString, static_cast<uint8*>(AsBuffer))
58   Возвращает true
60 Возвращает false
```

<a id="sym-1497543"></a>

## ToHexString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 63 · function

```
FString ToHexString(const DataType & DataVal)
```

AST · строки 63–67

```
65 Объявляет — const void* AsBuffer = &DataVal;
66 Возвращает BytesToHex(static_cast<const uint8*>(AsBuffer), sizeof(DataType))
```

<a id="sym-1497544"></a>

## BufferIsJsonManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 72 · function

```
bool BufferIsJsonManifest(const TArray<uint8> & DataInput)
```

AST · строки 72–84

```
76 Цикл — for (int32 idx = 0; idx < 4 && idx < DataInput.Num(); ++idx)
78   Если (DataInput[idx] == TEXT('{'))
80     Возвращает true
83 Возвращает false
```

<a id="sym-1497545"></a>

## GetFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 86 · function

```
FString GetFilename(const FFileManifest & FileManifest,const FString & RootDirectory,bool bIsStaged)
```

AST · строки 86–100

```
88 Объявляет — static constexpr const TCHAR* EncryptedExt = TEXT(".e");
89 Объявляет — static constexpr const TCHAR* CompletedExt = TEXT(".c");
90 Если (bIsStaged)
92   Объявляет — FString FileSHA1HashStringValue;
93   Вызывает FBuildPatchUtils::SHAToBase32(FileManifest.SHA1Hash, FileSHA1HashStringValue)
94   Возвращает IFileManager::Get().FileExists(*(RootDirectory / FileSHA1HashStringValue + CompletedExt)) ? FileSHA1HashStringValue + CompletedExt : FileSHA1HashStringValue + EncryptedExt
96 Иначе
98   Возвращает FileManifest.Filename
```

<a id="sym-1497546"></a>

## GetFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 102 · function

```
FString GetFilename(const FString & Filename,const FString &,bool bIsStaged)
```

AST · строки 102–107

```
105 Вызывает check(bIsStaged == false)
106 Возвращает Filename
```

<a id="sym-1497547"></a>

## FBuildPatchCustomField::FBuildPatchCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 111 · function

```
FBuildPatchCustomField::FBuildPatchCustomField(const FString & Value)
```

AST · строки 111–114

```
112 Инициализирует — : CustomValue(Value)
113 Пустое тело функции.
```

<a id="sym-1497548"></a>

## FBuildPatchCustomField::AsString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 116 · function

```
FString FBuildPatchCustomField::AsString() const
```

AST · строки 116–119

```
118 Возвращает CustomValue
```

<a id="sym-1497549"></a>

## FBuildPatchCustomField::AsDouble

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 121 · function

```
double FBuildPatchCustomField::AsDouble() const
```

AST · строки 121–130

```
124 Объявляет — double Rtn;
125 Если ( FromStringBlob( CustomValue, Rtn ) )
127   Возвращает Rtn
129 Возвращает 0
```

<a id="sym-1497550"></a>

## FBuildPatchCustomField::AsInteger

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 132 · function

```
int64 FBuildPatchCustomField::AsInteger() const
```

AST · строки 132–141

```
135 Объявляет — int64 Rtn;
136 Если ( FromStringBlob( CustomValue, Rtn ) )
138   Возвращает Rtn
140 Возвращает 0
```

<a id="sym-1497551"></a>

## operator <<

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 156 · function

```
FArchive & operator <<(FArchive & Ar,FCipherHeader & Header)
```

Границы Ctags · строки 156–185

```
158 Если (Ar.IsError())
160   Возвращает Ar
163 Объявляет — const int64 StartPos = Ar.Tell();
164 Операция — Ar << Header.HeaderSize
166 Объявляет — int32 Version = (int32)Header.Version;
167 Операция — Ar << Version
168 Записывает в Header.Version значение (EFeatureLevel)Version
170 Операция — Ar << Header.DataStoredAs
171 Операция — Ar << Header.DataSizeUncompressed
172 Операция — Ar << Header.DataSizeCompressed
173 Операция — Ar << Header.InitializationVector
175 Если (Ar.IsSaving())
177   Объявляет — const int64 EndPos = Ar.Tell();
178   Вызывает Ar.Seek(StartPos)
179   Операция — Ar << (Header.HeaderSize = EndPos - StartPos)
180   Вызывает Ar.Seek(EndPos)
183 Вызывает Ar.Seek(StartPos + Header.HeaderSize)
184 Возвращает Ar
```

<a id="sym-1497552"></a>

## FBuildPatchAppManifest::FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 190 · function

```
FBuildPatchAppManifest::FBuildPatchAppManifest()
```

AST · строки 190–195

```
191 Инициализирует — : TotalBuildSize(INDEX_NONE) , TotalDownloadSize(INDEX_NONE) , bNeedsResaving(false)
194 Пустое тело функции.
```

<a id="sym-1497553"></a>

## FBuildPatchAppManifest::FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 197 · function

```
FBuildPatchAppManifest::FBuildPatchAppManifest(const uint32 & InAppID,const FString & InAppName)
```

AST · строки 197–202

```
198 Инициализирует — : FBuildPatchAppManifest()
200 Записывает в ManifestMeta.AppID значение InAppID
201 Записывает в ManifestMeta.AppName значение InAppName
```

<a id="sym-1497554"></a>

## FBuildPatchAppManifest::FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 204 · function

```
FBuildPatchAppManifest::FBuildPatchAppManifest(const FBuildPatchAppManifest & Other)
```

AST · строки 204–218

```
205 Инициализирует — : ManifestMeta(Other.ManifestMeta) , ChunkDataList(Other.ChunkDataList) , FileManifestList(Other.FileManifestList) , CustomFields(Other.CustomFields) , EncryptedData(Other.EncryptedData) , EncryptionSecretId(Other.EncryptionSecretId) , bIsManifestEncrypted(Other.bIsManifestEncrypted) , TotalBuildSize(Other.TotalBuildSize) , TotalDownloadSize(Other.TotalDownloadSize) , bNeedsResaving(Other.bNeedsResaving)
216 Вызывает FMemory::Memcpy(EncryptionAuthTag.AuthTag, Other.EncryptionAuthTag.AuthTag, AES256_GCM_AuthTagSizeInBytes)
217 Вызывает InitLookups()
```

<a id="sym-1497555"></a>

## FBuildPatchAppManifest::~FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 220 · function

```
FBuildPatchAppManifest::~FBuildPatchAppManifest()
```

Передаёт управление DestroyData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает DestroyData()
```

<a id="sym-1497556"></a>

## FBuildPatchAppManifest::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 225 · function

```
bool FBuildPatchAppManifest::SaveToFile(const FString & Filename,BuildPatchServices::EFeatureLevel SaveFormat,FSHAHash * OutSHA1Hash,FMD5Hash * OutMD5Hash)
```

AST · строки 225–265

```
227 Объявляет — bool bSuccess = SaveFormat >= GetFeatureLevel();
228 Если (bSuccess)
230   Объявляет — TArray<uint8> ManifestData;
231   Объявляет — FMemoryWriter MemoryWriter(ManifestData);
233   Если (SaveFormat >= BuildPatchServices::EFeatureLevel::StoredAsBinaryData)
235     Записывает в bSuccess значение FManifestData::Serialize(MemoryWriter, *this, SaveFormat)
237   Иначе
239     Объявляет — FString JSONOutput;
240     Вызывает SerializeToJSON(JSONOutput)
241     Объявляет — FTCHARToUTF8 JsonUTF8(*JSONOutput);
242     Вызывает MemoryWriter.Serialize((UTF8CHAR*)JsonUTF8.Get(), JsonUTF8.Length() * sizeof(UTF8CHAR))
245   Если (bSuccess)
247     Записывает в bSuccess значение FFileHelper::SaveArrayToFile(ManifestData, *Filename)
250   Если (bSuccess)
252     Если (OutMD5Hash != nullptr)
254       Объявляет — FMD5 Md5Gen;
255       Вызывает Md5Gen.Update(ManifestData.GetData(), ManifestData.Num())
256       Вызывает OutMD5Hash->Set(Md5Gen)
258     Если (OutSHA1Hash != nullptr)
260       Вызывает FSHA1::HashBuffer(ManifestData.GetData(), ManifestData.Num(), OutSHA1Hash->Hash)
264 Возвращает bSuccess
```

<a id="sym-1497557"></a>

## FBuildPatchAppManifest::LoadFromFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 267 · function

```
bool FBuildPatchAppManifest::LoadFromFile(const FString & Filename)
```

AST · строки 267–275

```
269 Объявляет — TArray<uint8> FileData;
270 Если (FFileHelper::LoadFileToArray(FileData, *Filename, FILEREAD_Silent))
272   Возвращает DeserializeFromData(FileData)
274 Возвращает false
```

<a id="sym-1497558"></a>

## FBuildPatchAppManifest::DeserializeFromData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 277 · function

```
bool FBuildPatchAppManifest::DeserializeFromData(const TArray<uint8> & DataInput)
```

AST · строки 277–294

```
279 Если (DataInput.Num())
281   Если (BufferIsJsonManifest(DataInput))
283     Объявляет — FString JsonManifest;
284     Вызывает FFileHelper::BufferToString(JsonManifest, DataInput.GetData(), DataInput.Num())
285     Возвращает DeserializeFromJSON(JsonManifest)
287   Иначе
289     Объявляет — FMemoryReader MemoryReader(DataInput);
290     Возвращает FManifestData::Serialize(MemoryReader, *this)
293 Возвращает false
```

<a id="sym-1497559"></a>

## FBuildPatchAppManifest::DestroyData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 296 · function

```
void FBuildPatchAppManifest::DestroyData()
```

AST · строки 296–311

```
299 Записывает в ManifestMeta значение FManifestMeta()
300 Записывает в ChunkDataList значение FChunkDataList()
301 Записывает в FileManifestList значение FFileManifestList()
302 Записывает в CustomFields значение FCustomFields()
303 Записывает в EncryptionSecretId значение FGuid()
304 Вызывает FileNameLookup.Empty()
305 Вызывает FileManifestLookup.Empty()
306 Вызывает TaggedFilesLookup.Empty()
307 Вызывает ChunkInfoLookup.Empty()
308 Записывает в TotalBuildSize значение INDEX_NONE
309 Записывает в TotalDownloadSize значение INDEX_NONE
310 Записывает в bNeedsResaving значение false
```

<a id="sym-1497560"></a>

## FBuildPatchAppManifest::InitLookups

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 313 · function

```
void FBuildPatchAppManifest::InitLookups()
```

AST · строки 313–359

```
316 Объявляет — const int32 NumFiles = FileManifestList.FileList.Num();
317 Вызывает FileNameLookup.Empty(ManifestMeta.bIsFileData ? NumFiles : 0)
318 Вызывает FileManifestLookup.Empty(NumFiles)
319 Вызывает TaggedFilesLookup.Empty()
320 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
322   Вызывает FileManifestLookup.Add(FileManifest.Filename, &FileManifest)
323   Если (ManifestMeta.bIsFileData)
325     Вызывает FileNameLookup.Add(FileManifest.ChunkParts[0].Guid, &FileManifest.Filename)
327   Если (FileManifest.InstallTags.Num() == 0)
329     Вызывает TaggedFilesLookup.FindOrAdd(TEXT("")).Add(&FileManifest)
331   Иначе
333     Перебор — for (const FString& FileTag : FileManifest.InstallTags)
335       Вызывает TaggedFilesLookup.FindOrAdd(FileTag).Add(&FileManifest)
341 Объявляет — const int32 NumChunks = ChunkDataList.ChunkList.Num();
342 Вызывает ChunkInfoLookup.Empty(NumChunks)
343 Перебор — for (const FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
345   Вызывает ChunkInfoLookup.Add(ChunkInfo.Guid, &ChunkInfo)
349 Записывает в TotalBuildSize значение 0
350 Записывает в TotalDownloadSize значение 0
351 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
353   Обновляет TotalBuildSize операцией += с FileManifest.FileSize
355 Перебор — for (const FChunkInfo& Chunk : ChunkDataList.ChunkList)
357   Обновляет TotalDownloadSize операцией += с Chunk.FileSize
```

<a id="sym-1497561"></a>

## FBuildPatchAppManifest::SerializeToJSON

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 361 · function

```
void FBuildPatchAppManifest::SerializeToJSON(FString & JSONOutput)
```

AST · строки 361–493

```
363 Объявляет — using namespace BuildPatchServices;
364 Ветка препроцессора — #if UE_BUILD_DEBUG // We'll use this to switch between human readable JSON
365   Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy< TCHAR > > > Writer = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy< TCHAR > >::Create(&JSONOutput);
366   Ветка препроцессора — #else
367     Объявляет — TSharedRef< TJsonWriter< TCHAR, TCondensedJsonPrintPolicy< TCHAR > > > Writer = TJsonWriterFactory< TCHAR, TCondensedJsonPrintPolicy< TCHAR > >::Create(&JSONOutput);
370 Вызывает Writer->WriteObjectStart()
373 Вызывает Writer->WriteValue(TEXT("ManifestFileVersion"), ToStringBlob(static_cast<int32>(ManifestMeta.FeatureLevel)))
374 Вызывает Writer->WriteValue(TEXT("bIsFileData"), ManifestMeta.bIsFileData)
375 Вызывает Writer->WriteValue(TEXT("AppID"), ToStringBlob(ManifestMeta.AppID))
376 Вызывает Writer->WriteValue(TEXT("AppNameString"), ManifestMeta.AppName)
377 Вызывает Writer->WriteValue(TEXT("BuildVersionString"), ManifestMeta.BuildVersion)
378 Вызывает Writer->WriteValue(TEXT("LaunchExeString"), ManifestMeta.LaunchExe)
379 Вызывает Writer->WriteValue(TEXT("LaunchCommand"), ManifestMeta.LaunchCommand)
380 Вызывает Writer->WriteArrayStart(TEXT("PrereqIds"))
381 Перебор — for (const FString& PrereqId : ManifestMeta.PrereqIds)
383   Вызывает Writer->WriteValue(PrereqId)
385 Вызывает Writer->WriteArrayEnd()
386 Вызывает Writer->WriteValue(TEXT("PrereqName"), ManifestMeta.PrereqName)
387 Вызывает Writer->WriteValue(TEXT("PrereqPath"), ManifestMeta.PrereqPath)
388 Вызывает Writer->WriteValue(TEXT("PrereqArgs"), ManifestMeta.PrereqArgs)
390 Вызывает Writer->WriteArrayStart(TEXT("FileManifestList"))
391 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
393   Вызывает Writer->WriteObjectStart()
395   Вызывает Writer->WriteValue(TEXT("Filename"), FileManifest.Filename)
396   Вызывает Writer->WriteValue(TEXT("FileHash"), FString::FromBlob(FileManifest.SHA1Hash.Hash, FSHA1::DigestSize))
397   Если (EnumHasAllFlags(FileManifest.FileMetaFlags, EFileMetaFlags::UnixExecutable))
399     Вызывает Writer->WriteValue(TEXT("bIsUnixExecutable"), true)
401   Если (EnumHasAllFlags(FileManifest.FileMetaFlags, EFileMetaFlags::ReadOnly))
403     Вызывает Writer->WriteValue(TEXT("bIsReadOnly"), true)
405   Если (EnumHasAllFlags(FileManifest.FileMetaFlags, EFileMetaFlags::Compressed))
407     Вызывает Writer->WriteValue(TEXT("bIsCompressed"), true)
409   Объявляет — const bool bIsSymlink = !FileManifest.SymlinkTarget.IsEmpty();
410   Если (bIsSymlink)
412     Вызывает Writer->WriteValue(TEXT("SymlinkTarget"), FileManifest.SymlinkTarget)
414   Иначе
416     Вызывает Writer->WriteArrayStart(TEXT("FileChunkParts"))
418     Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
420       Вызывает Writer->WriteObjectStart()
422       Вызывает Writer->WriteValue(TEXT("Guid"), ChunkPart.Guid.ToString())
423       Вызывает Writer->WriteValue(TEXT("Offset"), ToStringBlob(ChunkPart.Offset))
424       Вызывает Writer->WriteValue(TEXT("Size"), ToStringBlob(ChunkPart.Size))
426       Вызывает Writer->WriteObjectEnd()
429     Вызывает Writer->WriteArrayEnd()
431   Если (FileManifest.InstallTags.Num() > 0)
433     Вызывает Writer->WriteArrayStart(TEXT("InstallTags"))
435     Перебор — for (const FString& InstallTag : FileManifest.InstallTags)
437       Вызывает Writer->WriteValue(InstallTag)
440     Вызывает Writer->WriteArrayEnd()
443   Вызывает Writer->WriteObjectEnd()
445 Вызывает Writer->WriteArrayEnd()
447 Вызывает Writer->WriteObjectStart(TEXT("ChunkHashList"))
448 Перебор — for (const FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
450   Объявляет — const FGuid& ChunkGuid = ChunkInfo.Guid;
451   Объявляет — const uint64& ChunkHash = ChunkInfo.Hash;
452   Вызывает Writer->WriteValue(ChunkGuid.ToString(), ToStringBlob(ChunkHash))
454 Вызывает Writer->WriteObjectEnd()
456 Вызывает Writer->WriteObjectStart(TEXT("ChunkShaList"))
457 Перебор — for (const FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
459   Объявляет — const FGuid& ChunkGuid = ChunkInfo.Guid;
460   Объявляет — const FSHAHash& ChunkSha = ChunkInfo.ShaHash;
461   Вызывает Writer->WriteValue(ChunkGuid.ToString(), ToHexString(ChunkSha))
463 Вызывает Writer->WriteObjectEnd()
465 Вызывает Writer->WriteObjectStart(TEXT("DataGroupList"))
466 Перебор — for (const FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
468   Объявляет — const FGuid& DataGuid = ChunkInfo.Guid;
469   Объявляет — const uint8& DataGroup = ChunkInfo.GroupNumber;
470   Вызывает Writer->WriteValue(DataGuid.ToString(), ToStringBlob(DataGroup))
472 Вызывает Writer->WriteObjectEnd()
474 Вызывает Writer->WriteObjectStart(TEXT("ChunkFilesizeList"))
475 Перебор — for (const FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
477   Объявляет — const FGuid& ChunkGuid = ChunkInfo.Guid;
478   Объявляет — const int64& ChunkSize = ChunkInfo.FileSize;
479   Вызывает Writer->WriteValue(ChunkGuid.ToString(), ToStringBlob(ChunkSize))
481 Вызывает Writer->WriteObjectEnd()
483 Вызывает Writer->WriteObjectStart(TEXT("CustomFields"))
484 Перебор — for (const TPair<FString, FString>& CustomField : CustomFields.Fields)
486   Вызывает Writer->WriteValue(CustomField.Key, CustomField.Value)
488 Вызывает Writer->WriteObjectEnd()
490 Вызывает Writer->WriteObjectEnd()
492 Вызывает Writer->Close()
```

<a id="sym-1497562"></a>

## FBuildPatchAppManifest::DeserializeFromJSON

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 496 · function

```
bool FBuildPatchAppManifest::DeserializeFromJSON(const FString & JSONInput)
```

AST · строки 496–840

```
498 Объявляет — bool bSuccess = true;
499 Объявляет — TSharedPtr<FJsonObject> JSONManifestObject;
500 Объявляет — TSharedRef<TJsonReader<TCHAR>> Reader = TJsonReaderFactory<TCHAR>::Create(JSONInput);
503 Вызывает DestroyData()
506 Если (!FJsonSerializer::Deserialize(Reader, JSONManifestObject) || !JSONManifestObject.IsValid())
508   Возвращает false
512 Объявляет — TSet<FGuid> AllDataGuids;
515 Объявляет — const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& JsonValueMap = JSONManifestObject->Values;
518 Объявляет — int32 FeatureLevelInt = 0;
519 Объявляет — TSharedPtr<FJsonValue> JsonFeatureLevel = JsonValueMap.FindRef(TEXT("ManifestFileVersion"));
520 Если (JsonFeatureLevel.IsValid() && FromStringBlob(JsonFeatureLevel->AsString(), FeatureLevelInt))
522   Записывает в ManifestMeta.FeatureLevel значение static_cast<EFeatureLevel>(FeatureLevelInt)
524 Иначе
527   Записывает в ManifestMeta.FeatureLevel значение EFeatureLevel::CustomFields
532 Если (ManifestMeta.FeatureLevel == EFeatureLevel::BrokenJsonVersion)
534   Записывает в ManifestMeta.FeatureLevel значение EFeatureLevel::StoresChunkFileSizes
538 Объявляет — TSharedPtr<FJsonValue> JsonAppID = JsonValueMap.FindRef(TEXT("AppID"));
539 Объявляет — TSharedPtr<FJsonValue> JsonAppNameString = JsonValueMap.FindRef(TEXT("AppNameString"));
540 Объявляет — TSharedPtr<FJsonValue> JsonBuildVersionString = JsonValueMap.FindRef(TEXT("BuildVersionString"));
541 Объявляет — TSharedPtr<FJsonValue> JsonLaunchExe = JsonValueMap.FindRef(TEXT("LaunchExeString"));
542 Объявляет — TSharedPtr<FJsonValue> JsonLaunchCommand = JsonValueMap.FindRef(TEXT("LaunchCommand"));
543 Объявляет — TSharedPtr<FJsonValue> JsonPrereqName = JsonValueMap.FindRef(TEXT("PrereqName"));
544 Объявляет — TSharedPtr<FJsonValue> JsonPrereqPath = JsonValueMap.FindRef(TEXT("PrereqPath"));
545 Объявляет — TSharedPtr<FJsonValue> JsonPrereqArgs = JsonValueMap.FindRef(TEXT("PrereqArgs"));
546 Записывает в bSuccess значение bSuccess && JsonAppID.IsValid()
547 Если ( bSuccess )
549   Записывает в bSuccess значение bSuccess && FromStringBlob( JsonAppID->AsString(), ManifestMeta.AppID )
551 Записывает в bSuccess значение bSuccess && JsonAppNameString.IsValid()
552 Если ( bSuccess )
554   Записывает в ManifestMeta.AppName значение JsonAppNameString->AsString()
556 Записывает в bSuccess значение bSuccess && JsonBuildVersionString.IsValid()
557 Если ( bSuccess )
559   Записывает в ManifestMeta.BuildVersion значение JsonBuildVersionString->AsString()
561 Записывает в bSuccess значение bSuccess && JsonLaunchExe.IsValid()
562 Если ( bSuccess )
564   Записывает в ManifestMeta.LaunchExe значение JsonLaunchExe->AsString()
566 Записывает в bSuccess значение bSuccess && JsonLaunchCommand.IsValid()
567 Если ( bSuccess )
569   Записывает в ManifestMeta.LaunchCommand значение JsonLaunchCommand->AsString()
573 Записывает в ManifestMeta.PrereqName значение JsonPrereqName.IsValid() ? JsonPrereqName->AsString() : FString()
574 Записывает в ManifestMeta.PrereqPath значение JsonPrereqPath.IsValid() ? JsonPrereqPath->AsString() : FString()
575 Записывает в ManifestMeta.PrereqArgs значение JsonPrereqArgs.IsValid() ? JsonPrereqArgs->AsString() : FString()
578 Объявляет — TSharedPtr<FJsonValue> JsonFileManifestList = JsonValueMap.FindRef(TEXT("FileManifestList"));
579 Записывает в bSuccess значение bSuccess && JsonFileManifestList.IsValid()
580 Если ( bSuccess )
582   Объявляет — TArray<TSharedPtr<FJsonValue>> JsonFileManifestArray = JsonFileManifestList->AsArray();
583   Цикл — for (auto JsonFileManifestIt = JsonFileManifestArray.CreateConstIterator(); JsonFileManifestIt && bSuccess; ++JsonFileManifestIt)
585     Объявляет — TSharedPtr<FJsonObject> JsonFileManifest = (*JsonFileManifestIt)->AsObject();
587     Объявляет — const int32 FileIndex = FileManifestList.FileList.Add(FFileManifest());
588     Объявляет — FFileManifest& FileManifest = FileManifestList.FileList[FileIndex];
589     Записывает в FileManifest.Filename значение JsonFileManifest->GetStringField(TEXT("Filename"))
590     Записывает в bSuccess значение bSuccess && FString::ToBlob(JsonFileManifest->GetStringField(TEXT("FileHash")), FileManifest.SHA1Hash.Hash, FSHA1::DigestSize)
591     Объявляет — TArray<TSharedPtr<FJsonValue>> JsonChunkPartArray = JsonFileManifest->GetArrayField(TEXT("FileChunkParts"));
592     Цикл — for (auto JsonChunkPartIt = JsonChunkPartArray.CreateConstIterator(); JsonChunkPartIt && bSuccess; ++JsonChunkPartIt)
594       Объявляет — const int32 ChunkIndex = FileManifest.ChunkParts.Add(FChunkPart());
595       Объявляет — FChunkPart& FileChunkPart = FileManifest.ChunkParts[ChunkIndex];
596       Объявляет — TSharedPtr<FJsonObject> JsonChunkPart = (*JsonChunkPartIt)->AsObject();
597       Записывает в bSuccess значение bSuccess && FGuid::Parse(JsonChunkPart->GetStringField(TEXT("Guid")), FileChunkPart.Guid)
598       Записывает в bSuccess значение bSuccess && FromStringBlob(JsonChunkPart->GetStringField(TEXT("Offset")), FileChunkPart.Offset)
599       Записывает в bSuccess значение bSuccess && FromStringBlob(JsonChunkPart->GetStringField(TEXT("Size")), FileChunkPart.Size)
600       Вызывает AllDataGuids.Add(FileChunkPart.Guid)
602     Если (JsonFileManifest->HasTypedField<EJson::Array>(TEXT("InstallTags")))
604       Объявляет — TArray<TSharedPtr<FJsonValue>> JsonInstallTagsArray = JsonFileManifest->GetArrayField(TEXT("InstallTags"));
605       Цикл — for (auto JsonInstallTagIt = JsonInstallTagsArray.CreateConstIterator(); JsonInstallTagIt && bSuccess; ++JsonInstallTagIt)
607         Вызывает FileManifest.InstallTags.Add((*JsonInstallTagIt)->AsString())
610     Если (JsonFileManifest->HasField(TEXT("bIsUnixExecutable")) && JsonFileManifest->GetBoolField(TEXT("bIsUnixExecutable")))
612       Обновляет FileManifest.FileMetaFlags операцией |= с EFileMetaFlags::UnixExecutable
614     Если (JsonFileManifest->HasField(TEXT("bIsReadOnly")) && JsonFileManifest->GetBoolField(TEXT("bIsReadOnly")))
616       Обновляет FileManifest.FileMetaFlags операцией |= с EFileMetaFlags::ReadOnly
618     Если (JsonFileManifest->HasField(TEXT("bIsCompressed")) && JsonFileManifest->GetBoolField(TEXT("bIsCompressed")))
620       Обновляет FileManifest.FileMetaFlags операцией |= с EFileMetaFlags::Compressed
622     Записывает в FileManifest.SymlinkTarget значение JsonFileManifest->HasField(TEXT("SymlinkTarget")) ? JsonFileManifest->GetStringField(TEXT("SymlinkTarget")) : TEXT("")
626 Перебор — for (FFileManifest& FileManifest : FileManifestList.FileList)
628   Вызывает FileManifestLookup.Add(FileManifest.Filename, &FileManifest)
632 Перебор — for (const FGuid& DataGuid : AllDataGuids)
634   Объявляет — int32 ChunkIndex = ChunkDataList.ChunkList.Add(FChunkInfo());
635   Записывает в ChunkDataList.ChunkList[ChunkIndex].Guid значение DataGuid
639 Объявляет — TMap<FGuid,FChunkInfo*> MutableChunkInfoLookup;
640 Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
642   Вызывает MutableChunkInfoLookup.Add(ChunkInfo.Guid, &ChunkInfo)
646 Объявляет — bool bHasChunkHashList = false;
647 Объявляет — TSharedPtr<FJsonValue> JsonChunkHashList = JsonValueMap.FindRef(TEXT("ChunkHashList"));
648 Записывает в bSuccess значение bSuccess && JsonChunkHashList.IsValid()
649 Если (bSuccess)
651   Объявляет — TSharedPtr<FJsonObject> JsonChunkHashListObj = JsonChunkHashList->AsObject();
652   Цикл — for (auto ChunkHashIt = JsonChunkHashListObj->Values.CreateConstIterator(); ChunkHashIt && bSuccess; ++ChunkHashIt)
654     Объявляет — FGuid ChunkGuid;
655     Объявляет — uint64 ChunkHash = 0;
656     Записывает в bSuccess значение bSuccess && FGuid::Parse(ChunkHashIt.Key(), ChunkGuid)
657     Записывает в bSuccess значение bSuccess && FromStringBlob(ChunkHashIt.Value()->AsString(), ChunkHash)
658     Если (bSuccess && MutableChunkInfoLookup.Contains(ChunkGuid))
660       Объявляет — FChunkInfo* ChunkInfoData = MutableChunkInfoLookup[ChunkGuid];
661       Записывает в ChunkInfoData->Hash значение ChunkHash
662       Записывает в bHasChunkHashList значение true
668 Объявляет — TSharedPtr<FJsonValue> JsonChunkShaList = JsonValueMap.FindRef(TEXT("ChunkShaList"));
669 Если (JsonChunkShaList.IsValid())
671   Объявляет — TSharedPtr<FJsonObject> JsonChunkHashListObj = JsonChunkShaList->AsObject();
672   Цикл — for (auto ChunkHashIt = JsonChunkHashListObj->Values.CreateConstIterator(); ChunkHashIt && bSuccess; ++ChunkHashIt)
674     Объявляет — FGuid ChunkGuid;
675     Объявляет — FSHAHash ChunkSha;
676     Записывает в bSuccess значение bSuccess && FGuid::Parse(ChunkHashIt.Key(), ChunkGuid)
677     Записывает в bSuccess значение bSuccess && FromHexString(ChunkHashIt.Value()->AsString(), ChunkSha)
678     Если (bSuccess && MutableChunkInfoLookup.Contains(ChunkGuid))
680       Объявляет — FChunkInfo* ChunkInfoData = MutableChunkInfoLookup[ChunkGuid];
681       Записывает в ChunkInfoData->ShaHash значение ChunkSha
687 Объявляет — TSharedPtr<FJsonValue> JsonPrereqIds = JsonValueMap.FindRef(TEXT("PrereqIds"));
688 Если (bSuccess && JsonPrereqIds.IsValid())
690   Объявляет — TArray<TSharedPtr<FJsonValue>> JsonPrereqIdsArray = JsonPrereqIds->AsArray();
691   Перебор — for (TSharedPtr<FJsonValue> JsonPrereqId : JsonPrereqIdsArray)
693     Вызывает ManifestMeta.PrereqIds.Add(JsonPrereqId->AsString())
696 Иначе
699   Объявляет — FString PrereqFilename = ManifestMeta.PrereqPath;
700   Вызывает PrereqFilename.ReplaceInline(TEXT("\\"), TEXT("/"))
701   Объявляет — const FFileManifest* const * FoundFileManifest = FileManifestLookup.Find(PrereqFilename);
702   Если (FoundFileManifest)
704     Объявляет — FSHAHash PrereqHash;
705     Вызывает FMemory::Memcpy(PrereqHash.Hash, (*FoundFileManifest)->SHA1Hash.Hash, FSHA1::DigestSize)
706     Вызывает ManifestMeta.PrereqIds.Add(PrereqHash.ToString())
711 Объявляет — TSharedPtr<FJsonValue> JsonDataGroupList = JsonValueMap.FindRef(TEXT("DataGroupList"));
712 Если (JsonDataGroupList.IsValid())
714   Объявляет — TSharedPtr<FJsonObject> JsonDataGroupListObj = JsonDataGroupList->AsObject();
715   Цикл — for (auto DataGroupIt = JsonDataGroupListObj->Values.CreateConstIterator(); DataGroupIt && bSuccess; ++DataGroupIt)
717     Объявляет — FGuid DataGuid;
718     Объявляет — uint8 DataGroup = INDEX_NONE;
720     Записывает в bSuccess значение bSuccess && FGuid::Parse(DataGroupIt.Key(), DataGuid)
721     Записывает в bSuccess значение bSuccess && FromStringBlob(DataGroupIt.Value()->AsString(), DataGroup)
722     Если (bSuccess && MutableChunkInfoLookup.Contains(DataGuid))
724       Объявляет — FChunkInfo* ChunkInfoData = MutableChunkInfoLookup[DataGuid];
725       Записывает в ChunkInfoData->GroupNumber значение DataGroup
729 Иначе
729   Если (bSuccess)
733     Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
735       Записывает в ChunkInfo.GroupNumber значение FCrc::MemCrc_DEPRECATED(&ChunkInfo.Guid, sizeof(FGuid)) % 100
740 Объявляет — bool bHasChunkFilesizeList = false;
741 Объявляет — TSharedPtr< FJsonValue > JsonChunkFilesizeList = JsonValueMap.FindRef(TEXT("ChunkFilesizeList"));
742 Если (JsonChunkFilesizeList.IsValid())
744   Объявляет — TSharedPtr< FJsonObject > JsonChunkFilesizeListObj = JsonChunkFilesizeList->AsObject();
745   Цикл — for (auto ChunkFilesizeIt = JsonChunkFilesizeListObj->Values.CreateConstIterator(); ChunkFilesizeIt; ++ChunkFilesizeIt)
747     Объявляет — FGuid ChunkGuid;
748     Объявляет — int64 ChunkSize = 0;
749     Если (FGuid::Parse(ChunkFilesizeIt.Key(), ChunkGuid))
751       Вызывает FromStringBlob(ChunkFilesizeIt.Value()->AsString(), ChunkSize)
752       Если (MutableChunkInfoLookup.Contains(ChunkGuid))
754         Объявляет — FChunkInfo* ChunkInfoData = MutableChunkInfoLookup[ChunkGuid];
755         Записывает в ChunkInfoData->FileSize значение ChunkSize
756         Записывает в bHasChunkFilesizeList значение true
761 Если (bHasChunkFilesizeList == false)
764   Перебор — for (FChunkInfo& ChunkInfo : ChunkDataList.ChunkList)
766     Записывает в ChunkInfo.FileSize значение 1048576
772 Объявляет — TSharedPtr<FJsonValue> JsonIsFileData = JsonValueMap.FindRef(TEXT("bIsFileData"));
773 Если (JsonIsFileData.IsValid() && JsonIsFileData->Type == EJson::Boolean)
775   Записывает в ManifestMeta.bIsFileData значение JsonIsFileData->AsBool()
777 Иначе
779   Записывает в ManifestMeta.bIsFileData значение !bHasChunkHashList
783 Объявляет — TSharedPtr< FJsonValue > JsonCustomFields = JsonValueMap.FindRef( TEXT( "CustomFields" ) );
784 Если ( JsonCustomFields.IsValid() )
786   Объявляет — TSharedPtr< FJsonObject > JsonCustomFieldsObj = JsonCustomFields->AsObject();
787   Цикл — for( auto CustomFieldIt = JsonCustomFieldsObj->Values.CreateConstIterator(); CustomFieldIt && bSuccess; ++CustomFieldIt )
789     Вызывает CustomFields.Fields.Add(FString(CustomFieldIt.Key()), CustomFieldIt.Value()->AsString())
794 Если (ManifestMeta.bIsFileData)
796   Перебор — for (FFileManifest& FileManifest : FileManifestList.FileList)
798     Если (FileManifest.ChunkParts.Num() == 1)
800       Объявляет — const FGuid& Guid = FileManifest.ChunkParts[0].Guid;
801       Вызывает FileNameLookup.Add(Guid, &FileManifest.Filename)
802       Если (MutableChunkInfoLookup.Contains(Guid))
804         Объявляет — FChunkInfo* ChunkInfoData = MutableChunkInfoLookup[Guid];
805         Записывает в ChunkInfoData->FileSize значение FileManifest.FileSize
806         Записывает в ChunkInfoData->ShaHash значение FileManifest.SHA1Hash
809     Иначе
811       Записывает в bSuccess значение false
817 Записывает в ManifestMeta.BuildId значение FBuildPatchUtils::GetBackwardsCompatibleBuildId(ManifestMeta)
820 Записывает в ChunkDataList.FeatureLevel значение ManifestMeta.FeatureLevel
821 Записывает в FileManifestList.FeatureLevel значение ManifestMeta.FeatureLevel
822 Записывает в CustomFields.FeatureLevel значение ManifestMeta.FeatureLevel
825 Вызывает FileManifestList.OnPostLoad()
828 Записывает в bNeedsResaving значение true
831 Вызывает InitLookups()
834 Если ( !bSuccess )
836   Вызывает DestroyData()
839 Возвращает bSuccess
```

<a id="sym-1497563"></a>

## FBuildPatchAppManifest::GetChunksRequiredForFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 842 · function

```
void FBuildPatchAppManifest::GetChunksRequiredForFiles(const TSet<FString> & Filenames,TSet<FGuid> & RequiredChunks) const
```

AST · строки 842–855

```
844 Перебор — for (const FString& Filename : Filenames)
846   Объявляет — const FFileManifest* FileManifest = GetFileManifest(Filename);
847   Если (FileManifest != nullptr)
849     Перебор — for (const FChunkPart& ChunkPart : FileManifest->ChunkParts)
851       Вызывает RequiredChunks.Add(ChunkPart.Guid)
```

<a id="sym-1497564"></a>

## FBuildPatchAppManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 857 · function

```
int64 FBuildPatchAppManifest::GetDownloadSize() const
```

AST · строки 857–860

```
859 Возвращает TotalDownloadSize
```

<a id="sym-1497565"></a>

## FBuildPatchAppManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 862 · function

```
int64 FBuildPatchAppManifest::GetDownloadSize(const TSet<FString> & Tags) const
```

AST · строки 862–865

```
864 Возвращает GetDownloadSize(GetTaggedFileManifests(Tags))
```

<a id="sym-1497566"></a>

## FBuildPatchAppManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 867 · function

```
int64 FBuildPatchAppManifest::GetDownloadSize(const TSet<const FFileManifest * > & TaggedFiles) const
```

AST · строки 867–889

```
870 Объявляет — TSet<FGuid> RequiredChunks;
871 Объявляет — int64 TotalSize = 0;
872 Перебор — for (const FFileManifest* File : TaggedFiles)
874   Перебор — for (const FChunkPart& ChunkPart : File->ChunkParts)
876     Объявляет — bool bAlreadyInSet;
877     Вызывает RequiredChunks.Add(ChunkPart.Guid, &bAlreadyInSet)
878     Если (!bAlreadyInSet)
880       Объявляет — const FChunkInfo* const* ChunkInfo = ChunkInfoLookup.Find(ChunkPart.Guid);
881       Если (ChunkInfo != nullptr)
883         Обновляет TotalSize операцией += с (*ChunkInfo)->FileSize
888 Возвращает TotalSize
```

<a id="sym-1497567"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 891 · function

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<FString> & Tags,const IBuildManifestRef & PreviousVersion) const
```

Возвращает результат GetDeltaDownloadSize с аргументами Tags, PreviousVersion, Tags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–894

```
893 Возвращает GetDeltaDownloadSize(Tags, PreviousVersion, Tags)
```

<a id="sym-1497568"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 896 · function

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<FString> & InTags,const IBuildManifestRef & InPreviousVersion,const TSet<FString> & InPreviousTags) const
```

AST · строки 896–926

```
898 Объявляет — const TSet<FString>* Tags = &InTags;
899 Объявляет — FBuildPatchAppManifestRef PreviousVersion = StaticCastSharedRef< FBuildPatchAppManifest >(InPreviousVersion);
900 Объявляет — const TSet<FString>* PreviousTags = &InPreviousTags;
901 Объявляет — TSet<FString> TagsManifest, PreviousTagsManifest;
902 Если (Tags->Num() == 0)
904   Вызывает GetFileTagList(TagsManifest)
905   Записывает в Tags значение &TagsManifest
907 Если (PreviousTags->Num() == 0)
909   Вызывает PreviousVersion->GetFileTagList(PreviousTagsManifest)
910   Записывает в PreviousTags значение &PreviousTagsManifest
914 Объявляет — TSet<FString> FilesInstalled;
915 Объявляет — TSet<FGuid> ChunksRequired;
916 Объявляет — TSet<FGuid> ChunksInstalled;
917 Вызывает PreviousVersion->GetTaggedFileList(*PreviousTags, FilesInstalled)
918 Вызывает PreviousVersion->GetChunksRequiredForFiles(FilesInstalled, ChunksRequired)
919 Вызывает PreviousVersion->EnumerateProducibleChunks(*PreviousTags, ChunksRequired, ChunksInstalled)
922 Объявляет — TSet<FString> AllTaggedFiles;
923 Вызывает GetTaggedFileList(*Tags, AllTaggedFiles)
925 Возвращает GetDeltaDownloadSize(AllTaggedFiles, InPreviousVersion, FilesInstalled, ChunksInstalled)
```

<a id="sym-1497569"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 928 · function

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<const FFileManifest * > & InTaggedManifests,const IBuildManifestRef & InPreviousVersion,const TSet<FString> & InFilesInstalled,const TSet<FGuid> & InChunksInstalled) const
```

AST · строки 928–935

```
931 Объявляет — TSet<FString> AllTaggedFiles;
932 Вызывает Algo::Transform(InTaggedManifests, AllTaggedFiles, [](const FFileManifest* File) { return File->Filename; })
934 Возвращает GetDeltaDownloadSize(AllTaggedFiles, InPreviousVersion, InFilesInstalled, InChunksInstalled)
```

<a id="sym-1497570"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize::__anonbe21c5910102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 932 · function

```
FBuildPatchAppManifest::GetDeltaDownloadSize::__anonbe21c5910102(const FFileManifest* File)
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — []
932 Возвращает File->Filename
```

<a id="sym-1497571"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 937 · function

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<FString> & InAllTaggedFiles,const IBuildManifestRef & InPreviousVersion,const TSet<FString> & InFilesInstalled,const TSet<FGuid> & InChunksInstalled) const
```

AST · строки 937–956

```
939 Объявляет — FBuildPatchAppManifestRef PreviousVersion = StaticCastSharedRef< FBuildPatchAppManifest >(InPreviousVersion);
942 Объявляет — FString DummyString;
943 Объявляет — TSet<FString> OutdatedFiles;
944 Вызывает GetOutdatedFiles(&PreviousVersion.Get(), DummyString, InAllTaggedFiles, OutdatedFiles)
946 Объявляет — const TSet<FString> NewFilesNeeded = InAllTaggedFiles.Difference(InFilesInstalled);
947 Объявляет — const TSet<FString> UpdatedFilesNeeded = OutdatedFiles.Intersect(InAllTaggedFiles);
948 Объявляет — const TSet<FString> FilesNeeded = NewFilesNeeded.Union(UpdatedFilesNeeded);
950 Объявляет — TSet<FGuid> ChunksNeeded;
951 Вызывает GetChunksRequiredForFiles(FilesNeeded, ChunksNeeded)
952 Записывает в ChunksNeeded значение ChunksNeeded.Difference(InChunksInstalled)
955 Возвращает GetDataSize(ChunksNeeded)
```

<a id="sym-1497572"></a>

## FBuildPatchAppManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 958 · function

```
int64 FBuildPatchAppManifest::GetBuildSize() const
```

AST · строки 958–961

```
960 Возвращает TotalBuildSize
```

<a id="sym-1497573"></a>

## FBuildPatchAppManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 963 · function

```
int64 FBuildPatchAppManifest::GetBuildSize(const TSet<FString> & Tags) const
```

AST · строки 963–966

```
965 Возвращает GetBuildSize(GetTaggedFileManifests(Tags))
```

<a id="sym-1497574"></a>

## FBuildPatchAppManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 968 · function

```
int64 FBuildPatchAppManifest::GetBuildSize(const TSet<const FFileManifest * > & TaggedFiles) const
```

AST · строки 968–972

```
971 Возвращает Algo::Accumulate<int64>(TaggedFiles, 0, [](int64 Result, const FFileManifest* File) { return Result + File->FileSize; })
```

<a id="sym-1497575"></a>

## FBuildPatchAppManifest::GetBuildSize::__anonbe21c5910202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 971 · function

```
FBuildPatchAppManifest::GetBuildSize::__anonbe21c5910202(int64 Result, const FFileManifest* File)
```

Лямбда AST · строки 971–971

```
971 Захват лямбды — []
971 Возвращает Result + File->FileSize
```

<a id="sym-1497576"></a>

## FBuildPatchAppManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 974 · function

```
TArray<FString> FBuildPatchAppManifest::GetBuildFileList() const
```

AST · строки 974–979

```
976 Объявляет — TArray<FString> Filenames;
977 Вызывает GetFileList(Filenames)
978 Возвращает Filenames
```

<a id="sym-1497577"></a>

## FBuildPatchAppManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 981 · function

```
TArray<FStringView> FBuildPatchAppManifest::GetBuildFileListView() const
```

AST · строки 981–986

```
983 Объявляет — TArray<FStringView> Filenames;
984 Вызывает GetFileList(Filenames)
985 Возвращает Filenames
```

<a id="sym-1497578"></a>

## FBuildPatchAppManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 988 · function

```
TArray<FString> FBuildPatchAppManifest::GetBuildFileList(const TSet<FString> & Tags) const
```

AST · строки 988–993

```
990 Объявляет — TArray<FString> Filenames;
991 Вызывает GetTaggedFileList(Tags, Filenames)
992 Возвращает Filenames
```

<a id="sym-1497579"></a>

## FBuildPatchAppManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 995 · function

```
TArray<FStringView> FBuildPatchAppManifest::GetBuildFileListView(const TSet<FString> & Tags) const
```

AST · строки 995–1000

```
997 Объявляет — TArray<FStringView> Filenames;
998 Вызывает GetTaggedFileList(Tags, Filenames)
999 Возвращает Filenames
```

<a id="sym-1497580"></a>

## FBuildPatchAppManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1002 · function

```
int64 FBuildPatchAppManifest::GetFileSize(const TArray<FString> & Filenames) const
```

AST · строки 1002–1005

```
1004 Возвращает Algo::Accumulate<int64>(Filenames, 0, [this](int64 Size, const FString& Filename){ return Size + GetFileSize(Filename); })
```

<a id="sym-1497581"></a>

## FBuildPatchAppManifest::GetFileSize::__anonbe21c5910302

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1004 · function

```
FBuildPatchAppManifest::GetFileSize::__anonbe21c5910302(int64 Size, const FString& Filename)
```

Лямбда AST · строки 1004–1004

```
1004 Захват лямбды — [this]
1004 Возвращает Size + GetFileSize(Filename)
```

<a id="sym-1497582"></a>

## FBuildPatchAppManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1007 · function

```
int64 FBuildPatchAppManifest::GetFileSize(const TSet<FString> & Filenames) const
```

AST · строки 1007–1010

```
1009 Возвращает Algo::Accumulate<int64>(Filenames, 0, [this](int64 Size, const FString& Filename){ return Size + GetFileSize(Filename); })
```

<a id="sym-1497583"></a>

## FBuildPatchAppManifest::GetFileSize::__anonbe21c5910402

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1009 · function

```
FBuildPatchAppManifest::GetFileSize::__anonbe21c5910402(int64 Size, const FString& Filename)
```

Лямбда AST · строки 1009–1009

```
1009 Захват лямбды — [this]
1009 Возвращает Size + GetFileSize(Filename)
```

<a id="sym-1497584"></a>

## FBuildPatchAppManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1012 · function

```
int64 FBuildPatchAppManifest::GetFileSize(FStringView Filename) const
```

AST · строки 1012–1020

```
1014 Объявляет — const FFileManifest *const *const FileManifest = FileManifestLookup.Find(Filename);
1015 Если (FileManifest != nullptr)
1017   Возвращает (*FileManifest)->FileSize
1019 Возвращает 0
```

<a id="sym-1497585"></a>

## FBuildPatchAppManifest::GetFileMetaFlags

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1022 · function

```
EFileMetaFlags FBuildPatchAppManifest::GetFileMetaFlags(const FString & Filename) const
```

AST · строки 1022–1030

```
1024 Объявляет — const FFileManifest *const *const FileManifest = FileManifestLookup.Find(Filename);
1025 Если (FileManifest != nullptr)
1027   Возвращает (*FileManifest)->FileMetaFlags
1029 Возвращает EFileMetaFlags::None
```

<a id="sym-1497586"></a>

## FBuildPatchAppManifest::GetFileMD5Hash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1032 · function

```
const FMD5Hash * FBuildPatchAppManifest::GetFileMD5Hash(const FString & Filename) const
```

AST · строки 1032–1043

```
1034 Если (GetFeatureLevel() >= BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType)
1036   Объявляет — const FFileManifest* const* const FileManifest = FileManifestLookup.Find(Filename);
1037   Если (FileManifest != nullptr)
1039     Возвращает &(*FileManifest)->MD5Hash
1042 Возвращает nullptr
```

<a id="sym-1497587"></a>

## FBuildPatchAppManifest::GetFileSHA1Hash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1045 · function

```
const FSHAHash * FBuildPatchAppManifest::GetFileSHA1Hash(const FString & Filename) const
```

AST · строки 1045–1053

```
1047 Объявляет — const FFileManifest* const* const FileManifest = FileManifestLookup.Find(Filename);
1048 Если (FileManifest != nullptr)
1050   Возвращает &(*FileManifest)->SHA1Hash
1052 Возвращает nullptr
```

<a id="sym-1497588"></a>

## FBuildPatchAppManifest::GetFileSHA256Hash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1055 · function

```
const FSHA256Signature * FBuildPatchAppManifest::GetFileSHA256Hash(const FString & Filename) const
```

AST · строки 1055–1066

```
1057 Если (GetFeatureLevel() >= BuildPatchServices::EFeatureLevel::StoresFileSHA256Hashes)
1059   Объявляет — const FFileManifest* const* const FileManifest = FileManifestLookup.Find(Filename);
1060   Если (FileManifest != nullptr)
1062     Возвращает &(*FileManifest)->SHA256Hash
1065 Возвращает nullptr
```

<a id="sym-1497589"></a>

## FBuildPatchAppManifest::GetFileMIMEType

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1068 · function

```
const FString * FBuildPatchAppManifest::GetFileMIMEType(const FString & Filename) const
```

AST · строки 1068–1079

```
1070 Если (GetFeatureLevel() >= BuildPatchServices::EFeatureLevel::StoresFileMD5HashesAndMIMEType)
1072   Объявляет — const FFileManifest* const* const FileManifest = FileManifestLookup.Find(Filename);
1073   Если (FileManifest != nullptr)
1075     Возвращает &(*FileManifest)->MIMEType
1078 Возвращает nullptr
```

<a id="sym-1497590"></a>

## FBuildPatchAppManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1081 · function

```
int64 FBuildPatchAppManifest::GetDataSize(const FGuid & DataGuid) const
```

AST · строки 1081–1099

```
1083 Если (ChunkInfoLookup.Contains(DataGuid))
1086   Возвращает ChunkInfoLookup[DataGuid]->FileSize
1088 Иначе
1088   Если (ManifestMeta.bIsFileData)
1091     Вызывает check(FileNameLookup.Contains(DataGuid))
1092     Возвращает GetFileSize(*FileNameLookup[DataGuid])
1094   Иначе
1097     Возвращает 1024 * 1024
```

<a id="sym-1497591"></a>

## FBuildPatchAppManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1101 · function

```
int64 FBuildPatchAppManifest::GetDataSize(const TArray<FGuid> & DataGuids) const
```

AST · строки 1101–1104

```
1103 Возвращает Algo::Accumulate<int64>(DataGuids, 0, [this](int64 Size, const FGuid& DataGuid){ return Size + GetDataSize(DataGuid); })
```

<a id="sym-1497592"></a>

## FBuildPatchAppManifest::GetDataSize::__anonbe21c5910502

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1103 · function

```
FBuildPatchAppManifest::GetDataSize::__anonbe21c5910502(int64 Size, const FGuid& DataGuid)
```

Лямбда AST · строки 1103–1103

```
1103 Захват лямбды — [this]
1103 Возвращает Size + GetDataSize(DataGuid)
```

<a id="sym-1497593"></a>

## FBuildPatchAppManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1106 · function

```
int64 FBuildPatchAppManifest::GetDataSize(const TSet<FGuid> & DataGuids) const
```

AST · строки 1106–1109

```
1108 Возвращает Algo::Accumulate<int64>(DataGuids, 0, [this](int64 Size, const FGuid& DataGuid){ return Size + GetDataSize(DataGuid); })
```

<a id="sym-1497594"></a>

## FBuildPatchAppManifest::GetDataSize::__anonbe21c5910602

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1108 · function

```
FBuildPatchAppManifest::GetDataSize::__anonbe21c5910602(int64 Size, const FGuid& DataGuid)
```

Лямбда AST · строки 1108–1108

```
1108 Захват лямбды — [this]
1108 Возвращает Size + GetDataSize(DataGuid)
```

<a id="sym-1497595"></a>

## FBuildPatchAppManifest::GetNumFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1111 · function

```
uint32 FBuildPatchAppManifest::GetNumFiles() const
```

Возвращает результат FileManifestList.FileList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1114

```
1113 Возвращает FileManifestList.FileList.Num()
```

<a id="sym-1497596"></a>

## FBuildPatchAppManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1116 · function

```
void FBuildPatchAppManifest::GetFileList(TArray<FString> & Filenames) const
```

Передаёт управление Algo::Transform с аргументами FileManifestList.FileList, Filenames, &FFileManifest::Filename. Сам вызов записан как отдельная инструкция.

AST · строки 1116–1119

```
1118 Вызывает Algo::Transform(FileManifestList.FileList, Filenames, &FFileManifest::Filename)
```

<a id="sym-1497597"></a>

## FBuildPatchAppManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1121 · function

```
void FBuildPatchAppManifest::GetFileList(TArray<FStringView> & Filenames) const
```

Передаёт управление Algo::Transform с аргументами FileManifestList.FileList, Filenames, &FFileManifest::Filename. Сам вызов записан как отдельная инструкция.

AST · строки 1121–1124

```
1123 Вызывает Algo::Transform(FileManifestList.FileList, Filenames, &FFileManifest::Filename)
```

<a id="sym-1497598"></a>

## FBuildPatchAppManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1126 · function

```
void FBuildPatchAppManifest::GetFileList(TSet<FString> & Filenames) const
```

Передаёт управление Algo::Transform с аргументами FileManifestList.FileList, Filenames, &FFileManifest::Filename. Сам вызов записан как отдельная инструкция.

AST · строки 1126–1129

```
1128 Вызывает Algo::Transform(FileManifestList.FileList, Filenames, &FFileManifest::Filename)
```

<a id="sym-1497599"></a>

## FBuildPatchAppManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1131 · function

```
TSet<FString> FBuildPatchAppManifest::GetFileTagList() const
```

AST · строки 1131–1136

```
1133 Объявляет — TSet<FString> TagSet;
1134 Вызывает GetFileTagList(TagSet)
1135 Возвращает TagSet
```

<a id="sym-1497600"></a>

## FBuildPatchAppManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1138 · function

```
void FBuildPatchAppManifest::GetFileTagList(TSet<FString> & Tags) const
```

Передаёт управление Algo::Transform с аргументами TaggedFilesLookup, Tags, &TPair<FString, TArray<const BuildPatchServices::FFileManifest*>>::Key. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает Algo::Transform(TaggedFilesLookup, Tags, &TPair<FString, TArray<const BuildPatchServices::FFileManifest*>>::Key)
```

<a id="sym-1497601"></a>

## FBuildPatchAppManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1143 · function

```
void FBuildPatchAppManifest::GetTaggedFileList(const TSet<FString> & Tags,TArray<FString> & TaggedFiles) const
```

AST · строки 1143–1146

```
1145 Вызывает Algo::Transform(GetTaggedFileManifests(Tags), TaggedFiles, [&](const FFileManifest* FileManifest) { return FileManifest->Filename; })
```

<a id="sym-1497602"></a>

## FBuildPatchAppManifest::GetTaggedFileList::__anonbe21c5910702

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1145 · function

```
FBuildPatchAppManifest::GetTaggedFileList::__anonbe21c5910702(const FFileManifest* FileManifest)
```

Лямбда AST · строки 1145–1145

```
1145 Захват лямбды — [&]
1145 Возвращает FileManifest->Filename
```

<a id="sym-1497603"></a>

## FBuildPatchAppManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1148 · function

```
void FBuildPatchAppManifest::GetTaggedFileList(const TSet<FString> & Tags,TArray<FStringView> & TaggedFiles) const
```

AST · строки 1148–1161

```
1150 Перебор — for (const FString& Tag : Tags)
1152   Объявляет — const TArray<const FFileManifest*>* const Files = TaggedFilesLookup.Find(Tag);
1153   Если (Files != nullptr)
1155     Перебор — for (const FFileManifest* File : *Files)
1157       Вызывает TaggedFiles.Add(File->Filename)
```

<a id="sym-1497604"></a>

## FBuildPatchAppManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1163 · function

```
void FBuildPatchAppManifest::GetTaggedFileList(const TSet<FString> & Tags,TSet<FString> & TaggedFiles) const
```

AST · строки 1163–1166

```
1165 Вызывает Algo::Transform(GetTaggedFileManifests(Tags), TaggedFiles, [&](const FFileManifest* FileManifest) { return FileManifest->Filename; })
```

<a id="sym-1497605"></a>

## FBuildPatchAppManifest::GetTaggedFileList::__anonbe21c5910802

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1165 · function

```
FBuildPatchAppManifest::GetTaggedFileList::__anonbe21c5910802(const FFileManifest* FileManifest)
```

Лямбда AST · строки 1165–1165

```
1165 Захват лямбды — [&]
1165 Возвращает FileManifest->Filename
```

<a id="sym-1497606"></a>

## FBuildPatchAppManifest::GetTaggedFileManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1168 · function

```
TSet<const FFileManifest * > FBuildPatchAppManifest::GetTaggedFileManifests(const TSet<FString> & Tags) const
```

AST · строки 1168–1179

```
1170 Объявляет — TSet<const FFileManifest*> TaggedFiles;
1171 Перебор — for (const FString& Tag : Tags)
1173   Если (const TArray<const FFileManifest*>* const Files = TaggedFilesLookup.Find(Tag))
1175     Вызывает TaggedFiles.Append(*Files)
1178 Возвращает TaggedFiles
```

<a id="sym-1497607"></a>

## FBuildPatchAppManifest::GetDataList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1181 · function

```
void FBuildPatchAppManifest::GetDataList(TArray<FGuid> & DataGuids) const
```

Передаёт управление Algo::Transform с аргументами ChunkDataList.ChunkList, DataGuids, &FChunkInfo::Guid. Сам вызов записан как отдельная инструкция.

AST · строки 1181–1184

```
1183 Вызывает Algo::Transform(ChunkDataList.ChunkList, DataGuids, &FChunkInfo::Guid)
```

<a id="sym-1497608"></a>

## FBuildPatchAppManifest::GetDataList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1186 · function

```
void FBuildPatchAppManifest::GetDataList(TSet<FGuid> & DataGuids) const
```

Передаёт управление Algo::Transform с аргументами ChunkDataList.ChunkList, DataGuids, &FChunkInfo::Guid. Сам вызов записан как отдельная инструкция.

AST · строки 1186–1189

```
1188 Вызывает Algo::Transform(ChunkDataList.ChunkList, DataGuids, &FChunkInfo::Guid)
```

<a id="sym-1497609"></a>

## FBuildPatchAppManifest::GetFileManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1191 · function

```
const FFileManifest * FBuildPatchAppManifest::GetFileManifest(const FString & Filename) const
```

AST · строки 1191–1195

```
1193 Объявляет — const FFileManifest* const * FileManifest = FileManifestLookup.Find(Filename);
1194 Возвращает (FileManifest != nullptr) ? (*FileManifest) : nullptr
```

<a id="sym-1497610"></a>

## FBuildPatchAppManifest::GetFileManifestIterator

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1197 · function

```
TArray<FFileManifest>::TConstIterator FBuildPatchAppManifest::GetFileManifestIterator() const
```

Возвращает результат FileManifestList.FileList.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1197–1200

```
1199 Возвращает FileManifestList.FileList.CreateConstIterator()
```

<a id="sym-1497611"></a>

## FBuildPatchAppManifest::IsFileDataManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1202 · function

```
bool FBuildPatchAppManifest::IsFileDataManifest() const
```

AST · строки 1202–1205

```
1204 Возвращает ManifestMeta.bIsFileData
```

<a id="sym-1497612"></a>

## FBuildPatchAppManifest::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1207 · function

```
bool FBuildPatchAppManifest::GetChunkHash(const FGuid & ChunkGuid,uint64 & OutHash) const
```

AST · строки 1207–1216

```
1209 Объявляет — const FChunkInfo* const * ChunkInfo = ChunkInfoLookup.Find(ChunkGuid);
1210 Если (ChunkInfo != nullptr)
1212   Записывает в OutHash значение (*ChunkInfo)->Hash
1213   Возвращает true
1215 Возвращает false
```

<a id="sym-1497613"></a>

## FBuildPatchAppManifest::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1218 · function

```
bool FBuildPatchAppManifest::GetChunkShaHash(const FGuid & ChunkGuid,FSHAHash & OutHash) const
```

AST · строки 1218–1228

```
1220 Объявляет — static const uint8 Zero[FSHA1::DigestSize] = {0};
1221 Объявляет — const FChunkInfo* const * ChunkInfo = ChunkInfoLookup.Find(ChunkGuid);
1222 Если (ChunkInfo != nullptr)
1224   Записывает в OutHash значение (*ChunkInfo)->ShaHash
1225   Возвращает FMemory::Memcmp(OutHash.Hash, Zero, FSHA1::DigestSize) != 0
1227 Возвращает false
```

<a id="sym-1497614"></a>

## FBuildPatchAppManifest::GetChunkEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1230 · function

```
bool FBuildPatchAppManifest::GetChunkEncryptionSecretId(const FGuid & ChunkGuid,FGuid & OutEncryptionSecretId) const
```

AST · строки 1230–1239

```
1232 Объявляет — const FChunkInfo* const* ChunkInfo = ChunkInfoLookup.Find(ChunkGuid);
1233 Если (ChunkInfo != nullptr)
1235   Записывает в OutEncryptionSecretId значение (*ChunkInfo)->EncryptionSecretId
1236   Возвращает OutEncryptionSecretId.IsValid()
1238 Возвращает false
```

<a id="sym-1497615"></a>

## FBuildPatchAppManifest::GetChunkInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1241 · function

```
const BuildPatchServices::FChunkInfo * FBuildPatchAppManifest::GetChunkInfo(const FGuid & ChunkGuid) const
```

AST · строки 1241–1246

```
1243 Объявляет — const BuildPatchServices::FChunkInfo* const * const ChunkInfoPtrPtr = ChunkInfoLookup.Find(ChunkGuid);
1244 Объявляет — const BuildPatchServices::FChunkInfo* const ChunkInfoPtr = ChunkInfoPtrPtr == nullptr ? nullptr : *ChunkInfoPtrPtr;
1245 Возвращает ChunkInfoPtr
```

<a id="sym-1497616"></a>

## FBuildPatchAppManifest::GetFileHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1248 · function

```
bool FBuildPatchAppManifest::GetFileHash(const FGuid & FileGuid,FSHAHash & OutHash) const
```

AST · строки 1248–1256

```
1250 Объявляет — const FString* const * FoundFilename = FileNameLookup.Find(FileGuid);
1251 Если (FoundFilename != nullptr)
1253   Возвращает GetFileHash(**FoundFilename, OutHash)
1255 Возвращает false
```

<a id="sym-1497617"></a>

## FBuildPatchAppManifest::GetFileHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1258 · function

```
bool FBuildPatchAppManifest::GetFileHash(const FString & Filename,FSHAHash & OutHash) const
```

AST · строки 1258–1267

```
1260 Объявляет — const FFileManifest* const * FoundFileManifest = FileManifestLookup.Find(Filename);
1261 Если (FoundFileManifest != nullptr)
1263   Вызывает FMemory::Memcpy(OutHash.Hash, (*FoundFileManifest)->SHA1Hash.Hash, FSHA1::DigestSize)
1264   Возвращает true
1266 Возвращает false
```

<a id="sym-1497618"></a>

## FBuildPatchAppManifest::GetFilePartHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1269 · function

```
bool FBuildPatchAppManifest::GetFilePartHash(const FGuid & FilePartGuid,uint64 & OutHash) const
```

AST · строки 1269–1278

```
1271 Объявляет — const FChunkInfo* const * FilePartInfo = ChunkInfoLookup.Find(FilePartGuid);
1272 Если (FilePartInfo != nullptr)
1274   Записывает в OutHash значение (*FilePartInfo)->Hash
1275   Возвращает true
1277 Возвращает false
```

<a id="sym-1497619"></a>

## FBuildPatchAppManifest::GetFeatureLevel

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1280 · function

```
BuildPatchServices::EFeatureLevel FBuildPatchAppManifest::GetFeatureLevel() const
```

AST · строки 1280–1283

```
1282 Возвращает ManifestMeta.FeatureLevel
```

<a id="sym-1497620"></a>

## FBuildPatchAppManifest::GetAppID

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1285 · function

```
uint32 FBuildPatchAppManifest::GetAppID() const
```

AST · строки 1285–1288

```
1287 Возвращает ManifestMeta.AppID
```

<a id="sym-1497621"></a>

## FBuildPatchAppManifest::GetAppName

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1290 · function

```
const FString & FBuildPatchAppManifest::GetAppName() const
```

Границы Ctags · строки 1290–1293

```
1292 Возвращает ManifestMeta.AppName
```

<a id="sym-1497622"></a>

## FBuildPatchAppManifest::GetVersionString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1295 · function

```
const FString & FBuildPatchAppManifest::GetVersionString() const
```

Границы Ctags · строки 1295–1298

```
1297 Возвращает ManifestMeta.BuildVersion
```

<a id="sym-1497623"></a>

## FBuildPatchAppManifest::GetUniqueBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1300 · function

```
const FString & FBuildPatchAppManifest::GetUniqueBuildId() const
```

Границы Ctags · строки 1300–1303

```
1302 Возвращает ManifestMeta.BuildId
```

<a id="sym-1497624"></a>

## FBuildPatchAppManifest::GetEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1305 · function

```
const FGuid & FBuildPatchAppManifest::GetEncryptionSecretId(bool * bOutIsManifestEncrypted) const
```

Границы Ctags · строки 1305–1312

```
1307 Если (bOutIsManifestEncrypted)
1309   Записывает в *bOutIsManifestEncrypted значение bIsManifestEncrypted
1311 Возвращает EncryptionSecretId
```

<a id="sym-1497625"></a>

## FBuildPatchAppManifest::IsManifestEncrypted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1314 · function

```
bool FBuildPatchAppManifest::IsManifestEncrypted() const
```

AST · строки 1314–1317

```
1316 Возвращает bIsManifestEncrypted
```

<a id="sym-1497626"></a>

## FBuildPatchAppManifest::IsOriginallyFullyEncrypted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1319 · function

```
bool FBuildPatchAppManifest::IsOriginallyFullyEncrypted() const
```

AST · строки 1319–1323

```
1321 Возвращает EncryptionSecretId.IsValid() && Algo::AllOf(ChunkDataList.ChunkList, [](const FChunkInfo& Info) { return Info.EncryptionSecretId.IsValid(); })
```

<a id="sym-1497627"></a>

## FBuildPatchAppManifest::IsOriginallyFullyEncrypted::__anonbe21c5910902

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1322 · function

```
FBuildPatchAppManifest::IsOriginallyFullyEncrypted::__anonbe21c5910902(const FChunkInfo& Info)
```

Лямбда AST · строки 1322–1322

```
1322 Захват лямбды — []
1322 Возвращает Info.EncryptionSecretId.IsValid()
```

<a id="sym-1497628"></a>

## FBuildPatchAppManifest::GetNecessaryEncryptionSecretIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1325 · function

```
TSet<FGuid> FBuildPatchAppManifest::GetNecessaryEncryptionSecretIds() const
```

AST · строки 1325–1332

```
1327 Объявляет — TSet<FGuid> EncryptionSecretIds;
1328 Вызывает EncryptionSecretIds.Add(EncryptionSecretId)
1329 Вызывает Algo::Transform(ChunkDataList.ChunkList, EncryptionSecretIds, &FChunkInfo::EncryptionSecretId)
1330 Вызывает EncryptionSecretIds.Remove(FGuid())
1331 Возвращает EncryptionSecretIds
```

<a id="sym-1497629"></a>

## FBuildPatchAppManifest::GetLaunchExe

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1334 · function

```
const FString & FBuildPatchAppManifest::GetLaunchExe() const
```

Границы Ctags · строки 1334–1337

```
1336 Возвращает ManifestMeta.LaunchExe
```

<a id="sym-1497630"></a>

## FBuildPatchAppManifest::GetLaunchCommand

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1339 · function

```
const FString & FBuildPatchAppManifest::GetLaunchCommand() const
```

Границы Ctags · строки 1339–1342

```
1341 Возвращает ManifestMeta.LaunchCommand
```

<a id="sym-1497631"></a>

## FBuildPatchAppManifest::GetPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1344 · function

```
const TSet<FString> & FBuildPatchAppManifest::GetPrereqIds() const
```

Границы Ctags · строки 1344–1347

```
1346 Возвращает ManifestMeta.PrereqIds
```

<a id="sym-1497632"></a>

## FBuildPatchAppManifest::GetPrereqName

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1349 · function

```
const FString & FBuildPatchAppManifest::GetPrereqName() const
```

Границы Ctags · строки 1349–1352

```
1351 Возвращает ManifestMeta.PrereqName
```

<a id="sym-1497633"></a>

## FBuildPatchAppManifest::GetPrereqPath

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1354 · function

```
const FString & FBuildPatchAppManifest::GetPrereqPath() const
```

Границы Ctags · строки 1354–1357

```
1356 Возвращает ManifestMeta.PrereqPath
```

<a id="sym-1497634"></a>

## FBuildPatchAppManifest::GetPrereqArgs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1359 · function

```
const FString & FBuildPatchAppManifest::GetPrereqArgs() const
```

Границы Ctags · строки 1359–1362

```
1361 Возвращает ManifestMeta.PrereqArgs
```

<a id="sym-1497635"></a>

## FBuildPatchAppManifest::GetUninstallActionPath

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1364 · function

```
const FString & FBuildPatchAppManifest::GetUninstallActionPath() const
```

Границы Ctags · строки 1364–1367

```
1366 Возвращает ManifestMeta.UninstallActionPath
```

<a id="sym-1497636"></a>

## FBuildPatchAppManifest::GetUninstallActionArgs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1369 · function

```
const FString & FBuildPatchAppManifest::GetUninstallActionArgs() const
```

Границы Ctags · строки 1369–1372

```
1371 Возвращает ManifestMeta.UninstallActionArgs
```

<a id="sym-1497637"></a>

## FBuildPatchAppManifest::GetBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1374 · function

```
const FString & FBuildPatchAppManifest::GetBuildId() const
```

Границы Ctags · строки 1374–1377

```
1376 Возвращает ManifestMeta.BuildId
```

<a id="sym-1497638"></a>

## FBuildPatchAppManifest::Duplicate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1379 · function

```
IBuildManifestRef FBuildPatchAppManifest::Duplicate() const
```

AST · строки 1379–1382

```
1381 Возвращает MakeShareable(new FBuildPatchAppManifest(*this))
```

<a id="sym-1497639"></a>

## FBuildPatchAppManifest::CopyCustomFields

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1384 · function

```
void FBuildPatchAppManifest::CopyCustomFields(const IBuildManifestRef & InOther,bool bClobber)
```

AST · строки 1384–1396

```
1387 Объявляет — FBuildPatchAppManifestRef Other = StaticCastSharedRef< FBuildPatchAppManifest >(InOther);
1389 Перебор — for (const TPair<FString, FString>& CustomField : Other->CustomFields.Fields)
1391   Если (bClobber || !CustomFields.Fields.Contains(CustomField.Key))
1393     Вызывает CustomFields.Fields.Add(CustomField.Key, CustomField.Value)
```

<a id="sym-1497640"></a>

## FBuildPatchAppManifest::GetCustomFieldNames

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1398 · function

```
TArray<FString> FBuildPatchAppManifest::GetCustomFieldNames() const
```

AST · строки 1398–1403

```
1400 Объявляет — TArray<FString> CustomFieldNames;
1401 Вызывает CustomFields.Fields.GenerateKeyArray(CustomFieldNames)
1402 Возвращает CustomFieldNames
```

<a id="sym-1497641"></a>

## FBuildPatchAppManifest::GetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1405 · function

```
const IManifestFieldPtr FBuildPatchAppManifest::GetCustomField(const FString & FieldName) const
```

AST · строки 1405–1413

```
1407 Объявляет — IManifestFieldPtr Return;
1408 Если (CustomFields.Fields.Contains(FieldName))
1410   Записывает в Return значение MakeShareable(new FBuildPatchCustomField(CustomFields.Fields[FieldName]))
1412 Возвращает Return
```

<a id="sym-1497642"></a>

## FBuildPatchAppManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1415 · function

```
const IManifestFieldPtr FBuildPatchAppManifest::SetCustomField(const FString & FieldName,const FString & Value)
```

AST · строки 1415–1419

```
1417 Вызывает CustomFields.Fields.Add(FieldName, Value)
1418 Возвращает GetCustomField(FieldName)
```

<a id="sym-1497643"></a>

## FBuildPatchAppManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1421 · function

```
const IManifestFieldPtr FBuildPatchAppManifest::SetCustomField(const FString & FieldName,const double & Value)
```

AST · строки 1421–1424

```
1423 Возвращает SetCustomField(FieldName, ToStringBlob(Value))
```

<a id="sym-1497644"></a>

## FBuildPatchAppManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1426 · function

```
const IManifestFieldPtr FBuildPatchAppManifest::SetCustomField(const FString & FieldName,const int64 & Value)
```

AST · строки 1426–1429

```
1428 Возвращает SetCustomField(FieldName, ToStringBlob(Value))
```

<a id="sym-1497645"></a>

## FBuildPatchAppManifest::RemoveCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1431 · function

```
void FBuildPatchAppManifest::RemoveCustomField(const FString & FieldName)
```

Передаёт управление CustomFields.Fields.Remove с аргументами FieldName. Сам вызов записан как отдельная инструкция.

AST · строки 1431–1434

```
1433 Вызывает CustomFields.Fields.Remove(FieldName)
```

<a id="sym-1497646"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1437 · function

```
int32 FBuildPatchAppManifest::EnumerateProducibleChunks(const TSet<FString> & TagSet,const TSet<FGuid> & ChunksRequired,TSet<FGuid> & ChunksAvailable) const
```

AST · строки 1437–1442

```
1439 Объявляет — TSet<FString> AvailableFiles;
1440 Вызывает GetTaggedFileList(TagSet, AvailableFiles)
1441 Возвращает EnumerateProducibleChunks_Internal([&](const FString& Filename) { return AvailableFiles.Contains(Filename); }, ChunksRequired, ChunksAvailable)
```

<a id="sym-1497647"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks::__anonbe21c5910a02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1441 · function

```
FBuildPatchAppManifest::EnumerateProducibleChunks::__anonbe21c5910a02(const FString& Filename)
```

Лямбда AST · строки 1441–1441

```
1441 Захват лямбды — [&]
1441 Возвращает AvailableFiles.Contains(Filename)
```

<a id="sym-1497648"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1444 · function

```
int32 FBuildPatchAppManifest::EnumerateProducibleChunks(const TSet<const FFileManifest * > & TaggedFiles,const TSet<FGuid> & ChunksRequired,TSet<FGuid> & ChunksAvailable) const
```

AST · строки 1444–1449

```
1446 Объявляет — TSet<FString> AvailableFiles;
1447 Вызывает Algo::Transform(TaggedFiles, AvailableFiles, [](const FFileManifest* File) { return File->Filename; })
1448 Возвращает EnumerateProducibleChunks_Internal([&](const FString& Filename) { return AvailableFiles.Contains(Filename); }, ChunksRequired, ChunksAvailable)
```

<a id="sym-1497649"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks::__anonbe21c5910b02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1447 · function

```
FBuildPatchAppManifest::EnumerateProducibleChunks::__anonbe21c5910b02(const FFileManifest* File)
```

Лямбда AST · строки 1447–1447

```
1447 Захват лямбды — []
1447 Возвращает File->Filename
```

<a id="sym-1497650"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks::__anonbe21c5910c02

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1448 · function

```
FBuildPatchAppManifest::EnumerateProducibleChunks::__anonbe21c5910c02(const FString& Filename)
```

Лямбда AST · строки 1448–1448

```
1448 Захват лямбды — [&]
1448 Возвращает AvailableFiles.Contains(Filename)
```

<a id="sym-1497651"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks_Internal

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1451 · function

```
int32 FBuildPatchAppManifest::EnumerateProducibleChunks_Internal(const TFunction<bool (const FString &)> & FileAccessChecker,const TSet<FGuid> & ChunksRequired,TSet<FGuid> & ChunksAvailable) const
```

AST · строки 1451–1486

```
1453 Объявляет — int32 Count = 0;
1454 Объявляет — TMap<FGuid, FBlockStructure> ChunkBlockStructures;
1455 Вызывает ChunkBlockStructures.Reserve(ChunksRequired.Num())
1457 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
1459   Объявляет — const bool bHasFile = FileAccessChecker(FileManifest.Filename);
1460   Если (bHasFile)
1462     Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
1464       Если (ChunksRequired.Contains(ChunkPart.Guid))
1466         Объявляет — FBlockStructure& FoundChunkParts = ChunkBlockStructures.FindOrAdd(ChunkPart.Guid);
1467         Вызывает FoundChunkParts.Add(ChunkPart.Offset, ChunkPart.Size, ESearchDir::FromEnd)
1472 Перебор — for (const TPair<FGuid, FBlockStructure>& ChunkBlockStructurePair : ChunkBlockStructures)
1474   Объявляет — const FGuid& ChunkBlockId = ChunkBlockStructurePair.Key;
1475   Объявляет — const FBlockStructure& ChunkBlocks = ChunkBlockStructurePair.Value;
1476   Объявляет — const FChunkInfo* ChunkInfoPtr = ChunkInfoLookup[ChunkBlockId];
1479   Если (ChunkBlocks.GetHead() == ChunkBlocks.GetTail() && ChunkBlocks.GetHead() && ChunkBlocks.GetHead()->GetSize() == ChunkInfoPtr->DataSizeUncompressed)
1481     Вызывает ChunksAvailable.Add(ChunkBlockId)
1482     Операция — ++Count
1485 Возвращает Count
```

<a id="sym-1497652"></a>

## FBuildPatchAppManifest::HasFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1489 · function

```
bool FBuildPatchAppManifest::HasFileAttributes() const
```

AST · строки 1489–1499

```
1491 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
1493   Если (FileManifest.FileMetaFlags != EFileMetaFlags::None)
1495     Возвращает true
1498 Возвращает false
```

<a id="sym-1497653"></a>

## FBuildPatchAppManifest::SerialiseSensitiveFields

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1501 · function

```
bool FBuildPatchAppManifest::SerialiseSensitiveFields(FArchive & Ar)
```

AST · строки 1501–1526

```
1505 Операция — static_assert((int32)EFeatureLevel::Latest == 24, "Please check the below code is still of for new feature level, and update this assert.");
1508 Операция — Ar << ManifestMeta.LaunchExe
1509 Операция — Ar << ManifestMeta.LaunchCommand
1510 Операция — Ar << ManifestMeta.PrereqIds
1511 Операция — Ar << ManifestMeta.PrereqName
1512 Операция — Ar << ManifestMeta.PrereqPath
1513 Операция — Ar << ManifestMeta.PrereqArgs
1514 Операция — Ar << ManifestMeta.UninstallActionPath
1515 Операция — Ar << ManifestMeta.UninstallActionArgs
1519 Перебор — for (FFileManifest& FileManifest : FileManifestList.FileList)
1521   Операция — Ar << FileManifest.Filename
1522   Операция — Ar << FileManifest.SymlinkTarget
1525 Возвращает !Ar.IsError()
```

<a id="sym-1497654"></a>

## FBuildPatchAppManifest::ObfuscateSensitiveFields

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1528 · function

```
void FBuildPatchAppManifest::ObfuscateSensitiveFields()
```

AST · строки 1528–1547

```
1532 Операция — static_assert((int32)EFeatureLevel::Latest == 24, "Please check the below code is still of for new feature level, and update this assert.");
1534 Записывает в ManifestMeta.LaunchExe значение ManifestDataHelpers::ObfuscateString(ManifestMeta.LaunchExe)
1535 Записывает в ManifestMeta.LaunchCommand значение ManifestDataHelpers::ObfuscateString(ManifestMeta.LaunchCommand)
1536 Записывает в ManifestMeta.PrereqIds значение ManifestDataHelpers::ObfuscateStrings(ManifestMeta.PrereqIds)
1537 Записывает в ManifestMeta.PrereqName значение ManifestDataHelpers::ObfuscateString(ManifestMeta.PrereqName)
1538 Записывает в ManifestMeta.PrereqPath значение ManifestDataHelpers::ObfuscateString(ManifestMeta.PrereqPath)
1539 Записывает в ManifestMeta.PrereqArgs значение ManifestDataHelpers::ObfuscateString(ManifestMeta.PrereqArgs)
1540 Записывает в ManifestMeta.UninstallActionPath значение ManifestDataHelpers::ObfuscateString(ManifestMeta.UninstallActionPath)
1541 Записывает в ManifestMeta.UninstallActionArgs значение ManifestDataHelpers::ObfuscateString(ManifestMeta.UninstallActionArgs)
1542 Перебор — for (FFileManifest& FileManifest : FileManifestList.FileList)
1544   Записывает в FileManifest.Filename значение ManifestDataHelpers::ObfuscateString(FileManifest.Filename)
1545   Записывает в FileManifest.SymlinkTarget значение ManifestDataHelpers::ObfuscateString(FileManifest.SymlinkTarget)
```

<a id="sym-1497655"></a>

## FBuildPatchAppManifest::EncryptData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1549 · function

```
bool FBuildPatchAppManifest::EncryptData(const FGuid & InEncryptionSecretId,const TArray<uint8> & InEncryptionSecretKey)
```

AST · строки 1549–1604

```
1551 Объявляет — using namespace BuildPatchServices;
1552 Вызывает checkf(!bIsManifestEncrypted, TEXT("Cannot encrypt already encrypted manifest file."))
1553 Вызывает checkf(GetFeatureLevel() >= EFeatureLevel::ManifestEncryptionSupport, TEXT("Cannot encrypt a manifest unless the support is new enough"))
1555 Объявляет — TArray<uint8> DataToEncrypt;
1556 Объявляет — FMemoryWriter RawAr(DataToEncrypt);
1557 Если (SerialiseSensitiveFields(RawAr))
1560   Объявляет — FCipherHeader CipherHeader;
1561   Записывает в CipherHeader.DataSizeUncompressed значение DataToEncrypt.Num()
1562   Записывает в CipherHeader.DataStoredAs значение ManifestDataHelpers::CompressManifestMemory(DataToEncrypt)
1563   Записывает в CipherHeader.DataSizeCompressed значение DataToEncrypt.Num()
1566   Объявляет — TUniquePtr<ICrypto> Crypto{ FCryptoFactory::Create() };
1567   Объявляет — TArray<uint8> AuthTag;
1568   Вызывает CipherHeader.InitializationVector.SetNumUninitialized(AES256_GCM_InitializationVectorSizeInBytes)
1569   Вызывает Crypto->CreateRandomBytes(CipherHeader.InitializationVector)
1570   Объявляет — bool bEncryptResult = false;
1571   Объявляет — TArray<uint8> Ciphertext = Crypto->Encrypt_AES_256_GCM(DataToEncrypt, InEncryptionSecretKey, CipherHeader.InitializationVector, AuthTag, bEncryptResult);
1572   Вызывает EnumAddFlags(CipherHeader.DataStoredAs, EManifestStorageFlags::Encrypted)
1575   Вызывает EncryptedData.Data.Reset()
1576   Объявляет — FMemoryWriter FinalAr(EncryptedData.Data);
1577   Операция — FinalAr << CipherHeader
1578   Операция — FinalAr << Ciphertext
1580   Если (bEncryptResult && !FinalAr.IsError())
1582     Вызывает ObfuscateSensitiveFields()
1583     Записывает в bIsManifestEncrypted значение true
1584     Вызывает FMemory::Memcpy(EncryptionAuthTag.AuthTag, AuthTag.GetData(), BuildPatchServices::AES256_GCM_AuthTagSizeInBytes)
1585     Записывает в EncryptionSecretId значение InEncryptionSecretId
1587   Иначе
1589     Вызывает UE_LOGF(LogBuildPatchManifest, Error, "FBuildPatchAppManifest::EncryptData: encryption cipher failed. %ls", *InEncryptionSecretId.ToString())
1590     Записывает в bIsManifestEncrypted значение false
1591     Записывает в EncryptedData значение FEncryptedData()
1592     Вызывает EncryptionAuthTag.Reset()
1593     Вызывает EncryptionSecretId.Invalidate()
1597   Вызывает InitLookups()
1599 Иначе
1601   Вызывает UE_LOGF(LogBuildPatchManifest, Error, "FBuildPatchAppManifest::EncryptData: SerialiseSensitiveFields failed. %ls", *InEncryptionSecretId.ToString())
1603 Возвращает bIsManifestEncrypted
```

<a id="sym-1497656"></a>

## FBuildPatchAppManifest::DecryptData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1606 · function

```
bool FBuildPatchAppManifest::DecryptData(const TMap<FGuid,TArray<uint8>> & AvailableEncryptionSecrets)
```

AST · строки 1606–1661

```
1608 Если (EncryptionSecretId.IsValid() && bIsManifestEncrypted)
1610   Объявляет — const TArray<uint8>* EncryptionSecretKey = AvailableEncryptionSecrets.Find(EncryptionSecretId);
1611   Если (EncryptionSecretKey != nullptr)
1613     Объявляет — FCipherHeader CipherHeader;
1614     Объявляет — TArray<uint8> Ciphertext;
1616     Объявляет — FMemoryReader EncryptedReader(EncryptedData.Data);
1617     Операция — EncryptedReader << CipherHeader
1618     Операция — EncryptedReader << Ciphertext
1621     Объявляет — TUniquePtr<ICrypto> Crypto{ FCryptoFactory::Create() };
1622     Объявляет — bool bDecryptResult = false;
1623     Объявляет — TArray<uint8> DecryptedData = Crypto->Decrypt_AES_256_GCM(Ciphertext, *EncryptionSecretKey, CipherHeader.InitializationVector, EncryptionAuthTag.AuthTag, bDecryptResult);
1624     Если (bDecryptResult)
1627       Если (EnumHasAllFlags(CipherHeader.DataStoredAs, EManifestStorageFlags::Compressed))
1629         Вызывает ManifestDataHelpers::UncompressManifestMemory(DecryptedData, CipherHeader.DataSizeUncompressed)
1632       Объявляет — FMemoryReader RawAr(DecryptedData);
1633       Если (SerialiseSensitiveFields(RawAr))
1636         Записывает в bIsManifestEncrypted значение false
1637         Записывает в EncryptedData значение FEncryptedData()
1638         Вызывает EncryptionAuthTag.Reset()
1641         Вызывает InitLookups()
1643         Возвращает true
1645       Иначе
1647         Вызывает UE_LOGF(LogBuildPatchManifest, Error, "FBuildPatchAppManifest::DecryptData: SerialiseSensitiveFields failed. %ls", *EncryptionSecretId.ToString())
1650     Иначе
1652       Вызывает UE_LOGF(LogBuildPatchManifest, Error, "FBuildPatchAppManifest::DecryptData: decryption cipher failed. %ls", *EncryptionSecretId.ToString())
1655   Иначе
1657     Вызывает UE_LOGF(LogBuildPatchManifest, Error, "FBuildPatchAppManifest::DecryptData: encryption key missing. %ls", *EncryptionSecretId.ToString())
1660 Возвращает false
```

<a id="sym-1497657"></a>

## FBuildPatchAppManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1663 · function

```
void FBuildPatchAppManifest::GetRemovableFiles(const IBuildManifestRef & InOldManifest,TArray<FString> & RemovableFiles) const
```

AST · строки 1663–1668

```
1666 Объявляет — const FBuildPatchAppManifestRef OldManifest = StaticCastSharedRef<FBuildPatchAppManifest>(InOldManifest);
1667 Вызывает GetRemovableFiles(OldManifest.Get(), RemovableFiles)
```

<a id="sym-1497658"></a>

## FBuildPatchAppManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1670 · function

```
void FBuildPatchAppManifest::GetRemovableFiles(const FBuildPatchAppManifest & OldManifest,TArray<FString> & RemovableFiles) const
```

AST · строки 1670–1681

```
1674 Перебор — for (const FFileManifest& OldFile : OldManifest.FileManifestList.FileList)
1676   Если (!FileManifestLookup.Contains(OldFile.Filename))
1678     Вызывает RemovableFiles.Add(OldFile.Filename)
```

<a id="sym-1497659"></a>

## FBuildPatchAppManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1683 · function

```
void FBuildPatchAppManifest::GetRemovableFiles(const TCHAR * InInstallPath,TArray<FString> & RemovableFiles) const
```

AST · строки 1683–1711

```
1687 Объявляет — FString InstallPath = InInstallPath;
1688 Вызывает FPaths::NormalizeDirectoryName(InstallPath)
1689 Обновляет InstallPath операцией += с TEXT("/")
1690 Вызывает FPaths::CollapseRelativeDirectories(InstallPath)
1692 Объявляет — TArray<FString> AllFiles;
1693 Вызывает IFileManager::Get().FindFilesRecursive(AllFiles, *InstallPath, TEXT("*"), true, false)
1695 Ветка препроцессора — #if PLATFORM_MAC
1697   Если (InstallPath.EndsWith(".app/"))
1699     Записывает в InstallPath значение FPaths::GetPath(InstallPath.LeftChop(1)) + "/"
1703 Цикл — for (int32 FileIndex = 0; FileIndex < AllFiles.Num(); ++FileIndex)
1705   Объявляет — const FString& Filename = AllFiles[FileIndex].RightChop(InstallPath.Len());
1706   Если (!FileManifestLookup.Contains(Filename))
1708     Вызывает RemovableFiles.Add(AllFiles[FileIndex])
```

<a id="sym-1497660"></a>

## FBuildPatchAppManifest::NeedsResaving

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1713 · function

```
bool FBuildPatchAppManifest::NeedsResaving() const
```

AST · строки 1713–1717

```
1716 Возвращает bNeedsResaving
```

<a id="sym-1497661"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1719 · function

```
void FBuildPatchAppManifest::GetOutdatedFiles(const IBuildManifestRef & InOldManifest,TSet<FString> & OutdatedFiles) const
```

AST · строки 1719–1722

```
1721 Вызывает GetOutdatedFiles(FBuildPatchAppManifestPtr(StaticCastSharedRef<FBuildPatchAppManifest>(InOldManifest)), TEXT(""), OutdatedFiles)
```

<a id="sym-1497662"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1724 · function

```
void FBuildPatchAppManifest::GetOutdatedFiles(const FBuildPatchAppManifestPtr & OldManifest,const FString & InstallDirectory,TSet<FString> & OutDatedFiles) const
```

AST · строки 1724–1727

```
1726 Вызывает GetOutdatedFiles(OldManifest.Get(), InstallDirectory, OutDatedFiles)
```

<a id="sym-1497663"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1729 · function

```
void FBuildPatchAppManifest::GetOutdatedFiles(const FBuildPatchAppManifest * OldManifest,const FString & InstallDirectory,TSet<FString> & OutDatedFiles) const
```

AST · строки 1729–1734

```
1731 Объявляет — TSet<FString> FilesToCheck;
1732 Вызывает GetFileList(FilesToCheck)
1733 Вызывает GetOutdatedFiles(OldManifest, InstallDirectory, FilesToCheck, OutDatedFiles)
```

<a id="sym-1497664"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1736 · function

```
void FBuildPatchAppManifest::GetOutdatedFiles(const FBuildPatchAppManifest * OldManifest,const FString & InstallDirectory,const TSet<FString> & FilesToCheck,TSet<FString> & OutDatedFiles) const
```

AST · строки 1736–1774

```
1738 Объявляет — const bool bCheckExistingFile = InstallDirectory.IsEmpty() == false;
1739 Если (nullptr == OldManifest)
1742   Объявляет — TSet<FString> AllFiles;
1743   Вызывает GetFileList(AllFiles)
1744   Вызывает OutDatedFiles.Append(AllFiles.Intersect(FilesToCheck))
1746 Иначе
1750   Объявляет — TMap<FString, int64> OutdatedFileSizes = bCheckExistingFile ? ParallelGetFileSizes(FilesToCheck, InstallDirectory) : TMap<FString, int64>{};
1751   Перебор — for (const FString& FileToCheck : FilesToCheck)
1753     Объявляет — const FFileManifest* NewFile = GetFileManifest(FileToCheck);
1754     Если (NewFile != nullptr)
1757       Если (IsFileOutdated(*OldManifest, NewFile->Filename))
1759         Вызывает OutDatedFiles.Add(NewFile->Filename)
1762       Иначе
1762         Если (bCheckExistingFile)
1764           Объявляет — const int64* PrecalculatedSize = OutdatedFileSizes.Find(NewFile->Filename);
1765           Объявляет — const int64 ExistingFileSize = PrecalculatedSize ? *PrecalculatedSize : IFileManager::Get().FileSize(*(InstallDirectory / NewFile->Filename));
1766           Если ((ExistingFileSize < 0) || (ExistingFileSize != NewFile->FileSize))
1768             Вызывает OutDatedFiles.Add(NewFile->Filename)
```

<a id="sym-1497665"></a>

## FBuildPatchAppManifest::GetMissedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1776 · function

```
void FBuildPatchAppManifest::GetMissedFiles(const FString & InstallDirectory,const TSet<FString> & FilesToCheck,TSet<FString> & OutMissedFiles) const
```

AST · строки 1776–1795

```
1778 Вызывает ensure(!InstallDirectory.IsEmpty())
1779 Если (InstallDirectory.IsEmpty())
1781   Завершает вызов без значения
1783 Объявляет — TSet<FString> Filenames;
1784 Вызывает GetFileList(Filenames)
1786 Объявляет — const TMap<FString, int64> OutdatedFileSizes = ParallelGetFileSizes(FilesToCheck.Intersect(Filenames), InstallDirectory);
1788 Перебор — for (const TPair<FString, int64>& Item : OutdatedFileSizes)
1790   Если (Item.Value < 0LL)
1792     Вызывает OutMissedFiles.Add(Item.Key)
```

<a id="sym-1497666"></a>

## FBuildPatchAppManifest::IsFileOutdated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1797 · function

```
bool FBuildPatchAppManifest::IsFileOutdated(const FBuildPatchAppManifestRef & OldManifest,const FString & Filename) const
```

AST · строки 1797–1800

```
1799 Возвращает IsFileOutdated(OldManifest.Get(), Filename)
```

<a id="sym-1497667"></a>

## FBuildPatchAppManifest::IsFileOutdated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1802 · function

```
bool FBuildPatchAppManifest::IsFileOutdated(const FBuildPatchAppManifest & OldManifest,const FString & Filename) const
```

AST · строки 1802–1823

```
1805 Если (&OldManifest == this)
1807   Возвращает false
1810 Объявляет — const FFileManifest* OldFile = OldManifest.GetFileManifest(Filename);
1811 Объявляет — const FFileManifest* NewFile = GetFileManifest(Filename);
1813 Если (!OldFile || !NewFile)
1815   Возвращает true
1818 Если (OldFile->SHA1Hash != NewFile->SHA1Hash)
1820   Возвращает true
1822 Возвращает false
```

<a id="sym-1497668"></a>

## FBuildPatchAppManifest::GetNumberOfChunkReferences

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.cpp, строка 1825 · function

```
uint32 FBuildPatchAppManifest::GetNumberOfChunkReferences(const FGuid & ChunkGuid) const
```

AST · строки 1825–1840

```
1827 Объявляет — uint32 RefCount = 0;
1829 Перебор — for (const FFileManifest& FileManifest : FileManifestList.FileList)
1831   Перебор — for (const FChunkPart& ChunkPart : FileManifest.ChunkParts)
1833     Если (ChunkPart.Guid == ChunkGuid)
1835       Операция — ++RefCount
1839 Возвращает RefCount
```

<a id="sym-1497669"></a>

## FBuildPatchCustomField::FBuildPatchCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 30 · prototype

```
FBuildPatchCustomField::FBuildPatchCustomField(const FString & Value)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497547)

Комментарий исходника

```
Constructor taking the custom value
```

<a id="sym-1497670"></a>

## FBuildPatchCustomField::AsString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 33 · prototype

```
FString FBuildPatchCustomField::AsString() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497548)

Комментарий исходника

```
START IBuildManifest Interface
```

<a id="sym-1497671"></a>

## FBuildPatchCustomField::AsDouble

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 34 · prototype

```
double FBuildPatchCustomField::AsDouble() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497549)

<a id="sym-1497672"></a>

## FBuildPatchCustomField::AsInteger

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 35 · prototype

```
int64 FBuildPatchCustomField::AsInteger() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497550)

<a id="sym-1497673"></a>

## FBuildPatchCustomField::FBuildPatchCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 42 · function

```
FBuildPatchCustomField::FBuildPatchCustomField()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1497674"></a>

## FBuildPatchAppManifest::FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 83 · prototype

```
FBuildPatchAppManifest::FBuildPatchAppManifest()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497552)

Комментарий исходника

```
Default constructor
```

<a id="sym-1497675"></a>

## FBuildPatchAppManifest::FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 88 · prototype

```
FBuildPatchAppManifest::FBuildPatchAppManifest(const uint32 & InAppID,const FString & AppName)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497553)

Комментарий исходника

```
Basic details constructor
```

<a id="sym-1497676"></a>

## FBuildPatchAppManifest::FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 93 · prototype

```
FBuildPatchAppManifest::FBuildPatchAppManifest(const FBuildPatchAppManifest & Other)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497554)

Комментарий исходника

```
Copy constructor
```

<a id="sym-1497677"></a>

## FBuildPatchAppManifest::~FBuildPatchAppManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 98 · prototype

```
FBuildPatchAppManifest::~FBuildPatchAppManifest()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497555)

Комментарий исходника

```
Default destructor
```

<a id="sym-1497678"></a>

## FBuildPatchAppManifest::GetFeatureLevel

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 101 · prototype

```
BuildPatchServices::EFeatureLevel FBuildPatchAppManifest::GetFeatureLevel() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497619)

Комментарий исходника

```
START IBuildManifest Interface
```

<a id="sym-1497679"></a>

## FBuildPatchAppManifest::GetAppID

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 102 · prototype

```
uint32 FBuildPatchAppManifest::GetAppID() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497620)

<a id="sym-1497680"></a>

## FBuildPatchAppManifest::GetAppName

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 103 · prototype

```
const FString & FBuildPatchAppManifest::GetAppName() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497621)

<a id="sym-1497681"></a>

## FBuildPatchAppManifest::GetVersionString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 104 · prototype

```
const FString & FBuildPatchAppManifest::GetVersionString() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497622)

<a id="sym-1497682"></a>

## FBuildPatchAppManifest::GetUniqueBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 105 · prototype

```
const FString & FBuildPatchAppManifest::GetUniqueBuildId() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497623)

<a id="sym-1497683"></a>

## FBuildPatchAppManifest::GetEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 106 · prototype

```
const FGuid & FBuildPatchAppManifest::GetEncryptionSecretId(bool * bOutIsManifestEncrypted=nullptr) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497624)

<a id="sym-1497684"></a>

## FBuildPatchAppManifest::IsManifestEncrypted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 107 · prototype

```
bool FBuildPatchAppManifest::IsManifestEncrypted() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497625)

<a id="sym-1497685"></a>

## FBuildPatchAppManifest::IsOriginallyFullyEncrypted

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 108 · prototype

```
bool FBuildPatchAppManifest::IsOriginallyFullyEncrypted() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497626)

<a id="sym-1497686"></a>

## FBuildPatchAppManifest::GetNecessaryEncryptionSecretIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 109 · prototype

```
TSet<FGuid> FBuildPatchAppManifest::GetNecessaryEncryptionSecretIds() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497628)

<a id="sym-1497687"></a>

## FBuildPatchAppManifest::GetLaunchExe

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 110 · prototype

```
const FString & FBuildPatchAppManifest::GetLaunchExe() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497629)

<a id="sym-1497688"></a>

## FBuildPatchAppManifest::GetLaunchCommand

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 111 · prototype

```
const FString & FBuildPatchAppManifest::GetLaunchCommand() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497630)

<a id="sym-1497689"></a>

## FBuildPatchAppManifest::GetPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 112 · prototype

```
const TSet<FString> & FBuildPatchAppManifest::GetPrereqIds() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497631)

<a id="sym-1497690"></a>

## FBuildPatchAppManifest::GetPrereqName

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 113 · prototype

```
const FString & FBuildPatchAppManifest::GetPrereqName() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497632)

<a id="sym-1497691"></a>

## FBuildPatchAppManifest::GetPrereqPath

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 114 · prototype

```
const FString & FBuildPatchAppManifest::GetPrereqPath() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497633)

<a id="sym-1497692"></a>

## FBuildPatchAppManifest::GetPrereqArgs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 115 · prototype

```
const FString & FBuildPatchAppManifest::GetPrereqArgs() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497634)

<a id="sym-1497693"></a>

## FBuildPatchAppManifest::GetUninstallActionPath

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 116 · prototype

```
const FString & FBuildPatchAppManifest::GetUninstallActionPath() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497635)

<a id="sym-1497694"></a>

## FBuildPatchAppManifest::GetUninstallActionArgs

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 117 · prototype

```
const FString & FBuildPatchAppManifest::GetUninstallActionArgs() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497636)

<a id="sym-1497695"></a>

## FBuildPatchAppManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 118 · prototype

```
int64 FBuildPatchAppManifest::GetDownloadSize() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497564)

<a id="sym-1497696"></a>

## FBuildPatchAppManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 119 · prototype

```
int64 FBuildPatchAppManifest::GetDownloadSize(const TSet<FString> & Tags) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497565)

<a id="sym-1497697"></a>

## FBuildPatchAppManifest::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 120 · prototype

```
int64 FBuildPatchAppManifest::GetDownloadSize(const TSet<const BuildPatchServices::FFileManifest * > & TaggedFiles) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1497698"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 121 · prototype

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<FString> & Tags,const IBuildManifestRef & PreviousVersion) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497567)

<a id="sym-1497699"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 122 · prototype

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<FString> & Tags,const IBuildManifestRef & PreviousVersion,const TSet<FString> & PreviousTags) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497568)

<a id="sym-1497700"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 123 · prototype

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<const BuildPatchServices::FFileManifest * > & InTaggedManifests,const IBuildManifestRef & InPreviousVersion,const TSet<FString> & InFilesInstalled,const TSet<FGuid> & InChunksInstalled) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1497701"></a>

## FBuildPatchAppManifest::GetDeltaDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 124 · prototype

```
int64 FBuildPatchAppManifest::GetDeltaDownloadSize(const TSet<FString> & AllTaggedFiles,const IBuildManifestRef & InPreviousVersion,const TSet<FString> & InFilesInstalled,const TSet<FGuid> & InChunksInstalled) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497571)

<a id="sym-1497702"></a>

## FBuildPatchAppManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 125 · prototype

```
int64 FBuildPatchAppManifest::GetBuildSize() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497572)

<a id="sym-1497703"></a>

## FBuildPatchAppManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 126 · prototype

```
int64 FBuildPatchAppManifest::GetBuildSize(const TSet<FString> & Tags) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497573)

<a id="sym-1497704"></a>

## FBuildPatchAppManifest::GetBuildSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 127 · prototype

```
int64 FBuildPatchAppManifest::GetBuildSize(const TSet<const BuildPatchServices::FFileManifest * > & TaggedFiles) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1497705"></a>

## FBuildPatchAppManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 128 · prototype

```
TArray<FString> FBuildPatchAppManifest::GetBuildFileList() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497576)

<a id="sym-1497706"></a>

## FBuildPatchAppManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 129 · prototype

```
TArray<FStringView> FBuildPatchAppManifest::GetBuildFileListView() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497577)

<a id="sym-1497707"></a>

## FBuildPatchAppManifest::GetBuildFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 130 · prototype

```
TArray<FString> FBuildPatchAppManifest::GetBuildFileList(const TSet<FString> & Tags) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497578)

<a id="sym-1497708"></a>

## FBuildPatchAppManifest::GetBuildFileListView

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 131 · prototype

```
TArray<FStringView> FBuildPatchAppManifest::GetBuildFileListView(const TSet<FString> & Tags) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497579)

<a id="sym-1497709"></a>

## FBuildPatchAppManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 132 · prototype

```
int64 FBuildPatchAppManifest::GetFileSize(FStringView Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497584)

<a id="sym-1497710"></a>

## FBuildPatchAppManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 133 · prototype

```
int64 FBuildPatchAppManifest::GetFileSize(const TArray<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497580)

<a id="sym-1497711"></a>

## FBuildPatchAppManifest::GetFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 134 · prototype

```
int64 FBuildPatchAppManifest::GetFileSize(const TSet<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497582)

<a id="sym-1497712"></a>

## FBuildPatchAppManifest::GetFileMetaFlags

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 135 · prototype

```
EFileMetaFlags FBuildPatchAppManifest::GetFileMetaFlags(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497585)

<a id="sym-1497713"></a>

## FBuildPatchAppManifest::GetFileMD5Hash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 136 · prototype

```
const FMD5Hash * FBuildPatchAppManifest::GetFileMD5Hash(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497586)

<a id="sym-1497714"></a>

## FBuildPatchAppManifest::GetFileSHA1Hash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 137 · prototype

```
const FSHAHash * FBuildPatchAppManifest::GetFileSHA1Hash(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497587)

<a id="sym-1497715"></a>

## FBuildPatchAppManifest::GetFileSHA256Hash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 138 · prototype

```
const FSHA256Signature * FBuildPatchAppManifest::GetFileSHA256Hash(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497588)

<a id="sym-1497716"></a>

## FBuildPatchAppManifest::GetFileMIMEType

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 139 · prototype

```
const FString * FBuildPatchAppManifest::GetFileMIMEType(const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497589)

<a id="sym-1497717"></a>

## FBuildPatchAppManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 140 · prototype

```
TSet<FString> FBuildPatchAppManifest::GetFileTagList() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497599)

<a id="sym-1497718"></a>

## FBuildPatchAppManifest::GetFileTagList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 141 · prototype

```
void FBuildPatchAppManifest::GetFileTagList(TSet<FString> & Tags) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497600)

<a id="sym-1497719"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 142 · prototype

```
void FBuildPatchAppManifest::GetOutdatedFiles(const IBuildManifestRef & OldManifest,TSet<FString> & OutdatedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497661)

<a id="sym-1497720"></a>

## FBuildPatchAppManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 143 · prototype

```
void FBuildPatchAppManifest::GetRemovableFiles(const IBuildManifestRef & OldManifest,TArray<FString> & RemovableFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497657)

<a id="sym-1497721"></a>

## FBuildPatchAppManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 144 · prototype

```
void FBuildPatchAppManifest::GetRemovableFiles(const TCHAR * InstallPath,TArray<FString> & RemovableFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497659)

<a id="sym-1497722"></a>

## FBuildPatchAppManifest::GetChunksRequiredForFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 145 · prototype

```
void FBuildPatchAppManifest::GetChunksRequiredForFiles(const TSet<FString> & Filenames,TSet<FGuid> & RequiredChunks) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497563)

<a id="sym-1497723"></a>

## FBuildPatchAppManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 146 · prototype

```
int64 FBuildPatchAppManifest::GetDataSize(const FGuid & DataGuid) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497590)

<a id="sym-1497724"></a>

## FBuildPatchAppManifest::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 147 · prototype

```
bool FBuildPatchAppManifest::GetChunkShaHash(const FGuid & ChunkGuid,FSHAHash & OutHash) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497613)

<a id="sym-1497725"></a>

## FBuildPatchAppManifest::GetChunkEncryptionSecretId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 148 · prototype

```
bool FBuildPatchAppManifest::GetChunkEncryptionSecretId(const FGuid & ChunkGuid,FGuid & OutEncryptionSecretId) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497614)

<a id="sym-1497726"></a>

## FBuildPatchAppManifest::NeedsResaving

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 149 · prototype

```
bool FBuildPatchAppManifest::NeedsResaving() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497660)

<a id="sym-1497727"></a>

## FBuildPatchAppManifest::CopyCustomFields

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 150 · prototype

```
void FBuildPatchAppManifest::CopyCustomFields(const IBuildManifestRef & Other,bool bClobber)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497639)

<a id="sym-1497728"></a>

## FBuildPatchAppManifest::GetCustomFieldNames

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 151 · prototype

```
TArray<FString> FBuildPatchAppManifest::GetCustomFieldNames() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497640)

<a id="sym-1497729"></a>

## FBuildPatchAppManifest::GetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 152 · prototype

```
const IManifestFieldPtr FBuildPatchAppManifest::GetCustomField(const FString & FieldName) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497641)

<a id="sym-1497730"></a>

## FBuildPatchAppManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 153 · prototype

```
const IManifestFieldPtr FBuildPatchAppManifest::SetCustomField(const FString & FieldName,const FString & Value)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497642)

<a id="sym-1497731"></a>

## FBuildPatchAppManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 154 · prototype

```
const IManifestFieldPtr FBuildPatchAppManifest::SetCustomField(const FString & FieldName,const double & Value)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497643)

<a id="sym-1497732"></a>

## FBuildPatchAppManifest::SetCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 155 · prototype

```
const IManifestFieldPtr FBuildPatchAppManifest::SetCustomField(const FString & FieldName,const int64 & Value)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497644)

<a id="sym-1497733"></a>

## FBuildPatchAppManifest::RemoveCustomField

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 156 · prototype

```
void FBuildPatchAppManifest::RemoveCustomField(const FString & FieldName)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497645)

<a id="sym-1497734"></a>

## FBuildPatchAppManifest::Duplicate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 157 · prototype

```
IBuildManifestRef FBuildPatchAppManifest::Duplicate() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497638)

<a id="sym-1497735"></a>

## FBuildPatchAppManifest::GetBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 163 · prototype

```
const FString & FBuildPatchAppManifest::GetBuildId() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497637)

Комментарий исходника

```
@return The unique build id of this manifest.
```

<a id="sym-1497736"></a>

## FBuildPatchAppManifest::LoadFromFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 170 · prototype

```
bool FBuildPatchAppManifest::LoadFromFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497557)

Комментарий исходника

```
Sets up the internal map from a file
@param Filename		The file to load JSON from
@return		True if successful.
```

<a id="sym-1497737"></a>

## FBuildPatchAppManifest::DeserializeFromData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 177 · prototype

```
bool FBuildPatchAppManifest::DeserializeFromData(const TArray<uint8> & DataInput)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497558)

Комментарий исходника

```
Sets up the object from the passed in data
@param DataInput		The data to deserialize from
@return		True if successful.
```

<a id="sym-1497738"></a>

## FBuildPatchAppManifest::DeserializeFromJSON

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 184 · prototype

```
bool FBuildPatchAppManifest::DeserializeFromJSON(const FString & JSONInput)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497562)

Комментарий исходника

```
Sets up the object from the passed in JSON string
@param JSONInput		The JSON string to deserialize from
@return		True if successful.
```

<a id="sym-1497739"></a>

## FBuildPatchAppManifest::SaveToFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 195 · prototype

```
bool FBuildPatchAppManifest::SaveToFile(const FString & Filename,BuildPatchServices::EFeatureLevel SaveFormat,FSHAHash * OutSHA1Hash=nullptr,FMD5Hash * OutMD5Hash=nullptr)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497556)

Комментарий исходника

```
Saves out the manifest information.
@param Filename      IN   The file to save to.
@param SaveFormat    IN   The feature level that the intended client has support for, which the manifest will need saving as.
                          A manifest file cannot be downgraded, the function will fail if the provided value is less than GetFeatureLevel().
@param OutSHA1Hash   OUT  An output variable which will be populated with the SHA1 hash of the written manifest.
@param OutMD5Hash    OUT  An output variable which will be populated with the MD5 hash of the written manifest.
@return True if successful.
```

<a id="sym-1497740"></a>

## FBuildPatchAppManifest::SerializeToJSON

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 201 · prototype

```
void FBuildPatchAppManifest::SerializeToJSON(FString & JSONOutput)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497561)

Комментарий исходника

```
Creates the object in JSON format
@param JSONOutput		A string to receive the JSON representation
```

<a id="sym-1497741"></a>

## FBuildPatchAppManifest::GetNumberOfChunkReferences

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 208 · prototype

```
uint32 FBuildPatchAppManifest::GetNumberOfChunkReferences(const FGuid & ChunkGuid) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497668)

Комментарий исходника

```
Get the number of times a chunks is referenced in this manifest
@param ChunkGuid		The chunk GUID
@return	The number of references to this chunk
```

<a id="sym-1497742"></a>

## FBuildPatchAppManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 215 · prototype

```
int64 FBuildPatchAppManifest::GetDataSize(const TArray<FGuid> & DataGuids) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497591)

Комментарий исходника

```
Returns the total size of all data files in it's list.
@param DataGuids		The GUID array for the data
@return		Total file size, or 0 if none of this data is in the manifest.
```

<a id="sym-1497743"></a>

## FBuildPatchAppManifest::GetDataSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 216 · prototype

```
int64 FBuildPatchAppManifest::GetDataSize(const TSet<FGuid> & DataGuids) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497593)

<a id="sym-1497744"></a>

## FBuildPatchAppManifest::GetNumFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 222 · prototype

```
uint32 FBuildPatchAppManifest::GetNumFiles() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497595)

Комментарий исходника

```
Returns the number of files in this build.
@return		The number of files.
```

<a id="sym-1497745"></a>

## FBuildPatchAppManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 228 · prototype

```
void FBuildPatchAppManifest::GetFileList(TArray<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497596)

Комментарий исходника

```
Get the list of files described by this manifest
@param Filenames		OUT		Receives the list of files.
```

<a id="sym-1497746"></a>

## FBuildPatchAppManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 229 · prototype

```
void FBuildPatchAppManifest::GetFileList(TArray<FStringView> & Filenames) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497597)

<a id="sym-1497747"></a>

## FBuildPatchAppManifest::GetFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 230 · prototype

```
void FBuildPatchAppManifest::GetFileList(TSet<FString> & Filenames) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497598)

<a id="sym-1497748"></a>

## FBuildPatchAppManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 237 · prototype

```
void FBuildPatchAppManifest::GetTaggedFileList(const TSet<FString> & Tags,TArray<FString> & TaggedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497601)

Комментарий исходника

```
Get the list of files that are tagged with the provided tags
@param Tags					The tags for the required file groups.
@param TaggedFiles	OUT		Receives the tagged files.
```

<a id="sym-1497749"></a>

## FBuildPatchAppManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 238 · prototype

```
void FBuildPatchAppManifest::GetTaggedFileList(const TSet<FString> & Tags,TArray<FStringView> & TaggedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497603)

<a id="sym-1497750"></a>

## FBuildPatchAppManifest::GetTaggedFileList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 239 · prototype

```
void FBuildPatchAppManifest::GetTaggedFileList(const TSet<FString> & Tags,TSet<FString> & TaggedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497604)

<a id="sym-1497751"></a>

## FBuildPatchAppManifest::GetTaggedFileManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 246 · prototype

```
TSet<const BuildPatchServices::FFileManifest * > FBuildPatchAppManifest::GetTaggedFileManifests(const TSet<FString> & Tags) const
```

Комментарий исходника

```
Get the set of manifests that are tagged with the provided tags
@param Tags					The tags for the required file groups.
@return The set of tagged file manifests.
```

<a id="sym-1497752"></a>

## FBuildPatchAppManifest::GetDataList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 252 · prototype

```
void FBuildPatchAppManifest::GetDataList(TArray<FGuid> & DataGuids) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497607)

Комментарий исходника

```
Get the list of Guids for all chunks referenced by this manifest
@param DataGuids		OUT		Receives the array of Guids.
```

<a id="sym-1497753"></a>

## FBuildPatchAppManifest::GetDataList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 253 · prototype

```
void FBuildPatchAppManifest::GetDataList(TSet<FGuid> & DataGuids) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497608)

<a id="sym-1497754"></a>

## FBuildPatchAppManifest::GetFileManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 260 · prototype

```
const BuildPatchServices::FFileManifest * FBuildPatchAppManifest::GetFileManifest(const FString & Filename) const
```

Комментарий исходника

```
Returns the manifest for a particular file in the app, nullptr if non-existing
@param Filename	The filename.
@return	The file manifest, or invalid ptr
```

<a id="sym-1497755"></a>

## FBuildPatchAppManifest::GetFileManifestIterator

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 266 · prototype

```
TArray<BuildPatchServices::FFileManifest>::TConstIterator FBuildPatchAppManifest::GetFileManifestIterator() const
```

Комментарий исходника

```
@return a const iterator for the containing file manifests.
```

<a id="sym-1497756"></a>

## FBuildPatchAppManifest::IsFileDataManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 272 · prototype

```
bool FBuildPatchAppManifest::IsFileDataManifest() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497611)

Комментарий исходника

```
Gets whether this manifest is made up of file data instead of chunk data
@return	True if the build is made from file data. False if the build is constructed from chunk data.
```

<a id="sym-1497757"></a>

## FBuildPatchAppManifest::GetChunkHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 280 · prototype

```
bool FBuildPatchAppManifest::GetChunkHash(const FGuid & ChunkGuid,uint64 & OutHash) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497612)

Комментарий исходника

```
Gets the chunk hash for a given chunk
@param ChunkGuid		IN		The guid of the chunk to get hash for
@param OutHash		OUT		Receives the hash value if found
@return	true if we had the hash for this chunk
```

<a id="sym-1497758"></a>

## FBuildPatchAppManifest::GetChunkInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 287 · prototype

```
const BuildPatchServices::FChunkInfo * FBuildPatchAppManifest::GetChunkInfo(const FGuid & ChunkGuid) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497615)

Комментарий исходника

```
Gets the FChunkInfo for a given chunk.
@param ChunkGuid     The guid of the chunk to get hash for.
@return ptr to the FChunkInfo or nullptr if not found.
```

<a id="sym-1497759"></a>

## FBuildPatchAppManifest::GetFileHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 295 · prototype

```
bool FBuildPatchAppManifest::GetFileHash(const FGuid & FileGuid,FSHAHash & OutHash) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497616)

Комментарий исходника

```
Gets the file hash for given file data
@param FileGuid		IN		The guid of the file data to get hash for
@param OutHash		OUT		Receives the hash value if found
@return	true if we had the hash for this file
```

<a id="sym-1497760"></a>

## FBuildPatchAppManifest::GetFileHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 303 · prototype

```
bool FBuildPatchAppManifest::GetFileHash(const FString & Filename,FSHAHash & OutHash) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497617)

Комментарий исходника

```
Gets the file hash for a given file
@param Filename		IN		The filename in the build
@param OutHash		OUT		Receives the hash value if found
@return	true if we had the hash for this file
```

<a id="sym-1497761"></a>

## FBuildPatchAppManifest::GetFilePartHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 311 · prototype

```
bool FBuildPatchAppManifest::GetFilePartHash(const FGuid & FilePartGuid,uint64 & OutHash) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497618)

Комментарий исходника

```
Gets the file hash for given file data. Valid for non-chunked manifest
@param FileGuid		IN		The guid of the file data to get hash for
@param OutHash		OUT		Receives the hash value if found
@return	true if we had the hash for this file
```

<a id="sym-1497762"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 321 · prototype

```
int32 FBuildPatchAppManifest::EnumerateProducibleChunks(const TSet<FString> & TagSet,const TSet<FGuid> & ChunksRequired,TSet<FGuid> & ChunksAvailable) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497646)

Комментарий исходника

```
Populates an array of chunks that should be producible from a local build, given the tagset that is expected to be installed.
@param TagSet           IN   The tagset identifying files expected to be installed.
@param ChunksRequired   IN   A list of chunks that are needed.
@param ChunksAvailable  OUT  A list to receive the chunks from ChunksRequired that could be constructed locally.
@return the number of chunks added to the ChunksAvailable set.
```

<a id="sym-1497763"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 322 · prototype

```
int32 FBuildPatchAppManifest::EnumerateProducibleChunks(const TSet<const BuildPatchServices::FFileManifest * > & TaggedFiles,const TSet<FGuid> & ChunksRequired,TSet<FGuid> & ChunksAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1497764"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 330 · prototype

```
void FBuildPatchAppManifest::GetOutdatedFiles(const FBuildPatchAppManifestPtr & OldManifest,const FString & InstallDirectory,TSet<FString> & OutDatedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497662)

Комментарий исходника

```
Gets a list of files that have changed or are new in the this manifest, compared to those in the old manifest, or are missing from disk.
@param OldManifest		IN		The Build Manifest that is currently installed. Shared Ptr - Can be invalid.
@param InstallDirectory	IN		The Build installation directory, so that it can be checked for missing files.
@param OutDatedFiles		OUT		The files that changed hash, are new, are wrong size, or missing on disk.
```

<a id="sym-1497765"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 331 · prototype

```
void FBuildPatchAppManifest::GetOutdatedFiles(const FBuildPatchAppManifest * OldManifest,const FString & InstallDirectory,TSet<FString> & OutDatedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497663)

<a id="sym-1497766"></a>

## FBuildPatchAppManifest::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 332 · prototype

```
void FBuildPatchAppManifest::GetOutdatedFiles(const FBuildPatchAppManifest * OldManifest,const FString & InstallDirectory,const TSet<FString> & FilesToCheck,TSet<FString> & OutDatedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497664)

<a id="sym-1497767"></a>

## FBuildPatchAppManifest::GetMissedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 340 · prototype

```
void FBuildPatchAppManifest::GetMissedFiles(const FString & InstallDirectory,const TSet<FString> & FilesToCheck,TSet<FString> & OutMissedFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497665)

Комментарий исходника

```
Gets a list of files mentioned in the manifest that are missing from disk.
@param InstallDirectory [in]  The build installation directory to check for missing files.
@param FilesToCheck     [in]  The list of files to check.
@param OutMissedFiles   [out] The files that are missing from disk.
```

<a id="sym-1497768"></a>

## FBuildPatchAppManifest::IsFileOutdated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 347 · prototype

```
bool FBuildPatchAppManifest::IsFileOutdated(const FBuildPatchAppManifestRef & OldManifest,const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497666)

Комментарий исходника

```
Check a single file to see if it will be effected by patching from a previous version.
@param OldManifest		The Build Manifest that is currently installed. Shared Ref - Implicitly valid.
@param Filename			The Build installation directory, so that it can be checked for missing files.
```

<a id="sym-1497769"></a>

## FBuildPatchAppManifest::IsFileOutdated

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 348 · prototype

```
bool FBuildPatchAppManifest::IsFileOutdated(const FBuildPatchAppManifest & OldManifest,const FString & Filename) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497667)

<a id="sym-1497770"></a>

## FBuildPatchAppManifest::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 355 · prototype

```
void FBuildPatchAppManifest::GetRemovableFiles(const FBuildPatchAppManifest & OldManifest,TArray<FString> & RemovableFiles) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497658)

Комментарий исходника

```
Gets a list of files that were installed with the Old Manifest, but no longer required by this Manifest.
@param OldManifest		IN		The Build Manifest that is currently installed.
@param RemovableFiles	OUT		A list to receive the files that may be removed.
```

<a id="sym-1497771"></a>

## FBuildPatchAppManifest::HasFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 359 · prototype

```
bool FBuildPatchAppManifest::HasFileAttributes() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497652)

Комментарий исходника

```
@return True if any files in this manifest have file attributes to be set
```

<a id="sym-1497772"></a>

## FBuildPatchAppManifest::EncryptData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 361 · prototype

```
bool FBuildPatchAppManifest::EncryptData(const FGuid & InEncryptionSecretId,const TArray<uint8> & InEncryptionSecretKey)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497655)

<a id="sym-1497773"></a>

## FBuildPatchAppManifest::DecryptData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 363 · prototype

```
bool FBuildPatchAppManifest::DecryptData(const TMap<FGuid,TArray<uint8>> & AvailableEncryptionSecrets)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497656)

<a id="sym-1497774"></a>

## FBuildPatchAppManifest::DestroyData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 369 · prototype

```
void FBuildPatchAppManifest::DestroyData()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497559)

Комментарий исходника

```
Destroys any memory we have allocated and clears out ready for generation of a new manifest
```

<a id="sym-1497775"></a>

## FBuildPatchAppManifest::SerialiseSensitiveFields

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 371 · prototype

```
bool FBuildPatchAppManifest::SerialiseSensitiveFields(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497653)

<a id="sym-1497776"></a>

## FBuildPatchAppManifest::ObfuscateSensitiveFields

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 372 · prototype

```
void FBuildPatchAppManifest::ObfuscateSensitiveFields()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497654)

<a id="sym-1497777"></a>

## FBuildPatchAppManifest::InitLookups

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 378 · prototype

```
void FBuildPatchAppManifest::InitLookups()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497560)

Комментарий исходника

```
Setups the lookup maps that optimize data access, should be called when Data changes
```

<a id="sym-1497778"></a>

## FBuildPatchAppManifest::EnumerateProducibleChunks_Internal

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifest.h, строка 384 · prototype

```
int32 FBuildPatchAppManifest::EnumerateProducibleChunks_Internal(const TFunction<bool (const FString &)> & FileAccessChecker,const TSet<FGuid> & ChunksRequired,TSet<FGuid> & ChunksAvailable) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497651)

Комментарий исходника

```
Helper for the public EnumerateProducibleChunks functions.
```

<a id="sym-1497779"></a>

## BuildPatchServices::FManifestIterator::FManifestIterator

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 21 · function

```
BuildPatchServices::FManifestIterator::FManifestIterator()
```

AST · строки 21–21

```
21 Инициализирует — : InstallerAction(nullptr), Current(nullptr)
21 Пустое тело функции.
```

<a id="sym-1497780"></a>

## BuildPatchServices::FManifestIterator::FManifestIterator

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 22 · function

```
BuildPatchServices::FManifestIterator::FManifestIterator(const FBuildPatchInstallerAction & InInstallerAction)
```

AST · строки 22–22

```
22 Инициализирует — : InstallerAction(&InInstallerAction)
22 Записывает в Current значение InstallerAction->TryGetCurrentManifest() ? InstallerAction->TryGetCurrentManifest() : InstallerAction->TryGetInstallManifest()
```

<a id="sym-1497781"></a>

## BuildPatchServices::FManifestIterator::operator ++

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 23 · function

```
FManifestIterator BuildPatchServices::FManifestIterator::operator ++()
```

AST · строки 23–23

```
23 Записывает в Current значение (InstallerAction->TryGetInstallManifest() != Current) ? InstallerAction->TryGetInstallManifest() : nullptr
23 Возвращает *this
```

<a id="sym-1497782"></a>

## BuildPatchServices::FManifestIterator::operator !=

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 24 · function

```
bool BuildPatchServices::FManifestIterator::operator !=(const FManifestIterator & Other) const
```

Результат определяет оператор != для левого операнда Current и правого операнда Other.Current.

AST · строки 24–24

```
24 Возвращает Current != Other.Current
```

<a id="sym-1497783"></a>

## BuildPatchServices::FManifestIterator::operator *

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 25 · function

```
const FBuildPatchAppManifest & BuildPatchServices::FManifestIterator::operator *() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *Current
```

<a id="sym-1497784"></a>

## BuildPatchServices::begin

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 29 · function

```
FManifestIterator BuildPatchServices::begin(const FBuildPatchInstallerAction & InstallerAction)
```

Возвращает результат FManifestIterator с аргументами InstallerAction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FManifestIterator(InstallerAction)
```

<a id="sym-1497785"></a>

## BuildPatchServices::end

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 30 · function

```
FManifestIterator BuildPatchServices::end(const FBuildPatchInstallerAction & InstallerAction)
```

Возвращает результат FManifestIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FManifestIterator()
```

<a id="sym-1497786"></a>

## BuildPatchServices::FBuildPatchManifestSet::FBuildPatchManifestSet

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 42 · function

```
BuildPatchServices::FBuildPatchManifestSet::FBuildPatchManifestSet(TArray<FBuildPatchInstallerAction> && InInstallerActions)
```

AST · строки 42–106

```
43 Инициализирует — : InstallerActions(MoveTemp(InInstallerActions))
49 Цикл — for (int32 Idx = InstallerActions.Num() - 1; Idx >= 0; --Idx)
51   Объявляет — FBuildPatchInstallerAction& InstallerAction = InstallerActions[Idx];
54   Перебор — for (const FBuildPatchAppManifest& Manifest : InstallerAction)
56     Перебор — for (const TPair<FGuid, const BuildPatchServices::FChunkInfo*>& ChunkInfoPair : Manifest.ChunkInfoLookup)
58       Вызывает DataLookup.Add(ChunkInfoPair.Key, FDataReference{ ChunkInfoPair.Value, &Manifest, &InstallerAction })
63   Объявляет — const FBuildPatchAppManifest* CurrentManifest = InstallerAction.TryGetCurrentManifest();
64   Если (CurrentManifest != nullptr)
66     Перебор — for (const FFileManifest* CurrFileManifest : CurrentManifest->GetTaggedFileManifests(InstallerAction.GetInstallTags()))
68       Объявляет — FString FullFilename = InstallerAction.GetInstallSubdirectory() / CurrFileManifest->Filename;
70       Если (!CurrentFileLookup.Contains(FullFilename))
72         Вызывает CurrentFileLookup.Add(MoveTemp(FullFilename), FFileReference{CurrFileManifest, CurrentManifest, &InstallerAction})
78   Объявляет — const FBuildPatchAppManifest* InstallManifest = InstallerAction.TryGetInstallManifest();
79   Если (InstallManifest != nullptr)
88     Объявляет — TSet<FString> ResultingTaggedFiles;
89     Цикл — for (auto It = InstallManifest->GetFileManifestIterator(); It; ++It)
91       Объявляет — const bool bFileIsTagged = It->InstallTags.Num() == 0 || Algo::AnyOf(It->InstallTags, [&](const FString& Tag) { return InstallerAction.GetInstallTags().Contains(Tag); });
92       Если (bFileIsTagged)
94         Объявляет — FString FullFilename = InstallerAction.GetInstallSubdirectory() / It->Filename;
96         Если (!NewFileLookup.Contains(FullFilename))
98           Вызывает NewFileLookup.Add(MoveTemp(FullFilename), FFileReference{ &(*It), InstallManifest, &InstallerAction })
99           Вызывает ResultingTaggedFiles.Add(It->Filename)
103     Вызывает InstallerAction.SetTaggedFiles(MoveTemp(ResultingTaggedFiles))
```

<a id="sym-1497787"></a>

## BuildPatchServices::FBuildPatchManifestSet::FBuildPatchManifestSet::__anona7d2261d0102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 91 · function

```
BuildPatchServices::FBuildPatchManifestSet::FBuildPatchManifestSet::__anona7d2261d0102(const FString& Tag)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [&]
91 Возвращает InstallerAction.GetInstallTags().Contains(Tag)
```

<a id="sym-1497788"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 108 · function

```
FChunkInfo const * BuildPatchServices::FBuildPatchManifestSet::GetChunkInfo(const FGuid & DataGuid) const
```

AST · строки 108–116

```
110 Объявляет — FDataReference const * const LookupResult = DataLookup.Find(DataGuid);
111 Если (LookupResult)
113   Возвращает LookupResult->Get<0>()
115 Возвращает 0
```

<a id="sym-1497789"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetInstallResumeIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 118 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetInstallResumeIds(TSet<FString> & ResumeIds,bool bIncludeLegacy) const
```

AST · строки 118–131

```
120 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
122   Если (!InstallerAction.IsUninstall())
124     Если (bIncludeLegacy)
126       Вызывает ResumeIds.Add(InstallerAction.GetInstallManifest().GetAppName() + InstallerAction.GetInstallManifest().GetVersionString())
128     Вызывает ResumeIds.Add(InstallerAction.GetInstallManifest().GetBuildId())
```

<a id="sym-1497790"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetInstallResumeIdsForFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 133 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetInstallResumeIdsForFile(const FString & BuildFile,TSet<FString> & ResumeIds,bool bIncludeLegacy) const
```

AST · строки 133–144

```
135 Объявляет — const FFileReference* LookupResult = NewFileLookup.Find(BuildFile);
136 Если (LookupResult)
138   Если (bIncludeLegacy)
140     Вызывает ResumeIds.Add(LookupResult->Get<2>()->GetInstallManifest().GetAppName() + LookupResult->Get<2>()->GetInstallManifest().GetVersionString())
142   Вызывает ResumeIds.Add(LookupResult->Get<2>()->GetInstallManifest().GetBuildId())
```

<a id="sym-1497791"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 146 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetReferencedChunks(TSet<FGuid> & DataGuids) const
```

AST · строки 146–155

```
148 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
150   Если (!InstallerAction.IsUninstall())
152     Вызывает InstallerAction.GetInstallManifest().GetChunksRequiredForFiles(InstallerAction.GetTaggedFiles(), DataGuids)
```

<a id="sym-1497792"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetReferencedChunks

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 157 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetReferencedChunks(TArray<FGuid> & DataGuids) const
```

AST · строки 157–175

```
160 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
163   Перебор — for (const FString& TaggedFile : InstallerAction.GetTaggedFiles())
165     Объявляет — FFileManifest const * const TaggedFileManifest = GetNewFileManifest(InstallerAction.GetInstallSubdirectory() / TaggedFile);
166     Если (TaggedFileManifest)
168       Перебор — for (const FChunkPart& ChunkPart : TaggedFileManifest->ChunkParts)
170         Вызывает DataGuids.Add(ChunkPart.Guid)
```

<a id="sym-1497793"></a>

## BuildPatchServices::FBuildPatchManifestSet::DataLookupFind

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 177 · function

```
FDataReference const * const BuildPatchServices::FBuildPatchManifestSet::DataLookupFind(const FGuid & DataGuid) const
```

Возвращает результат DataLookup.Find с аргументами DataGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–183

```
182 Возвращает DataLookup.Find(DataGuid)
```

<a id="sym-1497794"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 185 · function

```
uint64 BuildPatchServices::FBuildPatchManifestSet::GetDownloadSize(const FGuid & DataGuid) const
```

AST · строки 185–193

```
187 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
188 Если (LookupResult)
190   Возвращает LookupResult->Get<0>()->FileSize
192 Возвращает 0
```

<a id="sym-1497795"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetDownloadSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 195 · function

```
uint64 BuildPatchServices::FBuildPatchManifestSet::GetDownloadSize(const TSet<FGuid> & DataGuids) const
```

AST · строки 195–198

```
197 Возвращает Algo::Accumulate<uint64>(DataGuids, 0, [this](uint64 Size, const FGuid& DataGuid) { return Size + GetDownloadSize(DataGuid); })
```

<a id="sym-1497796"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetDownloadSize::__anona7d2261d0202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 197 · function

```
BuildPatchServices::FBuildPatchManifestSet::GetDownloadSize::__anona7d2261d0202(uint64 Size, const FGuid& DataGuid)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [this]
197 Возвращает Size + GetDownloadSize(DataGuid)
```

<a id="sym-1497797"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkShaHash

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 200 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::GetChunkShaHash(const FGuid & DataGuid,FSHAHash & OutHash) const
```

AST · строки 200–210

```
202 Объявляет — static const uint8 Zero[FSHA1::DigestSize] = { 0 };
203 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
204 Если (LookupResult)
206   Записывает в OutHash значение LookupResult->Get<0>()->ShaHash
207   Возвращает FMemory::Memcmp(OutHash.Hash, Zero, FSHA1::DigestSize) != 0
209 Возвращает false
```

<a id="sym-1497798"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetDataSecretId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 212 · function

```
FGuid BuildPatchServices::FBuildPatchManifestSet::GetDataSecretId(const FGuid & DataGuid) const
```

AST · строки 212–220

```
214 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
215 Если (LookupResult)
217   Возвращает LookupResult->Get<0>()->EncryptionSecretId
219 Возвращает FGuid()
```

<a id="sym-1497799"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 222 · function

```
FString BuildPatchServices::FBuildPatchManifestSet::GetChunkCloudSubdirectory(const FGuid & DataGuid) const
```

AST · строки 222–230

```
224 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
225 Если (LookupResult)
227   Возвращает LookupResult->Get<2>()->GetCloudSubdirectory()
229 Возвращает FString()
```

<a id="sym-1497800"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 232 · function

```
FString BuildPatchServices::FBuildPatchManifestSet::GetChunkFilename(const FGuid & DataGuid) const
```

AST · строки 232–240

```
234 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
235 Если (LookupResult)
237   Возвращает FBuildPatchUtils::GetDataFilename(*LookupResult->Get<1>(), DataGuid)
239 Возвращает FString()
```

<a id="sym-1497801"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkFilenameWithCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 242 · function

```
FString BuildPatchServices::FBuildPatchManifestSet::GetChunkFilenameWithCloudSubdirectory(const FGuid & DataGuid) const
```

AST · строки 242–250

```
244 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
245 Если (LookupResult)
247   Возвращает LookupResult->Get<2>()->GetCloudSubdirectory() / FBuildPatchUtils::GetDataFilename(*LookupResult->Get<1>(), DataGuid)
249 Возвращает FString()
```

<a id="sym-1497802"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkUniqueBuildId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 252 · function

```
FString BuildPatchServices::FBuildPatchManifestSet::GetChunkUniqueBuildId(const FGuid & DataGuid) const
```

AST · строки 252–260

```
254 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
255 Если (LookupResult)
257   Возвращает LookupResult->Get<2>()->GetUniqueBuildId()
259 Возвращает FString()
```

<a id="sym-1497803"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetChunkFromDeltaStatus

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 262 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::GetChunkFromDeltaStatus(const FGuid & DataGuid) const
```

AST · строки 262–270

```
264 Объявляет — FDataReference const* const LookupResult = DataLookupFind(DataGuid);
265 Если (LookupResult)
267   Возвращает LookupResult->Get<0>()->bChunkFromDelta
269 Возвращает false
```

<a id="sym-1497804"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetNumExpectedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 272 · function

```
int32 BuildPatchServices::FBuildPatchManifestSet::GetNumExpectedFiles() const
```

Возвращает результат NewFileLookup.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает NewFileLookup.Num()
```

<a id="sym-1497805"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetExpectedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 277 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetExpectedFiles(TSet<FString> & Filenames) const
```

AST · строки 277–284

```
279 Вызывает Filenames.Reserve(Filenames.Num() + NewFileLookup.Num())
280 Перебор — for (const TPair<FString, FFileReference>& NewFilePair : NewFileLookup)
282   Вызывает Filenames.Add(NewFilePair.Key)
```

<a id="sym-1497806"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetOutdatedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 286 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetOutdatedFiles(const FString & InstallDirectory,TSet<FString> & OutdatedFiles) const
```

AST · строки 286–341

```
295 Объявляет — const bool bCheckFileSizeOnDisk = InstallDirectory.IsEmpty() == false;
296 Объявляет — TSet<FString> FileSizesToCheck;
297 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
300   Перебор — for (const FString& ManifestFilename : InstallerAction.GetTaggedFiles())
302     Объявляет — FString FullFilename = InstallerAction.GetInstallSubdirectory() / ManifestFilename;
303     Объявляет — const FFileManifest* CurrentFileManifest = GetCurrentFileManifest(FullFilename);
304     Объявляет — const FFileManifest* NewFileManifest = GetNewFileManifest(FullFilename);
307     Если (CurrentFileManifest == nullptr && NewFileManifest != nullptr)
309       Вызывает OutdatedFiles.Add(MoveTemp(FullFilename))
312     Иначе
312       Если (CurrentFileManifest != nullptr && NewFileManifest != nullptr && (CurrentFileManifest->SHA1Hash != NewFileManifest->SHA1Hash))
315         Вызывает OutdatedFiles.Add(MoveTemp(FullFilename))
318       Иначе
318         Если (bCheckFileSizeOnDisk)
320           Вызывает FileSizesToCheck.Add(MoveTemp(FullFilename))
325 Если (bCheckFileSizeOnDisk && FileSizesToCheck.Num() > 0)
327   Объявляет — TMap<FString, int64> FileSizes = ParallelGetFileSizes(FileSizesToCheck, InstallDirectory);
328   Перебор — for (FString& FullFilename : FileSizesToCheck)
330     Объявляет — const FFileManifest* NewFileManifest = GetNewFileManifest(FullFilename);
331     Если (NewFileManifest != nullptr)
333       Объявляет — const int64 ActualFileSize = FileSizes.FindRef(FullFilename, INDEX_NONE);
334       Если (NewFileManifest->FileSize != ActualFileSize)
336         Вызывает OutdatedFiles.Add(MoveTemp(FullFilename))
```

<a id="sym-1497807"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetMissedFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 343 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetMissedFiles(const FString & InstallDirectory,TSet<FString> & OutMissedFiles) const
```

AST · строки 343–370

```
345 Объявляет — TSet<FString> TempFileSet;
346 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
349   Если (!InstallerAction.IsUninstall() && !InstallerAction.IsInstall())
351     Вызывает TempFileSet.Reset()
352     Объявляет — const FBuildPatchAppManifest* CurrentManifest = InstallerAction.TryGetCurrentManifest();
353     Если (CurrentManifest)
357       Объявляет — TSet<FString> AllFilenames;
358       Вызывает CurrentManifest->GetFileList(AllFilenames)
359       Вызывает CurrentManifest->GetMissedFiles(InstallDirectory / InstallerAction.GetInstallSubdirectory(), AllFilenames, TempFileSet)
361     Иначе
364       Вызывает TempFileSet.Append(InstallerAction.GetTaggedFiles())
367     Вызывает Algo::Transform(TempFileSet, OutMissedFiles, [&](const FString& Filename) { return InstallerAction.GetInstallSubdirectory() / Filename; })
```

<a id="sym-1497808"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetMissedFiles::__anona7d2261d0302

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 367 · function

```
BuildPatchServices::FBuildPatchManifestSet::GetMissedFiles::__anona7d2261d0302(const FString& Filename)
```

Лямбда AST · строки 367–367

```
367 Захват лямбды — [&]
367 Возвращает InstallerAction.GetInstallSubdirectory() / Filename
```

<a id="sym-1497809"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetRemovableFiles

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 372 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetRemovableFiles(TSet<FString> & FilesToRemove) const
```

AST · строки 372–390

```
376 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
378   Перебор — for (const FBuildPatchAppManifest& Manifest : InstallerAction)
380     Перебор — for (const FString& TrackedFile : Manifest.GetBuildFileList())
382       Объявляет — const FString FullFilename = InstallerAction.GetInstallSubdirectory() / TrackedFile;
383       Если (!NewFileLookup.Contains(FullFilename))
385         Вызывает FilesToRemove.Add(FullFilename)
```

<a id="sym-1497810"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetCurrentFileManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 392 · function

```
const BuildPatchServices::FFileManifest * BuildPatchServices::FBuildPatchManifestSet::GetCurrentFileManifest(const FString & BuildFile) const
```

AST · строки 392–400

```
394 Объявляет — FFileReference const* const LookupResult = CurrentFileLookup.Find(BuildFile);
395 Если (LookupResult)
397   Возвращает LookupResult->Get<0>()
399 Возвращает nullptr
```

<a id="sym-1497811"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetNewFileManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 402 · function

```
const BuildPatchServices::FFileManifest * BuildPatchServices::FBuildPatchManifestSet::GetNewFileManifest(const FString & BuildFile) const
```

AST · строки 402–410

```
404 Объявляет — FFileReference const* const LookupResult = NewFileLookup.Find(BuildFile);
405 Если (LookupResult)
407   Возвращает LookupResult->Get<0>()
409 Возвращает nullptr
```

<a id="sym-1497812"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetTotalNewFileSizeHelper

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 413 · function

```
uint64 BuildPatchServices::FBuildPatchManifestSet::GetTotalNewFileSizeHelper(const ContainerType & Filenames) const
```

AST · строки 413–425

```
415 Объявляет — uint64 TotalFileSize = 0;
416 Перебор — for (const FString& Filename : Filenames)
418   Объявляет — const BuildPatchServices::FFileManifest* FileManifest = GetNewFileManifest(Filename);
419   Если (nullptr != FileManifest)
421     Обновляет TotalFileSize операцией += с FileManifest->FileSize
424 Возвращает TotalFileSize
```

<a id="sym-1497813"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetTotalNewFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 426 · function

```
uint64 BuildPatchServices::FBuildPatchManifestSet::GetTotalNewFileSize(const TArray<FString> & Filenames) const
```

Возвращает результат GetTotalNewFileSizeHelper с аргументами Filenames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает GetTotalNewFileSizeHelper(Filenames)
```

<a id="sym-1497814"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetTotalNewFileSize

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 427 · function

```
uint64 BuildPatchServices::FBuildPatchManifestSet::GetTotalNewFileSize(const TSet<FString> & Filenames) const
```

Возвращает результат GetTotalNewFileSizeHelper с аргументами Filenames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–427

```
427 Возвращает GetTotalNewFileSizeHelper(Filenames)
```

<a id="sym-1497815"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetPreReqInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 429 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetPreReqInfo(TArray<FPreReqInfo> & PreReqInfos) const
```

AST · строки 429–449

```
431 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
433   Если (!InstallerAction.IsUninstall())
435     Объявляет — const FBuildPatchAppManifest& Manifest = InstallerAction.GetInstallManifest();
436     Если (!Manifest.GetPrereqPath().IsEmpty())
438       Объявляет — FPreReqInfo& PreInfo = PreReqInfos.AddDefaulted_GetRef();
439       Записывает в PreInfo.IdSet значение Manifest.GetPrereqIds()
440       Записывает в PreInfo.AppName значение Manifest.GetAppName()
441       Записывает в PreInfo.Args значение Manifest.GetPrereqArgs()
442       Записывает в PreInfo.Name значение Manifest.GetPrereqName()
443       Записывает в PreInfo.Path значение InstallerAction.GetInstallSubdirectory() / Manifest.GetPrereqPath()
444       Записывает в PreInfo.VersionString значение Manifest.GetVersionString()
445       Записывает в PreInfo.bIsRepair значение InstallerAction.IsRepair()
```

<a id="sym-1497816"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetFilesTaggedForRepair

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 451 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetFilesTaggedForRepair(TSet<FString> & Filenames) const
```

AST · строки 451–460

```
453 Перебор — for (const TPair<FString, FFileReference>& NewFileReference : NewFileLookup)
455   Если (NewFileReference.Value.Get<2>()->IsRepair())
457     Вызывает Filenames.Add(NewFileReference.Key)
```

<a id="sym-1497817"></a>

## BuildPatchServices::FBuildPatchManifestSet::IsFileRepairAction

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 462 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::IsFileRepairAction(const FString & Filename) const
```

AST · строки 462–470

```
464 Объявляет — FFileReference const* const LookupResult = NewFileLookup.Find(Filename);
465 Если (LookupResult)
467   Возвращает LookupResult->Get<2>()->IsRepair()
469 Возвращает false
```

<a id="sym-1497818"></a>

## BuildPatchServices::FBuildPatchManifestSet::ContainsUpdate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 472 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::ContainsUpdate() const
```

AST · строки 472–482

```
474 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
476   Если (InstallerAction.IsUpdate() && InstallerAction.GetCurrentManifest().GetBuildId() != InstallerAction.GetInstallManifest().GetBuildId())
478     Возвращает true
481 Возвращает false
```

<a id="sym-1497819"></a>

## BuildPatchServices::FBuildPatchManifestSet::IsExclusivelyRepairing

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 484 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::IsExclusivelyRepairing() const
```

AST · строки 484–499

```
486 Объявляет — bool bHasRepair = false;
487 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
489   Если (InstallerAction.IsRepair())
491     Записывает в bHasRepair значение true
493   Иначе
495     Возвращает false
498 Возвращает bHasRepair
```

<a id="sym-1497820"></a>

## BuildPatchServices::FBuildPatchManifestSet::HasFileAttributes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 501 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::HasFileAttributes() const
```

AST · строки 501–514

```
503 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
505   Если (!InstallerAction.IsUninstall())
507     Если (InstallerAction.GetInstallManifest().HasFileAttributes())
509       Возвращает true
513 Возвращает false
```

<a id="sym-1497821"></a>

## BuildPatchServices::FBuildPatchManifestSet::IsExclusivelyVerifying

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 516 · function

```
bool BuildPatchServices::FBuildPatchManifestSet::IsExclusivelyVerifying() const
```

AST · строки 516–531

```
518 Объявляет — bool bHasVerifyOnly = false;
519 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
521   Если (InstallerAction.IsVerifyOnly())
523     Записывает в bHasVerifyOnly значение true
525   Иначе
527     Возвращает false
530 Возвращает bHasVerifyOnly
```

<a id="sym-1497822"></a>

## BuildPatchServices::FBuildPatchManifestSet::GetUninstallActionInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 533 · function

```
void BuildPatchServices::FBuildPatchManifestSet::GetUninstallActionInfo(TArray<FUninstallActionInfo> & UninstallActionsInfo) const
```

AST · строки 533–549

```
535 Перебор — for (const FBuildPatchInstallerAction& InstallerAction : InstallerActions)
537   Если (InstallerAction.IsUninstall())
539     Объявляет — const FBuildPatchAppManifest& Manifest = InstallerAction.GetInstallOrCurrentManifest();
540     Объявляет — const FString& UninstallActionPath = Manifest.GetUninstallActionPath();
541     Если (!UninstallActionPath.IsEmpty())
543       Объявляет — FUninstallActionInfo& UninstallActionInfo = UninstallActionsInfo.AddDefaulted_GetRef();
544       Записывает в UninstallActionInfo.Path значение UninstallActionPath
545       Записывает в UninstallActionInfo.Args значение Manifest.GetUninstallActionArgs()
```

<a id="sym-1497823"></a>

## BuildPatchServices::FBuildManifestSetFactory::Create

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchManifestSet.cpp, строка 555 · function

```
IBuildManifestSet * BuildPatchServices::FBuildManifestSetFactory::Create(TArray<FBuildPatchInstallerAction> InstallerActions)
```

AST · строки 555–558

```
557 Возвращает new FBuildPatchManifestSet(MoveTemp(InstallerActions))
```

<a id="sym-1497824"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMergeManifests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497825"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogMergeManifests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497826"></a>

## MergeHelpers::LoadManifestFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 22 · function

```
FBuildPatchAppManifestPtr MergeHelpers::LoadManifestFile(const FString & ManifestFilePath,FCriticalSection * UObjectAllocationLock)
```

AST · строки 22–33

```
24 Вызывает check(UObjectAllocationLock != nullptr)
25 Вызывает UObjectAllocationLock->Lock()
26 Объявляет — FBuildPatchAppManifestPtr Manifest = MakeShareable(new FBuildPatchAppManifest());
27 Вызывает UObjectAllocationLock->Unlock()
28 Если (Manifest->LoadFromFile(ManifestFilePath))
30   Возвращает Manifest
32 Возвращает FBuildPatchAppManifestPtr()
```

<a id="sym-1497827"></a>

## MergeHelpers::CopyFileDataFromManifestToArray

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 35 · function

```
bool MergeHelpers::CopyFileDataFromManifestToArray(const TSet<FString> & Filenames,const FBuildPatchAppManifestPtr & Source,TArray<BuildPatchServices::FFileManifest> & DestArray)
```

AST · строки 35–53

```
37 Объявляет — bool bSuccess = true;
38 Перебор — for (const FString& Filename : Filenames)
40   Вызывает check(Source.IsValid())
41   Объявляет — const BuildPatchServices::FFileManifest* FileManifest = Source->GetFileManifest(Filename);
42   Если (FileManifest == nullptr)
44     Вызывает UE_LOGF(LogMergeManifests, Error, "Could not find file in %ls %ls: %ls", *Source->GetAppName(), *Source->GetVersionString(), *Filename)
45     Записывает в bSuccess значение false
47   Иначе
49     Вызывает DestArray.Add(*FileManifest)
52 Возвращает bSuccess
```

<a id="sym-1497828"></a>

## MergeHelpers::ReinitialiseChunkInfoList

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 55 · function

```
bool MergeHelpers::ReinitialiseChunkInfoList(const TArray<BuildPatchServices::FFileManifest> & FileManifestList,const FBuildPatchAppManifest & ManifestA,const FBuildPatchAppManifest & ManifestB,TArray<BuildPatchServices::FChunkInfo> & ChunkList)
```

AST · строки 55–89

```
57 Объявляет — using namespace BuildPatchServices;
58 Вызывает ChunkList.Reset()
59 Объявляет — TSet<FGuid> ReferencedChunks;
60 Перебор — for (const FFileManifest& FileManifest : FileManifestList)
62   Перебор — for (const FChunkPart& FileChunkPart : FileManifest.ChunkParts)
64     Объявляет — bool bAlreadyInSet = false;
65     Вызывает ReferencedChunks.Add(FileChunkPart.Guid, &bAlreadyInSet)
66     Если (bAlreadyInSet == false)
69       Объявляет — const FChunkInfo* ChunkInfo = ManifestB.GetChunkInfo(FileChunkPart.Guid);
70       Если (ChunkInfo == nullptr)
72         Записывает в ChunkInfo значение ManifestA.GetChunkInfo(FileChunkPart.Guid)
74       Если (ChunkInfo == nullptr)
76         Вызывает UE_LOGF(LogMergeManifests, Error, "Failed to copy chunk meta for %ls used by %ls. Possible damaged manifest file as input.", *FileChunkPart.Guid.ToString(), *FileManifest.Filename)
77         Возвращает false
79       Иначе
81         Объявляет — FChunkInfo ChunkTemp = *ChunkInfo;
82         Записывает в ChunkTemp.bChunkFromDelta значение FileChunkPart.bChunkFromDelta
83         Вызывает ChunkList.Add(MoveTemp(ChunkTemp))
88 Возвращает true
```

<a id="sym-1497829"></a>

## FBuildMergeManifests::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 92 · function

```
bool FBuildMergeManifests::MergeManifests(const FString & ManifestFilePathA,const FString & ManifestFilePathB,const FString & ManifestFilePathC,const FString & NewVersionString,const FString & SelectionDetailFilePath,const TMap<FGuid,TArray<uint8>> & AvailableEncryptionSecrets)
```

AST · строки 92–257

```
94 Объявляет — using namespace BuildPatchServices;
96 Объявляет — FCriticalSection UObjectAllocationLock;
98 Объявляет — TFunction<FBuildPatchAppManifestPtr()> TaskManifestA = [&UObjectAllocationLock, &ManifestFilePathA]() { return MergeHelpers::LoadManifestFile(ManifestFilePathA, &UObjectAllocationLock); };
102 Объявляет — TFunction<FBuildPatchAppManifestPtr()> TaskManifestB = [&UObjectAllocationLock, &ManifestFilePathB]() { return MergeHelpers::LoadManifestFile(ManifestFilePathB, &UObjectAllocationLock); };
106 Операция — typedef TPair<TSet<FString>, TSet<FString>> FStringSetPair;
107 Объявляет — FThreadSafeBool bSelectionDetailSuccess = false;
108 Объявляет — TFunction<FStringSetPair()> TaskSelectionInfo = [&SelectionDetailFilePath, &bSelectionDetailSuccess]() { bSelectionDetailSuccess = true; FStringSetPair StringSetPair; if (SelectionDetailFilePath.IsEmpty() == false) { FString SelectionDetailFileData; bSelectionDetailSuccess = FFileHelper::LoadFileToString(SelectionDetailFileData, *SelectionDetailFilePath); if (bSelectionDetailSuccess) { TArray<FString> SelectionDetailLines; SelectionDetailFileData.ParseIntoArrayLines(SelectionDetailLines); for (int32 LineIdx = 0; LineIdx < SelectionDetailLines.Num(); ++LineIdx) { FString Filename, Source; SelectionDetailLines[LineIdx].Split(TEXT("\t"), &Filename, &Source, ESearchCase::CaseSensitive); Filename = Filename.TrimStartAndEnd().TrimQuotes(); FPaths::NormalizeDirectoryName(Filename); Source = Source.TrimStartAndEnd().TrimQuotes(); if (Source == TEXT("A")) { StringSetPair.Key.Add(Filename); } else if (Source == TEXT("B")) { StringSetPair.Value.Add(Filename); } else { UE_LOGF(LogMergeManifests, Error, "Could not parse line %d from %ls", LineIdx + 1, *SelectionDetailFilePath); bSelectionDetailSuccess = false; } } } else { UE_LOGF(LogMergeManifests, Error, "Could not load selection detail file %ls", *SelectionDetailFilePath); } } return MoveTemp(StringSetPair); };
150 Объявляет — TFuture<FBuildPatchAppManifestPtr> FutureManifestA = Async(EAsyncExecution::ThreadPool, MoveTemp(TaskManifestA));
151 Объявляет — TFuture<FBuildPatchAppManifestPtr> FutureManifestB = Async(EAsyncExecution::ThreadPool, MoveTemp(TaskManifestB));
152 Объявляет — TFuture<FStringSetPair> FutureSelectionDetail = Async(EAsyncExecution::ThreadPool, MoveTemp(TaskSelectionInfo));
154 Объявляет — FBuildPatchAppManifestPtr ManifestA = FutureManifestA.Get();
155 Объявляет — FBuildPatchAppManifestPtr ManifestB = FutureManifestB.Get();
156 Объявляет — FStringSetPair SelectionDetail = FutureSelectionDetail.Get();
159 Вызывает GLog->FlushThreadedLogs()
162 Если (ManifestA.IsValid() == false)
164   Вызывает UE_LOGF(LogMergeManifests, Error, "Could not load manifest %ls", *ManifestFilePathA)
165   Возвращает false
167 Если (ManifestB.IsValid() == false)
169   Вызывает UE_LOGF(LogMergeManifests, Error, "Could not load manifest %ls", *ManifestFilePathB)
170   Возвращает false
174 Объявляет — TSet<FGuid> AvailableSecrets;
175 Вызывает AvailableEncryptionSecrets.GetKeys(AvailableSecrets)
176 Объявляет — TSet<FGuid> NecessaryEncryptionSecrets;
177 Вызывает NecessaryEncryptionSecrets.Append(ManifestA->GetNecessaryEncryptionSecretIds())
178 Вызывает NecessaryEncryptionSecrets.Append(ManifestB->GetNecessaryEncryptionSecretIds())
179 Объявляет — TSet<FGuid> MissingSecrets = NecessaryEncryptionSecrets.Difference(AvailableSecrets);
180 Если (MissingSecrets.Num() > 0)
182   Вызывает UE_LOGF(LogMergeManifests, Error, "Cannot continue without all necessary secret keys.")
183   Перебор — for (const FGuid& SecretId : MissingSecrets)
185     Вызывает UE_LOGF(LogMergeManifests, Error, "    Missing secret with ID: %ls", *SecretId.ToString())
187   Возвращает false
191 Если (bSelectionDetailSuccess == false)
193   Возвращает false
197 Если (SelectionDetail.Key.Num() == 0 && SelectionDetail.Value.Num() == 0)
199   Объявляет — TSet<FString> ManifestFilesA(ManifestA->GetBuildFileList());
200   Вызывает SelectionDetail.Value.Append(ManifestB->GetBuildFileList())
201   Записывает в SelectionDetail.Key значение ManifestFilesA.Difference(SelectionDetail.Value)
203 Иначе
206   Записывает в SelectionDetail.Key значение SelectionDetail.Key.Difference(SelectionDetail.Value)
209 Объявляет — IBuildManifestPtr Result = MergeManifests(ManifestA.ToSharedRef(), ManifestB.ToSharedRef(), NewVersionString, SelectionDetail.Key, SelectionDetail.Value);
212 Если (Result.IsValid())
214   Объявляет — FBuildPatchAppManifestRef ResultRef = StaticCastSharedRef<FBuildPatchAppManifest>(Result.ToSharedRef());
216   Объявляет — bool bEncryptionSuccess = true;
217   Объявляет — const FGuid EncryptionSecretId = ManifestB->GetEncryptionSecretId();
218   Если (EncryptionSecretId.IsValid())
220     Объявляет — const TArray<uint8>* EncryptionSecretKey = AvailableEncryptionSecrets.Find(EncryptionSecretId);
221     Если (EncryptionSecretKey != nullptr)
223       Вызывает UE_LOGF(LogMergeManifests, Log, "Encrypting output manifest with secret %ls.", *EncryptionSecretId.ToString())
224       Записывает в bEncryptionSuccess значение ResultRef->EncryptData(EncryptionSecretId, *EncryptionSecretKey)
225       Если (!bEncryptionSuccess)
227         Вызывает UE_LOGF(LogMergeManifests, Error, "Systematic failure to encrypt new manifest")
230     Иначе
232       Вызывает UE_LOGF(LogMergeManifests, Error, "Failed to encrypt new manifest, missing encryption key for %ls", *EncryptionSecretId.ToString())
233       Записывает в bEncryptionSuccess значение false
236   Если (bEncryptionSuccess)
238     Объявляет — TUniquePtr<IFileSystem> FileSystem(FFileSystemFactory::Create());
239     Объявляет — const FString TmpManifestFilePathC = ManifestFilePathC + TEXT("tmp");
240     Если (!ResultRef->SaveToFile(TmpManifestFilePathC, ResultRef->ManifestMeta.FeatureLevel) || !FileSystem->MoveFile(*ManifestFilePathC, *TmpManifestFilePathC))
242       Вызывает UE_LOGF(LogMergeManifests, Error, "Failed to save new manifest %ls", *ManifestFilePathC)
243       Вызывает Result.Reset()
246   Иначе
248     Вызывает Result.Reset()
251 Иначе
253   Вызывает UE_LOGF(LogMergeManifests, Error, "Not saving new manifest due to previous errors.")
256 Возвращает Result.IsValid()
```

<a id="sym-1497830"></a>

## FBuildMergeManifests::MergeManifests::__anon586af2d40102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 99 · function

```
FBuildMergeManifests::MergeManifests::__anon586af2d40102()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [&UObjectAllocationLock, &ManifestFilePathA]
100 Возвращает MergeHelpers::LoadManifestFile(ManifestFilePathA, &UObjectAllocationLock)
```

<a id="sym-1497831"></a>

## FBuildMergeManifests::MergeManifests::__anon586af2d40202

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 103 · function

```
FBuildMergeManifests::MergeManifests::__anon586af2d40202()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&UObjectAllocationLock, &ManifestFilePathB]
104 Возвращает MergeHelpers::LoadManifestFile(ManifestFilePathB, &UObjectAllocationLock)
```

<a id="sym-1497832"></a>

## FBuildMergeManifests::MergeManifests::__anon586af2d40302

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 109 · function

```
FBuildMergeManifests::MergeManifests::__anon586af2d40302()
```

Лямбда AST · строки 109–148

```
108 Захват лямбды — [&SelectionDetailFilePath, &bSelectionDetailSuccess]
110 Записывает в bSelectionDetailSuccess значение true
111 Объявляет — FStringSetPair StringSetPair;
112 Если (SelectionDetailFilePath.IsEmpty() == false)
114   Объявляет — FString SelectionDetailFileData;
115   Записывает в bSelectionDetailSuccess значение FFileHelper::LoadFileToString(SelectionDetailFileData, *SelectionDetailFilePath)
116   Если (bSelectionDetailSuccess)
118     Объявляет — TArray<FString> SelectionDetailLines;
119     Вызывает SelectionDetailFileData.ParseIntoArrayLines(SelectionDetailLines)
120     Цикл — for (int32 LineIdx = 0; LineIdx < SelectionDetailLines.Num(); ++LineIdx)
122       Объявляет — FString Filename, Source;
123       Вызывает SelectionDetailLines[LineIdx].Split(TEXT("\t"), &Filename, &Source, ESearchCase::CaseSensitive)
124       Записывает в Filename значение Filename.TrimStartAndEnd().TrimQuotes()
125       Вызывает FPaths::NormalizeDirectoryName(Filename)
126       Записывает в Source значение Source.TrimStartAndEnd().TrimQuotes()
127       Если (Source == TEXT("A"))
129         Вызывает StringSetPair.Key.Add(Filename)
131       Иначе
131         Если (Source == TEXT("B"))
133           Вызывает StringSetPair.Value.Add(Filename)
135         Иначе
137           Вызывает UE_LOGF(LogMergeManifests, Error, "Could not parse line %d from %ls", LineIdx + 1, *SelectionDetailFilePath)
138           Записывает в bSelectionDetailSuccess значение false
142   Иначе
144     Вызывает UE_LOGF(LogMergeManifests, Error, "Could not load selection detail file %ls", *SelectionDetailFilePath)
147 Возвращает MoveTemp(StringSetPair)
```

<a id="sym-1497833"></a>

## FBuildMergeManifests::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 259 · function

```
IBuildManifestPtr FBuildMergeManifests::MergeManifests(const IBuildManifestRef & InManifestA,const IBuildManifestRef & InManifestB,const FString & NewVersionString,const TSet<FString> & FilesFromA,const TSet<FString> & FilesFromB)
```

AST · строки 259–307

```
261 Объявляет — using namespace BuildPatchServices;
262 Объявляет — bool bSuccess = true;
263 Объявляет — FBuildPatchAppManifestRef ManifestA = StaticCastSharedRef<FBuildPatchAppManifest>(InManifestA);
264 Объявляет — FBuildPatchAppManifestRef ManifestB = StaticCastSharedRef<FBuildPatchAppManifest>(InManifestB);
267 Если (ManifestA->IsManifestEncrypted() || ManifestB->IsManifestEncrypted())
269   Вызывает UE_LOGF(LogMergeManifests, Error, "Cannot merge encrypted manifests, make sure the secrets were provided.")
270   Возвращает nullptr
274 Объявляет — FBuildPatchAppManifestRef MergedManifest = MakeShareable(new FBuildPatchAppManifest());
278 Объявляет — FString NewBuildId = MoveTemp(MergedManifest->ManifestMeta.BuildId);
279 Записывает в MergedManifest->ManifestMeta значение ManifestB->ManifestMeta
280 Записывает в MergedManifest->CustomFields значение ManifestB->CustomFields
281 Записывает в MergedManifest->ManifestMeta.BuildId значение MoveTemp(NewBuildId)
285 Записывает в MergedManifest->ManifestMeta.BuildVersion значение NewVersionString
288 Записывает в bSuccess значение MergeHelpers::CopyFileDataFromManifestToArray(FilesFromA, ManifestA, MergedManifest->FileManifestList.FileList) && bSuccess
291 Записывает в bSuccess значение MergeHelpers::CopyFileDataFromManifestToArray(FilesFromB, ManifestB, MergedManifest->FileManifestList.FileList) && bSuccess
294 Вызывает MergedManifest->FileManifestList.OnPostLoad()
297 Записывает в bSuccess значение MergeHelpers::ReinitialiseChunkInfoList(MergedManifest->FileManifestList.FileList, ManifestA.Get(), ManifestB.Get(), MergedManifest->ChunkDataList.ChunkList) && bSuccess
300 Если (!bSuccess)
302   Возвращает nullptr
305 Вызывает MergedManifest->InitLookups()
306 Возвращает MergedManifest
```

<a id="sym-1497834"></a>

## FBuildMergeManifests::MergeDeltaManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.cpp, строка 309 · function

```
FBuildPatchAppManifestPtr FBuildMergeManifests::MergeDeltaManifest(const FBuildPatchAppManifest & Manifest,const FBuildPatchAppManifest & Delta)
```

AST · строки 309–331

```
311 Объявляет — using namespace BuildPatchServices;
312 Объявляет — FBuildPatchAppManifestRef MergedManifest = StaticCastSharedRef<FBuildPatchAppManifest>(Manifest.Duplicate());
313 Перебор — for (FFileManifest& FileManifest : MergedManifest->FileManifestList.FileList)
315   Объявляет — const FFileManifest* DeltaFileManifest = Delta.GetFileManifest(FileManifest.Filename);
316   Если (DeltaFileManifest != nullptr)
318     Записывает в FileManifest.ChunkParts значение DeltaFileManifest->ChunkParts
319     Перебор — for (auto& Chunk : FileManifest.ChunkParts)
321       Записывает в Chunk.bChunkFromDelta значение true
325 Если (MergeHelpers::ReinitialiseChunkInfoList(MergedManifest->FileManifestList.FileList, Delta, Manifest, MergedManifest->ChunkDataList.ChunkList))
327   Вызывает MergedManifest->InitLookups()
328   Возвращает MergedManifest
330 Возвращает nullptr
```

<a id="sym-1497835"></a>

## FBuildMergeManifests::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.h, строка 10 · prototype

```
bool FBuildMergeManifests::MergeManifests(const FString & ManifestFilePathA,const FString & ManifestFilePathB,const FString & ManifestFilePathC,const FString & NewVersionString,const FString & SelectionDetailFilePath,const TMap<FGuid,TArray<uint8>> & AvailableEncryptionSecrets)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497829)

<a id="sym-1497836"></a>

## FBuildMergeManifests::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.h, строка 12 · prototype

```
IBuildManifestPtr FBuildMergeManifests::MergeManifests(const IBuildManifestRef & ManifestA,const IBuildManifestRef & ManifestB,const FString & NewVersionString,const TSet<FString> & FilesFromA,const TSet<FString> & FilesFromB)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497833)

<a id="sym-1497837"></a>

## FBuildMergeManifests::MergeDeltaManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchMergeManifests.h, строка 14 · prototype

```
FBuildPatchAppManifestPtr FBuildMergeManifests::MergeDeltaManifest(const FBuildPatchAppManifest & Manifest,const FBuildPatchAppManifest & Delta)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497834)

<a id="sym-1497838"></a>

## BuildPatchServices::FBuildPatchProgress::FBuildPatchProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 18 · function

```
BuildPatchServices::FBuildPatchProgress::FBuildPatchProgress()
```

AST · строки 18–36

```
20 Записывает в TotalWeight значение 0.0f
21 Записывает в CurrentState значение EBuildPatchState::Queued
22 Записывает в CurrentProgress значение 0.0f
23 Записывает в bIsDownloading значение false
24 Записывает в bShouldAbort значение false
27 Цикл — for (uint32 idx = 0; idx < static_cast<uint32>(EBuildPatchState::NUM_PROGRESS_STATES); ++idx)
29   Записывает в StateProgressValues[idx] значение 0.0f
30   Записывает в StateProgressWeights[idx] значение 1.0f
34 Вызывает UpdateCachedValues()
35 Вызывает UpdateProgressInfo()
```

<a id="sym-1497839"></a>

## BuildPatchServices::FBuildPatchProgress::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 38 · function

```
void BuildPatchServices::FBuildPatchProgress::SetPaused(bool bIsPaused)
```

AST · строки 38–45

```
40 Объявляет — FScopeLock ScopeLock(&ThreadLock);
41 Если (GetPauseState() != bIsPaused)
43   Вызывает TogglePauseState()
```

<a id="sym-1497840"></a>

## BuildPatchServices::FBuildPatchProgress::Abort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 47 · function

```
void BuildPatchServices::FBuildPatchProgress::Abort()
```

Выполняет присваивание bShouldAbort из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в bShouldAbort значение true
```

<a id="sym-1497841"></a>

## BuildPatchServices::FBuildPatchProgress::Reset

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 52 · function

```
void BuildPatchServices::FBuildPatchProgress::Reset()
```

Выполняет присваивание bShouldAbort из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в bShouldAbort значение false
```

<a id="sym-1497842"></a>

## BuildPatchServices::FBuildPatchProgress::SetStateProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 57 · function

```
void BuildPatchServices::FBuildPatchProgress::SetStateProgress(const EBuildPatchState & State,const float & Value)
```

AST · строки 57–66

```
59 Вызывает check(!FMath::IsNaN(Value))
60 Объявляет — FScopeLock ScopeLock(&ThreadLock);
61 Если (StateProgressValues[static_cast<uint32>(State)] != Value)
63   Записывает в StateProgressValues[static_cast<uint32>(State)] значение Value
64   Вызывает UpdateProgressInfo()
```

<a id="sym-1497843"></a>

## BuildPatchServices::FBuildPatchProgress::SetStateWeight

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 68 · function

```
void BuildPatchServices::FBuildPatchProgress::SetStateWeight(const EBuildPatchState & State,const float & Value)
```

AST · строки 68–77

```
70 Вызывает check(!FMath::IsNaN(Value))
71 Объявляет — FScopeLock ScopeLock(&ThreadLock);
72 Если (bCountsTowardsProgress[static_cast<uint32>(State)])
74   Обновляет TotalWeight операцией += с Value - StateProgressWeights[static_cast<uint32>(State)]
75   Записывает в StateProgressWeights[static_cast<uint32>(State)] значение Value
```

<a id="sym-1497844"></a>

## BuildPatchServices::FBuildPatchProgress::GetState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 79 · function

```
EBuildPatchState BuildPatchServices::FBuildPatchProgress::GetState() const
```

AST · строки 79–83

```
81 Объявляет — FScopeLock ScopeLock(&ThreadLock);
82 Возвращает CurrentState
```

<a id="sym-1497845"></a>

## BuildPatchServices::FBuildPatchProgress::GetProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 85 · function

```
float BuildPatchServices::FBuildPatchProgress::GetProgress() const
```

AST · строки 85–94

```
87 Объявляет — FScopeLock ScopeLock(&ThreadLock);
88 Если (bHasProgressValue[static_cast<uint32>(CurrentState)])
90   Возвращает CurrentProgress
93 Возвращает -1.0f
```

<a id="sym-1497846"></a>

## BuildPatchServices::FBuildPatchProgress::GetProgressNoMarquee

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 96 · function

```
float BuildPatchServices::FBuildPatchProgress::GetProgressNoMarquee() const
```

AST · строки 96–100

```
98 Объявляет — FScopeLock ScopeLock(&ThreadLock);
99 Возвращает CurrentProgress
```

<a id="sym-1497847"></a>

## BuildPatchServices::FBuildPatchProgress::GetStateProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 102 · function

```
float BuildPatchServices::FBuildPatchProgress::GetStateProgress(const EBuildPatchState & State) const
```

AST · строки 102–106

```
104 Объявляет — FScopeLock ScopeLock(&ThreadLock);
105 Возвращает StateProgressValues[static_cast<uint32>(State)]
```

<a id="sym-1497848"></a>

## BuildPatchServices::FBuildPatchProgress::GetStateWeight

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 108 · function

```
float BuildPatchServices::FBuildPatchProgress::GetStateWeight(const EBuildPatchState & State) const
```

AST · строки 108–112

```
110 Объявляет — FScopeLock ScopeLock(&ThreadLock);
111 Возвращает StateProgressWeights[static_cast<uint32>(State)]
```

<a id="sym-1497849"></a>

## BuildPatchServices::FBuildPatchProgress::TogglePauseState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 114 · function

```
bool BuildPatchServices::FBuildPatchProgress::TogglePauseState()
```

AST · строки 114–131

```
116 Объявляет — FScopeLock ScopeLock(&ThreadLock);
119 Если (CurrentState == EBuildPatchState::Paused)
121   Записывает в CurrentState значение EBuildPatchState::NUM_PROGRESS_STATES
122   Вызывает UpdateProgressInfo()
123   Возвращает false
125 Иначе
128   Записывает в CurrentState значение EBuildPatchState::Paused
129   Возвращает true
```

<a id="sym-1497850"></a>

## BuildPatchServices::FBuildPatchProgress::GetPauseState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 133 · function

```
bool BuildPatchServices::FBuildPatchProgress::GetPauseState() const
```

AST · строки 133–137

```
135 Объявляет — FScopeLock ScopeLock(&ThreadLock);
136 Возвращает CurrentState == EBuildPatchState::Paused
```

<a id="sym-1497851"></a>

## BuildPatchServices::FBuildPatchProgress::WaitWhilePaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 139 · function

```
double BuildPatchServices::FBuildPatchProgress::WaitWhilePaused() const
```

AST · строки 139–151

```
142 Объявляет — const double PrePauseTime = FPlatformTime::Seconds();
143 Объявляет — double PostPauseTime = PrePauseTime;
144 Цикл с условием — while (GetPauseState())
146   Вызывает FPlatformProcess::Sleep(0.1f)
147   Записывает в PostPauseTime значение FPlatformTime::Seconds()
150 Возвращает PostPauseTime - PrePauseTime
```

<a id="sym-1497852"></a>

## BuildPatchServices::FBuildPatchProgress::SetIsDownloading

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 153 · function

```
void BuildPatchServices::FBuildPatchProgress::SetIsDownloading(bool bInIsDownloading)
```

AST · строки 153–161

```
155 Объявляет — FScopeLock ScopeLock(&ThreadLock);
156 Если (bIsDownloading != bInIsDownloading)
158   Записывает в bIsDownloading значение bInIsDownloading
159   Вызывает UpdateProgressInfo()
```

<a id="sym-1497853"></a>

## BuildPatchServices::FBuildPatchProgress::UpdateProgressInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 163 · function

```
void BuildPatchServices::FBuildPatchProgress::UpdateProgressInfo()
```

AST · строки 163–205

```
165 Объявляет — FScopeLock ScopeLock(&ThreadLock);
168 Если (bShouldAbort || CurrentState == EBuildPatchState::Paused)
170   Завершает вызов без значения
174 Записывает в CurrentState значение EBuildPatchState::NUM_PROGRESS_STATES
175 Записывает в CurrentProgress значение 0.0f
178 Цикл — for (uint32 idx = 0; idx < static_cast<uint32>(EBuildPatchState::NUM_PROGRESS_STATES); ++idx)
181   Если ((CurrentState == EBuildPatchState::NUM_PROGRESS_STATES) && StateProgressValues[idx] < 1.0f)
183     Записывает в CurrentState значение static_cast<EBuildPatchState>(idx)
187   Если (bCountsTowardsProgress[idx])
189     Объявляет — const float StateProgress = StateProgressValues[idx] * (StateProgressWeights[idx] / TotalWeight);
190     Обновляет CurrentProgress операцией += с StateProgress
191     Вызывает check(!FMath::IsNaN(CurrentProgress))
196 Записывает в CurrentProgress значение FMath::Clamp(CurrentProgress, 0.0f, 1.0f)
201 Если (CurrentState == EBuildPatchState::Downloading && !bIsDownloading)
203   Записывает в CurrentState значение EBuildPatchState::Installing
```

<a id="sym-1497854"></a>

## BuildPatchServices::FBuildPatchProgress::UpdateCachedValues

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.cpp, строка 207 · function

```
void BuildPatchServices::FBuildPatchProgress::UpdateCachedValues()
```

AST · строки 207–219

```
209 Записывает в TotalWeight значение 0.0f
210 Цикл — for (uint32 idx = 0; idx < static_cast<uint32>(EBuildPatchState::NUM_PROGRESS_STATES); ++idx)
212   Если (bCountsTowardsProgress[idx])
214     Обновляет TotalWeight операцией += с StateProgressWeights[idx]
218 Вызывает check(TotalWeight != 0.0f)
```

<a id="sym-1497855"></a>

## BuildPatchServices::FBuildPatchProgress::FBuildPatchProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 28 · prototype

```
BuildPatchServices::FBuildPatchProgress::FBuildPatchProgress()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497838)

Комментарий исходника

```
Default constructor
```

<a id="sym-1497856"></a>

## BuildPatchServices::FBuildPatchProgress::SetPaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 31 · prototype

```
void BuildPatchServices::FBuildPatchProgress::SetPaused(bool bIsPaused)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497839)

Комментарий исходника

```
IControllable interface begin.
```

<a id="sym-1497857"></a>

## BuildPatchServices::FBuildPatchProgress::Abort

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 32 · prototype

```
void BuildPatchServices::FBuildPatchProgress::Abort()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497840)

<a id="sym-1497858"></a>

## BuildPatchServices::FBuildPatchProgress::Reset

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 33 · prototype

```
void BuildPatchServices::FBuildPatchProgress::Reset()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497841)

<a id="sym-1497859"></a>

## BuildPatchServices::FBuildPatchProgress::SetStateProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 41 · prototype

```
void BuildPatchServices::FBuildPatchProgress::SetStateProgress(const EBuildPatchState & State,const float & Value)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497842)

Комментарий исходника

```
Sets the progress value for a particular state
@param State		The state to set progress for
@param Value		The progress value
```

<a id="sym-1497860"></a>

## BuildPatchServices::FBuildPatchProgress::SetStateWeight

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 48 · prototype

```
void BuildPatchServices::FBuildPatchProgress::SetStateWeight(const EBuildPatchState & State,const float & Value)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497843)

Комментарий исходника

```
Sets the progress weight for a particular state
@param State		The state to set weight for
@param Value		The weight value
```

<a id="sym-1497861"></a>

## BuildPatchServices::FBuildPatchProgress::GetState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 54 · prototype

```
EBuildPatchState BuildPatchServices::FBuildPatchProgress::GetState() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497844)

Комментарий исходника

```
Gets the current progress state
@return The current progress state
```

<a id="sym-1497862"></a>

## BuildPatchServices::FBuildPatchProgress::GetProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 60 · prototype

```
float BuildPatchServices::FBuildPatchProgress::GetProgress() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497845)

Комментарий исходника

```
Gets the current overall progress
@return The current progress value. Range 0 to 1. -1 indicates undetermined, i.e. show a marquee style bar.
```

<a id="sym-1497863"></a>

## BuildPatchServices::FBuildPatchProgress::GetProgressNoMarquee

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 66 · prototype

```
float BuildPatchServices::FBuildPatchProgress::GetProgressNoMarquee() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497846)

Комментарий исходника

```
Gets the current overall progress regardless of current state using marquee
@return The current progress value. Range 0 to 1.
```

<a id="sym-1497864"></a>

## BuildPatchServices::FBuildPatchProgress::GetStateProgress

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 73 · prototype

```
float BuildPatchServices::FBuildPatchProgress::GetStateProgress(const EBuildPatchState & State) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497847)

Комментарий исходника

```
Gets the progress value for a particular state
@param State		The state to get progress for
@return The state progress value. Range 0 to 1.
```

<a id="sym-1497865"></a>

## BuildPatchServices::FBuildPatchProgress::GetStateWeight

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 80 · prototype

```
float BuildPatchServices::FBuildPatchProgress::GetStateWeight(const EBuildPatchState & State) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497848)

Комментарий исходника

```
Gets the weight value for a particular state
@param State		The state to get weight for
@return The state weight value.
```

<a id="sym-1497866"></a>

## BuildPatchServices::FBuildPatchProgress::TogglePauseState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 86 · prototype

```
bool BuildPatchServices::FBuildPatchProgress::TogglePauseState()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497849)

Комментарий исходника

```
Toggles the pause state
@return Whether the current state is now paused
```

<a id="sym-1497867"></a>

## BuildPatchServices::FBuildPatchProgress::WaitWhilePaused

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 92 · prototype

```
double BuildPatchServices::FBuildPatchProgress::WaitWhilePaused() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497851)

Комментарий исходника

```
Blocks calling thread while the progress is paused
@return How long we paused for, in seconds
```

<a id="sym-1497868"></a>

## BuildPatchServices::FBuildPatchProgress::GetPauseState

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 98 · prototype

```
bool BuildPatchServices::FBuildPatchProgress::GetPauseState() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497850)

Комментарий исходника

```
Gets the pause state
@return Whether the current state is paused
```

<a id="sym-1497869"></a>

## BuildPatchServices::FBuildPatchProgress::SetIsDownloading

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 104 · prototype

```
void BuildPatchServices::FBuildPatchProgress::SetIsDownloading(bool bIsDownloading)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497852)

Комментарий исходника

```
Set the set state of whether the system is currently downloading data.
@param bIsDownloading	Whether the system is currently downloading data.
```

<a id="sym-1497870"></a>

## BuildPatchServices::FBuildPatchProgress::UpdateProgressInfo

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 111 · prototype

```
void BuildPatchServices::FBuildPatchProgress::UpdateProgressInfo()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497853)

Комментарий исходника

```
Updates the current state and progress values
```

<a id="sym-1497871"></a>

## BuildPatchServices::FBuildPatchProgress::UpdateCachedValues

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchProgress.h, строка 116 · prototype

```
void BuildPatchServices::FBuildPatchProgress::UpdateCachedValues()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497854)

Комментарий исходника

```
Updates the cached values
```

<a id="sym-1497872"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogBuildPatchServices)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1497873"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FBuildPatchServicesModule,BuildPatchServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1497874"></a>

## FBuildPatchServicesModule::StartupModule

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 43 · function

```
void FBuildPatchServicesModule::StartupModule()
```

AST · строки 43–103

```
46 Операция — static_assert(UE_ARRAY_COUNT(InstallErrorPrefixes::ErrorTypeStrings) == (uint64)EBuildPatchInstallError::InvalidOrMax, "Please add support for the extra values to the InstallErrorPrefixes::ErrorTypeStrings.");
47 Ветка препроцессора — #if UE_BUILD_DEBUG
48   Объявляет — TSet<FString> NoDupes;
49   Объявляет — bool bWasDupe = false;
50   Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(InstallErrorPrefixes::ErrorTypeStrings); ++Idx)
52     Вызывает NoDupes.Add(FString(InstallErrorPrefixes::ErrorTypeStrings[Idx]), &bWasDupe)
53     Вызывает check(bWasDupe == false)
58 Вызывает FRollingHashConst::Init()
60 Объявляет — const FBuildPatchServicesInitSettings& InitSettings = FBuildPatchServices::GetSettings();
62 Записывает в LocalMachineConfigFile значение FPaths::Combine(InitSettings.ApplicationSettingsDir, InitSettings.ProjectName, InitSettings.LocalMachineConfigFileName)
65 Вызывает FixupLegacyConfig()
68 Объявляет — bool bForceSkipPrereqsCmdline = FParse::Param(FCommandLine::Get(), TEXT("skipbuildpatchprereq"));
69 Объявляет — bool bForceSkipPrereqsConfig = false;
70 Вызывает GConfig->GetBool(TEXT("Portal.BuildPatch"), TEXT("skipbuildpatchprereq"), bForceSkipPrereqsConfig, GEngineIni)
72 Если (bForceSkipPrereqsCmdline)
74   Вызывает GLog->Log(TEXT("BuildPatchServicesModule: Setup to skip prerequisites install via commandline."))
77 Если (bForceSkipPrereqsConfig)
79   Вызывает GLog->Log( TEXT("BuildPatchServicesModule: Setup to skip prerequisites install via config."))
82 Записывает в bForceSkipPrereqs значение bForceSkipPrereqsCmdline || bForceSkipPrereqsConfig
85 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateRaw( this, &FBuildPatchServicesModule::Tick ) )
88 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FBuildPatchServicesModule::PreExit)
91 Вызывает check( CheckRollingHashAlgorithm() )
94 Вызывает FManifestData::Init()
97 Записывает в InstallerStartDelegate значение FBuildPatchInstallerDelegate::CreateLambda([this](const IBuildInstallerRef& StartedInstaller) { BuildPatchInstallers.Add(StaticCastSharedRef<FBuildPatchInstaller>(StartedInstaller)); BuildPatchInstallerInterfaces.Add(StartedInstaller); OnStartBuildInstallEvent.Broadcast(); })
```

<a id="sym-1497875"></a>

## FBuildPatchServicesModule::StartupModule::__anondd2c07440102

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 98 · function

```
FBuildPatchServicesModule::StartupModule::__anondd2c07440102(const IBuildInstallerRef& StartedInstaller)
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [this]
99 Вызывает BuildPatchInstallers.Add(StaticCastSharedRef<FBuildPatchInstaller>(StartedInstaller))
100 Вызывает BuildPatchInstallerInterfaces.Add(StartedInstaller)
101 Вызывает OnStartBuildInstallEvent.Broadcast()
```

<a id="sym-1497876"></a>

## FBuildPatchServicesModule::ShutdownModule

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 105 · function

```
void FBuildPatchServicesModule::ShutdownModule()
```

AST · строки 105–116

```
107 Вызывает GWarn->Logf( TEXT( "BuildPatchServicesModule: Shutting Down" ) )
109 Вызывает checkf(BuildPatchInstallers.Num() == 0, TEXT("BuildPatchServicesModule: FATAL ERROR: Core PreExit not called, or installer created during shutdown!"))
112 Вызывает GLog->Log(ELogVerbosity::VeryVerbose, TEXT( "BuildPatchServicesModule: Removing Ticker" ) )
113 Вызывает FTSTicker::RemoveTicker( TickDelegateHandle )
115 Вызывает GLog->Log(ELogVerbosity::VeryVerbose, TEXT( "BuildPatchServicesModule: Finished shutting down" ) )
```

<a id="sym-1497877"></a>

## FBuildPatchServicesModule::CreateBuildInstaller

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 118 · function

```
IBuildInstallerRef FBuildPatchServicesModule::CreateBuildInstaller(BuildPatchServices::FBuildInstallerConfiguration Configuration,FBuildPatchInstallerDelegate CompleteDelegate) const
```

AST · строки 118–130

```
121 Если (bForceSkipPrereqs)
123   Записывает в Configuration.bRunRequiredPrereqs значение false
125 Объявляет — TMap<FGuid, TArray<uint8>> InstallerSecrets = GetEncryptionSecrets();
126 Вызывает InstallerSecrets.Append(MoveTemp(Configuration.EncryptionSecrets))
127 Записывает в Configuration.EncryptionSecrets значение MoveTemp(InstallerSecrets)
128 Объявляет — FBuildPatchInstallerRef Installer = MakeShared<FBuildPatchInstaller>(MoveTemp(Configuration), AvailableInstallations, LocalMachineConfigFile, Analytics, InstallerStartDelegate, MoveTemp(CompleteDelegate));
129 Возвращает Installer
```

<a id="sym-1497878"></a>

## FBuildPatchServicesModule::CreateBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 132 · function

```
IBuildInstallerSharedContextRef FBuildPatchServicesModule::CreateBuildInstallerSharedContext(const TCHAR * DebugName) const
```

Возвращает результат BuildPatchServices::FBuildInstallerSharedContextFactory::Create с аргументами DebugName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает BuildPatchServices::FBuildInstallerSharedContextFactory::Create(DebugName)
```

<a id="sym-1497879"></a>

## FBuildPatchServicesModule::CreateBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 137 · function

```
IBuildStatisticsRef FBuildPatchServicesModule::CreateBuildStatistics(const IBuildInstallerRef & Installer) const
```

AST · строки 137–141

```
139 Вызывает checkSlow(IsInGameThread())
140 Возвращает MakeShareable(FBuildStatisticsFactory::Create(StaticCastSharedRef<FBuildPatchInstaller>(Installer)))
```

<a id="sym-1497880"></a>

## FBuildPatchServicesModule::CreateDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 143 · function

```
IDirectoryChunkerRef FBuildPatchServicesModule::CreateDirectoryChunker(BuildPatchServices::FDirectoryChunkerConfiguration Configuration) const
```

AST · строки 143–147

```
145 Объявляет — using namespace BuildPatchServices;
146 Возвращает MakeShareable(FDirectoryChunkerFactory::Create(MoveTemp(Configuration)))
```

<a id="sym-1497881"></a>

## FBuildPatchServicesModule::CreatePatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 149 · function

```
IPatchDataEnumerationRef FBuildPatchServicesModule::CreatePatchDataEnumeration(BuildPatchServices::FPatchDataEnumerationConfiguration Configuration) const
```

AST · строки 149–153

```
151 Объявляет — using namespace BuildPatchServices;
152 Возвращает MakeShareable(FPatchDataEnumerationFactory::Create(MoveTemp(Configuration)))
```

<a id="sym-1497882"></a>

## FBuildPatchServicesModule::CreateChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 155 · function

```
IChunkDeltaOptimiserRef FBuildPatchServicesModule::CreateChunkDeltaOptimiser(BuildPatchServices::FChunkDeltaOptimiserConfiguration Configuration) const
```

AST · строки 155–162

```
157 Объявляет — using namespace BuildPatchServices;
158 Объявляет — TMap<FGuid, TArray<uint8>> AllSecrets = GetEncryptionSecrets();
159 Вызывает AllSecrets.Append(MoveTemp(Configuration.EncryptionSecrets))
160 Записывает в Configuration.EncryptionSecrets значение MoveTemp(AllSecrets)
161 Возвращает MakeShareable(FChunkDeltaOptimiserFactory::Create(MoveTemp(Configuration)))
```

<a id="sym-1497883"></a>

## FBuildPatchServicesModule::CreateChunkHarvester

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 164 · function

```
IChunkHarvesterRef FBuildPatchServicesModule::CreateChunkHarvester(BuildPatchServices::FChunkHarvesterConfiguration Configuration) const
```

AST · строки 164–168

```
166 Объявляет — using namespace BuildPatchServices;
167 Возвращает MakeShareable(FChunkHarvesterFactory::Create(MoveTemp(Configuration)))
```

<a id="sym-1497884"></a>

## FBuildPatchServicesModule::DecryptManifestIfNecessary

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 170 · function

```
void FBuildPatchServicesModule::DecryptManifestIfNecessary(FBuildPatchAppManifest & Manifest) const
```

AST · строки 170–187

```
172 Объявляет — bool bIsManifestEncrypted = false;
173 Объявляет — const FGuid EncryptionSecretId = Manifest.GetEncryptionSecretId(&bIsManifestEncrypted);
174 Если (!bIsManifestEncrypted)
176   Завершает вызов без значения
179 Объявляет — const TOptional<TArray<uint8>> EncryptionSecret = FindEncryptionSecret(EncryptionSecretId);
180 Если (!EncryptionSecret.IsSet())
182   Завершает вызов без значения
185 Объявляет — const TMap<FGuid, TArray<uint8>> EncryptionSecrets = { {EncryptionSecretId, *EncryptionSecret} };
186 Вызывает Manifest.DecryptData(EncryptionSecrets)
```

<a id="sym-1497885"></a>

## FBuildPatchServicesModule::LoadManifestFromFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 189 · function

```
IBuildManifestPtr FBuildPatchServicesModule::LoadManifestFromFile(const FString & Filename)
```

AST · строки 189–202

```
191 Объявляет — FBuildPatchAppManifestRef Manifest = MakeShareable( new FBuildPatchAppManifest() );
192 Если ( Manifest->LoadFromFile( Filename ) )
194   Вызывает DecryptManifestIfNecessary(*Manifest)
195   Возвращает Manifest
197 Иначе
199   Вызывает GLog->Log(FString::Printf(TEXT("BuildPatchServicesModule: '%s' file is absent or can't be loaded."), *Filename))
200   Возвращает nullptr
```

<a id="sym-1497886"></a>

## FBuildPatchServicesModule::MakeManifestFromData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 204 · function

```
IBuildManifestPtr FBuildPatchServicesModule::MakeManifestFromData(const TArray<uint8> & ManifestData)
```

AST · строки 204–213

```
206 Объявляет — FBuildPatchAppManifestRef Manifest = MakeShareable(new FBuildPatchAppManifest());
207 Если (Manifest->DeserializeFromData(ManifestData))
209   Вызывает DecryptManifestIfNecessary(*Manifest)
210   Возвращает Manifest
212 Возвращает nullptr
```

<a id="sym-1497887"></a>

## FBuildPatchServicesModule::MakeManifestFromJSON

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 216 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS IBuildManifestPtr FBuildPatchServicesModule::MakeManifestFromJSON(const FString & ManifestJSON)
```

AST · строки 216–224

```
218 Объявляет — FBuildPatchAppManifestRef Manifest = MakeShareable( new FBuildPatchAppManifest() );
219 Если ( Manifest->DeserializeFromJSON( ManifestJSON ) )
221   Возвращает Manifest
223 Возвращает NULL
```

<a id="sym-1497888"></a>

## FBuildPatchServicesModule::SaveManifestToFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 227 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FBuildPatchServicesModule::SaveManifestToFile(const FString & Filename,IBuildManifestRef Manifest)
```

AST · строки 227–230

```
229 Возвращает StaticCastSharedRef<FBuildPatchAppManifest>(Manifest)->SaveToFile(Filename, Manifest->GetFeatureLevel())
```

<a id="sym-1497889"></a>

## FBuildPatchServicesModule::GetInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 232 · function

```
TSet<FString> FBuildPatchServicesModule::GetInstalledPrereqIds() const
```

AST · строки 232–237

```
234 Объявляет — const bool bAlwaysFlushChanges = true;
235 Объявляет — TUniquePtr<IMachineConfig> MachineConfig(FMachineConfigFactory::Create(LocalMachineConfigFile, bAlwaysFlushChanges));
236 Возвращает MachineConfig->LoadInstalledPrereqIds()
```

<a id="sym-1497890"></a>

## FBuildPatchServicesModule::GetInstallers

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 239 · function

```
const TArray<IBuildInstallerRef> & FBuildPatchServicesModule::GetInstallers() const
```

Границы Ctags · строки 239–243

```
241 Вызывает checkSlow(IsInGameThread())
242 Возвращает BuildPatchInstallerInterfaces
```

<a id="sym-1497891"></a>

## FBuildPatchServicesModule::Tick

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 245 · function

```
bool FBuildPatchServicesModule::Tick(float Delta)
```

AST · строки 245–272

```
247 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FBuildPatchServicesModule_Tick)
248 Вызывает checkSlow(IsInGameThread())
251 Цикл — for (auto InstallerIter = BuildPatchInstallers.CreateIterator(); InstallerIter; ++InstallerIter)
253   Объявляет — const FBuildPatchInstallerRef& Installer = *InstallerIter;
254   Если (!Installer->Tick())
256     Вызывает InstallerIter.RemoveCurrent()
261 Если (BuildPatchInstallers.Num() != BuildPatchInstallerInterfaces.Num())
263   Вызывает BuildPatchInstallerInterfaces.Empty(BuildPatchInstallers.Num())
264   Перебор — for (const FBuildPatchInstallerRef& Installer : BuildPatchInstallers)
266     Вызывает BuildPatchInstallerInterfaces.Add(Installer)
271 Возвращает true
```

<a id="sym-1497892"></a>

## FBuildPatchServicesModule::CompactifyCloudDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 274 · function

```
bool FBuildPatchServicesModule::CompactifyCloudDirectory(const BuildPatchServices::FCompactifyConfiguration & Configuration)
```

AST · строки 274–279

```
276 Объявляет — using namespace BuildPatchServices;
277 Объявляет — TUniquePtr<IPatchDataCompactifier> PatchDataCompactifier(FPatchDataCompactifierFactory::Create(Configuration));
278 Возвращает PatchDataCompactifier->Run()
```

<a id="sym-1497893"></a>

## FBuildPatchServicesModule::VerifyChunkData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 281 · function

```
bool FBuildPatchServicesModule::VerifyChunkData(const FString & SearchPath,const FString & OutputFile)
```

Возвращает результат FBuildVerifyChunkData::VerifyChunkData с аргументами SearchPath, OutputFile. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает FBuildVerifyChunkData::VerifyChunkData(SearchPath, OutputFile)
```

<a id="sym-1497894"></a>

## FBuildPatchServicesModule::PackageChunkData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 286 · function

```
bool FBuildPatchServicesModule::PackageChunkData(const BuildPatchServices::FPackageChunksConfiguration & Configuration)
```

AST · строки 286–291

```
288 Объявляет — using namespace BuildPatchServices;
289 Объявляет — TUniquePtr<IPackageChunks> PackageChunks(FPackageChunksFactory::Create(Configuration));
290 Возвращает PackageChunks->Run()
```

<a id="sym-1497895"></a>

## FBuildPatchServicesModule::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 293 · function

```
bool FBuildPatchServicesModule::MergeManifests(const FString & ManifestFilePathA,const FString & ManifestFilePathB,const FString & ManifestFilePathC,const FString & NewVersionString,const FString & SelectionDetailFilePath)
```

AST · строки 293–296

```
295 Возвращает FBuildMergeManifests::MergeManifests(ManifestFilePathA, ManifestFilePathB, ManifestFilePathC, NewVersionString, SelectionDetailFilePath, GetEncryptionSecrets())
```

<a id="sym-1497896"></a>

## FBuildPatchServicesModule::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 298 · function

```
IBuildManifestPtr FBuildPatchServicesModule::MergeManifests(const IBuildManifestRef & ManifestA,const IBuildManifestRef & ManifestB,const FString & NewVersionString,const TSet<FString> & FilesFromA,const TSet<FString> & FilesFromB)
```

Возвращает результат FBuildMergeManifests::MergeManifests с аргументами ManifestA, ManifestB, NewVersionString, FilesFromA, FilesFromB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает FBuildMergeManifests::MergeManifests(ManifestA, ManifestB, NewVersionString, FilesFromA, FilesFromB)
```

<a id="sym-1497897"></a>

## FBuildPatchServicesModule::DiffManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 303 · function

```
bool FBuildPatchServicesModule::DiffManifests(const BuildPatchServices::FDiffManifestsConfiguration & Configuration)
```

AST · строки 303–308

```
305 Объявляет — using namespace BuildPatchServices;
306 Объявляет — TUniquePtr<IDiffManifests> DiffManifests(FDiffManifestsFactory::Create(Configuration));
307 Возвращает DiffManifests->Run()
```

<a id="sym-1497898"></a>

## FBuildPatchServicesModule::OnStartBuildInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 310 · function

```
FBuildPatchServicesModule::FSimpleEvent & FBuildPatchServicesModule::OnStartBuildInstall()
```

Границы Ctags · строки 310–313

```
312 Возвращает OnStartBuildInstallEvent
```

<a id="sym-1497899"></a>

## FBuildPatchServicesModule::SetStagingDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 315 · function

```
void FBuildPatchServicesModule::SetStagingDirectory(const FString & StagingDir)
```

Выполняет присваивание StagingDirectory из StagingDir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в StagingDirectory значение StagingDir
```

<a id="sym-1497900"></a>

## FBuildPatchServicesModule::SetCloudDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 320 · function

```
void FBuildPatchServicesModule::SetCloudDirectory(FString CloudDir)
```

AST · строки 320–325

```
322 Объявляет — TArray<FString> CloudDirs;
323 Вызывает CloudDirs.Add(MoveTemp(CloudDir))
324 Вызывает SetCloudDirectories(MoveTemp(CloudDirs))
```

<a id="sym-1497901"></a>

## FBuildPatchServicesModule::SetCloudDirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 327 · function

```
void FBuildPatchServicesModule::SetCloudDirectories(TArray<FString> CloudDirs)
```

AST · строки 327–332

```
329 Вызывает check(IsInGameThread())
330 Записывает в CloudDirectories значение MoveTemp(CloudDirs)
331 Вызывает NormalizeCloudPaths(CloudDirectories)
```

<a id="sym-1497902"></a>

## FBuildPatchServicesModule::NormalizeCloudPaths

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 334 · function

```
void FBuildPatchServicesModule::NormalizeCloudPaths(TArray<FString> & InOutCloudPaths)
```

AST · строки 334–350

```
336 Перебор — for (FString& CloudPath : InOutCloudPaths)
341   Вызывает CloudPath.ReplaceInline(TEXT("\\"), TEXT("/"))
342   Объявляет — bool bIsNetworkPath = CloudPath.StartsWith(TEXT("//"));
343   Вызывает CloudPath.ReplaceInline(TEXT("://"), TEXT(":////"))
344   Вызывает CloudPath.ReplaceInline(TEXT("//"), TEXT("/"))
345   Если (bIsNetworkPath)
347     Вызывает CloudPath.InsertAt(0, TEXT("/"))
```

<a id="sym-1497903"></a>

## FBuildPatchServicesModule::SetBackupDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 352 · function

```
void FBuildPatchServicesModule::SetBackupDirectory(const FString & BackupDir)
```

Выполняет присваивание BackupDirectory из BackupDir. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в BackupDirectory значение BackupDir
```

<a id="sym-1497904"></a>

## FBuildPatchServicesModule::SetAnalyticsProvider

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 357 · function

```
void FBuildPatchServicesModule::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> InAnalyticsProvider)
```

Выполняет присваивание Analytics из InAnalyticsProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в Analytics значение InAnalyticsProvider
```

<a id="sym-1497905"></a>

## FBuildPatchServicesModule::RegisterAppInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 362 · function

```
void FBuildPatchServicesModule::RegisterAppInstallation(IBuildManifestRef AppManifest,FString AppInstallDirectory)
```

AST · строки 362–368

```
364 Вызывает FPaths::NormalizeDirectoryName(AppInstallDirectory)
365 Вызывает FPaths::CollapseRelativeDirectories(AppInstallDirectory)
366 Объявляет — FBuildPatchAppManifestRef InternalRef = StaticCastSharedRef<FBuildPatchAppManifest>(MoveTemp(AppManifest));
367 Вызывает AvailableInstallations.Add(MoveTemp(AppInstallDirectory), MoveTemp(InternalRef))
```

<a id="sym-1497906"></a>

## FBuildPatchServicesModule::UnregisterAppInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 370 · function

```
bool FBuildPatchServicesModule::UnregisterAppInstallation(FString AppInstallDirectory)
```

AST · строки 370–379

```
372 Вызывает FPaths::NormalizeDirectoryName(AppInstallDirectory)
373 Вызывает FPaths::CollapseRelativeDirectories(AppInstallDirectory)
374 Если (AvailableInstallations.Remove(AppInstallDirectory) > 0)
376   Возвращает true
378 Возвращает false
```

<a id="sym-1497907"></a>

## FBuildPatchServicesModule::RegisterEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 381 · function

```
void FBuildPatchServicesModule::RegisterEncryptionSecret(const FGuid & EncryptionSecretId,TArray<uint8> EncryptionSecretKey)
```

AST · строки 381–385

```
383 Объявляет — FScopeLock ScopeLock(&AvailableEncryptionSecretsCS);
384 Вызывает AvailableEncryptionSecrets.Add(EncryptionSecretId, MoveTemp(EncryptionSecretKey))
```

<a id="sym-1497908"></a>

## FBuildPatchServicesModule::UnregisterEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 387 · function

```
bool FBuildPatchServicesModule::UnregisterEncryptionSecret(const FGuid & EncryptionSecretId)
```

AST · строки 387–395

```
389 Объявляет — FScopeLock ScopeLock(&AvailableEncryptionSecretsCS);
390 Если (AvailableEncryptionSecrets.Remove(EncryptionSecretId) > 0)
392   Возвращает true
394 Возвращает false
```

<a id="sym-1497909"></a>

## FBuildPatchServicesModule::FindEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 397 · function

```
TOptional<TArray<uint8>> FBuildPatchServicesModule::FindEncryptionSecret(const FGuid & EncryptionSecretId) const
```

AST · строки 397–402

```
399 Объявляет — FScopeLock ScopeLock(&AvailableEncryptionSecretsCS);
400 Объявляет — const TArray<uint8>* EncryptionSecret = AvailableEncryptionSecrets.Find(EncryptionSecretId);
401 Возвращает EncryptionSecret ? TOptional<TArray<uint8>>{*EncryptionSecret} : TOptional<TArray<uint8>>{}
```

<a id="sym-1497910"></a>

## FBuildPatchServicesModule::GetEncryptionSecrets

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 404 · function

```
TMap<FGuid,TArray<uint8>> FBuildPatchServicesModule::GetEncryptionSecrets() const
```

AST · строки 404–408

```
406 Объявляет — FScopeLock ScopeLock(&AvailableEncryptionSecretsCS);
407 Возвращает AvailableEncryptionSecrets
```

<a id="sym-1497911"></a>

## FBuildPatchServicesModule::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 411 · function

```
bool FBuildPatchServicesModule::CreateRandomBytes(const TArrayView<uint8> OutData)
```

AST · строки 411–416

```
413 Объявляет — TUniquePtr<ICrypto> Crypto{ FCryptoFactory::Create() };
415 Возвращает Crypto->CreateRandomBytes(OutData)
```

<a id="sym-1497912"></a>

## FBuildPatchServicesModule::CancelAllInstallers

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 418 · function

```
void FBuildPatchServicesModule::CancelAllInstallers(bool WaitForThreads)
```

AST · строки 418–448

```
421 Объявляет — const bool bIsCalledFromMainThread = IsInGameThread();
422 Вызывает check(bIsCalledFromMainThread)
425 Цикл — for (auto InstallerIter = BuildPatchInstallers.CreateIterator(); InstallerIter; ++InstallerIter)
427   Объявляет — const FBuildPatchInstallerRef& Installer = *InstallerIter;
428   Вызывает Installer->CancelInstall()
431 Если (WaitForThreads)
433   Цикл с условием — while (BuildPatchInstallers.Num() > 0)
435     Вызывает FPlatformProcess::Sleep(1.0f / 60.0f)
436     Цикл — for (auto InstallerIter = BuildPatchInstallers.CreateIterator(); InstallerIter; ++InstallerIter)
438       Объявляет — const FBuildPatchInstallerRef& Installer = *InstallerIter;
439       Если (!Installer->Tick())
441         Вызывает InstallerIter.RemoveCurrent()
446 Вызывает BuildPatchInstallers.Empty()
447 Вызывает BuildPatchInstallerInterfaces.Empty()
```

<a id="sym-1497913"></a>

## FBuildPatchServicesModule::PreExit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 450 · function

```
void FBuildPatchServicesModule::PreExit()
```

AST · строки 450–461

```
453 Цикл — for (auto InstallerIter = BuildPatchInstallers.CreateIterator(); InstallerIter; ++InstallerIter)
455   Объявляет — const FBuildPatchInstallerRef& Installer = *InstallerIter;
456   Вызывает Installer->PreExit()
460 Вызывает Analytics.Reset()
```

<a id="sym-1497914"></a>

## FBuildPatchServicesModule::FixupLegacyConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 463 · function

```
void FBuildPatchServicesModule::FixupLegacyConfig()
```

AST · строки 463–495

```
466 Объявляет — TArray<FString> OldInstalledPrereqs;
467 Если (GConfig->GetArray(TEXT("Portal.BuildPatch"), TEXT("InstalledPrereqs"), OldInstalledPrereqs, GEngineIni) && OldInstalledPrereqs.Num() > 0)
469   Объявляет — bool bShouldSaveOut = false;
470   Объявляет — TArray<FString> InstalledPrereqs;
471   Если (GConfig->GetArray(TEXT("Portal.BuildPatch"), TEXT("InstalledPrereqs"), InstalledPrereqs, LocalMachineConfigFile) && InstalledPrereqs.Num() > 0)
474     Перебор — for (const FString& OldInstalledPrereq : OldInstalledPrereqs)
476       Объявляет — int32 PrevNum = InstalledPrereqs.Num();
477       Объявляет — bool bAlreadyInArray = InstalledPrereqs.AddUnique(OldInstalledPrereq) < PrevNum;
478       Записывает в bShouldSaveOut значение bShouldSaveOut || !bAlreadyInArray
481   Иначе
484     Записывает в InstalledPrereqs значение MoveTemp(OldInstalledPrereqs)
485     Записывает в bShouldSaveOut значение true
488   Если (bShouldSaveOut)
490     Вызывает GConfig->SetArray(TEXT("Portal.BuildPatch"), TEXT("InstalledPrereqs"), InstalledPrereqs, LocalMachineConfigFile)
493   Вызывает GConfig->RemoveKey(TEXT("Portal.BuildPatch"), TEXT("InstalledPrereqs"), GEngineIni)
```

<a id="sym-1497915"></a>

## FBuildPatchServicesModule::GetStagingDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 497 · function

```
const FString & FBuildPatchServicesModule::GetStagingDirectory()
```

Границы Ctags · строки 497–505

```
500 Если ( StagingDirectory.IsEmpty() )
502   Записывает в StagingDirectory значение FPaths::ProjectDir() + TEXT( "BuildStaging/" )
504 Возвращает StagingDirectory
```

<a id="sym-1497916"></a>

## FBuildPatchServicesModule::GetCloudDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 507 · function

```
FString FBuildPatchServicesModule::GetCloudDirectory(int32 CloudIdx)
```

AST · строки 507–520

```
509 Объявляет — FString RtnValue;
510 Если (CloudDirectories.Num())
512   Записывает в RtnValue значение CloudDirectories[CloudIdx % CloudDirectories.Num()]
514 Иначе
517   Записывает в RtnValue значение FPaths::CloudDir()
519 Возвращает RtnValue
```

<a id="sym-1497917"></a>

## FBuildPatchServicesModule::GetCloudDirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 522 · function

```
TArray<FString> FBuildPatchServicesModule::GetCloudDirectories()
```

AST · строки 522–535

```
524 Объявляет — TArray<FString> RtnValue;
525 Если (CloudDirectories.Num() > 0)
527   Записывает в RtnValue значение CloudDirectories
529 Иначе
532   Вызывает RtnValue.Add(GetCloudDirectory(0))
534 Возвращает RtnValue
```

<a id="sym-1497918"></a>

## FBuildPatchServicesModule::GetBackupDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.cpp, строка 537 · function

```
const FString & FBuildPatchServicesModule::GetBackupDirectory()
```

Границы Ctags · строки 537–541

```
540 Возвращает BackupDirectory
```

<a id="sym-1497919"></a>

## FBuildPatchServicesModule::StartupModule

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 34 · prototype

```
void FBuildPatchServicesModule::StartupModule()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497874)

Комментарий исходника

```
IModuleInterface interface begin.
```

<a id="sym-1497920"></a>

## FBuildPatchServicesModule::ShutdownModule

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 35 · prototype

```
void FBuildPatchServicesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497876)

<a id="sym-1497921"></a>

## FBuildPatchServicesModule::CreateBuildInstaller

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 39 · prototype

```
IBuildInstallerRef FBuildPatchServicesModule::CreateBuildInstaller(BuildPatchServices::FBuildInstallerConfiguration Configuration,FBuildPatchInstallerDelegate OnComplete) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497877)

Комментарий исходника

```
IBuildPatchServicesModule interface begin.
```

<a id="sym-1497922"></a>

## FBuildPatchServicesModule::CreateBuildInstallerSharedContext

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 40 · prototype

```
IBuildInstallerSharedContextRef FBuildPatchServicesModule::CreateBuildInstallerSharedContext(const TCHAR * DebugName) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497878)

<a id="sym-1497923"></a>

## FBuildPatchServicesModule::CreateBuildStatistics

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 41 · prototype

```
BuildPatchServices::IBuildStatisticsRef FBuildPatchServicesModule::CreateBuildStatistics(const IBuildInstallerRef & Installer) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497879)

<a id="sym-1497924"></a>

## FBuildPatchServicesModule::CreateDirectoryChunker

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 42 · prototype

```
BuildPatchServices::IDirectoryChunkerRef FBuildPatchServicesModule::CreateDirectoryChunker(BuildPatchServices::FDirectoryChunkerConfiguration Configuration) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497880)

<a id="sym-1497925"></a>

## FBuildPatchServicesModule::CreatePatchDataEnumeration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 43 · prototype

```
BuildPatchServices::IPatchDataEnumerationRef FBuildPatchServicesModule::CreatePatchDataEnumeration(BuildPatchServices::FPatchDataEnumerationConfiguration Configuration) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497881)

<a id="sym-1497926"></a>

## FBuildPatchServicesModule::CreateChunkDeltaOptimiser

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 44 · prototype

```
BuildPatchServices::IChunkDeltaOptimiserRef FBuildPatchServicesModule::CreateChunkDeltaOptimiser(BuildPatchServices::FChunkDeltaOptimiserConfiguration Configuration) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497882)

<a id="sym-1497927"></a>

## FBuildPatchServicesModule::CreateChunkHarvester

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 45 · prototype

```
BuildPatchServices::IChunkHarvesterRef FBuildPatchServicesModule::CreateChunkHarvester(BuildPatchServices::FChunkHarvesterConfiguration Configuration) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497883)

<a id="sym-1497928"></a>

## FBuildPatchServicesModule::LoadManifestFromFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 46 · prototype

```
IBuildManifestPtr FBuildPatchServicesModule::LoadManifestFromFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497885)

<a id="sym-1497929"></a>

## FBuildPatchServicesModule::MakeManifestFromData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 47 · prototype

```
IBuildManifestPtr FBuildPatchServicesModule::MakeManifestFromData(const TArray<uint8> & ManifestData)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497886)

<a id="sym-1497930"></a>

## FBuildPatchServicesModule::SaveManifestToFile

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 48 · prototype

```
bool FBuildPatchServicesModule::SaveManifestToFile(const FString & Filename,IBuildManifestRef Manifest)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497888)

<a id="sym-1497931"></a>

## FBuildPatchServicesModule::GetInstalledPrereqIds

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 49 · prototype

```
TSet<FString> FBuildPatchServicesModule::GetInstalledPrereqIds() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497889)

<a id="sym-1497932"></a>

## FBuildPatchServicesModule::GetInstallers

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 50 · prototype

```
const TArray<IBuildInstallerRef> & FBuildPatchServicesModule::GetInstallers() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497890)

<a id="sym-1497933"></a>

## FBuildPatchServicesModule::SetStagingDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 51 · prototype

```
void FBuildPatchServicesModule::SetStagingDirectory(const FString & StagingDir)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497899)

<a id="sym-1497934"></a>

## FBuildPatchServicesModule::SetCloudDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 52 · prototype

```
void FBuildPatchServicesModule::SetCloudDirectory(FString CloudDir)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497900)

<a id="sym-1497935"></a>

## FBuildPatchServicesModule::SetCloudDirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 53 · prototype

```
void FBuildPatchServicesModule::SetCloudDirectories(TArray<FString> CloudDirs)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497901)

<a id="sym-1497936"></a>

## FBuildPatchServicesModule::SetBackupDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 54 · prototype

```
void FBuildPatchServicesModule::SetBackupDirectory(const FString & BackupDir)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497903)

<a id="sym-1497937"></a>

## FBuildPatchServicesModule::SetAnalyticsProvider

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 55 · prototype

```
void FBuildPatchServicesModule::SetAnalyticsProvider(TSharedPtr<IAnalyticsProvider> AnalyticsProvider)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497904)

<a id="sym-1497938"></a>

## FBuildPatchServicesModule::RegisterAppInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 56 · prototype

```
void FBuildPatchServicesModule::RegisterAppInstallation(IBuildManifestRef AppManifest,const FString AppInstallDirectory)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497905)

<a id="sym-1497939"></a>

## FBuildPatchServicesModule::UnregisterAppInstallation

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 57 · prototype

```
bool FBuildPatchServicesModule::UnregisterAppInstallation(const FString AppInstallDirectory)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497906)

<a id="sym-1497940"></a>

## FBuildPatchServicesModule::RegisterEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 58 · prototype

```
void FBuildPatchServicesModule::RegisterEncryptionSecret(const FGuid & EncryptionSecretId,TArray<uint8> EncryptionSecretKey)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497907)

<a id="sym-1497941"></a>

## FBuildPatchServicesModule::UnregisterEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 59 · prototype

```
bool FBuildPatchServicesModule::UnregisterEncryptionSecret(const FGuid & EncryptionSecretId)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497908)

<a id="sym-1497942"></a>

## FBuildPatchServicesModule::CreateRandomBytes

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 60 · prototype

```
bool FBuildPatchServicesModule::CreateRandomBytes(const TArrayView<uint8> OutData)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497911)

<a id="sym-1497943"></a>

## FBuildPatchServicesModule::CancelAllInstallers

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 61 · prototype

```
void FBuildPatchServicesModule::CancelAllInstallers(bool WaitForThreads)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497912)

<a id="sym-1497944"></a>

## FBuildPatchServicesModule::CompactifyCloudDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 62 · prototype

```
bool FBuildPatchServicesModule::CompactifyCloudDirectory(const BuildPatchServices::FCompactifyConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497892)

<a id="sym-1497945"></a>

## FBuildPatchServicesModule::VerifyChunkData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 63 · prototype

```
bool FBuildPatchServicesModule::VerifyChunkData(const FString & SearchPath,const FString & OutputFile)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497893)

<a id="sym-1497946"></a>

## FBuildPatchServicesModule::PackageChunkData

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 64 · prototype

```
bool FBuildPatchServicesModule::PackageChunkData(const BuildPatchServices::FPackageChunksConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497894)

<a id="sym-1497947"></a>

## FBuildPatchServicesModule::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 65 · prototype

```
bool FBuildPatchServicesModule::MergeManifests(const FString & ManifestFilePathA,const FString & ManifestFilePathB,const FString & ManifestFilePathC,const FString & NewVersionString,const FString & SelectionDetailFilePath)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497895)

<a id="sym-1497948"></a>

## FBuildPatchServicesModule::MergeManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 66 · prototype

```
IBuildManifestPtr FBuildPatchServicesModule::MergeManifests(const IBuildManifestRef & ManifestA,const IBuildManifestRef & ManifestB,const FString & NewVersionString,const TSet<FString> & FilesFromA,const TSet<FString> & FilesFromB)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497896)

<a id="sym-1497949"></a>

## FBuildPatchServicesModule::DiffManifests

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 67 · prototype

```
bool FBuildPatchServicesModule::DiffManifests(const BuildPatchServices::FDiffManifestsConfiguration & Configuration)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497897)

<a id="sym-1497950"></a>

## FBuildPatchServicesModule::OnStartBuildInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 68 · prototype

```
FSimpleEvent & FBuildPatchServicesModule::OnStartBuildInstall()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497898)

<a id="sym-1497951"></a>

## FBuildPatchServicesModule::MakeManifestFromJSON

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 69 · prototype

```
IBuildManifestPtr FBuildPatchServicesModule::MakeManifestFromJSON(const FString & ManifestJSON)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497887)

<a id="sym-1497952"></a>

## FBuildPatchServicesModule::GetStagingDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 76 · prototype

```
const FString & FBuildPatchServicesModule::GetStagingDirectory()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497915)

Комментарий исходника

```
Gets the directory used for staging intermediate files.
@return	The staging directory
```

<a id="sym-1497953"></a>

## FBuildPatchServicesModule::GetCloudDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 83 · prototype

```
FString FBuildPatchServicesModule::GetCloudDirectory(int32 CloudIdx=0)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497916)

Комментарий исходника

```
Gets the cloud directory where chunks and manifests will be pulled from.
@param CloudIdx    Optional override for which cloud directory to get. This value will wrap within the range of available cloud directories.
@return	The cloud directory
```

<a id="sym-1497954"></a>

## FBuildPatchServicesModule::GetCloudDirectories

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 89 · prototype

```
TArray<FString> FBuildPatchServicesModule::GetCloudDirectories()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497917)

Комментарий исходника

```
Gets the cloud directories where chunks and manifests will be pulled from.
@return	The cloud directories
```

<a id="sym-1497955"></a>

## FBuildPatchServicesModule::GetBackupDirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 95 · prototype

```
const FString & FBuildPatchServicesModule::GetBackupDirectory()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497918)

Комментарий исходника

```
Gets the backup directory for saving files clobbered by repair/patch.
@return	The backup directory
```

<a id="sym-1497956"></a>

## FBuildPatchServicesModule::Tick

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 103 · prototype

```
bool FBuildPatchServicesModule::Tick(float Delta)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497891)

Комментарий исходника

```
Tick function to monitor installers for completion, so that we can call delegates on the main thread
@param		Delta	Time since last tick
@return	Whether to continue ticking
```

<a id="sym-1497957"></a>

## FBuildPatchServicesModule::PreExit

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 108 · prototype

```
void FBuildPatchServicesModule::PreExit()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497913)

Комментарий исходника

```
This will get called when core PreExits. Make sure any running installers are canceled out.
```

<a id="sym-1497958"></a>

## FBuildPatchServicesModule::FixupLegacyConfig

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 113 · prototype

```
void FBuildPatchServicesModule::FixupLegacyConfig()
```

[Разбор связанной реализации](symbols-1498.md#sym-1497914)

Комментарий исходника

```
Called during init to perform any fix up required to new configuration.
```

<a id="sym-1497959"></a>

## FBuildPatchServicesModule::NormalizeCloudPaths

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 118 · prototype

```
void FBuildPatchServicesModule::NormalizeCloudPaths(TArray<FString> & InOutCloudPaths)
```

[Разбор связанной реализации](symbols-1498.md#sym-1497902)

Комментарий исходника

```
Helper function to normalize the provided directory list.
```

<a id="sym-1497960"></a>

## FBuildPatchServicesModule::FindEncryptionSecret

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 121 · prototype

```
TOptional<TArray<uint8>> FBuildPatchServicesModule::FindEncryptionSecret(const FGuid & EncryptionSecretId) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497909)

Комментарий исходника

```
Get the encryption secret by the specified secret ID.
```

<a id="sym-1497961"></a>

## FBuildPatchServicesModule::GetEncryptionSecrets

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 124 · prototype

```
TMap<FGuid,TArray<uint8>> FBuildPatchServicesModule::GetEncryptionSecrets() const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497910)

Комментарий исходника

```
Get all registered encryption secrets.
```

<a id="sym-1497962"></a>

## FBuildPatchServicesModule::DecryptManifestIfNecessary

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesModule.h, строка 127 · prototype

```
void FBuildPatchServicesModule::DecryptManifestIfNecessary(FBuildPatchAppManifest & Manifest) const
```

[Разбор связанной реализации](symbols-1498.md#sym-1497884)

Комментарий исходника

```
Decrypt manifest when the manifest's encryption secret is available
```

<a id="sym-1497963"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchServicesPrivate.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBuildPatchServices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1497964"></a>

## BuildPatchServices::FBuildPatchServicesInitSettings::FBuildPatchServicesInitSettings

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 10 · function

```
BuildPatchServices::FBuildPatchServicesInitSettings::FBuildPatchServicesInitSettings()
```

AST · строки 10–15

```
11 Инициализирует — : ApplicationSettingsDir(FPlatformProcess::ApplicationSettingsDir()) , ProjectName(FApp::GetProjectName()) , LocalMachineConfigFileName(TEXT("BuildPatchServicesLocal.ini"))
14 Пустое тело функции.
```

<a id="sym-1497965"></a>

## BuildPatchServices::FInstallerAction::MakeInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 28 · function

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeInstall(const IBuildManifestRef & Manifest,TSet<FString> InstallTags,FString InstallSubdirectory,FString CloudSubdirectory)
```

AST · строки 28–37

```
30 Объявляет — FInstallerAction InstallerAction;
31 Записывает в InstallerAction.InstallManifest значение Manifest
32 Записывает в InstallerAction.InstallTags значение MoveTemp(InstallTags)
33 Записывает в InstallerAction.InstallSubdirectory значение MoveTemp(InstallSubdirectory)
34 Записывает в InstallerAction.CloudSubdirectory значение MoveTemp(CloudSubdirectory)
35 Записывает в InstallerAction.ActionIntent значение EInstallActionIntent::Install
36 Возвращает InstallerAction
```

<a id="sym-1497966"></a>

## BuildPatchServices::FInstallerAction::MakeUpdate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 39 · function

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeUpdate(const IBuildManifestRef & CurrentManifest,const IBuildManifestRef & InstallManifest,TSet<FString> InstallTags,FString InstallSubdirectory,FString CloudSubdirectory)
```

AST · строки 39–49

```
41 Объявляет — FInstallerAction InstallerAction;
42 Записывает в InstallerAction.CurrentManifest значение CurrentManifest
43 Записывает в InstallerAction.InstallManifest значение InstallManifest
44 Записывает в InstallerAction.InstallTags значение MoveTemp(InstallTags)
45 Записывает в InstallerAction.InstallSubdirectory значение MoveTemp(InstallSubdirectory)
46 Записывает в InstallerAction.CloudSubdirectory значение MoveTemp(CloudSubdirectory)
47 Записывает в InstallerAction.ActionIntent значение EInstallActionIntent::Update
48 Возвращает InstallerAction
```

<a id="sym-1497967"></a>

## BuildPatchServices::FInstallerAction::MakeRepair

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 51 · function

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeRepair(const IBuildManifestRef & Manifest,TSet<FString> InstallTags,FString InstallSubdirectory,FString CloudSubdirectory)
```

AST · строки 51–61

```
53 Объявляет — FInstallerAction InstallerAction;
54 Записывает в InstallerAction.CurrentManifest значение Manifest
55 Записывает в InstallerAction.InstallManifest значение Manifest
56 Записывает в InstallerAction.InstallTags значение MoveTemp(InstallTags)
57 Записывает в InstallerAction.InstallSubdirectory значение MoveTemp(InstallSubdirectory)
58 Записывает в InstallerAction.CloudSubdirectory значение MoveTemp(CloudSubdirectory)
59 Записывает в InstallerAction.ActionIntent значение EInstallActionIntent::Repair
60 Возвращает InstallerAction
```

<a id="sym-1497968"></a>

## BuildPatchServices::FInstallerAction::MakeVerifyOnly

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 63 · function

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeVerifyOnly(const IBuildManifestRef & Manifest,TSet<FString> InstallTags,FString InstallSubdirectory,FString CloudSubdirectory)
```

AST · строки 63–73

```
65 Объявляет — FInstallerAction InstallerAction;
66 Записывает в InstallerAction.CurrentManifest значение Manifest
67 Записывает в InstallerAction.InstallManifest значение Manifest
68 Записывает в InstallerAction.InstallTags значение MoveTemp(InstallTags)
69 Записывает в InstallerAction.InstallSubdirectory значение MoveTemp(InstallSubdirectory)
70 Записывает в InstallerAction.CloudSubdirectory значение MoveTemp(CloudSubdirectory)
71 Записывает в InstallerAction.ActionIntent значение EInstallActionIntent::VerifyOnly
72 Возвращает InstallerAction
```

<a id="sym-1497969"></a>

## BuildPatchServices::FInstallerAction::MakeUninstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 75 · function

```
FInstallerAction BuildPatchServices::FInstallerAction::MakeUninstall(const IBuildManifestRef & Manifest,FString InstallSubdirectory,FString CloudSubdirectory)
```

AST · строки 75–83

```
77 Объявляет — FInstallerAction InstallerAction;
78 Записывает в InstallerAction.CurrentManifest значение Manifest
79 Записывает в InstallerAction.InstallSubdirectory значение MoveTemp(InstallSubdirectory)
80 Записывает в InstallerAction.CloudSubdirectory значение MoveTemp(CloudSubdirectory)
81 Записывает в InstallerAction.ActionIntent значение EInstallActionIntent::Uninstall
82 Возвращает InstallerAction
```

<a id="sym-1497970"></a>

## BuildPatchServices::FInstallerAction::FInstallerAction

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 85 · function

```
BuildPatchServices::FInstallerAction::FInstallerAction()
```

AST · строки 85–88

```
86 Инициализирует — : ActionIntent(EInstallActionIntent::Invalid)
87 Пустое тело функции.
```

<a id="sym-1497971"></a>

## BuildPatchServices::FInstallerAction::IsInstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 90 · function

```
bool BuildPatchServices::FInstallerAction::IsInstall() const
```

Результат определяет оператор == для левого операнда ActionIntent и правого операнда EInstallActionIntent::Install.

AST · строки 90–93

```
92 Возвращает ActionIntent == EInstallActionIntent::Install
```

<a id="sym-1497972"></a>

## BuildPatchServices::FInstallerAction::IsUpdate

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 95 · function

```
bool BuildPatchServices::FInstallerAction::IsUpdate() const
```

Результат определяет оператор == для левого операнда ActionIntent и правого операнда EInstallActionIntent::Update.

AST · строки 95–98

```
97 Возвращает ActionIntent == EInstallActionIntent::Update
```

<a id="sym-1497973"></a>

## BuildPatchServices::FInstallerAction::IsRepair

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 100 · function

```
bool BuildPatchServices::FInstallerAction::IsRepair() const
```

Результат определяет оператор == для левого операнда ActionIntent и правого операнда EInstallActionIntent::Repair.

AST · строки 100–103

```
102 Возвращает ActionIntent == EInstallActionIntent::Repair
```

<a id="sym-1497974"></a>

## BuildPatchServices::FInstallerAction::IsVerifyOnly

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 105 · function

```
bool BuildPatchServices::FInstallerAction::IsVerifyOnly() const
```

Результат определяет оператор == для левого операнда ActionIntent и правого операнда EInstallActionIntent::VerifyOnly.

AST · строки 105–108

```
107 Возвращает ActionIntent == EInstallActionIntent::VerifyOnly
```

<a id="sym-1497975"></a>

## BuildPatchServices::FInstallerAction::IsUninstall

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 110 · function

```
bool BuildPatchServices::FInstallerAction::IsUninstall() const
```

Результат определяет оператор == для левого операнда ActionIntent и правого операнда EInstallActionIntent::Uninstall.

AST · строки 110–113

```
112 Возвращает ActionIntent == EInstallActionIntent::Uninstall
```

<a id="sym-1497976"></a>

## BuildPatchServices::FInstallerAction::GetInstallTags

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 115 · function

```
const TSet<FString> & BuildPatchServices::FInstallerAction::GetInstallTags() const
```

Границы Ctags · строки 115–118

```
117 Возвращает InstallTags
```

<a id="sym-1497977"></a>

## BuildPatchServices::FInstallerAction::GetInstallSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 120 · function

```
const FString & BuildPatchServices::FInstallerAction::GetInstallSubdirectory() const
```

Границы Ctags · строки 120–123

```
122 Возвращает InstallSubdirectory
```

<a id="sym-1497978"></a>

## BuildPatchServices::FInstallerAction::GetCloudSubdirectory

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 125 · function

```
const FString & BuildPatchServices::FInstallerAction::GetCloudSubdirectory() const
```

Границы Ctags · строки 125–128

```
127 Возвращает CloudSubdirectory
```

<a id="sym-1497979"></a>

## BuildPatchServices::FInstallerAction::GetInstallManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 130 · function

```
IBuildManifestRef BuildPatchServices::FInstallerAction::GetInstallManifest() const
```

Возвращает результат InstallManifest.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает InstallManifest.ToSharedRef()
```

<a id="sym-1497980"></a>

## BuildPatchServices::FInstallerAction::GetCurrentManifest

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 135 · function

```
IBuildManifestRef BuildPatchServices::FInstallerAction::GetCurrentManifest() const
```

Возвращает результат CurrentManifest.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает CurrentManifest.ToSharedRef()
```

<a id="sym-1497981"></a>

## BuildPatchServices::FBuildInstallerConfiguration::FBuildInstallerConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 140 · function

```
BuildPatchServices::FBuildInstallerConfiguration::FBuildInstallerConfiguration(TArray<FInstallerAction> InInstallerActions)
```

AST · строки 140–143

```
141 Инициализирует — : InstallerActions(MoveTemp(InInstallerActions))
142 Пустое тело функции.
```

<a id="sym-1497982"></a>

## BuildPatchServices::FChunkDeltaOptimiserConfiguration::FChunkDeltaOptimiserConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 145 · function

```
BuildPatchServices::FChunkDeltaOptimiserConfiguration::FChunkDeltaOptimiserConfiguration()
```

AST · строки 145–150

```
146 Инициализирует — : ScanWindowSize(8191) , OutputChunkSize(1024 * 1024) , bResaveExistingChunks(false)
149 Пустое тело функции.
```

<a id="sym-1497983"></a>

## BuildPatchServices::FPatchDataEnumerationConfiguration::FPatchDataEnumerationConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 152 · function

```
BuildPatchServices::FPatchDataEnumerationConfiguration::FPatchDataEnumerationConfiguration()
```

AST · строки 152–155

```
153 Инициализирует — : bIncludeSizes(false)
154 Пустое тело функции.
```

<a id="sym-1497984"></a>

## BuildPatchServices::FCompactifyConfiguration::FCompactifyConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 157 · function

```
BuildPatchServices::FCompactifyConfiguration::FCompactifyConfiguration()
```

AST · строки 157–161

```
158 Инициализирует — : DataAgeThreshold(7.0f) , bRunPreview(true)
160 Пустое тело функции.
```

<a id="sym-1497985"></a>

## BuildPatchServices::FPackageChunksConfiguration::FPackageChunksConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 163 · function

```
BuildPatchServices::FPackageChunksConfiguration::FPackageChunksConfiguration()
```

AST · строки 163–167

```
164 Инициализирует — : FeatureLevel(EFeatureLevel::Latest) , MaxOutputFileSize(TNumericLimits<uint64>::Max())
166 Пустое тело функции.
```

<a id="sym-1497986"></a>

## BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 169 · function

```
BuildPatchServices::FInstallerConfiguration::FInstallerConfiguration(const IBuildManifestRef & InInstallManifest)
```

AST · строки 169–172

```
170 Инициализирует — : InstallManifest(InInstallManifest)
171 Пустое тело функции.
```

<a id="sym-1497987"></a>

## BuildPatchServices::FChunkHarvesterConfiguration::FChunkHarvesterConfiguration

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchSettings.cpp, строка 174 · function

```
BuildPatchServices::FChunkHarvesterConfiguration::FChunkHarvesterConfiguration()
```

AST · строки 174–178

```
175 Инициализирует — : FeatureLevelOverride(EFeatureLevel::Invalid) , bResaveExistingChunks(false)
177 Пустое тело функции.
```

<a id="sym-1497988"></a>

## BuildPatchServices::StateToText

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchState.cpp, строка 8 · function

```
const FText & BuildPatchServices::StateToText(const BuildPatchServices::EBuildPatchState & State)
```

Границы Ctags · строки 8–51

```
11 Объявляет — static const FText Queued = LOCTEXT("EBuildPatchProgress_Queued", "Queued");
12 Объявляет — static const FText Initializing = LOCTEXT("EBuildPatchProgress_Initialising", "Initializing");
13 Объявляет — static const FText Resuming = LOCTEXT("EBuildPatchProgress_Resuming", "Resuming");
14 Объявляет — static const FText Downloading = LOCTEXT("EBuildPatchProgress_Downloading", "Downloading");
15 Объявляет — static const FText Installing = LOCTEXT("EBuildPatchProgress_Installing", "Installing");
16 Объявляет — static const FText BuildVerification = LOCTEXT("EBuildPatchProgress_BuildVerification", "Verifying");
17 Объявляет — static const FText CleanUp = LOCTEXT("EBuildPatchProgress_CleanUp", "Cleaning up");
18 Объявляет — static const FText PrerequisitesInstall = LOCTEXT("EBuildPatchProgress_PrerequisitesInstall", "Prerequisites");
19 Объявляет — static const FText Completed = LOCTEXT("EBuildPatchProgress_Complete", "Complete");
20 Объявляет — static const FText Paused = LOCTEXT("EBuildPatchProgress_Paused", "Paused");
21 Объявляет — static const FText Empty = FText::GetEmpty();
23 Выбор ветви — switch (State)
25   Ветка BuildPatchServices::EBuildPatchState::Queued
26     Возвращает Queued
27   Ветка BuildPatchServices::EBuildPatchState::Initializing
28     Возвращает Initializing
29   Ветка BuildPatchServices::EBuildPatchState::Resuming
30     Возвращает Resuming
31   Ветка BuildPatchServices::EBuildPatchState::Downloading
32     Возвращает Downloading
33   Ветка BuildPatchServices::EBuildPatchState::Installing
34   Ветка BuildPatchServices::EBuildPatchState::RunningCustomUninstallAction
35   Ветка BuildPatchServices::EBuildPatchState::MovingToInstall
36   Ветка BuildPatchServices::EBuildPatchState::SettingAttributes
37     Возвращает Installing
38   Ветка BuildPatchServices::EBuildPatchState::BuildVerification
39     Возвращает BuildVerification
40   Ветка BuildPatchServices::EBuildPatchState::CleanUp
41     Возвращает CleanUp
42   Ветка BuildPatchServices::EBuildPatchState::PrerequisitesInstall
43     Возвращает PrerequisitesInstall
44   Ветка BuildPatchServices::EBuildPatchState::Completed
45     Возвращает Completed
46   Ветка BuildPatchServices::EBuildPatchState::Paused
47     Возвращает Paused
48   Ветка default
49     Возвращает Empty
```

<a id="sym-1497989"></a>

## BuildPatchUtils::B64UriSafe

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 19 · function

```
void BuildPatchUtils::B64UriSafe(FString & B64)
```

AST · строки 19–26

```
22 Вызывает B64.ReplaceInline(TEXT("+"), TEXT("-"), ESearchCase::CaseSensitive)
23 Вызывает B64.ReplaceInline(TEXT("/"), TEXT("_"), ESearchCase::CaseSensitive)
25 Вызывает B64.ReplaceInline(TEXT("="), TEXT(""), ESearchCase::CaseSensitive)
```

<a id="sym-1497990"></a>

## BuildPatchUtils::ToMiniUriString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 28 · function

```
FString BuildPatchUtils::ToMiniUriString(const FGuid & Val)
```

AST · строки 28–33

```
30 Объявляет — FString Mini = FBase64::Encode((uint8*)&Val, sizeof(Val));
31 Вызывает B64UriSafe(Mini)
32 Возвращает Mini
```

<a id="sym-1497991"></a>

## BuildPatchUtils::FromMiniUriString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 35 · function

```
bool BuildPatchUtils::FromMiniUriString(const FString & String,FGuid & Val)
```

AST · строки 35–44

```
37 Если (String.Len() == 22)
39   Объявляет — FString Mini = String.Replace(TEXT("-"), TEXT("+"), ESearchCase::CaseSensitive) .Replace(TEXT("_"), TEXT("/"), ESearchCase::CaseSensitive);
41   Возвращает FBase64::Decode(Mini.GetCharArray().GetData(), 22, (uint8*)&Val)
43 Возвращает false
```

<a id="sym-1497992"></a>

## BuildPatchUtils::ToMiniUriString

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 46 · function

```
FString BuildPatchUtils::ToMiniUriString(const uint64 & Val)
```

AST · строки 46–51

```
48 Объявляет — FString Mini = FBase64::Encode((uint8*)&Val, sizeof(Val));
49 Вызывает B64UriSafe(Mini)
50 Возвращает Mini
```

<a id="sym-1497993"></a>

## BuildPatchUtils::DataIdToGroupId

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 53 · function

```
int32 BuildPatchUtils::DataIdToGroupId(const FGuid & DataId)
```

AST · строки 53–56

```
55 Возвращает FCrc::MemCrc32(&DataId, sizeof(FGuid)) % 100
```

<a id="sym-1497994"></a>

## BuildPatchUtils::GetChunkNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 58 · function

```
FString BuildPatchUtils::GetChunkNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const FGuid & ChunkId,const uint64 & RollingHash,const FGuid & EncryptionSecretId)
```

AST · строки 58–73

```
60 Если (FeatureLevel < EFeatureLevel::DataFileRenames)
62   Возвращает FBuildPatchUtils::GetChunkOldFilename(ChunkId)
64 Иначе
64   Если (FeatureLevel < EFeatureLevel::ChunksStoredBySecret)
66     Возвращает FString::Printf(TEXT("%s/%02d/%016llX_%s.chunk"), ManifestVersionHelpers::GetChunkSubdir(FeatureLevel), DataIdToGroupId(ChunkId), RollingHash, *ChunkId.ToString())
68   Иначе
70     Объявляет — const FString SecretPathComponent = EncryptionSecretId.IsValid() ? ToMiniUriString(EncryptionSecretId) : TEXT("plain");
71     Возвращает FString::Printf(TEXT("%s/%s/%02d/%s_%s.chunk"), ManifestVersionHelpers::GetChunkSubdir(FeatureLevel), *SecretPathComponent, DataIdToGroupId(ChunkId), *ToMiniUriString(RollingHash), *ToMiniUriString(ChunkId))
```

<a id="sym-1497995"></a>

## FBuildPatchUtils::GetChunkNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 78 · function

```
FString FBuildPatchUtils::GetChunkNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const BuildPatchServices::FChunkInfo & Chunk)
```

Возвращает результат BuildPatchUtils::GetChunkNewFilename с аргументами FeatureLevel, Chunk.Guid, Chunk.Hash, Chunk.EncryptionSecretId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает BuildPatchUtils::GetChunkNewFilename(FeatureLevel, Chunk.Guid, Chunk.Hash, Chunk.EncryptionSecretId)
```

<a id="sym-1497996"></a>

## FBuildPatchUtils::GetChunkNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 83 · function

```
FString FBuildPatchUtils::GetChunkNewFilename(BuildPatchServices::EFeatureLevel FeatureLevel,const BuildPatchServices::FChunkHeader & Chunk)
```

Возвращает результат BuildPatchUtils::GetChunkNewFilename с аргументами FeatureLevel, Chunk.Guid, Chunk.RollingHash, Chunk.EncryptionSecretId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает BuildPatchUtils::GetChunkNewFilename(FeatureLevel, Chunk.Guid, Chunk.RollingHash, Chunk.EncryptionSecretId)
```

<a id="sym-1497997"></a>

## FBuildPatchUtils::GetFileNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 88 · function

```
FString FBuildPatchUtils::GetFileNewFilename(const EFeatureLevel FeatureLevel,const FGuid & FileGUID,const FSHAHash & FileHash)
```

AST · строки 88–92

```
90 Вызывает check(FileGUID.IsValid())
91 Возвращает FString::Printf(TEXT("%s/%02d/%s_%s.file"), ManifestVersionHelpers::GetFileSubdir(FeatureLevel), BuildPatchUtils::DataIdToGroupId(FileGUID), *FileHash.ToString(), *FileGUID.ToString())
```

<a id="sym-1497998"></a>

## FBuildPatchUtils::GetFileNewFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 94 · function

```
FString FBuildPatchUtils::GetFileNewFilename(const EFeatureLevel FeatureLevel,const FGuid & FileGUID,const uint64 & FileHash)
```

AST · строки 94–98

```
96 Вызывает check(FileGUID.IsValid())
97 Возвращает FString::Printf(TEXT("%s/%02d/%016llX_%s.file"), ManifestVersionHelpers::GetFileSubdir(FeatureLevel), BuildPatchUtils::DataIdToGroupId(FileGUID), FileHash, *FileGUID.ToString())
```

<a id="sym-1497999"></a>

## FBuildPatchUtils::GetChunkOldFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 100 · function

```
FString FBuildPatchUtils::GetChunkOldFilename(const FGuid & ChunkGUID)
```

AST · строки 100–104

```
102 Вызывает check(ChunkGUID.IsValid())
103 Возвращает FString::Printf(TEXT("Chunks/%02d/%s.chunk"), FCrc::MemCrc_DEPRECATED(&ChunkGUID, sizeof(FGuid)) % 100, *ChunkGUID.ToString())
```

<a id="sym-1498000"></a>

## FBuildPatchUtils::GetFileOldFilename

Source/Runtime/Online/BuildPatchServices/Private/BuildPatchUtil.cpp, строка 106 · function

```
FString FBuildPatchUtils::GetFileOldFilename(const FGuid & FileGUID)
```

AST · строки 106–110

```
108 Вызывает check(FileGUID.IsValid())
109 Возвращает FString::Printf(TEXT("Files/%02d/%s.file"), FCrc::MemCrc_DEPRECATED(&FileGUID, sizeof(FGuid)) % 100, *FileGUID.ToString())
```

