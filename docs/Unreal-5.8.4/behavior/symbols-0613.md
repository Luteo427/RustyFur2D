# Записи 612001–613000

[По модулям](README.md) · [Предыдущий том](symbols-0612.md) · [Следующий том](symbols-0614.md)

<a id="sym-612001"></a>

## UE::GameFeatures::TickUnloadPluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 26 · prototype

```
bool UE::GameFeatures::TickUnloadPluginAssets(float DeltaTime)
```

[Разбор связанной реализации](symbols-0611.md#sym-610882)

<a id="sym-612002"></a>

## FGameFeatureStateChangeContext::SetRequiredWorldContextHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 82 · prototype

```
UE_API void FGameFeatureStateChangeContext::SetRequiredWorldContextHandle(FName Handle)
```

[Разбор связанной реализации](symbols-0612.md#sym-611410)

Комментарий исходника

```
Sets a specific world context handle to limit changes to
```

<a id="sym-612003"></a>

## FGameFeatureStateChangeContext::ShouldApplyToWorldContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 85 · prototype

```
UE_API bool FGameFeatureStateChangeContext::ShouldApplyToWorldContext(const FWorldContext & WorldContext) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611411)

Комментарий исходника

```
Sees if the specific world context matches the application rules
```

<a id="sym-612004"></a>

## FGameFeatureStateChangeContext::ShouldApplyUsingOtherContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 88 · prototype

```
UE_API bool FGameFeatureStateChangeContext::ShouldApplyUsingOtherContext(const FGameFeatureStateChangeContext & OtherContext) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611412)

Комментарий исходника

```
True if events bound using this context should apply when using other context
```

<a id="sym-612005"></a>

## FGameFeatureStateChangeContext::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 91 · function

```
bool FGameFeatureStateChangeContext::operator ==(const FGameFeatureStateChangeContext & OtherContext) const
```

AST · строки 91–99

```
93 Если (OtherContext.WorldContextHandle == WorldContextHandle)
95   Возвращает true
98 Возвращает false
```

<a id="sym-612006"></a>

## GetTypeHash

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 102 · function

```
uint32 GetTypeHash(const FGameFeatureStateChangeContext & OtherContext)
```

Возвращает результат GetTypeHash с аргументами OtherContext.WorldContextHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает GetTypeHash(OtherContext.WorldContextHandle)
```

<a id="sym-612007"></a>

## FGameFeatureDeactivatingContext::PauseDeactivationUntilComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 128 · prototype

```
FSimpleDelegate FGameFeatureDeactivatingContext::PauseDeactivationUntilComplete(FString InPauserTag)
```

[Разбор связанной реализации](symbols-0612.md#sym-611413)

Комментарий исходника

```
Call this if your observer has an asynchronous action to complete as part of shutdown, and invoke the returned delegate when you are done (on the game thread!)
```

<a id="sym-612008"></a>

## FGameFeatureDeactivatingContext::FGameFeatureDeactivatingContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 130 · function

```
FGameFeatureDeactivatingContext::FGameFeatureDeactivatingContext(FStringView InPluginName,TFunction<void (FStringView InPauserTag)> && InCompletionCallback)
```

AST · строки 130–134

```
131 Инициализирует — : PluginName(InPluginName) , CompletionCallback(MoveTemp(InCompletionCallback))
133 Пустое тело функции.
```

<a id="sym-612009"></a>

## FGameFeatureDeactivatingContext::GetNumPausers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 136 · function

```
int32 FGameFeatureDeactivatingContext::GetNumPausers() const
```

AST · строки 136–136

```
136 Возвращает NumPausers
```

<a id="sym-612010"></a>

## FGameFeaturePauseStateChangeContext::FGameFeaturePauseStateChangeContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 149 · function

```
FGameFeaturePauseStateChangeContext::FGameFeaturePauseStateChangeContext(FString PauseStateNameIn,FString PauseReasonIn,bool bIsPausedIn)
```

AST · строки 149–154

```
150 Инициализирует — : PauseStateName(MoveTemp(PauseStateNameIn)) , PauseReason(MoveTemp(PauseReasonIn)) , bIsPaused(bIsPausedIn)
153 Пустое тело функции.
```

<a id="sym-612011"></a>

## FGameFeaturePauseStateChangeContext::IsPaused

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 157 · function

```
bool FGameFeaturePauseStateChangeContext::IsPaused() const
```

AST · строки 157–157

```
157 Возвращает bIsPaused
```

<a id="sym-612012"></a>

## FGameFeaturePauseStateChangeContext::GetPauseReason

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 160 · function

```
const FString & FGameFeaturePauseStateChangeContext::GetPauseReason() const
```

Границы Ctags · строки 160–160

```
160 Возвращает PauseReason
```

<a id="sym-612013"></a>

## FGameFeaturePauseStateChangeContext::GetPausingStateName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 163 · function

```
const FString & FGameFeaturePauseStateChangeContext::GetPausingStateName() const
```

Границы Ctags · строки 163–163

```
163 Возвращает PauseStateName
```

<a id="sym-612014"></a>

## FGameFeaturePostMountingContext::PauseUntilComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 189 · prototype

```
FSimpleDelegate FGameFeaturePostMountingContext::PauseUntilComplete(FString InPauserTag)
```

[Разбор связанной реализации](symbols-0612.md#sym-611415)

Комментарий исходника

```
Call this if your observer has an asynchronous action to complete prior to transitioning out of the mounting state
and invoke the returned delegate when you are done (on the game thread!)
```

<a id="sym-612015"></a>

## FGameFeaturePostMountingContext::FGameFeaturePostMountingContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 191 · function

```
FGameFeaturePostMountingContext::FGameFeaturePostMountingContext(FStringView InPluginName,TFunction<void (FStringView InPauserTag)> && InCompletionCallback)
```

AST · строки 191–194

```
192 Инициализирует — : PluginName(InPluginName) , CompletionCallback(MoveTemp(InCompletionCallback))
194 Пустое тело функции.
```

<a id="sym-612016"></a>

## FGameFeaturePostMountingContext::GetNumPausers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 196 · function

```
int32 FGameFeaturePostMountingContext::GetNumPausers() const
```

AST · строки 196–196

```
196 Возвращает NumPausers
```

<a id="sym-612017"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 206 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameFeatures,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-612018"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 208 · prototype

```
DECLARE_DELEGATE_OneParam(FGameFeaturePluginChangeStateComplete,const UE::GameFeatures::FResult &)
```

Явное объявление · строки 208–208

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameFeaturePluginChangeStateComplete,const UE::GameFeatures::FResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-612019"></a>

## DECLARE_DELEGATE

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 211 · prototype

```
DECLARE_DELEGATE(FGameFeaturePluginRequestUpdateStateMachine)
```

Явное объявление · строки 211–211

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameFeaturePluginRequestUpdateStateMachine). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-612020"></a>

## LexToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 239 · prototype

```
const FString LexToString(const EBuiltInAutoState BuiltInAutoState)
```

[Разбор связанной реализации](symbols-0612.md#sym-611400)

<a id="sym-612021"></a>

## LexToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 250 · prototype

```
const FString LexToString(const EGameFeatureTargetState GameFeatureTargetState)
```

[Разбор связанной реализации](symbols-0612.md#sym-611401)

<a id="sym-612022"></a>

## LexFromString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 251 · prototype

```
void LexFromString(EGameFeatureTargetState & Value,const TCHAR * StringIn)
```

[Разбор связанной реализации](symbols-0612.md#sym-611402)

<a id="sym-612023"></a>

## FGameFeaturePluginAsyncHandle::~FGameFeaturePluginAsyncHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 316 · prototype

```
FGameFeaturePluginAsyncHandle::~FGameFeaturePluginAsyncHandle()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612024"></a>

## FGameFeaturePluginAsyncHandle::IsComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 317 · prototype

```
bool FGameFeaturePluginAsyncHandle::IsComplete() const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612025"></a>

## FGameFeaturePluginAsyncHandle::GetResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 318 · prototype

```
const UE::GameFeatures::FResult & FGameFeaturePluginAsyncHandle::GetResult() const
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612026"></a>

## FGameFeaturePluginAsyncHandle::GetProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 319 · prototype

```
float FGameFeaturePluginAsyncHandle::GetProgress() const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612027"></a>

## FGameFeaturePluginAsyncHandle::Cancel

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 320 · prototype

```
void FGameFeaturePluginAsyncHandle::Cancel()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612028"></a>

## FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 335 · prototype

```
FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier()
```

Явное объявление · строки 335–335

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612029"></a>

## FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 336 · prototype

```
UE_API FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier(FString PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611403)

<a id="sym-612030"></a>

## FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 338 · function

```
FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier(const FGameFeaturePluginIdentifier & Other)
```

AST · строки 338–340

```
339 Инициализирует — : FGameFeaturePluginIdentifier(Other.PluginURL)
340 Пустое тело функции.
```

<a id="sym-612031"></a>

## FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 342 · prototype

```
UE_API FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier(FGameFeaturePluginIdentifier && Other)
```

[Разбор связанной реализации](symbols-0612.md#sym-611404)

<a id="sym-612032"></a>

## FGameFeaturePluginIdentifier::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 344 · function

```
FGameFeaturePluginIdentifier & FGameFeaturePluginIdentifier::operator =(const FGameFeaturePluginIdentifier & Other)
```

Границы Ctags · строки 344–348

```
346 Вызывает FromPluginURL(Other.PluginURL)
347 Возвращает *this
```

<a id="sym-612033"></a>

## FGameFeaturePluginIdentifier::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 350 · prototype

```
UE_API FGameFeaturePluginIdentifier & FGameFeaturePluginIdentifier::operator =(FGameFeaturePluginIdentifier && Other)
```

[Разбор связанной реализации](symbols-0612.md#sym-611405)

<a id="sym-612034"></a>

## FGameFeaturePluginIdentifier::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 354 · prototype

```
UE_API bool FGameFeaturePluginIdentifier::operator ==(const FGameFeaturePluginIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611407)

Комментарий исходника

```
Used to determine if 2 FGameFeaturePluginIdentifiers are referencing the same GameFeaturePlugin.
Only matching on Identifying information instead of all the optional bundle information
```

<a id="sym-612035"></a>

## FGameFeaturePluginIdentifier::FromPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 357 · prototype

```
UE_API void FGameFeaturePluginIdentifier::FromPluginURL(FString PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611406)

Комментарий исходника

```
Function that fills out IdentifyingURLSubset from the given PluginURL
```

<a id="sym-612036"></a>

## FGameFeaturePluginIdentifier::ExactMatchesURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 361 · prototype

```
UE_API bool FGameFeaturePluginIdentifier::ExactMatchesURL(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611408)

Комментарий исходника

```
Returns true if this FGameFeaturePluginIdentifier exactly matches the given PluginURL.
To match exactly all information in the PluginURL has to match and not just the IdentifyingURLSubset
```

<a id="sym-612037"></a>

## FGameFeaturePluginIdentifier::GetPluginProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 363 · function

```
EGameFeaturePluginProtocol FGameFeaturePluginIdentifier::GetPluginProtocol() const
```

AST · строки 363–363

```
363 Возвращает PluginProtocol
```

<a id="sym-612038"></a>

## FGameFeaturePluginIdentifier::GetIdentifyingString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 366 · function

```
FStringView FGameFeaturePluginIdentifier::GetIdentifyingString() const
```

AST · строки 366–366

```
366 Возвращает IdentifyingURLSubset
```

<a id="sym-612039"></a>

## FGameFeaturePluginIdentifier::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 369 · prototype

```
UE_API FStringView FGameFeaturePluginIdentifier::GetPluginName() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611409)

Комментарий исходника

```
Returns the name of the plugin
```

<a id="sym-612040"></a>

## FGameFeaturePluginIdentifier::GetFullPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 372 · function

```
const FString & FGameFeaturePluginIdentifier::GetFullPluginURL() const
```

Границы Ctags · строки 372–372

```
372 Возвращает PluginURL
```

<a id="sym-612041"></a>

## GetTypeHash

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 374 · function

```
uint32 GetTypeHash(const FGameFeaturePluginIdentifier & PluginIdentifier)
```

Возвращает результат GetTypeHash с аргументами PluginIdentifier.IdentifyingURLSubset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает GetTypeHash(PluginIdentifier.IdentifyingURLSubset)
```

<a id="sym-612042"></a>

## FInstallBundlePluginProtocolOptions::FInstallBundlePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 398 · prototype

```
UE_API FInstallBundlePluginProtocolOptions::FInstallBundlePluginProtocolOptions()
```

[Разбор связанной реализации](symbols-0612.md#sym-611417)

<a id="sym-612043"></a>

## FInstallBundlePluginProtocolOptions::FInstallBundlePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 401 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInstallBundlePluginProtocolOptions::FInstallBundlePluginProtocolOptions(const FInstallBundlePluginProtocolOptions &)
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612044"></a>

## FInstallBundlePluginProtocolOptions::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 402 · prototype

```
FInstallBundlePluginProtocolOptions & FInstallBundlePluginProtocolOptions::operator =(const FInstallBundlePluginProtocolOptions &)
```

Явное объявление · строки 402–402

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-612045"></a>

## FInstallBundlePluginProtocolOptions::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 424 · prototype

```
UE_API bool FInstallBundlePluginProtocolOptions::operator ==(const FInstallBundlePluginProtocolOptions & Other) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611418)

<a id="sym-612046"></a>

## FGameFeatureProtocolOptions::FGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 429 · prototype

```
FGameFeatureProtocolOptions::FGameFeatureProtocolOptions()
```

[Разбор связанной реализации](symbols-0612.md#sym-611419)

<a id="sym-612047"></a>

## FGameFeatureProtocolOptions::FGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 430 · prototype

```
FGameFeatureProtocolOptions::FGameFeatureProtocolOptions(const FInstallBundlePluginProtocolOptions & InOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611420)

<a id="sym-612048"></a>

## FGameFeatureProtocolOptions::FGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 431 · prototype

```
FGameFeatureProtocolOptions::FGameFeatureProtocolOptions(FNull InOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611421)

<a id="sym-612049"></a>

## FGameFeatureProtocolOptions::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 433 · function

```
bool FGameFeatureProtocolOptions::operator ==(const FGameFeatureProtocolOptions & Other) const
```

AST · строки 433–440

```
435 Возвращает TUnion<FInstallBundlePluginProtocolOptions, FNull>::operator==(Other) && bForceSyncLoading == Other.bForceSyncLoading && bBatchProcess == Other.bBatchProcess && bLogWarningOnForcedDependencyCreation == Other.bLogWarningOnForcedDependencyCreation && bLogErrorOnForcedDependencyCreation == Other.bLogErrorOnForcedDependencyCreation
```

<a id="sym-612050"></a>

## UGameFeaturesSubsystem::UGameFeaturesSubsystem

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 471 · prototype

```
UGameFeaturesSubsystem::UGameFeaturesSubsystem(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0612.md#sym-611422)

<a id="sym-612051"></a>

## UGameFeaturesSubsystem::Initialize

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 474 · prototype

```
UE_API void UGameFeaturesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0612.md#sym-611423)

Комментарий исходника

```
~UEngineSubsystem interface
```

<a id="sym-612052"></a>

## UGameFeaturesSubsystem::Deinitialize

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 475 · prototype

```
UE_API void UGameFeaturesSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0612.md#sym-611436)

<a id="sym-612053"></a>

## UGameFeaturesSubsystem::Get

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 478 · function

```
UGameFeaturesSubsystem & UGameFeaturesSubsystem::Get()
```

Границы Ctags · строки 478–478

```
478 Возвращает *GEngine->GetEngineSubsystem<UGameFeaturesSubsystem>()
```

<a id="sym-612054"></a>

## UGameFeaturesSubsystem::LoadGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 485 · prototype

```
UE_API TSharedPtr<FStreamableHandle> UGameFeaturesSubsystem::LoadGameFeatureData(const FString & GameFeatureToLoad,bool bStartStalled=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611441)

Комментарий исходника

```
Loads the specified game feature data and its bundles
```

<a id="sym-612055"></a>

## UGameFeaturesSubsystem::UnloadGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 486 · prototype

```
UE_API void UGameFeaturesSubsystem::UnloadGameFeatureData(const UGameFeatureData * GameFeatureToUnload)
```

[Разбор связанной реализации](symbols-0612.md#sym-611442)

<a id="sym-612056"></a>

## UGameFeaturesSubsystem::AddObserver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 489 · prototype

```
UE_API void UGameFeaturesSubsystem::AddObserver(UObject * Observer)
```

[Разбор связанной реализации](symbols-0612.md#sym-611447)

<a id="sym-612057"></a>

## UGameFeaturesSubsystem::AddObserver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 498 · prototype

```
UE_API void UGameFeaturesSubsystem::AddObserver(UObject * Observer,const EObserverPluginStateUpdateMode UpdateMode)
```

[Разбор связанной реализации](symbols-0612.md#sym-611448)

Комментарий исходника

```
Add Observer to be notified when plugin states change. Observer must implement IGameFeatureStateChangeObserver and be non-null
```

<a id="sym-612058"></a>

## UGameFeaturesSubsystem::RemoveObserver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 499 · prototype

```
UE_API void UGameFeaturesSubsystem::RemoveObserver(UObject * Observer)
```

[Разбор связанной реализации](symbols-0612.md#sym-611449)

<a id="sym-612059"></a>

## UGameFeaturesSubsystem::ForEachGameFeature

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 501 · prototype

```
UE_API void UGameFeaturesSubsystem::ForEachGameFeature(TFunctionRef<void (FGameFeatureInfo &&)> Visitor) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611446)

<a id="sym-612060"></a>

## UGameFeaturesSubsystem::ForEachActiveGameFeature

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 508 · function

```
void UGameFeaturesSubsystem::ForEachActiveGameFeature(Func InFunc) const
```

AST · строки 508–520

```
510 Цикл — for (auto StateMachineIt = GameFeaturePluginStateMachines.CreateConstIterator(); StateMachineIt; ++StateMachineIt)
512   Если (UGameFeaturePluginStateMachine* GFSM = StateMachineIt.Value())
514     Если (const GameFeatureDataType* GameFeatureData = Cast<const GameFeatureDataType>(GetDataForStateMachine(GFSM)))
516       Вызывает InFunc(GameFeatureData)
```

<a id="sym-612061"></a>

## UGameFeaturesSubsystem::ForEachRegisteredGameFeature

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 527 · function

```
void UGameFeaturesSubsystem::ForEachRegisteredGameFeature(Func InFunc) const
```

AST · строки 527–539

```
529 Цикл — for (auto StateMachineIt = GameFeaturePluginStateMachines.CreateConstIterator(); StateMachineIt; ++StateMachineIt)
531   Если (UGameFeaturePluginStateMachine* GFSM = StateMachineIt.Value())
533     Если (const GameFeatureDataType* GameFeatureData = Cast<const GameFeatureDataType>(GetRegisteredDataForStateMachine(GFSM)))
535       Вызывает InFunc(GameFeatureData)
```

<a id="sym-612062"></a>

## UGameFeaturesSubsystem::GetPluginURL_FileProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 546 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_FileProtocol(const FString & PluginDescriptorPath)
```

[Разбор связанной реализации](symbols-0612.md#sym-611450)

Комментарий исходника

```
Construct a 'file:' Plugin URL using from the PluginDescriptorPath 
THREAD SAFETY: Any thread
```

<a id="sym-612063"></a>

## UGameFeaturesSubsystem::GetPluginURL_FileProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 547 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_FileProtocol(const FString & PluginDescriptorPath,TArrayView<const TPair<FString,FString>> AdditionalOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611451)

<a id="sym-612064"></a>

## UGameFeaturesSubsystem::GetPluginFilename_FileProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 550 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginFilename_FileProtocol(const FString & PluginUrlFileProtocol)
```

[Разбор связанной реализации](symbols-0612.md#sym-611453)

Комментарий исходника

```
Get the file path portion of a file protocol URL
```

<a id="sym-612065"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 553 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,TArrayView<const FString> BundleNames)
```

[Разбор связанной реализации](symbols-0612.md#sym-611457)

Комментарий исходника

```
Construct a 'installbundle:' Plugin URL using from the PluginName and required install bundles
```

<a id="sym-612066"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 554 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,const FString & BundleName)
```

[Разбор связанной реализации](symbols-0612.md#sym-611458)

<a id="sym-612067"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 555 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,TArrayView<const FName> BundleNames)
```

[Разбор связанной реализации](symbols-0612.md#sym-611459)

<a id="sym-612068"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 556 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,FName BundleName)
```

[Разбор связанной реализации](symbols-0612.md#sym-611460)

<a id="sym-612069"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 557 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,TArrayView<const FName> BundleNames,TArrayView<const TPair<FString,FString>> AdditionalOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611461)

<a id="sym-612070"></a>

## UGameFeaturesSubsystem::GetPluginURLProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 560 · prototype

```
UE_API EGameFeaturePluginProtocol UGameFeaturesSubsystem::GetPluginURLProtocol(FStringView PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611462)

Комментарий исходника

```
Returns the plugin protocol for the specified URL
```

<a id="sym-612071"></a>

## UGameFeaturesSubsystem::IsPluginURLProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 563 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsPluginURLProtocol(FStringView PluginURL,EGameFeaturePluginProtocol PluginProtocol)
```

[Разбор связанной реализации](symbols-0612.md#sym-611463)

Комментарий исходника

```
Tests whether the plugin URL is the specified protocol
```

<a id="sym-612072"></a>

## UGameFeaturesSubsystem::ParsePluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 569 · prototype

```
UE_API bool UGameFeaturesSubsystem::ParsePluginURL(FStringView PluginURL,EGameFeaturePluginProtocol * OutProtocol=nullptr,FStringView * OutPath=nullptr,FStringView * OutOptions=nullptr)
```

[Разбор связанной реализации](symbols-0612.md#sym-611464)

Комментарий исходника

```
Parse the plugin URL into subparts 
THREAD SAFETY: Any thread
```

<a id="sym-612073"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 572 · prototype

```
UE_API bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

[Разбор связанной реализации](symbols-0612.md#sym-611470)

Комментарий исходника

```
Parse options from a plugin URL or the options subpart of the plugin URL
```

<a id="sym-612074"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 574 · prototype

```
UE_API bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,EGameFeatureURLOptions OptionsFlags,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

[Разбор связанной реализации](symbols-0612.md#sym-611471)

<a id="sym-612075"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 576 · prototype

```
UE_API bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,TConstArrayView<FStringView> AdditionalOptions,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

[Разбор связанной реализации](symbols-0612.md#sym-611472)

<a id="sym-612076"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 578 · prototype

```
UE_API bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,EGameFeatureURLOptions OptionsFlags,TConstArrayView<FStringView> AdditionalOptions,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

[Разбор связанной реализации](symbols-0612.md#sym-611473)

<a id="sym-612077"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 584 · prototype

```
UE_API void UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugins(TArray<const UGameFeatureData * > & OutActivePluginFeatureDatas)
```

[Разбор связанной реализации](symbols-0612.md#sym-611493)

Комментарий исходника

```
Returns all the active plugins GameFeatureDatas
```

<a id="sym-612078"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePluginByURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 587 · prototype

```
UE_API const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForActivePluginByURL(const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611494)

Комментарий исходника

```
Returns the game feature data for an active plugin specified by PluginURL
```

<a id="sym-612079"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPluginByURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 590 · prototype

```
UE_API const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPluginByURL(const FString & PluginURL,bool bCheckForRegistering=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611495)

Комментарий исходника

```
Returns the game feature data for a registered plugin specified by PluginURL
```

<a id="sym-612080"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginInErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 593 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginInErrorState(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611496)

Комментарий исходника

```
Determines if a plugin is in an error state
```

<a id="sym-612081"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginInstalled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 596 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginInstalled(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611497)

Комментарий исходника

```
Determines if a plugin is in the Installed state (or beyond)
```

<a id="sym-612082"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginMounted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 599 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginMounted(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611498)

Комментарий исходника

```
Determines if a plugin is beyond the Mounting state
```

<a id="sym-612083"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginRegistered

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 602 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginRegistered(const FString & PluginURL,bool bCheckForRegistering=false) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611499)

Комментарий исходника

```
Determines if a plugin is in the Registered state (or beyond)
```

<a id="sym-612084"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginLoaded

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 605 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginLoaded(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611500)

Комментарий исходника

```
Determines if a plugin is in the Loaded state (or beyond)
```

<a id="sym-612085"></a>

## UGameFeaturesSubsystem::WasGameFeaturePluginLoadedAsBuiltIn

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 608 · prototype

```
UE_API bool UGameFeaturesSubsystem::WasGameFeaturePluginLoadedAsBuiltIn(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611501)

Комментарий исходника

```
Was this game feature plugin loaded using the LoadBuiltInGameFeaturePlugin path
```

<a id="sym-612086"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 611 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611502)

Комментарий исходника

```
Loads a single game feature plugin.
```

<a id="sym-612087"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 612 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611503)

<a id="sym-612088"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 613 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611504)

<a id="sym-612089"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 616 · prototype

```
UE_API void UGameFeaturesSubsystem::RegisterGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611508)

Комментарий исходника

```
Registers a single game feature plugin.
```

<a id="sym-612090"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 617 · prototype

```
UE_API void UGameFeaturesSubsystem::RegisterGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611509)

<a id="sym-612091"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 618 · prototype

```
UE_API void UGameFeaturesSubsystem::RegisterGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611510)

<a id="sym-612092"></a>

## UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 621 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611514)

Комментарий исходника

```
Loads a single game feature plugin and activates it.
```

<a id="sym-612093"></a>

## UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 622 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611515)

<a id="sym-612094"></a>

## UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 623 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611516)

<a id="sym-612095"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 626 · prototype

```
UE_API void UGameFeaturesSubsystem::ChangeGameFeatureTargetState(const FString & PluginURL,EGameFeatureTargetState TargetState,const FGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611517)

Комментарий исходника

```
Changes the target state of a game feature plugin
```

<a id="sym-612096"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 627 · prototype

```
UE_API void UGameFeaturesSubsystem::ChangeGameFeatureTargetState(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,EGameFeatureTargetState TargetState,const FGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611518)

<a id="sym-612097"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 628 · prototype

```
UE_API void UGameFeaturesSubsystem::ChangeGameFeatureTargetState(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,EGameFeatureTargetState TargetState,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611519)

<a id="sym-612098"></a>

## UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 631 · prototype

```
UE_API UE::GameFeatures::FResult UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions(const FString & PluginURL,const FGameFeatureProtocolOptions & NewOptions,bool * bOutDidUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0612.md#sym-611523)

Комментарий исходника

```
Changes the protocol options of a game feature plugin. Useful to change any options data such as settings flags
```

<a id="sym-612099"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 634 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent(const FString & PluginURL,float & Install_Percent) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611527)

Комментарий исходника

```
Gets the Install_Percent for single game feature plugin if it is active.
```

<a id="sym-612100"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 635 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent(TConstArrayView<FString> PluginURLs,float & Install_Percent) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611528)

<a id="sym-612101"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginActive

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 638 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginActive(const FString & PluginURL,bool bCheckForActivating=false) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611531)

Комментарий исходника

```
Determines if a plugin is in the Active state.
```

<a id="sym-612102"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginActiveByName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 641 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePluginActiveByName(FStringView PluginName,bool bCheckForActivating=false) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611532)

Комментарий исходника

```
Determines if a plugin is in the Active state.
```

<a id="sym-612103"></a>

## UGameFeaturesSubsystem::DoesGameFeaturePluginNeedUpdate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 644 · prototype

```
UE_API bool UGameFeaturesSubsystem::DoesGameFeaturePluginNeedUpdate(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611529)

Комментарий исходника

```
Determines if a plugin is up to date or needs an update. Returns true if an update is available.
```

<a id="sym-612104"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 647 · prototype

```
UE_API void UGameFeaturesSubsystem::DeactivateGameFeaturePlugin(const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611543)

Комментарий исходника

```
Deactivates the specified plugin. Transition to [Terminal, Loaded]
```

<a id="sym-612105"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 648 · prototype

```
UE_API void UGameFeaturesSubsystem::DeactivateGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginDeactivateComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611544)

<a id="sym-612106"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 649 · prototype

```
UE_API void UGameFeaturesSubsystem::DeactivateGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsDeactivate & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611545)

<a id="sym-612107"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 652 · prototype

```
UE_API void UGameFeaturesSubsystem::UnloadGameFeaturePlugin(const FString & PluginURL,bool bKeepRegistered=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611547)

Комментарий исходника

```
Unloads the specified game feature plugin. Transition to bKeepRegistered = false -> [Terminal, Installed], bKeepRegistered = true -> [Terminal, Registered]
```

<a id="sym-612108"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 653 · prototype

```
UE_API void UGameFeaturesSubsystem::UnloadGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginUnloadComplete & CompleteDelegate,bool bKeepRegistered=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611548)

<a id="sym-612109"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 654 · prototype

```
UE_API void UGameFeaturesSubsystem::UnloadGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsUnload & CompleteDelegate,bool bKeepRegistered=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611549)

<a id="sym-612110"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 657 · prototype

```
UE_API void UGameFeaturesSubsystem::ReleaseGameFeaturePlugin(const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611551)

Комментарий исходника

```
Releases any game data stored for this GameFeaturePlugin. Does not uninstall data and it will remain on disk. [Terminal, StatusKnown]
```

<a id="sym-612111"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 658 · prototype

```
UE_API void UGameFeaturesSubsystem::ReleaseGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginReleaseComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611552)

<a id="sym-612112"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 659 · prototype

```
UE_API void UGameFeaturesSubsystem::ReleaseGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsReleased & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611553)

<a id="sym-612113"></a>

## UGameFeaturesSubsystem::UninstallGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 665 · prototype

```
UE_API void UGameFeaturesSubsystem::UninstallGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginUninstallComplete & CompleteDelegate=FGameFeaturePluginUninstallComplete ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611555)

Комментарий исходника

```
Uninstalls any game data stored for this GameFeaturePlugin and terminates the GameFeaturePlugin.
If the given PluginURL is not found this will create a GameFeaturePlugin first and attempt to run it through the uninstall flow.
This allows for the uninstalling of data that was installed on previous runs of the application where we haven't yet requested the
GameFeaturePlugin that we would like to uninstall data for on this run.
```

<a id="sym-612114"></a>

## UGameFeaturesSubsystem::UninstallGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 666 · prototype

```
UE_API void UGameFeaturesSubsystem::UninstallGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginUninstallComplete & CompleteDelegate=FGameFeaturePluginUninstallComplete ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611556)

<a id="sym-612115"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 669 · prototype

```
UE_API void UGameFeaturesSubsystem::TerminateGameFeaturePlugin(const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611558)

Комментарий исходника

```
Terminate the GameFeaturePlugin and remove all associated plugin tracking data. Transition to [Terminal, Terminal]
```

<a id="sym-612116"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 670 · prototype

```
UE_API void UGameFeaturesSubsystem::TerminateGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginTerminateComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611559)

<a id="sym-612117"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 671 · prototype

```
UE_API void UGameFeaturesSubsystem::TerminateGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsTerminated & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611560)

<a id="sym-612118"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 674 · prototype

```
UE_API void UGameFeaturesSubsystem::CancelGameFeatureStateChange(const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611563)

Комментарий исходника

```
Attempt to cancel any state change. Calls back when cancelation is complete. Any other pending callbacks will be called with a canceled error.
```

<a id="sym-612119"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 675 · prototype

```
UE_API void UGameFeaturesSubsystem::CancelGameFeatureStateChange(const FString & PluginURL,const FGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611564)

<a id="sym-612120"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 676 · prototype

```
UE_API void UGameFeaturesSubsystem::CancelGameFeatureStateChange(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611566)

<a id="sym-612121"></a>

## UGameFeaturesSubsystem::GetPluginURLByName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 683 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetPluginURLByName(FStringView PluginName,FString & OutPluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611591)

Комментарий исходника

```
If the specified plugin is known by the game feature system, returns the URL used to identify it
@return true if the plugin exists, false if it was not found
THREAD SAFETY: Any thread as long as GameSpecificPolicies meets version EGameFeaturesProjectPoliciesThreadSafetyVersion::Initial
```

<a id="sym-612122"></a>

## UGameFeaturesSubsystem::GetPluginURLByName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 684 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetPluginURLByName(FUtf8StringView PluginName,FString & OutPluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611592)

<a id="sym-612123"></a>

## UGameFeaturesSubsystem::GetPluginFilenameFromPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 687 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginFilenameFromPluginURL(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611593)

Комментарий исходника

```
Get the plugin path from the plugin URL
```

<a id="sym-612124"></a>

## UGameFeaturesSubsystem::GetPluginNameFromPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 690 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetPluginNameFromPluginURL(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611594)

Комментарий исходника

```
Get the plugin name from the plugin URL
```

<a id="sym-612125"></a>

## UGameFeaturesSubsystem::FixPluginPackagePath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 693 · prototype

```
UE_API void UGameFeaturesSubsystem::FixPluginPackagePath(FString & PathToFix,const FString & PluginRootPath,bool bMakeRelativeToPluginRoot)
```

[Разбор связанной реализации](symbols-0612.md#sym-611595)

Комментарий исходника

```
Fixes a package path/directory to either be relative to plugin root or not. Paths relative to different roots will not be modified
```

<a id="sym-612126"></a>

## UGameFeaturesSubsystem::GetPolicy

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 697 · function

```
T & UGameFeaturesSubsystem::GetPolicy() const
```

Границы Ctags · строки 697–701

```
699 Вызывает ensureMsgf(bInitializedPolicyManager, TEXT("Attemting to get policy before GameFeaturesSubsystem is ready!"))
700 Возвращает *CastChecked<T>(GameSpecificPolicies, ECastCheckedType::NullChecked)
```

<a id="sym-612127"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 707 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin(const TSharedRef<IPlugin> & Plugin,FBuiltInPluginAdditionalFilters AdditionalFilter,const FGameFeaturePluginLoadComplete & CompleteDelegate=FGameFeaturePluginLoadComplete ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611569)

Комментарий исходника

```
Loads a built-in game feature plugin if it passes the specified filter
```

<a id="sym-612128"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 710 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins(FBuiltInPluginAdditionalFilters AdditionalFilter,const FBuiltInGameFeaturePluginsLoaded & CompleteDelegate=FBuiltInGameFeaturePluginsLoaded ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611582)

Комментарий исходника

```
Loads all built-in game feature plugins that pass the specified filters
```

<a id="sym-612129"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 713 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized(const FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter_Copyable,int32 AmortizeRate,const FBuiltInGameFeaturePluginsLoaded & CompleteDelegate=FBuiltInGameFeaturePluginsLoaded ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611583)

Комментарий исходника

```
Loads all built-in game feature plugins that pass the specified filters, split over multiple frames processing only AmortizeRate plugins per frame if greater than 0. Note that AdditionalFilter must be a TFunction and not a TFunctionRef since it will be used in future ticks
```

<a id="sym-612130"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 714 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized(const TArray<TSharedRef<IPlugin>> & Plugins,const FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter,int32 AmortizeRate,const FBuiltInGameFeaturePluginsLoaded & CompleteDelegate=FBuiltInGameFeaturePluginsLoaded ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611584)

<a id="sym-612131"></a>

## UGameFeaturesSubsystem::GetInternalEnabledPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 716 · prototype

```
TArray<TSharedRef<IPlugin>> UGameFeaturesSubsystem::GetInternalEnabledPlugins() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611580)

<a id="sym-612132"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 717 · prototype

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal(TArray<TSharedRef<IPlugin>> Plugins,FBuiltInPluginAdditionalFilters AdditionalFilter,const FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter_Copyable,int32 AmortizeRate,const FBuiltInGameFeaturePluginsLoaded & CompleteDelegate=FBuiltInGameFeaturePluginsLoaded ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611585)

<a id="sym-612133"></a>

## UGameFeaturesSubsystem::GetLoadedGameFeaturePluginFilenamesForCooking

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 722 · prototype

```
UE_API void UGameFeaturesSubsystem::GetLoadedGameFeaturePluginFilenamesForCooking(TArray<FString> & OutLoadedPluginFilenames) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611596)

Комментарий исходника

```
@TODO: GameFeaturePluginEnginePush: Might not be general enough for engine level, TBD
```

<a id="sym-612134"></a>

## UGameFeaturesSubsystem::FilterInactivePluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 725 · prototype

```
UE_API void UGameFeaturesSubsystem::FilterInactivePluginAssets(TArray<FAssetIdentifier> & AssetsToFilter) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611674)

Комментарий исходника

```
Removes assets that are in plugins we know to be inactive.  Order is not maintained.
```

<a id="sym-612135"></a>

## UGameFeaturesSubsystem::FilterInactivePluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 728 · prototype

```
UE_API void UGameFeaturesSubsystem::FilterInactivePluginAssets(TArray<FAssetData> & AssetsToFilter) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611676)

Комментарий исходника

```
Removes assets that are in plugins we know to be inactive.  Order is not maintained.
```

<a id="sym-612136"></a>

## UGameFeaturesSubsystem::GetPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 731 · prototype

```
UE_API EGameFeaturePluginState UGameFeaturesSubsystem::GetPluginState(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611597)

Комментарий исходника

```
Returns the current state of the state machine for the specified plugin URL
```

<a id="sym-612137"></a>

## UGameFeaturesSubsystem::GetPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 734 · prototype

```
UE_API EGameFeaturePluginState UGameFeaturesSubsystem::GetPluginState(FGameFeaturePluginIdentifier PluginIdentifier) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611598)

Комментарий исходника

```
Returns the current state of the state machine for the specified plugin PluginIdentifier
```

<a id="sym-612138"></a>

## UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 737 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails(const TSharedRef<IPlugin> & Plugin,struct FGameFeaturePluginDetails & OutPluginDetails) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611599)

Комментарий исходника

```
Gets relevant properties out of a uplugin file. Should only be used for built-in GFPs
```

<a id="sym-612139"></a>

## UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 740 · prototype

```
UE_API TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails(const TSharedRef<IPlugin> & Plugin) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611600)

Комментарий исходника

```
Returns a shared pointer to immutable cached data about the given plugin. Should only be used for built-in GFPs
```

<a id="sym-612140"></a>

## UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 747 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails(bool bForce=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611438)

Комментарий исходника

```
Load and cache all details for all builtin game feature plugins 
@param bForce If true, will try to load all details even if it has been done already. 
	Use if the GameSpecificPolicies has changed which plugins are allowed.
```

<a id="sym-612141"></a>

## UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 754 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginURL(const TSharedRef<IPlugin> & Plugin,FString & OutPluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611601)

Комментарий исходника

```
Gets the URL for the given plugin, applying game-specific policies where appropriate. Should only be used for built-in GFPs 
THREAD SAFETY: Any thread as long as GameSpecificPolicies meets version EGameFeaturesProjectPoliciesThreadSafetyVersion::Initial
```

<a id="sym-612142"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 757 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetGameFeaturePluginDetails(const FString & PluginURL,struct FGameFeaturePluginDetails & OutPluginDetails) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611602)

Комментарий исходника

```
Gets relevant properties out of a uplugin file if it's installed
```

<a id="sym-612143"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 759 · prototype

```
UE_API TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::GetGameFeaturePluginDetails(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611603)

Комментарий исходника

```
Returns a shared pointer to immutable cached data about the given plugin if it's installed.
```

<a id="sym-612144"></a>

## UGameFeaturesSubsystem::GetGameFeatureControlsUPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 764 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetGameFeatureControlsUPlugin(const FString & PluginURL,bool & OutGameFeatureControlsUPlugin) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611604)

Комментарий исходника

```
Sets OutGameFeatureControlsUPlugin to true if the uplugin was added by a GFP as opposed to existing independent of the GFP subsystem.
```

<a id="sym-612145"></a>

## UGameFeaturesSubsystem::IsPluginAllowed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 769 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsPluginAllowed(const FString & PluginURL,FString * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611440)

Комментарий исходника

```
THREAD SAFETY: Game thread only
```

<a id="sym-612146"></a>

## UGameFeaturesSubsystem::IsPluginAllowed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 774 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsPluginAllowed(const FString & PluginURL,const FGameFeaturePluginDetails * InDetails,FString * OutReason) const
```

Комментарий исходника

```
THREAD SAFETY: Any thread
```

<a id="sym-612147"></a>

## UGameFeaturesSubsystem::PredownloadGameFeaturePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 782 · prototype

```
UE_API TSharedRef<FGameFeaturePluginPredownloadHandle> UGameFeaturesSubsystem::PredownloadGameFeaturePlugins(TConstArrayView<FString> PluginURLs,TUniqueFunction<void (const UE::GameFeatures::FResult &)> OnComplete=nullptr,TUniqueFunction<void (float)> OnProgress=nullptr,bool bWaitForBundlesToRelease=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611641)

Комментарий исходника

```
Pre-install any required game feature data, which can be useful for larger payloads. 
This does not instantiate any GFP although it is safe to do so before this finishes. 
This doesn't not resolve any dependencies, PluginURLs should contain all dependencies.
If bWaitForBundlesToRelease is true, OnComplete will not be called until the bundles have been released
```

<a id="sym-612148"></a>

## UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 787 · prototype

```
UE_API EBuiltInAutoState UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState(TSharedPtr<FJsonObject> Descriptor,const FString & ErrorContext)
```

[Разбор связанной реализации](symbols-0612.md#sym-611678)

Комментарий исходника

```
Determine the initial feature state for a built-in plugin
```

<a id="sym-612149"></a>

## UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 788 · prototype

```
UE_API EBuiltInAutoState UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState(UE::Json::FConstObject Descriptor,const FString & ErrorContext)
```

[Разбор связанной реализации](symbols-0612.md#sym-611679)

<a id="sym-612150"></a>

## UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 793 · prototype

```
UE_API EGameFeaturePluginState UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(EBuiltInAutoState InitialState)
```

[Разбор связанной реализации](symbols-0612.md#sym-611680)

Комментарий исходника

```
THREAD SAFETY: Any thread.
```

<a id="sym-612151"></a>

## UGameFeaturesSubsystem::GetPluginsToCook

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 796 · prototype

```
UE_API void UGameFeaturesSubsystem::GetPluginsToCook(TSet<FString> & OutPlugins)
```

[Разбор связанной реализации](symbols-0612.md#sym-611681)

Комментарий исходника

```
Used during a DLC cook to determine which plugins should be cooked
```

<a id="sym-612152"></a>

## UGameFeaturesSubsystem::GetDlcPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 798 · prototype

```
UE_API const TSet<FString> & UGameFeaturesSubsystem::GetDlcPlugins()
```

[Разбор связанной реализации](symbols-0612.md#sym-611684)

<a id="sym-612153"></a>

## UGameFeaturesSubsystem::IsGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 805 · prototype

```
UE_API bool UGameFeaturesSubsystem::IsGameFeaturePlugin(const TSharedPtr<IPlugin> & InPlugin)
```

[Разбор связанной реализации](symbols-0612.md#sym-611685)

Комментарий исходника

```
Returns true if plugin is a GameFeaturePlugin
@param InPlugin The plugin to check
@return True if plugin considered a GameFeaturePlugin
```

<a id="sym-612154"></a>

## UGameFeaturesSubsystem::GetPluginDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 807 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetPluginDebugStateEnabled(const FString & PluginUrl) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611686)

<a id="sym-612155"></a>

## UGameFeaturesSubsystem::SetPluginDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 808 · prototype

```
UE_API void UGameFeaturesSubsystem::SetPluginDebugStateEnabled(const FString & PluginUrl,bool bEnabled)
```

[Разбор связанной реализации](symbols-0612.md#sym-611687)

<a id="sym-612156"></a>

## UGameFeaturesSubsystem::GetInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 815 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611688)

Комментарий исходника

```
Returns the install bundle name if one exists for this plugin. Can be overridden by the policy provider.
@param - PluginName - the name of the GameFeaturePlugin we want to get a bundle for. Should be the same name as the .uplugin file
@param - bEvenIfDoesntExist - when true will return the name of bundle we are looking for without checking if it exists or not.
```

<a id="sym-612157"></a>

## UGameFeaturesSubsystem::GetOptionalInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 822 · prototype

```
UE_API FString UGameFeaturesSubsystem::GetOptionalInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611689)

Комментарий исходника

```
Returns the optional install bundle name if one exists for this plugin. Can be overridden by the policy provider
@param - PluginName - the name of the GameFeaturePlugin we want to get a bundle for. Should be the same name as the .uplugin file
@param - bEvenIfDoesntExist - when true will return the name of bundle we are looking for without checking if it exists or not.
```

<a id="sym-612158"></a>

## UGameFeaturesSubsystem::GetBundlesForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 831 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetBundlesForPlugin(FStringView PluginName,TArray<FName> & OutBundles)
```

[Разбор связанной реализации](symbols-0612.md#sym-611690)

Комментарий исходника

```
Returns the required bundles for this plugin based upon the current state machine.
Unlike GetInstallBundleName this will return all the bundles and dependencies for the given plugin.
@param - PluginName - the name of the GameFeaturePlugin we want to get the bundles for.
@param - OutBundles - Output reference array for the found bundles for the plugin.
@return true if an existing state machine with install bundle protocol is found.
```

<a id="sym-612159"></a>

## UGameFeaturesSubsystem::GetBundlesForPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 832 · prototype

```
UE_API bool UGameFeaturesSubsystem::GetBundlesForPluginURL(FStringView PluginURL,TArray<FName> & OutBundles)
```

[Разбор связанной реализации](symbols-0612.md#sym-611691)

<a id="sym-612160"></a>

## UGameFeaturesSubsystem::GetActivePluginNames

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 835 · prototype

```
UE_API TSet<FString> UGameFeaturesSubsystem::GetActivePluginNames() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611672)

<a id="sym-612161"></a>

## UGameFeaturesSubsystem::OnGameFeatureTerminating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 837 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureTerminating(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611474)

<a id="sym-612162"></a>

## UGameFeaturesSubsystem::OnGameFeatureCheckingStatus

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 840 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureCheckingStatus(const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611475)

<a id="sym-612163"></a>

## UGameFeaturesSubsystem::OnGameFeatureStatusKnown

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 843 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureStatusKnown(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifierL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611476)

<a id="sym-612164"></a>

## UGameFeaturesSubsystem::OnGameFeaturePredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 846 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeaturePredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611477)

<a id="sym-612165"></a>

## UGameFeaturesSubsystem::OnGameFeaturePostPredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 847 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeaturePostPredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611478)

<a id="sym-612166"></a>

## UGameFeaturesSubsystem::OnGameFeatureDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 849 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureDownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611479)

<a id="sym-612167"></a>

## UGameFeaturesSubsystem::OnGameFeatureReleasing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 852 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureReleasing(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611480)

<a id="sym-612168"></a>

## UGameFeaturesSubsystem::OnGameFeaturePreMounting

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 855 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeaturePreMounting(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier,FGameFeaturePreMountingContext & Context)
```

[Разбор связанной реализации](symbols-0612.md#sym-611481)

<a id="sym-612169"></a>

## UGameFeaturesSubsystem::OnGameFeaturePostMounting

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 856 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeaturePostMounting(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier,FGameFeaturePostMountingContext & Context)
```

[Разбор связанной реализации](symbols-0612.md#sym-611482)

<a id="sym-612170"></a>

## UGameFeaturesSubsystem::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 859 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureRegistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611483)

<a id="sym-612171"></a>

## UGameFeaturesSubsystem::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 862 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureUnregistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611484)

<a id="sym-612172"></a>

## UGameFeaturesSubsystem::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 865 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureActivating(const UGameFeatureData * GameFeatureData,const FString & PluginName,FGameFeatureActivatingContext & Context,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611487)

<a id="sym-612173"></a>

## UGameFeaturesSubsystem::OnGameFeatureActivated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 868 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureActivated(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611488)

<a id="sym-612174"></a>

## UGameFeaturesSubsystem::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 871 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureDeactivating(const UGameFeatureData * GameFeatureData,const FString & PluginName,FGameFeatureDeactivatingContext & Context,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611489)

<a id="sym-612175"></a>

## UGameFeaturesSubsystem::OnGameFeatureLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 874 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureLoading(const UGameFeatureData * GameFeatureData,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611485)

<a id="sym-612176"></a>

## UGameFeaturesSubsystem::OnGameFeatureUnloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 877 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeatureUnloading(const UGameFeatureData * GameFeatureData,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0612.md#sym-611486)

<a id="sym-612177"></a>

## UGameFeaturesSubsystem::OnGameFeaturePauseChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 880 · prototype

```
UE_API void UGameFeaturesSubsystem::OnGameFeaturePauseChange(const FGameFeaturePluginIdentifier & PluginIdentifier,const FString & PluginName,FGameFeaturePauseStateChangeContext & Context)
```

[Разбор связанной реализации](symbols-0612.md#sym-611490)

<a id="sym-612178"></a>

## UGameFeaturesSubsystem::OnAssetManagerCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 883 · prototype

```
UE_API void UGameFeaturesSubsystem::OnAssetManagerCreated()
```

[Разбор связанной реализации](symbols-0612.md#sym-611437)

<a id="sym-612179"></a>

## UGameFeaturesSubsystem::AddGameFeatureToAssetManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 886 · prototype

```
UE_API void UGameFeaturesSubsystem::AddGameFeatureToAssetManager(const UGameFeatureData * GameFeatureToAdd,const FString & PluginName,TArray<FName> & OutNewPrimaryAssetTypes)
```

[Разбор связанной реализации](symbols-0612.md#sym-611443)

Комментарий исходника

```
Scans for assets specified in the game feature data
```

<a id="sym-612180"></a>

## UGameFeaturesSubsystem::RemoveGameFeatureFromAssetManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 888 · prototype

```
UE_API void UGameFeaturesSubsystem::RemoveGameFeatureFromAssetManager(const UGameFeatureData * GameFeatureToRemove,const FString & PluginName,const TArray<FName> & AddedPrimaryAssetTypes)
```

[Разбор связанной реализации](symbols-0612.md#sym-611445)

<a id="sym-612181"></a>

## UGameFeaturesSubsystem::GetExplanationForUnavailablePackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 891 · prototype

```
UE_API void UGameFeaturesSubsystem::GetExplanationForUnavailablePackage(const FString & SkippedPackage,IPlugin * PluginIfFound,FStringBuilderBase & InOutExplanation)
```

[Разбор связанной реализации](symbols-0612.md#sym-611454)

Комментарий исходника

```
Provide additional causal information when a package is unavailable for load
```

<a id="sym-612182"></a>

## UGameFeaturesSubsystem::ShouldUpdatePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 898 · prototype

```
UE_API bool UGameFeaturesSubsystem::ShouldUpdatePluginProtocolOptions(const UGameFeaturePluginStateMachine * StateMachine,const FGameFeatureProtocolOptions & NewOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611525)

Комментарий исходника

```
THREA SAFETY: Any thread
```

<a id="sym-612183"></a>

## UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 903 · prototype

```
UE_API UE::GameFeatures::FResult UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions(UGameFeaturePluginStateMachine * StateMachine,const FGameFeatureProtocolOptions & NewOptions,bool * bOutDidUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0612.md#sym-611524)

Комментарий исходника

```
THREAD SAFETY: Any thread as long as no other thread is operating on that state machine.
e.g. from a parallel for on the game thread, as state machine updates only happen on the game thread.
```

<a id="sym-612184"></a>

## UGameFeaturesSubsystem::GetDataForStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 905 · prototype

```
UE_API const UGameFeatureData * UGameFeaturesSubsystem::GetDataForStateMachine(UGameFeaturePluginStateMachine * GFSM) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611491)

<a id="sym-612185"></a>

## UGameFeaturesSubsystem::GetRegisteredDataForStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 906 · prototype

```
UE_API const UGameFeatureData * UGameFeaturesSubsystem::GetRegisteredDataForStateMachine(UGameFeaturePluginStateMachine * GFSM) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611492)

<a id="sym-612186"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginDetailsInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 909 · prototype

```
UE_API TSharedPtr<const struct FGameFeaturePluginDetails> UGameFeaturesSubsystem::GetGameFeaturePluginDetailsInternal(const FString & PluginDescriptorFilename) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611608)

Комментарий исходника

```
Gets relevant properties out of a uplugin file
```

<a id="sym-612187"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 912 · prototype

```
UE_API UE::Tasks::TTask<TSharedPtr<const struct FGameFeaturePluginDetails>> UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync(const FString & PluginDescriptorFilename) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611605)

Комментарий исходника

```
Load details for the given plugin if they are not cached and return them asynchronously.
```

<a id="sym-612188"></a>

## UGameFeaturesSubsystem::ParseGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 915 · prototype

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::ParseGameFeaturePluginDetails(const FString & ErrorContext,TArrayView<TCHAR> JsonTxt) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611609)

Комментарий исходника

```
Parse FGameFeaturePluginDetails from a string. Note that parsing may modify the string in-place
```

<a id="sym-612189"></a>

## UGameFeaturesSubsystem::ParseGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 917 · prototype

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::ParseGameFeaturePluginDetails(const FString & ErrorContext,TSharedRef<FJsonObject> JsonObject) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611611)

Комментарий исходника

```
Parse FGameFeaturePluginDetails from a JSON object
```

<a id="sym-612190"></a>

## UGameFeaturesSubsystem::ParseGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 919 · prototype

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::ParseGameFeaturePluginDetails(const FString & ErrorContext,UE::Json::FConstObject JsonObject) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611610)

Комментарий исходника

```
Parse FGameFeaturePluginDetails from a RapidJSON object
```

<a id="sym-612191"></a>

## UGameFeaturesSubsystem::PruneCachedGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 922 · prototype

```
UE_API void UGameFeaturesSubsystem::PruneCachedGameFeaturePluginDetails(const FString & PluginURL,const FString & PluginDescriptorFilename) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611612)

Комментарий исходника

```
Prunes any cached GFP details
```

<a id="sym-612192"></a>

## UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 930 · prototype

```
UE_API UGameFeaturePluginStateMachine * UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine(const FString & PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611642)

Комментарий исходника

```
Gets the state machine associated with the specified URL 
THREAD SAFETY: Any thread.
```

<a id="sym-612193"></a>

## UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 936 · prototype

```
UE_API UGameFeaturePluginStateMachine * UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine(const FGameFeaturePluginIdentifier & PluginIdentifier) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611643)

Комментарий исходника

```
Gets the state machine associated with the specified PluginIdentifier 
THREAD SAFETY: Any thread.
```

<a id="sym-612194"></a>

## UGameFeaturesSubsystem::FindOrCreateGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 942 · prototype

```
UE_API UGameFeaturePluginStateMachine * UGameFeaturesSubsystem::FindOrCreateGameFeaturePluginStateMachine(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,bool * bOutFoundExisting=nullptr)
```

[Разбор связанной реализации](symbols-0612.md#sym-611644)

Комментарий исходника

```
Gets the state machine associated with the specified URL, creates it if it doesnt exist 
THREAD SAFETY: Any thread.
```

<a id="sym-612195"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 945 · prototype

```
UE_API void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginComplete(const UE::GameFeatures::FResult & Result,UGameFeaturePluginStateMachine * Machine,FGameFeaturePluginStateRange RequestedDestination)
```

[Разбор связанной реализации](symbols-0612.md#sym-611645)

Комментарий исходника

```
Notification that a game feature has finished loading, and whether it was successful
```

<a id="sym-612196"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 952 · prototype

```
UE_API void UGameFeaturesSubsystem::ChangeGameFeatureDestination(UGameFeaturePluginStateMachine * Machine,const FGameFeaturePluginStateRange & StateRange,FGameFeaturePluginChangeStateComplete CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611646)

Комментарий исходника

```
Sets a new destination state. Will attempt to cancel the current transition if the new destination is incompatible with the current destination 
Note: In the case that the existing machine is terminal, a new one will need to be created. In that case ProtocolOptions will be used for the new machine.
THREAD SAFETY: Game thread.
```

<a id="sym-612197"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 953 · prototype

```
UE_API void UGameFeaturesSubsystem::ChangeGameFeatureDestination(UGameFeaturePluginStateMachine * Machine,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginStateRange & StateRange,FGameFeaturePluginChangeStateComplete CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611647)

<a id="sym-612198"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetStateComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 956 · prototype

```
UE_API void UGameFeaturesSubsystem::ChangeGameFeatureTargetStateComplete(UGameFeaturePluginStateMachine * Machine,const UE::GameFeatures::FResult & Result,FGameFeaturePluginChangeStateComplete CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611649)

Комментарий исходника

```
Generic notification that calls the Complete delegate without broadcasting anything else.
```

<a id="sym-612199"></a>

## UGameFeaturesSubsystem::BeginTermination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 958 · prototype

```
UE_API void UGameFeaturesSubsystem::BeginTermination(UGameFeaturePluginStateMachine * Machine)
```

[Разбор связанной реализации](symbols-0612.md#sym-611650)

<a id="sym-612200"></a>

## UGameFeaturesSubsystem::FinishTermination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 959 · prototype

```
UE_API void UGameFeaturesSubsystem::FinishTermination(UGameFeaturePluginStateMachine * Machine)
```

[Разбор связанной реализации](symbols-0612.md#sym-611651)

<a id="sym-612201"></a>

## UGameFeaturesSubsystem::FindOrCreatePluginDependencyStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 963 · prototype

```
UE_API bool UGameFeaturesSubsystem::FindOrCreatePluginDependencyStateMachines(const FString & PluginURL,const FGameFeaturePluginStateMachineProperties & InStateProperties,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines)
```

[Разбор связанной реализации](symbols-0612.md#sym-611652)

Комментарий исходника

```
Handler for when a state machine requests its dependencies. Returns false if the dependencies could not be read
```

<a id="sym-612202"></a>

## UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToActivate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 967 · prototype

```
UE_API bool UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToActivate(const FString & PluginURL,const FString & PluginFilename,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611653)

<a id="sym-612203"></a>

## UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToDeactivate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 970 · prototype

```
UE_API bool UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToDeactivate(const FString & PluginURL,const FString & PluginFilename,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611655)

<a id="sym-612204"></a>

## UGameFeaturesSubsystem::EnumeratePluginDependenciesWithShouldActivate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 974 · prototype

```
bool UGameFeaturesSubsystem::EnumeratePluginDependenciesWithShouldActivate(const FString & PluginURL,const FString & PluginFilename,CallableT Callable) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611657)

<a id="sym-612205"></a>

## UGameFeaturesSubsystem::ListGameFeaturePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 977 · prototype

```
UE_API void UGameFeaturesSubsystem::ListGameFeaturePlugins(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0612.md#sym-611658)

Комментарий исходника

```
Handle 'ListGameFeaturePlugins' console command
```

<a id="sym-612206"></a>

## UGameFeaturesSubsystem::SetExplanationForNotMountingPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 979 · prototype

```
UE_API void UGameFeaturesSubsystem::SetExplanationForNotMountingPlugin(const FString & PluginURL,const FString & Explanation)
```

[Разбор связанной реализации](symbols-0612.md#sym-611692)

<a id="sym-612207"></a>

## UGameFeaturesSubsystem::CallbackObservers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1002 · prototype

```
UE_API void UGameFeaturesSubsystem::CallbackObservers(EObserverCallback CallbackType,const FGameFeaturePluginIdentifier & PluginIdentifier,const FString * PluginName=nullptr,const UGameFeatureData * GameFeatureData=nullptr,FGameFeatureStateChangeContext * StateChangeContext=nullptr)
```

[Разбор связанной реализации](symbols-0612.md#sym-611662)

<a id="sym-612208"></a>

## UGameFeaturesSubsystem::BatchCallbackObservers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1013 · prototype

```
UE_API void UGameFeaturesSubsystem::BatchCallbackObservers(EBatchObserverCallback BatchCallbackType)
```

[Разбор связанной реализации](symbols-0612.md#sym-611663)

<a id="sym-612209"></a>

## UGameFeaturesSubsystem::RegisterRunningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1017 · prototype

```
UE_API void UGameFeaturesSubsystem::RegisterRunningStateMachine(UGameFeaturePluginStateMachine * GFPSM)
```

[Разбор связанной реализации](symbols-0612.md#sym-611664)

Комментарий исходника

```
Registers a state machine that is in transition and running
```

<a id="sym-612210"></a>

## UGameFeaturesSubsystem::UnregisterRunningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1020 · prototype

```
UE_API void UGameFeaturesSubsystem::UnregisterRunningStateMachine(UGameFeaturePluginStateMachine * GFPSM)
```

[Разбор связанной реализации](symbols-0612.md#sym-611665)

Комментарий исходника

```
Unregisters a state machine that was in transition is no longer running
```

<a id="sym-612211"></a>

## UGameFeaturesSubsystem::AddBatchingRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1023 · prototype

```
UE_API FDelegateHandle UGameFeaturesSubsystem::AddBatchingRequest(EGameFeaturePluginState State,FGameFeaturePluginRequestUpdateStateMachine UpdateDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611666)

Комментарий исходника

```
Adds a batching request for a given state so we can start listening for when state machines have arrived at a fence
```

<a id="sym-612212"></a>

## UGameFeaturesSubsystem::CancelBatchingRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1026 · prototype

```
UE_API void UGameFeaturesSubsystem::CancelBatchingRequest(EGameFeaturePluginState State,FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0612.md#sym-611667)

Комментарий исходника

```
Cancels an existing batching request
```

<a id="sym-612213"></a>

## UGameFeaturesSubsystem::EnableTick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1028 · prototype

```
UE_API void UGameFeaturesSubsystem::EnableTick()
```

[Разбор связанной реализации](symbols-0612.md#sym-611668)

<a id="sym-612214"></a>

## UGameFeaturesSubsystem::DisableTick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1029 · prototype

```
UE_API void UGameFeaturesSubsystem::DisableTick()
```

[Разбор связанной реализации](symbols-0612.md#sym-611669)

<a id="sym-612215"></a>

## UGameFeaturesSubsystem::Tick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1030 · prototype

```
UE_API bool UGameFeaturesSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0612.md#sym-611670)

<a id="sym-612216"></a>

## UGameFeaturesSubsystem::TickBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1032 · prototype

```
UE_API bool UGameFeaturesSubsystem::TickBatchProcessing()
```

[Разбор связанной реализации](symbols-0612.md#sym-611671)

<a id="sym-612217"></a>

## UGameFeaturesSubsystem::TryUpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1036 · prototype

```
void UGameFeaturesSubsystem::TryUpdateStateMachineImmediate(int64 Id)
```

[Разбор связанной реализации](symbols-0612.md#sym-611130)

<a id="sym-612218"></a>

## UGameFeaturesSubsystem::InitStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1116 · prototype

```
void UGameFeaturesSubsystem::InitStateMachine(UGameFeaturePluginStateMachine * This,int64 Id,FGameFeaturePluginIdentifier InPluginIdentifier,const FGameFeatureProtocolOptions & InProtocolOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611083)

Комментарий исходника

```
Initializes the state machine and assigns the URL for the plugin it manages. This sets the machine to the 'UnknownStatus' state.
```

<a id="sym-612219"></a>

## UGameFeaturesSubsystem::SetDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1122 · prototype

```
bool UGameFeaturesSubsystem::SetDestination(UGameFeaturePluginStateMachine * This,FGameFeaturePluginStateRange InDestination,TDelegate<void (UGameFeaturePluginStateMachine *,const UE::GameFeatures::FResult &)> OnFeatureStateTransitionComplete,FDelegateHandle * OutCallbackHandle=nullptr)
```

Комментарий исходника

```
Asynchronously transitions the state machine to the destination state range and reports when it is done. 
DestinationState must be of type EGameFeaturePluginStateType::Destination.
If returns true and OnFeatureStateTransitionComplete is not called immediately, OutCallbackHandle will be set
Returns false and does not callback if a transition is already in progress and the destination range is not compatible with the current range.
```

<a id="sym-612220"></a>

## UGameFeaturesSubsystem::TryCancel

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1129 · prototype

```
bool UGameFeaturesSubsystem::TryCancel(UGameFeaturePluginStateMachine * This,TDelegate<void (UGameFeaturePluginStateMachine *)> OnFeatureStateTransitionCanceled,FDelegateHandle * OutCallbackHandle=nullptr) const
```

Комментарий исходника

```
Cancel the current transition if possible
```

<a id="sym-612221"></a>

## UGameFeaturesSubsystem::TryUpdatePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1133 · prototype

```
UE::GameFeatures::FResult UGameFeaturesSubsystem::TryUpdatePluginProtocolOptions(UGameFeaturePluginStateMachine * This,const FGameFeatureProtocolOptions & InOptions,bool & bOutDidUpdate) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611087)

Комментарий исходника

```
Update the current PluginURL data for this plugin if possible. Returns false if this update fails or
if the supplied InPluginURL matches the existing URL data for this plugin.*
```

<a id="sym-612222"></a>

## UGameFeaturesSubsystem::RemovePendingTransitionCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1136 · prototype

```
void UGameFeaturesSubsystem::RemovePendingTransitionCallback(UGameFeaturePluginStateMachine * This,FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611088)

Комментарий исходника

```
Remove any pending callback from SetDestination
```

<a id="sym-612223"></a>

## UGameFeaturesSubsystem::RemovePendingTransitionCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1139 · prototype

```
void UGameFeaturesSubsystem::RemovePendingTransitionCallback(UGameFeaturePluginStateMachine * This,FDelegateUserObject DelegateObject) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611089)

Комментарий исходника

```
Remove any pending callback from SetDestination
```

<a id="sym-612224"></a>

## UGameFeaturesSubsystem::RemovePendingCancelCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1142 · prototype

```
void UGameFeaturesSubsystem::RemovePendingCancelCallback(UGameFeaturePluginStateMachine * This,FDelegateHandle InHandle) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611090)

Комментарий исходника

```
Remove any pending callback from TryCancel
```

<a id="sym-612225"></a>

## UGameFeaturesSubsystem::RemovePendingCancelCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1145 · prototype

```
void UGameFeaturesSubsystem::RemovePendingCancelCallback(UGameFeaturePluginStateMachine * This,FDelegateUserObject DelegateObject) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611091)

Комментарий исходника

```
Remove any pending callback from TryCancel
```

<a id="sym-612226"></a>

## UGameFeaturesSubsystem::GetPluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1148 · prototype

```
const FGameFeaturePluginIdentifier & UGameFeaturesSubsystem::GetPluginIdentifier(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611093)

Комментарий исходника

```
Returns the PluginIdentifier used to identify this plugin uniquely to the GameFeaturePlugin Subsystem
```

<a id="sym-612227"></a>

## UGameFeaturesSubsystem::GetGameFeatureName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1151 · prototype

```
const FString & UGameFeaturesSubsystem::GetGameFeatureName(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611092)

Комментарий исходника

```
Returns the name of the game feature. Before StatusKnown, this returns the URL.
```

<a id="sym-612228"></a>

## UGameFeaturesSubsystem::GetPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1154 · prototype

```
const FString & UGameFeaturesSubsystem::GetPluginURL(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611094)

Комментарий исходника

```
Returns the URL
```

<a id="sym-612229"></a>

## UGameFeaturesSubsystem::GetProtocolMetadata

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1157 · prototype

```
const FGameFeatureProtocolMetadata & UGameFeaturesSubsystem::GetProtocolMetadata(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611095)

Комментарий исходника

```
Returns protocol medata
```

<a id="sym-612230"></a>

## UGameFeaturesSubsystem::GetProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1160 · prototype

```
const FGameFeatureProtocolOptions & UGameFeaturesSubsystem::GetProtocolOptions(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611096)

Комментарий исходника

```
Returns any protocol options
```

<a id="sym-612231"></a>

## UGameFeaturesSubsystem::RecycleProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1163 · prototype

```
FGameFeatureProtocolOptions UGameFeaturesSubsystem::RecycleProtocolOptions(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611097)

Комментарий исходника

```
Returns protocol options suitable for reuse by another state machine
```

<a id="sym-612232"></a>

## UGameFeaturesSubsystem::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1166 · prototype

```
const FString & UGameFeaturesSubsystem::GetPluginName(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611098)

Комментарий исходника

```
Returns the plugin name if known (plugin must have been registered to know the name).
```

<a id="sym-612233"></a>

## UGameFeaturesSubsystem::GetPluginFilename

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1169 · prototype

```
bool UGameFeaturesSubsystem::GetPluginFilename(const UGameFeaturePluginStateMachine * This,FString & OutPluginFilename) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611099)

Комментарий исходника

```
Returns the uplugin filename of the game feature. Before StatusKnown, this returns false.
```

<a id="sym-612234"></a>

## UGameFeaturesSubsystem::GetCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1172 · prototype

```
EGameFeaturePluginState UGameFeaturesSubsystem::GetCurrentState(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611100)

Комментарий исходника

```
Returns the enum state for this machine
```

<a id="sym-612235"></a>

## UGameFeaturesSubsystem::GetDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1175 · prototype

```
FGameFeaturePluginStateRange UGameFeaturesSubsystem::GetDestination(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611101)

Комментарий исходника

```
Returns the state range this machine is trying to move to
```

<a id="sym-612236"></a>

## UGameFeaturesSubsystem::GetCurrentStateInfo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1178 · prototype

```
FGameFeaturePluginStateInfo UGameFeaturesSubsystem::GetCurrentStateInfo(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611102)

Комментарий исходника

```
Returns information about the current state
```

<a id="sym-612237"></a>

## UGameFeaturesSubsystem::IsRunning

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1181 · prototype

```
bool UGameFeaturesSubsystem::IsRunning(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611103)

Комментарий исходника

```
Returns true if attempting to reach a new destination state
```

<a id="sym-612238"></a>

## UGameFeaturesSubsystem::IsStatusKnown

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1184 · prototype

```
bool UGameFeaturesSubsystem::IsStatusKnown(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611104)

Комментарий исходника

```
Returns true if the state is at least StatusKnown so we can query info about the game feature plugin
```

<a id="sym-612239"></a>

## UGameFeaturesSubsystem::IsAvailable

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1187 · prototype

```
bool UGameFeaturesSubsystem::IsAvailable(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611105)

Комментарий исходника

```
Returns true if the plugin is available to download/load. Only call if IsStatusKnown is true
```

<a id="sym-612240"></a>

## UGameFeaturesSubsystem::IsInErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1190 · prototype

```
bool UGameFeaturesSubsystem::IsInErrorState(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611106)

Комментарий исходника

```
Returns true if the plugin is in an error state
```

<a id="sym-612241"></a>

## UGameFeaturesSubsystem::AllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1193 · prototype

```
bool UGameFeaturesSubsystem::AllowAsyncLoading(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611107)

Комментарий исходника

```
Whether this machine is allowed to be asynchronous
```

<a id="sym-612242"></a>

## UGameFeaturesSubsystem::HasAssetStreamingDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1196 · prototype

```
bool UGameFeaturesSubsystem::HasAssetStreamingDependencies(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611108)

Комментарий исходника

```
Returns true if the plugin will stream dependencies after installing. Only call if IsStatusKnown is true
```

<a id="sym-612243"></a>

## UGameFeaturesSubsystem::SetWasLoadedAsBuiltIn

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1198 · prototype

```
void UGameFeaturesSubsystem::SetWasLoadedAsBuiltIn(UGameFeaturePluginStateMachine * This)
```

[Разбор связанной реализации](symbols-0612.md#sym-611109)

<a id="sym-612244"></a>

## UGameFeaturesSubsystem::WasLoadedAsBuiltIn

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1200 · prototype

```
bool UGameFeaturesSubsystem::WasLoadedAsBuiltIn(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611110)

<a id="sym-612245"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1203 · prototype

```
UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin(UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611111)

Комментарий исходника

```
If the plugin is activated already, we will retrieve its game feature data
```

<a id="sym-612246"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1204 · prototype

```
const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611112)

<a id="sym-612247"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1207 · prototype

```
UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin(UGameFeaturePluginStateMachine * This,bool bCheckForRegistering=false) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611113)

Комментарий исходника

```
If the plugin is registered already, we will retrieve its game feature data
```

<a id="sym-612248"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1208 · prototype

```
const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin(const UGameFeaturePluginStateMachine * This,bool bCheckForRegistering=false) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611114)

<a id="sym-612249"></a>

## UGameFeaturesSubsystem::GetProperties

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1210 · prototype

```
const FGameFeaturePluginStateMachineProperties & UGameFeaturesSubsystem::GetProperties(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611115)

<a id="sym-612250"></a>

## UGameFeaturesSubsystem::IsErrorStateUnrecoverable

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1213 · prototype

```
bool UGameFeaturesSubsystem::IsErrorStateUnrecoverable(const UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611116)

Комментарий исходника

```
Returns true if the state machine is in an unrecoverable error state.
```

<a id="sym-612251"></a>

## UGameFeaturesSubsystem::SetUnrecoverableError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1216 · prototype

```
void UGameFeaturesSubsystem::SetUnrecoverableError(UGameFeaturePluginStateMachine * This) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611117)

Комментарий исходника

```
Sets that the state machine is in an unrecoverable error. Used when the GFD is missing as that can't be recovered from.
```

<a id="sym-612252"></a>

## UGameFeaturesSubsystem::ExcludeFromBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1219 · prototype

```
void UGameFeaturesSubsystem::ExcludeFromBatchProcessing(UGameFeaturePluginStateMachine * This)
```

[Разбор связанной реализации](symbols-0612.md#sym-611129)

Комментарий исходника

```
Request to exclude this plugin from batch processing, for e.g. if the plugin is a dependency and has batch processing enabled
```

<a id="sym-612253"></a>

## UGameFeaturesSubsystem::BatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1222 · prototype

```
void UGameFeaturesSubsystem::BatchProcess(EGameFeaturePluginState State,TConstArrayView<UGameFeaturePluginStateMachine * > GFPSMs)
```

[Разбор связанной реализации](symbols-0612.md#sym-611128)

Комментарий исходника

```
Helper static function to trigger state specific batch processing functions
```

<a id="sym-612254"></a>

## UGameFeaturesSubsystem::IsValidTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1226 · prototype

```
bool UGameFeaturesSubsystem::IsValidTransitionState(const UGameFeaturePluginStateMachine * This,EGameFeaturePluginState InState) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611118)

Комментарий исходника

```
Returns true if the specified state is not a transition state
```

<a id="sym-612255"></a>

## UGameFeaturesSubsystem::IsValidDestinationState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1229 · prototype

```
bool UGameFeaturesSubsystem::IsValidDestinationState(const UGameFeaturePluginStateMachine * This,EGameFeaturePluginState InDestinationState) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611119)

Комментарий исходника

```
Returns true if the specified state is a destination state
```

<a id="sym-612256"></a>

## UGameFeaturesSubsystem::IsValidErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1232 · prototype

```
bool UGameFeaturesSubsystem::IsValidErrorState(const UGameFeaturePluginStateMachine * This,EGameFeaturePluginState InDestinationState) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611120)

Комментарий исходника

```
Returns true if the specified state is a error state
```

<a id="sym-612257"></a>

## UGameFeaturesSubsystem::UpdateStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1235 · prototype

```
void UGameFeaturesSubsystem::UpdateStateMachine(UGameFeaturePluginStateMachine * This,TOptional<int32> MaxTransitions={})
```

Комментарий исходника

```
Processes the current state and looks for state transitions
```

<a id="sym-612258"></a>

## UGameFeaturesSubsystem::RegisterAsTransitioningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1238 · prototype

```
void UGameFeaturesSubsystem::RegisterAsTransitioningStateMachine(UGameFeaturePluginStateMachine * This)
```

[Разбор связанной реализации](symbols-0612.md#sym-611124)

Комментарий исходника

```
Helper to register the state machine with the manager as a state machine in transiton
```

<a id="sym-612259"></a>

## UGameFeaturesSubsystem::UnregisterAsTransitioningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1241 · prototype

```
void UGameFeaturesSubsystem::UnregisterAsTransitioningStateMachine(UGameFeaturePluginStateMachine * This)
```

[Разбор связанной реализации](symbols-0612.md#sym-611125)

Комментарий исходника

```
Helper to unregister the state machine with the manager as a state machine in transiton
```

<a id="sym-612260"></a>

## UGameFeaturesSubsystem::CheckAddBatchingRequestForCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1244 · prototype

```
void UGameFeaturesSubsystem::CheckAddBatchingRequestForCurrentState(UGameFeaturePluginStateMachine * This)
```

[Разбор связанной реализации](symbols-0612.md#sym-611126)

Комментарий исходника

```
Adds a batching request for current state if state can be batched
```

<a id="sym-612261"></a>

## UGameFeaturesSubsystem::CheckAndCancelBatchingRequestForCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1247 · prototype

```
void UGameFeaturesSubsystem::CheckAndCancelBatchingRequestForCurrentState(UGameFeaturePluginStateMachine * This)
```

[Разбор связанной реализации](symbols-0612.md#sym-611127)

Комментарий исходника

```
Cancels batching re1quest for current state if one exists
```

<a id="sym-612262"></a>

## UGameFeaturesSubsystem::FAmmortizedLoadContext::FAmmortizedLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1264 · prototype

```
UGameFeaturesSubsystem::FAmmortizedLoadContext::FAmmortizedLoadContext()
```

[Разбор связанной реализации](symbols-0612.md#sym-611693)

<a id="sym-612263"></a>

## UGameFeaturesSubsystem::FAmmortizedLoadContext::~FAmmortizedLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1266 · prototype

```
UGameFeaturesSubsystem::FAmmortizedLoadContext::~FAmmortizedLoadContext()
```

[Разбор связанной реализации](symbols-0612.md#sym-611694)

<a id="sym-612264"></a>

## UGameFeaturesSubsystem::CancellAmortizedLoads

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystem.h, строка 1269 · prototype

```
bool UGameFeaturesSubsystem::CancellAmortizedLoads(const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611562)

<a id="sym-612265"></a>

## UGameFeaturesSubsystemSettings::UGameFeaturesSubsystemSettings

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystemSettings.h, строка 17 · prototype

```
UE_API UGameFeaturesSubsystemSettings::UGameFeaturesSubsystemSettings()
```

[Разбор связанной реализации](symbols-0612.md#sym-611695)

<a id="sym-612266"></a>

## UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystemSettings.h, строка 45 · prototype

```
UE_API bool UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin(const FString & PluginDescriptorFilename) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611696)

Комментарий исходника

```
Returns true if the specified (normalized or full) path is a game feature plugin
Safe to call from any thread.
```

<a id="sym-612267"></a>

## UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesSubsystemSettings.h, строка 46 · prototype

```
UE_API bool UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin(FStringView PluginDescriptorFilename) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611697)

<a id="sym-612268"></a>

## UIrisFilterGameFeatureAction::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/IrisFilterGameFeatureAction.h, строка 22 · prototype

```
void UIrisFilterGameFeatureAction::OnGameFeatureActivating(FGameFeatureActivatingContext &)
```

Реализация для этой записи пока не установлена.

<a id="sym-612269"></a>

## UIrisFilterGameFeatureAction::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/IrisFilterGameFeatureAction.h, строка 23 · prototype

```
void UIrisFilterGameFeatureAction::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext &)
```

[Разбор связанной реализации](symbols-0612.md#sym-611700)

<a id="sym-612270"></a>

## UIrisFilterGameFeatureAction::ShouldApplyToWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/IrisFilterGameFeatureAction.h, строка 26 · prototype

```
bool UIrisFilterGameFeatureAction::ShouldApplyToWorld(const FGameFeatureStateChangeContext & StateChangeContext,const FWorldContext & WorldContext) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611701)

<a id="sym-612271"></a>

## UIrisFilterGameFeatureAction::AddFilterToWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/IrisFilterGameFeatureAction.h, строка 27 · prototype

```
void UIrisFilterGameFeatureAction::AddFilterToWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0612.md#sym-611702)

<a id="sym-612272"></a>

## UIrisFilterGameFeatureAction::RemoveFilterFromWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/IrisFilterGameFeatureAction.h, строка 28 · prototype

```
void UIrisFilterGameFeatureAction::RemoveFilterFromWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-0612.md#sym-611703)

<a id="sym-612273"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogConvertContentBundleBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-612274"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::UGameFeatureActionConvertContentBundleWorldPartitionBuilder

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 33 · function

```
UGameFeatureActionConvertContentBundleWorldPartitionBuilder::UGameFeatureActionConvertContentBundleWorldPartitionBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–38

```
34 Инициализирует — : Super(ObjectInitializer) , bReportOnly(false) , bRemoveContentBundleAction(false) , bDeleteHLODs(false)
38 Пустое тело функции.
```

<a id="sym-612275"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::PreRun

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 40 · function

```
bool UGameFeatureActionConvertContentBundleWorldPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 40–62

```
42 Объявляет — TArray<FString> Tokens, Switches;
43 Объявляет — TMap<FString, FString> CommandLineParams;
44 Вызывает UCommandlet::ParseCommandLine(*GetBuilderArgs(), Tokens, Switches, CommandLineParams)
46 Объявляет — FString const* DestFolderPtr = CommandLineParams.Find(TEXT("DestinationFolder"));
47 Записывает в DestinationFolder значение DestFolderPtr ? *DestFolderPtr : FString()
48 Записывает в bReportOnly значение Switches.Contains(TEXT("ReportOnly"))
49 Записывает в bRemoveContentBundleAction значение Switches.Contains(TEXT("RemoveContentBundleAction"))
50 Записывает в bDeleteHLODs значение Switches.Contains(TEXT("DeleteHLODs"))
52 Если (FString const* ContentBundlesToConvertString = CommandLineParams.Find(TEXT("ContentBundles")))
54   Если ((*ContentBundlesToConvertString).ParseIntoArray(ContentBundlesToConvert, TEXT("+")) == 0)
56     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to parse ContentBundles argument '%ls'.", **ContentBundlesToConvertString)
57     Возвращает false
61 Возвращает true
```

<a id="sym-612276"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 64 · function

```
bool UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST с фрагментами · строки 64–426

```
66 Объявляет — TStrongObjectPtr<UExternalDataLayerFactory> ExternalDataLayerFactory(NewObject<UExternalDataLayerFactory>(GetTransientPackage()));
68 Объявляет — UContentBundleManager* ContentBundleManager = World->ContentBundleManager;
69 Если (!ContentBundleManager)
71   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "World %ls does not have content bundles.", *World->GetName())
72   Возвращает false
75 Объявляет — TArray<TSharedPtr<FContentBundleEditor>> ContentBundles;
76 Если (!ContentBundleManager->GetEditorContentBundle(ContentBundles))
78   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "World %ls does not have content bundles.", *World->GetName())
79   Возвращает false
82 Объявляет — UExternalDataLayerManager* ExternalDataLayerManager = UExternalDataLayerManager::GetExternalDataLayerManager(World);
83 Если (!ExternalDataLayerManager)
85   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "World %ls does not have an ExternalDataLayerManager", *World->GetName())
86   Возвращает false
89 Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Found %d Content bundles in World %ls", ContentBundles.Num(), *World->GetName())
91 Объявляет — TArray<TSharedPtr<FContentBundleEditor>> ContentBundlesToProcess;
92 Если (!ContentBundlesToConvert.IsEmpty())
94   Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : ContentBundles)
96     Если (!ContentBundlesToConvert.Contains(ContentBundle->GetDisplayName()))
98       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Skipping %ls: Not in the list of content bundles to convert.", *ContentBundle->GetDisplayName())
99       Переходит к следующей итерации — continue;
101     Вызывает ContentBundlesToProcess.Add(ContentBundle)
104 Иначе
106   Записывает в ContentBundlesToProcess значение ContentBundles
109 Объявляет — bool bIsSuccess = true;
110 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : ContentBundlesToProcess)
112   Объявляет — TSet<UPackage*> PackagesToSave;
113   Объявляет — TSet<UPackage*> PackagesToDelete;
115   Объявляет — TSharedPtr<FContentBundleClient> ContentBundleClient = ContentBundle->GetClient().Pin();
116   Если (!ContentBundleClient.IsValid())
118     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to access Client of Content Bundle %ls", *ContentBundle->GetDisplayName())
119     Записывает в bIsSuccess значение false
120     Переходит к следующей итерации — continue;
123   Если (ContentBundleClient->GetState() == EContentBundleClientState::Registered)
125     Если (const FContentBundleBase* CB = ContentBundleManager->GetContentBundle(World, ContentBundle->GetDescriptor()->GetGuid()))
127       Если (CB->GetStatus() != EContentBundleStatus::ContentInjected)
129         Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Requesting forced injection of Content Bundle %ls for conversion purposes.", *ContentBundle->GetDisplayName())
130         Вызывает ContentBundleClient->RequestContentInjection()
135   Если (const FContentBundleBase* CB = ContentBundleManager->GetContentBundle(World, ContentBundle->GetDescriptor()->GetGuid()))
137     Если (CB->GetStatus() != EContentBundleStatus::ContentInjected)
139       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Skipping %ls: Not injected in this world.", *ContentBundle->GetDisplayName())
140       Переходит к следующей итерации — continue;
144   Объявляет — UActorDescContainerInstance* ContentBundleContainerInstance = ContentBundle->GetActorDescContainerInstance().Get();
145   Объявляет — const UContentBundleDescriptor* ContentBundleDescriptor = ContentBundle->GetDescriptor();
146   Объявляет — UGameFeatureAction_AddWPContent* OldAddWPContentAction = ContentBundleDescriptor->GetTypedOuter<UGameFeatureAction_AddWPContent>();
147   Объявляет — UGameFeatureData* GameFeatureData = ContentBundleDescriptor->GetTypedOuter<UGameFeatureData>();
148   Если (!OldAddWPContentAction || !GameFeatureData || !ContentBundleContainerInstance)
150     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Skipping invalid Content Bundle %ls", *ContentBundle->GetDisplayName())
151     Записывает в bIsSuccess значение false
152     Переходит к следующей итерации — continue;
155   Если (ContentBundleContainerInstance->IsEmpty())
157     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Skipping conversion : Empty Content Bundle %ls", *ContentBundle->GetDisplayName())
158     Вызывает SkippedEmptyContentBundles.Add(ContentBundle)
159     Переходит к следующей итерации — continue;
163   Объявляет — UExternalDataLayerAsset* ExternalDataLayerAsset = GetOrCreateExternalDataLayerAsset(ContentBundleDescriptor, ExternalDataLayerFactory.Get(), PackagesToSave);
164   Вызывает UE_CLOGF(ExternalDataLayerAsset, LogConvertContentBundleBuilder, Log, "Converting Content Bundle %ls using External Data Layer Asset %ls.", *ContentBundle->GetDisplayName(), *ExternalDataLayerAsset->GetPathName())
165   Если (!ExternalDataLayerAsset)
167     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to retrieve or create External Data Layer Asset for Content Bundle %ls", *ContentBundle->GetDisplayName())
168     Записывает в bIsSuccess значение false
169     Переходит к следующей итерации — continue;
173   Объявляет — UExternalDataLayerEngineSubsystem::FForcedExternalDataLayerInjectionKey ForcedInjectionKey(World, ExternalDataLayerAsset);
174   Вызывает UExternalDataLayerEngineSubsystem::Get().ForcedAllowInjection.Add(ForcedInjectionKey)
175   Операция — ON_SCOPE_EXIT { UExternalDataLayerEngineSubsystem::Get().ForcedAllowInjection.Remove(ForcedInjectionKey); }
178   Объявляет — UGameFeatureAction* const* ExistingAddWorldPartitionContent = Algo::FindByPredicate(GameFeatureData->GetActions(), [ExternalDataLayerAsset](UGameFeatureAction* Action) { return Action && Action->IsA<UGameFeatureAction_AddWorldPartitionContent>() && Cast<UGameFeatureAction_AddWorldPartitionContent>(Action)->GetExternalDataLayerAsset() == ExternalDataLayerAsset; });
179   Объявляет — UGameFeatureAction_AddWorldPartitionContent* AddWorldPartitionContent = ExistingAddWorldPartitionContent ? Cast<UGameFeatureAction_AddWorldPartitionContent>(*ExistingAddWorldPartitionContent) : nullptr;
180   Если (!AddWorldPartitionContent)
183     Объявляет — UGameFeatureAction* const* ExistingAddWorldPartitionContentWithNoEDLAsset = Algo::FindByPredicate(GameFeatureData->GetActions(), [ExternalDataLayerAsset](UGameFeatureAction* Action) { return Action && Action->IsA<UGameFeatureAction_AddWorldPartitionContent>() && Cast<UGameFeatureAction_AddWorldPartitionContent>(Action)->GetExternalDataLayerAsset() == nullptr; });
184     Записывает в AddWorldPartitionContent значение ExistingAddWorldPartitionContentWithNoEDLAsset ? Cast<UGameFeatureAction_AddWorldPartitionContent>(*ExistingAddWorldPartitionContentWithNoEDLAsset) : nullptr
185     Если (!AddWorldPartitionContent)
188       Записывает в AddWorldPartitionContent значение NewObject<UGameFeatureAction_AddWorldPartitionContent>(GameFeatureData)
189       Вызывает GameFeatureData->GetMutableActionsInEditor().Add(AddWorldPartitionContent)
190       Вызывает PackagesToSave.Add(GameFeatureData->GetPackage())
191       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Added new Action of type 'GameFeatureAction_AddWorldPartitionContent' to GameFeatureData %ls using External Data Layer Asset %ls while converting Content Bundle %ls.", *GameFeatureData->GetName(), *ExternalDataLayerAsset->GetPathName(), *ContentBundle->GetDisplayName())
195     Если (AddWorldPartitionContent->ExternalDataLayerAsset != ExternalDataLayerAsset)
197       Вызывает check(!AddWorldPartitionContent->ExternalDataLayerAsset)
198       Записывает в AddWorldPartitionContent->ExternalDataLayerAsset значение ExternalDataLayerAsset
199       Вызывает PackagesToSave.Add(GameFeatureData->GetPackage())
204   Записывает в AddWorldPartitionContent->ConvertedContentBundleGuid значение ContentBundleDescriptor->GetGuid()
205   Вызывает PackagesToSave.Add(GameFeatureData->GetPackage())
208   Вызывает AddWorldPartitionContent->OnExternalDataLayerAssetChanged(nullptr, ExternalDataLayerAsset)
211   Объявляет — UExternalDataLayerInstance* ExternalDataLayerInstance = ExternalDataLayerManager->GetExternalDataLayerInstance(ExternalDataLayerAsset);
212   Если (!ExternalDataLayerInstance)
215     Объявляет — FDataLayerCreationParameters CreationParams;
216     Записывает в CreationParams.DataLayerAsset значение ExternalDataLayerAsset
217     Записывает в CreationParams.WorldDataLayers значение World->GetWorldDataLayers()
218     Записывает в ExternalDataLayerInstance значение Cast<UExternalDataLayerInstance>(UDataLayerEditorSubsystem::Get()->CreateDataLayerInstance(CreationParams))
219     Вызывает UE_CLOGF(ExternalDataLayerInstance, LogConvertContentBundleBuilder, Log, "Create External Data Layer Instance %ls while converting Content Bundle %ls.", *ExternalDataLayerAsset->GetPathName(), *ContentBundle->GetDisplayName())
220     Если (!ExternalDataLayerInstance)
222       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to create External Data Layer Instance for External Data Layer Asset %ls while converting Content Bundle %ls", *ExternalDataLayerAsset->GetName(), *ContentBundle->GetDisplayName())
223       Записывает в bIsSuccess значение false
224       Переходит к следующей итерации — continue;
226     Вызывает check(!ExternalDataLayerInstance->IsPackageExternal())
229   Объявляет — AWorldDataLayers* EDLWorldDataLayers = ExternalDataLayerInstance->GetDirectOuterWorldDataLayers();
230   Если (!EDLWorldDataLayers)
232     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to find a valid WorldDataLayers actor for External Data Layer Asset %ls while converting Content Bundle %ls", *ExternalDataLayerAsset->GetName(), *ContentBundle->GetDisplayName())
233     Записывает в bIsSuccess значение false
234     Переходит к следующей итерации — continue;
239   Объявляет — bool bIsNewEDLWorldDataLayers = EDLWorldDataLayers->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated);
240   Если (bIsNewEDLWorldDataLayers)
242     Вызывает EDLWorldDataLayers->GetPackage()->ClearPackageFlags(PKG_NewlyCreated)
243     Вызывает PackagesToSave.Add(EDLWorldDataLayers->GetPackage())
247   Объявляет — TArray<UClass*> HLODActorClasses = { AWorldPartitionHLOD::StaticClass(), FindObject<UClass>(nullptr, TEXT("/Script/Engine.SpatialHashRuntimeGridInfo")) };
253   Объявляет — TArray<FGuid> ConvertedActorGuids;
254   Объявляет — TArray<FWorldPartitionReference> ActorReferences;
255   Объявляет — bool bContentBundleActorConversionSuccess = true;
257   Цикл — for (UActorDescContainerInstance::TIterator<> It(ContentBundleContainerInstance); It; ++It)
259     Объявляет — FWorldPartitionReference ActorRef(ContentBundleContainerInstance, It->GetGuid());
260     Если (!ActorRef.IsValid())
262       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to load actor %ls(%ls). Actor won't be converted.", *It->GetActorLabelOrName().ToString(), *It->GetActorPackage().ToString())
263       Записывает в bContentBundleActorConversionSuccess значение false
264       Выходит из ближайшего цикла или switch — break;
267     Вызывает ActorReferences.Add(ActorRef)
268     Объявляет — AActor* Actor = ActorRef.GetActor();
269     Объявляет — UPackage* OldActorPackage = Actor->GetExternalPackage();
270     Вызывает ResetLoaders(OldActorPackage)
275     Если (bDeleteHLODs)
277       Если (HLODActorClasses.FindByPredicate([ActorClass = Actor->GetClass()](const UClass* HLODClass) { return ActorClass->IsChildOf(HLODClass); }))
279         Вызывает PackagesToDelete.Add(Actor->GetExternalPackage())
280         Вызывает ConvertedActorGuids.Add(It->GetGuid())
281         Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Deleted HLOD-related Actor %ls.", *Actor->GetFullName())
282         Переходит к следующей итерации — continue;
286     Объявляет — FText FailureReason;
287     Если (!FExternalDataLayerHelper::MoveActorsToExternalDataLayer({ Actor }, ExternalDataLayerInstance, &FailureReason))
289       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Can't create package for actor %ls. %ls", *Actor->GetActorNameOrLabel(), *FailureReason.ToString())
290       Записывает в bContentBundleActorConversionSuccess значение false
291       Выходит из ближайшего цикла или switch — break;
294     Вызывает check(Actor->GetExternalDataLayerAsset() == ExternalDataLayerAsset)
295     Вызывает check(!Actor->GetContentBundleGuid().IsValid())
296     Объявляет — UPackage* NewPackage = Actor->GetPackage();
297     Вызывает PackagesToSave.Add(NewPackage)
299     Вызывает check(OldActorPackage->GetName() != NewPackage->GetName())
300     Вызывает PackagesToDelete.Add(OldActorPackage)
302     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Converted Actor %ls(%ls) to %ls.", *Actor->GetName(), *NewPackage->GetName(), *ExternalDataLayerAsset->GetName())
304     Вызывает ConvertedActorGuids.Add(It->GetGuid())
308   Перебор — for (const FGuid& ActorGuid : ConvertedActorGuids)
310     Вызывает ContentBundleContainerInstance->RemoveActor(ActorGuid)
313   Если (bContentBundleActorConversionSuccess && bRemoveContentBundleAction)
316     Вызывает GameFeatureData->GetMutableActionsInEditor().Remove(OldAddWPContentAction)
317     Вызывает PackagesToSave.Add(GameFeatureData->GetPackage())
321   Если (bIsNewEDLWorldDataLayers)
323     Вызывает EDLWorldDataLayers->GetPackage()->SetPackageFlags(PKG_NewlyCreated)
327   Перебор — for (UPackage* PackageToSave : PackagesToSave)
329     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Package to save: %ls", *PackageToSave->GetPathName())
332   Перебор — for (UPackage* PackageToDelete : PackagesToDelete)
334     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Package to delete: %ls", *PackageToDelete->GetPathName())
337   Если (bContentBundleActorConversionSuccess && !bReportOnly)
339     Если (!UWorldPartitionBuilder::SavePackages(PackagesToSave.Array(), PackageHelper))
341       Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to save packages. Conversion sanity is not guaranteed. Consult log for details.")
342       Записывает в bContentBundleActorConversionSuccess значение false
344     Иначе
344       Если (!UWorldPartitionBuilder::DeletePackages(PackagesToDelete.Array(), PackageHelper))
346         Вызывает UE_LOGF(LogConvertContentBundleBuilder, Error, "Failed to delete packages. Conversion sanity is not guaranteed. Consult log for details.")
347         Записывает в bContentBundleActorConversionSuccess значение false
351   Если (bContentBundleActorConversionSuccess)
353     Вызывает ConvertedContentBundles.Add(ContentBundle)
354     Вызывает FinalReport.Reserve(FinalReport.Num() + PackagesToSave.Num() + PackagesToDelete.Num() + 5)
355     Вызывает FinalReport.Add(TEXT("------------------------------------------------------------------------"))
356     Вызывает FinalReport.Add(FString::Printf(TEXT("Converted Content Bundle '%s' (%s) to EDL Asset '%s'"), *ContentBundle->GetDisplayName(), *ContentBundle->GetDescriptor()->GetGuid().ToString(), *ExternalDataLayerAsset->GetPathName()))
357     Вызывает FinalReport.Add(TEXT("------------------------------------------------------------------------"))
358     Вызывает FinalReport.Add(FString::Printf(TEXT("[+] Added %d packages: "), PackagesToSave.Num()))
359     Перебор — for (UPackage* PackageToSave : PackagesToSave)
361       Вызывает FinalReport.Add(FString::Printf(TEXT(" |- %s"), *PackageToSave->GetPathName()))
363     Если (PackagesToDelete.Num())
365       Вызывает FinalReport.Add(FString::Printf(TEXT("[+] Deleted %d packages: "), PackagesToDelete.Num()))
366       Перебор — for (UPackage* PackageToDelete : PackagesToDelete)
368         Вызывает FinalReport.Add(FString::Printf(TEXT(" |- %s"), *PackageToDelete->GetPathName()))
372   Иначе
374     Записывает в bIsSuccess значение false
378 Если (SkippedEmptyContentBundles.Num())
380   Вызывает FinalReport.Reserve(FinalReport.Num() + SkippedEmptyContentBundles.Num() + 4)
381   Вызывает FinalReport.Add(TEXT("------------------------------------------------------------------------"))
382   Вызывает FinalReport.Add(FString::Printf(TEXT("%d Skipped Empty Content Bundles: "), SkippedEmptyContentBundles.Num()))
383   Вызывает FinalReport.Add(TEXT("------------------------------------------------------------------------"))
384   Вызывает FinalReport.Add(TEXT("[+] Content Bundles: "))
385   Перебор — for (const TSharedPtr<FContentBundleEditor>& CB : SkippedEmptyContentBundles)
387     Вызывает FinalReport.Add(FString::Printf(TEXT(" |- %s (%s)"), *CB->GetDisplayName(), *CB->GetDescriptor()->GetGuid().ToString()))
391 Объявляет — TArray<TSharedPtr<FContentBundleEditor>> FailedContentBundles;
392 Перебор — for (TSharedPtr<FContentBundleEditor>& ContentBundle : ContentBundlesToProcess)
394   Если (!ConvertedContentBundles.Contains(ContentBundle) && !SkippedEmptyContentBundles.Contains(ContentBundle))
396     Вызывает FailedContentBundles.Add(ContentBundle)
400 Если (FailedContentBundles.Num())
402   Вызывает FinalReport.Reserve(FinalReport.Num() + FailedContentBundles.Num() + 4)
403   Вызывает FinalReport.Add(TEXT("------------------------------------------------------------------------"))
404   Вызывает FinalReport.Add(FString::Printf(TEXT("%d Failed Content Bundle Conversions: "), FailedContentBundles.Num()))
405   Вызывает FinalReport.Add(TEXT("------------------------------------------------------------------------"))
406   Вызывает FinalReport.Add(TEXT("[+] Content Bundles: "))
407   Перебор — for (const TSharedPtr<FContentBundleEditor>& CB : FailedContentBundles)
409     Вызывает FinalReport.Add(FString::Printf(TEXT(" |- %s (%s)"), *CB->GetDisplayName(), *CB->GetDescriptor()->GetGuid().ToString()))
413 Если (FinalReport.Num())
415   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "=================================================================================================")
416   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "Content Bundle Conversion : Found(%d) | Converted(%d) | Empty(%d) | Failed(%d)", ContentBundlesToProcess.Num(), ConvertedContentBundles.Num(), SkippedEmptyContentBundles.Num(), FailedContentBundles.Num())
417   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "=================================================================================================")
418   Перебор — for (const FString& Str : FinalReport)
420     Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "%ls", *Str)
422   Вызывает UE_LOGF(LogConvertContentBundleBuilder, Log, "=================================================================================================")
425 Возвращает bIsSuccess
```

<a id="sym-612277"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal::__anon57fc45be0102

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 178 · function

```
UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal::__anon57fc45be0102(UGameFeatureAction* Action)
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [ExternalDataLayerAsset]
178 Возвращает Action && Action->IsA<UGameFeatureAction_AddWorldPartitionContent>() && Cast<UGameFeatureAction_AddWorldPartitionContent>(Action)->GetExternalDataLayerAsset() == ExternalDataLayerAsset
```

<a id="sym-612278"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal::__anon57fc45be0202

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 183 · function

```
UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal::__anon57fc45be0202(UGameFeatureAction* Action)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [ExternalDataLayerAsset]
183 Возвращает Action && Action->IsA<UGameFeatureAction_AddWorldPartitionContent>() && Cast<UGameFeatureAction_AddWorldPartitionContent>(Action)->GetExternalDataLayerAsset() == nullptr
```

<a id="sym-612279"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal::__anon57fc45be0302

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 277 · function

```
UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal::__anon57fc45be0302(const UClass* HLODClass)
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — [ActorClass = Actor->GetClass()]
277 Возвращает ActorClass->IsChildOf(HLODClass)
```

<a id="sym-612280"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::GetOrCreateExternalDataLayerAsset

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.cpp, строка 428 · function

```
UExternalDataLayerAsset * UGameFeatureActionConvertContentBundleWorldPartitionBuilder::GetOrCreateExternalDataLayerAsset(const UContentBundleDescriptor * InContentBundleDescriptor,UExternalDataLayerFactory * InExternalDataLayerFactory,TSet<UPackage * > & OutPackagesToSave) const
```

AST · строки 428–449

```
430 Объявляет — const FString ContentBundleDescriptorPackage = InContentBundleDescriptor->GetPackage()->GetName();
431 Объявляет — const FString AssetPath = FString(FPathViews::GetMountPointNameFromPath(ContentBundleDescriptorPackage, nullptr, false)) / DestinationFolder;
432 Объявляет — const FString AssetName = UPackageTools::SanitizePackageName(InContentBundleDescriptor->GetDisplayName());
433 Объявляет — const FString PackageName = AssetPath / AssetName;
434 Объявляет — const FSoftObjectPath Path(FTopLevelAssetPath(FName(PackageName), FName(AssetName)).ToString());
435 Объявляет — const FString ObjectPath = Path.ToString();
436 Если (UExternalDataLayerAsset* ExistingExternalDataLayerAsset = LoadObject<UExternalDataLayerAsset>(nullptr, *ObjectPath, nullptr, LOAD_Quiet | LOAD_NoWarn))
438   Возвращает ExistingExternalDataLayerAsset
441 Объявляет — UObject* Asset = IAssetTools::Get().CreateAsset(AssetName, AssetPath, UExternalDataLayerAsset::StaticClass(), InExternalDataLayerFactory);
442 Объявляет — UExternalDataLayerAsset* NewExternalDataLayerAsset = Asset ? CastChecked<UExternalDataLayerAsset>(Asset) : nullptr;
443 Вызывает UE_CLOGF(!NewExternalDataLayerAsset, LogConvertContentBundleBuilder, Error, "Failed to create external data layer asset for %ls.", *InContentBundleDescriptor->GetDisplayName())
444 Если (NewExternalDataLayerAsset)
446   Вызывает OutPackagesToSave.Add(NewExternalDataLayerAsset->GetPackage())
448 Возвращает NewExternalDataLayerAsset
```

<a id="sym-612281"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RequiresCommandletRendering

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.h, строка 20 · function

```
bool UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-612282"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::GetLoadingMode

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.h, строка 21 · function

```
ELoadingMode UGameFeatureActionConvertContentBundleWorldPartitionBuilder::GetLoadingMode() const
```

AST · строки 21–21

```
21 Возвращает ELoadingMode::Custom
```

<a id="sym-612283"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::PreRun

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.h, строка 22 · prototype

```
bool UGameFeatureActionConvertContentBundleWorldPartitionBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0613.md#sym-612275)

<a id="sym-612284"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.h, строка 23 · prototype

```
bool UGameFeatureActionConvertContentBundleWorldPartitionBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

[Разбор связанной реализации](symbols-0613.md#sym-612276)

<a id="sym-612285"></a>

## UGameFeatureActionConvertContentBundleWorldPartitionBuilder::GetOrCreateExternalDataLayerAsset

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureActionConvertContentBundleWorldPartitionBuilder.h, строка 27 · prototype

```
UExternalDataLayerAsset * UGameFeatureActionConvertContentBundleWorldPartitionBuilder::GetOrCreateExternalDataLayerAsset(const UContentBundleDescriptor * InContentBundleDescriptor,UExternalDataLayerFactory * InExternalDataLayerFactory,TSet<UPackage * > & OutPackagesToSave) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612280)

<a id="sym-612286"></a>

## FGameFeatureDataDetailsCustomization::MakeInstance

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 32 · function

```
TSharedRef<IDetailCustomization> FGameFeatureDataDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FGameFeatureDataDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MakeShareable(new FGameFeatureDataDetailsCustomization)
```

<a id="sym-612287"></a>

## FGameFeatureDataDetailsCustomization::CustomizeDetails

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 37 · function

```
void FGameFeatureDataDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 37–206

```
39 Записывает в ErrorTextWidget значение SNew(SErrorText) .ToolTipText(LOCTEXT("ErrorTooltip", "The error raised while attempting to change the state of this feature"))
43 Объявляет — IDetailCategoryBuilder& TopCategory = DetailBuilder.EditCategory("Feature State", FText::GetEmpty(), ECategoryPriority::Important);
45 Вызывает PluginURL.Reset()
46 Вызывает ObjectsBeingCustomized.Empty()
47 Вызывает DetailBuilder.GetObjectsBeingCustomized(/*out*/ ObjectsBeingCustomized)
49 Если (ObjectsBeingCustomized.Num() == 1 && !ObjectsBeingCustomized[0]->GetPackage()->HasAnyPackageFlags(PKG_ForDiffing))
51   Объявляет — const UGameFeatureData* GameFeature = CastChecked<const UGameFeatureData>(ObjectsBeingCustomized[0]);
53   Объявляет — TArray<FString> PathParts;
54   Вызывает GameFeature->GetOutermost()->GetName().ParseIntoArray(PathParts, TEXT("/"))
56   Объявляет — UGameFeaturesSubsystem& Subsystem = UGameFeaturesSubsystem::Get();
57   Вызывает Subsystem.GetPluginURLByName(PathParts[0], /*out*/ PluginURL)
58   Записывает в PluginPtr значение IPluginManager::Get().FindPlugin(PathParts[0])
60   Объявляет — const float Padding = 8.0f;
62   Если (PluginPtr.IsValid())
64     Объявляет — const FString ShortFilename = FPaths::GetCleanFilename(PluginPtr->GetDescriptorFileName());
65     Объявляет — FDetailWidgetRow& EditPluginRow = TopCategory.AddCustomRow(LOCTEXT("InitialStateSearchText", "Initial State Edit Plugin")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("InitialState", "Initial State")) .ToolTipText(LOCTEXT("InitialStateTooltip", "The initial or default state of this game feature (determines the state that it will be in at game/editor startup)")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, Padding, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FGameFeatureDataDetailsCustomization::GetInitialStateText) .Font(DetailBuilder.GetDetailFont()) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("EditPluginButton", "Edit Plugin")) .OnClicked_Lambda([this]() { IModularFeatures& ModularFeatures = IModularFeatures::Get(); if (ModularFeatures.IsModularFeatureAvailable(EditorFeatures::PluginsEditor)) { ModularFeatures.GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor).OpenPluginEditor(PluginPtr.ToSharedRef(), nullptr, FSimpleDelegate()); } else { FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CannotEditPlugin_PluginBrowserDisabled", "Cannot open plugin editor because the PluginBrowser plugin is disabled)")); } return FReply::Handled(); }) ] ];
111   Объявляет — FDetailWidgetRow& ControlRow = TopCategory.AddCustomRow(LOCTEXT("ControlSearchText", "Plugin State Control")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CurrentState", "Current State")) .ToolTipText(LOCTEXT("CurrentStateTooltip", "The current state of this game feature")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() .MinDesiredWidth(400.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SGameFeatureStateWidget) .CurrentState(this, &FGameFeatureDataDetailsCustomization::GetCurrentState) .OnStateChanged(this, &FGameFeatureDataDetailsCustomization::ChangeDesiredState) ] +SVerticalBox::Slot() .HAlign(HAlign_Left) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) .Visibility(this, &FGameFeatureDataDetailsCustomization::GetVisbililty) +SHorizontalBox::Slot() .AutoWidth() .Padding(Padding) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Lock")) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(0.f, Padding, Padding, Padding)) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt(300.0f) .Text(LOCTEXT("Active_PreventingEditing", "Deactivate the feature before editing the Game Feature Data")) .Font(DetailBuilder.GetDetailFont()) .ColorAndOpacity(FAppStyle::Get().GetSlateColor(TEXT("Colors.AccentYellow"))) ] ] +SVerticalBox::Slot() .HAlign(HAlign_Center) [ ErrorTextWidget.ToSharedRef() ] ];
164   Объявляет — FDetailWidgetRow& TagsRow = TopCategory.AddCustomRow(LOCTEXT("TagSearchText", "Gameplay Tag Config Path")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TagConfigPath", "Gameplay Tag Config Path")) .ToolTipText(LOCTEXT("TagConfigPathTooltip", "Path to search for Gameplay Tag ini files. To create feature-specific tags use Add New Tag Source with this path and then Add New Gameplay Tag with that Tag Source.")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() .MinDesiredWidth(400.0f) [ SNew(STextBlock) .Text(this, &FGameFeatureDataDetailsCustomization::GetTagConfigPathText) .Font(DetailBuilder.GetDetailFont()) ];
180   Если (FPlatformMisc::IsDebuggerPresent())
182     Объявляет — const FText Label = LOCTEXT("BreakStateLabel", "Break when State changes");
183     Объявляет — const FText Tooltip = LOCTEXT("BreakStateTooltip", "When enabled, will trigger a breakpoint any time the state of this plugin changes");
184     Операция — TopCategory.AddCustomRow(Label) .NameContent() [ SNew(STextBlock) .Text(Label) .ToolTipText(Tooltip) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked( this, &FGameFeatureDataDetailsCustomization::GetDebugStateEnabled) .OnCheckStateChanged( this, &FGameFeatureDataDetailsCustomization::SetDebugStateEnabled) .ToolTipText(Tooltip) ]
```

<a id="sym-612288"></a>

## FGameFeatureDataDetailsCustomization::CustomizeDetails::__anon33d5549a0102

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 94 · function

```
FGameFeatureDataDetailsCustomization::CustomizeDetails::__anon33d5549a0102()
```

Лямбда AST · строки 94–105

```
93 Захват лямбды — [this]
95 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
96 Если (ModularFeatures.IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
98   Вызывает ModularFeatures.GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor).OpenPluginEditor(PluginPtr.ToSharedRef(), nullptr, FSimpleDelegate())
100 Иначе
102   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CannotEditPlugin_PluginBrowserDisabled", "Cannot open plugin editor because the PluginBrowser plugin is disabled)"))
104 Возвращает FReply::Handled()
```

<a id="sym-612289"></a>

## FGameFeatureDataDetailsCustomization::ChangeDesiredState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 208 · function

```
void FGameFeatureDataDetailsCustomization::ChangeDesiredState(EGameFeaturePluginState DesiredState)
```

AST · строки 208–232

```
210 Объявляет — EGameFeatureTargetState TargetState = EGameFeatureTargetState::Installed;
211 Выбор ветви — switch (DesiredState)
213   Ветка EGameFeaturePluginState::Installed
214     Записывает в TargetState значение EGameFeatureTargetState::Installed
215     Выходит из ближайшего цикла или switch — break;
216   Ветка EGameFeaturePluginState::Registered
217     Записывает в TargetState значение EGameFeatureTargetState::Registered
218     Выходит из ближайшего цикла или switch — break;
219   Ветка EGameFeaturePluginState::Loaded
220     Записывает в TargetState значение EGameFeatureTargetState::Loaded
221     Выходит из ближайшего цикла или switch — break;
222   Ветка EGameFeaturePluginState::Active
223     Записывает в TargetState значение EGameFeatureTargetState::Active
224     Выходит из ближайшего цикла или switch — break;
227 Вызывает ErrorTextWidget->SetError(FText::GetEmpty())
228 Объявляет — const TWeakPtr<FGameFeatureDataDetailsCustomization> WeakThisPtr = StaticCastSharedRef<FGameFeatureDataDetailsCustomization>(AsShared());
230 Объявляет — UGameFeaturesSubsystem& Subsystem = UGameFeaturesSubsystem::Get();
231 Вызывает Subsystem.ChangeGameFeatureTargetState(PluginURL, TargetState, FGameFeaturePluginDeactivateComplete::CreateStatic(&FGameFeatureDataDetailsCustomization::OnOperationCompletedOrFailed, WeakThisPtr))
```

<a id="sym-612290"></a>

## FGameFeatureDataDetailsCustomization::GetCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 235 · function

```
EGameFeaturePluginState FGameFeatureDataDetailsCustomization::GetCurrentState() const
```

AST · строки 235–242

```
237 Если (PluginURL.IsEmpty())
239   Возвращает EGameFeaturePluginState::Uninitialized
241 Возвращает UGameFeaturesSubsystem::Get().GetPluginState(PluginURL)
```

<a id="sym-612291"></a>

## FGameFeatureDataDetailsCustomization::GetVisbililty

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 244 · function

```
EVisibility FGameFeatureDataDetailsCustomization::GetVisbililty() const
```

AST · строки 244–247

```
246 Возвращает (GetCurrentState() == EGameFeaturePluginState::Active) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-612292"></a>

## FGameFeatureDataDetailsCustomization::GetDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 249 · function

```
ECheckBoxState FGameFeatureDataDetailsCustomization::GetDebugStateEnabled() const
```

AST · строки 249–256

```
251 Если (PluginURL.IsEmpty())
253   Возвращает ECheckBoxState::Undetermined
255 Возвращает UGameFeaturesSubsystem::Get().GetPluginDebugStateEnabled(PluginURL) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-612293"></a>

## FGameFeatureDataDetailsCustomization::SetDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 258 · function

```
void FGameFeatureDataDetailsCustomization::SetDebugStateEnabled(ECheckBoxState InCheckState)
```

AST · строки 258–264

```
260 Если (!PluginURL.IsEmpty())
262   Возвращает UGameFeaturesSubsystem::Get().SetPluginDebugStateEnabled(PluginURL, InCheckState == ECheckBoxState::Checked)
```

<a id="sym-612294"></a>

## FGameFeatureDataDetailsCustomization::GetInitialStateText

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 266 · function

```
FText FGameFeatureDataDetailsCustomization::GetInitialStateText() const
```

AST · строки 266–271

```
268 Объявляет — const EBuiltInAutoState AutoState = UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState(PluginPtr->GetDescriptor().CachedJson, FString());
269 Объявляет — const EGameFeaturePluginState InitialState = UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(AutoState);
270 Возвращает SGameFeatureStateWidget::GetDisplayNameOfState(InitialState)
```

<a id="sym-612295"></a>

## FGameFeatureDataDetailsCustomization::GetTagConfigPathText

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 273 · function

```
FText FGameFeatureDataDetailsCustomization::GetTagConfigPathText() const
```

AST · строки 273–288

```
275 Если (PluginURL.IsEmpty())
277   Возвращает LOCTEXT("TagConfigPathInvalid", "Invalid Plugin")
280 Объявляет — FString PluginFile = UGameFeaturesSubsystem::Get().GetPluginFilenameFromPluginURL(PluginURL);
281 Объявляет — FString PluginFolder = FPaths::GetPath(PluginFile);
282 Объявляет — FString TagFolder = PluginFolder / TEXT("Config") / TEXT("Tags");
283 Если (FPaths::IsUnderDirectory(TagFolder, FPaths::ProjectDir()))
285   Вызывает FPaths::MakePathRelativeTo(TagFolder, *FPaths::ProjectDir())
287 Возвращает FText::AsCultureInvariant(TagFolder)
```

<a id="sym-612296"></a>

## FGameFeatureDataDetailsCustomization::OnOperationCompletedOrFailed

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.cpp, строка 290 · function

```
void FGameFeatureDataDetailsCustomization::OnOperationCompletedOrFailed(const UE::GameFeatures::FResult & Result,const TWeakPtr<FGameFeatureDataDetailsCustomization> WeakThisPtr)
```

AST · строки 290–300

```
292 Если (Result.HasError())
294   Объявляет — TSharedPtr<FGameFeatureDataDetailsCustomization> StrongThis = WeakThisPtr.Pin();
295   Если (StrongThis.IsValid())
297     Вызывает StrongThis->ErrorTextWidget->SetError(FText::AsCultureInvariant(Result.GetError()))
```

<a id="sym-612297"></a>

## FGameFeatureDataDetailsCustomization::MakeInstance

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 25 · prototype

```
TSharedRef<IDetailCustomization> FGameFeatureDataDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0613.md#sym-612286)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-612298"></a>

## FGameFeatureDataDetailsCustomization::CustomizeDetails

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 28 · prototype

```
void FGameFeatureDataDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0613.md#sym-612287)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-612299"></a>

## FGameFeatureDataDetailsCustomization::ChangeDesiredState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 32 · prototype

```
void FGameFeatureDataDetailsCustomization::ChangeDesiredState(EGameFeaturePluginState State)
```

[Разбор связанной реализации](symbols-0613.md#sym-612289)

<a id="sym-612300"></a>

## FGameFeatureDataDetailsCustomization::GetCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 34 · prototype

```
EGameFeaturePluginState FGameFeatureDataDetailsCustomization::GetCurrentState() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612290)

<a id="sym-612301"></a>

## FGameFeatureDataDetailsCustomization::GetVisbililty

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 35 · prototype

```
EVisibility FGameFeatureDataDetailsCustomization::GetVisbililty() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612291)

<a id="sym-612302"></a>

## FGameFeatureDataDetailsCustomization::GetDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 37 · prototype

```
ECheckBoxState FGameFeatureDataDetailsCustomization::GetDebugStateEnabled() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612292)

<a id="sym-612303"></a>

## FGameFeatureDataDetailsCustomization::SetDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 38 · prototype

```
void FGameFeatureDataDetailsCustomization::SetDebugStateEnabled(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612293)

<a id="sym-612304"></a>

## FGameFeatureDataDetailsCustomization::GetInitialStateText

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 40 · prototype

```
FText FGameFeatureDataDetailsCustomization::GetInitialStateText() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612294)

<a id="sym-612305"></a>

## FGameFeatureDataDetailsCustomization::GetTagConfigPathText

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 41 · prototype

```
FText FGameFeatureDataDetailsCustomization::GetTagConfigPathText() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612295)

<a id="sym-612306"></a>

## FGameFeatureDataDetailsCustomization::OnOperationCompletedOrFailed

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeatureDataDetailsCustomization.h, строка 43 · prototype

```
void FGameFeatureDataDetailsCustomization::OnOperationCompletedOrFailed(const UE::GameFeatures::FResult & Result,const TWeakPtr<FGameFeatureDataDetailsCustomization> WeakThisPtr)
```

[Разбор связанной реализации](symbols-0613.md#sym-612296)

<a id="sym-612307"></a>

## FGameFeaturePluginMetadataCustomization::CustomizeDetails

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.cpp, строка 19 · function

```
void FGameFeaturePluginMetadataCustomization::CustomizeDetails(FPluginEditingContext & InPluginContext,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–42

```
21 Записывает в Plugin значение InPluginContext.PluginBeingEdited
23 Объявляет — const EBuiltInAutoState AutoState = UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState(Plugin->GetDescriptor().CachedJson, FString());
24 Записывает в InitialState значение UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(AutoState)
26 Объявляет — IDetailCategoryBuilder& TopCategory = DetailBuilder.EditCategory("Game Features", FText::GetEmpty(), ECategoryPriority::Important);
28 Объявляет — FDetailWidgetRow& ControlRow = TopCategory.AddCustomRow(LOCTEXT("ControlSearchText", "Plugin State Control")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("InitialState", "Initial State")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SGameFeatureStateWidget) .ToolTipText(LOCTEXT("DefaultStateSwitcherTooltip", "Change the default initial state of this game feature")) .CurrentState(this, &FGameFeaturePluginMetadataCustomization::GetDefaultState) .OnStateChanged(this, &FGameFeaturePluginMetadataCustomization::ChangeDefaultState) ];
```

<a id="sym-612308"></a>

## FGameFeaturePluginMetadataCustomization::CommitEdits

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.cpp, строка 44 · function

```
void FGameFeaturePluginMetadataCustomization::CommitEdits(FPluginDescriptor & Descriptor)
```

AST · строки 44–67

```
46 Объявляет — FString StateStr;
47 Выбор ветви — switch (InitialState)
49   Ветка EGameFeaturePluginState::Installed
50     Записывает в StateStr значение TEXT("Installed")
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EGameFeaturePluginState::Registered
53     Записывает в StateStr значение TEXT("Registered")
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EGameFeaturePluginState::Loaded
56     Записывает в StateStr значение TEXT("Loaded")
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EGameFeaturePluginState::Active
59     Записывает в StateStr значение TEXT("Active")
60     Выходит из ближайшего цикла или switch — break;
63 Если (ensure(!StateStr.IsEmpty()))
65   Записывает в Descriptor.AdditionalFieldsToWrite.FindOrAdd(TEXT("BuiltInInitialFeatureState")) значение MakeShared<FJsonValueString>(StateStr)
```

<a id="sym-612309"></a>

## FGameFeaturePluginMetadataCustomization::GetDefaultState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.cpp, строка 69 · function

```
EGameFeaturePluginState FGameFeaturePluginMetadataCustomization::GetDefaultState() const
```

AST · строки 69–72

```
71 Возвращает InitialState
```

<a id="sym-612310"></a>

## FGameFeaturePluginMetadataCustomization::ChangeDefaultState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.cpp, строка 74 · function

```
void FGameFeaturePluginMetadataCustomization::ChangeDefaultState(EGameFeaturePluginState DesiredState)
```

Выполняет присваивание InitialState из DesiredState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в InitialState значение DesiredState
```

<a id="sym-612311"></a>

## FGameFeaturePluginMetadataCustomization::CustomizeDetails

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.h, строка 19 · prototype

```
void FGameFeaturePluginMetadataCustomization::CustomizeDetails(FPluginEditingContext & InPluginContext,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0613.md#sym-612307)

<a id="sym-612312"></a>

## FGameFeaturePluginMetadataCustomization::CommitEdits

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.h, строка 21 · prototype

```
void FGameFeaturePluginMetadataCustomization::CommitEdits(FPluginDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-0613.md#sym-612308)

<a id="sym-612313"></a>

## FGameFeaturePluginMetadataCustomization::GetDefaultState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.h, строка 23 · prototype

```
EGameFeaturePluginState FGameFeaturePluginMetadataCustomization::GetDefaultState() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612309)

<a id="sym-612314"></a>

## FGameFeaturePluginMetadataCustomization::ChangeDefaultState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginMetadataCustomization.h, строка 25 · prototype

```
void FGameFeaturePluginMetadataCustomization::ChangeDefaultState(EGameFeaturePluginState DesiredState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612310)

<a id="sym-612315"></a>

## FGameFeaturePluginTemplateDescription::FGameFeaturePluginTemplateDescription

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 19 · function

```
FGameFeaturePluginTemplateDescription::FGameFeaturePluginTemplateDescription(FText InName,FText InDescription,FString InOnDiskPath,FString InDefaultSubfolder,FString InDefaultPluginName,TSubclassOf<UGameFeatureData> GameFeatureDataClassOverride,FString GameFeatureDataNameOverride,EPluginEnabledByDefault InEnabledByDefault,FString InPostCreatePythonScriptPath,FString InPostCreatePythonScriptArguments)
```

AST · строки 19–29

```
20 Инициализирует — : FPluginTemplateDescription(InName, InDescription, InOnDiskPath, /*bCanContainContent=*/ true, EHostType::Runtime, ELoadingPhase::Default, /*InSupportsContentOnlyProjects=*/ true, InPostCreatePythonScriptPath, InPostCreatePythonScriptArguments)
22 Записывает в SortPriority значение 10
23 Записывает в bCanBePlacedInEngine значение false
24 Записывает в DefaultSubfolder значение InDefaultSubfolder
25 Записывает в DefaultPluginName значение InDefaultPluginName
26 Записывает в GameFeatureDataName значение !GameFeatureDataNameOverride.IsEmpty() ? GameFeatureDataNameOverride : FString()
27 Записывает в GameFeatureDataClass значение GameFeatureDataClassOverride != nullptr ? GameFeatureDataClassOverride : TSubclassOf<UGameFeatureData>(UGameFeatureData::StaticClass())
28 Записывает в PluginEnabledByDefault значение InEnabledByDefault
```

<a id="sym-612316"></a>

## FGameFeaturePluginTemplateDescription::ValidatePathForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 31 · function

```
bool FGameFeaturePluginTemplateDescription::ValidatePathForPlugin(const FString & ProposedAbsolutePluginPath,FText & OutErrorMessage)
```

AST · строки 31–41

```
33 Если (!IsRootedInGameFeaturesRoot(ProposedAbsolutePluginPath))
35   Записывает в OutErrorMessage значение LOCTEXT("InvalidPathForGameFeaturePlugin", "Game features must be inside the Plugins/GameFeatures folder")
36   Возвращает false
39 Записывает в OutErrorMessage значение FText::GetEmpty()
40 Возвращает true
```

<a id="sym-612317"></a>

## FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateSelected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 43 · function

```
void FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateSelected(FString & InOutPath)
```

AST · строки 43–49

```
45 Если (!IsRootedInGameFeaturesRoot(InOutPath))
47   Записывает в InOutPath значение GetGameFeatureRoot()
```

<a id="sym-612318"></a>

## FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateUnselected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 51 · function

```
void FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateUnselected(FString & InOutPath)
```

AST · строки 51–55

```
53 Записывает в InOutPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::ProjectPluginsDir())
54 Вызывает FPaths::MakePlatformFilename(InOutPath)
```

<a id="sym-612319"></a>

## FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 57 · function

```
void FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected(FText & OutPluginNameText)
```

AST · строки 57–60

```
59 Записывает в OutPluginNameText значение FText::FromString(DefaultPluginName)
```

<a id="sym-612320"></a>

## FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 62 · function

```
void FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected(FText & OutPluginNameText)
```

AST · строки 62–65

```
64 Записывает в OutPluginNameText значение FText::GetEmpty()
```

<a id="sym-612321"></a>

## FGameFeaturePluginTemplateDescription::CustomizeDescriptorBeforeCreation

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 67 · function

```
void FGameFeaturePluginTemplateDescription::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

AST · строки 67–80

```
69 Записывает в Descriptor.bExplicitlyLoaded значение true
70 Записывает в Descriptor.AdditionalFieldsToWrite.FindOrAdd(TEXT("BuiltInInitialFeatureState")) значение MakeShared<FJsonValueString>(TEXT("Active"))
71 Записывает в Descriptor.Category значение TEXT("Game Features")
74 Записывает в Descriptor.EnabledByDefault значение PluginEnabledByDefault
76 Если (Descriptor.Modules.Num() > 0)
78   Записывает в Descriptor.Modules[0].Name значение FName(*(Descriptor.Modules[0].Name.ToString() + TEXT("Runtime")))
```

<a id="sym-612322"></a>

## FGameFeaturePluginTemplateDescription::OnPluginCreated

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 82 · function

```
void FGameFeaturePluginTemplateDescription::OnPluginCreated(TSharedPtr<IPlugin> NewPlugin)
```

AST · строки 82–120

```
85 Объявляет — TArray<FAssetData> ObjectList;
86 Объявляет — FARFilter AssetFilter;
87 Вызывает AssetFilter.ClassPaths.Add(UGameFeatureData::StaticClass()->GetClassPathName())
88 Вызывает AssetFilter.PackagePaths.Add(FName(NewPlugin->GetMountedAssetPath()))
89 Записывает в AssetFilter.bRecursiveClasses значение true
90 Записывает в AssetFilter.bRecursivePaths значение true
92 Вызывает IAssetRegistry::GetChecked().GetAssets(AssetFilter, ObjectList)
94 Объявляет — UObject* GameFeatureDataAsset = nullptr;
96 Если (ObjectList.Num() <= 0)
99   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
100   Объявляет — FString const& AssetName = !GameFeatureDataName.IsEmpty() ? GameFeatureDataName : NewPlugin->GetName();
101   Записывает в GameFeatureDataAsset значение AssetToolsModule.Get().CreateAsset(AssetName, NewPlugin->GetMountedAssetPath(), GameFeatureDataClass, /*Factory=*/ nullptr)
103 Иначе
105   Записывает в GameFeatureDataAsset значение ObjectList[0].GetAsset()
110 Объявляет — auto AdditionalFilter = [](const FString&, const FGameFeaturePluginDetails&, FBuiltInGameFeaturePluginBehaviorOptions&) -> bool { return true; };
111 Вызывает UGameFeaturesSubsystem::Get().LoadBuiltInGameFeaturePlugin(NewPlugin.ToSharedRef(), AdditionalFilter, FGameFeaturePluginLoadComplete::CreateLambda([GameFeatureDataAsset](const UE::GameFeatures::FResult&) { // Edit the new game feature data if (GameFeatureDataAsset != nullptr) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(GameFeatureDataAsset); } }))
```

<a id="sym-612323"></a>

## FGameFeaturePluginTemplateDescription::OnPluginCreated::__anon5a678f8c0102

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 110 · function

```
bool FGameFeaturePluginTemplateDescription::OnPluginCreated::__anon5a678f8c0102(const FString&, const FGameFeaturePluginDetails&, FBuiltInGameFeaturePluginBehaviorOptions&)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Возвращает true
```

<a id="sym-612324"></a>

## FGameFeaturePluginTemplateDescription::OnPluginCreated::__anon5a678f8c0202

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 113 · function

```
FGameFeaturePluginTemplateDescription::OnPluginCreated::__anon5a678f8c0202(const UE::GameFeatures::FResult&)
```

Лямбда AST · строки 113–119

```
112 Захват лямбды — [GameFeatureDataAsset]
115 Если (GameFeatureDataAsset != nullptr)
117   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(GameFeatureDataAsset)
```

<a id="sym-612325"></a>

## FGameFeaturePluginTemplateDescription::GetGameFeatureRoot

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 122 · function

```
FString FGameFeaturePluginTemplateDescription::GetGameFeatureRoot() const
```

AST · строки 122–134

```
124 Объявляет — FString Result = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*(FPaths::ProjectPluginsDir() / TEXT("GameFeatures/")));
127 Если (!DefaultSubfolder.IsEmpty())
129   Обновляет Result операцией /= с DefaultSubfolder + TEXT("/")
132 Вызывает FPaths::MakePlatformFilename(Result)
133 Возвращает Result
```

<a id="sym-612326"></a>

## FGameFeaturePluginTemplateDescription::IsRootedInGameFeaturesRoot

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturePluginTemplate.cpp, строка 136 · function

```
bool FGameFeaturePluginTemplateDescription::IsRootedInGameFeaturesRoot(const FString & InStr) const
```

AST · строки 136–140

```
138 Объявляет — const FString ConvertedPath = FPaths::ConvertRelativePathToFull(FPaths::CreateStandardFilename(InStr / TEXT("test.uplugin")));
139 Возвращает GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(ConvertedPath)
```

<a id="sym-612327"></a>

## __anonf16ae2410102

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 34 · function

```
__anonf16ae2410102(const TArray<FString>& Args)
```

Лямбда AST · строки 34–209

```
33 Захват лямбды — []
35 Объявляет — const UGameFeaturesSubsystem& GameFeatures = UGameFeaturesSubsystem::Get();
38 Объявляет — TArray<const FString*> DisabledPlugins;
39 Объявляет — TArray<const FString*> DisallowedPlugins;
41 Вызывает DisabledPlugins.Reserve(32)
42 Вызывает DisallowedPlugins.Reserve(32)
44 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
45 Объявляет — const UGameFeaturesSubsystemSettings& Settings = *GetDefault<UGameFeaturesSubsystemSettings>();
47 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = PluginManager.GetDiscoveredPlugins();
48 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
50   Объявляет — const FString& DescriptorFileName = Plugin->GetDescriptorFileName();
51   Если (Settings.IsValidGameFeaturePlugin(DescriptorFileName))
53     Если (!Plugin->IsEnabled())
55       Вызывает DisabledPlugins.Add(&Plugin->GetName())
57     Иначе
59       Объявляет — FString PluginURL;
60       Вызывает GameFeatures.GetBuiltInGameFeaturePluginURL(Plugin, PluginURL)
61       Если (!GameFeatures.IsPluginAllowed(PluginURL))
63         Вызывает DisallowedPlugins.Add(&Plugin->GetName())
71 Объявляет — int32 RegisteredCount = 0;
72 Объявляет — TMap<const UClass*, TArray<FString>> ActionUses;
74 Вызывает ActionUses.Reserve(128)
76 Объявляет — auto VisitGFP = [&RegisteredCount, &ActionUses](const UGameFeatureData* Data) { RegisteredCount++; FString PluginName; Data->GetPluginName(PluginName); const TArray<UGameFeatureAction*>& Actions = Data->GetActions(); for (const UGameFeatureAction* Action : Actions) { const UClass* Class = Action->GetClass(); TArray<FString>& Plugins = ActionUses.FindOrAdd(Class); Plugins.Add(PluginName); } };
92 Вызывает GameFeatures.ForEachRegisteredGameFeature<UGameFeatureData>(VisitGFP)
94 Вызывает ActionUses.ValueSort([](const TArray<FString>& A, const TArray<FString>& B) { return A.Num() > B.Num(); })
99 Объявляет — bool bDetails = Args.Contains(TEXT("-Details"));
100 Объявляет — bool bSummary = Args.Contains(TEXT("-Summary")) || !bDetails;
101 Объявляет — bool bCsv = Args.Contains(TEXT("-Csv"));
103 Объявляет — TStringBuilder<1024> Msg;
104 Операция — Msg << TEXT("Game Feature Action usage\n")
106 Если (bSummary)
108   Если (!DisabledPlugins.IsEmpty())
110     Операция — Msg << TEXT("Disabled Game Feature Plugins (Action usage for these will not be displayed): ") << DisabledPlugins.Num() << TEXT("\n")
113   Если (!DisallowedPlugins.IsEmpty())
115     Операция — Msg << TEXT("Disallowed built-in Game Feature Plugins (Action usage for these will not be displayed): ") << DisallowedPlugins.Num() << TEXT("\n")
118   Операция — Msg << TEXT("Registered Game Feature Plugins: ") << RegisteredCount << TEXT("\n")
119   Если (!ActionUses.IsEmpty())
121     Операция — Msg << TEXT("Game Feature Action usage:\n{\n")
122     Перебор — for (TPair<const UClass*, TArray<FString>>& Pair : ActionUses)
124       Операция — Msg << TEXT("\t") << Pair.Key->GetFName() << TEXT(": ") << Pair.Value.Num() << TEXT("\n")
126     Операция — Msg << TEXT("}\n")
128   Иначе
130     Операция — Msg << TEXT("No Game Feature Actions found\n")
134 Если (bDetails)
136   Если (bCsv)
138     Операция — Msg << TEXT("Plugin Name,Action Class\n")
140     Если (!DisabledPlugins.IsEmpty())
142       Перебор — for (const FString* PluginName : DisabledPlugins)
144         Операция — Msg << *PluginName << TEXT(",Disabled\n")
148     Если (!DisallowedPlugins.IsEmpty())
150       Перебор — for (const FString* PluginName : DisallowedPlugins)
152         Операция — Msg << *PluginName << TEXT(",Disallowed\n")
156     Перебор — for (TPair<const UClass*, TArray<FString>>& Pair : ActionUses)
158       Объявляет — FName ActionName = Pair.Key->GetFName();
159       Перебор — for (const FString& PluginName : Pair.Value)
161         Операция — Msg << PluginName << TEXT(",") << ActionName << TEXT("\n")
165   Иначе
167     Если (!DisabledPlugins.IsEmpty())
169       Операция — Msg << TEXT("Disabled Game Feature Plugins (Action usage for these will not be displayed):\n{\n")
170       Перебор — for (const FString* PluginName : DisabledPlugins)
172         Операция — Msg << TEXT("\t") << *PluginName << TEXT("\n")
174       Операция — Msg << TEXT("}\n")
177     Если (!DisallowedPlugins.IsEmpty())
179       Операция — Msg << TEXT("Disallowed built-in Game Feature Plugins (Action usage for these will not be displayed):\n{\n")
180       Перебор — for (const FString* PluginName : DisallowedPlugins)
182         Операция — Msg << TEXT("\t") << *PluginName << TEXT("\n")
184       Операция — Msg << TEXT("}\n")
187     Операция — Msg << TEXT("Game Feature Action usage:\n{\n")
188     Перебор — for (TPair<const UClass*, TArray<FString>>& Pair : ActionUses)
190       Объявляет — FName ActionName = Pair.Key->GetFName();
192       Операция — Msg << TEXT("\t") << ActionName << TEXT(":\n\t{\n")
193       Перебор — for (const FString& PluginName : Pair.Value)
195         Операция — Msg << TEXT("\t\t") << PluginName << TEXT("\n")
197       Операция — Msg << TEXT("\t}\n")
199     Операция — Msg << TEXT("}\n")
203 Если (Msg.Len())
205   Вызывает Msg.RemoveSuffix(1)
207 Вызывает UE_LOGF(LogGameFeatures, Display, "%ls", Msg.ToString())
```

<a id="sym-612328"></a>

## __anonf16ae2410102::__anonf16ae2410202

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 77 · function

```
__anonf16ae2410102::__anonf16ae2410202(const UGameFeatureData* Data)
```

Лямбда AST · строки 77–90

```
76 Захват лямбды — [&RegisteredCount, &ActionUses]
78 Операция — RegisteredCount++
80 Объявляет — FString PluginName;
81 Вызывает Data->GetPluginName(PluginName)
83 Объявляет — const TArray<UGameFeatureAction*>& Actions = Data->GetActions();
84 Перебор — for (const UGameFeatureAction* Action : Actions)
86   Объявляет — const UClass* Class = Action->GetClass();
87   Объявляет — TArray<FString>& Plugins = ActionUses.FindOrAdd(Class);
88   Вызывает Plugins.Add(PluginName)
```

<a id="sym-612329"></a>

## __anonf16ae2410102::__anonf16ae2410302

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 94 · function

```
__anonf16ae2410102::__anonf16ae2410302(const TArray<FString>& A, const TArray<FString>& B)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает A.Num() > B.Num()
```

<a id="sym-612330"></a>

## FGameFeaturesEditorModule::StartupModule

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 214 · function

```
void FGameFeaturesEditorModule::StartupModule()
```

AST · строки 214–243

```
218 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
219 Вызывает PropertyModule.RegisterCustomClassLayout(UGameFeatureData::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FGameFeatureDataDetailsCustomization::MakeInstance))
221 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
225 Вызывает UAssetManager::CallOrRegister_OnAssetManagerCreated(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FGameFeaturesEditorModule::OnAssetManagerCreated))
229 Записывает в GameFeaturesEditorSettingsWatcher значение MakeShared<FGameFeaturesEditorSettingsWatcher>(this)
230 Вызывает GameFeaturesEditorSettingsWatcher->Init()
232 Вызывает CachePluginTemplates()
234 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
235 Вызывает ModularFeatures.OnModularFeatureRegistered().AddRaw(this, &FGameFeaturesEditorModule::OnModularFeatureRegistered)
236 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddRaw(this, &FGameFeaturesEditorModule::OnModularFeatureUnregistered)
238 Если (ModularFeatures.IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
240   Вызывает OnModularFeatureRegistered(EditorFeatures::PluginsEditor, &ModularFeatures.GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor))
```

<a id="sym-612331"></a>

## FGameFeaturesEditorModule::ShutdownModule

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 245 · function

```
void FGameFeaturesEditorModule::ShutdownModule()
```

AST · строки 245–272

```
248 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
250   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
251   Вызывает PropertyModule.UnregisterCustomClassLayout(UGameFeatureData::StaticClass()->GetFName())
253   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
257 Если (UObjectInitialized())
259   Записывает в GameFeaturesEditorSettingsWatcher значение nullptr
261   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
262   Вызывает ModularFeatures.OnModularFeatureRegistered().RemoveAll(this)
263   Вызывает ModularFeatures.OnModularFeatureUnregistered().RemoveAll(this)
265   Если (ModularFeatures.IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
267     Вызывает OnModularFeatureUnregistered(EditorFeatures::PluginsEditor, &ModularFeatures.GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor))
269   Вызывает UnregisterFunctionTemplates()
270   Вызывает PluginTemplates.Empty()
```

<a id="sym-612332"></a>

## FGameFeaturesEditorModule::OnSettingsChanged

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 274 · function

```
void FGameFeaturesEditorModule::OnSettingsChanged(UObject * Settings,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 274–284

```
276 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
277 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != nullptr) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
278 Объявляет — const FName PluginTemplatePropertyName = GET_MEMBER_NAME_CHECKED(UGameFeaturesEditorSettings, PluginTemplates);
279 Если (PropertyName == PluginTemplatePropertyName || MemberPropertyName == PluginTemplatePropertyName)
282   Вызывает ResetPluginTemplates()
```

<a id="sym-612333"></a>

## FGameFeaturesEditorModule::CachePluginTemplates

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 286 · function

```
void FGameFeaturesEditorModule::CachePluginTemplates()
```

AST · строки 286–306

```
288 Вызывает PluginTemplates.Reset()
289 Если (const UGameFeaturesEditorSettings* GameFeatureEditorSettings = GetDefault<UGameFeaturesEditorSettings>())
291   Перебор — for (const FPluginTemplateData& PluginTemplate : GameFeatureEditorSettings->PluginTemplates)
293     Вызывает PluginTemplates.Add(MakeShareable(new FGameFeaturePluginTemplateDescription( PluginTemplate.Label, PluginTemplate.Description, PluginTemplate.Path.Path, PluginTemplate.DefaultSubfolder, PluginTemplate.DefaultPluginName, PluginTemplate.DefaultGameFeatureDataClass, PluginTemplate.DefaultGameFeatureDataName, PluginTemplate.bIsEnabledByDefault ? EPluginEnabledByDefault::Enabled : EPluginEnabledByDefault::Disabled, PluginTemplate.PostCreatePythonScriptPath.FilePath, PluginTemplate.PostCreatePythonScriptArguments)))
```

<a id="sym-612334"></a>

## FGameFeaturesEditorModule::ResetPluginTemplates

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 308 · function

```
void FGameFeaturesEditorModule::ResetPluginTemplates()
```

AST · строки 308–313

```
310 Вызывает UnregisterFunctionTemplates()
311 Вызывает CachePluginTemplates()
312 Вызывает RegisterPluginTemplates()
```

<a id="sym-612335"></a>

## FGameFeaturesEditorModule::RegisterPluginTemplates

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 315 · function

```
void FGameFeaturesEditorModule::RegisterPluginTemplates()
```

AST · строки 315–326

```
317 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
319   Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
320   Перебор — for (const TSharedPtr<FGameFeaturePluginTemplateDescription, ESPMode::ThreadSafe>& TemplateDescription : PluginTemplates)
322     Вызывает PluginEditor.RegisterPluginTemplate(TemplateDescription.ToSharedRef())
324   Записывает в PluginEditorExtensionDelegate значение PluginEditor.RegisterPluginEditorExtension(FOnPluginBeingEdited::CreateRaw(this, &FGameFeaturesEditorModule::CustomizePluginEditing))
```

<a id="sym-612336"></a>

## FGameFeaturesEditorModule::UnregisterFunctionTemplates

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 328 · function

```
void FGameFeaturesEditorModule::UnregisterFunctionTemplates()
```

AST · строки 328–340

```
330 Если (IModularFeatures::Get().IsModularFeatureAvailable(EditorFeatures::PluginsEditor))
332   Объявляет — IPluginsEditorFeature& PluginEditor = IModularFeatures::Get().GetModularFeature<IPluginsEditorFeature>(EditorFeatures::PluginsEditor);
333   Перебор — for (const TSharedPtr<FGameFeaturePluginTemplateDescription, ESPMode::ThreadSafe>& TemplateDescription : PluginTemplates)
335     Вызывает PluginEditor.UnregisterPluginTemplate(TemplateDescription.ToSharedRef())
337   Вызывает PluginEditor.UnregisterPluginEditorExtension(PluginEditorExtensionDelegate)
```

<a id="sym-612337"></a>

## FGameFeaturesEditorModule::OnModularFeatureRegistered

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 342 · function

```
void FGameFeaturesEditorModule::OnModularFeatureRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 342–348

```
344 Если (Type == EditorFeatures::PluginsEditor)
346   Вызывает ResetPluginTemplates()
```

<a id="sym-612338"></a>

## FGameFeaturesEditorModule::OnModularFeatureUnregistered

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 350 · function

```
void FGameFeaturesEditorModule::OnModularFeatureUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 350–356

```
352 Если (Type == EditorFeatures::PluginsEditor)
354   Вызывает UnregisterFunctionTemplates()
```

<a id="sym-612339"></a>

## FGameFeaturesEditorModule::AddDefaultGameDataRule

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 358 · function

```
void FGameFeaturesEditorModule::AddDefaultGameDataRule()
```

AST · строки 358–421

```
361 Объявляет — UAssetManagerSettings* Settings = GetMutableDefault<UAssetManagerSettings>();
363 Объявляет — const FString& ConfigFileName = Settings->GetDefaultConfigFilename();
365 Объявляет — bool bSuccess = false;
367 Объявляет — FText NotificationOpText;
368 Если (!SettingsHelpers::IsCheckedOut(ConfigFileName, true))
370   Объявляет — FText ErrorMessage;
371   Записывает в bSuccess значение SettingsHelpers::CheckOutOrAddFile(ConfigFileName, true, !IsRunningCommandlet(), &ErrorMessage)
372   Если (bSuccess)
374     Записывает в NotificationOpText значение LOCTEXT("CheckedOutAssetManagerIni", "Checked out {0}")
376   Иначе
378     Вызывает UE_LOGF(LogGameFeatures, Error, "%ls", *ErrorMessage.ToString())
379     Записывает в bSuccess значение SettingsHelpers::MakeWritable(ConfigFileName)
381     Если (bSuccess)
383       Записывает в NotificationOpText значение LOCTEXT("MadeWritableAssetManagerIni", "Made {0} writable (you may need to manually add to revision control)")
385     Иначе
387       Записывает в NotificationOpText значение LOCTEXT("FailedToTouchAssetManagerIni", "Failed to check out {0} or make it writable, so no rule was added")
391 Иначе
393   Записывает в NotificationOpText значение LOCTEXT("UpdatedAssetManagerIni", "Updated {0}")
394   Записывает в bSuccess значение true
398 Если (bSuccess)
400   Объявляет — FPrimaryAssetTypeInfo NewTypeInfo( UGameFeatureData::StaticClass()->GetFName(), UGameFeatureData::StaticClass(), false, false);
405   Записывает в NewTypeInfo.Rules.CookRule значение EPrimaryAssetCookRule::AlwaysCook
407   Вызывает Settings->Modify(true)
409   Вызывает Settings->PrimaryAssetTypesToScan.Add(NewTypeInfo)
411   Вызывает Settings->PostEditChange()
412   Вызывает Settings->TryUpdateDefaultConfigFile()
414   Вызывает UAssetManager::Get().ReinitializeFromConfig()
418 Объявляет — FNotificationInfo Info(FText::Format(NotificationOpText, FText::FromString(FPaths::GetCleanFilename(ConfigFileName))));
419 Записывает в Info.ExpireDuration значение 3.0f
420 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-612340"></a>

## FGameFeaturesEditorModule::OnAssetManagerCreated

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 423 · function

```
void FGameFeaturesEditorModule::OnAssetManagerCreated()
```

AST · строки 423–435

```
426 Объявляет — FPrimaryAssetId DummyGameFeatureDataAssetId(UGameFeatureData::StaticClass()->GetFName(), NAME_None);
427 Объявляет — FPrimaryAssetRules GameDataRules = UAssetManager::Get().GetPrimaryAssetRules(DummyGameFeatureDataAssetId);
428 Если (FApp::HasProjectName() && GameDataRules.IsDefault())
430   Вызывает FMessageLog("LoadErrors").Error() ->AddToken(FTextToken::Create(FText::Format(NSLOCTEXT("GameFeatures", "MissingRuleForGameFeatureData", "Asset Manager settings do not include an entry for assets of type {0}, which is required for game feature plugins to function."), FText::FromName(UGameFeatureData::StaticClass()->GetFName())))) ->AddToken(FActionToken::Create(NSLOCTEXT("GameFeatures", "AddRuleForGameFeatureData", "Add entry to PrimaryAssetTypesToScan?"), FText(), FOnActionTokenExecuted::CreateRaw(this, &FGameFeaturesEditorModule::AddDefaultGameDataRule), true))
```

<a id="sym-612341"></a>

## FGameFeaturesEditorModule::CustomizePluginEditing

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 437 · function

```
TSharedPtr<FPluginEditorExtension> FGameFeaturesEditorModule::CustomizePluginEditing(FPluginEditingContext & InPluginContext,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 437–448

```
439 Объявляет — const bool bIsGameFeaturePlugin = InPluginContext.PluginBeingEdited->GetDescriptorFileName().Contains(TEXT("/GameFeatures/"));
440 Если (bIsGameFeaturePlugin)
442   Объявляет — TSharedPtr<FGameFeaturePluginMetadataCustomization> Result = MakeShareable(new FGameFeaturePluginMetadataCustomization);
443   Вызывает Result->CustomizeDetails(InPluginContext, DetailBuilder)
444   Возвращает Result
447 Возвращает nullptr
```

<a id="sym-612342"></a>

## FGameFeaturesEditorModule::FGameFeaturesEditorSettingsWatcher::FGameFeaturesEditorSettingsWatcher

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 453 · function

```
FGameFeaturesEditorModule::FGameFeaturesEditorSettingsWatcher::FGameFeaturesEditorSettingsWatcher(FGameFeaturesEditorModule * InParentModule)
```

AST · строки 453–457

```
454 Инициализирует — : ParentModule(InParentModule)
455 Пустое тело функции.
```

<a id="sym-612343"></a>

## FGameFeaturesEditorModule::FGameFeaturesEditorSettingsWatcher::Init

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 459 · function

```
void FGameFeaturesEditorModule::FGameFeaturesEditorSettingsWatcher::Init()
```

AST · строки 459–462

```
461 Вызывает GetMutableDefault<UGameFeaturesEditorSettings>()->OnSettingChanged().AddSP(this, &FGameFeaturesEditorSettingsWatcher::OnSettingsChanged)
```

<a id="sym-612344"></a>

## FGameFeaturesEditorModule::FGameFeaturesEditorSettingsWatcher::OnSettingsChanged

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/GameFeaturesEditorModule.cpp, строка 464 · function

```
void FGameFeaturesEditorModule::FGameFeaturesEditorSettingsWatcher::OnSettingsChanged(UObject * Settings,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 464–470

```
466 Если (ParentModule != nullptr)
468   Вызывает ParentModule->OnSettingsChanged(Settings, PropertyChangedEvent)
```

<a id="sym-612345"></a>

## UIllegalPluginDependenciesValidator::CanValidateAsset_Implementation

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/IllegalPluginDependenciesValidator.cpp, строка 13 · function

```
bool UIllegalPluginDependenciesValidator::CanValidateAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 13–16

```
15 Возвращает (InAsset->GetClass() == UDataValidationChangelist::StaticClass())
```

<a id="sym-612346"></a>

## UIllegalPluginDependenciesValidator::ValidateLoadedAsset_Implementation

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/IllegalPluginDependenciesValidator.cpp, строка 18 · function

```
EDataValidationResult UIllegalPluginDependenciesValidator::ValidateLoadedAsset_Implementation(const FAssetData & AssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 18–97

```
20 Объявляет — UDataValidationChangelist* DataValidationChangelist = CastChecked<UDataValidationChangelist>(InAsset);
22 Объявляет — bool bChangelistContainsPluginFiles = false;
23 Перебор — for (const FString& ModifiedFile : DataValidationChangelist->ModifiedFiles)
25   Если (ModifiedFile.EndsWith(TEXT(".uplugin")))
27     Записывает в bChangelistContainsPluginFiles значение true
28     Выходит из ближайшего цикла или switch — break;
33 Если (!bChangelistContainsPluginFiles)
35   Вызывает AssetPasses(InAsset)
36   Возвращает GetValidationResult()
39 Объявляет — TSet<FString> GFPs;
40 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = IPluginManager::Get().GetDiscoveredPlugins();
41 Вызывает GFPs.Reserve(AllPlugins.Num())
42 Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
44   Объявляет — FGameFeaturePluginDetails PluginDetails;
45   Если (UGameFeaturesSubsystem::Get().GetBuiltInGameFeaturePluginDetails(Plugin, PluginDetails))
47     Вызывает GFPs.Add(Plugin->GetName())
51 Перебор — for (const FString& ModifiedFile : DataValidationChangelist->ModifiedFiles)
53   Если (ModifiedFile.EndsWith(TEXT(".uplugin")))
55     Объявляет — FString ModifiedPlugin = FPaths::GetBaseFilename(ModifiedFile);
56     Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(ModifiedPlugin);
57     Если (Plugin.IsValid())
59       Если (GFPs.Contains(ModifiedPlugin) || UGameFeaturesSubsystem::IsGameFeaturePlugin(Plugin))
61         Переходит к следующей итерации — continue;
63       Если (!FPaths::IsUnderDirectory(Plugin->GetDescriptorFileName(), FPaths::EnginePluginsDir()) && !FPaths::IsUnderDirectory(Plugin->GetDescriptorFileName(), FPaths::ProjectPluginsDir()))
66         Переходит к следующей итерации — continue;
70       Объявляет — const FPluginDescriptor& Descriptor = Plugin->GetDescriptor();
71       Перебор — for (const FPluginReferenceDescriptor& Dependency : Descriptor.Plugins)
73         Объявляет — TSharedPtr<IPlugin> DependencyPlugin = IPluginManager::Get().FindPlugin(Dependency.Name);
74         Если (DependencyPlugin.IsValid())
76           Если (GFPs.Contains(Dependency.Name))
78             Объявляет — FText NewError = FText::Format( LOCTEXT("ValidationError.IllegalPluginDependency", "Plugin {0} depends on {1}. Non GameFeaturePlugins are not allowed to depend on GameFeaturePlugins. This can create an issue where objects will fail to load"), FText::FromString(ModifiedPlugin), FText::FromString(Dependency.Name) );
83             Вызывает AssetFails(InAsset, NewError)
91 Если (GetValidationResult() != EDataValidationResult::Invalid)
93   Вызывает AssetPasses(InAsset)
96 Возвращает GetValidationResult()
```

<a id="sym-612347"></a>

## UIllegalPluginDependenciesValidator::CanValidateAsset_Implementation

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/IllegalPluginDependenciesValidator.h, строка 21 · prototype

```
bool UIllegalPluginDependenciesValidator::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612345)

<a id="sym-612348"></a>

## UIllegalPluginDependenciesValidator::ValidateLoadedAsset_Implementation

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/IllegalPluginDependenciesValidator.h, строка 22 · prototype

```
EDataValidationResult UIllegalPluginDependenciesValidator::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0613.md#sym-612346)

<a id="sym-612349"></a>

## SGameFeatureStateWidget::Construct

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.cpp, строка 12 · function

```
void SGameFeatureStateWidget::Construct(const FArguments & InArgs)
```

AST · строки 12–50

```
14 Записывает в CurrentState значение InArgs._CurrentState
16 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EGameFeaturePluginState>) .Value(CurrentState) .OnValueChanged(InArgs._OnStateChanged) +SSegmentedControl<EGameFeaturePluginState>::Slot(EGameFeaturePluginState::Installed) .Text(GetDisplayNameOfState(EGameFeaturePluginState::Installed)) .ToolTip(LOCTEXT("SwitchToInstalledTooltip", "Attempt to change the current state of this game feature to Installed.\n\nInstalled means that the plugin is in local storage (i.e., it is on the hard drive) but it has not been registered, loaded, or activated yet.")) + SSegmentedControl<EGameFeaturePluginState>::Slot(EGameFeaturePluginState::Registered) .Text(GetDisplayNameOfState(EGameFeaturePluginState::Registered)) .ToolTip(LOCTEXT("SwitchToRegisteredTooltip", "Attempt to change the current state of this game feature to Registered.\n\nRegistered means that the assets in the plugin are known, but have not yet been loaded, except a few for discovery reasons (and it is not actively affecting gameplay yet).")) + SSegmentedControl<EGameFeaturePluginState>::Slot(EGameFeaturePluginState::Loaded) .Text(GetDisplayNameOfState(EGameFeaturePluginState::Loaded)) .ToolTip(LOCTEXT("SwitchToLoadedTooltip", "Attempt to change the current state of this game feature to Loaded.\n\nLoaded means that the plugin is loaded into memory and registered with some game systems, but not yet active and not affecting gameplay.")) + SSegmentedControl<EGameFeaturePluginState>::Slot(EGameFeaturePluginState::Active) .Text(GetDisplayNameOfState(EGameFeaturePluginState::Active)) .ToolTip(LOCTEXT("SwitchToActiveTooltip", "Attempt to change the current state of this game feature to Active.\n\nActive means that the plugin is fully loaded and active. It is affecting the game.")) ] +SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SGameFeatureStateWidget::GetStateStatusDisplay) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("ButtonText")) .ToolTipText(this, &SGameFeatureStateWidget::GetStateStatusDisplayTooltip) .ColorAndOpacity(FAppStyle::Get().GetSlateColor(TEXT("Colors.AccentYellow"))) ] ]
```

<a id="sym-612350"></a>

## SGameFeatureStateWidget::GetDisplayNameOfState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.cpp, строка 52 · function

```
FText SGameFeatureStateWidget::GetDisplayNameOfState(EGameFeaturePluginState State)
```

AST с фрагментами · строки 52–64

```
54 Операция — #define GAME_FEATURE_PLUGIN_STATE_TEXT(inEnum, inText) case EGameFeaturePluginState::inEnum: return inText;
55 Выбор ветви — switch (State)
57   Вызывает GAME_FEATURE_PLUGIN_STATE_LIST(GAME_FEATURE_PLUGIN_STATE_TEXT)
59 Операция — #undef GAME_FEATURE_PLUGIN_STATE_TEXT
61 Объявляет — const FString FallbackString = UE::GameFeatures::ToString(State);
62 Вызывает ensureMsgf(false, TEXT("Unknown EGameFeaturePluginState entry %d %s"), (int)State, *FallbackString)
63 Возвращает FText::AsCultureInvariant(FallbackString)
```

<a id="sym-612351"></a>

## SGameFeatureStateWidget::GetTooltipOfState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.cpp, строка 66 · function

```
FText SGameFeatureStateWidget::GetTooltipOfState(EGameFeaturePluginState State)
```

AST · строки 66–149

```
68 Операция — static_assert((int32)EGameFeaturePluginState::MAX == 37, "");
70 Выбор ветви — switch (State)
72   Ветка EGameFeaturePluginState::Uninitialized
73     Возвращает LOCTEXT("StateTooltip_Uninitialized", "Unset. Not yet been set up.")
74   Ветка EGameFeaturePluginState::Terminal
75     Возвращает LOCTEXT("StateTooltip_Terminal", "Final State before removal of the state machine")
76   Ветка EGameFeaturePluginState::UnknownStatus
77     Возвращает LOCTEXT("StateTooltip_UnknownStatus", "Initialized, but the only thing known is the URL to query status.")
78   Ветка EGameFeaturePluginState::Uninstalled
79     Возвращает LOCTEXT("StateTooltip_Uninstalled", "All installed data for this plugin has now been uninstalled from local storage (i.e the hard drive)")
80   Ветка EGameFeaturePluginState::Uninstalling
81     Возвращает LOCTEXT("StateTooltip_Uninstalling", "Transition state between StatusKnown -> Terminal for any plugin that can have data that needs to have local datat uninstalled.")
82   Ветка EGameFeaturePluginState::ErrorUninstalling
83     Возвращает LOCTEXT("StateTooltip_Error Uninstalling", "Error state for Uninstalling -> Terminal transition.")
84   Ветка EGameFeaturePluginState::CheckingStatus
85     Возвращает LOCTEXT("StateTooltip_CheckingStatus", "Transition state UnknownStatus -> StatusKnown. The status is in the process of being queried.")
86   Ветка EGameFeaturePluginState::ErrorCheckingStatus
87     Возвращает LOCTEXT("StateTooltip_ErrorCheckingStatus", "Error state for UnknownStatus -> StatusKnown transition.")
88   Ветка EGameFeaturePluginState::ErrorUnavailable
89     Возвращает LOCTEXT("StateTooltip_ErrorUnavailable", "Error state for UnknownStatus -> StatusKnown transition.")
90   Ветка EGameFeaturePluginState::StatusKnown
91     Возвращает LOCTEXT("StateTooltip_StatusKnown", "The plugin's information is known, but no action has taken place yet.")
92   Ветка EGameFeaturePluginState::Releasing
93     Возвращает LOCTEXT("StateTooltip_Releasing", "Transition State for Installed -> StatusKnown. Releases local data from any relevant caches.")
94   Ветка EGameFeaturePluginState::ErrorManagingData
95     Возвращает LOCTEXT("StateTooltip_ErrorManagingData", "Error state for Installed -> StatusKnown and StatusKnown -> Installed transitions.")
96   Ветка EGameFeaturePluginState::Downloading
97     Возвращает LOCTEXT("StateTooltip_Downloading", "Transition state StatusKnown -> Installed. In the process of adding to local storage.")
98   Ветка EGameFeaturePluginState::Installed
99     Возвращает LOCTEXT("StateTooltip_Installed", "The plugin is in local storage (i.e. it is on the hard drive)")
100   Ветка EGameFeaturePluginState::ErrorMounting
101     Возвращает LOCTEXT("StateTooltip_ErrorMounting", "Error state for Installed -> Registered and Registered -> Installed transitions.")
102   Ветка EGameFeaturePluginState::ErrorWaitingForDependencies
103     Возвращает LOCTEXT("StateTooltip_ErrorWaitingForDependencies", "Error state for Installed -> Registered and Registered -> Installed transitions.")
104   Ветка EGameFeaturePluginState::ErrorRegistering
105     Возвращает LOCTEXT("StateTooltip_ErrorRegistering", "Error state for Installed -> Registered and Registered -> Installed transitions.")
106   Ветка EGameFeaturePluginState::WaitingForDependencies
107     Возвращает LOCTEXT("StateTooltip_WaitingForDependencies", "Transition state Installed -> Registered. In the process of loading code/content for all dependencies into memory.")
108   Ветка EGameFeaturePluginState::AssetDependencyStreamOut
109     Возвращает LOCTEXT("StateTooltip_AssetDependencyStreamout", "Transition state Registered -> Installed. In the process of streaming out individual assets from dependencies.")
110   Ветка EGameFeaturePluginState::ErrorAssetDependencyStreaming
111     Возвращает LOCTEXT("StateTooltip_ErrorAssetDependencyStreaming", "Error state for Installed -> Registered and Registered -> Installed transitions.")
112   Ветка EGameFeaturePluginState::AssetDependencyStreaming
113     Возвращает LOCTEXT("StateTooltip_AssetDependencyStreaming", "Transition state Installed -> Registered. In the process of streaming individual assets from dependencies.")
114   Ветка EGameFeaturePluginState::Unmounting
115     Возвращает LOCTEXT("StateTooltip_Unmounting", "Transition state Registered -> Installed. The content file(s) (i.e. pak file) for the plugin is unmounting.")
116   Ветка EGameFeaturePluginState::Mounting
117     Возвращает LOCTEXT("StateTooltip_Mounting", "Transition state Installed -> Registered. The content file(s) (i.e. pak file) for the plugin is getting mounted.")
118   Ветка EGameFeaturePluginState::Unregistering
119     Возвращает LOCTEXT("StateTooltip_Unregistering", "Transition state Registered -> Installed. Cleaning up data gathered in Registering.")
120   Ветка EGameFeaturePluginState::Registering
121     Возвращает LOCTEXT("StateTooltip_Registering", "Transition state Installed -> Registered. Discovering assets in the plugin, but not loading them, except a few for discovery reasons.")
122   Ветка EGameFeaturePluginState::Registered
123     Возвращает LOCTEXT("StateTooltip_Registered", "The assets in the plugin are known, but have not yet been loaded, except a few for discovery reasons.")
124   Ветка EGameFeaturePluginState::ErrorLoading
125     Возвращает LOCTEXT("StateTooltip_ErrorLoading", "Error state for Loading -> Loaded transition.")
126   Ветка EGameFeaturePluginState::Unloading
127     Возвращает LOCTEXT("StateTooltip_Unloading", "Transition state Loaded -> Registered. In the process of removing code/content from memory.")
128   Ветка EGameFeaturePluginState::Loading
129     Возвращает LOCTEXT("StateTooltip_Loading", "Transition state Registered -> Loaded. In the process of loading code/content into memory.")
130   Ветка EGameFeaturePluginState::Loaded
131     Возвращает LOCTEXT("StateTooltip_Loaded", "The plugin is loaded into memory and registered with some game systems but not yet active.")
132   Ветка EGameFeaturePluginState::ErrorActivatingDependencies
133     Возвращает LOCTEXT("StateTooltip_ErrorActivateDependencies", "Error state for Loaded -> Active and Active -> Loaded transitions.")
134   Ветка EGameFeaturePluginState::ActivatingDependencies
135     Возвращает LOCTEXT("StateTooltip_ActivateDependencies", "Transition state Loaded -> Active. In the process of selectively activating dependencies.")
136   Ветка EGameFeaturePluginState::ErrorDeactivatingDependencies
137     Возвращает LOCTEXT("StateTooltip_ErrorDeactivatingDependencies", "Error state for Active -> Loaded transition.")
138   Ветка EGameFeaturePluginState::DeactivatingDependencies
139     Возвращает LOCTEXT("StateTooltip_DeactivateDependencies", "Transition state Active -> Loaded. In the process of selectively deactivating dependencies.")
140   Ветка EGameFeaturePluginState::Deactivating
141     Возвращает LOCTEXT("StateTooltip_Deactivating", "Transition state Active -> Loaded. Currently unregistering with game systems.")
142   Ветка EGameFeaturePluginState::Activating
143     Возвращает LOCTEXT("StateTooltip_Activating", "Transition state Loaded -> Active. Currently registering plugin code/content with game systems.")
144   Ветка EGameFeaturePluginState::Active
145     Возвращает LOCTEXT("StateTooltip_Active", "Plugin is fully loaded and active. It is affecting the game.")
148 Возвращает GetDisplayNameOfState(State)
```

<a id="sym-612352"></a>

## SGameFeatureStateWidget::GetStateStatusDisplay

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.cpp, строка 151 · function

```
FText SGameFeatureStateWidget::GetStateStatusDisplay() const
```

AST · строки 151–165

```
154 Объявляет — const EGameFeaturePluginState State = CurrentState.Get();
155 Выбор ветви — switch (State)
157   Ветка EGameFeaturePluginState::Active
158   Ветка EGameFeaturePluginState::Installed
159   Ветка EGameFeaturePluginState::Loaded
160   Ветка EGameFeaturePluginState::Registered
161     Возвращает FText::GetEmpty()
162   Ветка default
163     Возвращает GetDisplayNameOfState(State)
```

<a id="sym-612353"></a>

## SGameFeatureStateWidget::GetStateStatusDisplayTooltip

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.cpp, строка 167 · function

```
FText SGameFeatureStateWidget::GetStateStatusDisplayTooltip() const
```

AST · строки 167–174

```
169 Объявляет — const EGameFeaturePluginState State = CurrentState.Get();
171 Возвращает FText::Format( LOCTEXT("OtherStateToolTip", "The current state of this game feature plugin\n\n{0}"), GetTooltipOfState(State))
```

<a id="sym-612354"></a>

## SGameFeatureStateWidget::SLATE_BEGIN_ARGS

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 20 · function

```
SGameFeatureStateWidget::SLATE_BEGIN_ARGS(SGameFeatureStateWidget)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-612355"></a>

## SGameFeatureStateWidget::SGameFeatureStateWidget

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 26 · function

```
SGameFeatureStateWidget::SGameFeatureStateWidget()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-612356"></a>

## SGameFeatureStateWidget::Construct

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 28 · prototype

```
void SGameFeatureStateWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0613.md#sym-612349)

<a id="sym-612357"></a>

## SGameFeatureStateWidget::GetDisplayNameOfState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 30 · prototype

```
FText SGameFeatureStateWidget::GetDisplayNameOfState(EGameFeaturePluginState State)
```

[Разбор связанной реализации](symbols-0613.md#sym-612350)

<a id="sym-612358"></a>

## SGameFeatureStateWidget::GetTooltipOfState

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 31 · prototype

```
FText SGameFeatureStateWidget::GetTooltipOfState(EGameFeaturePluginState StateID)
```

[Разбор связанной реализации](symbols-0613.md#sym-612351)

<a id="sym-612359"></a>

## SGameFeatureStateWidget::GetStateStatusDisplay

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 34 · prototype

```
FText SGameFeatureStateWidget::GetStateStatusDisplay() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612352)

<a id="sym-612360"></a>

## SGameFeatureStateWidget::GetStateStatusDisplayTooltip

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Private/SGameFeatureStateWidget.h, строка 35 · prototype

```
FText SGameFeatureStateWidget::GetStateStatusDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612353)

<a id="sym-612361"></a>

## FGameFeaturePluginTemplateDescription::FGameFeaturePluginTemplateDescription

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 16 · prototype

```
UE_API FGameFeaturePluginTemplateDescription::FGameFeaturePluginTemplateDescription(FText InName,FText InDescription,FString InOnDiskPath,FString InDefaultSubfolder,FString InDefaultPluginName,TSubclassOf<UGameFeatureData> GameFeatureDataClassOverride,FString GameFeatureDataNameOverride,EPluginEnabledByDefault InEnabledByDefault,FString InPostCreatePythonScriptPath,FString InPostCreatePythonScriptArguments)
```

[Разбор связанной реализации](symbols-0613.md#sym-612315)

<a id="sym-612362"></a>

## FGameFeaturePluginTemplateDescription::ValidatePathForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 20 · prototype

```
UE_API bool FGameFeaturePluginTemplateDescription::ValidatePathForPlugin(const FString & ProposedAbsolutePluginPath,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0613.md#sym-612316)

<a id="sym-612363"></a>

## FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateSelected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 21 · prototype

```
UE_API void FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateSelected(FString & InOutPath)
```

[Разбор связанной реализации](symbols-0613.md#sym-612317)

<a id="sym-612364"></a>

## FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateUnselected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 22 · prototype

```
UE_API void FGameFeaturePluginTemplateDescription::UpdatePathWhenTemplateUnselected(FString & InOutPath)
```

[Разбор связанной реализации](symbols-0613.md#sym-612318)

<a id="sym-612365"></a>

## FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 24 · prototype

```
UE_API void FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateSelected(FText & OutPluginNameText)
```

[Разбор связанной реализации](symbols-0613.md#sym-612319)

<a id="sym-612366"></a>

## FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 25 · prototype

```
UE_API void FGameFeaturePluginTemplateDescription::UpdatePluginNameTextWhenTemplateUnselected(FText & OutPluginNameText)
```

[Разбор связанной реализации](symbols-0613.md#sym-612320)

<a id="sym-612367"></a>

## FGameFeaturePluginTemplateDescription::CustomizeDescriptorBeforeCreation

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 27 · prototype

```
UE_API void FGameFeaturePluginTemplateDescription::CustomizeDescriptorBeforeCreation(FPluginDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-0613.md#sym-612321)

<a id="sym-612368"></a>

## FGameFeaturePluginTemplateDescription::OnPluginCreated

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 28 · prototype

```
UE_API void FGameFeaturePluginTemplateDescription::OnPluginCreated(TSharedPtr<IPlugin> NewPlugin)
```

[Разбор связанной реализации](symbols-0613.md#sym-612322)

<a id="sym-612369"></a>

## FGameFeaturePluginTemplateDescription::GetGameFeatureRoot

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 30 · prototype

```
UE_API FString FGameFeaturePluginTemplateDescription::GetGameFeatureRoot() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612325)

<a id="sym-612370"></a>

## FGameFeaturePluginTemplateDescription::IsRootedInGameFeaturesRoot

Plugins/Runtime/GameFeatures/Source/GameFeaturesEditor/Public/GameFeaturePluginTemplate.h, строка 31 · prototype

```
UE_API bool FGameFeaturePluginTemplateDescription::IsRootedInGameFeaturesRoot(const FString & InStr) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612326)

<a id="sym-612371"></a>

## FPLUGIN_NAMERuntimeModule::StartupModule

Plugins/Runtime/GameFeatures/Templates/GameFeaturePluginWithCode/Source/PLUGIN_NAMERuntime/Private/PLUGIN_NAMERuntimeModule.cpp, строка 7 · function

```
void FPLUGIN_NAMERuntimeModule::StartupModule()
```

AST · строки 7–11

```
8 Пустое тело функции.
```

<a id="sym-612372"></a>

## FPLUGIN_NAMERuntimeModule::ShutdownModule

Plugins/Runtime/GameFeatures/Templates/GameFeaturePluginWithCode/Source/PLUGIN_NAMERuntime/Private/PLUGIN_NAMERuntimeModule.cpp, строка 13 · function

```
void FPLUGIN_NAMERuntimeModule::ShutdownModule()
```

AST · строки 13–17

```
14 Пустое тело функции.
```

<a id="sym-612373"></a>

## FPLUGIN_NAMERuntimeModule::StartupModule

Plugins/Runtime/GameFeatures/Templates/GameFeaturePluginWithCode/Source/PLUGIN_NAMERuntime/Public/PLUGIN_NAMERuntimeModule.h, строка 12 · prototype

```
void FPLUGIN_NAMERuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0613.md#sym-612371)

Комментарий исходника

```
~IModuleInterface
```

<a id="sym-612374"></a>

## FPLUGIN_NAMERuntimeModule::ShutdownModule

Plugins/Runtime/GameFeatures/Templates/GameFeaturePluginWithCode/Source/PLUGIN_NAMERuntime/Public/PLUGIN_NAMERuntimeModule.h, строка 13 · prototype

```
void FPLUGIN_NAMERuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0613.md#sym-612372)

<a id="sym-612375"></a>

## FGameInputBaseModule::Get

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 37 · function

```
FGameInputBaseModule & FGameInputBaseModule::Get()
```

Границы Ctags · строки 37–40

```
39 Возвращает FModuleManager::LoadModuleChecked<FGameInputBaseModule>(TEXT("GameInputBase"))
```

<a id="sym-612376"></a>

## FGameInputBaseModule::IsAvailable

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 42 · function

```
bool FGameInputBaseModule::IsAvailable()
```

AST · строки 42–45

```
44 Возвращает FModuleManager::Get().IsModuleLoaded(TEXT("GameInputBase"))
```

<a id="sym-612377"></a>

## FGameInputBaseModule::StartupModule

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 47 · function

```
void FGameInputBaseModule::StartupModule()
```

AST · строки 47–166

```
49 Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module startup...")
52 Если (IsRunningCommandlet())
54   Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module is exiting because IsRunningCommandlet is true. GameInput will not be initialized.")
55   Завершает вызов без значения
59 Если (!FApp::HasProjectName())
61   Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module is exiting because there is no project name. GameInput will not be initialized.")
62   Завершает вызов без значения
66 Если (FApp::IsUnattended() && !FApp::AllowUnattendedInput())
68   Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module is exiting because it is unattended (FApp::IsUnattended is true) and thus cannot receive user input. GameInput will not be initialized.")
69   Завершает вызов без значения
73 Если (!FApp::CanEverRender())
75   Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module is exiting because it cannot render anything (FApp::CanEverRender is false). GameInput will not be initialized.")
76   Завершает вызов без значения
79 Ветка препроцессора — #if GAME_INPUT_SUPPORT
81   Вызывает UE_LOGF(LogGameInput, Log, "Compiled using GameInput major Version: %d", GAMEINPUT_API_VERSION)
83   Ветка препроцессора — #if PLATFORM_WINDOWS
85     Если (!UE::GameInput::HasValidVersionOfGameInput())
87       Вызывает UE_LOGF(LogGameInput, Warning, "[%hs] module is exiting because a valid GameInput version is not installed. GameInput will not be initialized. Is it installed correctly?", __func__)
88       Завершает вызов без значения
91     Вызывает UE_LOGF(LogGameInput, Log, "Executing with detected GameInput Version: %ls", *UE::GameInput::GetInstalledGameInputVersionInfoString())
94     Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [FinishedDelegate = MakeShared<TMulticastDelegate<void(IGameInput*)>>(OnGameInputCreation)]() { GameInputCreationLock.Lock(); const HRESULT HResult = GameInputCreate(&UE::GameInput::GGameInputInterface); GameInputCreationLock.Unlock(); if (SUCCEEDED(HResult)) { UE_LOGF(LogGameInput, Log, "[FGameInputBaseModule::StartupModule] Successfully created the IGameInput interface"); } else { UE_LOGF(LogGameInput, Warning, "Failed to initialize GameInput: 0x%X", HResult); } struct FBroadcastCreationDelegateFunctor { TSharedPtr<TMulticastDelegate<void(IGameInput*)>> DelegatePtr = nullptr; explicit FBroadcastCreationDelegateFunctor(TSharedPtr<TMulticastDelegate<void(IGameInput*)>> InDelegatePtr) : DelegatePtr(InDelegatePtr) {} void operator()() { if (DelegatePtr) { DelegatePtr->Broadcast(UE::GameInput::GGameInputInterface); } } }; // Broadcast the creation delegate on the game thread, because IInputDevice's run only on the game thread. // This module start up is running on EnginePreinit. This object is not needed until the actual engine tick // when we create our IInputDevices on the platform (IInputDevice::CreateInputDevice). // Since we are within an async background task, we cannot gaurantee that this will actually finish // by the time the first engine tick occurs. For that reason, we need to broadcast this creation // delegate so that the IInputDevice can listen for it an handle it accordingly. UE::Tasks::Launch( UE_SOURCE_LOCATION, FBroadcastCreationDelegateFunctor(FinishedDelegate), LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri); })
141     Ветка препроцессора — #else // PLATFORM_WINDOWS
144       Объявляет — const HRESULT HResult = GameInputCreate(&UE::GameInput::GGameInputInterface);
145       Если (SUCCEEDED(HResult))
147         Вызывает UE_LOGF(LogGameInput, Log, "[FGameInputBaseModule::StartupModule] Successfully created the IGameInput interface")
149       Иначе
151         Вызывает UE_LOGF(LogGameInput, Error, "Failed to initialize GameInput: 0x%X", HResult)
153       Вызывает OnGameInputCreation.Broadcast(UE::GameInput::GGameInputInterface)
157   Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
158     Вызывает InitializeHapticAudioFactory()
161   Вызывает InitializeGameInputKeys()
163   Ветка препроцессора — #else
164     Вызывает UE_LOGF(LogGameInput, Warning, "Failed to initialize GameInput! GAME_INPUT_SUPPORT is false!")
```

<a id="sym-612378"></a>

## FGameInputBaseModule::StartupModule::__anon7d2301fc0102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 95 · function

```
FGameInputBaseModule::StartupModule::__anon7d2301fc0102()
```

Лямбда AST · строки 95–139

```
94 Захват лямбды — [FinishedDelegate = MakeShared<TMulticastDelegate<void(IGameInput*)>>(OnGameInputCreation)]
96 Вызывает GameInputCreationLock.Lock()
98 Объявляет — const HRESULT HResult = GameInputCreate(&UE::GameInput::GGameInputInterface);
100 Вызывает GameInputCreationLock.Unlock()
102 Если (SUCCEEDED(HResult))
104   Вызывает UE_LOGF(LogGameInput, Log, "[FGameInputBaseModule::StartupModule] Successfully created the IGameInput interface")
106 Иначе
108   Вызывает UE_LOGF(LogGameInput, Warning, "Failed to initialize GameInput: 0x%X", HResult)
111 Операция — struct FBroadcastCreationDelegateFunctor { TSharedPtr<TMulticastDelegate<void(IGameInput*)>> DelegatePtr = nullptr; explicit FBroadcastCreationDelegateFunctor(TSharedPtr<TMulticastDelegate<void(IGameInput*)>> InDelegatePtr) : DelegatePtr(InDelegatePtr) {} void operator()() { if (DelegatePtr) { DelegatePtr->Broadcast(UE::GameInput::GGameInputInterface); } } }
134 Вызывает UE::Tasks::Launch( UE_SOURCE_LOCATION, FBroadcastCreationDelegateFunctor(FinishedDelegate), LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri)
```

<a id="sym-612379"></a>

## FGameInputBaseModule::StartupModule::__anon7d2301fc0102::FBroadcastCreationDelegateFunctor::FBroadcastCreationDelegateFunctor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 115 · function

```
FGameInputBaseModule::StartupModule::__anon7d2301fc0102::FBroadcastCreationDelegateFunctor::FBroadcastCreationDelegateFunctor(TSharedPtr<TMulticastDelegate<void (IGameInput *)>> InDelegatePtr)
```

AST · строки 115–117

```
116 Инициализирует — : DelegatePtr(InDelegatePtr)
117 Пустое тело функции.
```

<a id="sym-612380"></a>

## FGameInputBaseModule::StartupModule::__anon7d2301fc0102::FBroadcastCreationDelegateFunctor::operator ()

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 119 · function

```
void FGameInputBaseModule::StartupModule::__anon7d2301fc0102::FBroadcastCreationDelegateFunctor::operator ()()
```

AST · строки 119–125

```
121 Если (DelegatePtr)
123   Вызывает DelegatePtr->Broadcast(UE::GameInput::GGameInputInterface)
```

<a id="sym-612381"></a>

## FGameInputBaseModule::ShutdownModule

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 168 · function

```
void FGameInputBaseModule::ShutdownModule()
```

AST · строки 168–183

```
170 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
171   Вызывает ShutdownHapticAudioFactory()
174 Ветка препроцессора — #if GAME_INPUT_SUPPORT
176   Ветка препроцессора — #if PLATFORM_WINDOWS
177     Объявляет — FScopeLock Lock(&GameInputCreationLock);
180   Вызывает UE::GameInput::GGameInputInterface.Reset()
```

<a id="sym-612382"></a>

## FGameInputBaseModule::GetGameInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 186 · function

```
IGameInput * FGameInputBaseModule::GetGameInput()
```

AST · строки 186–193

```
188 Ветка препроцессора — #if PLATFORM_WINDOWS
189   Объявляет — FScopeLock ScopeLock(&GameInputCreationLock);
192 Возвращает UE::GameInput::GGameInputInterface
```

<a id="sym-612383"></a>

## FGameInputBaseModule::InitializeGameInputKeys

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 197 · function

```
void FGameInputBaseModule::InitializeGameInputKeys()
```

AST · строки 197–262

```
199 Ветка препроцессора — #if GAME_INPUT_SUPPORT
201   Объявляет — static const FName MenuCategory = TEXT("GameInput");
202   Вызывает EKeys::AddMenuCategoryDisplayInfo(MenuCategory, LOCTEXT("GameInput", "Game Input"), TEXT("GraphEditor.PadEvent_16x"))
209   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_Brake, LOCTEXT("GameInput_RacingWheel_Brake", "Game Input Racing Wheel Brake"), FKeyDetails::Axis1D, MenuCategory))
210   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_Clutch, LOCTEXT("GameInput_RacingWheel_Clutch", "Game Input Racing Wheel Clutch"), FKeyDetails::Axis1D, MenuCategory))
211   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_Handbrake, LOCTEXT("GameInput_RacingWheel_Handbrake", "Game Input Racing Wheel Handbrake"), FKeyDetails::Axis1D, MenuCategory))
212   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_Throttle, LOCTEXT("GameInput_RacingWheel_Throttle", "Game Input Racing Wheel Throttle"), FKeyDetails::Axis1D, MenuCategory))
213   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_Wheel, LOCTEXT("GameInput_RacingWheel_Wheel", "Game Input Racing Wheel"), FKeyDetails::Axis1D, MenuCategory))
214   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_PatternShifterGear, LOCTEXT("GameInput_RacingWheel_PatternShifterGear", "Game Input Racing Wheel Pattern Shifter Gear"), FKeyDetails::Axis1D, MenuCategory))
217   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_None, LOCTEXT("GameInput_RacingWheel_None", "Game Input Racing Wheel None"), FKeyDetails::GamepadKey, MenuCategory))
218   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_Menu, LOCTEXT("GameInput_RacingWheel_Menu", "Game Input Racing Wheel Menu"), FKeyDetails::GamepadKey, MenuCategory))
219   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_View, LOCTEXT("GameInput_RacingWheel_View", "Game Input Racing Wheel View"), FKeyDetails::GamepadKey, MenuCategory))
220   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_PreviousGear, LOCTEXT("GameInput_RacingWheel_PreviousGear", "Game Input Racing Wheel Previous Gear"), FKeyDetails::GamepadKey, MenuCategory))
221   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::RacingWheel_NextGear, LOCTEXT("GameInput_RacingWheel_NextGear", "Game Input Racing Wheel Next Gear"), FKeyDetails::GamepadKey, MenuCategory))
228   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_Roll, LOCTEXT("GameInput_FlightStick_Roll", "Game Input Flight Stick Roll"), FKeyDetails::Axis1D, MenuCategory))
229   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_Pitch, LOCTEXT("GameInput_FlightStick_Pitch", "Game Input Flight Stick Pitch"), FKeyDetails::Axis1D, MenuCategory))
230   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_Yaw, LOCTEXT("GameInput_FlightStick_Yaw", "Game Input Flight Stick Yaw"), FKeyDetails::Axis1D, MenuCategory))
231   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_Throttle, LOCTEXT("GameInput_FlightStick_Throttle", "Game Input Flight Stick Throttle"), FKeyDetails::Axis1D, MenuCategory))
234   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_None, LOCTEXT("GameInput_FlightStick_None", "Game Input Flight Stick None"), FKeyDetails::GamepadKey, MenuCategory))
235   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_Menu, LOCTEXT("GameInput_FlightStick_Menu", "Game Input Flight Stick Menu"), FKeyDetails::GamepadKey, MenuCategory))
236   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_View, LOCTEXT("GameInput_FlightStick_View", "Game Input Flight Stick View"), FKeyDetails::GamepadKey, MenuCategory))
237   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_FirePrimary, LOCTEXT("GameInput_FlightStick_FirePrimary", "Game Input Flight Stick Fire Primary"), FKeyDetails::GamepadKey, MenuCategory))
238   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::FlightStick_FireSecondary, LOCTEXT("GameInput_FlightStick_FireSecondary", "Game Input Flight Stick Fire Secondary"), FKeyDetails::GamepadKey, MenuCategory))
245   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Action1, LOCTEXT("GameInput_ArcadeStick_Action1", "Game Input Arcade Stick Action 1"), FKeyDetails::GamepadKey, MenuCategory))
246   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Action2, LOCTEXT("GameInput_ArcadeStick_Action2", "Game Input Arcade Stick Action 2"), FKeyDetails::GamepadKey, MenuCategory))
247   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Action3, LOCTEXT("GameInput_ArcadeStick_Action3", "Game Input Arcade Stick Action 3"), FKeyDetails::GamepadKey, MenuCategory))
248   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Action4, LOCTEXT("GameInput_ArcadeStick_Action4", "Game Input Arcade Stick Action 4"), FKeyDetails::GamepadKey, MenuCategory))
249   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Action5, LOCTEXT("GameInput_ArcadeStick_Action5", "Game Input Arcade Stick Action 5"), FKeyDetails::GamepadKey, MenuCategory))
250   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Action6, LOCTEXT("GameInput_ArcadeStick_Action6", "Game Input Arcade Stick Action 6"), FKeyDetails::GamepadKey, MenuCategory))
251   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Special1, LOCTEXT("GameInput_ArcadeStick_Special1", "Game Input Arcade Stick Special 1"), FKeyDetails::GamepadKey, MenuCategory))
252   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::ArcadeStick_Special2, LOCTEXT("GameInput_ArcadeStick_Special2", "Game Input Arcade Stick Special 2"), FKeyDetails::GamepadKey, MenuCategory))
259   Вызывает EKeys::AddKey(FKeyDetails(FGameInputKeys::Sensor_HeadingInDegreesFromMagneticNorth, LOCTEXT("GameInput_Sensor_HeadingInDegreesFromMagneticNorth", "Game Input Heading From Magnetic North (In Degrees)"), FKeyDetails::Axis1D, MenuCategory))
```

<a id="sym-612384"></a>

## FGameInputBaseModule::InitializeHapticAudioFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 265 · function

```
void FGameInputBaseModule::InitializeHapticAudioFactory()
```

AST · строки 265–278

```
271 Если (GetDefault<UGameInputDeveloperSettings>()->IsHapticSupportEnabled() && FGenericPlatformMisc::IsPreferredInputDevice(TEXT("GameInput")))
274   Вызывает UE_LOG(LogGameInput, Log, TEXT("GameInputBase: creating haptic endpoint factory (Vibration Output)"))
276   Записывает в HapticAudioFactory значение MakeUnique<FGameInputHapticEndpointFactory>()
```

<a id="sym-612385"></a>

## FGameInputBaseModule::ShutdownHapticAudioFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputBaseModule.cpp, строка 280 · function

```
void FGameInputBaseModule::ShutdownHapticAudioFactory()
```

Передаёт управление HapticAudioFactory.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает HapticAudioFactory.Reset()
```

<a id="sym-612386"></a>

## FGameInputDeviceIdentifier::FGameInputDeviceIdentifier

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 10 · function

```
FGameInputDeviceIdentifier::FGameInputDeviceIdentifier()
```

AST · строки 10–14

```
11 Инициализирует — : VendorId(0) , ProductId(0)
13 Пустое тело функции.
```

<a id="sym-612387"></a>

## FGameInputDeviceIdentifier::FGameInputDeviceIdentifier

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 16 · function

```
FGameInputDeviceIdentifier::FGameInputDeviceIdentifier(uint16 InVendorId,uint16 InProductId)
```

AST · строки 16–20

```
17 Инициализирует — : VendorId(InVendorId) , ProductId(InProductId)
19 Пустое тело функции.
```

<a id="sym-612388"></a>

## GetTypeHash

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 22 · function

```
uint32 GetTypeHash(const FGameInputDeviceIdentifier & InId)
```

AST · строки 22–28

```
24 Объявляет — uint32 Hash = 0;
25 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InId.VendorId))
26 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InId.ProductId))
27 Возвращает Hash
```

<a id="sym-612389"></a>

## FGameInputDeviceIdentifier::ToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 30 · function

```
FString FGameInputDeviceIdentifier::ToString() const
```

AST · строки 30–33

```
32 Возвращает FString::Format(TEXT("VendorId: {0} ProductId {1}"), { VendorId, ProductId })
```

<a id="sym-612390"></a>

## FGameInputDeviceIdentifier::operator ==

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 35 · function

```
bool FGameInputDeviceIdentifier::operator ==(const FGameInputDeviceIdentifier & Other) const
```

AST · строки 35–40

```
37 Возвращает VendorId == Other.VendorId && ProductId == Other.ProductId
```

<a id="sym-612391"></a>

## FGameInputDeviceIdentifier::operator !=

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 42 · function

```
bool FGameInputDeviceIdentifier::operator !=(const FGameInputDeviceIdentifier & Other) const
```

AST · строки 42–45

```
44 Возвращает !FGameInputDeviceIdentifier::operator==(Other)
```

<a id="sym-612392"></a>

## FGameInputDeviceConfiguration::FGameInputDeviceConfiguration

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 47 · function

```
FGameInputDeviceConfiguration::FGameInputDeviceConfiguration()
```

AST · строки 47–57

```
48 Инициализирует — : DeviceIdentifier(0, 0) , bOverrideHardwareDeviceIdString(false) , OverriddenHardwareDeviceId(TEXT("")) , bProcessControllerButtons(true) , bProcessControllerSwitchState(true) , bProcessControllerAxis(true) , bProcessRawReportData(false) , RawReportReadingId(0)
56 Пустое тело функции.
```

<a id="sym-612393"></a>

## UGameInputDeveloperSettings::FindDeviceConfiguration

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 60 · function

```
const FGameInputDeviceConfiguration * UGameInputDeveloperSettings::FindDeviceConfiguration(const GameInputDeviceInfo * const Info) const
```

AST · строки 60–74

```
62 Если (!Info)
64   Возвращает nullptr
67 Возвращает DeviceConfigurations.FindByPredicate([&Info](const FGameInputDeviceConfiguration& DeviceConfig) { // Look for a matching Vendor ID and Product ID return (DeviceConfig.DeviceIdentifier.VendorId == Info->vendorId && DeviceConfig.DeviceIdentifier.ProductId == Info->productId); })
```

<a id="sym-612394"></a>

## UGameInputDeveloperSettings::FindDeviceConfiguration::__anon2a49ca320102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 68 · function

```
UGameInputDeveloperSettings::FindDeviceConfiguration::__anon2a49ca320102(const FGameInputDeviceConfiguration& DeviceConfig)
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [&Info]
70 Возвращает (DeviceConfig.DeviceIdentifier.VendorId == Info->vendorId && DeviceConfig.DeviceIdentifier.ProductId == Info->productId)
```

<a id="sym-612395"></a>

## UGameInputDeveloperSettings::FindDeviceConfiguration

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 76 · function

```
const FGameInputDeviceConfiguration * UGameInputDeveloperSettings::FindDeviceConfiguration(const FGameInputDeviceIdentifier & HardwareID) const
```

AST · строки 76–85

```
78 Возвращает DeviceConfigurations.FindByPredicate([&HardwareID](const FGameInputDeviceConfiguration& DeviceConfig) { // Look for a matching Vendor ID and Product ID return (DeviceConfig.DeviceIdentifier.VendorId == HardwareID.VendorId && DeviceConfig.DeviceIdentifier.ProductId == HardwareID.ProductId); })
```

<a id="sym-612396"></a>

## UGameInputDeveloperSettings::FindDeviceConfiguration::__anon2a49ca320202

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 79 · function

```
UGameInputDeveloperSettings::FindDeviceConfiguration::__anon2a49ca320202(const FGameInputDeviceConfiguration& DeviceConfig)
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [&HardwareID]
81 Возвращает (DeviceConfig.DeviceIdentifier.VendorId == HardwareID.VendorId && DeviceConfig.DeviceIdentifier.ProductId == HardwareID.ProductId)
```

<a id="sym-612397"></a>

## UE::GameInput::ConvertDeviceFamily

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 90 · function

```
EGameInputDeviceFamily UE::GameInput::ConvertDeviceFamily(const GameInputDeviceFamily RawFamily)
```

AST · строки 90–113

```
92 Выбор ветви — switch (RawFamily)
94   Ветка GameInputFamilyVirtual
95     Возвращает EGameInputDeviceFamily::Virtual
96   Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 3
97     Ветка GameInputFamilyUnknown
98       Возвращает EGameInputDeviceFamily::Unknown
100   Ветка GameInputFamilyXboxOne
101     Возвращает EGameInputDeviceFamily::XboxOne
102   Ветка GameInputFamilyXbox360
103     Возвращает EGameInputDeviceFamily::Xbox360
104   Ветка GameInputFamilyHid
105     Возвращает EGameInputDeviceFamily::Hid
106   Ветка GameInputFamilyI8042
107     Возвращает EGameInputDeviceFamily::I8042
108   Ветка GameInputFamilyAggregate
109     Возвращает EGameInputDeviceFamily::Aggregate
112 Возвращает EGameInputDeviceFamily::None
```

<a id="sym-612398"></a>

## UGameInputDeveloperSettings::ShouldIgnoreDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 116 · function

```
bool UGameInputDeveloperSettings::ShouldIgnoreDevice(const GameInputDeviceInfo * const Info) const
```

AST · строки 116–140

```
119 Если (!Info)
121   Возвращает true
125 Объявляет — const FGameInputDeviceIdentifier DeviceId(Info->vendorId, Info->productId);
126 Если (DevicesToIgnore.Contains(DeviceId))
128   Возвращает true
132 Объявляет — const EGameInputDeviceFamily DeviceFamily = UE::GameInput::ConvertDeviceFamily(Info->deviceFamily);
133 Если (!EnumHasAllFlags(static_cast<EGameInputDeviceFamily>(SupportedDeviceFamilies), DeviceFamily))
135   Возвращает true
139 Возвращает false
```

<a id="sym-612399"></a>

## UGameInputPlatformSettings::Get

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 144 · function

```
UGameInputPlatformSettings * UGameInputPlatformSettings::Get()
```

AST · строки 144–147

```
146 Возвращает UPlatformSettingsManager::Get().GetSettingsForPlatform<UGameInputPlatformSettings>()
```

<a id="sym-612400"></a>

## UGameInputPlatformSettings::InitializePlatformDefaults

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 149 · function

```
void UGameInputPlatformSettings::InitializePlatformDefaults()
```

AST · строки 149–169

```
153 Объявляет — const FName PlatformName = GetPlatformIniName();
154 Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
155 Если (PlatformInfo.DefaultInputType == "MouseAndKeyboard")
157   Записывает в bProcessKeyboard значение false
158   Записывает в bProcessMouse значение false
163   Записывает в bProcessGamepad значение false
164   Записывает в bProcessController значение false
165   Записывает в bProcessRawInput значение false
```

<a id="sym-612401"></a>

## UGameInputDeveloperSettings::UGameInputDeveloperSettings

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 171 · function

```
UGameInputDeveloperSettings::UGameInputDeveloperSettings(const FObjectInitializer & Initializer)
```

AST · строки 171–178

```
172 Инициализирует — : Super(Initializer) , SupportedDeviceFamilies(static_cast<uint32>(EGameInputDeviceFamily::All)) , bDoNotProcessDuplicateCapabilitiesForSingleUser(true) , bEnableHapticSensorSupport(false)
177 Вызывает PlatformSpecificSettings.Initialize(UGameInputPlatformSettings::StaticClass())
```

<a id="sym-612402"></a>

## UGameInputDeveloperSettings::IsHapticSupportEnabled

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 180 · function

```
bool UGameInputDeveloperSettings::IsHapticSupportEnabled() const
```

AST · строки 180–187

```
182 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
183   Возвращает bEnableHapticSensorSupport
184   Ветка препроцессора — #else
185     Возвращает false
```

<a id="sym-612403"></a>

## UGameInputDeveloperSettings::GetControllerButtonMappingDataKeyOptions

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 190 · function

```
const TArray<uint32> & UGameInputDeveloperSettings::GetControllerButtonMappingDataKeyOptions()
```

Границы Ctags · строки 190–229

```
194 Объявляет — static const TArray<uint32> Options = { 1 << 0, 1 << 1, 1 << 2, 1 << 3, 1 << 4, 1 << 5, 1 << 6, 1 << 7, 1 << 8, 1 << 9, 1 << 10, 1 << 11, 1 << 12, 1 << 13, 1 << 14, 1 << 15, 1 << 16, 1 << 17, 1 << 18, 1 << 19, 1 << 21, 1 << 22, 1 << 23, 1 << 24, 1 << 25, 1 << 26, 1 << 27, 1 << 28, 1 << 29, 1 << 30, };
228 Возвращает Options
```

<a id="sym-612404"></a>

## UGameInputDeveloperSettings::PostEditChangeProperty

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeveloperSettings.cpp, строка 231 · function

```
void UGameInputDeveloperSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 231–239

```
233 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
235 Если (OnInputSettingChanged.IsBound())
237   Вызывает OnInputSettingChanged.Broadcast()
```

<a id="sym-612405"></a>

## FGameInputDeviceContainer::FGameInputDeviceContainer

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 23 · function

```
FGameInputDeviceContainer::FGameInputDeviceContainer(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,IGameInputDevice * InDevice,GameInputKind InAllowedGameInputKinds,FPlatformUserId InUserId,FInputDeviceId InDeviceId)
```

AST · строки 23–47

```
29 Инициализирует — : MessageHandler(InMessageHandler) , Device(InDevice) , AllowedGameInputKinds(InAllowedGameInputKinds) , UserId(InUserId) , AssignedDeviceId(InDeviceId) , IgnoreReadingTimestamp(0)
36 Если (!InDevice)
38   Вызывает ensureAlwaysMsgf(false, TEXT("A Game Input container was created without a valid IGameInputDevice! This container will fail to process any input and we should not have gotten here."))
39   Завершает вызов без значения
43 Если (const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device))
45   Записывает в LocalDeviceId значение Info->deviceId
```

<a id="sym-612406"></a>

## FGameInputDeviceContainer::SetMessageHandler

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 49 · function

```
void FGameInputDeviceContainer::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-612407"></a>

## FGameInputDeviceContainer::InitalizeDeviceProcessors

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 54 · function

```
void FGameInputDeviceContainer::InitalizeDeviceProcessors()
```

AST · строки 54–69

```
56 Если (!Device)
58   Завершает вызов без значения
62 Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device);
64 Объявляет — const GameInputKind DeviceKind = Info->supportedInput;
66 Вызывает UE_LOGF(LogGameInput, Log, "InitalizeDeviceProcessors for device kind %ls with an allowed kind of %ls", *UE::GameInput::LexToString(DeviceKind), *UE::GameInput::LexToString(AllowedGameInputKinds))
68 Вызывает InitalizeDeviceProcessors_Impl()
```

<a id="sym-612408"></a>

## FGameInputDeviceContainer::RecreateDeviceProcessors

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 71 · function

```
void FGameInputDeviceContainer::RecreateDeviceProcessors(const GameInputKind InAllowedGameInputKinds)
```

AST · строки 71–85

```
73 Вызывает UE_CLOGF(AllowedGameInputKinds != InAllowedGameInputKinds, LogGameInput, Log, "[%s] Recreating device processors with new allowance. Changing from %ls to %ls", __func__, *UE::GameInput::LexToString(AllowedGameInputKinds), *UE::GameInput::LexToString(InAllowedGameInputKinds))
77 Записывает в AllowedGameInputKinds значение InAllowedGameInputKinds
80 Вызывает ClearInputState(nullptr)
81 Вызывает Processors.Empty()
84 Вызывает InitalizeDeviceProcessors()
```

<a id="sym-612409"></a>

## FGameInputDeviceContainer::InitalizeDeviceProcessors_Impl

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 87 · function

```
void FGameInputDeviceContainer::InitalizeDeviceProcessors_Impl()
```

AST · строки 87–198

```
89 Если (!Device)
91   Завершает вызов без значения
95 Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device);
97 Объявляет — const GameInputKind DeviceKind = Info->supportedInput;
99 Если (DeviceKind & AllowedGameInputKinds & GameInputKindGamepad)
101   Вызывает Processors.Emplace(MakeShared<FGameInputGamepadDeviceProcessor>())
104 Если (DeviceKind & AllowedGameInputKinds & GameInputKindKeyboard)
106   Вызывает Processors.Emplace(MakeShared<FGameInputKeyboardDeviceProcessor>())
116 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_TOUCH
117   Если (DeviceKind & AllowedGameInputKinds & GameInputKindTouch)
119     Вызывает Processors.Emplace(MakeShared<FGameInputTouchDeviceProcessor>())
124 Объявляет — const UGameInputDeveloperSettings* Settings = GetDefault<UGameInputDeveloperSettings>();
125 Объявляет — const UGameInputPlatformSettings* PlatformSettings = UGameInputPlatformSettings::Get();
128 Если (DeviceKind & AllowedGameInputKinds & GameInputKindController)
130   Объявляет — const bool bIsDeviceAllowed = PlatformSettings->bSpecialDevicesRequireExplicitDeviceConfiguration ? (Settings->FindDeviceConfiguration(Info) != nullptr) : true;
135   Если (bIsDeviceAllowed)
137     Вызывает Processors.Emplace(MakeShared<FGameInputControllerDeviceProcessor>())
139   Иначе
141     Вызывает UE_LOGF( LogGameInput, Warning, "A game input controller device (%ls) was connected but will not be processed because it does not have an explict device configuration", *UE::GameInput::LexToString(Device))
149 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_RAW
151   Если (DeviceKind & AllowedGameInputKinds & GameInputKindRawDeviceReport)
153     Объявляет — const bool bIsDeviceAllowed = PlatformSettings->bSpecialDevicesRequireExplicitDeviceConfiguration ? (Settings->FindDeviceConfiguration(Info) != nullptr) : true;
158     Если (bIsDeviceAllowed)
160       Вызывает Processors.Emplace(MakeShared<FGameInputRawDeviceProcessor>())
162     Иначе
164       Вызывает UE_LOGF( LogGameInput, Warning, "A raw game input device (%ls) was connected but will not be processed because it does not have an explicit device configuration", *UE::GameInput::LexToString(Device))
174 Если (DeviceKind & AllowedGameInputKinds & GameInputKindRacingWheel)
176   Вызывает Processors.Emplace(MakeShared<FGameInputRacingWheelProcessor>())
180 Если (DeviceKind & AllowedGameInputKinds & GameInputKindArcadeStick)
182   Вызывает Processors.Emplace(MakeShared<FGameInputArcadeStickProcessor>())
186 Если (DeviceKind & AllowedGameInputKinds & GameInputKindFlightStick)
188   Вызывает Processors.Emplace(MakeShared<FGameInputFlightStickProcessor>())
192 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_SENSORS
193   Если (DeviceKind & AllowedGameInputKinds & GameInputKindSensors)
195     Вызывает Processors.Emplace(MakeShared<FGameInputGamepadSensorDeviceProcessor>())
```

<a id="sym-612410"></a>

## FGameInputDeviceContainer::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 200 · function

```
const GameInputKind FGameInputDeviceContainer::ProcessInput(IGameInput * GameInput,const GameInputKind CurrentSupportedKind,const GameInputKind ProcessedKindsForPlatformUserThisFrame)
```

AST · строки 200–338

```
202 Объявляет — GameInputKind OutProcessedInputKinds = GameInputKindUnknown;
211 Если (!Device)
213   Возвращает OutProcessedInputKinds
216 Объявляет — const bool bDoNotProcessDuplicateCapabilitiesForSingleUser = GetDefault<UGameInputDeveloperSettings>()->bDoNotProcessDuplicateCapabilitiesForSingleUser;
218 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_DLI
228   Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device);
230   Если (Info && (Info->capabilities & GameInputDeviceCapabilitySynchronization) != 0)
232     Вызывает Device->SendInputSynchronizationHint()
238 Если (!LastReading.IsValid())
240   Вызывает GameInput->GetCurrentReading(CurrentSupportedKind, Device, &LastReading)
243 Объявляет — int32 NumReadingsProcessed = 0;
245 Цикл с условием — while (LastReading.IsValid())
248   Объявляет — TComPtr<IGameInputReading> Reading;
249   Объявляет — HRESULT hr = GameInput->GetNextReading(LastReading.Get(), CurrentSupportedKind, Device, &Reading);
252   Объявляет — const bool bIsLastReadingOfFrame = (hr == GAMEINPUT_E_READING_NOT_FOUND);
254   Если (FAILED(hr))
256     Если (hr != GAMEINPUT_E_READING_NOT_FOUND)
259       Вызывает LastReading.Reset()
260       Выходит из ближайшего цикла или switch — break;
265   Если (Reading && Reading->GetTimestamp() < IgnoreReadingTimestamp)
267     Записывает в LastReading значение Reading
268     Возвращает OutProcessedInputKinds
271   Объявляет — const GameInputKind CurrentReadingKind = Reading ? Reading->GetInputKind() : LastReading->GetInputKind();
275   Объявляет — IGameInputDeviceProcessor::FGameInputEventParams Params = {};
276   Записывает в Params.Reading значение Reading
277   Записывает в Params.PreviousReading значение LastReading
278   Записывает в Params.Device значение Device
279   Записывает в Params.MessageHandler значение MessageHandler
280   Записывает в Params.PlatformUserId значение UserId
281   Записывает в Params.InputDeviceId значение AssignedDeviceId
283   Перебор — for (TSharedPtr<IGameInputDeviceProcessor>& Processor : Processors)
285     Объявляет — const GameInputKind ProcessorKind = Processor->GetSupportedReadingKind();
289     Если (NumReadingsProcessed == 0 && bDoNotProcessDuplicateCapabilitiesForSingleUser && (ProcessedKindsForPlatformUserThisFrame & ProcessorKind) != 0)
291       Переходит к следующей итерации — continue;
295     Если ((ProcessorKind & CurrentReadingKind) != 0)
297       Объявляет — bool bHasInputThisFrame = false;
298       Если (bIsLastReadingOfFrame)
301         Вызывает ensure(!Params.Reading && Params.PreviousReading)
302         Обновляет bHasInputThisFrame операцией |= с Processor->PostProcessInput(Params)
304       Иначе
308         Вызывает ensure(Params.Reading && Params.PreviousReading)
309         Обновляет bHasInputThisFrame операцией |= с Processor->ProcessInput(Params)
310         Операция — ++NumReadingsProcessed
314       Если (bHasInputThisFrame)
316         Обновляет OutProcessedInputKinds операцией |= с ProcessorKind
323   Если (bIsLastReadingOfFrame)
325     Выходит из ближайшего цикла или switch — break;
329   Записывает в LastReading значение Reading
332   Записывает в LastReadingTimestamp значение LastReading->GetTimestamp()
335 Вызывает UE_CLOGF(NumReadingsProcessed > 0, LogGameInput, VeryVerbose, "Processed '%d' GameInput readings off the input stack for device: %ls", NumReadingsProcessed, *UE::GameInput::LexToString(Device))
337 Возвращает OutProcessedInputKinds
```

<a id="sym-612411"></a>

## FGameInputDeviceContainer::ClearInputState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 340 · function

```
void FGameInputDeviceContainer::ClearInputState(IGameInput * GameInput)
```

AST · строки 340–356

```
342 Объявляет — IGameInputDeviceProcessor::FGameInputEventParams Params = {};
343 Записывает в Params.Reading значение nullptr
344 Записывает в Params.PreviousReading значение nullptr
345 Записывает в Params.Device значение Device
346 Записывает в Params.MessageHandler значение MessageHandler
347 Записывает в Params.PlatformUserId значение UserId
348 Записывает в Params.InputDeviceId значение AssignedDeviceId
350 Перебор — for (TSharedPtr<IGameInputDeviceProcessor>& Processor : Processors)
352   Вызывает Processor->ClearState(Params)
355 Вызывает LastReading.Reset()
```

<a id="sym-612412"></a>

## FGameInputDeviceContainer::GetGameInputDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 358 · function

```
IGameInputDevice * FGameInputDeviceContainer::GetGameInputDevice() const
```

AST · строки 358–361

```
360 Возвращает Device
```

<a id="sym-612413"></a>

## FGameInputDeviceContainer::SetGameInputDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 363 · function

```
void FGameInputDeviceContainer::SetGameInputDevice(IGameInputDevice * InDevice)
```

AST · строки 363–387

```
366 Если (InDevice == Device)
368   Завершает вызов без значения
371 Записывает в Device значение InDevice
373 Если (Device)
381   Если (const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device))
383     Объявляет — const bool bAppIdsAreTheSame = (FMemory::Memcmp(&Info->deviceId, &LocalDeviceId, sizeof(LocalDeviceId)) == 0);
384     Вызывает ensure(bAppIdsAreTheSame)
```

<a id="sym-612414"></a>

## FGameInputDeviceContainer::GetGameInputDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 389 · function

```
APP_LOCAL_DEVICE_ID FGameInputDeviceContainer::GetGameInputDeviceId() const
```

AST · строки 389–392

```
391 Возвращает LocalDeviceId
```

<a id="sym-612415"></a>

## FGameInputDeviceContainer::SetPlatformUserId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 394 · function

```
void FGameInputDeviceContainer::SetPlatformUserId(const FPlatformUserId InUserId)
```

Выполняет присваивание UserId из InUserId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–397

```
396 Записывает в UserId значение InUserId
```

<a id="sym-612416"></a>

## FGameInputDeviceContainer::GetPlatformUserId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 399 · function

```
FPlatformUserId FGameInputDeviceContainer::GetPlatformUserId() const
```

AST · строки 399–402

```
401 Возвращает UserId
```

<a id="sym-612417"></a>

## FGameInputDeviceContainer::SetInputDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 404 · function

```
void FGameInputDeviceContainer::SetInputDeviceId(const FInputDeviceId InDeviceId)
```

Выполняет присваивание AssignedDeviceId из InDeviceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–407

```
406 Записывает в AssignedDeviceId значение InDeviceId
```

<a id="sym-612418"></a>

## FGameInputDeviceContainer::GetDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 409 · function

```
FInputDeviceId FGameInputDeviceContainer::GetDeviceId() const
```

AST · строки 409–412

```
411 Возвращает AssignedDeviceId
```

<a id="sym-612419"></a>

## FGameInputDeviceContainer::GetLastReadingTimestamp

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 414 · function

```
uint64 FGameInputDeviceContainer::GetLastReadingTimestamp() const
```

AST · строки 414–417

```
416 Возвращает LastReadingTimestamp
```

<a id="sym-612420"></a>

## FGameInputDeviceContainer::GetNumberOfProcessors

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputDeviceContainer.cpp, строка 419 · function

```
const int32 FGameInputDeviceContainer::GetNumberOfProcessors() const
```

Возвращает результат Processors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает Processors.Num()
```

<a id="sym-612421"></a>

## UE::GameInput::WasapiHaptics::IsNoneLocation

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 30 · function

```
bool UE::GameInput::WasapiHaptics::IsNoneLocation(const GUID & G)
```

AST · строки 30–34

```
32 Объявляет — static const GUID ZeroGuid = {};
33 Возвращает FMemory::Memcmp(&G, &ZeroGuid, sizeof(GUID)) == 0
```

<a id="sym-612422"></a>

## FHapticRenderRunnable::Run

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 41 · function

```
uint32 FHapticRenderRunnable::Run()
```

AST · строки 41–74

```
43 Записывает в bIsRunning значение true
47 Объявляет — Audio::FScopedCoInitialize ScopedCoInitialize;
49 Цикл с условием — while (bIsRunning.load())
51   Объявляет — constexpr DWORD TimeoutMs = 1000;
52   Объявляет — const DWORD Result = ::WaitForSingleObject(SampleReadyEvent, TimeoutMs);
54   Если (!bIsRunning.load())
56     Выходит из ближайшего цикла или switch — break;
59   Если (Result == WAIT_OBJECT_0)
61     Если (Owner)
63       Объявляет — HRESULT hr = Owner->ServiceRenderCallback();
64       Если (hr == AUDCLNT_E_DEVICE_INVALIDATED || hr == AUDCLNT_E_RESOURCES_INVALIDATED)
66         Вызывает Owner->RecoverFromInvalidation()
73 Возвращает 0
```

<a id="sym-612423"></a>

## FHapticRenderRunnable::Stop

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 76 · function

```
void FHapticRenderRunnable::Stop()
```

AST · строки 76–83

```
78 Записывает в bIsRunning значение false
79 Если (SampleReadyEvent)
81   Вызывает ::SetEvent(SampleReadyEvent)
```

<a id="sym-612424"></a>

## FGameInputHapticAudioDevice::FGameInputHapticAudioDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 89 · prototype

```
FGameInputHapticAudioDevice::FGameInputHapticAudioDevice()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612425"></a>

## FGameInputHapticAudioDevice::~FGameInputHapticAudioDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 91 · function

```
FGameInputHapticAudioDevice::~FGameInputHapticAudioDevice()
```

Передаёт управление Teardown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Teardown()
```

<a id="sym-612426"></a>

## FGameInputHapticAudioDevice::Initialize

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 96 · function

```
bool FGameInputHapticAudioDevice::Initialize(const FString & AudioEndpointId,TArrayView<const GUID> InHapticLocations)
```

AST · строки 96–164

```
98 Если (bIsSetup.load(std::memory_order_acquire))
100   Вызывает Teardown()
103 Записывает в EndpointId значение AudioEndpointId
104 Вызывает HapticLocations.Reset(InHapticLocations.Num())
105 Вызывает HapticLocations.Append(InHapticLocations.GetData(), InHapticLocations.Num())
107 Записывает в SampleReadyEvent значение ::CreateEventEx(nullptr, nullptr, 0, EVENT_ALL_ACCESS)
108 Если (!SampleReadyEvent)
110   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: CreateEventEx failed"))
111   Возвращает false
114 Если (!InitializeInternal())
116   Вызывает ShutdownInternal()
117   Если (SampleReadyEvent)
117     Вызывает ::CloseHandle(SampleReadyEvent)
117     Записывает в SampleReadyEvent значение nullptr
118   Возвращает false
124 Если (GEngine)
126   Если (FAudioDeviceHandle MainAudioDevice = GEngine->GetMainAudioDevice())
128     Объявляет — const float Headroom = FMath::Clamp(MainAudioDevice->GetPlatformAudioHeadroom(), UE_KINDA_SMALL_NUMBER, 1.f);
129     Записывает в OutputGain значение 1.f / Headroom
133 Объявляет — const int32 QueueSize = UE::GameInput::EHapticAudioDefaults::HapticNumFrames * NumChannels * UE::GameInput::EHapticAudioDefaults::HapticQueueDepth + 1;
137 Записывает в AudioQueue значение MakeUnique<TCircularQueue<float>>(QueueSize)
140 Записывает в RenderRunnable значение MakeUnique<FHapticRenderRunnable>(this, SampleReadyEvent)
141 Вызывает RenderThread.Reset(FRunnableThread::Create( RenderRunnable.Get(), TEXT("GameInputHapticRender"), 0, TPri_TimeCritical))
147 Если (!RenderThread.IsValid())
149   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: Failed to create render thread"))
150   Вызывает RenderRunnable.Reset()
151   Вызывает AudioQueue.Reset()
152   Вызывает ShutdownInternal()
153   Если (SampleReadyEvent)
153     Вызывает ::CloseHandle(SampleReadyEvent)
153     Записывает в SampleReadyEvent значение nullptr
154   Возвращает false
157 Вызывает bIsSetup.store(true, std::memory_order_release)
159 Вызывает UE_LOG(LogGameInput, Log, TEXT("FGameInputHapticAudioDevice: Initialized (endpoint='%s', locations=%d, channels=%d, rate=%u)"), *AudioEndpointId, HapticLocations.Num(), NumChannels, SampleRate)
163 Возвращает true
```

<a id="sym-612427"></a>

## FGameInputHapticAudioDevice::InitializeInternal

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 166 · function

```
bool FGameInputHapticAudioDevice::InitializeInternal()
```

AST · строки 166–320

```
168 Объявляет — using namespace UE::GameInput::WasapiHaptics;
170 Объявляет — Audio::FScopedCoInitialize ScopedCoInitialize;
172 Объявляет — TComPtr<IMMDeviceEnumerator> Enumerator;
173 Объявляет — HRESULT hr = ::CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, IID_PPV_ARGS(&Enumerator));
174 Если (FAILED(hr) || !Enumerator)
176   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: CoCreateInstance(MMDeviceEnumerator) failed (hr=0x%X)"), hr)
177   Возвращает false
180 Записывает в hr значение Enumerator->GetDevice(*EndpointId, &MMDevice)
181 Если (FAILED(hr) || !MMDevice)
183   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: Enumerator->GetDevice('%s') failed (hr=0x%X)"), *EndpointId, hr)
184   Возвращает false
187 Записывает в hr значение MMDevice->Activate(__uuidof(IAudioClient2), CLSCTX_ALL, nullptr, IID_PPV_ARGS_Helper(&AudioClient))
188 Если (FAILED(hr) || !AudioClient)
190   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: IMMDevice->Activate failed (hr=0x%X)"), hr)
191   Возвращает false
196 Объявляет — AudioClientProperties Props = {};
197 Записывает в Props.cbSize значение sizeof(Props)
198 Записывает в Props.bIsOffload значение false
199 Записывает в Props.eCategory значение AudioCategory_GameEffects
200 Вызывает AudioClient->SetClientProperties(&Props)
204 Объявляет — WORD ActiveChannels = 0;
205 Объявляет — DWORD ChannelMask = 0;
206 Цикл — for (int32 i = 0; i < HapticLocations.Num() && i < (int32)UE_ARRAY_COUNT(ChannelMasks); ++i)
208   Если (!IsNoneLocation(HapticLocations[i]))
210     Обновляет ChannelMask операцией |= с ChannelMasks[i]
211     Операция — ++ActiveChannels
214 Если (ActiveChannels == 0)
217   Записывает в ActiveChannels значение 1
218   Записывает в ChannelMask значение SPEAKER_FRONT_LEFT
224 Объявляет — WAVEFORMATEX* DeviceMixFormat = nullptr;
225 Записывает в hr значение AudioClient->GetMixFormat(&DeviceMixFormat)
226 Если (FAILED(hr) || !DeviceMixFormat)
228   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: GetMixFormat failed (hr=0x%X)"), hr)
229   Возвращает false
231 Объявляет — const uint32 DeviceSampleRate = DeviceMixFormat->nSamplesPerSec;
232 Вызывает ::CoTaskMemFree(DeviceMixFormat)
236 Объявляет — WAVEFORMATEXTENSIBLE* Wfx = static_cast<WAVEFORMATEXTENSIBLE*>(::CoTaskMemAlloc(sizeof(WAVEFORMATEXTENSIBLE)));
237 Если (!Wfx)
239   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: CoTaskMemAlloc(WAVEFORMATEXTENSIBLE) failed"))
240   Возвращает false
242 Вызывает FMemory::Memzero(Wfx, sizeof(WAVEFORMATEXTENSIBLE))
244 Записывает в Wfx->Format.wFormatTag значение WAVE_FORMAT_EXTENSIBLE
245 Записывает в Wfx->Format.nChannels значение ActiveChannels
246 Записывает в Wfx->Format.nSamplesPerSec значение DeviceSampleRate
247 Записывает в Wfx->Format.wBitsPerSample значение 32
248 Записывает в Wfx->Format.nBlockAlign значение (WORD)(ActiveChannels * (Wfx->Format.wBitsPerSample / 8))
249 Записывает в Wfx->Format.nAvgBytesPerSec значение Wfx->Format.nSamplesPerSec * Wfx->Format.nBlockAlign
250 Записывает в Wfx->Format.cbSize значение sizeof(WAVEFORMATEXTENSIBLE) - sizeof(WAVEFORMATEX)
251 Записывает в Wfx->Samples.wValidBitsPerSample значение Wfx->Format.wBitsPerSample
252 Записывает в Wfx->dwChannelMask значение ChannelMask
253 Записывает в Wfx->SubFormat значение KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
255 Записывает в MixFormat значение reinterpret_cast<WAVEFORMATEX*>(Wfx)
257 Объявляет — const DWORD Flags = AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_NOPERSIST | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM;
262 Записывает в hr значение AudioClient->Initialize(AUDCLNT_SHAREMODE_SHARED, Flags, 0, 0, MixFormat, nullptr)
263 Если (FAILED(hr))
265   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: IAudioClient::Initialize failed (hr=0x%X)"), hr)
266   Возвращает false
269 Объявляет — REFERENCE_TIME DefaultPeriod = 0;
270 Объявляет — REFERENCE_TIME MinPeriod = 0;
271 Если (SUCCEEDED(AudioClient->GetDevicePeriod(&DefaultPeriod, &MinPeriod)))
273   Объявляет — constexpr REFERENCE_TIME ReftimesPerSecond = 10000000LL;
274   Записывает в FramesPerPeriod значение (uint32)((double)MixFormat->nSamplesPerSec * (double)DefaultPeriod / (double)ReftimesPerSecond + 0.5)
277 Записывает в hr значение AudioClient->GetBufferSize(&BufferFrames)
278 Если (FAILED(hr))
280   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: GetBufferSize failed (hr=0x%X)"), hr)
281   Возвращает false
284 Записывает в hr значение AudioClient->GetService(__uuidof(IAudioRenderClient), IID_PPV_ARGS_Helper(&RenderClient))
285 Если (FAILED(hr) || !RenderClient)
287   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: GetService(IAudioRenderClient) failed (hr=0x%X)"), hr)
288   Возвращает false
291 Записывает в hr значение AudioClient->SetEventHandle(SampleReadyEvent)
292 Если (FAILED(hr))
294   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: SetEventHandle failed (hr=0x%X)"), hr)
295   Возвращает false
298 Записывает в NumChannels значение ActiveChannels
299 Записывает в SampleRate значение MixFormat->nSamplesPerSec
300 Записывает в BlockAlign значение MixFormat->nBlockAlign
305 Объявляет — BYTE* Data = nullptr;
306 Если (SUCCEEDED(RenderClient->GetBuffer(BufferFrames, &Data)))
308   Вызывает RenderClient->ReleaseBuffer(BufferFrames, AUDCLNT_BUFFERFLAGS_SILENT)
312 Записывает в hr значение AudioClient->Start()
313 Если (FAILED(hr))
315   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: AudioClient->Start failed (hr=0x%X)"), hr)
316   Возвращает false
319 Возвращает true
```

<a id="sym-612428"></a>

## FGameInputHapticAudioDevice::Teardown

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 322 · function

```
void FGameInputHapticAudioDevice::Teardown()
```

AST · строки 322–362

```
325 Если (!bIsSetup.load(std::memory_order_acquire) && !RenderThread.IsValid() && !SampleReadyEvent)
327   Завершает вызов без значения
331 Вызывает bIsSetup.store(false, std::memory_order_release)
336 Если (RenderRunnable.IsValid())
338   Вызывает RenderRunnable->Stop()
340 Если (RenderThread.IsValid())
342   Вызывает RenderThread->Kill(true)
343   Вызывает RenderThread.Reset()
345 Вызывает RenderRunnable.Reset()
349 Объявляет — FScopeLock Lock(&StateLock);
350 Вызывает AudioQueue.Reset()
353 Вызывает ShutdownInternal()
355 Если (SampleReadyEvent)
357   Вызывает ::CloseHandle(SampleReadyEvent)
358   Записывает в SampleReadyEvent значение nullptr
361 Вызывает UE_LOG(LogGameInput, Log, TEXT("FGameInputHapticAudioDevice: Torn down"))
```

<a id="sym-612429"></a>

## FGameInputHapticAudioDevice::ShutdownInternal

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 364 · function

```
void FGameInputHapticAudioDevice::ShutdownInternal()
```

AST · строки 364–382

```
366 Если (AudioClient)
368   Вызывает AudioClient->Stop()
370 Вызывает RenderClient.Reset()
371 Вызывает AudioClient.Reset()
372 Вызывает MMDevice.Reset()
374 Если (MixFormat)
376   Вызывает ::CoTaskMemFree(MixFormat)
377   Записывает в MixFormat значение nullptr
380 Записывает в BufferFrames значение 0
381 Записывает в FramesPerPeriod значение 0
```

<a id="sym-612430"></a>

## FGameInputHapticAudioDevice::PushAudio

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 384 · function

```
void FGameInputHapticAudioDevice::PushAudio(const TArrayView<const float> & InAudio,int32 InNumChannels)
```

AST · строки 384–431

```
386 Если (InAudio.Num() == 0 || !bIsSetup.load(std::memory_order_acquire))
388   Завершает вызов без значения
391 Объявляет — FScopeLock Lock(&StateLock);
392 Если (!bIsSetup.load(std::memory_order_acquire) || !AudioQueue)
394   Завершает вызов без значения
397 Объявляет — const float* Src = InAudio.GetData();
399 Если (InNumChannels == 1)
402   Цикл — for (int32 i = 0; i < InAudio.Num(); ++i)
404     Объявляет — const float Sample = Src[i] * OutputGain;
405     Цикл — for (int32 Ch = 0; Ch < NumChannels; ++Ch)
407       Вызывает AudioQueue->Enqueue(Sample)
411 Иначе
411   Если (InNumChannels == NumChannels)
413     Цикл — for (int32 i = 0; i < InAudio.Num(); ++i)
415       Вызывает AudioQueue->Enqueue(Src[i] * OutputGain)
418   Иначе
421     Объявляет — const int32 NumFrames = InAudio.Num() / InNumChannels;
422     Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
424       Объявляет — const float Sample = Src[Frame * InNumChannels] * OutputGain;
425       Цикл — for (int32 Ch = 0; Ch < NumChannels; ++Ch)
427         Вызывает AudioQueue->Enqueue(Sample)
```

<a id="sym-612431"></a>

## FGameInputHapticAudioDevice::ServiceRenderCallback

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 433 · function

```
HRESULT FGameInputHapticAudioDevice::ServiceRenderCallback()
```

AST · строки 433–463

```
435 Если (!AudioClient || !RenderClient)
437   Возвращает S_OK
440 Объявляет — UINT32 Padding = 0;
441 Объявляет — HRESULT hr = AudioClient->GetCurrentPadding(&Padding);
442 Если (FAILED(hr))
444   Возвращает hr
447 Объявляет — const UINT32 FramesAvailable = (BufferFrames > Padding) ? (BufferFrames - Padding) : 0;
448 Если (FramesAvailable == 0)
450   Возвращает S_OK
453 Объявляет — BYTE* Data = nullptr;
454 Записывает в hr значение RenderClient->GetBuffer(FramesAvailable, &Data)
455 Если (FAILED(hr))
457   Возвращает hr
460 Вызывает FillRenderBuffer(Data, FramesAvailable)
462 Возвращает RenderClient->ReleaseBuffer(FramesAvailable, 0)
```

<a id="sym-612432"></a>

## FGameInputHapticAudioDevice::FillRenderBuffer

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 465 · function

```
void FGameInputHapticAudioDevice::FillRenderBuffer(BYTE * Dst,uint32 FramesToWrite)
```

AST · строки 465–485

```
467 Объявляет — float* Out = reinterpret_cast<float*>(Dst);
468 Объявляет — const uint32 TotalFloats = FramesToWrite * (uint32)NumChannels;
473 Если (!AudioQueue)
475   Вызывает FMemory::Memzero(Out, TotalFloats * sizeof(float))
476   Завершает вызов без значения
479 Цикл — for (uint32 i = 0; i < TotalFloats; ++i)
481   Объявляет — float Value = 0.f;
482   Вызывает AudioQueue->Dequeue(Value)
483   Записывает в Out[i] значение Value
```

<a id="sym-612433"></a>

## FGameInputHapticAudioDevice::RecoverFromInvalidation

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.cpp, строка 487 · function

```
void FGameInputHapticAudioDevice::RecoverFromInvalidation()
```

AST · строки 487–503

```
489 Если (!bIsSetup.load(std::memory_order_acquire))
491   Завершает вызов без значения
494 Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: Recovering from device invalidation"))
495 Вызывает ShutdownInternal()
497 Если (!InitializeInternal())
499   Вызывает UE_LOG(LogGameInput, Warning, TEXT("FGameInputHapticAudioDevice: Recovery InitializeInternal failed"))
```

<a id="sym-612434"></a>

## FHapticRenderRunnable::FHapticRenderRunnable

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 50 · function

```
FHapticRenderRunnable::FHapticRenderRunnable(FGameInputHapticAudioDevice * InOwner,HANDLE InSampleReadyEvent)
```

AST · строки 50–53

```
51 Инициализирует — : Owner(InOwner) , SampleReadyEvent(InSampleReadyEvent)
53 Пустое тело функции.
```

<a id="sym-612435"></a>

## FHapticRenderRunnable::Run

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 55 · prototype

```
uint32 FHapticRenderRunnable::Run()
```

[Разбор связанной реализации](symbols-0613.md#sym-612422)

<a id="sym-612436"></a>

## FHapticRenderRunnable::Stop

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 56 · prototype

```
void FHapticRenderRunnable::Stop()
```

[Разбор связанной реализации](symbols-0613.md#sym-612423)

<a id="sym-612437"></a>

## FGameInputHapticAudioDevice::FGameInputHapticAudioDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 75 · prototype

```
FGameInputHapticAudioDevice::FGameInputHapticAudioDevice()
```

[Разбор связанной реализации](symbols-0613.md#sym-612424)

<a id="sym-612438"></a>

## FGameInputHapticAudioDevice::~FGameInputHapticAudioDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 76 · prototype

```
FGameInputHapticAudioDevice::~FGameInputHapticAudioDevice()
```

[Разбор связанной реализации](symbols-0613.md#sym-612425)

<a id="sym-612439"></a>

## FGameInputHapticAudioDevice::Initialize

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 89 · prototype

```
bool FGameInputHapticAudioDevice::Initialize(const FString & AudioEndpointId,TArrayView<const GUID> InHapticLocations)
```

[Разбор связанной реализации](symbols-0613.md#sym-612426)

Комментарий исходника

```
Set up WASAPI targeting the given endpoint using the supplied haptic locations
to build a WAVEFORMATEXTENSIBLE channel mask. Safe to call multiple times;
re-initializes on repeated calls.

@param AudioEndpointId     The WASAPI device ID from GameInputHapticInfo::audioEndpointId.
@param InHapticLocations   GameInputHapticLocation GUIDs from GameInputHapticInfo::locations,
                           sized to locationCount. The count also becomes the render-side
                           channel count.
@return true if WASAPI was successfully initialized.
```

<a id="sym-612440"></a>

## FGameInputHapticAudioDevice::Teardown

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 92 · prototype

```
void FGameInputHapticAudioDevice::Teardown()
```

[Разбор связанной реализации](symbols-0613.md#sym-612428)

Комментарий исходника

```
Shut down WASAPI and release all resources. Safe to call when not initialized.
```

<a id="sym-612441"></a>

## FGameInputHapticAudioDevice::IsInitialized

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 94 · function

```
bool FGameInputHapticAudioDevice::IsInitialized() const
```

Возвращает результат bIsSetup.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает bIsSetup.load(std::memory_order_acquire)
```

<a id="sym-612442"></a>

## FGameInputHapticAudioDevice::GetNumChannels

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 95 · function

```
int32 FGameInputHapticAudioDevice::GetNumChannels() const
```

AST · строки 95–95

```
95 Возвращает NumChannels
```

<a id="sym-612443"></a>

## FGameInputHapticAudioDevice::GetSampleRate

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 96 · function

```
uint32 FGameInputHapticAudioDevice::GetSampleRate() const
```

AST · строки 96–96

```
96 Возвращает SampleRate
```

<a id="sym-612444"></a>

## FGameInputHapticAudioDevice::PushAudio

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 102 · prototype

```
void FGameInputHapticAudioDevice::PushAudio(const TArrayView<const float> & InAudio,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0613.md#sym-612430)

Комментарий исходника

```
Enqueue audio samples. Called from the UE audio thread via FGameInputHapticEndpoint::OnAudioCallback.
Handles mono→N-channel upmix and applies platform headroom gain compensation.
```

<a id="sym-612445"></a>

## FGameInputHapticAudioDevice::InitializeInternal

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 112 · prototype

```
bool FGameInputHapticAudioDevice::InitializeInternal()
```

[Разбор связанной реализации](symbols-0613.md#sym-612427)

Комментарий исходника

```
Runs the CoCreateInstance → Activate → Initialize → Start sequence using the
cached EndpointId + HapticLocations. Called both by Initialize() on the game
thread (first boot) and by RecoverFromInvalidation() on the render thread
(after AUDCLNT_E_*_INVALIDATED).
```

<a id="sym-612446"></a>

## FGameInputHapticAudioDevice::ShutdownInternal

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 115 · prototype

```
void FGameInputHapticAudioDevice::ShutdownInternal()
```

[Разбор связанной реализации](symbols-0613.md#sym-612429)

Комментарий исходника

```
Release COM pointers and MixFormat. Does not touch events, threads, or the queue.
```

<a id="sym-612447"></a>

## FGameInputHapticAudioDevice::ServiceRenderCallback

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 118 · prototype

```
HRESULT FGameInputHapticAudioDevice::ServiceRenderCallback()
```

[Разбор связанной реализации](symbols-0613.md#sym-612431)

Комментарий исходника

```
Render-thread callback invoked when SampleReadyEvent fires.
```

<a id="sym-612448"></a>

## FGameInputHapticAudioDevice::FillRenderBuffer

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 121 · prototype

```
void FGameInputHapticAudioDevice::FillRenderBuffer(BYTE * Dst,uint32 FramesToWrite)
```

[Разбор связанной реализации](symbols-0613.md#sym-612432)

Комментарий исходника

```
Drain AudioQueue into the WASAPI render buffer; zero-fill on underrun.
```

<a id="sym-612449"></a>

## FGameInputHapticAudioDevice::RecoverFromInvalidation

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 125 · prototype

```
void FGameInputHapticAudioDevice::RecoverFromInvalidation()
```

[Разбор связанной реализации](symbols-0613.md#sym-612433)

Комментарий исходника

```
Tear down and re-run InitializeInternal(). Called on the render thread when
ServiceRenderCallback returns AUDCLNT_E_*_INVALIDATED.
```

<a id="sym-612450"></a>

## FGameInputHapticEndpoint::FGameInputHapticEndpoint

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 171 · function

```
FGameInputHapticEndpoint::FGameInputHapticEndpoint(TSharedRef<FGameInputHapticAudioDevice> InDevice)
```

AST · строки 171–173

```
172 Инициализирует — : Device(MoveTemp(InDevice))
173 Пустое тело функции.
```

<a id="sym-612451"></a>

## FGameInputHapticEndpoint::GetSampleRate

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 175 · function

```
float FGameInputHapticEndpoint::GetSampleRate() const
```

AST · строки 175–182

```
181 Возвращает static_cast<float>(UE::GameInput::EHapticAudioDefaults::HapticSampleRate)
```

<a id="sym-612452"></a>

## FGameInputHapticEndpoint::GetNumChannels

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 184 · function

```
int32 FGameInputHapticEndpoint::GetNumChannels() const
```

AST · строки 184–192

```
191 Возвращает 2
```

<a id="sym-612453"></a>

## FGameInputHapticEndpoint::IsImplemented

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 194 · function

```
bool FGameInputHapticEndpoint::IsImplemented()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–197

```
196 Возвращает true
```

<a id="sym-612454"></a>

## FGameInputHapticEndpoint::EndpointRequiresCallback

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 199 · function

```
bool FGameInputHapticEndpoint::EndpointRequiresCallback() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–202

```
201 Возвращает true
```

<a id="sym-612455"></a>

## FGameInputHapticEndpoint::GetDesiredNumFrames

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 204 · function

```
int32 FGameInputHapticEndpoint::GetDesiredNumFrames() const
```

AST · строки 204–207

```
206 Возвращает UE::GameInput::EHapticAudioDefaults::HapticNumFrames
```

<a id="sym-612456"></a>

## FGameInputHapticEndpoint::OnAudioCallback

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticAudioDevice.h, строка 209 · function

```
bool FGameInputHapticEndpoint::OnAudioCallback(const TArrayView<const float> & InAudio,const int32 & NumChannels,const IAudioEndpointSettingsProxy * InSettings)
```

AST · строки 209–217

```
214 Вызывает check(NumChannels == GetNumChannels())
215 Вызывает Device->PushAudio(InAudio, NumChannels)
216 Возвращает true
```

<a id="sym-612457"></a>

## FGameInputHapticEndpointFactory::FGameInputHapticEndpointFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 21 · function

```
FGameInputHapticEndpointFactory::FGameInputHapticEndpointFactory()
```

AST · строки 21–36

```
26 Объявляет — const IAudioEndpointFactory* ExistingEndpoint = IAudioEndpointFactory::Get(UE::VibrationOutputName);
27 Если (ExistingEndpoint && ExistingEndpoint->bIsImplemented)
29   Вызывает UE_LOGF(LogGameInput, Warning, "FGameInputHapticEndpointFactory will not be registered! There is an existing endpoint with the name '%ls'", *UE::VibrationOutputName.ToString())
31 Иначе
33   Вызывает IAudioEndpointFactory::RegisterEndpointType(this)
34   Записывает в bIsImplemented значение true
```

<a id="sym-612458"></a>

## FGameInputHapticEndpointFactory::~FGameInputHapticEndpointFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 38 · function

```
FGameInputHapticEndpointFactory::~FGameInputHapticEndpointFactory()
```

Передаёт управление IAudioEndpointFactory::UnregisterEndpointType с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает IAudioEndpointFactory::UnregisterEndpointType(this)
```

<a id="sym-612459"></a>

## FGameInputHapticEndpointFactory::GetEndpointTypeName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 43 · function

```
FName FGameInputHapticEndpointFactory::GetEndpointTypeName()
```

AST · строки 43–49

```
48 Возвращает UE::VibrationOutputName
```

<a id="sym-612460"></a>

## FGameInputHapticEndpointFactory::CreateNewEndpointInstance

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 51 · function

```
TUniquePtr<IAudioEndpoint> FGameInputHapticEndpointFactory::CreateNewEndpointInstance(const FAudioPluginInitializationParams & InitInfo,const IAudioEndpointSettingsProxy & InitialSettings)
```

AST · строки 51–64

```
60 Вызывает check(InitInfo.AudioDevicePtr)
61 Объявляет — const Audio::FDeviceId AudioDeviceId = InitInfo.AudioDevicePtr->DeviceID;
62 Объявляет — TSharedRef<FGameInputHapticAudioDevice> Device = GetOrCreatePlaceholder(AudioDeviceId);
63 Возвращает MakeUnique<FGameInputHapticEndpoint>(Device)
```

<a id="sym-612461"></a>

## FGameInputHapticEndpointFactory::GetCustomSettingsClass

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 66 · function

```
UClass * FGameInputHapticEndpointFactory::GetCustomSettingsClass() const
```

Возвращает результат UGameInputHapticEndpointSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает UGameInputHapticEndpointSettings::StaticClass()
```

<a id="sym-612462"></a>

## FGameInputHapticEndpointFactory::GetDefaultSettings

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 71 · function

```
const UAudioEndpointSettingsBase * FGameInputHapticEndpointFactory::GetDefaultSettings() const
```

AST · строки 71–74

```
73 Возвращает GetDefault<UGameInputHapticEndpointSettings>()
```

<a id="sym-612463"></a>

## IsZeroDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 77 · function

```
bool IsZeroDeviceId(const APP_LOCAL_DEVICE_ID & InId)
```

AST · строки 77–81

```
79 Объявляет — static const APP_LOCAL_DEVICE_ID Zero = {};
80 Возвращает FMemory::Memcmp(&InId, &Zero, sizeof(APP_LOCAL_DEVICE_ID)) == 0
```

<a id="sym-612464"></a>

## FGameInputHapticEndpointFactory::GetOrCreatePlaceholder

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 83 · function

```
TSharedRef<FGameInputHapticAudioDevice> FGameInputHapticEndpointFactory::GetOrCreatePlaceholder(Audio::FDeviceId AudioDeviceId)
```

AST · строки 83–126

```
85 Объявляет — FString EndpointIdToInit;
86 Объявляет — TArray<GUID> LocationsToInit;
88 Объявляет — TSharedRef<FGameInputHapticAudioDevice> Device = [&]() -> TSharedRef<FGameInputHapticAudioDevice> { FScopeLock Lock(&DeviceMapCS); const FHapticDeviceKey PlaceholderKey = { AudioDeviceId, {} }; if (TSharedRef<FGameInputHapticAudioDevice>* Existing = DeviceMap.Find(PlaceholderKey)) { return *Existing; } TSharedRef<FGameInputHapticAudioDevice> NewDevice = MakeShared<FGameInputHapticAudioDevice>(); // If a controller is already connected (ActiveDeviceId is non-zero), key // directly with the real device ID instead of creating a placeholder. // This handles late-arriving audio devices (e.g. PIE starting after the // controller is already connected). if (!IsZeroDeviceId(ActiveDeviceId)) { const FHapticDeviceKey ActiveKey = { AudioDeviceId, ActiveDeviceId }; DeviceMap.Add(ActiveKey, NewDevice); EndpointIdToInit = ActiveAudioEndpointId; LocationsToInit = ActiveHapticLocations; } else { DeviceMap.Add(PlaceholderKey, NewDevice); } return NewDevice; }();
120 Если (!EndpointIdToInit.IsEmpty())
122   Вызывает Device->Initialize(EndpointIdToInit, LocationsToInit)
125 Возвращает Device
```

<a id="sym-612465"></a>

## FGameInputHapticEndpointFactory::GetOrCreatePlaceholder::__anon84527dcd0102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 89 · function

```
TSharedRef<FGameInputHapticAudioDevice> FGameInputHapticEndpointFactory::GetOrCreatePlaceholder::__anon84527dcd0102()
```

Лямбда AST · строки 89–117

```
88 Захват лямбды — [&]
90 Объявляет — FScopeLock Lock(&DeviceMapCS);
92 Объявляет — const FHapticDeviceKey PlaceholderKey = { AudioDeviceId, {} };
93 Если (TSharedRef<FGameInputHapticAudioDevice>* Existing = DeviceMap.Find(PlaceholderKey))
95   Возвращает *Existing
98 Объявляет — TSharedRef<FGameInputHapticAudioDevice> NewDevice = MakeShared<FGameInputHapticAudioDevice>();
104 Если (!IsZeroDeviceId(ActiveDeviceId))
106   Объявляет — const FHapticDeviceKey ActiveKey = { AudioDeviceId, ActiveDeviceId };
107   Вызывает DeviceMap.Add(ActiveKey, NewDevice)
108   Записывает в EndpointIdToInit значение ActiveAudioEndpointId
109   Записывает в LocationsToInit значение ActiveHapticLocations
111 Иначе
113   Вызывает DeviceMap.Add(PlaceholderKey, NewDevice)
116 Возвращает NewDevice
```

<a id="sym-612466"></a>

## FGameInputHapticEndpointFactory::IsDeviceInitialized

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 128 · function

```
bool FGameInputHapticEndpointFactory::IsDeviceInitialized(const APP_LOCAL_DEVICE_ID & InDeviceId) const
```

AST · строки 128–142

```
130 Объявляет — FScopeLock Lock(&DeviceMapCS);
132 Перебор — for (const TPair<FHapticDeviceKey, TSharedRef<FGameInputHapticAudioDevice>>& Pair : DeviceMap)
134   Если (FMemory::Memcmp(&Pair.Key.AppLocalDeviceId, &InDeviceId, sizeof(APP_LOCAL_DEVICE_ID)) == 0 && Pair.Value->IsInitialized())
137     Возвращает true
141 Возвращает false
```

<a id="sym-612467"></a>

## FGameInputHapticEndpointFactory::InitializeDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 144 · function

```
void FGameInputHapticEndpointFactory::InitializeDevice(const APP_LOCAL_DEVICE_ID & InDeviceId,const FString & AudioEndpointId,TArrayView<const GUID> HapticLocations)
```

AST · строки 144–189

```
150 Объявляет — TArray<TSharedRef<FGameInputHapticAudioDevice>> DevicesToInitialize;
152 Объявляет — FScopeLock Lock(&DeviceMapCS);
157 Записывает в ActiveDeviceId значение InDeviceId
158 Записывает в ActiveAudioEndpointId значение AudioEndpointId
159 Вызывает ActiveHapticLocations.Reset(HapticLocations.Num())
160 Вызывает ActiveHapticLocations.Append(HapticLocations.GetData(), HapticLocations.Num())
162 Объявляет — TArray<FHapticDeviceKey> PlaceholderKeys;
163 Перебор — for (TPair<FHapticDeviceKey, TSharedRef<FGameInputHapticAudioDevice>>& Pair : DeviceMap)
165   Если (IsZeroDeviceId(Pair.Key.AppLocalDeviceId))
167     Вызывает PlaceholderKeys.Add(Pair.Key)
171 Перебор — for (const FHapticDeviceKey& OldKey : PlaceholderKeys)
173   Объявляет — TSharedRef<FGameInputHapticAudioDevice> Device = DeviceMap.FindAndRemoveChecked(OldKey);
174   Объявляет — const FHapticDeviceKey NewKey = { OldKey.AudioDeviceId, InDeviceId };
175   Вызывает DeviceMap.Add(NewKey, Device)
176   Вызывает DevicesToInitialize.Add(Device)
181 Перебор — for (TSharedRef<FGameInputHapticAudioDevice>& Device : DevicesToInitialize)
183   Вызывает Device->Initialize(AudioEndpointId, HapticLocations)
186 Вызывает UE_LOG(LogGameInput, Log, TEXT("FGameInputHapticEndpointFactory::InitializeDevice — endpoint='%s', locations=%d, devicesInitialized=%d"), *AudioEndpointId, HapticLocations.Num(), DevicesToInitialize.Num())
```

<a id="sym-612468"></a>

## FGameInputHapticEndpointFactory::RemoveDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.cpp, строка 191 · function

```
void FGameInputHapticEndpointFactory::RemoveDevice(const APP_LOCAL_DEVICE_ID & InDeviceId)
```

AST · строки 191–231

```
197 Объявляет — TArray<TSharedRef<FGameInputHapticAudioDevice>> DevicesToTeardown;
200 Объявляет — FScopeLock Lock(&DeviceMapCS);
204 Записывает в ActiveDeviceId значение {}
205 Вызывает ActiveAudioEndpointId.Empty()
206 Вызывает ActiveHapticLocations.Reset()
208 Объявляет — TArray<FHapticDeviceKey> KeysToRekey;
209 Перебор — for (TPair<FHapticDeviceKey, TSharedRef<FGameInputHapticAudioDevice>>& Pair : DeviceMap)
211   Если (FMemory::Memcmp(&Pair.Key.AppLocalDeviceId, &InDeviceId, sizeof(APP_LOCAL_DEVICE_ID)) == 0)
213     Вызывает KeysToRekey.Add(Pair.Key)
217 Перебор — for (const FHapticDeviceKey& OldKey : KeysToRekey)
219   Объявляет — TSharedRef<FGameInputHapticAudioDevice> Device = DeviceMap.FindAndRemoveChecked(OldKey);
220   Объявляет — const FHapticDeviceKey PlaceholderKey = { OldKey.AudioDeviceId, {} };
221   Вызывает DeviceMap.Add(PlaceholderKey, Device)
222   Вызывает DevicesToTeardown.Add(Device)
227 Перебор — for (TSharedRef<FGameInputHapticAudioDevice>& Device : DevicesToTeardown)
229   Вызывает Device->Teardown()
```

<a id="sym-612469"></a>

## FHapticDeviceKey::operator ==

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 33 · function

```
bool FHapticDeviceKey::operator ==(const FHapticDeviceKey & Other) const
```

AST · строки 33–37

```
35 Возвращает AudioDeviceId == Other.AudioDeviceId && FMemory::Memcmp(&AppLocalDeviceId, &Other.AppLocalDeviceId, sizeof(APP_LOCAL_DEVICE_ID)) == 0
```

<a id="sym-612470"></a>

## GetTypeHash

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 40 · function

```
uint32 GetTypeHash(const FHapticDeviceKey & Key)
```

AST · строки 40–43

```
42 Возвращает HashCombine(Key.AudioDeviceId, FCrc::MemCrc32(&Key.AppLocalDeviceId, sizeof(APP_LOCAL_DEVICE_ID)))
```

<a id="sym-612471"></a>

## FGameInputHapticEndpointFactory::FGameInputHapticEndpointFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 65 · prototype

```
FGameInputHapticEndpointFactory::FGameInputHapticEndpointFactory()
```

[Разбор связанной реализации](symbols-0613.md#sym-612457)

<a id="sym-612472"></a>

## FGameInputHapticEndpointFactory::GetEndpointTypeName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 69 · prototype

```
FName FGameInputHapticEndpointFactory::GetEndpointTypeName()
```

[Разбор связанной реализации](symbols-0613.md#sym-612459)

Комментарий исходника

```
~ Begin IAudioEndpointFactory interface
```

<a id="sym-612473"></a>

## FGameInputHapticEndpointFactory::CreateNewEndpointInstance

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 70 · prototype

```
TUniquePtr<IAudioEndpoint> FGameInputHapticEndpointFactory::CreateNewEndpointInstance(const FAudioPluginInitializationParams & InitInfo,const IAudioEndpointSettingsProxy & InitialSettings)
```

[Разбор связанной реализации](symbols-0613.md#sym-612460)

<a id="sym-612474"></a>

## FGameInputHapticEndpointFactory::GetCustomSettingsClass

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 73 · prototype

```
UClass * FGameInputHapticEndpointFactory::GetCustomSettingsClass() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612461)

<a id="sym-612475"></a>

## FGameInputHapticEndpointFactory::GetDefaultSettings

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 74 · prototype

```
const UAudioEndpointSettingsBase * FGameInputHapticEndpointFactory::GetDefaultSettings() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612462)

<a id="sym-612476"></a>

## FGameInputHapticEndpointFactory::GetOrCreatePlaceholder

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 81 · prototype

```
TSharedRef<FGameInputHapticAudioDevice> FGameInputHapticEndpointFactory::GetOrCreatePlaceholder(Audio::FDeviceId AudioDeviceId)
```

[Разбор связанной реализации](symbols-0613.md#sym-612464)

Комментарий исходника

```
Finds or creates a placeholder FGameInputHapticAudioDevice for the given UE audio device.
Called from CreateNewEndpointInstance on the audio thread.
```

<a id="sym-612477"></a>

## FGameInputHapticEndpointFactory::IsDeviceInitialized

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 84 · prototype

```
bool FGameInputHapticEndpointFactory::IsDeviceInitialized(const APP_LOCAL_DEVICE_ID & InDeviceId) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612466)

Комментарий исходника

```
Returns true if the given device already has initialized haptic audio endpoints.
```

<a id="sym-612478"></a>

## FGameInputHapticEndpointFactory::InitializeDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 94 · prototype

```
void FGameInputHapticEndpointFactory::InitializeDevice(const APP_LOCAL_DEVICE_ID & InDeviceId,const FString & AudioEndpointId,TArrayView<const GUID> HapticLocations)
```

[Разбор связанной реализации](symbols-0613.md#sym-612467)

Комментарий исходника

```
Called from the game thread (HandleHapticsReady_Impl) when a haptic controller connects.
Re-keys all placeholder entries to the real APP_LOCAL_DEVICE_ID and calls Initialize()
on each FGameInputHapticAudioDevice.

@param HapticLocations  The GameInputHapticLocation GUID array from GameInputHapticInfo,
                        sized to locationCount. Used to build the WASAPI channel mask.
```

<a id="sym-612479"></a>

## FGameInputHapticEndpointFactory::RemoveDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputHapticEndpointFactory.h, строка 100 · prototype

```
void FGameInputHapticEndpointFactory::RemoveDevice(const APP_LOCAL_DEVICE_ID & InDeviceId)
```

[Разбор связанной реализации](symbols-0613.md#sym-612468)

Комментарий исходника

```
Called from the game thread on disconnect. Tears down and removes all entries
for the given device (across all UE audio devices).
```

<a id="sym-612480"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputLogging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogGameInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-612481"></a>

## UE::GameInput::GetInstalledGameInputVersionInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 26 · function

```
VersionInfo UE::GameInput::GetInstalledGameInputVersionInfo()
```

AST · строки 26–57

```
28 Объявляет — const FString SystemRoot = FWindowsPlatformMisc::GetEnvironmentVariable(TEXT("SystemRoot"));
29 Объявляет — const FString System32Path = FPaths::Combine(SystemRoot, TEXT("system32"));
31 Объявляет — auto GetDLLVersionInfo = [](const TCHAR* ExecDirectory, const TCHAR* Name) -> VersionInfo { const FString FilePath = FPaths::Combine(ExecDirectory, Name); if (!FilePath.IsEmpty()) { const uint64 FileVersion = FWindowsPlatformMisc::GetFileVersion(FilePath); return VersionInfo{ FileVersion }; } return false; };
43 Объявляет — const VersionInfo System32Version = GetDLLVersionInfo(*System32Path, TEXT("GameInputRedist.dll"));
44 Если (IsVersionValid(System32Version, MinGameInputRedistVersion))
46   Возвращает System32Version
50 Объявляет — const VersionInfo LocalVersion = GetDLLVersionInfo(nullptr, TEXT("GameInputRedist.dll"));
51 Если (IsVersionValid(LocalVersion, MinGameInputRedistVersion))
53   Возвращает LocalVersion
56 Возвращает VersionInfo()
```

<a id="sym-612482"></a>

## UE::GameInput::GetInstalledGameInputVersionInfo::__anon2485302c0102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 32 · function

```
VersionInfo UE::GameInput::GetInstalledGameInputVersionInfo::__anon2485302c0102(const TCHAR* ExecDirectory, const TCHAR* Name)
```

Лямбда AST · строки 32–40

```
31 Захват лямбды — []
33 Объявляет — const FString FilePath = FPaths::Combine(ExecDirectory, Name);
34 Если (!FilePath.IsEmpty())
36   Объявляет — const uint64 FileVersion = FWindowsPlatformMisc::GetFileVersion(FilePath);
37   Возвращает VersionInfo{ FileVersion }
39 Возвращает false
```

<a id="sym-612483"></a>

## UE::GameInput::GetInstalledGameInputVersionInfoString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 62 · function

```
FString UE::GameInput::GetInstalledGameInputVersionInfoString()
```

AST · строки 62–73

```
64 Ветка препроцессора — #if PLATFORM_WINDOWS
65   Объявляет — const VersionInfo InstalledVersion = UE::GameInput::GetInstalledGameInputVersionInfo();
67   Возвращает FString::Printf( TEXT("%lu.%lu.%lu.%lu"), InstalledVersion.Major, InstalledVersion.Minor, InstalledVersion.Bld, InstalledVersion.Rbld)
70   Ветка препроцессора — #else
71     Возвращает InvalidVersionString
```

<a id="sym-612484"></a>

## UE::GameInput::GetMinVersionOfGameInputRedistString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 75 · function

```
FString UE::GameInput::GetMinVersionOfGameInputRedistString()
```

AST · строки 75–84

```
77 Ветка препроцессора — #if PLATFORM_WINDOWS
78   Возвращает FString::Printf( TEXT("%lu.%lu.%lu.%lu"), MinGameInputRedistVersion.Major, MinGameInputRedistVersion.Minor, MinGameInputRedistVersion.Bld, MinGameInputRedistVersion.Rbld)
81   Ветка препроцессора — #else
82     Возвращает InvalidVersionString
```

<a id="sym-612485"></a>

## UE::GameInput::HasValidVersionOfGameInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 86 · function

```
bool UE::GameInput::HasValidVersionOfGameInput()
```

AST · строки 86–121

```
88 Ветка препроцессора — #if PLATFORM_WINDOWS
89   Объявляет — auto IsDllVersionValid = [](const TCHAR* ExecDirectory, const TCHAR* Name, const VersionInfo& MinRedistVersionToCheck) -> bool { const FString FilePath = FPaths::Combine(ExecDirectory, Name); if (!FilePath.IsEmpty()) { const uint64 FileVersion = FWindowsPlatformMisc::GetFileVersion(FilePath); if (FileVersion != 0) { const VersionInfo CurrentVersionInfo { FileVersion }; return IsVersionValid(CurrentVersionInfo, MinRedistVersionToCheck); } } return false; };
105   Объявляет — bool bHasValidRedistInputDLL = false;
107   Объявляет — const FString SystemRoot = FWindowsPlatformMisc::GetEnvironmentVariable(TEXT("SystemRoot"));
108   Объявляет — const FString System32Path = FPaths::Combine(SystemRoot, TEXT("system32"));
111   Если (IsDllVersionValid(*System32Path, TEXT("GameInputRedist.dll"), MinGameInputRedistVersion) || IsDllVersionValid(nullptr, TEXT("GameInputRedist.dll"), MinGameInputRedistVersion))
114     Записывает в bHasValidRedistInputDLL значение true
117   Возвращает bHasValidRedistInputDLL
118   Ветка препроцессора — #else
119     Возвращает true
```

<a id="sym-612486"></a>

## UE::GameInput::HasValidVersionOfGameInput::__anon2485302c0202

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 90 · function

```
bool UE::GameInput::HasValidVersionOfGameInput::__anon2485302c0202(const TCHAR* ExecDirectory, const TCHAR* Name, const VersionInfo& MinRedistVersionToCheck)
```

Лямбда AST · строки 90–102

```
89 Захват лямбды — []
91 Объявляет — const FString FilePath = FPaths::Combine(ExecDirectory, Name);
92 Если (!FilePath.IsEmpty())
94   Объявляет — const uint64 FileVersion = FWindowsPlatformMisc::GetFileVersion(FilePath);
95   Если (FileVersion != 0)
97     Объявляет — const VersionInfo CurrentVersionInfo { FileVersion };
98     Возвращает IsVersionValid(CurrentVersionInfo, MinRedistVersionToCheck)
101 Возвращает false
```

<a id="sym-612487"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 123 · function

```
FString UE::GameInput::LexToString(IGameInputDevice * Device)
```

AST · строки 123–163

```
125 Объявляет — FString Result = TEXT("<invalid device>");
127 Если (Device)
129   Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device);
130   Объявляет — const bool bIsVirtualDevice = Info->deviceFamily == GameInputFamilyVirtual;
132   Ветка препроцессора — #if GAMEINPUT_API_VERSION <= 0
133     Объявляет — const FString DeviceDisplayName = Info->displayName ? FString::Printf(TEXT("%.*hs"), Info->displayName->sizeInBytes, Info->displayName->data) : TEXT("Unknown");
137     Ветка препроцессора — #else
138       Объявляет — const FString DeviceDisplayName = Info->displayName ? FString::Printf(TEXT("%s"), ANSI_TO_TCHAR(Info->displayName)) : TEXT("Unknown");
145   Объявляет — const UGameInputDeveloperSettings* Settings = GetDefault<UGameInputDeveloperSettings>();
147   Объявляет — const FGameInputDeviceConfiguration* CustomDeviceConfig = Settings->FindDeviceConfiguration(Info);
148   Объявляет — const FString CustomHardwareId = CustomDeviceConfig ? FString::Printf(TEXT("(%s)"), *CustomDeviceConfig->OverriddenHardwareDeviceId) : TEXT("");
153   Записывает в Result значение FString::Printf(TEXT("%p   DeviceName: %s %s %s ProdId: %04x (%u) VendId: %04x (%u)"), Device, *DeviceDisplayName, bIsVirtualDevice ? TEXT("(virtual)") : TEXT(""), *CustomHardwareId, Info->productId, (uint32)Info->productId, Info->vendorId, (uint32)Info->vendorId)
162 Возвращает Result
```

<a id="sym-612488"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 165 · function

```
FString UE::GameInput::LexToString(GameInputDeviceStatus DeviceStatus)
```

AST · строки 165–198

```
167 Если (DeviceStatus == GameInputDeviceNoStatus)
169   Возвращает TEXT("NoStatus")
171 Иначе
171   Если (DeviceStatus == GameInputDeviceAnyStatus)
173     Возвращает TEXT("Any")
176 Объявляет — FString Result = TEXT("");
177 Операция — #define DEVICE_STATUS(StatusFlag,DisplayName) if( DeviceStatus & StatusFlag ) Result += (FString(DisplayName) + TEXT("|"));
178 Вызывает DEVICE_STATUS(GameInputDeviceConnected, TEXT("Connected"))
180 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
181   Вызывает DEVICE_STATUS(GameInputDeviceHapticInfoReady, TEXT("HapticInfoReady"))
184 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_DEVICE_STATUS
185   Вызывает DEVICE_STATUS(GameInputDeviceInputEnabled, TEXT("InputEnabled"))
186   Вызывает DEVICE_STATUS(GameInputDeviceOutputEnabled, TEXT("OutputEnabled"))
187   Вызывает DEVICE_STATUS(GameInputDeviceRawIoEnabled, TEXT("RawIoEnabled"))
188   Вызывает DEVICE_STATUS(GameInputDeviceAudioCapture, TEXT("AudioCapture"))
189   Вызывает DEVICE_STATUS(GameInputDeviceAudioRender, TEXT("AudioRender"))
190   Вызывает DEVICE_STATUS(GameInputDeviceSynchronized, TEXT("Synchronized"))
191   Вызывает DEVICE_STATUS(GameInputDeviceWireless, TEXT("Wireless"))
192   Вызывает DEVICE_STATUS(GameInputDeviceUserIdle, TEXT("UserIdle"))
194 Операция — #undef DEVICE_STATUS
196 Вызывает Result.RemoveFromEnd(TEXT("|"))
197 Возвращает Result
```

<a id="sym-612489"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 200 · function

```
FString UE::GameInput::LexToString(GameInputKind InputKind)
```

AST · строки 200–236

```
202 Если (InputKind == GameInputKindUnknown)
204   Возвращает TEXT("Unknown")
207 Объявляет — FString Result = TEXT("");
208 Операция — #define INPUT_KIND_STRING(StatusFlag, DisplayName) if( InputKind & StatusFlag ) Result += (FString(DisplayName) + TEXT("|"));
209 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_RAW
210   Вызывает INPUT_KIND_STRING(GameInputKindRawDeviceReport, TEXT("RawDeviceReport"))
212 Вызывает INPUT_KIND_STRING(GameInputKindControllerAxis, TEXT("ControllerAxis"))
213 Вызывает INPUT_KIND_STRING(GameInputKindControllerButton, TEXT("ControllerButton"))
214 Вызывает INPUT_KIND_STRING(GameInputKindControllerSwitch, TEXT("ControllerSwitch"))
215 Вызывает INPUT_KIND_STRING(GameInputKindController, TEXT("Controller"))
216 Вызывает INPUT_KIND_STRING(GameInputKindKeyboard, TEXT("Keyboard"))
217 Вызывает INPUT_KIND_STRING(GameInputKindMouse, TEXT("Mouse"))
218 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_SENSORS
219   Вызывает INPUT_KIND_STRING(GameInputKindSensors, TEXT("Sensors"))
221 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_TOUCH
222   Вызывает INPUT_KIND_STRING(GameInputKindTouch, TEXT("Touch"))
223   Вызывает INPUT_KIND_STRING(GameInputKindMotion, TEXT("Motion"))
225 Вызывает INPUT_KIND_STRING(GameInputKindArcadeStick, TEXT("ArcadeStick"))
226 Вызывает INPUT_KIND_STRING(GameInputKindFlightStick, TEXT("FlightStick"))
227 Вызывает INPUT_KIND_STRING(GameInputKindGamepad, TEXT("Gamepad"))
228 Вызывает INPUT_KIND_STRING(GameInputKindRacingWheel, TEXT("RacingWheel"))
229 Ветка препроцессора — #if GAMEINPUT_API_VERSION < 3
230   Вызывает INPUT_KIND_STRING(GameInputKindUiNavigation, TEXT("UiNavigation"))
232 Операция — #undef INPUT_KIND_STRING
234 Вызывает Result.RemoveFromEnd(TEXT("|"))
235 Возвращает Result
```

<a id="sym-612490"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 238 · function

```
FString UE::GameInput::LexToString(GameInputSwitchPosition SwitchPos)
```

AST · строки 238–254

```
240 Выбор ветви — switch(SwitchPos)
242   Ветка GameInputSwitchCenter
242     Возвращает TEXT("SwitchCenter")
243   Ветка GameInputSwitchUp
243     Возвращает TEXT("SwitchUp")
244   Ветка GameInputSwitchUpRight
244     Возвращает TEXT("SwitchUpRight")
245   Ветка GameInputSwitchRight
245     Возвращает TEXT("SwitchRight")
246   Ветка GameInputSwitchDownRight
246     Возвращает TEXT("SwitchDownRight")
247   Ветка GameInputSwitchDown
247     Возвращает TEXT("SwitchDown")
248   Ветка GameInputSwitchDownLeft
248     Возвращает TEXT("SwitchDownLeft")
249   Ветка GameInputSwitchLeft
249     Возвращает TEXT("SwitchLeft")
250   Ветка GameInputSwitchUpLeft
250     Возвращает TEXT("SwitchUpLeft")
253 Возвращает TEXT("Unknown Switch Position")
```

<a id="sym-612491"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 256 · function

```
FString UE::GameInput::LexToString(const APP_LOCAL_DEVICE_ID & DeviceId)
```

Возвращает результат BytesToHex с аргументами DeviceId.value, APP_LOCAL_DEVICE_ID_SIZE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает BytesToHex(DeviceId.value, APP_LOCAL_DEVICE_ID_SIZE)
```

<a id="sym-612492"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 262 · function

```
FString UE::GameInput::LexToString(GameInputSensorsKind InputKind)
```

AST · строки 262–279

```
264 Если (InputKind == GameInputSensorsNone)
266   Возвращает TEXT("None")
269 Объявляет — FString Result = TEXT("");
270 Операция — #define INPUT_KIND_STRING(StatusFlag, DisplayName) if( InputKind & StatusFlag ) Result += (FString(DisplayName) + TEXT("|"));
271 Вызывает INPUT_KIND_STRING(GameInputSensorsAccelerometer, TEXT("Accelerometer"))
272 Вызывает INPUT_KIND_STRING(GameInputSensorsGyrometer, TEXT("Gyrometer"))
273 Вызывает INPUT_KIND_STRING(GameInputSensorsCompass, TEXT("Compass"))
274 Вызывает INPUT_KIND_STRING(GameInputSensorsOrientation, TEXT("Orientation"))
275 Операция — #undef INPUT_KIND_STRING
277 Вызывает Result.RemoveFromEnd(TEXT("|"))
278 Возвращает Result
```

<a id="sym-612493"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 281 · function

```
FString UE::GameInput::LexToString(GameInputSensorAccuracy InputKind)
```

AST · строки 281–297

```
283 Если (InputKind == GameInputSensorAccuracyUnknown)
285   Возвращает TEXT("Unknown")
288 Объявляет — FString Result = TEXT("");
289 Операция — #define INPUT_KIND_STRING(StatusFlag, DisplayName) if( InputKind & StatusFlag ) Result += (FString(DisplayName) + TEXT("|"));
290 Вызывает INPUT_KIND_STRING(GameInputSensorAccuracyUnreliable, TEXT("Unreliable"))
291 Вызывает INPUT_KIND_STRING(GameInputSensorAccuracyApproximate, TEXT("Approximate"))
292 Вызывает INPUT_KIND_STRING(GameInputSensorAccuracyHigh, TEXT("High"))
293 Операция — #undef INPUT_KIND_STRING
295 Вызывает Result.RemoveFromEnd(TEXT("|"))
296 Возвращает Result
```

<a id="sym-612494"></a>

## UE::GameInput::DeviceStateToConnectionState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 300 · function

```
EInputDeviceConnectionState UE::GameInput::DeviceStateToConnectionState(GameInputDeviceStatus InCurrentStatus,GameInputDeviceStatus InPreviousStatus)
```

AST · строки 300–320

```
302 Записывает в InCurrentStatus значение InCurrentStatus & GameInputDeviceConnected
303 Записывает в InPreviousStatus значение InPreviousStatus & GameInputDeviceConnected
307 Если ((InCurrentStatus > InPreviousStatus) || (InCurrentStatus && InPreviousStatus))
309   Возвращает EInputDeviceConnectionState::Connected
311 Иначе
311   Если (InPreviousStatus > InCurrentStatus)
313     Возвращает EInputDeviceConnectionState::Disconnected
315   Иначе
318     Возвращает EInputDeviceConnectionState::Invalid
```

<a id="sym-612495"></a>

## UE::GameInput::GetMouseButtonName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 322 · function

```
const TCHAR * UE::GameInput::GetMouseButtonName(EMouseButtons::Type MouseButton)
```

AST · строки 322–333

```
324 Выбор ветви — switch (MouseButton)
326   Ветка EMouseButtons::Left
326     Возвращает TEXT("Left")
327   Ветка EMouseButtons::Right
327     Возвращает TEXT("Right")
328   Ветка EMouseButtons::Middle
328     Возвращает TEXT("Middle")
329   Ветка EMouseButtons::Thumb01
329     Возвращает TEXT("Thumb01")
330   Ветка EMouseButtons::Thumb02
330     Возвращает TEXT("Thumb02")
332 Возвращает TEXT("Invalid")
```

<a id="sym-612496"></a>

## UE::GameInput::GameInputButtonToUnrealName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 335 · function

```
bool UE::GameInput::GameInputButtonToUnrealName(const TMap<uint32,FGamepadKeyNames::Type> & UEButtonMap,uint32 ButtonMask,OUT FGamepadKeyNames::Type & OutKeyName)
```

AST · строки 335–344

```
337 Если (const FGamepadKeyNames::Type* Name = UEButtonMap.Find(ButtonMask))
339   Записывает в OutKeyName значение *Name
340   Возвращает true
343 Возвращает false
```

<a id="sym-612497"></a>

## UE::GameInput::GetSwitchButtonMap

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 346 · function

```
const TMap<GameInputSwitchPosition,TArray<FGamepadKeyNames::Type>> & UE::GameInput::GetSwitchButtonMap()
```

Границы Ctags · строки 346–361

```
348 Объявляет — static const TMap<GameInputSwitchPosition, TArray<FGamepadKeyNames::Type>> SwitchButtonMap { { GameInputSwitchCenter, { } }, { GameInputSwitchUp, { FGamepadKeyNames::DPadUp } }, { GameInputSwitchUpRight, { FGamepadKeyNames::DPadUp, FGamepadKeyNames::DPadRight } }, { GameInputSwitchRight, { FGamepadKeyNames::DPadRight } }, { GameInputSwitchDownRight, { FGamepadKeyNames::DPadDown, FGamepadKeyNames::DPadRight } }, { GameInputSwitchDown, { FGamepadKeyNames::DPadDown } }, { GameInputSwitchDownLeft, { FGamepadKeyNames::DPadDown, FGamepadKeyNames::DPadLeft } }, { GameInputSwitchLeft, { FGamepadKeyNames::DPadLeft } }, { GameInputSwitchUpLeft, { FGamepadKeyNames::DPadUp, FGamepadKeyNames::DPadLeft } }, };
360 Возвращает SwitchButtonMap
```

<a id="sym-612498"></a>

## UE::GameInput::SwitchPositionToUnrealName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 363 · function

```
const TArray<FGamepadKeyNames::Type> * UE::GameInput::SwitchPositionToUnrealName(const GameInputSwitchPosition ButtonMask)
```

AST · строки 363–366

```
365 Возвращает GetSwitchButtonMap().Find(ButtonMask)
```

<a id="sym-612499"></a>

## UE::GameInput::GetDeviceInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 368 · function

```
const GameInputDeviceInfo * UE::GameInput::GetDeviceInfo(IGameInputDevice * Device)
```

AST · строки 368–384

```
370 Если (!Device)
372   Возвращает nullptr
375 Объявляет — const GameInputDeviceInfo* Info = nullptr;
377 Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 1
378   Вызывает Device->GetDeviceInfo(&Info)
379   Ветка препроцессора — #else
380     Записывает в Info значение Device->GetDeviceInfo()
383 Возвращает Info
```

<a id="sym-612500"></a>

## UE::GameInput::GetDeviceAppLocalDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 386 · function

```
APP_LOCAL_DEVICE_ID UE::GameInput::GetDeviceAppLocalDeviceId(IGameInputDevice * Device)
```

AST · строки 386–396

```
388 Объявляет — const GameInputDeviceInfo* DeviceInfo = GetDeviceInfo(Device);
390 Если (!DeviceInfo)
392   Возвращает APP_LOCAL_DEVICE_ID{}
395 Возвращает DeviceInfo->deviceId
```

<a id="sym-612501"></a>

## UE::GameInput::GetDeviceScopeClassName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 398 · function

```
FName UE::GameInput::GetDeviceScopeClassName()
```

AST · строки 398–402

```
400 Объявляет — static const FName ScopeClassName(TEXT("GameInput"));
401 Возвращает ScopeClassName
```

<a id="sym-612502"></a>

## UE::GameInput::GetHardwareDeviceIdentifierName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 404 · function

```
FStringView UE::GameInput::GetHardwareDeviceIdentifierName(IGameInputDevice * Device)
```

AST · строки 404–450

```
406 Объявляет — static const TCHAR* ID_Virtual = TEXT("Virtual");
407 Объявляет — static const TCHAR* ID_Aggregate = TEXT("Aggregate");
408 Объявляет — static const TCHAR* ID_XboxOne = TEXT("XboxOne");
409 Объявляет — static const TCHAR* ID_Xbox360 = TEXT("Xbox360");
410 Объявляет — static const TCHAR* ID_Hid = TEXT("Hid");
411 Объявляет — static const TCHAR* ID_I8042 = TEXT("I8042");
413 Если (Device)
415   Если (const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device))
418     Если (const UGameInputDeveloperSettings* Settings = GetDefault<UGameInputDeveloperSettings>())
420       Если (const FGameInputDeviceConfiguration* Config = Settings->FindDeviceConfiguration(Info))
422         Если (Config->bOverrideHardwareDeviceIdString)
424           Возвращает *Config->OverriddenHardwareDeviceId
429     Выбор ветви — switch (Info->deviceFamily)
431       Ветка GameInputFamilyVirtual
432         Возвращает ID_Virtual
433       Ветка GameInputFamilyAggregate
434         Возвращает ID_Aggregate
435       Ветка GameInputFamilyXbox360
436         Возвращает ID_Xbox360
437       Ветка GameInputFamilyHid
438         Возвращает ID_Hid
439       Ветка GameInputFamilyI8042
440         Возвращает ID_I8042
441       Ветка GameInputFamilyXboxOne
442       Ветка default
443         Возвращает ID_XboxOne
449 Возвращает ID_XboxOne
```

<a id="sym-612503"></a>

## UE::GameInput::GetHapticEndpointFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Private/GameInputUtils.cpp, строка 453 · function

```
FGameInputHapticEndpointFactory * UE::GameInput::GetHapticEndpointFactory()
```

AST · строки 453–456

```
455 Возвращает FGameInputBaseModule::Get().GetHapticFactory()
```

<a id="sym-612504"></a>

## UE::GameInput::ShouldSkipFromRenderDoc

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 38 · function

```
bool UE::GameInput::ShouldSkipFromRenderDoc()
```

AST · строки 38–61

```
40 Если (!UE::GameInput::CVarGameInputSkipInitIfRenderDocAttached.GetValueOnAnyThread())
42   Возвращает false
46 Если (FParse::Param(FCommandLine::Get(), TEXT("attachrenderdoc")))
48   Возвращает true
52 Если (const IConsoleVariable* AutoAttachCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("renderdoc.AutoAttach")))
54   Если (AutoAttachCVar->GetInt() != 0)
56     Возвращает true
60 Возвращает false
```

<a id="sym-612505"></a>

## IGameInputDeviceInterface::IGameInputDeviceInterface

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 66 · function

```
IGameInputDeviceInterface::IGameInputDeviceInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,IGameInput * InGameInput)
```

AST · строки 66–77

```
68 Инициализирует — : MessageHandler(InMessageHandler) , GameInput(InGameInput) , ConnectionChangeCallbackToken{} , CurrentlyConnectedDeviceTypes(GameInputKindUnknown) , bWasinitialized(false) , bIsAppCurrentlyConstrained(false) , bWasAppConstrainedLastTick(false)
76 Пустое тело функции.
```

<a id="sym-612506"></a>

## IGameInputDeviceInterface::~IGameInputDeviceInterface

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 79 · function

```
IGameInputDeviceInterface::~IGameInputDeviceInterface()
```

AST · строки 79–105

```
81 Ветка препроцессора — #if GAME_INPUT_SUPPORT
82   Если (ConnectionChangeCallbackToken)
84     Если (GameInput)
86       Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 1
87         Вызывает GameInput->UnregisterCallback(ConnectionChangeCallbackToken)
88         Ветка препроцессора — #else
89           Вызывает GameInput->UnregisterCallback(ConnectionChangeCallbackToken, UINT64_MAX)
92       Вызывает GameInput.Reset()
95     Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 1
96       Записывает в ConnectionChangeCallbackToken значение {}
97       Ветка препроцессора — #else
98         Записывает в ConnectionChangeCallbackToken значение GAMEINPUT_INVALID_CALLBACK_TOKEN_VALUE
102   Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
103   Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
```

<a id="sym-612507"></a>

## IGameInputDeviceInterface::Initialize

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 107 · function

```
void IGameInputDeviceInterface::Initialize()
```

AST · строки 107–113

```
109 Ветка препроцессора — #if GAME_INPUT_SUPPORT
110   Вызывает BindDeviceStatusCallbacks()
111   Записывает в bWasinitialized значение true
```

<a id="sym-612508"></a>

## IGameInputDeviceInterface::Tick

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 115 · function

```
void IGameInputDeviceInterface::Tick(float DeltaTime)
```

AST · строки 115–137

```
117 Ветка препроцессора — #if GAME_INPUT_SUPPORT
119   Объявляет — FScopeLock Lock(&DeviceInfoCS);
124   Если (!GameInput)
126     Завершает вызов без значения
130   Если (!bIsAppCurrentlyConstrained)
133     Вызывает ProcessDeferredDeviceConnectionChanges()
```

<a id="sym-612509"></a>

## IGameInputDeviceInterface::SendControllerEvents

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 139 · function

```
void IGameInputDeviceInterface::SendControllerEvents()
```

AST · строки 139–215

```
141 Ветка препроцессора — #if GAME_INPUT_SUPPORT
147   Если (!bWasinitialized)
149     Завершает вызов без значения
152   Если (!GameInput)
154     Завершает вызов без значения
157   Объявляет — FScopeLock Lock(&DeviceInfoCS);
161   Если (bIsAppCurrentlyConstrained && !bWasAppConstrainedLastTick)
163     Вызывает DetermineStateAfterFirstUnconstrainedUpdate()
167   Если (!bIsAppCurrentlyConstrained)
172     Объявляет — TMap<FPlatformUserId, GameInputKind> PlatformUsersWhoHaveHadInputThisFrame;
175     Объявляет — const GameInputKind AllowedInputKindsThisFrame = GetCurrentGameInputKindSupport();
177     Перебор — for (const TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
179       Объявляет — const FPlatformUserId UserId = KnownDevice->GetPlatformUserId();
182       Объявляет — GameInputKind& AlreadyProcessedInputKinds = PlatformUsersWhoHaveHadInputThisFrame.FindOrAdd(UserId, /* default init value */ GameInputKindUnknown);
185       Объявляет — const GameInputKind InputKindsWithEvents = KnownDevice->ProcessInput(GameInput, AllowedInputKindsThisFrame, AlreadyProcessedInputKinds);
188       Обновляет AlreadyProcessedInputKinds операцией |= с InputKindsWithEvents
192       Если (InputKindsWithEvents != GameInputKindUnknown)
195         Если (const TSharedPtr<FGameInputDeviceContainer>* MostRecentKnownDevice = PlatformUserIdToMostRecentDeviceContainer.Find(UserId))
199           Если (KnownDevice->GetLastReadingTimestamp() > (*MostRecentKnownDevice)->GetLastReadingTimestamp())
201             Записывает в PlatformUserIdToMostRecentDeviceContainer[UserId] значение KnownDevice
204         Иначе
206           Вызывает PlatformUserIdToMostRecentDeviceContainer.Add(UserId, KnownDevice)
212   Записывает в bWasAppConstrainedLastTick значение bIsAppCurrentlyConstrained
```

<a id="sym-612510"></a>

## IGameInputDeviceInterface::SetMessageHandler

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 217 · function

```
void IGameInputDeviceInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 217–227

```
219 Ветка препроцессора — #if GAME_INPUT_SUPPORT
220   Записывает в MessageHandler значение InMessageHandler
222   Перебор — for (const TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
224     Вызывает KnownDevice->SetMessageHandler(InMessageHandler)
```

<a id="sym-612511"></a>

## IGameInputDeviceInterface::Exec

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 229 · function

```
bool IGameInputDeviceInterface::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–233

```
232 Возвращает false
```

<a id="sym-612512"></a>

## IGameInputDeviceInterface::SetChannelValue

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 235 · function

```
void IGameInputDeviceInterface::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 235–279

```
237 Ветка препроцессора — #if GAME_INPUT_SUPPORT
238   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
239   Объявляет — FPlatformUserId UserId = PLATFORMUSERID_NONE;
240   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
241   Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
243   Если (!UserId.IsValid())
245     Завершает вызов без значения
248   Объявляет — GameInputRumbleParams RumbleParams = {};
250   Выбор ветви — switch (ChannelType)
252     Ветка FForceFeedbackChannelType::LEFT_LARGE
253       Записывает в RumbleParams.lowFrequency значение FMath::Clamp(Value, 0.0f, 1.0f)
254       Выходит из ближайшего цикла или switch — break;
255     Ветка FForceFeedbackChannelType::LEFT_SMALL
256       Записывает в RumbleParams.leftTrigger значение FMath::Clamp(Value, 0.0f, 1.0f)
257       Выходит из ближайшего цикла или switch — break;
258     Ветка FForceFeedbackChannelType::RIGHT_LARGE
259       Записывает в RumbleParams.highFrequency значение FMath::Clamp(Value, 0.0f, 1.0f)
260       Выходит из ближайшего цикла или switch — break;
261     Ветка FForceFeedbackChannelType::RIGHT_SMALL
262       Записывает в RumbleParams.rightTrigger значение FMath::Clamp(Value, 0.0f, 1.0f)
263       Выходит из ближайшего цикла или switch — break;
267   Перебор — for (const TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
269     Если (DeviceMapper.GetUserForInputDevice(KnownDevice->GetDeviceId()) == UserId)
271       Если (IGameInputDevice* Device = KnownDevice->GetGameInputDevice())
273         Вызывает Device->SetRumbleState(&RumbleParams)
```

<a id="sym-612513"></a>

## IGameInputDeviceInterface::SetChannelValues

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 281 · function

```
void IGameInputDeviceInterface::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 281–314

```
283 Ветка препроцессора — #if GAME_INPUT_SUPPORT
285   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
286   Объявляет — FPlatformUserId UserId = PLATFORMUSERID_NONE;
287   Объявляет — FInputDeviceId DeviceId = INPUTDEVICEID_NONE;
288   Вызывает DeviceMapper.RemapControllerIdToPlatformUserAndDevice(ControllerId, UserId, DeviceId)
290   Если (!UserId.IsValid())
292     Завершает вызов без значения
295   Объявляет — GameInputRumbleParams RumbleParams = {};
297   Записывает в RumbleParams.lowFrequency значение FMath::Clamp(Values.LeftLarge, 0.0f, 1.0f)
298   Записывает в RumbleParams.leftTrigger значение FMath::Clamp(Values.LeftSmall, 0.0f, 1.0f)
299   Записывает в RumbleParams.highFrequency значение FMath::Clamp(Values.RightLarge, 0.0f, 1.0f)
300   Записывает в RumbleParams.rightTrigger значение FMath::Clamp(Values.RightSmall, 0.0f, 1.0f)
303   Перебор — for (const TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
305     Если (DeviceMapper.GetUserForInputDevice(KnownDevice->GetDeviceId()) == UserId)
307       Если (IGameInputDevice* Device = KnownDevice->GetGameInputDevice())
309         Вызывает Device->SetRumbleState(&RumbleParams)
```

<a id="sym-612514"></a>

## IGameInputDeviceInterface::IsGamepadAttached

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 316 · function

```
bool IGameInputDeviceInterface::IsGamepadAttached() const
```

AST · строки 316–324

```
318 Ветка препроцессора — #if GAME_INPUT_SUPPORT
320   Возвращает CurrentlyConnectedDeviceTypes & GameInputKindGamepad || CurrentlyConnectedDeviceTypes & GameInputKindController
321   Ветка препроцессора — #else
322     Возвращает false
```

<a id="sym-612515"></a>

## IGameInputDeviceInterface::GetCurrentGameInputKindSupport

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 328 · function

```
GameInputKind IGameInputDeviceInterface::GetCurrentGameInputKindSupport() const
```

AST · строки 328–384

```
330 Объявляет — GameInputKind RegisterInputKindMask = GameInputKindUnknown;
332 Объявляет — const UGameInputPlatformSettings* PlatformSettings = UGameInputPlatformSettings::Get();
334 Если (PlatformSettings->bProcessController)
336   Обновляет RegisterInputKindMask операцией |= с (GameInputKindController | GameInputKindControllerAxis | GameInputKindControllerButton | GameInputKindControllerSwitch)
339 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_RAW
340   Если (PlatformSettings->bProcessRawInput)
342     Обновляет RegisterInputKindMask операцией |= с GameInputKindRawDeviceReport
346 Если (PlatformSettings->bProcessGamepad)
348   Обновляет RegisterInputKindMask операцией |= с GameInputKindGamepad
351 Ветка препроцессора — #if UE_GAMEINPUT_SUPPORTS_SENSORS
352   Если (PlatformSettings->bProcessSensors)
354     Обновляет RegisterInputKindMask операцией |= с GameInputKindSensors
358 Если (PlatformSettings->bProcessKeyboard)
360   Обновляет RegisterInputKindMask операцией |= с GameInputKindKeyboard
363 Если (PlatformSettings->bProcessMouse)
365   Обновляет RegisterInputKindMask операцией |= с GameInputKindMouse
368 Если (PlatformSettings->bProcessRacingWheel)
370   Обновляет RegisterInputKindMask операцией |= с GameInputKindRacingWheel
373 Если (PlatformSettings->bProcessArcadeStick)
375   Обновляет RegisterInputKindMask операцией |= с GameInputKindArcadeStick
378 Если (PlatformSettings->bProcessFlightStick)
380   Обновляет RegisterInputKindMask операцией |= с GameInputKindFlightStick
383 Возвращает RegisterInputKindMask
```

<a id="sym-612516"></a>

## IGameInputDeviceInterface::BindDeviceStatusCallbacks

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 386 · function

```
bool IGameInputDeviceInterface::BindDeviceStatusCallbacks()
```

AST · строки 386–444

```
388 Если (!GameInput)
390   Возвращает false
394 Если (ConnectionChangeCallbackToken)
396   Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 1
397     Вызывает GameInput->UnregisterCallback(ConnectionChangeCallbackToken)
398     Записывает в ConnectionChangeCallbackToken значение {}
399     Ветка препроцессора — #else
400       Вызывает GameInput->UnregisterCallback(ConnectionChangeCallbackToken, UINT64_MAX)
401       Записывает в ConnectionChangeCallbackToken значение GAMEINPUT_INVALID_CALLBACK_TOKEN_VALUE
406 Объявляет — auto DeviceCallbackFn = [](GameInputCallbackToken CallbackToken, void* Context, IGameInputDevice* Device, uint64 Timestamp, GameInputDeviceStatus CurrentStatus, GameInputDeviceStatus PreviousStatus) { static_cast<IGameInputDeviceInterface*>(Context)->OnDeviceConnectionChanged(CallbackToken, Device, Timestamp, CurrentStatus, PreviousStatus); };
412 Объявляет — GameInputDeviceStatus DeviceStatusMask = (GameInputDeviceNoStatus | GameInputDeviceConnected);
414 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
415   Если (GetDefault<UGameInputDeveloperSettings>()->IsHapticSupportEnabled())
417     Обновляет DeviceStatusMask операцией |= с GameInputDeviceHapticInfoReady
420 Объявляет — const GameInputKind RegisterInputKindMask = GetCurrentGameInputKindSupport();
422 Вызывает UE_LOGF(LogGameInput, Log, "Registering Device Callback for GameInputKind: '%ls'. Listening for Device Status: '%ls'.", *UE::GameInput::LexToString(RegisterInputKindMask), *UE::GameInput::LexToString(DeviceStatusMask))
426 Если (UE::GameInput::ShouldSkipFromRenderDoc())
428   Вызывает UE_LOGF(LogGameInput, Warning, "RenderDoc attach detected (-attachrenderdoc on the command line, or renderdoc.AutoAttach is non-zero). Skipping GameInput device callback registration to avoid a known crash in GameInputRedist.dll (toggle 'gameinput.bSkipInitIfRenderDocAttached' to disable this and proceed anyway.).")
429   Возвращает false
432 Вызывает GameInput->RegisterDeviceCallback(nullptr, RegisterInputKindMask, DeviceStatusMask, GameInputBlockingEnumeration, this, DeviceCallbackFn, &ConnectionChangeCallbackToken)
435 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddRaw(this, &IGameInputDeviceInterface::OnAppConstrained)
436 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &IGameInputDeviceInterface::OnAppUnconstrained)
439 Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 1
440   Возвращает true
441   Ветка препроцессора — #else
442     Возвращает ConnectionChangeCallbackToken != GAMEINPUT_INVALID_CALLBACK_TOKEN_VALUE
```

<a id="sym-612517"></a>

## IGameInputDeviceInterface::BindDeviceStatusCallbacks::__anon9e4eefa50102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 407 · function

```
IGameInputDeviceInterface::BindDeviceStatusCallbacks::__anon9e4eefa50102(GameInputCallbackToken CallbackToken, void* Context, IGameInputDevice* Device, uint64 Timestamp, GameInputDeviceStatus CurrentStatus, GameInputDeviceStatus PreviousStatus)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — []
408 Вызывает static_cast<IGameInputDeviceInterface*>(Context)->OnDeviceConnectionChanged(CallbackToken, Device, Timestamp, CurrentStatus, PreviousStatus)
```

<a id="sym-612518"></a>

## IGameInputDeviceInterface::OnDeviceConnectionChanged

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 446 · function

```
void IGameInputDeviceInterface::OnDeviceConnectionChanged(GameInputCallbackToken CallbackToken,IGameInputDevice * Device,uint64 Timestamp,GameInputDeviceStatus CurrentStatus,GameInputDeviceStatus PreviousStatus)
```

AST · строки 446–473

```
448 Если (!IsSupportedDevice(Device))
450   Вызывает UE_LOGF( LogGameInput, Verbose, "%ls is an unsupported Device and will not be processed. (Connection Changed detected from '%ls' to '%ls')", *UE::GameInput::LexToString(Device), *UE::GameInput::LexToString(PreviousStatus), *UE::GameInput::LexToString(CurrentStatus))
456   Завершает вызов без значения
459 Объявляет — FScopeLock Lock(&DeviceInfoCS);
462 Объявляет — IGameInputDeviceInterface::FDeferredDeviceConnectionChanges Event = {};
463 Записывает в Event.Device значение Device
464 Записывает в Event.Timestamp значение Timestamp
465 Записывает в Event.Status значение UE::GameInput::DeviceStateToConnectionState(CurrentStatus, PreviousStatus)
466 Записывает в Event.CurrentStatus значение CurrentStatus
467 Записывает в Event.PreviousStatus значение PreviousStatus
469 Вызывает DeferredDeviceConnectionChanges.Emplace(Event)
471 Вызывает UE_LOGF(LogGameInput, Log, "%ls : Device Connection Changed from '%ls' to '%ls', deferring event processing to next game thread tick", *UE::GameInput::LexToString(Device) ,*UE::GameInput::LexToString(PreviousStatus), *UE::GameInput::LexToString(CurrentStatus))
```

<a id="sym-612519"></a>

## IGameInputDeviceInterface::IsSupportedDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 475 · function

```
bool IGameInputDeviceInterface::IsSupportedDevice(IGameInputDevice * Device) const
```

AST · строки 475–497

```
477 Если (!Device)
479   Возвращает false
482 Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device);
484 Если (!Info)
486   Возвращает false
489 Объявляет — const UGameInputDeveloperSettings* Settings = GetDefault<UGameInputDeveloperSettings>();
491 Если (Settings && Settings->ShouldIgnoreDevice(Info))
493   Возвращает false
496 Возвращает true
```

<a id="sym-612520"></a>

## IGameInputDeviceInterface::HandleHapticsReady

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 499 · function

```
void IGameInputDeviceInterface::HandleHapticsReady(IGameInputDevice * Device,uint64 Timestamp)
```

AST · строки 499–514

```
501 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
503   Объявляет — GameInputHapticInfo HapticInfo = {};
505   Объявляет — HRESULT Res = Device->GetHapticInfo(&HapticInfo);
506   Если (FAILED(Res))
508     Вызывает UE_LOGF(LogGameInput, Error, "Failed to get haptic info for device %ls", *UE::GameInput::LexToString(Device))
509     Завершает вызов без значения
512   Вызывает HandleHapticsReady_Impl(Device, Timestamp, HapticInfo)
```

<a id="sym-612521"></a>

## IGameInputDeviceInterface::HandleHapticsReady_Impl

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 516 · function

```
void IGameInputDeviceInterface::HandleHapticsReady_Impl(IGameInputDevice * Device,uint64 Timestamp,GameInputHapticInfo & HapticInfo)
```

AST · строки 516–558

```
518 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
519   Объявляет — FGameInputHapticEndpointFactory* HapticFactory = UE::GameInput::GetHapticEndpointFactory();
520   Если (!HapticFactory)
522     Завершает вызов без значения
527   Объявляет — const APP_LOCAL_DEVICE_ID DeviceId = UE::GameInput::GetDeviceAppLocalDeviceId(Device);
531   Если (HapticFactory->IsDeviceInitialized(DeviceId))
533     Завершает вызов без значения
536   Объявляет — FGameInputDeviceContainer* Container = GetDeviceData(Device);
537   Если (!Container)
541     Завершает вызов без значения
544   Объявляет — const FString AudioEndpointId(HapticInfo.audioEndpointId);
545   Объявляет — const int32 NumLocations = FMath::Clamp((int32)HapticInfo.locationCount, 0, (int32)GAMEINPUT_HAPTIC_MAX_LOCATIONS);
550   Объявляет — const TArrayView<const GUID> HapticLocations(HapticInfo.locations, NumLocations);
552   Вызывает UE_LOG(LogGameInput, Log, TEXT("HandleHapticsReady_Impl: setting up haptic audio for endpoint='%s', locations=%d"), *AudioEndpointId, NumLocations)
556   Вызывает HapticFactory->InitializeDevice(DeviceId, AudioEndpointId, HapticLocations)
```

<a id="sym-612522"></a>

## IGameInputDeviceInterface::TeardownHapticAudio

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 560 · function

```
void IGameInputDeviceInterface::TeardownHapticAudio(IGameInputDevice * Device)
```

AST · строки 560–567

```
562 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
565   Вызывает TeardownHapticAudio_Impl(Device)
```

<a id="sym-612523"></a>

## IGameInputDeviceInterface::TeardownHapticAudio_Impl

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 569 · function

```
void IGameInputDeviceInterface::TeardownHapticAudio_Impl(IGameInputDevice * Device)
```

AST · строки 569–586

```
571 Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
572   Объявляет — FGameInputHapticEndpointFactory* HapticFactory = UE::GameInput::GetHapticEndpointFactory();
573   Если (!HapticFactory)
575     Завершает вызов без значения
578   Объявляет — FGameInputDeviceContainer* Container = GetDeviceData(Device);
579   Если (!Container)
581     Завершает вызов без значения
584   Вызывает HapticFactory->RemoveDevice(Container->GetGameInputDeviceId())
```

<a id="sym-612524"></a>

## IGameInputDeviceInterface::ProcessDeferredDeviceConnectionChanges

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 588 · function

```
void IGameInputDeviceInterface::ProcessDeferredDeviceConnectionChanges()
```

AST · строки 588–643

```
592 Вызывает check(IsInGameThread())
593 Если (!DeferredDeviceConnectionChanges.IsEmpty())
596   Вызывает CoalesceDeferredDeviceConnectionChanges()
598   Перебор — for (const FDeferredDeviceConnectionChanges& Event : DeferredDeviceConnectionChanges)
600     Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
603       Объявляет — const bool bCurrentlyHasHapticsReady = (Event.CurrentStatus & GameInputDeviceStatus::GameInputDeviceHapticInfoReady) != 0;
604       Объявляет — const bool bHadHapticsReady = (Event.PreviousStatus & GameInputDeviceStatus::GameInputDeviceHapticInfoReady) != 0;
608       Если (bHadHapticsReady && !bCurrentlyHasHapticsReady)
610         Вызывает TeardownHapticAudio(Event.Device)
615     Если (Event.Status == EInputDeviceConnectionState::Disconnected)
617       Вызывает HandleDeviceDisconnected(Event.Device, Event.Timestamp)
619     Иначе
619       Если (Event.Status == EInputDeviceConnectionState::Connected)
626         Если (!(Event.PreviousStatus & GameInputDeviceStatus::GameInputDeviceConnected))
628           Вызывает HandleDeviceConnected(Event.Device, Event.Timestamp)
632     Ветка препроцессора — #if UE_GAME_INPUT_SUPPORTS_HAPTICS
634       Если (bCurrentlyHasHapticsReady && !bHadHapticsReady)
636         Вызывает HandleHapticsReady(Event.Device, Event.Timestamp)
641   Вызывает DeferredDeviceConnectionChanges.Reset()
```

<a id="sym-612525"></a>

## IGameInputDeviceInterface::CoalesceDeferredDeviceConnectionChanges

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 645 · function

```
void IGameInputDeviceInterface::CoalesceDeferredDeviceConnectionChanges()
```

AST · строки 645–654

```
649 Вызывает DeferredDeviceConnectionChanges.StableSort( [](const FDeferredDeviceConnectionChanges& A, const FDeferredDeviceConnectionChanges& B) { return A.Timestamp < B.Timestamp; })
```

<a id="sym-612526"></a>

## IGameInputDeviceInterface::CoalesceDeferredDeviceConnectionChanges::__anon9e4eefa50202

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 651 · function

```
IGameInputDeviceInterface::CoalesceDeferredDeviceConnectionChanges::__anon9e4eefa50202(const FDeferredDeviceConnectionChanges& A, const FDeferredDeviceConnectionChanges& B)
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — []
652 Возвращает A.Timestamp < B.Timestamp
```

<a id="sym-612527"></a>

## IGameInputDeviceInterface::OnAppConstrained

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 656 · function

```
void IGameInputDeviceInterface::OnAppConstrained()
```

Выполняет присваивание bIsAppCurrentlyConstrained из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 656–659

```
658 Записывает в bIsAppCurrentlyConstrained значение true
```

<a id="sym-612528"></a>

## IGameInputDeviceInterface::OnAppUnconstrained

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 661 · function

```
void IGameInputDeviceInterface::OnAppUnconstrained()
```

Выполняет присваивание bIsAppCurrentlyConstrained из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 661–664

```
663 Записывает в bIsAppCurrentlyConstrained значение false
```

<a id="sym-612529"></a>

## IGameInputDeviceInterface::DetermineStateAfterFirstUnconstrainedUpdate

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 666 · function

```
void IGameInputDeviceInterface::DetermineStateAfterFirstUnconstrainedUpdate()
```

AST · строки 666–675

```
669 Вызывает ensure(bIsAppCurrentlyConstrained && !bWasAppConstrainedLastTick)
671 Перебор — for (const TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
673   Вызывает KnownDevice->ClearInputState(GameInput)
```

<a id="sym-612530"></a>

## IGameInputDeviceInterface::GetDeviceData

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 677 · function

```
FGameInputDeviceContainer * IGameInputDeviceInterface::GetDeviceData(IGameInputDevice * InDevice)
```

AST · строки 677–705

```
680 Если (!InDevice)
682   Возвращает nullptr
687 Объявляет — const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(InDevice);
689 Объявляет — FGameInputDeviceContainer* RetVal = nullptr;
691 Перебор — for (const TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
693   Объявляет — const APP_LOCAL_DEVICE_ID KnownDeviceId = KnownDevice->GetGameInputDeviceId();
695   Если (KnownDevice->GetGameInputDevice() == InDevice || (Info && FMemory::Memcmp(&Info->deviceId, &KnownDeviceId, sizeof(KnownDeviceId)) == 0))
698     Записывает в RetVal значение KnownDevice.Get()
699     Выходит из ближайшего цикла или switch — break;
704 Возвращает RetVal
```

<a id="sym-612531"></a>

## IGameInputDeviceInterface::GetOrCreateDeviceData

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 707 · function

```
FGameInputDeviceContainer * IGameInputDeviceInterface::GetOrCreateDeviceData(IGameInputDevice * InDevice)
```

AST · строки 707–728

```
710 Если (!InDevice)
712   Возвращает nullptr
716 Если (FGameInputDeviceContainer* ExistingDevice = GetDeviceData(InDevice))
721   Вызывает ExistingDevice->SetGameInputDevice(InDevice)
723   Возвращает ExistingDevice
727 Возвращает CreateDeviceData(InDevice)
```

<a id="sym-612532"></a>

## IGameInputDeviceInterface::EnumerateCurrentlyConnectedDeviceTypes

Plugins/Runtime/GameInput/Source/GameInputBase/Private/IGameInputDeviceInterface.cpp, строка 730 · function

```
void IGameInputDeviceInterface::EnumerateCurrentlyConnectedDeviceTypes()
```

AST · строки 730–753

```
732 Если (!UE::GameInput::CVarGameInputEnumerateDeviceTypeOnConnection.GetValueOnAnyThread())
734   Завершает вызов без значения
737 Записывает в CurrentlyConnectedDeviceTypes значение GameInputKindUnknown
740 Перебор — for (TSharedPtr<FGameInputDeviceContainer>& KnownDevice : DeviceData)
742   Если (KnownDevice)
744     Если (IGameInputDevice* Device = KnownDevice->GetGameInputDevice())
746       Если (const GameInputDeviceInfo* Info = UE::GameInput::GetDeviceInfo(Device))
748         Обновляет CurrentlyConnectedDeviceTypes операцией |= с Info->supportedInput
```

<a id="sym-612533"></a>

## UE::GameInput::GetArcadeStickButtonMap

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_ArcadeStick.cpp, строка 13 · function

```
const TMap<uint32,FGamepadKeyNames::Type> & UE::GameInput::GetArcadeStickButtonMap()
```

Границы Ctags · строки 13–37

```
15 Объявляет — static const TMap<uint32, FGamepadKeyNames::Type> GamepadButtonMap { // Generic gamepad buttons { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickNone), FGamepadKeyNames::Invalid}, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickMenu), FGamepadKeyNames::SpecialRight }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickView), FGamepadKeyNames::SpecialLeft }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickUp), FGamepadKeyNames::DPadUp }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickDown), FGamepadKeyNames::DPadDown }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickLeft), FGamepadKeyNames::DPadLeft }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickRight), FGamepadKeyNames::DPadRight }, // Unique to arcade sticks { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickAction1), FGameInputKeys::ArcadeStick_Action1.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickAction2), FGameInputKeys::ArcadeStick_Action2.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickAction3), FGameInputKeys::ArcadeStick_Action3.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickAction4), FGameInputKeys::ArcadeStick_Action4.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickAction5), FGameInputKeys::ArcadeStick_Action5.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickAction6), FGameInputKeys::ArcadeStick_Action6.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickSpecial1), FGameInputKeys::ArcadeStick_Special1.GetFName() }, { static_cast<uint32>(GameInputArcadeStickButtons::GameInputArcadeStickSpecial2), FGameInputKeys::ArcadeStick_Special2.GetFName() } };
36 Возвращает GamepadButtonMap
```

<a id="sym-612534"></a>

## FGameInputArcadeStickProcessor::FGameInputArcadeStickProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_ArcadeStick.cpp, строка 41 · function

```
FGameInputArcadeStickProcessor::FGameInputArcadeStickProcessor()
```

AST · строки 41–46

```
42 Инициализирует — : IGameInputDeviceProcessor()
44 Вызывает FMemory::Memset(PreviousState, 0)
45 Вызывает FMemory::Memset(RepeatTime, 0)
```

<a id="sym-612535"></a>

## FGameInputArcadeStickProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_ArcadeStick.cpp, строка 48 · function

```
bool FGameInputArcadeStickProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST с фрагментами · строки 48–79

```
50 Объявляет — bool bRes = false;
53 Если (!Params.PlatformUserId.IsValid() || !Params.Reading)
55   Возвращает bRes
58 Объявляет — GameInputArcadeStickState StickState;
59 Если (!Params.Reading->GetArcadeStickState(&StickState))
61   Возвращает bRes
64 Объявляет — const uint32 CurrentButtonHeldMask = static_cast<uint32>(StickState.buttons);
65 Объявляет — uint32 LastButtonHeldMask = static_cast<uint32>(PreviousState.buttons);
67 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentButtonHeldMask, OUT LastButtonHeldMask, RepeatTime, UE::GameInput::GetArcadeStickButtonMap(), MaxSupportedButtons)
73 Операция — ;
76 Записывает в PreviousState значение StickState
78 Возвращает true
```

<a id="sym-612536"></a>

## FGameInputArcadeStickProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_ArcadeStick.cpp, строка 81 · function

```
void FGameInputArcadeStickProcessor::ClearState(const FGameInputEventParams & Params)
```

AST с фрагментами · строки 81–104

```
84 Если (!Params.PlatformUserId.IsValid())
86   Завершает вызов без значения
90 Объявляет — constexpr uint32 CurrentButtonHeldMask = 0x00;
91 Объявляет — uint32 LastButtonHeldMask = static_cast<uint32>(PreviousState.buttons);
93 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentButtonHeldMask, OUT LastButtonHeldMask, RepeatTime, UE::GameInput::GetArcadeStickButtonMap(), MaxSupportedButtons)
99 Операция — ;
102 Вызывает FMemory::Memset(PreviousState, 0)
103 Вызывает FMemory::Memset(RepeatTime, 0)
```

<a id="sym-612537"></a>

## FGameInputArcadeStickProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_ArcadeStick.cpp, строка 106 · function

```
GameInputKind FGameInputArcadeStickProcessor::GetSupportedReadingKind() const
```

AST · строки 106–109

```
108 Возвращает GameInputKindArcadeStick
```

<a id="sym-612538"></a>

## FGameInputControllerDeviceProcessor::GetGameInputButtonLabelToUnrealName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 15 · function

```
const TMap<GameInputLabel,FGamepadKeyNames::Type> & FGameInputControllerDeviceProcessor::GetGameInputButtonLabelToUnrealName()
```

Границы Ctags · строки 15–143

```
17 Объявляет — static const TMap<GameInputLabel, FGamepadKeyNames::Type> LabelMap { { GameInputLabelUnknown, FGamepadKeyNames::Invalid }, { GameInputLabelNone, FGamepadKeyNames::Invalid }, { GameInputLabelXboxGuide, FGamepadKeyNames::SpecialRight }, // TODO: Check if this is correct { GameInputLabelXboxBack, FGamepadKeyNames::SpecialLeft }, { GameInputLabelXboxStart, FGamepadKeyNames::SpecialRight }, { GameInputLabelXboxMenu, FGamepadKeyNames::SpecialRight }, { GameInputLabelXboxView, FGamepadKeyNames::SpecialLeft }, { GameInputLabelXboxA, FGamepadKeyNames::FaceButtonBottom }, { GameInputLabelXboxB, FGamepadKeyNames::FaceButtonRight }, { GameInputLabelXboxX, FGamepadKeyNames::FaceButtonLeft }, { GameInputLabelXboxY, FGamepadKeyNames::FaceButtonTop }, { GameInputLabelXboxDPadUp, FGamepadKeyNames::DPadUp }, { GameInputLabelXboxDPadDown, FGamepadKeyNames::DPadDown }, { GameInputLabelXboxDPadLeft, FGamepadKeyNames::DPadLeft }, { GameInputLabelXboxDPadRight, FGamepadKeyNames::DPadRight }, { GameInputLabelXboxLeftShoulder, FGamepadKeyNames::LeftShoulder }, { GameInputLabelXboxLeftTrigger, FGamepadKeyNames::LeftTriggerAnalog }, { GameInputLabelXboxLeftStickButton, FGamepadKeyNames::LeftThumb }, { GameInputLabelXboxRightShoulder, FGamepadKeyNames::RightShoulder }, { GameInputLabelXboxRightTrigger, FGamepadKeyNames::RightTriggerAnalog }, { GameInputLabelXboxRightStickButton, FGamepadKeyNames::RightThumb }, { GameInputLabelXboxPaddle1, FGamepadKeyNames::Invalid }, // TODO: Do we need special additional FKey's for these paddle types?
		{ GameInputLabelXboxPaddle2, FGamepadKeyNames::Invalid },				// Return invalid for now, but I thought the Xbox One pro controller would
		{ GameInputLabelXboxPaddle3, FGamepadKeyNames::Invalid },				// be handled by the OS itself via virtual remapping
		{ GameInputLabelXboxPaddle4, FGamepadKeyNames::Invalid },
		{ GameInputLabelLetterA, EKeys::A.GetFName() },
		{ GameInputLabelLetterB, EKeys::B.GetFName() },
		{ GameInputLabelLetterC, EKeys::C.GetFName() },
		{ GameInputLabelLetterD, EKeys::D.GetFName() },
		{ GameInputLabelLetterE, EKeys::E.GetFName() },
		{ GameInputLabelLetterF, EKeys::F.GetFName() },
		{ GameInputLabelLetterG, EKeys::G.GetFName() },
		{ GameInputLabelLetterH, EKeys::H.GetFName() },
		{ GameInputLabelLetterI, EKeys::I.GetFName() },
		{ GameInputLabelLetterJ, EKeys::J.GetFName() },
		{ GameInputLabelLetterK, EKeys::K.GetFName() },
		{ GameInputLabelLetterL, EKeys::L.GetFName() },
		{ GameInputLabelLetterM, EKeys::M.GetFName() },
		{ GameInputLabelLetterN, EKeys::N.GetFName() },
		{ GameInputLabelLetterO, EKeys::O.GetFName() },
		{ GameInputLabelLetterP, EKeys::P.GetFName() },
		{ GameInputLabelLetterQ, EKeys::Q.GetFName() },
		{ GameInputLabelLetterR, EKeys::R.GetFName() },
		{ GameInputLabelLetterS, EKeys::S.GetFName() },
		{ GameInputLabelLetterT, EKeys::T.GetFName() },
		{ GameInputLabelLetterU, EKeys::U.GetFName() },
		{ GameInputLabelLetterV, EKeys::V.GetFName() },
		{ GameInputLabelLetterW, EKeys::W.GetFName() },
		{ GameInputLabelLetterX, EKeys::X.GetFName() },
		{ GameInputLabelLetterY, EKeys::Y.GetFName() },
		{ GameInputLabelLetterZ, EKeys::Z.GetFName() },
		{ GameInputLabelNumber0, EKeys::Zero.GetFName() },
		{ GameInputLabelNumber1, EKeys::One.GetFName() },
		{ GameInputLabelNumber2, EKeys::Two.GetFName() },
		{ GameInputLabelNumber3, EKeys::Three.GetFName() },
		{ GameInputLabelNumber4, EKeys::Four.GetFName() },
		{ GameInputLabelNumber5, EKeys::Five.GetFName() },
		{ GameInputLabelNumber6, EKeys::Six.GetFName() },
		{ GameInputLabelNumber7, EKeys::Seven.GetFName() },
		{ GameInputLabelNumber8, EKeys::Eight.GetFName() },
		{ GameInputLabelNumber9, EKeys::Nine.GetFName() },
		{ GameInputLabelArrowUp, EKeys::Up.GetFName() },
		{ GameInputLabelArrowUpRight, EKeys::Up.GetFName() },
		{ GameInputLabelArrowRight, EKeys::Right.GetFName() },
		{ GameInputLabelArrowDownRight, EKeys::Down.GetFName() },	// TODO: We should support multiple FKey's here, like we do for switches { GameInputLabelArrowDown, EKeys::Down.GetFName() }, { GameInputLabelArrowDownLLeft, EKeys::Down.GetFName() }, { GameInputLabelArrowLeft, EKeys::Left.GetFName() }, { GameInputLabelArrowUpLeft, FGamepadKeyNames::DPadUp }, { GameInputLabelArrowUpDown, FGamepadKeyNames::DPadUp }, { GameInputLabelArrowLeftRight, FGamepadKeyNames::DPadUp }, { GameInputLabelArrowUpDownLeftRight, FGamepadKeyNames::DPadUp }, { GameInputLabelArrowClockwise, FGamepadKeyNames::DPadUp }, // TODO: new key for this { GameInputLabelArrowCounterClockwise, FGamepadKeyNames::DPadUp }, // TODO: new key for this { GameInputLabelArrowReturn, EKeys::Enter.GetFName() }, { GameInputLabelIconBranding, EKeys::Home.GetFName() }, // TODO: I dont think we have a UE key for this, maybe we use home? { GameInputLabelIconHome, FGamepadKeyNames::SpecialRight }, { GameInputLabelIconMenu, FGamepadKeyNames::SpecialLeft }, { GameInputLabelIconCross, FGamepadKeyNames::FaceButtonBottom }, { GameInputLabelIconCircle, FGamepadKeyNames::FaceButtonRight }, { GameInputLabelIconSquare, FGamepadKeyNames::FaceButtonLeft }, { GameInputLabelIconTriangle, FGamepadKeyNames::FaceButtonTop }, { GameInputLabelIconStar, EKeys::Asterix.GetFName() }, // TODO: Star? Is this the asterix? { GameInputLabelIconDPadUp, FGamepadKeyNames::DPadUp }, { GameInputLabelIconDPadDown, FGamepadKeyNames::DPadDown }, { GameInputLabelIconDPadLeft, FGamepadKeyNames::DPadLeft }, { GameInputLabelIconDPadRight, FGamepadKeyNames::DPadRight }, { GameInputLabelIconDialClockwise, FGamepadKeyNames::DPadUp }, { GameInputLabelIconDialCounterClockwise, FGamepadKeyNames::DPadUp }, { GameInputLabelIconSliderLeftRight, FGamepadKeyNames::DPadUp }, { GameInputLabelIconSliderUpDown, FGamepadKeyNames::DPadUp }, { GameInputLabelIconWheelUpDown, FGamepadKeyNames::DPadUp }, { GameInputLabelIconPlus, EKeys::Add.GetFName() }, { GameInputLabelIconMinus, EKeys::Subtract.GetFName() }, { GameInputLabelIconSuspension, FGamepadKeyNames::DPadUp }, { GameInputLabelHome, EKeys::Home.GetFName() }, // TODO: Do we have a gamepad key for guide? { GameInputLabelGuide, FGamepadKeyNames::SpecialLeft }, { GameInputLabelMode, FGamepadKeyNames::SpecialLeft }, { GameInputLabelSelect, FGamepadKeyNames::SpecialRight }, { GameInputLabelMenu, FGamepadKeyNames::SpecialRight }, { GameInputLabelView, FGamepadKeyNames::SpecialLeft }, { GameInputLabelBack, FGamepadKeyNames::SpecialLeft }, { GameInputLabelStart, FGamepadKeyNames::SpecialRight }, { GameInputLabelOptions, FGamepadKeyNames::SpecialRight }, { GameInputLabelShare, FGamepadKeyNames::SpecialLeft }, { GameInputLabelUp, FGamepadKeyNames::DPadUp }, { GameInputLabelDown, FGamepadKeyNames::DPadDown }, { GameInputLabelLeft, FGamepadKeyNames::DPadLeft }, { GameInputLabelRight, FGamepadKeyNames::DPadRight }, { GameInputLabelLB, FGamepadKeyNames::LeftShoulder }, { GameInputLabelLT, FGamepadKeyNames::LeftTriggerAnalog }, { GameInputLabelLSB, FGamepadKeyNames::LeftShoulder }, { GameInputLabelL1, FGamepadKeyNames::LeftShoulder }, { GameInputLabelL2, FGamepadKeyNames::LeftTriggerAnalog }, { GameInputLabelL3, FGamepadKeyNames::DPadUp }, { GameInputLabelRB, FGamepadKeyNames::RightShoulder }, { GameInputLabelRT, FGamepadKeyNames::RightTriggerAnalog }, { GameInputLabelRSB, FGamepadKeyNames::RightShoulder }, { GameInputLabelR1, FGamepadKeyNames::RightShoulder }, { GameInputLabelR2, FGamepadKeyNames::RightTriggerAnalog }, { GameInputLabelR3, FGamepadKeyNames::DPadUp }, };
142 Возвращает LabelMap
```

<a id="sym-612539"></a>

## FGameInputControllerDeviceProcessor::FGameInputControllerDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 145 · function

```
FGameInputControllerDeviceProcessor::FGameInputControllerDeviceProcessor()
```

AST · строки 145–151

```
146 Инициализирует — : IGameInputDeviceProcessor()
150 Вызывает SwitchRepeatTimes.AddDefaulted(static_cast<uint32>(GameInputSwitchUpLeft) + 1)
```

<a id="sym-612540"></a>

## FGameInputControllerDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 153 · function

```
bool FGameInputControllerDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 153–167

```
155 Объявляет — bool bRes = false;
157 Объявляет — const FGameInputDeviceConfiguration* ControllerConfig = GetDefault<UGameInputDeveloperSettings>()->FindDeviceConfiguration(Params.GetDeviceInfo());
162 Обновляет bRes операцией |= с ProcessControllerSwitchState(Params, ControllerConfig, Params.Reading)
163 Обновляет bRes операцией |= с ProcessControllerButtonState(Params, ControllerConfig, Params.Reading)
164 Операция — ++NumReadingsProcessedThisFrame
166 Возвращает bRes
```

<a id="sym-612541"></a>

## FGameInputControllerDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 169 · function

```
bool FGameInputControllerDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

AST · строки 169–193

```
172 Вызывает ensure(Params.Reading == nullptr)
174 Объявляет — bool bRes = false;
176 Объявляет — const FGameInputDeviceConfiguration* ControllerConfig = GetDefault<UGameInputDeveloperSettings>()->FindDeviceConfiguration(Params.GetDeviceInfo());
178 Объявляет — const bool bProcessedAnyButtonsThisFrame = (NumReadingsProcessedThisFrame > 0);
181 Записывает в NumReadingsProcessedThisFrame значение 0
184 Если (!bProcessedAnyButtonsThisFrame)
186   Обновляет bRes операцией |= с ProcessControllerSwitchState(Params, ControllerConfig, Params.PreviousReading)
187   Обновляет bRes операцией |= с ProcessControllerButtonState(Params, ControllerConfig, Params.PreviousReading)
190 Обновляет bRes операцией |= с ProcessControllerAxisState(Params, ControllerConfig, Params.PreviousReading)
192 Возвращает bRes
```

<a id="sym-612542"></a>

## FGameInputControllerDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 195 · function

```
void FGameInputControllerDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST с фрагментами · строки 195–241

```
199 Объявляет — const uint32 SwitchCount = static_cast<uint32>(PreviousSwitchPositions.Num());
201 Объявляет — TArray<GameInputSwitchPosition> SwitchPositions;
202 Вызывает SwitchPositions.AddUninitialized(SwitchCount)
204 Цикл — for (uint32 i = 0; i < SwitchCount; ++i)
207   Фрагмент с неоднозначным синтаксисом — EvaluateSwitchState( Params, SwitchPositions[i], OUT PreviousSwitchPositions[i], SwitchRepeatTimes)
211   Операция — ;
216 Если (const FGameInputDeviceConfiguration* Config = GetDefault<UGameInputDeveloperSettings>()->FindDeviceConfiguration(Params.GetDeviceInfo()))
220   Объявляет — uint32 CurrentButtonHeldMask = 0;
222   Вызывает EvaluateButtonStates( Params, CurrentButtonHeldMask, LastButtonHeldMask, RepeatTime, Config->ControllerButtonMappingData, MaxSupportedButtons)
231   Цикл — for (int32 i = 0; i < PreviousControllerAxisValues.Num(); ++i)
233     Если (const FGameInputControllerAxisData* AxisData = Config->ControllerAxisMappingData.Find(i))
235       Вызывает OnControllerAnalog(Params, AxisData->KeyName, 0.0f, PreviousControllerAxisValues[i], AxisData->DeadZone)
239   Вызывает FMemory::Memset(PreviousControllerAxisValues, 0)
```

<a id="sym-612543"></a>

## FGameInputControllerDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 243 · function

```
GameInputKind FGameInputControllerDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 243–246

```
245 Возвращает GameInputKindController | GameInputKindControllerAxis | GameInputKindControllerButton
```

<a id="sym-612544"></a>

## FGameInputControllerDeviceProcessor::ProcessControllerButtonState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 248 · function

```
bool FGameInputControllerDeviceProcessor::ProcessControllerButtonState(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * ControllerConfig,IGameInputReading * InputReading)
```

AST с фрагментами · строки 248–305

```
253 Если (ControllerConfig && !ControllerConfig->bProcessControllerButtons)
255   Возвращает false
258 Объявляет — const uint32 ButtonCount = InputReading->GetControllerButtonCount();
260 Объявляет — TArray<bool> ButtonStates;
261 Вызывает ButtonStates.AddUninitialized(ButtonCount)
263 Объявляет — const uint32 Res = InputReading->GetControllerButtonState(ButtonCount, ButtonStates.GetData());
264 Если (!Res)
266   Возвращает false
269 Объявляет — uint32 CurrentButtonHeldMask = 0x00;
271 Цикл — for (uint32 i = 0; i < ButtonCount; ++i)
273   Объявляет — const FName* KeyName = ControllerConfig ? ControllerConfig->ControllerButtonMappingData.Find(1 << i) : nullptr;
275   Обновляет CurrentButtonHeldMask операцией |= с (ButtonStates[i] << i)
277   Если (ButtonStates[i])
279     Вызывает UE_LOGF(LogGameInput, Verbose, "[ProcessControllerButtonState] Device ID: %d   Button count: %d    index: %d  State: %d   %ls", Params.InputDeviceId.GetId(), ButtonCount, i, ButtonStates[i], KeyName ? *(KeyName->ToString()) : TEXT("NONE"))
288 Если (ControllerConfig)
290   Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentButtonHeldMask, OUT LastButtonHeldMask, RepeatTime, ControllerConfig->ControllerButtonMappingData, ButtonCount )
297   Операция — ;
304 Возвращает true
```

<a id="sym-612545"></a>

## FGameInputControllerDeviceProcessor::ProcessControllerAxisState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 307 · function

```
bool FGameInputControllerDeviceProcessor::ProcessControllerAxisState(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * Config,IGameInputReading * InputReading)
```

AST · строки 307–372

```
309 Если (Config && !Config->bProcessControllerAxis)
311   Возвращает false
314 Объявляет — const uint32 AxisCount = InputReading->GetControllerAxisCount();
315 Объявляет — TArray<float> AxisValues;
316 Вызывает AxisValues.AddZeroed(AxisCount)
317 Если (!InputReading->GetControllerAxisState(AxisCount, AxisValues.GetData()))
319   Возвращает false
323 Цикл с условием — while (PreviousControllerAxisValues.Num() < static_cast<int32>(AxisCount))
325   Вызывает PreviousControllerAxisValues.AddZeroed()
328 Цикл — for (uint32 i = 0; i < AxisCount; ++i)
330   Объявляет — float CurrentValue = AxisValues[i];
331   Объявляет — const float PreviousValue = PreviousControllerAxisValues[i];
333   Если (Config)
335     Если (const FGameInputControllerAxisData* AxisData = Config->ControllerAxisMappingData.Find(i))
337       Если (AxisData->KeyName.IsValid() && AxisData->KeyName != NAME_None)
339         Если (AxisData->bIsPackedPositveAndNegative)
342           Записывает в CurrentValue значение (CurrentValue * 2.f) - 1.f
345         Обновляет CurrentValue операцией *= с AxisData->Scalar
347         Вызывает OnControllerAnalog(Params, AxisData->KeyName, CurrentValue, PreviousValue, AxisData->DeadZone)
350         Записывает в PreviousControllerAxisValues[i] значение CurrentValue
352       Иначе
354         Вызывает UE_LOGF(LogGameInput, VeryVerbose, "[ProcessControllerAxisState] (Device %ls) Invalid key name configured for controller axis '%d': %.3f", *UE::GameInput::LexToString(Params.Device), i, CurrentValue)
357     Иначе
360       Вызывает UE_LOGF(LogGameInput, VeryVerbose, "[ProcessControllerAxisState] (Device %ls) Controller axis '%d' has value: %.3f", *UE::GameInput::LexToString(Params.Device), i, CurrentValue)
365   Иначе
367     Вызывает UE_LOGF(LogGameInput, VeryVerbose, "[ProcessControllerAxisState] (Device %ls) Receiving input from an unconfigured controller axis '%d': %.3f", *UE::GameInput::LexToString(Params.Device), i, CurrentValue)
371 Возвращает false
```

<a id="sym-612546"></a>

## FGameInputControllerDeviceProcessor::ProcessControllerSwitchState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Controller.cpp, строка 374 · function

```
bool FGameInputControllerDeviceProcessor::ProcessControllerSwitchState(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * Config,IGameInputReading * InputReading)
```

AST с фрагментами · строки 374–410

```
376 Если (Config && !Config->bProcessControllerSwitchState)
378   Возвращает false
381 Объявляет — const uint32 SwitchCount = InputReading->GetControllerSwitchCount();
382 Объявляет — TArray<GameInputSwitchPosition> SwitchPositions;
383 Вызывает SwitchPositions.AddUninitialized(SwitchCount)
386 Если (static_cast<uint32>(PreviousSwitchPositions.Num()) < SwitchCount)
388   Вызывает PreviousSwitchPositions.AddDefaulted(SwitchCount)
391 Объявляет — uint32 Res = InputReading->GetControllerSwitchState(SwitchCount, SwitchPositions.GetData());
393 Если (!Res)
395   Возвращает false
399 Цикл — for (uint32 i = 0; i < SwitchCount; ++i)
402   Фрагмент с неоднозначным синтаксисом — EvaluateSwitchState( Params, SwitchPositions[i], OUT PreviousSwitchPositions[i], SwitchRepeatTimes)
406   Операция — ;
409 Возвращает true
```

<a id="sym-612547"></a>

## UE::GameInput::GetFlightStickButtonMap

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 13 · function

```
const TMap<uint32,FGamepadKeyNames::Type> & UE::GameInput::GetFlightStickButtonMap()
```

Границы Ctags · строки 13–25

```
15 Объявляет — static const TMap<uint32, FGamepadKeyNames::Type> GamepadButtonMap { // Generic gamepad buttons { static_cast<uint32>(GameInputFlightStickButtons::GameInputFlightStickNone), FGamepadKeyNames::Invalid}, { static_cast<uint32>(GameInputFlightStickButtons::GameInputFlightStickMenu), FGamepadKeyNames::Invalid}, { static_cast<uint32>(GameInputFlightStickButtons::GameInputFlightStickView), FGamepadKeyNames::Invalid}, { static_cast<uint32>(GameInputFlightStickButtons::GameInputFlightStickFirePrimary), FGamepadKeyNames::Invalid}, { static_cast<uint32>(GameInputFlightStickButtons::GameInputFlightStickFireSecondary), FGamepadKeyNames::Invalid}, };
24 Возвращает GamepadButtonMap
```

<a id="sym-612548"></a>

## UE::GameInput::HasDifferentFlightStickAnalogs

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 27 · function

```
bool UE::GameInput::HasDifferentFlightStickAnalogs(const GameInputFlightStickState & CurrentState,const GameInputFlightStickState & PreviousState)
```

AST · строки 27–35

```
30 Возвращает CurrentState.pitch != PreviousState.pitch || CurrentState.roll != PreviousState.roll || CurrentState.throttle != PreviousState.throttle || CurrentState.yaw != PreviousState.yaw
```

<a id="sym-612549"></a>

## UE::GameInput::IsEmptyFlightStickReading

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 37 · function

```
bool UE::GameInput::IsEmptyFlightStickReading(const GameInputFlightStickState & State,const UGameInputPlatformSettings & PlatformSettings)
```

AST · строки 37–46

```
39 Возвращает State.buttons == 0 && State.hatSwitch == 0 && FMath::Abs(State.pitch) <= PlatformSettings.FlightStickPitchDeadzone && FMath::Abs(State.roll) <= PlatformSettings.FlightStickRollDeadzone && FMath::Abs(State.throttle) <= PlatformSettings.FlightStickThrottleDeadzone && FMath::Abs(State.yaw) <= PlatformSettings.FlightStickYawDeadzone
```

<a id="sym-612550"></a>

## FGameInputFlightStickProcessor::FGameInputFlightStickProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 49 · function

```
FGameInputFlightStickProcessor::FGameInputFlightStickProcessor()
```

AST · строки 49–56

```
50 Инициализирует — : IGameInputDeviceProcessor()
52 Вызывает FMemory::Memset(PreviousState, 0)
53 Вызывает FMemory::Memset(RepeatTime, 0)
55 Вызывает SwitchRepeatTimes.AddDefaulted(static_cast<uint32>(GameInputSwitchUpLeft) + 1)
```

<a id="sym-612551"></a>

## FGameInputFlightStickProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 58 · function

```
bool FGameInputFlightStickProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 58–80

```
60 Объявляет — bool bRes = false;
63 Если (!Params.PlatformUserId.IsValid() || !Params.Reading)
65   Возвращает bRes
68 Объявляет — GameInputFlightStickState FlightStickState = {};
69 Если (!Params.Reading->GetFlightStickState(&FlightStickState))
71   Возвращает bRes
75 Обновляет bRes операцией |= с ProcessFlightStickButtons(Params, FlightStickState)
77 Операция — ++NumReadingsProcessedThisFrame
79 Возвращает bRes
```

<a id="sym-612552"></a>

## FGameInputFlightStickProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 82 · function

```
bool FGameInputFlightStickProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

AST · строки 82–110

```
84 Объявляет — bool bRes = false;
87 Объявляет — const bool bHasProcessedAnyButtonsThisFrame = NumReadingsProcessedThisFrame > 0;
88 Записывает в NumReadingsProcessedThisFrame значение 0
91 Если (!Params.PlatformUserId.IsValid() || !Params.PreviousReading)
93   Возвращает bRes
96 Объявляет — GameInputFlightStickState FlightStickState = {};
97 Если (!Params.PreviousReading->GetFlightStickState(&FlightStickState))
99   Возвращает bRes
102 Если (!bHasProcessedAnyButtonsThisFrame)
104   Обновляет bRes операцией |= с ProcessFlightStickButtons(Params, FlightStickState)
107 Обновляет bRes операцией |= с ProcessFlightStickAnalog(Params, FlightStickState)
109 Возвращает bRes
```

<a id="sym-612553"></a>

## FGameInputFlightStickProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 112 · function

```
void FGameInputFlightStickProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 112–128

```
115 Если (!Params.PlatformUserId.IsValid())
117   Завершает вызов без значения
121 Объявляет — GameInputFlightStickState ZeroState = {};
122 Вызывает ProcessFlightStickAnalog(Params, ZeroState)
123 Вызывает ProcessFlightStickButtons(Params, ZeroState)
126 Вызывает FMemory::Memset(PreviousState, 0)
127 Вызывает FMemory::Memset(RepeatTime, 0)
```

<a id="sym-612554"></a>

## FGameInputFlightStickProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 130 · function

```
GameInputKind FGameInputFlightStickProcessor::GetSupportedReadingKind() const
```

AST · строки 130–133

```
132 Возвращает GameInputKindFlightStick
```

<a id="sym-612555"></a>

## FGameInputFlightStickProcessor::ProcessFlightStickButtons

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 135 · function

```
bool FGameInputFlightStickProcessor::ProcessFlightStickButtons(const FGameInputEventParams & Params,GameInputFlightStickState & State)
```

AST с фрагментами · строки 135–166

```
137 Объявляет — const UGameInputPlatformSettings* PlatformSettings = UGameInputPlatformSettings::Get();
139 Объявляет — const bool bIsEmptyReading = UE::GameInput::IsEmptyFlightStickReading(State, *PlatformSettings);
140 Объявляет — const bool bWasEmptyReading = UE::GameInput::IsEmptyFlightStickReading(PreviousState, *PlatformSettings);
141 Объявляет — const bool bHasDifferentAnalogInput = UE::GameInput::HasDifferentFlightStickAnalogs(State, PreviousState);
143 Если (bIsEmptyReading && bWasEmptyReading && !bHasDifferentAnalogInput && PreviousState.buttons == 0)
145   Возвращает false
148 Объявляет — const uint32 CurrentButtonHeldMask = static_cast<uint32>(State.buttons);
149 Объявляет — uint32 LastButtonHeldMask = static_cast<uint32>(PreviousState.buttons);
151 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentButtonHeldMask, OUT LastButtonHeldMask, RepeatTime, UE::GameInput::GetFlightStickButtonMap(), MaxSupportedButtons)
157 Операция — ;
160 Записывает в PreviousState.buttons значение State.buttons
163 Вызывает EvaluateSwitchState(Params, State.hatSwitch, PreviousState.hatSwitch, SwitchRepeatTimes)
165 Возвращает true
```

<a id="sym-612556"></a>

## FGameInputFlightStickProcessor::ProcessFlightStickAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_FlightStick.cpp, строка 168 · function

```
bool FGameInputFlightStickProcessor::ProcessFlightStickAnalog(const FGameInputEventParams & Params,GameInputFlightStickState & State)
```

AST · строки 168–193

```
170 Объявляет — const UGameInputPlatformSettings* Settings = UGameInputPlatformSettings::Get();
171 Вызывает check(Settings)
174 Объявляет — const bool bIsEmptyReading = UE::GameInput::IsEmptyFlightStickReading(State, *Settings);
175 Объявляет — const bool bWasEmptyReading = UE::GameInput::IsEmptyFlightStickReading(PreviousState, *Settings);
176 Объявляет — const bool bHasDifferentAnalogInput = UE::GameInput::HasDifferentFlightStickAnalogs(State, PreviousState);
177 Если (bIsEmptyReading && bWasEmptyReading && !bHasDifferentAnalogInput)
179   Возвращает false
182 Вызывает OnControllerAnalog(Params, FGameInputKeys::FlightStick_Pitch.GetFName(), State.pitch, PreviousState.pitch, Settings->FlightStickPitchDeadzone)
183 Вызывает OnControllerAnalog(Params, FGameInputKeys::FlightStick_Roll.GetFName(), State.roll, PreviousState.roll, Settings->FlightStickRollDeadzone)
184 Вызывает OnControllerAnalog(Params, FGameInputKeys::FlightStick_Throttle.GetFName(), State.throttle, PreviousState.throttle, Settings->FlightStickThrottleDeadzone)
185 Вызывает OnControllerAnalog(Params, FGameInputKeys::FlightStick_Yaw.GetFName(), State.yaw, PreviousState.yaw, Settings->FlightStickYawDeadzone)
187 Записывает в PreviousState.pitch значение State.pitch
188 Записывает в PreviousState.roll значение State.roll
189 Записывает в PreviousState.throttle значение State.throttle
190 Записывает в PreviousState.yaw значение State.yaw
192 Возвращает true
```

<a id="sym-612557"></a>

## UE::GameInput::IsEmptyGamepadReading

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 13 · function

```
bool UE::GameInput::IsEmptyGamepadReading(const GameInputGamepadState & GamepadState)
```

AST · строки 13–19

```
15 Возвращает GamepadState.buttons == 0 && GamepadState.leftTrigger <= GamepadTriggerDeadzone && GamepadState.rightTrigger <= GamepadTriggerDeadzone && FMath::Abs(GamepadState.leftThumbstickX) <= GamepadLeftStickDeadzone && FMath::Abs(GamepadState.leftThumbstickY) <= GamepadLeftStickDeadzone && FMath::Abs(GamepadState.rightThumbstickX) <= GamepadRightStickDeadzone && FMath::Abs(GamepadState.rightThumbstickY) <= GamepadRightStickDeadzone
```

<a id="sym-612558"></a>

## UE::GameInput::HasDifferentAnalogInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 21 · function

```
bool UE::GameInput::HasDifferentAnalogInput(const GameInputGamepadState & CurrentGamepadState,const GameInputGamepadState & PreviousGamepadState)
```

AST · строки 21–26

```
23 Возвращает CurrentGamepadState.leftTrigger != PreviousGamepadState.leftTrigger || CurrentGamepadState.rightTrigger != PreviousGamepadState.rightTrigger || CurrentGamepadState.leftThumbstickX != PreviousGamepadState.leftThumbstickX || CurrentGamepadState.leftThumbstickY != PreviousGamepadState.leftThumbstickY || CurrentGamepadState.rightThumbstickX != PreviousGamepadState.rightThumbstickX || CurrentGamepadState.rightThumbstickY != PreviousGamepadState.rightThumbstickY
```

<a id="sym-612559"></a>

## UE::GameInput::GetGamepadButtonMap

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 31 · function

```
const TMap<uint32,FGamepadKeyNames::Type> & UE::GameInput::GetGamepadButtonMap()
```

Границы Ctags · строки 31–62

```
33 Объявляет — static const TMap<uint32, FGamepadKeyNames::Type> GamepadButtonMap { { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadA), FGamepadKeyNames::FaceButtonBottom }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadB), FGamepadKeyNames::FaceButtonRight }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadX), FGamepadKeyNames::FaceButtonLeft }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadY), FGamepadKeyNames::FaceButtonTop }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadLeftShoulder), FGamepadKeyNames::LeftShoulder }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadRightShoulder), FGamepadKeyNames::RightShoulder }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadMenu), FGamepadKeyNames::SpecialRight }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadView), FGamepadKeyNames::SpecialLeft }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadDPadUp), FGamepadKeyNames::DPadUp }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadDPadDown), FGamepadKeyNames::DPadDown }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadDPadLeft), FGamepadKeyNames::DPadLeft }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadDPadRight), FGamepadKeyNames::DPadRight }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadLeftThumbstick), FGamepadKeyNames::LeftThumb }, { static_cast<uint32>(GameInputGamepadButtons::GameInputGamepadRightThumbstick), FGamepadKeyNames::RightThumb }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_LeftTrigger), FGamepadKeyNames::LeftTriggerThreshold }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_RightTrigger), FGamepadKeyNames::RightTriggerThreshold }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_LeftStickUp), FGamepadKeyNames::LeftStickUp }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_LeftStickDown), FGamepadKeyNames::LeftStickDown }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_LeftStickLeft), FGamepadKeyNames::LeftStickLeft }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_LeftStickRight), FGamepadKeyNames::LeftStickRight }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_RightStickUp), FGamepadKeyNames::RightStickUp }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_RightStickDown), FGamepadKeyNames::RightStickDown }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_RightStickLeft), FGamepadKeyNames::RightStickLeft }, { static_cast<uint32>(EGameInputAuxButton::GamepadButtonAux_RightStickRight), FGamepadKeyNames::RightStickRight } };
61 Возвращает GamepadButtonMap
```

<a id="sym-612560"></a>

## FGameInputGamepadDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 65 · function

```
bool FGameInputGamepadDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 65–81

```
68 Объявляет — GameInputGamepadState GamepadState;
69 Если (!Params.Reading->GetGamepadState(&GamepadState))
71   Возвращает false
74 Объявляет — bool bRes = false;
77 Обновляет bRes операцией |= с ProcessGamepadButtonState(Params, GamepadState)
78 Операция — ++NumReadingsProcessedThisFrame
80 Возвращает bRes
```

<a id="sym-612561"></a>

## FGameInputGamepadDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 83 · function

```
bool FGameInputGamepadDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

AST · строки 83–120

```
86 Вызывает ensure (Params.Reading == nullptr)
88 Объявляет — const bool bProcessedAnyGamepadButtonsThisFrame = (NumReadingsProcessedThisFrame > 0);
91 Записывает в NumReadingsProcessedThisFrame значение 0
93 Если (!Params.PreviousReading)
95   Возвращает false
99 Объявляет — GameInputGamepadState GamepadState;
100 Если (!Params.PreviousReading->GetGamepadState(&GamepadState))
102   Возвращает false
105 Объявляет — bool bRes = false;
110 Обновляет bRes операцией |= с ProcessGamepadAnalogState(Params, GamepadState)
114 Если (!bProcessedAnyGamepadButtonsThisFrame)
116   Обновляет bRes операцией |= с ProcessGamepadButtonState(Params, GamepadState)
119 Возвращает bRes
```

<a id="sym-612562"></a>

## FGameInputGamepadDeviceProcessor::ProcessGamepadAnalogState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 122 · function

```
bool FGameInputGamepadDeviceProcessor::ProcessGamepadAnalogState(const FGameInputEventParams & Params,GameInputGamepadState & GamepadState)
```

AST с фрагментами · строки 122–210

```
124 Если (!Params.PlatformUserId.IsValid())
126   Возвращает false
130 Объявляет — const bool bIsEmptyReading = UE::GameInput::IsEmptyGamepadReading(GamepadState);
131 Объявляет — const bool bWasEmptyReading = UE::GameInput::IsEmptyGamepadReading(PreviousState);
132 Объявляет — const bool bHasDifferentAnalogInput = UE::GameInput::HasDifferentAnalogInput(GamepadState, PreviousState);
133 Если (bIsEmptyReading && bWasEmptyReading && !bHasDifferentAnalogInput)
135   Возвращает false
138 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::LeftAnalogX, GamepadState.leftThumbstickX, PreviousState.leftThumbstickX, UE::GameInput::GamepadLeftStickDeadzone)
139 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::LeftAnalogY, GamepadState.leftThumbstickY, PreviousState.leftThumbstickY, UE::GameInput::GamepadLeftStickDeadzone)
140 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::RightAnalogX, GamepadState.rightThumbstickX, PreviousState.rightThumbstickX, UE::GameInput::GamepadRightStickDeadzone)
141 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::RightAnalogY, GamepadState.rightThumbstickY, PreviousState.rightThumbstickY, UE::GameInput::GamepadRightStickDeadzone)
142 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::LeftTriggerAnalog, GamepadState.leftTrigger, PreviousState.leftTrigger, UE::GameInput::GamepadTriggerDeadzone)
143 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::RightTriggerAnalog, GamepadState.rightTrigger, PreviousState.rightTrigger, UE::GameInput::GamepadTriggerDeadzone)
146 Объявляет — uint32 AnalogButtonMask = 0u;
147 Если (GamepadState.leftTrigger > UE::GameInput::GamepadTriggerDeadzone)
149   Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_LeftTrigger
152 Если (GamepadState.rightTrigger > UE::GameInput::GamepadTriggerDeadzone)
154   Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_RightTrigger
158 Если (GamepadState.leftThumbstickY > UE::GameInput::GamepadLeftStickDeadzone)
160   Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_LeftStickUp
162 Иначе
162   Если (GamepadState.leftThumbstickY < -UE::GameInput::GamepadLeftStickDeadzone)
164     Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_LeftStickDown
166 Если (GamepadState.leftThumbstickX > UE::GameInput::GamepadLeftStickDeadzone)
168   Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_LeftStickRight
170 Иначе
170   Если (GamepadState.leftThumbstickX < -UE::GameInput::GamepadLeftStickDeadzone)
172     Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_LeftStickLeft
175 Если (GamepadState.rightThumbstickY > UE::GameInput::GamepadRightStickDeadzone)
177   Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_RightStickUp
179 Иначе
179   Если (GamepadState.rightThumbstickY < -UE::GameInput::GamepadRightStickDeadzone)
181     Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_RightStickDown
183 Если (GamepadState.rightThumbstickX > UE::GameInput::GamepadRightStickDeadzone)
185   Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_RightStickRight
187 Иначе
187   Если (GamepadState.rightThumbstickX < -UE::GameInput::GamepadRightStickDeadzone)
189     Обновляет AnalogButtonMask операцией |= с UE::GameInput::EGameInputAuxButton::GamepadButtonAux_RightStickLeft
193 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, AnalogButtonMask, OUT LastAnalogButtonHeldMask, RepeatTime, UE::GameInput::GetGamepadButtonMap(), MaxSupportedButtons)
199 Операция — ;
202 Записывает в PreviousState.leftTrigger значение GamepadState.leftTrigger
203 Записывает в PreviousState.rightTrigger значение GamepadState.rightTrigger
204 Записывает в PreviousState.leftThumbstickX значение GamepadState.leftThumbstickX
205 Записывает в PreviousState.leftThumbstickY значение GamepadState.leftThumbstickY
206 Записывает в PreviousState.rightThumbstickX значение GamepadState.rightThumbstickX
207 Записывает в PreviousState.rightThumbstickY значение GamepadState.rightThumbstickY
209 Возвращает true
```

<a id="sym-612563"></a>

## FGameInputGamepadDeviceProcessor::ProcessGamepadButtonState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 212 · function

```
bool FGameInputGamepadDeviceProcessor::ProcessGamepadButtonState(const FGameInputEventParams & Params,GameInputGamepadState & GamepadState)
```

AST с фрагментами · строки 212–245

```
214 Если (!Params.PlatformUserId.IsValid())
216   Возвращает false
221 Объявляет — const bool bIsEmptyReading = UE::GameInput::IsEmptyGamepadReading(GamepadState);
222 Объявляет — const bool bWasEmptyReading = UE::GameInput::IsEmptyGamepadReading(PreviousState);
223 Объявляет — const bool bHasDifferentAnalogInput = UE::GameInput::HasDifferentAnalogInput(GamepadState, PreviousState);
224 Если (bIsEmptyReading && bWasEmptyReading && !bHasDifferentAnalogInput && LastButtonHeldMask == 0)
226   Возвращает false
230 Объявляет — uint32 CurrentButtonHeldMask = (static_cast<uint32>(GamepadState.buttons) & UE::GameInput::GamingInputButtonMask);
232 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentButtonHeldMask, OUT LastButtonHeldMask, RepeatTime, UE::GameInput::GetGamepadButtonMap(), MaxSupportedButtons)
238 Операция — ;
242 Записывает в PreviousState.buttons значение GamepadState.buttons
244 Возвращает true
```

<a id="sym-612564"></a>

## FGameInputGamepadDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 247 · function

```
void FGameInputGamepadDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 247–287

```
251 Если (!Params.PlatformUserId.IsValid() || !Params.InputDeviceId.IsValid())
253   Завершает вызов без значения
257 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::LeftAnalogX, 0.0f, PreviousState.leftThumbstickX, UE::GameInput::GamepadLeftStickDeadzone)
258 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::LeftAnalogY, 0.0f, PreviousState.leftThumbstickY, UE::GameInput::GamepadLeftStickDeadzone)
259 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::RightAnalogX, 0.0f, PreviousState.rightThumbstickX, UE::GameInput::GamepadRightStickDeadzone)
260 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::RightAnalogY, 0.0f, PreviousState.rightThumbstickY, UE::GameInput::GamepadRightStickDeadzone)
261 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::LeftTriggerAnalog, 0.0f, PreviousState.leftTrigger, UE::GameInput::GamepadTriggerDeadzone)
262 Вызывает OnControllerAnalog(Params, FGamepadKeyNames::RightTriggerAnalog, 0.0f, PreviousState.rightTrigger, UE::GameInput::GamepadTriggerDeadzone)
267 Объявляет — uint32 CurrentButtonHeldMask = 0;
269 Вызывает EvaluateButtonStates( Params, CurrentButtonHeldMask, LastButtonHeldMask, RepeatTime, UE::GameInput::GetGamepadButtonMap(), MaxSupportedButtons)
278 Записывает в LastAnalogButtonHeldMask значение 0u
280 Цикл — for (uint32 i = 0; i < MaxSupportedButtons; i++)
282   Записывает в RepeatTime[i] значение 0.0
286 Вызывает FMemory::Memset(PreviousState, 0)
```

<a id="sym-612565"></a>

## FGameInputGamepadDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Gamepad.cpp, строка 289 · function

```
GameInputKind FGameInputGamepadDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 289–292

```
291 Возвращает GameInputKindGamepad
```

<a id="sym-612566"></a>

## FGameInputKeyboardDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 27 · function

```
bool FGameInputKeyboardDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 27–48

```
29 Объявляет — TSet<uint8> CurrentPressedKeys;
31 Объявляет — int32 KeyCount = Params.Reading->GetKeyCount();
32 Если (KeyCount > 0)
35   Объявляет — TArray<GameInputKeyState> KeyStates;
36   Вызывает KeyStates.AddUninitialized(KeyCount)
37   Объявляет — int32 ReadCount = Params.Reading->GetKeyState(KeyCount, KeyStates.GetData());
40   Перебор — for (GameInputKeyState KeyState : KeyStates)
42     Вызывает CurrentPressedKeys.Add(KeyState.virtualKey)
46 Вызывает UpdateUnifiedKeyboardState(Params, CurrentPressedKeys)
47 Возвращает true
```

<a id="sym-612567"></a>

## FGameInputKeyboardDeviceProcessor::UpdateUnifiedKeyboardState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 50 · function

```
void FGameInputKeyboardDeviceProcessor::UpdateUnifiedKeyboardState(const FGameInputEventParams & Params,TSet<uint8> & CurrentPressedKeys)
```

AST · строки 50–90

```
53 Объявляет — double CurrentTime = FPlatformTime::Seconds();
54 Перебор — for (uint8 KeyCode : CurrentPressedKeys)
56   Объявляет — bool bIsRepeat = LastPressedKeys.Contains(KeyCode);
57   Если (!bIsRepeat)
59     Вызывает KeyRepeatTime.Add(KeyCode, CurrentTime + GKeyboardRepeatInitialDelay)
60     Вызывает Params.MessageHandler->OnKeyDown(KeyCode, 0, false)
61     Вызывает UE_LOGF(LogGameInput, Verbose, "Key Press 0x%X", KeyCode)
63     Если (KeyCode == VK_CAPITAL)
65       Вызывает SetSimulatedCapsLock(!bSimulatedCapsLock)
66       Вызывает UE_LOGF(LogGameInput, Verbose, "Simulated caps lock is %ls", bSimulatedCapsLock ? TEXT("ON") : TEXT("OFF"))
69   Иначе
69     Если (CurrentTime > KeyRepeatTime[KeyCode])
71       Вызывает KeyRepeatTime.Add(KeyCode, CurrentTime + GKeyboardRepeatDelay)
72       Вызывает Params.MessageHandler->OnKeyDown(KeyCode, 0, true)
73       Вызывает UE_LOGF(LogGameInput, Verbose, "Key Press 0x%X (repeat)", KeyCode)
78 Перебор — for (uint8 KeyCode : LastPressedKeys)
80   Если (!CurrentPressedKeys.Contains(KeyCode))
82     Вызывает KeyRepeatTime.Remove(KeyCode)
83     Вызывает Params.MessageHandler->OnKeyUp(KeyCode, 0, false)
84     Вызывает UE_LOGF(LogGameInput, Verbose, "Key Release 0x%X", KeyCode)
89 Записывает в LastPressedKeys значение CurrentPressedKeys
```

<a id="sym-612568"></a>

## FGameInputKeyboardDeviceProcessor::IsKeyPressed

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 92 · function

```
bool FGameInputKeyboardDeviceProcessor::IsKeyPressed(uint8 VirtualKeyCode) const
```

Возвращает результат LastPressedKeys.Contains с аргументами VirtualKeyCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LastPressedKeys.Contains(VirtualKeyCode)
```

<a id="sym-612569"></a>

## FGameInputKeyboardDeviceProcessor::SetSimulatedCapsLock

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 97 · function

```
void FGameInputKeyboardDeviceProcessor::SetSimulatedCapsLock(bool bVal)
```

Выполняет присваивание bSimulatedCapsLock из bVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в bSimulatedCapsLock значение bVal
```

<a id="sym-612570"></a>

## FGameInputKeyboardDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 102 · function

```
void FGameInputKeyboardDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 102–106

```
104 Объявляет — TSet<uint8> NoPressedKeys;
105 Вызывает UpdateUnifiedKeyboardState(Params, NoPressedKeys)
```

<a id="sym-612571"></a>

## FGameInputKeyboardDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 108 · function

```
GameInputKind FGameInputKeyboardDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 108–111

```
110 Возвращает GameInputKindKeyboard
```

<a id="sym-612572"></a>

## FGameInputMouseDeviceProcessor::FGameInputMouseDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 156 · function

```
FGameInputMouseDeviceProcessor::FGameInputMouseDeviceProcessor(const TSharedPtr<class ICursor> & InCursor)
```

AST · строки 156–166

```
157 Инициализирует — : Cursor(InCursor) , LastMouseOffset(ForceInitToZero)
160 Вызывает FMemory::Memset(PreviousMouseState, 0)
162 Цикл — for (uint32 i = 0; i < MaxSupportedButtons; i++)
164   Записывает в RepeatTime[i] значение 0.0
```

<a id="sym-612573"></a>

## FGameInputMouseDeviceProcessor::CanProcessVirtualMouse

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 168 · function

```
bool FGameInputMouseDeviceProcessor::CanProcessVirtualMouse() const
```

AST · строки 168–176

```
171 Если (GAllowVirtualMouseInput == 0)
173   Возвращает false
175 Возвращает true
```

<a id="sym-612574"></a>

## FGameInputMouseDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 178 · function

```
bool FGameInputMouseDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 178–292

```
181 Объявляет — GameInputMouseState MouseState;
182 Если (!Params.Reading->GetMouseState(&MouseState))
184   Возвращает false
187 Объявляет — int32 LEGACY_VirtualMaxX = MAX_int32;
188 Объявляет — int32 LEGACY_VirtualMaxY = MAX_int32;
190 Объявляет — const GameInputDeviceInfo* DeviceInfo = Params.GetDeviceInfo();
191 Объявляет — const bool bIsVirtualMouse = DeviceInfo ? DeviceInfo->deviceFamily == GameInputFamilyVirtual : false;
193 Объявляет — const bool bHighPrecisionMouseMode = FSlateApplication::Get().IsUsingHighPrecisionMouseMovment();
195 Если (bIsVirtualMouse)
197   Если (!CanProcessVirtualMouse())
199     Возвращает false
204 Объявляет — float MouseDX, MouseDY = 0.0f;
206 Объявляет — int32 RawMouseDX = static_cast<int32>(MouseState.positionX) - static_cast<int32>(PreviousMouseState.positionX);
207 Объявляет — int32 RawMouseDY = static_cast<int32>(MouseState.positionY) - static_cast<int32>(PreviousMouseState.positionY);
209 Если (bHighPrecisionMouseMode)
211   Записывает в MouseDX значение static_cast<float>(RawMouseDX)
212   Записывает в MouseDY значение static_cast<float>(RawMouseDY)
214 Иначе
216   Записывает в MouseDX значение UE::Cursor::CalculateDeltaWithAcceleration(RawMouseDX, GMouseSensitivity)
217   Записывает в MouseDY значение UE::Cursor::CalculateDeltaWithAcceleration(RawMouseDY, GMouseSensitivity)
219 Если (MouseDX != 0 || MouseDY != 0)
221   Если (Cursor.IsValid())
223     Объявляет — FVector2D CursorPos = Cursor->GetPosition();
224     Обновляет CursorPos.X операцией += с MouseDX
225     Обновляет CursorPos.Y операцией += с MouseDY
226     Вызывает Cursor->SetPosition((int32)CursorPos.X, (int32)CursorPos.Y)
230   Обновляет LastMouseOffset.X операцией += с MouseDX
231   Обновляет LastMouseOffset.Y операцией += с MouseDY
233   Вызывает UE_LOGF(LogGameInput, VeryVerbose, "Device %ls (InputDeviceId = %d) - Mouse RawDX %d, RawDY %d, DX %0.2f, DY %.2f  %ls", *UE::GameInput::LexToString(Params.Device), Params.InputDeviceId.GetId(), RawMouseDX, RawMouseDY, MouseDX, MouseDY, bHighPrecisionMouseMode ? TEXT("(high precision)") : TEXT(""))
236   Вызывает Params.MessageHandler->OnRawMouseMove(RawMouseDX, RawMouseDY)
240 Объявляет — const float MouseWheelSpinFactor = 1 / 120.0f;
241 Объявляет — float MouseWheelDX = (float)(MouseState.wheelX - PreviousMouseState.wheelX);
242 Объявляет — float MouseWheelDY = (float)(MouseState.wheelY - PreviousMouseState.wheelY);
243 Если (MouseWheelDY != 0)
245   Вызывает UE_LOGF(LogGameInput, Verbose, "Device %ls (InputDeviceId = %d) - Mouse Wheel DY %.2f", *UE::GameInput::LexToString(Params.Device), Params.InputDeviceId.GetId(), MouseWheelDY)
246   Вызывает Params.MessageHandler->OnMouseWheel(MouseWheelDY * MouseWheelSpinFactor)
250 Объявляет — uint32 CurrentButtonHeldMask = (uint32)MouseState.buttons;
251 Объявляет — uint32 ActionMask = (LastButtonHeldMask ^ CurrentButtonHeldMask);
252 Объявляет — uint32 RepeatMask = (LastButtonHeldMask & CurrentButtonHeldMask);
253 Объявляет — double CurrentTime = FPlatformTime::Seconds();
255 Цикл — for (int ButtonIndex = 0; ButtonIndex < UE_ARRAY_COUNT(UE::GameInput::MouseButtonMappings); ButtonIndex++)
257   Объявляет — const uint32 GameInputButton = UE::GameInput::MouseButtonMappings[ButtonIndex].GameInputButton;
258   Если ((ActionMask & GameInputButton) == 0)
260     Переходит к следующей итерации — continue;
263   Объявляет — const EMouseButtons::Type MouseButton = UE::GameInput::MouseButtonMappings[ButtonIndex].MouseButton;
264   Если ((CurrentButtonHeldMask & GameInputButton) != 0)
266     Объявляет — const bool bHasDoubleClick = (GMouseDoubleClickDelay > 0) && (CurrentTime <= RepeatTime[ButtonIndex]) && (LastMouseOffset.SizeSquared() <= FMath::Square(GMouseDoubleClickArea));
267     Если (bHasDoubleClick)
269       Вызывает UE_LOGF(LogGameInput, Verbose, "Device %ls (DeviceIndex = %d) - %ls Double Click", *UE::GameInput::LexToString(Params.Device), Params.InputDeviceId.GetId(), UE::GameInput::GetMouseButtonName(MouseButton))
270       Вызывает Params.MessageHandler->OnMouseDoubleClick(nullptr, MouseButton)
272     Иначе
274       Вызывает UE_LOGF(LogGameInput, Verbose, "Device %ls (DeviceIndex = %d) - %ls Pressed", *UE::GameInput::LexToString(Params.Device), Params.InputDeviceId.GetId(), UE::GameInput::GetMouseButtonName(MouseButton))
275       Вызывает Params.MessageHandler->OnMouseDown(nullptr, MouseButton)
278     Записывает в RepeatTime[ButtonIndex] значение CurrentTime + GMouseDoubleClickDelay
279     Записывает в LastMouseOffset значение FVector2D::ZeroVector
281   Иначе
283     Вызывает UE_LOGF(LogGameInput, Verbose, "Device %ls (DeviceIndex = %d) - %ls Released", *UE::GameInput::LexToString(Params.Device), Params.InputDeviceId.GetId(), UE::GameInput::GetMouseButtonName(MouseButton))
284     Вызывает Params.MessageHandler->OnMouseUp(MouseButton)
288 Записывает в PreviousMouseState значение MouseState
289 Записывает в LastButtonHeldMask значение CurrentButtonHeldMask
291 Возвращает true
```

<a id="sym-612575"></a>

## FGameInputMouseDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 294 · function

```
void FGameInputMouseDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 294–317

```
297 Цикл — for (int32 ButtonIndex = 0; ButtonIndex < UE_ARRAY_COUNT(UE::GameInput::MouseButtonMappings); ButtonIndex++)
299   Объявляет — uint32 GameInputButton = UE::GameInput::MouseButtonMappings[ButtonIndex].GameInputButton;
300   Если ((GameInputButton & LastButtonHeldMask) != 0)
302     Объявляет — EMouseButtons::Type MouseButton = UE::GameInput::MouseButtonMappings[ButtonIndex].MouseButton;
303     Вызывает UE_LOGF(LogGameInput, Verbose, "Device %ls (InputDeviceId = %d) - %ls Released (via ClearState)", *UE::GameInput::LexToString(Params.Device), Params.InputDeviceId.GetId(), UE::GameInput::GetMouseButtonName(MouseButton))
304     Вызывает Params.MessageHandler->OnMouseUp(MouseButton)
309 Цикл — for (uint32 i = 0; i < MaxSupportedButtons; i++)
311   Записывает в RepeatTime[i] значение 0.0
315 Записывает в LastMouseOffset значение FVector2D::ZeroVector
316 Вызывает FMemory::Memset(PreviousMouseState, 0)
```

<a id="sym-612576"></a>

## FGameInputMouseDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_KeyboardMouse.cpp, строка 319 · function

```
GameInputKind FGameInputMouseDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 319–322

```
321 Возвращает GameInputKindMouse
```

<a id="sym-612577"></a>

## UE::GameInput::GetRacingWheelButtonMap

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 16 · function

```
const TMap<uint32,FGamepadKeyNames::Type> & UE::GameInput::GetRacingWheelButtonMap()
```

Границы Ctags · строки 16–32

```
18 Объявляет — static const TMap<uint32, FGamepadKeyNames::Type> RacingWheelButtonMap { { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelNone), FGameInputKeys::RacingWheel_None.GetFName() }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelMenu), FGameInputKeys::RacingWheel_Menu.GetFName() }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelView), FGameInputKeys::RacingWheel_View.GetFName() }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelPreviousGear), FGameInputKeys::RacingWheel_PreviousGear.GetFName() }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelNextGear), FGameInputKeys::RacingWheel_NextGear.GetFName() }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelDpadUp), FGamepadKeyNames::DPadUp }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelDpadDown), FGamepadKeyNames::DPadDown }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelDpadLeft), FGamepadKeyNames::DPadLeft }, { static_cast<uint32>(GameInputRacingWheelButtons::GameInputRacingWheelDpadRight), FGamepadKeyNames::DPadRight }, };
31 Возвращает RacingWheelButtonMap
```

<a id="sym-612578"></a>

## FGameInputRacingWheelProcessor::FGameInputRacingWheelProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 35 · function

```
FGameInputRacingWheelProcessor::FGameInputRacingWheelProcessor()
```

AST · строки 35–41

```
36 Инициализирует — : IGameInputDeviceProcessor()
38 Записывает в NumReadingsProcessedThisFrame значение 0
39 Вызывает FMemory::Memset(PreviousState, 0)
40 Вызывает FMemory::Memset(RepeatTime, 0)
```

<a id="sym-612579"></a>

## FGameInputRacingWheelProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 43 · function

```
bool FGameInputRacingWheelProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 43–65

```
45 Объявляет — bool bRes = false;
48 Если (!Params.PlatformUserId.IsValid() || !Params.Reading)
50   Возвращает bRes
53 Объявляет — GameInputRacingWheelState WheelState;
54 Если (!Params.Reading->GetRacingWheelState(&WheelState))
56   Возвращает bRes
60 Обновляет bRes операцией |= с ProcessWheelButtonState(Params, WheelState)
62 Операция — ++NumReadingsProcessedThisFrame
64 Возвращает bRes
```

<a id="sym-612580"></a>

## FGameInputRacingWheelProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 67 · function

```
bool FGameInputRacingWheelProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

AST · строки 67–97

```
69 Объявляет — bool bRes = false;
72 Объявляет — const bool bHasProcessedAnyButtonsThisFrame = NumReadingsProcessedThisFrame > 0;
73 Записывает в NumReadingsProcessedThisFrame значение 0
76 Если (!Params.PlatformUserId.IsValid() || !Params.PreviousReading)
78   Возвращает bRes
83 Объявляет — GameInputRacingWheelState WheelState;
84 Если (!Params.PreviousReading->GetRacingWheelState(&WheelState))
86   Возвращает bRes
89 Если (!bHasProcessedAnyButtonsThisFrame)
91   Обновляет bRes операцией |= с ProcessWheelButtonState(Params, WheelState)
94 Обновляет bRes операцией |= с ProcessWheelAnalogState(Params, WheelState)
96 Возвращает bRes
```

<a id="sym-612581"></a>

## FGameInputRacingWheelProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 99 · function

```
void FGameInputRacingWheelProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 99–118

```
102 Если (!Params.PlatformUserId.IsValid())
104   Завершает вызов без значения
108 Объявляет — GameInputRacingWheelState ZeroValueState = {};
109 Вызывает FMemory::Memset(ZeroValueState, 0)
111 Вызывает ProcessWheelButtonState(Params, ZeroValueState)
112 Вызывает ProcessWheelAnalogState(Params, ZeroValueState)
115 Записывает в NumReadingsProcessedThisFrame значение 0
116 Вызывает FMemory::Memset(PreviousState, 0)
117 Вызывает FMemory::Memset(RepeatTime, 0)
```

<a id="sym-612582"></a>

## UE::GameInput::HasDifferentWheelAnalogInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 122 · function

```
bool UE::GameInput::HasDifferentWheelAnalogInput(const GameInputRacingWheelState & CurrentState,const GameInputRacingWheelState & PreviousState)
```

AST · строки 122–131

```
125 Возвращает CurrentState.wheel != PreviousState.wheel || CurrentState.throttle != PreviousState.throttle || CurrentState.brake != PreviousState.brake || CurrentState.clutch != PreviousState.clutch || CurrentState.handbrake != PreviousState.handbrake
```

<a id="sym-612583"></a>

## FGameInputRacingWheelProcessor::GetRacingWheelDeadzone

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 134 · function

```
const float FGameInputRacingWheelProcessor::GetRacingWheelDeadzone()
```

AST · строки 134–143

```
137 Если (const UGameInputPlatformSettings* Settings = UGameInputPlatformSettings::Get())
139   Возвращает Settings->RacingWheelDeadzone
142 Возвращает UGameInputPlatformSettings::DefaultRacingWheelDeadzone
```

<a id="sym-612584"></a>

## FGameInputRacingWheelProcessor::ProcessWheelAnalogState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 145 · function

```
bool FGameInputRacingWheelProcessor::ProcessWheelAnalogState(const FGameInputEventParams & Params,GameInputRacingWheelState & CurrentWheelState)
```

AST · строки 145–179

```
148 Объявляет — const float Deadzone = GetRacingWheelDeadzone();
151 Объявляет — const bool bHasDifferentAnalogInput = UE::GameInput::HasDifferentWheelAnalogInput(CurrentWheelState, PreviousState);
152 Если (!bHasDifferentAnalogInput)
154   Возвращает false
157 Вызывает OnControllerAnalog(Params, FGameInputKeys::RacingWheel_Brake.GetFName(), CurrentWheelState.brake, PreviousState.brake, Deadzone)
158 Вызывает OnControllerAnalog(Params, FGameInputKeys::RacingWheel_Clutch.GetFName(), CurrentWheelState.clutch, PreviousState.clutch, Deadzone)
159 Вызывает OnControllerAnalog(Params, FGameInputKeys::RacingWheel_Handbrake.GetFName(), CurrentWheelState.handbrake, PreviousState.handbrake, Deadzone)
160 Вызывает OnControllerAnalog(Params, FGameInputKeys::RacingWheel_Throttle.GetFName(), CurrentWheelState.throttle, PreviousState.throttle, Deadzone)
161 Вызывает OnControllerAnalog(Params, FGameInputKeys::RacingWheel_Wheel.GetFName(), CurrentWheelState.wheel, PreviousState.wheel, Deadzone)
164 Вызывает OnControllerAnalog(Params, FGameInputKeys::RacingWheel_PatternShifterGear.GetFName(), static_cast<float>(CurrentWheelState.patternShifterGear), static_cast<float>(PreviousState.patternShifterGear), Deadzone)
171 Записывает в PreviousState.brake значение CurrentWheelState.brake
172 Записывает в PreviousState.clutch значение CurrentWheelState.clutch
173 Записывает в PreviousState.handbrake значение CurrentWheelState.handbrake
174 Записывает в PreviousState.throttle значение CurrentWheelState.throttle
175 Записывает в PreviousState.wheel значение CurrentWheelState.wheel
176 Записывает в PreviousState.patternShifterGear значение CurrentWheelState.patternShifterGear
178 Возвращает true
```

<a id="sym-612585"></a>

## FGameInputRacingWheelProcessor::ProcessWheelButtonState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 181 · function

```
bool FGameInputRacingWheelProcessor::ProcessWheelButtonState(const FGameInputEventParams & Params,GameInputRacingWheelState & CurrentWheelState)
```

AST с фрагментами · строки 181–207

```
185 Если (CurrentWheelState.buttons == 0 && PreviousState.buttons == 0)
187   Возвращает false
191 Объявляет — const uint32 CurrentButtonHeldMask = static_cast<uint32>(CurrentWheelState.buttons);
193 Объявляет — uint32 LastButtonHeldMask = static_cast<uint32>(PreviousState.buttons);
195 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentButtonHeldMask, OUT LastButtonHeldMask, RepeatTime, UE::GameInput::GetRacingWheelButtonMap(), MaxSupportedButtons)
201 Операция — ;
204 Записывает в PreviousState.buttons значение CurrentWheelState.buttons
206 Возвращает true
```

<a id="sym-612586"></a>

## FGameInputRacingWheelProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_RacingWheel.cpp, строка 209 · function

```
GameInputKind FGameInputRacingWheelProcessor::GetSupportedReadingKind() const
```

AST · строки 209–212

```
211 Возвращает GameInputKindRacingWheel
```

<a id="sym-612587"></a>

## FGameInputRawDeviceProcessor::RawValueToFloatTrigger

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 14 · function

```
float FGameInputRawDeviceProcessor::RawValueToFloatTrigger(const uint8 RawValue) const
```

AST · строки 14–18

```
17 Возвращает (static_cast<float>(RawValue) / 255.f)
```

<a id="sym-612588"></a>

## FGameInputRawDeviceProcessor::RawValueNibbleValueToFloat

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 20 · function

```
float FGameInputRawDeviceProcessor::RawValueNibbleValueToFloat(const uint8 RawValue,const float Scale) const
```

AST · строки 20–23

```
22 Возвращает (static_cast<float>(RawValue) / Scale)
```

<a id="sym-612589"></a>

## FGameInputRawDeviceProcessor::RawValueToFloatAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 25 · function

```
const float FGameInputRawDeviceProcessor::RawValueToFloatAnalog(uint8 RawValue,const uint8 DeadZone) const
```

AST · строки 25–45

```
33 Объявляет — const int32 MaxOffset = FMath::Abs(RawValue - 128);
37 Если (MaxOffset <= DeadZone)
39   Записывает в RawValue значение 128
44 Возвращает ((static_cast<float>(RawValue) * (2.f / 255.f)) - 1.f)
```

<a id="sym-612590"></a>

## FGameInputRawDeviceProcessor::ReadCurrentRawInputState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 48 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const GameInputRawDeviceReportInfo * FGameInputRawDeviceProcessor::ReadCurrentRawInputState(const FGameInputEventParams & Params,IGameInputReading * ReadingToUse)
```

Возвращает результат Internal_AttemptToReadCurrentRawInputState с аргументами Params, ReadingToUse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Internal_AttemptToReadCurrentRawInputState(Params, ReadingToUse)
```

<a id="sym-612591"></a>

## FGameInputRawDeviceProcessor::Internal_AttemptToReadCurrentRawInputState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 54 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const GameInputRawDeviceReportInfo * FGameInputRawDeviceProcessor::Internal_AttemptToReadCurrentRawInputState(const FGameInputEventParams & Params,IGameInputReading * ReadingToUse)
```

AST · строки 54–101

```
58 Ветка препроцессора — #if GAMEINPUT_API_VERSION <= 0
60   Если (!ReadingToUse)
62     Вызывает UE_LOGF(LogGameInput, Error, "[ReadCurrentRawInputState] Cannot read raw input state, ReadingToUse was null (Device %ls) ", *UE::GameInput::LexToString(Params.Device))
63     Возвращает nullptr
66   Объявляет — TComPtr<IGameInputRawDeviceReport> RawReport;
67   Объявляет — const bool bSuccessfulReading = ReadingToUse->GetRawReport(&RawReport);
68   Если (!bSuccessfulReading)
70     Вызывает UE_LOGF(LogGameInput, Error, "[ReadCurrentRawInputState] Unsuccessful reading of raw input report! (GetRawReport failed) (Device %ls) ", *UE::GameInput::LexToString(Params.Device))
71     Возвращает nullptr
74   Объявляет — const int32 RawRepDataSize = RawReport->GetRawDataSize();
77   Вызывает CurrentRawData.Reset()
78   Вызывает CurrentRawData.AddZeroed(RawRepDataSize)
81   Если (PreviousRawData.Num() < RawRepDataSize)
83     Вызывает PreviousRawData.AddZeroed(RawRepDataSize - PreviousRawData.Num())
87   Объявляет — const int32 NumReadBytes = RawReport->GetRawData(RawReport->GetRawDataSize(), CurrentRawData.GetData());
89   Объявляет — const GameInputRawDeviceReportInfo* RawReportInfo = RawReport->GetReportInfo();
90   Если (!RawReportInfo)
92     Вызывает UE_LOGF(LogGameInput, Warning, "[ProcessRawReport] Unsuccessful reading of raw input report! (GameInputRawDeviceReportInfo is null) (Device %ls) ", *UE::GameInput::LexToString(Params.Device))
95   Возвращает RawReportInfo
97   Ветка препроцессора — #else
98     Вызывает ensureAlwaysMsgf(false, TEXT("Internal_AttemptToReadCurrentRawInputState should only be called for Game Input library version 0"))
99     Возвращает nullptr
```

<a id="sym-612592"></a>

## FGameInputRawDeviceProcessor::ReadCurrentRawInputStateInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 103 · function

```
GameInputRawDeviceReportInfo FGameInputRawDeviceProcessor::ReadCurrentRawInputStateInfo(const FGameInputEventParams & Params,IGameInputReading * ReadingToUse)
```

AST · строки 103–153

```
105 Объявляет — GameInputRawDeviceReportInfo RawReportInfo = {};
107 Ветка препроцессора — #if GAMEINPUT_API_VERSION >= 3
108   Если (!ReadingToUse)
110     Вызывает UE_LOGF(LogGameInput, Error, "[ReadCurrentRawInputState] Cannot read raw input state, ReadingToUse was null (Device %ls) ", *UE::GameInput::LexToString(Params.Device))
111     Возвращает RawReportInfo
114   Объявляет — TComPtr<IGameInputRawDeviceReport> RawReport;
115   Объявляет — const bool bSuccessfulReading = ReadingToUse->GetRawReport(&RawReport);
116   Если (!bSuccessfulReading)
118     Вызывает UE_LOGF(LogGameInput, Error, "[ReadCurrentRawInputState] Unsuccessful reading of raw input report! (GetRawReport failed) (Device %ls) ", *UE::GameInput::LexToString(Params.Device))
119     Возвращает RawReportInfo
122   Объявляет — const int32 RawRepDataSize = RawReport->GetRawDataSize();
125   Вызывает CurrentRawData.Reset()
126   Вызывает CurrentRawData.AddZeroed(RawRepDataSize)
129   Если (PreviousRawData.Num() < RawRepDataSize)
131     Вызывает PreviousRawData.AddZeroed(RawRepDataSize - PreviousRawData.Num())
135   Объявляет — const int32 NumReadBytes = RawReport->GetRawData(RawReport->GetRawDataSize(), CurrentRawData.GetData());
137   Вызывает RawReport->GetReportInfo(&RawReportInfo)
139   Ветка препроцессора — #elif GAMEINPUT_API_VERSION <= 0
143     Если (const GameInputRawDeviceReportInfo* InfoPtr = Internal_AttemptToReadCurrentRawInputState(Params, ReadingToUse))
145       Записывает в RawReportInfo значение *InfoPtr
148     Ветка препроцессора — #else
149       Вызывает UE_LOGF(LogGameInput, Error, "A GameInput version of 3+ is required for raw device support. (Device %ls) ", *UE::GameInput::LexToString(Params.Device))
152 Возвращает RawReportInfo
```

<a id="sym-612593"></a>

## FGameInputRawDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 155 · function

```
bool FGameInputRawDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 155–195

```
157 Объявляет — bool bRes = false;
160 Если (!Params.PlatformUserId.IsValid())
162   Возвращает bRes
165 Объявляет — const FGameInputDeviceConfiguration* DeviceConfig = GetDefault<UGameInputDeveloperSettings>()->FindDeviceConfiguration(Params.GetDeviceInfo());
168 Если (!DeviceConfig)
170   Вызывает UE_LOGF(LogGameInput, Verbose, "[ProcessRawReport] (Device %ls) Does not have a valid FGameInputDeviceConfiguration in the UGameInputDeveloperSettings. We can't process Raw Input without it. Exiting.", *UE::GameInput::LexToString(Params.Device))
171   Возвращает bRes
175 Если (!DeviceConfig->bProcessRawReportData)
177   Возвращает bRes
181 Объявляет — const GameInputRawDeviceReportInfo RawReportInfo = ReadCurrentRawInputStateInfo(Params, Params.Reading);
184 Если (RawReportInfo.id == DeviceConfig->RawReportReadingId)
187   Объявляет — constexpr bool bShouldProcessButtons = true;
188   Объявляет — constexpr bool bShouldProcessAnalog = false;
189   Обновляет bRes операцией |= с ProcessAllRawValues(Params, DeviceConfig, bShouldProcessButtons, bShouldProcessAnalog)
191   Операция — ++NumReadingsProcessedThisFrame
194 Возвращает bRes
```

<a id="sym-612594"></a>

## FGameInputRawDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 198 · function

```
bool FGameInputRawDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

AST · строки 198–248

```
200 Объявляет — bool bRes = false;
202 Объявляет — const bool bProcessedAnyGamepadButtonsThisFrame = (NumReadingsProcessedThisFrame > 0);
205 Записывает в NumReadingsProcessedThisFrame значение 0
208 Если (!Params.PlatformUserId.IsValid())
210   Возвращает bRes
213 Объявляет — const FGameInputDeviceConfiguration* DeviceConfig = GetDefault<UGameInputDeveloperSettings>()->FindDeviceConfiguration(Params.GetDeviceInfo());
216 Если (!DeviceConfig)
218   Вызывает UE_LOGF(LogGameInput, Verbose, "[ProcessRawReport] (Device %ls) Does not have a valid FGameInputDeviceConfiguration in the UGameInputDeveloperSettings. We can't process Raw Input without it. Exiting.", *UE::GameInput::LexToString(Params.Device))
219   Возвращает bRes
223 Вызывает ensure(Params.Reading == nullptr)
225 Если (!Params.PreviousReading)
227   Возвращает bRes
231 Объявляет — const GameInputRawDeviceReportInfo RawReportInfo = ReadCurrentRawInputStateInfo(Params, Params.PreviousReading);
234 Если (RawReportInfo.id == DeviceConfig->RawReportReadingId)
237   Объявляет — constexpr bool bShouldPorcessAnalog = true;
239   Объявляет — const bool bNeedToProcessButtons = !bProcessedAnyGamepadButtonsThisFrame;
241   Обновляет bRes операцией |= с ProcessAllRawValues(Params, DeviceConfig, bNeedToProcessButtons, bShouldPorcessAnalog)
245 Записывает в PreviousRawData значение CurrentRawData
247 Возвращает bRes
```

<a id="sym-612595"></a>

## FGameInputRawDeviceProcessor::ProcessAllRawValues

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 250 · function

```
bool FGameInputRawDeviceProcessor::ProcessAllRawValues(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * DeviceConfig,const bool bShouldProcessButtons,const bool bShouldProcessAnalog)
```

AST · строки 250–316

```
252 Вызывает ensure(CurrentRawData.Num() <= PreviousRawData.Num())
254 Вызывает ensure(Params.PlatformUserId.IsValid())
256 Объявляет — bool bRes = false;
258 Цикл — for (int32 i = 0; i < CurrentRawData.Num(); ++i)
260   Объявляет — const uint8 Val = CurrentRawData[i];
262   Если (const FGameInputRawDeviceReportData* AxisData = DeviceConfig->RawReportMappingData.Find(i))
264     Если (AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsButtonBitmask)
266       Если (bShouldProcessButtons)
268         Обновляет bRes операцией |= с ProcessRawInputValueAsBitmask(Params, i, AxisData)
271     Иначе
271       Если (AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsPackedAxisPair)
274         Если (bShouldProcessAnalog && i == AxisData->HigherBitAxisIndex)
276           Вызывает ProcessRawInputValueAsAanalogPaired(Params, AxisData)
279       Иначе
279         Если (AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsPackedAxisUint8)
281           Если (AxisData->bTreatValuesAsAnalog && bShouldProcessAnalog || (!AxisData->bTreatValuesAsAnalog && bShouldProcessButtons))
283             Обновляет bRes операцией |= с ProcessRawInputValuePackedUInt8(Params, i, AxisData)
287         Иначе
287           Если (AxisData->KeyName.IsValid())
290             Если (AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsButton)
292               Если (bShouldProcessButtons)
294                 Обновляет bRes операцией |= с ProcessRawInputValueAsButton(Params, i, AxisData)
298             Иначе
298               Если (bShouldProcessAnalog)
300                 Обновляет bRes операцией |= с ProcessRawInputValueAsAanalog(Params, i, AxisData)
303           Иначе
306             Вызывает UE_LOGF(LogGameInput, Warning, "[ProcessRawReport] Invalid key name for raw report axis at index %d with value of %u (Device %ls)", i, Val, *UE::GameInput::LexToString(Params.Device))
309   Иначе
309     Если (Val > 0)
311       Вызывает UE_LOGF(LogGameInput, VeryVerbose, "[ProcessRawReport] (Device %ls) No raw device report config for axis '%d' with value of %u", *UE::GameInput::LexToString(Params.Device), i, Val)
315 Возвращает bRes
```

<a id="sym-612596"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsBitmask

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 318 · function

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsBitmask(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

AST с фрагментами · строки 318–352

```
320 Вызывает check(AxisData && AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsButtonBitmask)
322 Объявляет — const uint8 Val = CurrentRawData[RawValueIndex];
323 Объявляет — const uint8 PrevVal = PreviousRawData[RawValueIndex];
326 Объявляет — FPerRawInputIndexData& IndexData = RawInputIndexDataMap.FindOrAdd(RawValueIndex);
328 Если (IndexData.KeyNameMap.IsEmpty())
332   Перебор — for (const TPair<int32, FName>& MappingPair : AxisData->ButtonBitMaskMappings)
334     Вызывает IndexData.KeyNameMap.Add({ 1 << MappingPair.Key, MappingPair.Value })
338 Объявляет — const uint32 CurrentValue32 = static_cast<uint32>(Val);
339 Объявляет — uint32 PreviousValue32 = static_cast<uint32>(PrevVal);
342 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentValue32, OUT PreviousValue32, IndexData.RepeatTime, IndexData.KeyNameMap, FPerRawInputIndexData::MaxSupportedButtons)
348 Операция — ;
351 Возвращает Val != 0
```

<a id="sym-612597"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsButton

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 354 · function

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsButton(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

AST с фрагментами · строки 354–383

```
356 Вызывает check(AxisData && AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsButton)
358 Объявляет — const uint8 Val = CurrentRawData[RawValueIndex];
359 Объявляет — const uint8 PrevVal = PreviousRawData[RawValueIndex];
362 Объявляет — const uint32 CurrentValue32 = FMath::Clamp<uint32>(static_cast<uint32>(Val), 0, 1);
363 Объявляет — uint32 PreviousValue32 = FMath::Clamp<uint32>(static_cast<uint32>(PrevVal), 0, 1);
366 Объявляет — FPerRawInputIndexData& IndexData = RawInputIndexDataMap.FindOrAdd(RawValueIndex);
367 Если (IndexData.KeyNameMap.IsEmpty())
369   Вызывает IndexData.KeyNameMap.Add(1, AxisData->KeyName)
373 Фрагмент с неоднозначным синтаксисом — EvaluateButtonStates( Params, CurrentValue32, OUT PreviousValue32, IndexData.RepeatTime, IndexData.KeyNameMap, /* maxSupportedButtons */ 1); // If this value is non-zero then we had a reading return Val !=
382 Операция — 0
```

<a id="sym-612598"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalog

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 385 · function

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalog(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

AST · строки 385–412

```
387 Вызывает check(AxisData)
389 Объявляет — const uint8 Val = CurrentRawData[RawValueIndex];
390 Объявляет — const uint8 PrevVal = PreviousRawData[RawValueIndex];
392 Объявляет — const float CurrentValueFloat = AxisData->Scalar * (AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsTrigger ? RawValueToFloatTrigger(Val) : RawValueToFloatAnalog(Val, AxisData->AnalogDeadzone));
393 Объявляет — const float PreviousValueFloat = AxisData->Scalar * (AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsTrigger ? RawValueToFloatTrigger(PrevVal) : RawValueToFloatAnalog(PrevVal, AxisData->AnalogDeadzone));
396 Если (!FKey(AxisData->KeyName).IsValid())
398   Вызывает UE_LOGF(LogGameInput, Error, "Attempting to report an invalid key name '%ls' (Device %ls) ", *AxisData->KeyName.ToString(), *UE::GameInput::LexToString(Params.Device))
399   Возвращает false
402 Вызывает OnControllerAnalog( Params, AxisData->KeyName, CurrentValueFloat, PreviousValueFloat, UE::GameInput::GamepadLeftStickDeadzone, /* bShouldSetDeviceScope = */!AxisData->bIgnoreAnalogInputDeviceScopeForThisRawReport)
411 Возвращает CurrentValueFloat != 0.0f
```

<a id="sym-612599"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalogPaired

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 414 · function

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalogPaired(const FGameInputEventParams & Params,const FGameInputRawDeviceReportData * AxisData)
```

AST · строки 414–448

```
416 Вызывает check(AxisData)
418 Если (!CurrentRawData.IsValidIndex(AxisData->LowerBitAxisIndex) || !CurrentRawData.IsValidIndex(AxisData->HigherBitAxisIndex))
420   Возвращает false
424 Объявляет — const uint8 CurrentLowerVal = CurrentRawData[AxisData->LowerBitAxisIndex];
425 Объявляет — const uint8 CurrentHigherVal = CurrentRawData[AxisData->HigherBitAxisIndex];
429 Объявляет — const int16 CurrentPackedVal = (int16)((CurrentHigherVal << 8) | CurrentLowerVal);
430 Объявляет — const float CurrentValueFloat = (static_cast<float>(CurrentPackedVal) / 32767.f);
433 Объявляет — const uint8 PreviousLowerVal = PreviousRawData[AxisData->LowerBitAxisIndex];
434 Объявляет — const uint8 PreviousHigherVal = PreviousRawData[AxisData->HigherBitAxisIndex];
436 Объявляет — const int16 PreviousPackedVal = (int16)((PreviousHigherVal << 8) | PreviousLowerVal);
437 Объявляет — const float PreviousValueFloat = (static_cast<float>(PreviousPackedVal) / 32767.f);
439 Если (!AxisData->KeyName.IsValid())
441   Возвращает false
444 Вызывает OnControllerAnalog(Params, AxisData->KeyName, CurrentValueFloat, PreviousValueFloat, UE::GameInput::GamepadLeftStickDeadzone)
447 Возвращает CurrentValueFloat != 0.0f
```

<a id="sym-612600"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValuePackedUInt8

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 450 · function

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValuePackedUInt8(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

AST · строки 450–486

```
452 Вызывает check(AxisData && AxisData->TranslationBehavior == ERawDeviceReportTranslationBehavior::TreatAsPackedAxisUint8)
455 Объявляет — const uint8 CurrentLowerBitValues = CurrentRawData[RawValueIndex] & 0x0F;
456 Объявляет — const uint8 PreviousLowerBitValues = PreviousRawData[RawValueIndex] & 0x0F;
459 Объявляет — const uint8 CurrentUpperBitValues = CurrentRawData[RawValueIndex] >> 4;
460 Объявляет — const uint8 PreviousUpperBitValues = PreviousRawData[RawValueIndex] >> 4;
463 Объявляет — FPerRawInputIndexData& IndexData = RawInputIndexDataMap.FindOrAdd(RawValueIndex);
466 Если (AxisData->bTreatValuesAsAnalog)
468   Вызывает EvaluatePackedUInt8ButtonChordsAsAnalog(Params, CurrentLowerBitValues, PreviousLowerBitValues, AxisData->LowerBitKeys)
469   Вызывает EvaluatePackedUInt8ButtonChordsAsAnalog(Params, CurrentUpperBitValues, PreviousUpperBitValues, AxisData->UpperBitKeys)
472 Иначе
474   Объявляет — static constexpr int32 LowerBitsRepeatTimeIndex = 0;
475   Объявляет — static constexpr int32 UpperBitsRepeatTimeIndex = 1;
480   Вызывает EvaluatePackedUInt8ButtonChordsAsButtonEvents(Params, !!CurrentLowerBitValues, !!PreviousLowerBitValues, &IndexData.RepeatTime[LowerBitsRepeatTimeIndex], AxisData->LowerBitKeys)
481   Вызывает EvaluatePackedUInt8ButtonChordsAsButtonEvents(Params, !!CurrentUpperBitValues, !!PreviousUpperBitValues, &IndexData.RepeatTime[UpperBitsRepeatTimeIndex], AxisData->UpperBitKeys)
485 Возвращает CurrentLowerBitValues != 0 || CurrentUpperBitValues != 0
```

<a id="sym-612601"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 488 · function

```
void FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsAnalog(const FGameInputEventParams & Params,const uint8 CurrentValue,const uint8 PreviousValue,const TArray<FGamepadKeyNames::Type> & ButtonNames)
```

AST с фрагментами · строки 488–529

```
495 Если (!Params.PlatformUserId.IsValid())
497   Вызывает UE_LOGF(LogGameInput, Verbose, "Attempting to evaluate button states with an invalid platform user id of '%d'. The button messages will not be sent.", Params.PlatformUserId.GetInternalId())
498   Завершает вызов без значения
501 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
503 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope( nullptr, UE::GameInput::GetDeviceScopeClassName(), DeviceMapper.GetUserIndexForPlatformUser(Params.PlatformUserId), FString(UE::GameInput::GetHardwareDeviceIdentifierName(Params.Device)));
509 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CurrentValue != PreviousValue)
513 Объявляет — const float CurrentValueFloat = RawValueNibbleValueToFloat(CurrentValue);
516 Перебор — for (const FGamepadKeyNames::Type& KeyName : ButtonNames)
518   Если (!FKey(KeyName).IsValid())
520     Переходит к следующей итерации — continue;
523   Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsAnalog] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Value %.3f", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString(), CurrentValueFloat)
526   Вызывает Params.MessageHandler->OnControllerAnalog(KeyName, Params.PlatformUserId, Params.InputDeviceId, CurrentValueFloat)
```

<a id="sym-612602"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 531 · function

```
void FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents(const FGameInputEventParams & Params,const uint8 CurrentValue,const uint8 PreviousValue,double * RepeatTime,const TArray<FGamepadKeyNames::Type> & ButtonNames)
```

AST с фрагментами · строки 531–619

```
539 Если (!Params.PlatformUserId.IsValid())
541   Вызывает UE_LOGF(LogGameInput, Verbose, "Attempting to evaluate button states with an invalid platform user id of '%d'. The button messages will not be sent.", Params.PlatformUserId.GetInternalId())
542   Завершает вызов без значения
545 Если (!RepeatTime)
547   Вызывает UE_LOGF(LogGameInput, Error, "[IGameInputDeviceProcessor::EvaluateButtonStates] Invalid RepeatTime array given to evaluate button states!")
548   Завершает вызов без значения
551 Если (ButtonNames.IsEmpty())
553   Завершает вызов без значения
556 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
558 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FInputDeviceScope InputScope(nullptr, FName("GameInput"), DeviceMapper.GetUserIndexForPlatformUser(Params.PlatformUserId), FString(UE::GameInput::GetHardwareDeviceIdentifierName(Params.Device)));
560 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS auto ForEachValidKey = [&ButtonNames](TFunction<void(const FGamepadKeyNames::Type&)>&& Predicate) { for (const FGamepadKeyNames::Type& KeyName : ButtonNames) { if (!FKey(KeyName).IsValid()) { continue; } Predicate(KeyName); } };
575 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
578 Если (CurrentValue != PreviousValue)
580   Если (CurrentValue)
582     Вызывает ForEachValidKey([&Params](const FGamepadKeyNames::Type& KeyName) { UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString()); Params.MessageHandler->OnControllerButtonPressed(KeyName, Params.PlatformUserId, Params.InputDeviceId, false); })
590     Записывает в *RepeatTime значение CurrentTime + InitialButtonRepeatDelay
592   Иначе
594     Вызывает ForEachValidKey([&Params](const FGamepadKeyNames::Type& KeyName) { UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Released", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString()); Params.MessageHandler->OnControllerButtonReleased(KeyName, Params.PlatformUserId, Params.InputDeviceId, false); })
602     Записывает в *RepeatTime значение 0.0
607 Если (CurrentValue && CurrentValue == PreviousValue && CurrentTime > *RepeatTime)
609   Записывает в *RepeatTime значение CurrentTime + ButtonRepeatDelay
611   Вызывает ForEachValidKey([&Params](const FGamepadKeyNames::Type& KeyName) { UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Repeat Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString()); Params.MessageHandler->OnControllerButtonPressed(KeyName, Params.PlatformUserId, Params.InputDeviceId, true); })
```

<a id="sym-612603"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 563 · function

```
FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960102(TFunction<void(const FGamepadKeyNames::Type&)>&& Predicate)
```

Лямбда AST · строки 563–573

```
562 Захват лямбды — [&ButtonNames]
564 Перебор — for (const FGamepadKeyNames::Type& KeyName : ButtonNames)
566   Если (!FKey(KeyName).IsValid())
568     Переходит к следующей итерации — continue;
571   Вызывает Predicate(KeyName)
```

<a id="sym-612604"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960202

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 583 · function

```
FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960202(const FGamepadKeyNames::Type& KeyName)
```

Лямбда AST · строки 583–588

```
582 Захват лямбды — [&Params]
584 Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString())
587 Вызывает Params.MessageHandler->OnControllerButtonPressed(KeyName, Params.PlatformUserId, Params.InputDeviceId, false)
```

<a id="sym-612605"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960302

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 595 · function

```
FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960302(const FGamepadKeyNames::Type& KeyName)
```

Лямбда AST · строки 595–600

```
594 Захват лямбды — [&Params]
596 Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Released", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString())
599 Вызывает Params.MessageHandler->OnControllerButtonReleased(KeyName, Params.PlatformUserId, Params.InputDeviceId, false)
```

<a id="sym-612606"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960402

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 612 · function

```
FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents::__anon3e36c8960402(const FGamepadKeyNames::Type& KeyName)
```

Лямбда AST · строки 612–617

```
611 Захват лямбды — [&Params]
613 Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Repeat Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString())
616 Вызывает Params.MessageHandler->OnControllerButtonPressed(KeyName, Params.PlatformUserId, Params.InputDeviceId, true)
```

<a id="sym-612607"></a>

## FGameInputRawDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 621 · function

```
void FGameInputRawDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 621–654

```
624 Если (!Params.PlatformUserId.IsValid())
626   Завершает вызов без значения
629 Объявляет — const FGameInputDeviceConfiguration* DeviceConfig = GetDefault<UGameInputDeveloperSettings>()->FindDeviceConfiguration(Params.GetDeviceInfo());
632 Если (!DeviceConfig)
634   Вызывает UE_LOGF(LogGameInput, Verbose, "[ClearStateRawReport] No have a valid FGameInputDeviceConfiguration in the UGameInputDeveloperSettings. We can't process Raw Input without it. Exiting. (Device %ls)", *UE::GameInput::LexToString(Params.Device))
635   Завершает вызов без значения
638 Если (!DeviceConfig->bProcessRawReportData)
640   Завершает вызов без значения
644 Цикл — for (int32 i = 0; i < CurrentRawData.Num(); ++i)
646   Записывает в CurrentRawData[i] значение 0
650 Объявляет — constexpr bool bShouldPorcessButtons = true;
651 Объявляет — constexpr bool bShouldPorcessAnalog = true;
653 Вызывает ProcessAllRawValues(Params, DeviceConfig, bShouldPorcessButtons, bShouldPorcessAnalog)
```

<a id="sym-612608"></a>

## FGameInputRawDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Raw.cpp, строка 656 · function

```
GameInputKind FGameInputRawDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 656–659

```
658 Возвращает GameInputKindRawDeviceReport
```

<a id="sym-612609"></a>

## FGameInputGamepadSensorDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Sensor.cpp, строка 14 · function

```
bool FGameInputGamepadSensorDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 14–81

```
19 Если (!Params.PlatformUserId.IsValid() || !Params.PreviousReading)
21   Возвращает false
24 Объявляет — GameInputSensorsState SensorState = {};
25 Если (!Params.PreviousReading->GetSensorsState(&SensorState))
27   Возвращает false
30 Объявляет — const GameInputDeviceInfo* Info = Params.GetDeviceInfo();
31 Если (!Info || !Info->sensorsInfo)
33   Возвращает false
36 Объявляет — const GameInputSensorsKind DetectedSensorKind = Info->sensorsInfo->supportedSensors;
39 Если (DetectedSensorKind == GameInputSensorsNone)
41   Возвращает false
44 Объявляет — static constexpr GameInputSensorsKind RequiredMotionDataKinds = (GameInputSensorsGyrometer | GameInputSensorsAccelerometer);
47 Если (!(DetectedSensorKind & RequiredMotionDataKinds))
49   Возвращает false
52 Если (NumReadingsProcessedThisFrame <= 0)
54   Вызывает FMemory::Memset(AccumulatedState, 0)
55   Записывает в NumReadingsProcessedThisFrame значение 0
59 Обновляет AccumulatedState.accelerationInGX операцией += с SensorState.accelerationInGX
60 Обновляет AccumulatedState.accelerationInGY операцией += с SensorState.accelerationInGY
61 Обновляет AccumulatedState.accelerationInGZ операцией += с SensorState.accelerationInGZ
64 Обновляет AccumulatedState.angularVelocityInRadPerSecX операцией += с SensorState.angularVelocityInRadPerSecX
65 Обновляет AccumulatedState.angularVelocityInRadPerSecY операцией += с SensorState.angularVelocityInRadPerSecY
66 Обновляет AccumulatedState.angularVelocityInRadPerSecZ операцией += с SensorState.angularVelocityInRadPerSecZ
69 Записывает в AccumulatedState.orientationW значение SensorState.orientationW
70 Записывает в AccumulatedState.orientationX значение SensorState.orientationX
71 Записывает в AccumulatedState.orientationY значение SensorState.orientationY
72 Записывает в AccumulatedState.orientationZ значение SensorState.orientationZ
75 Записывает в AccumulatedState.headingInDegreesFromMagneticNorth значение SensorState.headingInDegreesFromMagneticNorth
76 Записывает в AccumulatedState.headingAccuracy значение SensorState.headingAccuracy
78 Операция — ++NumReadingsProcessedThisFrame
80 Возвращает true
```

<a id="sym-612610"></a>

## FGameInputGamepadSensorDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Sensor.cpp, строка 83 · function

```
bool FGameInputGamepadSensorDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

AST · строки 83–124

```
85 Если (!ProcessInput(Params) && NumReadingsProcessedThisFrame == 0)
87   Возвращает false
90 Если (NumReadingsProcessedThisFrame > 1)
93   Объявляет — const float AverageScalar = 1.f / static_cast<float>(NumReadingsProcessedThisFrame);
96   Обновляет AccumulatedState.accelerationInGX операцией *= с AverageScalar
97   Обновляет AccumulatedState.accelerationInGY операцией *= с AverageScalar
98   Обновляет AccumulatedState.accelerationInGZ операцией *= с AverageScalar
101   Обновляет AccumulatedState.angularVelocityInRadPerSecX операцией *= с AverageScalar
102   Обновляет AccumulatedState.angularVelocityInRadPerSecY операцией *= с AverageScalar
103   Обновляет AccumulatedState.angularVelocityInRadPerSecZ операцией *= с AverageScalar
109 Если (NumReadingsProcessedThisFrame < 0)
111   Операция — ++NumReadingsProcessedThisFrame
113 Иначе
115   Объявляет — static constexpr int32 ReadingRequiresRepeatReport = -30;
116   Записывает в NumReadingsProcessedThisFrame значение ReadingRequiresRepeatReport
119 Объявляет — const bool bHasSensorReading = ProcessGamepadSensorState(Params, AccumulatedState);
121 Записывает в PreviousState значение AccumulatedState
123 Возвращает bHasSensorReading
```

<a id="sym-612611"></a>

## FGameInputGamepadSensorDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Sensor.cpp, строка 126 · function

```
void FGameInputGamepadSensorDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 126–142

```
129 Если (!Params.PlatformUserId.IsValid())
131   Завершает вызов без значения
135 Вызывает FMemory::Memset(AccumulatedState, 0)
136 Записывает в NumReadingsProcessedThisFrame значение 0
138 Вызывает ProcessGamepadSensorState(Params, AccumulatedState)
141 Записывает в PreviousState значение AccumulatedState
```

<a id="sym-612612"></a>

## FGameInputGamepadSensorDeviceProcessor::ProcessGamepadSensorState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Sensor.cpp, строка 144 · function

```
bool FGameInputGamepadSensorDeviceProcessor::ProcessGamepadSensorState(const FGameInputEventParams & Params,GameInputSensorsState & SensorState)
```

AST · строки 144–208

```
146 Объявляет — const GameInputDeviceInfo* Info = Params.GetDeviceInfo();
147 Если (!Info || !Info->sensorsInfo)
149   Возвращает false
152 Объявляет — const GameInputSensorsKind DetectedSensorKind = Info->sensorsInfo->supportedSensors;
155 Если (DetectedSensorKind == GameInputSensorsNone)
157   Возвращает false
160 Объявляет — bool bHasSensorReading = false;
162 Объявляет — static constexpr GameInputSensorsKind RequiredMotionDataKinds = (GameInputSensorsGyrometer | GameInputSensorsAccelerometer);
165 Если (DetectedSensorKind & RequiredMotionDataKinds)
167   Объявляет — const FVector AngularVelocity = { SensorState.angularVelocityInRadPerSecX, SensorState.angularVelocityInRadPerSecY, SensorState.angularVelocityInRadPerSecZ };
168   Объявляет — const FVector Accel = { SensorState.accelerationInGX, SensorState.accelerationInGY, SensorState.accelerationInGZ };
170   Объявляет — const FQuat Orientation(SensorState.orientationW, SensorState.orientationX, SensorState.orientationY, SensorState.orientationZ);
171   Объявляет — const FRotator Rotation = Orientation.Rotator();
175   Вызывает Params.MessageHandler->OnMotionDetected( FVector(Rotation.Pitch, Rotation.Yaw, Rotation.Roll), FVector(AngularVelocity.Z, -AngularVelocity.X, -AngularVelocity.Y), FVector::ZeroVector, FVector(-Accel.Z, Accel.X, Accel.Y), Params.PlatformUserId, Params.InputDeviceId )
184   Вызывает UE_LOGF(LogGameInput, VeryVerbose, "[%hs] OnMotionDetected PlatUser: %d DeviceId %d  MotionSpace: %d", __func__, Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), 1)
190   Записывает в bHasSensorReading значение true
193 Если (DetectedSensorKind & GameInputSensorsCompass)
196   Вызывает OnControllerAnalog( Params, FGameInputKeys::Sensor_HeadingInDegreesFromMagneticNorth.GetFName(), SensorState.headingInDegreesFromMagneticNorth, PreviousState.headingInDegreesFromMagneticNorth, UE::GameInput::SensorMagneticNorthDeadzone)
203   Вызывает UE_LOGF(LogGameInput, VeryVerbose, "[ProcessGamepadSensorState] (Device %ls) Degrees From Magnetic North: %.2f (Accuracy: %ls) ", *UE::GameInput::LexToString(Params.Device), SensorState.headingInDegreesFromMagneticNorth, *UE::GameInput::LexToString(SensorState.headingAccuracy))
207 Возвращает bHasSensorReading
```

<a id="sym-612613"></a>

## FGameInputGamepadSensorDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Sensor.cpp, строка 210 · function

```
GameInputKind FGameInputGamepadSensorDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 210–213

```
212 Возвращает GameInputKindSensors
```

<a id="sym-612614"></a>

## FGameInputTouchDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Touch.cpp, строка 31 · function

```
bool FGameInputTouchDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

AST · строки 31–139

```
34 Объявляет — int32 TouchCount = Params.Reading->GetTouchCount();
35 Объявляет — TArray<GameInputTouchState> InputTouchData;
36 Вызывает InputTouchData.SetNum(TouchCount, EAllowShrinking::No)
37 Вызывает Params.Reading->GetTouchState(TouchCount, InputTouchData.GetData())
40 Если (TouchCount == 0 && ActiveTouchPoints == 0)
42   Возвращает false
46 Если (!Params.PlatformUserId.IsValid())
48   Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputTouchDeviceProcessor::EvaluateButtonStates] Attempting to evaluate button states with an invalid platform user id of '%d'. The button messages will not be sent.", Params.PlatformUserId.GetInternalId())
49   Возвращает false
52 Объявляет — auto FindOrAddTouch = [](TArray<FTouchData>& TouchStates, const GameInputTouchState& NewTouchData) -> int32 { int32 Index = TouchStates.IndexOfByPredicate([&](const FTouchData& A) {return A.TouchId == NewTouchData.touchId; }); if (Index == INDEX_NONE) { // check if we have a free slot Index = TouchStates.IndexOfByPredicate([&](const FTouchData& A) {return A.TouchId == INDEX_NONE; }); // no free slot - create a new one. (NB. We will never receive more than GameInputDeviceInfo::touchPointCount separate touches) if (Index == INDEX_NONE) { Index = TouchStates.Add(FTouchData()); } } return Index; };
70 Перебор — for (FTouchData& TouchData : PreviousTouchData)
72   Записывает в TouchData.bIsActive значение false
76 Перебор — for (const GameInputTouchState& InputTouch : InputTouchData)
79   Объявляет — int32 Index = FindOrAddTouch(PreviousTouchData, InputTouch);
81   Если (Index == INDEX_NONE)
83     Переходит к следующей итерации — continue;
86   Объявляет — FTouchData& TouchState = PreviousTouchData[Index];
89   Объявляет — FVector2D NewPosition = FVector2D(InputTouch.positionX * (float)MaxTouchX, InputTouch.positionY * (float)MaxTouchY).RoundToVector();
92   Объявляет — const bool bShouldCorrectTouchPressure = GameInputDevicePreProcessorCVars::bEnableTouchPressureCorrection && FMath::Abs(InputTouch.pressure) < GameInputDevicePreProcessorCVars::TouchPressureCorrectionValue;
93   Объявляет — const float NewTouchPressure = bShouldCorrectTouchPressure ? GameInputDevicePreProcessorCVars::TouchPressureCorrectionValue : InputTouch.pressure;
95   Если (TouchState.TouchId == INDEX_NONE)
97     Вызывает Params.MessageHandler->OnTouchStarted(nullptr, NewPosition, NewTouchPressure, Index, Params.PlatformUserId, Params.InputDeviceId)
98     Записывает в TouchState.TouchId значение InputTouch.touchId
99     Операция — ActiveTouchPoints++
101   Иначе
101     Если (NewPosition != TouchState.Position)
103       Если (!TouchState.bHasMoved)
105         Вызывает Params.MessageHandler->OnTouchFirstMove(NewPosition, NewTouchPressure, Index, Params.PlatformUserId, Params.InputDeviceId)
106         Записывает в TouchState.bHasMoved значение true
108       Иначе
110         Вызывает Params.MessageHandler->OnTouchMoved(NewPosition, NewTouchPressure, Index, Params.PlatformUserId, Params.InputDeviceId)
114   Если (TouchState.Pressure != NewTouchPressure)
116     Вызывает Params.MessageHandler->OnTouchForceChanged(NewPosition, NewTouchPressure, Index, Params.PlatformUserId, Params.InputDeviceId)
119   Записывает в TouchState.Pressure значение NewTouchPressure
120   Записывает в TouchState.Position значение NewPosition
121   Записывает в TouchState.bIsActive значение true
125 Цикл — for (int32 Index = 0; Index < PreviousTouchData.Num(); Index++)
127   Объявляет — FTouchData& TouchData = PreviousTouchData[Index];
128   Если (!TouchData.bIsActive && TouchData.TouchId != INDEX_NONE)
130     Вызывает Params.MessageHandler->OnTouchEnded(TouchData.Position, Index, Params.PlatformUserId, Params.InputDeviceId)
131     Записывает в TouchData значение FTouchData()
132     Операция — ActiveTouchPoints--
136 Вызывает check(ActiveTouchPoints >= 0)
138 Возвращает true
```

<a id="sym-612615"></a>

## FGameInputTouchDeviceProcessor::ProcessInput::__anon5d80dd4f0102

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Touch.cpp, строка 53 · function

```
int32 FGameInputTouchDeviceProcessor::ProcessInput::__anon5d80dd4f0102(TArray<FTouchData>& TouchStates, const GameInputTouchState& NewTouchData)
```

Лямбда AST · строки 53–67

```
52 Захват лямбды — []
54 Объявляет — int32 Index = TouchStates.IndexOfByPredicate([&](const FTouchData& A) {return A.TouchId == NewTouchData.touchId; });
55 Если (Index == INDEX_NONE)
58   Записывает в Index значение TouchStates.IndexOfByPredicate([&](const FTouchData& A) {return A.TouchId == INDEX_NONE; })
61   Если (Index == INDEX_NONE)
63     Записывает в Index значение TouchStates.Add(FTouchData())
66 Возвращает Index
```

<a id="sym-612616"></a>

## FGameInputTouchDeviceProcessor::ProcessInput::__anon5d80dd4f0102::__anon5d80dd4f0202

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Touch.cpp, строка 54 · function

```
FGameInputTouchDeviceProcessor::ProcessInput::__anon5d80dd4f0102::__anon5d80dd4f0202(const FTouchData& A)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [&]
54 Возвращает A.TouchId == NewTouchData.touchId
```

<a id="sym-612617"></a>

## FGameInputTouchDeviceProcessor::ProcessInput::__anon5d80dd4f0102::__anon5d80dd4f0302

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Touch.cpp, строка 58 · function

```
FGameInputTouchDeviceProcessor::ProcessInput::__anon5d80dd4f0102::__anon5d80dd4f0302(const FTouchData& A)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [&]
58 Возвращает A.TouchId == INDEX_NONE
```

<a id="sym-612618"></a>

## FGameInputTouchDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Touch.cpp, строка 141 · function

```
void FGameInputTouchDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

AST · строки 141–144

```
142 Пустое тело функции.
```

<a id="sym-612619"></a>

## FGameInputTouchDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/GameInputDeviceProcessor_Touch.cpp, строка 146 · function

```
GameInputKind FGameInputTouchDeviceProcessor::GetSupportedReadingKind() const
```

AST · строки 146–149

```
148 Возвращает GameInputKindTouch
```

<a id="sym-612620"></a>

## IGameInputDeviceProcessor::IGameInputDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 14 · function

```
IGameInputDeviceProcessor::IGameInputDeviceProcessor()
```

AST · строки 14–21

```
16 Записывает в InitialButtonRepeatDelay значение UE::GameInput::InitialRepeatDelay
17 Записывает в ButtonRepeatDelay значение UE::GameInput::SubsequentRepeatDelay
19 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("InitialButtonRepeatDelay"), InitialButtonRepeatDelay, GInputIni)
20 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("ButtonRepeatDelay"), ButtonRepeatDelay, GInputIni)
```

<a id="sym-612621"></a>

## IGameInputDeviceProcessor::FGameInputEventParams::GetDeviceInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 23 · function

```
const GameInputDeviceInfo * IGameInputDeviceProcessor::FGameInputEventParams::GetDeviceInfo() const
```

Возвращает результат UE::GameInput::GetDeviceInfo с аргументами Device. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–26

```
25 Возвращает UE::GameInput::GetDeviceInfo(Device)
```

<a id="sym-612622"></a>

## IGameInputDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 28 · function

```
bool IGameInputDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–32

```
31 Возвращает false
```

<a id="sym-612623"></a>

## IGameInputDeviceProcessor::GetHardwareDeviceIdentifierName

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 35 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString IGameInputDeviceProcessor::GetHardwareDeviceIdentifierName(const IGameInputDeviceProcessor::FGameInputEventParams & Params) const
```

AST · строки 35–38

```
37 Возвращает FString(UE::GameInput::GetHardwareDeviceIdentifierName(Params.Device))
```

<a id="sym-612624"></a>

## IGameInputDeviceProcessor::OnControllerAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 41 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void IGameInputDeviceProcessor::OnControllerAnalog(const FGameInputEventParams & Params,const FName & GamePadKey,float NewAxisValueNormalized,float OldAxisValueNormalized,float DeadZone,const bool bSetDeviceScope)
```

AST с фрагментами · строки 41–73

```
43 Если (OldAxisValueNormalized != NewAxisValueNormalized || FMath::Abs(NewAxisValueNormalized) > DeadZone)
45   Вызывает UE_LOGF(LogGameInput, VeryVerbose, "Device %ls (PlatformUserId = %d, InputDeviceId = %d) - Analog %ls : %.3f", *UE::GameInput::LexToString(Params.Device), Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *GamePadKey.ToString(), NewAxisValueNormalized)
54   Если (Params.PlatformUserId.IsValid() && Params.InputDeviceId.IsValid())
56     Если (bSetDeviceScope)
58       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope( nullptr, UE::GameInput::GetDeviceScopeClassName(), IPlatformInputDeviceMapper::Get().GetUserIndexForPlatformUser(Params.PlatformUserId), FString(UE::GameInput::GetHardwareDeviceIdentifierName(Params.Device)));
64       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Params.MessageHandler->OnControllerAnalog(GamePadKey, Params.PlatformUserId, Params.InputDeviceId, NewAxisValueNormalized);
67     Иначе
69       Вызывает Params.MessageHandler->OnControllerAnalog(GamePadKey, Params.PlatformUserId, Params.InputDeviceId, NewAxisValueNormalized)
```

<a id="sym-612625"></a>

## IGameInputDeviceProcessor::EvaluateButtonStates

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 75 · function

```
void IGameInputDeviceProcessor::EvaluateButtonStates(const FGameInputEventParams & Params,const uint32 CurrentButtonHeldMask,uint32 & PreviousButtonMask,double * RepeatTime,const TMap<uint32,FGamepadKeyNames::Type> & UnrealButtonNameMap,const uint32 SupportedButtonCount)
```

AST с фрагментами · строки 75–155

```
84 Объявляет — const uint32 ActionMask = (PreviousButtonMask ^ CurrentButtonHeldMask);
85 Объявляет — const uint32 RepeatMask = (PreviousButtonMask & CurrentButtonHeldMask);
86 Объявляет — uint32 BitMask = 1;
88 Если (!RepeatTime)
90   Вызывает UE_LOGF(LogGameInput, Error, "[IGameInputDeviceProcessor::EvaluateButtonStates] Invalid RepeatTime array given to evaluate button states!")
91   Завершает вызов без значения
95 Если (ActionMask == 0 && RepeatMask == 0)
97   Завершает вызов без значения
101 Если (!Params.PlatformUserId.IsValid())
103   Вызывает UE_LOGF(LogGameInput, Verbose, "[IGameInputDeviceProcessor::EvaluateButtonStates] Attempting to evaluate button states with an invalid platform user id of '%d'. The button messages will not be sent.", Params.PlatformUserId.GetInternalId())
104   Завершает вызов без значения
107 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
109 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
111 Цикл — for (uint32 n = 0; n < SupportedButtonCount; ++n)
113   Объявляет — FGamepadKeyNames::Type ButtonKey;
114   Если (UE::GameInput::GameInputButtonToUnrealName(UnrealButtonNameMap, BitMask, ButtonKey))
117     Если (0 != (ActionMask & BitMask))
119       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(nullptr, UE::GameInput::GetDeviceScopeClassName(), DeviceMapper.GetUserIndexForPlatformUser(Params.PlatformUserId), FString(UE::GameInput::GetHardwareDeviceIdentifierName(Params.Device)));
121       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (0 != (CurrentButtonHeldMask & BitMask))
125       Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *ButtonKey.ToString())
126       Вызывает Params.MessageHandler->OnControllerButtonPressed(ButtonKey, Params.PlatformUserId, Params.InputDeviceId, false)
127       Записывает в RepeatTime[n] значение CurrentTime + InitialButtonRepeatDelay
129       Операция — else { UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Released", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *ButtonKey.ToString())
132       Вызывает Params.MessageHandler->OnControllerButtonReleased(ButtonKey, Params.PlatformUserId, Params.InputDeviceId, false)
133       Записывает в RepeatTime[n] значение 0.0
138   Если (0 != (RepeatMask & BitMask) && CurrentTime > RepeatTime[n])
140     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(nullptr, UE::GameInput::GetDeviceScopeClassName(), DeviceMapper.GetUserIndexForPlatformUser(Params.PlatformUserId), FString(UE::GameInput::GetHardwareDeviceIdentifierName(Params.Device)));
142     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RepeatTime[n] = CurrentTime + ButtonRepeatDelay;
145     Вызывает UE_LOGF(LogGameInput, Verbose, "[FGameInputDevice::EvaluateButtonStates] (PlatformUserId = %d, InputDeviceId = %d) - Button '%ls' Repeat Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *ButtonKey.ToString())
146     Вызывает Params.MessageHandler->OnControllerButtonPressed(ButtonKey, Params.PlatformUserId, Params.InputDeviceId, true)
151 Обновляет BitMask операцией <<= с 1
```

<a id="sym-612626"></a>

## IGameInputDeviceProcessor::EvaluateSwitchState

Plugins/Runtime/GameInput/Source/GameInputBase/Private/Processors/IGameInputDeviceProcessor.cpp, строка 157 · function

```
void IGameInputDeviceProcessor::EvaluateSwitchState(const FGameInputEventParams & Params,GameInputSwitchPosition CurrentPosition,GameInputSwitchPosition & PreviousPosition,TArray<double> & RepeatTimes)
```

AST · строки 157–232

```
163 Если (!ensureMsgf(RepeatTimes.IsValidIndex(static_cast<uint32>(GameInputSwitchLeft)), TEXT("RepeatTimes array needs to be the same size as the number of switch positions!")))
165   Завершает вызов без значения
167 Объявляет — GameInputSwitchPosition PrevCopy = PreviousPosition;
170 Если (CurrentPosition == GameInputSwitchCenter && PreviousPosition == GameInputSwitchCenter)
172   Завершает вызов без значения
176 Если (!Params.PlatformUserId.IsValid())
178   Вызывает UE_LOGF(LogGameInput, Verbose, "[IGameInputDeviceProcessor::EvaluateSwitchState] Attempting to evaluate button states with an invalid platform user id of '%d'. The input messages will not be sent.", Params.PlatformUserId.GetInternalId())
179   Завершает вызов без значения
182 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
187 Если (CurrentPosition != PreviousPosition)
190   Если (const TArray<FGamepadKeyNames::Type>* PrevKeyArray = UE::GameInput::SwitchPositionToUnrealName(PreviousPosition))
192     Перебор — for (const FGamepadKeyNames::Type KeyName : *PrevKeyArray)
194       Вызывает UE_LOGF(LogGameInput, Verbose, "[EvaluateSwitchState] (PlatformUserId = %d, InputDeviceId = %d) - Switch '%ls' Released", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString())
195       Вызывает Params.MessageHandler->OnControllerButtonReleased(KeyName, Params.PlatformUserId, Params.InputDeviceId, false)
198     Записывает в RepeatTimes[static_cast<int32>(PreviousPosition)] значение 0.0
202   Если (const TArray<FGamepadKeyNames::Type>* CurrentKeyArray = UE::GameInput::SwitchPositionToUnrealName(CurrentPosition))
204     Перебор — for (const FGamepadKeyNames::Type KeyName : *CurrentKeyArray)
206       Вызывает UE_LOGF(LogGameInput, Verbose, "[EvaluateSwitchState] (PlatformUserId = %d, InputDeviceId = %d) - Switch '%ls' Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString())
207       Вызывает Params.MessageHandler->OnControllerButtonPressed(KeyName, Params.PlatformUserId, Params.InputDeviceId, false)
210     Записывает в RepeatTimes[static_cast<int32>(CurrentPosition)] значение CurrentTime + InitialButtonRepeatDelay
214 Иначе
214   Если (CurrentTime > RepeatTimes[static_cast<int32>(CurrentPosition)])
216     Если (const TArray<FGamepadKeyNames::Type>* CurrentKeyArray = UE::GameInput::SwitchPositionToUnrealName(CurrentPosition))
218       Перебор — for (const FGamepadKeyNames::Type KeyName : *CurrentKeyArray)
220         Вызывает UE_LOGF(LogGameInput, Verbose, "[EvaluateSwitchState] (PlatformUserId = %d, InputDeviceId = %d) - Switch '%ls' Repeat Pressed", Params.PlatformUserId.GetInternalId(), Params.InputDeviceId.GetId(), *KeyName.ToString())
221         Вызывает Params.MessageHandler->OnControllerButtonPressed(KeyName, Params.PlatformUserId, Params.InputDeviceId, true)
226     Записывает в RepeatTimes[static_cast<int32>(CurrentPosition)] значение CurrentTime + ButtonRepeatDelay
230 Записывает в PreviousPosition значение CurrentPosition
```

<a id="sym-612627"></a>

## FGameInputBaseModule::Get

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 20 · prototype

```
UE_API FGameInputBaseModule & FGameInputBaseModule::Get()
```

[Разбор связанной реализации](symbols-0613.md#sym-612375)

<a id="sym-612628"></a>

## FGameInputBaseModule::IsAvailable

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 23 · prototype

```
UE_API bool FGameInputBaseModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0613.md#sym-612376)

Комментарий исходника

```
Returns true if this module is loaded (aka available) by the FModuleManager
```

<a id="sym-612629"></a>

## FGameInputBaseModule::StartupModule

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 26 · prototype

```
UE_API void FGameInputBaseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0613.md#sym-612377)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-612630"></a>

## FGameInputBaseModule::ShutdownModule

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 27 · prototype

```
UE_API void FGameInputBaseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0613.md#sym-612381)

<a id="sym-612631"></a>

## FGameInputBaseModule::GetGameInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 34 · prototype

```
UE_API IGameInput * FGameInputBaseModule::GetGameInput()
```

[Разбор связанной реализации](symbols-0613.md#sym-612382)

Комментарий исходника

```
Pointer to the static IGameInput that is created upon module startup.
```

<a id="sym-612632"></a>

## FGameInputBaseModule::GetHapticFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 47 · function

```
FGameInputHapticEndpointFactory * FGameInputBaseModule::GetHapticFactory() const
```

Возвращает результат HapticAudioFactory.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает HapticAudioFactory.Get()
```

<a id="sym-612633"></a>

## FGameInputBaseModule::InitializeGameInputKeys

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 52 · prototype

```
UE_API void FGameInputBaseModule::InitializeGameInputKeys()
```

[Разбор связанной реализации](symbols-0613.md#sym-612383)

<a id="sym-612634"></a>

## FGameInputBaseModule::InitializeHapticAudioFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 59 · prototype

```
void FGameInputBaseModule::InitializeHapticAudioFactory()
```

[Разбор связанной реализации](symbols-0613.md#sym-612384)

<a id="sym-612635"></a>

## FGameInputBaseModule::ShutdownHapticAudioFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputBaseModule.h, строка 60 · prototype

```
void FGameInputBaseModule::ShutdownHapticAudioFactory()
```

[Разбор связанной реализации](symbols-0613.md#sym-612385)

<a id="sym-612636"></a>

## FGameInputDeviceIdentifier::FGameInputDeviceIdentifier

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 31 · prototype

```
UE_API FGameInputDeviceIdentifier::FGameInputDeviceIdentifier()
```

[Разбор связанной реализации](symbols-0613.md#sym-612386)

<a id="sym-612637"></a>

## FGameInputDeviceIdentifier::FGameInputDeviceIdentifier

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 32 · prototype

```
UE_API FGameInputDeviceIdentifier::FGameInputDeviceIdentifier(uint16 InVendorId,uint16 InProductId)
```

[Разбор связанной реализации](symbols-0613.md#sym-612387)

<a id="sym-612638"></a>

## FGameInputDeviceIdentifier::operator ==

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 43 · prototype

```
UE_API bool FGameInputDeviceIdentifier::operator ==(const FGameInputDeviceIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612390)

<a id="sym-612639"></a>

## FGameInputDeviceIdentifier::operator !=

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 44 · prototype

```
UE_API bool FGameInputDeviceIdentifier::operator !=(const FGameInputDeviceIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612391)

<a id="sym-612640"></a>

## FGameInputDeviceIdentifier::ToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 52 · prototype

```
UE_API FString FGameInputDeviceIdentifier::ToString() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612389)

Комментарий исходника

```
Returns a string representing this Game Input device identifier.

For example:
	"VendorId: XXX ProductId XXX"
```

<a id="sym-612641"></a>

## FGameInputControllerAxisData::FGameInputControllerAxisData

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 86 · prototype

```
FGameInputControllerAxisData::FGameInputControllerAxisData()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612642"></a>

## FGameInputRawDeviceReportData::FGameInputRawDeviceReportData

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 150 · prototype

```
FGameInputRawDeviceReportData::FGameInputRawDeviceReportData()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612643"></a>

## FGameInputDeviceConfiguration::FGameInputDeviceConfiguration

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 237 · prototype

```
UE_API FGameInputDeviceConfiguration::FGameInputDeviceConfiguration()
```

[Разбор связанной реализации](symbols-0613.md#sym-612392)

<a id="sym-612644"></a>

## UGameInputPlatformSettings::InitializePlatformDefaults

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 336 · prototype

```
UE_API void UGameInputPlatformSettings::InitializePlatformDefaults()
```

[Разбор связанной реализации](symbols-0613.md#sym-612400)

<a id="sym-612645"></a>

## UGameInputPlatformSettings::Get

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 341 · prototype

```
UE_API UGameInputPlatformSettings * UGameInputPlatformSettings::Get()
```

[Разбор связанной реализации](symbols-0613.md#sym-612399)

Комментарий исходника

```
Returns a pointer to Game Input settings on the current platform.
```

<a id="sym-612646"></a>

## UGameInputDeveloperSettings::FindDeviceConfiguration

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 494 · prototype

```
UE_API const FGameInputDeviceConfiguration * UGameInputDeveloperSettings::FindDeviceConfiguration(const GameInputDeviceInfo * const Info) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612393)

Комментарий исходника

```
Finds unique device configuration data for the given Game Input Device. This is based
on the vendor/product ID of the game input device

@return Device Configuration for the given Game Input device. Null if it is not configured.
```

<a id="sym-612647"></a>

## UGameInputDeveloperSettings::FindDeviceConfiguration

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 499 · prototype

```
UE_API const FGameInputDeviceConfiguration * UGameInputDeveloperSettings::FindDeviceConfiguration(const FGameInputDeviceIdentifier & HardwareID) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612395)

Комментарий исходника

```
Returns a pointer to the device configuration that may exist for the given hardware ID
```

<a id="sym-612648"></a>

## UGameInputDeveloperSettings::ShouldIgnoreDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 505 · prototype

```
bool UGameInputDeveloperSettings::ShouldIgnoreDevice(const GameInputDeviceInfo * const Info) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612398)

Комментарий исходника

```
Returns true if the gien device should be completely ignored by GameInput processing.
If a device is ignored, then it will not even fire connection event delegates.
```

<a id="sym-612649"></a>

## UGameInputDeveloperSettings::UGameInputDeveloperSettings

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 509 · prototype

```
UE_API UGameInputDeveloperSettings::UGameInputDeveloperSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0613.md#sym-612401)

<a id="sym-612650"></a>

## UGameInputDeveloperSettings::IsHapticSupportEnabled

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 575 · prototype

```
bool UGameInputDeveloperSettings::IsHapticSupportEnabled() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612402)

Комментарий исходника

```
@return True if this build target supports haptics (UE_GAME_INPUT_SUPPORTS_HAPTICS) and the project setting
for enabling haptic support is true.
```

<a id="sym-612651"></a>

## UGameInputDeveloperSettings::GetControllerButtonMappingDataKeyOptions

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 604 · prototype

```
UE_API const TArray<uint32> & UGameInputDeveloperSettings::GetControllerButtonMappingDataKeyOptions()
```

[Разбор связанной реализации](symbols-0613.md#sym-612403)

Комментарий исходника

```
Returns all known uint32 options for controller button configurations.
this is useful for making it easier to select in the editor instead of having to manually type everything in
on a UPROPERTY
i.e.

meta=(GetOptions="GameInput.GameInputDeveloperSettings.GetControllerButtonMappingDataKeyOptions")
```

<a id="sym-612652"></a>

## UGameInputDeveloperSettings::PostEditChangeProperty

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeveloperSettings.h, строка 607 · prototype

```
UE_API void UGameInputDeveloperSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0613.md#sym-612404)

<a id="sym-612653"></a>

## FGameInputDeviceContainer::FGameInputDeviceContainer

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 24 · prototype

```
UE_API FGameInputDeviceContainer::FGameInputDeviceContainer(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,IGameInputDevice * InDevice,GameInputKind InAllowedGameInputKinds,FPlatformUserId InUserId=PLATFORMUSERID_NONE,FInputDeviceId InDeviceId=INPUTDEVICEID_NONE)
```

[Разбор связанной реализации](symbols-0613.md#sym-612405)

<a id="sym-612654"></a>

## FGameInputDeviceContainer::~FGameInputDeviceContainer

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 31 · prototype

```
FGameInputDeviceContainer::~FGameInputDeviceContainer()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612655"></a>

## FGameInputDeviceContainer::InitalizeDeviceProcessors

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 34 · prototype

```
UE_API void FGameInputDeviceContainer::InitalizeDeviceProcessors()
```

[Разбор связанной реализации](symbols-0613.md#sym-612407)

Комментарий исходника

```
Create any device processors necessary for this Game Input device to process input and send input events
```

<a id="sym-612656"></a>

## FGameInputDeviceContainer::RecreateDeviceProcessors

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 40 · prototype

```
UE_API void FGameInputDeviceContainer::RecreateDeviceProcessors(const GameInputKind InAllowedGameInputKinds)
```

[Разбор связанной реализации](symbols-0613.md#sym-612408)

Комментарий исходника

```
Clears the state of any device processors and destroyies them. Empties the processors array.
Sets the allowed input kind to the new given input kinds
```

<a id="sym-612657"></a>

## FGameInputDeviceContainer::SetMessageHandler

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 43 · prototype

```
UE_API void FGameInputDeviceContainer::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0613.md#sym-612406)

Комментарий исходника

```
Set the message handler that this Device Container should send events through.
```

<a id="sym-612658"></a>

## FGameInputDeviceContainer::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 59 · prototype

```
UE_API const GameInputKind FGameInputDeviceContainer::ProcessInput(IGameInput * GameInput,const GameInputKind CurrentSupportedKind,const GameInputKind ProcessedKindsForPlatformUserThisFrame)
```

[Разбор связанной реализации](symbols-0613.md#sym-612410)

Комментарий исходника

```
Process any input events from the given reading and send events to a message handler

@param 	GameInput								Pointer to the game input instance

@param 	CurrentSupportedKind					Currently supported game input reading kinds that we are allowed to process. This will be used to get the 
												current readings from GameInput with GameInput->GetNextReading

@param 	ProcessedKindsForPlatformUserThisFrame	A bitmask of any game input kinds that have already been processed by the platform user this frame.
												If the UGameInputDeveloperSettings::bDoNotProcessDuplicateCapabilitiesForSingleUser flag is true,
												then will skip processors whose input kind is set in this bitmask.

Returns a bitmask of what GameInputKind's were processed this frame.
```

<a id="sym-612659"></a>

## FGameInputDeviceContainer::ClearInputState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 62 · prototype

```
UE_API void FGameInputDeviceContainer::ClearInputState(IGameInput * GameInput)
```

[Разбор связанной реализации](symbols-0613.md#sym-612411)

Комментарий исходника

```
Reset any input state that is necessary. This would be called when the application is no longer constrained for example
```

<a id="sym-612660"></a>

## FGameInputDeviceContainer::GetGameInputDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 69 · prototype

```
UE_API IGameInputDevice * FGameInputDeviceContainer::GetGameInputDevice() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612412)

Комментарий исходника

```
Returns a pointer to the IGameInputDevice that this device is associated with

If this is null, then this is a container for an input device which has been disconnected.
```

<a id="sym-612661"></a>

## FGameInputDeviceContainer::SetGameInputDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 78 · prototype

```
UE_API void FGameInputDeviceContainer::SetGameInputDevice(IGameInputDevice * InDevice)
```

[Разбор связанной реализации](symbols-0613.md#sym-612413)

Комментарий исходника

```
Update the IGameInputDevice pointer that this container should use. 

This IGameInputDevice should have the same Local App ID as this container already, otherwise there will be an ensure

@param InDevice	The new IGameInputDevice that this container should use.
```

<a id="sym-612662"></a>

## FGameInputDeviceContainer::GetGameInputDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 81 · prototype

```
UE_API APP_LOCAL_DEVICE_ID FGameInputDeviceContainer::GetGameInputDeviceId() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612414)

Комментарий исходника

```
Returns the unique local device ID of this IGameInputDevice from the GameInput API.
```

<a id="sym-612663"></a>

## FGameInputDeviceContainer::SetPlatformUserId

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 83 · prototype

```
UE_API void FGameInputDeviceContainer::SetPlatformUserId(const FPlatformUserId InUserId)
```

[Разбор связанной реализации](symbols-0613.md#sym-612415)

<a id="sym-612664"></a>

## FGameInputDeviceContainer::GetPlatformUserId

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 84 · prototype

```
UE_API FPlatformUserId FGameInputDeviceContainer::GetPlatformUserId() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612416)

<a id="sym-612665"></a>

## FGameInputDeviceContainer::SetInputDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 86 · prototype

```
UE_API void FGameInputDeviceContainer::SetInputDeviceId(const FInputDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0613.md#sym-612417)

<a id="sym-612666"></a>

## FGameInputDeviceContainer::GetDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 87 · prototype

```
UE_API FInputDeviceId FGameInputDeviceContainer::GetDeviceId() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612418)

<a id="sym-612667"></a>

## FGameInputDeviceContainer::GetLastReadingTimestamp

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 89 · prototype

```
UE_API uint64 FGameInputDeviceContainer::GetLastReadingTimestamp() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612419)

<a id="sym-612668"></a>

## FGameInputDeviceContainer::GetNumberOfProcessors

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 96 · prototype

```
UE_API const int32 FGameInputDeviceContainer::GetNumberOfProcessors() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612420)

Комментарий исходника

```
Returns the number of processors that this device container currently has.

Note: If this is zero, then this device can't possibly fire any input events.
```

<a id="sym-612669"></a>

## FGameInputDeviceContainer::InitalizeDeviceProcessors_Impl

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputDeviceContainer.h, строка 101 · prototype

```
UE_API void FGameInputDeviceContainer::InitalizeDeviceProcessors_Impl()
```

[Разбор связанной реализации](symbols-0613.md#sym-612409)

Комментарий исходника

```
Create any device processors necessary for this Game Input device to process input and send input events
```

<a id="sym-612670"></a>

## UGameInputHapticEndpointSettings::GetProxy

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputHapticEndpointSettings.h, строка 38 · function

```
TUniquePtr<IAudioEndpointSettingsProxy> UGameInputHapticEndpointSettings::GetProxy() const
```

AST · строки 38–41

```
40 Возвращает TUniquePtr<IAudioEndpointSettingsProxy>(new FGameInputHapticEndpointSettingsProxy())
```

<a id="sym-612671"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-612672"></a>

## UE::GameInput::HasValidVersionOfGameInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 21 · prototype

```
bool UE::GameInput::HasValidVersionOfGameInput()
```

[Разбор связанной реализации](symbols-0613.md#sym-612485)

Комментарий исходника

```
@return True if there is a valid version of Game Input currently available
```

<a id="sym-612673"></a>

## UE::GameInput::GetInstalledGameInputVersionInfoString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 27 · prototype

```
FString UE::GameInput::GetInstalledGameInputVersionInfoString()
```

[Разбор связанной реализации](symbols-0613.md#sym-612483)

Комментарий исходника

```
Returns a string which represents the version of Game Input that is installed on this machine.
"Unknown" will be used if no valid version is found.
```

<a id="sym-612674"></a>

## UE::GameInput::GetMinVersionOfGameInputRedistString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 33 · prototype

```
FString UE::GameInput::GetMinVersionOfGameInputRedistString()
```

[Разбор связанной реализации](symbols-0613.md#sym-612484)

Комментарий исходника

```
Returns a string which represents the min required version of Game Input needed to run the engine. 
"Unknown" will be used if no valid version is found.
```

<a id="sym-612675"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 35 · prototype

```
FString UE::GameInput::LexToString(IGameInputDevice * Device)
```

[Разбор связанной реализации](symbols-0613.md#sym-612487)

<a id="sym-612676"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 37 · prototype

```
FString UE::GameInput::LexToString(GameInputDeviceStatus DeviceStatus)
```

[Разбор связанной реализации](symbols-0613.md#sym-612488)

<a id="sym-612677"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 39 · prototype

```
FString UE::GameInput::LexToString(GameInputKind InputKind)
```

[Разбор связанной реализации](symbols-0613.md#sym-612489)

<a id="sym-612678"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 41 · prototype

```
FString UE::GameInput::LexToString(GameInputSwitchPosition SwitchPos)
```

[Разбор связанной реализации](symbols-0613.md#sym-612490)

<a id="sym-612679"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 44 · prototype

```
FString UE::GameInput::LexToString(GameInputSensorsKind SensorKind)
```

[Разбор связанной реализации](symbols-0613.md#sym-612492)

<a id="sym-612680"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 46 · prototype

```
FString UE::GameInput::LexToString(GameInputSensorAccuracy SensorKind)
```

[Разбор связанной реализации](symbols-0613.md#sym-612493)

<a id="sym-612681"></a>

## UE::GameInput::LexToString

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 49 · prototype

```
FString UE::GameInput::LexToString(const APP_LOCAL_DEVICE_ID & DeviceId)
```

[Разбор связанной реализации](symbols-0613.md#sym-612491)

<a id="sym-612682"></a>

## UE::GameInput::GetMouseButtonName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 51 · prototype

```
const TCHAR * UE::GameInput::GetMouseButtonName(EMouseButtons::Type MouseButton)
```

[Разбор связанной реализации](symbols-0613.md#sym-612495)

<a id="sym-612683"></a>

## UE::GameInput::DeviceStateToConnectionState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 53 · prototype

```
EInputDeviceConnectionState UE::GameInput::DeviceStateToConnectionState(GameInputDeviceStatus InCurrentStatus,GameInputDeviceStatus InPreviousStatus)
```

[Разбор связанной реализации](symbols-0613.md#sym-612494)

<a id="sym-612684"></a>

## UE::GameInput::GameInputButtonToUnrealName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 61 · prototype

```
bool UE::GameInput::GameInputButtonToUnrealName(const TMap<uint32,FGamepadKeyNames::Type> & UEButtonMap,uint32 ButtonMask,OUT FGamepadKeyNames::Type & OutKeyName)
```

[Разбор связанной реализации](symbols-0613.md#sym-612496)

Комментарий исходника

```
Populates the OutKeyName with the name of the Unreal Engine FKey that should be used for the given button mask, based on the
UE button map that should be used.

@return true if a key name was found, false otherwise.
```

<a id="sym-612685"></a>

## UE::GameInput::GetSwitchButtonMap

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 64 · prototype

```
const TMap<GameInputSwitchPosition,TArray<FGamepadKeyNames::Type>> & UE::GameInput::GetSwitchButtonMap()
```

[Разбор связанной реализации](symbols-0613.md#sym-612497)

Комментарий исходника

```
A map of game input switch position enums to Unreal Engine FKey names
```

<a id="sym-612686"></a>

## UE::GameInput::SwitchPositionToUnrealName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 70 · prototype

```
const TArray<FGamepadKeyNames::Type> * UE::GameInput::SwitchPositionToUnrealName(const GameInputSwitchPosition ButtonMask)
```

[Разбор связанной реализации](symbols-0613.md#sym-612498)

Комментарий исходника

```
Gets an array of FKeys that are associated with the given switch position.
The array can have multiple keys if the GameInput switch state is "Up/Down + Left/Right"
```

<a id="sym-612687"></a>

## UE::GameInput::GetDeviceInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 72 · prototype

```
const GameInputDeviceInfo * UE::GameInput::GetDeviceInfo(IGameInputDevice * Device)
```

[Разбор связанной реализации](symbols-0613.md#sym-612499)

<a id="sym-612688"></a>

## UE::GameInput::GetDeviceAppLocalDeviceId

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 74 · prototype

```
APP_LOCAL_DEVICE_ID UE::GameInput::GetDeviceAppLocalDeviceId(IGameInputDevice * Device)
```

[Разбор связанной реализации](symbols-0613.md#sym-612500)

<a id="sym-612689"></a>

## UE::GameInput::GetHapticEndpointFactory

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 78 · prototype

```
::FGameInputHapticEndpointFactory * UE::GameInput::GetHapticEndpointFactory()
```

[Разбор связанной реализации](symbols-0613.md#sym-612503)

Комментарий исходника

```
Returns the haptic endpoint factory, or null if haptic support is disabled or GameInput is not the preferred input device.
```

<a id="sym-612690"></a>

## UE::GameInput::GetDeviceScopeClassName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 82 · prototype

```
FName UE::GameInput::GetDeviceScopeClassName()
```

[Разбор связанной реализации](symbols-0613.md#sym-612501)

Комментарий исходника

```
The FName which should be used to construct FInputDeviceScope's for game input devices.
```

<a id="sym-612691"></a>

## UE::GameInput::GetHardwareDeviceIdentifierName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/GameInputUtils.h, строка 88 · prototype

```
FStringView UE::GameInput::GetHardwareDeviceIdentifierName(IGameInputDevice * Device)
```

[Разбор связанной реализации](symbols-0613.md#sym-612502)

Комментарий исходника

```
Returns the string hardware device identifier for the given input event params that can be used
to create an FInputDeviceScope
```

<a id="sym-612692"></a>

## IGameInputDeviceInterface::IGameInputDeviceInterface

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 23 · prototype

```
IGameInputDeviceInterface::IGameInputDeviceInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,struct IGameInput * InGameInput)
```

[Разбор связанной реализации](symbols-0613.md#sym-612505)

<a id="sym-612694"></a>

## IGameInputDeviceInterface::Initialize

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 30 · prototype

```
void IGameInputDeviceInterface::Initialize()
```

[Разбор связанной реализации](symbols-0613.md#sym-612507)

Комментарий исходника

```
Init function that should be called post-construction of this object. 
This is required for sending controller events and will ensure if not called.
```

<a id="sym-612695"></a>

## IGameInputDeviceInterface::GetThreadAffinity

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 36 · function

```
EInputDeviceThreadAffinity IGameInputDeviceInterface::GetThreadAffinity() const
```

AST · строки 36–36

```
36 Возвращает EInputDeviceThreadAffinity::InputThreadSafe
```

<a id="sym-612696"></a>

## IGameInputDeviceInterface::Tick

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 37 · prototype

```
void IGameInputDeviceInterface::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0613.md#sym-612508)

<a id="sym-612697"></a>

## IGameInputDeviceInterface::SendControllerEvents

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 38 · prototype

```
void IGameInputDeviceInterface::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0613.md#sym-612509)

<a id="sym-612698"></a>

## IGameInputDeviceInterface::SetMessageHandler

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 39 · prototype

```
void IGameInputDeviceInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0613.md#sym-612510)

<a id="sym-612699"></a>

## IGameInputDeviceInterface::Exec

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 40 · prototype

```
bool IGameInputDeviceInterface::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0613.md#sym-612511)

<a id="sym-612700"></a>

## IGameInputDeviceInterface::SetChannelValue

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 41 · prototype

```
void IGameInputDeviceInterface::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0613.md#sym-612512)

<a id="sym-612701"></a>

## IGameInputDeviceInterface::SetChannelValues

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 42 · prototype

```
void IGameInputDeviceInterface::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-0613.md#sym-612513)

<a id="sym-612702"></a>

## IGameInputDeviceInterface::IsGamepadAttached

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 43 · prototype

```
bool IGameInputDeviceInterface::IsGamepadAttached() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612514)

<a id="sym-612703"></a>

## IGameInputDeviceInterface::GetCurrentGameInputKindSupport

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 49 · prototype

```
GameInputKind IGameInputDeviceInterface::GetCurrentGameInputKindSupport() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612515)

Комментарий исходника

```
Returns a mask of the currently supported Game Input Kind that we want to get the reading of.
```

<a id="sym-612704"></a>

## IGameInputDeviceInterface::BindDeviceStatusCallbacks

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 52 · prototype

```
bool IGameInputDeviceInterface::BindDeviceStatusCallbacks()
```

[Разбор связанной реализации](symbols-0613.md#sym-612516)

Комментарий исходника

```
Binds a listener for device status changes from game input to this class
```

<a id="sym-612705"></a>

## IGameInputDeviceInterface::OnDeviceConnectionChanged

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 57 · prototype

```
void IGameInputDeviceInterface::OnDeviceConnectionChanged(GameInputCallbackToken CallbackToken,IGameInputDevice * Device,uint64 Timestamp,GameInputDeviceStatus CurrentStatus,GameInputDeviceStatus PreviousStatus)
```

[Разбор связанной реализации](symbols-0613.md#sym-612518)

Комментарий исходника

```
A callback for when an input device connection change has been detected.
```

<a id="sym-612706"></a>

## IGameInputDeviceInterface::IsSupportedDevice

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 65 · prototype

```
bool IGameInputDeviceInterface::IsSupportedDevice(IGameInputDevice * Device) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612519)

Комментарий исходника

```
Returns true if the given IGameInputDevice is one which is allowed to be processed based on the Game Input Developer Settings.

This may return false for devices which have specific PID/VID's which this project does not wish GameInput to process,
or if the device is within a specific family that we do not want to process.
```

<a id="sym-612707"></a>

## IGameInputDeviceInterface::HandleDeviceDisconnected

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 71 · prototype

```
void IGameInputDeviceInterface::HandleDeviceDisconnected(IGameInputDevice * Device,uint64 Timestamp)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612708"></a>

## IGameInputDeviceInterface::HandleDeviceConnected

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 78 · prototype

```
void IGameInputDeviceInterface::HandleDeviceConnected(IGameInputDevice * Device,uint64 Timestamp)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612709"></a>

## IGameInputDeviceInterface::HandleHapticsReady

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 88 · prototype

```
void IGameInputDeviceInterface::HandleHapticsReady(IGameInputDevice * Device,uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0613.md#sym-612520)

Комментарий исходника

```
Handle haptics being notified as ready from the given device.

This should only be called internally from this device interface in response to
a callback from the GameInput api
```

<a id="sym-612710"></a>

## IGameInputDeviceInterface::TeardownHapticAudio

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 90 · prototype

```
void IGameInputDeviceInterface::TeardownHapticAudio(IGameInputDevice * Device)
```

[Разбор связанной реализации](symbols-0613.md#sym-612522)

<a id="sym-612711"></a>

## IGameInputDeviceInterface::HandleHapticsReady_Impl

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 100 · prototype

```
void IGameInputDeviceInterface::HandleHapticsReady_Impl(IGameInputDevice * Device,uint64 Timestamp,struct GameInputHapticInfo & HapticInfo)
```

[Разбор связанной реализации](symbols-0613.md#sym-612521)

Комментарий исходника

```
Any platform specific haptic setup can be done here in an override.
The base implementation sets up WASAPI-backed audio endpoints for haptic audio.

Note: You likely want to wrap the implementation of this function in #if UE_GAME_INPUT_SUPPORTS_HAPTICS.
```

<a id="sym-612712"></a>

## IGameInputDeviceInterface::TeardownHapticAudio_Impl

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 106 · prototype

```
void IGameInputDeviceInterface::TeardownHapticAudio_Impl(IGameInputDevice * Device)
```

[Разбор связанной реализации](symbols-0613.md#sym-612523)

Комментарий исходника

```
Tears down the WASAPI haptic audio device associated with the given GameInput device on disconnect.
Only has effect when UE_GAME_INPUT_SUPPORTS_HAPTICS is true.
```

<a id="sym-612713"></a>

## IGameInputDeviceInterface::ProcessDeferredDeviceConnectionChanges

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 109 · prototype

```
void IGameInputDeviceInterface::ProcessDeferredDeviceConnectionChanges()
```

[Разбор связанной реализации](symbols-0613.md#sym-612524)

Комментарий исходника

```
Process any deferred device connection changes that may have occurred. This should only be called on the game thread.
```

<a id="sym-612714"></a>

## IGameInputDeviceInterface::CoalesceDeferredDeviceConnectionChanges

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 111 · prototype

```
void IGameInputDeviceInterface::CoalesceDeferredDeviceConnectionChanges()
```

[Разбор связанной реализации](symbols-0613.md#sym-612525)

<a id="sym-612715"></a>

## IGameInputDeviceInterface::OnAppConstrained

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 114 · prototype

```
void IGameInputDeviceInterface::OnAppConstrained()
```

[Разбор связанной реализации](symbols-0613.md#sym-612527)

Комментарий исходника

```
Callbacks for when the app is constrained/unconstrained (i.e. you Alt + Tab out of the window, or open the home menu on a console platform)
```

<a id="sym-612716"></a>

## IGameInputDeviceInterface::OnAppUnconstrained

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 115 · prototype

```
void IGameInputDeviceInterface::OnAppUnconstrained()
```

[Разбор связанной реализации](symbols-0613.md#sym-612528)

<a id="sym-612717"></a>

## IGameInputDeviceInterface::DetermineStateAfterFirstUnconstrainedUpdate

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 118 · prototype

```
void IGameInputDeviceInterface::DetermineStateAfterFirstUnconstrainedUpdate()
```

[Разбор связанной реализации](symbols-0613.md#sym-612529)

Комментарий исходника

```
Called on the first update after the was un-constrained.
```

<a id="sym-612718"></a>

## IGameInputDeviceInterface::GetDeviceData

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 121 · prototype

```
FGameInputDeviceContainer * IGameInputDeviceInterface::GetDeviceData(IGameInputDevice * InDevice)
```

[Разбор связанной реализации](symbols-0613.md#sym-612530)

Комментарий исходника

```
Returns a matching FGameInputDeviceContainer if one exists for the given GameInput device. Nullptr if none exist.
```

<a id="sym-612719"></a>

## IGameInputDeviceInterface::GetOrCreateDeviceData

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 128 · prototype

```
FGameInputDeviceContainer * IGameInputDeviceInterface::GetOrCreateDeviceData(IGameInputDevice * InDevice)
```

[Разбор связанной реализации](symbols-0613.md#sym-612531)

Комментарий исходника

```
Returns a pointer to the Device info associated with the given IGameInputDevice.

If one doesn't exist, then create a new one and return that.
```

<a id="sym-612720"></a>

## IGameInputDeviceInterface::CreateDeviceData

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 134 · prototype

```
FGameInputDeviceContainer * IGameInputDeviceInterface::CreateDeviceData(IGameInputDevice * InDevice)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612721"></a>

## IGameInputDeviceInterface::EnumerateCurrentlyConnectedDeviceTypes

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 139 · prototype

```
void IGameInputDeviceInterface::EnumerateCurrentlyConnectedDeviceTypes()
```

[Разбор связанной реализации](symbols-0613.md#sym-612532)

Комментарий исходника

```
This will update the CurrentlyConnectedDeviceTypes bitmask based on the current set of DeviceData
```

<a id="sym-612722"></a>

## IGameInputDeviceInterface::FDeferredDeviceConnectionChanges::FDeferredDeviceConnectionChanges

Plugins/Runtime/GameInput/Source/GameInputBase/Public/IGameInputDeviceInterface.h, строка 174 · prototype

```
IGameInputDeviceInterface::FDeferredDeviceConnectionChanges::FDeferredDeviceConnectionChanges()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612723"></a>

## FGameInputArcadeStickProcessor::FGameInputArcadeStickProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_ArcadeStick.h, строка 17 · prototype

```
FGameInputArcadeStickProcessor::FGameInputArcadeStickProcessor()
```

[Разбор связанной реализации](symbols-0613.md#sym-612534)

<a id="sym-612724"></a>

## FGameInputArcadeStickProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_ArcadeStick.h, строка 21 · prototype

```
bool FGameInputArcadeStickProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612535)

<a id="sym-612725"></a>

## FGameInputArcadeStickProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_ArcadeStick.h, строка 22 · prototype

```
void FGameInputArcadeStickProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612536)

<a id="sym-612726"></a>

## FGameInputArcadeStickProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_ArcadeStick.h, строка 23 · prototype

```
GameInputKind FGameInputArcadeStickProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612537)

<a id="sym-612727"></a>

## FGameInputControllerDeviceProcessor::FGameInputControllerDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 22 · prototype

```
FGameInputControllerDeviceProcessor::FGameInputControllerDeviceProcessor()
```

[Разбор связанной реализации](symbols-0613.md#sym-612539)

<a id="sym-612728"></a>

## FGameInputControllerDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 25 · prototype

```
bool FGameInputControllerDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612540)

<a id="sym-612729"></a>

## FGameInputControllerDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 26 · prototype

```
bool FGameInputControllerDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612541)

<a id="sym-612730"></a>

## FGameInputControllerDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 27 · prototype

```
void FGameInputControllerDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612542)

<a id="sym-612731"></a>

## FGameInputControllerDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 28 · prototype

```
GameInputKind FGameInputControllerDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612543)

<a id="sym-612732"></a>

## FGameInputControllerDeviceProcessor::ProcessControllerButtonState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 31 · prototype

```
bool FGameInputControllerDeviceProcessor::ProcessControllerButtonState(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * Config,IGameInputReading * InputReading)
```

[Разбор связанной реализации](symbols-0613.md#sym-612544)

Комментарий исходника

```
Processes Controller buttons (often face buttons, like ABXY or Circle/Triangle/Square/X)
```

<a id="sym-612733"></a>

## FGameInputControllerDeviceProcessor::ProcessControllerAxisState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 37 · prototype

```
bool FGameInputControllerDeviceProcessor::ProcessControllerAxisState(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * Config,IGameInputReading * InputReading)
```

[Разбор связанной реализации](symbols-0613.md#sym-612545)

Комментарий исходника

```
Process any axis readings on this controller.
This will only process axises that are configured in the given Config.
```

<a id="sym-612734"></a>

## FGameInputControllerDeviceProcessor::ProcessControllerSwitchState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 42 · prototype

```
bool FGameInputControllerDeviceProcessor::ProcessControllerSwitchState(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * Config,IGameInputReading * InputReading)
```

[Разбор связанной реализации](symbols-0613.md#sym-612546)

Комментарий исходника

```
Process the controller switch (also known as the DPad) state
```

<a id="sym-612735"></a>

## FGameInputControllerDeviceProcessor::GetGameInputButtonLabelToUnrealName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Controller.h, строка 45 · prototype

```
const TMap<GameInputLabel,FGamepadKeyNames::Type> & FGameInputControllerDeviceProcessor::GetGameInputButtonLabelToUnrealName()
```

[Разбор связанной реализации](symbols-0613.md#sym-612538)

Комментарий исходника

```
A map of GameInputLabel types to Unreal Engine FKey names.
```

<a id="sym-612736"></a>

## FGameInputFlightStickProcessor::FGameInputFlightStickProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 15 · prototype

```
FGameInputFlightStickProcessor::FGameInputFlightStickProcessor()
```

[Разбор связанной реализации](symbols-0613.md#sym-612550)

<a id="sym-612737"></a>

## FGameInputFlightStickProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 19 · prototype

```
bool FGameInputFlightStickProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612551)

<a id="sym-612738"></a>

## FGameInputFlightStickProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 20 · prototype

```
bool FGameInputFlightStickProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612552)

<a id="sym-612739"></a>

## FGameInputFlightStickProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 21 · prototype

```
void FGameInputFlightStickProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612553)

<a id="sym-612740"></a>

## FGameInputFlightStickProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 22 · prototype

```
GameInputKind FGameInputFlightStickProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612554)

<a id="sym-612741"></a>

## FGameInputFlightStickProcessor::ProcessFlightStickButtons

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 27 · prototype

```
bool FGameInputFlightStickProcessor::ProcessFlightStickButtons(const FGameInputEventParams & Params,GameInputFlightStickState & State)
```

[Разбор связанной реализации](symbols-0613.md#sym-612555)

Комментарий исходника

```
Process Flight stick specific buttons.
```

<a id="sym-612742"></a>

## FGameInputFlightStickProcessor::ProcessFlightStickAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_FlightStick.h, строка 32 · prototype

```
bool FGameInputFlightStickProcessor::ProcessFlightStickAnalog(const FGameInputEventParams & Params,GameInputFlightStickState & State)
```

[Разбор связанной реализации](symbols-0613.md#sym-612556)

Комментарий исходника

```
Process the analog values (yaw, pitch, roll, and throttle) of the flight stick
```

<a id="sym-612743"></a>

## FGameInputGamepadDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Gamepad.h, строка 15 · prototype

```
bool FGameInputGamepadDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612560)

<a id="sym-612744"></a>

## FGameInputGamepadDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Gamepad.h, строка 16 · prototype

```
bool FGameInputGamepadDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612561)

<a id="sym-612745"></a>

## FGameInputGamepadDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Gamepad.h, строка 17 · prototype

```
void FGameInputGamepadDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612564)

<a id="sym-612746"></a>

## FGameInputGamepadDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Gamepad.h, строка 18 · prototype

```
GameInputKind FGameInputGamepadDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612565)

<a id="sym-612747"></a>

## FGameInputGamepadDeviceProcessor::ProcessGamepadAnalogState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Gamepad.h, строка 20 · prototype

```
bool FGameInputGamepadDeviceProcessor::ProcessGamepadAnalogState(const FGameInputEventParams & Params,GameInputGamepadState & GamepadState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612562)

<a id="sym-612748"></a>

## FGameInputGamepadDeviceProcessor::ProcessGamepadButtonState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Gamepad.h, строка 21 · prototype

```
bool FGameInputGamepadDeviceProcessor::ProcessGamepadButtonState(const FGameInputEventParams & Params,GameInputGamepadState & GamepadState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612563)

<a id="sym-612749"></a>

## FGameInputKeyboardDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 15 · prototype

```
bool FGameInputKeyboardDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612566)

<a id="sym-612750"></a>

## FGameInputKeyboardDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 16 · prototype

```
void FGameInputKeyboardDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612570)

<a id="sym-612751"></a>

## FGameInputKeyboardDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 17 · prototype

```
GameInputKind FGameInputKeyboardDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612571)

<a id="sym-612752"></a>

## FGameInputKeyboardDeviceProcessor::UpdateUnifiedKeyboardState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 19 · prototype

```
void FGameInputKeyboardDeviceProcessor::UpdateUnifiedKeyboardState(const FGameInputEventParams & Params,TSet<uint8> & CurrentPressedKeys)
```

[Разбор связанной реализации](symbols-0613.md#sym-612567)

<a id="sym-612753"></a>

## FGameInputKeyboardDeviceProcessor::IsKeyPressed

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 21 · prototype

```
bool FGameInputKeyboardDeviceProcessor::IsKeyPressed(uint8 VirtualKeyCode) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612568)

<a id="sym-612754"></a>

## FGameInputKeyboardDeviceProcessor::SetSimulatedCapsLock

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 23 · prototype

```
void FGameInputKeyboardDeviceProcessor::SetSimulatedCapsLock(bool bVal)
```

[Разбор связанной реализации](symbols-0613.md#sym-612569)

<a id="sym-612755"></a>

## FGameInputMouseDeviceProcessor::FGameInputMouseDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 40 · prototype

```
FGameInputMouseDeviceProcessor::FGameInputMouseDeviceProcessor(const TSharedPtr<class ICursor> & InCursor)
```

[Разбор связанной реализации](symbols-0613.md#sym-612572)

<a id="sym-612756"></a>

## FGameInputMouseDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 43 · prototype

```
bool FGameInputMouseDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612574)

<a id="sym-612757"></a>

## FGameInputMouseDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 44 · prototype

```
void FGameInputMouseDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612575)

<a id="sym-612758"></a>

## FGameInputMouseDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 45 · prototype

```
GameInputKind FGameInputMouseDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612576)

<a id="sym-612759"></a>

## FGameInputMouseDeviceProcessor::CanProcessVirtualMouse

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_KeyboardMouse.h, строка 47 · prototype

```
bool FGameInputMouseDeviceProcessor::CanProcessVirtualMouse() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612573)

<a id="sym-612760"></a>

## FGameInputRacingWheelProcessor::FGameInputRacingWheelProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 18 · prototype

```
FGameInputRacingWheelProcessor::FGameInputRacingWheelProcessor()
```

[Разбор связанной реализации](symbols-0613.md#sym-612578)

<a id="sym-612761"></a>

## FGameInputRacingWheelProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 20 · prototype

```
bool FGameInputRacingWheelProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612579)

<a id="sym-612762"></a>

## FGameInputRacingWheelProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 21 · prototype

```
bool FGameInputRacingWheelProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612580)

<a id="sym-612763"></a>

## FGameInputRacingWheelProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 22 · prototype

```
void FGameInputRacingWheelProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612581)

<a id="sym-612764"></a>

## FGameInputRacingWheelProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 23 · prototype

```
GameInputKind FGameInputRacingWheelProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612586)

<a id="sym-612765"></a>

## FGameInputRacingWheelProcessor::GetRacingWheelDeadzone

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 28 · prototype

```
const float FGameInputRacingWheelProcessor::GetRacingWheelDeadzone()
```

[Разбор связанной реализации](symbols-0613.md#sym-612583)

Комментарий исходника

```
Returns the deadzone that we would like to use for racing wheel analog inputs.
```

<a id="sym-612766"></a>

## FGameInputRacingWheelProcessor::ProcessWheelAnalogState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 33 · prototype

```
bool FGameInputRacingWheelProcessor::ProcessWheelAnalogState(const FGameInputEventParams & Params,GameInputRacingWheelState & CurrentWheelState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612584)

Комментарий исходника

```
Processes the analog inputs of the wheel state (brake/clutch pedals, wheel movement, etc).
```

<a id="sym-612767"></a>

## FGameInputRacingWheelProcessor::ProcessWheelButtonState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_RacingWheel.h, строка 38 · prototype

```
bool FGameInputRacingWheelProcessor::ProcessWheelButtonState(const FGameInputEventParams & Params,GameInputRacingWheelState & CurrentWheelState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612585)

Комментарий исходника

```
Processes any buttons on the racing wheel (next/previous gears, menu nav, etc);
```

<a id="sym-612768"></a>

## FGameInputRawDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 24 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612593)

<a id="sym-612769"></a>

## FGameInputRawDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 25 · prototype

```
bool FGameInputRawDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612594)

<a id="sym-612770"></a>

## FGameInputRawDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 26 · prototype

```
void FGameInputRawDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612607)

<a id="sym-612771"></a>

## FGameInputRawDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 27 · prototype

```
GameInputKind FGameInputRawDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612608)

<a id="sym-612772"></a>

## FGameInputRawDeviceProcessor::ReadCurrentRawInputState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 33 · prototype

```
const GameInputRawDeviceReportInfo * FGameInputRawDeviceProcessor::ReadCurrentRawInputState(const FGameInputEventParams & Params,IGameInputReading * ReadingToUse)
```

[Разбор связанной реализации](symbols-0613.md#sym-612590)

Комментарий исходника

```
Reads the current state of the raw input buffer and populates CurrentRawData and PreviousRawData
```

<a id="sym-612773"></a>

## FGameInputRawDeviceProcessor::Internal_AttemptToReadCurrentRawInputState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 40 · prototype

```
const GameInputRawDeviceReportInfo * FGameInputRawDeviceProcessor::Internal_AttemptToReadCurrentRawInputState(const FGameInputEventParams & Params,IGameInputReading * ReadingToUse)
```

[Разбор связанной реализации](symbols-0613.md#sym-612591)

Комментарий исходника

```
Reads the raw report info for GameInput API version 0. If the Api version is different then 0, this will return nullptr.
```

<a id="sym-612774"></a>

## FGameInputRawDeviceProcessor::ReadCurrentRawInputStateInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 46 · prototype

```
GameInputRawDeviceReportInfo FGameInputRawDeviceProcessor::ReadCurrentRawInputStateInfo(const FGameInputEventParams & Params,IGameInputReading * ReadingToUse)
```

[Разбор связанной реализации](symbols-0613.md#sym-612592)

Комментарий исходника

```
Returns the raw report info about the given reading which can be used to access the raw serialized data such as the size, report id, and more.
```

<a id="sym-612775"></a>

## FGameInputRawDeviceProcessor::RawValueToFloatTrigger

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 55 · prototype

```
float FGameInputRawDeviceProcessor::RawValueToFloatTrigger(const uint8 RawValue) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612587)

Комментарий исходника

```
Translates the given uint8 RawValue to a float between 0.0 and +1.0, like most gamepad analog "triggers"

@param RawValue

@return			A float between 0.0 and +1.0
```

<a id="sym-612776"></a>

## FGameInputRawDeviceProcessor::RawValueNibbleValueToFloat

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 60 · prototype

```
float FGameInputRawDeviceProcessor::RawValueNibbleValueToFloat(const uint8 RawValue,const float Scale=15.0f) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612588)

Комментарий исходника

```
Converts the lower 4 bits of the given raw value to a value between 0.0f and +1.0f based on the given scale.
```

<a id="sym-612777"></a>

## FGameInputRawDeviceProcessor::RawValueToFloatAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 70 · prototype

```
const float FGameInputRawDeviceProcessor::RawValueToFloatAnalog(uint8 RawValue,const uint8 DeadZone=2) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612589)

Комментарий исходника

```
Translates the given uint8 RawValue to a float between -1.0 and +1.0.

@param RawValue
@param Deadzone

@return A float between -1.0 and +1.0. Will be 0.0 if the value is within the deadzone.
```

<a id="sym-612778"></a>

## FGameInputRawDeviceProcessor::ProcessAllRawValues

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 76 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessAllRawValues(const FGameInputEventParams & Params,const FGameInputDeviceConfiguration * DeviceConfig,const bool bShouldProcessButtons,const bool bShouldProcessAnalog)
```

[Разбор связанной реализации](symbols-0613.md#sym-612595)

Комментарий исходника

```
Processes all the current raw input data. This should only be called after we have read our current raw input report
or we have manually set the values (i.e. when we clear the input)
```

<a id="sym-612779"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsBitmask

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 82 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsBitmask(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612596)

Комментарий исходника

```
Processes the raw value at the given index as a button bitmask. 
For every bit in the raw value and treat it as 0 for pressed and 1 for on.
```

<a id="sym-612780"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsButton

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 88 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsButton(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612597)

Комментарий исходника

```
Processes the raw value at the given index as a button value. If the value is non-zero, then treat it as pressed. 
If the value is zero, treat it as unpressed.
```

<a id="sym-612781"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalog

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 94 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalog(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612598)

Комментарий исходника

```
Processes the raw value at the given index as an analog value. This will translate the uint8 to a float value 
and call OnControllerAnalog for it.
```

<a id="sym-612782"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalogPaired

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 99 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValueAsAanalogPaired(const FGameInputEventParams & Params,const FGameInputRawDeviceReportData * AxisData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612599)

Комментарий исходника

```
Processes a pair of raw input indexes. This allows you to combine the values of multiple uint8 axis readings and combine them
```

<a id="sym-612783"></a>

## FGameInputRawDeviceProcessor::ProcessRawInputValuePackedUInt8

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 101 · prototype

```
bool FGameInputRawDeviceProcessor::ProcessRawInputValuePackedUInt8(const FGameInputEventParams & Params,const int32 RawValueIndex,const FGameInputRawDeviceReportData * AxisData)
```

[Разбор связанной реализации](symbols-0613.md#sym-612600)

<a id="sym-612784"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 103 · prototype

```
void FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsAnalog(const FGameInputEventParams & Params,const uint8 CurrentValue,const uint8 PreviousValue,const TArray<FGamepadKeyNames::Type> & ButtonNames)
```

[Разбор связанной реализации](symbols-0613.md#sym-612601)

<a id="sym-612785"></a>

## FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Raw.h, строка 109 · prototype

```
void FGameInputRawDeviceProcessor::EvaluatePackedUInt8ButtonChordsAsButtonEvents(const FGameInputEventParams & Params,const uint8 CurrentValue,const uint8 PreviousValue,double * RepeatTime,const TArray<FGamepadKeyNames::Type> & ButtonNames)
```

[Разбор связанной реализации](symbols-0613.md#sym-612602)

<a id="sym-612786"></a>

## FGameInputGamepadSensorDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Sensor.h, строка 17 · prototype

```
bool FGameInputGamepadSensorDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612609)

<a id="sym-612787"></a>

## FGameInputGamepadSensorDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Sensor.h, строка 18 · prototype

```
bool FGameInputGamepadSensorDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612610)

<a id="sym-612788"></a>

## FGameInputGamepadSensorDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Sensor.h, строка 19 · prototype

```
void FGameInputGamepadSensorDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612611)

<a id="sym-612789"></a>

## FGameInputGamepadSensorDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Sensor.h, строка 20 · prototype

```
GameInputKind FGameInputGamepadSensorDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612613)

<a id="sym-612790"></a>

## FGameInputGamepadSensorDeviceProcessor::ProcessGamepadSensorState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Sensor.h, строка 29 · prototype

```
bool FGameInputGamepadSensorDeviceProcessor::ProcessGamepadSensorState(const FGameInputEventParams & Params,GameInputSensorsState & CurrentState)
```

[Разбор связанной реализации](symbols-0613.md#sym-612612)

Комментарий исходника

```
Process the current sensor state and report it to the engine via the message handler.

@param Params Current input param data
@param CurrentState The current sensor state for this frame
@return True if there was any sensor data reported.
```

<a id="sym-612791"></a>

## FGameInputTouchDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Touch.h, строка 17 · prototype

```
bool FGameInputTouchDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612614)

<a id="sym-612792"></a>

## FGameInputTouchDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Touch.h, строка 18 · prototype

```
void FGameInputTouchDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612618)

<a id="sym-612793"></a>

## FGameInputTouchDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Touch.h, строка 19 · prototype

```
GameInputKind FGameInputTouchDeviceProcessor::GetSupportedReadingKind() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612619)

<a id="sym-612794"></a>

## FGameInputTouchDeviceProcessor::FTouchData::FTouchData

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/GameInputDeviceProcessor_Touch.h, строка 23 · function

```
FGameInputTouchDeviceProcessor::FTouchData::FTouchData()
```

AST · строки 23–30

```
25 Записывает в TouchId значение INDEX_NONE
26 Записывает в Position значение FVector2D::ZeroVector
27 Записывает в Pressure значение 0.0f
28 Записывает в bHasMoved значение false
29 Записывает в bIsActive значение false
```

<a id="sym-612795"></a>

## IGameInputDeviceProcessor::IGameInputDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 24 · prototype

```
IGameInputDeviceProcessor::IGameInputDeviceProcessor()
```

[Разбор связанной реализации](symbols-0613.md#sym-612620)

<a id="sym-612796"></a>

## IGameInputDeviceProcessor::~IGameInputDeviceProcessor

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 26 · prototype

```
IGameInputDeviceProcessor::~IGameInputDeviceProcessor()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-612797"></a>

## IGameInputDeviceProcessor::FGameInputEventParams::GetDeviceInfo

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 49 · prototype

```
const GameInputDeviceInfo * IGameInputDeviceProcessor::FGameInputEventParams::GetDeviceInfo() const
```

[Разбор связанной реализации](symbols-0613.md#sym-612621)

Комментарий исходника

```
Gets the Input Device Info for this GameInput Device if it is valid. Can be null.
```

<a id="sym-612798"></a>

## IGameInputDeviceProcessor::ProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 63 · prototype

```
bool IGameInputDeviceProcessor::ProcessInput(const FGameInputEventParams & Params)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612799"></a>

## IGameInputDeviceProcessor::PostProcessInput

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 83 · prototype

```
bool IGameInputDeviceProcessor::PostProcessInput(const FGameInputEventParams & Params)
```

[Разбор связанной реализации](symbols-0613.md#sym-612622)

Комментарий исходника

```
Called after all current Game Input readings have been processed
this frame and there are no more readings for a device (GetNextReading returns GAMEINPUT_E_READING_NOT_FOUND). 
This is called regardless of if an accompanying ProcessInput call has happened.

This function is useful for dealing with multiple readings in a single frame for analog devices. 
It is recommended that processors override this function and only process analog input events here at
the end of the frame, once, instead of multiple times in ProcessInput. That is because at lower frame rates
or hitches you will end up with more then one GameInput reading in the stack that we need to process. If you were to
process all of those analog inputs in a single frame, the values would accumulate to above or below +-1.0,
which could have unexpected behavior in Slate.

@param Params		Game Input event params sent from the owning FGameInputDeviceContainer.
				Params.Reading should always be null here, as there is no current reading.
				Params.PreviousReading will contain the most recent Game Input reading from the input stack.

@return			True if any input events have been processed, false if nothing happened
```

<a id="sym-612800"></a>

## IGameInputDeviceProcessor::ClearState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 89 · prototype

```
void IGameInputDeviceProcessor::ClearState(const FGameInputEventParams & Params)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612801"></a>

## IGameInputDeviceProcessor::GetSupportedReadingKind

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 98 · prototype

```
GameInputKind IGameInputDeviceProcessor::GetSupportedReadingKind() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-612802"></a>

## IGameInputDeviceProcessor::GetHardwareDeviceIdentifierName

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 107 · prototype

```
const FString IGameInputDeviceProcessor::GetHardwareDeviceIdentifierName(const IGameInputDeviceProcessor::FGameInputEventParams & Params) const
```

[Разбор связанной реализации](symbols-0613.md#sym-612623)

Комментарий исходника

```
Returns the string hardware device identifier for the given input event params that can be used
to create an FInputDeviceScope
```

<a id="sym-612803"></a>

## IGameInputDeviceProcessor::OnControllerAnalog

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 110 · prototype

```
void IGameInputDeviceProcessor::OnControllerAnalog(const FGameInputEventParams & Params,const FName & GamePadKey,float NewAxisValueNormalized,float OldAxisValueNormalized,float DeadZone,const bool bSetDeviceScope=true)
```

[Разбор связанной реализации](symbols-0613.md#sym-612624)

Комментарий исходника

```
A general use function to call the message handler and tell it about a controller analog key being used
```

<a id="sym-612804"></a>

## IGameInputDeviceProcessor::EvaluateButtonStates

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 121 · prototype

```
void IGameInputDeviceProcessor::EvaluateButtonStates(const FGameInputEventParams & Params,const uint32 CurrentButtonHeldMask,uint32 & PreviousButtonMask,double * RepeatTime,const TMap<uint32,FGamepadKeyNames::Type> & UnrealButtonNameMap,const uint32 SupportedButtonCount)
```

[Разбор связанной реализации](symbols-0613.md#sym-612625)

Комментарий исходника

```
Helper function for processing the button states of Game input.

@param CurrentButtonHeldMask			The current state of the button mask to evaluate
@param PreviousButtonMask		The previous state of the button mask. This value will be modified to store the current button mask after evaluation
@param RepeatTime				A map of the button index to a time that it was last active, used to determine if the key meets the qualifications for a repeat event
@param UnrealButtonNameMap		A map of Unreal Engine Gamepad key names to their uint32 mapping from Game Input.
@param SupportedButtonCount		The maximum number of buttons we can process
```

<a id="sym-612805"></a>

## IGameInputDeviceProcessor::EvaluateSwitchState

Plugins/Runtime/GameInput/Source/GameInputBase/Public/Processors/IGameInputDeviceProcessor.h, строка 137 · prototype

```
void IGameInputDeviceProcessor::EvaluateSwitchState(const FGameInputEventParams & Params,GameInputSwitchPosition CurrentPosition,GameInputSwitchPosition & PreviousPosition,TArray<double> & RepeatTimes)
```

[Разбор связанной реализации](symbols-0613.md#sym-612626)

Комментарий исходника

```
Helper function to processing the state of a Switch position (aka a DPad, like left/right/up/down)

@param Params		The GameInput event params
@param CurrentPosition	The current position of the switch
@param PreviousPosition	The previous position of the switch. This will be set to the value of the current switch at the end of this function
@param RepeatTimes		Array of doubles that represent the time at which a switch was last pressed that we can use to check for when to send repeat events
```

<a id="sym-612806"></a>

## FGameInputBaseEditorModule::StartupModule

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 50 · function

```
void FGameInputBaseEditorModule::StartupModule()
```

AST · строки 50–69

```
53 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
55   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Input", LOCTEXT("ControllerSettingsName", "Game Input Device Settings"), LOCTEXT("ControllerSettingsDescription", "Settings for the Game Input plugin.\n\n" "\"Game Input\" is an API that interfaces with input devices of all kinds.\n" "This replaces the functionality of the older XInput and RawInput interfaces in Unreal, as well as some of the WinDualShock plugin.\n" "The minimum Windows version required for Game Input is Windows 10 19H1 (May 2019 update)."), GetMutableDefault<UGameInputDeveloperSettings>() )
64 Ветка препроцессора — #if GAME_INPUT_SUPPORT
66   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
67   Вызывает MainFrameModule.OnMainFrameCreationFinished().AddRaw(this, &FGameInputBaseEditorModule::OnMainFrameCreationFinished)
```

<a id="sym-612807"></a>

## FGameInputBaseEditorModule::ShutdownModule

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 71 · function

```
void FGameInputBaseEditorModule::ShutdownModule()
```

AST · строки 71–85

```
73 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
75   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Input")
78 Ветка препроцессора — #if GAME_INPUT_SUPPORT
80   Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
82     Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().RemoveAll(this)
```

<a id="sym-612808"></a>

## FGameInputBaseEditorModule::ShouldValidateGameInput

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 89 · function

```
bool FGameInputBaseEditorModule::ShouldValidateGameInput()
```

AST · строки 89–124

```
92 Если (!UE::Input::bEnableGameInputVersionCheck)
94   Возвращает false
98 Если (IsRunningCommandlet())
100   Возвращает false
104 Если (!FApp::HasProjectName())
106   Возвращает false
110 Если (FApp::IsUnattended() && !FApp::AllowUnattendedInput())
112   Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module is exiting because it is unattended (FApp::IsUnattended is true) and thus cannot receive user input. GameInput will not be initialized.")
113   Возвращает false
117 Если (!FApp::CanEverRender())
119   Вызывает UE_LOGF(LogGameInput, Log, "GameInputBase module is exiting because it cannot render anything (FApp::CanEverRender is false). GameInput will not be initialized.")
120   Возвращает false
123 Возвращает true
```

<a id="sym-612809"></a>

## FGameInputBaseEditorModule::OnMainFrameCreationFinished

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 126 · function

```
void FGameInputBaseEditorModule::OnMainFrameCreationFinished(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

AST · строки 126–132

```
128 Если (ShouldValidateGameInput())
130   Вызывает ValidateGameInputAvailability()
```

<a id="sym-612810"></a>

## FGameInputBaseEditorModule::ValidateGameInputAvailability

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 139 · function

```
void FGameInputBaseEditorModule::ValidateGameInputAvailability()
```

AST · строки 139–153

```
141 Если (!UE::Input::bEnableGameInputVersionCheck)
143   Завершает вызов без значения
146 Если (UE::GameInput::HasValidVersionOfGameInput())
148   Вызывает UE_LOGF(LogGameInput, Log, "A valid Game Input installation was detected: %ls", *UE::GameInput::GetInstalledGameInputVersionInfoString())
149   Завершает вызов без значения
152 Вызывает RunGameInputInstallerUserFlow()
```

<a id="sym-612811"></a>

## FGameInputBaseEditorModule::PromptUserToInstallGameInput

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 155 · function

```
bool FGameInputBaseEditorModule::PromptUserToInstallGameInput()
```

AST · строки 155–188

```
157 Объявляет — const FString GameInputInstallerPath = GetFullGameInputInstallerPath();
159 Объявляет — FFormatNamedArguments Args;
160 Вызывает Args.Add(TEXT("InstallerPath"), FText::FromString(GameInputInstallerPath))
161 Вызывает Args.Add(TEXT("DetectedVersionNum"), FText::FromString(UE::GameInput::GetInstalledGameInputVersionInfoString()))
162 Вызывает Args.Add(TEXT("MinVersionNum"), FText::FromString(UE::GameInput::GetMinVersionOfGameInputRedistString()))
165 Объявляет — const FText RequiresInstallerMessageText = FText::Format(LOCTEXT("GameInput_RequiresInstall_Prompt", "A valid version of Game Input was not detected ({DetectedVersionNum}). Some input devices may not work as expected.\n\n" "Would you like to run the Game Input {MinVersionNum} installer now? An editor reboot will be required.\n\n" "{InstallerPath}"), Args);
172 Объявляет — const FText Title = LOCTEXT("GameInput_RequiresInstall_Prompt_Title", "Missing Game Input Installation");
174 Объявляет — FSuppressableWarningDialog::FSetupInfo Info (RequiresInstallerMessageText, Title, TEXT("ShowGameInputRedistInstallPrompt"), GEditorPerProjectIni);
175 Записывает в Info.ConfirmText значение LOCTEXT("RunGameInputInstallerNow", "Install Now")
176 Записывает в Info.CancelText значение LOCTEXT("RunGameInputInstallerNow_Later", "No")
178 Объявляет — FSuppressableWarningDialog RequireGameInputInstallPrompt(Info);
179 Объявляет — FSuppressableWarningDialog::EResult RunInstallerRes = RequireGameInputInstallPrompt.ShowModal();
181 Если (RunInstallerRes == FSuppressableWarningDialog::EResult::Cancel || RunInstallerRes == FSuppressableWarningDialog::EResult::Suppressed)
184   Возвращает false
187 Возвращает true
```

<a id="sym-612812"></a>

## FGameInputBaseEditorModule::GetFullGameInputInstallerPath

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 190 · function

```
FString FGameInputBaseEditorModule::GetFullGameInputInstallerPath()
```

AST · строки 190–193

```
192 Возвращает FPaths::ConvertRelativePathToFull(FPaths::EngineDir() + TEXT("Extras/Redist/en-us/GameInputRedist.msi"))
```

<a id="sym-612813"></a>

## FGameInputBaseEditorModule::ExecuteGameInputInstaller

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 199 · function

```
uint32 FGameInputBaseEditorModule::ExecuteGameInputInstaller()
```

AST · строки 199–235

```
205 Ветка препроцессора — #if PLATFORM_WINDOWS
206   Объявляет — const FString GameInputInstallerPath = GetFullGameInputInstallerPath();
208   Вызывает UE_LOGF(LogGameInput, Log, "Starting the game input installer: %ls", *GameInputInstallerPath)
211   Объявляет — SHELLEXECUTEINFO ShellExecuteInfo;
212   Вызывает ZeroMemory(&ShellExecuteInfo, sizeof(ShellExecuteInfo))
213   Записывает в ShellExecuteInfo.cbSize значение sizeof(ShellExecuteInfo)
214   Записывает в ShellExecuteInfo.fMask значение SEE_MASK_NOCLOSEPROCESS
215   Записывает в ShellExecuteInfo.nShow значение SW_SHOWNORMAL
216   Записывает в ShellExecuteInfo.lpFile значение *GameInputInstallerPath
218   Если (!ShellExecuteExW(&ShellExecuteInfo))
220     Вызывает UE_LOGF(LogGameInput, Error, "Failed to run the game input installer: %ls", *GameInputInstallerPath)
221     Возвращает 9000
225   Вызывает WaitForSingleObject(ShellExecuteInfo.hProcess, INFINITE)
227   Объявляет — DWORD ProcessExitCode = 0;
228   Вызывает GetExitCodeProcess(ShellExecuteInfo.hProcess, &ProcessExitCode)
229   Вызывает CloseHandle(ShellExecuteInfo.hProcess)
231   Возвращает (uint32)ProcessExitCode
232   Ветка препроцессора — #else
233     Возвращает 0
```

<a id="sym-612814"></a>

## FGameInputBaseEditorModule::RunGameInputInstallerUserFlow

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 240 · function

```
void FGameInputBaseEditorModule::RunGameInputInstallerUserFlow()
```

AST · строки 240–298

```
243 Объявляет — const FString GameInputInstallerPath = GetFullGameInputInstallerPath();
245 Если (!IFileManager::Get().FileExists(*GameInputInstallerPath))
247   Вызывает UE_LOGF(LogGameInput, Error, "Failed to locate the Game Input Installer: %ls", *GameInputInstallerPath)
248   Завершает вызов без значения
252 Если (!PromptUserToInstallGameInput())
254   Вызывает UE_LOGF(LogGameInput, Warning, "Game Input was not detected, and the user has denied installation. Some input devices may not work.")
255   Завершает вызов без значения
258 Объявляет — const uint32 ExitCode = ExecuteGameInputInstaller();
260 Объявляет — const bool bSuccessfulInstall = ExitCode == 0 || ExitCode == 1638;
262 Вызывает UE_LOGF(LogGameInput, Display, "Game Input Installer returned exit code %d", ExitCode)
265 Если (!bSuccessfulInstall)
267   Объявляет — const FText InstallFailedMessage = FText::FormatOrdered(LOCTEXT("GameInputInstaller_Failed_Message", "Game Input installation failed with error code {0}\n\nSome input devices may not behave as expected."), ExitCode);
272   Объявляет — const FText InstallationSuccessMessageTitle = LOCTEXT("GameInputInstaller_Failed_Title", "Installation Failed");
276   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, InstallFailedMessage, InstallationSuccessMessageTitle)
277   Завершает вызов без значения
281 Объявляет — const FText RebootEditorPrompt = LOCTEXT("GameInput_RebootEditor_Prompt", "Game Input installation was a success! For the changes to take effect, you must restart the editor.\n\nWould you like to restart now?");
285 Объявляет — const FText InstallationSuccessMessageTitle = LOCTEXT("GameInput_InstallSuccess_Title", "Installation Successful");
289 Объявляет — const EAppReturnType::Type RebootEditorRes = FMessageDialog::Open(EAppMsgCategory::Success, EAppMsgType::YesNo, RebootEditorPrompt, InstallationSuccessMessageTitle);
291 Вызывает UE_CLOGF(RebootEditorRes == EAppReturnType::No, LogGameInput, Warning, "Game Input was installed successfully, but without restarting the editor some input devices may not work.")
293 Если (RebootEditorRes == EAppReturnType::Yes)
295   Объявляет — constexpr bool bWarn = false;
296   Вызывает FUnrealEdMisc::Get().RestartEditor(bWarn)
```

<a id="sym-612815"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GameInput/Source/GameInputBaseEditor/Private/GameInputBaseEditorModule.cpp, строка 302 · prototype

```
IMPLEMENT_MODULE(FGameInputBaseEditorModule,GameInputBaseEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-612816"></a>

## GameInput::v3::DEFINE_ENUM_FLAG_OPERATORS

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 541 · prototype

```
GameInput::v3::DEFINE_ENUM_FLAG_OPERATORS(GameInputRumbleMotors)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-612817"></a>

## GameInput::v3::GameInputControllerInfo::_Field_size_full_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 695 · prototype

```
GameInput::v3::GameInputControllerInfo::_Field_size_full_(controllerAxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-612818"></a>

## GameInput::v3::GameInputControllerInfo::_Field_size_full_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 697 · prototype

```
GameInput::v3::GameInputControllerInfo::_Field_size_full_(controllerButtonCount) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-612819"></a>

## GameInput::v3::GameInputControllerInfo::_Field_size_full_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 699 · prototype

```
GameInput::v3::GameInputControllerInfo::_Field_size_full_(controllerSwitchCount) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-612820"></a>

## GameInput::v3::GameInputDeviceInfo::_Field_size_full_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 866 · prototype

```
GameInput::v3::GameInputDeviceInfo::_Field_size_full_(forceFeedbackMotorCount) const
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-612821"></a>

## GameInput::v3::GameInputDeviceInfo::_Field_size_full_opt_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 869 · prototype

```
GameInput::v3::GameInputDeviceInfo::_Field_size_full_opt_(inputReportCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-612822"></a>

## GameInput::v3::GameInputDeviceInfo::_Field_size_full_opt_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 872 · prototype

```
GameInput::v3::GameInputDeviceInfo::_Field_size_full_opt_(outputReportCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-612823"></a>

## GameInput::v3::GameInputHapticInfo::_Field_size_full_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 879 · prototype

```
GameInput::v3::GameInputHapticInfo::_Field_size_full_(locationCount)
```

[Одноимённые определения макроса](macros.md#macro-2063)

<a id="sym-612824"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1005 · prototype

```
GameInput::v3::IFACEMETHOD_(uint64_t,GetCurrentTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-612825"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1007 · prototype

```
GameInput::v3::IFACEMETHOD(GetCurrentReading)
```

Реализация для этой записи пока не установлена.

<a id="sym-612826"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1012 · prototype

```
GameInput::v3::IFACEMETHOD(GetNextReading)
```

Реализация для этой записи пока не установлена.

<a id="sym-612827"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1018 · prototype

```
GameInput::v3::IFACEMETHOD(GetPreviousReading)
```

Реализация для этой записи пока не установлена.

<a id="sym-612828"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1024 · prototype

```
GameInput::v3::IFACEMETHOD(RegisterReadingCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-612829"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1031 · prototype

```
GameInput::v3::IFACEMETHOD(RegisterDeviceCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-612830"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1040 · prototype

```
GameInput::v3::IFACEMETHOD(RegisterSystemButtonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-612831"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1047 · prototype

```
GameInput::v3::IFACEMETHOD(RegisterKeyboardLayoutCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-612832"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1053 · prototype

```
GameInput::v3::IFACEMETHOD_(void,StopCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-612833"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1056 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,UnregisterCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-612834"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1059 · prototype

```
GameInput::v3::IFACEMETHOD(CreateDispatcher)
```

Реализация для этой записи пока не установлена.

<a id="sym-612835"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1062 · prototype

```
GameInput::v3::IFACEMETHOD(FindDeviceFromId)
```

Реализация для этой записи пока не установлена.

<a id="sym-612836"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1066 · prototype

```
GameInput::v3::IFACEMETHOD(FindDeviceFromPlatformString)
```

Реализация для этой записи пока не установлена.

<a id="sym-612837"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1070 · prototype

```
GameInput::v3::IFACEMETHOD_(void,SetFocusPolicy)
```

Реализация для этой записи пока не установлена.

<a id="sym-612838"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1073 · prototype

```
GameInput::v3::IFACEMETHOD(CreateAggregateDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-612839"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1077 · prototype

```
GameInput::v3::IFACEMETHOD(DisableAggregateDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-612840"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1083 · prototype

```
GameInput::v3::IFACEMETHOD_(void,GetDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-612841"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1086 · prototype

```
GameInput::v3::IFACEMETHOD_(void,GetReportInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612842"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1089 · prototype

```
GameInput::v3::IFACEMETHOD_(size_t,GetRawDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-612843"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1091 · prototype

```
GameInput::v3::IFACEMETHOD_(size_t,GetRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-612844"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1095 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,SetRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-612845"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1102 · prototype

```
GameInput::v3::IFACEMETHOD_(GameInputKind,GetInputKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-612846"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1104 · prototype

```
GameInput::v3::IFACEMETHOD_(uint64_t,GetTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-612847"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1106 · prototype

```
GameInput::v3::IFACEMETHOD_(void,GetDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-612848"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1109 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetControllerAxisCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-612849"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1111 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetControllerAxisState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612850"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1115 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetControllerButtonCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-612851"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1117 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetControllerButtonState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612852"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1121 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetControllerSwitchCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-612853"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1123 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetControllerSwitchState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612854"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1127 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetKeyCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-612855"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1129 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetKeyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612856"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1133 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetMouseState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612857"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1136 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetSensorsState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612858"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1139 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetArcadeStickState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612859"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1142 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetFlightStickState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612860"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1145 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetGamepadState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612861"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1148 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetRacingWheelState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612862"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1151 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetRawReport)
```

Реализация для этой записи пока не установлена.

<a id="sym-612863"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1157 · prototype

```
GameInput::v3::IFACEMETHOD(GetDeviceInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612864"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1160 · prototype

```
GameInput::v3::IFACEMETHOD(GetHapticInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612865"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1163 · prototype

```
GameInput::v3::IFACEMETHOD_(GameInputDeviceStatus,GetDeviceStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-612866"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1165 · prototype

```
GameInput::v3::IFACEMETHOD(CreateForceFeedbackEffect)
```

Реализация для этой записи пока не установлена.

<a id="sym-612867"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1170 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,IsForceFeedbackMotorPoweredOn)
```

Реализация для этой записи пока не установлена.

<a id="sym-612868"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1173 · prototype

```
GameInput::v3::IFACEMETHOD_(void,SetForceFeedbackMotorGain)
```

Реализация для этой записи пока не установлена.

<a id="sym-612869"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1177 · prototype

```
GameInput::v3::IFACEMETHOD_(void,SetRumbleState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612870"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1180 · prototype

```
GameInput::v3::IFACEMETHOD(DirectInputEscape)
```

Реализация для этой записи пока не установлена.

<a id="sym-612871"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1188 · prototype

```
GameInput::v3::IFACEMETHOD(CreateInputMapper)
```

Реализация для этой записи пока не установлена.

<a id="sym-612872"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1191 · prototype

```
GameInput::v3::IFACEMETHOD(GetExtraAxisCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-612873"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1195 · prototype

```
GameInput::v3::IFACEMETHOD(GetExtraButtonCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-612874"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1199 · prototype

```
GameInput::v3::IFACEMETHOD(GetExtraAxisIndexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-612875"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1204 · prototype

```
GameInput::v3::IFACEMETHOD(GetExtraButtonIndexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-612876"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1209 · prototype

```
GameInput::v3::IFACEMETHOD(CreateRawDeviceReport)
```

Реализация для этой записи пока не установлена.

<a id="sym-612877"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1214 · prototype

```
GameInput::v3::IFACEMETHOD(SendRawDeviceOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-612878"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1220 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,Dispatch)
```

Реализация для этой записи пока не установлена.

<a id="sym-612879"></a>

## GameInput::v3::IFACEMETHOD

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1223 · prototype

```
GameInput::v3::IFACEMETHOD(OpenWaitHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-612880"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1229 · prototype

```
GameInput::v3::IFACEMETHOD_(void,GetDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-612881"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1232 · prototype

```
GameInput::v3::IFACEMETHOD_(uint32_t,GetMotorIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-612882"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1234 · prototype

```
GameInput::v3::IFACEMETHOD_(float,GetGain)
```

Реализация для этой записи пока не установлена.

<a id="sym-612883"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1236 · prototype

```
GameInput::v3::IFACEMETHOD_(void,SetGain)
```

Реализация для этой записи пока не установлена.

<a id="sym-612884"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1239 · prototype

```
GameInput::v3::IFACEMETHOD_(void,GetParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-612885"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1242 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,SetParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-612886"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1245 · prototype

```
GameInput::v3::IFACEMETHOD_(GameInputFeedbackEffectState,GetState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612887"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1247 · prototype

```
GameInput::v3::IFACEMETHOD_(void,SetState)
```

Реализация для этой записи пока не установлена.

<a id="sym-612888"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1253 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetArcadeStickButtonMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612889"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1257 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetFlightStickAxisMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612890"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1261 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetFlightStickButtonMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612891"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1265 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetGamepadAxisMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612892"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1269 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetGamepadButtonMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612893"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1273 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetRacingWheelAxisMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612894"></a>

## GameInput::v3::IFACEMETHOD_

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1277 · prototype

```
GameInput::v3::IFACEMETHOD_(bool,GetRacingWheelButtonMappingInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-612895"></a>

## GameInput::v3::GameInputInitialize

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1282 · prototype

```
STDAPI GameInput::v3::GameInputInitialize(_In_ REFIID riid,_COM_Outptr_ LPVOID * ppv)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1289](symbols-0613.md#sym-612896)

<a id="sym-612896"></a>

## GameInput::v3::GameInputCreate

Plugins/Runtime/GameInput/Source/GameInputWindowsLibrary/ThirdParty/GameInput.h, строка 1286 · function

```
HRESULT GameInput::v3::GameInputCreate(_COM_Outptr_ IGameInput ** gameInput)
```

AST · строки 1286–1292

```
1289 Возвращает GameInputInitialize( IID_IGameInput, reinterpret_cast<void**>(gameInput))
```

<a id="sym-612897"></a>

## UAbilityAsync::Cancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync.cpp, строка 9 · function

```
void UAbilityAsync::Cancel()
```

AST · строки 9–13

```
11 Вызывает EndAction()
12 Вызывает Super::Cancel()
```

<a id="sym-612898"></a>

## UAbilityAsync::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync.cpp, строка 15 · function

```
void UAbilityAsync::EndAction()
```

AST · строки 15–22

```
20 Вызывает SetAbilitySystemComponent(nullptr)
21 Вызывает SetReadyToDestroy()
```

<a id="sym-612899"></a>

## UAbilityAsync::ShouldBroadcastDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync.cpp, строка 24 · function

```
bool UAbilityAsync::ShouldBroadcastDelegates() const
```

AST · строки 24–33

```
27 Если (GetAbilitySystemComponent() != nullptr)
29   Возвращает true
32 Возвращает false
```

<a id="sym-612900"></a>

## UAbilityAsync::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync.cpp, строка 35 · function

```
UAbilitySystemComponent * UAbilityAsync::GetAbilitySystemComponent() const
```

Возвращает результат AbilitySystemComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает AbilitySystemComponent.Get()
```

<a id="sym-612901"></a>

## UAbilityAsync::SetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync.cpp, строка 40 · function

```
void UAbilityAsync::SetAbilitySystemComponent(UAbilitySystemComponent * InAbilitySystemComponent)
```

Выполняет присваивание AbilitySystemComponent из InAbilitySystemComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в AbilitySystemComponent значение InAbilitySystemComponent
```

<a id="sym-612902"></a>

## UAbilityAsync::SetAbilityActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync.cpp, строка 45 · function

```
void UAbilityAsync::SetAbilityActor(AActor * InActor)
```

AST · строки 45–48

```
47 Записывает в AbilitySystemComponent значение UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(InActor)
```

<a id="sym-612903"></a>

## UAbilityAsync_WaitAttributeChanged::WaitForAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitAttributeChanged.cpp, строка 9 · function

```
UAbilityAsync_WaitAttributeChanged * UAbilityAsync_WaitAttributeChanged::WaitForAttributeChanged(AActor * TargetActor,FGameplayAttribute Attribute,bool OnlyTriggerOnce)
```

AST · строки 9–16

```
11 Объявляет — UAbilityAsync_WaitAttributeChanged* MyObj = NewObject<UAbilityAsync_WaitAttributeChanged>();
12 Вызывает MyObj->SetAbilityActor(TargetActor)
13 Записывает в MyObj->Attribute значение Attribute
14 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
15 Возвращает MyObj
```

<a id="sym-612904"></a>

## UAbilityAsync_WaitAttributeChanged::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitAttributeChanged.cpp, строка 18 · function

```
void UAbilityAsync_WaitAttributeChanged::Activate()
```

AST · строки 18–30

```
20 Вызывает Super::Activate()
22 Если (UAbilitySystemComponent* ASC = GetAbilitySystemComponent())
24   Записывает в MyHandle значение ASC->GetGameplayAttributeValueChangeDelegate(Attribute).AddUObject(this, &ThisClass::OnAttributeChanged)
26 Иначе
28   Вызывает EndAction()
```

<a id="sym-612905"></a>

## UAbilityAsync_WaitAttributeChanged::OnAttributeChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitAttributeChanged.cpp, строка 32 · function

```
void UAbilityAsync_WaitAttributeChanged::OnAttributeChanged(const FOnAttributeChangeData & ChangeData)
```

AST · строки 32–47

```
34 Если (ShouldBroadcastDelegates())
36   Вызывает Changed.Broadcast(ChangeData.Attribute, ChangeData.NewValue, ChangeData.OldValue)
38   Если (OnlyTriggerOnce)
40     Вызывает EndAction()
43 Иначе
45   Вызывает EndAction()
```

<a id="sym-612906"></a>

## UAbilityAsync_WaitAttributeChanged::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitAttributeChanged.cpp, строка 49 · function

```
void UAbilityAsync_WaitAttributeChanged::EndAction()
```

AST · строки 49–56

```
51 Если (UAbilitySystemComponent* ASC = GetAbilitySystemComponent())
53   Вызывает ASC->GetGameplayAttributeValueChangeDelegate(Attribute).Remove(MyHandle)
55 Вызывает Super::EndAction()
```

<a id="sym-612907"></a>

## UAbilityAsync_WaitGameplayEffectApplied::WaitGameplayEffectAppliedToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.cpp, строка 10 · function

```
UAbilityAsync_WaitGameplayEffectApplied * UAbilityAsync_WaitGameplayEffectApplied::WaitGameplayEffectAppliedToActor(AActor * TargetActor,const FGameplayTargetDataFilterHandle SourceFilter,FGameplayTagRequirements SourceTagRequirements,FGameplayTagRequirements TargetTagRequirements,FGameplayTagRequirements AssetTagRequirements,FGameplayTagRequirements GrantedTagRequirements,bool TriggerOnce,bool ListenForPeriodicEffect)
```

AST · строки 10–22

```
12 Объявляет — UAbilityAsync_WaitGameplayEffectApplied* MyObj = NewObject<UAbilityAsync_WaitGameplayEffectApplied>();
13 Вызывает MyObj->SetAbilityActor(TargetActor)
14 Записывает в MyObj->Filter значение SourceFilter
15 Записывает в MyObj->SourceTagRequirements значение SourceTagRequirements
16 Записывает в MyObj->TargetTagRequirements значение TargetTagRequirements
17 Записывает в MyObj->AssetTagRequirements значение AssetTagRequirements
18 Записывает в MyObj->GrantedTagRequirements значение GrantedTagRequirements
19 Записывает в MyObj->TriggerOnce значение TriggerOnce
20 Записывает в MyObj->ListenForPeriodicEffects значение ListenForPeriodicEffect
21 Возвращает MyObj
```

<a id="sym-612908"></a>

## UAbilityAsync_WaitGameplayEffectApplied::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.cpp, строка 24 · function

```
void UAbilityAsync_WaitGameplayEffectApplied::Activate()
```

AST · строки 24–40

```
26 Вызывает Super::Activate()
28 Если (UAbilitySystemComponent* ASC = GetAbilitySystemComponent())
30   Записывает в OnApplyGameplayEffectCallbackDelegateHandle значение ASC->OnGameplayEffectAppliedDelegateToSelf.AddUObject(this, &UAbilityAsync_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback)
31   Если (ListenForPeriodicEffects)
33     Записывает в OnPeriodicGameplayEffectExecuteCallbackDelegateHandle значение ASC->OnPeriodicGameplayEffectExecuteDelegateOnSelf.AddUObject(this, &UAbilityAsync_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback)
36 Иначе
38   Вызывает EndAction()
```

<a id="sym-612909"></a>

## UAbilityAsync_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.cpp, строка 42 · function

```
void UAbilityAsync_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 42–105

```
44 Объявляет — AActor* AvatarActor = Target ? Target->GetAvatarActor_Direct() : nullptr;
46 Если (!Filter.FilterPassesForActor(AvatarActor))
48   Завершает вызов без значения
50 Если (!SourceTagRequirements.RequirementsMet(*SpecApplied.CapturedSourceTags.GetAggregatedTags()))
52   Завершает вызов без значения
54 Если (!TargetTagRequirements.RequirementsMet(*SpecApplied.CapturedTargetTags.GetAggregatedTags()))
56   Завершает вызов без значения
58 Объявляет — FGameplayTagContainer AllAssetTags;
59 Вызывает SpecApplied.GetAllAssetTags(AllAssetTags)
60 Если (!AssetTagRequirements.RequirementsMet(AllAssetTags))
62   Вызывает ABILITY_LOG(Verbose, TEXT("AbilityAsync_WaitGameplayEffectApplied: Not triggering for Applied Spec: %s, AssetTagRequirements not passed: %s"), *SpecApplied.ToSimpleString(), *AssetTagRequirements.ToString())
63   Завершает вызов без значения
66 Объявляет — FGameplayTagContainer AllGrantedTags;
67 Вызывает SpecApplied.GetAllGrantedTags(AllGrantedTags)
68 Если (!GrantedTagRequirements.RequirementsMet(AllGrantedTags))
70   Вызывает ABILITY_LOG(Verbose, TEXT("AbilityAsync_WaitGameplayEffectApplied: Not triggering for Applied Spec: %s, GrantedTagRequirements not passed: %s"), *SpecApplied.ToSimpleString(), *GrantedTagRequirements.ToString())
71   Завершает вызов без значения
77 Объявляет — const TSubclassOf<UGameplayEffect> EffectClass = SpecApplied.Def ? SpecApplied.Def->GetClass() : nullptr;
78 Если (BroadcastingEffectStack.Contains(EffectClass))
80   Вызывает ABILITY_LOG(Error, TEXT("AbilityAsync_WaitGameplayEffectApplied: recursive application of '%s' detected. This could cause an infinite loop, ignoring broadcast. Current stack: %s"), *GetNameSafe(EffectClass), *GetBroadcastingEffectStackString())
81   Завершает вызов без значения
83 Иначе
83   Если (UE_LOG_ACTIVE(LogAbilitySystem, VeryVerbose) && !BroadcastingEffectStack.IsEmpty())
85     Вызывает ABILITY_LOG(VeryVerbose, TEXT("AbilityAsync_WaitGameplayEffectApplied: application of '%s' causes no recursion. Current stack: %s"), *GetNameSafe(EffectClass), *GetBroadcastingEffectStackString())
88 Объявляет — FGameplayEffectSpecHandle SpecHandle(new FGameplayEffectSpec(SpecApplied));
90 Если (ShouldBroadcastDelegates())
92   Вызывает BroadcastingEffectStack.Add(EffectClass)
93   Вызывает OnApplied.Broadcast(AvatarActor, SpecHandle, ActiveHandle)
94   Вызывает BroadcastingEffectStack.RemoveSingle(EffectClass)
96   Если (TriggerOnce)
98     Вызывает EndAction()
101 Иначе
103   Вызывает EndAction()
```

<a id="sym-612910"></a>

## UAbilityAsync_WaitGameplayEffectApplied::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.cpp, строка 107 · function

```
void UAbilityAsync_WaitGameplayEffectApplied::EndAction()
```

AST · строки 107–118

```
109 Если (UAbilitySystemComponent* ASC = GetAbilitySystemComponent())
111   Если (OnPeriodicGameplayEffectExecuteCallbackDelegateHandle.IsValid())
113     Вызывает ASC->OnPeriodicGameplayEffectExecuteDelegateOnSelf.Remove(OnPeriodicGameplayEffectExecuteCallbackDelegateHandle)
115   Вызывает ASC->OnGameplayEffectAppliedDelegateToSelf.Remove(OnApplyGameplayEffectCallbackDelegateHandle)
117 Вызывает Super::EndAction()
```

<a id="sym-612911"></a>

## UAbilityAsync_WaitGameplayEffectApplied::GetBroadcastingEffectStackString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEffectApplied.cpp, строка 120 · function

```
FString UAbilityAsync_WaitGameplayEffectApplied::GetBroadcastingEffectStackString() const
```

AST · строки 120–129

```
122 Объявляет — TArray<FString> AllEffectNames;
123 Перебор — for (const TSubclassOf<UGameplayEffect>& ExistingEffectClass : BroadcastingEffectStack)
125   Вызывает AllEffectNames.Add(GetNameSafe(ExistingEffectClass))
128 Возвращает FString::Join(AllEffectNames, TEXT(","))
```

<a id="sym-612912"></a>

## UAbilityAsync_WaitGameplayEvent::WaitGameplayEventToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEvent.cpp, строка 9 · function

```
UAbilityAsync_WaitGameplayEvent * UAbilityAsync_WaitGameplayEvent::WaitGameplayEventToActor(AActor * TargetActor,FGameplayTag EventTag,bool OnlyTriggerOnce,bool OnlyMatchExact)
```

AST · строки 9–17

```
11 Объявляет — UAbilityAsync_WaitGameplayEvent* MyObj = NewObject<UAbilityAsync_WaitGameplayEvent>();
12 Вызывает MyObj->SetAbilityActor(TargetActor)
13 Записывает в MyObj->Tag значение EventTag
14 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
15 Записывает в MyObj->OnlyMatchExact значение OnlyMatchExact
16 Возвращает MyObj
```

<a id="sym-612913"></a>

## UAbilityAsync_WaitGameplayEvent::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEvent.cpp, строка 19 · function

```
void UAbilityAsync_WaitGameplayEvent::Activate()
```

AST · строки 19–39

```
21 Вызывает Super::Activate()
23 Объявляет — UAbilitySystemComponent* ASC = GetAbilitySystemComponent();
24 Если (ASC)
26   Если (OnlyMatchExact)
28     Записывает в MyHandle значение ASC->GenericGameplayEventCallbacks.FindOrAdd(Tag).AddUObject(this, &UAbilityAsync_WaitGameplayEvent::GameplayEventCallback)
30   Иначе
32     Записывает в MyHandle значение ASC->AddGameplayEventTagContainerDelegate(FGameplayTagContainer(Tag), FGameplayEventTagMulticastDelegate::FDelegate::CreateUObject(this, &UAbilityAsync_WaitGameplayEvent::GameplayEventContainerCallback))
35 Иначе
37   Вызывает EndAction()
```

<a id="sym-612914"></a>

## UAbilityAsync_WaitGameplayEvent::GameplayEventCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEvent.cpp, строка 41 · function

```
void UAbilityAsync_WaitGameplayEvent::GameplayEventCallback(const FGameplayEventData * Payload)
```

Передаёт управление GameplayEventContainerCallback с аргументами Tag, Payload. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает GameplayEventContainerCallback(Tag, Payload)
```

<a id="sym-612915"></a>

## UAbilityAsync_WaitGameplayEvent::GameplayEventContainerCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEvent.cpp, строка 46 · function

```
void UAbilityAsync_WaitGameplayEvent::GameplayEventContainerCallback(FGameplayTag MatchingTag,const FGameplayEventData * Payload)
```

AST · строки 46–63

```
48 Если (ShouldBroadcastDelegates())
50   Объявляет — FGameplayEventData TempPayload = *Payload;
51   Записывает в TempPayload.EventTag значение MatchingTag
52   Вызывает EventReceived.Broadcast(MoveTemp(TempPayload))
54   Если (OnlyTriggerOnce)
56     Вызывает EndAction()
59 Иначе
61   Вызывает EndAction()
```

<a id="sym-612916"></a>

## UAbilityAsync_WaitGameplayEvent::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayEvent.cpp, строка 65 · function

```
void UAbilityAsync_WaitGameplayEvent::EndAction()
```

AST · строки 65–81

```
67 Объявляет — UAbilitySystemComponent* ASC = GetAbilitySystemComponent();
68 Если (ASC && MyHandle.IsValid())
70   Если (OnlyMatchExact)
72     Вызывает ASC->GenericGameplayEventCallbacks.FindOrAdd(Tag).Remove(MyHandle)
74   Иначе
76     Вызывает ASC->RemoveGameplayEventTagContainerDelegate(FGameplayTagContainer(Tag), MyHandle)
80 Вызывает Super::EndAction()
```

<a id="sym-612917"></a>

## UAbilityAsync_WaitGameplayTag::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 10 · function

```
void UAbilityAsync_WaitGameplayTag::Activate()
```

AST · строки 10–34

```
12 Вызывает Super::Activate()
14 Вызывает check(TargetCount >= 0)
15 Объявляет — UAbilitySystemComponent* ASC = GetAbilitySystemComponent();
16 Если (ASC && ShouldBroadcastDelegates())
18   Записывает в MyHandle значение ASC->RegisterGameplayTagEvent(Tag).AddUObject(this, &UAbilityAsync_WaitGameplayTag::GameplayTagCallback)
20   Если ((TargetCount == 0 && ASC->GetTagCount(Tag) == 0) || (TargetCount > 0 && ASC->GetTagCount(Tag) >= TargetCount))
22     Вызывает BroadcastDelegate()
23     Если (OnlyTriggerOnce)
25       Вызывает EndAction()
29 Иначе
31   Вызывает ABILITY_LOG(Warning, TEXT("%s: AbilitySystemComponent is nullptr! Could not register for gameplay tag event with Tag = %s."), *GetName(), *Tag.GetTagName().ToString())
32   Вызывает EndAction()
```

<a id="sym-612918"></a>

## UAbilityAsync_WaitGameplayTag::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 36 · function

```
void UAbilityAsync_WaitGameplayTag::GameplayTagCallback(const FGameplayTag InTag,int32 NewCount)
```

AST · строки 36–53

```
38 Если (NewCount == TargetCount)
40   Если (ShouldBroadcastDelegates())
42     Вызывает BroadcastDelegate()
43     Если (OnlyTriggerOnce)
45       Вызывает EndAction()
48   Иначе
50     Вызывает EndAction()
```

<a id="sym-612919"></a>

## UAbilityAsync_WaitGameplayTag::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 55 · function

```
void UAbilityAsync_WaitGameplayTag::BroadcastDelegate()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-612920"></a>

## UAbilityAsync_WaitGameplayTag::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 59 · function

```
void UAbilityAsync_WaitGameplayTag::EndAction()
```

AST · строки 59–67

```
61 Объявляет — UAbilitySystemComponent* ASC = GetAbilitySystemComponent();
62 Если (ASC && MyHandle.IsValid())
64   Вызывает ASC->RegisterGameplayTagEvent(Tag).Remove(MyHandle)
66 Вызывает Super::EndAction()
```

<a id="sym-612921"></a>

## UAbilityAsync_WaitGameplayTagAdded::WaitGameplayTagAddToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 70 · function

```
UAbilityAsync_WaitGameplayTagAdded * UAbilityAsync_WaitGameplayTagAdded::WaitGameplayTagAddToActor(AActor * TargetActor,FGameplayTag Tag,bool OnlyTriggerOnce)
```

AST · строки 70–79

```
72 Объявляет — UAbilityAsync_WaitGameplayTagAdded* MyObj = NewObject<UAbilityAsync_WaitGameplayTagAdded>();
73 Вызывает MyObj->SetAbilityActor(TargetActor)
74 Записывает в MyObj->Tag значение Tag
75 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
76 Записывает в MyObj->TargetCount значение 1
78 Возвращает MyObj
```

<a id="sym-612922"></a>

## UAbilityAsync_WaitGameplayTagAdded::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 81 · function

```
void UAbilityAsync_WaitGameplayTagAdded::BroadcastDelegate()
```

Передаёт управление Added.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Added.Broadcast()
```

<a id="sym-612923"></a>

## UAbilityAsync_WaitGameplayTagRemoved::WaitGameplayTagRemoveFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 87 · function

```
UAbilityAsync_WaitGameplayTagRemoved * UAbilityAsync_WaitGameplayTagRemoved::WaitGameplayTagRemoveFromActor(AActor * TargetActor,FGameplayTag Tag,bool OnlyTriggerOnce)
```

AST · строки 87–96

```
89 Объявляет — UAbilityAsync_WaitGameplayTagRemoved* MyObj = NewObject<UAbilityAsync_WaitGameplayTagRemoved>();
90 Вызывает MyObj->SetAbilityActor(TargetActor)
91 Записывает в MyObj->Tag значение Tag
92 Записывает в MyObj->OnlyTriggerOnce значение OnlyTriggerOnce
93 Записывает в MyObj->TargetCount значение 0
95 Возвращает MyObj
```

<a id="sym-612924"></a>

## UAbilityAsync_WaitGameplayTagRemoved::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTag.cpp, строка 98 · function

```
void UAbilityAsync_WaitGameplayTagRemoved::BroadcastDelegate()
```

Передаёт управление Removed.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Removed.Broadcast()
```

<a id="sym-612925"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.cpp, строка 10 · function

```
void UAbilityAsync_WaitGameplayTagCountChanged::Activate()
```

AST · строки 10–24

```
12 Вызывает Super::Activate()
14 Объявляет — UAbilitySystemComponent* ASC = GetAbilitySystemComponent();
15 Если (ASC && ShouldBroadcastDelegates())
17   Записывает в GameplayTagCountChangedHandle значение ASC->RegisterGameplayTagEvent(Tag, EGameplayTagEventType::AnyCountChange).AddUObject(this, &UAbilityAsync_WaitGameplayTagCountChanged::GameplayTagCallback)
19 Иначе
21   Вызывает ABILITY_LOG(Warning, TEXT("%s: AbilitySystemComponent is nullptr! Could not register for gameplay tag event with Tag = %s."), *GetName(), *Tag.GetTagName().ToString())
22   Вызывает EndAction()
```

<a id="sym-612926"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.cpp, строка 26 · function

```
void UAbilityAsync_WaitGameplayTagCountChanged::EndAction()
```

AST · строки 26–35

```
28 Объявляет — UAbilitySystemComponent* ASC = GetAbilitySystemComponent();
29 Если (ASC && GameplayTagCountChangedHandle.IsValid())
31   Вызывает ASC->RegisterGameplayTagEvent(Tag).Remove(GameplayTagCountChangedHandle)
32   Вызывает GameplayTagCountChangedHandle.Reset()
34 Вызывает Super::EndAction()
```

<a id="sym-612927"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.cpp, строка 37 · function

```
void UAbilityAsync_WaitGameplayTagCountChanged::GameplayTagCallback(const FGameplayTag InTag,int32 NewCount)
```

AST · строки 37–47

```
39 Если (ShouldBroadcastDelegates())
41   Вызывает TagCountChanged.Broadcast(NewCount)
43 Иначе
45   Вызывает EndAction()
```

<a id="sym-612928"></a>

## UAbilityAsync_WaitGameplayTagCountChanged::WaitGameplayTagCountChangedOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagCountChanged.cpp, строка 49 · function

```
UAbilityAsync_WaitGameplayTagCountChanged * UAbilityAsync_WaitGameplayTagCountChanged::WaitGameplayTagCountChangedOnActor(AActor * TargetActor,FGameplayTag Tag)
```

AST · строки 49–69

```
51 Объявляет — UPackage* TransientPackage = GetTransientPackage();
52 Объявляет — FName UniqueActionName = NAME_None;
57 Если (TargetActor != nullptr)
59   Объявляет — const UClass* ThisClass = UAbilityAsync_WaitGameplayTagCountChanged::StaticClass();
60   Объявляет — const FName ActionNameConcat = FName(*FString::Printf(TEXT("%s_%s"), *TargetActor->GetName(), *ThisClass->GetName()));
61   Записывает в UniqueActionName значение ::MakeUniqueObjectName(TransientPackage, ThisClass, ActionNameConcat)
64 Объявляет — UAbilityAsync_WaitGameplayTagCountChanged* MyObj = NewObject<UAbilityAsync_WaitGameplayTagCountChanged>(TransientPackage, UniqueActionName);
65 Вызывает MyObj->SetAbilityActor(TargetActor)
66 Записывает в MyObj->Tag значение Tag
68 Возвращает MyObj
```

<a id="sym-612929"></a>

## UAbilityAsync_WaitGameplayTagQuery::WaitGameplayTagQueryOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.cpp, строка 10 · function

```
UAbilityAsync_WaitGameplayTagQuery * UAbilityAsync_WaitGameplayTagQuery::WaitGameplayTagQueryOnActor(AActor * TargetActor,const FGameplayTagQuery TagQuery,const EWaitGameplayTagQueryTriggerCondition TriggerCondition,const bool bOnlyTriggerOnce)
```

AST · строки 10–22

```
15 Объявляет — UAbilityAsync_WaitGameplayTagQuery* MyObj = NewObject<UAbilityAsync_WaitGameplayTagQuery>();
16 Вызывает MyObj->SetAbilityActor(TargetActor)
17 Записывает в MyObj->TagQuery значение TagQuery
18 Записывает в MyObj->TriggerCondition значение TriggerCondition
19 Записывает в MyObj->bOnlyTriggerOnce значение bOnlyTriggerOnce
21 Возвращает MyObj
```

<a id="sym-612930"></a>

## UAbilityAsync_WaitGameplayTagQuery::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.cpp, строка 24 · function

```
void UAbilityAsync_WaitGameplayTagQuery::Activate()
```

AST · строки 24–54

```
26 Вызывает Super::Activate()
28 Объявляет — UAbilitySystemComponent* ASC = ShouldBroadcastDelegates() ? GetAbilitySystemComponent() : nullptr;
29 Если (ASC != nullptr)
32   Записывает в bQueryState значение TriggerCondition != EWaitGameplayTagQueryTriggerCondition::WhenTrue
34   Объявляет — TArray<FGameplayTag> QueryTags;
35   Вызывает TagQuery.GetGameplayTagArray(QueryTags)
37   Перебор — for (const FGameplayTag& Tag : QueryTags)
39     Если (!TagHandleMap.Contains(Tag))
41       Вызывает UpdateTargetTags(Tag, ASC->GetTagCount(Tag))
42       Вызывает TagHandleMap.Add(Tag, ASC->RegisterGameplayTagEvent(Tag).AddUObject(this, &UAbilityAsync_WaitGameplayTagQuery::UpdateTargetTags))
46   Вызывает EvaluateTagQuery()
48   Записывает в bRegisteredCallbacks значение true
50 Иначе
52   Вызывает EndAction()
```

<a id="sym-612931"></a>

## UAbilityAsync_WaitGameplayTagQuery::EndAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.cpp, строка 56 · function

```
void UAbilityAsync_WaitGameplayTagQuery::EndAction()
```

AST · строки 56–73

```
58 Если (UAbilitySystemComponent* ASC = GetAbilitySystemComponent())
60   Перебор — for (TPair<FGameplayTag, FDelegateHandle> Pair : TagHandleMap)
62     Если (Pair.Value.IsValid())
64       Вызывает ASC->UnregisterGameplayTagEvent(Pair.Value, Pair.Key)
69 Вызывает TagHandleMap.Empty()
70 Вызывает TargetTags.Reset()
72 Вызывает Super::EndAction()
```

<a id="sym-612932"></a>

## UAbilityAsync_WaitGameplayTagQuery::ShouldBroadcastDelegates

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.cpp, строка 75 · function

```
bool UAbilityAsync_WaitGameplayTagQuery::ShouldBroadcastDelegates() const
```

AST · строки 75–78

```
77 Возвращает !TagQuery.IsEmpty() && Super::ShouldBroadcastDelegates()
```

<a id="sym-612933"></a>

## UAbilityAsync_WaitGameplayTagQuery::UpdateTargetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.cpp, строка 80 · function

```
void UAbilityAsync_WaitGameplayTagQuery::UpdateTargetTags(const FGameplayTag Tag,int32 NewCount)
```

AST · строки 80–102

```
82 Если (ShouldBroadcastDelegates())
84   Если (NewCount <= 0)
86     Вызывает TargetTags.RemoveTag(Tag)
88   Иначе
90     Вызывает TargetTags.AddTag(Tag)
93   Если (bRegisteredCallbacks)
95     Вызывает EvaluateTagQuery()
98 Иначе
100   Вызывает EndAction()
```

<a id="sym-612934"></a>

## UAbilityAsync_WaitGameplayTagQuery::EvaluateTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/Async/AbilityAsync_WaitGameplayTagQuery.cpp, строка 104 · function

```
void UAbilityAsync_WaitGameplayTagQuery::EvaluateTagQuery()
```

AST · строки 104–136

```
106 Если (TagQuery.IsEmpty())
108   Завершает вызов без значения
111 Объявляет — const bool bMatchesQuery = TagQuery.Matches(TargetTags);
112 Объявляет — const bool bStateChanged = bMatchesQuery != bQueryState;
113 Записывает в bQueryState значение bMatchesQuery
115 Объявляет — bool bTriggerDelegate = false;
116 Если (bStateChanged)
118   Если (TriggerCondition == EWaitGameplayTagQueryTriggerCondition::WhenTrue && bQueryState)
120     Записывает в bTriggerDelegate значение true
122   Иначе
122     Если (TriggerCondition == EWaitGameplayTagQueryTriggerCondition::WhenFalse && !bQueryState)
124       Записывает в bTriggerDelegate значение true
128 Если (bTriggerDelegate)
130   Вызывает Triggered.Broadcast()
131   Если (bOnlyTriggerOnce)
133     Вызывает EndAction()
```

<a id="sym-612935"></a>

## UGameplayAbility::UGameplayAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 64 · function

```
UGameplayAbility::UGameplayAbility(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–107

```
65 Инициализирует — : Super(ObjectInitializer)
67 Объявляет — auto ImplementedInBlueprint = [](const UFunction* Func) -> bool { return Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass()); };
74 Объявляет — static FName FuncName = FName(TEXT("K2_ShouldAbilityRespondToEvent"));
75 Объявляет — UFunction* ShouldRespondFunction = GetClass()->FindFunctionByName(FuncName);
76 Записывает в bHasBlueprintShouldAbilityRespondToEvent значение ImplementedInBlueprint(ShouldRespondFunction)
79 Объявляет — static FName FuncName = FName(TEXT("K2_CanActivateAbility"));
80 Объявляет — UFunction* CanActivateFunction = GetClass()->FindFunctionByName(FuncName);
81 Записывает в bHasBlueprintCanUse значение ImplementedInBlueprint(CanActivateFunction)
84 Объявляет — static FName FuncName = FName(TEXT("K2_ActivateAbility"));
85 Объявляет — UFunction* ActivateFunction = GetClass()->FindFunctionByName(FuncName);
87 Если (ActivateFunction && (HasAnyFlags(RF_ClassDefaultObject) || ActivateFunction->IsValidLowLevelFast()))
89   Записывает в bHasBlueprintActivate значение ImplementedInBlueprint(ActivateFunction)
93 Объявляет — static FName FuncName = FName(TEXT("K2_ActivateAbilityFromEvent"));
94 Объявляет — UFunction* ActivateFunction = GetClass()->FindFunctionByName(FuncName);
95 Записывает в bHasBlueprintActivateFromEvent значение ImplementedInBlueprint(ActivateFunction)
98 Записывает в bServerRespectsRemoteAbilityCancellation значение true
99 Записывает в bReplicateInputDirectly значение false
100 Записывает в RemoteInstanceEnded значение false
102 Записывает в InstancingPolicy значение EGameplayAbilityInstancingPolicy::InstancedPerExecution
104 Записывает в NetSecurityPolicy значение EGameplayAbilityNetSecurityPolicy::ClientOrServer
106 Записывает в ScopeLockCount значение 0
```

<a id="sym-612936"></a>

## UGameplayAbility::UGameplayAbility::__anon5eb3f2310102

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 68 · function

```
bool UGameplayAbility::UGameplayAbility::__anon5eb3f2310102(const UFunction* Func)
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — []
69 Возвращает Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-612937"></a>

## UGameplayAbility::GetInstancingPolicy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 109 · function

```
EGameplayAbilityInstancingPolicy::Type UGameplayAbility::GetInstancingPolicy() const
```

AST · строки 109–118

```
111 Если (UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue)
113   Возвращает InstancingPolicy
116 Возвращает (InstancingPolicy != EGameplayAbilityInstancingPolicy::Type::NonInstanced) ? InstancingPolicy.GetValue() : EGameplayAbilityInstancingPolicy::Type::InstancedPerActor
```

<a id="sym-612938"></a>

## UGameplayAbility::GetWorld

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 120 · function

```
UWorld * UGameplayAbility::GetWorld() const
```

AST · строки 120–128

```
122 Если (!IsInstantiated())
125   Возвращает nullptr
127 Возвращает GetOuter()->GetWorld()
```

<a id="sym-612939"></a>

## UGameplayAbility::GetFunctionCallspace

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 130 · function

```
int32 UGameplayAbility::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 130–139

```
132 Если (HasAnyFlags(RF_ClassDefaultObject) || !IsSupportedForNetworking())
135   Возвращает GEngine->GetGlobalFunctionCallspace(Function, this, Stack)
137 Вызывает check(GetOuter() != nullptr)
138 Возвращает GetOuter()->GetFunctionCallspace(Function, Stack)
```

<a id="sym-612940"></a>

## UGameplayAbility::CallRemoteFunction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 141 · function

```
bool UGameplayAbility::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

AST · строки 141–171

```
144 Если (!IsValidChecked(this))
146   Вызывает ABILITY_LOG(Warning, TEXT("%s:CallRemoteFunction called while 'this' was invalid. Skipping the rest of the code."), *GetPathName())
147   Возвращает false
150 Вызывает check(!HasAnyFlags(RF_ClassDefaultObject))
151 Вызывает check(GetOuter() != nullptr)
153 Объявляет — AActor* Owner = CastChecked<AActor>(GetOuter());
155 Объявляет — bool bProcessed = false;
157 Объявляет — FWorldContext* const Context = GEngine->GetWorldContextFromWorld(GetWorld());
158 Если (Context != nullptr)
160   Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
162     Если (Driver.NetDriver != nullptr && Driver.NetDriver->ShouldReplicateFunction(Owner, Function))
164       Вызывает Driver.NetDriver->ProcessRemoteFunction(Owner, Function, Parameters, OutParms, Stack, this)
165       Записывает в bProcessed значение true
170 Возвращает bProcessed
```

<a id="sym-612941"></a>

## UGameplayAbility::SendGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 173 · function

```
void UGameplayAbility::SendGameplayEvent(FGameplayTag EventTag,FGameplayEventData Payload)
```

AST · строки 173–188

```
175 Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
177   Объявляет — using namespace UE::AbilitySystem::Private;
178   Если (EnumHasAnyFlags(static_cast<EAllowPredictiveGEFlags>(CVarAllowPredictiveGEFlagsValue), EAllowPredictiveGEFlags::AllowGameplayEventToApplyGE))
180     Объявляет — FScopedPredictionWindow NewScopedWindow(AbilitySystemComponent, true);
181     Вызывает AbilitySystemComponent->HandleGameplayEvent(EventTag, &Payload)
183   Иначе
185     Вызывает AbilitySystemComponent->HandleGameplayEvent(EventTag, &Payload)
```

<a id="sym-612942"></a>

## UGameplayAbility::PostNetInit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 190 · function

```
void UGameplayAbility::PostNetInit()
```

AST · строки 190–208

```
196 Если (CurrentActorInfo == nullptr)
198   Объявляет — AActor* OwnerActor = Cast<AActor>(GetOuter());
199   Если (ensure(OwnerActor))
201     Объявляет — UAbilitySystemComponent* AbilitySystemComponent = UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(OwnerActor);
202     Если (ensure(AbilitySystemComponent))
204       Записывает в CurrentActorInfo значение AbilitySystemComponent->AbilityActorInfo.Get()
```

<a id="sym-612943"></a>

## UGameplayAbility::IsActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 210 · function

```
bool UGameplayAbility::IsActive() const
```

AST · строки 210–226

```
213 Если (GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::InstancedPerActor)
215   Возвращает bIsActive
219 Если (GetInstancingPolicy() == EGameplayAbilityInstancingPolicy::NonInstanced)
221   Вызывает ABILITY_LOG(Warning, TEXT("UGameplayAbility::IsActive() called on %s NonInstanced ability, call IsActive on the Ability Spec instead"), *GetName())
225 Возвращает IsValidChecked(this)
```

<a id="sym-612944"></a>

## UGameplayAbility::IsSupportedForNetworking

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 228 · function

```
bool UGameplayAbility::IsSupportedForNetworking() const
```

AST · строки 228–241

```
238 Объявляет — bool Supported = GetReplicationPolicy() != EGameplayAbilityReplicationPolicy::ReplicateNo || GetOuter()->IsA(UPackage::StaticClass());
240 Возвращает Supported
```

<a id="sym-612945"></a>

## UGameplayAbility::PreDestroyFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 243 · function

```
void UGameplayAbility::PreDestroyFromReplication()
```

AST · строки 243–250

```
246 Если (IsActive())
248   Вызывает CancelAbility(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, false)
```

<a id="sym-612946"></a>

## UGameplayAbility::IsDataValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 253 · function

```
EDataValidationResult UGameplayAbility::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 253–346

```
255 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
256 Объявляет — const bool bIsLikelyRunningAutomation = IsRunningCommandlet() || FApp::IsUnattended();
258 Если (!UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue)
260   Если (InstancingPolicy == EGameplayAbilityInstancingPolicy::Type::NonInstanced)
262     Вызывает Context.AddError(LOCTEXT("NonInstancedIsDeprecated", "Gameplay Ability Instancing Policy is NonInstanced which is deprecated. Use InstancedPerActor. Use CVar AbilitySystem.Fix.AllowNonInstancedAbilities to temporarily allow this during fixup."))
263     Записывает в Result значение EDataValidationResult::Invalid
267 Объявляет — const bool bIsReplicated = GetReplicationPolicy() == EGameplayAbilityReplicationPolicy::ReplicateYes;
268 Если (bIsReplicated)
270   Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::InstancedPerActor)
272     Вызывает Context.AddError(FText::Format(LOCTEXT("ReplicatedInstancePolicyNotSupported", "Instancing Policy '{0}' is not supported for Replication.  Either change the Replication Policy or the Instancing Policy"), UEnum::GetDisplayValueAsText(GetInstancingPolicy())))
273     Записывает в Result значение EDataValidationResult::Invalid
278 Если (UE::AbilitySystem::Private::CVarDeprecateReplicatedPropertiesValue > 0)
280   Объявляет — const UClass* Class = GetClass();
281   Цикл — for (const FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
283     Если (Property->RepIndex > 0 || Property->HasAnyPropertyFlags(CPF_RepNotify | CPF_Net))
285       Вызывает Context.AddWarning(FText::Format(LOCTEXT("ReplicatedPropertiesAreDeprecated", "{0}: Replicated properties are deprecated in Gameplay Abilities (see GameplayAbilities/README.md). Use Reliable RPCs for variable replication."), Property->GetDisplayNameText()))
286       Объявляет — const bool bAllowSuppressErrorsSoAutomationCanPass = (UE::AbilitySystem::Private::CVarDeprecateReplicatedPropertiesValue > 1);
287       Записывает в Result значение (bAllowSuppressErrorsSoAutomationCanPass && bIsLikelyRunningAutomation) ? CombineDataValidationResults(Result, EDataValidationResult::Valid) : EDataValidationResult::Invalid
291 Иначе
293   Если (GetReplicationPolicy() == EGameplayAbilityReplicationPolicy::ReplicateNo)
295     Объявляет — UBlueprintGeneratedClass* BPClass = Cast<UBlueprintGeneratedClass>(GetClass());
296     Если (BPClass && BPClass->NumReplicatedProperties > 0)
298       Вызывает Context.AddError(LOCTEXT("ReplicatedVariablesNeedReplicationYes", "Gameplay Ability Blueprint has replicated variables but Replication Policy is set to not replicate"))
299       Записывает в Result значение EDataValidationResult::Invalid
304 Цикл — for (TFieldIterator<const UFunction> FuncIter(GetClass(), EFieldIterationFlags::IncludeSuper); FuncIter; ++FuncIter)
306   Если (FuncIter->HasAnyFunctionFlags(EFunctionFlags::FUNC_NetMulticast))
308     Объявляет — FText ErrorText = FText::Format(LOCTEXT("MulticastFunctionDisallowed", "Gameplay Abilities are not replicated to Simulated Proxies and therefore NetMulticast Function {0} is meaningless"), FText::FromString(FuncIter->GetName()));
309     Вызывает Context.AddError(ErrorText)
310     Записывает в Result значение EDataValidationResult::Invalid
312   Иначе
312     Если (FuncIter->HasAnyFunctionFlags(EFunctionFlags::FUNC_Net) && !bIsReplicated)
314       Объявляет — FText ErrorText = FText::Format(LOCTEXT("RpcRequiresReplicationYes", "{0}: RPC Functions require ReplicationPolicy to be ReplicateYes in order to actually work."), FuncIter->GetDisplayNameText());
315       Если (bIsLikelyRunningAutomation)
317         Вызывает Context.AddWarning(ErrorText)
318         Записывает в Result значение CombineDataValidationResults(Result, EDataValidationResult::Valid)
320       Иначе
322         Вызывает Context.AddError(ErrorText)
323         Записывает в Result значение EDataValidationResult::Invalid
331 Если (UE::AbilitySystem::Private::CVarWarnCooldownEffectWithoutTagsValue > 0 && CooldownGameplayEffectClass != nullptr)
333   Если (const UGameplayEffect* CooldownGE = GetCooldownGameplayEffect())
336     Если (CooldownGE->GetClass() == CooldownGameplayEffectClass && CooldownGE->GetGrantedTags().IsEmpty())
338       Объявляет — FText ErrorText = FText::Format(LOCTEXT("CooldownEffectNoTags", "CooldownGameplayEffectClass '{0}' grants no tags. A GameplayEffect class must grant tags (Component: Grant Tags to Target Actor) to be used as cooldown."), CooldownGameplayEffectClass->GetDisplayNameText());
339       Вызывает Context.AddError(ErrorText)
340       Записывает в Result значение EDataValidationResult::Invalid
345 Возвращает Result
```

<a id="sym-612947"></a>

## UGameplayAbility::DoesAbilitySatisfyTagRequirements

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 349 · function

```
bool UGameplayAbility::DoesAbilitySatisfyTagRequirements(const UAbilitySystemComponent & AbilitySystemComponent,const FGameplayTagContainer * SourceTags,const FGameplayTagContainer * TargetTags,OUT FGameplayTagContainer * OptionalRelevantTags) const
```

AST · строки 349–443

```
352 Объявляет — bool bBlocked = false;
353 Объявляет — auto CheckForBlocked = [&](const FGameplayTagContainer& ContainerA, const FGameplayTagContainer& ContainerB) { // Do we not have any tags in common? Then we're not blocked if (ContainerA.IsEmpty() || ContainerB.IsEmpty() || !ContainerA.HasAny(ContainerB)) { return; } if (OptionalRelevantTags) { // Ensure the global blocking tag is only added once if (!bBlocked) { UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get(); const FGameplayTag& BlockedTag = AbilitySystemGlobals.ActivateFailTagsBlockedTag; OptionalRelevantTags->AddTag(BlockedTag); } // Now append all the blocking tags OptionalRelevantTags->AppendMatchingTags(ContainerA, ContainerB); } bBlocked = true; };
379 Объявляет — bool bMissing = false;
380 Объявляет — auto CheckForRequired = [&](const FGameplayTagContainer& TagsToCheck, const FGameplayTagContainer& RequiredTags) { // Do we have no requirements, or have met all requirements? Then nothing's missing if (RequiredTags.IsEmpty() || TagsToCheck.HasAll(RequiredTags)) { return; } if (OptionalRelevantTags) { // Ensure the global missing tag is only added once if (!bMissing) { UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get(); const FGameplayTag& MissingTag = AbilitySystemGlobals.ActivateFailTagsMissingTag; OptionalRelevantTags->AddTag(MissingTag); } FGameplayTagContainer MissingTags = RequiredTags; MissingTags.RemoveTags(TagsToCheck.GetGameplayTagParents()); OptionalRelevantTags->AppendTags(MissingTags); } bMissing = true; };
407 Вызывает CheckForBlocked(GetAssetTags(), AbilitySystemComponent.GetBlockedAbilityTags())
408 Вызывает CheckForBlocked(AbilitySystemComponent.GetOwnedGameplayTags(), ActivationBlockedTags)
409 Если (SourceTags != nullptr)
411   Вызывает CheckForBlocked(*SourceTags, SourceBlockedTags)
413 Если (TargetTags != nullptr)
415   Вызывает CheckForBlocked(*TargetTags, TargetBlockedTags)
419 Вызывает CheckForRequired(AbilitySystemComponent.GetOwnedGameplayTags(), ActivationRequiredTags)
420 Если (SourceTags != nullptr)
422   Вызывает CheckForRequired(*SourceTags, SourceRequiredTags)
424 Если (TargetTags != nullptr)
426   Вызывает CheckForRequired(*TargetTags, TargetRequiredTags)
429 Если (!bBlocked && !bMissing)
432   Записывает в bBlocked значение AbilitySystemComponent.AreAbilityTagsBlocked(GetAssetTags())
433   Если (bBlocked && OptionalRelevantTags)
435     Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
436     Объявляет — const FGameplayTag& BlockedTag = AbilitySystemGlobals.ActivateFailTagsBlockedTag;
437     Вызывает OptionalRelevantTags->AddTag(BlockedTag)
442 Возвращает !bBlocked && !bMissing
```

<a id="sym-612948"></a>

## UGameplayAbility::DoesAbilitySatisfyTagRequirements::__anon5eb3f2310202

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 354 · function

```
UGameplayAbility::DoesAbilitySatisfyTagRequirements::__anon5eb3f2310202(const FGameplayTagContainer& ContainerA, const FGameplayTagContainer& ContainerB)
```

Лямбда AST · строки 354–376

```
353 Захват лямбды — [&]
356 Если (ContainerA.IsEmpty() || ContainerB.IsEmpty() || !ContainerA.HasAny(ContainerB))
358   Завершает вызов без значения
361 Если (OptionalRelevantTags)
364   Если (!bBlocked)
366     Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
367     Объявляет — const FGameplayTag& BlockedTag = AbilitySystemGlobals.ActivateFailTagsBlockedTag;
368     Вызывает OptionalRelevantTags->AddTag(BlockedTag)
372   Вызывает OptionalRelevantTags->AppendMatchingTags(ContainerA, ContainerB)
375 Записывает в bBlocked значение true
```

<a id="sym-612949"></a>

## UGameplayAbility::DoesAbilitySatisfyTagRequirements::__anon5eb3f2310302

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 381 · function

```
UGameplayAbility::DoesAbilitySatisfyTagRequirements::__anon5eb3f2310302(const FGameplayTagContainer& TagsToCheck, const FGameplayTagContainer& RequiredTags)
```

Лямбда AST · строки 381–404

```
380 Захват лямбды — [&]
383 Если (RequiredTags.IsEmpty() || TagsToCheck.HasAll(RequiredTags))
385   Завершает вызов без значения
388 Если (OptionalRelevantTags)
391   Если (!bMissing)
393     Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
394     Объявляет — const FGameplayTag& MissingTag = AbilitySystemGlobals.ActivateFailTagsMissingTag;
395     Вызывает OptionalRelevantTags->AddTag(MissingTag)
398   Объявляет — FGameplayTagContainer MissingTags = RequiredTags;
399   Вызывает MissingTags.RemoveTags(TagsToCheck.GetGameplayTagParents())
400   Вызывает OptionalRelevantTags->AppendTags(MissingTags)
403 Записывает в bMissing значение true
```

<a id="sym-612950"></a>

## UGameplayAbility::ShouldActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 445 · function

```
bool UGameplayAbility::ShouldActivateAbility(ENetRole Role) const
```

AST · строки 445–449

```
447 Возвращает Role != ROLE_SimulatedProxy && (Role == ROLE_Authority || (NetSecurityPolicy != EGameplayAbilityNetSecurityPolicy::ServerOnly && NetSecurityPolicy != EGameplayAbilityNetSecurityPolicy::ServerOnlyExecution))
```

<a id="sym-612951"></a>

## UGameplayAbility::K2_CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 451 · function

```
void UGameplayAbility::K2_CancelAbility()
```

AST · строки 451–455

```
453 Вызывает ensure(CurrentActorInfo)
454 Вызывает CancelAbility(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, true)
```

<a id="sym-612952"></a>

## UGameplayAbility::CanActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 457 · function

```
bool UGameplayAbility::CanActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayTagContainer * SourceTags,const FGameplayTagContainer * TargetTags,OUT FGameplayTagContainer * OptionalRelevantTags) const
```

AST · строки 457–576

```
462 Объявляет — AActor* const AvatarActor = ActorInfo ? ActorInfo->AvatarActor.Get() : nullptr;
463 Если (AvatarActor == nullptr || !ShouldActivateAbility(AvatarActor->GetLocalRole()))
465   Возвращает false
469 Объявляет — static FGameplayTagContainer DummyContainer;
470 Вызывает DummyContainer.Reset()
473 Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get();
474 Если (!AbilitySystemComponent)
476   Возвращает false
479 Объявляет — FGameplayAbilitySpec* Spec = AbilitySystemComponent->FindAbilitySpecFromHandle(Handle);
480 Если (!Spec)
482   Вызывает ABILITY_LOG(Warning, TEXT("CanActivateAbility %s failed, called with invalid Handle"), *GetName())
483   Возвращает false
486 Если (AbilitySystemComponent->GetUserAbilityActivationInhibited())
498   Если (FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled())
500     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: %ls could not be activated due to GetUserAbilityActivationInhibited", *GetNameSafe(ActorInfo->OwnerActor.Get()), *GetNameSafe(Spec->Ability))
501     Вызывает UE_VLOG(ActorInfo->OwnerActor.Get(), VLogAbilitySystem, Verbose, TEXT("%s could not be activated due to GetUserAbilityActivationInhibited"), *GetNameSafe(Spec->Ability))
503   Возвращает false
506 Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
508 Если (!AbilitySystemGlobals.ShouldIgnoreCooldowns() && !CheckCooldown(Handle, ActorInfo, OptionalRelevantTags))
510   Если (FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled())
512     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: %ls could not be activated due to Cooldown (%ls)", *GetNameSafe(ActorInfo->OwnerActor.Get()), *GetNameSafe(Spec->Ability), OptionalRelevantTags ? *OptionalRelevantTags->ToStringSimple() : TEXT("Unknown"))
513     Вызывает UE_VLOG(ActorInfo->OwnerActor.Get(), VLogAbilitySystem, Verbose, TEXT("%s could not be activated due to Cooldown (%s)"), *GetNameSafe(Spec->Ability), OptionalRelevantTags ? *OptionalRelevantTags->ToStringSimple() : TEXT("Unknown"))
515   Возвращает false
518 Если (!AbilitySystemGlobals.ShouldIgnoreCosts() && !CheckCost(Handle, ActorInfo, OptionalRelevantTags))
520   Если (FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled())
522     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: %ls could not be activated due to Cost (%ls)", *GetNameSafe(ActorInfo->OwnerActor.Get()), *GetNameSafe(Spec->Ability), OptionalRelevantTags ? *OptionalRelevantTags->ToStringSimple() : TEXT("Unknown"))
523     Вызывает UE_VLOG(ActorInfo->OwnerActor.Get(), VLogAbilitySystem, Verbose, TEXT("%s could not be activated due to Cost (%s)"), *GetNameSafe(Spec->Ability), OptionalRelevantTags ? *OptionalRelevantTags->ToStringSimple() : TEXT("Unknown"))
525   Возвращает false
528 Если (!DoesAbilitySatisfyTagRequirements(*AbilitySystemComponent, SourceTags, TargetTags, OptionalRelevantTags))
530   Если (FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled())
532     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: %ls could not be activated due to Blocking Tags or Missing Required Tags (%ls)", *GetNameSafe(ActorInfo->OwnerActor.Get()), *GetNameSafe(Spec->Ability), OptionalRelevantTags ? *OptionalRelevantTags->ToStringSimple() : TEXT("Unknown"))
533     Вызывает UE_VLOG(ActorInfo->OwnerActor.Get(), VLogAbilitySystem, Verbose, TEXT("%s could not be activated due to Blocking Tags or Missing Required Tags (%s)"), *GetNameSafe(Spec->Ability), OptionalRelevantTags ? *OptionalRelevantTags->ToStringSimple() : TEXT("Unknown"))
535   Возвращает false
539 Если (AbilitySystemComponent->IsAbilityInputBlocked(Spec->InputID))
541   Если (FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled())
543     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: %ls could not be activated due to blocked input ID %d", *GetNameSafe(ActorInfo->OwnerActor.Get()), *GetNameSafe(Spec->Ability), Spec->InputID)
544     Вызывает UE_VLOG(ActorInfo->OwnerActor.Get(), VLogAbilitySystem, Verbose, TEXT("%s could not be activated due to blocked input ID %d"), *GetNameSafe(Spec->Ability), Spec->InputID)
546   Возвращает false
549 Если (bHasBlueprintCanUse)
551   Объявляет — FGameplayTagContainer K2FailTags;
552   Если (K2_CanActivateAbility(*ActorInfo, Handle, K2FailTags) == false)
554     Если (FScopedCanActivateAbilityLogEnabler::IsLoggingEnabled())
556       Вызывает UE_LOGF(LogAbilitySystem, Verbose, "%ls: CanActivateAbility on %ls failed, Blueprint override returned false", *GetNameSafe(ActorInfo->OwnerActor.Get()), *GetNameSafe(Spec->Ability))
557       Вызывает UE_VLOG(ActorInfo->OwnerActor.Get(), VLogAbilitySystem, Verbose, TEXT("CanActivateAbility on %s failed, Blueprint override returned false"), *GetNameSafe(Spec->Ability))
560     Если (OptionalRelevantTags)
562       Объявляет — const FGameplayTag& FailTag = GetDefault<UGameplayAbilitiesDeveloperSettings>()->ActivateFailCanActivateAbilityTag;
563       Если (FailTag.IsValid())
565         Вызывает OptionalRelevantTags->AddTag(FailTag)
568       Вызывает OptionalRelevantTags->AppendTags(K2FailTags)
571     Возвращает false
575 Возвращает true
```

<a id="sym-612953"></a>

## UGameplayAbility::ShouldAbilityRespondToEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 578 · function

```
bool UGameplayAbility::ShouldAbilityRespondToEvent(const FGameplayAbilityActorInfo * ActorInfo,const FGameplayEventData * Payload) const
```

AST · строки 578–590

```
580 Если (bHasBlueprintShouldAbilityRespondToEvent)
582   Если (K2_ShouldAbilityRespondToEvent(*ActorInfo, *Payload) == false)
584     Вызывает ABILITY_LOG(Log, TEXT("ShouldAbilityRespondToEvent %s failed, blueprint refused"), *GetName())
585     Возвращает false
589 Возвращает true
```

<a id="sym-612954"></a>

## UGameplayAbility::CommitAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 592 · function

```
bool UGameplayAbility::CommitAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,OUT FGameplayTagContainer * OptionalRelevantTags)
```

AST · строки 592–609

```
595 Если (!CommitCheck(Handle, ActorInfo, ActivationInfo, OptionalRelevantTags))
597   Возвращает false
600 Вызывает CommitExecute(Handle, ActorInfo, ActivationInfo)
603 Вызывает K2_CommitExecute()
606 Вызывает ActorInfo->AbilitySystemComponent->NotifyAbilityCommit(this)
608 Возвращает true
```

<a id="sym-612955"></a>

## UGameplayAbility::CommitAbilityCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 611 · function

```
bool UGameplayAbility::CommitAbilityCooldown(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const bool ForceCooldown,OUT FGameplayTagContainer * OptionalRelevantTags)
```

AST · строки 611–629

```
613 Если (UAbilitySystemGlobals::Get().ShouldIgnoreCooldowns())
615   Возвращает true
618 Если (!ForceCooldown)
621   Если (!CheckCooldown(Handle, ActorInfo, OptionalRelevantTags))
623     Возвращает false
627 Вызывает ApplyCooldown(Handle, ActorInfo, ActivationInfo)
628 Возвращает true
```

<a id="sym-612956"></a>

## UGameplayAbility::CommitAbilityCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 631 · function

```
bool UGameplayAbility::CommitAbilityCost(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,OUT FGameplayTagContainer * OptionalRelevantTags)
```

AST · строки 631–646

```
633 Если (UAbilitySystemGlobals::Get().ShouldIgnoreCosts())
635   Возвращает true
639 Если (!CheckCost(Handle, ActorInfo, OptionalRelevantTags))
641   Возвращает false
644 Вызывает ApplyCost(Handle, ActorInfo, ActivationInfo)
645 Возвращает true
```

<a id="sym-612957"></a>

## UGameplayAbility::CommitCheck

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 648 · function

```
bool UGameplayAbility::CommitCheck(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,OUT FGameplayTagContainer * OptionalRelevantTags)
```

AST · строки 648–682

```
658 Объявляет — const bool bValidHandle = Handle.IsValid();
659 Объявляет — const bool bValidActorInfoPieces = (ActorInfo && (ActorInfo->AbilitySystemComponent != nullptr));
660 Объявляет — const bool bValidSpecFound = bValidActorInfoPieces && (ActorInfo->AbilitySystemComponent->FindAbilitySpecFromHandle(Handle) != nullptr);
663 Если (!bValidHandle || !bValidActorInfoPieces || !bValidSpecFound)
665   Вызывает ABILITY_LOG(Warning, TEXT("UGameplayAbility::CommitCheck provided an invalid handle or actor info or couldn't find ability spec: %s Handle Valid: %d ActorInfo Valid: %d Spec Not Found: %d"), *GetName(), bValidHandle, bValidActorInfoPieces, bValidSpecFound)
666   Возвращает false
669 Объявляет — UAbilitySystemGlobals& AbilitySystemGlobals = UAbilitySystemGlobals::Get();
671 Если (!AbilitySystemGlobals.ShouldIgnoreCooldowns() && !CheckCooldown(Handle, ActorInfo, OptionalRelevantTags))
673   Возвращает false
676 Если (!AbilitySystemGlobals.ShouldIgnoreCosts() && !CheckCost(Handle, ActorInfo, OptionalRelevantTags))
678   Возвращает false
681 Возвращает true
```

<a id="sym-612958"></a>

## UGameplayAbility::CommitExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 684 · function

```
void UGameplayAbility::CommitExecute(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo)
```

AST · строки 684–689

```
686 Вызывает ApplyCooldown(Handle, ActorInfo, ActivationInfo)
688 Вызывает ApplyCost(Handle, ActorInfo, ActivationInfo)
```

<a id="sym-612959"></a>

## UGameplayAbility::CanBeCanceled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 691 · function

```
bool UGameplayAbility::CanBeCanceled() const
```

AST · строки 691–700

```
693 Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
695   Возвращает bIsCancelable
699 Возвращает true
```

<a id="sym-612960"></a>

## UGameplayAbility::SetCanBeCanceled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 702 · function

```
void UGameplayAbility::SetCanBeCanceled(bool bCanBeCanceled)
```

AST · строки 702–714

```
704 Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced && bCanBeCanceled != bIsCancelable)
706   Записывает в bIsCancelable значение bCanBeCanceled
708   Объявляет — UAbilitySystemComponent* Comp = CurrentActorInfo->AbilitySystemComponent.Get();
709   Если (Comp)
711     Вызывает Comp->HandleChangeAbilityCanBeCanceled(GetAssetTags(), this, bCanBeCanceled)
```

<a id="sym-612961"></a>

## UGameplayAbility::IsBlockingOtherAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 716 · function

```
bool UGameplayAbility::IsBlockingOtherAbilities() const
```

AST · строки 716–725

```
718 Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
720   Возвращает bIsBlockingOtherAbilities
724 Возвращает true
```

<a id="sym-612962"></a>

## UGameplayAbility::SetShouldBlockOtherAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 727 · function

```
void UGameplayAbility::SetShouldBlockOtherAbilities(bool bShouldBlockAbilities)
```

AST · строки 727–739

```
729 Если (bIsActive && GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced && bShouldBlockAbilities != bIsBlockingOtherAbilities)
731   Записывает в bIsBlockingOtherAbilities значение bShouldBlockAbilities
733   Объявляет — UAbilitySystemComponent* Comp = CurrentActorInfo->AbilitySystemComponent.Get();
734   Если (Comp)
736     Вызывает Comp->ApplyAbilityBlockAndCancelTags(GetAssetTags(), this, bIsBlockingOtherAbilities, BlockAbilitiesWithTag, false, CancelAbilitiesWithTag)
```

<a id="sym-612963"></a>

## UGameplayAbility::CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 741 · function

```
void UGameplayAbility::CancelAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,bool bReplicateCancelAbility)
```

AST · строки 741–769

```
743 Если (CanBeCanceled())
745   Если (ScopeLockCount > 0)
747     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "Attempting to cancel Ability %ls but ScopeLockCount was greater than 0, adding cancel to the WaitingToExecute Array", *GetName())
748     Вызывает WaitingToExecute.Add(FPostLockDelegate::CreateUObject(this, &UGameplayAbility::CancelAbility, Handle, ActorInfo, ActivationInfo, bReplicateCancelAbility))
749     Завершает вызов без значения
753   Если (bReplicateCancelAbility && ActorInfo && ActorInfo->AbilitySystemComponent.IsValid())
755     Вызывает ActorInfo->AbilitySystemComponent->ReplicateEndOrCancelAbility(Handle, ActivationInfo, this, true)
759   Если (OnGameplayAbilityCancelled.IsBound())
761     Вызывает OnGameplayAbilityCancelled.Broadcast()
765   Объявляет — bool bReplicateEndAbility = false;
766   Объявляет — bool bWasCancelled = true;
767   Вызывает EndAbility(Handle, ActorInfo, ActivationInfo, bReplicateEndAbility, bWasCancelled)
```

<a id="sym-612964"></a>

## UGameplayAbility::IsEndAbilityValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 771 · function

```
bool UGameplayAbility::IsEndAbilityValid(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo) const
```

AST · строки 771–800

```
775 Если ((bIsActive == false || bIsAbilityEnding == true) && GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
777   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "IsEndAbilityValid returning false on Ability %ls due to EndAbility being called multiple times", *GetName())
778   Возвращает false
782 Объявляет — UAbilitySystemComponent* AbilityComp = ActorInfo ? ActorInfo->AbilitySystemComponent.Get() : nullptr;
783 Если (AbilityComp == nullptr)
785   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "IsEndAbilityValid returning false on Ability %ls due to AbilitySystemComponent being invalid", *GetName())
786   Возвращает false
790 Объявляет — const FGameplayAbilitySpec* Spec = AbilityComp->FindAbilitySpecFromHandle(Handle);
791 Объявляет — const bool bIsSpecActive = Spec ? Spec->IsActive() : IsActive();
793 Если (!bIsSpecActive)
795   Вызывает UE_LOGF(LogAbilitySystem, Verbose, "IsEndAbilityValid returning false on Ability %ls due spec not being active", *GetName())
796   Возвращает false
799 Возвращает true
```

<a id="sym-612965"></a>

## UGameplayAbility::EndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 802 · function

```
void UGameplayAbility::EndAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,bool bReplicateEndAbility,bool bWasCancelled)
```

AST · строки 802–902

```
804 Если (IsEndAbilityValid(Handle, ActorInfo))
806   Если (ScopeLockCount > 0)
808     Вызывает UE_LOGF(LogAbilitySystem, Verbose, "Attempting to end Ability %ls but ScopeLockCount was greater than 0, adding end to the WaitingToExecute Array", *GetName())
809     Вызывает WaitingToExecute.Add(FPostLockDelegate::CreateUObject(this, &UGameplayAbility::EndAbility, Handle, ActorInfo, ActivationInfo, bReplicateEndAbility, bWasCancelled))
810     Завершает вызов без значения
813   Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
815     Записывает в bIsAbilityEnding значение true
819   Вызывает K2_OnEndAbility(bWasCancelled)
822   Если (bIsActive == false && GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
824     Завершает вызов без значения
828   Объявляет — UWorld* MyWorld = GetWorld();
829   Если (MyWorld)
831     Вызывает MyWorld->GetLatentActionManager().RemoveActionsForObject(this)
832     Если (FAbilitySystemTweaks::ClearAbilityTimers)
834       Вызывает MyWorld->GetTimerManager().ClearAllTimersForObject(this)
839   Вызывает OnGameplayAbilityEnded.Broadcast(this)
840   Вызывает OnGameplayAbilityEnded.Clear()
842   Вызывает OnGameplayAbilityEndedWithData.Broadcast(FAbilityEndedData(this, Handle, bReplicateEndAbility, bWasCancelled))
843   Вызывает OnGameplayAbilityEndedWithData.Clear()
845   Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
847     Записывает в bIsActive значение false
848     Записывает в bIsAbilityEnding значение false
852   Цикл — for (int32 TaskIdx = ActiveTasks.Num() - 1; TaskIdx >= 0 && ActiveTasks.Num() > 0; --TaskIdx)
854     Объявляет — UGameplayTask* Task = ActiveTasks[TaskIdx];
855     Если (Task)
857       Вызывает Task->TaskOwnerEnded()
860   Вызывает ActiveTasks.Reset()
862   Если (UAbilitySystemComponent* const AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get())
864     Если (bReplicateEndAbility)
866       Вызывает AbilitySystemComponent->ReplicateEndOrCancelAbility(Handle, ActivationInfo, this, false)
870     Вызывает AbilitySystemComponent->RemoveLooseGameplayTags(ActivationOwnedTags, 1, UAbilitySystemGlobals::Get().ShouldReplicateActivationOwnedTags() ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::None)
873     Перебор — for (FGameplayTag& GameplayCueTag : TrackedGameplayCues)
875       Вызывает AbilitySystemComponent->RemoveGameplayCue(GameplayCueTag)
877     Вызывает TrackedGameplayCues.Empty()
879     Если (CanBeCanceled())
882       Вызывает AbilitySystemComponent->HandleChangeAbilityCanBeCanceled(GetAssetTags(), this, false)
885     Если (IsBlockingOtherAbilities())
888       Вызывает AbilitySystemComponent->ApplyAbilityBlockAndCancelTags(GetAssetTags(), this, false, BlockAbilitiesWithTag, false, CancelAbilitiesWithTag)
891     Вызывает AbilitySystemComponent->ClearAbilityReplicatedDataCache(Handle, CurrentActivationInfo)
894     Вызывает AbilitySystemComponent->NotifyAbilityEnded(Handle, this, bWasCancelled)
897   Если (IsInstantiated())
899     Записывает в CurrentEventData значение FGameplayEventData{}
```

<a id="sym-612966"></a>

## UGameplayAbility::ActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 904 · function

```
void UGameplayAbility::ActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,const FGameplayEventData * TriggerEventData)
```

AST · строки 904–938

```
906 Если (TriggerEventData && bHasBlueprintActivateFromEvent)
909   Вызывает K2_ActivateAbilityFromEvent(*TriggerEventData)
911 Иначе
911   Если (bHasBlueprintActivate)
914     Вызывает K2_ActivateAbility()
916   Иначе
916     Если (bHasBlueprintActivateFromEvent)
918       Вызывает UE_LOGF(LogAbilitySystem, Warning, "Ability %ls expects event data but none is being supplied. Use 'Activate Ability' instead of 'Activate Ability From Event' in the Blueprint.", *GetName())
919       Объявляет — constexpr bool bReplicateEndAbility = false;
920       Объявляет — constexpr bool bWasCancelled = true;
921       Вызывает EndAbility(Handle, ActorInfo, ActivationInfo, bReplicateEndAbility, bWasCancelled)
923     Иначе
```

<a id="sym-612967"></a>

## UGameplayAbility::PreActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 940 · function

```
void UGameplayAbility::PreActivate(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,FOnGameplayAbilityEnded::FDelegate * OnGameplayAbilityEndedDelegate,const FGameplayEventData * TriggerEventData)
```

AST с фрагментами · строки 940–1018

```
942 Объявляет — UAbilitySystemComponent* Comp = ActorInfo->AbilitySystemComponent.Get();
948 Объявляет — AActor* const MyActor = ActorInfo->AvatarActor.Get();
949 Если (MyActor && !ActorInfo->IsNetAuthority())
951   Объявляет — ACharacter* MyCharacter = Cast<ACharacter>(MyActor);
952   Если (MyCharacter)
954     Объявляет — UCharacterMovementComponent* CharMoveComp = Cast<UCharacterMovementComponent>(MyCharacter->GetMovementComponent());
956     Если (CharMoveComp)
958       Вызывает CharMoveComp->FlushServerMoves()
963 Если (GetInstancingPolicy() != EGameplayAbilityInstancingPolicy::NonInstanced)
965   Записывает в bIsActive значение true
966   Записывает в bIsBlockingOtherAbilities значение true
967   Записывает в bIsCancelable значение true
970 Записывает в RemoteInstanceEnded значение false
974 Вызывает SetCurrentInfo(Handle, ActorInfo, ActivationInfo)
976 Если (IsInstantiated())
978   Если (TriggerEventData)
980     Записывает в CurrentEventData значение *TriggerEventData
982   Иначе
984     Записывает в CurrentEventData значение FGameplayEventData()
988 Вызывает Comp->HandleChangeAbilityCanBeCanceled(GetAssetTags(), this, true)
990 Вызывает Comp->AddLooseGameplayTags(ActivationOwnedTags, 1, UAbilitySystemGlobals::Get().ShouldReplicateActivationOwnedTags() ? EGameplayTagReplicationState::CountToOwner : EGameplayTagReplicationState::None)
992 Если (OnGameplayAbilityEndedDelegate)
994   Вызывает OnGameplayAbilityEnded.Add(*OnGameplayAbilityEndedDelegate)
997 Вызывает Comp->NotifyAbilityActivated(Handle, this)
999 Вызывает Comp->ApplyAbilityBlockAndCancelTags(GetAssetTags(), this, true, BlockAbilitiesWithTag, true, CancelAbilitiesWithTag)
1002 Объявляет — FGameplayAbilitySpec* Spec = Comp->FindAbilitySpecFromHandle(Handle);
1003 Если (!Spec)
1005   Вызывает ABILITY_LOG(Warning, TEXT("PreActivate called with a valid handle but no matching ability spec was found. Handle: %s ASC: %s. AvatarActor: %s"), *Handle.ToString(), *(Comp->GetPathName()), *GetNameSafe(Comp->GetAvatarActor_Direct()))
1006   Завершает вызов без значения
1010 Если (LIKELY(Spec->ActiveCount < UINT8_MAX))
1012   Операция — Spec->ActiveCount++
1014 Иначе
1016   Вызывает ABILITY_LOG(Warning, TEXT("PreActivate %s called when the Spec->ActiveCount (%d) >= UINT8_MAX"), *GetName(), (int32)Spec->ActiveCount)
```

<a id="sym-612968"></a>

## UGameplayAbility::CallActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1020 · function

```
void UGameplayAbility::CallActivateAbility(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,FOnGameplayAbilityEnded::FDelegate * OnGameplayAbilityEndedDelegate,const FGameplayEventData * TriggerEventData)
```

AST · строки 1020–1024

```
1022 Вызывает PreActivate(Handle, ActorInfo, ActivationInfo, OnGameplayAbilityEndedDelegate, TriggerEventData)
1023 Вызывает ActivateAbility(Handle, ActorInfo, ActivationInfo, TriggerEventData)
```

<a id="sym-612969"></a>

## UGameplayAbility::ConfirmActivateSucceed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1026 · function

```
void UGameplayAbility::ConfirmActivateSucceed()
```

AST · строки 1026–1038

```
1029 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
1031   Вызывает PostNetInit()
1032   Вызывает ensure(CurrentActorInfo)
1033   Вызывает CurrentActivationInfo.SetActivationConfirmed()
1035   Вызывает OnConfirmDelegate.Broadcast(this)
1036   Вызывает OnConfirmDelegate.Clear()
```

<a id="sym-612970"></a>

## UGameplayAbility::GetCooldownGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1040 · function

```
UGameplayEffect * UGameplayAbility::GetCooldownGameplayEffect() const
```

AST · строки 1040–1050

```
1042 Если ( CooldownGameplayEffectClass )
1044   Возвращает CooldownGameplayEffectClass->GetDefaultObject<UGameplayEffect>()
1046 Иначе
1048   Возвращает nullptr
```

<a id="sym-612971"></a>

## UGameplayAbility::GetCostGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1052 · function

```
UGameplayEffect * UGameplayAbility::GetCostGameplayEffect() const
```

AST · строки 1052–1062

```
1054 Если ( CostGameplayEffectClass )
1056   Возвращает CostGameplayEffectClass->GetDefaultObject<UGameplayEffect>()
1058 Иначе
1060   Возвращает nullptr
```

<a id="sym-612972"></a>

## UGameplayAbility::CheckCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1064 · function

```
bool UGameplayAbility::CheckCooldown(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,OUT FGameplayTagContainer * OptionalRelevantTags) const
```

AST · строки 1064–1104

```
1066 Если (!ensure(ActorInfo))
1068   Возвращает true
1071 Объявляет — const FGameplayTagContainer* CooldownTags = GetCooldownTags();
1072 Если (CooldownTags)
1074   Если (!CooldownTags->IsEmpty())
1076     Если (UAbilitySystemComponent* AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get())
1078       Если (AbilitySystemComponent->HasAnyMatchingGameplayTags(*CooldownTags))
1080         Если (OptionalRelevantTags)
1082           Объявляет — const FGameplayTag& FailCooldownTag = UAbilitySystemGlobals::Get().ActivateFailCooldownTag;
1083           Если (FailCooldownTag.IsValid())
1085             Вызывает OptionalRelevantTags->AddTag(FailCooldownTag)
1089           Вызывает OptionalRelevantTags->AppendMatchingTags(AbilitySystemComponent->GetOwnedGameplayTags(), *CooldownTags)
1092         Возвращает false
1096   Иначе
1096     Если (UE::AbilitySystem::Private::CVarWarnCooldownEffectWithoutTagsValue > 0 && CooldownGameplayEffectClass != nullptr)
1100       Вызывает UE_LOGF(LogAbilitySystem, Warning, "CooldownGameplayEffectClass '%ls' grants no tags. A GameplayEffect class must grant tags (Component: Grant Tags to Target Actor) to be used as cooldown.", *CooldownGameplayEffectClass->GetName())
1103 Возвращает true
```

<a id="sym-612973"></a>

## UGameplayAbility::ApplyCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1106 · function

```
void UGameplayAbility::ApplyCooldown(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo) const
```

AST · строки 1106–1113

```
1108 Объявляет — UGameplayEffect* CooldownGE = GetCooldownGameplayEffect();
1109 Если (CooldownGE)
1111   Вызывает ApplyGameplayEffectToOwner(Handle, ActorInfo, ActivationInfo, CooldownGE, GetAbilityLevel(Handle, ActorInfo))
```

<a id="sym-612974"></a>

## UGameplayAbility::CheckCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1115 · function

```
bool UGameplayAbility::CheckCost(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,OUT FGameplayTagContainer * OptionalRelevantTags) const
```

AST · строки 1115–1136

```
1117 Объявляет — UGameplayEffect* CostGE = GetCostGameplayEffect();
1118 Если (CostGE)
1120   Объявляет — UAbilitySystemComponent* AbilitySystemComponent = ActorInfo ? ActorInfo->AbilitySystemComponent.Get() : nullptr;
1121   Если (ensure(AbilitySystemComponent))
1123     Если (!AbilitySystemComponent->CanApplyAttributeModifiers(CostGE, GetAbilityLevel(Handle, ActorInfo), MakeEffectContext(Handle, ActorInfo)))
1125       Объявляет — const FGameplayTag& CostTag = UAbilitySystemGlobals::Get().ActivateFailCostTag;
1127       Если (OptionalRelevantTags && CostTag.IsValid())
1129         Вызывает OptionalRelevantTags->AddTag(CostTag)
1131       Возвращает false
1135 Возвращает true
```

<a id="sym-612975"></a>

## UGameplayAbility::ApplyCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1138 · function

```
void UGameplayAbility::ApplyCost(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo) const
```

AST · строки 1138–1145

```
1140 Объявляет — UGameplayEffect* CostGE = GetCostGameplayEffect();
1141 Если (CostGE)
1143   Вызывает ApplyGameplayEffectToOwner(Handle, ActorInfo, ActivationInfo, CostGE, GetAbilityLevel(Handle, ActorInfo))
```

<a id="sym-612976"></a>

## UGameplayAbility::GetCooldownTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1147 · function

```
float UGameplayAbility::GetCooldownTimeRemaining(const FGameplayAbilityActorInfo * ActorInfo) const
```

AST · строки 1147–1168

```
1149 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayAbilityGetCooldownTimeRemaining)
1151 Объявляет — const UAbilitySystemComponent* const ASC = ActorInfo->AbilitySystemComponent.Get();
1152 Если (ASC)
1154   Объявляет — const FGameplayTagContainer* CooldownTags = GetCooldownTags();
1155   Если (CooldownTags && CooldownTags->Num() > 0)
1157     Объявляет — FGameplayEffectQuery const Query = FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(*CooldownTags);
1158     Объявляет — TArray< float > Durations = ASC->GetActiveEffectsTimeRemaining(Query);
1159     Если (Durations.Num() > 0)
1161       Вызывает Durations.Sort()
1162       Возвращает Durations[Durations.Num() - 1]
1167 Возвращает 0.f
```

<a id="sym-612977"></a>

## UGameplayAbility::InvalidateClientPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1170 · function

```
void UGameplayAbility::InvalidateClientPredictionKey() const
```

AST · строки 1170–1179

```
1172 Если (CurrentActorInfo)
1174   Если (UAbilitySystemComponent* const AbilitySystemComponent = CurrentActorInfo->AbilitySystemComponent.Get())
1176     Записывает в AbilitySystemComponent->ScopedPredictionKey значение FPredictionKey()
```

<a id="sym-612978"></a>

## UGameplayAbility::GetCooldownTimeRemainingAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1181 · function

```
void UGameplayAbility::GetCooldownTimeRemainingAndDuration(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,float & TimeRemaining,float & CooldownDuration) const
```

AST · строки 1181–1214

```
1183 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayAbilityGetCooldownTimeRemainingAndDuration)
1185 Записывает в TimeRemaining значение 0.f
1186 Записывает в CooldownDuration значение 0.f
1188 Объявляет — const FGameplayTagContainer* CooldownTags = GetCooldownTags();
1189 Если (CooldownTags && CooldownTags->Num() > 0)
1191   Объявляет — UAbilitySystemComponent* AbilitySystemComponent = ActorInfo ? ActorInfo->AbilitySystemComponent.Get() : nullptr;
1192   Если (ensure(AbilitySystemComponent))
1194     Объявляет — FGameplayEffectQuery const Query = FGameplayEffectQuery::MakeQuery_MatchAnyOwningTags(*CooldownTags);
1195     Объявляет — TArray<TPair<float, float>> DurationAndTimeRemaining = AbilitySystemComponent->GetActiveEffectsTimeRemainingAndDuration(Query);
1196     Если (DurationAndTimeRemaining.Num() > 0)
1198       Объявляет — int32 BestIdx = 0;
1199       Объявляет — float LongestTime = DurationAndTimeRemaining[0].Key;
1200       Цикл — for (int32 Idx = 1; Idx < DurationAndTimeRemaining.Num(); ++Idx)
1202         Если (DurationAndTimeRemaining[Idx].Key > LongestTime)
1204           Записывает в LongestTime значение DurationAndTimeRemaining[Idx].Key
1205           Записывает в BestIdx значение Idx
1209       Записывает в TimeRemaining значение DurationAndTimeRemaining[BestIdx].Key
1210       Записывает в CooldownDuration значение DurationAndTimeRemaining[BestIdx].Value
```

<a id="sym-612979"></a>

## UGameplayAbility::GetCooldownTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1216 · function

```
const FGameplayTagContainer * UGameplayAbility::GetCooldownTags() const
```

AST · строки 1216–1220

```
1218 Объявляет — UGameplayEffect* CDGE = GetCooldownGameplayEffect();
1219 Возвращает CDGE ? &CDGE->GetGrantedTags() : nullptr
```

<a id="sym-612980"></a>

## UGameplayAbility::GetActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1222 · function

```
FGameplayAbilityActorInfo UGameplayAbility::GetActorInfo() const
```

AST · строки 1222–1229

```
1224 Если (!ensure(CurrentActorInfo))
1226   Возвращает FGameplayAbilityActorInfo()
1228 Возвращает *CurrentActorInfo
```

<a id="sym-612981"></a>

## UGameplayAbility::GetOwningActorFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1231 · function

```
AActor * UGameplayAbility::GetOwningActorFromActorInfo() const
```

AST · строки 1231–1244

```
1233 Если (!ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetOwningActorFromActorInfo() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this)))
1236   Возвращает nullptr
1239 Если (!ensure(CurrentActorInfo))
1241   Возвращает nullptr
1243 Возвращает CurrentActorInfo->OwnerActor.Get()
```

<a id="sym-612982"></a>

## UGameplayAbility::GetAvatarActorFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1246 · function

```
AActor * UGameplayAbility::GetAvatarActorFromActorInfo() const
```

AST · строки 1246–1256

```
1248 Вызывает ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetAvatarActorFromActorInfo() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this))
1251 Если (!ensure(CurrentActorInfo))
1253   Возвращает nullptr
1255 Возвращает CurrentActorInfo->AvatarActor.Get()
```

<a id="sym-612983"></a>

## UGameplayAbility::GetOwningComponentFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1258 · function

```
USkeletalMeshComponent * UGameplayAbility::GetOwningComponentFromActorInfo() const
```

AST · строки 1258–1269

```
1260 Вызывает ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetOwningComponentFromActorInfo() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this))
1263 Если (!ensure(CurrentActorInfo))
1265   Возвращает nullptr
1268 Возвращает CurrentActorInfo->SkeletalMeshComponent.Get()
```

<a id="sym-612984"></a>

## UGameplayAbility::GetAbilitySystemComponentFromActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1271 · function

```
UAbilitySystemComponent * UGameplayAbility::GetAbilitySystemComponentFromActorInfo() const
```

AST · строки 1271–1281

```
1273 Вызывает ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetAbilitySystemComponentFromActorInfo() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this))
1276 Если (!ensure(CurrentActorInfo))
1278   Возвращает nullptr
1280 Возвращает CurrentActorInfo->AbilitySystemComponent.Get()
```

<a id="sym-612985"></a>

## UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Checked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1283 · function

```
UAbilitySystemComponent * UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Checked() const
```

AST · строки 1283–1289

```
1285 Объявляет — UAbilitySystemComponent* AbilitySystemComponent = CurrentActorInfo ? CurrentActorInfo->AbilitySystemComponent.Get() : nullptr;
1286 Вызывает check(AbilitySystemComponent)
1288 Возвращает AbilitySystemComponent
```

<a id="sym-612986"></a>

## UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Ensured

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1291 · function

```
UAbilitySystemComponent * UGameplayAbility::GetAbilitySystemComponentFromActorInfo_Ensured() const
```

AST · строки 1291–1297

```
1293 Объявляет — UAbilitySystemComponent* AbilitySystemComponent = ensure(CurrentActorInfo) ? CurrentActorInfo->AbilitySystemComponent.Get() : nullptr;
1294 Вызывает ensure(AbilitySystemComponent)
1296 Возвращает AbilitySystemComponent
```

<a id="sym-612987"></a>

## UGameplayAbility::GetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1299 · function

```
const FGameplayTagContainer & UGameplayAbility::GetAssetTags() const
```

Границы Ctags · строки 1299–1302

```
1301 Возвращает AbilityTags
```

<a id="sym-612988"></a>

## UGameplayAbility::SetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1304 · function

```
void UGameplayAbility::SetAssetTags(const FGameplayTagContainer & InAssetTags)
```

AST · строки 1304–1308

```
1306 Вызывает ensureMsgf(HasAnyFlags(RF_NeedInitialization), TEXT("%hs should only be used during construction as GetAbilityTags() are primarily read from the CDO"), __func__)
1307 Записывает в AbilityTags значение InAssetTags
```

<a id="sym-612989"></a>

## UGameplayAbility::GetCurrentActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1310 · function

```
const FGameplayAbilityActorInfo * UGameplayAbility::GetCurrentActorInfo() const
```

AST · строки 1310–1319

```
1312 Если (!ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetCurrentActorInfo() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this)))
1315   Возвращает nullptr
1318 Возвращает CurrentActorInfo
```

<a id="sym-612990"></a>

## UGameplayAbility::GetCurrentActivationInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1321 · function

```
FGameplayAbilityActivationInfo UGameplayAbility::GetCurrentActivationInfo() const
```

AST · строки 1321–1330

```
1323 Если (!ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetCurrentActivationInfo() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this)))
1326   Возвращает FGameplayAbilityActivationInfo{}
1329 Возвращает CurrentActivationInfo
```

<a id="sym-612991"></a>

## UGameplayAbility::GetCurrentAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1332 · function

```
FGameplayAbilitySpecHandle UGameplayAbility::GetCurrentAbilitySpecHandle() const
```

AST · строки 1332–1341

```
1334 Если (!ensureMsgf(UE::AbilitySystem::Private::CVarAllowNonInstancedGAsValue || IsInstantiated(), TEXT("GetCurrentAbilitySpecHandle() called on the CDO for %s.  NonInstanced abilities are deprecated, thus we always expect this to be called on an instanced object."), *GetNameSafe(this)))
1337   Возвращает FGameplayAbilitySpecHandle{}
1340 Возвращает CurrentSpecHandle
```

<a id="sym-612992"></a>

## UGameplayAbility::MakeOutgoingGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1343 · function

```
FGameplayEffectSpecHandle UGameplayAbility::MakeOutgoingGameplayEffectSpec(TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level) const
```

AST · строки 1343–1347

```
1345 Вызывает ensure(CurrentActorInfo && CurrentActorInfo->AbilitySystemComponent.IsValid())
1346 Возвращает MakeOutgoingGameplayEffectSpec(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, GameplayEffectClass, Level)
```

<a id="sym-612993"></a>

## UGameplayAbility::MakeOutgoingGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1349 · function

```
FGameplayEffectSpecHandle UGameplayAbility::MakeOutgoingGameplayEffectSpec(const FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActorInfo * ActorInfo,const FGameplayAbilityActivationInfo ActivationInfo,TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level) const
```

AST · строки 1349–1379

```
1351 Если (!ensure(ActorInfo))
1353   Возвращает FGameplayEffectSpecHandle{}
1356 Объявляет — UAbilitySystemComponent* const AbilitySystemComponent = ActorInfo->AbilitySystemComponent.Get();
1358 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1359   Если (UE::AbilitySystem::Private::AbilitySystemShowMakeOutgoingGameplayEffectSpecs && HasAuthority(&ActivationInfo) == false)
1361     Вызывает ABILITY_LOG(Warning, TEXT("%s, MakeOutgoingGameplayEffectSpec: %s"), *AbilitySystemComponent->GetFullName(), *GameplayEffectClass->GetName())
1365 Объявляет — FGameplayEffectSpecHandle NewHandle = AbilitySystemComponent->MakeOutgoingSpec(GameplayEffectClass, Level, MakeEffectContext(Handle, ActorInfo));
1366 Если (NewHandle.IsValid())
1368   Объявляет — FGameplayAbilitySpec* AbilitySpec = AbilitySystemComponent->FindAbilitySpecFromHandle(Handle);
1369   Вызывает ApplyAbilityTagsToGameplayEffectSpec(*NewHandle.Data.Get(), AbilitySpec)
1372   Если (AbilitySpec)
1374     Записывает в NewHandle.Data->SetByCallerTagMagnitudes значение AbilitySpec->SetByCallerTagMagnitudes
1376   Вызывает BP_EditSpecValues(NewHandle)
1378 Возвращает NewHandle
```

<a id="sym-612994"></a>

## UGameplayAbility::ApplyAbilityTagsToGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1381 · function

```
void UGameplayAbility::ApplyAbilityTagsToGameplayEffectSpec(FGameplayEffectSpec & Spec,FGameplayAbilitySpec * AbilitySpec) const
```

AST · строки 1381–1404

```
1383 Объявляет — FGameplayTagContainer& CapturedSourceTags = Spec.CapturedSourceTags.GetSpecTags();
1385 Вызывает CapturedSourceTags.AppendTags(GetAssetTags())
1388 Если (AbilitySpec)
1390   Вызывает CapturedSourceTags.AppendTags(AbilitySpec->GetDynamicSpecSourceTags())
1392   Объявляет — const IGameplayTagAssetInterface* SourceObjAsTagInterface = Cast<IGameplayTagAssetInterface>(AbilitySpec->SourceObject);
1393   Если (SourceObjAsTagInterface)
1395     Объявляет — FGameplayTagContainer SourceObjTags;
1396     Вызывает SourceObjAsTagInterface->GetOwnedGameplayTags(SourceObjTags)
1398     Вызывает CapturedSourceTags.AppendTags(SourceObjTags)
1402   Вызывает Spec.MergeSetByCallerMagnitudes(AbilitySpec->SetByCallerTagMagnitudes)
```

<a id="sym-612995"></a>

## UGameplayAbility::K2_CommitAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1408 · function

```
bool UGameplayAbility::K2_CommitAbility()
```

AST · строки 1408–1412

```
1410 Вызывает ensure(CurrentActorInfo)
1411 Возвращает CommitAbility(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo)
```

<a id="sym-612996"></a>

## UGameplayAbility::K2_CommitAbilityCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1414 · function

```
bool UGameplayAbility::K2_CommitAbilityCooldown(bool BroadcastCommitEvent,bool ForceCooldown)
```

AST · строки 1414–1425

```
1416 Вызывает ensure(CurrentActorInfo)
1417 Если (BroadcastCommitEvent)
1419   Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1421     Вызывает AbilitySystemComponent->NotifyAbilityCommit(this)
1424 Возвращает CommitAbilityCooldown(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, ForceCooldown)
```

<a id="sym-612997"></a>

## UGameplayAbility::K2_CommitAbilityCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1427 · function

```
bool UGameplayAbility::K2_CommitAbilityCost(bool BroadcastCommitEvent)
```

AST · строки 1427–1438

```
1429 Вызывает ensure(CurrentActorInfo)
1430 Если (BroadcastCommitEvent)
1432   Если (UAbilitySystemComponent* AbilitySystemComponent = GetAbilitySystemComponentFromActorInfo_Ensured())
1434     Вызывает AbilitySystemComponent->NotifyAbilityCommit(this)
1437 Возвращает CommitAbilityCost(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo)
```

<a id="sym-612998"></a>

## UGameplayAbility::K2_CheckAbilityCooldown

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1440 · function

```
bool UGameplayAbility::K2_CheckAbilityCooldown()
```

AST · строки 1440–1444

```
1442 Вызывает ensure(CurrentActorInfo)
1443 Возвращает UAbilitySystemGlobals::Get().ShouldIgnoreCooldowns() || CheckCooldown(CurrentSpecHandle, CurrentActorInfo)
```

<a id="sym-612999"></a>

## UGameplayAbility::K2_CheckAbilityCost

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1446 · function

```
bool UGameplayAbility::K2_CheckAbilityCost()
```

AST · строки 1446–1450

```
1448 Вызывает ensure(CurrentActorInfo)
1449 Возвращает UAbilitySystemGlobals::Get().ShouldIgnoreCosts() || CheckCost(CurrentSpecHandle, CurrentActorInfo)
```

<a id="sym-613000"></a>

## UGameplayAbility::K2_EndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Private/Abilities/GameplayAbility.cpp, строка 1452 · function

```
void UGameplayAbility::K2_EndAbility()
```

AST · строки 1452–1459

```
1454 Вызывает ensure(CurrentActorInfo)
1456 Объявляет — bool bReplicateEndAbility = true;
1457 Объявляет — bool bWasCancelled = false;
1458 Вызывает EndAbility(CurrentSpecHandle, CurrentActorInfo, CurrentActivationInfo, bReplicateEndAbility, bWasCancelled)
```

