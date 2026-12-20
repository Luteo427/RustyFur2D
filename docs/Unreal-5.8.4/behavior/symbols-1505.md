# Записи 1504001–1505000

[По модулям](README.md) · [Предыдущий том](symbols-1504.md) · [Следующий том](symbols-1506.md)

<a id="sym-1504001"></a>

## FTransactionallySafeHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 446 · function

```
bool FTransactionallySafeHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

Возвращает результат InnerRequest->SetContentAsStreamedFile с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает InnerRequest->SetContentAsStreamedFile(Filename)
```

<a id="sym-1504002"></a>

## FTransactionallySafeHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 451 · function

```
bool FTransactionallySafeHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

Возвращает результат InnerRequest->SetContentFromStream с аргументами Stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает InnerRequest->SetContentFromStream(Stream)
```

<a id="sym-1504003"></a>

## FTransactionallySafeHttpRequest::GetStatus

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 456 · function

```
EHttpRequestStatus::Type FTransactionallySafeHttpRequest::GetStatus() const
```

Возвращает результат InnerRequest->GetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает InnerRequest->GetStatus()
```

<a id="sym-1504004"></a>

## FTransactionallySafeHttpRequest::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 461 · function

```
const FString & FTransactionallySafeHttpRequest::GetEffectiveURL() const
```

Возвращает результат InnerRequest->GetEffectiveURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 461–464

```
463 Возвращает InnerRequest->GetEffectiveURL()
```

<a id="sym-1504005"></a>

## FTransactionallySafeHttpRequest::GetURLParameter

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 466 · function

```
FString FTransactionallySafeHttpRequest::GetURLParameter(const FString & ParameterName) const
```

Возвращает результат InnerRequest->GetURLParameter с аргументами ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–469

```
468 Возвращает InnerRequest->GetURLParameter(ParameterName)
```

<a id="sym-1504006"></a>

## FTransactionallySafeHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 471 · function

```
uint64 FTransactionallySafeHttpRequest::GetContentLength() const
```

Возвращает результат InnerRequest->GetContentLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает InnerRequest->GetContentLength()
```

<a id="sym-1504007"></a>

## FTransactionallySafeHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 476 · function

```
FString FTransactionallySafeHttpRequest::GetContentType() const
```

Возвращает результат InnerRequest->GetContentType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает InnerRequest->GetContentType()
```

<a id="sym-1504008"></a>

## FTransactionallySafeHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 481 · function

```
bool FTransactionallySafeHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

AST · строки 481–484

```
483 Возвращает InnerRequest->SetResponseBodyReceiveStream(MoveTemp(Stream))
```

<a id="sym-1504009"></a>

## FTransactionallySafeHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 486 · function

```
void FTransactionallySafeHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

Передаёт управление InnerRequest->AppendToHeader с аргументами HeaderName, AdditionalHeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает InnerRequest->AppendToHeader(HeaderName, AdditionalHeaderValue)
```

<a id="sym-1504010"></a>

## FTransactionallySafeHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 491 · function

```
bool FTransactionallySafeHttpRequest::ProcessRequest()
```

Возвращает результат InnerRequest->ProcessRequest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает InnerRequest->ProcessRequest()
```

<a id="sym-1504011"></a>

## FTransactionallySafeHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 496 · function

```
void FTransactionallySafeHttpRequest::CancelRequest()
```

Передаёт управление InnerRequest->CancelRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 496–499

```
498 Вызывает InnerRequest->CancelRequest()
```

<a id="sym-1504012"></a>

## FTransactionallySafeHttpRequest::GetFailureReason

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 501 · function

```
EHttpFailureReason FTransactionallySafeHttpRequest::GetFailureReason() const
```

Возвращает результат InnerRequest->GetFailureReason без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает InnerRequest->GetFailureReason()
```

<a id="sym-1504013"></a>

## FTransactionallySafeHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 506 · function

```
const FHttpResponsePtr FTransactionallySafeHttpRequest::GetResponse() const
```

Возвращает результат InnerRequest->GetResponse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает InnerRequest->GetResponse()
```

<a id="sym-1504014"></a>

## FTransactionallySafeHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 511 · function

```
void FTransactionallySafeHttpRequest::Tick(float DeltaSeconds)
```

Передаёт управление InnerRequest->Tick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает InnerRequest->Tick(DeltaSeconds)
```

<a id="sym-1504015"></a>

## FTransactionallySafeHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 516 · function

```
float FTransactionallySafeHttpRequest::GetElapsedTime() const
```

Возвращает результат InnerRequest->GetElapsedTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает InnerRequest->GetElapsedTime()
```

<a id="sym-1504016"></a>

## FTransactionallySafeHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 521 · function

```
void FTransactionallySafeHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

Передаёт управление InnerRequest->SetDelegateThreadPolicy с аргументами InThreadPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает InnerRequest->SetDelegateThreadPolicy(InThreadPolicy)
```

<a id="sym-1504017"></a>

## FTransactionallySafeHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 526 · function

```
EHttpRequestDelegateThreadPolicy FTransactionallySafeHttpRequest::GetDelegateThreadPolicy() const
```

Возвращает результат InnerRequest->GetDelegateThreadPolicy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает InnerRequest->GetDelegateThreadPolicy()
```

<a id="sym-1504018"></a>

## FTransactionallySafeHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 531 · function

```
void FTransactionallySafeHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

Передаёт управление InnerRequest->SetPriority с аргументами InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает InnerRequest->SetPriority(InPriority)
```

<a id="sym-1504019"></a>

## FTransactionallySafeHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 536 · function

```
EHttpRequestPriority FTransactionallySafeHttpRequest::GetPriority() const
```

Возвращает результат InnerRequest->GetPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает InnerRequest->GetPriority()
```

<a id="sym-1504020"></a>

## FTransactionallySafeHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 541 · function

```
void FTransactionallySafeHttpRequest::SetTimeout(float InTimeoutSecs)
```

Передаёт управление InnerRequest->SetTimeout с аргументами InTimeoutSecs. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает InnerRequest->SetTimeout(InTimeoutSecs)
```

<a id="sym-1504021"></a>

## FTransactionallySafeHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 546 · function

```
void FTransactionallySafeHttpRequest::ClearTimeout()
```

Передаёт управление InnerRequest->ClearTimeout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 546–549

```
548 Вызывает InnerRequest->ClearTimeout()
```

<a id="sym-1504022"></a>

## FTransactionallySafeHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 551 · function

```
void FTransactionallySafeHttpRequest::ResetTimeoutStatus()
```

Передаёт управление InnerRequest->ResetTimeoutStatus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает InnerRequest->ResetTimeoutStatus()
```

<a id="sym-1504023"></a>

## FTransactionallySafeHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 556 · function

```
TOptional<float> FTransactionallySafeHttpRequest::GetTimeout() const
```

Возвращает результат InnerRequest->GetTimeout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает InnerRequest->GetTimeout()
```

<a id="sym-1504024"></a>

## FTransactionallySafeHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 561 · function

```
void FTransactionallySafeHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

Передаёт управление InnerRequest->SetActivityTimeout с аргументами InTimeoutSecs. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает InnerRequest->SetActivityTimeout(InTimeoutSecs)
```

<a id="sym-1504025"></a>

## FTransactionallySafeHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 566 · function

```
void FTransactionallySafeHttpRequest::ProcessRequestUntilComplete()
```

Передаёт управление InnerRequest->ProcessRequestUntilComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает InnerRequest->ProcessRequestUntilComplete()
```

<a id="sym-1504026"></a>

## FTransactionallySafeHttpRequest::OnProcessRequestComplete

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 571 · function

```
FHttpRequestCompleteDelegate & FTransactionallySafeHttpRequest::OnProcessRequestComplete()
```

Возвращает результат InnerRequest->OnProcessRequestComplete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 571–574

```
573 Возвращает InnerRequest->OnProcessRequestComplete()
```

<a id="sym-1504027"></a>

## FTransactionallySafeHttpRequest::OnRequestProgress64

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 576 · function

```
FHttpRequestProgressDelegate64 & FTransactionallySafeHttpRequest::OnRequestProgress64()
```

Возвращает результат InnerRequest->OnRequestProgress64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 576–579

```
578 Возвращает InnerRequest->OnRequestProgress64()
```

<a id="sym-1504028"></a>

## FTransactionallySafeHttpRequest::OnRequestWillRetry

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 581 · function

```
FHttpRequestWillRetryDelegate & FTransactionallySafeHttpRequest::OnRequestWillRetry()
```

Возвращает результат InnerRequest->OnRequestWillRetry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 581–584

```
583 Возвращает InnerRequest->OnRequestWillRetry()
```

<a id="sym-1504029"></a>

## FTransactionallySafeHttpRequest::OnHeaderReceived

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 586 · function

```
FHttpRequestHeaderReceivedDelegate & FTransactionallySafeHttpRequest::OnHeaderReceived()
```

Возвращает результат InnerRequest->OnHeaderReceived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 586–589

```
588 Возвращает InnerRequest->OnHeaderReceived()
```

<a id="sym-1504030"></a>

## FTransactionallySafeHttpRequest::OnStatusCodeReceived

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 591 · function

```
FHttpRequestStatusCodeReceivedDelegate & FTransactionallySafeHttpRequest::OnStatusCodeReceived()
```

Возвращает результат InnerRequest->OnStatusCodeReceived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 591–594

```
593 Возвращает InnerRequest->OnStatusCodeReceived()
```

<a id="sym-1504031"></a>

## FTransactionallySafeHttpRequest::FTransactionallySafeHttpRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 19 · prototype

```
FTransactionallySafeHttpRequest::FTransactionallySafeHttpRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503987)

<a id="sym-1504032"></a>

## FTransactionallySafeHttpRequest::~FTransactionallySafeHttpRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 20 · prototype

```
FTransactionallySafeHttpRequest::~FTransactionallySafeHttpRequest()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1504033"></a>

## FTransactionallySafeHttpRequest::GetURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 23 · prototype

```
const FString & FTransactionallySafeHttpRequest::GetURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503988)

Комментарий исходника

```
IHttpBase
```

<a id="sym-1504034"></a>

## FTransactionallySafeHttpRequest::GetURLParameter

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 24 · prototype

```
FString FTransactionallySafeHttpRequest::GetURLParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504005)

<a id="sym-1504035"></a>

## FTransactionallySafeHttpRequest::GetHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 25 · prototype

```
FString FTransactionallySafeHttpRequest::GetHeader(const FString & HeaderName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503991)

<a id="sym-1504036"></a>

## FTransactionallySafeHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 26 · prototype

```
TArray<FString> FTransactionallySafeHttpRequest::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503992)

<a id="sym-1504037"></a>

## FTransactionallySafeHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 27 · prototype

```
FString FTransactionallySafeHttpRequest::GetContentType() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504007)

<a id="sym-1504038"></a>

## FTransactionallySafeHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 28 · prototype

```
uint64 FTransactionallySafeHttpRequest::GetContentLength() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504006)

<a id="sym-1504039"></a>

## FTransactionallySafeHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 29 · prototype

```
const TArray<uint8> & FTransactionallySafeHttpRequest::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503999)

<a id="sym-1504040"></a>

## FTransactionallySafeHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 32 · prototype

```
FString FTransactionallySafeHttpRequest::GetVerb() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503993)

Комментарий исходника

```
IHttpRequest
```

<a id="sym-1504041"></a>

## FTransactionallySafeHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 33 · prototype

```
void FTransactionallySafeHttpRequest::SetVerb(const FString & InVerb)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503994)

<a id="sym-1504042"></a>

## FTransactionallySafeHttpRequest::SetURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 34 · prototype

```
void FTransactionallySafeHttpRequest::SetURL(const FString & InURL)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503989)

<a id="sym-1504043"></a>

## FTransactionallySafeHttpRequest::GetOption

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 35 · prototype

```
FString FTransactionallySafeHttpRequest::GetOption(const FName Option) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503995)

<a id="sym-1504044"></a>

## FTransactionallySafeHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 36 · prototype

```
void FTransactionallySafeHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503996)

<a id="sym-1504045"></a>

## FTransactionallySafeHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 37 · prototype

```
void FTransactionallySafeHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503997)

<a id="sym-1504046"></a>

## FTransactionallySafeHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 38 · prototype

```
void FTransactionallySafeHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503998)

<a id="sym-1504047"></a>

## FTransactionallySafeHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 39 · prototype

```
void FTransactionallySafeHttpRequest::SetContentAsString(const FString & ContentString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1504000)

<a id="sym-1504048"></a>

## FTransactionallySafeHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 40 · prototype

```
bool FTransactionallySafeHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504001)

<a id="sym-1504049"></a>

## FTransactionallySafeHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 41 · prototype

```
bool FTransactionallySafeHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504002)

<a id="sym-1504050"></a>

## FTransactionallySafeHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 42 · prototype

```
bool FTransactionallySafeHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504008)

<a id="sym-1504051"></a>

## FTransactionallySafeHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 43 · prototype

```
void FTransactionallySafeHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503990)

<a id="sym-1504052"></a>

## FTransactionallySafeHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 44 · prototype

```
void FTransactionallySafeHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504009)

<a id="sym-1504053"></a>

## FTransactionallySafeHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 45 · prototype

```
bool FTransactionallySafeHttpRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504010)

<a id="sym-1504054"></a>

## FTransactionallySafeHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 46 · prototype

```
void FTransactionallySafeHttpRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504011)

<a id="sym-1504055"></a>

## FTransactionallySafeHttpRequest::GetStatus

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 47 · prototype

```
EHttpRequestStatus::Type FTransactionallySafeHttpRequest::GetStatus() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504003)

<a id="sym-1504056"></a>

## FTransactionallySafeHttpRequest::GetFailureReason

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 48 · prototype

```
EHttpFailureReason FTransactionallySafeHttpRequest::GetFailureReason() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504012)

<a id="sym-1504057"></a>

## FTransactionallySafeHttpRequest::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 49 · prototype

```
const FString & FTransactionallySafeHttpRequest::GetEffectiveURL() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504004)

<a id="sym-1504058"></a>

## FTransactionallySafeHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 50 · prototype

```
const FHttpResponsePtr FTransactionallySafeHttpRequest::GetResponse() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504013)

<a id="sym-1504059"></a>

## FTransactionallySafeHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 51 · prototype

```
void FTransactionallySafeHttpRequest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504014)

<a id="sym-1504060"></a>

## FTransactionallySafeHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 52 · prototype

```
float FTransactionallySafeHttpRequest::GetElapsedTime() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504015)

<a id="sym-1504061"></a>

## FTransactionallySafeHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 53 · prototype

```
void FTransactionallySafeHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504016)

<a id="sym-1504062"></a>

## FTransactionallySafeHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 54 · prototype

```
EHttpRequestDelegateThreadPolicy FTransactionallySafeHttpRequest::GetDelegateThreadPolicy() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504017)

<a id="sym-1504063"></a>

## FTransactionallySafeHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 55 · prototype

```
void FTransactionallySafeHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504018)

<a id="sym-1504064"></a>

## FTransactionallySafeHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 56 · prototype

```
EHttpRequestPriority FTransactionallySafeHttpRequest::GetPriority() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504019)

<a id="sym-1504065"></a>

## FTransactionallySafeHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 57 · prototype

```
void FTransactionallySafeHttpRequest::SetTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504020)

<a id="sym-1504066"></a>

## FTransactionallySafeHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 58 · prototype

```
void FTransactionallySafeHttpRequest::ClearTimeout()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504021)

<a id="sym-1504067"></a>

## FTransactionallySafeHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 59 · prototype

```
void FTransactionallySafeHttpRequest::ResetTimeoutStatus()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504022)

<a id="sym-1504068"></a>

## FTransactionallySafeHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 60 · prototype

```
TOptional<float> FTransactionallySafeHttpRequest::GetTimeout() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504023)

<a id="sym-1504069"></a>

## FTransactionallySafeHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 61 · prototype

```
void FTransactionallySafeHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504024)

<a id="sym-1504070"></a>

## FTransactionallySafeHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 62 · prototype

```
void FTransactionallySafeHttpRequest::ProcessRequestUntilComplete()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504025)

<a id="sym-1504071"></a>

## FTransactionallySafeHttpRequest::OnProcessRequestComplete

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 64 · prototype

```
FHttpRequestCompleteDelegate & FTransactionallySafeHttpRequest::OnProcessRequestComplete()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504026)

<a id="sym-1504072"></a>

## FTransactionallySafeHttpRequest::OnRequestProgress64

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 65 · prototype

```
FHttpRequestProgressDelegate64 & FTransactionallySafeHttpRequest::OnRequestProgress64()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504027)

<a id="sym-1504073"></a>

## FTransactionallySafeHttpRequest::OnRequestWillRetry

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 66 · prototype

```
FHttpRequestWillRetryDelegate & FTransactionallySafeHttpRequest::OnRequestWillRetry()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504028)

<a id="sym-1504074"></a>

## FTransactionallySafeHttpRequest::OnHeaderReceived

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 67 · prototype

```
FHttpRequestHeaderReceivedDelegate & FTransactionallySafeHttpRequest::OnHeaderReceived()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504029)

<a id="sym-1504075"></a>

## FTransactionallySafeHttpRequest::OnStatusCodeReceived

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.h, строка 68 · prototype

```
FHttpRequestStatusCodeReceivedDelegate & FTransactionallySafeHttpRequest::OnStatusCodeReceived()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504030)

<a id="sym-1504076"></a>

## FUnixPlatformHttp::Init

Source/Runtime/Online/HTTP/Private/Unix/UnixPlatformHttp.cpp, строка 7 · function

```
void FUnixPlatformHttp::Init()
```

Передаёт управление FCurlHttpManager::InitCurl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает FCurlHttpManager::InitCurl()
```

<a id="sym-1504077"></a>

## FUnixPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Private/Unix/UnixPlatformHttp.cpp, строка 12 · function

```
class:FHttpManager * FUnixPlatformHttp::CreatePlatformHttpManager()
```

AST · строки 12–15

```
14 Возвращает new FCurlHttpManager()
```

<a id="sym-1504078"></a>

## FUnixPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Private/Unix/UnixPlatformHttp.cpp, строка 17 · function

```
void FUnixPlatformHttp::Shutdown()
```

Передаёт управление FCurlHttpManager::ShutdownCurl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FCurlHttpManager::ShutdownCurl()
```

<a id="sym-1504079"></a>

## FUnixPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Private/Unix/UnixPlatformHttp.cpp, строка 22 · function

```
IHttpRequest * FUnixPlatformHttp::ConstructRequest()
```

AST · строки 22–25

```
24 Возвращает new FCurlHttpRequest()
```

<a id="sym-1504080"></a>

## UE_WinHttpStatusHttpCallback

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 21 · function

```
void CALLBACK UE_WinHttpStatusHttpCallback(HINTERNET hInternet,DWORD_PTR dwContext,DWORD dwInternetStatus,LPVOID lpvStatusInformation,DWORD dwStatusInformationLength)
```

AST · строки 21–36

```
23 Объявляет — const EWinHttpCallbackStatus Status = static_cast<EWinHttpCallbackStatus>(dwInternetStatus);
24 Если (!IsValidStatus(Status))
26   Вызывает UE_LOGF(LogWinHttp, Warning, "Received unknown WinHttp Status %lu", dwInternetStatus)
27   Завершает вызов без значения
31 Если (dwContext)
33   Объявляет — FWinHttpConnectionHttp* const RequestContext = reinterpret_cast<FWinHttpConnectionHttp*>(dwContext);
34   Вызывает RequestContext->HandleHttpStatusCallback(hInternet, Status, lpvStatusInformation, dwStatusInformationLength)
```

<a id="sym-1504081"></a>

## FWinHttpConnectionHttp::CreateHttpConnection

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 38 · function

```
TSharedPtr<FWinHttpConnectionHttp,ESPMode::ThreadSafe> FWinHttpConnectionHttp::CreateHttpConnection(FWinHttpSession & InSession,const FString & InVerb,const FString & InUrl,const TMap<FString,FString> & InHeaders,const TSharedPtr<FRequestPayload,ESPMode::ThreadSafe> & InPayload)
```

AST · строки 38–92

```
45 Если (!InSession.IsValid())
47   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp Request with no active session")
48   Возвращает nullptr
51 Если (InVerb.IsEmpty())
53   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp Request with an empty verb")
54   Возвращает nullptr
57 Если (InUrl.IsEmpty())
59   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp Request with an empty url")
60   Возвращает nullptr
63 Объявляет — const bool bIsSecure = FGenericPlatformHttp::IsSecureProtocol(InUrl).Get(false);
64 Если (!bIsSecure && InSession.AreOnlySecureConnectionsAllowed())
66   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create an insecure WinHttp Request which is disabled on this platform")
67   Возвращает nullptr
70 Объявляет — const FString Domain = FGenericPlatformHttp::GetUrlDomain(InUrl);
71 Если (Domain.IsEmpty())
73   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp Request with an unset domain")
74   Возвращает nullptr
77 Объявляет — const FString PathAndQuery = FGenericPlatformHttp::GetUrlPath(InUrl, true, false);
78 Если (PathAndQuery.IsEmpty())
80   Вызывает UE_LOGF(LogWinHttp, Warning, "Attempted to create a WinHttp Request with an unset path")
81   Возвращает nullptr
84 Объявляет — TOptional<uint16> Port = FGenericPlatformHttp::GetUrlPort(InUrl);
85 Объявляет — TSharedRef<FWinHttpConnectionHttp, ESPMode::ThreadSafe> Result = MakeShareable(new FWinHttpConnectionHttp(InSession, InVerb, InUrl, bIsSecure, Domain, Port, PathAndQuery, InHeaders, InPayload));
86 Если (!Result->IsValid())
88   Возвращает nullptr
91 Возвращает Result
```

<a id="sym-1504082"></a>

## FWinHttpConnectionHttp::~FWinHttpConnectionHttp

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 94 · function

```
FWinHttpConnectionHttp::~FWinHttpConnectionHttp()
```

AST · строки 94–105

```
96 Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Destructing WinHttp request", this)
98 Вызывает RequestHandle.Reset()
99 Вызывает ConnectionHandle.Reset()
101 Если (FWinHttpHttpManager* const HttpManager = FWinHttpHttpManager::GetManager())
103   Вызывает HttpManager->ReleaseRequestResources(*this)
```

<a id="sym-1504083"></a>

## FWinHttpConnectionHttp::IsValid

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 107 · function

```
bool FWinHttpConnectionHttp::IsValid() const
```

AST · строки 107–111

```
109 Объявляет — FScopeLock ScopeLock(&SyncObject);
110 Возвращает ConnectionHandle.IsValid() && RequestHandle.IsValid()
```

<a id="sym-1504084"></a>

## FWinHttpConnectionHttp::GetRequestUrl

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 113 · function

```
const FString & FWinHttpConnectionHttp::GetRequestUrl() const
```

Границы Ctags · строки 113–117

```
116 Возвращает RequestUrl
```

<a id="sym-1504085"></a>

## FWinHttpConnectionHttp::GetHandle

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 119 · function

```
void * FWinHttpConnectionHttp::GetHandle()
```

Возвращает результат RequestHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–123

```
122 Возвращает RequestHandle.Get()
```

<a id="sym-1504086"></a>

## FWinHttpConnectionHttp::StartRequest

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 125 · function

```
bool FWinHttpConnectionHttp::StartRequest()
```

AST · строки 125–171

```
127 Объявляет — FScopeLock ScopeLock(&SyncObject);
128 Если (CurrentAction != EState::WaitToStart)
130   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Attempted to start a request that has already started", this)
131   Возвращает false
134 Записывает в KeepAlive значение StaticCastSharedRef<FWinHttpConnectionHttp>(AsShared())
136 Если (WinHttpSetStatusCallback(RequestHandle.Get(), UE_WinHttpStatusHttpCallback, WINHTTP_CALLBACK_FLAG_ALL_NOTIFICATIONS, 0) == WINHTTP_INVALID_STATUS_CALLBACK)
138   Объявляет — const DWORD ErrorCode = GetLastError();
139   Вызывает FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure(ErrorCode)
140   Вызывает KeepAlive.Reset()
141   Возвращает false
145 Если (Payload.IsValid())
147   Объявляет — const uint64 NumBytesToWriteNow = FMath::Min((uint64)(UE_WINHTTP_WRITE_BUFFER_BYTES), Payload->GetContentLength());
148   Вызывает PayloadBuffer.SetNumUninitialized(NumBytesToWriteNow, EAllowShrinking::No)
150   Объявляет — const uint64 BufferSize = Payload->FillOutputBuffer(MakeArrayView(PayloadBuffer), 0);
151   Вызывает PayloadBuffer.SetNumUninitialized(BufferSize, EAllowShrinking::No)
154 Записывает в CurrentAction значение EState::SendRequest
155 Если (!SendRequest())
157   Записывает в CurrentAction значение EState::WaitToStart
159   Если (!WinHttpSetStatusCallback(RequestHandle.Get(), nullptr, WINHTTP_CALLBACK_FLAG_ALL_NOTIFICATIONS, 0))
161     Объявляет — const DWORD ErrorCode = GetLastError();
162     Вызывает FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure(ErrorCode)
165   Вызывает FinalState.Reset()
166   Вызывает KeepAlive.Reset()
167   Возвращает false
170 Возвращает true
```

<a id="sym-1504087"></a>

## FWinHttpConnectionHttp::CancelRequest

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 173 · function

```
bool FWinHttpConnectionHttp::CancelRequest()
```

AST · строки 173–194

```
175 Объявляет — FScopeLock ScopeLock(&SyncObject);
177 Если (bRequestCancelled)
179   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Attempting to cancel an already cancelling WinHttp Request", this)
180   Возвращает true
183 Если (FinalState.IsSet())
185   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Attempted to cancel finished WinHttp Request", this)
186   Возвращает false
189 Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Cancelling WinHttp Request", this)
190 Записывает в bRequestCancelled значение true
192 Вызывает FinishRequest(EHttpRequestStatus::Failed)
193 Возвращает true
```

<a id="sym-1504088"></a>

## FWinHttpConnectionHttp::IsComplete

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 196 · function

```
bool FWinHttpConnectionHttp::IsComplete() const
```

AST · строки 196–200

```
198 Объявляет — FScopeLock ScopeLock(&SyncObject);
199 Возвращает FinalState.IsSet()
```

<a id="sym-1504089"></a>

## FWinHttpConnectionHttp::PumpMessages

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 202 · function

```
void FWinHttpConnectionHttp::PumpMessages()
```

AST · строки 202–289

```
205 Если (!bHasPendingDelegate)
207   Завершает вызов без значения
211 Записывает в bHasPendingDelegate значение false
214 Объявляет — TSharedRef<IWinHttpConnection, ESPMode::ThreadSafe> LocalKeepAlive(AsShared());
216 Объявляет — FScopeLock ScopeLock(&SyncObject);
218 Если (bRequestCancelled)
220   Завершает вызов без значения
223 Если (CurrentChunk.Num() > 0)
227   Обновляет BytesWrittenToGameThreadChunk операцией += с CurrentChunk.Num()
228   Если (GameThreadChunk.Num() == 0)
230     Записывает в GameThreadChunk значение MoveTemp(CurrentChunk)
232   Иначе
234     Вызывает GameThreadChunk.Append(CurrentChunk)
236   Объявляет — const uint64 ReserveChunkSize = ResponseContentLength >= BytesWrittenToGameThreadChunk ? (ResponseContentLength - BytesWrittenToGameThreadChunk) : UE_WINHTTP_READ_BUFFER_BYTES;
239   Вызывает CurrentChunk.Reset(ReserveChunkSize)
243 Если (BytesToReportSent.IsSet() || BytesToReportReceived.IsSet())
245   Объявляет — const uint64 BytesSent = BytesToReportSent.Get(0);
246   Вызывает BytesToReportSent.Reset()
248   Объявляет — const uint64 BytesReceived = BytesToReportReceived.Get(0);
249   Вызывает BytesToReportReceived.Reset()
251   Вызывает OnDataTransferredHandler.ExecuteIfBound(BytesSent, BytesReceived)
252   Если (bRequestCancelled)
255     Завершает вызов без значения
260 Если (HeaderKeysToReportReceived.Num())
262   Объявляет — TArray<FString> LocalHeadersToReport = MoveTemp(HeaderKeysToReportReceived);
263   Вызывает HeaderKeysToReportReceived.Reset()
265   Перебор — for (const FString& HeaderKey : LocalHeadersToReport)
267     Вызывает OnHeaderReceivedHandler.ExecuteIfBound(HeaderKey, HeadersReceived.FindChecked(HeaderKey))
268     Если (bRequestCancelled)
271       Завершает вызов без значения
277 Если (OnRequestCompleteHandler.IsBound() && FinalState.IsSet())
279   Объявляет — FWinHttpConnectionHttpOnRequestComplete LocalCompleteHandler = MoveTemp(OnRequestCompleteHandler);
280   Вызывает OnRequestCompleteHandler.Unbind()
282   Вызывает LocalCompleteHandler.ExecuteIfBound(FinalState.GetValue())
283   Если (bRequestCancelled)
286     Завершает вызов без значения
```

<a id="sym-1504090"></a>

## FWinHttpConnectionHttp::PumpStates

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 291 · function

```
void FWinHttpConnectionHttp::PumpStates()
```

AST · строки 291–376

```
293 Объявляет — FScopeLock ScopeLock(&SyncObject);
295 Объявляет — const int32 MaxStateChanges = 20;
296 Цикл — for (int32 NumStateChanges = 0; NumStateChanges < MaxStateChanges; ++NumStateChanges)
298   Выбор ветви — switch (CurrentAction)
300     Ветка EState::WaitToStart
301     Ветка EState::WaitForSendComplete
302     Ветка EState::WaitForResponseHeaders
303     Ветка EState::WaitForNextResponseBodyChunkSize
304     Ветка EState::WaitForNextResponseBodyChunkData
305     Ветка EState::Finished
308       Завершает вызов без значения
311     Ветка EState::SendRequest
313       Если (!SendRequest())
315         Вызывает FinishRequest(EHttpRequestStatus::Failed)
316         Завершает вызов без значения
318       Переходит к следующей итерации — continue;
321     Ветка EState::SendAdditionalRequestBody
323       Вызывает check(HasRequestBodyToSend())
324       Если (!SendAdditionalRequestBody())
326         Вызывает FinishRequest(EHttpRequestStatus::Failed)
327         Завершает вызов без значения
329       Переходит к следующей итерации — continue;
332     Ветка EState::RequestResponse
334       Если (!RequestResponse())
336         Вызывает FinishRequest(EHttpRequestStatus::Failed)
337         Завершает вызов без значения
339       Переходит к следующей итерации — continue;
342     Ветка EState::ProcessResponseHeaders
344       Если (!ProcessResponseHeaders())
346         Вызывает FinishRequest(EHttpRequestStatus::Failed)
347         Завершает вызов без значения
350       Переходит к следующей итерации — continue;
353     Ветка EState::RequestNextResponseBodyChunkSize
355       Если (!RequestNextResponseBodyChunkSize())
357         Вызывает FinishRequest(EHttpRequestStatus::Failed)
358         Завершает вызов без значения
360       Переходит к следующей итерации — continue;
363     Ветка EState::RequestNextResponseBodyChunkData
365       Если (!RequestNextResponseBodyChunkData())
367         Вызывает FinishRequest(EHttpRequestStatus::Failed)
368         Завершает вызов без значения
370       Переходит к следующей итерации — continue;
374   Вызывает checkNoEntry()
```

<a id="sym-1504091"></a>

## FWinHttpConnectionHttp::SetDataTransferredHandler

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 378 · function

```
void FWinHttpConnectionHttp::SetDataTransferredHandler(FWinHttpConnectionHttpOnDataTransferred && Handler)
```

AST · строки 378–388

```
380 Объявляет — FScopeLock ScopeLock(&SyncObject);
381 Если (CurrentAction != EState::WaitToStart)
383   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Attempting to set the Data Transfer handler on a request that has already started", this)
384   Завершает вызов без значения
387 Записывает в OnDataTransferredHandler значение MoveTemp(Handler)
```

<a id="sym-1504092"></a>

## FWinHttpConnectionHttp::SetHeaderReceivedHandler

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 390 · function

```
void FWinHttpConnectionHttp::SetHeaderReceivedHandler(FWinHttpConnectionHttpOnHeaderReceived && Handler)
```

AST · строки 390–400

```
392 Объявляет — FScopeLock ScopeLock(&SyncObject);
393 Если (CurrentAction != EState::WaitToStart)
395   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Attempting to set the Header Received handler on a request that has already started", this)
396   Завершает вызов без значения
399 Записывает в OnHeaderReceivedHandler значение MoveTemp(Handler)
```

<a id="sym-1504093"></a>

## FWinHttpConnectionHttp::SetRequestCompletedHandler

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 402 · function

```
void FWinHttpConnectionHttp::SetRequestCompletedHandler(FWinHttpConnectionHttpOnRequestComplete && Handler)
```

AST · строки 402–412

```
404 Объявляет — FScopeLock ScopeLock(&SyncObject);
405 Если (CurrentAction != EState::WaitToStart)
407   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Attempting to set the Request Complete handler on a request that has already started", this)
408   Завершает вызов без значения
411 Записывает в OnRequestCompleteHandler значение MoveTemp(Handler)
```

<a id="sym-1504094"></a>

## FWinHttpConnectionHttp::FWinHttpConnectionHttp

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 414 · function

```
FWinHttpConnectionHttp::FWinHttpConnectionHttp(FWinHttpSession & InSession,const FString & InVerb,const FString & InUrl,const bool bInIsSecure,const FString & InDomain,const TOptional<uint16> InPort,const FString & InPathAndQuery,const TMap<FString,FString> & InHeaders,const TSharedPtr<FRequestPayload,ESPMode::ThreadSafe> & InPayload)
```

AST · строки 414–476

```
424 Инициализирует — : RequestUrl(InUrl)
426 Объявляет — const uint32 LogPort = InPort.Get(bInIsSecure ? 443 : 80);
427 Объявляет — const uint64 LogPayloadSize = InPayload.IsValid() ? InPayload->GetContentLength() : 0;
429 Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Creating request. InVerb=[%ls] bIsSecure=[%d] Domain=[%ls] Port=[%u] Path=[%ls] PaylodSize=[%llu]", this, *InVerb, bInIsSecure, *InDomain, LogPort, *InPathAndQuery, LogPayloadSize)
435 Объявляет — INTERNET_PORT InternetPort = InPort.Get(INTERNET_DEFAULT_PORT);
436 Записывает в ConnectionHandle значение WinHttpConnect(InSession.Get(), TCHAR_TO_WCHAR(*InDomain), InternetPort, 0)
437 Если (!ConnectionHandle.IsValid())
439   Объявляет — const DWORD ErrorCode = GetLastError();
440   Вызывает FWinHttpErrorHelper::LogWinHttpConnectFailure(ErrorCode)
441   Завершает вызов без значения
444 Объявляет — const LPWSTR HttpVersion = NULL;
445 Объявляет — const LPWSTR RequestReferrer = WINHTTP_NO_REFERER;
446 Объявляет — LPCWSTR* AcceptedMediaTypes = WINHTTP_DEFAULT_ACCEPT_TYPES;
447 Объявляет — const DWORD Flags = bInIsSecure ? WINHTTP_FLAG_SECURE : 0;
449 Записывает в RequestHandle значение WinHttpOpenRequest(ConnectionHandle.Get(), TCHAR_TO_WCHAR(*InVerb), TCHAR_TO_WCHAR(*InPathAndQuery), HttpVersion, RequestReferrer, AcceptedMediaTypes, Flags)
450 Если (!RequestHandle.IsValid())
452   Объявляет — const DWORD ErrorCode = GetLastError();
453   Вызывает FWinHttpErrorHelper::LogWinHttpOpenRequestFailure(ErrorCode)
454   Вызывает ConnectionHandle.Reset()
455   Завершает вызов без значения
458 Если (InHeaders.Num() > 0)
460   Если (!SetHeaders(InHeaders))
462     Вызывает RequestHandle.Reset()
463     Вызывает ConnectionHandle.Reset()
464     Завершает вызов без значения
467 Если (InPayload.IsValid())
469   Если (!SetPayload(InPayload.ToSharedRef()))
471     Вызывает RequestHandle.Reset()
472     Вызывает ConnectionHandle.Reset()
473     Завершает вызов без значения
```

<a id="sym-1504095"></a>

## FWinHttpConnectionHttp::SetHeaders

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 478 · function

```
bool FWinHttpConnectionHttp::SetHeaders(const TMap<FString,FString> & Headers)
```

AST · строки 478–545

```
480 Если (Headers.Num() == 0)
482   Возвращает true
485 Объявляет — FScopeLock ScopeLock(&SyncObject);
486 Если (CurrentAction != EState::WaitToStart)
488   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Attempted to set headers on request that has already started", this)
489   Возвращает false
493 Перебор — for (const TPair<FString, FString>& HeaderPair : Headers)
495   Если (HeaderPair.Key.IsEmpty())
497     Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Attempted to set empty header key", this)
498     Возвращает false
502 Объявляет — FString HeaderBuffer;
504 Объявляет — const int32 NumCharsColonSpace = 2;
505 Перебор — for (const TPair<FString, FString>& HeaderPair : Headers)
507   Если (HeaderPair.Key.IsEmpty())
509     Переходит к следующей итерации — continue;
512   Объявляет — const int32 StringSizeNeeded = HeaderPair.Key.Len() + NumCharsColonSpace + HeaderPair.Value.Len();
513   Вызывает HeaderBuffer.Reset(StringSizeNeeded)
515   Вызывает HeaderBuffer.Append(HeaderPair.Key)
516   Вызывает HeaderBuffer.AppendChar(TEXT(':'))
517   Вызывает HeaderBuffer.AppendChar(TEXT(' '))
518   Вызывает HeaderBuffer.Append(HeaderPair.Value)
519   Вызывает check(HeaderBuffer.Len() == StringSizeNeeded)
521   Объявляет — const DWORD HeadersLength = HeaderBuffer.Len();
522   Объявляет — const DWORD Flags = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE;
524   Если (!WinHttpAddRequestHeaders(RequestHandle.Get(), TCHAR_TO_WCHAR(*HeaderBuffer), HeadersLength, Flags))
526     Объявляет — const DWORD ErrorCode = GetLastError();
531     Если (HeaderPair.Value.IsEmpty() && ErrorCode == ERROR_WINHTTP_HEADER_NOT_FOUND)
533       Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Ignoring request to clear header as it was not set. HeaderKey=[%ls]", this, *HeaderPair.Key)
534       Переходит к следующей итерации — continue;
537     Вызывает FWinHttpErrorHelper::LogWinHttpAddRequestHeadersFailure(ErrorCode)
539     Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Failed to add header to request. Header=[%ls]", this, *HeaderBuffer)
540     Возвращает false
544 Возвращает true
```

<a id="sym-1504096"></a>

## FWinHttpConnectionHttp::SetHeader

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 547 · function

```
bool FWinHttpConnectionHttp::SetHeader(const FString & Key,const FString & Value)
```

AST · строки 547–598

```
549 Если (Key.IsEmpty())
551   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Attempted to set empty header key", this)
552   Возвращает false
555 Объявляет — FScopeLock ScopeLock(&SyncObject);
556 Если (CurrentAction != EState::WaitToStart)
558   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Attempted to set headers on request that has already started", this)
559   Возвращает false
562 Объявляет — FString HeaderBuffer;
564 Объявляет — const int32 NumCharsColonSpace = 2;
566 Объявляет — const int32 StringSizeNeeded = Key.Len() + NumCharsColonSpace + Value.Len();
567 Вызывает HeaderBuffer.Reset(StringSizeNeeded)
569 Вызывает HeaderBuffer.Append(Key)
570 Вызывает HeaderBuffer.AppendChar(TEXT(':'))
571 Вызывает HeaderBuffer.AppendChar(TEXT(' '))
572 Вызывает HeaderBuffer.Append(Value)
573 Вызывает check(HeaderBuffer.Len() == StringSizeNeeded)
575 Объявляет — const DWORD HeaderLength = HeaderBuffer.Len();
576 Объявляет — const DWORD Flags = WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE;
578 Если (!WinHttpAddRequestHeaders(RequestHandle.Get(), TCHAR_TO_WCHAR(*HeaderBuffer), HeaderLength, Flags))
580   Объявляет — const DWORD ErrorCode = GetLastError();
585   Если (Value.IsEmpty() && ErrorCode == ERROR_WINHTTP_HEADER_NOT_FOUND)
587     Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Ignoring request to clear header as it was not set. HeaderKey=[%ls]", this, *Key)
588     Возвращает true
591   Вызывает FWinHttpErrorHelper::LogWinHttpAddRequestHeadersFailure(ErrorCode)
593   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Failed to add header to request. Header=[%ls]", this, *HeaderBuffer)
594   Возвращает false
597 Возвращает true
```

<a id="sym-1504097"></a>

## FWinHttpConnectionHttp::SetPayload

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 600 · function

```
bool FWinHttpConnectionHttp::SetPayload(const TSharedRef<FRequestPayload,ESPMode::ThreadSafe> & InPayload)
```

AST · строки 600–611

```
602 Объявляет — FScopeLock ScopeLock(&SyncObject);
603 Если (CurrentAction != EState::WaitToStart)
605   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Attempted to set playload for request that has already started", this)
606   Возвращает false
609 Записывает в Payload значение InPayload
610 Возвращает true
```

<a id="sym-1504098"></a>

## FWinHttpConnectionHttp::SendRequest

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 613 · function

```
bool FWinHttpConnectionHttp::SendRequest()
```

AST · строки 613–647

```
615 Вызывает check(CurrentAction == EState::WaitToStart || CurrentAction == EState::SendRequest)
616 Объявляет — const EState StateAtStart = CurrentAction;
619 Записывает в NumBytesSuccessfullySent значение 0
621 Объявляет — const LPCWSTR AdditionalHeaders = WINHTTP_NO_ADDITIONAL_HEADERS;
622 Объявляет — const DWORD AdditionalHeaderCount = 0;
623 Объявляет — const LPVOID DataToSendImmediately = (PayloadBuffer.Num() > 0) ? PayloadBuffer.GetData() : WINHTTP_NO_REQUEST_DATA;
624 Объявляет — const DWORD DataToSendImmediatelyLength = PayloadBuffer.Num();
625 Объявляет — const DWORD TotalDataLength = Payload.IsValid() ? Payload->GetContentLength() : 0;
626 Объявляет — DWORD_PTR Context = reinterpret_cast<DWORD_PTR>(this);
628 Записывает в CurrentAction значение EState::WaitForSendComplete
629 Цикл с условием — while (!WinHttpSendRequest(RequestHandle.Get(), AdditionalHeaders, AdditionalHeaderCount, DataToSendImmediately, DataToSendImmediatelyLength, TotalDataLength, Context))
631   Объявляет — const DWORD ErrorCode = GetLastError();
632   Вызывает FWinHttpErrorHelper::LogWinHttpSendRequestFailure(ErrorCode)
634   Если (ErrorCode == ERROR_WINHTTP_RESEND_REQUEST && RequestHandle.IsValid())
638     Переходит к следующей итерации — continue;
641   Записывает в CurrentAction значение StateAtStart
642   Возвращает false
646 Возвращает true
```

<a id="sym-1504099"></a>

## FWinHttpConnectionHttp::IncrementSentByteCounts

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 649 · function

```
void FWinHttpConnectionHttp::IncrementSentByteCounts(const uint64 AmountSent)
```

AST · строки 649–665

```
651 Вызывает check(CurrentAction == EState::WaitForSendComplete)
653 Если (!BytesToReportSent.IsSet())
655   Записывает в BytesToReportSent значение AmountSent
657 Иначе
659   Обновляет BytesToReportSent.GetValue() операцией += с AmountSent
662 Записывает в bHasPendingDelegate значение true
664 Обновляет NumBytesSuccessfullySent операцией += с AmountSent
```

<a id="sym-1504100"></a>

## FWinHttpConnectionHttp::IncrementReceivedByteCounts

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 667 · function

```
void FWinHttpConnectionHttp::IncrementReceivedByteCounts(const uint64 AmountReceived)
```

AST · строки 667–681

```
669 Вызывает check(CurrentAction == EState::WaitForNextResponseBodyChunkData)
671 Если (!BytesToReportReceived.IsSet())
673   Записывает в BytesToReportReceived значение AmountReceived
675 Иначе
677   Обновляет BytesToReportReceived.GetValue() операцией += с AmountReceived
680 Записывает в bHasPendingDelegate значение true
```

<a id="sym-1504101"></a>

## FWinHttpConnectionHttp::HasRequestBodyToSend

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 683 · function

```
bool FWinHttpConnectionHttp::HasRequestBodyToSend() const
```

AST · строки 683–691

```
685 Если (!Payload.IsValid())
687   Возвращает false
690 Возвращает Payload->GetContentLength() > NumBytesSuccessfullySent
```

<a id="sym-1504102"></a>

## FWinHttpConnectionHttp::SendAdditionalRequestBody

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 693 · function

```
bool FWinHttpConnectionHttp::SendAdditionalRequestBody()
```

AST с фрагментами · строки 693–731

```
695 Вызывает check(CurrentAction == EState::SendAdditionalRequestBody)
696 Вызывает check(HasRequestBodyToSend())
697 Вызывает check(Payload.IsValid())
699 Объявляет — const int64 TotalBytesLeftToWrite = Payload->GetContentLength() - NumBytesSuccessfullySent;
700 Вызывает check(TotalBytesLeftToWrite > 0)
703 Объявляет — const int64 OptimalAmountToWrite = FMath::Min(TotalBytesLeftToWrite, UE_WINHTTP_WRITE_BUFFER_BYTES);
704 Вызывает PayloadBuffer.SetNumUninitialized(OptimalAmountToWrite, EAllowShrinking::No)
707 Объявляет — const int64 ActualDataSize = Payload->FillOutputBuffer(MakeArrayView(PayloadBuffer), NumBytesSuccessfullySent);
708 Если (ActualDataSize < 1)
711   Вызывает PayloadBuffer.Reset(0)
712   Возвращает true
716 Вызывает PayloadBuffer.SetNumUninitialized(ActualDataSize, EAllowShrinking::No)
718 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Writing Data. NumBytes=[%u] TotalBytesWritten=[%llu] TotalBytes=[%llu]", this, PayloadBuffer.Num(), NumBytesSuccessfullySent, Payload->GetContentLength())
720 Записывает в CurrentAction значение EState::WaitForSendComplete
721 Если (!WinHttpWriteData(RequestHandle.Get(), PayloadBuffer.GetData(), PayloadBuffer.Num(), NULL))
723   Объявляет — const DWORD ErrorCode = GetLastError();
724   Вызывает FWinHttpErrorHelper::LogWinHttpWriteDataFailure(ErrorCode)
726   Записывает в CurrentAction значение EState::SendAdditionalRequestBody
727   Возвращает false
730 Возвращает true
```

<a id="sym-1504103"></a>

## FWinHttpConnectionHttp::RequestResponse

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 733 · function

```
bool FWinHttpConnectionHttp::RequestResponse()
```

AST · строки 733–758

```
735 Вызывает check(CurrentAction == EState::RequestResponse)
736 Вызывает check(!Payload.IsValid() || Payload->GetContentLength() == NumBytesSuccessfullySent)
739 Записывает в CurrentAction значение EState::WaitForResponseHeaders
740 Если (!WinHttpReceiveResponse(RequestHandle.Get(), NULL))
743   Объявляет — const DWORD ErrorCode = GetLastError();
744   Вызывает FWinHttpErrorHelper::LogWinHttpReceiveResponseFailure(ErrorCode)
747   Если (ErrorCode == ERROR_WINHTTP_RESEND_REQUEST)
749     Записывает в CurrentAction значение EState::SendRequest
750     Возвращает SendRequest()
753   Записывает в CurrentAction значение EState::RequestResponse
754   Возвращает false
757 Возвращает true
```

<a id="sym-1504104"></a>

## FWinHttpConnectionHttp::ProcessResponseHeaders

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 760 · function

```
bool FWinHttpConnectionHttp::ProcessResponseHeaders()
```

AST · строки 760–872

```
762 Вызывает check(CurrentAction == EState::ProcessResponseHeaders)
765 Объявляет — DWORD InfoLevel = WINHTTP_QUERY_RAW_HEADERS;
766 Объявляет — LPCWSTR HeaderName = WINHTTP_HEADER_NAME_BY_INDEX;
767 Объявляет — LPVOID BufferDestination = WINHTTP_NO_OUTPUT_BUFFER;
768 Объявляет — DWORD OutHeaderByteSize = 0u;
769 Объявляет — LPDWORD OutHeaderIndex = WINHTTP_NO_HEADER_INDEX;
772 Если (WinHttpQueryHeaders(RequestHandle.Get(), InfoLevel, HeaderName, BufferDestination, &OutHeaderByteSize, OutHeaderIndex))
775   Возвращает false
780 Объявляет — const DWORD ErrorCode = GetLastError();
781 Если (ErrorCode != ERROR_INSUFFICIENT_BUFFER)
784   Вызывает FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure(ErrorCode)
785   Возвращает false
790 Если (LIKELY(OutHeaderByteSize > 0u))
793   Объявляет — TArray<wchar_t> AllHeadersBuffer;
794   Вызывает AllHeadersBuffer.SetNumUninitialized(OutHeaderByteSize / sizeof(wchar_t), EAllowShrinking::No)
795   Записывает в BufferDestination значение AllHeadersBuffer.GetData()
798   Если (!WinHttpQueryHeaders(RequestHandle.Get(), InfoLevel, HeaderName, BufferDestination, &OutHeaderByteSize, OutHeaderIndex))
801     Объявляет — const DWORD ErrorCode = GetLastError();
802     Вызывает FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure(ErrorCode)
803     Возвращает false
807   Объявляет — int32 ReadIndex = 0;
808   Цикл с условием — while (const int32 StringLength = FCStringWide::Strlen(AllHeadersBuffer.GetData() + ReadIndex))
810     Объявляет — FWideStringView CompleteHeader(AllHeadersBuffer.GetData() + ReadIndex, StringLength + 1);
811     Обновляет ReadIndex операцией += с StringLength + 1
814     Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Received Header Header=[%ls]", this, CompleteHeader.GetData())
816     Объявляет — int32 OutIndex = INDEX_NONE;
817     Если (CompleteHeader.FindChar(L':', OutIndex))
819       Объявляет — FWideStringView HeaderKey(CompleteHeader.Left(OutIndex));
820       Объявляет — FWideStringView HeaderValue(CompleteHeader.RightChop(OutIndex + 1));
824       Вызывает HeaderValue.RemoveSuffix(1)
826       Вызывает HeaderValue.TrimStartAndEndInline()
828       Вызывает HeadersReceived.Emplace(HeaderKey, HeaderValue)
829       Вызывает HeaderKeysToReportReceived.Emplace(HeaderKey)
831       Записывает в bHasPendingDelegate значение true
838 Объявляет — DWORD StatusCode = 0;
839 Записывает в InfoLevel значение WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER
840 Записывает в BufferDestination значение &StatusCode
841 Записывает в OutHeaderByteSize значение sizeof(StatusCode)
842 Если (!WinHttpQueryHeaders(RequestHandle.Get(), InfoLevel, HeaderName, BufferDestination, &OutHeaderByteSize, OutHeaderIndex))
845   Объявляет — const DWORD ErrorCode = GetLastError();
846   Вызывает FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure(ErrorCode)
847   Возвращает false
849 Записывает в ResponseCode значение static_cast<EHttpResponseCodes::Type>(StatusCode)
854 Объявляет — DWORD ContentLength = 0;
855 Записывает в InfoLevel значение WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER
856 Записывает в BufferDestination значение &ContentLength
857 Записывает в OutHeaderByteSize значение sizeof(ContentLength)
858 Если (WinHttpQueryHeaders(RequestHandle.Get(), InfoLevel, HeaderName, BufferDestination, &OutHeaderByteSize, OutHeaderIndex))
861   Если (ContentLength > 0)
863     Записывает в ResponseContentLength значение ContentLength
866 Вызывает CurrentChunk.Reserve(ResponseContentLength > 0 ? ResponseContentLength : UE_WINHTTP_READ_BUFFER_BYTES)
870 Записывает в CurrentAction значение EState::RequestNextResponseBodyChunkSize
871 Возвращает true
```

<a id="sym-1504105"></a>

## FWinHttpConnectionHttp::RequestNextResponseBodyChunkSize

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 874 · function

```
bool FWinHttpConnectionHttp::RequestNextResponseBodyChunkSize()
```

AST · строки 874–889

```
876 Вызывает check(CurrentAction == EState::RequestNextResponseBodyChunkSize)
878 Записывает в CurrentAction значение EState::WaitForNextResponseBodyChunkSize
879 Если (!WinHttpQueryDataAvailable(RequestHandle.Get(), NULL))
881   Объявляет — const DWORD ErrorCode = GetLastError();
882   Вызывает FWinHttpErrorHelper::LogWinHttpQueryDataAvailableFailure(ErrorCode)
884   Записывает в CurrentAction значение EState::RequestNextResponseBodyChunkSize
885   Возвращает false
888 Возвращает true
```

<a id="sym-1504106"></a>

## FWinHttpConnectionHttp::RequestNextResponseBodyChunkData

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 891 · function

```
bool FWinHttpConnectionHttp::RequestNextResponseBodyChunkData()
```

AST · строки 891–922

```
893 Вызывает check(CurrentAction == EState::RequestNextResponseBodyChunkData)
894 Вызывает check(ResponseBytesAvailable.IsSet())
896 Объявляет — const uint64 NumBytesAvailable = ResponseBytesAvailable.GetValue();
897 Вызывает ResponseBytesAvailable.Reset()
899 Если (NumBytesAvailable == 0)
902   Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Request Completed Successfully", this)
903   Вызывает FinishRequest(EHttpRequestStatus::Succeeded)
904   Возвращает true
907 Объявляет — uint64 ResponseBytesWritten = CurrentChunk.Num();
908 Вызывает CurrentChunk.AddUninitialized(NumBytesAvailable)
910 Записывает в CurrentAction значение EState::WaitForNextResponseBodyChunkData
911 Если (!WinHttpReadData(RequestHandle.Get(), CurrentChunk.GetData() + ResponseBytesWritten, NumBytesAvailable, NULL))
913   Объявляет — const DWORD ErrorCode = GetLastError();
914   Вызывает FWinHttpErrorHelper::LogWinHttpReadDataFailure(ErrorCode)
916   Записывает в CurrentAction значение EState::RequestNextResponseBodyChunkData
917   Возвращает false
920 Возвращает true
```

<a id="sym-1504107"></a>

## FWinHttpConnectionHttp::FinishRequest

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 924 · function

```
bool FWinHttpConnectionHttp::FinishRequest(const EHttpRequestStatus::Type NewFinalState)
```

AST · строки 924–960

```
927 Если (!EHttpRequestStatus::IsFinished(NewFinalState))
929   Возвращает false
932 Если (FinalState.IsSet())
934   Возвращает false
938 Записывает в FinalState значение NewFinalState
941 Записывает в CurrentAction значение EState::Finished
944 Если (FinalState == EHttpRequestStatus::Succeeded)
946   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Request Complete. State=[%ls]", this, EHttpRequestStatus::ToString(FinalState.GetValue()))
948 Иначе
950   Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Request Complete. State=[%ls]", this, EHttpRequestStatus::ToString(FinalState.GetValue()))
954 Записывает в bHasPendingDelegate значение true
957 Вызывает RequestHandle.Reset()
958 Вызывает ConnectionHandle.Reset()
959 Возвращает true
```

<a id="sym-1504108"></a>

## FWinHttpConnectionHttp::HandleConnectedToServer

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 962 · function

```
void FWinHttpConnectionHttp::HandleConnectedToServer(const wchar_t * ServerIP)
```

AST · строки 962–965

```
964 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[CONNECTED_TO_SERVER] ServerIP=[%ls]", this, WCHAR_TO_TCHAR(ServerIP))
```

<a id="sym-1504109"></a>

## FWinHttpConnectionHttp::HandleSendingRequest

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 967 · function

```
void FWinHttpConnectionHttp::HandleSendingRequest()
```

AST · строки 967–981

```
969 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[SENDING_REQUEST]", this)
971 Объявляет — FScopeLock ScopeLock(&SyncObject);
973 Если (FWinHttpHttpManager* ActiveManager = FWinHttpHttpManager::GetManager())
975   Если (!ActiveManager->ValidateRequestCertificates(*this))
977     Вызывает FinishRequest(EHttpRequestStatus::Failed)
978     Завершает вызов без значения
```

<a id="sym-1504110"></a>

## FWinHttpConnectionHttp::HandleWriteComplete

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 983 · function

```
void FWinHttpConnectionHttp::HandleWriteComplete(const uint64 NumBytesSent)
```

AST · строки 983–1009

```
985 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[WRITE_COMPLETE] NumBytesSent=[%llu]", this, NumBytesSent)
987 Объявляет — FScopeLock ScopeLock(&SyncObject);
990 Если (CurrentAction != EState::WaitForSendComplete)
992   Завершает вызов без значения
996 Вызывает IncrementSentByteCounts(NumBytesSent)
999 Если (HasRequestBodyToSend())
1002   Записывает в CurrentAction значение EState::SendAdditionalRequestBody
1004 Иначе
1007   Записывает в CurrentAction значение EState::RequestResponse
```

<a id="sym-1504111"></a>

## FWinHttpConnectionHttp::HandleSendRequestComplete

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1011 · function

```
void FWinHttpConnectionHttp::HandleSendRequestComplete()
```

AST · строки 1011–1040

```
1013 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[SEND_REQUEST_COMPLETE]", this)
1015 Объявляет — FScopeLock ScopeLock(&SyncObject);
1018 Если (CurrentAction != EState::WaitForSendComplete)
1020   Завершает вызов без значения
1024 Записывает в bConnectedToServer значение true
1027 Вызывает IncrementSentByteCounts(PayloadBuffer.Num())
1030 Если (HasRequestBodyToSend())
1033   Записывает в CurrentAction значение EState::SendAdditionalRequestBody
1035 Иначе
1038   Записывает в CurrentAction значение EState::RequestResponse
```

<a id="sym-1504112"></a>

## FWinHttpConnectionHttp::HandleHeadersAvailable

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1042 · function

```
void FWinHttpConnectionHttp::HandleHeadersAvailable()
```

AST · строки 1042–1061

```
1044 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[HEADERS_AVAILABLE]", this)
1046 Объявляет — FScopeLock ScopeLock(&SyncObject);
1048 Если (!RequestHandle.IsValid())
1051   Завершает вызов без значения
1054 Если (ensure(CurrentAction == EState::WaitForResponseHeaders))
1056   Записывает в CurrentAction значение EState::ProcessResponseHeaders
1060 Вызывает ReleasePayloadData()
```

<a id="sym-1504113"></a>

## FWinHttpConnectionHttp::HandleDataAvailable

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1063 · function

```
void FWinHttpConnectionHttp::HandleDataAvailable(const uint64 NumBytesAvailable)
```

AST · строки 1063–1076

```
1065 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[DATA_AVAILABLE] NumBytesAvailable=[%llu]", this, NumBytesAvailable)
1067 Объявляет — FScopeLock ScopeLock(&SyncObject);
1069 Если (CurrentAction != EState::WaitForNextResponseBodyChunkSize)
1071   Завершает вызов без значения
1074 Записывает в ResponseBytesAvailable значение NumBytesAvailable
1075 Записывает в CurrentAction значение EState::RequestNextResponseBodyChunkData
```

<a id="sym-1504114"></a>

## FWinHttpConnectionHttp::HandleReadComplete

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1078 · function

```
void FWinHttpConnectionHttp::HandleReadComplete(const uint64 NumBytesRead)
```

AST · строки 1078–1092

```
1080 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[READ_COMPLETE] NumBytesRead=[%llu]", this, NumBytesRead)
1082 Объявляет — FScopeLock ScopeLock(&SyncObject);
1084 Если (CurrentAction != EState::WaitForNextResponseBodyChunkData)
1086   Завершает вызов без значения
1089 Вызывает IncrementReceivedByteCounts(NumBytesRead)
1091 Записывает в CurrentAction значение EState::RequestNextResponseBodyChunkSize
```

<a id="sym-1504115"></a>

## __anon0a7f6c3d0111::IsErrorCodeAConnectionError

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1096 · function

```
bool __anon0a7f6c3d0111::IsErrorCodeAConnectionError(const uint32 ErrorCode)
```

AST · строки 1096–1107

```
1098 Выбор ветви — switch (ErrorCode)
1100   Ветка ERROR_WINHTTP_NAME_NOT_RESOLVED
1101   Ветка ERROR_WINHTTP_CANNOT_CONNECT
1102   Ветка ERROR_WINHTTP_TIMEOUT
1103     Возвращает true
1106 Возвращает false
```

<a id="sym-1504116"></a>

## FWinHttpConnectionHttp::HandleRequestError

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1110 · function

```
void FWinHttpConnectionHttp::HandleRequestError(const uint32 ErrorApiId,const uint32 ErrorCode)
```

AST · строки 1110–1158

```
1112 Вызывает UE_LOGF(LogWinHttp, Warning, "WinHttp Http[%p]: Callback Status=[REQUEST_ERROR] ErrorCode=[0x%0.8X]", this, ErrorCode)
1114 Объявляет — FScopeLock ScopeLock(&SyncObject);
1116 Если (!RequestHandle.IsValid())
1119   Завершает вызов без значения
1122 Выбор ветви — switch (ErrorApiId)
1124   Ветка API_RECEIVE_RESPONSE
1125     Вызывает FWinHttpErrorHelper::LogWinHttpReceiveResponseFailure(ErrorCode)
1126     Выходит из ближайшего цикла или switch — break;
1127   Ветка API_QUERY_DATA_AVAILABLE
1128     Вызывает FWinHttpErrorHelper::LogWinHttpQueryDataAvailableFailure(ErrorCode)
1129     Выходит из ближайшего цикла или switch — break;
1130   Ветка API_READ_DATA
1131     Вызывает FWinHttpErrorHelper::LogWinHttpReadDataFailure(ErrorCode)
1132     Выходит из ближайшего цикла или switch — break;
1133   Ветка API_WRITE_DATA
1134     Вызывает FWinHttpErrorHelper::LogWinHttpWriteDataFailure(ErrorCode)
1135     Выходит из ближайшего цикла или switch — break;
1136   Ветка API_SEND_REQUEST
1137     Вызывает FWinHttpErrorHelper::LogWinHttpSendRequestFailure(ErrorCode)
1138     Выходит из ближайшего цикла или switch — break;
1139   Ветка API_GET_PROXY_FOR_URL
1141     Вызывает UE_LOGF(LogWinHttp, Error, "GetProxyForUrl failed with error code 0x%0.8X", ErrorCode)
1142     Выходит из ближайшего цикла или switch — break;
1143   Ветка default
1144     Вызывает UE_LOGF(LogWinHttp, Error, "Unknown API (%u) failed with error code 0x%0.8X", ErrorApiId, ErrorCode)
1145     Выходит из ближайшего цикла или switch — break;
1148 Если (!FinalState.IsSet())
1150   Вызывает FinishRequest(EHttpRequestStatus::Failed)
1154 Если (ErrorCode == ERROR_WINHTTP_OPERATION_CANCELLED)
1156   Вызывает ReleasePayloadData()
```

<a id="sym-1504117"></a>

## FWinHttpConnectionHttp::HandleHandleClosing

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1160 · function

```
void FWinHttpConnectionHttp::HandleHandleClosing()
```

AST · строки 1160–1168

```
1162 Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[HANDLE_CLOSING]", this)
1165 Вызывает ReleasePayloadData()
1167 Вызывает KeepAlive.Reset()
```

<a id="sym-1504118"></a>

## FWinHttpConnectionHttp::HandleHttpStatusCallback

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1170 · function

```
void FWinHttpConnectionHttp::HandleHttpStatusCallback(HINTERNET ResourceHandle,EWinHttpCallbackStatus Status,void * StatusInformation,uint32 StatusInformationLength)
```

AST · строки 1170–1289

```
1173 Объявляет — TSharedPtr<FWinHttpConnectionHttp, ESPMode::ThreadSafe> LocalKeepAlive = KeepAlive;
1175 Выбор ветви — switch (Status)
1177   Ветка EWinHttpCallbackStatus::ConnectedToServer
1179     Вызывает check(StatusInformationLength > 0)
1180     Вызывает check(StatusInformation != nullptr)
1182     Объявляет — const wchar_t* const ServerIPString = static_cast<const wchar_t*>(StatusInformation);
1183     Вызывает HandleConnectedToServer(ServerIPString)
1184     Завершает вызов без значения
1186   Ветка EWinHttpCallbackStatus::SendingRequest
1188     Вызывает HandleSendingRequest()
1189     Завершает вызов без значения
1191   Ветка EWinHttpCallbackStatus::SendRequestComplete
1193     Вызывает HandleSendRequestComplete()
1194     Завершает вызов без значения
1196   Ветка EWinHttpCallbackStatus::WriteComplete
1198     Вызывает check(StatusInformationLength == sizeof(DWORD))
1199     Вызывает check(StatusInformation != nullptr)
1200     Объявляет — const DWORD NumBytesSent = *static_cast<DWORD*>(StatusInformation);
1201     Вызывает HandleWriteComplete(NumBytesSent)
1202     Завершает вызов без значения
1204   Ветка EWinHttpCallbackStatus::HeadersAvailable
1206     Вызывает HandleHeadersAvailable()
1207     Завершает вызов без значения
1209   Ветка EWinHttpCallbackStatus::DataAvailable
1211     Вызывает check(StatusInformationLength == sizeof(DWORD))
1212     Вызывает check(StatusInformation != nullptr)
1213     Объявляет — const DWORD NumBytesAvailable = *static_cast<DWORD*>(StatusInformation);
1214     Вызывает HandleDataAvailable(NumBytesAvailable)
1215     Завершает вызов без значения
1217   Ветка EWinHttpCallbackStatus::ReadComplete
1219     Объявляет — const DWORD NumBytesRead = StatusInformationLength;
1220     Вызывает HandleReadComplete(NumBytesRead)
1221     Завершает вызов без значения
1223   Ветка EWinHttpCallbackStatus::RequestError
1225     Вызывает check(StatusInformation != nullptr)
1226     Объявляет — const WINHTTP_ASYNC_RESULT* const AsyncResult = static_cast<WINHTTP_ASYNC_RESULT*>(StatusInformation);
1228     Объявляет — const DWORD ErrorApiId = AsyncResult->dwResult;
1229     Объявляет — const DWORD ErrorCode = AsyncResult->dwError;
1231     Вызывает HandleRequestError(ErrorApiId, ErrorCode)
1232     Завершает вызов без значения
1234   Ветка EWinHttpCallbackStatus::HandleClosing
1236     Вызывает HandleHandleClosing()
1238     Завершает вызов без значения
1243   Ветка EWinHttpCallbackStatus::ResolvingName
1245     Вызывает check(StatusInformationLength > 0)
1246     Вызывает check(StatusInformation != nullptr)
1248     Объявляет — const wchar_t* const ServerName = static_cast<const wchar_t*>(StatusInformation);
1249     Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[%ls] ServerName=[%ls]", this, LexToString(Status), WCHAR_TO_TCHAR(ServerName))
1250     Завершает вызов без значения
1252   Ветка EWinHttpCallbackStatus::NameResolved
1254     Вызывает check(StatusInformationLength > 0)
1255     Вызывает check(StatusInformation != nullptr)
1257     Объявляет — const wchar_t* const ServerIPString = static_cast<const wchar_t*>(StatusInformation);
1258     Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[%ls] ServerIP=[%ls]", this, LexToString(Status), WCHAR_TO_TCHAR(ServerIPString))
1259     Завершает вызов без значения
1261   Ветка EWinHttpCallbackStatus::RequestSent
1263     Вызывает check(StatusInformationLength == sizeof(DWORD))
1264     Вызывает check(StatusInformation != nullptr)
1265     Объявляет — const DWORD NumBytesSent = *static_cast<DWORD*>(StatusInformation);
1266     Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp Http[%p]: Callback Status=[REQUEST_SENT] NumBytesSent=[%u]", this, NumBytesSent)
1267     Завершает вызов без значения
1269   Ветка EWinHttpCallbackStatus::ConnectingToServer
1270   Ветка EWinHttpCallbackStatus::ReceivingResponse
1271   Ветка EWinHttpCallbackStatus::ResponseReceived
1272   Ветка EWinHttpCallbackStatus::ClosingConnection
1273   Ветка EWinHttpCallbackStatus::ConnectionClosed
1274   Ветка EWinHttpCallbackStatus::HandleCreated
1275   Ветка EWinHttpCallbackStatus::DetectingProxy
1276   Ветка EWinHttpCallbackStatus::Redirect
1277   Ветка EWinHttpCallbackStatus::IntermediateResponse
1278   Ветка EWinHttpCallbackStatus::SecureFailure
1279   Ветка EWinHttpCallbackStatus::GetProxyForUrlComplete
1280   Ветка EWinHttpCallbackStatus::CloseComplete
1281   Ветка EWinHttpCallbackStatus::ShutdownComplete
1282   Ветка EWinHttpCallbackStatus::SettingsWriteComplete
1283   Ветка EWinHttpCallbackStatus::SettingsReadComplete
1284     Вызывает UE_LOGF(LogWinHttp, VeryVerbose, "WinHttp Http[%p]: Callback Status=[%ls]", this, LexToString(Status))
1285     Завершает вызов без значения
1288 Вызывает checkNoEntry()
```

<a id="sym-1504119"></a>

## FWinHttpConnectionHttp::ReleasePayloadData

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpConnectionHttp.cpp, строка 1291 · function

```
void FWinHttpConnectionHttp::ReleasePayloadData()
```

AST · строки 1291–1296

```
1294 Вызывает PayloadBuffer.Empty()
1295 Вызывает Payload.Reset()
```

<a id="sym-1504120"></a>

## FWinHttpErrorHelper::LogWinHttpOpenFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 11 · function

```
void FWinHttpErrorHelper::LogWinHttpOpenFailure(const uint32 ErrorCode)
```

AST · строки 11–25

```
13 Выбор ветви — switch (ErrorCode)
15   Ветка ERROR_WINHTTP_INTERNAL_ERROR
16     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpen failed to open session due to an internal error")
17     Выходит из ближайшего цикла или switch — break;
18   Ветка ERROR_NOT_ENOUGH_MEMORY
19     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpen failed to open session due to an insufficient memory error")
20     Выходит из ближайшего цикла или switch — break;
21   Ветка default
22     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpen failed to open session due to an unknown error (%0.8X)", ErrorCode)
23     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504121"></a>

## FWinHttpErrorHelper::LogWinHttpCloseHandleFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 27 · function

```
void FWinHttpErrorHelper::LogWinHttpCloseHandleFailure(const uint32 ErrorCode)
```

AST · строки 27–44

```
29 Выбор ветви — switch (ErrorCode)
31   Ветка ERROR_WINHTTP_SHUTDOWN
32     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpCloseHandle failed due to function support having already been shutdown")
33     Выходит из ближайшего цикла или switch — break;
34   Ветка ERROR_WINHTTP_INTERNAL_ERROR
35     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpCloseHandle failed due to an internal error")
36     Выходит из ближайшего цикла или switch — break;
37   Ветка ERROR_NOT_ENOUGH_MEMORY
38     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpCloseHandle failed due an insufficient memory error")
39     Выходит из ближайшего цикла или switch — break;
40   Ветка default
41     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpCloseHandle failed due to an unknown error (%0.8X)", ErrorCode)
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504122"></a>

## FWinHttpErrorHelper::LogWinHttpSetTimeoutsFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 46 · function

```
void FWinHttpErrorHelper::LogWinHttpSetTimeoutsFailure(const uint32 ErrorCode)
```

AST · строки 46–69

```
48 Выбор ветви — switch (ErrorCode)
50   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
51     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetTimeouts failed due to an incorrect handle state")
52     Выходит из ближайшего цикла или switch — break;
53   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
54     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetTimeouts failed due to an incorrect handle type")
55     Выходит из ближайшего цикла или switch — break;
56   Ветка ERROR_WINHTTP_INTERNAL_ERROR
57     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetTimeouts failed due to an internal error")
58     Выходит из ближайшего цикла или switch — break;
59   Ветка ERROR_NOT_ENOUGH_MEMORY
60     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetTimeouts failed due an insufficient memory error")
61     Выходит из ближайшего цикла или switch — break;
62   Ветка ERROR_INVALID_PARAMETER
63     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetTimeouts failed due an invalid parameter")
64     Выходит из ближайшего цикла или switch — break;
65   Ветка default
66     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetTimeouts failed due to an unknown error (%0.8X)", ErrorCode)
67     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504123"></a>

## FWinHttpErrorHelper::LogWinHttpConnectFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 71 · function

```
void FWinHttpErrorHelper::LogWinHttpConnectFailure(const uint32 ErrorCode)
```

AST · строки 71–100

```
73 Выбор ветви — switch (ErrorCode)
75   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
76     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to an incorrect handle type")
77     Выходит из ближайшего цикла или switch — break;
78   Ветка ERROR_WINHTTP_INTERNAL_ERROR
79     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to an internal error")
80     Выходит из ближайшего цикла или switch — break;
81   Ветка ERROR_WINHTTP_INVALID_URL
82     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to an invalid URL")
83     Выходит из ближайшего цикла или switch — break;
84   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
85     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to the operation being cancelled")
86     Выходит из ближайшего цикла или switch — break;
87   Ветка ERROR_WINHTTP_UNRECOGNIZED_SCHEME
88     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to an unrecognized uri scheme")
89     Выходит из ближайшего цикла или switch — break;
90   Ветка ERROR_WINHTTP_SHUTDOWN
91     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to the required functions having been unloaded")
92     Выходит из ближайшего цикла или switch — break;
93   Ветка ERROR_NOT_ENOUGH_MEMORY
94     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to an insufficient memory error")
95     Выходит из ближайшего цикла или switch — break;
96   Ветка default
97     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpConnect failed due to an unknown error (%0.8X)", ErrorCode)
98     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504124"></a>

## FWinHttpErrorHelper::LogWinHttpOpenRequestFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 102 · function

```
void FWinHttpErrorHelper::LogWinHttpOpenRequestFailure(const uint32 ErrorCode)
```

AST · строки 102–128

```
104 Выбор ветви — switch (ErrorCode)
106   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
107     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to an incorrect handle type")
108     Выходит из ближайшего цикла или switch — break;
109   Ветка ERROR_WINHTTP_INTERNAL_ERROR
110     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to an internal error")
111     Выходит из ближайшего цикла или switch — break;
112   Ветка ERROR_WINHTTP_INVALID_URL
113     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to an invalid URL")
114     Выходит из ближайшего цикла или switch — break;
115   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
116     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to the operation being cancelled")
117     Выходит из ближайшего цикла или switch — break;
118   Ветка ERROR_WINHTTP_UNRECOGNIZED_SCHEME
119     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to an unrecognized uri scheme")
120     Выходит из ближайшего цикла или switch — break;
121   Ветка ERROR_NOT_ENOUGH_MEMORY
122     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to an insufficient memory error")
123     Выходит из ближайшего цикла или switch — break;
124   Ветка default
125     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpOpenRequest failed due to an unknown error (%0.8X)", ErrorCode)
126     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504125"></a>

## FWinHttpErrorHelper::LogWinHttpSetOptionFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 130 · function

```
void FWinHttpErrorHelper::LogWinHttpSetOptionFailure(const uint32 ErrorCode)
```

AST · строки 130–159

```
132 Выбор ветви — switch (ErrorCode)
134   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
135     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an incorrect handle state")
136     Выходит из ближайшего цикла или switch — break;
137   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
138     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an incorrect handle type")
139     Выходит из ближайшего цикла или switch — break;
140   Ветка ERROR_WINHTTP_INTERNAL_ERROR
141     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an internal error")
142     Выходит из ближайшего цикла или switch — break;
143   Ветка ERROR_WINHTTP_INVALID_OPTION
144     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an invalid option")
145     Выходит из ближайшего цикла или switch — break;
146   Ветка ERROR_INVALID_PARAMETER
147     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an invalid parameter")
148     Выходит из ближайшего цикла или switch — break;
149   Ветка ERROR_WINHTTP_OPTION_NOT_SETTABLE
150     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to being called on an unsettable option")
151     Выходит из ближайшего цикла или switch — break;
152   Ветка ERROR_NOT_ENOUGH_MEMORY
153     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an insufficient memory error")
154     Выходит из ближайшего цикла или switch — break;
155   Ветка default
156     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetOption failed due to an unknown error (%0.8X)", ErrorCode)
157     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504126"></a>

## FWinHttpErrorHelper::LogWinHttpAddRequestHeadersFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 161 · function

```
void FWinHttpErrorHelper::LogWinHttpAddRequestHeadersFailure(const uint32 ErrorCode)
```

AST · строки 161–181

```
163 Выбор ветви — switch (ErrorCode)
165   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
166     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpAddRequestHeaders failed due to an incorrect handle state")
167     Выходит из ближайшего цикла или switch — break;
168   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
169     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpAddRequestHeaders failed due to an incorrect handle type")
170     Выходит из ближайшего цикла или switch — break;
171   Ветка ERROR_WINHTTP_INTERNAL_ERROR
172     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpAddRequestHeaders failed due to an internal error")
173     Выходит из ближайшего цикла или switch — break;
174   Ветка ERROR_NOT_ENOUGH_MEMORY
175     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpAddRequestHeaders failed due to an insufficient memory error")
176     Выходит из ближайшего цикла или switch — break;
177   Ветка default
178     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpAddRequestHeaders failed due to an unknown error (%0.8X)", ErrorCode)
179     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504127"></a>

## FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 183 · function

```
void FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure(const uint32 ErrorCode)
```

AST · строки 183–200

```
185 Выбор ветви — switch (ErrorCode)
187   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
188     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetStatusCallback failed due to an incorrect handle type")
189     Выходит из ближайшего цикла или switch — break;
190   Ветка ERROR_WINHTTP_INTERNAL_ERROR
191     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetStatusCallback failed due to an internal error")
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ERROR_NOT_ENOUGH_MEMORY
194     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetStatusCallback failed due to an insufficient memory error")
195     Выходит из ближайшего цикла или switch — break;
196   Ветка default
197     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSetStatusCallback failed due to an unknown error (%0.8X)", ErrorCode)
198     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504128"></a>

## FWinHttpErrorHelper::LogWinHttpSendRequestFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 202 · function

```
void FWinHttpErrorHelper::LogWinHttpSendRequestFailure(const uint32 ErrorCode)
```

AST · строки 202–264

```
204 Выбор ветви — switch (ErrorCode)
206   Ветка ERROR_WINHTTP_CANNOT_CONNECT
207     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to the connection to the server failing")
208     Выходит из ближайшего цикла или switch — break;
209   Ветка ERROR_WINHTTP_CLIENT_AUTH_CERT_NEEDED
210     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to a client auth certificate being needed")
211     Выходит из ближайшего цикла или switch — break;
212   Ветка ERROR_WINHTTP_CONNECTION_ERROR
213     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an error establishing a secure connection to the server")
214     Выходит из ближайшего цикла или switch — break;
215   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
216     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an incorrect handle state")
217     Выходит из ближайшего цикла или switch — break;
218   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
219     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an incorrect handle type")
220     Выходит из ближайшего цикла или switch — break;
221   Ветка ERROR_WINHTTP_INTERNAL_ERROR
222     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an internal error")
223     Выходит из ближайшего цикла или switch — break;
224   Ветка ERROR_WINHTTP_INVALID_URL
225     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an invalid Url")
226     Выходит из ближайшего цикла или switch — break;
227   Ветка ERROR_WINHTTP_LOGIN_FAILURE
228     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to a login failure")
229     Выходит из ближайшего цикла или switch — break;
230   Ветка ERROR_WINHTTP_NAME_NOT_RESOLVED
231     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to a DNS name resolution failure")
232     Выходит из ближайшего цикла или switch — break;
233   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
234     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to the operation being cancelled")
235     Выходит из ближайшего цикла или switch — break;
236   Ветка ERROR_WINHTTP_RESPONSE_DRAIN_OVERFLOW
237     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to a response overflowing an internal buffer")
238     Выходит из ближайшего цикла или switch — break;
239   Ветка ERROR_WINHTTP_SECURE_FAILURE
240     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to a security failure")
241     Выходит из ближайшего цикла или switch — break;
242   Ветка ERROR_WINHTTP_SHUTDOWN
243     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to WinHttp being shutdown")
244     Выходит из ближайшего цикла или switch — break;
245   Ветка ERROR_WINHTTP_TIMEOUT
246     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to a timeout")
247     Выходит из ближайшего цикла или switch — break;
248   Ветка ERROR_WINHTTP_UNRECOGNIZED_SCHEME
249     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an unrecognized scheme")
250     Выходит из ближайшего цикла или switch — break;
251   Ветка ERROR_NOT_ENOUGH_MEMORY
252     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an insufficient memory error")
253     Выходит из ближайшего цикла или switch — break;
254   Ветка ERROR_INVALID_PARAMETER
255     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an invalid parameter")
256     Выходит из ближайшего цикла или switch — break;
257   Ветка ERROR_WINHTTP_RESEND_REQUEST
258     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed but the request should be sent again")
259     Выходит из ближайшего цикла или switch — break;
260   Ветка default
261     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpSendRequest failed due to an unknown error (%0.8X)", ErrorCode)
262     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504129"></a>

## FWinHttpErrorHelper::LogWinHttpReceiveResponseFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 266 · function

```
void FWinHttpErrorHelper::LogWinHttpReceiveResponseFailure(const uint32 ErrorCode)
```

AST · строки 266–337

```
268 Выбор ветви — switch (ErrorCode)
270   Ветка ERROR_WINHTTP_CANNOT_CONNECT
271     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to the connection to the server failing")
272     Выходит из ближайшего цикла или switch — break;
273   Ветка ERROR_WINHTTP_CHUNKED_ENCODING_HEADER_SIZE_OVERFLOW
274     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an overflow parsing chunked encoding")
275     Выходит из ближайшего цикла или switch — break;
276   Ветка ERROR_WINHTTP_CLIENT_AUTH_CERT_NEEDED
277     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to client auth certificate being needed")
278     Выходит из ближайшего цикла или switch — break;
279   Ветка ERROR_WINHTTP_CONNECTION_ERROR
280     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an error establishing a secure connection to the server")
281     Выходит из ближайшего цикла или switch — break;
282   Ветка ERROR_WINHTTP_HEADER_COUNT_EXCEEDED
283     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a very large amount of headers in the response")
284     Выходит из ближайшего цикла или switch — break;
285   Ветка ERROR_WINHTTP_HEADER_SIZE_OVERFLOW
286     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to the response headers being too large")
287     Выходит из ближайшего цикла или switch — break;
288   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
289     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an incorrect handle state")
290     Выходит из ближайшего цикла или switch — break;
291   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
292     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an incorrect handle type")
293     Выходит из ближайшего цикла или switch — break;
294   Ветка ERROR_WINHTTP_INTERNAL_ERROR
295     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an internal error")
296     Выходит из ближайшего цикла или switch — break;
297   Ветка ERROR_WINHTTP_INVALID_SERVER_RESPONSE
298     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an invalid server response")
299     Выходит из ближайшего цикла или switch — break;
300   Ветка ERROR_WINHTTP_INVALID_URL
301     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an invalid URL")
302     Выходит из ближайшего цикла или switch — break;
303   Ветка ERROR_WINHTTP_LOGIN_FAILURE
304     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a login failure")
305     Выходит из ближайшего цикла или switch — break;
306   Ветка ERROR_WINHTTP_NAME_NOT_RESOLVED
307     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a DNS name resolution failure")
308     Выходит из ближайшего цикла или switch — break;
309   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
310     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to the operation being cancelled")
311     Выходит из ближайшего цикла или switch — break;
312   Ветка ERROR_WINHTTP_REDIRECT_FAILED
313     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a redirect failure")
314     Выходит из ближайшего цикла или switch — break;
315   Ветка ERROR_WINHTTP_RESEND_REQUEST
316     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed but the request should be sent again")
317     Выходит из ближайшего цикла или switch — break;
318   Ветка ERROR_WINHTTP_RESPONSE_DRAIN_OVERFLOW
319     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a response overflowing an internal buffer")
320     Выходит из ближайшего цикла или switch — break;
321   Ветка ERROR_WINHTTP_SECURE_FAILURE
322     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a security failure")
323     Выходит из ближайшего цикла или switch — break;
324   Ветка ERROR_WINHTTP_TIMEOUT
325     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to a timeout")
326     Выходит из ближайшего цикла или switch — break;
327   Ветка ERROR_WINHTTP_UNRECOGNIZED_SCHEME
328     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an unrecognized scheme")
329     Выходит из ближайшего цикла или switch — break;
330   Ветка ERROR_NOT_ENOUGH_MEMORY
331     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an insufficient memory error")
332     Выходит из ближайшего цикла или switch — break;
333   Ветка default
334     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReceiveResponse failed due to an unknown error (%0.8X)", ErrorCode)
335     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504130"></a>

## FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 339 · function

```
void FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure(const uint32 ErrorCode)
```

AST · строки 339–365

```
341 Выбор ветви — switch (ErrorCode)
343   Ветка ERROR_WINHTTP_HEADER_NOT_FOUND
344     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to the requested header not being found")
345     Выходит из ближайшего цикла или switch — break;
346   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
347     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to an incorrect handle state")
348     Выходит из ближайшего цикла или switch — break;
349   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
350     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to an incorrect handle type")
351     Выходит из ближайшего цикла или switch — break;
352   Ветка ERROR_WINHTTP_INTERNAL_ERROR
353     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to an internal error")
354     Выходит из ближайшего цикла или switch — break;
355   Ветка ERROR_NOT_ENOUGH_MEMORY
356     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to an insufficient memory error")
357     Выходит из ближайшего цикла или switch — break;
358   Ветка ERROR_INSUFFICIENT_BUFFER
359     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to an insufficently sized buffer")
360     Выходит из ближайшего цикла или switch — break;
361   Ветка default
362     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryHeaders failed due to an unknown error (%0.8X)", ErrorCode)
363     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504131"></a>

## FWinHttpErrorHelper::LogWinHttpQueryDataAvailableFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 367 · function

```
void FWinHttpErrorHelper::LogWinHttpQueryDataAvailableFailure(const uint32 ErrorCode)
```

AST · строки 367–396

```
369 Выбор ветви — switch (ErrorCode)
371   Ветка ERROR_WINHTTP_CONNECTION_ERROR
372     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to a connection error")
373     Выходит из ближайшего цикла или switch — break;
374   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
375     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to an incorrect handle state")
376     Выходит из ближайшего цикла или switch — break;
377   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
378     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to an incorrect handle type")
379     Выходит из ближайшего цикла или switch — break;
380   Ветка ERROR_WINHTTP_INTERNAL_ERROR
381     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to an internal error")
382     Выходит из ближайшего цикла или switch — break;
383   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
384     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to an operation being cancelled")
385     Выходит из ближайшего цикла или switch — break;
386   Ветка ERROR_WINHTTP_TIMEOUT
387     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to a timeout ")
388     Выходит из ближайшего цикла или switch — break;
389   Ветка ERROR_NOT_ENOUGH_MEMORY
390     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to an insufficient memory error")
391     Выходит из ближайшего цикла или switch — break;
392   Ветка default
393     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpQueryDataAvailable failed due to an unknown error (%0.8X)", ErrorCode)
394     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504132"></a>

## FWinHttpErrorHelper::LogWinHttpReadDataFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 398 · function

```
void FWinHttpErrorHelper::LogWinHttpReadDataFailure(const uint32 ErrorCode)
```

AST · строки 398–430

```
400 Выбор ветви — switch (ErrorCode)
402   Ветка ERROR_WINHTTP_CONNECTION_ERROR
403     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to a connection error")
404     Выходит из ближайшего цикла или switch — break;
405   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
406     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to an incorrect handle state")
407     Выходит из ближайшего цикла или switch — break;
408   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
409     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to an incorrect handle type")
410     Выходит из ближайшего цикла или switch — break;
411   Ветка ERROR_WINHTTP_INTERNAL_ERROR
412     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to an internal error")
413     Выходит из ближайшего цикла или switch — break;
414   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
415     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to an operation being cancelled")
416     Выходит из ближайшего цикла или switch — break;
417   Ветка ERROR_WINHTTP_RESPONSE_DRAIN_OVERFLOW
418     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to a response overflowing an internal buffer")
419     Выходит из ближайшего цикла или switch — break;
420   Ветка ERROR_WINHTTP_TIMEOUT
421     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to a timeout")
422     Выходит из ближайшего цикла или switch — break;
423   Ветка ERROR_NOT_ENOUGH_MEMORY
424     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to an insufficient memory error")
425     Выходит из ближайшего цикла или switch — break;
426   Ветка default
427     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpReadData failed due to an unknown error (%0.8X)", ErrorCode)
428     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504133"></a>

## FWinHttpErrorHelper::LogWinHttpWriteDataFailure

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpErrorHelper.cpp, строка 432 · function

```
void FWinHttpErrorHelper::LogWinHttpWriteDataFailure(const uint32 ErrorCode)
```

AST · строки 432–461

```
434 Выбор ветви — switch (ErrorCode)
436   Ветка ERROR_WINHTTP_CONNECTION_ERROR
437     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to a connection error")
438     Выходит из ближайшего цикла или switch — break;
439   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_STATE
440     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to an incorrect handle state")
441     Выходит из ближайшего цикла или switch — break;
442   Ветка ERROR_WINHTTP_INCORRECT_HANDLE_TYPE
443     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to an incorrect handle type")
444     Выходит из ближайшего цикла или switch — break;
445   Ветка ERROR_WINHTTP_INTERNAL_ERROR
446     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to an internal error")
447     Выходит из ближайшего цикла или switch — break;
448   Ветка ERROR_WINHTTP_OPERATION_CANCELLED
449     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to an operation being cancelled")
450     Выходит из ближайшего цикла или switch — break;
451   Ветка ERROR_WINHTTP_TIMEOUT
452     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to a timeout")
453     Выходит из ближайшего цикла или switch — break;
454   Ветка ERROR_NOT_ENOUGH_MEMORY
455     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to an insufficient memory error")
456     Выходит из ближайшего цикла или switch — break;
457   Ветка default
458     Вызывает UE_LOGF(LogWinHttp, Error, "WinHttpWriteData failed due to an unknown error (%0.8X)", ErrorCode)
459     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504134"></a>

## FWinHttpHandle::FWinHttpHandle

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 13 · function

```
FWinHttpHandle::FWinHttpHandle(HINTERNET NewHandle)
```

AST · строки 13–16

```
14 Инициализирует — : Handle(NewHandle)
15 Пустое тело функции.
```

<a id="sym-1504135"></a>

## FWinHttpHandle::~FWinHttpHandle

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 18 · function

```
FWinHttpHandle::~FWinHttpHandle()
```

AST · строки 18–29

```
20 Если (Handle != nullptr)
22   Если (!WinHttpCloseHandle(Handle))
24     Объявляет — const DWORD ErrorCode = GetLastError();
25     Вызывает FWinHttpErrorHelper::LogWinHttpCloseHandleFailure(ErrorCode)
27   Записывает в Handle значение nullptr
```

<a id="sym-1504136"></a>

## FWinHttpHandle::FWinHttpHandle

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 31 · function

```
FWinHttpHandle::FWinHttpHandle(FWinHttpHandle && Other)
```

AST · строки 31–35

```
32 Инициализирует — : Handle(Other.Handle)
34 Записывает в Other.Handle значение nullptr
```

<a id="sym-1504137"></a>

## FWinHttpHandle::operator =

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 37 · function

```
FWinHttpHandle & FWinHttpHandle::operator =(FWinHttpHandle && Other)
```

Границы Ctags · строки 37–47

```
39 Если (this != &Other)
41   Объявляет — HINTERNET TempHandle = Other.Handle;
42   Записывает в Other.Handle значение Handle
43   Записывает в Handle значение TempHandle
46 Возвращает *this
```

<a id="sym-1504138"></a>

## FWinHttpHandle::operator =

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 49 · function

```
FWinHttpHandle & FWinHttpHandle::operator =(HINTERNET NewHandle)
```

Границы Ctags · строки 49–57

```
51 Если (Handle != NewHandle)
53   Записывает в *this значение FWinHttpHandle(NewHandle)
56 Возвращает *this
```

<a id="sym-1504139"></a>

## FWinHttpHandle::Reset

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 59 · function

```
void FWinHttpHandle::Reset()
```

AST · строки 59–62

```
61 Записывает в *this значение FWinHttpHandle()
```

<a id="sym-1504140"></a>

## FWinHttpHandle::operator bool

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 64 · function

```
FWinHttpHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает IsValid()
```

<a id="sym-1504141"></a>

## FWinHttpHandle::IsValid

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 69 · function

```
bool FWinHttpHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда nullptr.

AST · строки 69–72

```
71 Возвращает Handle != nullptr
```

<a id="sym-1504142"></a>

## FWinHttpHandle::Get

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpHandle.cpp, строка 74 · function

```
HINTERNET FWinHttpHandle::Get() const
```

AST · строки 74–77

```
76 Возвращает Handle
```

<a id="sym-1504143"></a>

## FWinHttpSession::FWinHttpSession

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpSession.cpp, строка 22 · function

```
FWinHttpSession::FWinHttpSession(uint32 SecurityProtocolFlags,const bool bInForceSecureConnections)
```

AST · строки 22–102

```
23 Инициализирует — : bForceSecureConnections(bInForceSecureConnections)
25 Объявляет — const FString UserAgent = FGenericPlatformHttp::GetDefaultUserAgent();
26 Объявляет — const DWORD AccessType = WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY;
27 Объявляет — LPCWSTR ProxyAddress = WINHTTP_NO_PROXY_NAME;
28 Объявляет — LPCWSTR ProxyBypass = WINHTTP_NO_PROXY_BYPASS;
29 Объявляет — DWORD Flags = WINHTTP_FLAG_ASYNC;
32 Ветка препроцессора — #if defined(WINHTTP_FLAG_SECURE_DEFAULTS) && !PLATFORM_WINDOWS
33   Если (bForceSecureConnections)
35     Обновляет Flags операцией |= с WINHTTP_FLAG_SECURE_DEFAULTS
39 Записывает в SessionHandle значение WinHttpOpen(TCHAR_TO_WCHAR(*UserAgent), AccessType, ProxyAddress, ProxyBypass, Flags)
40 Если (!SessionHandle.IsValid())
42   Объявляет — const DWORD ErrorCode = GetLastError();
43   Вызывает FWinHttpErrorHelper::LogWinHttpOpenFailure(ErrorCode)
44   Завершает вызов без значения
47 Объявляет — DWORD dwSecurityProtocolFlags = SecurityProtocolFlags;
48 Если (!WinHttpSetOption(SessionHandle.Get(), WINHTTP_OPTION_SECURE_PROTOCOLS, &dwSecurityProtocolFlags, sizeof(dwSecurityProtocolFlags)))
51   Объявляет — const DWORD ErrorCode = GetLastError();
52   Вызывает FWinHttpErrorHelper::LogWinHttpSetOptionFailure(ErrorCode)
55   Вызывает SessionHandle.Reset()
56   Завершает вызов без значения
60 Ветка препроцессора — #if UE_HAS_HTTP2_SUPPORT
61   Объявляет — DWORD FlagEnableHTTP2 = WINHTTP_PROTOCOL_FLAG_HTTP2;
62   Если (WinHttpSetOption(SessionHandle.Get(), WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, &FlagEnableHTTP2, sizeof(FlagEnableHTTP2)))
64     Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp local machine has support for HTTP/2")
66   Иначе
68     Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp local machine does not support HTTP/2, HTTP/1.1 will be used")
70   Ветка препроцессора — #else // ^^^ UE_HAS_HTTP2_SUPPORT ^^^ // vvv !UE_HAS_HTTP2_SUPPORT vvv
71     Вызывает UE_LOGF(LogWinHttp, Verbose, "UE WinHttp compiled without HTTP/2 support")
75 Объявляет — DWORD FlagEnableCompression = WINHTTP_DECOMPRESSION_FLAG_ALL;
76 Если (WinHttpSetOption(SessionHandle.Get(), WINHTTP_OPTION_DECOMPRESSION, &FlagEnableCompression, sizeof(FlagEnableCompression)))
78   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp local machine has support for compression")
80 Иначе
82   Вызывает UE_LOGF(LogWinHttp, Verbose, "WinHttp local machine does not support for compression")
85 Объявляет — float HttpConnectionTimeout = 30.0f;
86 Объявляет — float HttpActivityTimeout = 30.0f;
87 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpConnectionTimeout"), HttpConnectionTimeout, GEngineIni)
88 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpActivityTimeout"), HttpActivityTimeout, GEngineIni)
89 Объявляет — const FTimespan ConnectionTimeout = FTimespan::FromSeconds(HttpConnectionTimeout > 0 ? HttpConnectionTimeout : 0);
90 Объявляет — const FTimespan ResolveTimeout = ConnectionTimeout;
91 Объявляет — const FTimespan ReceiveTimeout = FTimespan::FromSeconds(HttpActivityTimeout > 0 ? HttpActivityTimeout : 0);
92 Объявляет — const FTimespan SendTimeout = ReceiveTimeout;
94 Если (!WinHttpSetTimeouts(SessionHandle.Get(), ResolveTimeout.GetTotalMilliseconds(), ConnectionTimeout.GetTotalMilliseconds(), SendTimeout.GetTotalMilliseconds(), ReceiveTimeout.GetTotalMilliseconds()))
97   Объявляет — const DWORD ErrorCode = GetLastError();
98   Вызывает FWinHttpErrorHelper::LogWinHttpSetTimeoutsFailure(ErrorCode)
```

<a id="sym-1504144"></a>

## FWinHttpSession::IsValid

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpSession.cpp, строка 104 · function

```
bool FWinHttpSession::IsValid() const
```

Возвращает результат SessionHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает SessionHandle.IsValid()
```

<a id="sym-1504145"></a>

## FWinHttpSession::Get

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpSession.cpp, строка 109 · function

```
HINTERNET FWinHttpSession::Get() const
```

Возвращает результат SessionHandle.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает SessionHandle.Get()
```

<a id="sym-1504146"></a>

## FWinHttpSession::AreOnlySecureConnectionsAllowed

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpSession.cpp, строка 114 · function

```
bool FWinHttpSession::AreOnlySecureConnectionsAllowed() const
```

AST · строки 114–117

```
116 Возвращает bForceSecureConnections
```

<a id="sym-1504147"></a>

## LexToString

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpTypes.cpp, строка 7 · function

```
const TCHAR * LexToString(const EWinHttpCallbackStatus Status)
```

AST · строки 7–42

```
9 Выбор ветви — switch (Status)
11   Ветка EWinHttpCallbackStatus::ResolvingName
11     Возвращает TEXT("RESOLVING_NAME")
12   Ветка EWinHttpCallbackStatus::NameResolved
12     Возвращает TEXT("NAME_RESOLVED")
13   Ветка EWinHttpCallbackStatus::ConnectingToServer
13     Возвращает TEXT("CONNECTING_TO_SERVER")
14   Ветка EWinHttpCallbackStatus::ConnectedToServer
14     Возвращает TEXT("CONNECTED_TO_SERVER")
15   Ветка EWinHttpCallbackStatus::SendingRequest
15     Возвращает TEXT("SENDING_REQUEST")
16   Ветка EWinHttpCallbackStatus::RequestSent
16     Возвращает TEXT("REQUEST_SENT")
17   Ветка EWinHttpCallbackStatus::ReceivingResponse
17     Возвращает TEXT("RECEIVING_RESPONSE")
18   Ветка EWinHttpCallbackStatus::ResponseReceived
18     Возвращает TEXT("RESPONSE_RECEIVED")
19   Ветка EWinHttpCallbackStatus::ClosingConnection
19     Возвращает TEXT("CLOSING_CONNECTION")
20   Ветка EWinHttpCallbackStatus::ConnectionClosed
20     Возвращает TEXT("CONNECTION_CLOSED")
21   Ветка EWinHttpCallbackStatus::HandleCreated
21     Возвращает TEXT("HANDLE_CREATED")
22   Ветка EWinHttpCallbackStatus::HandleClosing
22     Возвращает TEXT("HANDLE_CLOSING")
23   Ветка EWinHttpCallbackStatus::DetectingProxy
23     Возвращает TEXT("DETECTING_PROXY")
24   Ветка EWinHttpCallbackStatus::Redirect
24     Возвращает TEXT("REDIRECT")
25   Ветка EWinHttpCallbackStatus::IntermediateResponse
25     Возвращает TEXT("INTERMEDIATE_RESPONSE")
26   Ветка EWinHttpCallbackStatus::SecureFailure
26     Возвращает TEXT("SECURE_FAILURE")
27   Ветка EWinHttpCallbackStatus::HeadersAvailable
27     Возвращает TEXT("HEADERS_AVAILABLE")
28   Ветка EWinHttpCallbackStatus::DataAvailable
28     Возвращает TEXT("DATA_AVAILABLE")
29   Ветка EWinHttpCallbackStatus::ReadComplete
29     Возвращает TEXT("READ_COMPLETE")
30   Ветка EWinHttpCallbackStatus::WriteComplete
30     Возвращает TEXT("WRITE_COMPLETE")
31   Ветка EWinHttpCallbackStatus::RequestError
31     Возвращает TEXT("REQUEST_ERROR")
32   Ветка EWinHttpCallbackStatus::SendRequestComplete
32     Возвращает TEXT("SENDREQUEST_COMPLETE")
33   Ветка EWinHttpCallbackStatus::GetProxyForUrlComplete
33     Возвращает TEXT("GETPROXYFORURL_COMPLETE")
34   Ветка EWinHttpCallbackStatus::CloseComplete
34     Возвращает TEXT("CLOSE_COMPLETE")
35   Ветка EWinHttpCallbackStatus::ShutdownComplete
35     Возвращает TEXT("SHUTDOWN_COMPLETE")
36   Ветка EWinHttpCallbackStatus::SettingsWriteComplete
36     Возвращает TEXT("SETTINGS_WRITE_COMPLETE")
37   Ветка EWinHttpCallbackStatus::SettingsReadComplete
37     Возвращает TEXT("SETTINGS_READ_COMPLETE")
40 Вызывает checkNoEntry()
41 Возвращает TEXT("")
```

<a id="sym-1504148"></a>

## IsValidStatus

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpTypes.cpp, строка 44 · function

```
bool IsValidStatus(const EWinHttpCallbackStatus Status)
```

AST · строки 44–79

```
46 Выбор ветви — switch (Status)
48   Ветка EWinHttpCallbackStatus::ResolvingName
49   Ветка EWinHttpCallbackStatus::NameResolved
50   Ветка EWinHttpCallbackStatus::ConnectingToServer
51   Ветка EWinHttpCallbackStatus::ConnectedToServer
52   Ветка EWinHttpCallbackStatus::SendingRequest
53   Ветка EWinHttpCallbackStatus::RequestSent
54   Ветка EWinHttpCallbackStatus::ReceivingResponse
55   Ветка EWinHttpCallbackStatus::ResponseReceived
56   Ветка EWinHttpCallbackStatus::ClosingConnection
57   Ветка EWinHttpCallbackStatus::ConnectionClosed
58   Ветка EWinHttpCallbackStatus::HandleCreated
59   Ветка EWinHttpCallbackStatus::HandleClosing
60   Ветка EWinHttpCallbackStatus::DetectingProxy
61   Ветка EWinHttpCallbackStatus::Redirect
62   Ветка EWinHttpCallbackStatus::IntermediateResponse
63   Ветка EWinHttpCallbackStatus::SecureFailure
64   Ветка EWinHttpCallbackStatus::HeadersAvailable
65   Ветка EWinHttpCallbackStatus::DataAvailable
66   Ветка EWinHttpCallbackStatus::ReadComplete
67   Ветка EWinHttpCallbackStatus::WriteComplete
68   Ветка EWinHttpCallbackStatus::RequestError
69   Ветка EWinHttpCallbackStatus::SendRequestComplete
70   Ветка EWinHttpCallbackStatus::GetProxyForUrlComplete
71   Ветка EWinHttpCallbackStatus::CloseComplete
72   Ветка EWinHttpCallbackStatus::ShutdownComplete
73   Ветка EWinHttpCallbackStatus::SettingsWriteComplete
74   Ветка EWinHttpCallbackStatus::SettingsReadComplete
75     Возвращает true
78 Возвращает false
```

<a id="sym-1504149"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTP/Private/WinHttp/Support/WinHttpTypes.cpp, строка 81 · prototype

```
DEFINE_LOG_CATEGORY(LogWinHttp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1504150"></a>

## FWinHttpHttpManager::GetManager

Source/Runtime/Online/HTTP/Private/WinHttp/WinHttpHttpManager.cpp, строка 26 · function

```
FWinHttpHttpManager * FWinHttpHttpManager::GetManager()
```

AST · строки 26–29

```
28 Возвращает GWinHttpManager
```

<a id="sym-1504151"></a>

## FWinHttpHttpManager::FWinHttpHttpManager

Source/Runtime/Online/HTTP/Private/WinHttp/WinHttpHttpManager.cpp, строка 31 · function

```
FWinHttpHttpManager::FWinHttpHttpManager()
```

AST · строки 31–38

```
32 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker())
34 Если (GWinHttpManager == nullptr)
36   Записывает в GWinHttpManager значение this
```

<a id="sym-1504152"></a>

## FWinHttpHttpManager::~FWinHttpHttpManager

Source/Runtime/Online/HTTP/Private/WinHttp/WinHttpHttpManager.cpp, строка 40 · function

```
FWinHttpHttpManager::~FWinHttpHttpManager()
```

AST · строки 40–46

```
42 Если (GWinHttpManager == this)
44   Записывает в GWinHttpManager значение nullptr
```

<a id="sym-1504153"></a>

## IsUnsignedInteger

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 12 · function

```
bool IsUnsignedInteger(const FString & InString)
```

AST · строки 12–24

```
14 Объявляет — bool bResult = true;
15 Перебор — for (auto CharacterIter : InString)
17   Если (!FChar::IsDigit(CharacterIter))
19     Записывает в bResult значение false
20     Выходит из ближайшего цикла или switch — break;
23 Возвращает bResult
```

<a id="sym-1504154"></a>

## IsValidIPv4Address

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 26 · function

```
bool IsValidIPv4Address(const FString & InString)
```

AST · строки 26–67

```
28 Объявляет — bool bResult = false;
30 Объявляет — FString Temp;
31 Объявляет — FString AStr, BStr, CStr, DStr, PortStr;
33 Объявляет — bool bWasPatternMatched = false;
34 Если (InString.Split(TEXT("."), &AStr, &Temp))
36   Если (Temp.Split(TEXT("."), &BStr, &Temp))
38     Если (Temp.Split(TEXT("."), &CStr, &Temp))
40       Если (Temp.Split(TEXT(":"), &DStr, &PortStr))
42         Записывает в bWasPatternMatched значение true
48 Если (bWasPatternMatched)
50   Если (IsUnsignedInteger(AStr) && IsUnsignedInteger(BStr) && IsUnsignedInteger(CStr) && IsUnsignedInteger(DStr) && IsUnsignedInteger(PortStr))
52     Объявляет — uint32 A, B, C, D, Port;
53     Вызывает LexFromString(A, *AStr)
54     Вызывает LexFromString(B, *BStr)
55     Вызывает LexFromString(C, *CStr)
56     Вызывает LexFromString(D, *DStr)
57     Вызывает LexFromString(Port, *PortStr)
59     Если (A < 256 && B < 256 && C < 256 && D < 256 && Port < 65536)
61       Записывает в bResult значение true
66 Возвращает bResult
```

<a id="sym-1504155"></a>

## FWindowsPlatformHttp::Init

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 69 · function

```
void FWindowsPlatformHttp::Init()
```

AST · строки 69–81

```
71 Объявляет — FString HttpMode;
72 Если (FParse::Value(FCommandLine::Get(), TEXT("HTTP="), HttpMode) && (HttpMode.Equals(TEXT("WinInet"), ESearchCase::IgnoreCase)))
75   Вызывает UE_LOGF(LogHttp, Warning, "-HTTP=WinInet is no longer valid")
78 Вызывает FGenericPlatformHttp::Init()
80 Вызывает FCurlHttpManager::InitCurl()
```

<a id="sym-1504156"></a>

## FWindowsPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 83 · function

```
void FWindowsPlatformHttp::Shutdown()
```

AST · строки 83–88

```
85 Вызывает FCurlHttpManager::ShutdownCurl()
87 Вызывает FGenericPlatformHttp::Shutdown()
```

<a id="sym-1504157"></a>

## FWindowsPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 90 · function

```
FHttpManager * FWindowsPlatformHttp::CreatePlatformHttpManager()
```

AST · строки 90–93

```
92 Возвращает new FCurlHttpManager()
```

<a id="sym-1504158"></a>

## FWindowsPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 95 · function

```
IHttpRequest * FWindowsPlatformHttp::ConstructRequest()
```

AST · строки 95–98

```
97 Возвращает new FCurlHttpRequest()
```

<a id="sym-1504159"></a>

## FWindowsPlatformHttp::GetMimeType

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 100 · function

```
FString FWindowsPlatformHttp::GetMimeType(const FString & FilePath)
```

AST · строки 100–121

```
102 Объявляет — FString MimeType = "application/unknown";
103 Объявляет — const FString FileExtension = FPaths::GetExtension(FilePath, true);
105 Объявляет — HKEY hKey;
106 Если ( ::RegOpenKeyEx(HKEY_CLASSES_ROOT, *FileExtension, 0, KEY_READ, &hKey) == ERROR_SUCCESS )
108   Объявляет — TCHAR MimeTypeBuffer[128];
109   Объявляет — DWORD MimeTypeBufferSize = sizeof(MimeTypeBuffer);
110   Объявляет — DWORD KeyType = 0;
112   Если ( ::RegQueryValueEx(hKey, TEXT("Content Type"), NULL, &KeyType, (BYTE*)MimeTypeBuffer, &MimeTypeBufferSize) == ERROR_SUCCESS && KeyType == REG_SZ )
114     Записывает в MimeType значение MimeTypeBuffer
117   Вызывает ::RegCloseKey(hKey)
120 Возвращает MimeType
```

<a id="sym-1504160"></a>

## FWindowsPlatformHttp::GetOperatingSystemProxyAddress

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 123 · function

```
TOptional<FString> FWindowsPlatformHttp::GetOperatingSystemProxyAddress()
```

AST · строки 123–180

```
125 Объявляет — FString ProxyAddress;
128 Объявляет — WINHTTP_PROXY_INFO DefaultProxyInfo;
129 Вызывает memset(&DefaultProxyInfo, 0, sizeof(DefaultProxyInfo))
130 Вызывает WinHttpGetDefaultProxyConfiguration(&DefaultProxyInfo)
132 Если (DefaultProxyInfo.lpszProxy != nullptr)
134   Объявляет — FString TempProxy(DefaultProxyInfo.lpszProxy);
135   Если (IsValidIPv4Address(TempProxy))
137     Записывает в ProxyAddress значение MoveTemp(TempProxy)
139   Иначе
141     Если (TempProxy.Split(TEXT("https="), nullptr, &TempProxy))
143       Вызывает TempProxy.Split(TEXT(";"), &TempProxy, nullptr)
144       Если (IsValidIPv4Address(TempProxy))
146         Записывает в ProxyAddress значение MoveTemp(TempProxy)
153 Если (ProxyAddress.IsEmpty())
155   Объявляет — WINHTTP_CURRENT_USER_IE_PROXY_CONFIG IeProxyInfo;
156   Вызывает memset(&IeProxyInfo, 0, sizeof(IeProxyInfo))
157   Вызывает WinHttpGetIEProxyConfigForCurrentUser(&IeProxyInfo)
159   Если (IeProxyInfo.lpszProxy != nullptr)
161     Объявляет — FString TempProxy(IeProxyInfo.lpszProxy);
162     Если (IsValidIPv4Address(TempProxy))
164       Записывает в ProxyAddress значение MoveTemp(TempProxy)
166     Иначе
168       Если (TempProxy.Split(TEXT("https="), nullptr, &TempProxy))
170         Вызывает TempProxy.Split(TEXT(";"), &TempProxy, nullptr)
171         Если (IsValidIPv4Address(TempProxy))
173           Записывает в ProxyAddress значение MoveTemp(TempProxy)
179 Возвращает ProxyAddress
```

<a id="sym-1504161"></a>

## FWindowsPlatformHttp::IsOperatingSystemProxyInformationSupported

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 182 · function

```
bool FWindowsPlatformHttp::IsOperatingSystemProxyInformationSupported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 182–185

```
184 Возвращает true
```

<a id="sym-1504162"></a>

## FWindowsPlatformHttp::GetConfiguredProxyAddress

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 187 · function

```
FString FWindowsPlatformHttp::GetConfiguredProxyAddress()
```

AST · строки 187–198

```
189 Если (TOptional<FString> ConfigProxy = GetProxyAddressFromConfig())
191   Возвращает ConfigProxy.GetValue()
193 Если (TOptional<FString> OsProxy = FWindowsPlatformHttp::GetOperatingSystemProxyAddress())
195   Возвращает OsProxy.GetValue()
197 Возвращает FString()
```

<a id="sym-1504163"></a>

## FWindowsPlatformHttp::VerifyPeerSslCertificate

Source/Runtime/Online/HTTP/Private/Windows/WindowsPlatformHttp.cpp, строка 200 · function

```
bool FWindowsPlatformHttp::VerifyPeerSslCertificate(bool verify)
```

AST · строки 200–205

```
202 Объявляет — bool bPreviousValue = FCurlHttpManager::CurlRequestOptions.bVerifyPeer;
203 Записывает в FCurlHttpManager::CurlRequestOptions.bVerifyPeer значение verify
204 Возвращает bPreviousValue
```

<a id="sym-1504164"></a>

## FAndroidPlatformHttp::Init

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 16 · prototype

```
void FAndroidPlatformHttp::Init()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502836)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1504165"></a>

## FAndroidPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 23 · prototype

```
FHttpManager * FAndroidPlatformHttp::CreatePlatformHttpManager()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502837)

Комментарий исходника

```
Creates a platform-specific HTTP manager.

@return NULL if default implementation is to be used
```

<a id="sym-1504166"></a>

## FAndroidPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 28 · prototype

```
void FAndroidPlatformHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502838)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1504167"></a>

## FAndroidPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 35 · prototype

```
IHttpRequest * FAndroidPlatformHttp::ConstructRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502839)

Комментарий исходника

```
Creates a new Http request instance for the current platform

@return request object
```

<a id="sym-1504168"></a>

## FAndroidPlatformHttp::GetConfiguredProxyAddress

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 42 · prototype

```
FString FAndroidPlatformHttp::GetConfiguredProxyAddress()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502842)

Комментарий исходника

```
Get the proxy address from the highest-priority available source:
command-line (-httpproxy=), INI ([HTTP] HttpProxyAddress), or OS proxy settings.
It's to ensure FAndroidPlatformHttp::GetOperatingSystemProxyAddress() is called.
```

<a id="sym-1504169"></a>

## FAndroidPlatformHttp::GetOperatingSystemProxyAddress

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 49 · prototype

```
TOptional<FString> FAndroidPlatformHttp::GetOperatingSystemProxyAddress()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502840)

Комментарий исходника

```
Get the proxy address specified by the operating system

@return optional FString: If unset: we are unable to get information from the operating system. If set: the proxy address set by the operating system (may be blank)
```

<a id="sym-1504170"></a>

## FAndroidPlatformHttp::IsOperatingSystemProxyInformationSupported

Source/Runtime/Online/HTTP/Public/Android/AndroidPlatformHttp.h, строка 58 · prototype

```
bool FAndroidPlatformHttp::IsOperatingSystemProxyInformationSupported()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502841)

Комментарий исходника

```
Check if getting proxy information from the current operating system is supported
Useful for "Network Settings" type pages.  GetProxyAddress may return an empty or populated string but that does not imply
the operating system does or does not support proxies (or that it has been implemented here)

@return true if we are able to get proxy information from the current operating system, false if not
```

<a id="sym-1504171"></a>

## FApplePlatformHttp::Init

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 19 · prototype

```
void FApplePlatformHttp::Init()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502979)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1504172"></a>

## FApplePlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 26 · prototype

```
FHttpManager * FApplePlatformHttp::CreatePlatformHttpManager()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502983)

Комментарий исходника

```
Creates a platform-specific HTTP manager.

@return NULL if default implementation is to be used
```

<a id="sym-1504173"></a>

## FApplePlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 31 · prototype

```
void FApplePlatformHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502980)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1504174"></a>

## FApplePlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 38 · prototype

```
IHttpRequest * FApplePlatformHttp::ConstructRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502984)

Комментарий исходника

```
Creates a new Http request instance for the current platform

@return request object
```

<a id="sym-1504175"></a>

## FApplePlatformHttp::IsBackgroundRequestFeatureEnabled

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 40 · prototype

```
bool FApplePlatformHttp::IsBackgroundRequestFeatureEnabled()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502985)

<a id="sym-1504176"></a>

## FApplePlatformHttp::Add

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 42 · prototype

```
TSharedPtr<class FAppleHttpRequest> & FApplePlatformHttp::Add(NSURLSessionTask * Task,const TSharedPtr<class FAppleHttpRequest> & Request)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502986)

<a id="sym-1504177"></a>

## FApplePlatformHttp::Find

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 43 · prototype

```
bool FApplePlatformHttp::Find(NSURLSessionTask * Task,OUT TSharedPtr<class FAppleHttpRequest> & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504178"></a>

## FApplePlatformHttp::RemoveAndCopyValue

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 44 · prototype

```
bool FApplePlatformHttp::RemoveAndCopyValue(NSURLSessionTask * Task,OUT TSharedPtr<class FAppleHttpRequest> & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504179"></a>

## FApplePlatformHttp::InitWithNSUrlSession

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 54 · prototype

```
void FApplePlatformHttp::InitWithNSUrlSession()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502981)

<a id="sym-1504180"></a>

## FApplePlatformHttp::ShutdownWithNSUrlSession

Source/Runtime/Online/HTTP/Public/Apple/ApplePlatformHttp.h, строка 55 · prototype

```
void FApplePlatformHttp::ShutdownWithNSUrlSession()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502982)

<a id="sym-1504181"></a>

## FDefaultUserAgentBuilder::FDefaultUserAgentBuilder

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 24 · prototype

```
FDefaultUserAgentBuilder::FDefaultUserAgentBuilder()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503328)

<a id="sym-1504182"></a>

## FDefaultUserAgentBuilder::BuildUserAgentString

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 28 · prototype

```
FString FDefaultUserAgentBuilder::BuildUserAgentString(const TSet<FString> * AllowedProjectCommentsFilter=nullptr,const TSet<FString> * AllowedPlatformCommentsFilter=nullptr) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503329)

Комментарий исходника

```
Build the user agent string. Passing a filter will limit the comments to only those allowed.
Passing nullptr for a filter implies that all comments are allowed.
```

<a id="sym-1504183"></a>

## FDefaultUserAgentBuilder::SetProjectName

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 30 · prototype

```
void FDefaultUserAgentBuilder::SetProjectName(const FString & InProjectName)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503330)

<a id="sym-1504184"></a>

## FDefaultUserAgentBuilder::SetProjectVersion

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 31 · prototype

```
void FDefaultUserAgentBuilder::SetProjectVersion(const FString & InProjectVersion)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503331)

<a id="sym-1504185"></a>

## FDefaultUserAgentBuilder::AddProjectComment

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 32 · prototype

```
void FDefaultUserAgentBuilder::AddProjectComment(const FString & InComment)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503332)

<a id="sym-1504186"></a>

## FDefaultUserAgentBuilder::SetPlatformName

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 33 · prototype

```
void FDefaultUserAgentBuilder::SetPlatformName(const FString & InPlatformName)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503333)

<a id="sym-1504187"></a>

## FDefaultUserAgentBuilder::SetPlatformVersion

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 34 · prototype

```
void FDefaultUserAgentBuilder::SetPlatformVersion(const FString & InPlatformVersion)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503334)

<a id="sym-1504188"></a>

## FDefaultUserAgentBuilder::AddPlatformComment

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 35 · prototype

```
void FDefaultUserAgentBuilder::AddPlatformComment(const FString & InComment)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503335)

<a id="sym-1504189"></a>

## FDefaultUserAgentBuilder::GetAgentVersion

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 39 · prototype

```
uint32 FDefaultUserAgentBuilder::GetAgentVersion() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503336)

Комментарий исходника

```
Get the builder version. The version is used for tracking app changes to the default user
agent and is not included in the user agent string.
```

<a id="sym-1504190"></a>

## FDefaultUserAgentBuilder::BuildCommentString

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 42 · prototype

```
FString FDefaultUserAgentBuilder::BuildCommentString(const TArray<FString> & Comments,const TSet<FString> * AllowedCommentsFilter)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503337)

<a id="sym-1504191"></a>

## FGenericPlatformHttp::Init

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 64 · prototype

```
void FGenericPlatformHttp::Init()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503349)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1504192"></a>

## FGenericPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 71 · function

```
FHttpManager * FGenericPlatformHttp::CreatePlatformHttpManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 71–74

```
73 Возвращает nullptr
```

<a id="sym-1504193"></a>

## FGenericPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 79 · prototype

```
void FGenericPlatformHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503350)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1504194"></a>

## FGenericPlatformHttp::ShutdownPlatformCustomSsl

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 84 · function

```
void FGenericPlatformHttp::ShutdownPlatformCustomSsl()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1504195"></a>

## FGenericPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 91 · prototype

```
IHttpRequest * FGenericPlatformHttp::ConstructRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503351)

Комментарий исходника

```
Creates a new Http request instance for the current platform

@return request object
```

<a id="sym-1504196"></a>

## FGenericPlatformHttp::UrlEncode

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 99 · prototype

```
FString FGenericPlatformHttp::UrlEncode(const FStringView UnencodedString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503353)

Комментарий исходника

```
Returns a percent-encoded version of the passed in string

@param UnencodedString The unencoded string to convert to percent-encoding
@return The percent-encoded string
```

<a id="sym-1504197"></a>

## FGenericPlatformHttp::UrlDecode

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 107 · prototype

```
FString FGenericPlatformHttp::UrlDecode(const FStringView EncodedString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503354)

Комментарий исходника

```
Returns a decoded version of the percent-encoded passed in string

@param EncodedString The percent encoded string to convert to string
@return The decoded string
```

<a id="sym-1504198"></a>

## FGenericPlatformHttp::HtmlEncode

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 115 · prototype

```
FString FGenericPlatformHttp::HtmlEncode(const FStringView UnencodedString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503355)

Комментарий исходника

```
Returns the &lt; &gt...etc encoding for strings between HTML elements.

@param UnencodedString The unencoded string to convert to html encoding.
@return The html encoded string
```

<a id="sym-1504199"></a>

## FGenericPlatformHttp::GetUrlDomainAndPort

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 122 · prototype

```
FString FGenericPlatformHttp::GetUrlDomainAndPort(const FStringView Url)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503356)

Комментарий исходника

```
Returns the domain and port portion of the URL, e.g., "a.b.c:d" of "http://a.b.c:d/e"
@param Url the URL to return the domain and port of
@return the domain and port of the specified URL
```

<a id="sym-1504200"></a>

## FGenericPlatformHttp::GetUrlDomain

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 129 · prototype

```
FString FGenericPlatformHttp::GetUrlDomain(const FStringView Url)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503357)

Комментарий исходника

```
Returns the domain portion of the URL, e.g., "a.b.c" of "http://a.b.c:d/e"
@param Url the URL to return the domain of
@return the domain of the specified URL
```

<a id="sym-1504201"></a>

## FGenericPlatformHttp::GetUrlBase

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 136 · prototype

```
FString FGenericPlatformHttp::GetUrlBase(const FStringView Url)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503358)

Комментарий исходника

```
Returns the base of the URL, e.g., "http://a.b.c:d" of "http://a.b.c:d/e"
@param Url the URL to return the base of
@return the base of the specified URL
```

<a id="sym-1504202"></a>

## FGenericPlatformHttp::GetMimeType

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 142 · prototype

```
FString FGenericPlatformHttp::GetMimeType(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503359)

Комментарий исходника

```
Get the mime type for the file
@return the mime type for the file.
```

<a id="sym-1504203"></a>

## FGenericPlatformHttp::GetDefaultUserAgent

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 152 · prototype

```
FString FGenericPlatformHttp::GetDefaultUserAgent()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503360)

Комментарий исходника

```
Returns the default User-Agent string to use in HTTP requests.
Requests that explicitly set the User-Agent header will not use this value.

The default User-Agent is built in the format "project/version (comments) platform/OS version (comments)"

@return the default User-Agent string that requests should use.
```

<a id="sym-1504204"></a>

## FGenericPlatformHttp::EscapeUserAgentString

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 153 · prototype

```
FString FGenericPlatformHttp::EscapeUserAgentString(const FString & UnescapedString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503365)

<a id="sym-1504205"></a>

## FGenericPlatformHttp::AddDefaultUserAgentProjectComment

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 158 · prototype

```
void FGenericPlatformHttp::AddDefaultUserAgentProjectComment(const FString & Comment)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503361)

Комментарий исходника

```
Add a comment to be included in the project section of the default User-Agent string.
```

<a id="sym-1504206"></a>

## FGenericPlatformHttp::AddDefaultUserAgentPlatformComment

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 163 · prototype

```
void FGenericPlatformHttp::AddDefaultUserAgentPlatformComment(const FString & Comment)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503362)

Комментарий исходника

```
Add a comment to be included in the platform section of the default User-Agent string.
```

<a id="sym-1504207"></a>

## FGenericPlatformHttp::GetDefaultUserAgentVersion

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 171 · prototype

```
uint32 FGenericPlatformHttp::GetDefaultUserAgentVersion()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503363)

Комментарий исходника

```
Get the version of the default user agent. The version is incremented any time the default
user agent is changed. Used to invalidate any cached user agent value.

@return the current version of the default user agent.
```

<a id="sym-1504208"></a>

## FGenericPlatformHttp::GetDefaultUserAgentBuilder

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 177 · prototype

```
FDefaultUserAgentBuilder FGenericPlatformHttp::GetDefaultUserAgentBuilder()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503364)

Комментарий исходника

```
Gets a copy of the values used to build the default user agent string. Used for modifying
default user agent values before sending HTTP requests.
```

<a id="sym-1504209"></a>

## FGenericPlatformHttp::GetConfiguredProxyAddress

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 193 · prototype

```
FString FGenericPlatformHttp::GetConfiguredProxyAddress()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503367)

Комментарий исходника

```
Get the configured proxy address, using the same precedence as the HTTP module:
1. Command-line: -httpproxy=
2. INI: [HTTP] HttpProxyAddress
3. Operating system proxy

@return the proxy address, or an empty string if none is configured
```

<a id="sym-1504210"></a>

## FGenericPlatformHttp::GetOperatingSystemProxyAddress

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 200 · prototype

```
TOptional<FString> FGenericPlatformHttp::GetOperatingSystemProxyAddress()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503368)

Комментарий исходника

```
Get the proxy address specified by the operating system

@return optional FString: If unset: we are unable to get information from the operating system. If set: the proxy address set by the operating system (may be blank)
```

<a id="sym-1504211"></a>

## FGenericPlatformHttp::IsOperatingSystemProxyInformationSupported

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 209 · prototype

```
bool FGenericPlatformHttp::IsOperatingSystemProxyInformationSupported()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503369)

Комментарий исходника

```
Check if getting proxy information from the current operating system is supported
Useful for "Network Settings" type pages.  GetProxyAddress may return an empty or populated string but that does not imply
the operating system does or does not support proxies (or that it has been implemented here)

@return true if we are able to get proxy information from the current operating system, false if not
```

<a id="sym-1504212"></a>

## FGenericPlatformHttp::GetProxyAddressFromConfig

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 218 · prototype

```
TOptional<FString> FGenericPlatformHttp::GetProxyAddressFromConfig()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503366)

Комментарий исходника

```
Internal helper that checks command-line and INI config for a proxy address.
Returns the proxy if found (set), or unset if neither cmdline nor INI has a proxy.
Callers use this to determine whether to fallback to OS-specific proxy queries.

@return Set with proxy address if found in cmdline/INI, unset otherwise
```

<a id="sym-1504213"></a>

## FGenericPlatformHttp::IsURLEncoded

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 223 · prototype

```
bool FGenericPlatformHttp::IsURLEncoded(const TArray<uint8> & Payload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503527)

Комментарий исходника

```
Helper function for checking if a byte array is in URL encoded format.
```

<a id="sym-1504214"></a>

## FGenericPlatformHttp::GetUrlParameter

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 232 · prototype

```
TOptional<FString> FGenericPlatformHttp::GetUrlParameter(const FStringView Url,const FStringView ParameterName)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503370)

Комментарий исходника

```
Extract the URL-Decoded value of the specified ParameterName from Url. An unset return means the parameter was not present in Url, while an empty value means it was present, but had no value.

@param Url The URL to parse for ParameterName
@param ParameterName The parameter name to look for
@return If ParameterName was found, the string value of its value (in URL Decoded format), otherwise the return value is unset
```

<a id="sym-1504215"></a>

## FGenericPlatformHttp::GetUrlPort

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 239 · prototype

```
TOptional<uint16> FGenericPlatformHttp::GetUrlPort(const FStringView Url)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503371)

Комментарий исходника

```
Extract the Port part of a URL, or an unset object if there was non specified. Example: "http://example.org:23/" would return 23, while "https://example.org/" would return an unset object

@param Url The URL to parse for a Port
```

<a id="sym-1504216"></a>

## FGenericPlatformHttp::GetUrlPath

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 250 · prototype

```
FString FGenericPlatformHttp::GetUrlPath(const FStringView Url,const bool bIncludeQueryString=false,const bool bIncludeFragment=false)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503372)

Комментарий исходника

```
Extract the Path portion of a URL, optionally including the Query String, and optionally including the Fragment (when also including the query string.)
The return value will always contain a leading forward slash, even if no path is found.
If bIncludeFragment is set true, bIncludeQueryString must also be true

@param Url The URL to parse for a Path
@param bIncludeQueryString include the URL's query string in the return value (if one is found)
@param bIncludeFragment include the URL's fragement in the return value (if one is found)
```

<a id="sym-1504217"></a>

## FGenericPlatformHttp::IsSecureProtocol

Source/Runtime/Online/HTTP/Public/GenericPlatform/GenericPlatformHttp.h, строка 258 · prototype

```
TOptional<bool> FGenericPlatformHttp::IsSecureProtocol(const FStringView Url)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503373)

Комментарий исходника

```
Check the protocol of the provided URL to determine if this is for a secure connection (HTTPS, WSS, etc)

@param The URL to check for a scheme
@return True if secure, false if insecure, unset if unknown
```

<a id="sym-1504218"></a>

## FHttpRequestImpl::OnProcessRequestComplete

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 15 · prototype

```
FHttpRequestCompleteDelegate & FHttpRequestImpl::OnProcessRequestComplete()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503520)

Комментарий исходника

```
IHttpRequest
```

<a id="sym-1504219"></a>

## FHttpRequestImpl::OnRequestProgress64

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 16 · prototype

```
FHttpRequestProgressDelegate64 & FHttpRequestImpl::OnRequestProgress64()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503521)

<a id="sym-1504220"></a>

## FHttpRequestImpl::OnStatusCodeReceived

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 17 · prototype

```
FHttpRequestStatusCodeReceivedDelegate & FHttpRequestImpl::OnStatusCodeReceived()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503522)

<a id="sym-1504221"></a>

## FHttpRequestImpl::OnHeaderReceived

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 18 · prototype

```
FHttpRequestHeaderReceivedDelegate & FHttpRequestImpl::OnHeaderReceived()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503523)

<a id="sym-1504222"></a>

## FHttpRequestImpl::OnRequestWillRetry

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 19 · prototype

```
FHttpRequestWillRetryDelegate & FHttpRequestImpl::OnRequestWillRetry()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503524)

<a id="sym-1504223"></a>

## FHttpRequestImpl::Shutdown

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 24 · prototype

```
void FHttpRequestImpl::Shutdown()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503525)

Комментарий исходника

```
Clear callbacks before http module get deleted
```

<a id="sym-1504224"></a>

## FHttpRequestImpl::BroadcastResponseHeadersReceived

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestImpl.h, строка 31 · prototype

```
void FHttpRequestImpl::BroadcastResponseHeadersReceived()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503526)

Комментарий исходника

```
Broadcast all of our response's headers as having been received
Used when we don't know when we receive headers in our HTTP implementation
```

<a id="sym-1504225"></a>

## FRequestPayload::~FRequestPayload

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 19 · prototype

```
FRequestPayload::~FRequestPayload()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1504226"></a>

## FRequestPayload::GetContentLength

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 21 · prototype

```
uint64 FRequestPayload::GetContentLength() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504227"></a>

## FRequestPayload::GetContent

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 23 · prototype

```
const TArray<uint8> & FRequestPayload::GetContent() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504228"></a>

## FRequestPayload::IsURLEncoded

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 25 · prototype

```
bool FRequestPayload::IsURLEncoded() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504229"></a>

## FRequestPayload::FillOutputBuffer

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 33 · prototype

```
size_t FRequestPayload::FillOutputBuffer(void * OutputBuffer,size_t MaxOutputBufferSize,size_t SizeAlreadySent)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504230"></a>

## FRequestPayload::FillOutputBuffer

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 42 · prototype

```
size_t FRequestPayload::FillOutputBuffer(TArrayView<uint8> OutputBuffer,size_t SizeAlreadySent)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504231"></a>

## FRequestPayload::Open

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 45 · prototype

```
bool FRequestPayload::Open()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504232"></a>

## FRequestPayload::Close

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 48 · prototype

```
void FRequestPayload::Close()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504233"></a>

## FRequestPayloadInFileStream::FRequestPayloadInFileStream

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 54 · prototype

```
FRequestPayloadInFileStream::FRequestPayloadInFileStream(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503528)

<a id="sym-1504234"></a>

## FRequestPayloadInFileStream::FRequestPayloadInFileStream

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 55 · prototype

```
FRequestPayloadInFileStream::FRequestPayloadInFileStream(TSharedRef<FArchive> InFile,bool bInCloseWhenComplete=false)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503529)

<a id="sym-1504235"></a>

## FRequestPayloadInFileStream::~FRequestPayloadInFileStream

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 56 · prototype

```
FRequestPayloadInFileStream::~FRequestPayloadInFileStream()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503530)

<a id="sym-1504236"></a>

## FRequestPayloadInFileStream::GetContentLength

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 57 · prototype

```
uint64 FRequestPayloadInFileStream::GetContentLength() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503531)

<a id="sym-1504237"></a>

## FRequestPayloadInFileStream::GetContent

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 58 · prototype

```
const TArray<uint8> & FRequestPayloadInFileStream::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503532)

<a id="sym-1504238"></a>

## FRequestPayloadInFileStream::IsURLEncoded

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 59 · prototype

```
bool FRequestPayloadInFileStream::IsURLEncoded() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503533)

<a id="sym-1504239"></a>

## FRequestPayloadInFileStream::FillOutputBuffer

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 60 · prototype

```
size_t FRequestPayloadInFileStream::FillOutputBuffer(void * OutputBuffer,size_t MaxOutputBufferSize,size_t SizeAlreadySent)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503534)

<a id="sym-1504240"></a>

## FRequestPayloadInFileStream::FillOutputBuffer

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 61 · prototype

```
size_t FRequestPayloadInFileStream::FillOutputBuffer(TArrayView<uint8> OutputBuffer,size_t SizeAlreadySent)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503535)

<a id="sym-1504241"></a>

## FRequestPayloadInFileStream::Open

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 62 · prototype

```
bool FRequestPayloadInFileStream::Open()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503536)

<a id="sym-1504242"></a>

## FRequestPayloadInFileStream::Close

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 63 · prototype

```
void FRequestPayloadInFileStream::Close()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503537)

<a id="sym-1504243"></a>

## FRequestPayloadInMemory::FRequestPayloadInMemory

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 74 · prototype

```
FRequestPayloadInMemory::FRequestPayloadInMemory(const TArray<uint8> & Array)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503538)

<a id="sym-1504244"></a>

## FRequestPayloadInMemory::FRequestPayloadInMemory

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 75 · prototype

```
FRequestPayloadInMemory::FRequestPayloadInMemory(TArray<uint8> && Array)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503539)

<a id="sym-1504245"></a>

## FRequestPayloadInMemory::~FRequestPayloadInMemory

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 76 · prototype

```
FRequestPayloadInMemory::~FRequestPayloadInMemory()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503540)

<a id="sym-1504246"></a>

## FRequestPayloadInMemory::GetContentLength

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 77 · prototype

```
uint64 FRequestPayloadInMemory::GetContentLength() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503541)

<a id="sym-1504247"></a>

## FRequestPayloadInMemory::GetContent

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 78 · prototype

```
const TArray<uint8> & FRequestPayloadInMemory::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503542)

<a id="sym-1504248"></a>

## FRequestPayloadInMemory::IsURLEncoded

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 79 · prototype

```
bool FRequestPayloadInMemory::IsURLEncoded() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503543)

<a id="sym-1504249"></a>

## FRequestPayloadInMemory::FillOutputBuffer

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 80 · prototype

```
size_t FRequestPayloadInMemory::FillOutputBuffer(void * OutputBuffer,size_t MaxOutputBufferSize,size_t SizeAlreadySent)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503544)

<a id="sym-1504250"></a>

## FRequestPayloadInMemory::FillOutputBuffer

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 81 · prototype

```
size_t FRequestPayloadInMemory::FillOutputBuffer(TArrayView<uint8> OutputBuffer,size_t SizeAlreadySent)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503545)

<a id="sym-1504251"></a>

## FRequestPayloadInMemory::Open

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 82 · prototype

```
bool FRequestPayloadInMemory::Open()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503546)

<a id="sym-1504252"></a>

## FRequestPayloadInMemory::Close

Source/Runtime/Online/HTTP/Public/GenericPlatform/HttpRequestPayload.h, строка 83 · prototype

```
void FRequestPayloadInMemory::Close()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503547)

<a id="sym-1504253"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTP/Public/Http.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttp,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504254"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 37 · prototype

```
ENUM_RANGE_BY_COUNT(EHttpFlushReason,EHttpFlushReason::Count) const
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1504255"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 44 · prototype

```
DECLARE_DELEGATE_OneParam(FHttpManagerRequestAddedDelegate,const FHttpRequestRef &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FHttpManagerRequestAddedDelegate,const FHttpRequestRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504256"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 50 · prototype

```
DECLARE_DELEGATE_OneParam(FHttpManagerRequestCompletedDelegate,const FHttpRequestRef &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FHttpManagerRequestCompletedDelegate,const FHttpRequestRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504257"></a>

## FHttpStats::FHttpStats

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 98 · function

```
FHttpStats::FHttpStats()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-1504258"></a>

## FHttpStats::FHttpStats

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 102 · function

```
FHttpStats::FHttpStats(const FHttpStats & Other)
```

AST · строки 102–118

```
103 Инициализирует — : RequestsInQueue(Other.RequestsInQueue.load()) , RequestsInFlight(Other.RequestsInFlight.load()) , MaxTimeToConnect(Other.MaxTimeToConnect.load()) , MaxRequestsInQueue(Other.MaxRequestsInQueue.load()) , MaxRequestsInFlight(Other.MaxRequestsInFlight.load()) , MaxTimeToWaitInQueue(Other.MaxTimeToWaitInQueue.load()) , TotalDownloadedBytes(Other.TotalDownloadedBytes.load()) , BandwidthMbps(Other.BandwidthMbps.load()) , HttpDurationMsAvg(Other.HttpDurationMsAvg.load()) , PlatformStats(Other.PlatformStats)
114 Цикл — for (uint8 i = 0; i < static_cast<uint8>(EHttpFailureReason::Count); ++i)
116   Записывает в RequestResults[i] значение Other.RequestResults[i].load()
```

<a id="sym-1504259"></a>

## FHttpManager::FHttpManager

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 134 · prototype

```
FHttpManager::FHttpManager()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503593)

Комментарий исходника

```
Constructor
```

<a id="sym-1504260"></a>

## FHttpManager::~FHttpManager

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 139 · prototype

```
FHttpManager::~FHttpManager()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503594)

Комментарий исходника

```
Destructor
```

<a id="sym-1504261"></a>

## FHttpManager::Initialize

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 144 · prototype

```
void FHttpManager::Initialize()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503595)

Комментарий исходника

```
Initialize
```

<a id="sym-1504262"></a>

## FHttpManager::Shutdown

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 149 · prototype

```
void FHttpManager::Shutdown()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503596)

Комментарий исходника

```
Shutdown logic should be called before quiting
```

<a id="sym-1504263"></a>

## FHttpManager::SetRequestAddedDelegate

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 156 · prototype

```
void FHttpManager::SetRequestAddedDelegate(const FHttpManagerRequestAddedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503622)

Комментарий исходника

```
Set a delegate to be triggered when an http request added to http manager. 
NOTE: The delegate can be triggered from different threads, depends on which
thread the request created. So make sure the delegate set here is thread-safe.
```

<a id="sym-1504264"></a>

## FHttpManager::SetRequestCompletedDelegate

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 163 · prototype

```
void FHttpManager::SetRequestCompletedDelegate(const FHttpManagerRequestCompletedDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503623)

Комментарий исходника

```
Set a delegate to be triggered when an http request completed. 
NOTE: The delegate can be triggered from different threads, it depends on the delegate policy set 
to each http request. So make sure the delegate set here is thread-safe.
```

<a id="sym-1504265"></a>

## FHttpManager::RemoveRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 171 · prototype

```
void FHttpManager::RemoveRequest(const FHttpRequestRef & Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503618)

Комментарий исходника

```
Removes an Http request instance from the manager
Presumably it is done being processed

@param Request - the request object to remove
```

<a id="sym-1504266"></a>

## FHttpManager::IsValidRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 180 · prototype

```
bool FHttpManager::IsValidRequest(const IHttpRequest * RequestPtr) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503621)

Комментарий исходника

```
Find an Http request in the lists of current valid requests

@param RequestPtr - ptr to the http request object to find

@return true if the request is being tracked, false if not
```

<a id="sym-1504267"></a>

## FHttpManager::Flush

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 187 · prototype

```
void FHttpManager::Flush(EHttpFlushReason FlushReason)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503614)

Комментарий исходника

```
Block until all pending requests are finished processing

@param FlushReason the flush reason will influence times waited to cancel ongoing http requests
```

<a id="sym-1504268"></a>

## FHttpManager::Tick

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 196 · prototype

```
bool FHttpManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503615)

Комментарий исходника

```
FTSTicker callback

@param DeltaSeconds - time in seconds since the last tick

@return false if no longer needs ticking
```

<a id="sym-1504269"></a>

## FHttpManager::FlushTick

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 203 · prototype

```
void FHttpManager::FlushTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503616)

Комментарий исходника

```
Tick called during Flush

@param DeltaSeconds - time in seconds since the last tick
```

<a id="sym-1504270"></a>

## FHttpManager::AddThreadedRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 210 · prototype

```
void FHttpManager::AddThreadedRequest(const TSharedRef<FHttpRequestCommon,ESPMode::ThreadSafe> & Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503619)

Комментарий исходника

```
Add a http request to be executed on the http thread

@param Request - the request object to add
```

<a id="sym-1504271"></a>

## FHttpManager::CancelThreadedRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 217 · prototype

```
void FHttpManager::CancelThreadedRequest(const TSharedRef<FHttpRequestCommon,ESPMode::ThreadSafe> & Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503620)

Комментарий исходника

```
Mark a threaded http request as cancelled to be removed from the http thread

@param Request - the request object to cancel
```

<a id="sym-1504272"></a>

## FHttpManager::DumpRequests

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 224 · prototype

```
void FHttpManager::DumpRequests(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503624)

Комментарий исходника

```
List all of the Http requests currently being processed

@param Ar - output device to log with
```

<a id="sym-1504273"></a>

## FHttpManager::SupportsDynamicProxy

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 231 · prototype

```
bool FHttpManager::SupportsDynamicProxy() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503625)

Комментарий исходника

```
Method to check dynamic proxy setting support.

@returns Whether this http implementation supports dynamic proxy setting.
```

<a id="sym-1504274"></a>

## FHttpManager::SetCorrelationIdMethod

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 240 · prototype

```
void FHttpManager::SetCorrelationIdMethod(TFunction<FString ()> InCorrelationIdMethod)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503599)

Комментарий исходника

```
Set the method used to set a Correlation id on each request, if one is not already specified.

This method allows you to override the Engine default method.

@param InCorrelationIdMethod The method to use when sending a request, if no Correlation id is already set
```

<a id="sym-1504275"></a>

## FHttpManager::CreateCorrelationId

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 247 · prototype

```
FString FHttpManager::CreateCorrelationId() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503600)

Комментарий исходника

```
Create a new correlation id for a request

@return The new correlationid string
```

<a id="sym-1504276"></a>

## FHttpManager::IsDomainAllowed

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 256 · prototype

```
bool FHttpManager::IsDomainAllowed(const FString & Url) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503602)

Комментарий исходника

```
Determine if the domain is allowed to be accessed

@param Url the path to check domain on

@return true if domain is allowed
```

<a id="sym-1504277"></a>

## FHttpManager::GetDefaultCorrelationIdMethod

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 263 · prototype

```
TFunction<FString ()> FHttpManager::GetDefaultCorrelationIdMethod()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503603)

Комментарий исходника

```
Get the default method for creating new correlation ids for a request

@return The default correlationid creation method
```

<a id="sym-1504278"></a>

## FHttpManager::OnBeforeFork

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 268 · prototype

```
void FHttpManager::OnBeforeFork()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503605)

Комментарий исходника

```
Inform that HTTP Manager that we are about to fork(). Will block to flush all outstanding http requests
```

<a id="sym-1504279"></a>

## FHttpManager::OnAfterFork

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 273 · prototype

```
void FHttpManager::OnAfterFork()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503606)

Комментарий исходника

```
Inform that HTTP Manager that we have completed a fork(). Must be called in both the client and parent process
```

<a id="sym-1504280"></a>

## FHttpManager::OnEndFramePostFork

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 278 · prototype

```
void FHttpManager::OnEndFramePostFork()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503607)

Комментарий исходника

```
Inform the HTTP Manager that we finished ticking right after forking. Only called on the forked process
```

<a id="sym-1504281"></a>

## FHttpManager::UpdateConfigs

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 284 · prototype

```
void FHttpManager::UpdateConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503608)

Комментарий исходника

```
Update configuration. Called when config has been updated and we need to apply any changes.
```

<a id="sym-1504282"></a>

## FHttpManager::AddGameThreadTask

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 291 · prototype

```
void FHttpManager::AddGameThreadTask(TFunction<void ()> && Task,float Delay=0.0f)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503609)

Комментарий исходника

```
Add task to be ran on the game thread next tick

@param Task The task to be ran next tick
```

<a id="sym-1504283"></a>

## FHttpManager::AddHttpThreadTask

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 300 · prototype

```
TSharedPtr<IHttpTaskTimerHandle> FHttpManager::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay=0.0f)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503611)

Комментарий исходника

```
Add task to be ran on the http thread

@param Task The task to be ran
@param InDelay The delay to wait before running the task
@return The handle of the timer, which could be used to remove the task before it's triggered
```

<a id="sym-1504284"></a>

## FHttpManager::RemoveHttpThreadTask

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 307 · prototype

```
void FHttpManager::RemoveHttpThreadTask(TSharedPtr<IHttpTaskTimerHandle> HttpTaskTimerHandle)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503612)

Комментарий исходника

```
Remove the task from the http thread before it's triggered

@param HttpTaskTimerHandle The handle of the timer
```

<a id="sym-1504285"></a>

## FHttpManager::SetURLRequestFilter

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 314 · function

```
void FHttpManager::SetURLRequestFilter(const UE::Core::FURLRequestFilter & InURLRequestFilter)
```

Выполняет присваивание URLRequestFilter из InURLRequestFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–314

```
314 Записывает в URLRequestFilter значение InURLRequestFilter
```

<a id="sym-1504286"></a>

## FHttpManager::GetHttpStats

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 316 · function

```
FHttpStats FHttpManager::GetHttpStats() const
```

AST · строки 316–316

```
316 Возвращает HttpStats
```

<a id="sym-1504287"></a>

## FHttpManager::CreateHttpThread

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 324 · prototype

```
FHttpThreadBase * FHttpManager::CreateHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503613)

Комментарий исходника

```
Create HTTP thread object

@return the HTTP thread object
```

<a id="sym-1504288"></a>

## FHttpManager::ReloadFlushTimeLimits

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 326 · prototype

```
void FHttpManager::ReloadFlushTimeLimits()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503598)

<a id="sym-1504289"></a>

## FHttpManager::HasAnyBoundDelegate

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 328 · prototype

```
bool FHttpManager::HasAnyBoundDelegate() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503597)

<a id="sym-1504290"></a>

## FHttpManager::UpdateUrlPatternsToInspect

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 330 · prototype

```
void FHttpManager::UpdateUrlPatternsToInspect(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503635)

<a id="sym-1504291"></a>

## FHttpManager::UpdateUrlPatternsToDisableFailedLog

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 331 · prototype

```
void FHttpManager::UpdateUrlPatternsToDisableFailedLog(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503637)

<a id="sym-1504292"></a>

## FHttpManager::UpdateUrlPatternsToMockResponse

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 332 · prototype

```
void FHttpManager::UpdateUrlPatternsToMockResponse(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503639)

<a id="sym-1504293"></a>

## FHttpManager::FHttpFlushTimeLimit::FHttpFlushTimeLimit

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 378 · function

```
FHttpManager::FHttpFlushTimeLimit::FHttpFlushTimeLimit(double InSoftLimitSeconds,double InHardLimitSeconds)
```

AST · строки 378–380

```
379 Инициализирует — : SoftLimitSeconds(InSoftLimitSeconds), HardLimitSeconds(InHardLimitSeconds)
380 Пустое тело функции.
```

<a id="sym-1504294"></a>

## FHttpManager::BroadcastHttpRequestCompleted

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 438 · prototype

```
void FHttpManager::BroadcastHttpRequestCompleted(const FHttpRequestRef & Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503626)

Комментарий исходника

```
Broadcast that a non-threaded HTTP request is complete.
Called automatically internally for threaded requests.
Called explicitly by non-threaded requests
```

<a id="sym-1504295"></a>

## FHttpManager::GetThread

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 443 · prototype

```
FHttpThreadBase * FHttpManager::GetThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503627)

Комментарий исходника

```
Access http thread of http manager for internal usage
```

<a id="sym-1504296"></a>

## FHttpManager::RecordStatTimeToConnect

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 446 · prototype

```
void FHttpManager::RecordStatTimeToConnect(float Duration)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503628)

Комментарий исходника

```
Record the time to connect, to have a general idea how long the client usually take to connect for success requests, to adjust the connection timeout
```

<a id="sym-1504297"></a>

## FHttpManager::RecordStatRequestsInFlight

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 449 · prototype

```
void FHttpManager::RecordStatRequestsInFlight(uint32 RequestsInFlight)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503629)

Комментарий исходника

```
Record the requests waiting in flight, to have an idea if there are too many concurrent requests
```

<a id="sym-1504298"></a>

## FHttpManager::RecordStatRequestsInQueue

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 452 · prototype

```
void FHttpManager::RecordStatRequestsInQueue(uint32 RequestsInQueue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503630)

Комментарий исходника

```
Record the requests waiting in queue, to have an idea if there are too many requests or if request number limit is too small
```

<a id="sym-1504299"></a>

## FHttpManager::RecordMaxTimeToWaitInQueue

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 455 · prototype

```
void FHttpManager::RecordMaxTimeToWaitInQueue(float Duration)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503631)

Комментарий исходника

```
Record the time to wait in queue, to have a general idea how long the client usually wait before actually starting, to adjust the requests
```

<a id="sym-1504300"></a>

## FHttpManager::RecordStatRequestSucceeded

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 458 · prototype

```
void FHttpManager::RecordStatRequestSucceeded()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503632)

Комментарий исходника

```
Record a succeeded request
```

<a id="sym-1504301"></a>

## FHttpManager::RecordStatRequestFailed

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 461 · prototype

```
void FHttpManager::RecordStatRequestFailed(EHttpFailureReason Reason)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503633)

Комментарий исходника

```
Record a failed request by its failure reason
```

<a id="sym-1504302"></a>

## FHttpManager::RecordPlatformStats

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 464 · prototype

```
void FHttpManager::RecordPlatformStats(const FHttpStatsPlatform & PlatformStats)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503634)

Комментарий исходника

```
Record platform specific stats
```

<a id="sym-1504303"></a>

## FHttpManager::ShouldInspect

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 466 · prototype

```
bool FHttpManager::ShouldInspect(FStringView Url) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503636)

<a id="sym-1504304"></a>

## FHttpManager::ShouldDisableFailedLog

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 467 · prototype

```
bool FHttpManager::ShouldDisableFailedLog(FStringView Url) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503638)

<a id="sym-1504305"></a>

## FHttpManager::GetMockResponse

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 469 · prototype

```
TOptional<FMockResponse> FHttpManager::GetMockResponse(FStringView Url,FStringView Verb) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1504306"></a>

## FHttpManager::MarkCurrentThreadCompletingRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 471 · prototype

```
void FHttpManager::MarkCurrentThreadCompletingRequest(bool bCompleting)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503641)

<a id="sym-1504307"></a>

## FHttpManager::IsCurrentThreadCompletingRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 472 · prototype

```
bool FHttpManager::IsCurrentThreadCompletingRequest() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503642)

<a id="sym-1504308"></a>

## FHttpManager::AddRequest

Source/Runtime/Online/HTTP/Public/HttpManager.h, строка 479 · prototype

```
void FHttpManager::AddRequest(const FHttpRequestRef & Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503617)

Комментарий исходника

```
Add a http request to the manager without enqueueing the threaded execution

@param Request - the request object to add
```

<a id="sym-1504309"></a>

## FHttpModule::Exec_Runtime

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 42 · prototype

```
bool FHttpModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503654)

Комментарий исходника

```
Handle exec commands starting with "HTTP"

@param InWorld	the world context
@param Cmd		the exec command being executed
@param Ar		the archive to log results to

@return true if the handler consumed the input, false to continue searching handlers
```

<a id="sym-1504310"></a>

## FHttpModule::HandleHTTPCommand

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 49 · prototype

```
bool FHttpModule::HandleHTTPCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503652)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1504311"></a>

## FHttpModule::Get

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 59 · prototype

```
FHttpModule & FHttpModule::Get()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503655)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-1504312"></a>

## FHttpModule::UpdateConfigs

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 64 · prototype

```
void FHttpModule::UpdateConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503646)

Комментарий исходника

```
Update all config-based values
```

<a id="sym-1504313"></a>

## FHttpModule::CreateRequest

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 71 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FHttpModule::CreateRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503656)

Комментарий исходника

```
Instantiates a new Http request for the current platform

@return new Http request instance
```

<a id="sym-1504314"></a>

## FHttpModule::GetHttpManager

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 78 · function

```
FHttpManager & FHttpModule::GetHttpManager()
```

Границы Ctags · строки 78–82

```
80 Вызывает check(HttpManager != NULL)
81 Возвращает *HttpManager
```

<a id="sym-1504315"></a>

## FHttpModule::GetHttpTotalTimeout

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 87 · function

```
float FHttpModule::GetHttpTotalTimeout() const
```

AST · строки 87–90

```
89 Возвращает HttpTotalTimeout
```

<a id="sym-1504316"></a>

## FHttpModule::GetHttpConnectionTimeout

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 95 · function

```
float FHttpModule::GetHttpConnectionTimeout() const
```

AST · строки 95–98

```
97 Возвращает HttpConnectionTimeout
```

<a id="sym-1504317"></a>

## FHttpModule::GetHttpActivityTimeout

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 103 · function

```
float FHttpModule::GetHttpActivityTimeout() const
```

AST · строки 103–106

```
105 Возвращает HttpActivityTimeout
```

<a id="sym-1504318"></a>

## FHttpModule::GetHttpMaxConnectionsPerServer

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 111 · function

```
int32 FHttpModule::GetHttpMaxConnectionsPerServer() const
```

AST · строки 111–114

```
113 Возвращает HttpMaxConnectionsPerServer
```

<a id="sym-1504319"></a>

## FHttpModule::GetMaxReadBufferSize

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 119 · function

```
int32 FHttpModule::GetMaxReadBufferSize() const
```

AST · строки 119–122

```
121 Возвращает MaxReadBufferSize
```

<a id="sym-1504320"></a>

## FHttpModule::SetMaxReadBufferSize

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 128 · function

```
void FHttpModule::SetMaxReadBufferSize(int32 SizeInBytes)
```

Выполняет присваивание MaxReadBufferSize из SizeInBytes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в MaxReadBufferSize значение SizeInBytes
```

<a id="sym-1504321"></a>

## FHttpModule::IsHttpEnabled

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 136 · function

```
bool FHttpModule::IsHttpEnabled() const
```

AST · строки 136–139

```
138 Возвращает bEnableHttp
```

<a id="sym-1504322"></a>

## FHttpModule::ToggleNullHttp

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 144 · function

```
void FHttpModule::ToggleNullHttp(bool bEnabled)
```

Выполняет присваивание bUseNullHttp из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в bUseNullHttp значение bEnabled
```

<a id="sym-1504323"></a>

## FHttpModule::IsNullHttpEnabled

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 152 · function

```
bool FHttpModule::IsNullHttpEnabled() const
```

AST · строки 152–155

```
154 Возвращает bUseNullHttp
```

<a id="sym-1504324"></a>

## FHttpModule::GetHttpDelayTime

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 160 · function

```
float FHttpModule::GetHttpDelayTime() const
```

AST · строки 160–163

```
162 Возвращает HttpDelayTime
```

<a id="sym-1504325"></a>

## FHttpModule::SetHttpDelayTime

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 168 · function

```
void FHttpModule::SetHttpDelayTime(float InHttpDelayTime)
```

Выполняет присваивание HttpDelayTime из InHttpDelayTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в HttpDelayTime значение InHttpDelayTime
```

<a id="sym-1504326"></a>

## FHttpModule::GetHttpThreadActiveFrameTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 176 · function

```
float FHttpModule::GetHttpThreadActiveFrameTimeInSeconds() const
```

AST · строки 176–179

```
178 Возвращает HttpThreadActiveFrameTimeInSeconds
```

<a id="sym-1504327"></a>

## FHttpModule::SetHttpThreadActiveFrameTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 184 · function

```
void FHttpModule::SetHttpThreadActiveFrameTimeInSeconds(float InHttpThreadActiveFrameTimeInSeconds)
```

Выполняет присваивание HttpThreadActiveFrameTimeInSeconds из InHttpThreadActiveFrameTimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в HttpThreadActiveFrameTimeInSeconds значение InHttpThreadActiveFrameTimeInSeconds
```

<a id="sym-1504328"></a>

## FHttpModule::GetHttpThreadActiveMinimumSleepTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 192 · function

```
float FHttpModule::GetHttpThreadActiveMinimumSleepTimeInSeconds() const
```

AST · строки 192–195

```
194 Возвращает HttpThreadActiveMinimumSleepTimeInSeconds
```

<a id="sym-1504329"></a>

## FHttpModule::SetHttpThreadActiveMinimumSleepTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 200 · function

```
void FHttpModule::SetHttpThreadActiveMinimumSleepTimeInSeconds(float InHttpThreadActiveMinimumSleepTimeInSeconds)
```

Выполняет присваивание HttpThreadActiveMinimumSleepTimeInSeconds из InHttpThreadActiveMinimumSleepTimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в HttpThreadActiveMinimumSleepTimeInSeconds значение InHttpThreadActiveMinimumSleepTimeInSeconds
```

<a id="sym-1504330"></a>

## FHttpModule::GetHttpThreadIdleFrameTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 208 · function

```
float FHttpModule::GetHttpThreadIdleFrameTimeInSeconds() const
```

AST · строки 208–211

```
210 Возвращает HttpThreadIdleFrameTimeInSeconds
```

<a id="sym-1504331"></a>

## FHttpModule::SetHttpThreadIdleFrameTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 216 · function

```
void FHttpModule::SetHttpThreadIdleFrameTimeInSeconds(float InHttpThreadIdleFrameTimeInSeconds)
```

Выполняет присваивание HttpThreadIdleFrameTimeInSeconds из InHttpThreadIdleFrameTimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в HttpThreadIdleFrameTimeInSeconds значение InHttpThreadIdleFrameTimeInSeconds
```

<a id="sym-1504332"></a>

## FHttpModule::GetHttpThreadIdleMinimumSleepTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 224 · function

```
float FHttpModule::GetHttpThreadIdleMinimumSleepTimeInSeconds() const
```

AST · строки 224–227

```
226 Возвращает HttpThreadIdleMinimumSleepTimeInSeconds
```

<a id="sym-1504333"></a>

## FHttpModule::SetHttpThreadIdleMinimumSleepTimeInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 232 · function

```
void FHttpModule::SetHttpThreadIdleMinimumSleepTimeInSeconds(float InHttpThreadIdleMinimumSleepTimeInSeconds)
```

Выполняет присваивание HttpThreadIdleMinimumSleepTimeInSeconds из InHttpThreadIdleMinimumSleepTimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в HttpThreadIdleMinimumSleepTimeInSeconds значение InHttpThreadIdleMinimumSleepTimeInSeconds
```

<a id="sym-1504334"></a>

## FHttpModule::GetHttpEventLoopThreadTickIntervalInSeconds

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 240 · function

```
float FHttpModule::GetHttpEventLoopThreadTickIntervalInSeconds() const
```

AST · строки 240–243

```
242 Возвращает HttpEventLoopThreadTickIntervalInSeconds
```

<a id="sym-1504335"></a>

## FHttpModule::GetDefaultHeaders

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 249 · function

```
const TMap<FString,FString> & FHttpModule::GetDefaultHeaders() const
```

Границы Ctags · строки 249–249

```
249 Возвращает DefaultHeaders
```

<a id="sym-1504336"></a>

## FHttpModule::AddDefaultHeader

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 257 · function

```
void FHttpModule::AddDefaultHeader(const FString & HeaderName,const FString & HeaderValue)
```

Передаёт управление DefaultHeaders.Emplace с аргументами HeaderName, HeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 257–257

```
257 Вызывает DefaultHeaders.Emplace(HeaderName, HeaderValue)
```

<a id="sym-1504337"></a>

## FHttpModule::GetProxyAddress

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 262 · function

```
const FString & FHttpModule::GetProxyAddress() const
```

Границы Ctags · строки 262–265

```
264 Возвращает ProxyAddress
```

<a id="sym-1504338"></a>

## FHttpModule::SetProxyAddress

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 271 · function

```
void FHttpModule::SetProxyAddress(const FString & InProxyAddress)
```

Выполняет присваивание ProxyAddress из InProxyAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в ProxyAddress значение InProxyAddress
```

<a id="sym-1504339"></a>

## FHttpModule::GetHttpNoProxy

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 279 · function

```
const FString & FHttpModule::GetHttpNoProxy() const
```

Границы Ctags · строки 279–282

```
281 Возвращает HttpNoProxy
```

<a id="sym-1504340"></a>

## FHttpModule::SupportsDynamicProxy

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 288 · function

```
bool FHttpModule::SupportsDynamicProxy() const
```

AST · строки 288–291

```
290 Возвращает bSupportsDynamicProxy
```

<a id="sym-1504341"></a>

## FHttpModule::StartupModule

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 299 · prototype

```
void FHttpModule::StartupModule()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503647)

Комментарий исходника

```
Called when Http module is loaded
load dependant modules
```

<a id="sym-1504342"></a>

## FHttpModule::PostLoadCallback

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 305 · prototype

```
void FHttpModule::PostLoadCallback()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503648)

Комментарий исходника

```
Called after Http module is loaded
Initialize platform specific parts of Http handling
```

<a id="sym-1504343"></a>

## FHttpModule::PreUnloadCallback

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 311 · prototype

```
void FHttpModule::PreUnloadCallback()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503649)

Комментарий исходника

```
Called before Http module is unloaded
Shutdown platform specific parts of Http handling
```

<a id="sym-1504344"></a>

## FHttpModule::ShutdownModule

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 316 · prototype

```
void FHttpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503650)

Комментарий исходника

```
Called when Http module is unloaded
```

<a id="sym-1504345"></a>

## FHttpModule::OnConfigSectionsChanged

Source/Runtime/Online/HTTP/Public/HttpModule.h, строка 330 · prototype

```
void FHttpModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503651)

Комментарий исходника

```
Delegate for config file changes.
```

<a id="sym-1504346"></a>

## FHttpRequestAdapterBase::FHttpRequestAdapterBase

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 16 · prototype

```
FHttpRequestAdapterBase::FHttpRequestAdapterBase(const TSharedRef<IHttpRequest> & InHttpRequest)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503657)

<a id="sym-1504347"></a>

## FHttpRequestAdapterBase::~FHttpRequestAdapterBase

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 17 · prototype

```
FHttpRequestAdapterBase::~FHttpRequestAdapterBase()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503658)

<a id="sym-1504348"></a>

## FHttpRequestAdapterBase::GetURL

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 20 · prototype

```
const FString & FHttpRequestAdapterBase::GetURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503659)

Комментарий исходника

```
IHttpRequest interface
```

<a id="sym-1504349"></a>

## FHttpRequestAdapterBase::GetURLParameter

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 21 · prototype

```
FString FHttpRequestAdapterBase::GetURLParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503660)

<a id="sym-1504350"></a>

## FHttpRequestAdapterBase::GetHeader

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 22 · prototype

```
FString FHttpRequestAdapterBase::GetHeader(const FString & HeaderName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503661)

<a id="sym-1504351"></a>

## FHttpRequestAdapterBase::GetAllHeaders

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 23 · prototype

```
TArray<FString> FHttpRequestAdapterBase::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503662)

<a id="sym-1504352"></a>

## FHttpRequestAdapterBase::GetContentType

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 24 · prototype

```
FString FHttpRequestAdapterBase::GetContentType() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503663)

<a id="sym-1504353"></a>

## FHttpRequestAdapterBase::GetContentLength

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 25 · prototype

```
uint64 FHttpRequestAdapterBase::GetContentLength() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503664)

<a id="sym-1504354"></a>

## FHttpRequestAdapterBase::GetContent

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 26 · prototype

```
const TArray<uint8> & FHttpRequestAdapterBase::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503665)

<a id="sym-1504355"></a>

## FHttpRequestAdapterBase::GetVerb

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 27 · prototype

```
FString FHttpRequestAdapterBase::GetVerb() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503666)

<a id="sym-1504356"></a>

## FHttpRequestAdapterBase::GetOption

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 28 · prototype

```
FString FHttpRequestAdapterBase::GetOption(const FName Option) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503667)

<a id="sym-1504357"></a>

## FHttpRequestAdapterBase::SetVerb

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 29 · prototype

```
void FHttpRequestAdapterBase::SetVerb(const FString & Verb)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503668)

<a id="sym-1504358"></a>

## FHttpRequestAdapterBase::SetURL

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 30 · prototype

```
void FHttpRequestAdapterBase::SetURL(const FString & URL)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503669)

<a id="sym-1504359"></a>

## FHttpRequestAdapterBase::SetOption

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 31 · prototype

```
void FHttpRequestAdapterBase::SetOption(const FName Option,const FString & OptionValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503670)

<a id="sym-1504360"></a>

## FHttpRequestAdapterBase::SetContent

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 32 · prototype

```
void FHttpRequestAdapterBase::SetContent(const TArray<uint8> & ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503671)

<a id="sym-1504361"></a>

## FHttpRequestAdapterBase::SetContent

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 33 · prototype

```
void FHttpRequestAdapterBase::SetContent(TArray<uint8> && ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503672)

<a id="sym-1504362"></a>

## FHttpRequestAdapterBase::SetContentAsString

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 34 · prototype

```
void FHttpRequestAdapterBase::SetContentAsString(const FString & ContentString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503673)

<a id="sym-1504363"></a>

## FHttpRequestAdapterBase::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 35 · prototype

```
bool FHttpRequestAdapterBase::SetContentAsStreamedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503674)

<a id="sym-1504364"></a>

## FHttpRequestAdapterBase::SetContentFromStream

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 36 · prototype

```
bool FHttpRequestAdapterBase::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503675)

<a id="sym-1504365"></a>

## FHttpRequestAdapterBase::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 37 · prototype

```
bool FHttpRequestAdapterBase::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503676)

<a id="sym-1504366"></a>

## FHttpRequestAdapterBase::SetHeader

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 38 · prototype

```
void FHttpRequestAdapterBase::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503677)

<a id="sym-1504367"></a>

## FHttpRequestAdapterBase::AppendToHeader

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 39 · prototype

```
void FHttpRequestAdapterBase::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503678)

<a id="sym-1504368"></a>

## FHttpRequestAdapterBase::SetTimeout

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 40 · prototype

```
void FHttpRequestAdapterBase::SetTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503679)

<a id="sym-1504369"></a>

## FHttpRequestAdapterBase::ClearTimeout

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 41 · prototype

```
void FHttpRequestAdapterBase::ClearTimeout()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503680)

<a id="sym-1504370"></a>

## FHttpRequestAdapterBase::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 42 · prototype

```
void FHttpRequestAdapterBase::ResetTimeoutStatus()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503681)

<a id="sym-1504371"></a>

## FHttpRequestAdapterBase::GetTimeout

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 43 · prototype

```
TOptional<float> FHttpRequestAdapterBase::GetTimeout() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503682)

<a id="sym-1504372"></a>

## FHttpRequestAdapterBase::SetActivityTimeout

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 44 · prototype

```
void FHttpRequestAdapterBase::SetActivityTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503683)

<a id="sym-1504373"></a>

## FHttpRequestAdapterBase::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 45 · prototype

```
void FHttpRequestAdapterBase::ProcessRequestUntilComplete()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503684)

<a id="sym-1504374"></a>

## FHttpRequestAdapterBase::GetResponse

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 46 · prototype

```
const FHttpResponsePtr FHttpRequestAdapterBase::GetResponse() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503685)

<a id="sym-1504375"></a>

## FHttpRequestAdapterBase::GetElapsedTime

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 47 · prototype

```
float FHttpRequestAdapterBase::GetElapsedTime() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503686)

<a id="sym-1504376"></a>

## FHttpRequestAdapterBase::GetStatus

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 48 · prototype

```
EHttpRequestStatus::Type FHttpRequestAdapterBase::GetStatus() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503687)

<a id="sym-1504377"></a>

## FHttpRequestAdapterBase::GetFailureReason

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 49 · prototype

```
EHttpFailureReason FHttpRequestAdapterBase::GetFailureReason() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503688)

<a id="sym-1504378"></a>

## FHttpRequestAdapterBase::GetEffectiveURL

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 50 · prototype

```
const FString & FHttpRequestAdapterBase::GetEffectiveURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503689)

<a id="sym-1504379"></a>

## FHttpRequestAdapterBase::Tick

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 51 · prototype

```
void FHttpRequestAdapterBase::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503690)

<a id="sym-1504380"></a>

## FHttpRequestAdapterBase::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 52 · prototype

```
void FHttpRequestAdapterBase::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503691)

<a id="sym-1504381"></a>

## FHttpRequestAdapterBase::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 53 · prototype

```
EHttpRequestDelegateThreadPolicy FHttpRequestAdapterBase::GetDelegateThreadPolicy() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503692)

<a id="sym-1504382"></a>

## FHttpRequestAdapterBase::SetPriority

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 54 · prototype

```
void FHttpRequestAdapterBase::SetPriority(EHttpRequestPriority InPriority)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503693)

<a id="sym-1504383"></a>

## FHttpRequestAdapterBase::GetPriority

Source/Runtime/Online/HTTP/Public/HttpRequestAdapter.h, строка 55 · prototype

```
EHttpRequestPriority FHttpRequestAdapterBase::GetPriority() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503694)

<a id="sym-1504384"></a>

## FHttpRetrySystem::RetryLimitCount

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 30 · function

```
RetryLimitCountType FHttpRetrySystem::RetryLimitCount(uint32 Value)
```

AST · строки 30–30

```
30 Возвращает Value
```

<a id="sym-1504385"></a>

## FHttpRetrySystem::RetryTimeoutRelativeSeconds

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 31 · function

```
RetryTimeoutRelativeSecondsType FHttpRetrySystem::RetryTimeoutRelativeSeconds(double Value)
```

AST · строки 31–31

```
31 Возвращает Value
```

<a id="sym-1504386"></a>

## FHttpRetrySystem::TZero

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 34 · prototype

```
IntrinsicType FHttpRetrySystem::TZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1504387"></a>

## FHttpRetrySystem::TZero

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 36 · function

```
float FHttpRetrySystem::TZero()
```

AST · строки 36–36

```
36 Возвращает 0.0f
```

<a id="sym-1504388"></a>

## FHttpRetrySystem::TZero

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 37 · function

```
RetryLimitCountType FHttpRetrySystem::TZero()
```

Возвращает результат RetryLimitCount с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает RetryLimitCount(0)
```

<a id="sym-1504389"></a>

## FHttpRetrySystem::TZero

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 38 · function

```
RetryTimeoutRelativeSecondsType FHttpRetrySystem::TZero()
```

Возвращает результат RetryTimeoutRelativeSeconds с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает RetryTimeoutRelativeSeconds(0.0)
```

<a id="sym-1504390"></a>

## FHttpRetrySystem::FRetryDomains::FRetryDomains

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 48 · function

```
FHttpRetrySystem::FRetryDomains::FRetryDomains(TArray<FString> && InDomains)
```

AST · строки 48–51

```
49 Инициализирует — : Domains(MoveTemp(InDomains)) , ActiveIndex(0)
51 Пустое тело функции.
```

<a id="sym-1504391"></a>

## FHttpRetrySystem::FRetryDomains::FRetryDomains

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 53 · function

```
FHttpRetrySystem::FRetryDomains::FRetryDomains(TArray<FString> && InDomains,const int32 InActiveIndex,const FString & InConfigSection,const FString & InConfigKeyName)
```

AST · строки 53–58

```
54 Инициализирует — : Domains(MoveTemp(InDomains)) , ActiveIndex(InActiveIndex) , ConfigSection(InConfigSection) , ConfigKeyName(InConfigKeyName)
58 Пустое тело функции.
```

<a id="sym-1504392"></a>

## FHttpRetrySystem::FExponentialBackoffCurve::IsValid

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 96 · prototype

```
bool FHttpRetrySystem::FExponentialBackoffCurve::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1504393"></a>

## FHttpRetrySystem::FExponentialBackoffCurve::Compute

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 97 · prototype

```
float FHttpRetrySystem::FExponentialBackoffCurve::Compute(uint32 RetryNumber) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1504394"></a>

## FHttpRetrySystem::ReadThrottledTimeFromResponseInSeconds

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 106 · prototype

```
TOptional<double> FHttpRetrySystem::ReadThrottledTimeFromResponseInSeconds(FHttpResponsePtr Response)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503696)

Комментарий исходника

```
Read the number of seconds a HTTP request is throttled for from the response
@param Response the HTTP response to read the value from
@return If found, the number of seconds the request is rate limited for.  If not found, an unset TOptional
```

<a id="sym-1504395"></a>

## FHttpRetrySystem::FRequest::ProcessRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 135 · prototype

```
bool FHttpRetrySystem::FRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503701)

Комментарий исходника

```
IHttpRequest interface
```

<a id="sym-1504396"></a>

## FHttpRetrySystem::FRequest::CancelRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 136 · prototype

```
void FHttpRetrySystem::FRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503704)

<a id="sym-1504397"></a>

## FHttpRetrySystem::FRequest::GetRetryStatus

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 139 · function

```
EStatus::Type FHttpRetrySystem::FRequest::GetRetryStatus() const
```

AST · строки 139–139

```
139 Возвращает RetryStatus
```

<a id="sym-1504398"></a>

## FHttpRetrySystem::FRequest::FRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 144 · prototype

```
FHttpRetrySystem::FRequest::FRequest(TSharedRef<FManager,ESPMode::ThreadSafe> InManager,const TSharedRef<IHttpRequest,ESPMode::ThreadSafe> & HttpRequest,const FRetryLimitCountSetting & InRetryLimitCountOverride=FRetryLimitCountSetting (),const FRetryTimeoutRelativeSecondsSetting & InRetryTimeoutRelativeSecondsOverride=FRetryTimeoutRelativeSecondsSetting (),const FRetryResponseCodes & InRetryResponseCodes=FRetryResponseCodes (),const FRetryVerbs & InRetryVerbs=FRetryVerbs (),const FRetryDomainsPtr & InRetryDomains=FRetryDomainsPtr (),const FRetryLimitCountSetting & InRetryLimitCountForConnectionErrorOverride=FRetryLimitCountSetting (),const FExponentialBackoffCurve & InExponentialBackoffCurve=FExponentialBackoffCurve ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1504399"></a>

## FHttpRetrySystem::FRequest::HttpOnRequestProgress

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 156 · prototype

```
void FHttpRetrySystem::FRequest::HttpOnRequestProgress(FHttpRequestPtr InHttpRequest,uint64 BytesSent,uint64 BytesRcv)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503705)

<a id="sym-1504400"></a>

## FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 157 · prototype

```
void FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503706)

<a id="sym-1504401"></a>

## FHttpRetrySystem::FRequest::HttpOnStatusCodeReceived

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 158 · prototype

```
void FHttpRetrySystem::FRequest::HttpOnStatusCodeReceived(FHttpRequestPtr Request,int32 StatusCode)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503708)

<a id="sym-1504402"></a>

## FHttpRetrySystem::FRequest::HttpOnHeaderReceived

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 159 · prototype

```
void FHttpRetrySystem::FRequest::HttpOnHeaderReceived(FHttpRequestPtr Request,const FString & HeaderName,const FString & NewHeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503709)

<a id="sym-1504403"></a>

## FHttpRetrySystem::FRequest::SetUrlFromRetryDomains

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 162 · prototype

```
void FHttpRetrySystem::FRequest::SetUrlFromRetryDomains()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503702)

Комментарий исходника

```
Update our HTTP request's URL's domain from our RetryDomains
```

<a id="sym-1504404"></a>

## FHttpRetrySystem::FRequest::MoveToNextRetryDomain

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 164 · prototype

```
void FHttpRetrySystem::FRequest::MoveToNextRetryDomain()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503703)

Комментарий исходника

```
Move to the next retry domain from our RetryDomains
```

<a id="sym-1504405"></a>

## FHttpRetrySystem::FRequest::BindAdaptorDelegates

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 166 · prototype

```
void FHttpRetrySystem::FRequest::BindAdaptorDelegates()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503700)

<a id="sym-1504406"></a>

## FHttpRetrySystem::FManager::FManager

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 201 · prototype

```
FHttpRetrySystem::FManager::FManager(const FRetryLimitCountSetting & InRetryLimitCountDefault,const FRetryTimeoutRelativeSecondsSetting & InRetryTimeoutRelativeSecondsDefault,const FRetryLimitCountSetting & InRetryLimitCountForConnectionErrorDefault=FRetryLimitCountSetting ())
```

[Разбор связанной реализации](symbols-1504.md#sym-1503710)

Комментарий исходника

```
FManager
```

<a id="sym-1504407"></a>

## FHttpRetrySystem::FManager::CreateRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 210 · prototype

```
TSharedRef<class FHttpRetrySystem::FRequest,ESPMode::ThreadSafe> FHttpRetrySystem::FManager::CreateRequest(const FRetryLimitCountSetting & InRetryLimitCountOverride=FRetryLimitCountSetting (),const FRetryTimeoutRelativeSecondsSetting & InRetryTimeoutRelativeSecondsOverride=FRetryTimeoutRelativeSecondsSetting (),const FRetryResponseCodes & InRetryResponseCodes=FRetryResponseCodes (),const FRetryVerbs & InRetryVerbs=FRetryVerbs (),const FRetryDomainsPtr & InRetryDomains=FRetryDomainsPtr (),const FRetryLimitCountSetting & InRetryLimitCountForConnectionErrorOverride=FRetryLimitCountSetting (),const FExponentialBackoffCurve & InExponentialBackoffCurve=FExponentialBackoffCurve ())
```

[Разбор связанной реализации](symbols-1504.md#sym-1503712)

Комментарий исходника

```
Create a new http request with retries
```

<a id="sym-1504408"></a>

## FHttpRetrySystem::FManager::~FManager

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 220 · prototype

```
FHttpRetrySystem::FManager::~FManager()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503711)

<a id="sym-1504409"></a>

## FHttpRetrySystem::FManager::SetRandomFailureRate

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 222 · function

```
void FHttpRetrySystem::FManager::SetRandomFailureRate(float Value)
```

AST · строки 222–222

```
222 Записывает в RandomFailureRate значение FRandomFailureRateSetting(Value)
```

<a id="sym-1504410"></a>

## FHttpRetrySystem::FManager::SetDefaultRetryLimit

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 223 · function

```
void FHttpRetrySystem::FManager::SetDefaultRetryLimit(uint32 Value)
```

AST · строки 223–223

```
223 Записывает в RetryLimitCountDefault значение FRetryLimitCountSetting(Value)
```

<a id="sym-1504411"></a>

## FHttpRetrySystem::FManager::BlockUntilFlushed

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 226 · prototype

```
void FHttpRetrySystem::FManager::BlockUntilFlushed(float TimeoutSec)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503730)

Комментарий исходника

```
@return Block the current process until all requests are flushed, or timeout has elapsed
```

<a id="sym-1504412"></a>

## FHttpRetrySystem::FManager::FHttpRetryRequestEntry::FHttpRetryRequestEntry

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 233 · prototype

```
FHttpRetrySystem::FManager::FHttpRetryRequestEntry::FHttpRetryRequestEntry(TSharedRef<FRequest,ESPMode::ThreadSafe> & InRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504413"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::FHttpLogVerbosityTracker

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 246 · prototype

```
FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::FHttpLogVerbosityTracker()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503732)

<a id="sym-1504414"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::~FHttpLogVerbosityTracker

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 247 · prototype

```
FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::~FHttpLogVerbosityTracker()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503733)

<a id="sym-1504415"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::IncrementRetriedRequests

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 250 · prototype

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::IncrementRetriedRequests()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503734)

Комментарий исходника

```
Mark that a request is being retried
```

<a id="sym-1504416"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::DecrementRetriedRequests

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 252 · prototype

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::DecrementRetriedRequests()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503735)

Комментарий исходника

```
Mark that a retried request is no longer being retried
```

<a id="sym-1504417"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 253 · prototype

```
FHttpLogVerbosityTracker & FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503731)

<a id="sym-1504418"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::UpdateSettingsFromConfig

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 256 · prototype

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::UpdateSettingsFromConfig()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503736)

Комментарий исходника

```
Update settings from config
```

<a id="sym-1504419"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::OnConfigSectionsChanged

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 257 · prototype

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionName)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503737)

<a id="sym-1504420"></a>

## FHttpRetrySystem::FManager::ProcessRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 269 · prototype

```
bool FHttpRetrySystem::FManager::ProcessRequest(TSharedRef<FRequest,ESPMode::ThreadSafe> & HttpRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504421"></a>

## FHttpRetrySystem::FManager::CancelRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 270 · prototype

```
void FHttpRetrySystem::FManager::CancelRequest(TSharedRef<FRequest,ESPMode::ThreadSafe> & HttpRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504422"></a>

## FHttpRetrySystem::FManager::ShouldRetry

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 274 · prototype

```
bool FHttpRetrySystem::FManager::ShouldRetry(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503713)

Комментарий исходника

```
@return true if there is a no formal response to the request
@TODO return true if a variety of 5xx errors are the result of a formal response
```

<a id="sym-1504423"></a>

## FHttpRetrySystem::FManager::CanRetry

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 277 · prototype

```
bool FHttpRetrySystem::FManager::CanRetry(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503717)

Комментарий исходника

```
@return true if retry chances have not been exhausted
```

<a id="sym-1504424"></a>

## FHttpRetrySystem::FManager::HasTimedOut

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 280 · prototype

```
bool FHttpRetrySystem::FManager::HasTimedOut(const FHttpRetryRequestEntry & HttpRetryRequestEntry,const double NowAbsoluteSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503718)

Комментарий исходника

```
@return true if the retry request has timed out
```

<a id="sym-1504425"></a>

## FHttpRetrySystem::FManager::RetryHttpRequest

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 286 · prototype

```
void FHttpRetrySystem::FManager::RetryHttpRequest(FHttpRetryRequestEntry & RequestEntry)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503719)

Комментарий исходника

```
Retry an HTTP request
@param RequestEntry request to retry
```

<a id="sym-1504426"></a>

## FHttpRetrySystem::FManager::RetryHttpRequestWithDelay

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 294 · prototype

```
void FHttpRetrySystem::FManager::RetryHttpRequestWithDelay(FManager::FHttpRetryRequestEntry & RequestEntry,float InDelay,bool bWasSucceeded)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503720)

Комментарий исходника

```
Retry an HTTP request with delay
@param RequestEntry request retry
@param InDelay the delay to wait before retrying
@param bWasSucceeded was the request succeeded before retry
```

<a id="sym-1504427"></a>

## FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 296 · prototype

```
void FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay(FManager::FHttpRetryRequestEntry & RequestEntry,bool bWasSucceeded,float Delay)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503723)

<a id="sym-1504428"></a>

## FHttpRetrySystem::FManager::GetLockoutPeriodSeconds

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 299 · prototype

```
float FHttpRetrySystem::FManager::GetLockoutPeriodSeconds(const FHttpRetryRequestEntry & HttpRetryRequestEntry)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503726)

Комментарий исходника

```
@return number of seconds to lockout for
```

<a id="sym-1504429"></a>

## FHttpRetrySystem::FManager::RetryLimitForConnectionErrorIsSet

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 301 · prototype

```
bool FHttpRetrySystem::FManager::RetryLimitForConnectionErrorIsSet(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503714)

<a id="sym-1504430"></a>

## FHttpRetrySystem::FManager::CanRetryForConnectionError

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 302 · prototype

```
bool FHttpRetrySystem::FManager::CanRetryForConnectionError(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503715)

<a id="sym-1504431"></a>

## FHttpRetrySystem::FManager::CanRetryInGeneral

Source/Runtime/Online/HTTP/Public/HttpRetrySystem.h, строка 303 · prototype

```
bool FHttpRetrySystem::FManager::CanRetryInGeneral(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503716)

<a id="sym-1504432"></a>

## EHttpRequestStatus::ToString

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 25 · function

```
const TCHAR * EHttpRequestStatus::ToString(EHttpRequestStatus::Type EnumVal)
```

AST · строки 25–47

```
27 Выбор ветви — switch (EnumVal)
29   Ветка NotStarted
31     Возвращает TEXT("NotStarted")
33   Ветка Processing
35     Возвращает TEXT("Processing")
37   Ветка Failed
39     Возвращает TEXT("Failed")
41   Ветка Succeeded
43     Возвращает TEXT("Succeeded")
46 Возвращает TEXT("")
```

<a id="sym-1504433"></a>

## EHttpRequestStatus::IsFinished

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 49 · function

```
bool EHttpRequestStatus::IsFinished(const EHttpRequestStatus::Type Value)
```

AST · строки 49–52

```
51 Возвращает Value != NotStarted && Value != Processing
```

<a id="sym-1504434"></a>

## LexToString

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 75 · function

```
const TCHAR * LexToString(EHttpFailureReason HttpFailureReason)
```

AST · строки 75–87

```
77 Выбор ветви — switch (HttpFailureReason)
79   Ветка EHttpFailureReason::None
79     Возвращает TEXT("None")
80   Ветка EHttpFailureReason::ConnectionError
80     Возвращает TEXT("ConnectionError")
81   Ветка EHttpFailureReason::Cancelled
81     Возвращает TEXT("Cancelled")
82   Ветка EHttpFailureReason::TimedOut
82     Возвращает TEXT("TimedOut")
83   Ветка EHttpFailureReason::Other
83     Возвращает TEXT("Other")
84   Ветка EHttpFailureReason::ResponseTooLarge
84     Возвращает TEXT("ResponseTooLarge")
85   Ветка default
85     Вызывает checkNoEntry()
85     Возвращает TEXT("Invalid")
```

<a id="sym-1504435"></a>

## IHttpBase::GetURL

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 100 · prototype

```
const FString & IHttpBase::GetURL() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504436"></a>

## IHttpBase::GetEffectiveURL

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 107 · prototype

```
const FString & IHttpBase::GetEffectiveURL() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504437"></a>

## IHttpBase::GetStatus

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 114 · prototype

```
EHttpRequestStatus::Type IHttpBase::GetStatus() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504438"></a>

## IHttpBase::GetFailureReason

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 121 · prototype

```
EHttpFailureReason IHttpBase::GetFailureReason() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504439"></a>

## IHttpBase::GetURLParameter

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 131 · prototype

```
FString IHttpBase::GetURLParameter(const FString & ParameterName) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504440"></a>

## IHttpBase::GetHeader

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 138 · prototype

```
FString IHttpBase::GetHeader(const FString & HeaderName) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504441"></a>

## IHttpBase::GetAllHeaders

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 145 · prototype

```
TArray<FString> IHttpBase::GetAllHeaders() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504442"></a>

## IHttpBase::GetContentType

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 152 · prototype

```
FString IHttpBase::GetContentType() const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504443"></a>

## IHttpBase::GetContentLength

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 160 · prototype

```
uint64 IHttpBase::GetContentLength() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504444"></a>

## IHttpBase::GetContent

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 167 · prototype

```
const TArray<uint8> & IHttpBase::GetContent() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504445"></a>

## IHttpBase::~IHttpBase

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpBase.h, строка 172 · prototype

```
IHttpBase::~IHttpBase()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1504446"></a>

## FArchiveWithDelegate::FArchiveWithDelegate

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 124 · function

```
FArchiveWithDelegate::FArchiveWithDelegate(FHttpRequestStreamDelegate InStreamDelegate)
```

AST · строки 124–127

```
125 Инициализирует — : StreamDelegate(InStreamDelegate)
126 Пустое тело функции.
```

<a id="sym-1504447"></a>

## FArchiveWithDelegate::Serialize

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 129 · function

```
void FArchiveWithDelegate::Serialize(void * V,int64 Length)
```

AST · строки 129–135

```
131 Если (!StreamDelegate.IsBound() || !StreamDelegate.Execute(V, Length))
133   Вызывает SetError()
```

<a id="sym-1504448"></a>

## LexToString

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 165 · prototype

```
const TCHAR * LexToString(EHttpRequestMode Mode)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503834)

<a id="sym-1504449"></a>

## IHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 180 · prototype

```
FString IHttpRequest::GetVerb() const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504450"></a>

## IHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 190 · prototype

```
void IHttpRequest::SetVerb(const FString & Verb)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504451"></a>

## IHttpRequest::SetURL

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 199 · prototype

```
void IHttpRequest::SetURL(const FString & URL)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504452"></a>

## IHttpRequest::GetOption

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 206 · prototype

```
FString IHttpRequest::GetOption(const FName Option) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504453"></a>

## IHttpRequest::SetOption

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 215 · prototype

```
void IHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504454"></a>

## IHttpRequest::SetContent

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 223 · prototype

```
void IHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504455"></a>

## IHttpRequest::SetContent

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 233 · prototype

```
void IHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504456"></a>

## IHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 240 · prototype

```
void IHttpRequest::SetContentAsString(const FString & ContentString)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504457"></a>

## IHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 248 · prototype

```
bool IHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504458"></a>

## IHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 257 · prototype

```
bool IHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504459"></a>

## IHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 271 · prototype

```
bool IHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504460"></a>

## IHttpRequest::SetResponseBodyReceiveStreamDelegateV2

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 284 · prototype

```
bool IHttpRequest::SetResponseBodyReceiveStreamDelegateV2(FHttpRequestStreamDelegateV2 StreamDelegate)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503837)

Комментарий исходника

```
Sets the delegate to receive the response body. Make sure to handle the cleanup of received data when
failed to process the data(StreamDelegate return false), this http request will fail and quit.

NOTE: Once set, the data will no longer be cached in response, IHttpResponse::GetContent() and
IHttpResponse::GetContentAsString() will return empty result. The delegate will be called from
another thread other than the game thread

@param StreamDelegate - will be used to receive the response body
@return True if the delegate can be used. False otherwise.
```

<a id="sym-1504461"></a>

## IHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 297 · prototype

```
void IHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504462"></a>

## IHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 310 · prototype

```
void IHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504463"></a>

## IHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 318 · prototype

```
void IHttpRequest::SetTimeout(float InTimeoutSecs)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504464"></a>

## IHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 328 · prototype

```
void IHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504465"></a>

## IHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 334 · prototype

```
void IHttpRequest::ClearTimeout()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504466"></a>

## IHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 339 · prototype

```
void IHttpRequest::ResetTimeoutStatus()
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504467"></a>

## IHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 347 · prototype

```
TOptional<float> IHttpRequest::GetTimeout() const
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504468"></a>

## IHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 356 · prototype

```
bool IHttpRequest::ProcessRequest()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504469"></a>

## IHttpRequest::OnProcessRequestComplete

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 361 · prototype

```
FHttpRequestCompleteDelegate & IHttpRequest::OnProcessRequestComplete()
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504470"></a>

## IHttpRequest::OnRequestProgress64

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 366 · prototype

```
FHttpRequestProgressDelegate64 & IHttpRequest::OnRequestProgress64()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504471"></a>

## IHttpRequest::OnRequestWillRetry

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 371 · prototype

```
FHttpRequestWillRetryDelegate & IHttpRequest::OnRequestWillRetry()
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504472"></a>

## IHttpRequest::OnHeaderReceived

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 376 · prototype

```
FHttpRequestHeaderReceivedDelegate & IHttpRequest::OnHeaderReceived()
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504473"></a>

## IHttpRequest::OnStatusCodeReceived

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 381 · prototype

```
FHttpRequestStatusCodeReceivedDelegate & IHttpRequest::OnStatusCodeReceived()
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504474"></a>

## IHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 386 · prototype

```
void IHttpRequest::CancelRequest()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504475"></a>

## IHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 393 · prototype

```
const FHttpResponsePtr IHttpRequest::GetResponse() const
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504476"></a>

## IHttpRequest::Tick

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 400 · prototype

```
void IHttpRequest::Tick(float DeltaSeconds)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504477"></a>

## IHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 407 · prototype

```
float IHttpRequest::GetElapsedTime() const
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504478"></a>

## IHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 419 · prototype

```
void IHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504479"></a>

## IHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 426 · prototype

```
EHttpRequestDelegateThreadPolicy IHttpRequest::GetDelegateThreadPolicy() const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504480"></a>

## IHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 439 · prototype

```
void IHttpRequest::ProcessRequestUntilComplete()
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504481"></a>

## IHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 446 · prototype

```
void IHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504482"></a>

## IHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 453 · prototype

```
EHttpRequestPriority IHttpRequest::GetPriority() const
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504483"></a>

## IHttpRequest::~IHttpRequest

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpRequest.h, строка 458 · prototype

```
IHttpRequest::~IHttpRequest()
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1504484"></a>

## EHttpResponseCodes::ResponseCodeToString

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 25 · function

```
FString EHttpResponseCodes::ResponseCodeToString(Type ResponseCode)
```

AST · строки 25–32

```
27 Выбор ветви — switch (ResponseCode)
29   Операция — #include "IHttpResponseCodes.inl"
31 Возвращает FString::Printf(TEXT("%d"), (int32)(ResponseCode))
```

<a id="sym-1504485"></a>

## EHttpResponseCodes::IsOk

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 38 · function

```
bool EHttpResponseCodes::IsOk(int32 StatusCode)
```

AST · строки 38–41

```
40 Возвращает StatusCode >= Ok && StatusCode <= PartialContent
```

<a id="sym-1504486"></a>

## EHttpResponseCodes::GetResponseCodeAsErrorCode

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 43 · function

```
FString EHttpResponseCodes::GetResponseCodeAsErrorCode(int32 StatusCode)
```

AST · строки 43–46

```
45 Возвращает FString::Printf(TEXT("%s.%s"), ErrorNamespace, *ResponseCodeToString((Type)StatusCode))
```

<a id="sym-1504487"></a>

## EHttpResponseCodes::GetDescription

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 52 · function

```
FText EHttpResponseCodes::GetDescription(EHttpResponseCodes::Type StatusCode)
```

AST · строки 52–104

```
54 Выбор ветви — switch (StatusCode)
56   Ветка EHttpResponseCodes::Continue
56     Возвращает LOCTEXT("HttpResponseCode_100", "Continue")
57   Ветка EHttpResponseCodes::SwitchProtocol
57     Возвращает LOCTEXT("HttpResponseCode_101", "Switching Protocols")
58   Ветка EHttpResponseCodes::Ok
58     Возвращает LOCTEXT("HttpResponseCode_200", "OK")
59   Ветка EHttpResponseCodes::Created
59     Возвращает LOCTEXT("HttpResponseCode_201", "Created")
60   Ветка EHttpResponseCodes::Accepted
60     Возвращает LOCTEXT("HttpResponseCode_202", "Accepted")
61   Ветка EHttpResponseCodes::Partial
61     Возвращает LOCTEXT("HttpResponseCode_203", "Non-Authoritative Information")
62   Ветка EHttpResponseCodes::NoContent
62     Возвращает LOCTEXT("HttpResponseCode_204", "No Content")
63   Ветка EHttpResponseCodes::ResetContent
63     Возвращает LOCTEXT("HttpResponseCode_205", "Reset Content")
64   Ветка EHttpResponseCodes::PartialContent
64     Возвращает LOCTEXT("HttpResponseCode_206", "Partial Content")
66   Ветка EHttpResponseCodes::Ambiguous
66     Возвращает LOCTEXT("HttpResponseCode_300", "Multiple Choices")
67   Ветка EHttpResponseCodes::Moved
67     Возвращает LOCTEXT("HttpResponseCode_301", "Moved Permanently")
68   Ветка EHttpResponseCodes::Redirect
68     Возвращает LOCTEXT("HttpResponseCode_302", "Found/Moved temporarily")
69   Ветка EHttpResponseCodes::RedirectMethod
69     Возвращает LOCTEXT("HttpResponseCode_303", "See Other")
70   Ветка EHttpResponseCodes::NotModified
70     Возвращает LOCTEXT("HttpResponseCode_304", "Not Modified")
71   Ветка EHttpResponseCodes::UseProxy
71     Возвращает LOCTEXT("HttpResponseCode_305", "Use Proxy")
72   Ветка EHttpResponseCodes::RedirectKeepVerb
72     Возвращает LOCTEXT("HttpResponseCode_307", "Temporary Redirect")
74   Ветка EHttpResponseCodes::BadRequest
74     Возвращает LOCTEXT("HttpResponseCode_400", "Bad Request")
75   Ветка EHttpResponseCodes::Denied
75     Возвращает LOCTEXT("HttpResponseCode_401", "Unauthorized")
76   Ветка EHttpResponseCodes::PaymentReq
76     Возвращает LOCTEXT("HttpResponseCode_402", "Payment Required")
77   Ветка EHttpResponseCodes::Forbidden
77     Возвращает LOCTEXT("HttpResponseCode_403", "Forbidden")
78   Ветка EHttpResponseCodes::NotFound
78     Возвращает LOCTEXT("HttpResponseCode_404", "Not Found")
79   Ветка EHttpResponseCodes::BadMethod
79     Возвращает LOCTEXT("HttpResponseCode_405", "Method Not Allowed")
80   Ветка EHttpResponseCodes::NoneAcceptable
80     Возвращает LOCTEXT("HttpResponseCode_406", "Not Acceptable")
81   Ветка EHttpResponseCodes::ProxyAuthReq
81     Возвращает LOCTEXT("HttpResponseCode_407", "Proxy Authentication Required")
82   Ветка EHttpResponseCodes::RequestTimeout
82     Возвращает LOCTEXT("HttpResponseCode_408", "Request Timeout")
83   Ветка EHttpResponseCodes::Conflict
83     Возвращает LOCTEXT("HttpResponseCode_409", "Conflict")
84   Ветка EHttpResponseCodes::Gone
84     Возвращает LOCTEXT("HttpResponseCode_410", "Gone")
85   Ветка EHttpResponseCodes::LengthRequired
85     Возвращает LOCTEXT("HttpResponseCode_411", "Length Required")
86   Ветка EHttpResponseCodes::PrecondFailed
86     Возвращает LOCTEXT("HttpResponseCode_412", "Precondition Failed")
87   Ветка EHttpResponseCodes::RequestTooLarge
87     Возвращает LOCTEXT("HttpResponseCode_413", "Payload Too Large")
88   Ветка EHttpResponseCodes::UriTooLong
88     Возвращает LOCTEXT("HttpResponseCode_414", "URI Too Long")
89   Ветка EHttpResponseCodes::UnsupportedMedia
89     Возвращает LOCTEXT("HttpResponseCode_415", "Unsupported Media Type")
90   Ветка EHttpResponseCodes::TooManyRequests
90     Возвращает LOCTEXT("HttpResponseCode_429", "Too Many Requests")
91   Ветка EHttpResponseCodes::RetryWith
91     Возвращает LOCTEXT("HttpResponseCode_449", "Retry With")
93   Ветка EHttpResponseCodes::ServerError
93     Возвращает LOCTEXT("HttpResponseCode_500", "Internal Server Error")
94   Ветка EHttpResponseCodes::NotSupported
94     Возвращает LOCTEXT("HttpResponseCode_501", "Not Implemented")
95   Ветка EHttpResponseCodes::BadGateway
95     Возвращает LOCTEXT("HttpResponseCode_502", "Bad Gateway")
96   Ветка EHttpResponseCodes::ServiceUnavail
96     Возвращает LOCTEXT("HttpResponseCode_503", "Service Unavailable")
97   Ветка EHttpResponseCodes::GatewayTimeout
97     Возвращает LOCTEXT("HttpResponseCode_504", "Gateway Timeout")
98   Ветка EHttpResponseCodes::VersionNotSup
98     Возвращает LOCTEXT("HttpResponseCode_505", "HTTP Version Not Supported")
100   Ветка EHttpResponseCodes::Unknown
101   Ветка default
102     Возвращает LOCTEXT("HttpResponseCode_0", "Unknown")
```

<a id="sym-1504488"></a>

## IHttpResponse::TakeContent

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 118 · prototype

```
TArray<uint8> IHttpResponse::TakeContent()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504489"></a>

## IHttpResponse::GetResponseCode

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 126 · prototype

```
int32 IHttpResponse::GetResponseCode() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504490"></a>

## IHttpResponse::GetContentAsString

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 133 · prototype

```
FString IHttpResponse::GetContentAsString() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504491"></a>

## IHttpResponse::GetContentAsUtf8StringView

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 141 · prototype

```
FUtf8StringView IHttpResponse::GetContentAsUtf8StringView() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504492"></a>

## IHttpResponse::~IHttpResponse

Source/Runtime/Online/HTTP/Public/Interfaces/IHttpResponse.h, строка 146 · prototype

```
IHttpResponse::~IHttpResponse()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1504493"></a>

## FUnixPlatformHttp::Init

Source/Runtime/Online/HTTP/Public/Unix/UnixPlatformHttp.h, строка 21 · prototype

```
void FUnixPlatformHttp::Init()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504076)

Комментарий исходника

```
Platform initialization step
```

<a id="sym-1504494"></a>

## FUnixPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Public/Unix/UnixPlatformHttp.h, строка 28 · prototype

```
FHttpManager * FUnixPlatformHttp::CreatePlatformHttpManager()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504077)

Комментарий исходника

```
Creates a platform-specific HTTP manager.

@return NULL if default implementation is to be used
```

<a id="sym-1504495"></a>

## FUnixPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Public/Unix/UnixPlatformHttp.h, строка 33 · prototype

```
void FUnixPlatformHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504078)

Комментарий исходника

```
Platform shutdown step
```

<a id="sym-1504496"></a>

## FUnixPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Public/Unix/UnixPlatformHttp.h, строка 40 · prototype

```
IHttpRequest * FUnixPlatformHttp::ConstructRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504079)

Комментарий исходника

```
Creates a new Http request instance for the current platform

@return request object
```

<a id="sym-1504497"></a>

## FWindowsPlatformHttp::Init

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 16 · prototype

```
void FWindowsPlatformHttp::Init()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504155)

Комментарий исходника

```
Platform initialization step.
```

<a id="sym-1504498"></a>

## FWindowsPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 23 · prototype

```
FHttpManager * FWindowsPlatformHttp::CreatePlatformHttpManager()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504157)

Комментарий исходника

```
Creates a platform-specific HTTP manager.

@return nullptr if default implementation is to be used.
```

<a id="sym-1504499"></a>

## FWindowsPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 26 · prototype

```
void FWindowsPlatformHttp::Shutdown()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504156)

Комментарий исходника

```
Platform shutdown step.
```

<a id="sym-1504500"></a>

## FWindowsPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 33 · prototype

```
IHttpRequest * FWindowsPlatformHttp::ConstructRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504158)

Комментарий исходника

```
Creates a new HTTP request instance for the current platform.

@return The request object.
```

<a id="sym-1504501"></a>

## FWindowsPlatformHttp::GetMimeType

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 38 · prototype

```
FString FWindowsPlatformHttp::GetMimeType(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504159)

Комментарий исходника

```
@return the mime type for the file.
```

<a id="sym-1504502"></a>

## FWindowsPlatformHttp::GetConfiguredProxyAddress

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 45 · prototype

```
FString FWindowsPlatformHttp::GetConfiguredProxyAddress()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504162)

Комментарий исходника

```
Get the proxy address from the highest-priority available source:
command-line (-httpproxy=), INI ([HTTP] HttpProxyAddress), or OS proxy settings.
It's to ensure FWindowsPlatformHttp::GetOperatingSystemProxyAddress() is called.
```

<a id="sym-1504503"></a>

## FWindowsPlatformHttp::GetOperatingSystemProxyAddress

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 52 · prototype

```
TOptional<FString> FWindowsPlatformHttp::GetOperatingSystemProxyAddress()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504160)

Комментарий исходника

```
Get the proxy address specified by the operating system

@return optional FString: If unset: we are unable to get information from the operating system. If set: the proxy address set by the operating system (may be blank)
```

<a id="sym-1504504"></a>

## FWindowsPlatformHttp::IsOperatingSystemProxyInformationSupported

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 61 · prototype

```
bool FWindowsPlatformHttp::IsOperatingSystemProxyInformationSupported()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504161)

Комментарий исходника

```
Check if getting proxy information from the current operating system is supported
Useful for "Network Settings" type pages.  GetProxyAddress may return an empty or populated string but that does not imply
the operating system does or does not support proxies (or that it has been implemented here)

@return true if we are able to get proxy information from the current operating system, false if not
```

<a id="sym-1504505"></a>

## FWindowsPlatformHttp::VerifyPeerSslCertificate

Source/Runtime/Online/HTTP/Public/Windows/WindowsPlatformHttp.h, строка 68 · prototype

```
bool FWindowsPlatformHttp::VerifyPeerSslCertificate(bool verify)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504163)

Комментарий исходника

```
Verify Peer Ssl Certificate

@return optional bool: the previous value
```

<a id="sym-1504506"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 19 · function

```
DEFINE_LOG_CATEGORY(LogHttpConnection)
```

Границы Ctags · строки 19–32

```
29 Вызывает check(nullptr != Socket)
31 Записывает в Config значение FHttpServerConfig::GetConnectionConfig()
```

<a id="sym-1504507"></a>

## FHttpConnection::~FHttpConnection

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 34 · function

```
FHttpConnection::~FHttpConnection()
```

Передаёт управление check с аргументами nullptr == Socket. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает check(nullptr == Socket)
```

<a id="sym-1504508"></a>

## FHttpConnection::Tick

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 39 · function

```
void FHttpConnection::Tick(float DeltaTime)
```

AST · строки 39–81

```
41 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_Tick)
42 Объявляет — const float AwaitReadTimeout = bKeepAlive ? ConnectionKeepAliveTimeout : ConnectionTimeout;
45 Выбор ветви — switch (State)
47   Ветка EHttpConnectionState::AwaitingRead
48     Если (ReadContext.GetElapsedIdleTime() > AwaitReadTimeout || ReadContext.GetSecondsWaitingForReadableSocket() > AwaitReadTimeout)
50       Вызывает Destroy(EConnectionDestroyReason::AwaitReadTimeout)
51       Завершает вызов без значения
53     Вызывает BeginRead(DeltaTime)
54     Выходит из ближайшего цикла или switch — break;
56   Ветка EHttpConnectionState::Reading
57     Если (ReadContext.GetElapsedIdleTime() > ConnectionTimeout)
59       Вызывает Destroy(EConnectionDestroyReason::ReadTimeout)
60       Завершает вызов без значения
62     Вызывает ContinueRead(DeltaTime)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка EHttpConnectionState::AwaitingProcessing
66     Выходит из ближайшего цикла или switch — break;
68   Ветка EHttpConnectionState::Writing
69     Если (WriteContext.GetElapsedIdleTime() > ConnectionTimeout)
71       Вызывает Destroy(EConnectionDestroyReason::WriteTimeout)
72       Завершает вызов без значения
74     Вызывает ContinueWrite(DeltaTime)
75     Выходит из ближайшего цикла или switch — break;
77   Ветка EHttpConnectionState::Destroyed
78     Вызывает ensure(false)
79     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504509"></a>

## FHttpConnection::ChangeState

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 83 · function

```
void FHttpConnection::ChangeState(EHttpConnectionState NewState)
```

AST · строки 83–91

```
85 Вызывает check(EHttpConnectionState::Destroyed != State)
86 Вызывает check(NewState != State)
88 Вызывает UE_LOGF(LogHttpConnection, Verbose, "ChangingState: %d => %d", int(State), int(NewState))
90 Записывает в State значение NewState
```

<a id="sym-1504510"></a>

## FHttpConnection::TransferState

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 93 · function

```
void FHttpConnection::TransferState(EHttpConnectionState CurrentState,EHttpConnectionState NextState)
```

AST · строки 93–98

```
95 Вызывает check(CurrentState == State)
96 Вызывает check(NextState != CurrentState)
97 Вызывает ChangeState(NextState)
```

<a id="sym-1504511"></a>

## FHttpConnection::BeginRead

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 100 · function

```
void FHttpConnection::BeginRead(float DeltaTime)
```

AST · строки 100–133

```
102 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_BeginRead)
103 Объявляет — const FTimespan WaitTime = FTimespan::FromMilliseconds(Config.BeginReadWaitTimeMS);
104 Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, WaitTime))
106   Объявляет — const float SecondsPollingSocketThisFrame = WaitTime.GetTotalSeconds();
108   Объявляет — const float SecondsPollingSocketSinceLastFrame = ReadContext.GetSecondsWaitingForReadableSocket() == 0.f ? SecondsPollingSocketThisFrame : DeltaTime + SecondsPollingSocketThisFrame;
109   Вызывает ReadContext.AddSecondsWaitingForReadableSocket(SecondsPollingSocketSinceLastFrame)
111 Иначе
113   Вызывает UE_LOGF(LogHttpConnection, Verbose, "SecondsWaitingForReadableSocket\t [%d][%u]-%u : %f", OriginPort, ConnectionId, LastRequestNumber, ReadContext.GetSecondsWaitingForReadableSocket())
117   Вызывает ReadContext.ResetSecondsWaitingForReadableSocket()
120   Объявляет — uint32 PendingDataSize = 0;
121   Если (Socket->HasPendingData(PendingDataSize))
123     Вызывает TransferState(EHttpConnectionState::AwaitingRead, EHttpConnectionState::Reading)
124     Операция — LastRequestNumber++
125     Вызывает ReadContext.ResetContext()
126     Вызывает ContinueRead(DeltaTime)
128   Иначе
130     Вызывает ReadContext.AddElapsedIdleTime(DeltaTime)
```

<a id="sym-1504512"></a>

## FHttpConnection::ContinueRead

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 135 · function

```
void FHttpConnection::ContinueRead(float DeltaTime)
```

AST · строки 135–155

```
137 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_ContinueRead)
138 Вызывает check(State == EHttpConnectionState::Reading)
140 Объявляет — auto ReaderState = ReadContext.ReadStream(DeltaTime);
142 Выбор ветви — switch (ReaderState)
144   Ветка EHttpConnectionContextState::Continue
145     Выходит из ближайшего цикла или switch — break;
147   Ветка EHttpConnectionContextState::Done
148     Вызывает CompleteRead(ReadContext.GetRequest())
149     Выходит из ближайшего цикла или switch — break;
151   Ветка EHttpConnectionContextState::Error
152     Вызывает HandleReadError(ReadContext.GetErrorCode(), *ReadContext.GetErrorStr())
153     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504513"></a>

## FHttpConnection::CompleteRead

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 157 · function

```
void FHttpConnection::CompleteRead(const TSharedPtr<FHttpServerRequest> & Request)
```

AST · строки 157–222

```
159 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_CompleteRead)
160 Объявляет — TArray<FString>* ConnectionHeaders = Request->Headers.Find(UE_HTTP_SERVER_HEADER_KEYS_CONNECTION);
161 Если (ConnectionHeaders)
163   Записывает в bKeepAlive значение ResolveKeepAlive(Request->HttpVersion, *ConnectionHeaders)
166 Объявляет — TWeakPtr<FHttpConnection> WeakThisPtr(AsShared());
167 Объявляет — FHttpResultCallback OnProcessingComplete = [WeakThisPtr, OriginPortCapture = OriginPort, ConnectionIdCapture = ConnectionId, LastRequestNumberCapture = LastRequestNumber, ResponseVersionCapture = Request->HttpVersion, bIsHeadRequest = (Request->Verb == EHttpServerRequestVerbs::VERB_HEAD)] (TUniquePtr<FHttpServerResponse>&& Response) { TSharedPtr<FHttpConnection> SharedThisPtr = WeakThisPtr.Pin(); if (SharedThisPtr.IsValid()) { UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest\t [%d][%u]-%u : %u", OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture, int(Response->Code)); // A streaming handler using `MultipleWriteStream | HasAdditionalWrites` may invoke this callback again after the connection has already been torn down by `HandleWriteError` mid-stream. The `WeakThisPtr` still pins during the window before `FHttpListener::RemoveDestroyedConnections` runs, so the only way to detect the disconnect here is the connection state. Drop the response silently. if (EHttpConnectionState::Destroyed == SharedThisPtr->GetState()) { UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest dropped (connection destroyed)\t [%d][%u]-%u : %u", OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture, int(Response->Code)); return; } // Normalise headers up-front so the response is ready to write whether we dispatch now or queue. Response->HttpVersion = ResponseVersionCapture; // HEAD responses must have the same headers as GET but no body if (bIsHeadRequest) { Response->Body.Empty(); } // On-stack reentry while the previous response is still draining (state == `Writing`): // capture into the single-slot pending response and let `CompleteWrite` drain it. if (EHttpConnectionState::Writing == SharedThisPtr->GetState()) { checkf(!SharedThisPtr->PendingResponse, TEXT("FHttpConnection [%d][%u]-%u received a third synchronous OnComplete while a response was already queued."), OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture); SharedThisPtr->PendingResponse = MoveTemp(Response); UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest queued (mid-Writing)\t [%d][%u]-%u", OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture); return; } // Ensure this result callback was called at least once check(EHttpConnectionState::AwaitingProcessing == SharedThisPtr->GetState()); SharedThisPtr->BeginWrite(MoveTemp(Response), LastRequestNumberCapture); } };
221 Вызывает ProcessRequest(Request, OnProcessingComplete)
```

<a id="sym-1504514"></a>

## FHttpConnection::CompleteRead::__anond9fe1f1d0102

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 175 · function

```
FHttpConnection::CompleteRead::__anond9fe1f1d0102(TUniquePtr<FHttpServerResponse>&& Response)
```

Лямбда AST · строки 175–219

```
168 Захват лямбды — [WeakThisPtr, OriginPortCapture = OriginPort, ConnectionIdCapture = ConnectionId, LastRequestNumberCapture = LastRequestNumber, ResponseVersionCapture = Request->HttpVersion, bIsHeadRequest = (Request->Verb == EHttpServerRequestVerbs::VERB_HEAD)]
176 Объявляет — TSharedPtr<FHttpConnection> SharedThisPtr = WeakThisPtr.Pin();
177 Если (SharedThisPtr.IsValid())
179   Вызывает UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest\t [%d][%u]-%u : %u", OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture, int(Response->Code))
184   Если (EHttpConnectionState::Destroyed == SharedThisPtr->GetState())
186     Вызывает UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest dropped (connection destroyed)\t [%d][%u]-%u : %u", OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture, int(Response->Code))
189     Завершает вызов без значения
193   Записывает в Response->HttpVersion значение ResponseVersionCapture
195   Если (bIsHeadRequest)
197     Вызывает Response->Body.Empty()
202   Если (EHttpConnectionState::Writing == SharedThisPtr->GetState())
204     Вызывает checkf(!SharedThisPtr->PendingResponse, TEXT("FHttpConnection [%d][%u]-%u received a third synchronous OnComplete while a response was already queued."), OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture)
207     Записывает в SharedThisPtr->PendingResponse значение MoveTemp(Response)
208     Вызывает UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest queued (mid-Writing)\t [%d][%u]-%u", OriginPortCapture, ConnectionIdCapture, LastRequestNumberCapture)
211     Завершает вызов без значения
215   Вызывает check(EHttpConnectionState::AwaitingProcessing == SharedThisPtr->GetState())
217   Вызывает SharedThisPtr->BeginWrite(MoveTemp(Response), LastRequestNumberCapture)
```

<a id="sym-1504515"></a>

## FHttpConnection::ProcessRequest

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 224 · function

```
void FHttpConnection::ProcessRequest(const TSharedPtr<FHttpServerRequest> & Request,const FHttpResultCallback & OnProcessingComplete)
```

AST · строки 224–257

```
226 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_ProcessRequest)
227 Вызывает TransferState(EHttpConnectionState::Reading, EHttpConnectionState::AwaitingProcessing)
229 Вызывает UE_LOGF(LogHttpConnection, Verbose, "BeginProcessRequest\t [%d][%u]-%u : %ls", OriginPort, ConnectionId, LastRequestNumber, *Request->RelativePath.GetPath())
233 Объявляет — bool bRequestHandled = false;
234 Объявляет — auto RequestHandlerIterator = Router->CreateRequestHandlerIterator(Request);
235 Цикл с условием — while (const FHttpRequestHandler* RequestHandlerPtr = RequestHandlerIterator.Next())
237   Если (!RequestHandlerPtr->IsBound())
239     Вызывает UE_LOGF(LogHttpConnection, Verbose, "Skipping an unbound FHttpRequestHandler.")
240     Переходит к следующей итерации — continue;
243   Записывает в bRequestHandled значение RequestHandlerPtr->Execute(*Request, OnProcessingComplete)
244   Если (bRequestHandled)
246     Выходит из ближайшего цикла или switch — break;
249   Вызывает check(State == EHttpConnectionState::AwaitingProcessing)
252 Если (!bRequestHandled)
254   Объявляет — auto Response = FHttpServerResponse::Error(EHttpServerResponseCodes::NotFound, UE_HTTP_SERVER_ERROR_STR_ROUTE_HANDLER_NOT_FOUND);
255   Вызывает OnProcessingComplete(MoveTemp(Response))
```

<a id="sym-1504516"></a>

## FHttpConnection::BeginWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 259 · function

```
void FHttpConnection::BeginWrite(TUniquePtr<FHttpServerResponse> && Response,uint32 RequestNumber)
```

AST · строки 259–276

```
261 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_BeginWrite)
263 Вызывает check(RequestNumber == LastRequestNumber)
265 Вызывает ChangeState(EHttpConnectionState::Writing)
267 Если (bKeepAlive)
269   Объявляет — FString KeepAliveTimeoutStr = FString::Printf(TEXT("timeout=%f"), ConnectionKeepAliveTimeout);
270   Объявляет — TArray<FString> KeepAliveTimeoutValue = { MoveTemp(KeepAliveTimeoutStr) };
271   Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_KEEP_ALIVE, MoveTemp(KeepAliveTimeoutValue))
274 Вызывает WriteContext.ResetContext(MoveTemp(Response))
275 Вызывает ContinueWrite(0.0f)
```

<a id="sym-1504517"></a>

## FHttpConnection::ContinueWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 278 · function

```
void FHttpConnection::ContinueWrite(float DeltaTime)
```

AST · строки 278–297

```
280 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_ContinueWrite)
281 Вызывает check(State == EHttpConnectionState::Writing)
283 Объявляет — auto WriterState = WriteContext.WriteStream(DeltaTime);
284 Выбор ветви — switch (WriterState)
286   Ветка EHttpConnectionContextState::Continue
287     Выходит из ближайшего цикла или switch — break;
289   Ветка EHttpConnectionContextState::Done
290     Вызывает CompleteWrite()
291     Выходит из ближайшего цикла или switch — break;
293   Ветка EHttpConnectionContextState::Error
294     Вызывает HandleWriteError(*WriteContext.GetErrorStr())
295     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504518"></a>

## FHttpConnection::CompleteWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 299 · function

```
void FHttpConnection::CompleteWrite()
```

AST · строки 299–347

```
301 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpConnection_CompleteWrite)
302 Вызывает check(EHttpConnectionState::Writing == State)
309 Объявляет — const bool bCloseAfterWrite = WriteContext.ShouldCloseAfterWrite();
311 Если (bKeepAlive && !bGracefulDestroyRequested && !bCloseAfterWrite)
318   Если (PendingResponse)
320     Вызывает UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest drained (queued mid-Writing)\t [%d][%u]-%u", OriginPort, ConnectionId, LastRequestNumber)
323     Вызывает ChangeState(EHttpConnectionState::AwaitingProcessing)
324     Вызывает BeginWrite(MoveTemp(PendingResponse), LastRequestNumber)
325     Завершает вызов без значения
328   Если (WriteContext.HasAdditionalWrites())
330     Вызывает ChangeState(EHttpConnectionState::AwaitingProcessing)
332   Иначе
334     Вызывает ChangeState(EHttpConnectionState::AwaitingRead)
337 Иначе
339   Если (PendingResponse)
341     Вызывает UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest dropped (connection closing)\t [%d][%u]-%u", OriginPort, ConnectionId, LastRequestNumber)
345   Вызывает Destroy(EConnectionDestroyReason::WriteComplete)
```

<a id="sym-1504519"></a>

## FHttpConnection::RequestDestroy

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 349 · function

```
void FHttpConnection::RequestDestroy(bool bGraceful)
```

AST · строки 349–364

```
351 Если (EHttpConnectionState::Destroyed == State)
353   Завершает вызов без значения
356 Записывает в bGracefulDestroyRequested значение bGraceful
360 Если (!bGracefulDestroyRequested || State == EHttpConnectionState::AwaitingRead)
362   Вызывает Destroy(EConnectionDestroyReason::DestroyRequest)
```

<a id="sym-1504520"></a>

## FHttpConnection::Destroy

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 366 · function

```
void FHttpConnection::Destroy(EConnectionDestroyReason Reason)
```

AST · строки 366–382

```
368 Вызывает check(State != EHttpConnectionState::Destroyed)
369 Вызывает ChangeState(EHttpConnectionState::Destroyed)
371 Если (Socket)
373   Объявляет — ISocketSubsystem *SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
374   Если (SocketSubsystem)
376     Вызывает SocketSubsystem->DestroySocket(Socket)
378   Записывает в Socket значение nullptr
380   Вызывает UE_LOGF(LogHttpConnection, Verbose, "ConnectionDestroyed, Reason: %ls", LexToString(Reason))
```

<a id="sym-1504521"></a>

## FHttpConnection::HandleReadError

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 384 · function

```
void FHttpConnection::HandleReadError(EHttpServerResponseCodes ErrorCode,const TCHAR * ErrorCodeStr)
```

AST · строки 384–403

```
386 Вызывает UE_LOGF(LogHttpConnection, Error, "%ls", ErrorCodeStr)
389 Записывает в bKeepAlive значение false
390 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Error(ErrorCode, ErrorCodeStr);
391 Объявляет — TSharedPtr<FHttpServerRequest> Request = ReadContext.GetRequest();
392 Если (Request.IsValid())
394   Записывает в Response->HttpVersion значение Request->HttpVersion
396 Иначе
398   Вызывает UE_LOGF(LogHttpConnection, Verbose, "Http Request is null, unable to parse version.")
399   Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_UNKNOWN
402 Вызывает BeginWrite(MoveTemp(Response), LastRequestNumber)
```

<a id="sym-1504522"></a>

## FHttpConnection::HandleWriteError

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 405 · function

```
void FHttpConnection::HandleWriteError(const TCHAR * ErrorCodeStr)
```

AST · строки 405–419

```
407 Вызывает UE_LOGF(LogHttpConnection, Error, "%ls", ErrorCodeStr)
409 Если (PendingResponse)
411   Вызывает UE_LOGF(LogHttpConnection, Verbose, "EndProcessRequest dropped (write error)\t [%d][%u]-%u", OriginPort, ConnectionId, LastRequestNumber)
417 Записывает в bKeepAlive значение false
418 Вызывает Destroy(EConnectionDestroyReason::WriteError)
```

<a id="sym-1504523"></a>

## FHttpConnection::ResolveKeepAlive

Source/Runtime/Online/HTTPServer/Private/HttpConnection.cpp, строка 421 · function

```
bool FHttpConnection::ResolveKeepAlive(HttpVersion::EHttpServerHttpVersion HttpVersion,const TArray<FString> & ConnectionHeaders)
```

AST · строки 421–433

```
423 Объявляет — const bool bDefaultKeepAlive = HttpVersion == HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1;
425 Если (bDefaultKeepAlive)
427   Возвращает !ConnectionHeaders.Contains(TEXT("close"))
429 Иначе
431   Возвращает ConnectionHeaders.Contains(TEXT("Keep-Alive"))
```

<a id="sym-1504524"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpConnection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504525"></a>

## FHttpConnection::FHttpConnection

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 31 · prototype

```
FHttpConnection::FHttpConnection(FSocket * InSocket,TSharedPtr<FHttpRouter> InRouter,uint32 InOriginPort,uint32 InConnectionId)
```

Комментарий исходника

```
Constructor

@param InSocket The underlying file descriptor
```

<a id="sym-1504526"></a>

## FHttpConnection::~FHttpConnection

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 35 · prototype

```
FHttpConnection::~FHttpConnection()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504507)

Комментарий исходника

```
Destructor
```

<a id="sym-1504527"></a>

## FHttpConnection::Tick

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 42 · prototype

```
void FHttpConnection::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504508)

Комментарий исходника

```
Ticks the connection to drive internal state

@param DeltaTime The elapsed time since the last Tick()
```

<a id="sym-1504528"></a>

## FHttpConnection::GetState

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 47 · function

```
EHttpConnectionState FHttpConnection::GetState() const
```

AST · строки 47–50

```
49 Возвращает State
```

<a id="sym-1504529"></a>

## FHttpConnection::RequestDestroy

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 57 · prototype

```
void FHttpConnection::RequestDestroy(bool bGraceful)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504519)

Комментарий исходника

```
Signals the connection to destroy itself

@param bGraceful Whether to gracefully destroy pending current operations
```

<a id="sym-1504530"></a>

## FHttpConnection::IsHttpKeepAliveEnabled

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 62 · function

```
bool FHttpConnection::IsHttpKeepAliveEnabled() const
```

AST · строки 62–65

```
64 Возвращает bKeepAlive
```

<a id="sym-1504531"></a>

## FHttpConnection::operator ==

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 67 · function

```
bool FHttpConnection::operator ==(const FHttpConnection & Other) const
```

Результат определяет оператор == для левого операнда this->Socket и правого операнда Other.Socket.

AST · строки 67–70

```
69 Возвращает this->Socket == Other.Socket
```

<a id="sym-1504532"></a>

## GetTypeHash

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 72 · function

```
uint32 GetTypeHash(const FHttpConnection & Conn)
```

Возвращает результат GetTypeHash с аргументами Conn.Socket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает GetTypeHash(Conn.Socket)
```

<a id="sym-1504533"></a>

## FHttpConnection::ChangeState

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 99 · prototype

```
void FHttpConnection::ChangeState(EHttpConnectionState NewState)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504509)

Комментарий исходника

```
Changes the internal state of the connection to NewState

@param NewState The state to transition to
```

<a id="sym-1504534"></a>

## FHttpConnection::TransferState

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 107 · prototype

```
void FHttpConnection::TransferState(EHttpConnectionState CurrentState,EHttpConnectionState NextState)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504510)

Комментарий исходника

```
Changes the internal state from the caller-supplied current state to the next state

@param CurrentState The expected current state
@param NextState    The next state
```

<a id="sym-1504535"></a>

## FHttpConnection::BeginRead

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 114 · prototype

```
void FHttpConnection::BeginRead(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504511)

Комментарий исходника

```
Begins a read operation

@param DeltaTime The elapsed time since the last invocation
```

<a id="sym-1504536"></a>

## FHttpConnection::ContinueRead

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 121 · prototype

```
void FHttpConnection::ContinueRead(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504512)

Комментарий исходника

```
Continues an in-progress read operation

@param DeltaTime The elapsed time since the last invocation
```

<a id="sym-1504537"></a>

## FHttpConnection::CompleteRead

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 128 · prototype

```
void FHttpConnection::CompleteRead(const TSharedPtr<FHttpServerRequest> & Request)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504513)

Комментарий исходника

```
Completes a previously begun read operation

@param Request The instantiated request object
```

<a id="sym-1504538"></a>

## FHttpConnection::ProcessRequest

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 136 · prototype

```
void FHttpConnection::ProcessRequest(const TSharedPtr<FHttpServerRequest> & Request,const FHttpResultCallback & OnProcessingComplete)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504515)

Комментарий исходника

```
Proxies the respective request to a bound handler
@param Request              The request to process
@param OnProcessingComplete The callback to be invoked upon completion
@return                     true if the request was accepted by a handler, false otherwise
```

<a id="sym-1504539"></a>

## FHttpConnection::BeginWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 144 · prototype

```
void FHttpConnection::BeginWrite(TUniquePtr<FHttpServerResponse> && Response,uint32 RequestNumber)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504516)

Комментарий исходника

```
Begins a write operation

@param Response      The response to write
@param RequestNumber The expected and unique request number
```

<a id="sym-1504540"></a>

## FHttpConnection::ContinueWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 151 · prototype

```
void FHttpConnection::ContinueWrite(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504517)

Комментарий исходника

```
Continues an in-progress write operation

@param DeltaTime The elapsed time since the last invocation
```

<a id="sym-1504541"></a>

## FHttpConnection::CompleteWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 156 · prototype

```
void FHttpConnection::CompleteWrite()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504518)

Комментарий исходника

```
Completes a previously begun write operation
```

<a id="sym-1504542"></a>

## FHttpConnection::Destroy

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 162 · prototype

```
void FHttpConnection::Destroy(EConnectionDestroyReason DestroyReason)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504520)

Комментарий исходника

```
Closes and nullifies the underlying connection
@param DestroyReason The reason why the connection should be destroyed.
```

<a id="sym-1504543"></a>

## FHttpConnection::HandleReadError

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 170 · prototype

```
void FHttpConnection::HandleReadError(EHttpServerResponseCodes ErrorCode,const TCHAR * ErrorCodeStr)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504521)

Комментарий исходника

```
Logs and responds with the caller-supplied error code

@param ErrorCode The HTTP error code
@param ErrorCodeStr The machine-readable error description
```

<a id="sym-1504544"></a>

## FHttpConnection::HandleWriteError

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 177 · prototype

```
void FHttpConnection::HandleWriteError(const TCHAR * ErrorCodeStr)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504522)

Комментарий исходника

```
Logs the caller-supplied error code and closes the connection

@param ErrorCodeStr The machine-readable error description
```

<a id="sym-1504545"></a>

## FHttpConnection::ResolveKeepAlive

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 186 · prototype

```
bool FHttpConnection::ResolveKeepAlive(HttpVersion::EHttpServerHttpVersion HttpVersion,const TArray<FString> & ConnectionHeaders)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504523)

Комментарий исходника

```
Determines whether KeepAlive is set based on the caller-supplied http version and connection headers

@param HttpVersion         The http version of the request
@param ConnectionHeaders   The request "Connection:" headers
@return                    true if KeepAlive should be set, false otherwise
```

<a id="sym-1504546"></a>

## FHttpConnection::LexToString

Source/Runtime/Online/HTTPServer/Private/HttpConnection.h, строка 193 · function

```
const TCHAR * FHttpConnection::LexToString(EConnectionDestroyReason DestroyReason)
```

AST · строки 193–217

```
195 Выбор ветви — switch (DestroyReason)
197   Ветка EConnectionDestroyReason::WriteError
198     Возвращает TEXT("Write error")
199   Ветка EConnectionDestroyReason::AwaitReadTimeout
200     Возвращает TEXT("Await read timeout")
201   Ветка EConnectionDestroyReason::BeginReadTimeout
202     Возвращает TEXT("Begin read timeout")
203   Ветка EConnectionDestroyReason::ReadTimeout
204     Возвращает TEXT("Read timeout")
205   Ветка EConnectionDestroyReason::WriteTimeout
206     Возвращает TEXT("Write timeout")
207   Ветка EConnectionDestroyReason::WriteComplete
208     Возвращает TEXT("Write complete")
209   Ветка EConnectionDestroyReason::DestroyRequest
210     Возвращает TEXT("Destroy connection request")
211   Ветка default
213     Вызывает checkNoEntry()
214     Возвращает TEXT("Unknown")
```

<a id="sym-1504547"></a>

## FHttpConnectionContext::FHttpConnectionContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.cpp, строка 6 · function

```
FHttpConnectionContext::FHttpConnectionContext()
```

Передаёт управление ErrorBuilder.SetAutoEmitLineTerminator с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает ErrorBuilder.SetAutoEmitLineTerminator(true)
```

<a id="sym-1504548"></a>

## FHttpConnectionContext::~FHttpConnectionContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.cpp, строка 11 · function

```
FHttpConnectionContext::~FHttpConnectionContext()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1504549"></a>

## FHttpConnectionContext::AddElapsedIdleTime

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.cpp, строка 15 · function

```
void FHttpConnectionContext::AddElapsedIdleTime(float DeltaTime)
```

AST · строки 15–18

```
17 Обновляет ElapsedIdleTime операцией += с DeltaTime
```

<a id="sym-1504550"></a>

## FHttpConnectionContext::AddError

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.cpp, строка 20 · function

```
void FHttpConnectionContext::AddError(const FString & ErrorCodeStr,EHttpServerResponseCodes HttpErrorCode)
```

AST · строки 20–32

```
22 Если (!ErrorBuilder.IsEmpty())
24   Вызывает ErrorBuilder.AppendChar(TCHAR(' '))
26 Вызывает ErrorBuilder.Append(ErrorCodeStr)
28 Если (EHttpServerResponseCodes::Unknown != HttpErrorCode)
30   Записывает в ErrorCode значение HttpErrorCode
```

<a id="sym-1504551"></a>

## FHttpConnectionContext::AddElapsedIdleTime

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 25 · prototype

```
void FHttpConnectionContext::AddElapsedIdleTime(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504549)

Комментарий исходника

```
Adds to the context elapsed time

@param DeltaTime The elapsed time (seconds) to add
```

<a id="sym-1504552"></a>

## FHttpConnectionContext::GetElapsedIdleTime

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 30 · function

```
float FHttpConnectionContext::GetElapsedIdleTime() const
```

AST · строки 30–33

```
32 Возвращает ElapsedIdleTime
```

<a id="sym-1504553"></a>

## FHttpConnectionContext::GetErrorCode

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 38 · function

```
EHttpServerResponseCodes FHttpConnectionContext::GetErrorCode() const
```

AST · строки 38–41

```
40 Возвращает ErrorCode
```

<a id="sym-1504554"></a>

## FHttpConnectionContext::GetErrorStr

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 46 · function

```
const FString & FHttpConnectionContext::GetErrorStr() const
```

Границы Ctags · строки 46–49

```
48 Возвращает ErrorBuilder
```

<a id="sym-1504555"></a>

## FHttpConnectionContext::FHttpConnectionContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 56 · prototype

```
FHttpConnectionContext::FHttpConnectionContext()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504547)

Комментарий исходника

```
Constructor
```

<a id="sym-1504556"></a>

## FHttpConnectionContext::~FHttpConnectionContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 61 · prototype

```
FHttpConnectionContext::~FHttpConnectionContext()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504548)

Комментарий исходника

```
Destructor
```

<a id="sym-1504557"></a>

## FHttpConnectionContext::AddError

Source/Runtime/Online/HTTPServer/Private/HttpConnectionContext.h, строка 68 · prototype

```
void FHttpConnectionContext::AddError(const FString & ErrorCodeStr,EHttpServerResponseCodes ErrorCode=EHttpServerResponseCodes::Unknown)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504550)

Комментарий исходника

```
Adds the caller-supplied error to the context

@param ErrorCode The machine-readable error code
```

<a id="sym-1504558"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 13 · function

```
DEFINE_LOG_CATEGORY(LogHttpConnectionRequestReadContext)
```

Границы Ctags · строки 13–18

```
17 Пустое тело функции.
```

<a id="sym-1504559"></a>

## FHttpConnectionRequestReadContext::ResetContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 20 · function

```
void FHttpConnectionRequestReadContext::ResetContext()
```

AST · строки 20–31

```
22 Записывает в Request значение nullptr
23 Записывает в ElapsedIdleTime значение 0.0f
24 Записывает в SecondsWaitingForReadableSocket значение 0.f
25 Вызывает ErrorBuilder.Empty()
26 Вызывает HeaderBytes.Empty()
27 Записывает в IncomingRequestBodyBytesToRead значение 0
29 Записывает в bParseHeaderComplete значение false
30 Записывает в bParseBodyComplete значение false
```

<a id="sym-1504560"></a>

## FHttpConnectionRequestReadContext::ReadStream

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 33 · function

```
EHttpConnectionContextState FHttpConnectionRequestReadContext::ReadStream(float DeltaTime)
```

AST · строки 33–80

```
35 Обновляет ElapsedIdleTime операцией += с DeltaTime
37 Объявляет — const uint32 ByteBufferSize = 1024 * 64;
38 Объявляет — uint8 ByteBuffer[ByteBufferSize] = { 0 };
39 Объявляет — int32 BytesRead = 0;
40 Если (!Socket->Recv(ByteBuffer, sizeof(ByteBuffer) - 1, BytesRead, ESocketReceiveFlags::None))
42   Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_SOCKET_RECV_FAILURE)
43   Возвращает EHttpConnectionContextState::Error
46 Если (0 == BytesRead)
48   Возвращает EHttpConnectionContextState::Continue
50 Иначе
52   Вызывает UE_LOGF(LogHttpConnectionRequestReadContext, Verbose, "ElapsedIdleTime\t %f", ElapsedIdleTime)
54   Записывает в ElapsedIdleTime значение 0.0f
57 Если (!bParseHeaderComplete)
59   Если (!ParseHeader(ByteBuffer, BytesRead))
61     Возвращает EHttpConnectionContextState::Error
64 Иначе
64   Если (!bParseBodyComplete)
66     Если (!ParseBody(ByteBuffer, BytesRead))
68       Возвращает EHttpConnectionContextState::Error
73 Если (bParseHeaderComplete && bParseBodyComplete)
75   Вызывает check(Request)
76   Возвращает EHttpConnectionContextState::Done
79 Возвращает EHttpConnectionContextState::Continue
```

<a id="sym-1504561"></a>

## FHttpConnectionRequestReadContext::ParseHeader

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 82 · function

```
bool FHttpConnectionRequestReadContext::ParseHeader(uint8 * ByteBuffer,int32 BufferLen)
```

AST · строки 82–134

```
85 Объявляет — int PreviousHeaderBytesLen = HeaderBytes.Num();
86 Вызывает HeaderBytes.Append(ByteBuffer, BufferLen)
90 Объявляет — int32 SearchIndex = FMath::Max(0, PreviousHeaderBytesLen - 3);
91 Цикл — for ( ; SearchIndex < HeaderBytes.Num() - 3; ++SearchIndex)
94   Если (ANSICHAR(HeaderBytes[SearchIndex]) == '\r' && ANSICHAR(HeaderBytes[SearchIndex + 1]) == '\n' && ANSICHAR(HeaderBytes[SearchIndex + 2]) == '\r' && ANSICHAR(HeaderBytes[SearchIndex + 3]) == '\n')
100     Записывает в bParseHeaderComplete значение true
103     Вызывает HeaderBytes.SetNum(SearchIndex + 2)
104     Вызывает HeaderBytes.Add('\0')
107     Объявляет — FUTF8ToTCHAR WByteBuffer(reinterpret_cast<const ANSICHAR*>(HeaderBytes.GetData()), HeaderBytes.Num());
108     Объявляет — const FString IncomingRequestHeaderStr = FString::ConstructFromPtrSize(WByteBuffer.Get(), WByteBuffer.Length());
109     Записывает в Request значение BuildRequest(IncomingRequestHeaderStr)
110     Если (!Request)
113       Возвращает false
116     Если (!IsRequestValid(*Request.Get()))
119       Возвращает false
123     Вызывает ParseContentLength(*Request.Get(), IncomingRequestBodyBytesToRead)
126     Объявляет — auto BodyBytesPtr = ByteBuffer + (SearchIndex + 4 - PreviousHeaderBytesLen);
127     Объявляет — auto BufferBytesRemaining = BufferLen - (BodyBytesPtr - ByteBuffer);
128     Возвращает ParseBody(BodyBytesPtr, BufferBytesRemaining)
133 Возвращает true
```

<a id="sym-1504562"></a>

## FHttpConnectionRequestReadContext::ParseBody

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 136 · function

```
bool FHttpConnectionRequestReadContext::ParseBody(uint8 * ByteBuffer,int32 BufferLen)
```

AST · строки 136–171

```
138 Если (BufferLen > IncomingRequestBodyBytesToRead)
146   Объявляет — static const uint8 ChunkedTerminator[] = { '0', '\r', '\n', '\r', '\n' };
147   Объявляет — static constexpr int32 ChunkedTerminatorLen = UE_ARRAY_COUNT(ChunkedTerminator);
148   Если (IncomingRequestBodyBytesToRead == 0 && BufferLen >= ChunkedTerminatorLen && FMemory::Memcmp(ByteBuffer, ChunkedTerminator, ChunkedTerminatorLen) == 0)
153     Записывает в bParseBodyComplete значение true
154     Возвращает true
158   Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_MISMATCHED_CONTENT_LENGTH_BODY_TOO_LARGE, EHttpServerResponseCodes::BadRequest)
159   Возвращает false
163 Если (BufferLen > 0)
165   Вызывает Request->Body.Append(ByteBuffer, BufferLen)
166   Обновляет IncomingRequestBodyBytesToRead операцией -= с BufferLen
169 Записывает в bParseBodyComplete значение (0 == IncomingRequestBodyBytesToRead)
170 Возвращает true
```

<a id="sym-1504563"></a>

## FHttpConnectionRequestReadContext::IsRequestValid

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 173 · function

```
bool FHttpConnectionRequestReadContext::IsRequestValid(const FHttpServerRequest & InRequest)
```

AST · строки 173–207

```
175 Объявляет — int32 RequestContentLength;
176 Объявляет — bool bContentLengthSpecified = ParseContentLength(InRequest, RequestContentLength);
178 Выбор ветви — switch (InRequest.Verb)
180   Ветка EHttpServerRequestVerbs::VERB_GET
182     Если (bContentLengthSpecified && 0 != RequestContentLength)
184       Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_INVALID_CONTENT_LENGTH_HEADER, EHttpServerResponseCodes::BadRequest)
185       Возвращает false
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EHttpServerRequestVerbs::VERB_PUT
190   Ветка EHttpServerRequestVerbs::VERB_POST
192     Если (!bContentLengthSpecified)
194       Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_MISSING_CONTENT_LENGTH_HEADER, EHttpServerResponseCodes::LengthRequired)
195       Возвращает false
198     Если (RequestContentLength < 0)
200       Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_INVALID_CONTENT_LENGTH_HEADER, EHttpServerResponseCodes::LengthRequired)
201       Возвращает false
203     Выходит из ближайшего цикла или switch — break;
206 Возвращает true
```

<a id="sym-1504564"></a>

## FHttpConnectionRequestReadContext::ParseContentLength

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 209 · function

```
bool FHttpConnectionRequestReadContext::ParseContentLength(const FHttpServerRequest & InRequest,int32 & OutContentLength)
```

AST · строки 209–220

```
211 Объявляет — const TArray<FString>* ContentLengthValues = InRequest.Headers.Find(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_LENGTH);
213 Если (ContentLengthValues && ContentLengthValues->Num() > 0)
215   Объявляет — const FString& ContentLengthStr = (*ContentLengthValues)[0];
216   Записывает в OutContentLength значение FMath::Max(0, FCString::Atoi(*ContentLengthStr))
217   Возвращает true
219 Возвращает false
```

<a id="sym-1504565"></a>

## FHttpConnectionRequestReadContext::BuildRequest

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.cpp, строка 222 · function

```
TSharedPtr<FHttpServerRequest> FHttpConnectionRequestReadContext::BuildRequest(const FString & RequestHeader)
```

AST · строки 222–377

```
224 Если (IsEngineExitRequested())
226   Возвращает nullptr
229 Объявляет — TArray<FString> ParsedHeader;
230 Вызывает RequestHeader.ParseIntoArrayLines(ParsedHeader)
232 Если (0 == ParsedHeader.Num())
234   Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_MISSING_REQUEST_HEADERS, EHttpServerResponseCodes::BadRequest)
235   Возвращает nullptr
239 Объявляет — TArray<FString> HttpMethodTokens;
240 Объявляет — const FString& HttpMethod = ParsedHeader[0];
241 Вызывает HttpMethod.ParseIntoArrayWS(HttpMethodTokens)
242 Если (HttpMethodTokens.Num() < 3)
244   Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_MALFORMED_REQUEST_HEADER, EHttpServerResponseCodes::BadRequest)
245   Возвращает nullptr
248 Записывает в Request значение MakeShared<FHttpServerRequest>()
250 Если (Socket)
252   Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM))
254     Объявляет — TSharedRef<FInternetAddr> RemoteAddress = SocketSubsystem->CreateInternetAddr();
255     Если (Socket->GetPeerAddress(*RemoteAddress))
257       Записывает в Request->PeerAddress значение MoveTemp(RemoteAddress)
262 Объявляет — auto RequestVerb = HttpMethodTokens[0];
263 Если (0 == RequestVerb.Compare(TEXT("GET"), ESearchCase::IgnoreCase))
266   Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_GET
268 Иначе
268   Если (0 == RequestVerb.Compare(TEXT("POST"), ESearchCase::IgnoreCase))
271     Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_POST
273   Иначе
273     Если (0 == RequestVerb.Compare(TEXT("PUT"), ESearchCase::IgnoreCase))
276       Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_PUT
278     Иначе
278       Если (0 == RequestVerb.Compare(TEXT("DELETE"), ESearchCase::IgnoreCase))
281         Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_DELETE
283       Иначе
283         Если (0 == RequestVerb.Compare(TEXT("PATCH"), ESearchCase::IgnoreCase))
286           Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_PATCH
288         Иначе
288           Если (0 == RequestVerb.Compare(TEXT("OPTIONS"), ESearchCase::IgnoreCase))
291             Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_OPTIONS
293           Иначе
293             Если (0 == RequestVerb.Compare(TEXT("HEAD"), ESearchCase::IgnoreCase))
296               Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_HEAD
298             Иначе
298               Если (0 == RequestVerb.Compare(TEXT("TRACE"), ESearchCase::IgnoreCase))
301                 Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_TRACE
303               Иначе
303                 Если (0 == RequestVerb.Compare(TEXT("CONNECT"), ESearchCase::IgnoreCase))
306                   Записывает в Request->Verb значение EHttpServerRequestVerbs::VERB_CONNECT
308                 Иначе
311                   Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_UNKNOWN_REQUEST_VERB, EHttpServerResponseCodes::BadMethod)
312                   Возвращает nullptr
316 Объявляет — auto RequestHttpPath = HttpMethodTokens[1].TrimStartAndEnd();
317 Объявляет — int32 QueryParamsIndex = 0;
318 Если (RequestHttpPath.FindChar(TCHAR('?'), QueryParamsIndex))
320   Объявляет — FString QueryParamsStr = RequestHttpPath.Mid(QueryParamsIndex+1);
321   Вызывает RequestHttpPath.MidInline(0, QueryParamsIndex, EAllowShrinking::No)
324   Объявляет — TArray<FString> QueryParamPairs;
325   Вызывает QueryParamsStr.ParseIntoArray(QueryParamPairs, TEXT("&"), true)
326   Перебор — for (const FString& QueryParamPair : QueryParamPairs)
328     Объявляет — int32 Equalsindex = 0;
329     Если (QueryParamPair.FindChar(TCHAR('='), Equalsindex))
331       Объявляет — FString QueryParamKey = FGenericPlatformHttp::UrlDecode(QueryParamPair.Mid(0, Equalsindex));
332       Объявляет — FString QueryParamValue = FGenericPlatformHttp::UrlDecode(QueryParamPair.Mid(Equalsindex + 1));
333       Вызывает Request->QueryParams.Emplace(MoveTemp(QueryParamKey), MoveTemp(QueryParamValue))
337 Вызывает Request->RelativePath.SetPath(RequestHttpPath)
338 Вызывает Request->FullPath.SetPath(RequestHttpPath)
341 Объявляет — const FString& RequestHttpVersion = HttpMethodTokens[2];
342 Если (!HttpVersion::FromString(RequestHttpVersion, Request->HttpVersion))
344   Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_UNSUPPORTED_HTTP_VERSION, EHttpServerResponseCodes::VersionNotSup)
345   Возвращает nullptr
349 Цикл — for (int i = 1; i < ParsedHeader.Num(); ++i)
351   Объявляет — const FString& HeaderLine = ParsedHeader[i];
352   Объявляет — int32 SplitIndex = 0;
353   Если (HeaderLine.FindChar(TCHAR(':'), SplitIndex))
355     Объявляет — const auto& HeaderKey = HeaderLine.Mid(0, SplitIndex).TrimStartAndEnd().ToLower();
356     Объявляет — const auto& HeaderValuesStr = HeaderLine.Mid(SplitIndex + 1).TrimStartAndEnd();
358     Объявляет — TArray<FString> HeaderValues;
359     Вызывает HeaderValuesStr.ParseIntoArray(HeaderValues, TEXT(","), true)
361     Если (HeaderValues.Num() > 0)
363       Объявляет — TArray<FString>* ExistingHeaderValues = Request->Headers.Find(HeaderKey);
364       Если (ExistingHeaderValues)
366         Вызывает ExistingHeaderValues->Append(HeaderValues)
368       Иначе
370         Вызывает Request->Headers.Emplace(HeaderKey, MoveTemp(HeaderValues))
376 Возвращает Request
```

<a id="sym-1504566"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpConnectionRequestReadContext,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504567"></a>

## FHttpConnectionRequestReadContext::FHttpConnectionRequestReadContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 22 · prototype

```
FHttpConnectionRequestReadContext::FHttpConnectionRequestReadContext(FSocket * InSocket)
```

Комментарий исходника

```
Constructor

@param Socket The underlying connection
```

<a id="sym-1504568"></a>

## FHttpConnectionRequestReadContext::ReadStream

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 30 · prototype

```
EHttpConnectionContextState FHttpConnectionRequestReadContext::ReadStream(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504560)

Комментарий исходника

```
Reads a request from the connection

@param DeltaTime The elapsed time since the last invocation
@return The state of the read context
```

<a id="sym-1504569"></a>

## FHttpConnectionRequestReadContext::GetRequest

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 35 · function

```
TSharedPtr<FHttpServerRequest> FHttpConnectionRequestReadContext::GetRequest() const
```

AST · строки 35–38

```
37 Возвращает Request
```

<a id="sym-1504570"></a>

## FHttpConnectionRequestReadContext::ResetContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 44 · prototype

```
void FHttpConnectionRequestReadContext::ResetContext()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504559)

Комментарий исходника

```
Resets the internal state.
Should be called for every read.
```

<a id="sym-1504571"></a>

## FHttpConnectionRequestReadContext::GetSecondsWaitingForReadableSocket

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 49 · function

```
float FHttpConnectionRequestReadContext::GetSecondsWaitingForReadableSocket() const
```

AST · строки 49–52

```
51 Возвращает SecondsWaitingForReadableSocket
```

<a id="sym-1504572"></a>

## FHttpConnectionRequestReadContext::AddSecondsWaitingForReadableSocket

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 57 · function

```
void FHttpConnectionRequestReadContext::AddSecondsWaitingForReadableSocket(float Seconds)
```

AST · строки 57–60

```
59 Обновляет SecondsWaitingForReadableSocket операцией += с Seconds
```

<a id="sym-1504573"></a>

## FHttpConnectionRequestReadContext::ResetSecondsWaitingForReadableSocket

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 65 · function

```
void FHttpConnectionRequestReadContext::ResetSecondsWaitingForReadableSocket()
```

AST · строки 65–68

```
67 Записывает в SecondsWaitingForReadableSocket значение 0.f
```

<a id="sym-1504574"></a>

## FHttpConnectionRequestReadContext::ParseHeader

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 79 · prototype

```
bool FHttpConnectionRequestReadContext::ParseHeader(uint8 * ByteBuffer,int32 BufferLen)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504561)

Комментарий исходника

```
Parses the request header

@param  ByteBuffer The bytes to parse
@param  BufferLen The length of the supplied byte buffer
@return true if no error was encountered, false otherwise
```

<a id="sym-1504575"></a>

## FHttpConnectionRequestReadContext::ParseBody

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 88 · prototype

```
bool FHttpConnectionRequestReadContext::ParseBody(uint8 * ByteBuffer,int32 BufferLen)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504562)

Комментарий исходника

```
Parses the request body

@param  ByteBuffer The bytes to parse
@param  BufferLen The length of the supplied byte buffer
@return true if no error was encountered, false otherwise
```

<a id="sym-1504576"></a>

## FHttpConnectionRequestReadContext::IsRequestValid

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 98 · prototype

```
bool FHttpConnectionRequestReadContext::IsRequestValid(const FHttpServerRequest & InRequest)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504563)

Комментарий исходника

```
Determines whether the member Request object is valid
@param InRequest The request to validate
eg: POST requests with ContentLength > 0 are invalid
eg: Body-capable requests with mismatched content-length headers and bodies are invalid

@return true if the current Request object is valid, false otherwise
```

<a id="sym-1504577"></a>

## FHttpConnectionRequestReadContext::BuildRequest

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 106 · prototype

```
TSharedPtr<FHttpServerRequest> FHttpConnectionRequestReadContext::BuildRequest(const FString & RequestHeader)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504565)

Комментарий исходника

```
Builds an FHttpServerRequest from the caller-supplied http header string

@param RequestHeader The complete http request header string
@return An instantiated request object with valid input, nullptr otherwise
```

<a id="sym-1504578"></a>

## FHttpConnectionRequestReadContext::ParseContentLength

Source/Runtime/Online/HTTPServer/Private/HttpConnectionRequestReadContext.h, строка 115 · prototype

```
bool FHttpConnectionRequestReadContext::ParseContentLength(const FHttpServerRequest & InRequest,int32 & OutContentLength)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504564)

Комментарий исходника

```
Gets the expected Content-Length from the member Request object

@param InRequest The request to validate
@param OutContentLength Set to the respective content length when returns true
@return true if content length is specified, false otherwise
```

<a id="sym-1504579"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogHttpConnectionResponseWriteContext)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1504580"></a>

## FHttpConnectionResponseWriteContext::FHttpConnectionResponseWriteContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 12 · function

```
FHttpConnectionResponseWriteContext::FHttpConnectionResponseWriteContext(FSocket * InSocket)
```

AST · строки 12–15

```
13 Инициализирует — : Socket(InSocket)
14 Пустое тело функции.
```

<a id="sym-1504581"></a>

## FHttpConnectionResponseWriteContext::ResetContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 17 · function

```
void FHttpConnectionResponseWriteContext::ResetContext(TUniquePtr<FHttpServerResponse> && Resp)
```

AST · строки 17–59

```
19 Записывает в Response значение MoveTemp(Resp)
20 Записывает в ElapsedIdleTime значение 0.0f
21 Вызывает ErrorBuilder.Empty()
23 Записывает в HeaderBytesWritten значение 0
24 Записывает в BodyBytesWritten значение 0
25 Вызывает HeaderBytes.Empty()
26 Записывает в bStreamingHeadersPending значение false
28 Если (Response)
30   Объявляет — const bool bSkipHeaders = EnumHasAnyFlags(Response->Flags, EHttpServerResponseFlags::SkipHeaderWrite);
31   Объявляет — const bool bMultipleWriteStream = EnumHasAnyFlags(Response->Flags, EHttpServerResponseFlags::MultipleWriteStream);
32   Объявляет — const bool bHasStreamingQueue = Response->StreamingBodyQueue.IsValid();
34   Если (bSkipHeaders)
39   Иначе
39     Если (bHasStreamingQueue)
43       Записывает в bStreamingHeadersPending значение true
45     Иначе
45       Если (bMultipleWriteStream)
49         Вызывает HeaderBytes.Append(SerializeHeadersUtf8(Response->HttpVersion, Response->Code, Response->Headers))
51       Иначе
54         Объявляет — TArray<FString> ContentLengthValue = { FString::FromInt(Response->Body.Num()) };
55         Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_LENGTH, MoveTemp(ContentLengthValue))
56         Вызывает HeaderBytes.Append(SerializeHeadersUtf8(Response->HttpVersion, Response->Code, Response->Headers))
```

<a id="sym-1504582"></a>

## FHttpConnectionResponseWriteContext::WriteStream

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 61 · function

```
EHttpConnectionContextState FHttpConnectionResponseWriteContext::WriteStream(float DeltaTime)
```

AST · строки 61–158

```
63 Обновляет ElapsedIdleTime операцией += с DeltaTime
65 Объявляет — int32 BytesWritten = 0;
70 Если (bStreamingHeadersPending && Response->StreamingBodyQueue.IsValid())
72   Объявляет — TArray<uint8> Chunk;
73   Если (Response->StreamingBodyQueue->Dequeue(Chunk))
76     Вызывает HeaderBytes.Append(SerializeHeadersUtf8(Response->HttpVersion, Response->Code, Response->Headers))
77     Записывает в bStreamingHeadersPending значение false
78     Вызывает Response->Body.Append(Chunk)
81 Иначе
81   Если (IsWriteHeaderComplete() && Response->StreamingBodyQueue.IsValid())
83     Объявляет — TArray<uint8> Chunk;
84     Цикл с условием — while (Response->StreamingBodyQueue->Dequeue(Chunk))
86       Вызывает Response->Body.Append(Chunk)
93 Если (!IsWriteHeaderComplete())
95   Объявляет — const uint8* DataOffset = HeaderBytes.GetData() + HeaderBytesWritten;
96   Объявляет — int32 DataLen = HeaderBytes.Num() - HeaderBytesWritten;
97   Если (!WriteBytes(DataOffset, DataLen, BytesWritten))
99     Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_SOCKET_SEND_FAILURE)
100     Возвращает EHttpConnectionContextState::Error
102   Обновляет HeaderBytesWritten операцией += с BytesWritten
108 Если (!bStreamingHeadersPending && IsWriteHeaderComplete() && Response->StreamingBodyQueue.IsValid())
114   Если (!Response->StreamingBodyComplete.IsValid() || !Response->StreamingBodyComplete->Load(EMemoryOrder::Relaxed))
116     Записывает в ElapsedIdleTime значение 0.0f
120 Если (IsWriteHeaderComplete() && !IsWriteBodyComplete())
122   Объявляет — const uint8* DataOffset = Response->Body.GetData() + BodyBytesWritten;
123   Объявляет — int32 DataLen = Response->Body.Num() - BodyBytesWritten;
124   Если (!WriteBytes(DataOffset, DataLen, BytesWritten))
126     Вызывает AddError(UE_HTTP_SERVER_ERROR_STR_SOCKET_SEND_FAILURE)
127     Возвращает EHttpConnectionContextState::Error
129   Обновляет BodyBytesWritten операцией += с BytesWritten
132 Если (IsWriteHeaderComplete() && IsWriteBodyComplete())
135   Если (Response->StreamingBodyQueue.IsValid() && (!Response->StreamingBodyComplete.IsValid() || !Response->StreamingBodyComplete->Load(EMemoryOrder::Relaxed)))
138     Возвращает EHttpConnectionContextState::Continue
141   Если (Response->StreamingBodyQueue.IsValid())
143     Объявляет — TArray<uint8> Chunk;
144     Цикл с условием — while (Response->StreamingBodyQueue->Dequeue(Chunk))
146       Вызывает Response->Body.Append(Chunk)
148     Если (!IsWriteBodyComplete())
150       Возвращает EHttpConnectionContextState::Continue
153   Вызывает ensure(BodyBytesWritten+HeaderBytesWritten == HeaderBytes.Num()+Response->Body.Num())
154   Возвращает EHttpConnectionContextState::Done
157 Возвращает EHttpConnectionContextState::Continue
```

<a id="sym-1504583"></a>

## FHttpConnectionResponseWriteContext::WriteBytes

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 160 · function

```
bool FHttpConnectionResponseWriteContext::WriteBytes(const uint8 * Bytes,int32 BytesLen,int32 & OutBytesWritten)
```

AST · строки 160–187

```
162 Записывает в OutBytesWritten значение 0
163 Объявляет — bool bWriteSuccess = Socket->Send(Bytes, BytesLen, OutBytesWritten);
164 Если (!bWriteSuccess)
166   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
167   Объявляет — const ESocketErrors Err = SocketSubsystem->GetLastErrorCode();
168   Если (Err == SE_EWOULDBLOCK || Err == SE_TRY_AGAIN)
170     Записывает в bWriteSuccess значение true
171     Записывает в OutBytesWritten значение 0
173   Иначе
175     Вызывает UE_LOGF(LogHttpConnectionResponseWriteContext, Warning, "WriteBytes sent %d/%d bytes", OutBytesWritten, BytesLen)
179 Если (OutBytesWritten > 0)
181   Вызывает UE_LOGF(LogHttpConnectionResponseWriteContext, Verbose, "ElapsedIdleTime\t %f", ElapsedIdleTime)
183   Записывает в ElapsedIdleTime значение 0.0f
186 Возвращает bWriteSuccess
```

<a id="sym-1504584"></a>

## FHttpConnectionResponseWriteContext::IsWriteHeaderComplete

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 189 · function

```
bool FHttpConnectionResponseWriteContext::IsWriteHeaderComplete() const
```

AST · строки 189–196

```
191 Если (bStreamingHeadersPending)
193   Возвращает false
195 Возвращает HeaderBytesWritten >= HeaderBytes.Num()
```

<a id="sym-1504585"></a>

## FHttpConnectionResponseWriteContext::IsWriteBodyComplete

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 198 · function

```
bool FHttpConnectionResponseWriteContext::IsWriteBodyComplete() const
```

AST · строки 198–202

```
200 Вызывает check(Response)
201 Возвращает BodyBytesWritten >= Response->Body.Num()
```

<a id="sym-1504586"></a>

## FHttpConnectionResponseWriteContext::SerializeHeadersUtf8

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.cpp, строка 204 · function

```
TArray<uint8> FHttpConnectionResponseWriteContext::SerializeHeadersUtf8(HttpVersion::EHttpServerHttpVersion HttpVersion,EHttpServerResponseCodes ResponseCode,const TMap<FString,TArray<FString>> & HeadersMap)
```

AST · строки 204–225

```
206 Объявляет — FString ResponseHeaderStr = FString::Printf(TEXT("%s %d\r\n"), *HttpVersion::ToString(HttpVersion), static_cast<int16>(ResponseCode));
208 Перебор — for (const auto& KeyValuePair : HeadersMap)
210   Объявляет — const FString& HeaderKey = KeyValuePair.Key;
211   Объявляет — const TArray<FString>& HeaderValues = KeyValuePair.Value;
212   Перебор — for (const auto& HeaderValue : HeaderValues)
214     Объявляет — const FString HeaderItem = FString::Printf(TEXT("%s: %s\r\n"), *HeaderKey, *HeaderValue);
215     Вызывает ResponseHeaderStr.Append(HeaderItem)
218 Вызывает ResponseHeaderStr.Append(TEXT("\r\n"))
220 Объявляет — TArray<uint8> HeaderRawBytes;
221 Объявляет — FTCHARToUTF8 HeaderUtf8(*ResponseHeaderStr);
222 Объявляет — const uint8* HeaderUtf8Bytes = reinterpret_cast<const uint8*>(HeaderUtf8.Get());
223 Вызывает HeaderRawBytes.Append(HeaderUtf8Bytes, HeaderUtf8.Length())
224 Возвращает HeaderRawBytes
```

<a id="sym-1504587"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpConnectionResponseWriteContext,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504588"></a>

## FHttpConnectionResponseWriteContext::FHttpConnectionResponseWriteContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 22 · prototype

```
FHttpConnectionResponseWriteContext::FHttpConnectionResponseWriteContext(FSocket * InSocket)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504580)

Комментарий исходника

```
Constructor

@param InSocket The underlying connection
```

<a id="sym-1504589"></a>

## FHttpConnectionResponseWriteContext::WriteStream

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 30 · prototype

```
EHttpConnectionContextState FHttpConnectionResponseWriteContext::WriteStream(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504582)

Комментарий исходника

```
Writes to the connection

@param DeltaTime The elapsed time since the last invocation
@return The state of the write context
```

<a id="sym-1504590"></a>

## FHttpConnectionResponseWriteContext::ResetContext

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 38 · prototype

```
void FHttpConnectionResponseWriteContext::ResetContext(TUniquePtr<FHttpServerResponse> && Response)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504581)

Комментарий исходника

```
Resets the internal state.  
Should be called before every write.

@param Response The response to be written
```

<a id="sym-1504591"></a>

## FHttpConnectionResponseWriteContext::IsMultipleWriteStream

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 47 · function

```
bool FHttpConnectionResponseWriteContext::IsMultipleWriteStream() const
```

AST · строки 47–47

```
47 Возвращает Response.IsValid() && EnumHasAnyFlags(Response->Flags, EHttpServerResponseFlags::MultipleWriteStream)
```

<a id="sym-1504592"></a>

## FHttpConnectionResponseWriteContext::HasAdditionalWrites

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 54 · function

```
bool FHttpConnectionResponseWriteContext::HasAdditionalWrites() const
```

AST · строки 54–54

```
54 Возвращает Response.IsValid() && EnumHasAllFlags(Response->Flags, EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites)
```

<a id="sym-1504593"></a>

## FHttpConnectionResponseWriteContext::ShouldCloseAfterWrite

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 61 · function

```
bool FHttpConnectionResponseWriteContext::ShouldCloseAfterWrite() const
```

AST · строки 61–61

```
61 Возвращает Response.IsValid() && EnumHasAnyFlags(Response->Flags, EHttpServerResponseFlags::CloseAfterWrite)
```

<a id="sym-1504594"></a>

## FHttpConnectionResponseWriteContext::WriteBytes

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 73 · prototype

```
bool FHttpConnectionResponseWriteContext::WriteBytes(const uint8 * Bytes,int32 BytesLen,int32 & OutBytesWritten)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504583)

Комментарий исходника

```
Writes the caller-supplied Bytes up to BytesLen as permitted by the socket

@param  Bytes The bytes to write
@param  The desired number of bytes to write
@param  OutBytesWritten The number of bytes actually written
@return true if the write was successful, false otherwise
```

<a id="sym-1504595"></a>

## FHttpConnectionResponseWriteContext::IsWriteHeaderComplete

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 80 · prototype

```
bool FHttpConnectionResponseWriteContext::IsWriteHeaderComplete() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504584)

Комментарий исходника

```
Determines whether the header has been completely written
@return true if the header has been completely written, false otherwise
```

<a id="sym-1504596"></a>

## FHttpConnectionResponseWriteContext::IsWriteBodyComplete

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 86 · prototype

```
bool FHttpConnectionResponseWriteContext::IsWriteBodyComplete() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504585)

Комментарий исходника

```
Determines whether the body has been completely written
@return true if the body has been completely written, false otherwise
```

<a id="sym-1504597"></a>

## FHttpConnectionResponseWriteContext::SerializeHeadersUtf8

Source/Runtime/Online/HTTPServer/Private/HttpConnectionResponseWriteContext.h, строка 96 · prototype

```
TArray<uint8> FHttpConnectionResponseWriteContext::SerializeHeadersUtf8(HttpVersion::EHttpServerHttpVersion HttpVersion,EHttpServerResponseCodes ResponseCode,const TMap<FString,TArray<FString>> & HeadersMap)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504586)

Комментарий исходника

```
Creates a UTF8-serialized HTTP header in byte representation

@param  HttpVersion  The HTTP version
@param  ResponseCode The HTTP response code
@param  HeadersMap   The associative header key to values map
@return              The UTF8-encoded byte representation
```

<a id="sym-1504598"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 13 · function

```
DEFINE_LOG_CATEGORY(LogHttpListener)
```

Границы Ctags · строки 13–20

```
17 Вызывает check(InListenPort > 0)
18 Записывает в ListenPort значение InListenPort
19 Записывает в Router значение MakeShared<FHttpRouter>()
```

<a id="sym-1504599"></a>

## FHttpListener::~FHttpListener

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 22 · function

```
FHttpListener::~FHttpListener()
```

AST · строки 22–33

```
24 Вызывает check(!ListenSocket)
25 Вызывает check(!bIsListening)
27 Объявляет — const bool bRequestGracefulExit = false;
28 Перебор — for (const auto& Connection : Connections)
30   Вызывает Connection->RequestDestroy(bRequestGracefulExit)
32 Вызывает Connections.Empty()
```

<a id="sym-1504600"></a>

## FHttpListener::StartListening

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 38 · function

```
bool FHttpListener::StartListening()
```

AST · строки 38–129

```
40 Вызывает check(!ListenSocket)
41 Вызывает check(!bIsListening)
43 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
44 Если (nullptr == SocketSubsystem)
46   Вызывает UE_LOGF(LogHttpListener, Error, "HttpListener - SocketSubsystem Initialization Failed")
48   Возвращает false
51 Объявляет — FUniqueSocket NewSocket = SocketSubsystem->CreateUniqueSocket(NAME_Stream, TEXT("HttpListenerSocket"));
52 Если (!NewSocket)
54   Вызывает UE_LOGF(LogHttpListener, Error, "HttpListener - Unable to allocate stream socket")
56   Возвращает false
59 Вызывает NewSocket->SetNonBlocking(true)
62 Объявляет — TSharedRef<FInternetAddr> BindAddress = SocketSubsystem->CreateInternetAddr();
63 Записывает в Config значение FHttpServerConfig::GetListenerConfig(ListenPort)
64 Если (0 == Config.BindAddress.Compare(TEXT("any"), ESearchCase::IgnoreCase))
66   Вызывает BindAddress->SetAnyAddress()
68 Иначе
68   Если (0 == Config.BindAddress.Compare(TEXT("localhost"), ESearchCase::IgnoreCase))
70     Вызывает BindAddress->SetLoopbackAddress()
72   Иначе
74     Объявляет — bool bIsValidAddress = false;
75     Вызывает BindAddress->SetIp(*(Config.BindAddress), bIsValidAddress)
76     Если (!bIsValidAddress)
78       Вызывает UE_LOGF(LogHttpListener, Error, "HttpListener detected invalid bind address (%ls:%u)", *Config.BindAddress, ListenPort)
81       Возвращает false
85 Если (!BindAddress->IsPortValid(ListenPort))
87   Вызывает UE_LOGF(LogHttpListener, Error, "HttpListener detected invalid port %u", ListenPort)
90   Возвращает false
92 Вызывает BindAddress->SetPort(ListenPort)
94 Если (Config.bReuseAddressAndPort)
96   Вызывает NewSocket->SetReuseAddr(true)
99 Если (!NewSocket->Bind(*BindAddress))
101   Вызывает UE_LOGF(LogHttpListener, Error, "HttpListener unable to bind to %ls", *BindAddress->ToString(true))
104   Возвращает false
107 Объявляет — int32 ActualBufferSize;
108 Вызывает NewSocket->SetSendBufferSize(Config.BufferSize, ActualBufferSize)
109 Если (ActualBufferSize < Config.BufferSize)
111   Вызывает UE_LOGF(LogHttpListener, Log, "HttpListener unable to set desired buffer size (%d): Limited to %d", Config.BufferSize, ActualBufferSize)
116 Если (!NewSocket->Listen(Config.ConnectionsBacklogSize))
118   Вызывает UE_LOGF(LogHttpListener, Error, "HttpListener unable to listen on socket")
120   Возвращает false
123 Записывает в bIsListening значение true
124 Записывает в ListenSocket значение MoveTemp(NewSocket)
125 Вызывает UE_LOGF(LogHttpListener, Log, "Created new HttpListener on %ls", *BindAddress->ToString(true))
128 Возвращает true
```

<a id="sym-1504601"></a>

## FHttpListener::StopListening

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 131 · function

```
void FHttpListener::StopListening()
```

AST · строки 131–150

```
133 Вызывает check(bIsListening)
136 Если (ListenSocket)
138   Вызывает UE_LOGF(LogHttpListener, Log, "HttpListener stopping listening on Port %u", ListenPort)
141   Вызывает ListenSocket.Reset()
143 Записывает в bIsListening значение false
145 Объявляет — const bool bRequestGracefulExit = true;
146 Перебор — for (const auto& Connection : Connections)
148   Вызывает Connection->RequestDestroy(bRequestGracefulExit)
```

<a id="sym-1504602"></a>

## FHttpListener::Tick

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 152 · function

```
void FHttpListener::Tick(float DeltaTime)
```

AST · строки 152–165

```
154 Если (bIsListening)
157   Вызывает AcceptConnections()
160   Вызывает TickConnections(DeltaTime)
163   Вызывает RemoveDestroyedConnections()
```

<a id="sym-1504603"></a>

## FHttpListener::HasPendingConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 167 · function

```
bool FHttpListener::HasPendingConnections() const
```

AST · строки 167–180

```
169 Перебор — for (const auto& Connection : Connections)
171   Выбор ветви — switch (Connection->GetState())
173     Ветка EHttpConnectionState::Reading
174     Ветка EHttpConnectionState::AwaitingProcessing
175     Ветка EHttpConnectionState::Writing
176       Возвращает true
179 Возвращает false
```

<a id="sym-1504604"></a>

## FHttpListener::AcceptConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 185 · function

```
void FHttpListener::AcceptConnections()
```

AST · строки 185–227

```
187 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpListener_AcceptConnections)
188 Вызывает check(ListenSocket)
190 Цикл — for (int32 i = 0; i < Config.MaxConnectionsAcceptPerFrame; ++i)
193   Объявляет — bool bHasPendingConnection = false;
194   Если (!ListenSocket->HasPendingConnection(bHasPendingConnection))
196     Вызывает UE_LOGF(LogHttpListener, Error, "ListenSocket failed to query pending connection")
198     Завершает вызов без значения
201   Если (bHasPendingConnection)
203     Объявляет — FSocket* IncomingConnection = ListenSocket->Accept(TEXT("HttpRequest"));
205     Если (nullptr == IncomingConnection)
207       Объявляет — ESocketErrors ErrorCode = ESocketErrors::SE_NO_ERROR;
208       Объявляет — FString ErrorStr = "SocketSubsystem Unavialble";
210       Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
211       Если (SocketSubsystem)
213         Записывает в ErrorCode значение SocketSubsystem->GetLastErrorCode()
214         Записывает в ErrorStr значение SocketSubsystem->GetSocketError()
216       Вызывает UE_LOGF(LogHttpListener, Error, "Error accepting expected connection [%d] %ls", (int32)ErrorCode, *ErrorStr)
218       Завершает вызов без значения
221     Вызывает IncomingConnection->SetNonBlocking(true)
222     Объявляет — TSharedPtr<FHttpConnection> Connection = MakeShared<FHttpConnection>(IncomingConnection, Router, ListenPort, NumConnectionsAccepted++);
224     Вызывает Connections.Add(Connection)
```

<a id="sym-1504605"></a>

## FHttpListener::TickConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 229 · function

```
void FHttpListener::TickConnections(float DeltaTime)
```

AST · строки 229–256

```
231 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpListener_TickConnections)
232 Перебор — for (const auto& Connection : Connections)
234   Вызывает check(Connection.IsValid())
236   Выбор ветви — switch (Connection->GetState())
238     Ветка EHttpConnectionState::AwaitingRead
239     Ветка EHttpConnectionState::Reading
240       Вызывает Connection->Tick(DeltaTime)
241       Выходит из ближайшего цикла или switch — break;
245 Перебор — for (const auto& Connection : Connections)
247   Вызывает check(Connection.IsValid())
249   Выбор ветви — switch (Connection->GetState())
251     Ветка EHttpConnectionState::Writing
252       Вызывает Connection->Tick(DeltaTime)
253       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1504606"></a>

## FHttpListener::RemoveDestroyedConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.cpp, строка 258 · function

```
void FHttpListener::RemoveDestroyedConnections()
```

AST · строки 258–270

```
260 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpListener_RemoveDestroyedConnections)
261 Цикл — for (auto ConnectionsIter = Connections.CreateIterator(); ConnectionsIter; ++ConnectionsIter)
264   Если (EHttpConnectionState::Destroyed == ConnectionsIter->Get()->GetState())
266     Вызывает ConnectionsIter.RemoveCurrent()
267     Переходит к следующей итерации — continue;
```

<a id="sym-1504607"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpListener,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504608"></a>

## FHttpListener::FHttpListener

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 25 · prototype

```
FHttpListener::FHttpListener(uint32 InListenPort)
```

Комментарий исходника

```
Constructor

 @param InListenPort The port on which to listen for incoming connections
```

<a id="sym-1504609"></a>

## FHttpListener::~FHttpListener

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 30 · prototype

```
FHttpListener::~FHttpListener()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504599)

Комментарий исходника

```
Destructor
```

<a id="sym-1504610"></a>

## FHttpListener::StartListening

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 37 · prototype

```
bool FHttpListener::StartListening()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504600)

Комментарий исходника

```
Starts listening for and accepting incoming connections

@return true if the listener was able to start listening, false otherwise
```

<a id="sym-1504611"></a>

## FHttpListener::StopListening

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 42 · prototype

```
void FHttpListener::StopListening()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504601)

Комментарий исходника

```
Stops listening for and accepting incoming connections
```

<a id="sym-1504612"></a>

## FHttpListener::Tick

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 49 · prototype

```
void FHttpListener::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504602)

Комментарий исходника

```
Tick the listener to otherwise commence connection flows

@param DeltaTime The elapsed time since the last tick
```

<a id="sym-1504613"></a>

## FHttpListener::HasPendingConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 56 · prototype

```
bool FHttpListener::HasPendingConnections() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504603)

Комментарий исходника

```
Determines whether this listener has pending connections in-flight

@return true if there are pending connections, false otherwise
```

<a id="sym-1504614"></a>

## FHttpListener::IsListening

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 62 · function

```
bool FHttpListener::IsListening() const
```

AST · строки 62–65

```
64 Возвращает bIsListening
```

<a id="sym-1504615"></a>

## FHttpListener::GetRouter

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 71 · function

```
TSharedPtr<IHttpRouter> FHttpListener::GetRouter() const
```

AST · строки 71–74

```
73 Возвращает Router
```

<a id="sym-1504616"></a>

## FHttpListener::AcceptConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 81 · prototype

```
void FHttpListener::AcceptConnections()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504604)

Комментарий исходника

```
Accepts available connection(s)
```

<a id="sym-1504617"></a>

## FHttpListener::TickConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 88 · prototype

```
void FHttpListener::TickConnections(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504605)

Комментарий исходника

```
Ticks connections in reading/writing phases

@param DeltaTime The elapsed time since the last tick
```

<a id="sym-1504618"></a>

## FHttpListener::RemoveDestroyedConnections

Source/Runtime/Online/HTTPServer/Private/HttpListener.h, строка 93 · prototype

```
void FHttpListener::RemoveDestroyedConnections()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504606)

Комментарий исходника

```
Removes connections that have been destroyed
```

<a id="sym-1504619"></a>

## FHttpPath::FHttpPath

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 4 · function

```
FHttpPath::FHttpPath()
```

AST · строки 4–6

```
5 Пустое тело функции.
```

<a id="sym-1504620"></a>

## FHttpPath::FHttpPath

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 8 · function

```
FHttpPath::FHttpPath(FString InPath)
```

AST · строки 8–12

```
9 Инициализирует — :Path(MoveTemp(InPath))
11 Вызывает NormalizePath()
```

<a id="sym-1504621"></a>

## FHttpPath::GetPath

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 14 · function

```
const FString & FHttpPath::GetPath() const
```

Границы Ctags · строки 14–17

```
16 Возвращает Path
```

<a id="sym-1504622"></a>

## FHttpPath::ParsePathTokens

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 19 · function

```
uint32 FHttpPath::ParsePathTokens(TArray<FString> & OutPathTokens) const
```

AST · строки 19–22

```
21 Возвращает Path.ParseIntoArray(OutPathTokens, TEXT("/"), true)
```

<a id="sym-1504623"></a>

## FHttpPath::SetPath

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 24 · function

```
void FHttpPath::SetPath(FString NewPath)
```

AST · строки 24–28

```
26 Записывает в Path значение NewPath
27 Вызывает NormalizePath()
```

<a id="sym-1504624"></a>

## FHttpPath::IsValidPath

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 30 · function

```
bool FHttpPath::IsValidPath() const
```

AST · строки 30–52

```
32 Если (IsRoot())
34   Возвращает false
36 Если (!Path.StartsWith(TEXT("/")))
38   Возвращает false
41 Объявляет — auto IsInvalidUriChar = [](TCHAR C) { return (C <= 32) || (C >= 127) || (C == TEXT(' ')) || (C == TEXT(',')) || (C == TEXT('\\')) || (C == TEXT('<')) || (C == TEXT('>')) || (C == TEXT(']')) || (C == TEXT('[')) || (C == TEXT('}')) || (C == TEXT('{')) || (C == TEXT('#')) || (C == TEXT('|')) || (C == TEXT('^')); };
51 Возвращает (INDEX_NONE == Path.FindLastCharByPredicate(IsInvalidUriChar))
```

<a id="sym-1504625"></a>

## FHttpPath::IsValidPath::__anon8c53d97a0102

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 42 · function

```
FHttpPath::IsValidPath::__anon8c53d97a0102(TCHAR C)
```

Лямбда AST · строки 42–49

```
41 Захват лямбды — []
43 Возвращает (C <= 32) || (C >= 127) || (C == TEXT(' ')) || (C == TEXT(',')) || (C == TEXT('\\')) || (C == TEXT('<')) || (C == TEXT('>')) || (C == TEXT(']')) || (C == TEXT('[')) || (C == TEXT('}')) || (C == TEXT('{')) || (C == TEXT('#')) || (C == TEXT('|')) || (C == TEXT('^'))
```

<a id="sym-1504626"></a>

## FHttpPath::IsRoot

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 54 · function

```
bool FHttpPath::IsRoot() const
```

AST · строки 54–57

```
56 Возвращает Path == TEXT("/")
```

<a id="sym-1504627"></a>

## FHttpPath::MakeRelative

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 59 · function

```
void FHttpPath::MakeRelative(const FString & OtherPath)
```

AST · строки 59–75

```
61 Если (OtherPath == TEXT("/"))
63   Завершает вызов без значения
66 Если (Path == OtherPath)
68   Вызывает Path.RemoveAt(1, Path.Len() - 1, EAllowShrinking::No)
71 Если (Path.StartsWith(OtherPath))
73   Вызывает Path.RemoveAt(0, OtherPath.Len(), EAllowShrinking::No)
```

<a id="sym-1504628"></a>

## FHttpPath::NormalizePath

Source/Runtime/Online/HTTPServer/Private/HttpPath.cpp, строка 77 · function

```
void FHttpPath::NormalizePath()
```

AST · строки 77–83

```
79 Если (!IsRoot() && Path.EndsWith(TEXT("/")))
81   Вызывает Path.RemoveFromEnd(TEXT("/"))
```

<a id="sym-1504629"></a>

## FHttpRequestHandlerIterator::FHttpRequestHandlerIterator

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.cpp, строка 7 · function

```
FHttpRequestHandlerIterator::FHttpRequestHandlerIterator(TSharedPtr<FHttpServerRequest> InRequest,const FHttpRequestHandlerRegistrar & InRequestHandlerRegistrar,TArray<FHttpRequestHandler> InRequestPreprocessors)
```

AST · строки 7–16

```
11 Инициализирует — : HttpPathIterator(InRequest->RelativePath) , Request(MoveTemp(InRequest)) , RequestHandlerRegistrar(InRequestHandlerRegistrar) , RequestPreprocessors(MoveTemp(InRequestPreprocessors))
15 Пустое тело функции.
```

<a id="sym-1504630"></a>

## FHttpRequestHandlerIterator::Next

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.cpp, строка 18 · function

```
const FHttpRequestHandler * const FHttpRequestHandlerIterator::Next()
```

AST · строки 18–46

```
20 Если (RequestPreprocessors.IsValidIndex(CurrentPreprocessorIndex))
22   Возвращает &RequestPreprocessors[CurrentPreprocessorIndex++]
25 Цикл с условием — while (HttpPathIterator.HasNext())
28   Объявляет — const auto& NextRoute = HttpPathIterator.Next();
31   Объявляет — FRouteQueryResult QueryResult = RequestHandlerRegistrar.QueryRoute(NextRoute, Request->Verb, &HttpPathIterator.ParsedTokens);
32   Если (!QueryResult)
35     Переходит к следующей итерации — continue;
37   Объявляет — const FHttpRouteHandle& RouteHandle = QueryResult.RouteHandle;
40   Вызывает Request->RelativePath.MakeRelative(NextRoute)
41   Записывает в Request->PathParams значение MoveTemp(QueryResult.PathParams)
43   Возвращает &(RouteHandle->Handler)
45 Возвращает nullptr
```

<a id="sym-1504631"></a>

## FHttpRequestHandlerIterator::FHttpPathIterator::FHttpPathIterator

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.cpp, строка 48 · function

```
FHttpRequestHandlerIterator::FHttpPathIterator::FHttpPathIterator(const FHttpPath & HttpPath)
```

Границы Ctags · строки 48–51

```
50 Записывает в NextPath значение HttpPath.GetPath()
```

<a id="sym-1504632"></a>

## FHttpRequestHandlerIterator::FHttpPathIterator::HasNext

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.cpp, строка 53 · function

```
bool FHttpRequestHandlerIterator::FHttpPathIterator::HasNext() const
```

Возвращает результат применения оператора ! к bLastIteration.

Границы Ctags · строки 53–56

```
55 Возвращает !bLastIteration
```

<a id="sym-1504633"></a>

## FHttpRequestHandlerIterator::FHttpPathIterator::Next

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.cpp, строка 58 · function

```
const FString & FHttpRequestHandlerIterator::FHttpPathIterator::Next()
```

Границы Ctags · строки 58–84

```
61 Вызывает check(!bLastIteration)
63 Если (!bFirstIteration)
65   Объявляет — int32 SlashIndex = 0;
66   Если (NextPath.FindLastChar(TCHAR('/'), SlashIndex))
68     Вызывает ParsedTokens.Insert(NextPath.RightChop(SlashIndex + 1), 0)
69     Вызывает NextPath.RemoveAt(SlashIndex, NextPath.Len() - SlashIndex, EAllowShrinking::No)
71     Если (0 == NextPath.Len())
73       Вызывает NextPath.AppendChar(TCHAR('/'))
74       Записывает в bLastIteration значение true
77   Иначе
79     Записывает в bLastIteration значение true
82 Записывает в bFirstIteration значение false
83 Возвращает NextPath
```

<a id="sym-1504634"></a>

## FHttpRequestHandlerIterator::FHttpPathIterator::FHttpPathIterator

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.h, строка 28 · prototype

```
FHttpRequestHandlerIterator::FHttpPathIterator::FHttpPathIterator(const FHttpPath & HttpPath)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504631)

Комментарий исходника

```
Constructor
@param HttpPath The iterator starting path
```

<a id="sym-1504635"></a>

## FHttpRequestHandlerIterator::FHttpPathIterator::Next

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.h, строка 34 · prototype

```
const FString & FHttpRequestHandlerIterator::FHttpPathIterator::Next()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504633)

Комментарий исходника

```
Gets the next route 
@return The base path of the current path
```

<a id="sym-1504636"></a>

## FHttpRequestHandlerIterator::FHttpPathIterator::HasNext

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.h, строка 40 · prototype

```
bool FHttpRequestHandlerIterator::FHttpPathIterator::HasNext() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504632)

Комментарий исходника

```
Determines whether there is a Next() path to get
@return true if there is a next path, false otherwise
```

<a id="sym-1504637"></a>

## FHttpRequestHandlerIterator::FHttpRequestHandlerIterator

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.h, строка 58 · prototype

```
FHttpRequestHandlerIterator::FHttpRequestHandlerIterator(TSharedPtr<FHttpServerRequest> InRequest,const FHttpRequestHandlerRegistrar & InRequestHandlerRegistrar,TArray<FHttpRequestHandler> InRequestPreprocessors={})
```

[Разбор связанной реализации](symbols-1505.md#sym-1504629)

Комментарий исходника

```
Constructor
```

<a id="sym-1504638"></a>

## FHttpRequestHandlerIterator::Next

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerIterator.h, строка 64 · prototype

```
const FHttpRequestHandler * const FHttpRequestHandlerIterator::Next()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504630)

Комментарий исходника

```
Determines the next registered request handler
@return The next registered request handler if found, nullptr otherwise
```

<a id="sym-1504639"></a>

## HttpPathUtils::GetStaticPathSection

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 13 · function

```
FString HttpPathUtils::GetStaticPathSection(const FString & InPath)
```

AST · строки 13–31

```
15 Объявляет — FString Path;
16 Объявляет — int32 Index = INDEX_NONE;
17 Если (InPath.FindChar(TEXT(':'), Index))
19   Если (Index != 1)
21     Записывает в Path значение InPath.Left(Index - 1)
23   Иначе
26     Записывает в Path значение TEXT("/")
30 Возвращает Path
```

<a id="sym-1504640"></a>

## HttpPathUtils::GetDynamicPathSection

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 36 · function

```
FString HttpPathUtils::GetDynamicPathSection(const FString & InPath)
```

AST · строки 36–46

```
38 Объявляет — FString Path;
39 Объявляет — int32 Index = INDEX_NONE;
40 Если (InPath.FindChar(TEXT(':'), Index))
42   Записывает в Path значение InPath.RightChop(Index)
45 Возвращает Path
```

<a id="sym-1504641"></a>

## FHttpRequestHandlerRegistrar::AddRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 49 · function

```
void FHttpRequestHandlerRegistrar::AddRoute(const FHttpRouteHandle & Handle)
```

AST · строки 49–63

```
51 Объявляет — FString StaticPathSection = HttpPathUtils::GetStaticPathSection(Handle->Path);
53 Если (!StaticPathSection.IsEmpty())
55   Объявляет — TArray<FDynamicRouteHandleWrapper>& Handles = DynamicRoutes.FindOrAdd(StaticPathSection);
56   Вызывает Handles.Emplace(Handle)
58 Иначе
60   Объявляет — TArray<FHttpRouteHandle>& Handles = StaticRoutes.FindOrAdd(Handle->Path);
61   Вызывает Handles.Add(Handle)
```

<a id="sym-1504642"></a>

## FHttpRequestHandlerRegistrar::RemoveRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 65 · function

```
void FHttpRequestHandlerRegistrar::RemoveRoute(const FHttpRouteHandle & Handle)
```

AST · строки 65–71

```
67 Если (!RemoveStaticRoute(Handle->Path, Handle->Verbs))
69   Вызывает RemoveDynamicRoute(Handle->Path, Handle->Verbs)
```

<a id="sym-1504643"></a>

## FHttpRequestHandlerRegistrar::ContainsRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 73 · function

```
bool FHttpRequestHandlerRegistrar::ContainsRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 73–81

```
75 Если (ContainsStaticRoute(RoutePath.GetPath(), Verb))
77   Возвращает true
80 Возвращает ContainsDynamicRoute(RoutePath.GetPath(), Verb)
```

<a id="sym-1504644"></a>

## FHttpRequestHandlerRegistrar::QueryRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 83 · function

```
FRouteQueryResult FHttpRequestHandlerRegistrar::QueryRoute(const FString & Query,EHttpServerRequestVerbs Verb,const TArray<FString> * ParsedTokens) const
```

AST · строки 83–119

```
85 Если (ParsedTokens && ParsedTokens->Num())
87   Если (const TArray<FDynamicRouteHandleWrapper>* DynamicPathHandles = DynamicRoutes.Find(Query))
89     Перебор — for (const FDynamicRouteHandleWrapper& Wrapper : *DynamicPathHandles)
91       Объявляет — const TArray<FString>& DynamicTemplateTokens = Wrapper.DynamicPathSectionTokens;
92       Если (DynamicTemplateTokens.Num() != ParsedTokens->Num())
94         Переходит к следующей итерации — continue;
98       Если (MatchesPath(*ParsedTokens, DynamicTemplateTokens) && (Verb & Wrapper.Handle->Verbs) != EHttpServerRequestVerbs::VERB_NONE)
100         Возвращает { Wrapper.Handle, ParsePathParameters(*ParsedTokens, DynamicTemplateTokens)}
107 Если (const TArray<FHttpRouteHandle>* Handles = StaticRoutes.Find(Query))
109   Цикл — for (auto HandleIt = Handles->CreateConstIterator(); HandleIt; ++HandleIt)
111     Если (((*HandleIt)->Verbs & Verb) != EHttpServerRequestVerbs::VERB_NONE)
113       Возвращает FRouteQueryResult{ *HandleIt }
118 Возвращает FRouteQueryResult()
```

<a id="sym-1504645"></a>

## FHttpRequestHandlerRegistrar::FindStaticRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 121 · function

```
TTuple<TArray<FHttpRouteHandle> *,int64> FHttpRequestHandlerRegistrar::FindStaticRoute(const FString & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 121–140

```
123 Объявляет — TTuple<TArray<FHttpRouteHandle>*, int64> RouteLocation;
124 Записывает в RouteLocation.Key значение nullptr
125 Записывает в RouteLocation.Value значение -1
127 Если (TArray<FHttpRouteHandle>* Handles = StaticRoutes.Find(RoutePath))
129   Записывает в RouteLocation.Key значение Handles
130   Цикл — for (auto HandleIt = Handles->CreateConstIterator(); HandleIt; ++HandleIt)
132     Если ((*HandleIt)->Path == RoutePath && ((*HandleIt)->Verbs & Verb) != EHttpServerRequestVerbs::VERB_NONE)
134       Записывает в RouteLocation.Value значение HandleIt.GetIndex()
139 Возвращает RouteLocation
```

<a id="sym-1504646"></a>

## FHttpRequestHandlerRegistrar::FindDynamicRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 142 · function

```
TTuple<TArray<FHttpRequestHandlerRegistrar::FDynamicRouteHandleWrapper> *,int64> FHttpRequestHandlerRegistrar::FindDynamicRoute(const FString & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 142–164

```
144 Объявляет — TTuple<TArray<FDynamicRouteHandleWrapper>*, int64> RouteLocation;
145 Записывает в RouteLocation.Key значение nullptr
146 Записывает в RouteLocation.Value значение -1
148 Если (TArray<FDynamicRouteHandleWrapper>* Wrappers = DynamicRoutes.Find(HttpPathUtils::GetStaticPathSection(RoutePath)))
150   Записывает в RouteLocation.Key значение Wrappers
152   Объявляет — FString DynamicPathSection = HttpPathUtils::GetDynamicPathSection(RoutePath);
153   Цикл — for (auto WrapperIt = Wrappers->CreateConstIterator(); WrapperIt; ++WrapperIt)
155     Если (WrapperIt->Handle->Path == DynamicPathSection && (WrapperIt->Handle->Verbs & Verb) != EHttpServerRequestVerbs::VERB_NONE)
158       Записывает в RouteLocation.Value значение WrapperIt.GetIndex()
163 Возвращает RouteLocation
```

<a id="sym-1504647"></a>

## FHttpRequestHandlerRegistrar::ContainsStaticRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 166 · function

```
bool FHttpRequestHandlerRegistrar::ContainsStaticRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 166–170

```
168 Объявляет — TTuple<TArray<FHttpRouteHandle>*, int64> RouteLocation = FindStaticRoute(RoutePath.GetPath(), Verb);
169 Возвращает RouteLocation.Key && RouteLocation.Value >= 0
```

<a id="sym-1504648"></a>

## FHttpRequestHandlerRegistrar::ContainsDynamicRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 172 · function

```
bool FHttpRequestHandlerRegistrar::ContainsDynamicRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 172–176

```
174 Объявляет — TTuple<TArray<FDynamicRouteHandleWrapper>*, int64> RouteLocation = FindDynamicRoute(RoutePath.GetPath(), Verb);
175 Возвращает RouteLocation.Key && RouteLocation.Value >= 0
```

<a id="sym-1504649"></a>

## FHttpRequestHandlerRegistrar::RemoveStaticRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 178 · function

```
bool FHttpRequestHandlerRegistrar::RemoveStaticRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 178–187

```
180 Объявляет — TTuple<TArray<FHttpRouteHandle>*, int64> RouteLocation = FindStaticRoute(RoutePath.GetPath(), Verb);
181 Если (RouteLocation.Key && RouteLocation.Value >= 0)
183   Вызывает RouteLocation.Key->RemoveAt(RouteLocation.Value)
184   Возвращает true
186 Возвращает false
```

<a id="sym-1504650"></a>

## FHttpRequestHandlerRegistrar::RemoveDynamicRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 189 · function

```
bool FHttpRequestHandlerRegistrar::RemoveDynamicRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

AST · строки 189–197

```
191 Объявляет — TTuple<TArray<FDynamicRouteHandleWrapper>*, int64> RouteLocation = FindDynamicRoute(RoutePath.GetPath(), Verb);
192 Если (RouteLocation.Key && RouteLocation.Value >= 0)
194   Возвращает true
196 Возвращает false
```

<a id="sym-1504651"></a>

## FHttpRequestHandlerRegistrar::MatchesPath

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 199 · function

```
bool FHttpRequestHandlerRegistrar::MatchesPath(const TArray<FString> & InPath,const TArray<FString> & TemplatePath) const
```

AST · строки 199–222

```
201 Объявляет — auto PathIt = InPath.CreateConstIterator();
202 Объявляет — auto TemplateIt = TemplatePath.CreateConstIterator();
204 Цикл с условием — while (PathIt && TemplateIt)
206   Объявляет — const FString& TestPathToken = *(PathIt++);
207   Объявляет — const FString& PathToMatchToken = *(TemplateIt++);
209   Если (PathToMatchToken[0] != TEXT(':') && TestPathToken != PathToMatchToken)
211     Возвращает false
216 Если (PathIt || TemplateIt)
218   Возвращает false
221 Возвращает true
```

<a id="sym-1504652"></a>

## FHttpRequestHandlerRegistrar::ParsePathParameters

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 224 · function

```
TMap<FString,FString> FHttpRequestHandlerRegistrar::ParsePathParameters(const TArray<FString> & InPath,const TArray<FString> & TemplatePath) const
```

AST · строки 224–243

```
226 Объявляет — TMap<FString, FString> PathParameters;
228 Объявляет — auto PathIt = InPath.CreateConstIterator();
229 Объявляет — auto TemplateIt = TemplatePath.CreateConstIterator();
231 Цикл с условием — while (PathIt && TemplateIt)
233   Объявляет — const FString& TestPathToken = *(PathIt++);
234   Объявляет — const FString& PathToMatchToken = *(TemplateIt++);
236   Если (PathToMatchToken[0] == TEXT(':'))
238     Вызывает PathParameters.Add(PathToMatchToken.RightChop(1), FGenericPlatformHttp::UrlDecode(TestPathToken))
242 Возвращает PathParameters
```

<a id="sym-1504653"></a>

## FHttpRequestHandlerRegistrar::FDynamicRouteHandleWrapper::FDynamicRouteHandleWrapper

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.cpp, строка 245 · function

```
FHttpRequestHandlerRegistrar::FDynamicRouteHandleWrapper::FDynamicRouteHandleWrapper(FHttpRouteHandle InHandle)
```

Границы Ctags · строки 245–250

```
248 Объявляет — FString DynamicPathSection = HttpPathUtils::GetDynamicPathSection(Handle->Path);
249 Вызывает DynamicPathSection.ParseIntoArray(DynamicPathSectionTokens, TEXT("/"))
```

<a id="sym-1504654"></a>

## FRouteQueryResult::operator bool

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 15 · function

```
FRouteQueryResult::operator bool()
```

Границы Ctags · строки 15–18

```
17 Возвращает !!RouteHandle
```

<a id="sym-1504655"></a>

## FHttpRequestHandlerRegistrar::AddRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 42 · prototype

```
void FHttpRequestHandlerRegistrar::AddRoute(const FHttpRouteHandle & Handle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504641)

Комментарий исходника

```
Add a route to the registrar.
@param Handle The new route's handle.
```

<a id="sym-1504656"></a>

## FHttpRequestHandlerRegistrar::RemoveRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 48 · prototype

```
void FHttpRequestHandlerRegistrar::RemoveRoute(const FHttpRouteHandle & Handle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504642)

Комментарий исходника

```
Remove a route from the registrar.
@param Handle The handle of the route to delete.
```

<a id="sym-1504657"></a>

## FHttpRequestHandlerRegistrar::ContainsRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 56 · prototype

```
bool FHttpRequestHandlerRegistrar::ContainsRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504643)

Комментарий исходника

```
Check if the registrar contains a route.
@param RoutePath the HttpPath of the target route.
@param Verb the verb associated with the target route.
@return Whether the route was found.
```

<a id="sym-1504658"></a>

## FHttpRequestHandlerRegistrar::QueryRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 65 · prototype

```
FRouteQueryResult FHttpRequestHandlerRegistrar::QueryRoute(const FString & Query,EHttpServerRequestVerbs Verb,const TArray<FString> * Parsedtokens=nullptr) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504644)

Комментарий исходника

```
Query the registrar for a route, parsing the path parameters if any.
@param Query the path to search for in the registry.
@param Verb the handler's verb to look for. (A route might have multiple handlers each with a different verb.)
@param ParsedTokens An optional list of tokens that were removed from the end of the path.
@return The query's result, indicating if a match was found and parsed path parameters.
```

<a id="sym-1504659"></a>

## FHttpRequestHandlerRegistrar::FDynamicRouteHandleWrapper::FDynamicRouteHandleWrapper

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 69 · prototype

```
FHttpRequestHandlerRegistrar::FDynamicRouteHandleWrapper::FDynamicRouteHandleWrapper(FHttpRouteHandle Handle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504653)

<a id="sym-1504660"></a>

## FHttpRequestHandlerRegistrar::FindStaticRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 81 · prototype

```
TTuple<TArray<FHttpRouteHandle> *,int64> FHttpRequestHandlerRegistrar::FindStaticRoute(const FString & RoutePath,EHttpServerRequestVerbs Verb)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504645)

Комментарий исходника

```
Find a static route in the registrar. 
@return The route's container and index.
```

<a id="sym-1504661"></a>

## FHttpRequestHandlerRegistrar::FindDynamicRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 87 · prototype

```
TTuple<TArray<FDynamicRouteHandleWrapper> *,int64> FHttpRequestHandlerRegistrar::FindDynamicRoute(const FString & RoutePath,EHttpServerRequestVerbs Verb)
```

Комментарий исходника

```
Find a dynamic route in the registrar. 
@return The route's container and index.
```

<a id="sym-1504662"></a>

## FHttpRequestHandlerRegistrar::ContainsStaticRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 90 · prototype

```
bool FHttpRequestHandlerRegistrar::ContainsStaticRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504647)

Комментарий исходника

```
Checks if the registrar contains a static route given a path and verb.
```

<a id="sym-1504663"></a>

## FHttpRequestHandlerRegistrar::ContainsDynamicRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 93 · prototype

```
bool FHttpRequestHandlerRegistrar::ContainsDynamicRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504648)

Комментарий исходника

```
Checks if the registrar contains a dynamic route given a path and verb.
```

<a id="sym-1504664"></a>

## FHttpRequestHandlerRegistrar::RemoveStaticRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 96 · prototype

```
bool FHttpRequestHandlerRegistrar::RemoveStaticRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504649)

Комментарий исходника

```
Removes a static route given a path and verb.
```

<a id="sym-1504665"></a>

## FHttpRequestHandlerRegistrar::RemoveDynamicRoute

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 99 · prototype

```
bool FHttpRequestHandlerRegistrar::RemoveDynamicRoute(const FHttpPath & RoutePath,EHttpServerRequestVerbs Verb)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504650)

Комментарий исходника

```
Removes a dynamic route given a path and verb.
```

<a id="sym-1504666"></a>

## FHttpRequestHandlerRegistrar::MatchesPath

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 102 · prototype

```
bool FHttpRequestHandlerRegistrar::MatchesPath(const TArray<FString> & InPath,const TArray<FString> & TemplatePath) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504651)

Комментарий исходника

```
Checks whether a given path template matches an input path.
```

<a id="sym-1504667"></a>

## FHttpRequestHandlerRegistrar::ParsePathParameters

Source/Runtime/Online/HTTPServer/Private/HttpRequestHandlerRegistrar.h, строка 104 · prototype

```
TMap<FString,FString> FHttpRequestHandlerRegistrar::ParsePathParameters(const TArray<FString> & InPath,const TArray<FString> & TemplatePath) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504652)

Комментарий исходника

```
Extract the path parameters from the path.
```

<a id="sym-1504668"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHttpRouter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1504669"></a>

## FHttpRouter::Query

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 14 · function

```
bool FHttpRouter::Query(const TSharedPtr<FHttpServerRequest> & Request,const FHttpResultCallback & OnProcessingComplete)
```

AST · строки 14–37

```
16 Объявляет — bool bRequestHandled = false;
18 Объявляет — TArray<FHttpRequestHandler> PreprocessorsArray;
19 Вызывает RequestPreprocessors.GenerateValueArray(PreprocessorsArray)
20 Объявляет — FHttpRequestHandlerIterator Iterator(Request, RequestHandlerRegistrar, MoveTemp(PreprocessorsArray));
21 Цикл с условием — while (const FHttpRequestHandler* RequestHandlerPtr = Iterator.Next())
23   Если (!RequestHandlerPtr->IsBound())
25     Вызывает UE_LOGF(LogHttpRouter, Verbose, "Skipping an unbound FHttpRequestHandler.")
26     Переходит к следующей итерации — continue;
29   Записывает в bRequestHandled значение RequestHandlerPtr->Execute(*Request, OnProcessingComplete)
30   Если (bRequestHandled)
32     Выходит из ближайшего цикла или switch — break;
36 Возвращает bRequestHandled
```

<a id="sym-1504670"></a>

## FHttpRouter::BindRoute

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 39 · function

```
FHttpRouteHandle FHttpRouter::BindRoute(const FHttpPath & HttpPath,const EHttpServerRequestVerbs & HttpVerbs,const FHttpRequestHandler & Handler)
```

AST · строки 39–53

```
41 Вызывает check(HttpPath.IsValidPath())
42 Вызывает check(EHttpServerRequestVerbs::VERB_NONE != HttpVerbs)
44 Если (RequestHandlerRegistrar.ContainsRoute(HttpPath, HttpVerbs))
46   Возвращает nullptr
49 Объявляет — auto RouteHandle = MakeShared<FHttpRouteHandleInternal>(HttpPath.GetPath(), HttpVerbs, Handler);
50 Вызывает RequestHandlerRegistrar.AddRoute(RouteHandle)
52 Возвращает RouteHandle
```

<a id="sym-1504671"></a>

## FHttpRouter::UnbindRoute

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 55 · function

```
void FHttpRouter::UnbindRoute(const FHttpRouteHandle & RouteHandle)
```

AST · строки 55–68

```
57 Если (!ensure(RouteHandle.IsValid()))
59   Завершает вызов без значения
62 Если (FRouteQueryResult QueryResult = RequestHandlerRegistrar.QueryRoute(RouteHandle->Path, RouteHandle->Verbs))
65   Вызывает check(QueryResult.RouteHandle == RouteHandle)
66   Вызывает RequestHandlerRegistrar.RemoveRoute(RouteHandle)
```

<a id="sym-1504672"></a>

## FHttpRouter::RegisterRequestPreprocessor

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 70 · function

```
FDelegateHandle FHttpRouter::RegisterRequestPreprocessor(FHttpRequestHandler RequestPreprocessor)
```

AST · строки 70–75

```
72 Объявляет — FDelegateHandle Handle = FDelegateHandle(FDelegateHandle::GenerateNewHandle);
73 Вызывает RequestPreprocessors.Add(Handle, MoveTemp(RequestPreprocessor))
74 Возвращает Handle
```

<a id="sym-1504673"></a>

## FHttpRouter::UnregisterRequestPreprocessor

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 77 · function

```
void FHttpRouter::UnregisterRequestPreprocessor(const FDelegateHandle & RequestPreprocessorHandle)
```

Передаёт управление RequestPreprocessors.Remove с аргументами RequestPreprocessorHandle. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает RequestPreprocessors.Remove(RequestPreprocessorHandle)
```

<a id="sym-1504674"></a>

## FHttpRouter::CreateRequestHandlerIterator

Source/Runtime/Online/HTTPServer/Private/HttpRouter.cpp, строка 82 · function

```
FHttpRequestHandlerIterator FHttpRouter::CreateRequestHandlerIterator(const TSharedPtr<FHttpServerRequest> & Request) const
```

AST · строки 82–88

```
84 Объявляет — TArray<FHttpRequestHandler> PreprocessorsArray;
85 Вызывает RequestPreprocessors.GenerateValueArray(PreprocessorsArray)
86 Объявляет — FHttpRequestHandlerIterator Iterator(Request, RequestHandlerRegistrar, MoveTemp(PreprocessorsArray));
87 Возвращает Iterator
```

<a id="sym-1504675"></a>

## FHttpRouter::Query

Source/Runtime/Online/HTTPServer/Private/HttpRouter.h, строка 17 · prototype

```
bool FHttpRouter::Query(const TSharedPtr<FHttpServerRequest> & Request,const FHttpResultCallback & OnProcessingComplete)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504669)

Комментарий исходника

```
IHttpRouter Overrides
```

<a id="sym-1504676"></a>

## FHttpRouter::BindRoute

Source/Runtime/Online/HTTPServer/Private/HttpRouter.h, строка 18 · prototype

```
FHttpRouteHandle FHttpRouter::BindRoute(const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504670)

<a id="sym-1504677"></a>

## FHttpRouter::UnbindRoute

Source/Runtime/Online/HTTPServer/Private/HttpRouter.h, строка 19 · prototype

```
void FHttpRouter::UnbindRoute(const FHttpRouteHandle & RouteHandle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504671)

<a id="sym-1504678"></a>

## FHttpRouter::RegisterRequestPreprocessor

Source/Runtime/Online/HTTPServer/Private/HttpRouter.h, строка 20 · prototype

```
FDelegateHandle FHttpRouter::RegisterRequestPreprocessor(FHttpRequestHandler RequestPreprocessor)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504672)

<a id="sym-1504679"></a>

## FHttpRouter::UnregisterRequestPreprocessor

Source/Runtime/Online/HTTPServer/Private/HttpRouter.h, строка 21 · prototype

```
void FHttpRouter::UnregisterRequestPreprocessor(const FDelegateHandle & RequestPreprocessorHandle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504673)

<a id="sym-1504680"></a>

## FHttpRouter::CreateRequestHandlerIterator

Source/Runtime/Online/HTTPServer/Private/HttpRouter.h, строка 28 · prototype

```
FHttpRequestHandlerIterator FHttpRouter::CreateRequestHandlerIterator(const TSharedPtr<FHttpServerRequest> & Request) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504674)

Комментарий исходника

```
Creates a request handler iterator to facilitate http routing
@param Request The basis request for which matching request handlers are found
@return The instantiated FHttpRequestHandlerIterator
```

<a id="sym-1504681"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogHttpServerConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1504682"></a>

## FHttpServerConfig::OnConfigSectionsChanged

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.cpp, строка 30 · function

```
void FHttpServerConfig::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 30–45

```
32 Объявляет — using namespace FHttpServerConfigCache;
34 Если (IniFilename == GEngineIni)
36   Если (SectionNames.Contains(IniSectionNameHTTPServerConnections))
38     Записывает в bConnectionsCacheDirty значение true
40   Если (SectionNames.Contains(IniSectionNameHTTPServerListeners))
42     Записывает в bListenersCacheDirty значение true
```

<a id="sym-1504683"></a>

## FHttpServerConfig::GetListenerConfig

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.cpp, строка 47 · function

```
const FHttpServerListenerConfig FHttpServerConfig::GetListenerConfig(uint32 Port)
```

AST · строки 47–106

```
49 Объявляет — using namespace FHttpServerConfigCache;
51 Если (!ConfigSectionChangedHandle.IsValid())
53   Записывает в ConfigSectionChangedHandle значение FCoreDelegates::TSOnConfigSectionsChanged().AddStatic(FHttpServerConfig::OnConfigSectionsChanged)
57 Если (bListenersCacheDirty)
60   Вызывает GConfig->GetString(*IniSectionNameHTTPServerListeners, TEXT("DefaultBindAddress"), CacheListenerConfig.BindAddress, GEngineIni)
61   Вызывает GConfig->GetInt(*IniSectionNameHTTPServerListeners, TEXT("DefaultBufferSize"), CacheListenerConfig.BufferSize, GEngineIni)
62   Вызывает GConfig->GetInt(*IniSectionNameHTTPServerListeners, TEXT("DefaultConnectionsBacklogSize"), CacheListenerConfig.ConnectionsBacklogSize, GEngineIni)
63   Вызывает GConfig->GetInt(*IniSectionNameHTTPServerListeners, TEXT("DefaultMaxConnectionsAcceptPerFrame"), CacheListenerConfig.MaxConnectionsAcceptPerFrame, GEngineIni)
64   Если (!GConfig->GetBool(*IniSectionNameHTTPServerListeners, TEXT("DefaultReuseAddressAndPort"), CacheListenerConfig.bReuseAddressAndPort, GEngineIni))
66     Записывает в CacheListenerConfig.bReuseAddressAndPort значение CVarHttpServerDefaultReuseAddressAndPortEnabled.GetValueOnAnyThread()
69   Вызывает GConfig->GetArray(*IniSectionNameHTTPServerListeners, TEXT("ListenerOverrides"), CacheListenerConfigs, GEngineIni)
71   Записывает в bListenersCacheDirty значение false
75 Объявляет — FHttpServerListenerConfig Config(CacheListenerConfig);
78 Перебор — for(FString ListenerConfigStr : CacheListenerConfigs)
80   Вызывает ListenerConfigStr.TrimStartAndEndInline()
81   Вызывает ListenerConfigStr.ReplaceInline(TEXT("("), TEXT(""))
82   Вызывает ListenerConfigStr.ReplaceInline(TEXT(")"), TEXT(""))
85   Объявляет — uint32 ConfiguredPort = 0;
86   Если (!FParse::Value(*ListenerConfigStr, TEXT("Port="), ConfiguredPort))
88     Вызывает UE_LOGF(LogHttpServerConfig, Error, "ListenerOverride: %ls does not specify required Port parameter", *ListenerConfigStr)
91     Переходит к следующей итерации — continue;
94   Если (Port == ConfiguredPort)
97     Вызывает FParse::Value(*ListenerConfigStr, TEXT("BindAddress="), Config.BindAddress)
98     Вызывает FParse::Value(*ListenerConfigStr, TEXT("BufferSize="), Config.BufferSize)
99     Вызывает FParse::Value(*ListenerConfigStr, TEXT("ConnectionsBacklogSize="), Config.ConnectionsBacklogSize)
100     Вызывает FParse::Value(*ListenerConfigStr, TEXT("MaxConnectionsAcceptPerFrame="), Config.MaxConnectionsAcceptPerFrame)
101     Вызывает FParse::Bool(*ListenerConfigStr, TEXT("ReuseAddressAndPort="), Config.bReuseAddressAndPort)
102     Выходит из ближайшего цикла или switch — break;
105 Возвращает Config
```

<a id="sym-1504684"></a>

## FHttpServerConfig::GetConnectionConfig

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.cpp, строка 108 · function

```
const FHttpServerConnectionConfig FHttpServerConfig::GetConnectionConfig()
```

AST · строки 108–125

```
110 Объявляет — using namespace FHttpServerConfigCache;
112 Если (!ConfigSectionChangedHandle.IsValid())
114   Записывает в ConfigSectionChangedHandle значение FCoreDelegates::TSOnConfigSectionsChanged().AddStatic(FHttpServerConfig::OnConfigSectionsChanged)
117 Если (bConnectionsCacheDirty)
120   Вызывает GConfig->GetFloat(*IniSectionNameHTTPServerConnections, TEXT("BeginReadWaitTimeMS"), CacheConnectionConfig.BeginReadWaitTimeMS, GEngineIni)
121   Записывает в bConnectionsCacheDirty значение false
124 Возвращает CacheConnectionConfig
```

<a id="sym-1504685"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpServerConfig,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504686"></a>

## FHttpServerConfig::GetListenerConfig

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.h, строка 38 · prototype

```
const FHttpServerListenerConfig FHttpServerConfig::GetListenerConfig(uint32 Port)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504683)

Комментарий исходника

```
Gets the listener configuration for the caller-supplied Port

@param Port The respective listener port
@return The per-port configuration if configured, or default configuration
```

<a id="sym-1504687"></a>

## FHttpServerConfig::GetConnectionConfig

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.h, строка 45 · prototype

```
const FHttpServerConnectionConfig FHttpServerConfig::GetConnectionConfig()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504684)

Комментарий исходника

```
Gets the connection configuration

@return The configuration if configured, or default configuration
```

<a id="sym-1504688"></a>

## FHttpServerConfig::OnConfigSectionsChanged

Source/Runtime/Online/HTTPServer/Private/HttpServerConfig.h, строка 50 · prototype

```
void FHttpServerConfig::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504682)

Комментарий исходника

```
Callback when the IniConfig is updated so that the internal cache can be updated
```

<a id="sym-1504689"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogHttpServerModule)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1504690"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FHttpServerModule,HTTPServer)
```

[Одноимённые определения макроса](macros.md#macro-656)

Комментарий исходника

```
FHttpServerModule
```

<a id="sym-1504691"></a>

## FHttpServerModule::FHttpServerModule

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 25 · function

```
FHttpServerModule::FHttpServerModule()
```

AST · строки 25–28

```
26 Инициализирует — : Impl(new FHttpServerModuleImpl)
27 Пустое тело функции.
```

<a id="sym-1504692"></a>

## FHttpServerModule::~FHttpServerModule

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 30 · function

```
FHttpServerModule::~FHttpServerModule()
```

AST · строки 30–34

```
32 Операция — delete Impl
33 Записывает в Impl значение nullptr
```

<a id="sym-1504693"></a>

## FHttpServerModule::StartupModule

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 36 · function

```
void FHttpServerModule::StartupModule()
```

Выполняет присваивание Singleton из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в Singleton значение this
```

<a id="sym-1504694"></a>

## FHttpServerModule::ShutdownModule

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 41 · function

```
void FHttpServerModule::ShutdownModule()
```

AST · строки 41–50

```
44 Вызывает StopAllListeners()
47 Вызывает Impl->Listeners.Empty()
49 Записывает в Singleton значение nullptr
```

<a id="sym-1504695"></a>

## FHttpServerModule::StartAllListeners

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 52 · function

```
void FHttpServerModule::StartAllListeners()
```

AST · строки 52–68

```
54 Записывает в Impl->bHttpListenersEnabled значение true
56 Вызывает UE_LOGF(LogHttpServerModule, Log, "Starting all listeners...")
59 Перебор — for (const auto& Listener : Impl->Listeners)
61   Если (!Listener.Value->IsListening())
63     Вызывает Listener.Value->StartListening()
66 Вызывает UE_LOGF(LogHttpServerModule, Log, "All listeners started")
```

<a id="sym-1504696"></a>

## FHttpServerModule::StopAllListeners

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 70 · function

```
void FHttpServerModule::StopAllListeners()
```

AST · строки 70–88

```
72 Вызывает UE_LOGF(LogHttpServerModule, Log, "Stopping all listeners...")
75 Записывает в Impl->bHttpListenersEnabled значение false
77 Перебор — for (const auto& Listener : Impl->Listeners)
79   Если (Listener.Value->IsListening())
81     Вызывает Listener.Value->StopListening()
85 Вызывает UE_LOGF(LogHttpServerModule, Log, "All listeners stopped")
```

<a id="sym-1504697"></a>

## FHttpServerModule::HasPendingListeners

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 90 · function

```
bool FHttpServerModule::HasPendingListeners() const
```

AST · строки 90–100

```
92 Перебор — for (const auto& Listener : Impl->Listeners)
94   Если (Listener.Value->HasPendingConnections())
96     Возвращает true
99 Возвращает false
```

<a id="sym-1504698"></a>

## FHttpServerModule::IsAvailable

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 102 · function

```
bool FHttpServerModule::IsAvailable()
```

Результат определяет оператор != для левого операнда nullptr и правого операнда Singleton.

AST · строки 102–105

```
104 Возвращает nullptr != Singleton
```

<a id="sym-1504699"></a>

## FHttpServerModule::Get

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 107 · function

```
FHttpServerModule & FHttpServerModule::Get()
```

Границы Ctags · строки 107–116

```
109 Если (nullptr == Singleton)
111   Вызывает check(IsInGameThread())
112   Вызывает FModuleManager::LoadModuleChecked<FHttpServerModule>("HTTPServer")
114 Вызывает check(Singleton)
115 Возвращает *Singleton
```

<a id="sym-1504700"></a>

## FHttpServerModule::GetHttpRouter

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 118 · function

```
TSharedPtr<IHttpRouter> FHttpServerModule::GetHttpRouter(uint32 Port,bool bFailOnBindFailure)
```

AST · строки 118–180

```
120 Вызывает check(Singleton == this)
122 Объявляет — bool bFailedToListen = false;
125 Объявляет — TUniquePtr<FHttpListener>* ExistingListener = Impl->Listeners.Find(Port);
126 Если (ExistingListener)
128   Если (Impl->bHttpListenersEnabled)
133     Если (ExistingListener->Get()->IsListening())
135       Вызывает UE_LOGF(LogHttpServerModule, Verbose, "[%ls] found an existing, active listener for port %d", ANSI_TO_TCHAR(__FUNCTION__), Port)
136       Возвращает ExistingListener->Get()->GetRouter()
138     Иначе
141       Вызывает UE_LOGF(LogHttpServerModule, Error, "[%ls] the existing listener for port %d is not listening/bound and listeners are still enabled", ANSI_TO_TCHAR(__FUNCTION__), Port)
143       Вызывает Impl->Listeners.Remove(Port)
146   Иначе
148     Вызывает UE_LOGF(LogHttpServerModule, Verbose, "[%ls] found an existing listener for port %d but listeners are currently disabled", ANSI_TO_TCHAR(__FUNCTION__), Port)
149     Возвращает ExistingListener->Get()->GetRouter()
154 Вызывает UE_LOGF(LogHttpServerModule, VeryVerbose, "[%ls] creating a new listener for port %d", ANSI_TO_TCHAR(__FUNCTION__), Port)
155 Объявляет — TUniquePtr<FHttpListener> NewListener = MakeUnique<FHttpListener>(Port);
158 Если (Impl->bHttpListenersEnabled)
160   Если (!NewListener->StartListening())
162     Вызывает UE_LOGF(LogHttpServerModule, Warning, "[%ls] failed to start listening on port %d! (bFailOnBindFailure? %ls)", ANSI_TO_TCHAR(__FUNCTION__), Port, *LexToString(bFailOnBindFailure))
163     Записывает в bFailedToListen значение true
167 Если (bFailedToListen && bFailOnBindFailure)
172   Возвращает nullptr
174 Иначе
177   Объявляет — const auto& NewListenerRef = Impl->Listeners.Add(Port, MoveTemp(NewListener));
178   Возвращает NewListenerRef->GetRouter()
```

<a id="sym-1504701"></a>

## FHttpServerModule::Tick

Source/Runtime/Online/HTTPServer/Private/HttpServerModule.cpp, строка 182 · function

```
bool FHttpServerModule::Tick(float DeltaTime)
```

AST · строки 182–195

```
184 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpServerModule_Tick)
185 Вызывает check(Singleton == this)
187 Если (Impl->bHttpListenersEnabled)
189   Перебор — for (const auto& Listener : Impl->Listeners)
191     Вызывает Listener.Value->Tick(DeltaTime)
194 Возвращает true
```

<a id="sym-1504702"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 9 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(const FString & Text,const FString & ContentType)
```

AST · строки 9–23

```
11 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
12 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
14 Объявляет — FTCHARToUTF8 ConvertToUtf8(*Text);
15 Объявляет — const uint8* ConvertToUtf8Bytes = (reinterpret_cast<const uint8*>(ConvertToUtf8.Get()));
16 Вызывает Response->Body.Append(ConvertToUtf8Bytes, ConvertToUtf8.Length())
18 Объявляет — FString Utf8CharsetContentType = FString::Printf(TEXT("%s;charset=utf-8"), *ContentType);
19 Объявляет — TArray<FString> ContentTypeValue = { MoveTemp(Utf8CharsetContentType) };
20 Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_TYPE, MoveTemp(ContentTypeValue))
22 Возвращает Response
```

<a id="sym-1504703"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 25 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(const FUtf8String & Text,const FString & ContentType)
```

AST · строки 25–38

```
27 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
28 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
30 Объявляет — const uint8* Utf8Bytes = (reinterpret_cast<const uint8*>(Text.GetCharArray().GetData()));
31 Вызывает Response->Body.Append(Utf8Bytes, Text.Len())
33 Объявляет — FString Utf8CharsetContentType = FString::Printf(TEXT("%s;charset=utf-8"), *ContentType);
34 Объявляет — TArray<FString> ContentTypeValue = { MoveTemp(Utf8CharsetContentType) };
35 Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_TYPE, MoveTemp(ContentTypeValue))
37 Возвращает Response
```

<a id="sym-1504704"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 40 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(FUtf8String && Text,const FString & ContentType)
```

AST · строки 40–59

```
42 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
43 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
45 Записывает в Response->Body значение TArray<uint8>(MoveTemp(Text.GetCharArray()))
46 Вызывает Text.Empty()
49 Если (!Response->Body.IsEmpty() && Response->Body.Last() == 0)
51   Вызывает Response->Body.Pop(EAllowShrinking::No)
54 Объявляет — FString Utf8CharsetContentType = FString::Printf(TEXT("%s;charset=utf-8"), *ContentType);
55 Объявляет — TArray<FString> ContentTypeValue = { MoveTemp(Utf8CharsetContentType) };
56 Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_TYPE, MoveTemp(ContentTypeValue))
58 Возвращает Response
```

<a id="sym-1504705"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 61 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(TArray<uint8> && RawBytes,FString ContentType)
```

AST · строки 61–69

```
63 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>(MoveTemp(RawBytes));
64 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
66 Объявляет — TArray<FString> ContentTypeValue = { MoveTemp(ContentType) };
67 Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_TYPE, MoveTemp(ContentTypeValue))
68 Возвращает Response
```

<a id="sym-1504706"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 71 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(const TArrayView<uint8> & RawBytes,FString ContentType)
```

AST · строки 71–80

```
73 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
74 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
75 Вызывает Response->Body.Append(RawBytes.GetData(), RawBytes.Num())
77 Объявляет — TArray<FString> ContentTypeValue = { MoveTemp(ContentType) };
78 Вызывает Response->Headers.Add(UE_HTTP_SERVER_HEADER_KEYS_CONTENT_TYPE, MoveTemp(ContentTypeValue))
79 Возвращает Response
```

<a id="sym-1504707"></a>

## FHttpServerResponse::Ok

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 82 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Ok()
```

AST · строки 82–87

```
84 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
85 Записывает в Response->Code значение EHttpServerResponseCodes::NoContent
86 Возвращает Response
```

<a id="sym-1504708"></a>

## FHttpServerResponse::Error

Source/Runtime/Online/HTTPServer/Private/HttpServerResponse.cpp, строка 89 · function

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Error(EHttpServerResponseCodes ResponseCode,const FString & ErrorCode,const FString & ErrorMessage)
```

AST · строки 89–98

```
92 Объявляет — const FString ErrorCodeEscaped = ErrorCode.ReplaceCharWithEscapedChar();
93 Объявляет — const FString ErrorMessageEscaped = ErrorMessage.ReplaceCharWithEscapedChar();
94 Объявляет — const FString ResponseBody = FString::Printf(TEXT("{\"errorCode\": \"%s\", \"errorMessage\": \"%s\"}"), *ErrorCodeEscaped, *ErrorMessageEscaped);
95 Объявляет — auto Response = Create(ResponseBody, TEXT("application/json"));
96 Записывает в Response->Code значение ResponseCode
97 Возвращает Response
```

<a id="sym-1504709"></a>

## IHttpRouter::~IHttpRouter

Source/Runtime/Online/HTTPServer/Private/IHttpRouter.cpp, строка 5 · function

```
IHttpRouter::~IHttpRouter()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1504710"></a>

## FHttpServerIntegrationTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 23 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerIntegrationTest,"System.Online.HttpServer.Integration",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerIntegrationTest::RunTest(const FString & Parameters)
```

AST · строки 23–73

```
25 Объявляет — const uint32 HttpRouterPort = 8888;
26 Объявляет — const uint32 InvalidHttpRouterPort = TNumericLimits<uint16>::Max() + 1;
27 Объявляет — const FHttpPath HttpPath(TEXT("/TestHttpServer"));
30 Объявляет — TSharedPtr<IHttpRouter> HttpRouter = FHttpServerModule::Get().GetHttpRouter(HttpRouterPort);
31 Вызывает TestTrue(TEXT("HttpRouter.IsValid()"), HttpRouter.IsValid())
34 Объявляет — TSharedPtr<IHttpRouter> DuplicateHttpRouter = FHttpServerModule::Get().GetHttpRouter(HttpRouterPort);
35 Вызывает TestEqual(TEXT("HttpRouter Duplicates"), HttpRouter, DuplicateHttpRouter)
38 Объявляет — TSharedPtr<IHttpRouter> ValidHttpRouterOnFail = FHttpServerModule::Get().GetHttpRouter(InvalidHttpRouterPort /*, bFailOnBindFailure = false */);
39 Вызывает TestTrue(TEXT("HttpRouter is NOT null on bind failure by default"), ValidHttpRouterOnFail.IsValid())
42 Объявляет — const FHttpRequestHandler RequestHandler = FHttpRequestHandler::CreateLambda([](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) { return true; });
46 Объявляет — FHttpRouteHandle HttpRouteHandle = HttpRouter->BindRoute(HttpPath, EHttpServerRequestVerbs::VERB_GET, RequestHandler);
47 Вызывает TestTrue(TEXT("HttpRouteHandle.IsValid()"), HttpRouteHandle.IsValid())
50 Объявляет — FHttpRouteHandle DuplicateHandle = HttpRouter->BindRoute(HttpPath, EHttpServerRequestVerbs::VERB_GET, RequestHandler);
51 Вызывает TestFalse(TEXT("HttpRouteHandle Duplicated"), DuplicateHandle.IsValid())
55 Вызывает AddExpectedError(TEXT("HttpListener detected invalid port"), EAutomationExpectedErrorFlags::Contains, 2)
56 Вызывает FHttpServerModule::Get().StartAllListeners()
59 Вызывает AddExpectedError(TEXT("is not listening/bound and listeners are still enabled"), EAutomationExpectedErrorFlags::Contains, 1)
61 Объявляет — TSharedPtr<IHttpRouter> InvalidHttpRouterOnFail = FHttpServerModule::Get().GetHttpRouter(InvalidHttpRouterPort, /* bFailOnBindFailure = */ true);
62 Вызывает TestFalse(TEXT("HttpRouter is null on bind failure if requested"), InvalidHttpRouterOnFail.IsValid())
69 Вызывает FHttpServerModule::Get().StopAllListeners()
71 Вызывает HttpRouter->UnbindRoute(HttpRouteHandle)
72 Возвращает true
```

<a id="sym-1504711"></a>

## FHttpServerIntegrationTest::RunTest::__anon7d768cf90102

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 43 · function

```
FHttpServerIntegrationTest::RunTest::__anon7d768cf90102(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — []
44 Возвращает true
```

<a id="sym-1504712"></a>

## FHttpServerPathParametersTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 76 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerPathParametersTest,"System.Online.HttpServer.PathParameters",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerPathParametersTest::RunTest(const FString & Parameters)
```

AST · строки 76–174

```
78 Операция — enum EExpectedQueryResult { ShouldMatch, ShouldNotMatch }
84 Операция — using EVerb = EHttpServerRequestVerbs;
86 Операция — struct FHttpPathTest { FHttpPathTest(EVerb InQueryVerb, FString InTestQuery, EVerb InTargetRouteVerb, FString InTargetRoute, EExpectedQueryResult InExpectedResult) : QueryVerb(InQueryVerb) , TestQuery(MoveTemp(InTestQuery)) , TargetRouteVerb(InTargetRouteVerb) , TargetRoute(MoveTemp(InTargetRoute)) , bRouteQueried(false) , bExpectedResult(InExpectedResult) { } void SetHandler() { Handler = FHttpRequestHandler::CreateLambda([this](const FHttpServerRequest&, const FHttpResultCallback&) { bRouteQueried = true; return true; }); } EVerb QueryVerb; FString TestQuery; EVerb TargetRouteVerb; FHttpPath TargetRoute; FHttpRequestHandler Handler; bool bRouteQueried; EExpectedQueryResult bExpectedResult; }
117 Объявляет — auto Callback = [](TUniquePtr<FHttpServerResponse>) {};
119 Объявляет — TArray<FHttpPathTest> Tests;
122 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/staticroute"), EVerb::VERB_GET, TEXT("/staticroute"), ShouldMatch)
123 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/"), EVerb::VERB_GET, TEXT("/"), ShouldMatch)
126 Вызывает Tests.Emplace(EVerb::VERB_PUT, TEXT("/putroute"), EVerb::VERB_PUT, TEXT("/putroute"), ShouldMatch)
127 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/otherputroute"), EVerb::VERB_PUT, TEXT("/otherputroute"), ShouldNotMatch)
128 Вызывает Tests.Emplace(EVerb::VERB_PUT, TEXT("/putdelete"), EVerb::VERB_PUT | EVerb::VERB_DELETE, TEXT("/putdelete"), ShouldMatch)
129 Вызывает Tests.Emplace(EVerb::VERB_DELETE, TEXT("/putdelete2"), EVerb::VERB_PUT | EVerb::VERB_DELETE, TEXT("/putdelete2"), ShouldMatch)
132 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/test/parm1value"), EVerb::VERB_GET, TEXT("/test/:parm1"), ShouldMatch)
133 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/test/p1v/test2/p2v"), EVerb::VERB_GET, TEXT("/test/:parm1/test2/:parm2"), ShouldMatch)
134 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/test/p1v/test2/p2v"), EVerb::VERB_GET, TEXT("/test/:parm1/test2/other"), ShouldNotMatch)
135 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/onevalue/twovalue/threevalue"), EVerb::VERB_GET, TEXT("/:a/:b/:c"), ShouldMatch)
138 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/route/static"), EVerb::VERB_GET, TEXT("/route/static"), ShouldMatch)
139 Вызывает Tests.Emplace(EVerb::VERB_GET, TEXT("/route/static"), EVerb::VERB_GET, TEXT("/route/:dynamic"), ShouldNotMatch)
142 Вызывает Tests.Emplace(EVerb::VERB_PUT, TEXT("/rt/static"), EVerb::VERB_GET | EVerb::VERB_PUT, TEXT("/rt/:dynamic"), ShouldMatch)
144 Объявляет — FHttpRequestHandlerRegistrar Registrar;
146 Перебор — for (FHttpPathTest& Test : Tests)
148   Вызывает Test.SetHandler()
149   Вызывает Registrar.AddRoute(MakeShared<FHttpRouteHandleInternal>(Test.TargetRoute.GetPath(), Test.TargetRouteVerb, Test.Handler))
152 Перебор — for (FHttpPathTest& Test : Tests)
155   Записывает в Test.bRouteQueried значение false
157   Объявляет — TSharedPtr<FHttpServerRequest> Request = MakeShared<FHttpServerRequest>();
158   Записывает в Request->Verb значение Test.QueryVerb
159   Записывает в Request->RelativePath значение Test.TestQuery
161   Объявляет — FHttpRequestHandlerIterator Iterator(Request, Registrar);
162   Если (const FHttpRequestHandler* RequestHandlerPtr = Iterator.Next())
164     Объявляет — [[maybe_unused]] bool bHandled = RequestHandlerPtr->Execute(*Request, Callback);
167   Если ((Test.bExpectedResult == ShouldMatch && !Test.bRouteQueried) || (Test.bExpectedResult == ShouldNotMatch && Test.bRouteQueried))
169     Вызывает AddError(FString::Printf(TEXT("Expected query %s to have result: %s when targeting route %s"), *Test.TestQuery, Test.bExpectedResult ? TEXT("true") : TEXT("false"), *Test.TargetRoute.GetPath()), 1)
173 Возвращает true
```

<a id="sym-1504713"></a>

## FHttpServerPathParametersTest::RunTest::FHttpPathTest::FHttpPathTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 88 · function

```
FHttpServerPathParametersTest::RunTest::FHttpPathTest::FHttpPathTest(EVerb InQueryVerb,FString InTestQuery,EVerb InTargetRouteVerb,FString InTargetRoute,EExpectedQueryResult InExpectedResult)
```

AST · строки 88–96

```
89 Инициализирует — : QueryVerb(InQueryVerb) , TestQuery(MoveTemp(InTestQuery)) , TargetRouteVerb(InTargetRouteVerb) , TargetRoute(MoveTemp(InTargetRoute)) , bRouteQueried(false) , bExpectedResult(InExpectedResult)
95 Пустое тело функции.
```

<a id="sym-1504714"></a>

## FHttpServerPathParametersTest::RunTest::FHttpPathTest::SetHandler

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 98 · function

```
void FHttpServerPathParametersTest::RunTest::FHttpPathTest::SetHandler()
```

AST · строки 98–105

```
100 Записывает в Handler значение FHttpRequestHandler::CreateLambda([this](const FHttpServerRequest&, const FHttpResultCallback&) { bRouteQueried = true; return true; })
```

<a id="sym-1504715"></a>

## FHttpServerPathParametersTest::RunTest::FHttpPathTest::SetHandler::__anon7d768cf90202

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 101 · function

```
FHttpServerPathParametersTest::RunTest::FHttpPathTest::SetHandler::__anon7d768cf90202(const FHttpServerRequest&, const FHttpResultCallback&)
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [this]
102 Записывает в bRouteQueried значение true
103 Возвращает true
```

<a id="sym-1504716"></a>

## FHttpServerPathParametersTest::RunTest::__anon7d768cf90302

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 117 · function

```
FHttpServerPathParametersTest::RunTest::__anon7d768cf90302(TUniquePtr<FHttpServerResponse>)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Пустое тело функции.
```

<a id="sym-1504717"></a>

## FHttpServerResponseStreamingConstructionTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 181 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerResponseStreamingConstructionTest,"System.Online.HttpServer.SSE.ResponseStreamingConstruction",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerResponseStreamingConstructionTest::RunTest(const FString & Parameters)
```

AST · строки 181–222

```
184 Вызывает TestEqual(TEXT("None is 0"), static_cast<uint8>(EHttpServerResponseFlags::None), (uint8)0)
185 Вызывает TestEqual(TEXT("MultipleWriteStream is 1"), static_cast<uint8>(EHttpServerResponseFlags::MultipleWriteStream), (uint8)1)
186 Вызывает TestEqual(TEXT("HasAdditionalWrites is 2"), static_cast<uint8>(EHttpServerResponseFlags::HasAdditionalWrites), (uint8)2)
187 Вызывает TestEqual(TEXT("SkipHeaderWrite is 4"), static_cast<uint8>(EHttpServerResponseFlags::SkipHeaderWrite), (uint8)4)
190 Объявляет — const EHttpServerResponseFlags Combined = EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites;
191 Вызывает TestTrue(TEXT("HasAnyFlags(Combined, MultipleWriteStream)"), EnumHasAnyFlags(Combined, EHttpServerResponseFlags::MultipleWriteStream))
192 Вызывает TestTrue(TEXT("HasAnyFlags(Combined, HasAdditionalWrites)"), EnumHasAnyFlags(Combined, EHttpServerResponseFlags::HasAdditionalWrites))
193 Вызывает TestTrue(TEXT("HasAllFlags(Combined, both)"), EnumHasAllFlags(Combined, Combined))
194 Вызывает TestFalse(TEXT("HasAllFlags(MultipleWriteStream alone, both)"), EnumHasAllFlags(EHttpServerResponseFlags::MultipleWriteStream, Combined))
197 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
198 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
199 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites
200 Записывает в Response->StreamingBodyQueue значение MakeShared<TQueue<TArray<uint8>, EQueueMode::Spsc>>()
201 Записывает в Response->StreamingBodyComplete значение MakeShared<TAtomic<bool>>(false)
203 Вызывает TestTrue(TEXT("StreamingBodyQueue is valid"), Response->StreamingBodyQueue.IsValid())
204 Вызывает TestTrue(TEXT("StreamingBodyComplete is valid"), Response->StreamingBodyComplete.IsValid())
205 Вызывает TestFalse(TEXT("StreamingBodyComplete initially false"), Response->StreamingBodyComplete->Load(EMemoryOrder::Relaxed))
208 Объявляет — const FString EventPayload = TEXT("data: hello\n\n");
209 Объявляет — FTCHARToUTF8 Utf8(*EventPayload);
210 Объявляет — TArray<uint8> EnqueuedData(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length());
211 Вызывает Response->StreamingBodyQueue->Enqueue(EnqueuedData)
213 Объявляет — TArray<uint8> DequeuedData;
214 Вызывает TestTrue(TEXT("Dequeue succeeds"), Response->StreamingBodyQueue->Dequeue(DequeuedData))
215 Вызывает TestEqual(TEXT("Dequeued data matches enqueued"), DequeuedData, EnqueuedData)
218 Вызывает Response->StreamingBodyComplete->Store(true, EMemoryOrder::Relaxed)
219 Вызывает TestTrue(TEXT("StreamingBodyComplete is true after store"), Response->StreamingBodyComplete->Load(EMemoryOrder::Relaxed))
221 Возвращает true
```

<a id="sym-1504718"></a>

## FHttpServerWriteContextFlagQueriesTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 225 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerWriteContextFlagQueriesTest,"System.Online.HttpServer.SSE.WriteContextFlagQueries",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerWriteContextFlagQueriesTest::RunTest(const FString & Parameters)
```

AST · строки 225–280

```
228 Объявляет — FHttpConnectionResponseWriteContext WriteContext(nullptr);
231 Вызывает TestFalse(TEXT("IsMultipleWriteStream before reset"), WriteContext.IsMultipleWriteStream())
232 Вызывает TestFalse(TEXT("HasAdditionalWrites before reset"), WriteContext.HasAdditionalWrites())
236 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
237 Записывает в Response->Flags значение EHttpServerResponseFlags::None
238 Вызывает WriteContext.ResetContext(MoveTemp(Response))
239 Вызывает TestFalse(TEXT("IsMultipleWriteStream with None"), WriteContext.IsMultipleWriteStream())
240 Вызывает TestFalse(TEXT("HasAdditionalWrites with None"), WriteContext.HasAdditionalWrites())
245 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
246 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream
247 Вызывает WriteContext.ResetContext(MoveTemp(Response))
248 Вызывает TestTrue(TEXT("IsMultipleWriteStream with MultipleWriteStream"), WriteContext.IsMultipleWriteStream())
249 Вызывает TestFalse(TEXT("HasAdditionalWrites with MultipleWriteStream only"), WriteContext.HasAdditionalWrites())
254 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
255 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites
256 Вызывает WriteContext.ResetContext(MoveTemp(Response))
257 Вызывает TestTrue(TEXT("IsMultipleWriteStream with both"), WriteContext.IsMultipleWriteStream())
258 Вызывает TestTrue(TEXT("HasAdditionalWrites with both"), WriteContext.HasAdditionalWrites())
263 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
264 Записывает в Response->Flags значение EHttpServerResponseFlags::HasAdditionalWrites
265 Вызывает WriteContext.ResetContext(MoveTemp(Response))
266 Вызывает TestFalse(TEXT("IsMultipleWriteStream with HasAdditionalWrites alone"), WriteContext.IsMultipleWriteStream())
267 Вызывает TestFalse(TEXT("HasAdditionalWrites without MultipleWriteStream"), WriteContext.HasAdditionalWrites())
272 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
273 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite
274 Вызывает WriteContext.ResetContext(MoveTemp(Response))
275 Вызывает TestTrue(TEXT("IsMultipleWriteStream with all flags"), WriteContext.IsMultipleWriteStream())
276 Вызывает TestTrue(TEXT("HasAdditionalWrites with all flags"), WriteContext.HasAdditionalWrites())
279 Возвращает true
```

<a id="sym-1504719"></a>

## HttpServerTestHelpers::FLoopbackSocketPair::Create

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 293 · function

```
bool HttpServerTestHelpers::FLoopbackSocketPair::Create()
```

AST · строки 293–366

```
295 Записывает в SocketSubsystem значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)
296 Если (!SocketSubsystem)
298   Возвращает false
302 Записывает в ListenerSocket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("TestListener"), false)
303 Если (!ListenerSocket)
305   Возвращает false
308 Объявляет — TSharedRef<FInternetAddr> ListenerAddr = SocketSubsystem->CreateInternetAddr();
309 Вызывает ListenerAddr->SetIp(0x7F000001)
310 Вызывает ListenerAddr->SetPort(0)
312 Если (!ListenerSocket->Bind(*ListenerAddr))
314   Вызывает Destroy()
315   Возвращает false
317 Если (!ListenerSocket->Listen(1))
319   Вызывает Destroy()
320   Возвращает false
324 Объявляет — TSharedRef<FInternetAddr> BoundAddr = SocketSubsystem->CreateInternetAddr();
325 Вызывает ListenerSocket->GetAddress(*BoundAddr)
326 Объявляет — int32 Port = BoundAddr->GetPort();
329 Записывает в ClientSocket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("TestClient"), false)
330 Если (!ClientSocket)
332   Вызывает Destroy()
333   Возвращает false
336 Объявляет — TSharedRef<FInternetAddr> ConnectAddr = SocketSubsystem->CreateInternetAddr();
337 Вызывает ConnectAddr->SetIp(0x7F000001)
338 Вызывает ConnectAddr->SetPort(Port)
339 Если (!ClientSocket->Connect(*ConnectAddr))
341   Вызывает Destroy()
342   Возвращает false
346 Объявляет — bool bHasPendingConnection = false;
347 Вызывает ListenerSocket->WaitForPendingConnection(bHasPendingConnection, FTimespan::FromSeconds(2.0))
348 Если (!bHasPendingConnection)
350   Вызывает Destroy()
351   Возвращает false
353 Записывает в ServerSocket значение ListenerSocket->Accept(TEXT("TestServerConn"))
354 Если (!ServerSocket)
356   Вызывает Destroy()
357   Возвращает false
361 Вызывает ServerSocket->SetNonBlocking(true)
362 Вызывает ClientSocket->SetNonBlocking(true)
364 Записывает в bValid значение true
365 Возвращает true
```

<a id="sym-1504720"></a>

## HttpServerTestHelpers::FLoopbackSocketPair::Destroy

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 368 · function

```
void HttpServerTestHelpers::FLoopbackSocketPair::Destroy()
```

AST · строки 368–389

```
370 Если (SocketSubsystem)
372   Если (ServerSocket)
374     Вызывает SocketSubsystem->DestroySocket(ServerSocket)
375     Записывает в ServerSocket значение nullptr
377   Если (ClientSocket)
379     Вызывает SocketSubsystem->DestroySocket(ClientSocket)
380     Записывает в ClientSocket значение nullptr
382   Если (ListenerSocket)
384     Вызывает SocketSubsystem->DestroySocket(ListenerSocket)
385     Записывает в ListenerSocket значение nullptr
388 Записывает в bValid значение false
```

<a id="sym-1504721"></a>

## HttpServerTestHelpers::FLoopbackSocketPair::~FLoopbackSocketPair

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 391 · function

```
HttpServerTestHelpers::FLoopbackSocketPair::~FLoopbackSocketPair()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает Destroy()
```

<a id="sym-1504722"></a>

## HttpServerTestHelpers::ReadAllFromSocket

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 398 · function

```
FString HttpServerTestHelpers::ReadAllFromSocket(FSocket * Socket,float WaitSeconds=0.5f)
```

AST · строки 398–421

```
401 Вызывает Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(WaitSeconds))
403 Объявляет — TArray<uint8> Buffer;
404 Объявляет — uint8 ReadBuf[4096];
405 Объявляет — int32 BytesRead = 0;
407 Цикл с условием — while (Socket->Recv(ReadBuf, sizeof(ReadBuf), BytesRead))
409   Если (BytesRead > 0)
411     Вызывает Buffer.Append(ReadBuf, BytesRead)
413   Иначе
415     Выходит из ближайшего цикла или switch — break;
419 Объявляет — FUTF8ToTCHAR Converter(reinterpret_cast<const ANSICHAR*>(Buffer.GetData()), Buffer.Num());
420 Возвращает FString(Converter.Length(), Converter.Get())
```

<a id="sym-1504723"></a>

## HttpServerTestHelpers::DriveWriteStream

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 424 · function

```
EHttpConnectionContextState HttpServerTestHelpers::DriveWriteStream(FHttpConnectionResponseWriteContext & WriteContext,int32 MaxIterations=1000)
```

AST · строки 424–436

```
426 Объявляет — EHttpConnectionContextState LastState = EHttpConnectionContextState::Continue;
427 Цикл — for (int32 i = 0; i < MaxIterations; ++i)
429   Записывает в LastState значение WriteContext.WriteStream(0.016f)
430   Если (LastState != EHttpConnectionContextState::Continue)
432     Возвращает LastState
435 Возвращает LastState
```

<a id="sym-1504724"></a>

## FHttpServerWriteContextStreamingTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 440 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerWriteContextStreamingTest,"System.Online.HttpServer.SSE.WriteContextStreaming",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerWriteContextStreamingTest::RunTest(const FString & Parameters)
```

AST · строки 440–671

```
442 Объявляет — using namespace HttpServerTestHelpers;
446 Объявляет — FLoopbackSocketPair Sockets;
447 Если (!TestTrue(TEXT("A: Socket pair created"), Sockets.Create()))
449   Возвращает false
452 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
454 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
455 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
456 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
457 Объявляет — const FString BodyStr = TEXT("hello");
458 Объявляет — FTCHARToUTF8 BodyUtf8(*BodyStr);
459 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(BodyUtf8.Get()), BodyUtf8.Length())
461 Вызывает WriteContext.ResetContext(MoveTemp(Response))
462 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
463 Вызывает TestEqual(TEXT("A: WriteStream returns Done"), State, EHttpConnectionContextState::Done)
465 Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket);
466 Вызывает TestTrue(TEXT("A: Response contains content-length"), Output.Contains(TEXT("content-length: 5")))
467 Вызывает TestTrue(TEXT("A: Response contains body"), Output.Contains(TEXT("hello")))
472 Объявляет — FLoopbackSocketPair Sockets;
473 Если (!TestTrue(TEXT("B: Socket pair created"), Sockets.Create()))
475   Возвращает false
478 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
480 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
481 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
482 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
483 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream
484 Объявляет — const FString EventStr = TEXT("event: ping\n\n");
485 Объявляет — FTCHARToUTF8 EventUtf8(*EventStr);
486 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(EventUtf8.Get()), EventUtf8.Length())
488 Вызывает WriteContext.ResetContext(MoveTemp(Response))
489 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
490 Вызывает TestEqual(TEXT("B: WriteStream returns Done"), State, EHttpConnectionContextState::Done)
492 Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket);
493 Вызывает TestFalse(TEXT("B: No content-length header for stream"), Output.Contains(TEXT("content-length")))
494 Вызывает TestTrue(TEXT("B: Body present"), Output.Contains(TEXT("event: ping")))
499 Объявляет — FLoopbackSocketPair Sockets;
500 Если (!TestTrue(TEXT("C: Socket pair created"), Sockets.Create()))
502   Возвращает false
505 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
507 Объявляет — TSharedPtr<TQueue<TArray<uint8>, EQueueMode::Spsc>> Queue = MakeShared<TQueue<TArray<uint8>, EQueueMode::Spsc>>();
511 Объявляет — const FString Chunk = TEXT("data: only\n\n");
512 Объявляет — FTCHARToUTF8 Utf8(*Chunk);
513 Объявляет — TArray<uint8> ChunkData(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length());
514 Вызывает Queue->Enqueue(MoveTemp(ChunkData))
517 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
518 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
519 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
520 Записывает в Response->StreamingBodyQueue значение Queue
521 Записывает в Response->StreamingBodyComplete значение MakeShared<TAtomic<bool>>(true)
523 Вызывает WriteContext.ResetContext(MoveTemp(Response))
524 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
525 Вызывает TestEqual(TEXT("C: WriteStream returns Done"), State, EHttpConnectionContextState::Done)
527 Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket);
528 Вызывает TestFalse(TEXT("C: No content-length for queue-based streaming"), Output.Contains(TEXT("content-length")))
529 Вызывает TestTrue(TEXT("C: Body present"), Output.Contains(TEXT("data: only")))
534 Объявляет — FLoopbackSocketPair Sockets;
535 Если (!TestTrue(TEXT("D: Socket pair created"), Sockets.Create()))
537   Возвращает false
540 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
542 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
543 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
544 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
545 Записывает в Response->Flags значение EHttpServerResponseFlags::SkipHeaderWrite
546 Объявляет — const FString ChunkStr = TEXT("data: chunk2\n\n");
547 Объявляет — FTCHARToUTF8 ChunkUtf8(*ChunkStr);
548 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(ChunkUtf8.Get()), ChunkUtf8.Length())
550 Вызывает WriteContext.ResetContext(MoveTemp(Response))
551 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
552 Вызывает TestEqual(TEXT("D: WriteStream returns Done"), State, EHttpConnectionContextState::Done)
554 Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket);
555 Вызывает TestFalse(TEXT("D: No HTTP status line"), Output.StartsWith(TEXT("HTTP/")))
556 Вызывает TestTrue(TEXT("D: Body content present"), Output.Contains(TEXT("data: chunk2")))
561 Объявляет — FLoopbackSocketPair Sockets;
562 Если (!TestTrue(TEXT("E: Socket pair created"), Sockets.Create()))
564   Возвращает false
567 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
569 Объявляет — TSharedPtr<TQueue<TArray<uint8>, EQueueMode::Spsc>> Queue = MakeShared<TQueue<TArray<uint8>, EQueueMode::Spsc>>();
570 Объявляет — TSharedPtr<TAtomic<bool>> Complete = MakeShared<TAtomic<bool>>(false);
572 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
573 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
574 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
575 Записывает в Response->StreamingBodyQueue значение Queue
576 Записывает в Response->StreamingBodyComplete значение Complete
578 Вызывает WriteContext.ResetContext(MoveTemp(Response))
581 Объявляет — EHttpConnectionContextState State = WriteContext.WriteStream(0.016f);
583 Цикл — for (int32 i = 0; i < 100 && State == EHttpConnectionContextState::Continue; ++i)
585   Записывает в State значение WriteContext.WriteStream(0.016f)
588 Вызывает TestEqual(TEXT("E: Continue while stream incomplete"), State, EHttpConnectionContextState::Continue)
592 Объявляет — const FString Event1 = TEXT("data: event1\n\n");
593 Объявляет — FTCHARToUTF8 Utf8(*Event1);
594 Объявляет — TArray<uint8> EventData(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length());
595 Вызывает Queue->Enqueue(MoveTemp(EventData))
599 Цикл — for (int32 i = 0; i < 100; ++i)
601   Записывает в State значение WriteContext.WriteStream(0.016f)
602   Если (State != EHttpConnectionContextState::Continue)
604     Выходит из ближайшего цикла или switch — break;
607 Вызывает TestEqual(TEXT("E: Still Continue after first event"), State, EHttpConnectionContextState::Continue)
611 Объявляет — const FString Event2 = TEXT("data: event2\n\n");
612 Объявляет — FTCHARToUTF8 Utf8(*Event2);
613 Объявляет — TArray<uint8> EventData(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length());
614 Вызывает Queue->Enqueue(MoveTemp(EventData))
616 Вызывает Complete->Store(true, EMemoryOrder::Relaxed)
618 Записывает в State значение DriveWriteStream(WriteContext)
619 Вызывает TestEqual(TEXT("E: Done after completion signaled"), State, EHttpConnectionContextState::Done)
621 Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket);
622 Вызывает TestTrue(TEXT("E: Contains event1"), Output.Contains(TEXT("data: event1")))
623 Вызывает TestTrue(TEXT("E: Contains event2"), Output.Contains(TEXT("data: event2")))
628 Объявляет — FLoopbackSocketPair Sockets;
629 Если (!TestTrue(TEXT("F: Socket pair created"), Sockets.Create()))
631   Возвращает false
634 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
636 Объявляет — TSharedPtr<TQueue<TArray<uint8>, EQueueMode::Spsc>> Queue = MakeShared<TQueue<TArray<uint8>, EQueueMode::Spsc>>();
637 Объявляет — TSharedPtr<TAtomic<bool>> Complete = MakeShared<TAtomic<bool>>(false);
641 Объявляет — const FString Chunk = TEXT("data: keepalive\n\n");
642 Объявляет — FTCHARToUTF8 Utf8(*Chunk);
643 Объявляет — TArray<uint8> ChunkData(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length());
644 Вызывает Queue->Enqueue(MoveTemp(ChunkData))
647 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
648 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
649 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
650 Записывает в Response->StreamingBodyQueue значение Queue
651 Записывает в Response->StreamingBodyComplete значение Complete
653 Вызывает WriteContext.ResetContext(MoveTemp(Response))
656 Объявляет — EHttpConnectionContextState State = EHttpConnectionContextState::Continue;
657 Цикл — for (int32 i = 0; i < 1000 && State == EHttpConnectionContextState::Continue; ++i)
659   Записывает в State значение WriteContext.WriteStream(0.016f)
662 Вызывает TestEqual(TEXT("F: Continue when stream not complete"), State, EHttpConnectionContextState::Continue)
665 Вызывает Complete->Store(true, EMemoryOrder::Relaxed)
666 Записывает в State значение WriteContext.WriteStream(0.016f)
667 Вызывает TestEqual(TEXT("F: Done after marking complete"), State, EHttpConnectionContextState::Done)
670 Возвращает true
```

<a id="sym-1504725"></a>

## FHttpServerConnectionSSEStateTransitionTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 674 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerConnectionSSEStateTransitionTest,"System.Online.HttpServer.SSE.ConnectionStateTransition",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerConnectionSSEStateTransitionTest::RunTest(const FString & Parameters)
```

AST · строки 674–769

```
676 Объявляет — using namespace HttpServerTestHelpers;
678 Объявляет — FLoopbackSocketPair Sockets;
679 Если (!TestTrue(TEXT("Socket pair created"), Sockets.Create()))
681   Возвращает false
685 Объявляет — TSharedPtr<FHttpRouter> Router = MakeShared<FHttpRouter>();
686 Объявляет — FHttpRouteHandle RouteHandle = Router->BindRoute( FHttpPath(TEXT("/test")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateLambda([](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) { TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>(); Response->Code = EHttpServerResponseCodes::Ok; Response->HttpVersion = HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1; Response->Flags = EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites; const FString EventStr = TEXT("data: sse-event\n\n"); FTCHARToUTF8 Utf8(*EventStr); Response->Body.Append(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length()); OnComplete(MoveTemp(Response)); return true; }) );
702 Вызывает TestTrue(TEXT("Route handle valid"), RouteHandle.IsValid())
705 Объявляет — TSharedPtr<FHttpConnection> Connection = MakeShared<FHttpConnection>(Sockets.ServerSocket, Router, 0, 0);
707 Записывает в Sockets.ServerSocket значение nullptr
709 Вызывает TestEqual(TEXT("Initial state is AwaitingRead"), Connection->GetState(), EHttpConnectionState::AwaitingRead)
712 Объявляет — const FString HttpRequest = TEXT("GET /test HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n");
713 Объявляет — FTCHARToUTF8 RequestUtf8(*HttpRequest);
714 Объявляет — int32 BytesSent = 0;
715 Вызывает Sockets.ClientSocket->Send(reinterpret_cast<const uint8*>(RequestUtf8.Get()), RequestUtf8.Length(), BytesSent)
719 Объявляет — bool bReachedExpectedState = false;
720 Цикл — for (int32 i = 0; i < 5000; ++i)
722   Вызывает Connection->Tick(0.016f)
723   Объявляет — EHttpConnectionState CurrentState = Connection->GetState();
725   Если (CurrentState == EHttpConnectionState::AwaitingProcessing)
731     Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket, 0.05f);
732     Если (Output.Contains(TEXT("data: sse-event")))
734       Записывает в bReachedExpectedState значение true
735       Выходит из ближайшего цикла или switch — break;
739   Если (CurrentState == EHttpConnectionState::AwaitingRead)
743     Если (i > 100)
745       Объявляет — FString Output = ReadAllFromSocket(Sockets.ClientSocket, 0.05f);
746       Если (Output.Contains(TEXT("data: sse-event")))
748         Вызывает AddError(TEXT("Connection returned to AwaitingRead instead of AwaitingProcessing after SSE write"))
749         Выходит из ближайшего цикла или switch — break;
754   Если (CurrentState == EHttpConnectionState::Destroyed)
756     Вызывает AddError(TEXT("Connection was destroyed unexpectedly"))
757     Выходит из ближайшего цикла или switch — break;
761 Вызывает TestTrue(TEXT("Connection reached AwaitingProcessing after SSE write (re-invocation path)"), bReachedExpectedState)
764 Вызывает Connection->RequestDestroy(false)
766 Вызывает Router->UnbindRoute(RouteHandle)
768 Возвращает true
```

<a id="sym-1504726"></a>

## FHttpServerConnectionSSEStateTransitionTest::RunTest::__anon7d768cf90402

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 690 · function

```
FHttpServerConnectionSSEStateTransitionTest::RunTest::__anon7d768cf90402(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 690–700

```
689 Захват лямбды — []
691 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
692 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
693 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
694 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites
695 Объявляет — const FString EventStr = TEXT("data: sse-event\n\n");
696 Объявляет — FTCHARToUTF8 Utf8(*EventStr);
697 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length())
698 Вызывает OnComplete(MoveTemp(Response))
699 Возвращает true
```

<a id="sym-1504727"></a>

## FHttpServerSSEOpenStreamHeadersOnlyTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 784 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerSSEOpenStreamHeadersOnlyTest,"System.Online.HttpServer.SSE.OpenStreamHeadersOnly",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerSSEOpenStreamHeadersOnlyTest::RunTest(const FString & Parameters)
```

AST · строки 784–822

```
786 Объявляет — using namespace HttpServerTestHelpers;
788 Объявляет — FLoopbackSocketPair Sockets;
789 Если (!TestTrue(TEXT("Socket pair created"), Sockets.Create()))
791   Возвращает false
794 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
799 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(FString(TEXT("")), TEXT("text/event-stream"));
800 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
801 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
802 Вызывает Response->Headers.Add(TEXT("Connection"), { TEXT("keep-alive") })
803 Вызывает Response->Headers.Add(TEXT("Cache-Control"), { TEXT("no-cache") })
804 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites
806 Вызывает WriteContext.ResetContext(MoveTemp(Response))
807 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
808 Вызывает TestEqual(TEXT("WriteStream returns Done for empty-body open stream"), State, EHttpConnectionContextState::Done)
811 Вызывает TestTrue(TEXT("HasAdditionalWrites() returns true with MWS|HAW"), WriteContext.HasAdditionalWrites())
812 Вызывает TestTrue(TEXT("IsMultipleWriteStream() returns true"), WriteContext.IsMultipleWriteStream())
814 Объявляет — const FString Output = ReadAllFromSocket(Sockets.ClientSocket);
815 Вызывает TestTrue(TEXT("Starts with HTTP/1.1 200"), Output.StartsWith(TEXT("HTTP/1.1 200")))
816 Вызывает TestTrue(TEXT("Content-Type: text/event-stream on wire"), Output.Contains(TEXT("content-type: text/event-stream")))
817 Вызывает TestTrue(TEXT("Connection: keep-alive on wire"), Output.Contains(TEXT("connection: keep-alive")))
818 Вызывает TestTrue(TEXT("Cache-Control: no-cache on wire"), Output.Contains(TEXT("cache-control: no-cache")))
819 Вызывает TestFalse(TEXT("No content-length for streaming response"), Output.Contains(TEXT("content-length")))
821 Возвращает true
```

<a id="sym-1504728"></a>

## FHttpServerSSEMidStreamEventTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 825 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerSSEMidStreamEventTest,"System.Online.HttpServer.SSE.MidStreamEvent",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerSSEMidStreamEventTest::RunTest(const FString & Parameters)
```

AST · строки 825–859

```
827 Объявляет — using namespace HttpServerTestHelpers;
829 Объявляет — FLoopbackSocketPair Sockets;
830 Если (!TestTrue(TEXT("Socket pair created"), Sockets.Create()))
832   Возвращает false
835 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
839 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
840 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
841 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
842 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite
843 Объявляет — const FString EventStr = TEXT("data: mid-chunk\n\n");
844 Объявляет — FTCHARToUTF8 EventUtf8(*EventStr);
845 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(EventUtf8.Get()), EventUtf8.Length())
847 Вызывает WriteContext.ResetContext(MoveTemp(Response))
848 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
849 Вызывает TestEqual(TEXT("WriteStream returns Done for mid-stream event"), State, EHttpConnectionContextState::Done)
850 Вызывает TestTrue(TEXT("HasAdditionalWrites() returns true"), WriteContext.HasAdditionalWrites())
852 Объявляет — const FString Output = ReadAllFromSocket(Sockets.ClientSocket);
853 Вызывает TestFalse(TEXT("No HTTP status line for SkipHeaderWrite"), Output.StartsWith(TEXT("HTTP/")))
854 Вызывает TestFalse(TEXT("No content-type header for SkipHeaderWrite"), Output.Contains(TEXT("content-type")))
855 Вызывает TestFalse(TEXT("No content-length for SkipHeaderWrite"), Output.Contains(TEXT("content-length")))
856 Вызывает TestTrue(TEXT("Body emitted verbatim"), Output.Contains(TEXT("data: mid-chunk")))
858 Возвращает true
```

<a id="sym-1504729"></a>

## FHttpServerSSEFinalFrameTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 862 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerSSEFinalFrameTest,"System.Online.HttpServer.SSE.FinalFrame",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerSSEFinalFrameTest::RunTest(const FString & Parameters)
```

AST · строки 862–897

```
864 Объявляет — using namespace HttpServerTestHelpers;
866 Объявляет — FLoopbackSocketPair Sockets;
867 Если (!TestTrue(TEXT("Socket pair created"), Sockets.Create()))
869   Возвращает false
872 Объявляет — FHttpConnectionResponseWriteContext WriteContext(Sockets.ServerSocket);
876 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
877 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
878 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
879 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::SkipHeaderWrite
880 Объявляет — const FString EventStr = TEXT("data: final-chunk\n\n");
881 Объявляет — FTCHARToUTF8 EventUtf8(*EventStr);
882 Вызывает Response->Body.Append(reinterpret_cast<const uint8*>(EventUtf8.Get()), EventUtf8.Length())
884 Вызывает WriteContext.ResetContext(MoveTemp(Response))
885 Объявляет — EHttpConnectionContextState State = DriveWriteStream(WriteContext);
886 Вызывает TestEqual(TEXT("WriteStream returns Done for final frame"), State, EHttpConnectionContextState::Done)
889 Вызывает TestFalse(TEXT("HasAdditionalWrites() returns false without HAW flag"), WriteContext.HasAdditionalWrites())
890 Вызывает TestTrue(TEXT("IsMultipleWriteStream() still true"), WriteContext.IsMultipleWriteStream())
892 Объявляет — const FString Output = ReadAllFromSocket(Sockets.ClientSocket);
893 Вызывает TestFalse(TEXT("No HTTP status line for SkipHeaderWrite"), Output.StartsWith(TEXT("HTTP/")))
894 Вызывает TestTrue(TEXT("Body emitted verbatim"), Output.Contains(TEXT("data: final-chunk")))
896 Возвращает true
```

<a id="sym-1504730"></a>

## FHttpServerSSECallbackReinvocationTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 900 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerSSECallbackReinvocationTest,"System.Online.HttpServer.SSE.CallbackReinvocation",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerSSECallbackReinvocationTest::RunTest(const FString & Parameters)
```

AST · строки 900–1027

```
902 Объявляет — using namespace HttpServerTestHelpers;
904 Объявляет — FLoopbackSocketPair Sockets;
905 Если (!TestTrue(TEXT("Socket pair created"), Sockets.Create()))
907   Возвращает false
913 Объявляет — TSharedPtr<FHttpResultCallback> StashedCallback = MakeShared<FHttpResultCallback>();
915 Объявляет — TSharedPtr<FHttpRouter> Router = MakeShared<FHttpRouter>();
916 Объявляет — FHttpRouteHandle RouteHandle = Router->BindRoute( FHttpPath(TEXT("/sse")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateLambda([StashedCallback](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) { *StashedCallback = OnComplete; // Stage 1: open stream with MWS|HAW, SSE content type, custom headers, empty body. TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(FString(TEXT("")), TEXT("text/event-stream")); Response->Code = EHttpServerResponseCodes::Ok; Response->HttpVersion = HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1; Response->Headers.Add(TEXT("Connection"), { TEXT("keep-alive") }); Response->Headers.Add(TEXT("Cache-Control"), { TEXT("no-cache") }); Response->Flags = EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites; OnComplete(MoveTemp(Response)); return true; }) );
934 Вызывает TestTrue(TEXT("Route handle valid"), RouteHandle.IsValid())
936 Объявляет — TSharedPtr<FHttpConnection> Connection = MakeShared<FHttpConnection>(Sockets.ServerSocket, Router, 0, 0);
938 Записывает в Sockets.ServerSocket значение nullptr
940 Объявляет — const FString HttpRequest = TEXT("GET /sse HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n");
941 Объявляет — FTCHARToUTF8 RequestUtf8(*HttpRequest);
942 Объявляет — int32 BytesSent = 0;
943 Вызывает Sockets.ClientSocket->Send(reinterpret_cast<const uint8*>(RequestUtf8.Get()), RequestUtf8.Length(), BytesSent)
945 Объявляет — auto TickUntil = [&](EHttpConnectionState DesiredState, const TCHAR* StageName, int32 MaxIterations = 5000) -> bool { for (int32 i = 0; i < MaxIterations; ++i) { Connection->Tick(0.016f); const EHttpConnectionState Current = Connection->GetState(); if (Current == DesiredState) { return true; } if (Current == EHttpConnectionState::Destroyed) { AddError(FString::Printf(TEXT("%s: connection destroyed while waiting for expected state"), StageName)); return false; } } AddError(FString::Printf(TEXT("%s: never reached expected state"), StageName)); return false; };
966 Если (!TickUntil(EHttpConnectionState::AwaitingProcessing, TEXT("Open")))
968   Вызывает Connection->RequestDestroy(false)
969   Вызывает Router->UnbindRoute(RouteHandle)
970   Возвращает false
973 Объявляет — FString OpenOutput = ReadAllFromSocket(Sockets.ClientSocket, 0.1f);
974 Вызывает TestTrue(TEXT("Open: has HTTP status"), OpenOutput.StartsWith(TEXT("HTTP/1.1 200")))
975 Вызывает TestTrue(TEXT("Open: has text/event-stream content-type"), OpenOutput.Contains(TEXT("content-type: text/event-stream")))
976 Вызывает TestTrue(TEXT("Open: has keep-alive"), OpenOutput.Contains(TEXT("connection: keep-alive")))
977 Вызывает TestTrue(TEXT("Open: has cache-control no-cache"), OpenOutput.Contains(TEXT("cache-control: no-cache")))
978 Вызывает TestFalse(TEXT("Open: no content-length"), OpenOutput.Contains(TEXT("content-length")))
979 Вызывает TestTrue(TEXT("Stashed callback is bound"), static_cast<bool>(*StashedCallback))
983 Объявляет — TUniquePtr<FHttpServerResponse> Mid = MakeUnique<FHttpServerResponse>();
984 Записывает в Mid->Code значение EHttpServerResponseCodes::Ok
985 Записывает в Mid->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
986 Записывает в Mid->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite
987 Объявляет — const FString Chunk = TEXT("data: mid-chunk\n\n");
988 Объявляет — FTCHARToUTF8 Utf8(*Chunk);
989 Вызывает Mid->Body.Append(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length())
990 Вызывает (*StashedCallback)(MoveTemp(Mid))
993 Если (!TickUntil(EHttpConnectionState::AwaitingProcessing, TEXT("Mid")))
995   Вызывает Connection->RequestDestroy(false)
996   Вызывает Router->UnbindRoute(RouteHandle)
997   Возвращает false
1000 Объявляет — FString MidOutput = ReadAllFromSocket(Sockets.ClientSocket, 0.1f);
1001 Вызывает TestFalse(TEXT("Mid: no HTTP status line"), MidOutput.StartsWith(TEXT("HTTP/")))
1002 Вызывает TestTrue(TEXT("Mid: body present on wire"), MidOutput.Contains(TEXT("data: mid-chunk")))
1006 Объявляет — TUniquePtr<FHttpServerResponse> Final = MakeUnique<FHttpServerResponse>();
1007 Записывает в Final->Code значение EHttpServerResponseCodes::Ok
1008 Записывает в Final->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
1009 Записывает в Final->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::SkipHeaderWrite
1010 Объявляет — const FString Chunk = TEXT("data: final-chunk\n\n");
1011 Объявляет — FTCHARToUTF8 Utf8(*Chunk);
1012 Вызывает Final->Body.Append(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length())
1013 Вызывает (*StashedCallback)(MoveTemp(Final))
1016 Объявляет — const bool bReachedAwaitingRead = TickUntil(EHttpConnectionState::AwaitingRead, TEXT("Final"));
1017 Вызывает TestTrue(TEXT("Final: connection returned to AwaitingRead after non-HAW write"), bReachedAwaitingRead)
1019 Объявляет — FString FinalOutput = ReadAllFromSocket(Sockets.ClientSocket, 0.1f);
1020 Вызывает TestFalse(TEXT("Final: no HTTP status line"), FinalOutput.StartsWith(TEXT("HTTP/")))
1021 Вызывает TestTrue(TEXT("Final: body present on wire"), FinalOutput.Contains(TEXT("data: final-chunk")))
1023 Вызывает Connection->RequestDestroy(false)
1024 Вызывает Router->UnbindRoute(RouteHandle)
1026 Возвращает true
```

<a id="sym-1504731"></a>

## FHttpServerSSECallbackReinvocationTest::RunTest::__anon7d768cf90502

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 920 · function

```
FHttpServerSSECallbackReinvocationTest::RunTest::__anon7d768cf90502(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 920–932

```
919 Захват лямбды — [StashedCallback]
921 Записывает в *StashedCallback значение OnComplete
924 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(FString(TEXT("")), TEXT("text/event-stream"));
925 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
926 Записывает в Response->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
927 Вызывает Response->Headers.Add(TEXT("Connection"), { TEXT("keep-alive") })
928 Вызывает Response->Headers.Add(TEXT("Cache-Control"), { TEXT("no-cache") })
929 Записывает в Response->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites
930 Вызывает OnComplete(MoveTemp(Response))
931 Возвращает true
```

<a id="sym-1504732"></a>

## FHttpServerSSECallbackReinvocationTest::RunTest::__anon7d768cf90602

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 946 · function

```
bool FHttpServerSSECallbackReinvocationTest::RunTest::__anon7d768cf90602(EHttpConnectionState DesiredState, const TCHAR* StageName, int32 MaxIterations = 5000)
```

Лямбда AST · строки 946–963

```
945 Захват лямбды — [&]
947 Цикл — for (int32 i = 0; i < MaxIterations; ++i)
949   Вызывает Connection->Tick(0.016f)
950   Объявляет — const EHttpConnectionState Current = Connection->GetState();
951   Если (Current == DesiredState)
953     Возвращает true
955   Если (Current == EHttpConnectionState::Destroyed)
957     Вызывает AddError(FString::Printf(TEXT("%s: connection destroyed while waiting for expected state"), StageName))
958     Возвращает false
961 Вызывает AddError(FString::Printf(TEXT("%s: never reached expected state"), StageName))
962 Возвращает false
```

<a id="sym-1504733"></a>

## FHttpServerSSECallbackSyncReentryAfterDestroyTest::RunTest

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 1040 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHttpServerSSECallbackSyncReentryAfterDestroyTest,"System.Online.HttpServer.SSE.CallbackSyncReentryAfterDestroy",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FHttpServerSSECallbackSyncReentryAfterDestroyTest::RunTest(const FString & Parameters)
```

AST · строки 1040–1126

```
1042 Объявляет — using namespace HttpServerTestHelpers;
1044 Объявляет — FLoopbackSocketPair Sockets;
1045 Если (!TestTrue(TEXT("Socket pair created"), Sockets.Create()))
1047   Возвращает false
1050 Объявляет — TSharedPtr<FHttpRouter> Router = MakeShared<FHttpRouter>();
1051 Объявляет — TSharedPtr<FHttpConnection> Connection = MakeShared<FHttpConnection>(Sockets.ServerSocket, Router, 0, 0);
1053 Записывает в Sockets.ServerSocket значение nullptr
1055 Объявляет — TWeakPtr<FHttpConnection> WeakConn = Connection;
1056 Объявляет — bool bFirstOnCompleteInvoked = false;
1057 Объявляет — bool bSecondOnCompleteReturned = false;
1059 Объявляет — FHttpRouteHandle RouteHandle = Router->BindRoute( FHttpPath(TEXT("/sse")), EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateLambda([WeakConn, &bFirstOnCompleteInvoked, &bSecondOnCompleteReturned](const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete) -> bool { // Stage 1: open the SSE stream (MWS|HAW, empty body, custom headers). TUniquePtr<FHttpServerResponse> Open = FHttpServerResponse::Create(FString(TEXT("")), TEXT("text/event-stream")); Open->Code = EHttpServerResponseCodes::Ok; Open->HttpVersion = HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1; Open->Headers.Add(TEXT("Connection"), { TEXT("keep-alive") }); Open->Headers.Add(TEXT("Cache-Control"), { TEXT("no-cache") }); Open->Flags = EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites; OnComplete(MoveTemp(Open)); bFirstOnCompleteInvoked = true; // Force the connection into `Destroyed` between the two invocations. This is the // state the production `HandleWriteError` -> `Destroy` path leaves the connection in // when the first write fails on the wire. if (TSharedPtr<FHttpConnection> Pinned = WeakConn.Pin()) { Pinned->RequestDestroy(false); } // Stage 2: emit the second frame on the same stack. Pre-fix this asserted in the // connection's `OnProcessingComplete` lambda; post-fix it must return cleanly. TUniquePtr<FHttpServerResponse> Second = MakeUnique<FHttpServerResponse>(); Second->Code = EHttpServerResponseCodes::Ok; Second->HttpVersion = HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1; Second->Flags = EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite; const FString Chunk = TEXT("data: tool-result\n\n"); FTCHARToUTF8 Utf8(*Chunk); Second->Body.Append(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length()); OnComplete(MoveTemp(Second)); bSecondOnCompleteReturned = true; return true; }) );
1097 Вызывает TestTrue(TEXT("Route handle valid"), RouteHandle.IsValid())
1099 Объявляет — const FString HttpRequest = TEXT("GET /sse HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n");
1100 Объявляет — FTCHARToUTF8 RequestUtf8(*HttpRequest);
1101 Объявляет — int32 BytesSent = 0;
1102 Вызывает Sockets.ClientSocket->Send(reinterpret_cast<const uint8*>(RequestUtf8.Get()), RequestUtf8.Length(), BytesSent)
1108 Объявляет — bool bReachedDestroyed = false;
1109 Цикл — for (int32 i = 0; i < 5000; ++i)
1111   Вызывает Connection->Tick(0.016f)
1112   Если (Connection->GetState() == EHttpConnectionState::Destroyed)
1114     Записывает в bReachedDestroyed значение true
1115     Выходит из ближайшего цикла или switch — break;
1119 Вызывает TestTrue(TEXT("Handler invoked first OnComplete"), bFirstOnCompleteInvoked)
1120 Вызывает TestTrue(TEXT("Second OnComplete returned without crashing"), bSecondOnCompleteReturned)
1121 Вызывает TestTrue(TEXT("Connection ended in Destroyed state"), bReachedDestroyed)
1123 Вызывает Router->UnbindRoute(RouteHandle)
1125 Возвращает true
```

<a id="sym-1504734"></a>

## FHttpServerSSECallbackSyncReentryAfterDestroyTest::RunTest::__anon7d768cf90702

Source/Runtime/Online/HTTPServer/Private/Tests/HttpServerTests.cpp, строка 1063 · function

```
bool FHttpServerSSECallbackSyncReentryAfterDestroyTest::RunTest::__anon7d768cf90702(const FHttpServerRequest& Request, const FHttpResultCallback& OnComplete)
```

Лямбда AST · строки 1063–1095

```
1062 Захват лямбды — [WeakConn, &bFirstOnCompleteInvoked, &bSecondOnCompleteReturned]
1065 Объявляет — TUniquePtr<FHttpServerResponse> Open = FHttpServerResponse::Create(FString(TEXT("")), TEXT("text/event-stream"));
1066 Записывает в Open->Code значение EHttpServerResponseCodes::Ok
1067 Записывает в Open->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
1068 Вызывает Open->Headers.Add(TEXT("Connection"), { TEXT("keep-alive") })
1069 Вызывает Open->Headers.Add(TEXT("Cache-Control"), { TEXT("no-cache") })
1070 Записывает в Open->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites
1071 Вызывает OnComplete(MoveTemp(Open))
1072 Записывает в bFirstOnCompleteInvoked значение true
1077 Если (TSharedPtr<FHttpConnection> Pinned = WeakConn.Pin())
1079   Вызывает Pinned->RequestDestroy(false)
1084 Объявляет — TUniquePtr<FHttpServerResponse> Second = MakeUnique<FHttpServerResponse>();
1085 Записывает в Second->Code значение EHttpServerResponseCodes::Ok
1086 Записывает в Second->HttpVersion значение HttpVersion::EHttpServerHttpVersion::HTTP_VERSION_1_1
1087 Записывает в Second->Flags значение EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite
1088 Объявляет — const FString Chunk = TEXT("data: tool-result\n\n");
1089 Объявляет — FTCHARToUTF8 Utf8(*Chunk);
1090 Вызывает Second->Body.Append(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length())
1091 Вызывает OnComplete(MoveTemp(Second))
1092 Записывает в bSecondOnCompleteReturned значение true
1094 Возвращает true
```

<a id="sym-1504735"></a>

## FHttpPath::FHttpPath

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 19 · prototype

```
FHttpPath::FHttpPath()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504619)

Комментарий исходника

```
Constructor
```

<a id="sym-1504736"></a>

## FHttpPath::FHttpPath

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 26 · prototype

```
FHttpPath::FHttpPath(FString InPath)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504620)

Комментарий исходника

```
Constructor

@param Path - The http path
```

<a id="sym-1504737"></a>

## FHttpPath::GetPath

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 31 · prototype

```
const FString & FHttpPath::GetPath() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504621)

Комментарий исходника

```
Gets the respective http path as a string
```

<a id="sym-1504738"></a>

## FHttpPath::ParsePathTokens

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 39 · prototype

```
uint32 FHttpPath::ParsePathTokens(TArray<FString> & OutPathTokens) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504622)

Комментарий исходника

```
Parses the respective http path into a caller-supplied array

@param OutPathTokens The caller-allocated tokens array
@return The number of tokens parsed
```

<a id="sym-1504739"></a>

## FHttpPath::SetPath

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 46 · prototype

```
void FHttpPath::SetPath(FString Path)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504623)

Комментарий исходника

```
Sets the server-relative http path

@param Path the new path to assign
```

<a id="sym-1504740"></a>

## FHttpPath::IsValidPath

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 51 · prototype

```
bool FHttpPath::IsValidPath() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504624)

Комментарий исходника

```
Determines if the path is valid
```

<a id="sym-1504741"></a>

## FHttpPath::IsRoot

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 56 · prototype

```
bool FHttpPath::IsRoot() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504626)

Комментарий исходника

```
Determines if the path is /
```

<a id="sym-1504742"></a>

## FHttpPath::MakeRelative

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 64 · prototype

```
void FHttpPath::MakeRelative(const FString & OtherPath)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504627)

Комментарий исходника

```
Re-path this path sans the path of another
MakeRelative(/a/b/c/d, /a/b) => /c/d  

@param OtherPath The path to make relative against
```

<a id="sym-1504743"></a>

## FHttpPath::operator ==

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 67 · function

```
bool FHttpPath::operator ==(const FHttpPath & Other) const
```

AST · строки 67–71

```
69 Объявляет — bool bEqual = (0 == Path.Compare(Other.Path, ESearchCase::CaseSensitive));
70 Возвращает bEqual
```

<a id="sym-1504744"></a>

## GetTypeHash

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 73 · function

```
uint32 GetTypeHash(const FHttpPath & InPath)
```

AST · строки 73–76

```
75 Возвращает GetTypeHash(InPath.GetPath())
```

<a id="sym-1504745"></a>

## FHttpPath::NormalizePath

Source/Runtime/Online/HTTPServer/Public/HttpPath.h, строка 83 · prototype

```
void FHttpPath::NormalizePath()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504628)

Комментарий исходника

```
Normalizes the internally stored Path
```

<a id="sym-1504746"></a>

## FHttpRouteHandleInternal::FHttpRouteHandleInternal

Source/Runtime/Online/HTTPServer/Public/HttpRouteHandle.h, строка 8 · function

```
FHttpRouteHandleInternal::FHttpRouteHandleInternal(FString InPath,EHttpServerRequestVerbs InVerbs,FHttpRequestHandler InHandler)
```

AST · строки 8–12

```
9 Инициализирует — : Path(MoveTemp(InPath)) , Verbs(InVerbs) , Handler(MoveTemp(InHandler))
12 Пустое тело функции.
```

<a id="sym-1504747"></a>

## HttpVersion::FromString

Source/Runtime/Online/HTTPServer/Public/HttpServerHttpVersion.h, строка 15 · function

```
bool HttpVersion::FromString(const FString & HttpVersionStr,EHttpServerHttpVersion & OutHttpVersion)
```

AST · строки 15–33

```
17 Если (0 == HttpVersionStr.Compare(TEXT("Unknown")))
19   Записывает в OutHttpVersion значение EHttpServerHttpVersion::HTTP_VERSION_UNKNOWN
20   Возвращает true
22 Если (0 == HttpVersionStr.Compare(TEXT("HTTP/1.0")))
24   Записывает в OutHttpVersion значение EHttpServerHttpVersion::HTTP_VERSION_1_0
25   Возвращает true
27 Если (0 == HttpVersionStr.Compare(TEXT("HTTP/1.1")))
29   Записывает в OutHttpVersion значение EHttpServerHttpVersion::HTTP_VERSION_1_1
30   Возвращает true
32 Возвращает false
```

<a id="sym-1504748"></a>

## HttpVersion::ToString

Source/Runtime/Online/HTTPServer/Public/HttpServerHttpVersion.h, строка 35 · function

```
FString HttpVersion::ToString(EHttpServerHttpVersion & InHttpVersion)
```

AST · строки 35–53

```
37 Объявляет — FString Result;
38 Выбор ветви — switch (InHttpVersion)
40   Ветка EHttpServerHttpVersion::HTTP_VERSION_UNKNOWN
41     Записывает в Result значение TEXT("Unknown")
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EHttpServerHttpVersion::HTTP_VERSION_1_0
44     Записывает в Result значение TEXT("HTTP/1.0")
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EHttpServerHttpVersion::HTTP_VERSION_1_1
47     Записывает в Result значение TEXT("HTTP/1.1")
48     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Вызывает ensure(false)
52 Возвращает Result
```

<a id="sym-1504749"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpServerModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504750"></a>

## FHttpServerModule::FHttpServerModule

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 30 · prototype

```
FHttpServerModule::FHttpServerModule()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504691)

<a id="sym-1504751"></a>

## FHttpServerModule::~FHttpServerModule

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 31 · prototype

```
FHttpServerModule::~FHttpServerModule()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504692)

<a id="sym-1504752"></a>

## FHttpServerModule::IsAvailable

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 38 · prototype

```
bool FHttpServerModule::IsAvailable()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504698)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-1504753"></a>

## FHttpServerModule::Get

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 46 · prototype

```
FHttpServerModule & FHttpServerModule::Get()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504699)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-1504754"></a>

## FHttpServerModule::GetHttpRouter

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 55 · prototype

```
TSharedPtr<IHttpRouter> FHttpServerModule::GetHttpRouter(uint32 Port,bool bFailOnBindFailure=false)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504700)

Комментарий исходника

```
Per-port-binding access to an http router

@param  Port The listener's bound port
@param  bFailOnBindFailure if true, return nullptr if we fail to bind/listen on the given port
@return An IHttpRouter instance that can be leveraged to respond to HTTP requests
```

<a id="sym-1504755"></a>

## FHttpServerModule::Tick

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 63 · prototype

```
bool FHttpServerModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504701)

Комментарий исходника

```
FTSTicker callback

@param DeltaTime  The time in seconds since the last tick
@return           false if no longer needs ticking, true otherwise
```

<a id="sym-1504756"></a>

## FHttpServerModule::StartAllListeners

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 68 · prototype

```
void FHttpServerModule::StartAllListeners()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504695)

Комментарий исходника

```
Starts all listeners
```

<a id="sym-1504757"></a>

## FHttpServerModule::StopAllListeners

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 73 · prototype

```
void FHttpServerModule::StopAllListeners()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504696)

Комментарий исходника

```
Stops all listeners
```

<a id="sym-1504758"></a>

## FHttpServerModule::HasPendingListeners

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 80 · prototype

```
bool FHttpServerModule::HasPendingListeners() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504697)

Комментарий исходника

```
Determines if any listeners are pending operations

@return true if there are pending listeners, false otherwise
```

<a id="sym-1504759"></a>

## FHttpServerModule::StartupModule

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 88 · prototype

```
void FHttpServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504693)

Комментарий исходника

```
Called when voice module is loaded
Initialize platform specific parts of template handling
```

<a id="sym-1504760"></a>

## FHttpServerModule::ShutdownModule

Source/Runtime/Online/HTTPServer/Public/HttpServerModule.h, строка 94 · prototype

```
void FHttpServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504694)

Комментарий исходника

```
Called when voice module is unloaded
Shutdown platform specific parts of template handling
```

<a id="sym-1504761"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Online/HTTPServer/Public/HttpServerRequest.h, строка 24 · prototype

```
ENUM_CLASS_FLAGS(EHttpServerRequestVerbs)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1504762"></a>

## FHttpServerRequest::FHttpServerRequest

Source/Runtime/Online/HTTPServer/Public/HttpServerRequest.h, строка 31 · function

```
FHttpServerRequest::FHttpServerRequest()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1504763"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(EHttpServerResponseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1504764"></a>

## FHttpServerResponse::FHttpServerResponse

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 52 · function

```
FHttpServerResponse::FHttpServerResponse()
```

AST · строки 52–53

```
53 Пустое тело функции.
```

<a id="sym-1504765"></a>

## FHttpServerResponse::FHttpServerResponse

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 61 · function

```
FHttpServerResponse::FHttpServerResponse(TArray<uint8> && InBody)
```

AST · строки 61–63

```
62 Инициализирует — : Body(MoveTemp(InBody))
63 Пустое тело функции.
```

<a id="sym-1504766"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 98 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(const FString & Text,const FString & ContentType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504702)

Комментарий исходника

```
Creates an FHttpServerResponse from a string

@param  Text         The text to serialize
@param  ContentType  The HTTP response content type
@return              A unique pointer to an initialized response object
```

<a id="sym-1504767"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 107 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(const FUtf8String & Text,const FString & ContentType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504703)

Комментарий исходника

```
Creates an FHttpServerResponse from a string

@param  Text         The text to serialize
@param  ContentType  The HTTP response content type
@return              A unique pointer to an initialized response object
```

<a id="sym-1504768"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 116 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(FUtf8String && Text,const FString & ContentType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504704)

Комментарий исходника

```
Creates an FHttpServerResponse from a string

@param  Text         The text to serialize
@param  ContentType  The HTTP response content type
@return              A unique pointer to an initialized response object
```

<a id="sym-1504769"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 125 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(TArray<uint8> && RawBytes,FString ContentType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504705)

Комментарий исходника

```
Creates an FHttpServerResponse from a raw byte buffer

@param  RawBytes     The byte buffer to serialize
@param  ContentType  The HTTP response content type
@return              A unique pointer to an initialized response object
```

<a id="sym-1504770"></a>

## FHttpServerResponse::Create

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 134 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Create(const TArrayView<uint8> & RawBytes,FString ContentType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504706)

Комментарий исходника

```
Creates an FHttpServerResponse from a raw byte buffer

@param  RawBytes     The byte buffer view to serialize
@param  ContentType  The HTTP response content type
@return              A unique pointer to an initialized response object
```

<a id="sym-1504771"></a>

## FHttpServerResponse::Ok

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 141 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Ok()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504707)

Комментарий исходника

```
Creates an FHttpServerResponse 204

@return A unique pointer to an initialized response object
```

<a id="sym-1504772"></a>

## FHttpServerResponse::Error

Source/Runtime/Online/HTTPServer/Public/HttpServerResponse.h, строка 151 · prototype

```
TUniquePtr<FHttpServerResponse> FHttpServerResponse::Error(EHttpServerResponseCodes ResponseCode,const FString & ErrorCode=TEXT (""),const FString & ErrorMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1505.md#sym-1504708)

Комментарий исходника

```
Creates an FHttpServerResponse with the caller-supplied response and error codes

@param ResponseCode The HTTP response code
@param ErrorCode    The machine-readable error code
@param ErrorMessage The contextually descriptive error message
@return A unique pointer to an initialized response object
```

<a id="sym-1504773"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 13 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnPreprocessHttpRequest,const TSharedPtr<FHttpServerRequest> &,const FHttpResultCallback &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnPreprocessHttpRequest,const TSharedPtr<FHttpServerRequest> &,const FHttpResultCallback &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1504774"></a>

## IHttpRouter::Query

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 25 · prototype

```
bool IHttpRouter::Query(const TSharedPtr<FHttpServerRequest> & Request,const FHttpResultCallback & OnProcessingComplete)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504775"></a>

## IHttpRouter::BindRoute

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 34 · prototype

```
FHttpRouteHandle IHttpRouter::BindRoute(const FHttpPath & HttpPath,const EHttpServerRequestVerbs & HttpVerbs,const FHttpRequestHandler & Handler)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504776"></a>

## IHttpRouter::UnbindRoute

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 41 · prototype

```
void IHttpRouter::UnbindRoute(const FHttpRouteHandle & RouteHandle)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504777"></a>

## IHttpRouter::RegisterRequestPreprocessor

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 49 · prototype

```
FDelegateHandle IHttpRouter::RegisterRequestPreprocessor(FHttpRequestHandler RequestPreprocessor)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504778"></a>

## IHttpRouter::UnregisterRequestPreprocessor

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 55 · prototype

```
void IHttpRouter::UnregisterRequestPreprocessor(const FDelegateHandle & RequestPreprocessorHandle)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1504779"></a>

## IHttpRouter::~IHttpRouter

Source/Runtime/Online/HTTPServer/Public/IHttpRouter.h, строка 62 · prototype

```
IHttpRouter::~IHttpRouter()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504709)

Комментарий исходника

```
Destructor
```

<a id="sym-1504780"></a>

## IcmpEchoImpl

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 13 · prototype

```
FIcmpEchoResult IcmpEchoImpl(ISocketSubsystem * SocketSub,const FString & TargetAddress,float Timeout)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504781)

<a id="sym-1504781"></a>

## IcmpEchoImpl

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 16 · function

```
FIcmpEchoResult IcmpEchoImpl(ISocketSubsystem * SocketSub,const FString & TargetAddress,float Timeout)
```

AST · строки 16–21

```
18 Объявляет — FIcmpEchoResult Result;
19 Записывает в Result.Status значение EIcmpResponseStatus::NotImplemented
20 Возвращает Result
```

<a id="sym-1504782"></a>

## CalculateChecksum

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 25 · function

```
int CalculateChecksum(uint8 * Address,int Length)
```

AST · строки 25–48

```
27 Объявляет — uint16* Paired = reinterpret_cast<uint16*>(Address);
28 Объявляет — int Sum = 0;
30 Цикл с условием — while (Length > 1)
32   Обновляет Sum операцией += с *Paired++
33   Обновляет Length операцией -= с 2
36 Если (Length == 1)
39   Обновляет Sum операцией += с *reinterpret_cast<uint8*>(Paired)
43 Записывает в Sum значение (Sum >> 16) + (Sum & 0xFFFF)
45 Обновляет Sum операцией += с (Sum >> 16)
47 Возвращает ~Sum
```

<a id="sym-1504783"></a>

## ResolveIp

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 50 · function

```
bool ResolveIp(ISocketSubsystem * SocketSub,const FString & HostName,FString & OutIp)
```

AST с фрагментами · строки 50–67

```
53 Если (SocketSub)
55   Объявляет — TSharedRef<FInternetAddr> HostAddr = SocketSub->CreateInternetAddr();
56   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ESocketErrors HostResolveError = SocketSub->GetHostByName(TCHAR_TO_ANSI(*HostName), *HostAddr);
58   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (HostResolveError == SE_NO_ERROR || HostResolveError == SE_EWOULDBLOCK)
61   Записывает в OutIp значение HostAddr->ToString(false)
62   Возвращает true
66 Возвращает false
```

<a id="sym-1504784"></a>

## FIcmpAsyncResult::FIcmpAsyncResult

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 74 · function

```
FIcmpAsyncResult::FIcmpAsyncResult(ISocketSubsystem * InSocketSub,const FString & TargetAddress,float Timeout,uint32 StackSize,FIcmpEchoResultCallback InCallback)
```

AST · строки 74–94

```
75 Инициализирует — : FTSTickerObjectBase(0) , SocketSub(InSocketSub) , Callback(InCallback) , bThreadCompleted(false)
80 Если (SocketSub)
82   Объявляет — TFunction<FIcmpEchoResult()> Task = [this, TargetAddress, Timeout]() { auto Result = IcmpEchoImpl(SocketSub, TargetAddress, Timeout); bThreadCompleted = true; return Result; };
88   Записывает в FutureResult значение AsyncThread(Task, StackSize)
90 Иначе
92   Записывает в bThreadCompleted значение true
```

<a id="sym-1504785"></a>

## FIcmpAsyncResult::FIcmpAsyncResult::__anon4b25a9080102

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 83 · function

```
FIcmpAsyncResult::FIcmpAsyncResult::__anon4b25a9080102()
```

Лямбда AST · строки 83–87

```
82 Захват лямбды — [this, TargetAddress, Timeout]
84 Объявляет — auto Result = IcmpEchoImpl(SocketSub, TargetAddress, Timeout);
85 Записывает в bThreadCompleted значение true
86 Возвращает Result
```

<a id="sym-1504786"></a>

## FIcmpAsyncResult::~FIcmpAsyncResult

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 96 · function

```
FIcmpAsyncResult::~FIcmpAsyncResult()
```

AST · строки 96–103

```
98 Вызывает check(IsInGameThread())
99 Если (FutureResult.IsValid())
101   Вызывает FutureResult.Wait()
```

<a id="sym-1504787"></a>

## FIcmpAsyncResult::Tick

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 106 · function

```
bool FIcmpAsyncResult::Tick(float DeltaTime)
```

AST · строки 106–124

```
108 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Icmp_Tick)
110 Если (bThreadCompleted)
112   Объявляет — FIcmpEchoResult Result;
113   Если (FutureResult.IsValid())
115     Записывает в Result значение FutureResult.Get()
118   Вызывает Callback(Result)
120   Операция — delete this
121   Возвращает false
123 Возвращает true
```

<a id="sym-1504788"></a>

## FIcmp::IcmpEcho

Source/Runtime/Online/ICMP/Private/Icmp.cpp, строка 136 · function

```
void FIcmp::IcmpEcho(const FString & TargetAddress,float Timeout,FIcmpEchoResultCallback HandleResult)
```

AST · строки 136–152

```
138 Объявляет — int32 StackSize = 0;
140 Ветка препроцессора — #if PING_ALLOWS_CUSTOM_THREAD_SIZE
141   Вызывает GConfig->GetInt(TEXT("Ping"), TEXT("StackSize"), StackSize, GEngineIni)
144   Если (StackSize != 0)
146     Записывает в StackSize значение FMath::Max<int32>(FMath::Min<int32>(StackSize, 2 * 1024 * 1024), 32 * 1024)
150 Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
151 Операция — new FIcmpAsyncResult(SocketSub, TargetAddress, Timeout, StackSize, HandleResult)
```

<a id="sym-1504789"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/ICMP/Private/IcmpModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FIcmpModule,Icmp)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1504790"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/ICMP/Private/IcmpModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogIcmp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1504791"></a>

## FIcmpModule::StartupModule

Source/Runtime/Online/ICMP/Private/IcmpModule.cpp, строка 11 · function

```
void FIcmpModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1504792"></a>

## FIcmpModule::ShutdownModule

Source/Runtime/Online/ICMP/Private/IcmpModule.cpp, строка 15 · function

```
void FIcmpModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1504793"></a>

## FIcmpModule::Exec_Dev

Source/Runtime/Online/ICMP/Private/IcmpModule.cpp, строка 20 · function

```
bool FIcmpModule::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 20–50

```
23 Если (FParse::Command(&Cmd, TEXT("Icmp")))
25   Если (FParse::Command(&Cmd, TEXT("Ping")))
27     Объявляет — FString Url;
28     Вызывает FParse::Token(Cmd, Url, true)
29     Если (Url.IsEmpty())
31       Вызывает UE_LOGF(LogConsoleResponse, Warning, "Url is missing, console command is Icmp Ping URL, defaulting to 127.0.0.1")
32       Записывает в Url значение TEXT("127.0.0.1")
34     Вызывает FIcmp::IcmpEcho(Url, 1.0f, [](FIcmpEchoResult Result) { if (Result.Status == EIcmpResponseStatus::Success) { const double CurPing = static_cast<double>(Result.Time) * 1000.0; UE_LOGF(LogConsoleResponse, Display, "Ping success: Reply from %ls time=%.02f ms", *Result.ReplyFrom, CurPing); } else { UE_LOGF(LogConsoleResponse, Display, "Ping failure"); } })
46     Возвращает true
49 Возвращает false
```

<a id="sym-1504794"></a>

## FIcmpModule::Exec_Dev::__anon50e81f8e0102

Source/Runtime/Online/ICMP/Private/IcmpModule.cpp, строка 35 · function

```
FIcmpModule::Exec_Dev::__anon50e81f8e0102(FIcmpEchoResult Result)
```

Лямбда AST · строки 35–45

```
34 Захват лямбды — []
36 Если (Result.Status == EIcmpResponseStatus::Success)
38   Объявляет — const double CurPing = static_cast<double>(Result.Time) * 1000.0;
39   Вызывает UE_LOGF(LogConsoleResponse, Display, "Ping success: Reply from %ls time=%.02f ms", *Result.ReplyFrom, CurPing)
41 Иначе
43   Вызывает UE_LOGF(LogConsoleResponse, Display, "Ping failure")
```

<a id="sym-1504795"></a>

## IcmpPosix::IpToString

Source/Runtime/Online/ICMP/Private/IcmpPosix.cpp, строка 30 · function

```
FString IcmpPosix::IpToString(const struct sockaddr_in * const Address)
```

AST · строки 30–34

```
32 Объявляет — ANSICHAR Buffer[INET_ADDRSTRLEN];
33 Возвращает ANSI_TO_TCHAR(inet_ntop(AF_INET, &Address->sin_addr, Buffer, INET_ADDRSTRLEN))
```

<a id="sym-1504796"></a>

## NtoHS

Source/Runtime/Online/ICMP/Private/IcmpPosix.cpp, строка 37 · function

```
uint16 NtoHS(uint16 val)
```

Возвращает результат ntohs с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ntohs(val)
```

<a id="sym-1504797"></a>

## HtoNS

Source/Runtime/Online/ICMP/Private/IcmpPosix.cpp, строка 42 · function

```
uint16 HtoNS(uint16 val)
```

Возвращает результат htons с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает htons(val)
```

<a id="sym-1504798"></a>

## NtoHL

Source/Runtime/Online/ICMP/Private/IcmpPosix.cpp, строка 47 · function

```
uint32 NtoHL(uint32 val)
```

Возвращает результат ntohl с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ntohl(val)
```

<a id="sym-1504799"></a>

## HtoNL

Source/Runtime/Online/ICMP/Private/IcmpPosix.cpp, строка 52 · function

```
uint32 HtoNL(uint32 val)
```

Возвращает результат htonl с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает htonl(val)
```

<a id="sym-1504800"></a>

## IcmpEchoImpl

Source/Runtime/Online/ICMP/Private/IcmpPosix.cpp, строка 57 · function

```
FIcmpEchoResult IcmpEchoImpl(ISocketSubsystem * SocketSub,const FString & TargetAddress,float Timeout)
```

AST с фрагментами · строки 57–239

```
62 Ветка препроцессора — #if PLATFORM_ANDROID
63   Объявляет — static const SIZE_T IpHeaderFixedPartSize = 0;
64   Объявляет — static const SIZE_T IpHeaderVariablePartMaxSize = 0;
65   Ветка препроцессора — #else
66     Объявляет — static const SIZE_T IpHeaderFixedPartSize = sizeof(struct ip);
67     Объявляет — static const SIZE_T IpHeaderVariablePartMaxSize = 40;
69 Объявляет — static const SIZE_T IcmpHeaderSize = ICMP_MINLEN;
72 Объявляет — static const SIZE_T IcmpPacketSize = IcmpHeaderSize + IcmpPosix::IcmpPayloadSize;
75 Объявляет — static const SIZE_T MaxReceivedPacketSize = IpHeaderFixedPartSize + IpHeaderVariablePartMaxSize + IcmpPacketSize;
76 Объявляет — static int PingSequence = 0;
78 Объявляет — FIcmpEchoResult Result;
79 Записывает в Result.Status значение EIcmpResponseStatus::InternalError
81 Объявляет — int IcmpSocket = socket(AF_INET, SOCK_DGRAM, IPPROTO_ICMP);
82 Если (IcmpSocket < 0)
84   Возвращает Result
87 Объявляет — FString ResolvedAddress;
88 Если (!ResolveIp(SocketSub, TargetAddress, ResolvedAddress))
90   Записывает в Result.Status значение EIcmpResponseStatus::Unresolvable
91   Возвращает Result
93 Записывает в Result.ResolvedAddress значение ResolvedAddress
95 Объявляет — struct sockaddr_in DestAddress = {};
96 Записывает в DestAddress.sin_family значение AF_INET
97 Если ( 1 != inet_pton(AF_INET, TCHAR_TO_UTF8(*ResolvedAddress), &DestAddress.sin_addr) )
99   Записывает в Result.Status значение EIcmpResponseStatus::InternalError
100   Возвращает Result
103 Объявляет — alignas(struct icmp) uint8 PacketStorage[IcmpPacketSize] = {};
105 Объявляет — struct icmp *SentPacket = new (PacketStorage) struct icmp;
106 Записывает в SentPacket->icmp_type значение ICMP_ECHO
107 Записывает в SentPacket->icmp_code значение 0
110 Вызывает FMemory::Memcpy(SentPacket->icmp_data, IcmpPosix::IcmpPayload, IcmpPosix::IcmpPayloadSize)
112 Объявляет — uint16 SentId = getpid() & 0xFFFF;
113 Ветка препроцессора — #if PLATFORM_ANDROID
115   Операция — static_assert(IcmpPosix::IcmpPayloadSize >= sizeof(SentId), "There should be enough space to include the icmp id");
116   Вызывает FMemory::Memcpy(SentPacket->icmp_data, &SentId, sizeof(SentId))
117   Ветка препроцессора — #else
118     Записывает в SentPacket->icmp_id значение SentId
120 Записывает в SentPacket->icmp_seq значение PingSequence++
123 Записывает в SentPacket->icmp_cksum значение 0
124 Записывает в SentPacket->icmp_cksum значение CalculateChecksum(PacketStorage, IcmpPacketSize)
128 Объявляет — FScopeLock PingLock(&IcmpPosix::gPingCS);
129 Объявляет — double TimeLeft = Timeout;
130 Объявляет — double StartTime = FPlatformTime::Seconds();
131 Если (0 < sendto(IcmpSocket, PacketStorage, IcmpPacketSize, 0, reinterpret_cast<struct sockaddr*>(&DestAddress), sizeof(DestAddress)))
133   Объявляет — struct pollfd PollData[1] = { {.fd = IcmpSocket, .events = POLLIN} };
135   Объявляет — bool bDone = false;
137   Цикл с условием — while (!bDone)
139     Объявляет — int NumReady = poll(PollData, 1, int(TimeLeft * 1000.0));
140     Если (NumReady == 0)
143       Если (Result.Status != EIcmpResponseStatus::Unreachable)
145         Записывает в Result.Status значение EIcmpResponseStatus::Timeout
146         Записывает в Result.Time значение Timeout
148       Записывает в bDone значение true
150     Иначе
150       Если (NumReady == 1)
152         Объявляет — struct sockaddr FromAddressUnion = {};
153         Объявляет — socklen_t FromAddressUnionSize = sizeof(FromAddressUnion);
154         Объявляет — uint8 ReceiveBuffer[MaxReceivedPacketSize];
155         Объявляет — int ReadSize = recvfrom(IcmpSocket, ReceiveBuffer, MaxReceivedPacketSize, 0, &FromAddressUnion, &FromAddressUnionSize);
157         Объявляет — double EndTime = FPlatformTime::Seconds();
160         Записывает в Result.Time значение EndTime - StartTime
162         Записывает в TimeLeft значение FPlatformMath::Max(0.0, (double)Timeout - Result.Time)
164         Если (ReadSize == -1)
166           Записывает в Result.Status значение EIcmpResponseStatus::InternalError
167           Записывает в bDone значение true
169         Иначе
169           Если (ReadSize > IpHeaderFixedPartSize)
171             Если (FromAddressUnion.sa_family != AF_INET)
174               Переходит к следующей итерации — continue;
176             Объявляет — const struct sockaddr_in* const FromAddress = reinterpret_cast<struct sockaddr_in*>(&FromAddressUnion);
177             Записывает в Result.ReplyFrom значение IcmpPosix::IpToString(FromAddress)
179             Ветка препроцессора — #if PLATFORM_ANDROID
182               Объявляет — const SIZE_T ReceivedIpHeaderSize = 0;
183               Ветка препроцессора — #else
184                 Объявляет — const struct ip* const ReceivedIpHeader = reinterpret_cast<struct ip*>(ReceiveBuffer);
185                 Если (ReceivedIpHeader->ip_p != IPPROTO_ICMP)
188                   Переходит к следующей итерации — continue;
190                 Объявляет — const SIZE_T ReceivedIpHeaderSize = SIZE_T(ReceivedIpHeader->ip_hl) << 2;
192             Объявляет — const SIZE_T ReceivedHeadersSize = ReceivedIpHeaderSize + IcmpHeaderSize;
194             Если (ReadSize >= ReceivedHeadersSize)
196               Объявляет — const struct icmp* const ReceivedPacket = reinterpret_cast<struct icmp*>(ReceiveBuffer + ReceivedIpHeaderSize);
197               Объявляет — const SIZE_T ReceivedPayloadSize = ReadSize - ReceivedHeadersSize;
199               Выбор ветви — switch (ReceivedPacket->icmp_type)
201                 Ветка ICMP_ECHOREPLY
202                   Если (DestAddress.sin_addr.s_addr == FromAddress->sin_addr.s_addr && ReceivedPayloadSize == IcmpPosix::IcmpPayloadSize && #if PLATFORM_ANDROID // icmp_id sent is not controlled by us on Android. We embedded it on the icmp_data #else SentPacket->icmp_id == ReceivedPacket->icmp_id && #endif SentPacket->icmp_seq == ReceivedPacket->icmp_seq && 0 == FMemory::Memcmp(SentPacket->icmp_data, ReceivedPacket->icmp_data, IcmpPosix::IcmpPayloadSize))
212                     Записывает в Result.Status значение EIcmpResponseStatus::Success
213                     Записывает в bDone значение true
215                   Выходит из ближайшего цикла или switch — break;
216                 Ветка ICMP_UNREACH
217                   Записывает в Result.Status значение EIcmpResponseStatus::Unreachable
220                   Выходит из ближайшего цикла или switch — break;
221                 Ветка default
222                   Выходит из ближайшего цикла или switch — break;
225             Иначе
227               Записывает в Result.Status значение EIcmpResponseStatus::InternalError
228               Записывает в bDone значение true
235 Вызывает close(IcmpSocket)
238 Возвращает Result
```

<a id="sym-1504801"></a>

## CalculateChecksum

Source/Runtime/Online/ICMP/Private/IcmpPrivate.h, строка 60 · prototype

```
int CalculateChecksum(uint8 * Address,int Length)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504782)

Комментарий исходника

```
Calculate the 16-bit one's complement of the one's complement 
sum of the ICMP message starting at the beginning of the IcmpHeader

@param Address byte array to calculate the checksum from
@param Length length of the input byte array
```

<a id="sym-1504802"></a>

## ResolveIp

Source/Runtime/Online/ICMP/Private/IcmpPrivate.h, строка 70 · prototype

```
bool ResolveIp(ISocketSubsystem * SocketSub,const FString & HostName,FString & OutIp)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504783)

Комментарий исходника

```
Convert a string based hostname (ipv4) to a valid ip address

@param HostName the name of the host to look up
@param OutIp [out] the string to copy the IP address to

@return true if conversion was successful, false otherwise
```

<a id="sym-1504803"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1504804"></a>

## HtoNS

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 19 · prototype

```
uint16 HtoNS(uint16 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504805"></a>

## NtoHL

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 20 · prototype

```
uint32 NtoHL(uint32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504806"></a>

## HtoNL

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 21 · prototype

```
uint32 HtoNL(uint32 val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504807"></a>

## UDPPing::FUdpPingHeader::HostToNetwork

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 35 · prototype

```
void UDPPing::FUdpPingHeader::HostToNetwork()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504887)

<a id="sym-1504808"></a>

## UDPPing::FUdpPingHeader::NetworkToHost

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 36 · prototype

```
void UDPPing::FUdpPingHeader::NetworkToHost()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504888)

<a id="sym-1504809"></a>

## UDPPing::FUdpPingBody::HostToNetwork

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 44 · prototype

```
void UDPPing::FUdpPingBody::HostToNetwork()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504889)

<a id="sym-1504810"></a>

## UDPPing::FUdpPingBody::NetworkToHost

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 45 · prototype

```
void UDPPing::FUdpPingBody::NetworkToHost()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504890)

<a id="sym-1504811"></a>

## UDPPing::FUdpPingPacket::HostToNetwork

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 53 · prototype

```
void UDPPing::FUdpPingPacket::HostToNetwork()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504891)

<a id="sym-1504812"></a>

## UDPPing::FUdpPingPacket::NetworkToHost

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 54 · prototype

```
void UDPPing::FUdpPingPacket::NetworkToHost()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504892)

<a id="sym-1504813"></a>

## UDPPing::FUdpPingPacket::Validate

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 56 · prototype

```
bool UDPPing::FUdpPingPacket::Validate(uint16 ExpectedId,uint16 ExpectedSequenceNum) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504893)

<a id="sym-1504814"></a>

## UDPPing::FUdpPingPacket::Create

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 58 · prototype

```
FUdpPingPacket UDPPing::FUdpPingPacket::Create(uint16 Id,uint16 SequenceNum)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504894)

<a id="sym-1504815"></a>

## UDPPing::Pack

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 65 · prototype

```
bool UDPPing::Pack(uint8 * OutBuf,const SIZE_T BufSize,const FUdpPingPacket & Packet)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504895)

<a id="sym-1504816"></a>

## UDPPing::Unpack

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 66 · prototype

```
bool UDPPing::Unpack(FUdpPingPacket & OutPacket,uint8 * const Buf,const SIZE_T BufSize)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504896)

<a id="sym-1504817"></a>

## UDPPing::UpdatePacketChecksum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 67 · prototype

```
bool UDPPing::UpdatePacketChecksum(uint8 * const PingPacketBuf,const SIZE_T BufSize,const bool ToNetworkByteOrder)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504897)

<a id="sym-1504818"></a>

## UDPPing::CalculatePacketChecksum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 68 · prototype

```
uint16 UDPPing::CalculatePacketChecksum(uint8 * const PingPacketBuf,const SIZE_T BufSize)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504898)

<a id="sym-1504819"></a>

## __anonf10254b60111::DECLARE_DELEGATE_OneParam

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 77 · prototype

```
__anonf10254b60111::DECLARE_DELEGATE_OneParam(FGotResultDelegate,FIcmpEchoManyResult)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FGotResultDelegate,FIcmpEchoManyResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504820"></a>

## __anonf10254b60111::DECLARE_DELEGATE_OneParam

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 80 · prototype

```
__anonf10254b60111::DECLARE_DELEGATE_OneParam(FStatusDelegate,EIcmpEchoManyStatus)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FStatusDelegate,EIcmpEchoManyStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504821"></a>

## __anonf10254b60111::CreateDatagramSocket

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 85 · prototype

```
FSocket * __anonf10254b60111::CreateDatagramSocket(ISocketSubsystem & SocketSub,const FName & ProtocolType,bool blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504822"></a>

## __anonf10254b60111::NtoHLL

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 87 · prototype

```
uint64 __anonf10254b60111::NtoHLL(uint64 Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504823"></a>

## __anonf10254b60111::HtoNLL

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 88 · prototype

```
uint64 __anonf10254b60111::HtoNLL(uint64 Val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1504824"></a>

## __anonf10254b60111::CalcStackSize

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 90 · prototype

```
int32 __anonf10254b60111::CalcStackSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1504825"></a>

## FUdpPingWorker::FProgress::FProgress

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 128 · prototype

```
FUdpPingWorker::FProgress::FProgress()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504875)

<a id="sym-1504826"></a>

## FUdpPingWorker::FProgressKey::FProgressKey

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 140 · prototype

```
FUdpPingWorker::FProgressKey::FProgressKey(const FString & InAddress,int InUniqueId)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504876)

<a id="sym-1504827"></a>

## FUdpPingWorker::FProgressKey::operator ==

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 141 · prototype

```
bool FUdpPingWorker::FProgressKey::operator ==(const FProgressKey & Rhs) const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504877)

<a id="sym-1504828"></a>

## FUdpPingWorker::FProgressKey::CalcHash

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 142 · prototype

```
uint32 FUdpPingWorker::FProgressKey::CalcHash() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504878)

<a id="sym-1504829"></a>

## FUdpPingWorker::GetTypeHash

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 144 · function

```
uint32 FUdpPingWorker::GetTypeHash(const FProgressKey & Key)
```

Возвращает результат Key.CalcHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает Key.CalcHash()
```

<a id="sym-1504830"></a>

## FUdpPingWorker::FUdpPingWorker

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 162 · prototype

```
FUdpPingWorker::FUdpPingWorker(ISocketSubsystem * const InSocketSub,const TArray<FIcmpTarget> & InTargets,float Timeout,const FGotResultDelegate & InGotResultDelegate,const FStatusDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504855)

<a id="sym-1504831"></a>

## FUdpPingWorker::~FUdpPingWorker

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 165 · prototype

```
FUdpPingWorker::~FUdpPingWorker()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504856)

<a id="sym-1504832"></a>

## FUdpPingWorker::Init

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 167 · prototype

```
bool FUdpPingWorker::Init()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504857)

<a id="sym-1504833"></a>

## FUdpPingWorker::Run

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 168 · prototype

```
uint32 FUdpPingWorker::Run()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504858)

<a id="sym-1504834"></a>

## FUdpPingWorker::Stop

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 169 · prototype

```
void FUdpPingWorker::Stop()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504859)

<a id="sym-1504835"></a>

## FUdpPingWorker::Exit

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 170 · prototype

```
void FUdpPingWorker::Exit()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504860)

<a id="sym-1504836"></a>

## FUdpPingWorker::IsCanceled

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 172 · prototype

```
bool FUdpPingWorker::IsCanceled() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504861)

<a id="sym-1504837"></a>

## FUdpPingWorker::InitProgressTable

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 175 · prototype

```
bool FUdpPingWorker::InitProgressTable(const TArray<FIcmpTarget> & PingTargets)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504862)

<a id="sym-1504838"></a>

## FUdpPingWorker::GetOrCreateSocket

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 177 · prototype

```
FSocket * FUdpPingWorker::GetOrCreateSocket(const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504863)

<a id="sym-1504839"></a>

## FUdpPingWorker::DestroySockets

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 178 · prototype

```
bool FUdpPingWorker::DestroySockets()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504864)

<a id="sym-1504840"></a>

## FUdpPingWorker::SendPings

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 180 · prototype

```
bool FUdpPingWorker::SendPings(ISocketSubsystem & SocketSub)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504865)

<a id="sym-1504841"></a>

## FUdpPingWorker::CheckAwaitReplies

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 182 · prototype

```
int FUdpPingWorker::CheckAwaitReplies()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504866)

<a id="sym-1504842"></a>

## FUdpPingWorker::SendPing

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 184 · prototype

```
ESendStatus FUdpPingWorker::SendPing(ISocketSubsystem & SocketSub,uint8 * SendBuf,const uint32 BufSize,FProgress & Progress)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504867)

<a id="sym-1504843"></a>

## FUdpPingWorker::SendPing

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 186 · prototype

```
ESendStatus FUdpPingWorker::SendPing(FSocket & Socket,uint8 * SendBuf,const uint32 BufSize,const FInternetAddr & ToAddr,UDPPing::FUdpPingPacket & Packet,double & OutSendTimeSecs)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504868)

<a id="sym-1504844"></a>

## FUdpPingWorker::HasReplyData

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 189 · prototype

```
bool FUdpPingWorker::HasReplyData(FSocket & Socket,const uint32 MinSize)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504869)

<a id="sym-1504845"></a>

## FUdpPingWorker::RecvReplyFrom

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 191 · prototype

```
bool FUdpPingWorker::RecvReplyFrom(FSocket & Socket,uint8 * RecvBuf,const uint32 RecvSize,FInternetAddr & OutRecvFrom,uint64 & OutRecvTimeCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504870)

<a id="sym-1504846"></a>

## FUdpPingWorker::ProcessReply

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 193 · prototype

```
FProgress * FUdpPingWorker::ProcessReply(const FInternetAddr & FromAddr,uint8 * const RecvBuf,const uint32 RecvSize,const uint64 RecvTimeCode,TMap<FProgressKey,FProgress> & ProgressTable)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504871)

<a id="sym-1504847"></a>

## FUdpPingWorker::CalculateTripTime

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 196 · prototype

```
bool FUdpPingWorker::CalculateTripTime(const uint64 ReplyTimeCode,const uint64 CurrentTimeCode,const double TimeoutSecs,float & OutTime,EIcmpResponseStatus & OutStatus)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504872)

<a id="sym-1504848"></a>

## FUdpPingWorker::ResetSequenceNum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 199 · prototype

```
void FUdpPingWorker::ResetSequenceNum()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504873)

<a id="sym-1504849"></a>

## FUdpPingWorker::NextSequenceNum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 200 · prototype

```
int FUdpPingWorker::NextSequenceNum()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504874)

<a id="sym-1504850"></a>

## FUdpPingManyAsync::FUdpPingManyAsync

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 239 · prototype

```
FUdpPingManyAsync::FUdpPingManyAsync(ISocketSubsystem * const InSocketSub,const FIcmpEchoManyCompleteDelegate & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504879)

<a id="sym-1504851"></a>

## FUdpPingManyAsync::~FUdpPingManyAsync

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 241 · prototype

```
FUdpPingManyAsync::~FUdpPingManyAsync()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504880)

<a id="sym-1504852"></a>

## FUdpPingManyAsync::Start

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 243 · prototype

```
void FUdpPingManyAsync::Start(const TArray<FIcmpTarget> & Targets,float Timeout,uint32 StackSize)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504881)

<a id="sym-1504853"></a>

## FUdpPingManyAsync::Tick

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 246 · prototype

```
bool FUdpPingManyAsync::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504883)

<a id="sym-1504854"></a>

## FUdpPingManyAsync::RunWorker

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 249 · prototype

```
FIcmpEchoManyCompleteResult FUdpPingManyAsync::RunWorker(ISocketSubsystem * const SocketSub,const TArray<FIcmpTarget> & Targets,float Timeout)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504884)

<a id="sym-1504855"></a>

## FUdpPingWorker::FUdpPingWorker

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 277 · function

```
FUdpPingWorker::FUdpPingWorker(ISocketSubsystem * const InSocketSub,const TArray<FIcmpTarget> & InTargets,float InTimeout,const FGotResultDelegate & InGotResultDelegate,const FStatusDelegate & InCompletionDelegate)
```

AST · строки 277–290

```
279 Инициализирует — : FRunnable() , Timeout(InTimeout) , NumAwaitingReplies(0) , NumValidRepliesReceived(0) , bCancelOperation(false) , MinPingSendWaitTimeMs(0) , SocketSubsystem(InSocketSub) , Targets(InTargets) , GotResultDelegate(InGotResultDelegate) , CompletionDelegate(InCompletionDelegate)
289 Пустое тело функции.
```

<a id="sym-1504856"></a>

## FUdpPingWorker::~FUdpPingWorker

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 292 · function

```
FUdpPingWorker::~FUdpPingWorker()
```

AST · строки 292–296

```
294 Вызывает DestroySockets()
295 Вызывает SocketTable.Empty()
```

<a id="sym-1504857"></a>

## FUdpPingWorker::Init

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 298 · function

```
bool FUdpPingWorker::Init()
```

AST · строки 298–313

```
300 Вызывает ProgressTable.Empty()
302 Вызывает DestroySockets()
303 Вызывает SocketTable.Empty()
305 Записывает в NumAwaitingReplies значение 0
306 Записывает в NumValidRepliesReceived значение 0
307 Записывает в bCancelOperation значение false
309 Записывает в MinPingSendWaitTimeMs значение FUdpPingWorker::SendWaitTime.GetTotalMilliseconds()
310 Вызывает GConfig->GetDouble(TEXT("Ping"), TEXT("MinPingSendWaitTimeMs"), MinPingSendWaitTimeMs, GEngineIni)
312 Возвращает true
```

<a id="sym-1504858"></a>

## FUdpPingWorker::Run

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 315 · function

```
uint32 FUdpPingWorker::Run()
```

AST · строки 315–362

```
317 Объявляет — bool bOk = true;
321 Если (bOk && !SocketSubsystem)
323   Вызывает UE_LOGF(LogPing, Warning, "Run: no socket subsystem")
324   Записывает в bOk значение false
327 Если (bOk && (Targets.Num() == 0))
329   Вызывает UE_LOGF(LogPing, Warning, "Run; no ping targets")
330   Записывает в bOk значение false
333 Если (bOk && !InitProgressTable(Targets))
335   Вызывает UE_LOGF(LogPing, Warning, "Run; cannot init progress table")
336   Записывает в bOk значение false
341 Записывает в bOk значение bOk && !IsCanceled() && SendPings(*SocketSubsystem)
345 Объявляет — EIcmpEchoManyStatus CompletionStatus = EIcmpEchoManyStatus::Invalid;
346 Если (IsCanceled())
348   Записывает в CompletionStatus значение EIcmpEchoManyStatus::Canceled
350 Иначе
350   Если (bOk)
352     Записывает в CompletionStatus значение EIcmpEchoManyStatus::Success
354   Иначе
356     Записывает в CompletionStatus значение EIcmpEchoManyStatus::Failure
359 Вызывает CompletionDelegate.ExecuteIfBound(CompletionStatus)
361 Возвращает 0
```

<a id="sym-1504859"></a>

## FUdpPingWorker::Stop

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 364 · function

```
void FUdpPingWorker::Stop()
```

Выполняет присваивание bCancelOperation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–367

```
366 Записывает в bCancelOperation значение true
```

<a id="sym-1504860"></a>

## FUdpPingWorker::Exit

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 369 · function

```
void FUdpPingWorker::Exit()
```

AST · строки 369–371

```
370 Пустое тело функции.
```

<a id="sym-1504861"></a>

## FUdpPingWorker::IsCanceled

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 373 · function

```
bool FUdpPingWorker::IsCanceled() const
```

AST · строки 373–376

```
375 Возвращает bCancelOperation
```

<a id="sym-1504862"></a>

## FUdpPingWorker::InitProgressTable

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 378 · function

```
bool FUdpPingWorker::InitProgressTable(const TArray<FIcmpTarget> & PingTargets)
```

AST · строки 378–423

```
380 Если (!SocketSubsystem)
382   Возвращает false
385 Вызывает ProgressTable.Empty()
387 Объявляет — int Index = 0;
389 Перебор — for (const FIcmpTarget& Target : PingTargets)
391   Объявляет — const int EchoId = ++Index;
393   Объявляет — FProgress Progress;
394   Записывает в Progress.Address значение Target.Address
395   Записывает в Progress.Port значение Target.Port
396   Записывает в Progress.TimeoutDuration значение Timeout
397   Записывает в Progress.EchoId значение static_cast<uint16>(EchoId)
399   Объявляет — FString ResolvedAddress;
400   Объявляет — const bool bResolveOk = ResolveIp(SocketSubsystem, Target.Address, ResolvedAddress);
402   Если (bResolveOk)
404     Записывает в Progress.Result.ResolvedAddress значение ResolvedAddress
408     Объявляет — const FProgressKey Key(ResolvedAddress, EchoId);
409     Вызывает ProgressTable.Add(Key, Progress)
411   Иначе
413     Записывает в Progress.Result.Status значение EIcmpResponseStatus::Unresolvable
417     Объявляет — const FProgressKey Key(Target.Address, EchoId);
418     Вызывает ProgressTable.Add(Key, Progress)
422 Возвращает true
```

<a id="sym-1504863"></a>

## FUdpPingWorker::GetOrCreateSocket

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 425 · function

```
FSocket * FUdpPingWorker::GetOrCreateSocket(const FName & ProtocolType)
```

AST · строки 425–445

```
427 Если (!SocketSubsystem)
429   Возвращает nullptr
432 Объявляет — FSocket** FoundSocket = SocketTable.Find(ProtocolType);
433 Если (FoundSocket)
435   Возвращает *FoundSocket
438 Объявляет — FSocket* Socket = CreateDatagramSocket(*SocketSubsystem, ProtocolType, false);
439 Если (!Socket)
441   Возвращает nullptr
444 Возвращает SocketTable.Add(ProtocolType, Socket)
```

<a id="sym-1504864"></a>

## FUdpPingWorker::DestroySockets

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 447 · function

```
bool FUdpPingWorker::DestroySockets()
```

AST · строки 447–465

```
449 Если (!SocketSubsystem)
451   Возвращает false
454 Перебор — for (auto& Elem : SocketTable)
456   Объявляет — FSocket* & Socket = Elem.Value;
457   Если (Socket)
459     Вызывает SocketSubsystem->DestroySocket(Socket)
460     Записывает в Socket значение nullptr
464 Возвращает true
```

<a id="sym-1504865"></a>

## FUdpPingWorker::SendPings

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 467 · function

```
bool FUdpPingWorker::SendPings(ISocketSubsystem & SocketSub)
```

AST · строки 467–666

```
469 Если (ProgressTable.Num() == 0)
471   Вызывает UE_LOGF(LogPing, Warning, "SendPings; empty progress table")
472   Возвращает false
475 Операция — typedef TMap<FProgressKey, FProgress>::TIterator TProgressIterator;
476 Объявляет — TProgressIterator ItSend = ProgressTable.CreateIterator();
478 Объявляет — uint8 SendBuf[SendDataSize]{ 0 };
480 Объявляет — uint64 RecvTimeCode = 0;
481 Объявляет — uint8 RecvBuf[RecvDataSize]{ 0 };
482 Объявляет — TSharedRef<FInternetAddr> RecvFromAddr = SocketSub.CreateInternetAddr();
484 Записывает в NumAwaitingReplies значение 0
485 Записывает в NumValidRepliesReceived значение 0
487 Объявляет — bool bDone = false;
489 Объявляет — uint64 LastSendActivityTimeCycles = FPlatformTime::Cycles64();
490 Объявляет — bool bSentLastPing = false;
491 Объявляет — int NumSkippedPings = -1;
493 Цикл с условием — while (!bDone && !IsCanceled())
498   Перебор — for (TPair<FName, FSocket*>& Elem : SocketTable)
500     Если (IsCanceled())
502       Выходит из ближайшего цикла или switch — break;
505     Объявляет — FSocket* SocketPtr = Elem.Value;
506     Если (!SocketPtr)
509       Переходит к следующей итерации — continue;
512     Если (SocketPtr->Wait(ESocketWaitConditions::WaitForRead, RecvWaitTime) && !IsCanceled())
516       Цикл с условием — while (HasReplyData(*SocketPtr, RecvDataSize))
518         Если (!RecvReplyFrom(*SocketPtr, RecvBuf, RecvDataSize, *RecvFromAddr, RecvTimeCode))
523           Вызывает UE_LOGF(LogPing, Verbose, "SendPings; recv failed")
525           Выходит из ближайшего цикла или switch — break;
528         Вызывает UE_LOGF(LogPing, VeryVerbose, "SendPings; recv reply from %ls", *RecvFromAddr->ToString(false))
530         Объявляет — FProgress* const Progress = ProcessReply(*RecvFromAddr, RecvBuf, RecvDataSize, RecvTimeCode, ProgressTable);
531         Если (Progress)
533           Записывает в Progress->SocketPtr значение nullptr
536           Объявляет — const FIcmpTarget OriginalSendInfo(Progress->Address, Progress->Port);
537           Вызывает GotResultDelegate.ExecuteIfBound(FIcmpEchoManyResult(Progress->Result, OriginalSendInfo))
539           Операция — ++NumValidRepliesReceived
543       Объявляет — const ESocketErrors LastRecvError = SocketSub.GetLastErrorCode();
544       Если (LastRecvError != ESocketErrors::SE_NO_ERROR)
546         Вызывает UE_LOGF(LogPing, Verbose, "SendPings; recv error: %u", LastRecvError)
553   Если (!IsCanceled())
555     Объявляет — const bool bMoreToSend = (bool)ItSend;
558     Записывает в NumAwaitingReplies значение CheckAwaitReplies()
559     Записывает в bDone значение !bMoreToSend && (NumAwaitingReplies == 0)
561     Если (bMoreToSend)
566       Объявляет — const double DeltaSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - LastSendActivityTimeCycles);
567       Если (DeltaSeconds > MaxInactivityWaitTimeSecs)
571         Вызывает UE_LOGF(LogPing, Warning, "SendPings; aborting due to inactivity after %.4f seconds", DeltaSeconds)
574         Записывает в bCancelOperation значение true
575         Выходит из ближайшего цикла или switch — break;
578       Объявляет — const double DeltaMs = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - LastSendActivityTimeCycles);
579       Если (bSentLastPing && (DeltaMs < MinPingSendWaitTimeMs && NumSkippedPings >= 0))
582         Операция — ++NumSkippedPings
583         Переходит к следующей итерации — continue;
586       Если (NumSkippedPings > 0)
588         Вызывает UE_LOGF(LogPing, VeryVerbose, "SendPings: paused sending pings for %d iterations (for %.4f ms, configured wait time is %.4f ms); resuming sends", NumSkippedPings, DeltaMs, MinPingSendWaitTimeMs)
593       Объявляет — FProgress& Progress = ItSend->Value;
595       Объявляет — const ESendStatus Status = SendPing(SocketSub, SendBuf, SendDataSize, Progress);
596       Записывает в NumSkippedPings значение 0
597       Записывает в bSentLastPing значение false
599       Если ((ESendStatus::Ok == Status) || (ESendStatus::NoTarget == Status))
602         Если (ESendStatus::Ok == Status)
605           Записывает в bSentLastPing значение true
606           Записывает в LastSendActivityTimeCycles значение FPlatformTime::Cycles64()
610         Операция — ++ItSend
612       Иначе
612         Если (ESendStatus::Busy == Status)
618           Объявляет — const ESocketErrors LastSendError = SocketSub.GetLastErrorCode();
619           Объявляет — const bool bInternalError = (LastSendError != ESocketErrors::SE_NO_ERROR) && (LastSendError != ESocketErrors::SE_EWOULDBLOCK) && (LastSendError != ESocketErrors::SE_EINPROGRESS);
623           Если (bInternalError)
625             Вызывает UE_LOGF(LogPing, Verbose, "SendPings; (busy) internal socket error: %u", LastSendError)
628             Записывает в Progress.Result.Status значение EIcmpResponseStatus::Unresolvable
629             Операция — ++ItSend
632         Иначе
636           Вызывает UE_LOGF(LogPing, Verbose, "SendPings; send error, status: %u", int(Status))
639           Записывает в Progress.Result.Status значение EIcmpResponseStatus::Unresolvable
640           Операция — ++ItSend
647 Вызывает DestroySockets()
648 Вызывает SocketTable.Empty()
650 Перебор — for (TPair<FProgressKey, FProgress>& Row : ProgressTable)
652   Объявляет — FProgress& Progress = Row.Value;
653   Объявляет — FIcmpEchoResult& Result = Progress.Result;
655   Если (Result.Status != EIcmpResponseStatus::Success && Result.Status != EIcmpResponseStatus::Timeout)
657     Вызывает UE_LOGF(LogPing, Verbose, "SendPings(Done): %ls:%d (id: %d, seq: %d) had non-successful status '%ls' after send loop", *Progress.Address, Progress.Port, Progress.EchoId, Progress.SequenceNum, LexToString(Result.Status))
658     Записывает в Result.Time значение Progress.TimeoutDuration
659     Вызывает Result.ReplyFrom.Empty()
660     Объявляет — const FIcmpTarget SendInfo(Progress.Address, Progress.Port);
661     Вызывает GotResultDelegate.ExecuteIfBound(FIcmpEchoManyResult(Progress.Result, SendInfo))
665 Возвращает true
```

<a id="sym-1504866"></a>

## FUdpPingWorker::CheckAwaitReplies

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 668 · function

```
int FUdpPingWorker::CheckAwaitReplies()
```

AST · строки 668–710

```
670 Объявляет — int NumAwaitingReply = 0;
672 Перебор — for (TPair<FProgressKey, FProgress>& Row : ProgressTable)
674   Объявляет — FProgress& Progress = Row.Value;
675   Объявляет — FIcmpEchoResult& Result = Progress.Result;
677   Объявляет — bool bShouldNotifyFailure = false;
680   Если ((EIcmpResponseStatus::InternalError == Result.Status) && (Progress.StartTime > 0))
682     Объявляет — const double ReplyWaitDuration = FPlatformTime::Seconds() - Progress.StartTime;
684     Если (ReplyWaitDuration >= Progress.TimeoutDuration)
686       Вызывает UE_LOGF(LogPing, Log, "CheckAwaitReplies: %ls:%d (id: %d, seq: %d) timed out after %.4f seconds", *Progress.Address, Progress.Port, Progress.EchoId, Progress.SequenceNum, Progress.TimeoutDuration)
687       Записывает в bShouldNotifyFailure значение true
689       Записывает в Result.Time значение Progress.TimeoutDuration
690       Записывает в Result.Status значение EIcmpResponseStatus::Timeout
692     Иначе
694       Операция — ++NumAwaitingReply
698   Если (bShouldNotifyFailure)
700     Вызывает Result.ReplyFrom.Empty()
701     Записывает в Progress.SocketPtr значение nullptr
704     Объявляет — const FIcmpTarget SendInfo(Progress.Address, Progress.Port);
705     Вызывает GotResultDelegate.ExecuteIfBound(FIcmpEchoManyResult(Progress.Result, SendInfo))
709 Возвращает NumAwaitingReply
```

<a id="sym-1504867"></a>

## FUdpPingWorker::SendPing

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 712 · function

```
FUdpPingWorker::ESendStatus FUdpPingWorker::SendPing(ISocketSubsystem & SocketSub,uint8 * SendBuf,const uint32 BufSize,FProgress & Progress)
```

AST · строки 712–773

```
715 Если (EIcmpResponseStatus::Unresolvable == Progress.Result.Status)
717   Возвращает ESendStatus::NoTarget
720 Объявляет — FIcmpEchoResult& Result = Progress.Result;
722 Если (!Progress.ToAddr.IsValid())
724   Объявляет — TSharedRef<FInternetAddr> IpAddr = SocketSub.CreateInternetAddr();
726   Объявляет — bool bIsValidAddress = false;
727   Вызывает IpAddr->SetIp(*Result.ResolvedAddress, bIsValidAddress)
728   Если (!bIsValidAddress)
730     Вызывает UE_LOGF(LogPing, Verbose, "SendPing; unresolvable IP address")
731     Записывает в Result.Status значение EIcmpResponseStatus::Unresolvable
733     Возвращает ESendStatus::BadTarget
736   Вызывает IpAddr->SetPort(Progress.Port)
738   Записывает в Progress.ToAddr значение TSharedPtr<FInternetAddr>(IpAddr)
741 Вызывает check(Progress.ToAddr.IsValid())
742 Объявляет — TSharedPtr<FInternetAddr> ToAddr = Progress.ToAddr;
744 Если (!Progress.SocketPtr)
747   Объявляет — FSocket* NewSocketPtr = GetOrCreateSocket(ToAddr->GetProtocolType());
748   Если (!NewSocketPtr)
750     Вызывает UE_LOGF(LogPing, Verbose, "SendPing; failed to get socket for IP address: %ls", *Result.ResolvedAddress)
752     Возвращает ESendStatus::NoSocket
755   Записывает в Progress.SocketPtr значение NewSocketPtr
758 Объявляет — FSocket *const SocketPtr = Progress.SocketPtr;
759 Вызывает check(SocketPtr)
760 Если (!SocketPtr->Wait(ESocketWaitConditions::WaitForWrite, SendWaitTime))
763   Возвращает ESendStatus::Busy
767 Объявляет — const uint16 SeqNum = static_cast<uint16>(NextSequenceNum());
768 Записывает в Progress.SequenceNum значение SeqNum
769 Объявляет — UDPPing::FUdpPingPacket PingPacket = UDPPing::FUdpPingPacket::Create(Progress.EchoId, SeqNum);
772 Возвращает SendPing(*SocketPtr, SendBuf, BufSize, *ToAddr, PingPacket, Progress.StartTime)
```

<a id="sym-1504868"></a>

## FUdpPingWorker::SendPing

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 775 · function

```
FUdpPingWorker::ESendStatus FUdpPingWorker::SendPing(FSocket & Socket,uint8 * SendBuf,const uint32 BufSize,const FInternetAddr & ToAddr,UDPPing::FUdpPingPacket & Packet,double & OutSendTimeSecs)
```

AST с фрагментами · строки 775–816

```
778 Вызывает UE_LOGF(LogPing, VeryVerbose, "SendPing; %ls  id=%u (%#06x)", *ToAddr.ToString(true), Packet.Header.Id, Packet.Header.Id)
781 Вызывает check(BufSize >= SendDataSize)
782 Если (BufSize < SendDataSize)
784   Возвращает ESendStatus::BadBuffer
787 Вызывает Packet.HostToNetwork()
790 Вызывает FMemory::Memset(SendBuf, 0, SendDataSize)
791 Вызывает UDPPing::Pack(SendBuf, SendDataSize, Packet)
792 Вызывает UDPPing::UpdatePacketChecksum(SendBuf, SendDataSize, true)
795 Объявляет — int32 BytesSent = 0;
796 Записывает в OutSendTimeSecs значение FPlatformTime::Seconds()
798 Если (!Socket.SendTo(SendBuf, SendDataSize, BytesSent, ToAddr))
800   Вызывает UE_LOGF(LogPing, Verbose, "SendPing: failed to send datagram")
801   Возвращает ESendStatus::SocketSendFail
804 Если (BytesSent != SendDataSize)
806   Вызывает UE_LOG(LogPing, Verbose, TEXT("SendPing: failed, sent %d/%" SIZE_T_FMT " bytes"), BytesSent, SendDataSize)
807   Возвращает ESendStatus::BadSendSize
810 Вызывает UE_LOG(LogPing, VeryVerbose, TEXT("SendPing; %s  id=%u (%#06x)  seq=%#06x  chk=%#06x  sendtime=%.4f  ok (%d/%" SIZE_T_FMT " bytes)"), *ToAddr.ToString(true), NtoHS(Packet.Header.Id), NtoHS(Packet.Header.Id), NtoHS(Packet.Header.Sequence), NtoHS(reinterpret_cast<UDPPing::FUdpPingHeader* const>(SendBuf)->Checksum), OutSendTimeSecs, BytesSent, SendDataSize)
815 Возвращает ESendStatus::Ok
```

<a id="sym-1504869"></a>

## FUdpPingWorker::HasReplyData

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 818 · function

```
bool FUdpPingWorker::HasReplyData(FSocket & Socket,const uint32 MinSize)
```

AST · строки 818–824

```
820 Объявляет — uint32 DataSize(0u);
821 Объявляет — const bool bHasData = Socket.HasPendingData(DataSize) && (DataSize >= MinSize);
823 Возвращает bHasData
```

<a id="sym-1504870"></a>

## FUdpPingWorker::RecvReplyFrom

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 826 · function

```
bool FUdpPingWorker::RecvReplyFrom(FSocket & Socket,uint8 * RecvBuf,const uint32 RecvSize,FInternetAddr & OutRecvFrom,uint64 & OutRecvTimeCode)
```

AST · строки 826–842

```
829 Вызывает FMemory::Memset(RecvBuf, 0, RecvSize)
831 Объявляет — int32 BytesRead = 0;
832 Объявляет — const bool bRecvOk = Socket.RecvFrom(RecvBuf, RecvSize, BytesRead, OutRecvFrom);
834 Если (bRecvOk)
836   Записывает в OutRecvTimeCode значение FPlatformTime::Cycles64()
839 Вызывает UE_LOGF(LogPing, VeryVerbose, "RecvReplyFrom: recv %d/%d bytes", BytesRead, RecvSize)
841 Возвращает bRecvOk && (BytesRead == RecvSize)
```

<a id="sym-1504871"></a>

## FUdpPingWorker::ProcessReply

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 844 · function

```
FUdpPingWorker::FProgress * FUdpPingWorker::ProcessReply(const FInternetAddr & FromAddr,uint8 * const RecvBuf,const uint32 RecvSize,const uint64 RecvTimeCode,TMap<FProgressKey,FProgress> & ProgressTable)
```

AST · строки 844–919

```
848 Объявляет — UDPPing::FUdpPingPacket RecvPacket;
849 Вызывает FMemory::Memset(&RecvPacket, 0, sizeof(UDPPing::FUdpPingPacket))
850 Вызывает UDPPing::Unpack(RecvPacket, RecvBuf, RecvSize)
853 Вызывает RecvPacket.NetworkToHost()
856 Объявляет — const uint16 RecvChecksum = NtoHS(RecvPacket.Header.Checksum);
859 Объявляет — const uint16 LocalChecksum = UDPPing::CalculatePacketChecksum(RecvBuf, RecvSize);
861 Если (RecvChecksum != LocalChecksum)
863   Вызывает UE_LOGF(LogPing, Verbose, "ProcessReply; checksum mismatch: recv{%#06x} != local{%#06x}", RecvChecksum, LocalChecksum)
865   Возвращает nullptr
869 Объявляет — const FProgressKey LookupKey(FromAddr.ToString(false), RecvPacket.Header.Id);
871 Объявляет — FProgress* const FoundProgress = ProgressTable.Find(LookupKey);
872 Если (!FoundProgress)
874   Вызывает UE_LOGF(LogPing, Verbose, "ProcessReply; progress info not found for %ls", *LookupKey.Address)
875   Возвращает nullptr
878 Объявляет — FProgress& Progress = *FoundProgress;
879 Объявляет — FIcmpEchoResult& Result = Progress.Result;
881 Вызывает check(LookupKey.Address == Result.ResolvedAddress)
882 Если (LookupKey.Address != Result.ResolvedAddress)
886   Вызывает UE_LOGF(LogPing, Verbose, "ProcessReply; address mismatch  %ls != %ls", *LookupKey.Address, *Result.ResolvedAddress)
888   Возвращает nullptr
891 Если (EIcmpResponseStatus::InternalError != Result.Status)
894   Возвращает nullptr
899 Если (!RecvPacket.Validate(Progress.EchoId, Progress.SequenceNum))
901   Вызывает UE_LOGF(LogPing, Verbose, "ProcessReply; data mismatch: recv{id=%u  seq=%u} != expect{id=%u  seq=%u}", Progress.EchoId, Progress.SequenceNum, RecvPacket.Header.Id, RecvPacket.Header.Sequence)
903   Возвращает nullptr
909 Объявляет — const double TimeoutSecs = Progress.TimeoutDuration;
911 Записывает в Result.ReplyFrom значение LookupKey.Address
912 Вызывает CalculateTripTime(RecvPacket.Body.TimeCode, RecvTimeCode, TimeoutSecs, Result.Time, Result.Status)
914 Вызывает UE_LOGF(LogPing, VeryVerbose, "ProcessReply; ok: %ls:%u (%ls)  id=%u (%#06x)  seq=%#06x  ping=%.4f s  status=%d", *Progress.Address, Progress.Port, *Result.ResolvedAddress, Progress.EchoId, Progress.EchoId, Progress.SequenceNum, Result.Time, int(Result.Status))
918 Возвращает FoundProgress
```

<a id="sym-1504872"></a>

## FUdpPingWorker::CalculateTripTime

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 921 · function

```
bool FUdpPingWorker::CalculateTripTime(const uint64 ReplyTimeCode,const uint64 CurrentTimeCode,const double TimeoutSecs,float & OutTime,EIcmpResponseStatus & OutStatus)
```

AST · строки 921–941

```
924 Объявляет — const double DurationSecs = FPlatformTime::ToSeconds64(CurrentTimeCode - ReplyTimeCode);
925 Объявляет — const bool bIsValid = (DurationSecs > 0.0) && (DurationSecs < MaxTripTimeSecs);
927 Если (bIsValid)
929   Записывает в OutTime значение static_cast<float>(DurationSecs)
930   Записывает в OutStatus значение EIcmpResponseStatus::Success
932 Иначе
934   Записывает в OutTime значение -1
935   Записывает в OutStatus значение EIcmpResponseStatus::InternalError
938 Вызывает UE_LOGF(LogPing, VeryVerbose, "CalculateTripTime; time=%.4f s  status=%d", DurationSecs, int(OutStatus))
940 Возвращает bIsValid
```

<a id="sym-1504873"></a>

## FUdpPingWorker::ResetSequenceNum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 943 · function

```
void FUdpPingWorker::ResetSequenceNum()
```

Выполняет присваивание SequenceNum из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 943–946

```
945 Записывает в SequenceNum значение 0
```

<a id="sym-1504874"></a>

## FUdpPingWorker::NextSequenceNum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 948 · function

```
int FUdpPingWorker::NextSequenceNum()
```

AST · строки 948–953

```
950 Объявляет — const int Seq = SequenceNum;
951 Операция — ++SequenceNum
952 Возвращает Seq
```

<a id="sym-1504875"></a>

## FUdpPingWorker::FProgress::FProgress

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 957 · function

```
FUdpPingWorker::FProgress::FProgress()
```

Выполняет присваивание Result.Status из EIcmpResponseStatus::InternalError. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 957–966

```
965 Записывает в Result.Status значение EIcmpResponseStatus::InternalError
```

<a id="sym-1504876"></a>

## FUdpPingWorker::FProgressKey::FProgressKey

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 970 · function

```
FUdpPingWorker::FProgressKey::FProgressKey(const FString & InAddress,int InUniqueId)
```

Границы Ctags · строки 970–973

```
973 Пустое тело функции.
```

<a id="sym-1504877"></a>

## FUdpPingWorker::FProgressKey::operator ==

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 975 · function

```
bool FUdpPingWorker::FProgressKey::operator ==(const FProgressKey & Rhs) const
```

Границы Ctags · строки 975–978

```
977 Возвращает (Address == Rhs.Address) && (UniqueId == Rhs.UniqueId)
```

<a id="sym-1504878"></a>

## FUdpPingWorker::FProgressKey::CalcHash

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 980 · function

```
uint32 FUdpPingWorker::FProgressKey::CalcHash() const
```

Границы Ctags · строки 980–983

```
982 Возвращает HashCombine(GetTypeHash(Address), GetTypeHash(UniqueId))
```

<a id="sym-1504879"></a>

## FUdpPingManyAsync::FUdpPingManyAsync

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 987 · function

```
FUdpPingManyAsync::FUdpPingManyAsync(ISocketSubsystem * const InSocketSub,const FIcmpEchoManyCompleteDelegate & InCompletionDelegate)
```

AST · строки 987–992

```
988 Инициализирует — : FTSTickerObjectBase(0) , SocketSub(InSocketSub) , CompletionDelegate(InCompletionDelegate) , bThreadCompleted(false)
992 Пустое тело функции.
```

<a id="sym-1504880"></a>

## FUdpPingManyAsync::~FUdpPingManyAsync

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 994 · function

```
FUdpPingManyAsync::~FUdpPingManyAsync()
```

AST · строки 994–1002

```
996 Вызывает check(IsInGameThread())
998 Если (FutureResult.IsValid())
1000   Вызывает FutureResult.Wait()
```

<a id="sym-1504881"></a>

## FUdpPingManyAsync::Start

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1004 · function

```
void FUdpPingManyAsync::Start(const TArray<FIcmpTarget> & Targets,float Timeout,uint32 StackSize)
```

AST · строки 1004–1021

```
1006 Если (!SocketSub)
1008   Записывает в bThreadCompleted значение true
1009   Завершает вызов без значения
1012 Записывает в bThreadCompleted значение false
1013 Объявляет — TFunction<FIcmpEchoManyCompleteResult()> WorkerTask = [this, Targets, Timeout]() { auto Result = FUdpPingManyAsync::RunWorker(SocketSub, Targets, Timeout); bThreadCompleted = true; return Result; };
1020 Записывает в FutureResult значение AsyncThread(WorkerTask, StackSize)
```

<a id="sym-1504882"></a>

## FUdpPingManyAsync::Start::__anonf10254b60202

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1014 · function

```
FUdpPingManyAsync::Start::__anonf10254b60202()
```

Лямбда AST · строки 1014–1018

```
1013 Захват лямбды — [this, Targets, Timeout]
1015 Объявляет — auto Result = FUdpPingManyAsync::RunWorker(SocketSub, Targets, Timeout);
1016 Записывает в bThreadCompleted значение true
1017 Возвращает Result
```

<a id="sym-1504883"></a>

## FUdpPingManyAsync::Tick

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1023 · function

```
bool FUdpPingManyAsync::Tick(float DeltaTime)
```

AST · строки 1023–1042

```
1025 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UDPPing_Tick)
1027 Если (bThreadCompleted)
1029   Объявляет — FIcmpEchoManyCompleteResult Result;
1030   Если (FutureResult.IsValid())
1032     Записывает в Result значение FutureResult.Get()
1035   Вызывает CompletionDelegate.ExecuteIfBound(Result)
1037   Операция — delete this
1038   Возвращает false
1041 Возвращает true
```

<a id="sym-1504884"></a>

## FUdpPingManyAsync::RunWorker

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1044 · function

```
FIcmpEchoManyCompleteResult FUdpPingManyAsync::RunWorker(ISocketSubsystem * const SocketSub,const TArray<FIcmpTarget> & Targets,float Timeout)
```

AST · строки 1044–1067

```
1046 Объявляет — FIcmpEchoManyCompleteResult EndResult;
1048 Объявляет — FGotResultDelegate OnGotResult;
1049 Вызывает OnGotResult.BindLambda([&EndResult](FIcmpEchoManyResult Result) { // Push result into total. EndResult.AllResults.Add(Result); })
1055 Объявляет — FStatusDelegate OnCompleted;
1056 Вызывает OnCompleted.BindLambda([&EndResult](EIcmpEchoManyStatus EndStatus) { // Done, so just need the status of the completed work. EndResult.Status = EndStatus; })
1062 Объявляет — FUdpPingWorker PingWorker(SocketSub, Targets, Timeout, OnGotResult, OnCompleted);
1063 Вызывает PingWorker.Init()
1064 Вызывает PingWorker.Run()
1066 Возвращает EndResult
```

<a id="sym-1504885"></a>

## FUdpPingManyAsync::RunWorker::__anonf10254b60302

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1050 · function

```
FUdpPingManyAsync::RunWorker::__anonf10254b60302(FIcmpEchoManyResult Result)
```

Лямбда AST · строки 1050–1053

```
1049 Захват лямбды — [&EndResult]
1052 Вызывает EndResult.AllResults.Add(Result)
```

<a id="sym-1504886"></a>

## FUdpPingManyAsync::RunWorker::__anonf10254b60402

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1057 · function

```
FUdpPingManyAsync::RunWorker::__anonf10254b60402(EIcmpEchoManyStatus EndStatus)
```

Лямбда AST · строки 1057–1060

```
1056 Захват лямбды — [&EndResult]
1059 Записывает в EndResult.Status значение EndStatus
```

<a id="sym-1504887"></a>

## UDPPing::FUdpPingHeader::HostToNetwork

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1073 · function

```
void UDPPing::FUdpPingHeader::HostToNetwork()
```

AST · строки 1073–1077

```
1075 Записывает в Id значение HtoNS(Id)
1076 Записывает в Sequence значение HtoNS(Sequence)
```

<a id="sym-1504888"></a>

## UDPPing::FUdpPingHeader::NetworkToHost

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1079 · function

```
void UDPPing::FUdpPingHeader::NetworkToHost()
```

AST · строки 1079–1083

```
1081 Записывает в Id значение NtoHS(Id)
1082 Записывает в Sequence значение NtoHS(Sequence)
```

<a id="sym-1504889"></a>

## UDPPing::FUdpPingBody::HostToNetwork

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1085 · function

```
void UDPPing::FUdpPingBody::HostToNetwork()
```

AST · строки 1085–1090

```
1087 Записывает в TimeCode значение HtoNLL(TimeCode)
1088 Записывает в Data[0] значение HtoNL(Data[0])
1089 Записывает в Data[1] значение HtoNL(Data[1])
```

<a id="sym-1504890"></a>

## UDPPing::FUdpPingBody::NetworkToHost

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1092 · function

```
void UDPPing::FUdpPingBody::NetworkToHost()
```

AST · строки 1092–1097

```
1094 Записывает в TimeCode значение NtoHLL(TimeCode)
1095 Записывает в Data[0] значение NtoHL(Data[0])
1096 Записывает в Data[1] значение NtoHL(Data[1])
```

<a id="sym-1504891"></a>

## UDPPing::FUdpPingPacket::HostToNetwork

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1099 · function

```
void UDPPing::FUdpPingPacket::HostToNetwork()
```

AST · строки 1099–1103

```
1101 Вызывает Header.HostToNetwork()
1102 Вызывает Body.HostToNetwork()
```

<a id="sym-1504892"></a>

## UDPPing::FUdpPingPacket::NetworkToHost

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1105 · function

```
void UDPPing::FUdpPingPacket::NetworkToHost()
```

AST · строки 1105–1109

```
1107 Вызывает Header.NetworkToHost()
1108 Вызывает Body.NetworkToHost()
```

<a id="sym-1504893"></a>

## UDPPing::FUdpPingPacket::Validate

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1111 · function

```
bool UDPPing::FUdpPingPacket::Validate(uint16 ExpectedId,uint16 ExpectedSequenceNum) const
```

AST · строки 1111–1116

```
1114 Возвращает (Header.Id == ExpectedId) && (Header.Sequence == ExpectedSequenceNum) && (Body.Data[0] == PingDataHigh) && (Body.Data[1] == PingDataLow) && (Body.TimeCode != 0u)
```

<a id="sym-1504894"></a>

## UDPPing::FUdpPingPacket::Create

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1118 · function

```
FUdpPingPacket UDPPing::FUdpPingPacket::Create(uint16 Id,uint16 SequenceNum)
```

AST · строки 1118–1132

```
1121 Объявляет — FUdpPingPacket Packet;
1122 Вызывает FMemory::Memset(&Packet, 0, sizeof(FUdpPingPacket))
1123 Объявляет — FUdpPingHeader& Header = Packet.Header;
1124 Записывает в Header.Id значение Id
1125 Записывает в Header.Sequence значение SequenceNum
1127 Записывает в Packet.Body.Data[0] значение PingDataHigh
1128 Записывает в Packet.Body.Data[1] значение PingDataLow
1129 Записывает в Packet.Body.TimeCode значение FPlatformTime::Cycles64()
1131 Возвращает Packet
```

<a id="sym-1504895"></a>

## UDPPing::Pack

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1134 · function

```
bool UDPPing::Pack(uint8 * OutBuf,const SIZE_T BufSize,const FUdpPingPacket & InPacket)
```

AST · строки 1134–1152

```
1136 Если (!OutBuf || (BufSize < SizePacked))
1138   Возвращает false
1141 Объявляет — FUdpPingHeader& OutHeader = *reinterpret_cast<FUdpPingHeader*>(OutBuf);
1142 Записывает в OutHeader.Id значение InPacket.Header.Id
1143 Записывает в OutHeader.Sequence значение InPacket.Header.Sequence
1144 Записывает в OutHeader.Checksum значение InPacket.Header.Checksum
1146 Объявляет — FUdpPingBody& OutBody = *reinterpret_cast<FUdpPingBody*>(OutBuf + HeaderSize);
1147 Записывает в OutBody.TimeCode значение InPacket.Body.TimeCode
1148 Записывает в OutBody.Data[0] значение InPacket.Body.Data[0]
1149 Записывает в OutBody.Data[1] значение InPacket.Body.Data[1]
1151 Возвращает true
```

<a id="sym-1504896"></a>

## UDPPing::Unpack

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1154 · function

```
bool UDPPing::Unpack(FUdpPingPacket & OutPacket,uint8 * const InBuf,const SIZE_T BufSize)
```

AST · строки 1154–1172

```
1156 Если (!InBuf || (BufSize < SizePacked))
1158   Возвращает false
1161 Объявляет — FUdpPingHeader& InHeader = *reinterpret_cast<FUdpPingHeader*>(InBuf);
1162 Записывает в OutPacket.Header.Id значение InHeader.Id
1163 Записывает в OutPacket.Header.Sequence значение InHeader.Sequence
1164 Записывает в OutPacket.Header.Checksum значение InHeader.Checksum
1166 Объявляет — FUdpPingBody& InBody = *reinterpret_cast<FUdpPingBody*>(InBuf + HeaderSize);
1167 Записывает в OutPacket.Body.TimeCode значение InBody.TimeCode
1168 Записывает в OutPacket.Body.Data[0] значение InBody.Data[0]
1169 Записывает в OutPacket.Body.Data[1] значение InBody.Data[1]
1171 Возвращает true
```

<a id="sym-1504897"></a>

## UDPPing::UpdatePacketChecksum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1174 · function

```
bool UDPPing::UpdatePacketChecksum(uint8 * const PingPacketBuf,const SIZE_T BufSize,const bool ToNetworkByteOrder)
```

AST · строки 1174–1186

```
1176 Если (BufSize < SizePacked)
1178   Возвращает false
1181 Объявляет — FUdpPingHeader& Header = *reinterpret_cast<FUdpPingHeader*>(PingPacketBuf);
1182 Записывает в Header.Checksum значение 0
1183 Объявляет — const uint16 Checksum = static_cast<uint16>(CalculateChecksum(PingPacketBuf, SizePacked));
1184 Записывает в Header.Checksum значение ToNetworkByteOrder ? HtoNS(Checksum) : Checksum
1185 Возвращает true
```

<a id="sym-1504898"></a>

## UDPPing::CalculatePacketChecksum

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1188 · function

```
uint16 UDPPing::CalculatePacketChecksum(uint8 * const PingPacketBuf,const SIZE_T BufSize)
```

AST · строки 1188–1201

```
1190 Вызывает check(PingPacketBuf)
1191 Вызывает check(BufSize > 0)
1193 Объявляет — FUdpPingHeader& Header = *reinterpret_cast<FUdpPingHeader*>(PingPacketBuf);
1194 Объявляет — const uint16 OldValue = Header.Checksum;
1196 Записывает в Header.Checksum значение 0
1197 Объявляет — const uint16 ChecksumResult = static_cast<uint16>(CalculateChecksum(PingPacketBuf, SizePacked));
1198 Записывает в Header.Checksum значение OldValue
1200 Возвращает ChecksumResult
```

<a id="sym-1504899"></a>

## __anonf10254b60511::CreateDatagramSocket

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1209 · function

```
FSocket * __anonf10254b60511::CreateDatagramSocket(ISocketSubsystem & SocketSub,const FName & ProtocolType,bool blocking)
```

AST · строки 1209–1224

```
1211 Объявляет — FSocket* const Socket = SocketSub.CreateSocket(NAME_DGram, TEXT("UDPPing"), ProtocolType);
1212 Если (!Socket)
1214   Возвращает nullptr
1217 Если (!blocking && !Socket->SetNonBlocking(true))
1219   Вызывает SocketSub.DestroySocket(Socket)
1220   Возвращает nullptr
1223 Возвращает Socket
```

<a id="sym-1504900"></a>

## __anonf10254b60511::NtoHLL

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1226 · function

```
uint64 __anonf10254b60511::NtoHLL(uint64 Val)
```

AST · строки 1226–1230

```
1228 Объявляет — static const bool bNoConvert = (NtoHL(1) == 1);
1229 Возвращает bNoConvert ? Val : ((static_cast<uint64>(NtoHL(Val)) << 32) + NtoHL(Val >> 32))
```

<a id="sym-1504901"></a>

## __anonf10254b60511::HtoNLL

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1232 · function

```
uint64 __anonf10254b60511::HtoNLL(uint64 Val)
```

AST · строки 1232–1236

```
1234 Объявляет — static const bool bNoConvert = (HtoNL(1) == 1);
1235 Возвращает bNoConvert ? Val : ((static_cast<uint64>(HtoNL(Val)) << 32) + HtoNL(Val >> 32))
```

<a id="sym-1504902"></a>

## __anonf10254b60511::CalcStackSize

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1238 · function

```
int32 __anonf10254b60511::CalcStackSize()
```

AST · строки 1238–1256

```
1240 Объявляет — int32 StackSize = 0;
1242 Ветка препроцессора — #if PING_ALLOWS_CUSTOM_THREAD_SIZE
1243   Объявляет — static const int32 MinSize = 32 * 1024;
1244   Объявляет — static const int32 MaxSize = 2 * 1024 * 1024;
1246   Вызывает GConfig->GetInt(TEXT("Ping"), TEXT("StackSize"), StackSize, GEngineIni)
1249   Если (StackSize != 0)
1251     Записывает в StackSize значение FMath::Clamp(StackSize, MinSize, MaxSize)
1255 Возвращает StackSize
```

<a id="sym-1504903"></a>

## FUDPPing::UDPEchoMany

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1261 · function

```
void FUDPPing::UDPEchoMany(const TArray<FIcmpTarget> & Targets,float Timeout,FIcmpEchoManyCompleteCallback CompletionCallback)
```

AST · строки 1261–1268

```
1264 Объявляет — FIcmpEchoManyCompleteDelegate CompletionDelegate;
1265 Вызывает CompletionDelegate.BindLambda(CompletionCallback)
1267 Вызывает UDPEchoMany(Targets, Timeout, CompletionDelegate)
```

<a id="sym-1504904"></a>

## FUDPPing::UDPEchoMany

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1270 · function

```
void FUDPPing::UDPEchoMany(const TArray<FIcmpTarget> & Targets,float Timeout,FIcmpEchoManyCompleteDelegate CompletionDelegate)
```

AST · строки 1270–1283

```
1273 Объявляет — const int32 StackSize = CalcStackSize();
1275 Объявляет — ISocketSubsystem *const SocketSub = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
1277 Объявляет — FUdpPingManyAsync *const PingMany = new FUdpPingManyAsync(SocketSub, CompletionDelegate);
1278 Вызывает check(PingMany)
1279 Если (PingMany)
1281   Вызывает PingMany->Start(Targets, Timeout, StackSize)
```

<a id="sym-1504905"></a>

## UDPEchoImpl

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1296 · function

```
FIcmpEchoResult UDPEchoImpl(ISocketSubsystem * SocketSub,const FString & TargetAddress,float Timeout)
```

AST · строки 1296–1470

```
1298 Операция — struct FUDPPingHeader { uint16 Id; uint16 Sequence; uint16 Checksum; }
1306 Объявляет — static const SIZE_T UDPPingHeaderSize = sizeof(FUDPPingHeader);
1309 Объявляет — static const SIZE_T PacketSize = UDPPingHeaderSize + UDPPing::PayloadSize;
1312 Объявляет — static const SIZE_T ResultPacketSize = PacketSize;
1315 Объявляет — static const SIZE_T TimeCodeOffset = UDPPingHeaderSize;
1318 Объявляет — static const SIZE_T MagicNumberOffset = TimeCodeOffset + sizeof(uint64);
1320 Объявляет — static int PingSequence = 0;
1322 Объявляет — FIcmpEchoResult Result;
1323 Записывает в Result.Status значение EIcmpResponseStatus::InternalError
1325 Объявляет — FString PortStr;
1327 Объявляет — TArray<FString> IpParts;
1328 Объявляет — int32 NumTokens = TargetAddress.ParseIntoArray(IpParts, TEXT(":"));
1330 Объявляет — FString Address = TargetAddress;
1331 Если (NumTokens == 2)
1333   Записывает в Address значение IpParts[0]
1334   Записывает в PortStr значение IpParts[1]
1337 Объявляет — FString ResolvedAddress;
1338 Если (!ResolveIp(SocketSub, Address, ResolvedAddress))
1340   Записывает в Result.Status значение EIcmpResponseStatus::Unresolvable
1341   Возвращает Result
1344 Объявляет — int32 Port = 0;
1345 Вызывает LexFromString(Port, *PortStr)
1348 Если (SocketSub)
1350   Объявляет — TSharedRef<FInternetAddr> ToAddr = SocketSub->CreateInternetAddr();
1352   Объявляет — bool bIsValid = false;
1353   Вызывает ToAddr->SetIp(*ResolvedAddress, bIsValid)
1354   Вызывает ToAddr->SetPort(Port)
1356   Если (bIsValid)
1358     Объявляет — uint8 SendBuffer[PacketSize];
1360     Вызывает FMemory::Memset(SendBuffer, 0, PacketSize)
1361     Записывает в Result.ResolvedAddress значение ResolvedAddress
1363     Объявляет — FSocket* Socket = SocketSub->CreateSocket(NAME_DGram, TEXT("UDPPing"), ToAddr->GetProtocolType());
1364     Если (Socket)
1366       Объявляет — uint16 SentId = (uint16)FPlatformProcess::GetCurrentProcessId();
1367       Объявляет — uint16 SentSeq = PingSequence++;
1369       Объявляет — FUDPPingHeader* PacketHeader = reinterpret_cast<FUDPPingHeader*>(SendBuffer);
1370       Записывает в PacketHeader->Id значение HtoNS(SentId)
1371       Записывает в PacketHeader->Sequence значение HtoNS(SentSeq)
1372       Записывает в PacketHeader->Checksum значение 0
1375       Объявляет — uint32* PayloadStart = (uint32*)(SendBuffer + MagicNumberOffset);
1376       Записывает в PayloadStart[0] значение HtoNL(PingDataHigh)
1377       Записывает в PayloadStart[1] значение HtoNL(PingDataLow)
1380       Объявляет — uint64* TimeCodeStart = (uint64*)(SendBuffer + TimeCodeOffset);
1381       Объявляет — uint64 TimeCode = FPlatformTime::Cycles64();
1382       Записывает в TimeCodeStart[0] значение TimeCode
1385       Записывает в PacketHeader->Checksum значение CalculateChecksum(SendBuffer, PacketSize)
1387       Объявляет — uint8 ResultBuffer[ResultPacketSize];
1389       Объявляет — double TimeLeft = Timeout;
1390       Объявляет — double StartTime = FPlatformTime::Seconds();
1392       Объявляет — int32 BytesSent = 0;
1393       Если (Socket->SendTo(SendBuffer, PacketSize, BytesSent, *ToAddr))
1395         Объявляет — bool bDone = false;
1396         Цикл с условием — while (!bDone)
1398           Если (Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromSeconds(TimeLeft)))
1400             Объявляет — double EndTime = FPlatformTime::Seconds();
1401             Записывает в TimeLeft значение FPlatformMath::Max(0.0, (double)Timeout - (EndTime - StartTime))
1403             Объявляет — int32 BytesRead = 0;
1404             Объявляет — TSharedRef<FInternetAddr> RecvAddr = SocketSub->CreateInternetAddr();
1405             Если (Socket->RecvFrom(ResultBuffer, ResultPacketSize, BytesRead, *RecvAddr))
1407               Если (BytesRead == ResultPacketSize)
1409                 Объявляет — uint64 NowTime = FPlatformTime::Cycles64();
1411                 Записывает в Result.ReplyFrom значение RecvAddr->ToString(false)
1412                 Объявляет — FUDPPingHeader* RecvHeader = reinterpret_cast<FUDPPingHeader*>(ResultBuffer);
1415                 Объявляет — const uint16 RecvChecksum = RecvHeader->Checksum;
1416                 Записывает в RecvHeader->Checksum значение 0
1417                 Объявляет — const uint16 LocalChecksum = (uint16)CalculateChecksum((uint8*)RecvHeader, PacketSize);
1419                 Если (RecvChecksum == LocalChecksum)
1422                   Записывает в RecvHeader->Id значение NtoHS(RecvHeader->Id)
1423                   Записывает в RecvHeader->Sequence значение NtoHS(RecvHeader->Sequence)
1425                   Объявляет — uint32* MagicNumberPtr = (uint32*)(ResultBuffer + MagicNumberOffset);
1426                   Если (MagicNumberPtr[0] == PingDataHigh && MagicNumberPtr[1] == PingDataLow)
1429                     Объявляет — uint64* TimeCodePtr = (uint64*)(ResultBuffer + TimeCodeOffset);
1430                     Объявляет — uint64 PrevTime = *TimeCodePtr;
1431                     Объявляет — double DeltaTime = (NowTime - PrevTime) * FPlatformTime::GetSecondsPerCycle64();
1433                     Если (Result.ReplyFrom == Result.ResolvedAddress && RecvHeader->Id == SentId && RecvHeader->Sequence == SentSeq && DeltaTime >= 0.0 && DeltaTime < (60.0 * 1000.0))
1437                       Записывает в Result.Time значение DeltaTime
1438                       Записывает в Result.Status значение EIcmpResponseStatus::Success
1443                 Записывает в bDone значение true
1446             Иначе
1449               Записывает в bDone значение true
1452           Иначе
1455             Записывает в Result.Status значение EIcmpResponseStatus::Timeout
1456             Вызывает Result.ReplyFrom.Empty()
1457             Записывает в Result.Time значение Timeout
1459             Записывает в bDone значение true
1465     Вызывает SocketSub->DestroySocket(Socket)
1469 Возвращает Result
```

<a id="sym-1504906"></a>

## FUDPPingAsyncResult::FUDPPingAsyncResult

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1477 · function

```
FUDPPingAsyncResult::FUDPPingAsyncResult(ISocketSubsystem * InSocketSub,const FString & TargetAddress,float Timeout,uint32 StackSize,FIcmpEchoResultCallback InCallback)
```

AST · строки 1477–1507

```
1478 Инициализирует — : FTSTickerObjectBase(0) , SocketSub(InSocketSub) , Callback(InCallback) , bThreadCompleted(false)
1483 Если (SocketSub)
1485   Записывает в bThreadCompleted значение false
1486   Объявляет — TFunction<FIcmpEchoResult()> Task = [this, TargetAddress, Timeout]() { auto Result = UDPEchoImpl(SocketSub, TargetAddress, Timeout); bThreadCompleted = true; return Result; };
1494   Если (StackSize == 0)
1496     Записывает в FutureResult значение Async(EAsyncExecution::ThreadPool, Task)
1498   Иначе
1500     Записывает в FutureResult значение AsyncThread(Task, StackSize)
1503 Иначе
1505   Записывает в bThreadCompleted значение true
```

<a id="sym-1504907"></a>

## FUDPPingAsyncResult::FUDPPingAsyncResult::__anonf10254b60602

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1487 · function

```
FUDPPingAsyncResult::FUDPPingAsyncResult::__anonf10254b60602()
```

Лямбда AST · строки 1487–1491

```
1486 Захват лямбды — [this, TargetAddress, Timeout]
1488 Объявляет — auto Result = UDPEchoImpl(SocketSub, TargetAddress, Timeout);
1489 Записывает в bThreadCompleted значение true
1490 Возвращает Result
```

<a id="sym-1504908"></a>

## FUDPPingAsyncResult::~FUDPPingAsyncResult

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1509 · function

```
FUDPPingAsyncResult::~FUDPPingAsyncResult()
```

AST · строки 1509–1517

```
1511 Вызывает check(IsInGameThread())
1513 Если (FutureResult.IsValid())
1515   Вызывает FutureResult.Wait()
```

<a id="sym-1504909"></a>

## FUDPPingAsyncResult::Tick

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1520 · function

```
bool FUDPPingAsyncResult::Tick(float DeltaTime)
```

AST · строки 1520–1538

```
1522 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UDPPing_Tick)
1524 Если (bThreadCompleted)
1526   Объявляет — FIcmpEchoResult Result;
1527   Если (FutureResult.IsValid())
1529     Записывает в Result значение FutureResult.Get()
1532   Вызывает Callback(Result)
1534   Операция — delete this
1535   Возвращает false
1537 Возвращает true
```

<a id="sym-1504910"></a>

## FUDPPing::UDPEcho

Source/Runtime/Online/ICMP/Private/UDPPing.cpp, строка 1550 · function

```
void FUDPPing::UDPEcho(const FString & TargetAddress,float Timeout,FIcmpEchoResultCallback HandleResult)
```

AST · строки 1550–1566

```
1552 Объявляет — int32 StackSize = 0;
1554 Ветка препроцессора — #if PING_ALLOWS_CUSTOM_THREAD_SIZE
1555   Вызывает GConfig->GetInt(TEXT("Ping"), TEXT("StackSize"), StackSize, GEngineIni)
1558   Если (StackSize != 0)
1560     Записывает в StackSize значение FMath::Max<int32>(FMath::Min<int32>(StackSize, 2 * 1024 * 1024), 32 * 1024)
1564 Объявляет — ISocketSubsystem* SocketSub = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
1565 Операция — new FUDPPingAsyncResult(SocketSub, TargetAddress, Timeout, StackSize, HandleResult)
```

<a id="sym-1504911"></a>

## NtoHS

Source/Runtime/Online/ICMP/Private/Windows/IcmpWindows.cpp, строка 23 · function

```
uint16 NtoHS(uint16 val)
```

Возвращает результат ntohs с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает ntohs(val)
```

<a id="sym-1504912"></a>

## HtoNS

Source/Runtime/Online/ICMP/Private/Windows/IcmpWindows.cpp, строка 28 · function

```
uint16 HtoNS(uint16 val)
```

Возвращает результат htons с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает htons(val)
```

<a id="sym-1504913"></a>

## NtoHL

Source/Runtime/Online/ICMP/Private/Windows/IcmpWindows.cpp, строка 33 · function

```
uint32 NtoHL(uint32 val)
```

Возвращает результат ntohl с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ntohl(val)
```

<a id="sym-1504914"></a>

## HtoNL

Source/Runtime/Online/ICMP/Private/Windows/IcmpWindows.cpp, строка 38 · function

```
uint32 HtoNL(uint32 val)
```

Возвращает результат htonl с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает htonl(val)
```

<a id="sym-1504915"></a>

## IcmpWindows::IpToString

Source/Runtime/Online/ICMP/Private/Windows/IcmpWindows.cpp, строка 50 · function

```
FString IcmpWindows::IpToString(void * Address)
```

AST · строки 50–59

```
52 Объявляет — TCHAR Buffer[16];
53 Объявляет — PCWSTR Ret = InetNtop(AF_INET, Address, Buffer, 16);
54 Если (Ret == nullptr)
56   Вызывает UE_LOGF(LogIcmp, Warning, "Error converting Ip Address: 0x%08x", static_cast<int32>(GetLastError()))
58 Возвращает Buffer
```

<a id="sym-1504916"></a>

## IcmpEchoImpl

Source/Runtime/Online/ICMP/Private/Windows/IcmpWindows.cpp, строка 62 · function

```
FIcmpEchoResult IcmpEchoImpl(ISocketSubsystem * SocketSub,const FString & TargetAddress,float Timeout)
```

AST · строки 62–138

```
64 Объявляет — FIcmpEchoResult Result;
66 Объявляет — FString ResolvedAddress;
67 Если (!ResolveIp(SocketSub, TargetAddress, ResolvedAddress))
69   Записывает в Result.Status значение EIcmpResponseStatus::Unresolvable
70   Возвращает Result
72 Записывает в Result.ResolvedAddress значение ResolvedAddress
75 Объявляет — static const SIZE_T ReplyBufferSize = (sizeof(FIcmpEchoReply) + IcmpWindows::IcmpPayloadSize) * ICMP_MAX_REPLIES;
76 Объявляет — uint8 ReplyBuffer[ReplyBufferSize];
78 Объявляет — uint32 Ip = inet_addr(TCHAR_TO_UTF8(*ResolvedAddress));
79 Если (Ip == INADDR_NONE)
82   Возвращает Result
85 Объявляет — HANDLE IcmpSocket = IcmpCreateFile();
86 Если (IcmpSocket == INVALID_HANDLE_VALUE)
89   Возвращает Result
92 Объявляет — uint32 RetVal = IcmpSendEcho(IcmpSocket, Ip, const_cast<uint8*>(&IcmpWindows::IcmpPayload[0]), IcmpWindows::IcmpPayloadSize, nullptr, ReplyBuffer, ReplyBufferSize, int(Timeout * 1000));
93 Если (RetVal > 0)
95   Объявляет — FIcmpEchoReply* EchoReplies = reinterpret_cast<FIcmpEchoReply*>(ReplyBuffer);
96   Объявляет — bool bDone = false;
99   Записывает в Result.Status значение EIcmpResponseStatus::Timeout
100   Цикл — for(uint32 I=0; I<RetVal && !bDone; ++I)
102     Записывает в Result.Time значение float(EchoReplies[I].RoundTripTime) / 1000.0
103     Записывает в Result.ReplyFrom значение IcmpWindows::IpToString(reinterpret_cast<void*>(&EchoReplies[I].Address))
104     Выбор ветви — switch (EchoReplies[I].Status)
106       Ветка IP_SUCCESS
108         Если (Result.ReplyFrom == Result.ResolvedAddress)
110           Записывает в Result.Status значение EIcmpResponseStatus::Success
111           Записывает в bDone значение true
113         Выходит из ближайшего цикла или switch — break;
114       Ветка IP_DEST_HOST_UNREACHABLE
115       Ветка IP_DEST_NET_UNREACHABLE
116       Ветка IP_DEST_PROT_UNREACHABLE
117       Ветка IP_DEST_PORT_UNREACHABLE
118         Записывает в Result.Status значение EIcmpResponseStatus::Unreachable
120         Выходит из ближайшего цикла или switch — break;
121       Ветка IP_REQ_TIMED_OUT
124         Выходит из ближайшего цикла или switch — break;
125       Ветка default
127         Записывает в Result.Status значение EIcmpResponseStatus::InternalError
128         Выходит из ближайшего цикла или switch — break;
132 Иначе
132   Если (GetLastError() == IP_REQ_TIMED_OUT)
134     Записывает в Result.Status значение EIcmpResponseStatus::Timeout
136 Вызывает IcmpCloseHandle(IcmpSocket)
137 Возвращает Result
```

<a id="sym-1504917"></a>

## LexToString

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 27 · function

```
const TCHAR * LexToString(EIcmpResponseStatus ResponseStatus)
```

AST · строки 27–39

```
29 Выбор ветви — switch (ResponseStatus)
31   Ветка EIcmpResponseStatus::Success
31     Возвращает TEXT("Success")
32   Ветка EIcmpResponseStatus::Timeout
32     Возвращает TEXT("Timeout")
33   Ветка EIcmpResponseStatus::Unreachable
33     Возвращает TEXT("Unreachable")
34   Ветка EIcmpResponseStatus::Unresolvable
34     Возвращает TEXT("Unresolvable")
35   Ветка EIcmpResponseStatus::InternalError
35     Возвращает TEXT("InternalError")
36   Ветка EIcmpResponseStatus::NotImplemented
36     Возвращает TEXT("NotImplemented")
37   Ветка default
37     Возвращает TEXT("Unknown")
```

<a id="sym-1504918"></a>

## FIcmpEchoResult::FIcmpEchoResult

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 52 · function

```
FIcmpEchoResult::FIcmpEchoResult()
```

AST · строки 52–57

```
53 Инициализирует — : Status(EIcmpResponseStatus::InternalError) , ResolvedAddress() , ReplyFrom() , Time(-1)
57 Пустое тело функции.
```

<a id="sym-1504919"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 61 · prototype

```
DECLARE_DELEGATE_OneParam(FIcmpEchoResultDelegate,FIcmpEchoResult)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FIcmpEchoResultDelegate,FIcmpEchoResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504920"></a>

## FIcmpTarget::FIcmpTarget

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 68 · function

```
FIcmpTarget::FIcmpTarget()
```

AST · строки 68–70

```
69 Инициализирует — : Port(0)
70 Пустое тело функции.
```

<a id="sym-1504921"></a>

## FIcmpTarget::FIcmpTarget

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 72 · function

```
FIcmpTarget::FIcmpTarget(const FString & InAddress,int32 InPort)
```

AST · строки 72–75

```
73 Инициализирует — : Address(InAddress) , Port(InPort)
75 Пустое тело функции.
```

<a id="sym-1504922"></a>

## FIcmpEchoManyResult::FIcmpEchoManyResult

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 83 · prototype

```
FIcmpEchoManyResult::FIcmpEchoManyResult()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1504923"></a>

## FIcmpEchoManyResult::FIcmpEchoManyResult

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 84 · function

```
FIcmpEchoManyResult::FIcmpEchoManyResult(const FIcmpEchoResult & InEchoResult,const FIcmpTarget & InTarget)
```

AST · строки 84–87

```
85 Инициализирует — : EchoResult(InEchoResult) , Target(InTarget)
87 Пустое тело функции.
```

<a id="sym-1504924"></a>

## FIcmpEchoManyCompleteResult::FIcmpEchoManyCompleteResult

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 104 · function

```
FIcmpEchoManyCompleteResult::FIcmpEchoManyCompleteResult()
```

AST · строки 104–106

```
105 Инициализирует — : Status(EIcmpEchoManyStatus::Invalid)
106 Пустое тело функции.
```

<a id="sym-1504925"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 111 · prototype

```
DECLARE_DELEGATE_OneParam(FIcmpEchoManyCompleteDelegate,FIcmpEchoManyCompleteResult)
```

Явное объявление · строки 111–111

```
Объявляет одноадресный делегат. Аргументы объявления — (FIcmpEchoManyCompleteDelegate,FIcmpEchoManyCompleteResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504926"></a>

## FIcmp::IcmpEcho

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 133 · prototype

```
void FIcmp::IcmpEcho(const FString & TargetAddress,float Timeout,FIcmpEchoResultCallback HandleResult)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504788)

Комментарий исходника

```
Send an ICMP echo packet and wait for a reply.

The name resolution and ping send/receive will happen on a separate thread.
The third argument is a callback function that will be invoked on the game thread after the
a reply has been received from the target address, the timeout has expired, or if there
was an error resolving the address or delivering the ICMP message to it.

Multiple pings can be issued concurrently and this function will ensure they're executed in
turn in order not to mix ping replies from different nodes.

@param TargetAddress the target address to ping
@param Timeout max time to wait for a reply
@param HandleResult a callback function that will be called when the result is ready
```

<a id="sym-1504927"></a>

## FIcmp::IcmpEcho

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 143 · function

```
void FIcmp::IcmpEcho(const FString & TargetAddress,float Timeout,FIcmpEchoResultDelegate ResultDelegate)
```

AST · строки 143–149

```
145 Вызывает IcmpEcho(TargetAddress, Timeout, [ResultDelegate](FIcmpEchoResult Result) { ResultDelegate.ExecuteIfBound(Result); })
```

<a id="sym-1504928"></a>

## FIcmp::IcmpEcho::__anon505cb5510102

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 146 · function

```
FIcmp::IcmpEcho::__anon505cb5510102(FIcmpEchoResult Result)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [ResultDelegate]
147 Вызывает ResultDelegate.ExecuteIfBound(Result)
```

<a id="sym-1504929"></a>

## FUDPPing::UDPEcho

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 171 · prototype

```
void FUDPPing::UDPEcho(const FString & TargetAddress,float Timeout,FIcmpEchoResultCallback HandleResult)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504910)

Комментарий исходника

```
Send an ICMP echo packet and wait for a reply.

The name resolution and ping send/receive will happen on a separate thread.
The third argument is a callback function that will be invoked on the game thread after the
a reply has been received from the target address, the timeout has expired, or if there
was an error resolving the address or delivering the ICMP message to it.

Multiple pings can be issued concurrently and this function will ensure they're executed in
turn in order not to mix ping replies from different nodes.

@param TargetAddress the target address to ping
@param Timeout max time to wait for a reply
@param HandleResult a callback function that will be called when the result is ready
```

<a id="sym-1504930"></a>

## FUDPPing::UDPEcho

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 181 · function

```
void FUDPPing::UDPEcho(const FString & TargetAddress,float Timeout,FIcmpEchoResultDelegate ResultDelegate)
```

AST · строки 181–187

```
183 Вызывает UDPEcho(TargetAddress, Timeout, [ResultDelegate](FIcmpEchoResult Result) { ResultDelegate.ExecuteIfBound(Result); })
```

<a id="sym-1504931"></a>

## FUDPPing::UDPEcho::__anon505cb5510202

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 184 · function

```
FUDPPing::UDPEcho::__anon505cb5510202(FIcmpEchoResult Result)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [ResultDelegate]
185 Вызывает ResultDelegate.ExecuteIfBound(Result)
```

<a id="sym-1504932"></a>

## FUDPPing::UDPEchoMany

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 205 · prototype

```
void FUDPPing::UDPEchoMany(const TArray<FIcmpTarget> & Targets,float Timeout,FIcmpEchoManyCompleteCallback CompletionCallback)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504903)

Комментарий исходника

```
Send multiple ICMP echo packets and wait for replies.

Creates a new thread in which name resolution and ping send/receive are handled for all
supplied target addresses.  These are non-blocking requests, sent and received on a single
network socket.

The third argument is a callback function that will be invoked on the game thread after
all replies are received, timed out, or otherwise terminated (e.g. remote address could
not be resolved, host unreachable, send failed, etc.).  It passes a FIcmpEchoManyCompleteResult
instance, containing the overall completion status, and the ping results obtained so far
for all of the supplied targets.

@param Targets the target addresses to ping
@param Timeout max time to wait for a replies
@param CompletionCallback callback function that is invoked when the final results are ready
```

<a id="sym-1504933"></a>

## FUDPPing::UDPEchoMany

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 223 · prototype

```
void FUDPPing::UDPEchoMany(const TArray<FIcmpTarget> & Targets,float Timeout,FIcmpEchoManyCompleteDelegate CompletionDelegate)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504904)

Комментарий исходника

```
Send multiple ICMP echo packets and wait for replies.

Creates a new thread in which name resolution and ping send/receive are handled for all
supplied target addresses.  These are non-blocking requests, sent and received on a single
network socket.

The third argument is a callback function that will be invoked on the game thread after
all replies are received, timed out, or otherwise terminated (e.g. remote address could
not be resolved, host unreachable, send failed, etc.).  It passes a FIcmpEchoManyCompleteResult
instance, containing the overall completion status, and the ping results obtained so far
for all of the supplied targets.

@param Targets the target addresses to ping
@param Timeout max time to wait for a replies
@param CompletionDelegate delegate that is invoked when the final results are ready
```

<a id="sym-1504934"></a>

## ToString

Source/Runtime/Online/ICMP/Public/Icmp.h, строка 228 · function

```
const TCHAR * ToString(EIcmpResponseStatus Status)
```

AST · строки 228–241

```
230 Выбор ветви — switch (Status)
232   Вызывает EnumCase(Success)
233   Вызывает EnumCase(Timeout)
234   Вызывает EnumCase(Unreachable)
235   Вызывает EnumCase(Unresolvable)
236   Вызывает EnumCase(InternalError)
237   Вызывает EnumCase(NotImplemented)
238   Ветка default
239     Возвращает TEXT("Unknown")
```

<a id="sym-1504935"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/ICMP/Public/IcmpModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIcmp,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to parties
```

<a id="sym-1504936"></a>

## FIcmpModule::Get

Source/Runtime/Online/ICMP/Public/IcmpModule.h, строка 31 · function

```
FIcmpModule & FIcmpModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked<FIcmpModule>("Icmp")
```

<a id="sym-1504937"></a>

## FIcmpModule::IsAvailable

Source/Runtime/Online/ICMP/Public/IcmpModule.h, строка 41 · function

```
bool FIcmpModule::IsAvailable()
```

AST · строки 41–44

```
43 Возвращает FModuleManager::Get().IsModuleLoaded("Icmp")
```

<a id="sym-1504938"></a>

## FIcmpModule::Exec_Dev

Source/Runtime/Online/ICMP/Public/IcmpModule.h, строка 59 · prototype

```
bool FIcmpModule::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504793)

Комментарий исходника

```
Handle exec commands starting with "Icmp"

@param InWorld	the world context
@param Cmd		the exec command being executed
@param Ar		the archive to log results to

@return true if the handler consumed the input, false to continue searching handlers
```

<a id="sym-1504939"></a>

## FIcmpModule::StartupModule

Source/Runtime/Online/ICMP/Public/IcmpModule.h, строка 67 · prototype

```
void FIcmpModule::StartupModule()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504791)

Комментарий исходника

```
Called when icmp module is loaded
Initialize platform specific parts of template handling
```

<a id="sym-1504940"></a>

## FIcmpModule::ShutdownModule

Source/Runtime/Online/ICMP/Public/IcmpModule.h, строка 73 · prototype

```
void FIcmpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504792)

Комментарий исходника

```
Called when icmp module is unloaded
Shutdown platform specific parts of template handling
```

<a id="sym-1504941"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/ImageDownload/Private/ImageDownloadModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogImageDownload)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1504942"></a>

## FImageDownloadModule::StartupModule

Source/Runtime/Online/ImageDownload/Private/ImageDownloadModule.cpp, строка 20 · function

```
void FImageDownloadModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1504943"></a>

## FImageDownloadModule::ShutdownModule

Source/Runtime/Online/ImageDownload/Private/ImageDownloadModule.cpp, строка 21 · function

```
void FImageDownloadModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1504944"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/ImageDownload/Private/ImageDownloadModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FImageDownloadModule,ImageDownload)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1504945"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/ImageDownload/Private/ImageDownloadPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImageDownload,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1504946"></a>

## FWebImage::FWebImage

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 13 · function

```
FWebImage::FWebImage()
```

AST · строки 13–18

```
14 Инициализирует — : StandInBrush(FCoreStyle::Get().GetDefaultBrush()) , DownloadedBrushDrawType(ESlateBrushDrawType::Image) , bDownloadSuccess(false)
17 Пустое тело функции.
```

<a id="sym-1504947"></a>

## FWebImage::~FWebImage

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 20 · function

```
FWebImage::~FWebImage()
```

Передаёт управление CancelDownload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает CancelDownload()
```

<a id="sym-1504948"></a>

## FWebImage::SetDownloadedBrushDrawType

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 25 · function

```
void FWebImage::SetDownloadedBrushDrawType(ESlateBrushDrawType::Type DrawType)
```

AST · строки 25–32

```
27 Записывает в DownloadedBrushDrawType значение DrawType
28 Если (DownloadedBrush)
30   Записывает в DownloadedBrush->DrawAs значение DownloadedBrushDrawType
```

<a id="sym-1504949"></a>

## FWebImage::SetDownloadedBrushOutlineSettings

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 34 · function

```
void FWebImage::SetDownloadedBrushOutlineSettings(FSlateBrushOutlineSettings OutlineSettings)
```

AST · строки 34–41

```
36 Записывает в DownloadedBrushOutlineSettings значение MoveTemp(OutlineSettings)
37 Если (DownloadedBrush)
39   Записывает в DownloadedBrush->OutlineSettings значение DownloadedBrushOutlineSettings
```

<a id="sym-1504950"></a>

## FWebImage::Attr

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 43 · function

```
TAttribute<const FSlateBrush * > FWebImage::Attr() const
```

AST · строки 43–46

```
45 Возвращает TAttribute< const FSlateBrush* >(AsShared(), &FWebImage::GetBrush)
```

<a id="sym-1504951"></a>

## FWebImage::BeginDownload

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 48 · function

```
bool FWebImage::BeginDownload(const FString & UrlIn,const TOptional<FString> & StandInETag,const FOnImageDownloaded & DownloadCb)
```

AST · строки 48–78

```
50 Вызывает CancelDownload()
53 Записывает в Url значение UrlIn
56 Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
57 Вызывает HttpRequest->SetVerb(TEXT("GET"))
58 Вызывает HttpRequest->SetURL(Url)
59 Вызывает HttpRequest->SetHeader(TEXT("Accept"), TEXT("image/png, image/x-png, image/jpeg; q=0.8, image/vnd.microsoft.icon, image/x-icon, image/bmp, image/*; q=0.5, image/webp; q=0.0"))
60 Вызывает HttpRequest->OnProcessRequestComplete().BindSP(this, &FWebImage::HttpRequestComplete)
62 Если (StandInETag.IsSet())
64   Вызывает HttpRequest->SetHeader(TEXT("If-None-Match"), *StandInETag.GetValue())
68 Если (!HttpRequest->ProcessRequest())
70   Возвращает false
72 Иначе
74   Записывает в PendingRequest значение HttpRequest
75   Записывает в PendingCallback значение DownloadCb
76   Возвращает true
```

<a id="sym-1504952"></a>

## FWebImage::HttpRequestComplete

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 80 · function

```
void FWebImage::HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 80–103

```
83 Вызывает PendingRequest.Reset()
86 Вызывает check(HttpRequest.IsValid())
87 Если (HttpRequest->OnProcessRequestComplete().IsBound())
89   Вызывает HttpRequest->OnProcessRequestComplete().Unbind()
91 Объявляет — bool bSuccess = ProcessHttpResponse(HttpRequest->GetURL(), bSucceeded ? HttpResponse : FHttpResponsePtr());
94 Записывает в bDownloadSuccess значение bSuccess
95 Записывает в DownloadTimeUtc значение FDateTime::UtcNow()
98 Если (PendingCallback.IsBound())
100   Вызывает PendingCallback.Execute(bSuccess)
101   Вызывает PendingCallback.Unbind()
```

<a id="sym-1504953"></a>

## FWebImage::ProcessHttpResponse

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 105 · function

```
bool FWebImage::ProcessHttpResponse(const FString & RequestUrl,FHttpResponsePtr HttpResponse)
```

AST · строки 105–155

```
108 Если (!HttpResponse.IsValid())
110   Вызывает UE_LOGF(LogImageDownload, Error, "Image Download: Connection Failed. url=%ls", *RequestUrl)
111   Возвращает false
114 Записывает в ETag значение HttpResponse->GetHeader("ETag")
117 Объявляет — int32 StatusCode = HttpResponse->GetResponseCode();
118 Если (StatusCode / 100 != 2)
120   Если ( StatusCode == 304)
123     Возвращает true
125   Вызывает UE_LOGF(LogImageDownload, Error, "Image Download: HTTP response %d. url=%ls", StatusCode, *RequestUrl)
126   Возвращает false
130 Объявляет — static const FName MODULE_IMAGE_WRAPPER("ImageWrapper");
131 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(MODULE_IMAGE_WRAPPER);
133 Объявляет — const TArray<uint8>& Content = HttpResponse->GetContent();
134 Объявляет — FImage DownloadedImage;
135 Если (!ImageWrapperModule.DecompressImage(Content.GetData(), Content.Num(), DownloadedImage))
137   Объявляет — FString ContentType = HttpResponse->GetContentType();
138   Вызывает UE_LOGF(LogImageDownload, Error, "Image Download: Could not recognize file type of image downloaded from url %ls, server-reported content type: %ls", *RequestUrl, *ContentType)
139   Возвращает false
142 Вызывает DownloadedImage.ChangeFormat(ERawImageFormat::BGRA8, EGammaSpace::sRGB)
145 Объявляет — FName ResourceName(*RequestUrl);
147 Объявляет — TArray<uint8> RawImageCopy(DownloadedImage.RawData);
148 Записывает в DownloadedBrush значение FSlateDynamicImageBrush::CreateWithImageData(ResourceName, FVector2D((float)DownloadedImage.SizeX, (float)DownloadedImage.SizeY), RawImageCopy)
149 Если (DownloadedBrush)
151   Записывает в DownloadedBrush->DrawAs значение DownloadedBrushDrawType
152   Записывает в DownloadedBrush->OutlineSettings значение DownloadedBrushOutlineSettings
154 Возвращает DownloadedBrush.IsValid()
```

<a id="sym-1504954"></a>

## FWebImage::CancelDownload

Source/Runtime/Online/ImageDownload/Private/WebImage.cpp, строка 157 · function

```
void FWebImage::CancelDownload()
```

AST · строки 157–173

```
159 Если (PendingRequest.IsValid())
161   Если (PendingRequest->OnProcessRequestComplete().IsBound())
163     Вызывает PendingRequest->OnProcessRequestComplete().Unbind()
165   Вызывает PendingRequest->CancelRequest()
166   Вызывает PendingRequest.Reset()
168 Если (PendingCallback.IsBound())
170   Вызывает PendingCallback.Unbind()
172 Записывает в bDownloadSuccess значение false
```

<a id="sym-1504955"></a>

## FWebImageCache::FWebImageCache

Source/Runtime/Online/ImageDownload/Private/WebImageCache.cpp, строка 6 · function

```
FWebImageCache::FWebImageCache()
```

AST · строки 6–9

```
7 Инициализирует — : DefaultStandInBrush(FCoreStyle::Get().GetDefaultBrush())
8 Пустое тело функции.
```

<a id="sym-1504956"></a>

## FWebImageCache::PreUnload

Source/Runtime/Online/ImageDownload/Private/WebImageCache.cpp, строка 11 · function

```
void FWebImageCache::PreUnload()
```

AST · строки 11–17

```
13 Перебор — for (const TSharedRef<FWebImage>& WebImage : StrongRefCache)
15   Вызывает WebImage->CancelDownload()
```

<a id="sym-1504957"></a>

## FWebImageCache::Empty

Source/Runtime/Online/ImageDownload/Private/WebImageCache.cpp, строка 19 · function

```
void FWebImageCache::Empty()
```

AST · строки 19–28

```
21 Перебор — for (const TSharedRef<FWebImage>& WebImage : StrongRefCache)
23   Вызывает WebImage->CancelDownload()
26 Вызывает UrlToImageMap.Empty()
27 Вызывает StrongRefCache.Empty()
```

<a id="sym-1504958"></a>

## FWebImageCache::Download

Source/Runtime/Online/ImageDownload/Private/WebImageCache.cpp, строка 30 · function

```
TSharedRef<const FWebImage> FWebImageCache::Download(const FString & Url,const TOptional<FString> & DefaultImageUrl)
```

AST · строки 30–89

```
32 Объявляет — TAttribute<const FSlateBrush*> StandInBrush;
33 Объявляет — TOptional<FString> StandInEtag;
35 Если (DefaultImageUrl.IsSet())
37   Объявляет — TSharedRef<const FWebImage> DefaultImage = Download(DefaultImageUrl.GetValue());
38   Записывает в StandInBrush значение DefaultImage->Attr()
41   Записывает в StandInEtag значение DefaultImage->GetETag()
43 Иначе
45   Записывает в StandInBrush значение DefaultStandInBrush
49 Объявляет — const FString& CanonicalUrl = Url;
52 Объявляет — TWeakPtr<FWebImage>* ImageFind = UrlToImageMap.Find(CanonicalUrl);
53 Объявляет — TSharedPtr<FWebImage> ImagePtr;
54 Если (ImageFind != nullptr)
56   Записывает в ImagePtr значение ImageFind->Pin()
57   Если (!ImagePtr.IsValid())
59     Вызывает UrlToImageMap.Remove(CanonicalUrl)
64 Если (ImagePtr.IsValid())
67   Если (ImagePtr->DidDownloadFail())
69     Вызывает ImagePtr->SetStandInBrush(StandInBrush)
70     Вызывает ImagePtr->BeginDownload(ImagePtr->GetUrl(), StandInEtag)
74   Объявляет — TSharedRef<FWebImage> ImageRef = ImagePtr.ToSharedRef();
75   Вызывает StrongRefCache.AddUnique(ImageRef)
76   Возвращает ImageRef
80 Объявляет — TSharedRef<FWebImage> WebImage = MakeShareable(new FWebImage());
81 Вызывает WebImage->SetStandInBrush(StandInBrush)
82 Вызывает WebImage->BeginDownload(CanonicalUrl, StandInEtag)
85 Вызывает StrongRefCache.Add(WebImage)
86 Вызывает UrlToImageMap.Add(CanonicalUrl, WebImage)
88 Возвращает WebImage
```

<a id="sym-1504959"></a>

## FWebImageCache::RelinquishUnusedImages

Source/Runtime/Online/ImageDownload/Private/WebImageCache.cpp, строка 91 · function

```
void FWebImageCache::RelinquishUnusedImages()
```

AST · строки 91–107

```
93 Вызывает StrongRefCache.Empty()
94 Цикл — for (auto It = UrlToImageMap.CreateConstIterator(); It;)
96   Если (!It.Value().IsValid())
98     Объявляет — auto RemoveMe = It;
99     Операция — ++It
100     Вызывает UrlToImageMap.Remove(RemoveMe.Key())
102   Иначе
104     Операция — ++It
```

<a id="sym-1504960"></a>

## FWebImage::FWebImage

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 46 · prototype

```
FWebImage::FWebImage()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504946)

<a id="sym-1504961"></a>

## FWebImage::~FWebImage

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 47 · prototype

```
FWebImage::~FWebImage()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504947)

<a id="sym-1504962"></a>

## FWebImage::DECLARE_DELEGATE_OneParam

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 53 · prototype

```
FWebImage::DECLARE_DELEGATE_OneParam(FOnImageDownloaded,bool)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImageDownloaded,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1504963"></a>

## FWebImage::SetStandInBrush

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 56 · function

```
FWebImage & FWebImage::SetStandInBrush(TAttribute<const FSlateBrush * > StandInBrushIn)
```

Границы Ctags · строки 56–61

```
58 Записывает в StandInBrush значение StandInBrushIn
59 Вызывает DownloadedBrush.Reset()
60 Возвращает *this
```

<a id="sym-1504964"></a>

## FWebImage::SetDownloadedBrushDrawType

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 64 · prototype

```
void FWebImage::SetDownloadedBrushDrawType(ESlateBrushDrawType::Type DrawType)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504948)

Комментарий исходника

```
Set draw type for the downloaded image brush
```

<a id="sym-1504965"></a>

## FWebImage::SetDownloadedBrushOutlineSettings

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 67 · prototype

```
void FWebImage::SetDownloadedBrushOutlineSettings(FSlateBrushOutlineSettings OutlineSettings)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504949)

Комментарий исходника

```
Set outline settings for the downloaded image brush
```

<a id="sym-1504966"></a>

## FWebImage::BeginDownload

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 70 · prototype

```
bool FWebImage::BeginDownload(const FString & InUrl,const TOptional<FString> & StandInETag=TOptional<FString> (),const FOnImageDownloaded & DownloadCallback=FOnImageDownloaded ())
```

[Разбор связанной реализации](symbols-1505.md#sym-1504951)

Комментарий исходника

```
Begin downloading an image. This will automatically set the current brush to the downloaded image when it completes (if successful)
```

<a id="sym-1504967"></a>

## FWebImage::BeginDownload

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 73 · function

```
bool FWebImage::BeginDownload(const FString & InUrl,const FOnImageDownloaded & DownloadCallback)
```

AST · строки 73–76

```
75 Возвращает BeginDownload(InUrl, TOptional<FString>(), DownloadCallback)
```

<a id="sym-1504968"></a>

## FWebImage::CancelDownload

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 79 · prototype

```
void FWebImage::CancelDownload()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504954)

Комментарий исходника

```
Cancel any download in progress
```

<a id="sym-1504969"></a>

## FWebImage::Attr

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 84 · prototype

```
TAttribute<const FSlateBrush * > FWebImage::Attr() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504950)

Комментарий исходника

```
Use .Attr() to pass this brush into a slate attribute
```

<a id="sym-1504970"></a>

## FWebImage::GetBrush

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 87 · function

```
const FSlateBrush * FWebImage::GetBrush() const
```

AST · строки 87–87

```
87 Возвращает DownloadedBrush.IsValid() ? DownloadedBrush.Get() : StandInBrush.Get()
```

<a id="sym-1504971"></a>

## FWebImage::GetDownloadedBrush

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 90 · function

```
const FSlateBrush * FWebImage::GetDownloadedBrush() const
```

AST · строки 90–90

```
90 Возвращает DownloadedBrush.IsValid() ? DownloadedBrush.Get() : nullptr
```

<a id="sym-1504972"></a>

## FWebImage::IsDownloadPending

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 93 · function

```
bool FWebImage::IsDownloadPending() const
```

Возвращает результат PendingRequest.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает PendingRequest.IsValid()
```

<a id="sym-1504973"></a>

## FWebImage::DidDownloadSucceed

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 96 · function

```
bool FWebImage::DidDownloadSucceed() const
```

AST · строки 96–96

```
96 Возвращает bDownloadSuccess
```

<a id="sym-1504974"></a>

## FWebImage::DidDownloadFail

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 99 · function

```
bool FWebImage::DidDownloadFail() const
```

AST · строки 99–99

```
99 Возвращает !IsDownloadPending() && !DidDownloadSucceed()
```

<a id="sym-1504975"></a>

## FWebImage::GetUrl

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 102 · function

```
const FString & FWebImage::GetUrl() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Url
```

<a id="sym-1504976"></a>

## FWebImage::GetETag

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 105 · function

```
const TOptional<FString> & FWebImage::GetETag() const
```

Границы Ctags · строки 105–105

```
105 Возвращает ETag
```

<a id="sym-1504977"></a>

## FWebImage::HttpRequestComplete

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 109 · prototype

```
void FWebImage::HttpRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504952)

Комментарий исходника

```
request complete callback
```

<a id="sym-1504978"></a>

## FWebImage::ProcessHttpResponse

Source/Runtime/Online/ImageDownload/Public/WebImage.h, строка 110 · prototype

```
bool FWebImage::ProcessHttpResponse(const FString & RequestUrl,FHttpResponsePtr HttpResponse)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504953)

<a id="sym-1504979"></a>

## FWebImageCache::FWebImageCache

Source/Runtime/Online/ImageDownload/Public/WebImageCache.h, строка 20 · prototype

```
FWebImageCache::FWebImageCache()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504955)

<a id="sym-1504980"></a>

## FWebImageCache::PreUnload

Source/Runtime/Online/ImageDownload/Public/WebImageCache.h, строка 23 · prototype

```
void FWebImageCache::PreUnload()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504956)

Комментарий исходника

```
Signifies the module is being unloaded and to perform any actions that depend on other modules which may be unloaded as well
```

<a id="sym-1504981"></a>

## FWebImageCache::Empty

Source/Runtime/Online/ImageDownload/Public/WebImageCache.h, строка 26 · prototype

```
void FWebImageCache::Empty()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504957)

Комментарий исходника

```
Removes all cached images
```

<a id="sym-1504982"></a>

## FWebImageCache::Download

Source/Runtime/Online/ImageDownload/Public/WebImageCache.h, строка 29 · prototype

```
TSharedRef<const FWebImage> FWebImageCache::Download(const FString & Url,const TOptional<FString> & DefaultImageUrl=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1505.md#sym-1504958)

Комментарий исходника

```
Find or create a WebImage object for this URL (you probably just want to call ->Attr() on this)
```

<a id="sym-1504983"></a>

## FWebImageCache::SetDefaultStandInBrush

Source/Runtime/Online/ImageDownload/Public/WebImageCache.h, строка 32 · function

```
void FWebImageCache::SetDefaultStandInBrush(TAttribute<const FSlateBrush * > StandInBrushIn)
```

Выполняет присваивание DefaultStandInBrush из StandInBrushIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в DefaultStandInBrush значение StandInBrushIn
```

<a id="sym-1504984"></a>

## FWebImageCache::RelinquishUnusedImages

Source/Runtime/Online/ImageDownload/Public/WebImageCache.h, строка 38 · prototype

```
void FWebImageCache::RelinquishUnusedImages()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504959)

Комментарий исходника

```
This function causes the web image cache to stop holding on to strong references to images. Normally
once downloaded, an image is cached forever. This allows us to release images that are not currently
being displayed (those would have Strong pointers existing external to this class) to be released.
```

<a id="sym-1504985"></a>

## FAndroidPlatformSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/Android/AndroidPlatformSslCertificateManager.cpp, строка 15 · function

```
void FAndroidPlatformSslCertificateManager::BuildRootCertificateArray()
```

AST · строки 15–35

```
17 Вызывает FSslCertificateManager::BuildRootCertificateArray()
19 Объявляет — bool bUsePlatformProvidedCertificates = true;
20 Если (GConfig->GetBool(TEXT("SSL"), TEXT("bUsePlatformProvidedCertificates"), bUsePlatformProvidedCertificates, GEngineIni) && !bUsePlatformProvidedCertificates)
22   Завершает вызов без значения
26 Объявляет — TArray<FString> DirectoriesToIgnoreAndNotRecurse;
27 Объявляет — FLocalTimestampDirectoryVisitor Visitor(FPlatformFileManager::Get().GetPlatformFile(), DirectoriesToIgnoreAndNotRecurse, DirectoriesToIgnoreAndNotRecurse, false);
28 Вызывает IFileManager::Get().IterateDirectory(TEXT("/system/etc/security/cacerts"), Visitor)
30 Перебор — for (const TPair<FString, FDateTime>& FileTimePair : Visitor.FileTimes)
32   Объявляет — const FString& CertFilename = FileTimePair.Key;
33   Вызывает AddPEMFileToRootCertificateArray(CertFilename)
```

<a id="sym-1504986"></a>

## FAndroidPlatformSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/Android/AndroidPlatformSslCertificateManager.h, строка 14 · prototype

```
void FAndroidPlatformSslCertificateManager::BuildRootCertificateArray()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504985)

<a id="sym-1504987"></a>

## __anon0cf68b580111::GetCertificateName

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 31 · function

```
FString __anon0cf68b580111::GetCertificateName(X509 * const Certificate)
```

AST · строки 31–38

```
33 Объявляет — char StaticBuffer[2048];
35 Вызывает X509_NAME_oneline(X509_get_subject_name(Certificate), StaticBuffer, sizeof(StaticBuffer))
37 Возвращает FString(ANSI_TO_TCHAR(StaticBuffer))
```

<a id="sym-1504988"></a>

## __anon0cf68b580111::GetCertificateIssuer

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 40 · function

```
FString __anon0cf68b580111::GetCertificateIssuer(X509 * const Certificate)
```

AST · строки 40–47

```
42 Объявляет — char StaticBuffer[2048];
44 Вызывает X509_NAME_oneline(X509_get_issuer_name(Certificate), StaticBuffer, sizeof(StaticBuffer))
46 Возвращает FString(ANSI_TO_TCHAR(StaticBuffer))
```

<a id="sym-1504989"></a>

## FSslCertificateManager::AddCertificatesToSslContext

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 50 · function

```
void FSslCertificateManager::AddCertificatesToSslContext(SSL_CTX * SslContextPtr) const
```

AST · строки 50–60

```
52 Объявляет — X509_STORE* CertStore = SSL_CTX_get_cert_store(SslContextPtr);
53 Цикл — for (int i = 0; i < RootCertificateArray.Num(); ++i)
55   Если (X509_STORE_add_cert(CertStore, RootCertificateArray[i]) == 0)
57     Вызывает UE_LOGF(LogSsl, Log, "Unable to add certificate: %ls", *GetSslErrorString())
```

<a id="sym-1504990"></a>

## FSslCertificateManager::HasCertificatesAvailable

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 62 · function

```
bool FSslCertificateManager::HasCertificatesAvailable() const
```

AST · строки 62–65

```
64 Возвращает RootCertificateArray.Num() > 0
```

<a id="sym-1504991"></a>

## FSslCertificateManager::ClearAllPinnedPublicKeys

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 67 · function

```
void FSslCertificateManager::ClearAllPinnedPublicKeys()
```

Передаёт управление PinnedPublicKeys.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает PinnedPublicKeys.Empty()
```

<a id="sym-1504992"></a>

## FSslCertificateManager::HasPinnedPublicKeys

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 72 · function

```
bool FSslCertificateManager::HasPinnedPublicKeys() const
```

AST · строки 72–75

```
74 Возвращает PinnedPublicKeys.Num() > 0
```

<a id="sym-1504993"></a>

## DomainLessThan

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 79 · function

```
bool DomainLessThan(const FString & DomainA,const FString & DomainB)
```

AST · строки 79–113

```
81 Объявляет — const bool bDomainAIncludesSubdomains = DomainA[0] == TEXT('.');
82 Объявляет — const bool bDomainBIncludesSubdomains = DomainB[0] == TEXT('.');
84 Если (bDomainAIncludesSubdomains == bDomainBIncludesSubdomains)
86   Если (bDomainAIncludesSubdomains)
89     Объявляет — const SIZE_T DomainAPeriods = Algo::Count(DomainA, TEXT('.'));
90     Объявляет — const SIZE_T DomainBPeriods = Algo::Count(DomainB, TEXT('.'));
91     Если (DomainAPeriods == DomainBPeriods)
94       Возвращает DomainA < DomainB
96     Иначе
99       Возвращает DomainAPeriods > DomainBPeriods
102   Иначе
105     Возвращает DomainA < DomainB
108 Иначе
111   Возвращает bDomainBIncludesSubdomains
```

<a id="sym-1504994"></a>

## FSslCertificateManager::IsDomainPinned

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 115 · function

```
bool FSslCertificateManager::IsDomainPinned(const FString & Domain)
```

AST · строки 115–140

```
117 Объявляет — bool bWasDomainFound = false;
119 Объявляет — FString DomainWithoutPort = Domain;
120 Объявляет — int PortStart = Domain.Find(TEXT(":"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
121 Если (PortStart >= 0)
123   Объявляет — int PortLength = DomainWithoutPort.Len() - PortStart;
124   Вызывает DomainWithoutPort.RemoveAt(PortStart, PortLength)
127 Объявляет — const TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>* PinnedKeys = nullptr;
128 Перебор — for (const TPair<FString, TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>>& PinnedKeyPair : PinnedPublicKeys)
130   Объявляет — const FString& PinnedDomain = PinnedKeyPair.Key;
131   Если ((PinnedDomain[0] == TEXT('.') && DomainWithoutPort.EndsWith(PinnedDomain)) || DomainWithoutPort == PinnedDomain)
134     Записывает в bWasDomainFound значение true
135     Выходит из ближайшего цикла или switch — break;
139 Возвращает bWasDomainFound
```

<a id="sym-1504995"></a>

## FSslCertificateManager::SetPinnedPublicKeys

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 142 · function

```
void FSslCertificateManager::SetPinnedPublicKeys(const FString & Domain,const FString & PinnedKeyDigests)
```

AST · строки 142–193

```
144 Если (Domain.Len() == 0)
146   Завершает вызов без значения
149 Если (PinnedKeyDigests.IsEmpty())
151   Вызывает PinnedPublicKeys.RemoveAll([&Domain](const TPair<FString, TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>>& Pair) { return Pair.Key == Domain; })
153 Иначе
155   Объявляет — int32 FoundIndex = INDEX_NONE;
156   Цикл — for (int Index = 0; Index < PinnedPublicKeys.Num(); ++Index)
158     Объявляет — const FString& ElementDomain = PinnedPublicKeys[Index].Key;
159     Если (ElementDomain == Domain)
161       Записывает в FoundIndex значение Index
162       Выходит из ближайшего цикла или switch — break;
164     Иначе
164       Если (DomainLessThan(Domain, ElementDomain))
166         Записывает в FoundIndex значение Index
167         Вызывает PinnedPublicKeys.EmplaceAt(Index, Domain, TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>())
168         Выходит из ближайшего цикла или switch — break;
171   Если (FoundIndex == INDEX_NONE)
173     Записывает в FoundIndex значение PinnedPublicKeys.Emplace(Domain, TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>())
176   Объявляет — TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>& PinnedDigests = PinnedPublicKeys[FoundIndex].Value;
177   Вызывает PinnedDigests.Reset()
178   Объявляет — TArray<FString> Digests;
179   Вызывает PinnedKeyDigests.ParseIntoArray(Digests, TEXT(";"))
180   Перебор — for (const FString& Digest : Digests)
182     Если (FBase64::GetDecodedDataSize(Digest) == PUBLIC_KEY_DIGEST_SIZE)
184       Объявляет — TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>> DecodedDigest;
185       Вызывает DecodedDigest.AddUninitialized(PUBLIC_KEY_DIGEST_SIZE)
186       Если (FBase64::Decode(*Digest, Digest.Len(), DecodedDigest.GetData()))
188         Вызывает PinnedDigests.Add(DecodedDigest)
```

<a id="sym-1504996"></a>

## FSslCertificateManager::SetPinnedPublicKeys::__anon0cf68b580202

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 151 · function

```
FSslCertificateManager::SetPinnedPublicKeys::__anon0cf68b580202(const TPair<FString, TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>>& Pair)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — [&Domain]
151 Возвращает Pair.Key == Domain
```

<a id="sym-1504997"></a>

## FSslCertificateManager::VerifySslCertificates

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 195 · function

```
bool FSslCertificateManager::VerifySslCertificates(X509_STORE_CTX * Context,const FString & Domain) const
```

AST · строки 195–272

```
197 Ветка препроцессора — #if !UE_BUILD_SHIPPING || WITH_SERVER_CODE
198   Объявляет — static const bool bPinningDisabled = FParse::Param(FCommandLine::Get(), TEXT("DisableSSLCertificatePinning"));
199   Если (bPinningDisabled)
201     Возвращает true
205 Операция — STACK_OF(X509)* Chain = X509_STORE_CTX_get_chain(Context)
206 Объявляет — const int NumCertsInChain = sk_X509_num(Chain);
207 Если (NumCertsInChain <= 0)
209   Возвращает false
212 Объявляет — TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>> CertDigests;
213 Объявляет — TArray<FSslCertificateDelegates::FCertInfo> CertInfoList;
214 Объявляет — const bool bCollectCertInfo = FSslCertificateDelegates::VerifySslCertificates.IsBound();
216 Цикл — for (int CertIndex = 0; CertIndex < NumCertsInChain; ++CertIndex)
218   Объявляет — X509* Certificate = sk_X509_value(Chain, CertIndex);
219   Объявляет — int Length = i2d_X509_PUBKEY(X509_get_X509_PUBKEY(Certificate), nullptr);
220   Если (Length <= 0)
223     Переходит к следующей итерации — continue;
226   Объявляет — TArray<uint8> PubKey;
227   Вызывает PubKey.AddUninitialized(Length)
228   Объявляет — uint8* PubKeyPtr = PubKey.GetData();
229   Вызывает i2d_X509_PUBKEY(X509_get_X509_PUBKEY(Certificate), &PubKeyPtr)
231   Объявляет — TArray<uint8, TFixedAllocator<SHA256_DIGEST_LENGTH>> Digest;
232   Вызывает Digest.AddUninitialized(SHA256_DIGEST_LENGTH)
233   Объявляет — SHA256_CTX ShaContext;
234   Вызывает SHA256_Init(&ShaContext)
235   Вызывает SHA256_Update(&ShaContext, PubKey.GetData(), PubKey.Num())
236   Вызывает SHA256_Final(Digest.GetData(), &ShaContext)
238   Вызывает CertDigests.Add(Digest)
240   Если (bCollectCertInfo)
242     Объявляет — FSslCertificateDelegates::FCertInfo CertInfo;
243     Записывает в CertInfo.KeyDigest значение Digest
244     Записывает в CertInfo.Issuer значение GetCertificateIssuer(Certificate)
245     Записывает в CertInfo.Subject значение GetCertificateName(Certificate)
247     Объявляет — const EVP_MD* CertDigest = EVP_get_digestbyname("sha1");
248     Если (CertDigest)
250       Объявляет — unsigned int DummySize = 0;
251       Вызывает CertInfo.Thumbprint.AddZeroed(FSslCertificateDelegates::FCertInfo::CERT_DIGEST_SIZE)
252       Вызывает X509_digest(Certificate, CertDigest, CertInfo.Thumbprint.GetData(), &DummySize)
255     Вызывает CertInfoList.Add(CertInfo)
259 Объявляет — bool bFoundMatch = false;
261 Объявляет — bool bFoundMatchDelegate = FSslCertificateDelegates::VerifySslCertificates.IsBound() ? FSslCertificateDelegates::VerifySslCertificates.Execute(Domain, CertInfoList) : true;
262 Если (bFoundMatchDelegate)
264   Записывает в bFoundMatch значение VerifySslCertificates(CertDigests, Domain)
267 Если (!bFoundMatch)
269   Вызывает X509_STORE_CTX_set_error(Context, X509_V_ERR_CERT_UNTRUSTED)
271 Возвращает bFoundMatch
```

<a id="sym-1504998"></a>

## FSslCertificateManager::VerifySslCertificates

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 274 · function

```
bool FSslCertificateManager::VerifySslCertificates(TArray<TArray<uint8,TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>> & Digests,const FString & Domain) const
```

AST · строки 274–313

```
276 Ветка препроцессора — #if !UE_BUILD_SHIPPING || WITH_SERVER_CODE
277   Объявляет — static const bool bPinningDisabled = FParse::Param(FCommandLine::Get(), TEXT("DisableSSLCertificatePinning"));
278   Если (bPinningDisabled)
280     Возвращает true
283 Объявляет — const TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>* PinnedKeys = nullptr;
284 Перебор — for (const TPair<FString, TArray<TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>>>& PinnedKeyPair : PinnedPublicKeys)
286   Объявляет — const FString& PinnedDomain = PinnedKeyPair.Key;
287   Если ((PinnedDomain[0] == TEXT('.') && Domain.EndsWith(PinnedDomain)) || Domain == PinnedDomain)
290     Записывает в PinnedKeys значение &PinnedKeyPair.Value
291     Выходит из ближайшего цикла или switch — break;
294 Если (!PinnedKeys)
297   Вызывает UE_LOGF(LogSsl, Verbose, "no pinned key digests found for domain '%ls'", *Domain)
298   Возвращает true
300 Объявляет — bool bFoundMatch = false;
301 Перебор — for (const TArray<uint8, TFixedAllocator<PUBLIC_KEY_DIGEST_SIZE>>& CurrentDigest: Digests)
303   Вызывает UE_LOGF(LogSsl, VeryVerbose, "checking digest. Base64: '%ls'", *FBase64::Encode(CurrentDigest.GetData(), CurrentDigest.Num()))
305   Если (PinnedKeys->Contains(CurrentDigest))
307     Вызывает UE_LOGF(LogSsl, Verbose, "found public key digest in request that matches a pinned key for '%ls'", *Domain)
308     Записывает в bFoundMatch значение true
309     Выходит из ближайшего цикла или switch — break;
312 Возвращает bFoundMatch
```

<a id="sym-1504999"></a>

## FSslCertificateManager::BuildRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 315 · function

```
void FSslCertificateManager::BuildRootCertificateArray()
```

AST · строки 315–380

```
317 Объявляет — FString CertificateBundlePath;
318 Ветка препроцессора — #if !UE_BUILD_SHIPPING
319   Объявляет — FString OverrideCertificateBundlePath;
320   Если (GConfig->GetString(TEXT("SSL"), TEXT("OverrideCertificateBundlePath"), OverrideCertificateBundlePath, GEngineIni) && OverrideCertificateBundlePath.Len() > 0)
322     Если (FPaths::FileExists(OverrideCertificateBundlePath))
324       Записывает в CertificateBundlePath значение OverrideCertificateBundlePath
329 Если (CertificateBundlePath.IsEmpty())
331   Объявляет — const FString PerPlatformBundlePath = FString::Printf(TEXT("Certificates/%s/cacert.pem"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()));
333   Объявляет — const FString SearchPaths[] { FPaths::ProjectContentDir() + PerPlatformBundlePath, FPaths::ProjectContentDir() + TEXT("Certificates/cacert.pem"), FPaths::EngineContentDir() + TEXT("Certificates/ThirdParty/cacert.pem") };
340   Перебор — for (const FString& SearchPath : SearchPaths)
342     Если (FPaths::FileExists(SearchPath))
344       Записывает в CertificateBundlePath значение SearchPath
345       Выходит из ближайшего цикла или switch — break;
350 Если (!CertificateBundlePath.IsEmpty())
352   Вызывает AddPEMFileToRootCertificateArray(CertificateBundlePath)
355 Объявляет — FString DebuggingCertificatePath;
356 Если (GConfig->GetString(TEXT("SSL"), TEXT("DebuggingCertificatePath"), DebuggingCertificatePath, GEngineIni) && DebuggingCertificatePath.Len() > 0)
358   Если (FPaths::FileExists(DebuggingCertificatePath))
360     Объявляет — TUniquePtr<FArchive> DebuggingCertificateArchive(IFileManager::Get().CreateFileReader(*DebuggingCertificatePath, 0));
361     Объявляет — int64 CertificateBufferSize = DebuggingCertificateArchive->TotalSize();
362     Объявляет — char* CertificateBuffer = new char[CertificateBufferSize + 1];
363     Вызывает DebuggingCertificateArchive->Serialize(CertificateBuffer, CertificateBufferSize)
364     Записывает в CertificateBuffer[CertificateBufferSize] значение '\0'
365     Объявляет — BIO* CertificateBio = BIO_new_mem_buf(CertificateBuffer, -1);
366     Объявляет — X509* Certificate = PEM_read_bio_X509(CertificateBio, NULL, 0, NULL);
367     Если (Certificate)
369       Вызывает AddCertificateToRootCertificateArray(Certificate)
371     Иначе
373       Вызывает UE_LOGF(LogSsl, Warning, "Error loading debugging certificate: %ls", *GetSslErrorString())
375     Вызывает BIO_free(CertificateBio)
376     Операция — delete[] CertificateBuffer
377     Записывает в CertificateBuffer значение nullptr
```

<a id="sym-1505000"></a>

## FSslCertificateManager::EmptyRootCertificateArray

Source/Runtime/Online/SSL/Private/SslCertificateManager.cpp, строка 382 · function

```
void FSslCertificateManager::EmptyRootCertificateArray()
```

AST · строки 382–389

```
384 Цикл — for (int i = 0; i < RootCertificateArray.Num(); ++i)
386   Вызывает X509_free(RootCertificateArray[i])
388 Вызывает RootCertificateArray.Reset()
```

