# Записи 1503001–1504000

[По модулям](README.md) · [Предыдущий том](symbols-1503.md) · [Следующий том](symbols-1505.md)

<a id="sym-1503001"></a>

## FCurlHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 313 · function

```
void FCurlHttpRequest::SetVerb(const FString & InVerb)
```

AST · строки 313–322

```
315 Если (CompletionStatus == EHttpRequestStatus::Processing)
317   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest::SetVerb() - attempted to set verb on a request that is inflight")
318   Завершает вызов без значения
321 Записывает в Verb значение InVerb.ToUpper()
```

<a id="sym-1503002"></a>

## FCurlHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 324 · function

```
void FCurlHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

AST · строки 324–333

```
326 Если (CompletionStatus == EHttpRequestStatus::Processing)
328   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest::SetOption() - attempted to set option on a request that is inflight")
329   Завершает вызов без значения
332 Вызывает FHttpRequestCommon::SetOption(Option, OptionValue)
```

<a id="sym-1503003"></a>

## FCurlHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 335 · function

```
void FCurlHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

AST · строки 335–338

```
337 Вызывает SetContent(CopyTemp(ContentPayload))
```

<a id="sym-1503004"></a>

## FCurlHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 340 · function

```
void FCurlHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

AST · строки 340–350

```
342 Если (CompletionStatus == EHttpRequestStatus::Processing)
344   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest::SetContent() - attempted to set content on a request that is inflight")
345   Завершает вызов без значения
348 Записывает в RequestPayload значение MakeUnique<FRequestPayloadInMemory>(MoveTemp(ContentPayload))
349 Записывает в bIsRequestPayloadSeekable значение true
```

<a id="sym-1503005"></a>

## FCurlHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 352 · function

```
void FCurlHttpRequest::SetContentAsString(const FString & ContentString)
```

AST · строки 352–366

```
354 Если (CompletionStatus == EHttpRequestStatus::Processing)
356   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest::SetContentAsString() - attempted to set content on a request that is inflight")
357   Завершает вызов без значения
360 Объявляет — uint64 Utf8Length = FPlatformString::ConvertedLength<UTF8CHAR>(*ContentString, ContentString.Len());
361 Объявляет — TArray<uint8> Buffer;
362 Вызывает Buffer.SetNumUninitialized(Utf8Length)
363 Вызывает FPlatformString::Convert((UTF8CHAR*)Buffer.GetData(), Buffer.Num(), *ContentString, ContentString.Len())
364 Записывает в RequestPayload значение MakeUnique<FRequestPayloadInMemory>(MoveTemp(Buffer))
365 Записывает в bIsRequestPayloadSeekable значение true
```

<a id="sym-1503006"></a>

## FCurlHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 368 · function

```
bool FCurlHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

AST · строки 368–377

```
370 Если (!SetContentAsStreamedFileDefaultImpl(Filename))
372   Возвращает false
375 Записывает в bIsRequestPayloadSeekable значение false
376 Возвращает true
```

<a id="sym-1503007"></a>

## FCurlHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 379 · function

```
bool FCurlHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

AST · строки 379–392

```
381 Вызывает UE_LOGF(LogHttp, Verbose, "FCurlHttpRequest::SetContentFromStream() - %ls", *Stream->GetArchiveName())
383 Если (CompletionStatus == EHttpRequestStatus::Processing)
385   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest::SetContentFromStream() - attempted to set content on a request that is inflight")
386   Возвращает false
389 Записывает в RequestPayload значение MakeUnique<FRequestPayloadInFileStream>(Stream)
390 Записывает в bIsRequestPayloadSeekable значение false
391 Возвращает true
```

<a id="sym-1503008"></a>

## FCurlHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 394 · function

```
void FCurlHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

AST · строки 394–414

```
396 Если (CompletionStatus == EHttpRequestStatus::Processing)
398   Вызывает UE_LOGF(LogHttp, Warning, "FCurlHttpRequest::AppendToHeader() - attempted to append to header on a request that is inflight")
399   Завершает вызов без значения
402 Если (!HeaderName.IsEmpty() && !AdditionalHeaderValue.IsEmpty())
404   Объявляет — FString* PreviousValue = RequestHeaders.Find(HeaderName);
405   Объявляет — FString NewValue;
406   Если (PreviousValue != nullptr && !PreviousValue->IsEmpty())
408     Записывает в NewValue значение (*PreviousValue) + TEXT(", ")
410   Обновляет NewValue операцией += с AdditionalHeaderValue
412   Вызывает SetHeader(HeaderName, NewValue)
```

<a id="sym-1503009"></a>

## FCurlHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 416 · function

```
FString FCurlHttpRequest::GetVerb() const
```

AST · строки 416–419

```
418 Возвращает Verb
```

<a id="sym-1503010"></a>

## FCurlHttpRequest::StaticUploadCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 421 · function

```
size_t FCurlHttpRequest::StaticUploadCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

AST · строки 421–430

```
423 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StaticUploadCallback)
424 Вызывает check(Ptr)
425 Вызывает check(UserData)
428 Объявляет — FCurlHttpRequest* Request = reinterpret_cast<FCurlHttpRequest*>(UserData);
429 Возвращает Request->UploadCallback(Ptr, SizeInBlocks, BlockSizeInBytes)
```

<a id="sym-1503011"></a>

## FCurlHttpRequest::StaticSeekCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 432 · function

```
int FCurlHttpRequest::StaticSeekCallback(void * UserData,curl_off_t Offset,int Origin)
```

AST · строки 432–440

```
434 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StaticSeekCallback)
435 Вызывает check(UserData)
438 Объявляет — FCurlHttpRequest* Request = reinterpret_cast<FCurlHttpRequest*>(UserData);
439 Возвращает Request->SeekCallback(Offset, Origin)
```

<a id="sym-1503012"></a>

## FCurlHttpRequest::StaticReceiveResponseHeaderCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 442 · function

```
size_t FCurlHttpRequest::StaticReceiveResponseHeaderCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

AST · строки 442–451

```
444 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StaticReceiveResponseHeaderCallback)
445 Вызывает check(Ptr)
446 Вызывает check(UserData)
449 Объявляет — FCurlHttpRequest* Request = reinterpret_cast<FCurlHttpRequest*>(UserData);
450 Возвращает Request->ReceiveResponseHeaderCallback(Ptr, SizeInBlocks, BlockSizeInBytes)
```

<a id="sym-1503013"></a>

## FCurlHttpRequest::StaticReceiveResponseBodyCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 453 · function

```
size_t FCurlHttpRequest::StaticReceiveResponseBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

AST · строки 453–470

```
455 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StaticReceiveResponseBodyCallback)
456 Вызывает check(Ptr)
457 Вызывает check(UserData)
460 Объявляет — FCurlHttpRequest* Request = reinterpret_cast<FCurlHttpRequest*>(UserData);
462 Объявляет — size_t Result = Request->ReceiveResponseBodyCallback(Ptr, SizeInBlocks, BlockSizeInBytes);
464 Если (Request->DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
466   Вызывает Request->CheckProgressDelegate()
469 Возвращает Result
```

<a id="sym-1503014"></a>

## FCurlHttpRequest::StaticDebugCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 472 · function

```
size_t FCurlHttpRequest::StaticDebugCallback(CURL * Handle,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize,void * UserData)
```

AST · строки 472–481

```
474 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StaticDebugCallback)
475 Вызывает check(Handle)
476 Вызывает check(UserData)
479 Объявляет — FCurlHttpRequest* Request = reinterpret_cast<FCurlHttpRequest*>(UserData);
480 Возвращает Request->DebugCallback(Handle, DebugInfoType, DebugInfo, DebugInfoSize)
```

<a id="sym-1503015"></a>

## FCurlHttpRequest::ReceiveResponseHeaderCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 483 · function

```
size_t FCurlHttpRequest::ReceiveResponseHeaderCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes)
```

AST · строки 483–577

```
485 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_ReceiveResponseHeaderCallback)
487 Вызывает InitResponse()
489 Вызывает OnAnyActivityOccur(TEXTVIEW("Received header"))
491 Объявляет — uint32 HeaderSize = SizeInBlocks * BlockSizeInBytes;
492 Если (HeaderSize > 0 && HeaderSize <= CURL_MAX_HTTP_HEADER)
494   Объявляет — TArray<char> AnsiHeader;
495   Вызывает AnsiHeader.AddUninitialized(HeaderSize + 1)
497   Вызывает FMemory::Memcpy(AnsiHeader.GetData(), Ptr, HeaderSize)
498   Записывает в AnsiHeader[HeaderSize] значение 0
500   Объявляет — FString Header(ANSI_TO_TCHAR(AnsiHeader.GetData()));
502   Записывает в Header значение Header.Replace(TEXT("\n"), TEXT(""))
503   Записывает в Header значение Header.Replace(TEXT("\r"), TEXT(""))
505   Объявляет — FString HeaderKey, HeaderValue;
506   Если (Header.Split(TEXT(":"), &HeaderKey, &HeaderValue))
508     Вызывает HeaderValue.TrimStartInline()
509     Если (!HeaderKey.IsEmpty() && !HeaderValue.IsEmpty() && !bRedirected)
511       Объявляет — TSharedPtr<FCurlHttpResponse> Response = StaticCastSharedPtr<FCurlHttpResponse>(ResponseCommon);
514       Если (HeaderKey == TEXT("Content-Length"))
516         Записывает в Response->ContentLength значение FCString::Atoi64(*HeaderValue)
519       Объявляет — const constexpr FStringView Seperator(TEXTVIEW(", "));
521       Объявляет — FString NewValue;
522       Объявляет — FString* PreviousValue = Response->Headers.Find(HeaderKey);
523       Если (PreviousValue != nullptr && !PreviousValue->IsEmpty())
525         Вызывает NewValue.Reserve(PreviousValue->Len() + Seperator.Len() + HeaderValue.Len())
526         Записывает в NewValue значение *PreviousValue
527         Обновляет NewValue операцией += с Seperator
529       Обновляет NewValue операцией += с HeaderValue
530       Вызывает Response->Headers.Add(HeaderKey, MoveTemp(NewValue))
532       Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
534         Вызывает OnHeaderReceived().ExecuteIfBound(SharedThis(this), HeaderKey, HeaderValue)
536       Иначе
536         Если (OnHeaderReceived().IsBound())
538           Вызывает NewlyReceivedHeaders.Enqueue(TPair<FString, FString>(MoveTemp(HeaderKey), MoveTemp(HeaderValue)))
542   Иначе
544     Если (Header.IsEmpty())
546       Объявляет — char* EffectiveUrlPtr = nullptr;
547       Если (curl_easy_getinfo(EasyHandle, CURLINFO_EFFECTIVE_URL, &EffectiveUrlPtr) == CURLE_OK)
549         Если (EffectiveUrlPtr)
551           Вызывает SetEffectiveURL(FString(EffectiveUrlPtr))
555     Иначе
557       Объявляет — long HttpCode = 0;
558       Если (CURLE_OK == curl_easy_getinfo(EasyHandle, CURLINFO_RESPONSE_CODE, &HttpCode))
560         Записывает в bRedirected значение (HttpCode >= 300 && HttpCode < 400) && (HttpCode != 304)
562         Если (!bRedirected)
564           Вызывает TriggerStatusCodeReceivedDelegate(HttpCode)
569   Возвращает HeaderSize
571 Иначе
573   Вызывает UE_LOGF(LogHttp, Warning, "%p: Could not process response header for request - header size (%d) is invalid.", this, HeaderSize)
576 Возвращает 0
```

<a id="sym-1503016"></a>

## FCurlHttpRequest::ReceiveResponseBodyCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 579 · function

```
size_t FCurlHttpRequest::ReceiveResponseBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes)
```

AST · строки 579–666

```
581 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_ReceiveResponseBodyCallback)
582 Вызывает LLM_SCOPE(ELLMTag::Networking)
584 Вызывает InitResponse()
586 Вызывает OnAnyActivityOccur(TEXTVIEW("Received body"))
591 Объявляет — size_t NumberOfBytesProcessed = 0;
592 Объявляет — const size_t SizeToDownload = SizeInBlocks * BlockSizeInBytes;
593 Объявляет — const int64 TotalRead = TotalBytesRead.load();
594 Объявляет — const size_t CurrentBytesRead = TotalRead > 0 ? TotalRead : 0;
595 Объявляет — TSharedPtr<FCurlHttpResponse> Response = StaticCastSharedPtr<FCurlHttpResponse>(ResponseCommon);
596 Вызывает UE_LOGF(LogHttp, Verbose, "%p: ReceiveResponseBodyCallback: %llu bytes out of %llu received. (SizeInBlocks=%llu, BlockSizeInBytes=%llu, TotalBytesRead=%llu, Response->GetContentLength()=%llu, SizeToDownload=%llu (<-this will get returned from the callback))", this, CurrentBytesRead + SizeToDownload, Response->GetContentLength(), SizeInBlocks, BlockSizeInBytes, CurrentBytesRead, Response->GetContentLength(), SizeToDownload)
601 Если (SizeToDownload == 0)
603   Возвращает NumberOfBytesProcessed
606 Если (bInitializedWithValidStream)
608   Если (PassReceivedDataToStream(Ptr, SizeToDownload))
610     Записывает в NumberOfBytesProcessed значение SizeToDownload
612   Иначе
612     Если (bCanceled)
616       Записывает в NumberOfBytesProcessed значение SizeToDownload
619 Иначе
621   Объявляет — const size_t NewTotalSize = CurrentBytesRead + SizeToDownload;
622   Объявляет — const uint64 ContentLength = Response->GetContentLength();
623   Если (NewTotalSize > TNumericLimits<int32>::Max())
625     Вызывает UE_LOGF(LogHttp, Warning, "%p: ReceiveResponseBodyCallback: Payload size exceeds int32 limits: %llu bytes, consider using SetResponseBodyReceiveStream instead", this, NewTotalSize)
626     Вызывает SetFailureReason(EHttpFailureReason::ResponseTooLarge)
627     Возвращает 0
631   Если (Response->Payload.IsEmpty() && ContentLength > 0 && ContentLength <= TNumericLimits<int32>::Max())
633     Вызывает Response->Payload.Reserve(static_cast<int32>(ContentLength))
637   Если (NewTotalSize > static_cast<size_t>(Response->Payload.Num()))
639     Объявляет — const size_t PayloadMax = Response->Payload.Max();
640     Если (ContentLength == 0 && NewTotalSize > PayloadMax)
642       Объявляет — constexpr size_t SizeMultiplier = 2;
643       Объявляет — const size_t NewReserve = FMath::Max<size_t>(NewTotalSize, PayloadMax * SizeMultiplier);
644       Если (NewReserve > TNumericLimits<int32>::Max())
646         Вызывает UE_LOGF(LogHttp, Warning, "%p: ReceiveResponseBodyCallback: Payload size exceeds int32 limits: TotalSize = %llu bytes, NewTotalSize = %llu, consider using SetResponseBodyReceiveStream instead", this, NewTotalSize, NewReserve)
647         Вызывает SetFailureReason(EHttpFailureReason::ResponseTooLarge)
648         Возвращает 0
650       Вызывает Response->Payload.Reserve(NewReserve)
653     Вызывает Response->Payload.SetNumUninitialized(static_cast<int32>(NewTotalSize))
657   Объявляет — uint8* Dest = Response->Payload.GetData() + CurrentBytesRead;
658   Вызывает FMemory::Memcpy(Dest, Ptr, SizeToDownload)
660   Записывает в NumberOfBytesProcessed значение SizeToDownload
663 Обновляет TotalBytesRead операцией += с NumberOfBytesProcessed
665 Возвращает NumberOfBytesProcessed
```

<a id="sym-1503017"></a>

## FCurlHttpRequest::UploadCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 668 · function

```
size_t FCurlHttpRequest::UploadCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes)
```

AST · строки 668–682

```
670 Вызывает OnAnyActivityOccur(TEXTVIEW("Upload callback"))
672 Объявляет — size_t MaxBufferSize = SizeInBlocks * BlockSizeInBytes;
673 Объявляет — size_t SizeAlreadySent = BytesSent.load();
674 Объявляет — size_t SizeSentThisTime = RequestPayload->FillOutputBuffer(Ptr, MaxBufferSize, SizeAlreadySent);
675 Обновляет BytesSent операцией += с SizeSentThisTime
676 Обновляет TotalBytesSent операцией += с SizeSentThisTime
678 Вызывает UE_LOGF(LogHttp, Verbose, "%p: UploadCallback: %llu bytes out of %llu sent (%llu bytes total sent). (SizeInBlocks=%llu, BlockSizeInBytes=%llu, SizeToSendThisTime=%llu (<-this will get returned from the callback))", this, BytesSent.load(), RequestPayload->GetContentLength(), TotalBytesSent.load(), SizeInBlocks, BlockSizeInBytes, SizeSentThisTime)
681 Возвращает SizeSentThisTime
```

<a id="sym-1503018"></a>

## FCurlHttpRequest::SeekCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 684 · function

```
int FCurlHttpRequest::SeekCallback(curl_off_t Offset,int Origin)
```

AST · строки 684–700

```
687 Если (bIsRequestPayloadSeekable && Origin == SEEK_SET && Offset == 0)
689   Вызывает UE_LOGF(LogHttp, Log, "%p: SeekCallback: Resetting to the beginning. We had uploaded %llu bytes", this, BytesSent.load())
690   Вызывает BytesSent.store(0)
691   Записывает в bIsRequestPayloadSeekable значение false
692   Возвращает CURL_SEEKFUNC_OK
694 Вызывает UE_LOGF(LogHttp, Warning, "%p: SeekCallback: Failed to seek to Offset=%lld, Origin=%d %ls", this, (int64)(Offset), Origin, bIsRequestPayloadSeekable ? TEXT("not implemented") : TEXT("seek disabled"))
699 Возвращает CURL_SEEKFUNC_CANTSEEK
```

<a id="sym-1503019"></a>

## FCurlHttpRequest::DebugCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 702 · function

```
size_t FCurlHttpRequest::DebugCallback(CURL * Handle,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize)
```

AST с фрагментами · строки 702–841

```
704 Вызывает check(Handle == EasyHandle)
705 Ветка препроцессора — #if CURL_ENABLE_DEBUG_CALLBACK
706   Выбор ветви — switch(DebugInfoType)
708     Ветка CURLINFO_TEXT
715       Записывает в DebugInfoSize значение FMath::Min(DebugInfoSize, (size_t)1023)
718       Объявляет — char* FoundNulPtr = (char*)memchr(DebugInfo, 0, DebugInfoSize);
719       Объявляет — int CalculatedSize = FoundNulPtr != nullptr ? FoundNulPtr - DebugInfo : DebugInfoSize;
721       Объявляет — FString DebugText(CalculatedSize, static_cast<const ANSICHAR*>(DebugInfo));
723       Вызывает DebugText.ReplaceInline(TEXT("\n"), TEXT(""), ESearchCase::CaseSensitive)
724       Вызывает DebugText.ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
725       Вызывает UE_LOGF(LogHttp, VeryVerbose, "%p: '%ls'", this, *DebugText)
726       Объявляет — const FScopeLock CacheLock(&InfoMessageCacheCriticalSection);
727       Если (InfoMessageCache.Num() > 0)
729         Записывает в InfoMessageCache[LeastRecentlyCachedInfoMessageIndex] значение MoveTemp(DebugText)
730         Записывает в LeastRecentlyCachedInfoMessageIndex значение (LeastRecentlyCachedInfoMessageIndex + 1) % InfoMessageCache.Num()
733       Выходит из ближайшего цикла или switch — break;
735     Ветка CURLINFO_HEADER_IN
736       Вызывает UE_LOG(LogHttp, VeryVerbose, TEXT("%p: Received header (%" SIZE_T_FMT " bytes)"), this, DebugInfoSize)
737       Выходит из ближайшего цикла или switch — break;
739     Ветка CURLINFO_HEADER_OUT
741       Если (UE_LOG_ACTIVE(LogHttp, VeryVerbose))
750         Объявляет — int RecalculatedSize = FMath::Min(DebugInfoSize, (size_t)1023);
751         Цикл — for (int Index = 0; Index <= RecalculatedSize - 4; ++Index)
753           Если (DebugInfo[Index] == '\r' && DebugInfo[Index + 1] == '\n' && DebugInfo[Index + 2] == '\r' && DebugInfo[Index + 3] == '\n')
756             Записывает в RecalculatedSize значение Index
757             Выходит из ближайшего цикла или switch — break;
763         Объявляет — bool bIsPrintable = true;
764         Цикл — for (int Index = 0; Index < RecalculatedSize; ++Index)
766           Объявляет — unsigned char Ch = DebugInfo[Index];
767           Если (!isprint(Ch) && !isspace(Ch))
769             Записывает в bIsPrintable значение false
770             Выходит из ближайшего цикла или switch — break;
774         Если (bIsPrintable)
776           Объявляет — FString DebugText(RecalculatedSize, static_cast<const ANSICHAR*>(DebugInfo));
778           Вызывает DebugText.ReplaceInline(TEXT("\n"), TEXT(""), ESearchCase::CaseSensitive)
779           Вызывает DebugText.ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
780           Вызывает UE_LOGF(LogHttp, VeryVerbose, "%p: Sent header (%d bytes) - %ls", this, RecalculatedSize, *DebugText)
782         Иначе
784           Вызывает UE_LOGF(LogHttp, VeryVerbose, "%p: Sent header (%d bytes) - contains binary data", this, RecalculatedSize)
788       Выходит из ближайшего цикла или switch — break;
790     Ветка CURLINFO_DATA_IN
791       Вызывает UE_LOG(LogHttp, VeryVerbose, TEXT("%p: Received data (%" SIZE_T_FMT " bytes)"), this, DebugInfoSize)
792       Выходит из ближайшего цикла или switch — break;
794     Ветка CURLINFO_DATA_OUT
795       Вызывает UE_LOG(LogHttp, VeryVerbose, TEXT("%p: Sent data (%" SIZE_T_FMT " bytes)"), this, DebugInfoSize)
796       Выходит из ближайшего цикла или switch — break;
798     Ветка CURLINFO_SSL_DATA_IN
799       Вызывает UE_LOG(LogHttp, VeryVerbose, TEXT("%p: Received SSL data (%" SIZE_T_FMT " bytes)"), this, DebugInfoSize)
800       Выходит из ближайшего цикла или switch — break;
802     Ветка CURLINFO_SSL_DATA_OUT
803       Вызывает UE_LOG(LogHttp, VeryVerbose, TEXT("%p: Sent SSL data (%" SIZE_T_FMT " bytes)"), this, DebugInfoSize)
804       Выходит из ближайшего цикла или switch — break;
806     Ветка default
807       Вызывает UE_LOG(LogHttp, VeryVerbose, TEXT("%p: DebugCallback: Unknown DebugInfoType=%d (DebugInfoSize: %" SIZE_T_FMT " bytes)"), this, (int32)DebugInfoType, DebugInfoSize)
808       Выходит из ближайшего цикла или switch — break;
812 Выбор ветви — switch (DebugInfoType)
814   Ветка CURLINFO_HEADER_IN
815     Вызывает OnAnyActivityOccur(TEXTVIEW("Header in"))
816     Выходит из ближайшего цикла или switch — break;
817   Ветка CURLINFO_HEADER_OUT
820   Ветка препроцессора — #if !WITH_CURL_XCURL
821     Вызывает OnAnyActivityOccur(TEXTVIEW("Header out"))
823   Выходит из ближайшего цикла или switch — break;
824   Ветка CURLINFO_DATA_IN
825     Вызывает OnAnyActivityOccur(TEXTVIEW("Data in"))
826     Выходит из ближайшего цикла или switch — break;
827   Ветка CURLINFO_DATA_OUT
828     Вызывает OnAnyActivityOccur(TEXTVIEW("Data out"))
829     Выходит из ближайшего цикла или switch — break;
830   Ветка CURLINFO_SSL_DATA_IN
831     Вызывает OnAnyActivityOccur(TEXTVIEW("Ssl data in"))
832     Выходит из ближайшего цикла или switch — break;
833   Ветка CURLINFO_SSL_DATA_OUT
834     Вызывает OnAnyActivityOccur(TEXTVIEW("Ssl data out"))
835     Выходит из ближайшего цикла или switch — break;
836   Ветка default
837     Выходит из ближайшего цикла или switch — break;
840 Возвращает 0
```

<a id="sym-1503020"></a>

## FCurlHttpRequest::OnAnyActivityOccur

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 843 · function

```
void FCurlHttpRequest::OnAnyActivityOccur(FStringView Reason)
```

AST · строки 843–859

```
845 Если (!bAnyHttpActivity)
847   Записывает в bAnyHttpActivity значение true
849   Ветка препроцессора — #if WITH_CURL_XCURL
850     Записывает в ConnectTime значение FPlatformTime::Seconds() - StartProcessTime
851     Ветка препроцессора — #else
852       Вызывает curl_easy_getinfo(EasyHandle, CURLINFO_CONNECT_TIME, &ConnectTime)
855   Вызывает StartActivityTimeoutTimer()
858 Вызывает ResetActivityTimeoutTimer(Reason)
```

<a id="sym-1503021"></a>

## FCurlHttpRequest::SetupRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 861 · function

```
bool FCurlHttpRequest::SetupRequest()
```

AST · строки 861–912

```
863 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_SetupRequest)
865 Если (CVarHttpCurlDeferEasyHandleLifetime.GetValueOnAnyThread())
867   Вызывает checkf(FCurlHttpManager::IsInit(), TEXT("Curl request was created while the library is shutdown"))
869   Если (!InitEasyHandle())
871     Возвращает false
875 Вызывает check(EasyHandle)
877 Если (!RequestPayload.IsValid())
879   Записывает в RequestPayload значение MakeUnique<FRequestPayloadInMemory>(TArray<uint8>())
880   Записывает в bIsRequestPayloadSeekable значение true
883 Если (!OpenRequestPayloadDefaultImpl())
885   Возвращает false
888 Записывает в bCurlRequestCompleted значение false
889 Записывает в CurlAddToMultiResult значение CURLM_OK
890 Записывает в LastReportedBytesSent значение 0
892 Вызывает UE_LOGF(LogHttp, Verbose, "%p: Custom headers are %ls", this, RequestHeaders.Num() ? TEXT("present") : TEXT("NOT present"))
893 Вызывает UE_LOGF(LogHttp, Verbose, "%p: Payload size=%llu", this, RequestPayload->GetContentLength())
896 Если (GetHeader(TEXT("Content-Length")).IsEmpty())
898   Если (RequestPayload->GetContentLength() != 0 || CVarHttpAlwaysSetContentLengthEnabled.GetValueOnAnyThread())
900     Вызывает SetHeader(TEXT("Content-Length"), FString::Printf(TEXT("%llu"), RequestPayload->GetContentLength()))
906 Если (GetHeader(TEXT("Expect")).IsEmpty())
908   Вызывает SetHeader(TEXT("Expect"), TEXT(""))
911 Возвращает true
```

<a id="sym-1503022"></a>

## FCurlHttpRequest::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 914 · function

```
bool FCurlHttpRequest::StartThreadedRequest()
```

AST · строки 914–1075

```
916 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StartThreadedRequest)
918 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StartThreadedRequest_SLIST_FREE_HEADERS)
919 Вызывает curl_slist_free_all(HeaderList)
920 Записывает в HeaderList значение nullptr
924 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StartThreadedRequest_EASY_SETOPT)
926 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_URL, TCHAR_TO_ANSI(*GetURL()))
928 Вызывает SetupOptionUnixSocketPath()
929 Вызывает SetupOptionHttpVersion()
930 Вызывает SetupOptionEnableCookies()
932 Если (!FCurlHttpManager::CurlRequestOptions.LocalHostAddr.IsEmpty())
935   Объявляет — CURLcode ErrCode = curl_easy_setopt(EasyHandle, CURLOPT_INTERFACE, TCHAR_TO_ANSI(*FCurlHttpManager::CurlRequestOptions.LocalHostAddr));
938 Объявляет — bool bUseReadFunction = false;
941 Если (Verb == TEXT("POST"))
945   Вызывает check(!GetHeader(TEXT("Content-Type")).IsEmpty() || RequestPayload->IsURLEncoded())
946   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_POST, 1L)
947   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_POSTFIELDS, NULL)
948   Ветка препроцессора — #if WITH_CURL_XCURL
949     Вызывает checkf(RequestPayload->GetContentLength() <= TNumericLimits<int32>::Max(), TEXT("xCurl 2206.4.0.0 doesn't support uploading file with length more than 32 bits"))
950     Вызывает curl_easy_setopt(EasyHandle, CURLOPT_INFILESIZE, RequestPayload->GetContentLength())
951     Ветка препроцессора — #else
952       Вызывает curl_easy_setopt(EasyHandle, CURLOPT_POSTFIELDSIZE, RequestPayload->GetContentLength())
954   Записывает в bUseReadFunction значение true
956 Иначе
956   Если (Verb == TEXT("PUT") || Verb == TEXT("PATCH"))
958     Вызывает curl_easy_setopt(EasyHandle, CURLOPT_UPLOAD, 1L)
959     Ветка препроцессора — #if WITH_CURL_XCURL
960       Вызывает checkf(RequestPayload->GetContentLength() <= TNumericLimits<int32>::Max(), TEXT("xCurl 2206.4.0.0 doesn't support uploading file with length more than 32 Bits"))
962     Вызывает curl_easy_setopt(EasyHandle, CURLOPT_INFILESIZE, RequestPayload->GetContentLength())
963     Если (Verb != TEXT("PUT"))
965       Вызывает curl_easy_setopt(EasyHandle, CURLOPT_CUSTOMREQUEST, TCHAR_TO_UTF8(*Verb))
968     Записывает в bUseReadFunction значение true
970   Иначе
970     Если (Verb == TEXT("GET"))
973       Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HTTPGET, 1L)
975     Иначе
975       Если (Verb == TEXT("HEAD"))
977         Вызывает curl_easy_setopt(EasyHandle, CURLOPT_NOBODY, 1L)
979       Иначе
979         Если (Verb == TEXT("DELETE"))
983           Вызывает check(!GetHeader(TEXT("Content-Type")).IsEmpty() || RequestPayload->IsURLEncoded())
985           Вызывает curl_easy_setopt(EasyHandle, CURLOPT_POST, 1L)
986           Вызывает curl_easy_setopt(EasyHandle, CURLOPT_CUSTOMREQUEST, "DELETE")
987           Вызывает curl_easy_setopt(EasyHandle, CURLOPT_POSTFIELDSIZE, RequestPayload->GetContentLength())
988           Записывает в bUseReadFunction значение true
990         Иначе
992           Вызывает curl_easy_setopt(EasyHandle, CURLOPT_CUSTOMREQUEST, TCHAR_TO_ANSI(*Verb))
995 Если (bUseReadFunction)
997   Вызывает BytesSent.store(0)
998   Вызывает TotalBytesSent.store(0)
999   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_READDATA, this)
1000   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_READFUNCTION, StaticUploadCallback)
1004 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HEADERDATA, this)
1005 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HEADERFUNCTION, StaticReceiveResponseHeaderCallback)
1008 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_WRITEDATA, this)
1009 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_WRITEFUNCTION, StaticReceiveResponseBodyCallback)
1014 Если (FCurlHttpManager::CurlRequestOptions.bAcceptCompressedContent)
1016   Ветка препроцессора — #if WITH_CURL_XCURL
1018     Вызывает curl_easy_setopt(EasyHandle, CURLOPT_ACCEPT_ENCODING, "gzip")
1019     Ветка препроцессора — #else
1020       Вызывает curl_easy_setopt(EasyHandle, CURLOPT_ACCEPT_ENCODING, "")
1025 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StartThreadedRequest_SLIST_APPEND_HEADERS)
1027 Перебор — for (const TPair<FString, FString>& HeaderPair : RequestHeaders)
1029   Объявляет — FString FullHeader = FString::Format(TEXT("{0}: {1}"), { HeaderPair.Key, HeaderPair.Value });
1030   Объявляет — curl_slist* NewHeaderList = curl_slist_append(HeaderList, TCHAR_TO_UTF8(ToCStr(FullHeader)));
1031   Если (!NewHeaderList)
1033     Вызывает UE_LOGF(LogHttp, Warning, "Failed to append header '%ls'", *HeaderPair.Key)
1034     Переходит к следующей итерации — continue;
1037   Записывает в HeaderList значение NewHeaderList
1041 Если (HeaderList)
1043   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HTTPHEADER, HeaderList)
1047 Объявляет — int32 HttpConnectionTimeout = FHttpModule::Get().GetHttpConnectionTimeout();
1048 Вызывает check(HttpConnectionTimeout > 0)
1049 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_CONNECTTIMEOUT, HttpConnectionTimeout)
1051 Если (FCurlHttpManager::CurlRequestOptions.bAllowSeekFunction && bIsRequestPayloadSeekable)
1053   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SEEKDATA, this)
1054   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SEEKFUNCTION, StaticSeekCallback)
1058 Ветка препроцессора — #if !WITH_CURL_XCURL
1061   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_StartThreadedRequest_EASY_CURLOPT_SHARE)
1063   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SHARE, FCurlHttpManager::GShareHandle)
1067 Ветка препроцессора — #if WITH_CURL_QUICKEXIT
1069   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_QUICK_EXIT, 1L)
1072 Записывает в ElapsedTime значение 0.0f
1074 Возвращает FHttpRequestCommon::StartThreadedRequest()
```

<a id="sym-1503023"></a>

## FCurlHttpRequest::SetupOptionUnixSocketPath

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1077 · function

```
void FCurlHttpRequest::SetupOptionUnixSocketPath()
```

AST · строки 1077–1086

```
1079 Ветка препроцессора — #if UE_HTTP_SUPPORT_UNIX_SOCKET
1080   Объявляет — FString UnixSocketPath = GetOption(HttpRequestOptions::UnixSocketPath);
1081   Если (UnixSocketPath.Len() > 0)
1083     Вызывает curl_easy_setopt(EasyHandle, CURLOPT_UNIX_SOCKET_PATH, TCHAR_TO_ANSI(*UnixSocketPath))
```

<a id="sym-1503024"></a>

## FCurlHttpRequest::SetupOptionHttpVersion

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1088 · function

```
void FCurlHttpRequest::SetupOptionHttpVersion()
```

AST · строки 1088–1106

```
1090 Объявляет — const FString HttpVersion = GetOption(HttpRequestOptions::HttpVersion);
1091 Если (!HttpVersion.IsEmpty())
1093   Если (HttpVersion == FHttpConstants::VERSION_2TLS)
1095     Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_2TLS)
1097   Иначе
1097     Если (HttpVersion == FHttpConstants::VERSION_1_1)
1099       Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_1_1)
1101     Иначе
1103       Вызывает UE_LOGF(LogHttp, Warning, "Unsupported http version %ls", *HttpVersion)
```

<a id="sym-1503025"></a>

## FCurlHttpRequest::SetupOptionEnableCookies

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1108 · function

```
void FCurlHttpRequest::SetupOptionEnableCookies()
```

AST · строки 1108–1116

```
1110 Объявляет — const FString EnableCookies = GetOption(HttpRequestOptions::EnableCookies);
1111 Если (EnableCookies.ToBool())
1114   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_COOKIEFILE, "")
```

<a id="sym-1503026"></a>

## FCurlHttpRequest::CleanupRequestHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1118 · function

```
void FCurlHttpRequest::CleanupRequestHttpThread()
```

Передаёт управление curl_easy_setopt с аргументами EasyHandle, CURLOPT_SHARE, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1118–1121

```
1120 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SHARE, nullptr)
```

<a id="sym-1503027"></a>

## FCurlHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1123 · function

```
bool FCurlHttpRequest::ProcessRequest()
```

AST · строки 1123–1149

```
1125 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_ProcessRequest)
1128 Записывает в ResponseCommon значение nullptr
1129 Записывает в LastReportedBytesRead значение 0
1131 Если (!PreProcess())
1133   Возвращает false
1136 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CurlHttpAddThreadedRequest)
1138 Вызывает SetStatus(EHttpRequestStatus::Processing)
1141 Вызывает FHttpModule::Get().GetHttpManager().AddThreadedRequest(SharedThis(this))
1143 Ветка препроцессора — #if WITH_CURL_XCURL
1144   Записывает в StartProcessTime значение FPlatformTime::Seconds()
1147 Вызывает UE_LOGF(LogHttp, Verbose, "%p: request (easy handle:%p) has been added to threaded queue for processing", this, EasyHandle)
1148 Возвращает true
```

<a id="sym-1503028"></a>

## FCurlHttpRequest::ClearInCaseOfRetry

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1151 · function

```
void FCurlHttpRequest::ClearInCaseOfRetry()
```

AST · строки 1151–1172

```
1153 Вызывает FHttpRequestCommon::ClearInCaseOfRetry()
1156 Записывает в LastReportedBytesRead значение 0
1157 Записывает в TotalBytesRead значение 0
1158 Записывает в bAnyHttpActivity значение false
1159 Если (CVarHttpCurlResetRequestCompletedOnRetryEnabled.GetValueOnAnyThread())
1161   Записывает в bCurlRequestCompleted значение false
1166 Объявляет — const FScopeLock CacheLock(&InfoMessageCacheCriticalSection);
1167 Перебор — for (FString& Line : InfoMessageCache)
1169   Вызывает Line.Reset()
```

<a id="sym-1503029"></a>

## FCurlHttpRequest::IsThreadedRequestComplete

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1174 · function

```
bool FCurlHttpRequest::IsThreadedRequestComplete()
```

AST · строки 1174–1187

```
1176 Если (bCurlRequestCompleted && ElapsedTime >= FHttpModule::Get().GetHttpDelayTime())
1178   Возвращает true
1181 Если (CurlAddToMultiResult != CURLM_OK)
1183   Возвращает true
1186 Возвращает false
```

<a id="sym-1503030"></a>

## FCurlHttpRequest::TickThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1189 · function

```
void FCurlHttpRequest::TickThreadedRequest(float DeltaSeconds)
```

AST · строки 1189–1192

```
1191 Обновляет ElapsedTime операцией += с DeltaSeconds
```

<a id="sym-1503031"></a>

## FCurlHttpRequest::AbortRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1194 · function

```
void FCurlHttpRequest::AbortRequest()
```

AST · строки 1194–1210

```
1196 Если (bCurlRequestCompleted)
1198   Завершает вызов без значения
1201 Объявляет — FHttpManager& HttpManager = FHttpModule::Get().GetHttpManager();
1202 Если (HttpManager.IsValidRequest(this))
1204   Вызывает HttpManager.CancelThreadedRequest(SharedThis(this))
1206 Иначе
1208   Вызывает FinishRequestNotInHttpManager()
```

<a id="sym-1503032"></a>

## FCurlHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1212 · function

```
void FCurlHttpRequest::Tick(float DeltaSeconds)
```

AST · строки 1212–1219

```
1214 Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
1216   Вызывает CheckProgressDelegate()
1217   Вызывает BroadcastNewlyReceivedHeaders()
```

<a id="sym-1503033"></a>

## FCurlHttpRequest::CheckProgressDelegate

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1221 · function

```
void FCurlHttpRequest::CheckProgressDelegate()
```

AST · строки 1221–1238

```
1223 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_CheckProgressDelegate)
1224 Объявляет — const uint64 CurrentBytesRead = TotalBytesRead.load();
1225 Объявляет — const uint64 CurrentBytesSent = BytesSent.load();
1227 Объявляет — const bool bProcessing = CompletionStatus == EHttpRequestStatus::Processing;
1228 Объявляет — const bool bBytesSentChanged = (CurrentBytesSent != LastReportedBytesSent);
1229 Объявляет — const bool bBytesReceivedChanged = CurrentBytesRead != LastReportedBytesRead;
1230 Объявляет — const bool bProgressChanged = bBytesSentChanged || bBytesReceivedChanged;
1231 Если (bProcessing && bProgressChanged)
1233   Записывает в LastReportedBytesSent значение CurrentBytesSent
1234   Записывает в LastReportedBytesRead значение CurrentBytesRead
1236   Вызывает OnRequestProgress64().ExecuteIfBound(SharedThis(this), LastReportedBytesSent, LastReportedBytesRead)
```

<a id="sym-1503034"></a>

## FCurlHttpRequest::BroadcastNewlyReceivedHeaders

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1240 · function

```
void FCurlHttpRequest::BroadcastNewlyReceivedHeaders()
```

AST · строки 1240–1248

```
1243 Объявляет — TPair<FString, FString> NewHeader;
1244 Цикл с условием — while (NewlyReceivedHeaders.Dequeue(NewHeader))
1246   Вызывает OnHeaderReceived().ExecuteIfBound(SharedThis(this), NewHeader.Key, NewHeader.Value)
```

<a id="sym-1503035"></a>

## FCurlHttpRequest::MarkAsCompleted

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1250 · function

```
void FCurlHttpRequest::MarkAsCompleted(CURLcode InCurlCompletionResult)
```

AST · строки 1250–1266

```
1252 Записывает в CurlCompletionResult значение InCurlCompletionResult
1253 Записывает в bCurlRequestCompleted значение true
1255 Если (TSharedPtr<FCurlHttpResponse> Response = StaticCastSharedPtr<FCurlHttpResponse>(ResponseCommon))
1258   Объявляет — long HttpCode = 0;
1259   Если (CURLE_OK == curl_easy_getinfo(EasyHandle, CURLINFO_RESPONSE_CODE, &HttpCode))
1261     Вызывает Response->SetResponseCode(HttpCode)
1265 Вызывает StopActivityTimeoutTimer()
```

<a id="sym-1503036"></a>

## FCurlHttpRequest::FinishRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1268 · function

```
void FCurlHttpRequest::FinishRequest()
```

AST · строки 1268–1338

```
1270 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpRequest_FinishRequest)
1272 Вызывает PostProcess()
1274 Вызывает CheckProgressDelegate()
1276 Объявляет — TSharedPtr<FCurlHttpResponse> Response = StaticCastSharedPtr<FCurlHttpResponse>(ResponseCommon);
1279 Если (bCurlRequestCompleted)
1281   Если (Response.IsValid())
1283     Записывает в Response->bSucceeded значение (CURLE_OK == CurlCompletionResult)
1286     Если (Response->ContentLength == 0)
1288       Записывает в Response->ContentLength значение TotalBytesRead
1291     Если (Response->GetResponseCode() <= 0 && GetURL().StartsWith(TEXT("Http"), ESearchCase::IgnoreCase))
1293       Вызывает UE_LOGF(LogHttp, Warning, "%p: invalid HTTP response code received. URL: %ls, HTTP code: %d, content length: %llu, actual payload size: %llu", this, *GetURL(), Response->GetResponseCode(), Response->ContentLength, TotalBytesRead.load())
1295       Записывает в Response->bSucceeded значение false
1301 Если (Response.IsValid())
1305   Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
1307     Вызывает BroadcastNewlyReceivedHeaders()
1311 Объявляет — bool bSucceeded = Response.IsValid() && Response->bSucceeded;
1312 Если (!bSucceeded)
1314   Вызывает LogCurlErrors()
1316   Если (bCurlRequestCompleted)
1318     Выбор ветви — switch (CurlCompletionResult)
1320       Ветка CURLE_COULDNT_CONNECT
1321       Ветка CURLE_OPERATION_TIMEDOUT
1322       Ветка CURLE_COULDNT_RESOLVE_PROXY
1323       Ветка CURLE_COULDNT_RESOLVE_HOST
1324       Ветка CURLE_SSL_CONNECT_ERROR
1325       Ветка препроцессора — #if WITH_CURL_XCURL
1326         Ветка CURLE_SEND_ERROR
1329       Вызывает SetFailureReason(EHttpFailureReason::ConnectionError)
1330       Выходит из ближайшего цикла или switch — break;
1331       Ветка default
1332         Выходит из ближайшего цикла или switch — break;
1337 Вызывает OnFinishRequest(bSucceeded)
```

<a id="sym-1503037"></a>

## FCurlHttpRequest::LogCurlErrors

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1340 · function

```
void FCurlHttpRequest::LogCurlErrors()
```

AST · строки 1340–1364

```
1342 Если (CurlAddToMultiResult != CURLM_OK)
1344   Вызывает UE_LOGF(LogHttp, Warning, "%p: request failed, libcurl multi error: %d (%ls)", this, (int32)CurlAddToMultiResult, ANSI_TO_TCHAR(curl_multi_strerror(CurlAddToMultiResult)))
1346 Иначе
1346   Если (CurlCompletionResult != CURLE_OK)
1348     Вызывает UE_LOGF(LogHttp, Warning, "%p: request failed, libcurl error: %d (%ls)", this, (int32)CurlCompletionResult, ANSI_TO_TCHAR(curl_easy_strerror(CurlCompletionResult)))
1351 Объявляет — const bool bAborted = (bCanceled || bTimedOut || bActivityTimedOut);
1352 Если (!bAborted)
1354   Объявляет — const FScopeLock CacheLock(&InfoMessageCacheCriticalSection);
1355   Цикл — for (int32 i = 0; i < InfoMessageCache.Num(); ++i)
1357     Объявляет — int RelativeIndex = (LeastRecentlyCachedInfoMessageIndex + i) % InfoMessageCache.Num();
1358     Если (!InfoMessageCache[RelativeIndex].IsEmpty())
1360       Вызывает UE_LOGF(LogHttp, Warning, "%p: libcurl info message cache %d (%ls)", this, RelativeIndex, *(InfoMessageCache[RelativeIndex]))
```

<a id="sym-1503038"></a>

## FCurlHttpRequest::CleanupRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1366 · function

```
void FCurlHttpRequest::CleanupRequest()
```

AST · строки 1366–1374

```
1368 Вызывает CloseRequestPayloadDefaultImpl()
1370 Если (CVarHttpCurlDeferEasyHandleLifetime.GetValueOnAnyThread())
1372   Вызывает DestroyEasyHandle()
```

<a id="sym-1503039"></a>

## FCurlHttpRequest::CreateResponse

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1376 · function

```
FHttpResponsePtr FCurlHttpRequest::CreateResponse()
```

AST · строки 1376–1379

```
1378 Возвращает MakeShared<FCurlHttpResponse>(*this)
```

<a id="sym-1503040"></a>

## FCurlHttpRequest::MockResponseData

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1381 · function

```
void FCurlHttpRequest::MockResponseData()
```

AST · строки 1381–1388

```
1383 Записывает в CurlCompletionResult значение CURLE_OK
1384 Записывает в bCurlRequestCompleted значение true
1386 Объявляет — TSharedPtr<FCurlHttpResponse> Response = StaticCastSharedPtr<FCurlHttpResponse>(ResponseCommon);
1387 Записывает в Response->bSucceeded значение true
```

<a id="sym-1503041"></a>

## FCurlHttpResponse::FCurlHttpResponse

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1392 · function

```
FCurlHttpResponse::FCurlHttpResponse(const FCurlHttpRequest & InRequest)
```

AST · строки 1392–1397

```
1393 Инициализирует — : FHttpResponseCommon(InRequest) , ContentLength(0) , bSucceeded(0)
1396 Пустое тело функции.
```

<a id="sym-1503042"></a>

## FCurlHttpResponse::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1399 · function

```
TArray<FString> FCurlHttpResponse::GetAllHeaders() const
```

AST · строки 1399–1415

```
1401 Объявляет — TArray<FString> Result;
1402 Если (!bIsReady)
1404   Вызывает UE_LOGF(LogHttp, Warning, "Can't get cached headers. Response still processing. %ls", *GetURL())
1406 Иначе
1408   Вызывает Result.Reserve(Headers.Num())
1409   Перебор — for (const TPair<FString, FString>& It : Headers)
1411     Вызывает Result.Emplace(FCurlHttpRequest::CombineHeaderKeyValue(It.Key, It.Value))
1414 Возвращает Result
```

<a id="sym-1503043"></a>

## FCurlHttpResponse::GetContentType

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1417 · function

```
FString FCurlHttpResponse::GetContentType() const
```

AST · строки 1417–1420

```
1419 Возвращает GetHeader(TEXT("Content-Type"))
```

<a id="sym-1503044"></a>

## FCurlHttpResponse::GetContentLength

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 1422 · function

```
uint64 FCurlHttpResponse::GetContentLength() const
```

AST · строки 1422–1425

```
1424 Возвращает ContentLength
```

<a id="sym-1503045"></a>

## FCurlHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 49 · prototype

```
TArray<FString> FCurlHttpRequest::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502997)

Комментарий исходника

```
~ Begin IHttpBase Interface
```

<a id="sym-1503046"></a>

## FCurlHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 50 · prototype

```
FString FCurlHttpRequest::GetContentType() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502998)

<a id="sym-1503047"></a>

## FCurlHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 51 · prototype

```
uint64 FCurlHttpRequest::GetContentLength() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502999)

<a id="sym-1503048"></a>

## FCurlHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 52 · prototype

```
const TArray<uint8> & FCurlHttpRequest::GetContent() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1503000)

<a id="sym-1503049"></a>

## FCurlHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 56 · prototype

```
FString FCurlHttpRequest::GetVerb() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503009)

Комментарий исходника

```
~ Begin IHttpRequest Interface
```

<a id="sym-1503050"></a>

## FCurlHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 57 · prototype

```
void FCurlHttpRequest::SetVerb(const FString & InVerb)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503001)

<a id="sym-1503051"></a>

## FCurlHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 58 · prototype

```
void FCurlHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503002)

<a id="sym-1503052"></a>

## FCurlHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 59 · prototype

```
void FCurlHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503003)

<a id="sym-1503053"></a>

## FCurlHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 60 · prototype

```
void FCurlHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503004)

<a id="sym-1503054"></a>

## FCurlHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 61 · prototype

```
void FCurlHttpRequest::SetContentAsString(const FString & ContentString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503005)

<a id="sym-1503055"></a>

## FCurlHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 62 · prototype

```
bool FCurlHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503006)

<a id="sym-1503056"></a>

## FCurlHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 63 · prototype

```
bool FCurlHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503007)

<a id="sym-1503057"></a>

## FCurlHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 64 · prototype

```
void FCurlHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503008)

<a id="sym-1503058"></a>

## FCurlHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 65 · prototype

```
bool FCurlHttpRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503027)

<a id="sym-1503059"></a>

## FCurlHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 66 · prototype

```
void FCurlHttpRequest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503032)

<a id="sym-1503060"></a>

## FCurlHttpRequest::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 70 · prototype

```
bool FCurlHttpRequest::StartThreadedRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503022)

Комментарий исходника

```
~ Begin IHttpRequestThreaded Interface
```

<a id="sym-1503061"></a>

## FCurlHttpRequest::FinishRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 71 · prototype

```
void FCurlHttpRequest::FinishRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503036)

<a id="sym-1503062"></a>

## FCurlHttpRequest::IsThreadedRequestComplete

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 72 · prototype

```
bool FCurlHttpRequest::IsThreadedRequestComplete()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503029)

<a id="sym-1503063"></a>

## FCurlHttpRequest::TickThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 73 · prototype

```
void FCurlHttpRequest::TickThreadedRequest(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503030)

<a id="sym-1503064"></a>

## FCurlHttpRequest::CleanupRequestHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 79 · prototype

```
void FCurlHttpRequest::CleanupRequestHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503026)

Комментарий исходника

```
Perform the http-thread cleanup of the request
```

<a id="sym-1503065"></a>

## FCurlHttpRequest::GetEasyHandle

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 86 · function

```
CURL * FCurlHttpRequest::GetEasyHandle() const
```

AST · строки 86–89

```
88 Возвращает EasyHandle
```

<a id="sym-1503066"></a>

## FCurlHttpRequest::MarkAsCompleted

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 99 · prototype

```
void FCurlHttpRequest::MarkAsCompleted(CURLcode InCurlCompletionResult)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503035)

Комментарий исходника

```
Marks request as completed (set by HTTP manager).

Note that this method is intended to be lightweight,
more processing will be done in Tick()

@param CurlCompletionResult Operation result code as returned by libcurl
```

<a id="sym-1503067"></a>

## FCurlHttpRequest::SetAddToCurlMultiResult

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 104 · function

```
void FCurlHttpRequest::SetAddToCurlMultiResult(CURLMcode Result)
```

Выполняет присваивание CurlAddToMultiResult из Result. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в CurlAddToMultiResult значение Result
```

<a id="sym-1503068"></a>

## FCurlHttpRequest::FCurlHttpRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 112 · prototype

```
FCurlHttpRequest::FCurlHttpRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502991)

Комментарий исходника

```
Constructor
```

<a id="sym-1503069"></a>

## FCurlHttpRequest::~FCurlHttpRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 117 · prototype

```
FCurlHttpRequest::~FCurlHttpRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502992)

Комментарий исходника

```
Destructor. Clean up any connection/request handles
```

<a id="sym-1503070"></a>

## FCurlHttpRequest::SetupRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 125 · prototype

```
bool FCurlHttpRequest::SetupRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503021)

Комментарий исходника

```
Perform the game-thread setup of the request

@return true if the request was successfully setup
```

<a id="sym-1503071"></a>

## FCurlHttpRequest::InitEasyHandle

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 135 · prototype

```
bool FCurlHttpRequest::InitEasyHandle()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502993)

Комментарий исходника

```
Initialize the curl easy handle and apply all static options.
Called either from the constructor (legacy path) or SetupRequest (deferred path).

@return true if the handle was successfully created
```

<a id="sym-1503072"></a>

## FCurlHttpRequest::DestroyEasyHandle

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 141 · prototype

```
void FCurlHttpRequest::DestroyEasyHandle()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502995)

Комментарий исходника

```
Destroy the curl easy handle and free the header list.
Called either from the destructor (legacy path) or CleanupRequest (deferred path).
```

<a id="sym-1503073"></a>

## FCurlHttpRequest::StaticUploadCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 152 · prototype

```
size_t FCurlHttpRequest::StaticUploadCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503010)

Комментарий исходника

```
Static callback to be used as read function (CURLOPT_READFUNCTION), will dispatch the call to proper instance

@param Ptr buffer to copy data to (allocated and managed by libcurl)
@param SizeInBlocks size of above buffer, in 'blocks'
@param BlockSizeInBytes size of a single block
@param UserData data we associated with request (will be a pointer to FCurlHttpRequest instance)
@return number of bytes actually written to buffer, or CURL_READFUNC_ABORT to abort the operation
```

<a id="sym-1503074"></a>

## FCurlHttpRequest::UploadCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 162 · prototype

```
size_t FCurlHttpRequest::UploadCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503017)

Комментарий исходника

```
Method called when libcurl wants us to supply more data (see CURLOPT_READFUNCTION)

@param Ptr buffer to copy data to (allocated and managed by libcurl)
@param SizeInBlocks size of above buffer, in 'blocks'
@param BlockSizeInBytes size of a single block
@return number of bytes actually written to buffer, or CURL_READFUNC_ABORT to abort the operation
```

<a id="sym-1503075"></a>

## FCurlHttpRequest::StaticSeekCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 172 · prototype

```
int FCurlHttpRequest::StaticSeekCallback(void * UserData,curl_off_t Offset,int Origin)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503011)

Комментарий исходника

```
Static callback to be used as seek function (CURLOPT_SEEKFUNCTION), will dispatch the call to proper instance

@param UserData data we associated with request (will be a pointer to FCurlHttpRequest instance)
@param Offset offset from Origin to seek to
@param Origin where to seek to. Can be SEEK_SET, SEEK_CUR, or SEEK_END
@return CURL_SEEKFUNC_OK if the seek was successful, CURL_SEEKFUNC_FAIL if the request should be failed due to inability to seek, or CURL_SEEKFUNC_CANTSEEK to allow curl to try to workaround the inability to seek
```

<a id="sym-1503076"></a>

## FCurlHttpRequest::SeekCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 181 · prototype

```
int FCurlHttpRequest::SeekCallback(curl_off_t Offset,int Origin)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503018)

Комментарий исходника

```
Method called when libcurl wants us to seek to a position in the stream (see CURLOPT_SEEKFUNCTION)

@param Offset offset from Origin to seek to
@param Origin where to seek to. Can be SEEK_SET, SEEK_CUR, or SEEK_END
@return CURL_SEEKFUNC_OK if the seek was successful, CURL_SEEKFUNC_FAIL if the request should be failed due to inability to seek, or CURL_SEEKFUNC_CANTSEEK to allow curl to try to workaround the inability to seek
```

<a id="sym-1503077"></a>

## FCurlHttpRequest::StaticReceiveResponseHeaderCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 192 · prototype

```
size_t FCurlHttpRequest::StaticReceiveResponseHeaderCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503012)

Комментарий исходника

```
Static callback to be used as header function (CURLOPT_HEADERFUNCTION), will dispatch the call to proper instance

@param Ptr buffer to copy data to (allocated and managed by libcurl)
@param SizeInBlocks size of above buffer, in 'blocks'
@param BlockSizeInBytes size of a single block
@param UserData data we associated with request (will be a pointer to FCurlHttpRequest instance)
@return number of bytes actually processed, error is triggered if it does not match number of bytes passed
```

<a id="sym-1503078"></a>

## FCurlHttpRequest::ReceiveResponseHeaderCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 204 · prototype

```
size_t FCurlHttpRequest::ReceiveResponseHeaderCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503015)

Комментарий исходника

```
Method called when libcurl wants us to receive response header (see CURLOPT_HEADERFUNCTION). Headers will be passed
line by line (i.e. this callback will be called with a full line), not necessarily zero-terminated. This callback will
be also passed any intermediate headers, not only final response's ones.

@param Ptr buffer to copy data to (allocated and managed by libcurl)
@param SizeInBlocks size of above buffer, in 'blocks'
@param BlockSizeInBytes size of a single block
@return number of bytes actually processed, error is triggered if it does not match number of bytes passed
```

<a id="sym-1503079"></a>

## FCurlHttpRequest::StaticReceiveResponseBodyCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 215 · prototype

```
size_t FCurlHttpRequest::StaticReceiveResponseBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes,void * UserData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503013)

Комментарий исходника

```
Static callback to be used as write function (CURLOPT_WRITEFUNCTION), will dispatch the call to proper instance

@param Ptr buffer to copy data to (allocated and managed by libcurl)
@param SizeInBlocks size of above buffer, in 'blocks'
@param BlockSizeInBytes size of a single block
@param UserData data we associated with request (will be a pointer to FCurlHttpRequest instance)
@return number of bytes actually processed, error is triggered if it does not match number of bytes passed
```

<a id="sym-1503080"></a>

## FCurlHttpRequest::ReceiveResponseBodyCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 225 · prototype

```
size_t FCurlHttpRequest::ReceiveResponseBodyCallback(void * Ptr,size_t SizeInBlocks,size_t BlockSizeInBytes)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503016)

Комментарий исходника

```
Method called when libcurl wants us to receive response body (see CURLOPT_WRITEFUNCTION)

@param Ptr buffer to copy data to (allocated and managed by libcurl)
@param SizeInBlocks size of above buffer, in 'blocks'
@param BlockSizeInBytes size of a single block
@return number of bytes actually processed, error is triggered if it does not match number of bytes passed
```

<a id="sym-1503081"></a>

## FCurlHttpRequest::StaticDebugCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 237 · prototype

```
size_t FCurlHttpRequest::StaticDebugCallback(CURL * Handle,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize,void * UserData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503014)

Комментарий исходника

```
Static callback to be used as debug function (CURLOPT_DEBUGFUNCTION), will dispatch the call to proper instance

@param Handle handle to which the debug information applies
@param DebugInfoType type of information (CURLINFO_*) 
@param DebugInfo debug information itself (may NOT be text, may NOT be zero-terminated)
@param DebugInfoSize exact size of debug information
@param UserData data we associated with request (will be a pointer to FCurlHttpRequest instance)
@return must return 0
```

<a id="sym-1503082"></a>

## FCurlHttpRequest::DebugCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 248 · prototype

```
size_t FCurlHttpRequest::DebugCallback(CURL * Handle,curl_infotype DebugInfoType,char * DebugInfo,size_t DebugInfoSize)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503019)

Комментарий исходника

```
Method called with debug information about libcurl activities (see CURLOPT_DEBUGFUNCTION)

@param Handle handle to which the debug information applies
@param DebugInfoType type of information (CURLINFO_*) 
@param DebugInfo debug information itself (may NOT be text, may NOT be zero-terminated)
@param DebugInfoSize exact size of debug information
@return must return 0
```

<a id="sym-1503083"></a>

## FCurlHttpRequest::AbortRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 250 · prototype

```
void FCurlHttpRequest::AbortRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503031)

<a id="sym-1503084"></a>

## FCurlHttpRequest::CheckProgressDelegate

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 255 · prototype

```
void FCurlHttpRequest::CheckProgressDelegate()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503033)

Комментарий исходника

```
Trigger the request progress delegate if progress has changed
```

<a id="sym-1503085"></a>

## FCurlHttpRequest::BroadcastNewlyReceivedHeaders

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 258 · prototype

```
void FCurlHttpRequest::BroadcastNewlyReceivedHeaders()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503034)

Комментарий исходника

```
Broadcast newly received headers
```

<a id="sym-1503086"></a>

## FCurlHttpRequest::CombineHeaderKeyValue

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 261 · prototype

```
FString FCurlHttpRequest::CombineHeaderKeyValue(const FString & HeaderKey,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502996)

Комментарий исходника

```
Combine a header's key/value in the format "Key: Value"
```

<a id="sym-1503087"></a>

## FCurlHttpRequest::CleanupRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 263 · prototype

```
void FCurlHttpRequest::CleanupRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503038)

<a id="sym-1503088"></a>

## FCurlHttpRequest::OnAnyActivityOccur

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 265 · prototype

```
void FCurlHttpRequest::OnAnyActivityOccur(FStringView Reason)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503020)

<a id="sym-1503089"></a>

## FCurlHttpRequest::ClearInCaseOfRetry

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 267 · prototype

```
void FCurlHttpRequest::ClearInCaseOfRetry()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503028)

<a id="sym-1503090"></a>

## FCurlHttpRequest::CreateResponse

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 269 · prototype

```
FHttpResponsePtr FCurlHttpRequest::CreateResponse()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503039)

<a id="sym-1503091"></a>

## FCurlHttpRequest::MockResponseData

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 270 · prototype

```
void FCurlHttpRequest::MockResponseData()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503040)

<a id="sym-1503092"></a>

## FCurlHttpRequest::SetupOptionUnixSocketPath

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 272 · prototype

```
void FCurlHttpRequest::SetupOptionUnixSocketPath()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503023)

<a id="sym-1503093"></a>

## FCurlHttpRequest::SetupOptionHttpVersion

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 273 · prototype

```
void FCurlHttpRequest::SetupOptionHttpVersion()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503024)

<a id="sym-1503094"></a>

## FCurlHttpRequest::SetupOptionEnableCookies

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 274 · prototype

```
void FCurlHttpRequest::SetupOptionEnableCookies()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503025)

<a id="sym-1503095"></a>

## FCurlHttpRequest::LogCurlErrors

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 276 · prototype

```
void FCurlHttpRequest::LogCurlErrors()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503037)

<a id="sym-1503096"></a>

## FCurlHttpResponse::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 330 · prototype

```
TArray<FString> FCurlHttpResponse::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503042)

Комментарий исходника

```
~ Begin IHttpBase Interface
```

<a id="sym-1503097"></a>

## FCurlHttpResponse::GetContentType

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 331 · prototype

```
FString FCurlHttpResponse::GetContentType() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503043)

<a id="sym-1503098"></a>

## FCurlHttpResponse::GetContentLength

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 332 · prototype

```
uint64 FCurlHttpResponse::GetContentLength() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503044)

<a id="sym-1503099"></a>

## FCurlHttpResponse::FCurlHttpResponse

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.h, строка 340 · prototype

```
FCurlHttpResponse::FCurlHttpResponse(const FCurlHttpRequest & InRequest)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503041)

Комментарий исходника

```
Constructor

@param InRequest - original request that created this response
```

<a id="sym-1503100"></a>

## CurlPrivate::UECurlAssertHandler

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 51 · function

```
void CurlPrivate::UECurlAssertHandler(const char * InExpr,const char * InFile,int32 InLine)
```

Передаёт управление UE_LOGF с аргументами LogHttp, Error, "CURL ASSERTION FAILED: %s at %s:%d", InExpr, InFile, InLine. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает UE_LOGF(LogHttp, Error, "CURL ASSERTION FAILED: %s at %s:%d", InExpr, InFile, InLine)
```

<a id="sym-1503101"></a>

## CurlPrivate::InitCurlAssertHandler

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 56 · function

```
void CurlPrivate::InitCurlAssertHandler()
```

AST · строки 56–59

```
58 Записывает в curl_global_assert_handler значение &UECurlAssertHandler
```

<a id="sym-1503102"></a>

## UE::Curl::SetMaxHostConnections

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 107 · function

```
void UE::Curl::SetMaxHostConnections(int32 InMaxHostConnections)
```

AST · строки 107–128

```
109 Если (!FCurlHttpManager::IsInit())
111   Вызывает UE_LOGF(LogHttp, Warning, "SetMaxHostConnections: curl not initialized, cannot change limit")
112   Завершает вызов без значения
116 Объявляет — const int32 EffectiveMaxHostConnections = FMath::Max(InMaxHostConnections, 0);
118 Объявляет — const CURLMcode SetOptResult = curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_MAX_HOST_CONNECTIONS, static_cast<long>(EffectiveMaxHostConnections));
119 Если (SetOptResult != CURLM_OK)
121   Объявляет — FUTF8ToTCHAR Converter(curl_multi_strerror(SetOptResult));
122   Вызывает UE_LOGF(LogHttp, Warning, "SetMaxHostConnections: Failed to set to %d, error %d ('%ls')", EffectiveMaxHostConnections, (int32)SetOptResult, Converter.Get())
123   Завершает вызов без значения
126 Вызывает UE_LOGF(LogHttp, Log, "SetMaxHostConnections: Changed from %d to %d", FCurlHttpManager::CurlRequestOptions.MaxHostConnections, EffectiveMaxHostConnections)
127 Записывает в FCurlHttpManager::CurlRequestOptions.MaxHostConnections значение EffectiveMaxHostConnections
```

<a id="sym-1503103"></a>

## UE::Curl::SetMaxConnects

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 131 · function

```
void UE::Curl::SetMaxConnects()
```

AST · строки 131–147

```
133 Если (!FCurlHttpManager::IsInit())
135   Завершает вызов без значения
138 Объявляет — const bool bReuseEnabled = CVarHttpReuseConnectionEnabled.GetValueOnAnyThread();
139 Объявляет — const long MaxConnects = static_cast<long>(bReuseEnabled ? CVarHttpCurlMaxIdleConnections.GetValueOnAnyThread() : 0);
141 Объявляет — const CURLMcode SetOptResult = curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_MAXCONNECTS, MaxConnects);
142 Если (SetOptResult != CURLM_OK)
144   Объявляет — FUTF8ToTCHAR Converter(curl_multi_strerror(SetOptResult));
145   Вызывает UE_LOGF(LogHttp, Warning, "SetMaxConnects: Failed to set to %ld, error %d ('%ls')", MaxConnects, (int32)SetOptResult, Converter.Get())
```

<a id="sym-1503104"></a>

## FCurlHttpManager::IsInit

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 151 · function

```
bool FCurlHttpManager::IsInit()
```

Результат определяет оператор != для левого операнда GMultiHandle и правого операнда nullptr.

AST · строки 151–154

```
153 Возвращает GMultiHandle != nullptr
```

<a id="sym-1503105"></a>

## FCurlHttpManager::InitCurl

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 156 · function

```
void FCurlHttpManager::InitCurl()
```

AST · строки 156–378

```
158 Если (IsInit())
160   Вызывает UE_LOGF(LogInit, Warning, "Already initialized multi handle")
161   Завершает вызов без значения
164 Ветка препроцессора — #if !defined(LIBCURL_PLATFORM_NO_DEBUG_MODE) && defined(LIBCURL_EXTERNAL_ASSERT_HANDLER)
165   Вызывает CurlPrivate::InitCurlAssertHandler()
168 Ветка препроцессора — #if WITH_SSL
170   Объявляет — FSslModule& SslModule = FModuleManager::LoadModuleChecked<FSslModule>("SSL");
173 Объявляет — CURLcode InitResult = (CURLcode) UE::Curl::ConditionalInitialize(UE::Curl::InitializeData);
174 Если (InitResult == 0)
176   Объявляет — curl_version_info_data * VersionInfo = curl_version_info(CURLVERSION_NOW);
177   Если (VersionInfo)
179     Вызывает UE_LOGF(LogInit, Log, "Using libcurl %ls", ANSI_TO_TCHAR(VersionInfo->version))
180     Вызывает UE_LOGF(LogInit, Log, " - built for %ls", ANSI_TO_TCHAR(VersionInfo->host))
182     Если (VersionInfo->features & CURL_VERSION_SSL)
184       Вызывает UE_LOGF(LogInit, Log, " - supports SSL with %ls", ANSI_TO_TCHAR(VersionInfo->ssl_version))
186     Иначе
189       Вызывает UE_LOGF(LogInit, Log, " - NO SSL SUPPORT!")
192     Если (VersionInfo->features & CURL_VERSION_LIBZ)
194       Вызывает UE_LOGF(LogInit, Log, " - supports HTTP deflate (compression) using libz %ls", ANSI_TO_TCHAR(VersionInfo->libz_version))
197     Вызывает UE_LOGF(LogInit, Log, " - other features:")
199     Операция — #define PrintCurlFeature(Feature) \ if (VersionInfo->features & Feature) \ { \ UE_LOGF(LogInit, Log, "     %ls", TEXT(#Feature)); \ }
205     Вызывает PrintCurlFeature(CURL_VERSION_SSL)
206     Вызывает PrintCurlFeature(CURL_VERSION_LIBZ)
208     Вызывает PrintCurlFeature(CURL_VERSION_DEBUG)
209     Вызывает PrintCurlFeature(CURL_VERSION_IPV6)
210     Вызывает PrintCurlFeature(CURL_VERSION_ASYNCHDNS)
211     Вызывает PrintCurlFeature(CURL_VERSION_LARGEFILE)
212     Вызывает PrintCurlFeature(CURL_VERSION_IDN)
213     Вызывает PrintCurlFeature(CURL_VERSION_CONV)
214     Вызывает PrintCurlFeature(CURL_VERSION_TLSAUTH_SRP)
215     Вызывает PrintCurlFeature(CURL_VERSION_HTTP2)
216     Операция — #undef PrintCurlFeature
219   Записывает в GMultiHandle значение curl_multi_init()
220   Если (NULL == GMultiHandle)
222     Вызывает UE_LOGF(LogInit, Fatal, "Could not initialize create libcurl multi handle! HTTP transfers will not function properly.")
225   Ветка препроцессора — #if !WITH_CURL_XCURL
226     Объявляет — int32 MaxTotalConnections = 0;
228     Если (GConfig->GetInt(TEXT("HTTP.Curl"), TEXT("MaxTotalConnections"), MaxTotalConnections, GEngineIni) && MaxTotalConnections > 0)
231       Вызывает CVarHttpCurlMaxTotalConnections.AsVariable()->Set(MaxTotalConnections, ECVF_SetByGameSetting)
234     Объявляет — CURLMcode SetOptResult = curl_multi_setopt(GMultiHandle, CURLMOPT_MAX_TOTAL_CONNECTIONS, static_cast<long>(CVarHttpCurlMaxTotalConnections.GetValueOnAnyThread()));
235     Если (SetOptResult != CURLM_OK)
237       Вызывает UE_LOGF(LogInit, Warning, "Failed to set libcurl max total connections options (%d), error %d ('%ls')", CVarHttpCurlMaxTotalConnections.GetValueOnAnyThread(), static_cast<int32>(SetOptResult), StringCast<TCHAR>(curl_multi_strerror(SetOptResult)).Get())
242     Объявляет — bool bCurlReuseConnectionEnabledFromConfig = true;
243     Если (GConfig->GetBool(TEXT("http"), TEXT("CurlReuseConnectionEnabled"), bCurlReuseConnectionEnabledFromConfig, GEngineIni))
246       Вызывает CVarHttpReuseConnectionEnabled.AsVariable()->Set(bCurlReuseConnectionEnabledFromConfig, ECVF_SetByGameSetting)
250     Объявляет — int32 MaxIdleConnections = 0;
251     Если (GConfig->GetInt(TEXT("HTTP.Curl"), TEXT("MaxConnects"), MaxIdleConnections, GEngineIni) && MaxIdleConnections >= 0)
254       Вызывает CVarHttpCurlMaxIdleConnections.AsVariable()->Set(MaxIdleConnections, ECVF_SetByGameSetting)
257     Вызывает UE::Curl::SetMaxConnects()
259     Записывает в GShareHandle значение curl_share_init()
260     Если (NULL != GShareHandle)
262       Вызывает curl_share_setopt(GShareHandle, CURLSHOPT_SHARE, CURL_LOCK_DATA_COOKIE)
263       Вызывает curl_share_setopt(GShareHandle, CURLSHOPT_SHARE, CURL_LOCK_DATA_DNS)
264       Вызывает curl_share_setopt(GShareHandle, CURLSHOPT_SHARE, CURL_LOCK_DATA_SSL_SESSION)
266     Иначе
268       Вызывает UE_LOGF(LogInit, Fatal, "Could not initialize libcurl share handle!")
272 Иначе
274   Вызывает UE_LOGF(LogInit, Fatal, "Could not initialize libcurl (result=%d), HTTP transfers will not function properly.", (int32)InitResult)
277 Ветка препроцессора — #if WITH_SSL
279   Записывает в CurlRequestOptions.bVerifyPeer значение SslModule.GetCertificateManager().HasCertificatesAvailable()
282 Объявляет — bool bVerifyPeer = true;
283 Ветка препроцессора — #if DISABLE_UNVERIFIED_CERTIFICATE_LOADING
284   Записывает в CurlRequestOptions.bVerifyPeer значение bVerifyPeer
285   Ветка препроцессора — #else
286     Если (GConfig->GetBool(TEXT("/Script/Engine.NetworkSettings"), TEXT("n.VerifyPeer"), bVerifyPeer, GEngineIni))
288       Записывает в CurlRequestOptions.bVerifyPeer значение bVerifyPeer
292 Объявляет — bool bAcceptCompressedContent = true;
293 Если (GConfig->GetBool(TEXT("HTTP"), TEXT("AcceptCompressedContent"), bAcceptCompressedContent, GEngineIni))
295   Записывает в CurlRequestOptions.bAcceptCompressedContent значение bAcceptCompressedContent
298 Объявляет — int32 ConfigBufferSize = 0;
299 Если (GConfig->GetInt(TEXT("HTTP.Curl"), TEXT("BufferSize"), ConfigBufferSize, GEngineIni) && ConfigBufferSize > 0)
301   Записывает в CurlRequestOptions.BufferSize значение ConfigBufferSize
304 Вызывает GConfig->GetBool(TEXT("HTTP.Curl"), TEXT("bAllowSeekFunction"), CurlRequestOptions.bAllowSeekFunction, GEngineIni)
308 Объявляет — const int32 ConfigMaxHostConnections = FHttpModule::Get().GetHttpMaxConnectionsPerServer();
309 Если (ConfigMaxHostConnections > 0)
311   Вызывает CVarHttpCurlMaxHostConnections.AsVariable()->Set(ConfigMaxHostConnections, ECVF_SetByGameSetting)
313 Записывает в CurlRequestOptions.MaxHostConnections значение FMath::Max(CVarHttpCurlMaxHostConnections.GetValueOnAnyThread(), 0)
315 Если (CurlRequestOptions.MaxHostConnections > 0)
317   Объявляет — const CURLMcode SetOptResult = curl_multi_setopt(GMultiHandle, CURLMOPT_MAX_HOST_CONNECTIONS, static_cast<long>(CurlRequestOptions.MaxHostConnections));
318   Если (SetOptResult != CURLM_OK)
320     Объявляет — FUTF8ToTCHAR Converter(curl_multi_strerror(SetOptResult));
321     Вызывает UE_LOGF(LogInit, Warning, "Failed to set max host connections options (%d), error %d ('%ls')", CurlRequestOptions.MaxHostConnections, (int32)SetOptResult, Converter.Get())
323     Записывает в CurlRequestOptions.MaxHostConnections значение 0
326 Иначе
328   Записывает в CurlRequestOptions.MaxHostConnections значение 0
332 Объявляет — TCHAR Home[256] = TEXT("");
333 Если (FParse::Value(FCommandLine::Get(), TEXT("MULTIHOMEHTTP="), Home, UE_ARRAY_COUNT(Home)))
335   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
336   Если (SocketSubsystem && SocketSubsystem->GetAddressFromString(Home).IsValid())
338     Записывает в CurlRequestOptions.LocalHostAddr значение FString(Home)
343 Вызывает CurlRequestOptions.Log()
348 Вызывает CVarHttpCurlMaxHostConnections.AsVariable()->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda([](IConsoleVariable* Variable) { const int32 NewValue = Variable->GetInt(); FHttpModule::Get().GetHttpManager().AddHttpThreadTask([NewValue]() { UE::Curl::SetMaxHostConnections(NewValue); }); }) )
359 Вызывает CVarHttpReuseConnectionEnabled.AsVariable()->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda([](IConsoleVariable*) { FHttpModule::Get().GetHttpManager().AddHttpThreadTask([]() { UE::Curl::SetMaxConnects(); }); }) )
369 Вызывает CVarHttpCurlMaxIdleConnections.AsVariable()->SetOnChangedCallback( FConsoleVariableDelegate::CreateLambda([](IConsoleVariable*) { FHttpModule::Get().GetHttpManager().AddHttpThreadTask([]() { UE::Curl::SetMaxConnects(); }); }) )
```

<a id="sym-1503106"></a>

## FCurlHttpManager::InitCurl::__anone1ef15ec0102

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 350 · function

```
FCurlHttpManager::InitCurl::__anone1ef15ec0102(IConsoleVariable* Variable)
```

Лямбда AST · строки 350–356

```
349 Захват лямбды — []
351 Объявляет — const int32 NewValue = Variable->GetInt();
352 Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([NewValue]() { UE::Curl::SetMaxHostConnections(NewValue); })
```

<a id="sym-1503107"></a>

## FCurlHttpManager::InitCurl::__anone1ef15ec0102::__anone1ef15ec0202

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 353 · function

```
FCurlHttpManager::InitCurl::__anone1ef15ec0102::__anone1ef15ec0202()
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [NewValue]
354 Вызывает UE::Curl::SetMaxHostConnections(NewValue)
```

<a id="sym-1503108"></a>

## FCurlHttpManager::InitCurl::__anone1ef15ec0302

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 361 · function

```
FCurlHttpManager::InitCurl::__anone1ef15ec0302(IConsoleVariable*)
```

Лямбда AST · строки 361–366

```
360 Захват лямбды — []
362 Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([]() { UE::Curl::SetMaxConnects(); })
```

<a id="sym-1503109"></a>

## FCurlHttpManager::InitCurl::__anone1ef15ec0302::__anone1ef15ec0402

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 363 · function

```
FCurlHttpManager::InitCurl::__anone1ef15ec0302::__anone1ef15ec0402()
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Вызывает UE::Curl::SetMaxConnects()
```

<a id="sym-1503110"></a>

## FCurlHttpManager::InitCurl::__anone1ef15ec0502

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 371 · function

```
FCurlHttpManager::InitCurl::__anone1ef15ec0502(IConsoleVariable*)
```

Лямбда AST · строки 371–376

```
370 Захват лямбды — []
372 Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([]() { UE::Curl::SetMaxConnects(); })
```

<a id="sym-1503111"></a>

## FCurlHttpManager::InitCurl::__anone1ef15ec0502::__anone1ef15ec0602

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 373 · function

```
FCurlHttpManager::InitCurl::__anone1ef15ec0502::__anone1ef15ec0602()
```

Лямбда AST · строки 373–375

```
372 Захват лямбды — []
374 Вызывает UE::Curl::SetMaxConnects()
```

<a id="sym-1503112"></a>

## FCurlHttpManager::FCurlRequestOptions::Log

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 380 · function

```
void FCurlHttpManager::FCurlRequestOptions::Log()
```

Границы Ctags · строки 380–412

```
382 Вызывает UE_LOGF(LogInit, Log, " CurlRequestOptions (configurable via config and command line):")
383 Вызывает UE_LOGF(LogInit, Log, " - bVerifyPeer = %ls  - Libcurl will %lsverify peer certificate", bVerifyPeer ? TEXT("true") : TEXT("false"), bVerifyPeer ? TEXT("") : TEXT("NOT ") )
388 Объявляет — const FString& ProxyAddress = FHttpModule::Get().GetProxyAddress();
389 Объявляет — const bool bUseHttpProxy = !ProxyAddress.IsEmpty();
390 Вызывает UE_LOGF(LogInit, Log, " - bUseHttpProxy = %ls  - Libcurl will %lsuse HTTP proxy", bUseHttpProxy ? TEXT("true") : TEXT("false"), bUseHttpProxy ? TEXT("") : TEXT("NOT ") )
394 Если (bUseHttpProxy)
396   Вызывает UE_LOGF(LogInit, Log, " - HttpProxyAddress = '%ls'", *ProxyAddress)
399 Вызывает UE_LOGF(LogInit, Log, " - CVarHttpReuseConnectionEnabled = %ls  - Libcurl will %lsreuse connections", CVarHttpReuseConnectionEnabled.GetValueOnAnyThread() ? TEXT("true") : TEXT("false"), CVarHttpReuseConnectionEnabled.GetValueOnAnyThread() ? TEXT("") : TEXT("NOT ") )
404 Вызывает UE_LOGF(LogInit, Log, " - MaxHostConnections = %d  - Libcurl will %lslimit the number of connections to a host", MaxHostConnections, (MaxHostConnections == 0) ? TEXT("NOT ") : TEXT("") )
409 Вызывает UE_LOGF(LogInit, Log, " - LocalHostAddr = %ls", LocalHostAddr.IsEmpty() ? TEXT("Default") : *LocalHostAddr)
411 Вызывает UE_LOGF(LogInit, Log, " - BufferSize = %d", CurlRequestOptions.BufferSize)
```

<a id="sym-1503113"></a>

## FCurlHttpManager::ShutdownCurl

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 415 · function

```
void FCurlHttpManager::ShutdownCurl()
```

AST · строки 415–438

```
417 Ветка препроцессора — #if !WITH_CURL_XCURL
418   Если (GShareHandle != nullptr)
420     Объявляет — CURLSHcode ShareCleanupCode = curl_share_cleanup(GShareHandle);
421     Вызывает UE_CLOGF(ShareCleanupCode != CURLSHE_OK, LogHttp, Warning, "curl_share_cleanup failed. ReturnValue=[%d]", static_cast<int32>(ShareCleanupCode))
422     Записывает в GShareHandle значение nullptr
426 Вызывает CVarHttpCurlMaxHostConnections.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate())
427 Вызывает CVarHttpReuseConnectionEnabled.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate())
428 Вызывает CVarHttpCurlMaxIdleConnections.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate())
430 Если (GMultiHandle != nullptr)
432   Объявляет — CURLMcode MutliCleanupCode = curl_multi_cleanup(GMultiHandle);
433   Вызывает UE_CLOGF(MutliCleanupCode != CURLM_OK, LogHttp, Warning, "curl_multi_cleanup failed. ReturnValue=[%d]", static_cast<int32>(MutliCleanupCode))
434   Записывает в GMultiHandle значение nullptr
437 Вызывает UE::Curl::ConditionalShutdown(UE::Curl::InitializeData)
```

<a id="sym-1503114"></a>

## FCurlHttpManager::OnBeforeFork

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 440 · function

```
void FCurlHttpManager::OnBeforeFork()
```

AST · строки 440–446

```
442 Вызывает FHttpManager::OnBeforeFork()
444 Вызывает Thread->StopThread()
445 Вызывает ShutdownCurl()
```

<a id="sym-1503115"></a>

## FCurlHttpManager::OnAfterFork

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 448 · function

```
void FCurlHttpManager::OnAfterFork()
```

AST · строки 448–459

```
450 Вызывает InitCurl()
452 Если (FForkProcessHelper::IsForkedChildProcess() == false || FForkProcessHelper::SupportsMultithreadingPostFork() == false)
455   Вызывает Thread->StartThread()
458 Вызывает FHttpManager::OnAfterFork()
```

<a id="sym-1503116"></a>

## FCurlHttpManager::OnEndFramePostFork

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 461 · function

```
void FCurlHttpManager::OnEndFramePostFork()
```

AST · строки 461–471

```
463 Если (FForkProcessHelper::SupportsMultithreadingPostFork())
466   Вызывает check(FForkProcessHelper::IsForkedMultithreadInstance())
467   Вызывает Thread->StartThread()
470 Вызывает FHttpManager::OnEndFramePostFork()
```

<a id="sym-1503117"></a>

## FCurlHttpManager::UpdateConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 473 · function

```
void FCurlHttpManager::UpdateConfigs()
```

AST · строки 473–513

```
476 Вызывает FHttpManager::UpdateConfigs()
479 Объявляет — bool bAcceptCompressedContent = true;
480 Если (GConfig->GetBool(TEXT("HTTP"), TEXT("AcceptCompressedContent"), bAcceptCompressedContent, GEngineIni))
482   Если (CurlRequestOptions.bAcceptCompressedContent != bAcceptCompressedContent)
484     Вызывает UE_LOGF(LogHttp, Log, "AcceptCompressedContent changed from %ls to %ls", *LexToString(CurlRequestOptions.bAcceptCompressedContent), *LexToString(bAcceptCompressedContent))
485     Записывает в CurlRequestOptions.bAcceptCompressedContent значение bAcceptCompressedContent
491 Объявляет — int32 ConfigBufferSize = 0;
492 Если (GConfig->GetInt(TEXT("HTTP.Curl"), TEXT("BufferSize"), ConfigBufferSize, GEngineIni) && ConfigBufferSize > 0)
494   Если (CurlRequestOptions.BufferSize != ConfigBufferSize)
496     Вызывает UE_LOGF(LogHttp, Log, "BufferSize changed from %d to %d", CurlRequestOptions.BufferSize, ConfigBufferSize)
497     Записывает в CurlRequestOptions.BufferSize значение ConfigBufferSize
503 Объявляет — bool bConfigAllowSeekFunction = false;
504 Если (GConfig->GetBool(TEXT("HTTP.Curl"), TEXT("bAllowSeekFunction"), bConfigAllowSeekFunction, GEngineIni))
506   Если (CurlRequestOptions.bAllowSeekFunction != bConfigAllowSeekFunction)
508     Вызывает UE_LOGF(LogHttp, Log, "bAllowSeekFunction changed from %ls to %ls", *LexToString(CurlRequestOptions.bAllowSeekFunction), *LexToString(bConfigAllowSeekFunction))
509     Записывает в CurlRequestOptions.bAllowSeekFunction значение bConfigAllowSeekFunction
```

<a id="sym-1503118"></a>

## FCurlHttpManager::CreateHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 515 · function

```
FHttpThreadBase * FCurlHttpManager::CreateHttpThread()
```

AST · строки 515–535

```
517 Если (bUseEventLoop)
519   Ветка препроцессора — #if WITH_CURL_MULTIPOLL
520     Вызывает UE_LOGF(LogInit, Log, "CreateHttpThread using FCurlMultiPollEventLoopHttpThread")
521     Возвращает new FCurlMultiPollEventLoopHttpThread()
523     Ветка препроцессора — #elif WITH_CURL_MULTISOCKET
524       Вызывает UE_LOGF(LogInit, Log, "CreateHttpThread using FCurlSocketEventLoopHttpThread")
525       Возвращает new FCurlSocketEventLoopHttpThread()
527       Ветка препроцессора — #elif WITH_CURL_MULTIWAIT
528         Вызывает UE_LOGF(LogInit, Log, "CreateHttpThread using FCurlMultiWaitEventLoopHttpThread")
529         Возвращает new FCurlMultiWaitEventLoopHttpThread()
533 Вызывает UE_LOGF(LogInit, Log, "CreateHttpThread using FCurlHttpThread")
534 Возвращает new FCurlHttpThread()
```

<a id="sym-1503119"></a>

## FCurlHttpManager::SupportsDynamicProxy

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.cpp, строка 537 · function

```
bool FCurlHttpManager::SupportsDynamicProxy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 537–540

```
539 Возвращает true
```

<a id="sym-1503120"></a>

## FCurlHttpManager::InitCurl

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 25 · prototype

```
void FCurlHttpManager::InitCurl()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503105)

<a id="sym-1503121"></a>

## FCurlHttpManager::ShutdownCurl

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 26 · prototype

```
void FCurlHttpManager::ShutdownCurl()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503113)

<a id="sym-1503122"></a>

## FCurlHttpManager::IsInit

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 27 · prototype

```
bool FCurlHttpManager::IsInit()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503104)

<a id="sym-1503123"></a>

## FCurlHttpManager::FCurlRequestOptions::FCurlRequestOptions

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 35 · function

```
FCurlHttpManager::FCurlRequestOptions::FCurlRequestOptions()
```

AST · строки 35–40

```
36 Инициализирует — : bVerifyPeer(true) , bAcceptCompressedContent(true) , MaxHostConnections(0) , BufferSize(64*1024)
40 Пустое тело функции.
```

<a id="sym-1503124"></a>

## FCurlHttpManager::FCurlRequestOptions::Log

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 43 · prototype

```
void FCurlHttpManager::FCurlRequestOptions::Log()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503112)

Комментарий исходника

```
Prints out the options to the log
```

<a id="sym-1503125"></a>

## FCurlHttpManager::OnBeforeFork

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 66 · prototype

```
void FCurlHttpManager::OnBeforeFork()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503114)

Комментарий исходника

```
~ Begin HttpManager Interface
```

<a id="sym-1503126"></a>

## FCurlHttpManager::OnAfterFork

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 67 · prototype

```
void FCurlHttpManager::OnAfterFork()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503115)

<a id="sym-1503127"></a>

## FCurlHttpManager::OnEndFramePostFork

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 68 · prototype

```
void FCurlHttpManager::OnEndFramePostFork()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503116)

<a id="sym-1503128"></a>

## FCurlHttpManager::UpdateConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 69 · prototype

```
void FCurlHttpManager::UpdateConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503117)

<a id="sym-1503129"></a>

## FCurlHttpManager::SupportsDynamicProxy

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 72 · prototype

```
bool FCurlHttpManager::SupportsDynamicProxy() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503119)

<a id="sym-1503130"></a>

## FCurlHttpManager::CreateHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpManager.h, строка 74 · prototype

```
FHttpThreadBase * FCurlHttpManager::CreateHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503118)

<a id="sym-1503131"></a>

## FCurlHttpThread::FCurlHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.cpp, строка 11 · function

```
FCurlHttpThread::FCurlHttpThread()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1503132"></a>

## FCurlHttpThread::HttpThreadTick

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.cpp, строка 15 · function

```
void FCurlHttpThread::HttpThreadTick(float DeltaSeconds)
```

AST · строки 15–69

```
17 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpThread_HttpThreadTick)
18 Вызывает check(FCurlHttpManager::IsInit())
20 Если (RunningThreadedRequests.Num() > 0)
22   Объявляет — int RunningRequests = -1;
24   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpThread_HttpThreadTick_Perform)
25   Вызывает curl_multi_perform(FCurlHttpManager::GMultiHandle, &RunningRequests)
30   Если (RunningRequests == 0 || RunningRequests != RunningThreadedRequests.Num())
32     Цикл — for (;;)
34       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlHttpThread_HttpThreadTick_Loop)
35       Объявляет — int MsgsStillInQueue = 0;
36       Объявляет — CURLMsg * Message = curl_multi_info_read(FCurlHttpManager::GMultiHandle, &MsgsStillInQueue);
38       Если (Message == NULL)
40         Выходит из ближайшего цикла или switch — break;
44       Если (Message->msg == CURLMSG_DONE)
46         Объявляет — CURL* CompletedHandle = Message->easy_handle;
47         Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, CompletedHandle)
49         Объявляет — FHttpRequestCommon** Request = HandlesToRequests.Find(CompletedHandle);
50         Если (Request)
52           Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(*Request);
53           Вызывает CurlRequest->MarkAsCompleted(Message->data.result)
55           Вызывает UE_LOGF(LogHttp, Verbose, "Request %p (easy handle:%p) has completed (code:%d) and has been marked as such", CurlRequest, CompletedHandle, (int32)Message->data.result)
57           Вызывает HandlesToRequests.Remove(CompletedHandle)
59         Иначе
61           Вызывает UE_LOGF(LogHttp, Warning, "Could not find mapping for completed request (easy handle: %p)", CompletedHandle)
68 Вызывает FLegacyHttpThread::HttpThreadTick(DeltaSeconds)
```

<a id="sym-1503133"></a>

## FCurlHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.cpp, строка 71 · function

```
bool FCurlHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 71–95

```
73 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
74 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
75 Вызывает ensure(!HandlesToRequests.Contains(EasyHandle))
77 Если (!FLegacyHttpThread::StartThreadedRequest(Request))
79   Вызывает UE_LOGF(LogHttp, Warning, "Could not set libcurl options for easy handle, processing HTTP request failed. Increase verbosity for additional information.")
80   Возвращает false
83 Объявляет — CURLMcode AddResult = curl_multi_add_handle(FCurlHttpManager::GMultiHandle, EasyHandle);
84 Вызывает CurlRequest->SetAddToCurlMultiResult(AddResult)
86 Если (AddResult != CURLM_OK)
88   Вызывает UE_LOGF(LogHttp, Warning, "Failed to add easy handle %p to multi handle with code %d", EasyHandle, (int)AddResult)
89   Возвращает false
92 Вызывает HandlesToRequests.Add(EasyHandle, Request)
94 Возвращает true
```

<a id="sym-1503134"></a>

## FCurlHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.cpp, строка 97 · function

```
void FCurlHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 97–109

```
99 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
100 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
102 Если (HandlesToRequests.Find(EasyHandle))
104   Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, EasyHandle)
105   Вызывает HandlesToRequests.Remove(EasyHandle)
108 Вызывает CurlRequest->CleanupRequestHttpThread()
```

<a id="sym-1503135"></a>

## FCurlHttpThread::FCurlHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.h, строка 34 · prototype

```
FCurlHttpThread::FCurlHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503131)

<a id="sym-1503136"></a>

## FCurlHttpThread::HttpThreadTick

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.h, строка 38 · prototype

```
void FCurlHttpThread::HttpThreadTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503132)

Комментарий исходника

```
~ Begin FHttpThread Interface
```

<a id="sym-1503137"></a>

## FCurlHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.h, строка 39 · prototype

```
bool FCurlHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503133)

<a id="sym-1503138"></a>

## FCurlHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttpThread.h, строка 40 · prototype

```
void FCurlHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503134)

<a id="sym-1503139"></a>

## FCurlMultiPollIOManagerIOAccess::FCurlMultiPollIOManagerIOAccess

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 14 · function

```
FCurlMultiPollIOManagerIOAccess::FCurlMultiPollIOManagerIOAccess(FCurlMultiPollIOManager & InIOManager)
```

AST · строки 14–17

```
15 Инициализирует — : IOManager(InIOManager)
16 Пустое тело функции.
```

<a id="sym-1503140"></a>

## FCurlMultiPollIOManager::FCurlMultiPollIOManager

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 19 · function

```
FCurlMultiPollIOManager::FCurlMultiPollIOManager(UE::EventLoop::IEventLoop & InEventLoop,FParams && InParams)
```

AST · строки 19–24

```
20 Инициализирует — : IOAccess(*this) , EventLoop(InEventLoop) , Params(MoveTemp(InParams))
23 Пустое тело функции.
```

<a id="sym-1503141"></a>

## FCurlMultiPollIOManager::Init

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 26 · function

```
bool FCurlMultiPollIOManager::Init()
```

AST · строки 26–30

```
28 Вызывает check(Params.ProcessCurlRequests)
29 Возвращает true
```

<a id="sym-1503142"></a>

## FCurlMultiPollIOManager::Shutdown

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 32 · function

```
void FCurlMultiPollIOManager::Shutdown()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1503143"></a>

## FCurlMultiPollIOManager::Notify

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 36 · function

```
void FCurlMultiPollIOManager::Notify()
```

AST · строки 36–40

```
38 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiPollIOManager_Notify)
39 Вызывает CheckMultiCodeOk(curl_multi_wakeup(Params.MultiHandle))
```

<a id="sym-1503144"></a>

## FCurlMultiPollIOManager::Poll

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 42 · function

```
void FCurlMultiPollIOManager::Poll(FTimespan WaitTime)
```

AST · строки 42–60

```
44 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiPollIOManager_Poll)
46 Объявляет — int RunningRequests = -1;
48 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiPollIOManager_Poll_MultiPerform)
49 Вызывает CheckMultiCodeOk(curl_multi_perform(Params.MultiHandle, &RunningRequests))
52 Вызывает Params.ProcessCurlRequests()
56 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiPollIOManager_Poll_MultiPoll)
57 Объявляет — const int64 TimeoutMs = FMath::RoundToPositiveInfinity(WaitTime.GetTotalMilliseconds());
58 Вызывает CheckMultiCodeOk(curl_multi_poll(Params.MultiHandle, nullptr, 0, TimeoutMs, nullptr))
```

<a id="sym-1503145"></a>

## FCurlMultiPollIOManager::CheckMultiCodeOk

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 62 · function

```
void FCurlMultiPollIOManager::CheckMultiCodeOk(const CURLMcode Code)
```

AST · строки 62–66

```
65 Вызывает checkf(Code == CURLM_OK, TEXT("Error in curl_multi operation: %hs"), curl_multi_strerror(Code))
```

<a id="sym-1503146"></a>

## FCurlMultiPollEventLoopHttpThread::FCurlMultiPollEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 68 · function

```
FCurlMultiPollEventLoopHttpThread::FCurlMultiPollEventLoopHttpThread()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1503147"></a>

## FCurlMultiPollEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 72 · function

```
bool FCurlMultiPollEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 72–96

```
74 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
75 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
76 Вызывает ensure(!HandlesToRequests.Contains(EasyHandle))
78 Если (!FEventLoopHttpThread::StartThreadedRequest(Request))
80   Вызывает UE_LOGF(LogHttp, Warning, "Could not set libcurl options for easy handle, processing HTTP request failed. Increase verbosity for additional information.")
81   Возвращает false
84 Объявляет — CURLMcode AddResult = curl_multi_add_handle(FCurlHttpManager::GMultiHandle, EasyHandle);
85 Вызывает CurlRequest->SetAddToCurlMultiResult(AddResult)
87 Если (AddResult != CURLM_OK)
89   Вызывает UE_LOGF(LogHttp, Warning, "Failed to add easy handle %p to multi handle with code %d", EasyHandle, (int)AddResult)
90   Возвращает false
93 Вызывает HandlesToRequests.Add(EasyHandle, Request)
95 Возвращает true
```

<a id="sym-1503148"></a>

## FCurlMultiPollEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 98 · function

```
void FCurlMultiPollEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 98–110

```
100 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
101 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
103 Если (HandlesToRequests.Find(EasyHandle))
105   Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, EasyHandle)
106   Вызывает HandlesToRequests.Remove(EasyHandle)
109 Вызывает CurlRequest->CleanupRequestHttpThread()
```

<a id="sym-1503149"></a>

## FCurlMultiPollEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 112 · function

```
void FCurlMultiPollEventLoopHttpThread::CreateEventLoop()
```

AST · строки 112–118

```
114 Объявляет — UE::EventLoop::TEventLoop<FCurlMultiPollIOManager>::FParams EventLoopParams;
115 Записывает в EventLoopParams.IOManagerParams.MultiHandle значение FCurlHttpManager::GMultiHandle
116 Записывает в EventLoopParams.IOManagerParams.ProcessCurlRequests значение [this](){ ProcessCurlRequests(); }
117 Вызывает EventLoop.Emplace(MoveTemp(EventLoopParams))
```

<a id="sym-1503150"></a>

## FCurlMultiPollEventLoopHttpThread::CreateEventLoop::__anon09085c070102

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 116 · function

```
FCurlMultiPollEventLoopHttpThread::CreateEventLoop::__anon09085c070102()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [this]
116 Вызывает ProcessCurlRequests()
```

<a id="sym-1503151"></a>

## FCurlMultiPollEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 120 · function

```
void FCurlMultiPollEventLoopHttpThread::DestroyEventLoop()
```

Передаёт управление EventLoop.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает EventLoop.Reset()
```

<a id="sym-1503152"></a>

## FCurlMultiPollEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 125 · function

```
void FCurlMultiPollEventLoopHttpThread::UpdateEventLoopConfigs()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1503153"></a>

## FCurlMultiPollEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 129 · function

```
UE::EventLoop::IEventLoop * FCurlMultiPollEventLoopHttpThread::GetEventLoop()
```

AST · строки 129–132

```
131 Возвращает EventLoop.IsSet() ? &*EventLoop : nullptr
```

<a id="sym-1503154"></a>

## FCurlMultiPollEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 134 · function

```
UE::EventLoop::IEventLoop & FCurlMultiPollEventLoopHttpThread::GetEventLoopChecked()
```

Границы Ctags · строки 134–137

```
136 Возвращает *EventLoop
```

<a id="sym-1503155"></a>

## FCurlMultiPollEventLoopHttpThread::ProcessCurlRequests

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.cpp, строка 139 · function

```
void FCurlMultiPollEventLoopHttpThread::ProcessCurlRequests()
```

AST · строки 139–185

```
141 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiPollEventLoopHttpThread_ProcessCurlRequests)
143 Объявляет — bool CompletedRequest = false;
145 Цикл — for (;;)
147   Объявляет — int MsgsStillInQueue = 0;
148   Объявляет — CURLMsg* Message = curl_multi_info_read(FCurlHttpManager::GMultiHandle, &MsgsStillInQueue);
150   Если (Message == NULL)
152     Выходит из ближайшего цикла или switch — break;
155   Если (Message->msg == CURLMSG_DONE)
157     Объявляет — CURL* CompletedHandle = Message->easy_handle;
158     Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, CompletedHandle)
160     Объявляет — FHttpRequestCommon** Request = HandlesToRequests.Find(CompletedHandle);
161     Если (Request)
163       Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(*Request);
164       Вызывает CurlRequest->MarkAsCompleted(Message->data.result)
166       Вызывает UE_LOGF(LogHttp, Verbose, "Request %p (easy handle:%p) has completed (code:%d) and has been marked as such", CurlRequest, CompletedHandle, (int32)Message->data.result)
168       Вызывает HandlesToRequests.Remove(CompletedHandle)
169       Записывает в CompletedRequest значение true
171     Иначе
173       Вызывает UE_LOGF(LogHttp, Warning, "Could not find mapping for completed request (easy handle: %p)", CompletedHandle)
179 Если (CompletedRequest)
181   Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
182   Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
183   Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503156"></a>

## FCurlMultiPollIOManagerIOAccess::FCurlMultiPollIOManagerIOAccess

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 32 · prototype

```
FCurlMultiPollIOManagerIOAccess::FCurlMultiPollIOManagerIOAccess(FCurlMultiPollIOManager & InIOManager)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503139)

<a id="sym-1503157"></a>

## FCurlMultiPollIOManager::FCurlMultiPollIOManager

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 51 · prototype

```
FCurlMultiPollIOManager::FCurlMultiPollIOManager(UE::EventLoop::IEventLoop & EventLoop,FParams && Params)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503140)

<a id="sym-1503158"></a>

## FCurlMultiPollIOManager::~FCurlMultiPollIOManager

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 52 · prototype

```
FCurlMultiPollIOManager::~FCurlMultiPollIOManager()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1503159"></a>

## FCurlMultiPollIOManager::Init

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 53 · prototype

```
bool FCurlMultiPollIOManager::Init()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503141)

<a id="sym-1503160"></a>

## FCurlMultiPollIOManager::Shutdown

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 54 · prototype

```
void FCurlMultiPollIOManager::Shutdown()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503142)

<a id="sym-1503161"></a>

## FCurlMultiPollIOManager::Notify

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 55 · prototype

```
void FCurlMultiPollIOManager::Notify()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503143)

<a id="sym-1503162"></a>

## FCurlMultiPollIOManager::Poll

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 56 · prototype

```
void FCurlMultiPollIOManager::Poll(FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503144)

<a id="sym-1503163"></a>

## FCurlMultiPollIOManager::GetIOAccess

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 58 · function

```
FIOAccess & FCurlMultiPollIOManager::GetIOAccess()
```

Границы Ctags · строки 58–61

```
60 Возвращает IOAccess
```

<a id="sym-1503164"></a>

## FCurlMultiPollIOManager::CheckMultiCodeOk

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 64 · prototype

```
void FCurlMultiPollIOManager::CheckMultiCodeOk(const CURLMcode Code)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503145)

<a id="sym-1503165"></a>

## FCurlMultiPollEventLoopHttpThread::FCurlMultiPollEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 76 · prototype

```
FCurlMultiPollEventLoopHttpThread::FCurlMultiPollEventLoopHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503146)

<a id="sym-1503166"></a>

## FCurlMultiPollEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 80 · prototype

```
bool FCurlMultiPollEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503147)

Комментарий исходника

```
~ Begin FHttpThread Interface
```

<a id="sym-1503167"></a>

## FCurlMultiPollEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 81 · prototype

```
void FCurlMultiPollEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503148)

<a id="sym-1503168"></a>

## FCurlMultiPollEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 84 · prototype

```
void FCurlMultiPollEventLoopHttpThread::CreateEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503149)

<a id="sym-1503169"></a>

## FCurlMultiPollEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 85 · prototype

```
void FCurlMultiPollEventLoopHttpThread::DestroyEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503151)

<a id="sym-1503170"></a>

## FCurlMultiPollEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 86 · prototype

```
void FCurlMultiPollEventLoopHttpThread::UpdateEventLoopConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503152)

<a id="sym-1503171"></a>

## FCurlMultiPollEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 87 · prototype

```
UE::EventLoop::IEventLoop * FCurlMultiPollEventLoopHttpThread::GetEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503153)

<a id="sym-1503172"></a>

## FCurlMultiPollEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 88 · prototype

```
UE::EventLoop::IEventLoop & FCurlMultiPollEventLoopHttpThread::GetEventLoopChecked()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503154)

<a id="sym-1503173"></a>

## FCurlMultiPollEventLoopHttpThread::ProcessCurlRequests

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiPollEventLoopHttpThread.h, строка 90 · prototype

```
void FCurlMultiPollEventLoopHttpThread::ProcessCurlRequests()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503155)

<a id="sym-1503174"></a>

## FCurlMultiWaitIOManagerIOAccess::FCurlMultiWaitIOManagerIOAccess

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 14 · function

```
FCurlMultiWaitIOManagerIOAccess::FCurlMultiWaitIOManagerIOAccess(FCurlMultiWaitIOManager & InIOManager)
```

AST · строки 14–17

```
15 Инициализирует — : IOManager(InIOManager)
16 Пустое тело функции.
```

<a id="sym-1503175"></a>

## FCurlMultiWaitIOManager::FCurlMultiWaitIOManager

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 19 · function

```
FCurlMultiWaitIOManager::FCurlMultiWaitIOManager(UE::EventLoop::IEventLoop & InEventLoop,FParams && InParams)
```

AST · строки 19–25

```
20 Инициализирует — : IOAccess(*this) , EventLoop(InEventLoop) , Params(MoveTemp(InParams)) , EmptySequentialWaitCount(0)
24 Пустое тело функции.
```

<a id="sym-1503176"></a>

## FCurlMultiWaitIOManager::Init

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 27 · function

```
bool FCurlMultiWaitIOManager::Init()
```

AST · строки 27–36

```
29 Если (!ensure(EventLoopNotifier.Init()))
31   Вызывает UE_LOGF(LogHttp, Warning, "Socket notifier init failed, multi-wait eventloop performance may degrade!")
34 Вызывает check(Params.ProcessCurlRequests)
35 Возвращает true
```

<a id="sym-1503177"></a>

## FCurlMultiWaitIOManager::Shutdown

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 38 · function

```
void FCurlMultiWaitIOManager::Shutdown()
```

Передаёт управление EventLoopNotifier.Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает EventLoopNotifier.Shutdown()
```

<a id="sym-1503178"></a>

## FCurlMultiWaitIOManager::Notify

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 43 · function

```
void FCurlMultiWaitIOManager::Notify()
```

Передаёт управление EventLoopNotifier.Notify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает EventLoopNotifier.Notify()
```

<a id="sym-1503179"></a>

## FCurlMultiWaitIOManager::Poll

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 48 · function

```
void FCurlMultiWaitIOManager::Poll(FTimespan WaitTime)
```

AST · строки 48–104

```
50 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiWaitIOManager_Poll)
52 Объявляет — int RunningRequests = -1;
54 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiWaitIOManager_Poll_MultiPerform)
55 Вызывает CheckMultiCodeOk(curl_multi_perform(Params.MultiHandle, &RunningRequests))
58 Вызывает Params.ProcessCurlRequests()
60 Объявляет — int32 FileDescriptorRead = EventLoopNotifier.GetFileDescriptorRead();
61 Если (FileDescriptorRead != INVALID_SOCKET)
63   Объявляет — struct curl_waitfd EarlyWakeUpWait;
64   Записывает в EarlyWakeUpWait.fd значение FileDescriptorRead
65   Записывает в EarlyWakeUpWait.events значение CURL_WAIT_POLLIN
66   Записывает в EarlyWakeUpWait.revents значение 0
68   Объявляет — const int64 TimeoutMs = FMath::RoundToPositiveInfinity(WaitTime.GetTotalMilliseconds());
69   Объявляет — int NumFDs = 0;
71   Вызывает CheckMultiCodeOk(curl_multi_wait(Params.MultiHandle, &EarlyWakeUpWait, 1, TimeoutMs, &NumFDs))
72   Если (EarlyWakeUpWait.revents > 0)
74     Вызывает EventLoopNotifier.Clear()
77 Иначе
80   Объявляет — const FTimespan MaxWaitTime = FTimespan::FromMilliseconds(10);
81   Объявляет — FTimespan CurrentWaitTime = FMath::Min(WaitTime, MaxWaitTime);
87   Если (EmptySequentialWaitCount > 1)
89     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiWaitIOManager_Poll_Sleep)
90     Вызывает FPlatformProcess::SleepNoStats(CurrentWaitTime.GetTotalSeconds())
91     Записывает в EmptySequentialWaitCount значение 0
93   Иначе
95     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiWaitIOManager_Poll_MultiWait)
96     Объявляет — const int64 TimeoutMs = FMath::RoundToPositiveInfinity(WaitTime.GetTotalMilliseconds());
97     Объявляет — int NumFDs = 0;
98     Вызывает CheckMultiCodeOk(curl_multi_wait(Params.MultiHandle, nullptr, 0, TimeoutMs, &NumFDs))
101     Записывает в EmptySequentialWaitCount значение (NumFDs != 0) ? 0 : ++EmptySequentialWaitCount
```

<a id="sym-1503180"></a>

## FCurlMultiWaitIOManager::CheckMultiCodeOk

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 106 · function

```
void FCurlMultiWaitIOManager::CheckMultiCodeOk(const CURLMcode Code)
```

AST · строки 106–110

```
109 Вызывает checkf(Code == CURLM_OK, TEXT("Error in curl_multi operation: %hs"), curl_multi_strerror(Code))
```

<a id="sym-1503181"></a>

## FCurlMultiWaitEventLoopHttpThread::FCurlMultiWaitEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 112 · function

```
FCurlMultiWaitEventLoopHttpThread::FCurlMultiWaitEventLoopHttpThread()
```

AST · строки 112–114

```
113 Пустое тело функции.
```

<a id="sym-1503182"></a>

## FCurlMultiWaitEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 116 · function

```
bool FCurlMultiWaitEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 116–140

```
118 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
119 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
120 Вызывает ensure(!HandlesToRequests.Contains(EasyHandle))
122 Если (!FEventLoopHttpThread::StartThreadedRequest(Request))
124   Вызывает UE_LOGF(LogHttp, Warning, "Could not set libcurl options for easy handle, processing HTTP request failed. Increase verbosity for additional information.")
125   Возвращает false
128 Объявляет — CURLMcode AddResult = curl_multi_add_handle(FCurlHttpManager::GMultiHandle, EasyHandle);
129 Вызывает CurlRequest->SetAddToCurlMultiResult(AddResult)
131 Если (AddResult != CURLM_OK)
133   Вызывает UE_LOGF(LogHttp, Warning, "Failed to add easy handle %p to multi handle with code %d", EasyHandle, (int)AddResult)
134   Возвращает false
137 Вызывает HandlesToRequests.Add(EasyHandle, Request)
139 Возвращает true
```

<a id="sym-1503183"></a>

## FCurlMultiWaitEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 142 · function

```
void FCurlMultiWaitEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 142–153

```
144 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
145 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
147 Если (HandlesToRequests.Remove(EasyHandle) > 0)
149   Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, EasyHandle)
152 Вызывает CurlRequest->CleanupRequestHttpThread()
```

<a id="sym-1503184"></a>

## FCurlMultiWaitEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 155 · function

```
void FCurlMultiWaitEventLoopHttpThread::CreateEventLoop()
```

AST · строки 155–161

```
157 Объявляет — UE::EventLoop::TEventLoop<FCurlMultiWaitIOManager>::FParams EventLoopParams;
158 Записывает в EventLoopParams.IOManagerParams.MultiHandle значение FCurlHttpManager::GMultiHandle
159 Записывает в EventLoopParams.IOManagerParams.ProcessCurlRequests значение [this](){ ProcessCurlRequests(); }
160 Вызывает EventLoop.Emplace(MoveTemp(EventLoopParams))
```

<a id="sym-1503185"></a>

## FCurlMultiWaitEventLoopHttpThread::CreateEventLoop::__anon7074f1050102

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 159 · function

```
FCurlMultiWaitEventLoopHttpThread::CreateEventLoop::__anon7074f1050102()
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Вызывает ProcessCurlRequests()
```

<a id="sym-1503186"></a>

## FCurlMultiWaitEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 163 · function

```
void FCurlMultiWaitEventLoopHttpThread::DestroyEventLoop()
```

Передаёт управление EventLoop.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает EventLoop.Reset()
```

<a id="sym-1503187"></a>

## FCurlMultiWaitEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 168 · function

```
void FCurlMultiWaitEventLoopHttpThread::UpdateEventLoopConfigs()
```

AST · строки 168–170

```
169 Пустое тело функции.
```

<a id="sym-1503188"></a>

## FCurlMultiWaitEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 172 · function

```
UE::EventLoop::IEventLoop * FCurlMultiWaitEventLoopHttpThread::GetEventLoop()
```

AST · строки 172–175

```
174 Возвращает EventLoop.IsSet() ? &*EventLoop : nullptr
```

<a id="sym-1503189"></a>

## FCurlMultiWaitEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 177 · function

```
UE::EventLoop::IEventLoop & FCurlMultiWaitEventLoopHttpThread::GetEventLoopChecked()
```

Границы Ctags · строки 177–180

```
179 Возвращает *EventLoop
```

<a id="sym-1503190"></a>

## FCurlMultiWaitEventLoopHttpThread::ProcessCurlRequests

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.cpp, строка 182 · function

```
void FCurlMultiWaitEventLoopHttpThread::ProcessCurlRequests()
```

AST · строки 182–228

```
184 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlMultiWaitEventLoopHttpThread_ProcessCurlRequests)
186 Объявляет — bool CompletedRequest = false;
188 Цикл — for (;;)
190   Объявляет — int MsgsStillInQueue = 0;
191   Объявляет — CURLMsg* Message = curl_multi_info_read(FCurlHttpManager::GMultiHandle, &MsgsStillInQueue);
193   Если (Message == NULL)
195     Выходит из ближайшего цикла или switch — break;
198   Если (Message->msg == CURLMSG_DONE)
200     Объявляет — CURL* CompletedHandle = Message->easy_handle;
201     Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, CompletedHandle)
203     Объявляет — FHttpRequestCommon** Request = HandlesToRequests.Find(CompletedHandle);
204     Если (Request)
206       Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(*Request);
207       Вызывает CurlRequest->MarkAsCompleted(Message->data.result)
209       Вызывает UE_LOGF(LogHttp, Verbose, "Request %p (easy handle:%p) has completed (code:%d) and has been marked as such", CurlRequest, CompletedHandle, (int32)Message->data.result)
211       Вызывает HandlesToRequests.Remove(CompletedHandle)
212       Записывает в CompletedRequest значение true
214     Иначе
216       Вызывает UE_LOGF(LogHttp, Warning, "Could not find mapping for completed request (easy handle: %p)", CompletedHandle)
222 Если (CompletedRequest)
224   Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
225   Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
226   Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503191"></a>

## FCurlMultiWaitIOManagerIOAccess::FCurlMultiWaitIOManagerIOAccess

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 33 · prototype

```
FCurlMultiWaitIOManagerIOAccess::FCurlMultiWaitIOManagerIOAccess(FCurlMultiWaitIOManager & InIOManager)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503174)

<a id="sym-1503192"></a>

## FCurlMultiWaitIOManager::FCurlMultiWaitIOManager

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 52 · prototype

```
FCurlMultiWaitIOManager::FCurlMultiWaitIOManager(UE::EventLoop::IEventLoop & EventLoop,FParams && Params)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503175)

<a id="sym-1503193"></a>

## FCurlMultiWaitIOManager::~FCurlMultiWaitIOManager

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 53 · prototype

```
FCurlMultiWaitIOManager::~FCurlMultiWaitIOManager()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1503194"></a>

## FCurlMultiWaitIOManager::Init

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 54 · prototype

```
bool FCurlMultiWaitIOManager::Init()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503176)

<a id="sym-1503195"></a>

## FCurlMultiWaitIOManager::Shutdown

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 55 · prototype

```
void FCurlMultiWaitIOManager::Shutdown()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503177)

<a id="sym-1503196"></a>

## FCurlMultiWaitIOManager::Notify

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 56 · prototype

```
void FCurlMultiWaitIOManager::Notify()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503178)

<a id="sym-1503197"></a>

## FCurlMultiWaitIOManager::Poll

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 57 · prototype

```
void FCurlMultiWaitIOManager::Poll(FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503179)

<a id="sym-1503198"></a>

## FCurlMultiWaitIOManager::GetIOAccess

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 59 · function

```
FIOAccess & FCurlMultiWaitIOManager::GetIOAccess()
```

Границы Ctags · строки 59–62

```
61 Возвращает IOAccess
```

<a id="sym-1503199"></a>

## FCurlMultiWaitIOManager::CheckMultiCodeOk

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 65 · prototype

```
void FCurlMultiWaitIOManager::CheckMultiCodeOk(const CURLMcode Code)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503180)

<a id="sym-1503200"></a>

## FCurlMultiWaitEventLoopHttpThread::FCurlMultiWaitEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 79 · prototype

```
FCurlMultiWaitEventLoopHttpThread::FCurlMultiWaitEventLoopHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503181)

<a id="sym-1503201"></a>

## FCurlMultiWaitEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 83 · prototype

```
bool FCurlMultiWaitEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503182)

Комментарий исходника

```
~ Begin FHttpThread Interface
```

<a id="sym-1503202"></a>

## FCurlMultiWaitEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 84 · prototype

```
void FCurlMultiWaitEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503183)

<a id="sym-1503203"></a>

## FCurlMultiWaitEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 87 · prototype

```
void FCurlMultiWaitEventLoopHttpThread::CreateEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503184)

<a id="sym-1503204"></a>

## FCurlMultiWaitEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 88 · prototype

```
void FCurlMultiWaitEventLoopHttpThread::DestroyEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503186)

<a id="sym-1503205"></a>

## FCurlMultiWaitEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 89 · prototype

```
void FCurlMultiWaitEventLoopHttpThread::UpdateEventLoopConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503187)

<a id="sym-1503206"></a>

## FCurlMultiWaitEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 90 · prototype

```
UE::EventLoop::IEventLoop * FCurlMultiWaitEventLoopHttpThread::GetEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503188)

<a id="sym-1503207"></a>

## FCurlMultiWaitEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 91 · prototype

```
UE::EventLoop::IEventLoop & FCurlMultiWaitEventLoopHttpThread::GetEventLoopChecked()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503189)

<a id="sym-1503208"></a>

## FCurlMultiWaitEventLoopHttpThread::ProcessCurlRequests

Source/Runtime/Online/HTTP/Private/Curl/CurlMultiWaitEventLoopHttpThread.h, строка 93 · prototype

```
void FCurlMultiWaitEventLoopHttpThread::ProcessCurlRequests()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503190)

<a id="sym-1503209"></a>

## __anonb3aba22e0111::TranslateCurlPollEventFlags

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 17 · function

```
UE::EventLoop::EIOFlags __anonb3aba22e0111::TranslateCurlPollEventFlags(int EventFlags)
```

AST · строки 17–32

```
19 Объявляет — UE::EventLoop::EIOFlags RequestFlags = UE::EventLoop::EIOFlags::None;
21 Если ((EventFlags & CURL_POLL_IN) > 0)
23   Обновляет RequestFlags операцией |= с UE::EventLoop::EIOFlags::Read
26 Если ((EventFlags & CURL_POLL_OUT) > 0)
28   Обновляет RequestFlags операцией |= с UE::EventLoop::EIOFlags::Write
31 Возвращает RequestFlags
```

<a id="sym-1503210"></a>

## __anonb3aba22e0111::TranslateCurlSocketActionFlags

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 34 · function

```
int __anonb3aba22e0111::TranslateCurlSocketActionFlags(UE::EventLoop::EIOFlags EventFlags)
```

AST · строки 34–49

```
36 Объявляет — int OutFlags = 0;
38 Если (EnumHasAnyFlags(EventFlags, UE::EventLoop::EIOFlags::Read))
40   Обновляет OutFlags операцией |= с CURL_CSELECT_IN
43 Если (EnumHasAnyFlags(EventFlags, UE::EventLoop::EIOFlags::Write))
45   Обновляет OutFlags операцией |= с CURL_CSELECT_OUT
48 Возвращает OutFlags
```

<a id="sym-1503211"></a>

## FCurlSocketEventLoopHttpThread::FCurlSocketEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 53 · function

```
FCurlSocketEventLoopHttpThread::FCurlSocketEventLoopHttpThread()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1503212"></a>

## FCurlSocketEventLoopHttpThread::HttpThreadTick

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 57 · function

```
void FCurlSocketEventLoopHttpThread::HttpThreadTick(float DeltaSeconds)
```

Передаёт управление FEventLoopHttpThread::HttpThreadTick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FEventLoopHttpThread::HttpThreadTick(DeltaSeconds)
```

<a id="sym-1503213"></a>

## FCurlSocketEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 62 · function

```
bool FCurlSocketEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 62–86

```
64 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
65 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
66 Вызывает ensure(!HandlesToRequests.Contains(EasyHandle))
68 Если (!FEventLoopHttpThread::StartThreadedRequest(Request))
70   Вызывает UE_LOGF(LogHttp, Warning, "Could not set libcurl options for easy handle, processing HTTP request failed. Increase verbosity for additional information.")
71   Возвращает false
74 Объявляет — CURLMcode AddResult = curl_multi_add_handle(FCurlHttpManager::GMultiHandle, EasyHandle);
75 Вызывает CurlRequest->SetAddToCurlMultiResult(AddResult)
77 Если (AddResult != CURLM_OK)
79   Вызывает UE_LOGF(LogHttp, Warning, "Failed to add easy handle %p to multi handle with code %d", EasyHandle, (int)AddResult)
80   Возвращает false
83 Вызывает HandlesToRequests.Add(EasyHandle, Request)
85 Возвращает true
```

<a id="sym-1503214"></a>

## FCurlSocketEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 88 · function

```
void FCurlSocketEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 88–100

```
90 Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(Request);
91 Объявляет — CURL* EasyHandle = CurlRequest->GetEasyHandle();
93 Если (HandlesToRequests.Find(EasyHandle))
95   Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, EasyHandle)
96   Вызывает HandlesToRequests.Remove(EasyHandle)
99 Вызывает CurlRequest->CleanupRequestHttpThread()
```

<a id="sym-1503215"></a>

## FCurlSocketEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 102 · function

```
void FCurlSocketEventLoopHttpThread::CreateEventLoop()
```

AST · строки 102–112

```
104 Объявляет — UE::EventLoop::TEventLoop<UE::EventLoop::FIOManagerBSDSocket>::FParams EventLoopParams;
105 Вызывает EventLoop.Emplace(MoveTemp(EventLoopParams))
107 Вызывает check(FCurlHttpManager::GMultiHandle)
108 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_SOCKETFUNCTION, &FCurlSocketEventLoopHttpThread::CurlSocketCallback)
109 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_SOCKETDATA, this)
110 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_TIMERFUNCTION, &FCurlSocketEventLoopHttpThread::CurlTimerCallback)
111 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_TIMERDATA, this)
```

<a id="sym-1503216"></a>

## FCurlSocketEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 114 · function

```
void FCurlSocketEventLoopHttpThread::DestroyEventLoop()
```

AST · строки 114–123

```
116 Вызывает check(FCurlHttpManager::GMultiHandle)
117 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_SOCKETFUNCTION, nullptr)
118 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_SOCKETDATA, nullptr)
119 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_TIMERFUNCTION, nullptr)
120 Вызывает curl_multi_setopt(FCurlHttpManager::GMultiHandle, CURLMOPT_TIMERDATA, nullptr)
122 Вызывает EventLoop.Reset()
```

<a id="sym-1503217"></a>

## FCurlSocketEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 125 · function

```
void FCurlSocketEventLoopHttpThread::UpdateEventLoopConfigs()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-1503218"></a>

## FCurlSocketEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 129 · function

```
UE::EventLoop::IEventLoop * FCurlSocketEventLoopHttpThread::GetEventLoop()
```

AST · строки 129–132

```
131 Возвращает EventLoop.IsSet() ? &*EventLoop : nullptr
```

<a id="sym-1503219"></a>

## FCurlSocketEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 134 · function

```
UE::EventLoop::IEventLoop & FCurlSocketEventLoopHttpThread::GetEventLoopChecked()
```

Границы Ctags · строки 134–137

```
136 Возвращает *EventLoop
```

<a id="sym-1503220"></a>

## FCurlSocketEventLoopHttpThread::CurlSocketCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 139 · function

```
int FCurlSocketEventLoopHttpThread::CurlSocketCallback(CURL * CurlE,curl_socket_t Socket,int EventFlags,void * UserData,void * SocketData)
```

AST · строки 139–142

```
141 Возвращает reinterpret_cast<FCurlSocketEventLoopHttpThread*>(UserData)->HandleCurlSocketCallback(CurlE, Socket, EventFlags, SocketData)
```

<a id="sym-1503221"></a>

## FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 144 · function

```
int FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback(CURL * CurlE,curl_socket_t Socket,int EventFlags,void * SocketData)
```

AST · строки 144–196

```
146 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlSocketEventLoopHttpThread_HandleCurlSocketCallback)
148 Объявляет — FCurlSocketData* CurlSocketData = reinterpret_cast<FCurlSocketData*>(SocketData);
150 Вызывает UE_LOGF(LogHttp, VeryVerbose, "[FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback] Socket: %p, EventFlags: 0x%08X, SocketData: %p", reinterpret_cast<void*>(Socket), EventFlags, SocketData)
152 Выбор ветви — switch (EventFlags)
154   Ветка CURL_POLL_IN
155   Ветка CURL_POLL_OUT
156   Ветка CURL_POLL_INOUT
158     Если (!CurlSocketData)
160       Записывает в CurlSocketData значение new FCurlSocketData
161       Записывает в CurlSocketData->Socket значение Socket
162       Вызывает curl_multi_assign(FCurlHttpManager::GMultiHandle, Socket, (void*)CurlSocketData)
165     Если (CurlSocketData->IORequestHandle.IsValid())
167       Вызывает EventLoop->GetIOAccess().DestroyIORequest(CurlSocketData->IORequestHandle)
170     Объявляет — UE::EventLoop::FIORequestBSDSocket Request;
171     Записывает в Request.Socket значение Socket
172     Записывает в Request.Flags значение TranslateCurlPollEventFlags(EventFlags)
173     Записывает в Request.Callback значение [this](SOCKET Socket, UE::EventLoop::ESocketIoRequestStatus Status, UE::EventLoop::EIOFlags SignaledFlags) { ProcessCurlSocketEvent(Socket, Status, SignaledFlags); }
178     Записывает в CurlSocketData->IORequestHandle значение EventLoop->GetIOAccess().CreateSocketIORequest(MoveTemp(Request))
179     Выходит из ближайшего цикла или switch — break;
182   Ветка CURL_POLL_REMOVE
183     Если (CurlSocketData)
185       Вызывает EventLoop->GetIOAccess().DestroyIORequest(CurlSocketData->IORequestHandle)
186       Операция — delete CurlSocketData
187       Вызывает curl_multi_assign(FCurlHttpManager::GMultiHandle, Socket, NULL)
189     Выходит из ближайшего цикла или switch — break;
191   Ветка default
192     Вызывает checkNoEntry()
195 Возвращает 0
```

<a id="sym-1503222"></a>

## FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback::__anonb3aba22e0202

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 174 · function

```
FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback::__anonb3aba22e0202(SOCKET Socket, UE::EventLoop::ESocketIoRequestStatus Status, UE::EventLoop::EIOFlags SignaledFlags)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [this]
175 Вызывает ProcessCurlSocketEvent(Socket, Status, SignaledFlags)
```

<a id="sym-1503223"></a>

## FCurlSocketEventLoopHttpThread::CurlTimerCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 198 · function

```
int FCurlSocketEventLoopHttpThread::CurlTimerCallback(CURLM * CurlM,long TimeoutMS,void * UserData)
```

AST · строки 198–201

```
200 Возвращает reinterpret_cast<FCurlSocketEventLoopHttpThread*>(UserData)->HandleCurlTimerCallback(CurlM, TimeoutMS)
```

<a id="sym-1503224"></a>

## FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 203 · function

```
int FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback(CURLM * CurlM,long TimeoutMS)
```

AST · строки 203–223

```
205 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlSocketEventLoopHttpThread_HandleCurlTimerCallback)
206 Вызывает UE_LOGF(LogHttp, VeryVerbose, "[FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback] Timeout: %ld", TimeoutMS)
209 Вызывает EventLoop->ClearTimer(RequestTimeoutTimer)
211 Если (TimeoutMS >= 0)
213   Вызывает UE_LOGF(LogHttp, VeryVerbose, "[FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback] Set timer for: %ld ms", TimeoutMS)
215   Записывает в RequestTimeoutTimer значение EventLoop->SetTimer([this]() { ProcessCurlSocketActions(CURL_SOCKET_TIMEOUT, 0); }, FTimespan::FromMilliseconds(TimeoutMS))
222 Возвращает 0
```

<a id="sym-1503225"></a>

## FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback::__anonb3aba22e0302

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 216 · function

```
FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback::__anonb3aba22e0302()
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [this]
217 Вызывает ProcessCurlSocketActions(CURL_SOCKET_TIMEOUT, 0)
```

<a id="sym-1503226"></a>

## FCurlSocketEventLoopHttpThread::ProcessCurlSocketActions

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 225 · function

```
void FCurlSocketEventLoopHttpThread::ProcessCurlSocketActions(curl_socket_t Socket,int EventFlags)
```

AST · строки 225–234

```
227 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlSocketEventLoopHttpThread_ProcessCurlSocketActions)
229 Вызывает UE_LOGF(LogHttp, VeryVerbose, "[FCurlSocketEventLoopHttpThread::ProcessCurlSocketActions] Socket: %p CurlEvents: 0x%08X", reinterpret_cast<void*>(Socket), EventFlags)
231 Объявляет — int running_handles;
232 Вызывает curl_multi_socket_action(FCurlHttpManager::GMultiHandle, Socket, EventFlags, &running_handles)
233 Вызывает ProcessCurlRequests()
```

<a id="sym-1503227"></a>

## FCurlSocketEventLoopHttpThread::ProcessCurlSocketEvent

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 236 · function

```
void FCurlSocketEventLoopHttpThread::ProcessCurlSocketEvent(curl_socket_t Socket,UE::EventLoop::ESocketIoRequestStatus Status,UE::EventLoop::EIOFlags Flags)
```

AST · строки 236–247

```
238 Если (Status != UE::EventLoop::ESocketIoRequestStatus::Ok)
240   Вызывает UE_LOGF(LogHttp, Warning, "Socket event request failed. Socket %p, Status: %ls", reinterpret_cast<void*>(Socket), *LexToString(Status))
241   Вызывает ProcessCurlSocketActions(CURL_SOCKET_TIMEOUT, 0)
243 Иначе
245   Вызывает ProcessCurlSocketActions(Socket, TranslateCurlSocketActionFlags(Flags))
```

<a id="sym-1503228"></a>

## FCurlSocketEventLoopHttpThread::ProcessCurlRequests

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.cpp, строка 249 · function

```
void FCurlSocketEventLoopHttpThread::ProcessCurlRequests()
```

AST · строки 249–295

```
251 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCurlSocketEventLoopHttpThread_ProcessCurlRequests)
253 Объявляет — bool CompletedRequest = false;
255 Цикл — for (;;)
257   Объявляет — int MsgsStillInQueue = 0;
258   Объявляет — CURLMsg* Message = curl_multi_info_read(FCurlHttpManager::GMultiHandle, &MsgsStillInQueue);
260   Если (Message == NULL)
262     Выходит из ближайшего цикла или switch — break;
265   Если (Message->msg == CURLMSG_DONE)
267     Объявляет — CURL* CompletedHandle = Message->easy_handle;
268     Вызывает curl_multi_remove_handle(FCurlHttpManager::GMultiHandle, CompletedHandle)
270     Объявляет — FHttpRequestCommon** Request = HandlesToRequests.Find(CompletedHandle);
271     Если (Request)
273       Объявляет — FCurlHttpRequest* CurlRequest = static_cast<FCurlHttpRequest*>(*Request);
274       Вызывает CurlRequest->MarkAsCompleted(Message->data.result)
276       Вызывает UE_LOGF(LogHttp, Verbose, "Request %p (easy handle:%p) has completed (code:%d) and has been marked as such", CurlRequest, CompletedHandle, (int32)Message->data.result)
278       Вызывает HandlesToRequests.Remove(CompletedHandle)
279       Записывает в CompletedRequest значение true
281     Иначе
283       Вызывает UE_LOGF(LogHttp, Warning, "Could not find mapping for completed request (easy handle: %p)", CompletedHandle)
289 Если (CompletedRequest)
291   Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
292   Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
293   Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503229"></a>

## FCurlSocketEventLoopHttpThread::FCurlSocketEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 34 · prototype

```
FCurlSocketEventLoopHttpThread::FCurlSocketEventLoopHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503211)

<a id="sym-1503230"></a>

## FCurlSocketEventLoopHttpThread::HttpThreadTick

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 38 · prototype

```
void FCurlSocketEventLoopHttpThread::HttpThreadTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503212)

Комментарий исходника

```
~ Begin FHttpThread Interface
```

<a id="sym-1503231"></a>

## FCurlSocketEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 39 · prototype

```
bool FCurlSocketEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503213)

<a id="sym-1503232"></a>

## FCurlSocketEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 40 · prototype

```
void FCurlSocketEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503214)

<a id="sym-1503233"></a>

## FCurlSocketEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 43 · prototype

```
void FCurlSocketEventLoopHttpThread::CreateEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503215)

<a id="sym-1503234"></a>

## FCurlSocketEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 44 · prototype

```
void FCurlSocketEventLoopHttpThread::DestroyEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503216)

<a id="sym-1503235"></a>

## FCurlSocketEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 45 · prototype

```
void FCurlSocketEventLoopHttpThread::UpdateEventLoopConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503217)

<a id="sym-1503236"></a>

## FCurlSocketEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 46 · prototype

```
UE::EventLoop::IEventLoop * FCurlSocketEventLoopHttpThread::GetEventLoop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503218)

<a id="sym-1503237"></a>

## FCurlSocketEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 47 · prototype

```
UE::EventLoop::IEventLoop & FCurlSocketEventLoopHttpThread::GetEventLoopChecked()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503219)

<a id="sym-1503238"></a>

## FCurlSocketEventLoopHttpThread::CurlSocketCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 49 · prototype

```
int FCurlSocketEventLoopHttpThread::CurlSocketCallback(CURL * CurlE,curl_socket_t Socket,int EventFlags,void * UserData,void * SocketData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503220)

<a id="sym-1503239"></a>

## FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 50 · prototype

```
int FCurlSocketEventLoopHttpThread::HandleCurlSocketCallback(CURL * CurlE,curl_socket_t Socket,int EventFlags,void * SocketData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503221)

<a id="sym-1503240"></a>

## FCurlSocketEventLoopHttpThread::CurlTimerCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 52 · prototype

```
int FCurlSocketEventLoopHttpThread::CurlTimerCallback(CURLM * CurlM,long TimeoutMS,void * UserData)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503223)

<a id="sym-1503241"></a>

## FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 53 · prototype

```
int FCurlSocketEventLoopHttpThread::HandleCurlTimerCallback(CURLM * CurlM,long TimeoutMS)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503224)

<a id="sym-1503242"></a>

## FCurlSocketEventLoopHttpThread::ProcessCurlSocketActions

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 55 · prototype

```
void FCurlSocketEventLoopHttpThread::ProcessCurlSocketActions(curl_socket_t Socket,int EventFlags)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503226)

<a id="sym-1503243"></a>

## FCurlSocketEventLoopHttpThread::ProcessCurlSocketEvent

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 56 · prototype

```
void FCurlSocketEventLoopHttpThread::ProcessCurlSocketEvent(curl_socket_t Socket,UE::EventLoop::ESocketIoRequestStatus Status,UE::EventLoop::EIOFlags Flags)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503227)

<a id="sym-1503244"></a>

## FCurlSocketEventLoopHttpThread::ProcessCurlRequests

Source/Runtime/Online/HTTP/Private/Curl/CurlSocketEventLoopHttpThread.h, строка 57 · prototype

```
void FCurlSocketEventLoopHttpThread::ProcessCurlRequests()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503228)

<a id="sym-1503245"></a>

## FHttpTaskTimerHandleEventLoop::FHttpTaskTimerHandleEventLoop

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 14 · function

```
FHttpTaskTimerHandleEventLoop::FHttpTaskTimerHandleEventLoop(UE::EventLoop::FTimerHandle InHandle)
```

AST · строки 14–17

```
15 Инициализирует — : Handle(InHandle)
16 Пустое тело функции.
```

<a id="sym-1503246"></a>

## FHttpTaskTimerHandleEventLoop::RemoveTaskFrom

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 19 · function

```
void FHttpTaskTimerHandleEventLoop::RemoveTaskFrom(FHttpThreadBase * HttpThreadBase)
```

Передаёт управление HttpThreadBase->RemoveTimerHandle с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает HttpThreadBase->RemoveTimerHandle(Handle)
```

<a id="sym-1503247"></a>

## FEventLoopHttpThread::FEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 29 · function

```
FEventLoopHttpThread::FEventLoopHttpThread()
```

AST · строки 29–32

```
31 Вызывает FPlatformHttp::AddDefaultUserAgentProjectComment(TEXT("http-eventloop"))
```

<a id="sym-1503248"></a>

## FEventLoopHttpThread::~FEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 34 · function

```
FEventLoopHttpThread::~FEventLoopHttpThread()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1503249"></a>

## FEventLoopHttpThread::StartThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 38 · function

```
void FEventLoopHttpThread::StartThread()
```

AST · строки 38–43

```
40 Вызывает CreateEventLoop()
41 Вызывает ResetTickTimer()
42 Вызывает FHttpThreadBase::StartThread()
```

<a id="sym-1503250"></a>

## FEventLoopHttpThread::StopThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 45 · function

```
void FEventLoopHttpThread::StopThread()
```

AST · строки 45–93

```
47 Объявляет — UE::EventLoop::IEventLoop* EventLoop = GetEventLoop();
48 Если (EventLoop)
50   Объявляет — UE::EventLoop::TEventLoop<UE::EventLoop::FIOManagerNull> ShutdownEventLoop;
51   Вызывает verify(ShutdownEventLoop.Init())
55   Вызывает EventLoop->RequestShutdown([&ShutdownEventLoop]() { ShutdownEventLoop.RequestShutdown(); })
60   Объявляет — const FTimespan ShutdownWarnTime = FTimespan::FromSeconds(10);
61   Объявляет — const double ShutdownStartTime = FPlatformTime::Seconds();
62   Вызывает ShutdownEventLoop.SetTimer([ShutdownStartTime]() { UE_LOGF(LogHttp, Warning, "Still waiting for event loop shutdown. Elapsed time: %f seconds", FPlatformTime::Seconds() - ShutdownStartTime); }, ShutdownWarnTime, true /* repeat */)
69   Если (NeedsSingleThreadTick())
72     Объявляет — const FTimespan HttpEventLoopTickFrequency = FTimespan::FromMilliseconds(1);
73     Вызывает ShutdownEventLoop.SetTimer([EventLoop]() { // Run the http event loop waiting 0ms for IO. EventLoop->RunOnce(FTimespan::Zero()); }, HttpEventLoopTickFrequency, true /* repeat */)
83   Вызывает ShutdownEventLoop.Run()
87 Вызывает FHttpThreadBase::StopThread()
89 Если (EventLoop)
91   Вызывает DestroyEventLoop()
```

<a id="sym-1503251"></a>

## FEventLoopHttpThread::StopThread::__anond69520ea0102

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 55 · function

```
FEventLoopHttpThread::StopThread::__anond69520ea0102()
```

Лямбда AST · строки 55–57

```
55 Захват лямбды — [&ShutdownEventLoop]
56 Вызывает ShutdownEventLoop.RequestShutdown()
```

<a id="sym-1503252"></a>

## FEventLoopHttpThread::StopThread::__anond69520ea0202

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 63 · function

```
FEventLoopHttpThread::StopThread::__anond69520ea0202()
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [ShutdownStartTime]
64 Вызывает UE_LOGF(LogHttp, Warning, "Still waiting for event loop shutdown. Elapsed time: %f seconds", FPlatformTime::Seconds() - ShutdownStartTime)
```

<a id="sym-1503253"></a>

## FEventLoopHttpThread::StopThread::__anond69520ea0302

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 74 · function

```
FEventLoopHttpThread::StopThread::__anond69520ea0302()
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [EventLoop]
76 Вызывает EventLoop->RunOnce(FTimespan::Zero())
```

<a id="sym-1503254"></a>

## FEventLoopHttpThread::UpdateConfigs

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 95 · function

```
void FEventLoopHttpThread::UpdateConfigs()
```

AST · строки 95–100

```
97 Вызывает ResetTickTimer()
98 Вызывает UpdateEventLoopConfigs()
99 Вызывает FHttpThreadBase::UpdateConfigs()
```

<a id="sym-1503255"></a>

## FEventLoopHttpThread::AddRequest

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 102 · function

```
void FEventLoopHttpThread::AddRequest(FHttpRequestCommon * Request)
```

AST · строки 102–117

```
104 Вызывает FHttpThreadBase::AddRequest(Request)
106 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FEventLoopHttpThread_AddRequest)
107 Если (UE::EventLoop::IEventLoop* EventLoop = GetEventLoop())
110   Вызывает EventLoop->PostAsyncTask([this]() { TArray<FHttpRequestCommon*> RequestsToCancel; TArray<FHttpRequestCommon*> RequestsToComplete; Process(RequestsToCancel, RequestsToComplete); })
```

<a id="sym-1503256"></a>

## FEventLoopHttpThread::AddRequest::__anond69520ea0402

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 111 · function

```
FEventLoopHttpThread::AddRequest::__anond69520ea0402()
```

Лямбда AST · строки 111–115

```
110 Захват лямбды — [this]
112 Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
113 Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
114 Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503257"></a>

## FEventLoopHttpThread::CancelRequest

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 119 · function

```
void FEventLoopHttpThread::CancelRequest(FHttpRequestCommon * Request)
```

AST · строки 119–133

```
121 Вызывает FHttpThreadBase::CancelRequest(Request)
123 Если (UE::EventLoop::IEventLoop* EventLoop = GetEventLoop())
126   Вызывает EventLoop->PostAsyncTask([this]() { TArray<FHttpRequestCommon*> RequestsToCancel; TArray<FHttpRequestCommon*> RequestsToComplete; Process(RequestsToCancel, RequestsToComplete); })
```

<a id="sym-1503258"></a>

## FEventLoopHttpThread::CancelRequest::__anond69520ea0502

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 127 · function

```
FEventLoopHttpThread::CancelRequest::__anond69520ea0502()
```

Лямбда AST · строки 127–131

```
126 Захват лямбды — [this]
128 Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
129 Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
130 Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503259"></a>

## FEventLoopHttpThread::GetCompletedRequests

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 135 · function

```
void FEventLoopHttpThread::GetCompletedRequests(TArray<FHttpRequestCommon * > & OutCompletedRequests)
```

Передаёт управление FHttpThreadBase::GetCompletedRequests с аргументами OutCompletedRequests. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает FHttpThreadBase::GetCompletedRequests(OutCompletedRequests)
```

<a id="sym-1503260"></a>

## FEventLoopHttpThread::Tick

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 140 · function

```
void FEventLoopHttpThread::Tick()
```

AST · строки 140–149

```
142 Вызывает FHttpThreadBase::Tick()
144 Если (ensure(NeedsSingleThreadTick()))
147   Вызывает GetEventLoopChecked().RunOnce(FTimespan::Zero())
```

<a id="sym-1503261"></a>

## FEventLoopHttpThread::Init

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 151 · function

```
bool FEventLoopHttpThread::Init()
```

AST · строки 151–160

```
153 Если (!GetEventLoopChecked().Init())
155   Вызывает UE_LOGF(LogHttp, Error, "Failed to initialize the event loop.")
156   Возвращает false
159 Возвращает FHttpThreadBase::Init()
```

<a id="sym-1503262"></a>

## FEventLoopHttpThread::Run

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 162 · function

```
uint32 FEventLoopHttpThread::Run()
```

AST · строки 162–166

```
164 Вызывает GetEventLoopChecked().Run()
165 Возвращает 0
```

<a id="sym-1503263"></a>

## FEventLoopHttpThread::ResetTickTimer

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 168 · function

```
void FEventLoopHttpThread::ResetTickTimer()
```

AST · строки 168–181

```
170 Объявляет — UE::EventLoop::IEventLoop& EventLoop = GetEventLoopChecked();
171 Вызывает EventLoop.ClearTimer(RequestTickTimer)
173 Записывает в RequestTickTimer значение EventLoop.SetTimer([this]() { TArray<FHttpRequestCommon*> RequestsToCancel; TArray<FHttpRequestCommon*> RequestsToComplete; Process(RequestsToCancel, RequestsToComplete); }, FTimespan::FromSeconds(FHttpModule::Get().GetHttpEventLoopThreadTickIntervalInSeconds()), true /* repeat */)
```

<a id="sym-1503264"></a>

## FEventLoopHttpThread::ResetTickTimer::__anond69520ea0602

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 174 · function

```
FEventLoopHttpThread::ResetTickTimer::__anond69520ea0602()
```

Лямбда AST · строки 174–178

```
173 Захват лямбды — [this]
175 Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
176 Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
177 Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503265"></a>

## FEventLoopHttpThread::AddHttpThreadTask

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 183 · function

```
TSharedPtr<IHttpTaskTimerHandle> FEventLoopHttpThread::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay)
```

AST · строки 183–187

```
185 Объявляет — UE::EventLoop::IEventLoop& EventLoop = GetEventLoopChecked();
186 Возвращает MakeShared<FHttpTaskTimerHandleEventLoop>(EventLoop.SetTimer(Task, FTimespan::FromSeconds(InDelay)))
```

<a id="sym-1503266"></a>

## FEventLoopHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 189 · function

```
void FEventLoopHttpThread::RemoveTimerHandle(FTSTicker::FDelegateHandle DelegateHandle)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает checkNoEntry()
```

<a id="sym-1503267"></a>

## FEventLoopHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.cpp, строка 194 · function

```
void FEventLoopHttpThread::RemoveTimerHandle(UE::EventLoop::FTimerHandle EventLoopTimerHandle)
```

AST · строки 194–198

```
196 Объявляет — UE::EventLoop::IEventLoop& EventLoop = GetEventLoopChecked();
197 Вызывает EventLoop.ClearTimer(EventLoopTimerHandle)
```

<a id="sym-1503268"></a>

## FEventLoopHttpThread::FEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 13 · prototype

```
FEventLoopHttpThread::FEventLoopHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503247)

<a id="sym-1503269"></a>

## FEventLoopHttpThread::~FEventLoopHttpThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 14 · prototype

```
FEventLoopHttpThread::~FEventLoopHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503248)

<a id="sym-1503270"></a>

## FEventLoopHttpThread::StartThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 16 · prototype

```
void FEventLoopHttpThread::StartThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503249)

<a id="sym-1503271"></a>

## FEventLoopHttpThread::StopThread

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 17 · prototype

```
void FEventLoopHttpThread::StopThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503250)

<a id="sym-1503272"></a>

## FEventLoopHttpThread::UpdateConfigs

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 18 · prototype

```
void FEventLoopHttpThread::UpdateConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503254)

<a id="sym-1503273"></a>

## FEventLoopHttpThread::AddRequest

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 19 · prototype

```
void FEventLoopHttpThread::AddRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503255)

<a id="sym-1503274"></a>

## FEventLoopHttpThread::CancelRequest

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 20 · prototype

```
void FEventLoopHttpThread::CancelRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503257)

<a id="sym-1503275"></a>

## FEventLoopHttpThread::GetCompletedRequests

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 21 · prototype

```
void FEventLoopHttpThread::GetCompletedRequests(TArray<FHttpRequestCommon * > & OutCompletedRequests)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503259)

<a id="sym-1503276"></a>

## FEventLoopHttpThread::Tick

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 25 · prototype

```
void FEventLoopHttpThread::Tick()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503260)

Комментарий исходника

```
~ Begin FSingleThreadRunnable Interface
Cannot be overridden to ensure identical behavior with the threaded tick
```

<a id="sym-1503277"></a>

## FEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 29 · prototype

```
void FEventLoopHttpThread::CreateEventLoop()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503278"></a>

## FEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 30 · prototype

```
void FEventLoopHttpThread::DestroyEventLoop()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503279"></a>

## FEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 31 · prototype

```
void FEventLoopHttpThread::UpdateEventLoopConfigs()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503280"></a>

## FEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 32 · prototype

```
UE::EventLoop::IEventLoop * FEventLoopHttpThread::GetEventLoop()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503281"></a>

## FEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 33 · prototype

```
UE::EventLoop::IEventLoop & FEventLoopHttpThread::GetEventLoopChecked()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503282"></a>

## FEventLoopHttpThread::Init

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 36 · prototype

```
bool FEventLoopHttpThread::Init()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503261)

Комментарий исходника

```
~ Begin FRunnable Interface
```

<a id="sym-1503283"></a>

## FEventLoopHttpThread::Run

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 38 · prototype

```
uint32 FEventLoopHttpThread::Run()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503262)

Комментарий исходника

```
Cannot be overridden to ensure identical behavior with the single threaded tick
```

<a id="sym-1503284"></a>

## FEventLoopHttpThread::ResetTickTimer

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 41 · prototype

```
void FEventLoopHttpThread::ResetTickTimer()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503263)

<a id="sym-1503285"></a>

## FEventLoopHttpThread::AddHttpThreadTask

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 43 · prototype

```
TSharedPtr<IHttpTaskTimerHandle> FEventLoopHttpThread::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503265)

<a id="sym-1503286"></a>

## FEventLoopHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 45 · prototype

```
void FEventLoopHttpThread::RemoveTimerHandle(FTSTicker::FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503266)

<a id="sym-1503287"></a>

## FEventLoopHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/EventLoopHttpThread.h, строка 47 · prototype

```
void FEventLoopHttpThread::RemoveTimerHandle(UE::EventLoop::FTimerHandle EventLoopTimerHandle)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503267)

<a id="sym-1503288"></a>

## __anonc4b101490111::Split

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 37 · function

```
bool __anonc4b101490111::Split(const FStringView SourceString,const FStringView SplitString,FStringView & OutLeft,FStringView & OutRight)
```

AST · строки 37–69

```
39 Если (SourceString.IsEmpty() || SplitString.IsEmpty() || SourceString.Len() < SplitString.Len())
41   Возвращает false
44 Цикл — for (int32 SourceIndex = 0; SourceIndex + SplitString.Len() <= SourceString.Len(); ++SourceIndex)
47   Объявляет — bool bWasMatch = true;
50   Цикл — for (int32 SplitIndex = 0; SplitIndex < SplitString.Len(); ++SplitIndex)
52     Если (SourceString[SourceIndex + SplitIndex] != SplitString[SplitIndex])
54       Записывает в bWasMatch значение false
55       Выходит из ближайшего цикла или switch — break;
60   Если (bWasMatch)
62     Записывает в OutLeft значение SourceString.Left(SourceIndex)
63     Записывает в OutRight значение SourceString.RightChop(SourceIndex + SplitString.Len())
64     Возвращает true
68 Возвращает false
```

<a id="sym-1503289"></a>

## __anonc4b101490111::Split

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 80 · function

```
bool __anonc4b101490111::Split(const FStringView SourceString,const TCHAR SplitChar,FStringView & Left,FStringView & Right)
```

AST · строки 80–91

```
82 Объявляет — int32 Position = INDEX_NONE;
83 Если (SourceString.FindChar(SplitChar, Position) && Position != INDEX_NONE)
85   Записывает в Left значение SourceString.Left(Position)
86   Записывает в Right значение SourceString.RightChop(Position + 1)
87   Возвращает true
90 Возвращает false
```

<a id="sym-1503290"></a>

## FGenericPlatformHttpRequest::GetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 101 · function

```
const FString & FGenericPlatformHttpRequest::GetURL() const
```

Границы Ctags · строки 101–101

```
101 Возвращает URL
```

<a id="sym-1503291"></a>

## FGenericPlatformHttpRequest::GetURLParameter

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 102 · function

```
FString FGenericPlatformHttpRequest::GetURLParameter(const FString & ParameterName) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает TEXT("")
```

<a id="sym-1503292"></a>

## FGenericPlatformHttpRequest::GetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 103 · function

```
FString FGenericPlatformHttpRequest::GetHeader(const FString & HeaderName) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает TEXT("")
```

<a id="sym-1503293"></a>

## FGenericPlatformHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 104 · function

```
TArray<FString> FGenericPlatformHttpRequest::GetAllHeaders() const
```

AST · строки 104–104

```
104 Возвращает TArray<FString>()
```

<a id="sym-1503294"></a>

## FGenericPlatformHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 105 · function

```
FString FGenericPlatformHttpRequest::GetContentType() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает TEXT("")
```

<a id="sym-1503295"></a>

## FGenericPlatformHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 106 · function

```
uint64 FGenericPlatformHttpRequest::GetContentLength() const
```

AST · строки 106–106

```
106 Возвращает 0
```

<a id="sym-1503296"></a>

## FGenericPlatformHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 107 · function

```
const TArray<uint8> & FGenericPlatformHttpRequest::GetContent() const
```

Границы Ctags · строки 107–107

```
107 Объявляет — static TArray<uint8> Temp;
107 Возвращает Temp
```

<a id="sym-1503297"></a>

## FGenericPlatformHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 110 · function

```
FString FGenericPlatformHttpRequest::GetVerb() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает TEXT("")
```

<a id="sym-1503298"></a>

## FGenericPlatformHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 111 · function

```
void FGenericPlatformHttpRequest::SetVerb(const FString & Verb)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1503299"></a>

## FGenericPlatformHttpRequest::SetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 112 · function

```
void FGenericPlatformHttpRequest::SetURL(const FString & InURL)
```

Выполняет присваивание URL из InURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в URL значение InURL
```

<a id="sym-1503300"></a>

## FGenericPlatformHttpRequest::GetOption

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 113 · function

```
FString FGenericPlatformHttpRequest::GetOption(const FName Option) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает TEXT("")
```

<a id="sym-1503301"></a>

## FGenericPlatformHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 114 · function

```
void FGenericPlatformHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1503302"></a>

## FGenericPlatformHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 115 · function

```
void FGenericPlatformHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1503303"></a>

## FGenericPlatformHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 116 · function

```
void FGenericPlatformHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1503304"></a>

## FGenericPlatformHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 117 · function

```
void FGenericPlatformHttpRequest::SetContentAsString(const FString & ContentString)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1503305"></a>

## FGenericPlatformHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 118 · function

```
bool FGenericPlatformHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-1503306"></a>

## FGenericPlatformHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 119 · function

```
bool FGenericPlatformHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1503307"></a>

## FGenericPlatformHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 120 · function

```
bool FGenericPlatformHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-1503308"></a>

## FGenericPlatformHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 121 · function

```
void FGenericPlatformHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1503309"></a>

## FGenericPlatformHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 122 · function

```
void FGenericPlatformHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1503310"></a>

## FGenericPlatformHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 123 · function

```
bool FGenericPlatformHttpRequest::ProcessRequest()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-1503311"></a>

## FGenericPlatformHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 124 · function

```
void FGenericPlatformHttpRequest::CancelRequest()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1503312"></a>

## FGenericPlatformHttpRequest::GetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 125 · function

```
EHttpRequestStatus::Type FGenericPlatformHttpRequest::GetStatus() const
```

AST · строки 125–125

```
125 Возвращает EHttpRequestStatus::NotStarted
```

<a id="sym-1503313"></a>

## FGenericPlatformHttpRequest::GetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 126 · function

```
EHttpFailureReason FGenericPlatformHttpRequest::GetFailureReason() const
```

AST · строки 126–126

```
126 Возвращает EHttpFailureReason::None
```

<a id="sym-1503314"></a>

## FGenericPlatformHttpRequest::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 127 · function

```
const FString & FGenericPlatformHttpRequest::GetEffectiveURL() const
```

Границы Ctags · строки 127–127

```
127 Возвращает EffectiveURL
```

<a id="sym-1503315"></a>

## FGenericPlatformHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 128 · function

```
const FHttpResponsePtr FGenericPlatformHttpRequest::GetResponse() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 128–128

```
128 Возвращает nullptr
```

<a id="sym-1503316"></a>

## FGenericPlatformHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 129 · function

```
void FGenericPlatformHttpRequest::Tick(float DeltaSeconds)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1503317"></a>

## FGenericPlatformHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 130 · function

```
float FGenericPlatformHttpRequest::GetElapsedTime() const
```

AST · строки 130–130

```
130 Возвращает 0.0f
```

<a id="sym-1503318"></a>

## FGenericPlatformHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 131 · function

```
void FGenericPlatformHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InDelegateThreadPolicy)
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1503319"></a>

## FGenericPlatformHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 132 · function

```
EHttpRequestDelegateThreadPolicy FGenericPlatformHttpRequest::GetDelegateThreadPolicy() const
```

AST · строки 132–132

```
132 Возвращает EHttpRequestDelegateThreadPolicy::CompleteOnGameThread
```

<a id="sym-1503320"></a>

## FGenericPlatformHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 133 · function

```
void FGenericPlatformHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1503321"></a>

## FGenericPlatformHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 134 · function

```
EHttpRequestPriority FGenericPlatformHttpRequest::GetPriority() const
```

AST · строки 134–134

```
134 Возвращает EHttpRequestPriority::Normal
```

<a id="sym-1503322"></a>

## FGenericPlatformHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 135 · function

```
void FGenericPlatformHttpRequest::SetTimeout(float InTimeoutSecs)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1503323"></a>

## FGenericPlatformHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 136 · function

```
void FGenericPlatformHttpRequest::ClearTimeout()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1503324"></a>

## FGenericPlatformHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 137 · function

```
void FGenericPlatformHttpRequest::ResetTimeoutStatus()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1503325"></a>

## FGenericPlatformHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 138 · function

```
TOptional<float> FGenericPlatformHttpRequest::GetTimeout() const
```

AST · строки 138–138

```
138 Возвращает TOptional<float>()
```

<a id="sym-1503326"></a>

## FGenericPlatformHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 139 · function

```
void FGenericPlatformHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1503327"></a>

## FGenericPlatformHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 140 · function

```
void FGenericPlatformHttpRequest::ProcessRequestUntilComplete()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1503328"></a>

## FDefaultUserAgentBuilder::FDefaultUserAgentBuilder

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 147 · function

```
FDefaultUserAgentBuilder::FDefaultUserAgentBuilder()
```

Границы Ctags · строки 147–163

```
162 Пустое тело функции.
```

<a id="sym-1503329"></a>

## FDefaultUserAgentBuilder::BuildUserAgentString

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 165 · function

```
FString FDefaultUserAgentBuilder::BuildUserAgentString(const TSet<FString> * AllowedProjectCommentsFilter,const TSet<FString> * AllowedPlatformCommentsFilter) const
```

AST · строки 165–175

```
168 Возвращает FString::Printf(TEXT("%s/%s%s %s/%s%s"), *FGenericPlatformHttp::EscapeUserAgentString(ProjectName), *FGenericPlatformHttp::EscapeUserAgentString(ProjectVersion), *BuildCommentString(ProjectComments, AllowedProjectCommentsFilter), *FGenericPlatformHttp::EscapeUserAgentString(PlatformName), *FGenericPlatformHttp::EscapeUserAgentString(PlatformVersion), *BuildCommentString(PlatformComments, AllowedPlatformCommentsFilter))
```

<a id="sym-1503330"></a>

## FDefaultUserAgentBuilder::SetProjectName

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 177 · function

```
void FDefaultUserAgentBuilder::SetProjectName(const FString & InProjectName)
```

AST · строки 177–181

```
179 Записывает в ProjectName значение InProjectName
180 Операция — ++AgentVersion
```

<a id="sym-1503331"></a>

## FDefaultUserAgentBuilder::SetProjectVersion

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 183 · function

```
void FDefaultUserAgentBuilder::SetProjectVersion(const FString & InProjectVersion)
```

AST · строки 183–187

```
185 Записывает в ProjectVersion значение InProjectVersion
186 Операция — ++AgentVersion
```

<a id="sym-1503332"></a>

## FDefaultUserAgentBuilder::AddProjectComment

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 189 · function

```
void FDefaultUserAgentBuilder::AddProjectComment(const FString & InComment)
```

AST · строки 189–193

```
191 Вызывает ProjectComments.AddUnique(InComment)
192 Операция — ++AgentVersion
```

<a id="sym-1503333"></a>

## FDefaultUserAgentBuilder::SetPlatformName

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 195 · function

```
void FDefaultUserAgentBuilder::SetPlatformName(const FString & InPlatformName)
```

AST · строки 195–199

```
197 Записывает в PlatformName значение InPlatformName
198 Операция — ++AgentVersion
```

<a id="sym-1503334"></a>

## FDefaultUserAgentBuilder::SetPlatformVersion

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 201 · function

```
void FDefaultUserAgentBuilder::SetPlatformVersion(const FString & InPlatformVersion)
```

AST · строки 201–205

```
203 Записывает в PlatformVersion значение InPlatformVersion
204 Операция — ++AgentVersion
```

<a id="sym-1503335"></a>

## FDefaultUserAgentBuilder::AddPlatformComment

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 207 · function

```
void FDefaultUserAgentBuilder::AddPlatformComment(const FString & InComment)
```

AST · строки 207–211

```
209 Вызывает PlatformComments.AddUnique(InComment)
210 Операция — ++AgentVersion
```

<a id="sym-1503336"></a>

## FDefaultUserAgentBuilder::GetAgentVersion

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 213 · function

```
uint32 FDefaultUserAgentBuilder::GetAgentVersion() const
```

AST · строки 213–216

```
215 Возвращает AgentVersion
```

<a id="sym-1503337"></a>

## FDefaultUserAgentBuilder::BuildCommentString

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 218 · function

```
FString FDefaultUserAgentBuilder::BuildCommentString(const TArray<FString> & Comments,const TSet<FString> * AllowedCommentsFilter)
```

AST · строки 218–237

```
220 Объявляет — TArray<FString> FilteredComments;
221 Вызывает Algo::TransformIf(Comments, FilteredComments, [AllowedCommentsFilter](const FString& Comment) -> bool { return !AllowedCommentsFilter || AllowedCommentsFilter->Contains(Comment); }, [](const FString& UnsanitizedComment) { FString SanitizedComment = UnsanitizedComment; SanitizedComment.ReplaceInline(TEXT("("), TEXT("")); SanitizedComment.ReplaceInline(TEXT(")"), TEXT("")); SanitizedComment.ReplaceInline(TEXT(";"), TEXT("")); return SanitizedComment; } )
236 Возвращает !FilteredComments.IsEmpty() ? FString::Printf(TEXT(" (%s)"), *FString::Join(FilteredComments, TEXT("; "))) : FString()
```

<a id="sym-1503338"></a>

## FDefaultUserAgentBuilder::BuildCommentString::__anonc4b101490202

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 223 · function

```
bool FDefaultUserAgentBuilder::BuildCommentString::__anonc4b101490202(const FString& Comment)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [AllowedCommentsFilter]
224 Возвращает !AllowedCommentsFilter || AllowedCommentsFilter->Contains(Comment)
```

<a id="sym-1503339"></a>

## FDefaultUserAgentBuilder::BuildCommentString::__anonc4b101490302

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 227 · function

```
FDefaultUserAgentBuilder::BuildCommentString::__anonc4b101490302(const FString& UnsanitizedComment)
```

Лямбда AST · строки 227–233

```
226 Захват лямбды — []
228 Объявляет — FString SanitizedComment = UnsanitizedComment;
229 Вызывает SanitizedComment.ReplaceInline(TEXT("("), TEXT(""))
230 Вызывает SanitizedComment.ReplaceInline(TEXT(")"), TEXT(""))
231 Вызывает SanitizedComment.ReplaceInline(TEXT(";"), TEXT(""))
232 Возвращает SanitizedComment
```

<a id="sym-1503340"></a>

## FUserAgentImpl::Get

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 242 · function

```
FUserAgentImpl & FUserAgentImpl::Get()
```

Границы Ctags · строки 242–246

```
244 Объявляет — static FUserAgentImpl Instance;
245 Возвращает Instance
```

<a id="sym-1503341"></a>

## FUserAgentImpl::FUserAgentImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 248 · function

```
FUserAgentImpl::FUserAgentImpl()
```

AST · строки 248–254

```
249 Инициализирует — : RWLock() , bCachedCommentsEnabled(false)
252 Записывает в CachedUserAgent значение BuildUserAgentString()
253 Вызывает CVarDefaultUserAgentCommentsEnabled->OnChangedDelegate().AddRaw(this, &FUserAgentImpl::OnCommentsEnabledChanged)
```

<a id="sym-1503342"></a>

## FUserAgentImpl::AddProjectComment

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 256 · function

```
void FUserAgentImpl::AddProjectComment(const FString & Comment)
```

AST · строки 256–261

```
258 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
259 Вызывает Builder.AddProjectComment(Comment)
260 Записывает в CachedUserAgent значение BuildUserAgentString()
```

<a id="sym-1503343"></a>

## FUserAgentImpl::AddPlatformComment

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 263 · function

```
void FUserAgentImpl::AddPlatformComment(const FString & Comment)
```

AST · строки 263–268

```
265 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
266 Вызывает Builder.AddPlatformComment(Comment)
267 Записывает в CachedUserAgent значение BuildUserAgentString()
```

<a id="sym-1503344"></a>

## FUserAgentImpl::GetUserAgent

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 270 · function

```
FString FUserAgentImpl::GetUserAgent()
```

AST · строки 270–274

```
272 Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
273 Возвращает CachedUserAgent
```

<a id="sym-1503345"></a>

## FUserAgentImpl::GetBuilder

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 276 · function

```
FDefaultUserAgentBuilder FUserAgentImpl::GetBuilder()
```

AST · строки 276–280

```
278 Объявляет — FRWScopeLock ReadLock(RWLock, SLT_ReadOnly);
279 Возвращает Builder
```

<a id="sym-1503346"></a>

## FUserAgentImpl::GetAgentVersion

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 282 · function

```
uint32 FUserAgentImpl::GetAgentVersion()
```

Возвращает результат Builder.GetAgentVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает Builder.GetAgentVersion()
```

<a id="sym-1503347"></a>

## FUserAgentImpl::BuildUserAgentString

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 288 · function

```
FString FUserAgentImpl::BuildUserAgentString()
```

AST · строки 288–300

```
290 Если (CVarDefaultUserAgentCommentsEnabled.GetValueOnAnyThread())
292   Возвращает Builder.BuildUserAgentString()
294 Иначе
297   Объявляет — TSet<FString> AllowedCommentsFilter;
298   Возвращает Builder.BuildUserAgentString(&AllowedCommentsFilter, &AllowedCommentsFilter)
```

<a id="sym-1503348"></a>

## FUserAgentImpl::OnCommentsEnabledChanged

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 302 · function

```
void FUserAgentImpl::OnCommentsEnabledChanged(IConsoleVariable *)
```

AST · строки 302–306

```
304 Объявляет — FRWScopeLock WriteLock(RWLock, SLT_Write);
305 Записывает в CachedUserAgent значение BuildUserAgentString()
```

<a id="sym-1503349"></a>

## FGenericPlatformHttp::Init

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 314 · function

```
void FGenericPlatformHttp::Init()
```

Передаёт управление FUserAgentImpl::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–318

```
317 Вызывает FUserAgentImpl::Get()
```

<a id="sym-1503350"></a>

## FGenericPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 320 · function

```
void FGenericPlatformHttp::Shutdown()
```

AST · строки 320–322

```
321 Пустое тело функции.
```

<a id="sym-1503351"></a>

## FGenericPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 324 · function

```
IHttpRequest * FGenericPlatformHttp::ConstructRequest()
```

AST · строки 324–327

```
326 Возвращает new FGenericPlatformHttpRequest()
```

<a id="sym-1503352"></a>

## IsAllowedChar

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 329 · function

```
bool IsAllowedChar(UTF8CHAR LookupChar)
```

AST · строки 329–348

```
331 Объявляет — static char AllowedChars[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.~";
332 Объявляет — static bool bTableFilled = false;
333 Объявляет — static bool AllowedTable[256] = { false };
335 Если (!bTableFilled)
337   Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(AllowedChars) - 1; ++Idx) // -1 to avoid trailing 0
339     Объявляет — uint8 AllowedCharIdx = static_cast<uint8>(AllowedChars[Idx]);
340     Вызывает check(AllowedCharIdx < UE_ARRAY_COUNT(AllowedTable))
341     Записывает в AllowedTable[AllowedCharIdx] значение true
344   Записывает в bTableFilled значение true
347 Возвращает AllowedTable[LookupChar]
```

<a id="sym-1503353"></a>

## FGenericPlatformHttp::UrlEncode

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 350 · function

```
FString FGenericPlatformHttp::UrlEncode(const FStringView UnencodedString)
```

AST · строки 350–384

```
352 Объявляет — FString EncodedString;
353 Вызывает EncodedString.Reserve(UnencodedString.Len())
355 Объявляет — UTF8CHAR Utf8ConvertedChar[4] = {};
356 Объявляет — TCHAR HexChars[3] = { TCHAR('%') };
358 Перебор — for (const TCHAR& InChar : UnencodedString)
360   Вызывает verify(FPlatformString::Convert(Utf8ConvertedChar, sizeof(Utf8ConvertedChar), &InChar, 1))
361   Цикл — for (int32 ByteIdx = 0; ByteIdx < sizeof(Utf8ConvertedChar); ++ByteIdx)
363     Объявляет — UTF8CHAR ByteToEncode = Utf8ConvertedChar[ByteIdx];
364     Записывает в Utf8ConvertedChar[ByteIdx] значение UTF8CHAR('\0')
365     Если (ByteToEncode == '\0')
367       Выходит из ближайшего цикла или switch — break;
369     Иначе
369       Если (IsAllowedChar(ByteToEncode))
373         Вызывает EncodedString.AppendChar(InChar)
375       Иначе
377         Вызывает UE::String::BytesToHex(MakeArrayView((uint8*)&ByteToEncode, 1), &HexChars[1])
378         Вызывает EncodedString.AppendChars(HexChars, 3)
383 Возвращает EncodedString
```

<a id="sym-1503354"></a>

## FGenericPlatformHttp::UrlDecode

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 386 · function

```
FString FGenericPlatformHttp::UrlDecode(const FStringView EncodedString)
```

AST · строки 386–450

```
388 Объявляет — FTCHARToUTF8 Converter(EncodedString.GetData(), EncodedString.Len());
389 Объявляет — const UTF8CHAR* UTF8Data = (UTF8CHAR*)Converter.Get();
391 Объявляет — TArray<UTF8CHAR> Data;
392 Вызывает Data.Reserve(EncodedString.Len())
394 Цикл — for (int32 CharIdx = 0; CharIdx < Converter.Length();)
396   Если (UTF8Data[CharIdx] == '%')
398     Объявляет — int32 Value = 0;
399     Если (CharIdx < Converter.Length() - 1 && UTF8Data[CharIdx + 1] == 'u')
401       Если (CharIdx <= Converter.Length() - 6)
404         Записывает в Value значение FParse::HexDigit(static_cast<TCHAR>(UTF8Data[CharIdx + 2])) << 12
405         Обновляет Value операцией += с FParse::HexDigit(static_cast<TCHAR>(UTF8Data[CharIdx + 3])) << 8
406         Обновляет Value операцией += с FParse::HexDigit(static_cast<TCHAR>(UTF8Data[CharIdx + 4])) << 4
407         Обновляет Value операцией += с FParse::HexDigit(static_cast<TCHAR>(UTF8Data[CharIdx + 5]))
408         Обновляет CharIdx операцией += с 6
410         Объявляет — UTF8CHAR Buffer[8] = {};
411         Объявляет — UTF8CHAR* BufferPtr = Buffer;
412         Объявляет — const int32 Len = UE_ARRAY_COUNT(Buffer);
413         Объявляет — const UTF8CHAR* BufferEnd = FPlatformString::Convert(BufferPtr, Len, (UTF32CHAR*)&Value, 1);
414         Вызывает check(BufferEnd)
416         Вызывает Data.Append(Buffer, (int32)(BufferEnd - BufferPtr))
418       Иначе
421         Операция — CharIdx++
422         Переходит к следующей итерации — continue;
425     Иначе
425       Если (CharIdx <= Converter.Length() - 3)
428         Записывает в Value значение FParse::HexDigit(static_cast<TCHAR>(UTF8Data[CharIdx + 1])) << 4
429         Обновляет Value операцией += с FParse::HexDigit(static_cast<TCHAR>(UTF8Data[CharIdx + 2]))
430         Обновляет CharIdx операцией += с 3
431         Вызывает Data.Add((UTF8CHAR)(Value))
433       Иначе
436         Операция — CharIdx++
437         Переходит к следующей итерации — continue;
440   Иначе
443     Вызывает Data.Add(UTF8Data[CharIdx])
444     Операция — CharIdx++
448 Вызывает Data.Add(UTF8TEXT('\0'))
449 Возвращает FString(UTF8_TO_TCHAR(Data.GetData()))
```

<a id="sym-1503355"></a>

## FGenericPlatformHttp::HtmlEncode

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 452 · function

```
FString FGenericPlatformHttp::HtmlEncode(const FStringView UnencodedString)
```

AST · строки 452–471

```
454 Объявляет — FString EncodedString;
455 Вызывает EncodedString.Reserve(UnencodedString.Len())
457 Цикл — for ( int32 Index = 0; Index != UnencodedString.Len(); ++Index )
459   Выбор ветви — switch ( UnencodedString[Index] )
461     Ветка '&'
461       Вызывает EncodedString.Append(TEXT("&amp;"))
461       Выходит из ближайшего цикла или switch — break;
462     Ветка '\"'
462       Вызывает EncodedString.Append(TEXT("&quot;"))
462       Выходит из ближайшего цикла или switch — break;
463     Ветка '\''
463       Вызывает EncodedString.Append(TEXT("&apos;"))
463       Выходит из ближайшего цикла или switch — break;
464     Ветка '<'
464       Вызывает EncodedString.Append(TEXT("&lt;"))
464       Выходит из ближайшего цикла или switch — break;
465     Ветка '>'
465       Вызывает EncodedString.Append(TEXT("&gt;"))
465       Выходит из ближайшего цикла или switch — break;
466     Ветка default
466       Вызывает EncodedString.AppendChar(UnencodedString[Index])
466       Выходит из ближайшего цикла или switch — break;
470 Возвращает EncodedString
```

<a id="sym-1503356"></a>

## FGenericPlatformHttp::GetUrlDomainAndPort

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 473 · function

```
FString FGenericPlatformHttp::GetUrlDomainAndPort(const FStringView Url)
```

AST · строки 473–494

```
475 Объявляет — FStringView Protocol;
476 Объявляет — FStringView DomainAndPort;
478 Если (!Split(Url, TEXT("://"), Protocol, DomainAndPort))
480   Записывает в DomainAndPort значение Url
483 Цикл — for (int32 Index = 0; Index < DomainAndPort.Len(); ++Index)
485   Объявляет — TCHAR Character = DomainAndPort[Index];
486   Если (Character == TEXT('/') || Character == TEXT('?') || Character == TEXT('#'))
488     Вызывает DomainAndPort.LeftInline(Index)
489     Выходит из ближайшего цикла или switch — break;
493 Возвращает FString(DomainAndPort)
```

<a id="sym-1503357"></a>

## FGenericPlatformHttp::GetUrlDomain

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 496 · function

```
FString FGenericPlatformHttp::GetUrlDomain(const FStringView Url)
```

AST · строки 496–517

```
498 Объявляет — FStringView Protocol;
499 Объявляет — FStringView Domain;
501 Если (!Split(Url, TEXT("://"), Protocol, Domain))
503   Записывает в Domain значение Url
506 Цикл — for (int32 Index = 0; Index < Domain.Len(); ++Index)
508   Объявляет — TCHAR Character = Domain[Index];
509   Если (Character == TEXT('/') || Character == TEXT('?') || Character == TEXT(':') || Character == TEXT('#'))
511     Вызывает Domain.LeftInline(Index)
512     Выходит из ближайшего цикла или switch — break;
516 Возвращает FString(Domain)
```

<a id="sym-1503358"></a>

## FGenericPlatformHttp::GetUrlBase

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 519 · function

```
FString FGenericPlatformHttp::GetUrlBase(const FStringView Url)
```

AST · строки 519–533

```
521 Объявляет — FStringView UrlBase = Url;
522 Цикл — for (int32 Index = Url.Find(TEXT("://")) + 3; Index < Url.Len(); ++Index)
524   Объявляет — const TCHAR Character = Url[Index];
525   Если (Character == TEXT('/') || Character == TEXT('?') || Character == TEXT('#'))
527     Вызывает UrlBase.LeftInline(Index)
528     Выходит из ближайшего цикла или switch — break;
532 Возвращает FString(UrlBase)
```

<a id="sym-1503359"></a>

## FGenericPlatformHttp::GetMimeType

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 535 · function

```
FString FGenericPlatformHttp::GetMimeType(const FString & FilePath)
```

AST · строки 535–584

```
537 Объявляет — const FString FileExtension = FPaths::GetExtension(FilePath, true);
539 Объявляет — static TMap<FString, FString> ExtensionMimeTypeMap;
540 Если ( ExtensionMimeTypeMap.Num() == 0 )
543   Вызывает ExtensionMimeTypeMap.Add(TEXT(".html"), TEXT("text/html"))
544   Вызывает ExtensionMimeTypeMap.Add(TEXT(".css"), TEXT("text/css"))
545   Вызывает ExtensionMimeTypeMap.Add(TEXT(".js"), TEXT("application/x-javascript"))
548   Вызывает ExtensionMimeTypeMap.Add(TEXT(".avi"), TEXT("video/msvideo, video/avi, video/x-msvideo"))
549   Вызывает ExtensionMimeTypeMap.Add(TEXT(".mpeg"), TEXT("video/mpeg"))
552   Вызывает ExtensionMimeTypeMap.Add(TEXT(".bmp"), TEXT("image/bmp"))
553   Вызывает ExtensionMimeTypeMap.Add(TEXT(".gif"), TEXT("image/gif"))
554   Вызывает ExtensionMimeTypeMap.Add(TEXT(".jpg"), TEXT("image/jpeg"))
555   Вызывает ExtensionMimeTypeMap.Add(TEXT(".jpeg"), TEXT("image/jpeg"))
556   Вызывает ExtensionMimeTypeMap.Add(TEXT(".png"), TEXT("image/png"))
557   Вызывает ExtensionMimeTypeMap.Add(TEXT(".svg"), TEXT("image/svg+xml"))
558   Вызывает ExtensionMimeTypeMap.Add(TEXT(".tiff"), TEXT("image/tiff"))
561   Вызывает ExtensionMimeTypeMap.Add(TEXT(".midi"), TEXT("audio/x-midi"))
562   Вызывает ExtensionMimeTypeMap.Add(TEXT(".mp3"), TEXT("audio/mpeg"))
563   Вызывает ExtensionMimeTypeMap.Add(TEXT(".ogg"), TEXT("audio/vorbis, application/ogg"))
564   Вызывает ExtensionMimeTypeMap.Add(TEXT(".wav"), TEXT("audio/wav, audio/x-wav"))
567   Вызывает ExtensionMimeTypeMap.Add(TEXT(".xml"), TEXT("application/xml"))
568   Вызывает ExtensionMimeTypeMap.Add(TEXT(".txt"), TEXT("text/plain"))
569   Вызывает ExtensionMimeTypeMap.Add(TEXT(".log"), TEXT("text/plain"))
570   Вызывает ExtensionMimeTypeMap.Add(TEXT(".tsv"), TEXT("text/tab-separated-values"))
571   Вызывает ExtensionMimeTypeMap.Add(TEXT(".csv"), TEXT("text/csv"))
572   Вызывает ExtensionMimeTypeMap.Add(TEXT(".json"), TEXT("application/json"))
575   Вызывает ExtensionMimeTypeMap.Add(TEXT(".zip"), TEXT("application/zip, application/x-compressed-zip"))
578 Если ( FString* FoundMimeType = ExtensionMimeTypeMap.Find(FileExtension) )
580   Возвращает *FoundMimeType
583 Возвращает TEXT("application/unknown")
```

<a id="sym-1503360"></a>

## FGenericPlatformHttp::GetDefaultUserAgent

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 586 · function

```
FString FGenericPlatformHttp::GetDefaultUserAgent()
```

AST · строки 586–589

```
588 Возвращает FUserAgentImpl::Get().GetUserAgent()
```

<a id="sym-1503361"></a>

## FGenericPlatformHttp::AddDefaultUserAgentProjectComment

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 591 · function

```
void FGenericPlatformHttp::AddDefaultUserAgentProjectComment(const FString & Comment)
```

AST · строки 591–594

```
593 Вызывает FUserAgentImpl::Get().AddProjectComment(Comment)
```

<a id="sym-1503362"></a>

## FGenericPlatformHttp::AddDefaultUserAgentPlatformComment

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 596 · function

```
void FGenericPlatformHttp::AddDefaultUserAgentPlatformComment(const FString & Comment)
```

AST · строки 596–599

```
598 Вызывает FUserAgentImpl::Get().AddPlatformComment(Comment)
```

<a id="sym-1503363"></a>

## FGenericPlatformHttp::GetDefaultUserAgentVersion

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 601 · function

```
uint32 FGenericPlatformHttp::GetDefaultUserAgentVersion()
```

AST · строки 601–604

```
603 Возвращает FUserAgentImpl::Get().GetAgentVersion()
```

<a id="sym-1503364"></a>

## FGenericPlatformHttp::GetDefaultUserAgentBuilder

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 606 · function

```
FDefaultUserAgentBuilder FGenericPlatformHttp::GetDefaultUserAgentBuilder()
```

AST · строки 606–609

```
608 Возвращает FUserAgentImpl::Get().GetBuilder()
```

<a id="sym-1503365"></a>

## FGenericPlatformHttp::EscapeUserAgentString

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 611 · function

```
FString FGenericPlatformHttp::EscapeUserAgentString(const FString & UnescapedString)
```

AST · строки 611–624

```
613 Если (UnescapedString.Contains(" ") || UnescapedString.Contains("/"))
615   Объявляет — FString EscapedString = UnescapedString;
616   Вызывает EscapedString.ReplaceInline(TEXT(" "), TEXT(""))
617   Вызывает EscapedString.ReplaceInline(TEXT("/"), TEXT("+"))
618   Возвращает EscapedString
620 Иначе
622   Возвращает UnescapedString
```

<a id="sym-1503366"></a>

## FGenericPlatformHttp::GetProxyAddressFromConfig

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 626 · function

```
TOptional<FString> FGenericPlatformHttp::GetProxyAddressFromConfig()
```

AST · строки 626–638

```
628 Объявляет — FString ProxyAddress;
629 Если (FParse::Value(FCommandLine::Get(), TEXT("httpproxy="), ProxyAddress))
631   Возвращает ProxyAddress
633 Если (GConfig->GetString(TEXT("HTTP"), TEXT("HttpProxyAddress"), ProxyAddress, GEngineIni))
635   Возвращает ProxyAddress
637 Возвращает TOptional<FString>()
```

<a id="sym-1503367"></a>

## FGenericPlatformHttp::GetConfiguredProxyAddress

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 640 · function

```
FString FGenericPlatformHttp::GetConfiguredProxyAddress()
```

AST · строки 640–651

```
642 Если (TOptional<FString> ConfigProxy = GetProxyAddressFromConfig())
644   Возвращает ConfigProxy.GetValue()
646 Если (TOptional<FString> OsProxy = GetOperatingSystemProxyAddress())
648   Возвращает OsProxy.GetValue()
650 Возвращает FString()
```

<a id="sym-1503368"></a>

## FGenericPlatformHttp::GetOperatingSystemProxyAddress

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 653 · function

```
TOptional<FString> FGenericPlatformHttp::GetOperatingSystemProxyAddress()
```

AST · строки 653–659

```
655 Ветка препроцессора — #if UE_HTTP_PLATFORM_SUPPORTS_OS_PROXY_ADDRESS
656   Вызывает checkf(false, TEXT("Platform supports OS proxy address but did not override GetOperatingSystemProxyAddress()"))
658 Возвращает TOptional<FString>()
```

<a id="sym-1503369"></a>

## FGenericPlatformHttp::IsOperatingSystemProxyInformationSupported

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 661 · function

```
bool FGenericPlatformHttp::IsOperatingSystemProxyInformationSupported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 661–664

```
663 Возвращает false
```

<a id="sym-1503370"></a>

## FGenericPlatformHttp::GetUrlParameter

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 666 · function

```
TOptional<FString> FGenericPlatformHttp::GetUrlParameter(const FStringView Url,const FStringView ParameterName)
```

AST · строки 666–733

```
668 Объявляет — TOptional<FString> ParameterValue;
671 Объявляет — FStringView Endpoint;
672 Объявляет — FStringView ParamsAndFragment;
673 Если (Split(Url, TEXT('?'), Endpoint, ParamsAndFragment))
676   Объявляет — FStringView AllParams;
677   Объявляет — FStringView Fragment;
678   Если (!Split(ParamsAndFragment, TEXT('#'), AllParams, Fragment))
681     Записывает в AllParams значение ParamsAndFragment
685   Объявляет — FStringView ParamsLeftToRead = AllParams;
686   Тело цикла — do
689     Объявляет — FStringView CurrentParam;
690     Объявляет — FStringView Remainders;
691     Если (Split(ParamsLeftToRead, TEXT('&'), CurrentParam, Remainders))
694       Записывает в ParamsLeftToRead значение Remainders
696     Иначе
699       Записывает в CurrentParam значение ParamsLeftToRead
700       Вызывает ParamsLeftToRead.Reset()
704     Объявляет — FStringView ParamKey;
705     Объявляет — FStringView ParamValue;
706     Если (!Split(CurrentParam, TEXT('='), ParamKey, ParamValue))
709       Записывает в ParamKey значение CurrentParam
713     Если (ParamKey == ParameterName)
716       Если (!ParamValue.IsEmpty())
718         Записывает в ParameterValue значение FGenericPlatformHttp::UrlDecode(ParamValue)
720       Иначе
722         Вызывает ParameterValue.Emplace()
726       Выходит из ближайшего цикла или switch — break;
686   Условие продолжения — (!ParamsLeftToRead.IsEmpty())
732 Возвращает ParameterValue
```

<a id="sym-1503371"></a>

## FGenericPlatformHttp::GetUrlPort

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 735 · function

```
TOptional<uint16> FGenericPlatformHttp::GetUrlPort(const FStringView Url)
```

AST · строки 735–798

```
737 Объявляет — TOptional<uint16> Port;
739 Объявляет — FStringView Scheme;
740 Объявляет — FStringView UrlWithoutScheme;
741 Если (!Split(Url, TEXT("://"), Scheme, UrlWithoutScheme))
743   Записывает в UrlWithoutScheme значение Url
746 Объявляет — TOptional<int32> PortStringStartIndex;
747 Цикл — for (int32 Index = 0; Index < UrlWithoutScheme.Len(); ++Index)
749   Объявляет — const TCHAR Character = UrlWithoutScheme[Index];
750   Если (!PortStringStartIndex.IsSet())
752     Если (Character == ':')
754       Если (Index + 1 < UrlWithoutScheme.Len())
756         Записывает в PortStringStartIndex значение Index + 1
759       Переходит к следующей итерации — continue;
761     Иначе
761       Если (Character == '/')
764         Выходит из ближайшего цикла или switch — break;
769   Иначе
769     Если (PortStringStartIndex.IsSet())
772       Объявляет — const bool bIsDigit = FChar::IsDigit(Character);
773       Объявляет — const bool bIsLastCharacter = Index + 1 == UrlWithoutScheme.Len();
774       Если (!bIsDigit || bIsLastCharacter)
777         Если (bIsDigit && bIsLastCharacter)
779           Операция — ++Index
783         Объявляет — const FStringView PortString = UrlWithoutScheme.Mid(PortStringStartIndex.GetValue(), Index - PortStringStartIndex.GetValue());
784         Если (!PortString.IsEmpty())
787           Объявляет — const FString AllocatedPortString(PortString);
788           Вызывает LexFromString(Port.Emplace(), *AllocatedPortString)
790         Выходит из ближайшего цикла или switch — break;
797 Возвращает Port
```

<a id="sym-1503372"></a>

## FGenericPlatformHttp::GetUrlPath

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 800 · function

```
FString FGenericPlatformHttp::GetUrlPath(const FStringView Url,const bool bIncludeQueryString,const bool bIncludeFragment)
```

AST · строки 800–917

```
803 Вызывает check(bIncludeQueryString || !bIncludeFragment)
805 Объявляет — FString PathString("/");
808 Объявляет — FStringView Scheme;
809 Объявляет — FStringView DomainAndPortAndPathAndQueryAndFragement;
810 Если (!Split(Url, TEXT("://"), Scheme, DomainAndPortAndPathAndQueryAndFragement))
812   Записывает в DomainAndPortAndPathAndQueryAndFragement значение Url
816 Объявляет — FStringView PortAndPathAndQueryAndFragment;
817 Цикл — for (int32 Index = 0; Index < DomainAndPortAndPathAndQueryAndFragement.Len(); ++Index)
819   Объявляет — const TCHAR Character = DomainAndPortAndPathAndQueryAndFragement[Index];
820   Если (Character == TEXT(':') || Character == TEXT('/') || Character == TEXT('?') || Character == TEXT('#'))
822     Записывает в PortAndPathAndQueryAndFragment значение DomainAndPortAndPathAndQueryAndFragement.RightChop(Index)
823     Выходит из ближайшего цикла или switch — break;
828 Если (PortAndPathAndQueryAndFragment.IsEmpty())
830   Возвращает PathString
834 Объявляет — FStringView PathAndQueryAndFragment;
835 Если (PortAndPathAndQueryAndFragment.StartsWith(TEXT(':')))
837   Цикл — for (int32 Index = 1; Index < PortAndPathAndQueryAndFragment.Len(); ++Index)
840     Объявляет — const TCHAR Character = PortAndPathAndQueryAndFragment[Index];
841     Если (!FChar::IsDigit(Character))
843       Записывает в PathAndQueryAndFragment значение PortAndPathAndQueryAndFragment.RightChop(Index)
844       Выходит из ближайшего цикла или switch — break;
848 Иначе
850   Записывает в PathAndQueryAndFragment значение PortAndPathAndQueryAndFragment
854 Если (PathAndQueryAndFragment.StartsWith(TEXT('/')))
856   Вызывает PathAndQueryAndFragment.RightChopInline(1)
860 Если (PathAndQueryAndFragment.IsEmpty())
862   Возвращает PathString
866 Если (bIncludeQueryString)
868   Если (bIncludeFragment)
871     Обновляет PathString операцией += с PathAndQueryAndFragment
873   Иначе
876     Объявляет — FStringView PathAndQuery;
878     Объявляет — int32 FragmentStartIndex = INDEX_NONE;
879     Если (PathAndQueryAndFragment.FindChar(TEXT('#'), FragmentStartIndex))
882       Записывает в PathAndQuery значение PathAndQueryAndFragment.Left(FragmentStartIndex)
884     Иначе
887       Записывает в PathAndQuery значение PathAndQueryAndFragment
890     Обновляет PathString операцией += с PathAndQuery
893 Иначе
896   Объявляет — FStringView Path;
897   Цикл — for (int32 Index = 0; Index < PathAndQueryAndFragment.Len(); ++Index)
900     Объявляет — const TCHAR Character = PathAndQueryAndFragment[Index];
901     Если (Character == TEXT('?') || Character == TEXT('#'))
903       Записывает в Path значение PathAndQueryAndFragment.Left(Index)
904       Выходит из ближайшего цикла или switch — break;
906     Иначе
906       Если (Index + 1 == PathAndQueryAndFragment.Len())
909         Записывает в Path значение PathAndQueryAndFragment
913   Обновляет PathString операцией += с Path
916 Возвращает PathString
```

<a id="sym-1503373"></a>

## FGenericPlatformHttp::IsSecureProtocol

Source/Runtime/Online/HTTP/Private/GenericPlatform/GenericPlatformHttp.cpp, строка 920 · function

```
TOptional<bool> FGenericPlatformHttp::IsSecureProtocol(const FStringView Url)
```

AST · строки 920–939

```
922 Объявляет — TOptional<bool> bIsSecure;
924 Объявляет — FStringView Scheme;
925 Объявляет — FStringView UrlWithoutScheme;
926 Если (Split(Url, TEXT("://"), Scheme, UrlWithoutScheme))
928   Если (Scheme == TEXT("https") || Scheme == TEXT("wss"))
930     Записывает в bIsSecure значение true
932   Иначе
932     Если (Scheme == TEXT("http") || Scheme == TEXT("ws"))
934       Записывает в bIsSecure значение false
938 Возвращает bIsSecure
```

<a id="sym-1503374"></a>

## FHttpRequestCommon::FHttpRequestCommon

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 21 · function

```
FHttpRequestCommon::FHttpRequestCommon()
```

AST · строки 21–25

```
22 Инициализирует — : RequestStartTimeAbsoluteSeconds(FPlatformTime::Seconds()) , ActivityTimeoutAt(0.0)
24 Пустое тело функции.
```

<a id="sym-1503375"></a>

## FHttpRequestCommon::GetURLParameter

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 27 · function

```
FString FHttpRequestCommon::GetURLParameter(const FString & ParameterName) const
```

AST · строки 27–35

```
29 Объявляет — FString ReturnValue;
30 Если (TOptional<FString> OptionalParameterValue = FGenericPlatformHttp::GetUrlParameter(GetURL(), ParameterName))
32   Записывает в ReturnValue значение MoveTemp(OptionalParameterValue.GetValue())
34 Возвращает ReturnValue
```

<a id="sym-1503376"></a>

## FHttpRequestCommon::SetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 37 · function

```
void FHttpRequestCommon::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

AST · строки 37–46

```
39 Если (CompletionStatus == EHttpRequestStatus::Processing)
41   Вызывает UE_LOGF(LogHttp, Warning, "FHttpRequestCommon::SetHeader() - attempted to set header on a request that is inflight")
42   Завершает вызов без значения
45 Вызывает RequestHeaders.Add(HeaderName, HeaderValue)
```

<a id="sym-1503377"></a>

## FHttpRequestCommon::GetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 48 · function

```
FString FHttpRequestCommon::GetHeader(const FString & HeaderName) const
```

AST · строки 48–59

```
50 Объявляет — FString Result;
52 Объявляет — const FString* Header = RequestHeaders.Find(HeaderName);
53 Если (Header != NULL)
55   Записывает в Result значение *Header
58 Возвращает Result
```

<a id="sym-1503378"></a>

## FHttpRequestCommon::GetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 61 · function

```
EHttpRequestStatus::Type FHttpRequestCommon::GetStatus() const
```

AST · строки 61–64

```
63 Возвращает CompletionStatus
```

<a id="sym-1503379"></a>

## FHttpRequestCommon::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 66 · function

```
const FString & FHttpRequestCommon::GetEffectiveURL() const
```

Границы Ctags · строки 66–69

```
68 Возвращает EffectiveURL
```

<a id="sym-1503380"></a>

## FHttpRequestCommon::GetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 71 · function

```
EHttpFailureReason FHttpRequestCommon::GetFailureReason() const
```

AST · строки 71–74

```
73 Возвращает FailureReason
```

<a id="sym-1503381"></a>

## FHttpRequestCommon::PreCheck

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 76 · function

```
bool FHttpRequestCommon::PreCheck() const
```

AST · строки 76–122

```
78 Ветка препроцессора — #if !UE_HTTP_SUPPORT_VERB_CONNECT
79   Вызывает checkf(!GetVerb().Equals(FString("CONNECT"), ESearchCase::IgnoreCase), TEXT("CONNECT verb is not supported on this platform."))
83 Если (!FHttpModule::Get().IsHttpEnabled())
85   Вызывает UE_LOGF(LogHttp, Verbose, "Http disabled. Skipping request. url=%ls", *GetURL())
86   Возвращает false
90 Если (CompletionStatus == EHttpRequestStatus::Processing)
92   Вызывает UE_LOGF(LogHttp, Warning, "ProcessRequest failed. Still processing last request.")
93   Возвращает false
97 Если (GetURL().IsEmpty())
99   Вызывает UE_LOGF(LogHttp, Warning, "ProcessRequest failed. No URL was specified.")
100   Возвращает false
103 Если (GetVerb().IsEmpty())
105   Вызывает UE_LOGF(LogHttp, Warning, "ProcessRequest failed. No Verb was specified.")
106   Возвращает false
109 Если (!FHttpModule::Get().GetHttpManager().IsDomainAllowed(GetURL()))
111   Вызывает UE_LOGF(LogHttp, Warning, "ProcessRequest failed. URL '%ls' is not using an allowed domain.", *GetURL())
112   Возвращает false
115 Если (bTimedOut)
117   Вызывает UE_LOGF(LogHttp, Warning, "ProcessRequest failed. Request with URL '%ls' already timed out.", *GetURL())
118   Возвращает false
121 Возвращает true
```

<a id="sym-1503382"></a>

## FHttpRequestCommon::TriggerMockResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 124 · function

```
bool FHttpRequestCommon::TriggerMockResponse()
```

AST · строки 124–161

```
126 Объявляет — TOptional<FHttpManager::FMockResponse> MockResponse = FHttpModule::Get().GetHttpManager().GetMockResponse(GetURL(), GetVerb());
127 Если (MockResponse.IsSet())
129   Если (MockResponse.GetValue().StatusCode == EHttpResponseCodes::Unknown)
131     Объявляет — int32 HttpConnectionTimeout = FHttpModule::Get().GetHttpConnectionTimeout();
132     Объявляет — TSharedPtr<FHttpRequestCommon> RequestPtr(SharedThis(this));
133     Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([RequestPtr]() mutable { RequestPtr->SetFailureReason(EHttpFailureReason::ConnectionError); RequestPtr->FinishRequestNotInHttpManager(); RequestPtr.Reset(); }, HttpConnectionTimeout)
141     Вызывает StartTotalTimeoutTimer()
143   Иначе
145     Вызывает InitResponse()
146     Вызывает ResponseCommon->SetResponseCode(MockResponse.GetValue().StatusCode)
147     Вызывает MockResponseData()
148     Объявляет — const FUtf8String& ResponsePayload = MockResponse.GetValue().ResponsePayload;
149     Если (!ResponsePayload.IsEmpty())
151       Вызывает ResponseCommon->AppendToPayload(reinterpret_cast<const uint8*>(*ResponsePayload), ResponsePayload.Len())
153     Записывает в ResponseCommon->Headers значение MockResponse.GetValue().ResponseHeaders
154     Вызывает FinishRequestNotInHttpManager()
157   Возвращает true
160 Возвращает false
```

<a id="sym-1503383"></a>

## FHttpRequestCommon::TriggerMockResponse::__anona287ab190102

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 133 · function

```
FHttpRequestCommon::TriggerMockResponse::__anona287ab190102()
```

Лямбда AST · строки 133–137

```
133 Захват лямбды — [RequestPtr]
134 Вызывает RequestPtr->SetFailureReason(EHttpFailureReason::ConnectionError)
135 Вызывает RequestPtr->FinishRequestNotInHttpManager()
136 Вызывает RequestPtr.Reset()
```

<a id="sym-1503384"></a>

## FHttpRequestCommon::InitResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 163 · function

```
void FHttpRequestCommon::InitResponse()
```

AST · строки 163–170

```
165 Если (!ResponseCommon)
167   Объявляет — FHttpResponsePtr Response = CreateResponse();
168   Записывает в ResponseCommon значение StaticCastSharedPtr<FHttpResponseCommon>(Response)
```

<a id="sym-1503385"></a>

## FHttpRequestCommon::PopulateUserAgentHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 172 · function

```
void FHttpRequestCommon::PopulateUserAgentHeader()
```

AST · строки 172–178

```
174 Если (GetHeader(TEXT("User-Agent")).IsEmpty())
176   Вызывает SetHeader(TEXT("User-Agent"), FPlatformHttp::GetDefaultUserAgent())
```

<a id="sym-1503386"></a>

## FHttpRequestCommon::PreProcess

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 180 · function

```
bool FHttpRequestCommon::PreProcess()
```

AST · строки 180–208

```
182 Вызывает ClearInCaseOfRetry()
184 Если (!PreCheck())
186   Вызывает FinishRequestNotInHttpManager()
187   Возвращает false
190 Если (TriggerMockResponse())
192   Возвращает false
195 Вызывает PopulateUserAgentHeader()
197 Если (!SetupRequest())
199   Вызывает FinishRequestNotInHttpManager()
200   Возвращает false
203 Вызывает StartTotalTimeoutTimer()
205 Вызывает UE_LOGF(LogHttp, Verbose, "%p: Verb='%ls' URL='%ls'", this, *GetVerb(), *GetURL())
207 Возвращает true
```

<a id="sym-1503387"></a>

## FHttpRequestCommon::PostProcess

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 210 · function

```
void FHttpRequestCommon::PostProcess()
```

Передаёт управление CleanupRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает CleanupRequest()
```

<a id="sym-1503388"></a>

## FHttpRequestCommon::ClearInCaseOfRetry

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 215 · function

```
void FHttpRequestCommon::ClearInCaseOfRetry()
```

AST · строки 215–222

```
217 Записывает в bActivityTimedOut значение false
218 Записывает в FailureReason значение EHttpFailureReason::None
219 Записывает в bCanceled значение false
220 Записывает в EffectiveURL значение GetURL()
221 Вызывает ResponseCommon.Reset()
```

<a id="sym-1503389"></a>

## FHttpRequestCommon::FinishRequestNotInHttpManager

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 224 · function

```
void FHttpRequestCommon::FinishRequestNotInHttpManager()
```

AST · строки 224–254

```
226 Если (IsInGameThread())
228   Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
230     Вызывает FinishRequest()
232   Иначе
234     Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([StrongThis = StaticCastSharedRef<FHttpRequestCommon>(AsShared())]() { StrongThis->FinishRequest(); })
240 Иначе
242   Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
244     Вызывает FinishRequest()
246   Иначе
248     Вызывает FHttpModule::Get().GetHttpManager().AddGameThreadTask([StrongThis = StaticCastSharedRef<FHttpRequestCommon>(AsShared())]() { StrongThis->FinishRequest(); })
```

<a id="sym-1503390"></a>

## FHttpRequestCommon::FinishRequestNotInHttpManager::__anona287ab190202

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 235 · function

```
FHttpRequestCommon::FinishRequestNotInHttpManager::__anona287ab190202()
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [StrongThis = StaticCastSharedRef<FHttpRequestCommon>(AsShared())]
236 Вызывает StrongThis->FinishRequest()
```

<a id="sym-1503391"></a>

## FHttpRequestCommon::FinishRequestNotInHttpManager::__anona287ab190302

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 249 · function

```
FHttpRequestCommon::FinishRequestNotInHttpManager::__anona287ab190302()
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [StrongThis = StaticCastSharedRef<FHttpRequestCommon>(AsShared())]
250 Вызывает StrongThis->FinishRequest()
```

<a id="sym-1503392"></a>

## FHttpRequestCommon::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 256 · function

```
void FHttpRequestCommon::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InDelegateThreadPolicy)
```

Выполняет присваивание DelegateThreadPolicy из InDelegateThreadPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в DelegateThreadPolicy значение InDelegateThreadPolicy
```

<a id="sym-1503393"></a>

## FHttpRequestCommon::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 261 · function

```
EHttpRequestDelegateThreadPolicy FHttpRequestCommon::GetDelegateThreadPolicy() const
```

AST · строки 261–264

```
263 Возвращает DelegateThreadPolicy
```

<a id="sym-1503394"></a>

## FHttpRequestCommon::GetOption

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 266 · function

```
FString FHttpRequestCommon::GetOption(const FName Option) const
```

AST · строки 266–274

```
268 Объявляет — const FString* OptionValue = Options.Find(Option);
269 Если (OptionValue)
271   Возвращает *OptionValue
273 Возвращает TEXT("")
```

<a id="sym-1503395"></a>

## FHttpRequestCommon::SetOption

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 276 · function

```
void FHttpRequestCommon::SetOption(const FName Option,const FString & OptionValue)
```

Передаёт управление Options.Add с аргументами Option, OptionValue. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает Options.Add(Option, OptionValue)
```

<a id="sym-1503396"></a>

## FHttpRequestCommon::HandleRequestSucceed

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 281 · function

```
void FHttpRequestCommon::HandleRequestSucceed()
```

AST · строки 281–289

```
283 Вызывает SetStatus(EHttpRequestStatus::Succeeded)
285 Вызывает LogResponse(ResponseCommon)
287 Вызывает FHttpModule::Get().GetHttpManager().RecordStatTimeToConnect(ConnectTime)
288 Вызывает FHttpModule::Get().GetHttpManager().RecordStatRequestSucceeded()
```

<a id="sym-1503397"></a>

## FHttpRequestCommon::HandleRequestFailed

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 291 · function

```
void FHttpRequestCommon::HandleRequestFailed()
```

AST · строки 291–318

```
293 Если (FailureReason == EHttpFailureReason::None)
295   Если (bCanceled)
297     Вызывает SetFailureReason(EHttpFailureReason::Cancelled)
299   Иначе
299     Если (bTimedOut)
301       Вызывает SetFailureReason(EHttpFailureReason::TimedOut)
303     Иначе
303       Если (!bUsePlatformActivityTimeout && bActivityTimedOut)
305         Вызывает SetFailureReason(EHttpFailureReason::ConnectionError)
307       Иначе
309         Вызывает SetFailureReason(EHttpFailureReason::Other)
313 Вызывает SetStatus(EHttpRequestStatus::Failed)
315 Вызывает FHttpModule::Get().GetHttpManager().RecordStatRequestFailed(FailureReason)
317 Вызывает LogFailure()
```

<a id="sym-1503398"></a>

## FHttpRequestCommon::LogFailure

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 330 · function

```
void FHttpRequestCommon::LogFailure() const
```

AST · строки 330–334

```
332 Объявляет — const bool bAborted = (bCanceled || bTimedOut || bActivityTimedOut);
333 Вызывает UE_HTTP_LOG_AS_WARNING_IF(!bAborted && !FHttpModule::Get().GetHttpManager().ShouldDisableFailedLog(GetURL()), TEXT("%p %s %s completed with reason '%s' after %.2fs"), this, *GetVerb(), *GetURL(), LexToString(GetFailureReason()), ElapsedTime)
```

<a id="sym-1503399"></a>

## FHttpRequestCommon::SetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 336 · function

```
void FHttpRequestCommon::SetStatus(EHttpRequestStatus::Type InCompletionStatus)
```

AST · строки 336–344

```
338 Записывает в CompletionStatus значение InCompletionStatus
340 Если (ResponseCommon)
342   Вызывает ResponseCommon->SetRequestStatus(InCompletionStatus)
```

<a id="sym-1503400"></a>

## FHttpRequestCommon::SetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 346 · function

```
void FHttpRequestCommon::SetFailureReason(EHttpFailureReason InFailureReason)
```

AST · строки 346–355

```
348 Вызывает UE_CLOGF(FailureReason != EHttpFailureReason::None, LogHttp, Warning, "FailureReason had been set to %ls, now setting to %ls", LexToString(FailureReason), LexToString(InFailureReason))
349 Записывает в FailureReason значение InFailureReason
351 Если (ResponseCommon)
353   Вызывает ResponseCommon->SetRequestFailureReason(InFailureReason)
```

<a id="sym-1503401"></a>

## FHttpRequestCommon::SetTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 357 · function

```
void FHttpRequestCommon::SetTimeout(float InTimeoutSecs)
```

Выполняет присваивание TimeoutSecs из InTimeoutSecs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в TimeoutSecs значение InTimeoutSecs
```

<a id="sym-1503402"></a>

## FHttpRequestCommon::ClearTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 362 · function

```
void FHttpRequestCommon::ClearTimeout()
```

AST · строки 362–366

```
364 Вызывает TimeoutSecs.Reset()
365 Вызывает ResetTimeoutStatus()
```

<a id="sym-1503403"></a>

## FHttpRequestCommon::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 368 · function

```
void FHttpRequestCommon::ResetTimeoutStatus()
```

AST · строки 368–372

```
370 Вызывает StopTotalTimeoutTimer()
371 Записывает в bTimedOut значение false
```

<a id="sym-1503404"></a>

## FHttpRequestCommon::GetTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 374 · function

```
TOptional<float> FHttpRequestCommon::GetTimeout() const
```

AST · строки 374–377

```
376 Возвращает TimeoutSecs
```

<a id="sym-1503405"></a>

## FHttpRequestCommon::GetTimeoutOrDefault

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 379 · function

```
float FHttpRequestCommon::GetTimeoutOrDefault() const
```

AST · строки 379–382

```
381 Возвращает GetTimeout().Get(FHttpModule::Get().GetHttpTotalTimeout())
```

<a id="sym-1503406"></a>

## FHttpRequestCommon::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 384 · function

```
void FHttpRequestCommon::SetActivityTimeout(float InTimeoutSecs)
```

Выполняет присваивание ActivityTimeoutSecs из InTimeoutSecs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в ActivityTimeoutSecs значение InTimeoutSecs
```

<a id="sym-1503407"></a>

## FHttpRequestCommon::GetResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 389 · function

```
const FHttpResponsePtr FHttpRequestCommon::GetResponse() const
```

AST · строки 389–392

```
391 Возвращает ResponseCommon
```

<a id="sym-1503408"></a>

## FHttpRequestCommon::CancelRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 394 · function

```
void FHttpRequestCommon::CancelRequest()
```

AST · строки 394–414

```
396 Объявляет — bool bWasCanceled = bCanceled.exchange(true);
397 Если (bWasCanceled)
399   Завершает вызов без значения
402 Вызывает StopActivityTimeoutTimer()
404 Вызывает StopPassingReceivedData()
406 Вызывает UE_LOGF(LogHttp, Verbose, "HTTP request canceled. URL=%ls", *GetURL())
408 Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([StrongThis = StaticCastSharedRef<FHttpRequestCommon>(AsShared())]() { // Run AbortRequest in HTTP thread to avoid potential concurrency issue QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRequestCommon_AbortRequest); StrongThis->AbortRequest(); })
```

<a id="sym-1503409"></a>

## FHttpRequestCommon::CancelRequest::__anona287ab190402

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 409 · function

```
FHttpRequestCommon::CancelRequest::__anona287ab190402()
```

Лямбда AST · строки 409–413

```
408 Захват лямбды — [StrongThis = StaticCastSharedRef<FHttpRequestCommon>(AsShared())]
411 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRequestCommon_AbortRequest)
412 Вызывает StrongThis->AbortRequest()
```

<a id="sym-1503410"></a>

## FHttpRequestCommon::StartActivityTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 416 · function

```
void FHttpRequestCommon::StartActivityTimeoutTimer()
```

AST · строки 416–447

```
418 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
420 Если (bUsePlatformActivityTimeout)
422   Завершает вызов без значения
425 Ветка препроцессора — #if !UE_BUILD_SHIPPING
426   Объявляет — static const bool bNoTimeouts = FParse::Param(FCommandLine::Get(), TEXT("NoTimeouts"));
427   Если (bNoTimeouts)
429     Завершает вызов без значения
433 Если (bActivityTimedOut)
435   Завершает вызов без значения
438 Объявляет — float HttpActivityTimeout = GetActivityTimeoutOrDefault();
439 Если (HttpActivityTimeout == 0)
441   Завершает вызов без значения
444 Вызывает StartActivityTimeoutTimerBy(HttpActivityTimeout)
446 Вызывает ResetActivityTimeoutTimer(TEXTVIEW("Connected"))
```

<a id="sym-1503411"></a>

## FHttpRequestCommon::StartActivityTimeoutTimerBy

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 449 · function

```
void FHttpRequestCommon::StartActivityTimeoutTimerBy(double DelayToTrigger)
```

AST · строки 449–464

```
451 Если (ActivityTimeoutHttpTaskTimerHandle != nullptr)
453   Вызывает UE_LOGF(LogHttp, Warning, "Request %p already started activity timeout timer", this)
454   Завершает вызов без значения
457 Объявляет — TWeakPtr<FHttpRequestCommon> RequestWeakPtr(SharedThis(this));
458 Записывает в ActivityTimeoutHttpTaskTimerHandle значение FHttpModule::Get().GetHttpManager().AddHttpThreadTask([RequestWeakPtr]() { if (TSharedPtr<FHttpRequestCommon> RequestPtr = RequestWeakPtr.Pin()) { RequestPtr->OnActivityTimeoutTimerTaskTrigger(); } }, DelayToTrigger + 0.05)
```

<a id="sym-1503412"></a>

## FHttpRequestCommon::StartActivityTimeoutTimerBy::__anona287ab190502

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 458 · function

```
FHttpRequestCommon::StartActivityTimeoutTimerBy::__anona287ab190502()
```

Лямбда AST · строки 458–463

```
458 Захват лямбды — [RequestWeakPtr]
459 Если (TSharedPtr<FHttpRequestCommon> RequestPtr = RequestWeakPtr.Pin())
461   Вызывает RequestPtr->OnActivityTimeoutTimerTaskTrigger()
```

<a id="sym-1503413"></a>

## FHttpRequestCommon::OnActivityTimeoutTimerTaskTrigger

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 466 · function

```
void FHttpRequestCommon::OnActivityTimeoutTimerTaskTrigger()
```

AST · строки 466–490

```
468 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
470 Вызывает ActivityTimeoutHttpTaskTimerHandle.Reset()
472 Если (EHttpRequestStatus::IsFinished(GetStatus()))
474   Вызывает UE_LOGF(LogHttp, Warning, "Request %p had finished when activity timeout timer trigger at [%ls]", this, *FDateTime::Now().ToString(TEXT("%H:%M:%S:%s")))
475   Завершает вызов без значения
478 Если (FPlatformTime::Seconds() < ActivityTimeoutAt)
481   Вызывает UE_LOGF(LogHttp, VeryVerbose, "Request %p check response timeout at [%ls], will check again in %.5f seconds", this, *FDateTime::Now().ToString(TEXT("%H:%M:%S:%s")), ActivityTimeoutAt - FPlatformTime::Seconds())
482   Вызывает StartActivityTimeoutTimerBy(ActivityTimeoutAt - FPlatformTime::Seconds())
483   Завершает вызов без значения
486 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRequestCommon_AbortRequest)
487 Записывает в bActivityTimedOut значение true
488 Вызывает AbortRequest()
489 Вызывает UE_LOGF(LogHttp, Log, "Request [%ls] timed out at [%ls] because of no responding for %0.2f seconds", *GetURL(), *FDateTime::Now().ToString(TEXT("%H:%M:%S:%s")), GetActivityTimeoutOrDefault())
```

<a id="sym-1503414"></a>

## FHttpRequestCommon::ResetActivityTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 492 · function

```
void FHttpRequestCommon::ResetActivityTimeoutTimer(FStringView Reason)
```

AST · строки 492–508

```
494 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
496 Если (bUsePlatformActivityTimeout)
498   Завершает вызов без значения
501 Если (!ActivityTimeoutHttpTaskTimerHandle)
503   Завершает вызов без значения
506 Записывает в ActivityTimeoutAt значение FPlatformTime::Seconds() + GetActivityTimeoutOrDefault()
507 Вызывает UE_LOGF(LogHttp, VeryVerbose, "Request [%p] reset response timeout timer at %ls: %ls", this, *FDateTime::Now().ToString(TEXT("%H:%M:%S:%s")), Reason.GetData())
```

<a id="sym-1503415"></a>

## FHttpRequestCommon::StopActivityTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 510 · function

```
void FHttpRequestCommon::StopActivityTimeoutTimer()
```

AST · строки 510–526

```
512 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
514 Если (bUsePlatformActivityTimeout)
516   Завершает вызов без значения
519 Если (!ActivityTimeoutHttpTaskTimerHandle)
521   Завершает вызов без значения
524 Вызывает FHttpModule::Get().GetHttpManager().RemoveHttpThreadTask(ActivityTimeoutHttpTaskTimerHandle)
525 Вызывает ActivityTimeoutHttpTaskTimerHandle.Reset()
```

<a id="sym-1503416"></a>

## FHttpRequestCommon::StartTotalTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 528 · function

```
void FHttpRequestCommon::StartTotalTimeoutTimer()
```

AST · строки 528–565

```
530 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
532 Ветка препроцессора — #if !UE_BUILD_SHIPPING
533   Объявляет — static const bool bNoTimeouts = FParse::Param(FCommandLine::Get(), TEXT("NoTimeouts"));
534   Если (bNoTimeouts)
536     Завершает вызов без значения
540 Объявляет — float TimeoutOrDefault = GetTimeoutOrDefault();
541 Если (TimeoutOrDefault == 0)
543   Завершает вызов без значения
546 Если (bTimedOut)
548   Завершает вызов без значения
552 Если (TotalTimeoutHttpTaskTimerHandle)
554   Завершает вызов без значения
557 Объявляет — TWeakPtr<IHttpRequest> RequestWeakPtr(AsShared());
558 Записывает в TotalTimeoutHttpTaskTimerHandle значение FHttpModule::Get().GetHttpManager().AddHttpThreadTask([RequestWeakPtr]() { if (TSharedPtr<IHttpRequest> RequestPtr = RequestWeakPtr.Pin()) { TSharedPtr<FHttpRequestCommon> RequestCommonPtr = StaticCastSharedPtr<FHttpRequestCommon>(RequestPtr); RequestCommonPtr->OnTotalTimeoutTimerTaskTrigger(); } }, TimeoutOrDefault)
```

<a id="sym-1503417"></a>

## FHttpRequestCommon::StartTotalTimeoutTimer::__anona287ab190602

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 558 · function

```
FHttpRequestCommon::StartTotalTimeoutTimer::__anona287ab190602()
```

Лямбда AST · строки 558–564

```
558 Захват лямбды — [RequestWeakPtr]
559 Если (TSharedPtr<IHttpRequest> RequestPtr = RequestWeakPtr.Pin())
561   Объявляет — TSharedPtr<FHttpRequestCommon> RequestCommonPtr = StaticCastSharedPtr<FHttpRequestCommon>(RequestPtr);
562   Вызывает RequestCommonPtr->OnTotalTimeoutTimerTaskTrigger()
```

<a id="sym-1503418"></a>

## FHttpRequestCommon::OnTotalTimeoutTimerTaskTrigger

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 567 · function

```
void FHttpRequestCommon::OnTotalTimeoutTimerTaskTrigger()
```

AST · строки 567–583

```
569 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
570 Записывает в bTimedOut значение true
572 Если (EHttpRequestStatus::IsFinished(GetStatus()))
574   Завершает вызов без значения
577 Вызывает StopActivityTimeoutTimer()
579 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRequestCommon_AbortRequest)
580 Вызывает UE_LOGF(LogHttp, Warning, "HTTP request timed out after %0.2f seconds URL=%ls", GetTimeoutOrDefault(), *GetURL())
582 Вызывает AbortRequest()
```

<a id="sym-1503419"></a>

## FHttpRequestCommon::StopTotalTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 585 · function

```
void FHttpRequestCommon::StopTotalTimeoutTimer()
```

AST · строки 585–594

```
587 Объявляет — const FScopeLock CacheLock(&HttpTaskTimerHandleCriticalSection);
589 Если (TotalTimeoutHttpTaskTimerHandle)
591   Вызывает FHttpModule::Get().GetHttpManager().RemoveHttpThreadTask(TotalTimeoutHttpTaskTimerHandle)
592   Вызывает TotalTimeoutHttpTaskTimerHandle.Reset()
```

<a id="sym-1503420"></a>

## FHttpRequestCommon::Shutdown

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 596 · function

```
void FHttpRequestCommon::Shutdown()
```

AST · строки 596–603

```
598 Вызывает FHttpRequestImpl::Shutdown()
600 Вызывает StopPassingReceivedData()
601 Вызывает StopActivityTimeoutTimer()
602 Вызывает StopTotalTimeoutTimer()
```

<a id="sym-1503421"></a>

## FHttpRequestCommon::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 605 · function

```
void FHttpRequestCommon::ProcessRequestUntilComplete()
```

AST · строки 605–618

```
607 Вызывает checkf(!OnProcessRequestComplete().IsBound(), TEXT("OnProcessRequestComplete is not supported for sync call"))
609 Вызывает SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
611 Объявляет — FEvent* Event = FPlatformProcess::GetSynchEventFromPool(true);
612 Вызывает OnProcessRequestComplete().BindLambda([Event](FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSucceeded) { Event->Trigger(); })
615 Вызывает ProcessRequest()
616 Вызывает Event->Wait()
617 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1503422"></a>

## FHttpRequestCommon::ProcessRequestUntilComplete::__anona287ab190702

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 612 · function

```
FHttpRequestCommon::ProcessRequestUntilComplete::__anona287ab190702(FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSucceeded)
```

Лямбда AST · строки 612–614

```
612 Захват лямбды — [Event]
613 Вызывает Event->Trigger()
```

<a id="sym-1503423"></a>

## FHttpRequestCommon::HandleStatusCodeReceived

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 620 · function

```
void FHttpRequestCommon::HandleStatusCodeReceived(int32 StatusCode)
```

AST · строки 620–627

```
622 Если (ResponseCommon)
624   Вызывает ResponseCommon->SetResponseCode(StatusCode)
626 Вызывает TriggerStatusCodeReceivedDelegate(StatusCode)
```

<a id="sym-1503424"></a>

## FHttpRequestCommon::TriggerStatusCodeReceivedDelegate

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 629 · function

```
void FHttpRequestCommon::TriggerStatusCodeReceivedDelegate(int32 StatusCode)
```

AST · строки 629–642

```
631 Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
633   Вызывает OnStatusCodeReceived().ExecuteIfBound(SharedThis(this), StatusCode)
635 Иначе
635   Если (OnStatusCodeReceived().IsBound())
637     Вызывает FHttpModule::Get().GetHttpManager().AddGameThreadTask([StrongThis = AsShared(), StatusCode]() { StrongThis->OnStatusCodeReceived().ExecuteIfBound(StrongThis, StatusCode); })
```

<a id="sym-1503425"></a>

## FHttpRequestCommon::TriggerStatusCodeReceivedDelegate::__anona287ab190802

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 638 · function

```
FHttpRequestCommon::TriggerStatusCodeReceivedDelegate::__anona287ab190802()
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [StrongThis = AsShared(), StatusCode]
639 Вызывает StrongThis->OnStatusCodeReceived().ExecuteIfBound(StrongThis, StatusCode)
```

<a id="sym-1503426"></a>

## FHttpRequestCommon::SetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 644 · function

```
void FHttpRequestCommon::SetEffectiveURL(const FString & InEffectiveURL)
```

AST · строки 644–652

```
646 Записывает в EffectiveURL значение InEffectiveURL
648 Если (ResponseCommon)
650   Вызывает ResponseCommon->SetEffectiveURL(EffectiveURL)
```

<a id="sym-1503427"></a>

## FHttpRequestCommon::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 654 · function

```
bool FHttpRequestCommon::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

AST · строки 654–661

```
656 Объявляет — const FScopeLock StreamLock(&ResponseBodyReceiveStreamCriticalSection);
658 Записывает в ResponseBodyReceiveStream значение Stream
659 Записывает в bInitializedWithValidStream значение true
660 Возвращает true
```

<a id="sym-1503428"></a>

## FHttpRequestCommon::GetElapsedTime

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 663 · function

```
float FHttpRequestCommon::GetElapsedTime() const
```

AST · строки 663–666

```
665 Возвращает ElapsedTime
```

<a id="sym-1503429"></a>

## FHttpRequestCommon::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 668 · function

```
bool FHttpRequestCommon::StartThreadedRequest()
```

AST · строки 668–672

```
670 Вызывает LogRequest()
671 Возвращает true
```

<a id="sym-1503430"></a>

## FHttpRequestCommon::StartWaitingInQueue

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 674 · function

```
void FHttpRequestCommon::StartWaitingInQueue()
```

AST · строки 674–677

```
676 Записывает в TimeStartedWaitingInQueue значение FPlatformTime::Seconds()
```

<a id="sym-1503431"></a>

## FHttpRequestCommon::GetTimeStartedWaitingInQueue

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 679 · function

```
double FHttpRequestCommon::GetTimeStartedWaitingInQueue() const
```

AST · строки 679–683

```
681 Вызывает check(TimeStartedWaitingInQueue != 0.0)
682 Возвращает TimeStartedWaitingInQueue
```

<a id="sym-1503432"></a>

## FHttpRequestCommon::SetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 685 · function

```
void FHttpRequestCommon::SetURL(const FString & InURL)
```

AST · строки 685–694

```
687 Если (CompletionStatus == EHttpRequestStatus::Processing)
689   Вызывает UE_LOGF(LogHttp, Warning, "FHttpRequestCommon::SetURL() - attempted to set url on a request that is inflight")
690   Завершает вызов без значения
693 Записывает в URL значение InURL
```

<a id="sym-1503433"></a>

## FHttpRequestCommon::GetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 696 · function

```
const FString & FHttpRequestCommon::GetURL() const
```

Границы Ctags · строки 696–699

```
698 Возвращает URL
```

<a id="sym-1503434"></a>

## FHttpRequestCommon::SetPriority

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 701 · function

```
void FHttpRequestCommon::SetPriority(EHttpRequestPriority InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 701–704

```
703 Записывает в Priority значение InPriority
```

<a id="sym-1503435"></a>

## FHttpRequestCommon::GetPriority

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 706 · function

```
EHttpRequestPriority FHttpRequestCommon::GetPriority() const
```

AST · строки 706–709

```
708 Возвращает Priority
```

<a id="sym-1503436"></a>

## FHttpRequestCommon::PassReceivedDataToStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 711 · function

```
bool FHttpRequestCommon::PassReceivedDataToStream(void * Ptr,int64 Length)
```

AST · строки 711–723

```
713 Объявляет — const FScopeLock StreamLock(&ResponseBodyReceiveStreamCriticalSection);
715 Если (!ResponseBodyReceiveStream)
717   Возвращает false
720 Вызывает ResponseBodyReceiveStream->Serialize(Ptr, Length)
722 Возвращает !ResponseBodyReceiveStream->GetError()
```

<a id="sym-1503437"></a>

## FHttpRequestCommon::StopPassingReceivedData

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 725 · function

```
void FHttpRequestCommon::StopPassingReceivedData()
```

AST · строки 725–730

```
727 Объявляет — const FScopeLock StreamLock(&ResponseBodyReceiveStreamCriticalSection);
729 Записывает в ResponseBodyReceiveStream значение nullptr
```

<a id="sym-1503438"></a>

## FHttpRequestCommon::GetActivityTimeoutOrDefault

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 733 · function

```
float FHttpRequestCommon::GetActivityTimeoutOrDefault() const
```

AST · строки 733–736

```
735 Возвращает ActivityTimeoutSecs.Get(FHttpModule::Get().GetHttpActivityTimeout())
```

<a id="sym-1503439"></a>

## FHttpRequestCommon::SetContentAsStreamedFileDefaultImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 738 · function

```
bool FHttpRequestCommon::SetContentAsStreamedFileDefaultImpl(const FString & Filename)
```

AST · строки 738–750

```
740 Вызывает UE_LOGF(LogHttp, Verbose, "FHttpRequestCommon::SetContentAsStreamedFileDefaultImpl() - %ls", *Filename)
742 Если (CompletionStatus == EHttpRequestStatus::Processing)
744   Вызывает UE_LOGF(LogHttp, Warning, "FHttpRequestCommon::SetContentAsStreamedFileDefaultImpl() - attempted to set content on a request that is inflight")
745   Возвращает false
748 Записывает в RequestPayload значение MakeUnique<FRequestPayloadInFileStream>(*Filename)
749 Возвращает true
```

<a id="sym-1503440"></a>

## FHttpRequestCommon::OpenRequestPayloadDefaultImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 752 · function

```
bool FHttpRequestCommon::OpenRequestPayloadDefaultImpl()
```

AST · строки 752–771

```
754 Если (!RequestPayload)
756   Возвращает true
759 Если (!RequestPayload->Open())
761   Возвращает false
764 Если ((GetVerb().IsEmpty() || GetVerb().Equals(TEXT("GET"), ESearchCase::IgnoreCase)) && RequestPayload->GetContentLength() > 0)
766   Вызывает UE_LOGF(LogHttp, Warning, "An HTTP Get request cannot contain a payload.")
767   Возвращает false
770 Возвращает true
```

<a id="sym-1503441"></a>

## FHttpRequestCommon::CloseRequestPayloadDefaultImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 773 · function

```
void FHttpRequestCommon::CloseRequestPayloadDefaultImpl()
```

AST · строки 773–779

```
775 Если (RequestPayload.IsValid())
777   Вызывает RequestPayload->Close()
```

<a id="sym-1503442"></a>

## FHttpRequestCommon::LogRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 781 · function

```
void FHttpRequestCommon::LogRequest() const
```

AST · строки 781–788

```
783 Объявляет — bool bShouldLogDetails = FHttpModule::Get().GetHttpManager().ShouldInspect(GetURL());
784 Вызывает UE_HTTP_LOG_AS_WARNING_IF(bShouldLogDetails, TEXT("%p %s %s started from http thread"), this, *GetVerb(), *GetURL())
786 Вызывает LogHeaders(RequestHeaders, bShouldLogDetails, false/*bIsResponse*/)
787 Вызывает LogContent(bShouldLogDetails, *this, false/*bIsResponse*/)
```

<a id="sym-1503443"></a>

## FHttpRequestCommon::LogResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 790 · function

```
void FHttpRequestCommon::LogResponse(const TSharedPtr<FHttpResponseCommon> & InResponse) const
```

AST · строки 790–797

```
792 Объявляет — bool bShouldLogDetails = FHttpModule::Get().GetHttpManager().ShouldInspect(GetURL());
793 Вызывает UE_HTTP_LOG_AS_WARNING_IF(bShouldLogDetails, TEXT("%p %s %s completed with code %d after %.2fs"), this, *GetVerb(), *GetURL(), InResponse->GetResponseCode(), ElapsedTime)
795 Вызывает LogHeaders(InResponse->Headers, bShouldLogDetails, true/*bIsResponse*/)
796 Вызывает LogContent(bShouldLogDetails, *InResponse, true/*bIsResponse*/)
```

<a id="sym-1503444"></a>

## FHttpRequestCommon::LogHeaders

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 799 · function

```
void FHttpRequestCommon::LogHeaders(const TMap<FString,FString> & Headers,bool bShouldLogAsWarning,bool bIsResponse) const
```

AST · строки 799–813

```
801 Перебор — for (const TPair<FString, FString>& HeaderPair : Headers)
803   Объявляет — bool bIsSensitiveData = HeaderPair.Key.Contains(FHttpConstants::HEADER_AUTHORIZATION, ESearchCase::IgnoreCase) || HeaderPair.Key.Contains(TEXT("Set-Cookie"), ESearchCase::IgnoreCase);
807   Вызывает UE_HTTP_LOG_AS_WARNING_IF(bShouldLogAsWarning, TEXT("%p %s Header %s:%s"), this, bIsResponse ? TEXT("Response") : TEXT("Request"), *HeaderPair.Key, bIsSensitiveData ? TEXT("[REDACTED]") : *HeaderPair.Value)
```

<a id="sym-1503445"></a>

## FHttpRequestCommon::LogContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 815 · function

```
void FHttpRequestCommon::LogContent(bool bShouldLogDetails,const IHttpBase & HttpBase,bool bIsResponse) const
```

AST · строки 815–864

```
817 Если (!bShouldLogDetails)
819   Завершает вызов без значения
822 Если (CVarHttpLogJsonContentOnly.GetValueOnAnyThread())
825   Объявляет — bool bIsContentTypeJson = HttpBase.GetHeader(FHttpConstants::HEADER_CONTENT_TYPE).Contains(FHttpConstants::MEDIATYPE_JSON, ESearchCase::IgnoreCase);
826   Если (!bIsContentTypeJson)
827     Завершает вызов без значения
830 Объявляет — const TArray<uint8>& Content = HttpBase.GetContent();
831 Если (Content.IsEmpty())
833   Завершает вызов без значения
836 Вызывает UE_LOGFMT(LogHttp, Warning, "{0} Content({1}):", bIsResponse ? TEXT("Response") : TEXT("Request"), FText::AsMemory(HttpBase.GetContentLength(), EMemoryUnitStandard::IEC).ToString())
838 Объявляет — FUtf8StringView ResponseStringView(reinterpret_cast<const UTF8CHAR*>(Content.GetData()), Content.Num());
839 Объявляет — int32 StartPos = 0;
840 Объявляет — int32 EndPos = 0;
842 Цикл с условием — while (StartPos < ResponseStringView.Len())
844   Записывает в EndPos значение ResponseStringView.Find("\n", StartPos)
845   Если (EndPos == INDEX_NONE)
847     Записывает в EndPos значение ResponseStringView.Len()
850   Объявляет — int32 LengthToLog = EndPos - StartPos;
851   Цикл с условием — while (LengthToLog > 0 && ResponseStringView[StartPos + LengthToLog - 1] == '\r')
853     Записывает в LengthToLog значение LengthToLog - 1
856   Если (LengthToLog > 0)
858     Объявляет — FUtf8StringView Line(&ResponseStringView[StartPos], LengthToLog);
859     Вызывает UE_LOGFMT(LogHttp, Warning, "{Line}", Line)
862   Записывает в StartPos значение EndPos + 1
```

<a id="sym-1503446"></a>

## FHttpRequestCommon::OnFinishRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.cpp, строка 866 · function

```
void FHttpRequestCommon::OnFinishRequest(bool bSucceeded)
```

AST · строки 866–885

```
870 Если (ResponseCommon)
872   Записывает в ResponseCommon->bIsReady значение true
875 Если (bSucceeded)
877   Вызывает HandleRequestSucceed()
879 Иначе
881   Вызывает HandleRequestFailed()
884 Вызывает OnProcessRequestComplete().ExecuteIfBound(SharedThis(this), ResponseCommon, bSucceeded)
```

<a id="sym-1503447"></a>

## FHttpRequestCommon::FHttpRequestCommon

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 17 · prototype

```
FHttpRequestCommon::FHttpRequestCommon()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503374)

<a id="sym-1503448"></a>

## FHttpRequestCommon::GetURLParameter

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 20 · prototype

```
FString FHttpRequestCommon::GetURLParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503375)

Комментарий исходника

```
IHttpBase
```

<a id="sym-1503449"></a>

## FHttpRequestCommon::SetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 23 · prototype

```
void FHttpRequestCommon::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503376)

Комментарий исходника

```
IHttpRequest
```

<a id="sym-1503450"></a>

## FHttpRequestCommon::GetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 24 · prototype

```
FString FHttpRequestCommon::GetHeader(const FString & HeaderName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503377)

<a id="sym-1503451"></a>

## FHttpRequestCommon::GetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 25 · prototype

```
EHttpRequestStatus::Type FHttpRequestCommon::GetStatus() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503378)

<a id="sym-1503452"></a>

## FHttpRequestCommon::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 26 · prototype

```
const FString & FHttpRequestCommon::GetEffectiveURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503379)

<a id="sym-1503453"></a>

## FHttpRequestCommon::GetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 27 · prototype

```
EHttpFailureReason FHttpRequestCommon::GetFailureReason() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503380)

<a id="sym-1503454"></a>

## FHttpRequestCommon::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 28 · prototype

```
void FHttpRequestCommon::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InDelegateThreadPolicy)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503392)

<a id="sym-1503455"></a>

## FHttpRequestCommon::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 29 · prototype

```
EHttpRequestDelegateThreadPolicy FHttpRequestCommon::GetDelegateThreadPolicy() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503393)

<a id="sym-1503456"></a>

## FHttpRequestCommon::GetOption

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 30 · prototype

```
FString FHttpRequestCommon::GetOption(const FName Option) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503394)

<a id="sym-1503457"></a>

## FHttpRequestCommon::SetOption

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 31 · prototype

```
void FHttpRequestCommon::SetOption(const FName Option,const FString & OptionValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503395)

<a id="sym-1503458"></a>

## FHttpRequestCommon::SetTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 33 · prototype

```
void FHttpRequestCommon::SetTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503401)

<a id="sym-1503459"></a>

## FHttpRequestCommon::ClearTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 34 · prototype

```
void FHttpRequestCommon::ClearTimeout()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503402)

<a id="sym-1503460"></a>

## FHttpRequestCommon::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 35 · prototype

```
void FHttpRequestCommon::ResetTimeoutStatus()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503403)

<a id="sym-1503461"></a>

## FHttpRequestCommon::GetTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 36 · prototype

```
TOptional<float> FHttpRequestCommon::GetTimeout() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503404)

<a id="sym-1503462"></a>

## FHttpRequestCommon::GetTimeoutOrDefault

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 37 · prototype

```
float FHttpRequestCommon::GetTimeoutOrDefault() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503405)

<a id="sym-1503463"></a>

## FHttpRequestCommon::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 39 · prototype

```
void FHttpRequestCommon::SetActivityTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503406)

<a id="sym-1503464"></a>

## FHttpRequestCommon::GetResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 41 · prototype

```
const FHttpResponsePtr FHttpRequestCommon::GetResponse() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503407)

<a id="sym-1503465"></a>

## FHttpRequestCommon::FinishRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 44 · prototype

```
void FHttpRequestCommon::FinishRequest()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503466"></a>

## FHttpRequestCommon::CancelRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 46 · prototype

```
void FHttpRequestCommon::CancelRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503408)

<a id="sym-1503467"></a>

## FHttpRequestCommon::Shutdown

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 48 · prototype

```
void FHttpRequestCommon::Shutdown()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503420)

<a id="sym-1503468"></a>

## FHttpRequestCommon::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 50 · prototype

```
void FHttpRequestCommon::ProcessRequestUntilComplete()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503421)

<a id="sym-1503469"></a>

## FHttpRequestCommon::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 52 · prototype

```
bool FHttpRequestCommon::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503427)

<a id="sym-1503470"></a>

## FHttpRequestCommon::GetElapsedTime

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 54 · prototype

```
float FHttpRequestCommon::GetElapsedTime() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503428)

<a id="sym-1503471"></a>

## FHttpRequestCommon::IsThreadedRequestComplete

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 56 · prototype

```
bool FHttpRequestCommon::IsThreadedRequestComplete()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503472"></a>

## FHttpRequestCommon::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 57 · prototype

```
bool FHttpRequestCommon::StartThreadedRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503429)

<a id="sym-1503473"></a>

## FHttpRequestCommon::TickThreadedRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 58 · prototype

```
void FHttpRequestCommon::TickThreadedRequest(float DeltaSeconds)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503474"></a>

## FHttpRequestCommon::StartWaitingInQueue

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 60 · prototype

```
void FHttpRequestCommon::StartWaitingInQueue()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503430)

<a id="sym-1503475"></a>

## FHttpRequestCommon::GetTimeStartedWaitingInQueue

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 61 · prototype

```
double FHttpRequestCommon::GetTimeStartedWaitingInQueue() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503431)

<a id="sym-1503476"></a>

## FHttpRequestCommon::SetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 63 · prototype

```
void FHttpRequestCommon::SetURL(const FString & InURL)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503432)

<a id="sym-1503477"></a>

## FHttpRequestCommon::GetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 64 · prototype

```
const FString & FHttpRequestCommon::GetURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503433)

<a id="sym-1503478"></a>

## FHttpRequestCommon::SetPriority

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 66 · prototype

```
void FHttpRequestCommon::SetPriority(EHttpRequestPriority InPriority)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503434)

<a id="sym-1503479"></a>

## FHttpRequestCommon::GetPriority

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 67 · prototype

```
EHttpRequestPriority FHttpRequestCommon::GetPriority() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503435)

<a id="sym-1503480"></a>

## FHttpRequestCommon::ClearInCaseOfRetry

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 69 · prototype

```
void FHttpRequestCommon::ClearInCaseOfRetry()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503388)

<a id="sym-1503481"></a>

## FHttpRequestCommon::SetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 71 · prototype

```
void FHttpRequestCommon::SetStatus(EHttpRequestStatus::Type InCompletionStatus)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503399)

<a id="sym-1503482"></a>

## FHttpRequestCommon::SetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 72 · prototype

```
void FHttpRequestCommon::SetFailureReason(EHttpFailureReason InFailureReason)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503400)

<a id="sym-1503483"></a>

## FHttpRequestCommon::PreProcess

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 78 · prototype

```
bool FHttpRequestCommon::PreProcess()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503386)

Комментарий исходника

```
Check if this request is valid or allowed, before actually process the request
```

<a id="sym-1503484"></a>

## FHttpRequestCommon::PostProcess

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 79 · prototype

```
void FHttpRequestCommon::PostProcess()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503387)

<a id="sym-1503485"></a>

## FHttpRequestCommon::PopulateUserAgentHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 80 · prototype

```
void FHttpRequestCommon::PopulateUserAgentHeader()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503385)

<a id="sym-1503486"></a>

## FHttpRequestCommon::SetupRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 81 · prototype

```
bool FHttpRequestCommon::SetupRequest()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503487"></a>

## FHttpRequestCommon::PreCheck

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 82 · prototype

```
bool FHttpRequestCommon::PreCheck() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503381)

<a id="sym-1503488"></a>

## FHttpRequestCommon::FinishRequestNotInHttpManager

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 87 · prototype

```
void FHttpRequestCommon::FinishRequestNotInHttpManager()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503389)

Комментарий исходника

```
Finish the request when it's not in http manager
```

<a id="sym-1503489"></a>

## FHttpRequestCommon::HandleRequestSucceed

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 89 · prototype

```
void FHttpRequestCommon::HandleRequestSucceed()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503396)

<a id="sym-1503490"></a>

## FHttpRequestCommon::HandleRequestFailed

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 90 · prototype

```
void FHttpRequestCommon::HandleRequestFailed()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503397)

<a id="sym-1503491"></a>

## FHttpRequestCommon::StartActivityTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 92 · prototype

```
void FHttpRequestCommon::StartActivityTimeoutTimer()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503410)

<a id="sym-1503492"></a>

## FHttpRequestCommon::StartActivityTimeoutTimerBy

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 93 · prototype

```
void FHttpRequestCommon::StartActivityTimeoutTimerBy(double DelayToTrigger)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503411)

<a id="sym-1503493"></a>

## FHttpRequestCommon::ResetActivityTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 94 · prototype

```
void FHttpRequestCommon::ResetActivityTimeoutTimer(FStringView Reason)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503414)

<a id="sym-1503494"></a>

## FHttpRequestCommon::OnActivityTimeoutTimerTaskTrigger

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 95 · prototype

```
void FHttpRequestCommon::OnActivityTimeoutTimerTaskTrigger()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503413)

<a id="sym-1503495"></a>

## FHttpRequestCommon::StopActivityTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 96 · prototype

```
void FHttpRequestCommon::StopActivityTimeoutTimer()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503415)

<a id="sym-1503496"></a>

## FHttpRequestCommon::StartTotalTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 97 · prototype

```
void FHttpRequestCommon::StartTotalTimeoutTimer()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503416)

<a id="sym-1503497"></a>

## FHttpRequestCommon::StopTotalTimeoutTimer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 98 · prototype

```
void FHttpRequestCommon::StopTotalTimeoutTimer()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503419)

<a id="sym-1503498"></a>

## FHttpRequestCommon::OnTotalTimeoutTimerTaskTrigger

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 99 · prototype

```
void FHttpRequestCommon::OnTotalTimeoutTimerTaskTrigger()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503418)

<a id="sym-1503499"></a>

## FHttpRequestCommon::AbortRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 101 · prototype

```
void FHttpRequestCommon::AbortRequest()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503500"></a>

## FHttpRequestCommon::CleanupRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 103 · prototype

```
void FHttpRequestCommon::CleanupRequest()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503501"></a>

## FHttpRequestCommon::HandleStatusCodeReceived

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 105 · prototype

```
void FHttpRequestCommon::HandleStatusCodeReceived(int32 StatusCode)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503423)

<a id="sym-1503502"></a>

## FHttpRequestCommon::TriggerStatusCodeReceivedDelegate

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 106 · prototype

```
void FHttpRequestCommon::TriggerStatusCodeReceivedDelegate(int32 StatusCode)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503424)

<a id="sym-1503503"></a>

## FHttpRequestCommon::SetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 108 · prototype

```
void FHttpRequestCommon::SetEffectiveURL(const FString & InEffectiveURL)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503426)

<a id="sym-1503504"></a>

## FHttpRequestCommon::PassReceivedDataToStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 110 · prototype

```
bool FHttpRequestCommon::PassReceivedDataToStream(void * Ptr,int64 Length)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503436)

<a id="sym-1503505"></a>

## FHttpRequestCommon::StopPassingReceivedData

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 111 · prototype

```
void FHttpRequestCommon::StopPassingReceivedData()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503437)

<a id="sym-1503506"></a>

## FHttpRequestCommon::GetActivityTimeoutOrDefault

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 113 · prototype

```
float FHttpRequestCommon::GetActivityTimeoutOrDefault() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503438)

<a id="sym-1503507"></a>

## FHttpRequestCommon::SetContentAsStreamedFileDefaultImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 115 · prototype

```
bool FHttpRequestCommon::SetContentAsStreamedFileDefaultImpl(const FString & Filename)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503439)

<a id="sym-1503508"></a>

## FHttpRequestCommon::OpenRequestPayloadDefaultImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 116 · prototype

```
bool FHttpRequestCommon::OpenRequestPayloadDefaultImpl()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503440)

<a id="sym-1503509"></a>

## FHttpRequestCommon::CloseRequestPayloadDefaultImpl

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 117 · prototype

```
void FHttpRequestCommon::CloseRequestPayloadDefaultImpl()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503441)

<a id="sym-1503510"></a>

## FHttpRequestCommon::LogFailure

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 119 · prototype

```
void FHttpRequestCommon::LogFailure() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503398)

<a id="sym-1503511"></a>

## FHttpRequestCommon::LogRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 120 · prototype

```
void FHttpRequestCommon::LogRequest() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503442)

<a id="sym-1503512"></a>

## FHttpRequestCommon::LogResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 121 · prototype

```
void FHttpRequestCommon::LogResponse(const TSharedPtr<FHttpResponseCommon> & InResponse) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503443)

<a id="sym-1503513"></a>

## FHttpRequestCommon::LogHeaders

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 122 · prototype

```
void FHttpRequestCommon::LogHeaders(const TMap<FString,FString> & Headers,bool bShouldLogAsWarning,bool bIsResponse) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503444)

<a id="sym-1503514"></a>

## FHttpRequestCommon::LogContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 123 · prototype

```
void FHttpRequestCommon::LogContent(bool bShouldLogDetails,const IHttpBase & HttpBase,bool bIsResponse) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503445)

<a id="sym-1503515"></a>

## FHttpRequestCommon::TriggerMockResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 124 · prototype

```
bool FHttpRequestCommon::TriggerMockResponse()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503382)

<a id="sym-1503516"></a>

## FHttpRequestCommon::InitResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 126 · prototype

```
void FHttpRequestCommon::InitResponse()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503384)

<a id="sym-1503517"></a>

## FHttpRequestCommon::CreateResponse

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 128 · prototype

```
FHttpResponsePtr FHttpRequestCommon::CreateResponse()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503518"></a>

## FHttpRequestCommon::MockResponseData

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 130 · prototype

```
void FHttpRequestCommon::MockResponseData()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503519"></a>

## FHttpRequestCommon::OnFinishRequest

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestCommon.h, строка 132 · prototype

```
void FHttpRequestCommon::OnFinishRequest(bool bSucceeded)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503446)

<a id="sym-1503520"></a>

## FHttpRequestImpl::OnProcessRequestComplete

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 7 · function

```
FHttpRequestCompleteDelegate & FHttpRequestImpl::OnProcessRequestComplete()
```

Границы Ctags · строки 7–10

```
9 Возвращает RequestCompleteDelegate
```

<a id="sym-1503521"></a>

## FHttpRequestImpl::OnRequestProgress64

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 12 · function

```
FHttpRequestProgressDelegate64 & FHttpRequestImpl::OnRequestProgress64()
```

Границы Ctags · строки 12–15

```
14 Возвращает RequestProgressDelegate64
```

<a id="sym-1503522"></a>

## FHttpRequestImpl::OnStatusCodeReceived

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 17 · function

```
FHttpRequestStatusCodeReceivedDelegate & FHttpRequestImpl::OnStatusCodeReceived()
```

Границы Ctags · строки 17–20

```
19 Возвращает StatusCodeReceivedDelegate
```

<a id="sym-1503523"></a>

## FHttpRequestImpl::OnHeaderReceived

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 22 · function

```
FHttpRequestHeaderReceivedDelegate & FHttpRequestImpl::OnHeaderReceived()
```

Границы Ctags · строки 22–25

```
24 Возвращает HeaderReceivedDelegate
```

<a id="sym-1503524"></a>

## FHttpRequestImpl::OnRequestWillRetry

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 27 · function

```
FHttpRequestWillRetryDelegate & FHttpRequestImpl::OnRequestWillRetry()
```

Границы Ctags · строки 27–30

```
29 Возвращает OnRequestWillRetryDelegate
```

<a id="sym-1503525"></a>

## FHttpRequestImpl::Shutdown

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 32 · function

```
void FHttpRequestImpl::Shutdown()
```

AST · строки 32–38

```
34 Вызывает OnProcessRequestComplete().Unbind()
35 Вызывает OnRequestProgress64().Unbind()
36 Вызывает OnStatusCodeReceived().Unbind()
37 Вызывает OnHeaderReceived().Unbind()
```

<a id="sym-1503526"></a>

## FHttpRequestImpl::BroadcastResponseHeadersReceived

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestImpl.cpp, строка 40 · function

```
void FHttpRequestImpl::BroadcastResponseHeadersReceived()
```

AST · строки 40–63

```
42 Если (OnHeaderReceived().IsBound())
44   Объявляет — const FHttpResponsePtr Response = GetResponse();
45   Если (Response.IsValid())
47     Объявляет — const FHttpRequestPtr ThisPtr(SharedThis(this));
48     Объявляет — const TArray<FString> AllHeaders = Response->GetAllHeaders();
49     Перебор — for (const FString& Header : AllHeaders)
51       Объявляет — FString HeaderName;
52       Объявляет — FString HeaderValue;
53       Если (Header.Split(TEXT(":"), &HeaderName, &HeaderValue))
55         Вызывает HeaderValue.TrimStartInline()
57         Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRequestImpl_BroadcastResponseHeadersReceived_OnHeaderReceived)
58         Вызывает OnHeaderReceived().ExecuteIfBound(ThisPtr, HeaderName, HeaderValue)
```

<a id="sym-1503527"></a>

## FGenericPlatformHttp::IsURLEncoded

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 10 · function

```
bool FGenericPlatformHttp::IsURLEncoded(const TArray<uint8> & Payload)
```

AST · строки 10–36

```
12 Объявляет — static char AllowedChars[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_.~";
13 Объявляет — static bool bTableFilled = false;
14 Объявляет — static bool AllowedTable[256] = { false };
16 Если (!bTableFilled)
18   Цикл — for (int32 Idx = 0; Idx < UE_ARRAY_COUNT(AllowedChars) - 1; ++Idx) // -1 to avoid trailing 0
20     Объявляет — uint8 AllowedCharIdx = static_cast<uint8>(AllowedChars[Idx]);
21     Вызывает check(AllowedCharIdx < UE_ARRAY_COUNT(AllowedTable))
22     Записывает в AllowedTable[AllowedCharIdx] значение true
25   Записывает в bTableFilled значение true
28 Объявляет — const int32 Num = Payload.Num();
29 Цикл — for (int32 Idx = 0; Idx < Num; ++Idx)
31   Если (!AllowedTable[Payload[Idx]])
32     Возвращает false
35 Возвращает true
```

<a id="sym-1503528"></a>

## FRequestPayloadInFileStream::FRequestPayloadInFileStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 38 · function

```
FRequestPayloadInFileStream::FRequestPayloadInFileStream(const FString & InFilename)
```

AST · строки 38–41

```
39 Инициализирует — : Filename(InFilename)
40 Пустое тело функции.
```

<a id="sym-1503529"></a>

## FRequestPayloadInFileStream::FRequestPayloadInFileStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 43 · function

```
FRequestPayloadInFileStream::FRequestPayloadInFileStream(TSharedRef<FArchive> InFile,bool bInCloseWhenComplete)
```

AST · строки 43–47

```
44 Инициализирует — : File(InFile) , bCloseWhenComplete(bInCloseWhenComplete)
46 Пустое тело функции.
```

<a id="sym-1503530"></a>

## FRequestPayloadInFileStream::~FRequestPayloadInFileStream

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 49 · function

```
FRequestPayloadInFileStream::~FRequestPayloadInFileStream()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1503531"></a>

## FRequestPayloadInFileStream::GetContentLength

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 53 · function

```
uint64 FRequestPayloadInFileStream::GetContentLength() const
```

AST · строки 53–56

```
55 Возвращает File ? File->TotalSize() : 0
```

<a id="sym-1503532"></a>

## FRequestPayloadInFileStream::GetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 58 · function

```
const TArray<uint8> & FRequestPayloadInFileStream::GetContent() const
```

Границы Ctags · строки 58–63

```
60 Вызывает ensureMsgf(false, TEXT("GetContent() on a streaming request payload is not allowed"))
61 Объявляет — static const TArray<uint8> NotSupported;
62 Возвращает NotSupported
```

<a id="sym-1503533"></a>

## FRequestPayloadInFileStream::IsURLEncoded

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 65 · function

```
bool FRequestPayloadInFileStream::IsURLEncoded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–70

```
69 Возвращает false
```

<a id="sym-1503534"></a>

## FRequestPayloadInFileStream::FillOutputBuffer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 72 · function

```
size_t FRequestPayloadInFileStream::FillOutputBuffer(void * OutputBuffer,size_t MaxOutputBufferSize,size_t SizeAlreadySent)
```

AST · строки 72–75

```
74 Возвращает FillOutputBuffer(TArrayView<uint8>(static_cast<uint8*>(OutputBuffer), MaxOutputBufferSize), SizeAlreadySent)
```

<a id="sym-1503535"></a>

## FRequestPayloadInFileStream::FillOutputBuffer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 77 · function

```
size_t FRequestPayloadInFileStream::FillOutputBuffer(TArrayView<uint8> OutputBuffer,size_t SizeAlreadySent)
```

AST · строки 77–97

```
79 Если (!File)
81   Возвращает 0
84 Объявляет — const size_t ContentLength = GetContentLength();
85 Вызывает check(SizeAlreadySent <= ContentLength)
86 Объявляет — const size_t SizeToSend = ContentLength - SizeAlreadySent;
87 Объявляет — const size_t SizeToSendThisTime = FMath::Min(SizeToSend, static_cast<size_t>(OutputBuffer.Num()));
88 Если (SizeToSendThisTime != 0)
90   Если (File->Tell() != SizeAlreadySent)
92     Вызывает File->Seek(SizeAlreadySent)
94   Вызывает File->Serialize(OutputBuffer.GetData(), static_cast<int64>(SizeToSendThisTime))
96 Возвращает SizeToSendThisTime
```

<a id="sym-1503536"></a>

## FRequestPayloadInFileStream::Open

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 99 · function

```
bool FRequestPayloadInFileStream::Open()
```

AST · строки 99–115

```
101 Если (!File && !Filename.IsEmpty())
103   Объявляет — FArchive* RawFile = IFileManager::Get().CreateFileReader(*Filename);
104   Если (!RawFile)
106     Вызывает UE_LOGF(LogHttp, Warning, "FRequestPayloadInFileStream::Open Failed to open %ls for reading", *Filename)
107     Возвращает false
110   Записывает в File значение MakeShareable(RawFile)
111   Записывает в bCloseWhenComplete значение true
114 Возвращает File != nullptr
```

<a id="sym-1503537"></a>

## FRequestPayloadInFileStream::Close

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 117 · function

```
void FRequestPayloadInFileStream::Close()
```

AST · строки 117–124

```
119 Если (bCloseWhenComplete && File)
121   Вызывает File->Close()
122   Вызывает File.Reset()
```

<a id="sym-1503538"></a>

## FRequestPayloadInMemory::FRequestPayloadInMemory

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 126 · function

```
FRequestPayloadInMemory::FRequestPayloadInMemory(const TArray<uint8> & Array)
```

AST · строки 126–128

```
126 Инициализирует — : Buffer(Array)
127 Пустое тело функции.
```

<a id="sym-1503539"></a>

## FRequestPayloadInMemory::FRequestPayloadInMemory

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 130 · function

```
FRequestPayloadInMemory::FRequestPayloadInMemory(TArray<uint8> && Array)
```

AST · строки 130–132

```
130 Инициализирует — : Buffer(MoveTemp(Array))
131 Пустое тело функции.
```

<a id="sym-1503540"></a>

## FRequestPayloadInMemory::~FRequestPayloadInMemory

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 134 · function

```
FRequestPayloadInMemory::~FRequestPayloadInMemory()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1503541"></a>

## FRequestPayloadInMemory::GetContentLength

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 138 · function

```
uint64 FRequestPayloadInMemory::GetContentLength() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Buffer.Num()
```

<a id="sym-1503542"></a>

## FRequestPayloadInMemory::GetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 143 · function

```
const TArray<uint8> & FRequestPayloadInMemory::GetContent() const
```

Границы Ctags · строки 143–146

```
145 Возвращает Buffer
```

<a id="sym-1503543"></a>

## FRequestPayloadInMemory::IsURLEncoded

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 148 · function

```
bool FRequestPayloadInMemory::IsURLEncoded() const
```

Возвращает результат FGenericPlatformHttp::IsURLEncoded с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FGenericPlatformHttp::IsURLEncoded(Buffer)
```

<a id="sym-1503544"></a>

## FRequestPayloadInMemory::FillOutputBuffer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 153 · function

```
size_t FRequestPayloadInMemory::FillOutputBuffer(void * OutputBuffer,size_t MaxOutputBufferSize,size_t SizeAlreadySent)
```

AST · строки 153–156

```
155 Возвращает FillOutputBuffer(TArrayView<uint8>(static_cast<uint8*>(OutputBuffer), MaxOutputBufferSize), SizeAlreadySent)
```

<a id="sym-1503545"></a>

## FRequestPayloadInMemory::FillOutputBuffer

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 158 · function

```
size_t FRequestPayloadInMemory::FillOutputBuffer(TArrayView<uint8> OutputBuffer,size_t SizeAlreadySent)
```

AST · строки 158–169

```
160 Объявляет — const size_t ContentLength = static_cast<size_t>(Buffer.Num());
161 Вызывает check(SizeAlreadySent <= ContentLength)
162 Объявляет — const size_t SizeToSend = ContentLength - SizeAlreadySent;
163 Объявляет — const size_t SizeToSendThisTime = FMath::Min(SizeToSend, static_cast<size_t>(OutputBuffer.Num()));
164 Если (SizeToSendThisTime != 0)
166   Вызывает FMemory::Memcpy(OutputBuffer.GetData(), Buffer.GetData() + SizeAlreadySent, SizeToSendThisTime)
168 Возвращает SizeToSendThisTime
```

<a id="sym-1503546"></a>

## FRequestPayloadInMemory::Open

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 171 · function

```
bool FRequestPayloadInMemory::Open()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–174

```
173 Возвращает true
```

<a id="sym-1503547"></a>

## FRequestPayloadInMemory::Close

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpRequestPayload.cpp, строка 176 · function

```
void FRequestPayloadInMemory::Close()
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1503548"></a>

## FHttpResponseCommon::FHttpResponseCommon

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 8 · function

```
FHttpResponseCommon::FHttpResponseCommon(const FHttpRequestCommon & HttpRequest)
```

AST · строки 8–14

```
9 Инициализирует — : URL(HttpRequest.GetURL()) , EffectiveURL(HttpRequest.GetEffectiveURL()) , CompletionStatus(HttpRequest.GetStatus()) , FailureReason(HttpRequest.GetFailureReason())
13 Пустое тело функции.
```

<a id="sym-1503549"></a>

## FHttpResponseCommon::GetURLParameter

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 16 · function

```
FString FHttpResponseCommon::GetURLParameter(const FString & ParameterName) const
```

AST · строки 16–24

```
18 Объявляет — FString ReturnValue;
19 Если (TOptional<FString> OptionalParameterValue = FGenericPlatformHttp::GetUrlParameter(URL, ParameterName))
21   Записывает в ReturnValue значение MoveTemp(OptionalParameterValue.GetValue())
23 Возвращает ReturnValue
```

<a id="sym-1503550"></a>

## FHttpResponseCommon::GetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 26 · function

```
const FString & FHttpResponseCommon::GetURL() const
```

Границы Ctags · строки 26–29

```
28 Возвращает URL
```

<a id="sym-1503551"></a>

## FHttpResponseCommon::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 31 · function

```
const FString & FHttpResponseCommon::GetEffectiveURL() const
```

Границы Ctags · строки 31–34

```
33 Возвращает EffectiveURL
```

<a id="sym-1503552"></a>

## FHttpResponseCommon::SetRequestStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 36 · function

```
void FHttpResponseCommon::SetRequestStatus(EHttpRequestStatus::Type InCompletionStatus)
```

Выполняет присваивание CompletionStatus из InCompletionStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в CompletionStatus значение InCompletionStatus
```

<a id="sym-1503553"></a>

## FHttpResponseCommon::GetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 41 · function

```
EHttpRequestStatus::Type FHttpResponseCommon::GetStatus() const
```

AST · строки 41–44

```
43 Возвращает CompletionStatus
```

<a id="sym-1503554"></a>

## FHttpResponseCommon::SetRequestFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 46 · function

```
void FHttpResponseCommon::SetRequestFailureReason(EHttpFailureReason InFailureReason)
```

Выполняет присваивание FailureReason из InFailureReason. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в FailureReason значение InFailureReason
```

<a id="sym-1503555"></a>

## FHttpResponseCommon::GetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 51 · function

```
EHttpFailureReason FHttpResponseCommon::GetFailureReason() const
```

AST · строки 51–54

```
53 Возвращает FailureReason
```

<a id="sym-1503556"></a>

## FHttpResponseCommon::SetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 56 · function

```
void FHttpResponseCommon::SetEffectiveURL(const FString & InEffectiveURL)
```

Выполняет присваивание EffectiveURL из InEffectiveURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в EffectiveURL значение InEffectiveURL
```

<a id="sym-1503557"></a>

## FHttpResponseCommon::GetResponseCode

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 61 · function

```
int32 FHttpResponseCommon::GetResponseCode() const
```

AST · строки 61–64

```
63 Возвращает ResponseCode
```

<a id="sym-1503558"></a>

## FHttpResponseCommon::SetResponseCode

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 66 · function

```
void FHttpResponseCommon::SetResponseCode(int32 InResponseCode)
```

Выполняет присваивание ResponseCode из InResponseCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в ResponseCode значение InResponseCode
```

<a id="sym-1503559"></a>

## FHttpResponseCommon::GetContentAsUtf8StringView

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 71 · function

```
FUtf8StringView FHttpResponseCommon::GetContentAsUtf8StringView() const
```

AST · строки 71–74

```
73 Возвращает FUtf8StringView(reinterpret_cast<const UTF8CHAR*>(Payload.GetData()), Payload.Num())
```

<a id="sym-1503560"></a>

## FHttpResponseCommon::GetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 76 · function

```
FString FHttpResponseCommon::GetHeader(const FString & HeaderName) const
```

AST · строки 76–92

```
78 Объявляет — FString Result;
79 Если (!bIsReady)
81   Вызывает UE_LOGF(LogHttp, Warning, "Can't get cached header [%ls]. Response still processing. %ls", *HeaderName, *GetURL())
83 Иначе
85   Объявляет — const FString* Header = Headers.Find(HeaderName);
86   Если (Header != NULL)
88     Записывает в Result значение *Header
91 Возвращает Result
```

<a id="sym-1503561"></a>

## FHttpResponseCommon::GetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 94 · function

```
const TArray<uint8> & FHttpResponseCommon::GetContent() const
```

Границы Ctags · строки 94–101

```
96 Если (!bIsReady)
98   Вызывает UE_LOGF(LogHttp, Warning, "Payload is incomplete. Response still processing for %ls", *GetURL())
100 Возвращает Payload
```

<a id="sym-1503562"></a>

## FHttpResponseCommon::TakeContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 103 · function

```
TArray<uint8> FHttpResponseCommon::TakeContent()
```

AST · строки 103–110

```
105 Если (!bIsReady)
107   Вызывает UE_LOGF(LogHttp, Warning, "Payload is incomplete. Response still processing for %ls", *GetURL())
109 Возвращает MoveTemp(Payload)
```

<a id="sym-1503563"></a>

## FHttpResponseCommon::GetContentAsString

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 112 · function

```
FString FHttpResponseCommon::GetContentAsString() const
```

AST · строки 112–117

```
115 Объявляет — FUTF8ToTCHAR TCHARData(reinterpret_cast<const ANSICHAR*>(Payload.GetData()), Payload.Num());
116 Возвращает FString(TCHARData.Length(), TCHARData.Get())
```

<a id="sym-1503564"></a>

## FHttpResponseCommon::AppendToPayload

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.cpp, строка 119 · function

```
void FHttpResponseCommon::AppendToPayload(const uint8 * Ptr,int64 Size)
```

Передаёт управление Payload.Append с аргументами Ptr, Size. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Payload.Append(Ptr, Size)
```

<a id="sym-1503565"></a>

## FHttpResponseCommon::FHttpResponseCommon

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 17 · prototype

```
FHttpResponseCommon::FHttpResponseCommon(const FHttpRequestCommon & HttpRequest)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503548)

<a id="sym-1503566"></a>

## FHttpResponseCommon::GetURLParameter

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 20 · prototype

```
FString FHttpResponseCommon::GetURLParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503549)

Комментарий исходника

```
IHttpBase
```

<a id="sym-1503567"></a>

## FHttpResponseCommon::GetURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 21 · prototype

```
const FString & FHttpResponseCommon::GetURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503550)

<a id="sym-1503568"></a>

## FHttpResponseCommon::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 22 · prototype

```
const FString & FHttpResponseCommon::GetEffectiveURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503551)

<a id="sym-1503569"></a>

## FHttpResponseCommon::GetStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 23 · prototype

```
EHttpRequestStatus::Type FHttpResponseCommon::GetStatus() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503553)

<a id="sym-1503570"></a>

## FHttpResponseCommon::GetFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 24 · prototype

```
EHttpFailureReason FHttpResponseCommon::GetFailureReason() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503555)

<a id="sym-1503571"></a>

## FHttpResponseCommon::GetResponseCode

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 25 · prototype

```
int32 FHttpResponseCommon::GetResponseCode() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503557)

<a id="sym-1503572"></a>

## FHttpResponseCommon::GetContentAsUtf8StringView

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 26 · prototype

```
FUtf8StringView FHttpResponseCommon::GetContentAsUtf8StringView() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503559)

<a id="sym-1503573"></a>

## FHttpResponseCommon::GetHeader

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 27 · prototype

```
FString FHttpResponseCommon::GetHeader(const FString & HeaderName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503560)

<a id="sym-1503574"></a>

## FHttpResponseCommon::GetContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 28 · prototype

```
const TArray<uint8> & FHttpResponseCommon::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503561)

<a id="sym-1503575"></a>

## FHttpResponseCommon::TakeContent

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 29 · prototype

```
TArray<uint8> FHttpResponseCommon::TakeContent()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503562)

<a id="sym-1503576"></a>

## FHttpResponseCommon::GetContentAsString

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 30 · prototype

```
FString FHttpResponseCommon::GetContentAsString() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503563)

<a id="sym-1503577"></a>

## FHttpResponseCommon::SetRequestStatus

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 33 · prototype

```
void FHttpResponseCommon::SetRequestStatus(EHttpRequestStatus::Type InCompletionStatus)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503552)

<a id="sym-1503578"></a>

## FHttpResponseCommon::SetRequestFailureReason

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 34 · prototype

```
void FHttpResponseCommon::SetRequestFailureReason(EHttpFailureReason InFailureReason)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503554)

<a id="sym-1503579"></a>

## FHttpResponseCommon::SetEffectiveURL

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 35 · prototype

```
void FHttpResponseCommon::SetEffectiveURL(const FString & InEffectiveURL)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503556)

<a id="sym-1503580"></a>

## FHttpResponseCommon::SetResponseCode

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 36 · prototype

```
void FHttpResponseCommon::SetResponseCode(int32 InResponseCode)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503558)

<a id="sym-1503581"></a>

## FHttpResponseCommon::AppendToPayload

Source/Runtime/Online/HTTP/Private/GenericPlatform/HttpResponseCommon.h, строка 37 · prototype

```
void FHttpResponseCommon::AppendToPayload(const uint8 * Ptr,int64 Size)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503564)

<a id="sym-1503582"></a>

## LexToString

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 71 · function

```
const TCHAR * LexToString(const EHttpFlushReason & FlushReason)
```

AST · строки 71–82

```
73 Выбор ветви — switch (FlushReason)
75   Ветка EHttpFlushReason::Default
75     Возвращает TEXT("Default")
76   Ветка EHttpFlushReason::Shutdown
76     Возвращает TEXT("Shutdown")
77   Ветка EHttpFlushReason::FullFlush
77     Возвращает TEXT("FullFlush")
80 Вызывает checkNoEntry()
81 Возвращает TEXT("Invalid")
```

<a id="sym-1503583"></a>

## __anon5ad50fd10111::ShouldOutputHttpWarnings

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 86 · function

```
bool __anon5ad50fd10111::ShouldOutputHttpWarnings()
```

AST · строки 86–89

```
88 Возвращает !IsRunningCommandlet() && !FApp::IsUnattended()
```

<a id="sym-1503584"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 92 · prototype

```
CSV_DEFINE_CATEGORY(HttpManager,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1503585"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 93 · prototype

```
CSV_DEFINE_STAT(HttpManager,RequestsInQueue)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503586"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 94 · prototype

```
CSV_DEFINE_STAT(HttpManager,MaxRequestsInQueue)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503587"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 95 · prototype

```
CSV_DEFINE_STAT(HttpManager,RequestsInFlight)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503588"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 96 · prototype

```
CSV_DEFINE_STAT(HttpManager,MaxRequestsInFlight)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503589"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 97 · prototype

```
CSV_DEFINE_STAT(HttpManager,MaxTimeToWaitInQueue)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503590"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 98 · prototype

```
CSV_DEFINE_STAT(HttpManager,DownloadedMB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503591"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 99 · prototype

```
CSV_DEFINE_STAT(HttpManager,BandwidthMbps)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503592"></a>

## CSV_DEFINE_STAT

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 100 · prototype

```
CSV_DEFINE_STAT(HttpManager,DurationMsAvg)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1503593"></a>

## FHttpManager::FHttpManager

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 103 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FHttpManager::FHttpManager()
```

AST · строки 103–109

```
104 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , Thread(nullptr) , CorrelationIdMethod(FHttpManager::GetDefaultCorrelationIdMethod())
108 Записывает в bFlushing значение false
```

<a id="sym-1503594"></a>

## FHttpManager::~FHttpManager

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 111 · function

```
FHttpManager::~FHttpManager()
```

AST · строки 111–118

```
113 Если (Thread)
115   Вызывает Thread->StopThread()
116   Операция — delete Thread
```

<a id="sym-1503595"></a>

## FHttpManager::Initialize

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 121 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FHttpManager::Initialize()
```

AST · строки 121–150

```
123 Если (!Thread)
125   Записывает в bUseEventLoop значение (FMath::RandRange(0, 99) < CVarHttpEventLoopEnableChance.GetValueOnGameThread())
129   Вызывает FParse::Bool(FCommandLine::Get(), TEXT("useeventloop="), bUseEventLoop)
131   Если (CVarHttpEventLoopEnableChance.GetValueOnGameThread() < 100 || !bUseEventLoop)
133     Вызывает UE_LOGF(LogHttp, Error, "Legacy http thread has been deprecated, please always use event loop thread instead.")
136   Записывает в Thread значение CreateHttpThread()
137   Вызывает Thread->StartThread()
140 Вызывает UpdateConfigs()
142 Вызывает UpdateUrlPatternsToInspect(CVarHttpUrlPatternsToInspect.AsVariable())
143 Вызывает CVarHttpUrlPatternsToInspect.AsVariable()->OnChangedDelegate().AddRaw(this, &FHttpManager::UpdateUrlPatternsToInspect)
145 Вызывает UpdateUrlPatternsToDisableFailedLog(CVarHttpUrlPatternsToDisableFailedLog.AsVariable())
146 Вызывает CVarHttpUrlPatternsToDisableFailedLog.AsVariable()->OnChangedDelegate().AddRaw(this, &FHttpManager::UpdateUrlPatternsToDisableFailedLog)
148 Вызывает UpdateUrlPatternsToMockResponse(CVarHttpUrlPatternsToMockResponse.AsVariable())
149 Вызывает CVarHttpUrlPatternsToMockResponse.AsVariable()->OnChangedDelegate().AddRaw(this, &FHttpManager::UpdateUrlPatternsToMockResponse)
```

<a id="sym-1503596"></a>

## FHttpManager::Shutdown

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 152 · function

```
void FHttpManager::Shutdown()
```

AST · строки 152–184

```
154 Вызывает CVarHttpUrlPatternsToInspect.AsVariable()->OnChangedDelegate().Clear()
155 Вызывает CVarHttpUrlPatternsToDisableFailedLog.AsVariable()->OnChangedDelegate().Clear()
156 Вызывает CVarHttpUrlPatternsToMockResponse.AsVariable()->OnChangedDelegate().Clear()
159 Объявляет — FScopeLock ScopeLock(&RequestLock);
162 Вызывает UE_CLOGF(ShouldOutputHttpWarnings() && Requests.Num(), LogHttp, Warning, "[FHttpManager::Shutdown] Unbinding delegates for %d outstanding Http Requests:", Requests.Num())
165 Цикл — for (TArray<FHttpRequestRef>::TIterator It(Requests); It; ++It)
167   Объявляет — TSharedPtr<IHttpRequest> Request = *It;
168   Вызывает StaticCastSharedPtr<FHttpRequestImpl>(Request)->Shutdown()
171   Вызывает UE_CLOGF(ShouldOutputHttpWarnings(), LogHttp, Warning, "	verb=[%ls] url=[%ls] refs=[%d] status=%ls", *Request->GetVerb(), *Request->GetURL(), Request.GetSharedReferenceCount(), EHttpRequestStatus::ToString(Request->GetStatus()))
176 Вызывает RequestAddedDelegate.Unbind()
177 Вызывает RequestCompletedDelegate.Unbind()
180 Если (!CVarHttpSkipShutdownFlush.GetValueOnAnyThread())
182   Вызывает Flush(EHttpFlushReason::Shutdown)
```

<a id="sym-1503597"></a>

## FHttpManager::HasAnyBoundDelegate

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 186 · function

```
bool FHttpManager::HasAnyBoundDelegate() const
```

AST · строки 186–210

```
188 Объявляет — FScopeLock ScopeLock(&RequestLock);
190 Цикл — for (TArray<FHttpRequestRef>::TConstIterator It(Requests); It; ++It)
192   Объявляет — const FHttpRequestRef& Request = *It;
193   Если (Request->OnProcessRequestComplete().IsBound())
195     Возвращает true
199 Если (RequestAddedDelegate.IsBound())
201   Возвращает true
204 Если (RequestCompletedDelegate.IsBound())
206   Возвращает true
209 Возвращает false
```

<a id="sym-1503598"></a>

## FHttpManager::ReloadFlushTimeLimits

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 212 · function

```
void FHttpManager::ReloadFlushTimeLimits()
```

AST · строки 212–262

```
214 Вызывает FlushTimeLimitsMap.Reset()
217 Перебор — for (EHttpFlushReason Reason : TEnumRange<EHttpFlushReason>())
219   Объявляет — double SoftLimitSeconds = 2.0;
220   Объявляет — double HardLimitSeconds = 4.0;
223   Выбор ветви — switch (Reason)
225     Ветка EHttpFlushReason::Default
226       Вызывает GConfig->GetDouble(TEXT("HTTP"), TEXT("FlushSoftTimeLimitDefault"), SoftLimitSeconds, GEngineIni)
227       Вызывает GConfig->GetDouble(TEXT("HTTP"), TEXT("FlushHardTimeLimitDefault"), HardLimitSeconds, GEngineIni)
228       Выходит из ближайшего цикла или switch — break;
229     Ветка EHttpFlushReason::Shutdown
230       Вызывает GConfig->GetDouble(TEXT("HTTP"), TEXT("FlushSoftTimeLimitShutdown"), SoftLimitSeconds, GEngineIni)
231       Вызывает GConfig->GetDouble(TEXT("HTTP"), TEXT("FlushHardTimeLimitShutdown"), HardLimitSeconds, GEngineIni)
233       Если ((HardLimitSeconds >= 0) && ((SoftLimitSeconds < 0) || (SoftLimitSeconds >= HardLimitSeconds)))
235         Вызывает UE_CLOGF(!IsRunningCommandlet(), LogHttp, Warning, "Soft limit[%.02f] is higher than the hard limit set[%.02f] in file [%ls]. Please change the soft limit to a value lower than the hard limit for Flush to work correctly. - 1 is unlimited and therefore the highest possible value.", static_cast<float>(SoftLimitSeconds), static_cast<float>(HardLimitSeconds), *GEngineIni)
237         Если (HardLimitSeconds > 0.0)
239           Записывает в SoftLimitSeconds значение HardLimitSeconds / 2.0
241         Иначе
244           Записывает в HardLimitSeconds значение 0.05
245           Записывает в SoftLimitSeconds значение 0.0
249       Выходит из ближайшего цикла или switch — break;
250     Ветка EHttpFlushReason::FullFlush
251       Записывает в SoftLimitSeconds значение -1.0
252       Записывает в HardLimitSeconds значение -1.0
253       Вызывает GConfig->GetDouble(TEXT("HTTP"), TEXT("FlushSoftTimeLimitFullFlush"), SoftLimitSeconds, GEngineIni)
254       Вызывает GConfig->GetDouble(TEXT("HTTP"), TEXT("FlushHardTimeLimitFullFlush"), HardLimitSeconds, GEngineIni)
255       Выходит из ближайшего цикла или switch — break;
258   Объявляет — FHttpFlushTimeLimit TimeLimit(SoftLimitSeconds, HardLimitSeconds);
260   Вызывает FlushTimeLimitsMap.Add(Reason, TimeLimit)
```

<a id="sym-1503599"></a>

## FHttpManager::SetCorrelationIdMethod

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 264 · function

```
void FHttpManager::SetCorrelationIdMethod(TFunction<FString ()> InCorrelationIdMethod)
```

AST · строки 264–268

```
266 Вызывает check(InCorrelationIdMethod)
267 Записывает в CorrelationIdMethod значение MoveTemp(InCorrelationIdMethod)
```

<a id="sym-1503600"></a>

## FHttpManager::CreateCorrelationId

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 270 · function

```
FString FHttpManager::CreateCorrelationId() const
```

Возвращает результат CorrelationIdMethod без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает CorrelationIdMethod()
```

<a id="sym-1503601"></a>

## HttpManagerInternal::CheckNoDuplicatedProtocol

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 279 · function

```
void HttpManagerInternal::CheckNoDuplicatedProtocol(FStringView UrlStringView)
```

AST · строки 279–288

```
281 Объявляет — const FStringView Delimiter = TEXT("://");
282 Объявляет — const int32 FoundIndex = UE::String::FindFirst(UrlStringView, Delimiter);
283 Если (FoundIndex != INDEX_NONE)
285   Объявляет — FStringView Domain = UrlStringView.RightChop(FoundIndex + Delimiter.Len());
286   Вызывает UE_CLOGF(Domain.Contains(Delimiter), LogHttp, Warning, "Duplicated delimiter '://' found in url %.*ls, is that intended?", UrlStringView.Len(), UrlStringView.GetData())
```

<a id="sym-1503602"></a>

## FHttpManager::IsDomainAllowed

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 293 · function

```
bool FHttpManager::IsDomainAllowed(const FString & Url) const
```

AST · строки 293–300

```
295 Ветка препроцессора — #if !UE_BUILD_SHIPPING
296   Вызывает HttpManagerInternal::CheckNoDuplicatedProtocol(Url)
299 Возвращает URLRequestFilter.IsRequestAllowed(Url)
```

<a id="sym-1503603"></a>

## FHttpManager::GetDefaultCorrelationIdMethod

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 303 · function

```
TFunction<FString ()> FHttpManager::GetDefaultCorrelationIdMethod()
```

AST · строки 303–306

```
305 Возвращает []{ return FGuid::NewGuid().ToString(); }
```

<a id="sym-1503604"></a>

## FHttpManager::GetDefaultCorrelationIdMethod::__anon5ad50fd10202

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 305 · function

```
FHttpManager::GetDefaultCorrelationIdMethod::__anon5ad50fd10202
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — []
305 Возвращает FGuid::NewGuid().ToString()
```

<a id="sym-1503605"></a>

## FHttpManager::OnBeforeFork

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 308 · function

```
void FHttpManager::OnBeforeFork()
```

Передаёт управление Flush с аргументами EHttpFlushReason::Default. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает Flush(EHttpFlushReason::Default)
```

<a id="sym-1503606"></a>

## FHttpManager::OnAfterFork

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 313 · function

```
void FHttpManager::OnAfterFork()
```

AST · строки 313–316

```
314 Пустое тело функции.
```

<a id="sym-1503607"></a>

## FHttpManager::OnEndFramePostFork

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 318 · function

```
void FHttpManager::OnEndFramePostFork()
```

AST · строки 318–321

```
319 Пустое тело функции.
```

<a id="sym-1503608"></a>

## FHttpManager::UpdateConfigs

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 324 · function

```
void FHttpManager::UpdateConfigs()
```

AST · строки 324–334

```
326 Вызывает URLRequestFilter.UpdateConfig(TEXT("Online.HttpManager"), GEngineIni)
328 Вызывает ReloadFlushTimeLimits()
330 Если (Thread)
332   Вызывает Thread->UpdateConfigs()
```

<a id="sym-1503609"></a>

## FHttpManager::AddGameThreadTask

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 336 · function

```
void FHttpManager::AddGameThreadTask(TFunction<void ()> && Task,float Delay)
```

AST · строки 336–345

```
338 Если (Task)
340   Вызывает GameThreadTicker.AddTicker(FTickerDelegate::CreateLambda([Task](float DeltaTime) { Task(); return false; }), Delay)
```

<a id="sym-1503610"></a>

## FHttpManager::AddGameThreadTask::__anon5ad50fd10302

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 340 · function

```
FHttpManager::AddGameThreadTask::__anon5ad50fd10302(float DeltaTime)
```

Лямбда AST · строки 340–343

```
340 Захват лямбды — [Task]
341 Вызывает Task()
342 Возвращает false
```

<a id="sym-1503611"></a>

## FHttpManager::AddHttpThreadTask

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 347 · function

```
TSharedPtr<IHttpTaskTimerHandle> FHttpManager::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay)
```

AST · строки 347–351

```
349 Вызывает check(Thread)
350 Возвращает Thread->AddHttpThreadTask(MoveTemp(Task), InDelay)
```

<a id="sym-1503612"></a>

## FHttpManager::RemoveHttpThreadTask

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 353 · function

```
void FHttpManager::RemoveHttpThreadTask(TSharedPtr<IHttpTaskTimerHandle> HttpTaskTimerHandle)
```

AST · строки 353–357

```
355 Вызывает check(Thread)
356 Вызывает HttpTaskTimerHandle->RemoveTaskFrom(Thread)
```

<a id="sym-1503613"></a>

## FHttpManager::CreateHttpThread

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 359 · function

```
FHttpThreadBase * FHttpManager::CreateHttpThread()
```

AST · строки 359–362

```
361 Возвращает new FLegacyHttpThread()
```

<a id="sym-1503614"></a>

## FHttpManager::Flush

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 364 · function

```
void FHttpManager::Flush(EHttpFlushReason FlushReason)
```

AST · строки 364–492

```
366 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpManager_Flush)
368 Если (IsCurrentThreadCompletingRequest())
370   Вызывает UE_CLOGFMT(CVarHttpFlushTriggerFatalLogDuringCompleteDelegateEnabled.GetValueOnAnyThread(), LogHttp, Fatal, "It's not supported to call Flush during http request complete delegate!")
371   Завершает вызов без значения
374 Вызывает checkf(FlushReason != EHttpFlushReason::Shutdown || !HasAnyBoundDelegate(), TEXT("Use Shutdown() instead of Flush(EHttpFlushReason::Shutdown) directly."))
378 Записывает в bFlushing значение true
380 Объявляет — double FlushTimeSoftLimitSeconds = FlushTimeLimitsMap[FlushReason].SoftLimitSeconds;
381 Объявляет — double FlushTimeHardLimitSeconds = FlushTimeLimitsMap[FlushReason].HardLimitSeconds;
385 Объявляет — float SecondsToSleepForOutstandingThreadedRequests = 0.5f;
386 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("RequestCleanupDelaySec"), SecondsToSleepForOutstandingThreadedRequests, GEngineIni)
388 Вызывает UE_CLOGF(!IsRunningCommandlet(), LogHttp, Verbose, "[FHttpManager::Flush] FlushReason [%ls] FlushTimeSoftLimitSeconds [%.3fs] FlushTimeHardLimitSeconds [%.3fs] SecondsToSleepForOutstandingThreadedRequests [%.3fs]", LexToString(FlushReason), FlushTimeSoftLimitSeconds, FlushTimeHardLimitSeconds, SecondsToSleepForOutstandingThreadedRequests)
390 Объявляет — uint32 RequestsNum = 0;
393 Объявляет — FScopeLock ScopeLock(&RequestLock);
394 Записывает в RequestsNum значение Requests.Num()
397 Вызывает UE_CLOGF(!IsRunningCommandlet() && RequestsNum, LogHttp, Verbose, "[FHttpManager::Flush] Cleanup starts for %d outstanding Http Requests.", RequestsNum)
399 Объявляет — double BeginWaitTime = FPlatformTime::Seconds();
400 Объявляет — double LastFlushTickTime = BeginWaitTime;
401 Объявляет — double StallWarnTime = BeginWaitTime + 0.5;
402 Объявляет — double AppTime = FPlatformTime::Seconds();
406 Цикл с условием — while (RequestsNum > 0 && (FlushTimeHardLimitSeconds < 0 || (AppTime - BeginWaitTime < FlushTimeHardLimitSeconds)))
408   Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_FHttpManager_Flush_Iteration)
411   Если (FlushTimeSoftLimitSeconds >= 0 && (AppTime - BeginWaitTime >= FlushTimeSoftLimitSeconds))
414     Вызывает UE_CLOGF(ShouldOutputHttpWarnings(), LogHttp, Warning, "[FHttpManager::Flush] FlushTimeSoftLimitSeconds [%.3fs] exceeded. Cancelling %d outstanding HTTP requests:", FlushTimeSoftLimitSeconds, RequestsNum)
417     Объявляет — TArray<FHttpRequestRef> RequestsToCancel;
420     Объявляет — FScopeLock ScopeLock(&RequestLock);
421     Записывает в RequestsToCancel значение Requests
424     Цикл — for (TArray<FHttpRequestRef>::TIterator It(RequestsToCancel); It; ++It)
426       Объявляет — FHttpRequestRef& Request = *It;
429       Вызывает UE_CLOGF(ShouldOutputHttpWarnings(), LogHttp, Warning, "	verb=[%ls] url=[%ls] refs=[%d] status=%ls", *Request->GetVerb(), *Request->GetURL(), Request.GetSharedReferenceCount(), EHttpRequestStatus::ToString(Request->GetStatus()))
431       Вызывает FScopedEnterBackgroundEvent(*Request->GetURL())
433       Вызывает Request->CancelRequest()
439   Вызывает FlushTick(AppTime - LastFlushTickTime)
440   Записывает в LastFlushTickTime значение AppTime
443   Объявляет — FScopeLock ScopeLock(&RequestLock);
444   Записывает в RequestsNum значение Requests.Num()
448   Если (RequestsNum > 0)
450     Если (Thread)
452       Если (Thread->NeedsSingleThreadTick())
454         Если (AppTime >= StallWarnTime)
457           Вызывает UE_CLOGF(ShouldOutputHttpWarnings(), LogHttp, Warning, "	Ticking HTTPThread for %d outstanding Http requests.", RequestsNum)
458           Записывает в StallWarnTime значение AppTime + 0.5
460         Вызывает Thread->Tick()
462       Иначе
465         Вызывает UE_CLOGF(ShouldOutputHttpWarnings(), LogHttp, Warning, "	Sleeping %.3fs to wait for %d outstanding Http Requests.", SecondsToSleepForOutstandingThreadedRequests, RequestsNum)
466         Вызывает FPlatformProcess::Sleep(SecondsToSleepForOutstandingThreadedRequests)
471   Записывает в AppTime значение FPlatformTime::Seconds()
474 Вызывает UE_CLOGF(!IsRunningCommandlet(), LogHttp, Verbose, "[FHttpManager::Flush] Cleanup ended after %.3fs. %d outstanding Http Requests.", AppTime - BeginWaitTime, RequestsNum)
477 Если (RequestsNum > 0 && (FlushTimeHardLimitSeconds > 0 && (AppTime - BeginWaitTime > FlushTimeHardLimitSeconds)) && ShouldOutputHttpWarnings())
479   Вызывает UE_LOGF(LogHttp, Warning, "[FHttpManager::Flush] FlushTimeHardLimitSeconds [%.3fs] exceeded. The following requests are being abandoned without being flushed:", FlushTimeHardLimitSeconds)
481   Объявляет — FScopeLock ScopeLock(&RequestLock);
483   Цикл — for (TArray<FHttpRequestRef>::TIterator It(Requests); It; ++It)
485     Объявляет — FHttpRequestRef& Request = *It;
487     Вызывает UE_LOGF(LogHttp, Warning, "	verb=[%ls] url=[%ls] refs=[%d] status=%ls", *Request->GetVerb(), *Request->GetURL(), Request.GetSharedReferenceCount(), EHttpRequestStatus::ToString(Request->GetStatus()))
491 Записывает в bFlushing значение false
```

<a id="sym-1503615"></a>

## FHttpManager::Tick

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 494 · function

```
bool FHttpManager::Tick(float DeltaSeconds)
```

AST · строки 494–562

```
496 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpManager_Tick)
503 Объявляет — FScopeLock ScopeLock(&GameThreadTickerLock);
504 Вызывает GameThreadTicker.Tick(DeltaSeconds)
507 Если (Thread)
511   Объявляет — FScopeLock ScopeLock(&RequestLock);
512   Перебор — for (const FHttpRequestRef& Request : Requests)
514     Вызывает Request->Tick(DeltaSeconds)
518   Объявляет — TArray<FHttpRequestCommon*> CompletedThreadedRequests;
522   Объявляет — FScopeLock ScopeLock(&CompletedRequestLock);
523   Вызывает Thread->GetCompletedRequests(CompletedThreadedRequests)
527   Перебор — for (FHttpRequestCommon* CompletedRequest : CompletedThreadedRequests)
529     Объявляет — FHttpRequestRef CompletedRequestRef = CompletedRequest->AsShared();
531     Если (!CVarHttpRemoveRequestUsingHttpThreadPolicyOnHttpThread.GetValueOnAnyThread() || CompletedRequest->GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
533       Объявляет — FScopeLock ScopeLock(&RequestLock);
534       Вызывает Requests.Remove(CompletedRequestRef)
537     Если (CompletedRequest->GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
539       Вызывает MarkCurrentThreadCompletingRequest(true)
540       Вызывает CompletedRequest->FinishRequest()
543       Вызывает BroadcastHttpRequestCompleted(CompletedRequestRef)
544       Вызывает MarkCurrentThreadCompletingRequest(false)
550 Объявляет — int32 TotalDownloadedMB = int32(HttpStats.TotalDownloadedBytes.load() >> 20);
551 Вызывает CSV_CUSTOM_STAT_DEFINED(RequestsInQueue, HttpStats.RequestsInQueue.load(), ECsvCustomStatOp::Set)
552 Вызывает CSV_CUSTOM_STAT_DEFINED(MaxRequestsInQueue, int32(HttpStats.MaxRequestsInQueue.load()), ECsvCustomStatOp::Set)
553 Вызывает CSV_CUSTOM_STAT_DEFINED(RequestsInFlight, HttpStats.RequestsInFlight.load(), ECsvCustomStatOp::Set)
554 Вызывает CSV_CUSTOM_STAT_DEFINED(MaxRequestsInFlight, int32(HttpStats.MaxRequestsInFlight.load()), ECsvCustomStatOp::Set)
555 Вызывает CSV_CUSTOM_STAT_DEFINED(MaxTimeToWaitInQueue, int32(HttpStats.MaxTimeToWaitInQueue.load()), ECsvCustomStatOp::Set)
556 Вызывает CSV_CUSTOM_STAT_DEFINED(DownloadedMB, TotalDownloadedMB, ECsvCustomStatOp::Set)
557 Вызывает CSV_CUSTOM_STAT_DEFINED(BandwidthMbps, int32(HttpStats.BandwidthMbps.load()), ECsvCustomStatOp::Set)
558 Вызывает CSV_CUSTOM_STAT_DEFINED(DurationMsAvg, int32(HttpStats.HttpDurationMsAvg.load()), ECsvCustomStatOp::Set)
561 Возвращает true
```

<a id="sym-1503616"></a>

## FHttpManager::FlushTick

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 564 · function

```
void FHttpManager::FlushTick(float DeltaSeconds)
```

Передаёт управление Tick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 564–567

```
566 Вызывает Tick(DeltaSeconds)
```

<a id="sym-1503617"></a>

## FHttpManager::AddRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 569 · function

```
void FHttpManager::AddRequest(const FHttpRequestRef & Request)
```

AST · строки 569–580

```
572 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpManager_AddRequest)
573 Объявляет — FScopeLock ScopeLock(&RequestLock);
574 Вызывает UE_CLOGF(bFlushing, LogHttp, Warning, "Adding request %ls to http manager while flushing", *Request->GetURL())
575 Вызывает Requests.Add(Request)
578 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpManager_RequestAddedDelegate)
579 Вызывает RequestAddedDelegate.ExecuteIfBound(Request)
```

<a id="sym-1503618"></a>

## FHttpManager::RemoveRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 582 · function

```
void FHttpManager::RemoveRequest(const FHttpRequestRef & Request)
```

AST · строки 582–587

```
584 Объявляет — FScopeLock ScopeLock(&RequestLock);
586 Вызывает Requests.Remove(Request)
```

<a id="sym-1503619"></a>

## FHttpManager::AddThreadedRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 589 · function

```
void FHttpManager::AddThreadedRequest(const TSharedRef<FHttpRequestCommon,ESPMode::ThreadSafe> & Request)
```

AST · строки 589–596

```
591 Вызывает check(Thread)
593 Вызывает AddRequest(Request)
595 Вызывает Thread->AddRequest(&Request.Get())
```

<a id="sym-1503620"></a>

## FHttpManager::CancelThreadedRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 598 · function

```
void FHttpManager::CancelThreadedRequest(const TSharedRef<FHttpRequestCommon,ESPMode::ThreadSafe> & Request)
```

AST · строки 598–602

```
600 Вызывает check(Thread)
601 Вызывает Thread->CancelRequest(&Request.Get())
```

<a id="sym-1503621"></a>

## FHttpManager::IsValidRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 604 · function

```
bool FHttpManager::IsValidRequest(const IHttpRequest * RequestPtr) const
```

AST · строки 604–619

```
606 Объявляет — FScopeLock ScopeLock(&RequestLock);
608 Объявляет — bool bResult = false;
609 Перебор — for (const FHttpRequestRef& Request : Requests)
611   Если (&Request.Get() == RequestPtr)
613     Записывает в bResult значение true
614     Выходит из ближайшего цикла или switch — break;
618 Возвращает bResult
```

<a id="sym-1503622"></a>

## FHttpManager::SetRequestAddedDelegate

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 621 · function

```
void FHttpManager::SetRequestAddedDelegate(const FHttpManagerRequestAddedDelegate & Delegate)
```

Выполняет присваивание RequestAddedDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 621–624

```
623 Записывает в RequestAddedDelegate значение Delegate
```

<a id="sym-1503623"></a>

## FHttpManager::SetRequestCompletedDelegate

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 626 · function

```
void FHttpManager::SetRequestCompletedDelegate(const FHttpManagerRequestCompletedDelegate & Delegate)
```

Выполняет присваивание RequestCompletedDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 626–629

```
628 Записывает в RequestCompletedDelegate значение Delegate
```

<a id="sym-1503624"></a>

## FHttpManager::DumpRequests

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 631 · function

```
void FHttpManager::DumpRequests(FOutputDevice & Ar) const
```

AST · строки 631–641

```
633 Объявляет — FScopeLock ScopeLock(&RequestLock);
635 Вызывает Ar.Logf(TEXT("------- (%d) Http Requests"), Requests.Num())
636 Перебор — for (const FHttpRequestRef& Request : Requests)
638   Вызывает Ar.Logf(TEXT("	verb=[%s] url=[%s] status=%s"), *Request->GetVerb(), *Request->GetURL(), EHttpRequestStatus::ToString(Request->GetStatus()))
```

<a id="sym-1503625"></a>

## FHttpManager::SupportsDynamicProxy

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 643 · function

```
bool FHttpManager::SupportsDynamicProxy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 643–646

```
645 Возвращает false
```

<a id="sym-1503626"></a>

## FHttpManager::BroadcastHttpRequestCompleted

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 648 · function

```
void FHttpManager::BroadcastHttpRequestCompleted(const FHttpRequestRef & Request)
```

AST · строки 648–683

```
650 Объявляет — FHttpResponsePtr Response = Request->GetResponse();
651 Если (Response.IsValid())
653   Объявляет — const int64 OldDuration = HttpStatsHistory.DurationMs[HttpStatsHistory.HistoryIndex];
654   Объявляет — const int64 NewDuration = FMath::RoundToInt64(Request->GetElapsedTime() * 1000.0f);
656   Обновляет HttpStatsHistory.TotalDuration операцией -= с OldDuration
657   Обновляет HttpStatsHistory.TotalDuration операцией += с NewDuration
658   Записывает в HttpStatsHistory.DurationMs[HttpStatsHistory.HistoryIndex] значение NewDuration
660   Объявляет — const int64 SizeBytes = Response->GetContentLength();
661   Обновляет HttpStats.TotalDownloadedBytes операцией += с SizeBytes
663   Обновляет HttpStatsHistory.TotalDownloadedBytes операцией -= с HttpStatsHistory.DownloadedBytes[HttpStatsHistory.HistoryIndex]
664   Обновляет HttpStatsHistory.TotalDownloadedBytes операцией += с SizeBytes
665   Записывает в HttpStatsHistory.DownloadedBytes[HttpStatsHistory.HistoryIndex] значение SizeBytes
667   Объявляет — const int64 TotalDuration = FMath::Max<int64>(0, HttpStatsHistory.TotalDuration);
668   Объявляет — const int64 DurationDivisor = TotalDuration + 1;
669   Записывает в HttpStats.BandwidthMbps значение (HttpStatsHistory.TotalDownloadedBytes * 8) / DurationDivisor / 1000
670   Если (FHttpStatsHistory::HttpHistoryCount > 0)
672     Записывает в HttpStats.HttpDurationMsAvg значение TotalDuration / FHttpStatsHistory::HttpHistoryCount
674     Записывает в HttpStatsHistory.HistoryIndex значение (HttpStatsHistory.HistoryIndex + 1) % FHttpStatsHistory::HttpHistoryCount
676   Иначе
678     Записывает в HttpStats.HttpDurationMsAvg значение 0
682 Вызывает RequestCompletedDelegate.ExecuteIfBound(Request)
```

<a id="sym-1503627"></a>

## FHttpManager::GetThread

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 685 · function

```
FHttpThreadBase * FHttpManager::GetThread()
```

AST · строки 685–688

```
687 Возвращает Thread
```

<a id="sym-1503628"></a>

## FHttpManager::RecordStatTimeToConnect

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 690 · function

```
void FHttpManager::RecordStatTimeToConnect(float Duration)
```

AST · строки 690–693

```
692 Записывает в HttpStats.MaxTimeToConnect значение FGenericPlatformMath::Max(Duration, HttpStats.MaxTimeToConnect.load())
```

<a id="sym-1503629"></a>

## FHttpManager::RecordStatRequestsInFlight

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 695 · function

```
void FHttpManager::RecordStatRequestsInFlight(uint32 RequestsInFlight)
```

AST · строки 695–699

```
697 Записывает в HttpStats.RequestsInFlight значение RequestsInFlight
698 Записывает в HttpStats.MaxRequestsInFlight значение FGenericPlatformMath::Max(RequestsInFlight, HttpStats.MaxRequestsInFlight.load())
```

<a id="sym-1503630"></a>

## FHttpManager::RecordStatRequestsInQueue

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 701 · function

```
void FHttpManager::RecordStatRequestsInQueue(uint32 RequestsInQueue)
```

AST · строки 701–705

```
703 Записывает в HttpStats.RequestsInQueue значение RequestsInQueue
704 Записывает в HttpStats.MaxRequestsInQueue значение FGenericPlatformMath::Max(RequestsInQueue, HttpStats.MaxRequestsInQueue.load())
```

<a id="sym-1503631"></a>

## FHttpManager::RecordMaxTimeToWaitInQueue

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 707 · function

```
void FHttpManager::RecordMaxTimeToWaitInQueue(float Duration)
```

AST · строки 707–710

```
709 Записывает в HttpStats.MaxTimeToWaitInQueue значение FGenericPlatformMath::Max(Duration, HttpStats.MaxTimeToWaitInQueue.load())
```

<a id="sym-1503632"></a>

## FHttpManager::RecordStatRequestSucceeded

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 712 · function

```
void FHttpManager::RecordStatRequestSucceeded()
```

AST · строки 712–715

```
714 Операция — ++HttpStats.RequestResults[static_cast<uint8>(EHttpFailureReason::None)]
```

<a id="sym-1503633"></a>

## FHttpManager::RecordStatRequestFailed

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 717 · function

```
void FHttpManager::RecordStatRequestFailed(EHttpFailureReason Reason)
```

AST · строки 717–724

```
719 Объявляет — const uint8 Index = static_cast<uint8>(Reason);
720 Если (Index < static_cast<uint8>(EHttpFailureReason::Count))
722   Операция — ++HttpStats.RequestResults[Index]
```

<a id="sym-1503634"></a>

## FHttpManager::RecordPlatformStats

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 726 · function

```
void FHttpManager::RecordPlatformStats(const FHttpStatsPlatform & PlatformStats)
```

Выполняет присваивание HttpStats.PlatformStats из PlatformStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 726–729

```
728 Записывает в HttpStats.PlatformStats значение PlatformStats
```

<a id="sym-1503635"></a>

## FHttpManager::UpdateUrlPatternsToInspect

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 731 · function

```
void FHttpManager::UpdateUrlPatternsToInspect(IConsoleVariable * CVar)
```

AST · строки 731–736

```
733 Объявляет — const FScopeLock CacheLock(&UrlPatternsToInspectCriticalSection);
734 Объявляет — const FString UrlPatternsToInspectStr = CVar->AsVariable()->GetString();
735 Вызывает UrlPatternsToInspectStr.ParseIntoArray(UrlPatternsToInspect, TEXT(" "))
```

<a id="sym-1503636"></a>

## FHttpManager::ShouldInspect

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 738 · function

```
bool FHttpManager::ShouldInspect(FStringView Url) const
```

AST · строки 738–750

```
740 Объявляет — const FScopeLock CacheLock(&UrlPatternsToInspectCriticalSection);
741 Перебор — for (const FString& UrlPatternToInspect : UrlPatternsToInspect)
743   Если (Url.Contains(UrlPatternToInspect))
745     Возвращает true
749 Возвращает false
```

<a id="sym-1503637"></a>

## FHttpManager::UpdateUrlPatternsToDisableFailedLog

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 752 · function

```
void FHttpManager::UpdateUrlPatternsToDisableFailedLog(IConsoleVariable * CVar)
```

AST · строки 752–757

```
754 Объявляет — const FScopeLock CacheLock(&UrlPatternsToDisableFailedLogCriticalSection);
755 Объявляет — const FString UrlPatternsToDisableFailedLogStr = CVar->AsVariable()->GetString();
756 Вызывает UrlPatternsToDisableFailedLogStr.ParseIntoArray(UrlPatternsToDisableFailedLog, TEXT(" "))
```

<a id="sym-1503638"></a>

## FHttpManager::ShouldDisableFailedLog

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 759 · function

```
bool FHttpManager::ShouldDisableFailedLog(FStringView Url) const
```

AST · строки 759–771

```
761 Объявляет — const FScopeLock CacheLock(&UrlPatternsToDisableFailedLogCriticalSection);
762 Перебор — for (const FString& UrlPatternToDisableFailedLog : UrlPatternsToDisableFailedLog)
764   Если (Url.Contains(UrlPatternToDisableFailedLog))
766     Возвращает true
770 Возвращает false
```

<a id="sym-1503639"></a>

## FHttpManager::UpdateUrlPatternsToMockResponse

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 773 · function

```
void FHttpManager::UpdateUrlPatternsToMockResponse(IConsoleVariable * CVar)
```

AST · строки 773–839

```
775 Объявляет — const FScopeLock CacheLock(&UrlPatternsToMockResponseCriticalSection);
776 Объявляет — const FString UrlPatternsToMockResponseStr = CVar->AsVariable()->GetString();
778 Объявляет — TArray<FString> UrlPatternsToMockResponseStrings;
779 Вызывает UrlPatternsToMockResponseStr.ParseIntoArray(UrlPatternsToMockResponseStrings, TEXT(" "))
781 Вызывает UrlPatternsToMockResponse.Empty()
783 Перебор — for (const FString& UrlPatternToMockResponseString : UrlPatternsToMockResponseStrings)
787   Объявляет — TArray<FString> UrlPattern;
788   Вызывает UrlPatternToMockResponseString.ParseIntoArray(UrlPattern, TEXT("->"))
789   Объявляет — const FStringView PayloadSeparator = TEXT("++");
791   Если (UrlPattern.Num() == 2)
793     Объявляет — FMockResponse MockResponse;
795     Объявляет — FString MockResponseStr = UrlPattern[1];
796     Объявляет — const int32 PayloadSeparatorIndex = UE::String::FindFirst(MockResponseStr, PayloadSeparator);
797     Если (PayloadSeparatorIndex != INDEX_NONE)
799       Записывает в MockResponse.StatusCode значение FCString::Atoi(*MockResponseStr.Left(PayloadSeparatorIndex))
800       Объявляет — FString ResponsePayload = MockResponseStr.RightChop(PayloadSeparatorIndex + PayloadSeparator.Len());
801       Объявляет — const int32 HeaderSeparatorIndex = UE::String::FindFirst(ResponsePayload, PayloadSeparator);
802       Если (HeaderSeparatorIndex != INDEX_NONE)
804         Объявляет — FString HeadersStr = ResponsePayload.RightChop(HeaderSeparatorIndex + PayloadSeparator.Len());
805         Записывает в ResponsePayload значение ResponsePayload.Left(HeaderSeparatorIndex)
807         Объявляет — TArray<FString> ResponseHeaderStrings;
808         Вызывает HeadersStr.ParseIntoArray(ResponseHeaderStrings, TEXT(","))
809         Перебор — for (const FString& ResponseHeaderString : ResponseHeaderStrings)
811           Объявляет — FString HeaderKey;
812           Объявляет — FString HeaderValue;
813           Если (ResponseHeaderString.Split(TEXT(":"), &HeaderKey, &HeaderValue))
815             Вызывает MockResponse.ResponseHeaders.Emplace(MoveTemp(HeaderKey), MoveTemp(HeaderValue))
820       Записывает в MockResponse.ResponsePayload значение StringCast<UTF8CHAR>(*ResponsePayload)
822     Иначе
824       Записывает в MockResponse.StatusCode значение FCString::Atoi(*MockResponseStr)
827     Объявляет — TArray<FString> UrlInfo;
828     Вызывает UrlPattern[0].ParseIntoArray(UrlInfo, PayloadSeparator.GetData())
830     Объявляет — FUrlToMatch UrlToMatch;
831     Записывает в UrlToMatch.Str значение UrlInfo[0]
832     Если (UrlInfo.Num() > 1)
834       Записывает в UrlToMatch.Verb значение UrlInfo[1]
836     Вызывает UrlPatternsToMockResponse.Emplace(UrlToMatch, MoveTemp(MockResponse))
```

<a id="sym-1503640"></a>

## FHttpManager::GetMockResponse

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 841 · function

```
TOptional<FHttpManager::FMockResponse> FHttpManager::GetMockResponse(FStringView Url,FStringView Verb) const
```

AST · строки 841–857

```
843 Объявляет — TOptional<FMockResponse> Result;
844 Объявляет — const FScopeLock CacheLock(&UrlPatternsToMockResponseCriticalSection);
846 Перебор — for (const TPair<FUrlToMatch, FMockResponse>& UrlPatternPair : UrlPatternsToMockResponse)
848   Объявляет — const FUrlToMatch& UrlToMatch = UrlPatternPair.Key;
849   Если (Url.Contains(UrlToMatch.Str) && (UrlToMatch.Verb.IsEmpty() || UrlToMatch.Verb.Compare(FString(Verb), ESearchCase::IgnoreCase) == 0))
851     Записывает в Result значение UrlPatternPair.Value
852     Выходит из ближайшего цикла или switch — break;
856 Возвращает Result
```

<a id="sym-1503641"></a>

## FHttpManager::MarkCurrentThreadCompletingRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 859 · function

```
void FHttpManager::MarkCurrentThreadCompletingRequest(bool bCompleting)
```

AST · строки 859–866

```
861 Ветка препроцессора — #if !UE_BUILD_SHIPPING
862   Объявляет — const FScopeLock CacheLock(&ThreadsCompletingRequestCriticalSection);
863   Объявляет — bool& ThreadMark = ThreadsCompletingRequest.FindOrAdd(FPlatformTLS::GetCurrentThreadId());
864   Записывает в ThreadMark значение bCompleting
```

<a id="sym-1503642"></a>

## FHttpManager::IsCurrentThreadCompletingRequest

Source/Runtime/Online/HTTP/Private/HttpManager.cpp, строка 868 · function

```
bool FHttpManager::IsCurrentThreadCompletingRequest() const
```

AST · строки 868–882

```
870 Ветка препроцессора — #if !UE_BUILD_SHIPPING
871   Объявляет — const FScopeLock CacheLock(&ThreadsCompletingRequestCriticalSection);
872   Объявляет — const bool* ThreadMark = ThreadsCompletingRequest.Find(FPlatformTLS::GetCurrentThreadId());
873   Если (ThreadMark == nullptr)
875     Возвращает false
878   Возвращает *ThreadMark
879   Ветка препроцессора — #else
880     Возвращает false
```

<a id="sym-1503643"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogHttp)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1503644"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 41 · prototype

```
IMPLEMENT_MODULE(FHttpModule,HTTP)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1503645"></a>

## ShouldLaunchUrl

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 46 · function

```
bool ShouldLaunchUrl(const TCHAR * Url)
```

AST · строки 46–56

```
48 Объявляет — FString SchemeName;
49 Если (FParse::SchemeNameFromURI(Url, SchemeName) && (SchemeName == TEXT("http") || SchemeName == TEXT("https")))
51   Объявляет — FHttpManager& HttpManager = FHttpModule::Get().GetHttpManager();
52   Возвращает HttpManager.IsDomainAllowed(Url)
55 Возвращает true
```

<a id="sym-1503646"></a>

## FHttpModule::UpdateConfigs

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 58 · function

```
void FHttpModule::UpdateConfigs()
```

AST · строки 58–88

```
60 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpTimeout"), HttpActivityTimeout, GEngineIni)
61 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpTotalTimeout"), HttpTotalTimeout, GEngineIni)
62 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpConnectionTimeout"), HttpConnectionTimeout, GEngineIni)
63 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpActivityTimeout"), HttpActivityTimeout, GEngineIni)
64 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpReceiveTimeout"), HttpReceiveTimeout, GEngineIni)
65 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpSendTimeout"), HttpSendTimeout, GEngineIni)
66 Вызывает GConfig->GetInt(TEXT("HTTP"), TEXT("HttpMaxConnectionsPerServer"), HttpMaxConnectionsPerServer, GEngineIni)
67 Вызывает GConfig->GetBool(TEXT("HTTP"), TEXT("bEnableHttp"), bEnableHttp, GEngineIni)
68 Вызывает GConfig->GetBool(TEXT("HTTP"), TEXT("bUseNullHttp"), bUseNullHttp, GEngineIni)
69 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpDelayTime"), HttpDelayTime, GEngineIni)
70 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpThreadActiveFrameTimeInSeconds"), HttpThreadActiveFrameTimeInSeconds, GEngineIni)
71 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpThreadActiveMinimumSleepTimeInSeconds"), HttpThreadActiveMinimumSleepTimeInSeconds, GEngineIni)
72 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpThreadIdleFrameTimeInSeconds"), HttpThreadIdleFrameTimeInSeconds, GEngineIni)
73 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpThreadIdleMinimumSleepTimeInSeconds"), HttpThreadIdleMinimumSleepTimeInSeconds, GEngineIni)
74 Вызывает GConfig->GetFloat(TEXT("HTTP"), TEXT("HttpEventLoopThreadTickIntervalInSeconds"), HttpEventLoopThreadTickIntervalInSeconds, GEngineIni)
76 Если (!FParse::Value(FCommandLine::Get(), TEXT("HttpNoProxy="), HttpNoProxy))
78   Вызывает GConfig->GetString(TEXT("HTTP"), TEXT("HttpNoProxy"), HttpNoProxy, GEngineIni)
81 Вызывает AllowedDomains.Empty()
82 Вызывает GConfig->GetArray(TEXT("HTTP"), TEXT("AllowedDomains"), AllowedDomains, GEngineIni)
84 Если (HttpManager != nullptr)
86   Вызывает HttpManager->UpdateConfigs()
```

<a id="sym-1503647"></a>

## FHttpModule::StartupModule

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 90 · function

```
void FHttpModule::StartupModule()
```

AST · строки 90–142

```
92 Записывает в Singleton значение this
93 Записывает в bWasEverLoaded значение true
95 Записывает в MaxReadBufferSize значение 256 * 1024
96 Записывает в HttpTotalTimeout значение 0.0f
97 Записывает в HttpConnectionTimeout значение 30.0f
98 Записывает в HttpActivityTimeout значение 30.0f
99 Записывает в HttpReceiveTimeout значение HttpConnectionTimeout
100 Записывает в HttpSendTimeout значение HttpConnectionTimeout
101 Записывает в HttpMaxConnectionsPerServer значение 16
102 Записывает в bEnableHttp значение true
103 Записывает в bUseNullHttp значение false
104 Записывает в HttpDelayTime значение 0
105 Записывает в HttpThreadActiveFrameTimeInSeconds значение 1.0f / 200.0f
106 Записывает в HttpThreadActiveMinimumSleepTimeInSeconds значение 0.0f
107 Записывает в HttpThreadIdleFrameTimeInSeconds значение 1.0f / 30.0f
108 Записывает в HttpThreadIdleMinimumSleepTimeInSeconds значение 0.0f
109 Записывает в HttpEventLoopThreadTickIntervalInSeconds значение 1.f / 10.f
112 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FHttpModule::OnConfigSectionsChanged)
113 Вызывает UpdateConfigs()
115 Записывает в ProxyAddress значение FPlatformHttp::GetConfiguredProxyAddress()
118 Объявляет — TArray<FString> ModulesToLoad;
119 Вызывает GConfig->GetArray(TEXT("HTTP"), TEXT("ModulesToLoad"), ModulesToLoad, GEngineIni)
120 Перебор — for (const FString& ModuleToLoad : ModulesToLoad)
122   Если (FModuleManager::Get().ModuleExists(*ModuleToLoad))
124     Вызывает FModuleManager::Get().LoadModule(*ModuleToLoad)
129 Вызывает FPlatformHttp::Init()
131 Записывает в HttpManager значение FPlatformHttp::CreatePlatformHttpManager()
132 Если (nullptr == HttpManager)
135   Записывает в HttpManager значение new FHttpManager()
137 Вызывает HttpManager->Initialize()
139 Записывает в bSupportsDynamicProxy значение HttpManager->SupportsDynamicProxy()
141 Вызывает FCoreDelegates::ShouldLaunchUrl.BindStatic(ShouldLaunchUrl)
```

<a id="sym-1503648"></a>

## FHttpModule::PostLoadCallback

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 144 · function

```
void FHttpModule::PostLoadCallback()
```

AST · строки 144–147

```
145 Пустое тело функции.
```

<a id="sym-1503649"></a>

## FHttpModule::PreUnloadCallback

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 149 · function

```
void FHttpModule::PreUnloadCallback()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-1503650"></a>

## FHttpModule::ShutdownModule

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 153 · function

```
void FHttpModule::ShutdownModule()
```

AST · строки 153–172

```
155 Вызывает FCoreDelegates::ShouldLaunchUrl.Unbind()
157 Если (HttpManager != nullptr)
160   Вызывает HttpManager->Shutdown()
164 Операция — delete HttpManager
166 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
168 Вызывает FPlatformHttp::Shutdown()
170 Записывает в HttpManager значение nullptr
171 Записывает в Singleton значение nullptr
```

<a id="sym-1503651"></a>

## FHttpModule::OnConfigSectionsChanged

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 174 · function

```
void FHttpModule::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 174–187

```
176 Если (IniFilename == GEngineIni)
178   Перебор — for (const FString& SectionName : SectionNames)
180     Если (SectionName.StartsWith(TEXT("HTTP")))
182       Вызывает UpdateConfigs()
183       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1503652"></a>

## FHttpModule::HandleHTTPCommand

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 189 · function

```
bool FHttpModule::HandleHTTPCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 189–342

```
191 Если (FParse::Command(&Cmd, TEXT("TEST")))
193   Объявляет — int32 Iterations = 1;
194   Объявляет — FString IterationsStr;
195   Вызывает FParse::Token(Cmd, IterationsStr, true)
196   Если (!IterationsStr.IsEmpty())
198     Записывает в Iterations значение FCString::Atoi(*IterationsStr)
200   Объявляет — FString Url;
201   Вызывает FParse::Token(Cmd, Url, true)
202   Если (Url.IsEmpty())
204     Записывает в Url значение TEXT("http://www.google.com")
206   Объявляет — FHttpTest* HttpTest = new FHttpTest(TEXT("GET"), TEXT(""), Url, Iterations);
207   Вызывает HttpTest->Run()
209 Иначе
209   Если (FParse::Command(&Cmd, TEXT("DUMPREQ")))
211     Вызывает GetHttpManager().DumpRequests(Ar)
213   Иначе
213     Если (FParse::Command(&Cmd, TEXT("FLUSH")))
215       Вызывает GetHttpManager().Flush(EHttpFlushReason::Default)
217 Ветка препроцессора — #if !UE_BUILD_SHIPPING
218   Объявляет — else if (FParse::Command(&Cmd, TEXT("FILEUPLOAD")))
220   Объявляет — FString UploadUrl, UploadFilename;
221   Объявляет — bool bIsCmdOk = FParse::Token(Cmd, UploadUrl, false);
222   Обновляет bIsCmdOk операцией &= с FParse::Token(Cmd, UploadFilename, false)
223   Если (bIsCmdOk)
225     Объявляет — FString HttpMethod;
226     Если (!FParse::Token(Cmd, HttpMethod, false))
228       Записывает в HttpMethod значение TEXT("PUT")
231     Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> Request = CreateRequest();
232     Вызывает Request->SetURL(UploadUrl)
233     Вызывает Request->SetVerb(HttpMethod)
234     Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/x-uehttp-upload-test"))
235     Вызывает Request->SetContentAsStreamedFile(UploadFilename)
236     Вызывает Request->ProcessRequest()
238   Иначе
240     Вызывает UE_LOGF(LogHttp, Warning, "Command expects params <upload url> <upload filename> [http verb]")
244 Объявляет — else if (FParse::Command(&Cmd, TEXT("LAUNCHREQUESTS")))
246 Объявляет — FString Verb = FParse::Token(Cmd, false);
247 Объявляет — FString Url = FParse::Token(Cmd, false);
248 Объявляет — int32 NumRequests = FCString::Atoi(*FParse::Token(Cmd, false));
249 Объявляет — bool bCancelRequests = FCString::ToBool(*FParse::Token(Cmd, false));
251 Объявляет — TArray<TSharedRef<IHttpRequest, ESPMode::ThreadSafe>> Requests;
253 Цикл — for (int32 i = 0; i < NumRequests; ++i)
255   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
256   Вызывает HttpRequest->SetURL(*Url)
257   Вызывает HttpRequest->SetVerb(*Verb)
258   Вызывает HttpRequest->OnProcessRequestComplete().BindLambda([](FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSucceeded) {})
259   Вызывает HttpRequest->ProcessRequest()
261   Вызывает Requests.Add(HttpRequest)
264 Если (bCancelRequests)
266   Перебор — for (auto Request : Requests)
268     Вызывает Request->CancelRequest()
272 Ветка препроцессора — #if UE_HTTP_SOCKET_TEST_COMMAND_ENABLED
273   Объявляет — else if (FParse::Command(&Cmd, TEXT("DUMPFDS")))
275   Объявляет — DIR* Dir = opendir("/proc/self/fd");
276   Если (!Dir)
278     Вызывает UE_LOGF(LogHttp, Warning, "Failed to open directory /proc/self/fd")
280   Иначе
282     Объявляет — struct dirent* Entry = nullptr;
283     Цикл с условием — while ((Entry = readdir(Dir)) != nullptr)
285       Если (strcmp(Entry->d_name, ".") == 0 || strcmp(Entry->d_name, "..") == 0)
287         Переходит к следующей итерации — continue;
290       Объявляет — char FullPath[2048];
291       Вызывает snprintf(FullPath, sizeof(FullPath), "/proc/self/fd/%s", Entry->d_name)
292       Объявляет — FUtf8StringView FullPathStringView(FullPath);
294       Объявляет — char Dest[1024] = { 0 };
296       Объявляет — int32 Len = readlink(FullPath, Dest, sizeof(Dest));
298       Если (Len == -1)
300         Вызывает UE_LOGFMT(LogHttp, Warning, "{FullPathStringView}", FullPathStringView)
301         Переходит к следующей итерации — continue;
304       Объявляет — FUtf8StringView DestStringView(Dest, Len);
305       Вызывает UE_LOGFMT(LogHttp, Warning, "{FullPathStringView} -> {DestStringView}", FullPathStringView, DestStringView)
308     Вызывает closedir(Dir)
311   Объявляет — else if (FParse::Command(&Cmd, TEXT("LEAKSOCKET")))
314   Объявляет — int NumLeakedSockets = 0;
315   Цикл с условием — while (true)
317     Обновляет NumLeakedSockets операцией += с 1
318     Объявляет — int Socket = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
319     Вызывает UE_LOGF(LogHttp, Log, "Leaking socket, Socket=%i, NumLeakedSockets=%i", Socket, NumLeakedSockets)
320     Если (Socket > 1024)
322       Выходит из ближайшего цикла или switch — break;
326   Объявляет — else if (FParse::Command(&Cmd, TEXT("SHOWLATESTFD")))
328   Объявляет — int Socket = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
329   Если (Socket == 0)
331     Вызывает UE_LOGF(LogHttp, Warning, "Failed to open new socket!")
333   Иначе
335     Вызывает UE_LOGF(LogHttp, Warning, "Latest socket fd is %i", Socket)
336     Вызывает close(Socket)
341 Возвращает true
```

<a id="sym-1503653"></a>

## FHttpModule::HandleHTTPCommand::__anon741e281c0102

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 258 · function

```
FHttpModule::HandleHTTPCommand::__anon741e281c0102(FHttpRequestPtr HttpRequest, FHttpResponsePtr HttpResponse, bool bSucceeded)
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — []
258 Пустое тело функции.
```

<a id="sym-1503654"></a>

## FHttpModule::Exec_Runtime

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 344 · function

```
bool FHttpModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 344–359

```
346 Если (FCString::Strnicmp(Cmd, TEXT("HTTP."), 5) == 0)
349   Возвращает false
352 Если (!FParse::Command(&Cmd, TEXT("HTTP")))
355   Возвращает false
358 Возвращает HandleHTTPCommand(Cmd, Ar)
```

<a id="sym-1503655"></a>

## FHttpModule::Get

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 361 · function

```
FHttpModule & FHttpModule::Get()
```

Границы Ctags · строки 361–373

```
363 Если (Singleton == nullptr)
367   Вызывает checkf(!bWasEverLoaded, TEXT("FHttpModule::Get() called after the HTTP module was shut down. Recreating it via Get() is not allowed. Call FModuleManager::LoadModuleChecked<FHttpModule>(\"HTTP\") explicitly if recreation is intended."))
368   Вызывает check(IsInGameThread())
369   Вызывает FModuleManager::LoadModuleChecked<FHttpModule>("HTTP")
371 Вызывает check(Singleton != nullptr)
372 Возвращает *Singleton
```

<a id="sym-1503656"></a>

## FHttpModule::CreateRequest

Source/Runtime/Online/HTTP/Private/HttpModule.cpp, строка 375 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FHttpModule::CreateRequest()
```

AST · строки 375–389

```
377 Если (bUseNullHttp)
379   Возвращает MakeShared<FNullHttpRequest, ESPMode::ThreadSafe>()
382 Если (AutoRTFM::IsClosed())
384   Возвращает MakeShared<FTransactionallySafeHttpRequest, ESPMode::ThreadSafe>()
388 Возвращает TSharedRef<IHttpRequest, ESPMode::ThreadSafe>(FPlatformHttp::ConstructRequest())
```

<a id="sym-1503657"></a>

## FHttpRequestAdapterBase::FHttpRequestAdapterBase

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 5 · function

```
FHttpRequestAdapterBase::FHttpRequestAdapterBase(const TSharedRef<IHttpRequest> & InHttpRequest)
```

AST · строки 5–8

```
6 Инициализирует — : HttpRequest(InHttpRequest)
7 Пустое тело функции.
```

<a id="sym-1503658"></a>

## FHttpRequestAdapterBase::~FHttpRequestAdapterBase

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 10 · prototype

```
FHttpRequestAdapterBase::~FHttpRequestAdapterBase()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1503659"></a>

## FHttpRequestAdapterBase::GetURL

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 12 · function

```
const FString & FHttpRequestAdapterBase::GetURL() const
```

Возвращает результат HttpRequest->GetURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12–15

```
14 Возвращает HttpRequest->GetURL()
```

<a id="sym-1503660"></a>

## FHttpRequestAdapterBase::GetURLParameter

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 17 · function

```
FString FHttpRequestAdapterBase::GetURLParameter(const FString & ParameterName) const
```

Возвращает результат HttpRequest->GetURLParameter с аргументами ParameterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает HttpRequest->GetURLParameter(ParameterName)
```

<a id="sym-1503661"></a>

## FHttpRequestAdapterBase::GetHeader

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 22 · function

```
FString FHttpRequestAdapterBase::GetHeader(const FString & HeaderName) const
```

Возвращает результат HttpRequest->GetHeader с аргументами HeaderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает HttpRequest->GetHeader(HeaderName)
```

<a id="sym-1503662"></a>

## FHttpRequestAdapterBase::GetAllHeaders

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 27 · function

```
TArray<FString> FHttpRequestAdapterBase::GetAllHeaders() const
```

Возвращает результат HttpRequest->GetAllHeaders без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает HttpRequest->GetAllHeaders()
```

<a id="sym-1503663"></a>

## FHttpRequestAdapterBase::GetContentType

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 32 · function

```
FString FHttpRequestAdapterBase::GetContentType() const
```

Возвращает результат HttpRequest->GetContentType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает HttpRequest->GetContentType()
```

<a id="sym-1503664"></a>

## FHttpRequestAdapterBase::GetContentLength

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 37 · function

```
uint64 FHttpRequestAdapterBase::GetContentLength() const
```

Возвращает результат HttpRequest->GetContentLength без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает HttpRequest->GetContentLength()
```

<a id="sym-1503665"></a>

## FHttpRequestAdapterBase::GetContent

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 42 · function

```
const TArray<uint8> & FHttpRequestAdapterBase::GetContent() const
```

Возвращает результат HttpRequest->GetContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–45

```
44 Возвращает HttpRequest->GetContent()
```

<a id="sym-1503666"></a>

## FHttpRequestAdapterBase::GetVerb

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 47 · function

```
FString FHttpRequestAdapterBase::GetVerb() const
```

Возвращает результат HttpRequest->GetVerb без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает HttpRequest->GetVerb()
```

<a id="sym-1503667"></a>

## FHttpRequestAdapterBase::GetOption

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 52 · function

```
FString FHttpRequestAdapterBase::GetOption(const FName Option) const
```

Возвращает результат HttpRequest->GetOption с аргументами Option. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает HttpRequest->GetOption(Option)
```

<a id="sym-1503668"></a>

## FHttpRequestAdapterBase::SetVerb

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 57 · function

```
void FHttpRequestAdapterBase::SetVerb(const FString & Verb)
```

Передаёт управление HttpRequest->SetVerb с аргументами Verb. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает HttpRequest->SetVerb(Verb)
```

<a id="sym-1503669"></a>

## FHttpRequestAdapterBase::SetURL

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 62 · function

```
void FHttpRequestAdapterBase::SetURL(const FString & URL)
```

Передаёт управление HttpRequest->SetURL с аргументами URL. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает HttpRequest->SetURL(URL)
```

<a id="sym-1503670"></a>

## FHttpRequestAdapterBase::SetOption

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 67 · function

```
void FHttpRequestAdapterBase::SetOption(const FName Option,const FString & OptionValue)
```

Передаёт управление HttpRequest->SetOption с аргументами Option, OptionValue. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает HttpRequest->SetOption(Option, OptionValue)
```

<a id="sym-1503671"></a>

## FHttpRequestAdapterBase::SetContent

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 72 · function

```
void FHttpRequestAdapterBase::SetContent(const TArray<uint8> & ContentPayload)
```

Передаёт управление HttpRequest->SetContent с аргументами ContentPayload. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает HttpRequest->SetContent(ContentPayload)
```

<a id="sym-1503672"></a>

## FHttpRequestAdapterBase::SetContent

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 77 · function

```
void FHttpRequestAdapterBase::SetContent(TArray<uint8> && ContentPayload)
```

AST · строки 77–80

```
79 Вызывает HttpRequest->SetContent(MoveTemp(ContentPayload))
```

<a id="sym-1503673"></a>

## FHttpRequestAdapterBase::SetContentAsString

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 82 · function

```
void FHttpRequestAdapterBase::SetContentAsString(const FString & ContentString)
```

Передаёт управление HttpRequest->SetContentAsString с аргументами ContentString. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает HttpRequest->SetContentAsString(ContentString)
```

<a id="sym-1503674"></a>

## FHttpRequestAdapterBase::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 87 · function

```
bool FHttpRequestAdapterBase::SetContentAsStreamedFile(const FString & Filename)
```

Возвращает результат HttpRequest->SetContentAsStreamedFile с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает HttpRequest->SetContentAsStreamedFile(Filename)
```

<a id="sym-1503675"></a>

## FHttpRequestAdapterBase::SetContentFromStream

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 92 · function

```
bool FHttpRequestAdapterBase::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

Возвращает результат HttpRequest->SetContentFromStream с аргументами Stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает HttpRequest->SetContentFromStream(Stream)
```

<a id="sym-1503676"></a>

## FHttpRequestAdapterBase::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 97 · function

```
bool FHttpRequestAdapterBase::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

Возвращает результат HttpRequest->SetResponseBodyReceiveStream с аргументами Stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает HttpRequest->SetResponseBodyReceiveStream(Stream)
```

<a id="sym-1503677"></a>

## FHttpRequestAdapterBase::SetHeader

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 102 · function

```
void FHttpRequestAdapterBase::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Передаёт управление HttpRequest->SetHeader с аргументами HeaderName, HeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает HttpRequest->SetHeader(HeaderName, HeaderValue)
```

<a id="sym-1503678"></a>

## FHttpRequestAdapterBase::AppendToHeader

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 107 · function

```
void FHttpRequestAdapterBase::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

Передаёт управление HttpRequest->AppendToHeader с аргументами HeaderName, AdditionalHeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает HttpRequest->AppendToHeader(HeaderName, AdditionalHeaderValue)
```

<a id="sym-1503679"></a>

## FHttpRequestAdapterBase::SetTimeout

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 112 · function

```
void FHttpRequestAdapterBase::SetTimeout(float InTimeoutSecs)
```

Передаёт управление HttpRequest->SetTimeout с аргументами InTimeoutSecs. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает HttpRequest->SetTimeout(InTimeoutSecs)
```

<a id="sym-1503680"></a>

## FHttpRequestAdapterBase::ClearTimeout

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 117 · function

```
void FHttpRequestAdapterBase::ClearTimeout()
```

Передаёт управление HttpRequest->ClearTimeout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает HttpRequest->ClearTimeout()
```

<a id="sym-1503681"></a>

## FHttpRequestAdapterBase::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 122 · function

```
void FHttpRequestAdapterBase::ResetTimeoutStatus()
```

Передаёт управление HttpRequest->ResetTimeoutStatus без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает HttpRequest->ResetTimeoutStatus()
```

<a id="sym-1503682"></a>

## FHttpRequestAdapterBase::GetTimeout

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 127 · function

```
TOptional<float> FHttpRequestAdapterBase::GetTimeout() const
```

Возвращает результат HttpRequest->GetTimeout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает HttpRequest->GetTimeout()
```

<a id="sym-1503683"></a>

## FHttpRequestAdapterBase::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 132 · function

```
void FHttpRequestAdapterBase::SetActivityTimeout(float InTimeoutSecs)
```

Возвращает результат HttpRequest->SetActivityTimeout с аргументами InTimeoutSecs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает HttpRequest->SetActivityTimeout(InTimeoutSecs)
```

<a id="sym-1503684"></a>

## FHttpRequestAdapterBase::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 137 · function

```
void FHttpRequestAdapterBase::ProcessRequestUntilComplete()
```

Возвращает результат HttpRequest->ProcessRequestUntilComplete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает HttpRequest->ProcessRequestUntilComplete()
```

<a id="sym-1503685"></a>

## FHttpRequestAdapterBase::GetResponse

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 142 · function

```
const FHttpResponsePtr FHttpRequestAdapterBase::GetResponse() const
```

Возвращает результат HttpRequest->GetResponse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает HttpRequest->GetResponse()
```

<a id="sym-1503686"></a>

## FHttpRequestAdapterBase::GetElapsedTime

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 147 · function

```
float FHttpRequestAdapterBase::GetElapsedTime() const
```

Возвращает результат HttpRequest->GetElapsedTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает HttpRequest->GetElapsedTime()
```

<a id="sym-1503687"></a>

## FHttpRequestAdapterBase::GetStatus

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 152 · function

```
EHttpRequestStatus::Type FHttpRequestAdapterBase::GetStatus() const
```

Возвращает результат HttpRequest->GetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает HttpRequest->GetStatus()
```

<a id="sym-1503688"></a>

## FHttpRequestAdapterBase::GetFailureReason

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 157 · function

```
EHttpFailureReason FHttpRequestAdapterBase::GetFailureReason() const
```

Возвращает результат HttpRequest->GetFailureReason без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает HttpRequest->GetFailureReason()
```

<a id="sym-1503689"></a>

## FHttpRequestAdapterBase::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 162 · function

```
const FString & FHttpRequestAdapterBase::GetEffectiveURL() const
```

Возвращает результат HttpRequest->GetEffectiveURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–165

```
164 Возвращает HttpRequest->GetEffectiveURL()
```

<a id="sym-1503690"></a>

## FHttpRequestAdapterBase::Tick

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 167 · function

```
void FHttpRequestAdapterBase::Tick(float DeltaSeconds)
```

Передаёт управление HttpRequest->Tick с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает HttpRequest->Tick(DeltaSeconds)
```

<a id="sym-1503691"></a>

## FHttpRequestAdapterBase::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 172 · function

```
void FHttpRequestAdapterBase::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

Передаёт управление HttpRequest->SetDelegateThreadPolicy с аргументами InThreadPolicy. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает HttpRequest->SetDelegateThreadPolicy(InThreadPolicy)
```

<a id="sym-1503692"></a>

## FHttpRequestAdapterBase::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 177 · function

```
EHttpRequestDelegateThreadPolicy FHttpRequestAdapterBase::GetDelegateThreadPolicy() const
```

Возвращает результат HttpRequest->GetDelegateThreadPolicy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает HttpRequest->GetDelegateThreadPolicy()
```

<a id="sym-1503693"></a>

## FHttpRequestAdapterBase::SetPriority

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 182 · function

```
void FHttpRequestAdapterBase::SetPriority(EHttpRequestPriority InPriority)
```

Передаёт управление HttpRequest->SetPriority с аргументами InPriority. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает HttpRequest->SetPriority(InPriority)
```

<a id="sym-1503694"></a>

## FHttpRequestAdapterBase::GetPriority

Source/Runtime/Online/HTTP/Private/HttpRequestAdapter.cpp, строка 187 · function

```
EHttpRequestPriority FHttpRequestAdapterBase::GetPriority() const
```

Возвращает результат HttpRequest->GetPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает HttpRequest->GetPriority()
```

<a id="sym-1503695"></a>

## LLM_DEFINE_TAG

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 19 · prototype

```
LLM_DEFINE_TAG(HTTP)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1503696"></a>

## FHttpRetrySystem::ReadThrottledTimeFromResponseInSeconds

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 38 · function

```
TOptional<double> FHttpRetrySystem::ReadThrottledTimeFromResponseInSeconds(FHttpResponsePtr Response)
```

AST · строки 38–76

```
40 Объявляет — TOptional<double> LockoutPeriod;
42 Если (Response.IsValid())
44   Объявляет — FString RetryAfter = Response->GetHeader(TEXT("Retry-After"));
45   Если (!RetryAfter.IsEmpty())
47     Если (RetryAfter.IsNumeric())
50       Вызывает LockoutPeriod.Emplace(FCString::Atof(*RetryAfter))
52     Иначе
55       Объявляет — FDateTime UTCServerTime;
56       Если (FDateTime::ParseHttpDate(RetryAfter, UTCServerTime))
58         Объявляет — const FDateTime UTCNow = FDateTime::UtcNow();
59         Вызывает LockoutPeriod.Emplace((UTCServerTime - UTCNow).GetTotalSeconds())
63   Иначе
65     Объявляет — FString RateLimitReset = Response->GetHeader(TEXT("X-Rate-Limit-Reset"));
66     Если (!RateLimitReset.IsEmpty())
69       Объявляет — const FDateTime UTCServerTime = FDateTime::FromUnixTimestamp(FCString::Atoi64(*RateLimitReset));
70       Объявляет — const FDateTime UTCNow = FDateTime::UtcNow();
71       Вызывает LockoutPeriod.Emplace((UTCServerTime - UTCNow).GetTotalSeconds())
75 Возвращает LockoutPeriod
```

<a id="sym-1503697"></a>

## FHttpRetrySystem::FHttpRetrySystem::FExponentialBackoffCurve::IsValid

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 78 · function

```
bool FHttpRetrySystem::FHttpRetrySystem::FExponentialBackoffCurve::IsValid() const
```

Границы Ctags · строки 78–85

```
80 Возвращает Base > 1.0f && ExponentBias >= 0.0f && MinCoefficient <= MaxCoefficient && MaxCoefficient > 0.001f && MinCoefficient >= 0.0f
```

<a id="sym-1503698"></a>

## FHttpRetrySystem::FHttpRetrySystem::FExponentialBackoffCurve::Compute

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 87 · function

```
float FHttpRetrySystem::FHttpRetrySystem::FExponentialBackoffCurve::Compute(uint32 RetryNumber) const
```

Границы Ctags · строки 87–92

```
89 Объявляет — float BackOff = FMath::Pow(Base, static_cast<float>(RetryNumber) + ExponentBias);
90 Объявляет — const float Coefficient = IsValid() ? FMath::RandRange(MinCoefficient, MaxCoefficient) : 1.0f;
91 Возвращает FMath::Min(BackOff * Coefficient, MaxBackoffSeconds)
```

<a id="sym-1503699"></a>

## FHttpRetrySystem::FRequest::FRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 96 · function

```
FHttpRetrySystem::FRequest::FRequest(TSharedRef<FManager,ESPMode::ThreadSafe> InManager,const TSharedRef<IHttpRequest,ESPMode::ThreadSafe> & HttpRequest,const FHttpRetrySystem::FRetryLimitCountSetting & InRetryLimitCountOverride,const FHttpRetrySystem::FRetryTimeoutRelativeSecondsSetting & InRetryTimeoutRelativeSecondsOverride,const FHttpRetrySystem::FRetryResponseCodes & InRetryResponseCodes,const FHttpRetrySystem::FRetryVerbs & InRetryVerbs,const FHttpRetrySystem::FRetryDomainsPtr & InRetryDomains,const FRetryLimitCountSetting & InRetryLimitCountForConnectionErrorOverride,const FExponentialBackoffCurve & InExponentialBackoffCurve)
```

Границы Ctags · строки 96–135

```
119 Вызывает check(!(InRetryTimeoutRelativeSecondsOverride.IsSet()) || (InRetryTimeoutRelativeSecondsOverride.GetValue() >= 0.0))
121 Если (RetryDomains.IsValid())
123   Если (RetryDomains->Domains.Num() == 0)
126     Вызывает RetryDomains.Reset()
128   Иначе
131     Записывает в RetryDomainsIndex значение RetryDomains->ActiveIndex
132     Вызывает check(RetryDomains->Domains.IsValidIndex(RetryDomainsIndex))
```

<a id="sym-1503700"></a>

## FHttpRetrySystem::FRequest::BindAdaptorDelegates

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 137 · function

```
void FHttpRetrySystem::FRequest::BindAdaptorDelegates()
```

Границы Ctags · строки 137–149

```
139 Если (!bBoundAdaptorDelegates)
141   Записывает в bBoundAdaptorDelegates значение true
144   Вызывает HttpRequest->OnProcessRequestComplete().BindThreadSafeSP(this, &FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete)
145   Вызывает HttpRequest->OnRequestProgress64().BindThreadSafeSP(this, &FHttpRetrySystem::FRequest::HttpOnRequestProgress)
146   Вызывает HttpRequest->OnStatusCodeReceived().BindThreadSafeSP(this, &FHttpRetrySystem::FRequest::HttpOnStatusCodeReceived)
147   Вызывает HttpRequest->OnHeaderReceived().BindThreadSafeSP(this, &FHttpRetrySystem::FRequest::HttpOnHeaderReceived)
```

<a id="sym-1503701"></a>

## FHttpRetrySystem::FRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 151 · function

```
bool FHttpRetrySystem::FRequest::ProcessRequest()
```

Границы Ctags · строки 151–190

```
153 Объявляет — TSharedRef<FRequest, ESPMode::ThreadSafe> RetryRequest = StaticCastSharedRef<FRequest>(AsShared());
155 Записывает в OriginalUrl значение HttpRequest->GetURL()
157 Если (RetryDomains.IsValid() && !RetryDomains->Domains.IsEmpty())
159   Объявляет — FString OriginalUrlDomainAndPort = FPlatformHttp::GetUrlDomainAndPort(OriginalUrl);
160   Объявляет — int32 Index = RetryDomains->Domains.Find(OriginalUrlDomainAndPort);
161   Если (Index == INDEX_NONE)
163     Вызывает RetryDomains->Domains.Insert(MoveTemp(OriginalUrlDomainAndPort), 0)
165   Иначе
165     Если (Index > 0)
167       Вызывает RetryDomains->Domains.RemoveAt(Index)
168       Вызывает RetryDomains->Domains.Insert(MoveTemp(OriginalUrlDomainAndPort), 0)
173 Если (RetryDomains.IsValid())
175   Вызывает SetUrlFromRetryDomains()
178 Вызывает BindAdaptorDelegates()
180 Объявляет — TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RetryManager.Pin();
182 Если (ensure(RetryManagerPtr))
184   Возвращает RetryManagerPtr->ProcessRequest(RetryRequest)
186 Иначе
188   Возвращает false
```

<a id="sym-1503702"></a>

## FHttpRetrySystem::FRequest::SetUrlFromRetryDomains

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 192 · function

```
void FHttpRetrySystem::FRequest::SetUrlFromRetryDomains()
```

Границы Ctags · строки 192–201

```
194 Вызывает check(RetryDomains.IsValid())
195 Объявляет — FString OriginalUrlDomainAndPort = FPlatformHttp::GetUrlDomainAndPort(OriginalUrl);
196 Если (!OriginalUrlDomainAndPort.IsEmpty())
198   Объявляет — const FString Url(OriginalUrl.Replace(*OriginalUrlDomainAndPort, *RetryDomains->Domains[RetryDomainsIndex]));
199   Вызывает HttpRequest->SetURL(Url)
```

<a id="sym-1503703"></a>

## FHttpRetrySystem::FRequest::MoveToNextRetryDomain

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 203 · function

```
void FHttpRetrySystem::FRequest::MoveToNextRetryDomain()
```

Границы Ctags · строки 203–225

```
205 Вызывает check(RetryDomains.IsValid())
206 Объявляет — const int32 NextDomainIndex = (RetryDomainsIndex + 1) % RetryDomains->Domains.Num();
207 Если (RetryDomains->ActiveIndex.CompareExchange(RetryDomainsIndex, NextDomainIndex))
209   Записывает в RetryDomainsIndex значение NextDomainIndex
212   Если (!RetryDomains->ConfigSection.IsEmpty() && !RetryDomains->ConfigKeyName.IsEmpty())
214     Вызывает GConfig->RemoveKey(*RetryDomains->ConfigSection, *RetryDomains->ConfigKeyName, GGameUserSettingsIni)
217     Если (RetryDomains->ActiveIndex > 0)
220       Вызывает GConfig->SetString(*RetryDomains->ConfigSection, *RetryDomains->ConfigKeyName, *RetryDomains->Domains[RetryDomains->ActiveIndex], GGameUserSettingsIni)
224 Вызывает SetUrlFromRetryDomains()
```

<a id="sym-1503704"></a>

## FHttpRetrySystem::FRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 227 · function

```
void FHttpRetrySystem::FRequest::CancelRequest()
```

Границы Ctags · строки 227–241

```
229 Объявляет — TSharedRef<FRequest, ESPMode::ThreadSafe> RetryRequest = StaticCastSharedRef<FRequest>(AsShared());
231 Вызывает BindAdaptorDelegates()
233 Если (TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RetryManager.Pin())
235   Вызывает RetryManagerPtr->CancelRequest(RetryRequest)
237 Иначе
239   Вызывает HttpRequest->CancelRequest()
```

<a id="sym-1503705"></a>

## FHttpRetrySystem::FRequest::HttpOnRequestProgress

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 243 · function

```
void FHttpRetrySystem::FRequest::HttpOnRequestProgress(FHttpRequestPtr InHttpRequest,uint64 BytesSent,uint64 BytesRcv)
```

Границы Ctags · строки 243–246

```
245 Вызывает OnRequestProgress64().ExecuteIfBound(AsShared(), BytesSent, BytesRcv)
```

<a id="sym-1503706"></a>

## FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 248 · function

```
void FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete(FHttpRequestPtr InHttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

Границы Ctags · строки 248–347

```
250 Объявляет — TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RetryManager.Pin();
251 Если (!RetryManagerPtr)
253   Завершает вызов без значения
256 Объявляет — TSharedRef<FRequest, ESPMode::ThreadSafe> SelfPtr = StaticCastSharedRef<FRequest>(AsShared());
260 Объявляет — FScopeLock ScopeLock(&RetryManagerPtr->RequestListLock);
262 Объявляет — uint32 EntryIndex = RetryManagerPtr->RequestList.IndexOfByPredicate([this](const FManager::FHttpRetryRequestEntry& Entry) { return Entry.Request == AsShared(); });
263 Если (ensure(EntryIndex != INDEX_NONE))
265   Объявляет — FManager::FHttpRetryRequestEntry& HttpRetryRequestEntry = RetryManagerPtr->RequestList[EntryIndex];
267   Объявляет — bool bCancelled = (RetryStatus == FHttpRetrySystem::FRequest::EStatus::Cancelled) || (GetFailureReason() == EHttpFailureReason::Cancelled);
268   Если (bCancelled)
272   Иначе
272     Если (GetStatus() == EHttpRequestStatus::Failed)
274       Если (GetFailureReason() == EHttpFailureReason::ConnectionError && RetryDomains.IsValid())
276         Вызывает MoveToNextRetryDomain()
279       Если (GetFailureReason() == EHttpFailureReason::TimedOut)
281         Записывает в RetryStatus значение FHttpRetrySystem::FRequest::EStatus::FailedTimeout
283       Иначе
285         Записывает в RetryStatus значение FHttpRetrySystem::FRequest::EStatus::FailedRetry
288     Иначе
290       Записывает в RetryStatus значение FHttpRetrySystem::FRequest::EStatus::Succeeded
293   Если (!bCancelled && RetryStatus != FHttpRetrySystem::FRequest::EStatus::FailedTimeout && RetryManagerPtr->ShouldRetry(HttpRetryRequestEntry) && RetryManagerPtr->CanRetry(HttpRetryRequestEntry))
298     Объявляет — const double NowAbsoluteSeconds = FPlatformTime::Seconds();
299     Объявляет — float LockoutPeriod = RetryManagerPtr->GetLockoutPeriodSeconds(HttpRetryRequestEntry);
302     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRetrySystem_FManager_Update_OnRequestWillRetry)
303     Вызывает OnRequestWillRetry().ExecuteIfBound(HttpRetryRequestEntry.Request, GetResponse(), LockoutPeriod)
306     Если (CVarHttpCancelSupportDuringWillRetryDelegate.GetValueOnAnyThread() && RetryStatus == FHttpRetrySystem::FRequest::EStatus::Cancelled)
309       Объявляет — TSharedRef<FHttpRequestCommon, ESPMode::ThreadSafe> RequestCommon = StaticCastSharedRef<FHttpRequestCommon>(HttpRequest);
310       Вызывает RequestCommon->SetFailureReason(EHttpFailureReason::Cancelled)
311       Вызывает RequestCommon->SetStatus(EHttpRequestStatus::Failed)
312       Вызывает HttpResponse.Reset()
313       Записывает в bSucceeded значение false
315     Иначе
317       Записывает в RetryStatus значение FHttpRetrySystem::FRequest::EStatus::ProcessingLockout
318       Вызывает RetryManagerPtr->RetryHttpRequestWithDelay(HttpRetryRequestEntry, LockoutPeriod, bSucceeded)
319       Завершает вызов без значения
323   Если (HttpRetryRequestEntry.CurrentRetryCount > 0)
325     Вызывает FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get().DecrementRetriedRequests()
328   Вызывает RetryManagerPtr->RequestList.RemoveAtSwap(EntryIndex)
332 Объявляет — FHttpResponsePtr ResultResponse = HttpResponse;
333 Объявляет — bool bResultSucceeded = bSucceeded;
334 Если (RetryStatus == FHttpRetrySystem::FRequest::EStatus::FailedTimeout && LastResponse != nullptr)
337   Записывает в ResultResponse значение LastResponse
338   Вызывает LastResponse.Reset()
340   Записывает в bResultSucceeded значение bLastSucceeded
343 Вызывает LLM_SCOPE_BYTAG(HTTP)
344 Вызывает OnProcessRequestComplete().ExecuteIfBound(SelfPtr, ResultResponse, bResultSucceeded)
346 Вызывает ClearTimeout()
```

<a id="sym-1503707"></a>

## FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete::__anon0d19f7d10102

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 262 · function

```
FHttpRetrySystem::FRequest::HttpOnProcessRequestComplete::__anon0d19f7d10102(const FManager::FHttpRetryRequestEntry& Entry)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this]
262 Возвращает Entry.Request == AsShared()
```

<a id="sym-1503708"></a>

## FHttpRetrySystem::FRequest::HttpOnStatusCodeReceived

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 349 · function

```
void FHttpRetrySystem::FRequest::HttpOnStatusCodeReceived(FHttpRequestPtr Request,int32 StatusCode)
```

Границы Ctags · строки 349–353

```
351 Объявляет — TSharedRef<FRequest, ESPMode::ThreadSafe> SelfPtr = StaticCastSharedRef<FRequest>(AsShared());
352 Вызывает OnStatusCodeReceived().ExecuteIfBound(SelfPtr, StatusCode)
```

<a id="sym-1503709"></a>

## FHttpRetrySystem::FRequest::HttpOnHeaderReceived

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 355 · function

```
void FHttpRetrySystem::FRequest::HttpOnHeaderReceived(FHttpRequestPtr Request,const FString & HeaderName,const FString & NewHeaderValue)
```

Границы Ctags · строки 355–359

```
357 Объявляет — TSharedRef<FRequest, ESPMode::ThreadSafe> SelfPtr = StaticCastSharedRef<FRequest>(AsShared());
358 Вызывает OnHeaderReceived().ExecuteIfBound(SelfPtr, HeaderName, NewHeaderValue)
```

<a id="sym-1503710"></a>

## FHttpRetrySystem::FManager::FManager

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 361 · function

```
FHttpRetrySystem::FManager::FManager(const FRetryLimitCountSetting & InRetryLimitCountDefault,const FRetryTimeoutRelativeSecondsSetting & InRetryTimeoutRelativeSecondsDefault,const FRetryLimitCountSetting & InRetryLimitCountForConnectionErrorDefault)
```

Границы Ctags · строки 361–372

```
371 Вызывает check(FHttpModule::Get().GetHttpManager().GetThread())
```

<a id="sym-1503711"></a>

## FHttpRetrySystem::FManager::~FManager

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 374 · function

```
FHttpRetrySystem::FManager::~FManager()
```

Границы Ctags · строки 374–386

```
376 Объявляет — FScopeLock ScopeLock(&RequestListLock);
379 Перебор — for (const FHttpRetryRequestEntry& Request : RequestList)
381   Если (Request.CurrentRetryCount > 0)
383     Вызывает FHttpLogVerbosityTracker::Get().DecrementRetriedRequests()
```

<a id="sym-1503712"></a>

## FHttpRetrySystem::FManager::CreateRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 388 · function

```
TSharedRef<FHttpRetrySystem::FRequest,ESPMode::ThreadSafe> FHttpRetrySystem::FManager::CreateRequest(const FRetryLimitCountSetting & InRetryLimitCountOverride,const FRetryTimeoutRelativeSecondsSetting & InRetryTimeoutRelativeSecondsOverride,const FRetryResponseCodes & InRetryResponseCodes,const FRetryVerbs & InRetryVerbs,const FRetryDomainsPtr & InRetryDomains,const FRetryLimitCountSetting & InRetryLimitCountForConnectionErrorOverride,const FExponentialBackoffCurve & InExponentialBackoffCurve)
```

Границы Ctags · строки 388–409

```
398 Возвращает MakeShareable(new FRequest( AsShared(), FHttpModule::Get().CreateRequest(), InRetryLimitCountOverride, InRetryTimeoutRelativeSecondsOverride, InRetryResponseCodes, InRetryVerbs, InRetryDomains, InRetryLimitCountForConnectionErrorOverride, InExponentialBackoffCurve ))
```

<a id="sym-1503713"></a>

## FHttpRetrySystem::FManager::ShouldRetry

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 411 · function

```
bool FHttpRetrySystem::FManager::ShouldRetry(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

Границы Ctags · строки 411–447

```
413 Объявляет — FHttpResponsePtr Response = HttpRetryRequestEntry.Request->GetResponse();
414 Если (Response)
416   Возвращает HttpRetryRequestEntry.Request->RetryResponseCodes.Contains(Response->GetResponseCode())
424 Если (HttpRetryRequestEntry.Request->GetStatus() != EHttpRequestStatus::Failed)
427   Возвращает false
431 Если (HttpRetryRequestEntry.Request->GetFailureReason() == EHttpFailureReason::ConnectionError)
433   Возвращает true
437 Объявляет — const FName Verb = FName(*HttpRetryRequestEntry.Request->GetVerb());
439 Если (!HttpRetryRequestEntry.Request->RetryVerbs.IsEmpty())
441   Возвращает HttpRetryRequestEntry.Request->RetryVerbs.Contains(Verb)
445 Объявляет — static const TSet<FName> DefaultRetryVerbs(TArray<FName>({ FName("GET"), FName("HEAD") }));
446 Возвращает DefaultRetryVerbs.Contains(Verb)
```

<a id="sym-1503714"></a>

## FHttpRetrySystem::FManager::RetryLimitForConnectionErrorIsSet

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 449 · function

```
bool FHttpRetrySystem::FManager::RetryLimitForConnectionErrorIsSet(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

Границы Ctags · строки 449–452

```
451 Возвращает HttpRetryRequestEntry.Request->RetryLimitCountForConnectionErrorOverride.IsSet() || RetryLimitCountForConnectionErrorDefault.IsSet()
```

<a id="sym-1503715"></a>

## FHttpRetrySystem::FManager::CanRetryForConnectionError

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 454 · function

```
bool FHttpRetrySystem::FManager::CanRetryForConnectionError(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

Границы Ctags · строки 454–458

```
456 Объявляет — uint32 RetryLimitForConnectionError = HttpRetryRequestEntry.Request->RetryLimitCountForConnectionErrorOverride.Get(RetryLimitCountForConnectionErrorDefault.Get(0));
457 Возвращает HttpRetryRequestEntry.CurrentRetryCountForConnectionError < RetryLimitForConnectionError
```

<a id="sym-1503716"></a>

## FHttpRetrySystem::FManager::CanRetryInGeneral

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 460 · function

```
bool FHttpRetrySystem::FManager::CanRetryInGeneral(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

Границы Ctags · строки 460–464

```
462 Объявляет — uint32 RetryLimit = HttpRetryRequestEntry.Request->RetryLimitCountOverride.Get(RetryLimitCountDefault.Get(0));
463 Возвращает HttpRetryRequestEntry.CurrentRetryCount < RetryLimit
```

<a id="sym-1503717"></a>

## FHttpRetrySystem::FManager::CanRetry

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 466 · function

```
bool FHttpRetrySystem::FManager::CanRetry(const FHttpRetryRequestEntry & HttpRetryRequestEntry) const
```

Границы Ctags · строки 466–474

```
468 Если (HttpRetryRequestEntry.Request->GetFailureReason() == EHttpFailureReason::ConnectionError && RetryLimitForConnectionErrorIsSet(HttpRetryRequestEntry))
470   Возвращает CanRetryForConnectionError(HttpRetryRequestEntry)
473 Возвращает CanRetryInGeneral(HttpRetryRequestEntry)
```

<a id="sym-1503718"></a>

## FHttpRetrySystem::FManager::HasTimedOut

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 476 · function

```
bool FHttpRetrySystem::FManager::HasTimedOut(const FHttpRetryRequestEntry & HttpRetryRequestEntry,const double NowAbsoluteSeconds)
```

Границы Ctags · строки 476–502

```
478 Объявляет — bool bResult = false;
480 Объявляет — bool bShouldTestRetryTimeout = false;
481 Объявляет — double RetryTimeoutAbsoluteSeconds = HttpRetryRequestEntry.RequestStartTimeAbsoluteSeconds;
482 Если (HttpRetryRequestEntry.Request->RetryTimeoutRelativeSecondsOverride.IsSet())
484   Записывает в bShouldTestRetryTimeout значение true
485   Обновляет RetryTimeoutAbsoluteSeconds операцией += с HttpRetryRequestEntry.Request->RetryTimeoutRelativeSecondsOverride.GetValue()
487 Иначе
487   Если (RetryTimeoutRelativeSecondsDefault.IsSet())
489     Записывает в bShouldTestRetryTimeout значение true
490     Обновляет RetryTimeoutAbsoluteSeconds операцией += с RetryTimeoutRelativeSecondsDefault.GetValue()
493 Если (bShouldTestRetryTimeout)
495   Если (NowAbsoluteSeconds >= RetryTimeoutAbsoluteSeconds)
497     Записывает в bResult значение true
501 Возвращает bResult
```

<a id="sym-1503719"></a>

## FHttpRetrySystem::FManager::RetryHttpRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 504 · function

```
void FHttpRetrySystem::FManager::RetryHttpRequest(FHttpRetryRequestEntry & RequestEntry)
```

Границы Ctags · строки 504–544

```
507 Если (RequestEntry.CurrentRetryCount == 0)
509   Вызывает FHttpLogVerbosityTracker::Get().IncrementRetriedRequests()
511 Операция — ++RequestEntry.CurrentRetryCount
512 Если (RequestEntry.Request->LastFailureReason == EHttpFailureReason::ConnectionError)
514   Операция — ++RequestEntry.CurrentRetryCountForConnectionError
516 Записывает в RequestEntry.Request->RetryStatus значение FRequest::EStatus::Processing
518 Если (const FHttpResponsePtr Response = RequestEntry.Request->LastResponse)
520   Если (const int32 ResponseCode = Response->GetResponseCode(); ResponseCode < 400)
523     Вызывает UE_LOGF(LogHttp, Log, "Retry %d on %ls with response %d", RequestEntry.CurrentRetryCount, *(RequestEntry.Request->GetURL()), ResponseCode)
528   Иначе
531     Вызывает UE_LOGF(LogHttp, Warning, "Retry %d on %ls with response %d", RequestEntry.CurrentRetryCount, *(RequestEntry.Request->GetURL()), ResponseCode)
537 Иначе
540   Вызывает UE_LOGF(LogHttp, Warning, "Retry %d on %ls", RequestEntry.CurrentRetryCount, *(RequestEntry.Request->GetURL()))
543 Вызывает RequestEntry.Request->HttpRequest->ProcessRequest()
```

<a id="sym-1503720"></a>

## FHttpRetrySystem::FManager::RetryHttpRequestWithDelay

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 546 · function

```
void FHttpRetrySystem::FManager::RetryHttpRequestWithDelay(FManager::FHttpRetryRequestEntry & RequestEntry,float InDelay,bool bWasSucceeded)
```

Границы Ctags · строки 546–595

```
548 Записывает в RequestEntry.Request->LastResponse значение RequestEntry.Request->GetResponse()
549 Записывает в RequestEntry.Request->LastFailureReason значение RequestEntry.Request->GetFailureReason()
550 Записывает в RequestEntry.Request->bLastSucceeded значение bWasSucceeded
553 Объявляет — float TimeoutOrDefault = RequestEntry.Request->GetTimeout().Get(FHttpModule::Get().GetHttpTotalTimeout());
554 Если (TimeoutOrDefault != 0)
556   Объявляет — float TimeElapsedForTheRequest = FPlatformTime::Seconds() - RequestEntry.RequestStartTimeAbsoluteSeconds;
557   Объявляет — float WillTimeoutInDelay = TimeoutOrDefault - TimeElapsedForTheRequest;
558   Если (WillTimeoutInDelay < InDelay)
560     Вызывает HttpRequestTimeoutAfterDelay(RequestEntry, bWasSucceeded, WillTimeoutInDelay)
561     Завершает вызов без значения
565 Если (CVarHttpCancelSupportDuringBackOffEnabled.GetValueOnAnyThread())
568   Объявляет — TSharedRef<FHttpRequestCommon, ESPMode::ThreadSafe> RequestCommon = StaticCastSharedRef<FHttpRequestCommon>(RequestEntry.Request->HttpRequest);
569   Вызывает RequestCommon->ClearInCaseOfRetry()
573 Объявляет — TWeakPtr<FRequest> RequestWeakPtr(RequestEntry.Request);
574 Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask([RequestWeakPtr]() { if (TSharedPtr<FRequest, ESPMode::ThreadSafe> RequestPtr = RequestWeakPtr.Pin()) { if (TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RequestPtr->RetryManager.Pin()) { FScopeLock ScopeLock(&RetryManagerPtr->RequestListLock); // Check if it's still there in case it has been cancelled during the delay period uint32 EntryIndex = RetryManagerPtr->RequestList.IndexOfByPredicate([RequestPtr](const FManager::FHttpRetryRequestEntry& Entry) { return Entry.Request == RequestPtr; }); if (EntryIndex != INDEX_NONE) { FManager::FHttpRetryRequestEntry* HttpRetryRequestEntry = &RetryManagerPtr->RequestList[EntryIndex]; // Check entry state as well, in case CancelRequest->AbortRequest is still queueing in http thread tasks if (!CVarHttpCancelSupportDuringBackOffEnabled.GetValueOnAnyThread() || HttpRetryRequestEntry->Request->RetryStatus != FHttpRetrySystem::FRequest::EStatus::Cancelled) { RetryManagerPtr->RetryHttpRequest(*HttpRetryRequestEntry); } } } } }, InDelay)
```

<a id="sym-1503721"></a>

## FHttpRetrySystem::FManager::RetryHttpRequestWithDelay::__anon0d19f7d10202

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 574 · function

```
FHttpRetrySystem::FManager::RetryHttpRequestWithDelay::__anon0d19f7d10202()
```

Лямбда AST · строки 574–594

```
574 Захват лямбды — [RequestWeakPtr]
575 Если (TSharedPtr<FRequest, ESPMode::ThreadSafe> RequestPtr = RequestWeakPtr.Pin())
577   Если (TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RequestPtr->RetryManager.Pin())
579     Объявляет — FScopeLock ScopeLock(&RetryManagerPtr->RequestListLock);
581     Объявляет — uint32 EntryIndex = RetryManagerPtr->RequestList.IndexOfByPredicate([RequestPtr](const FManager::FHttpRetryRequestEntry& Entry) { return Entry.Request == RequestPtr; });
582     Если (EntryIndex != INDEX_NONE)
584       Объявляет — FManager::FHttpRetryRequestEntry* HttpRetryRequestEntry = &RetryManagerPtr->RequestList[EntryIndex];
586       Если (!CVarHttpCancelSupportDuringBackOffEnabled.GetValueOnAnyThread() || HttpRetryRequestEntry->Request->RetryStatus != FHttpRetrySystem::FRequest::EStatus::Cancelled)
589         Вызывает RetryManagerPtr->RetryHttpRequest(*HttpRetryRequestEntry)
```

<a id="sym-1503722"></a>

## FHttpRetrySystem::FManager::RetryHttpRequestWithDelay::__anon0d19f7d10202::__anon0d19f7d10302

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 581 · function

```
FHttpRetrySystem::FManager::RetryHttpRequestWithDelay::__anon0d19f7d10202::__anon0d19f7d10302(const FManager::FHttpRetryRequestEntry& Entry)
```

Лямбда AST · строки 581–581

```
581 Захват лямбды — [RequestPtr]
581 Возвращает Entry.Request == RequestPtr
```

<a id="sym-1503723"></a>

## FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 597 · function

```
void FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay(FManager::FHttpRetryRequestEntry & RequestEntry,bool bWasSucceeded,float Delay)
```

Границы Ctags · строки 597–631

```
599 Объявляет — TWeakPtr<FRequest> RequestWeakPtr(RequestEntry.Request);
600 Объявляет — TFunction<void()> Callback([RequestWeakPtr, bWasSucceeded]() { if (TSharedPtr<FRequest, ESPMode::ThreadSafe> RequestPtr = RequestWeakPtr.Pin()) { if (TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RequestPtr->RetryManager.Pin()) { FScopeLock ScopeLock(&RetryManagerPtr->RequestListLock); uint32 EntryIndex = RetryManagerPtr->RequestList.IndexOfByPredicate([RequestPtr](const FManager::FHttpRetryRequestEntry& Entry) { return Entry.Request == RequestPtr; }); if (EntryIndex != INDEX_NONE) { FManager::FHttpRetryRequestEntry* HttpRetryRequestEntry = &RetryManagerPtr->RequestList[EntryIndex]; if (HttpRetryRequestEntry->CurrentRetryCount > 0) { FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get().DecrementRetriedRequests(); } RetryManagerPtr->RequestList.RemoveAtSwap(EntryIndex); } } // Same as existing behavior, when timeout during lock out period, it fails with result of last request before lockout RequestPtr->OnProcessRequestComplete().ExecuteIfBound(RequestPtr, RequestPtr->GetResponse(), bWasSucceeded); } });
623 Если (RequestEntry.Request->GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
625   Вызывает FHttpModule::Get().GetHttpManager().AddGameThreadTask(MoveTemp(Callback), Delay)
627 Иначе
629   Вызывает FHttpModule::Get().GetHttpManager().AddHttpThreadTask(MoveTemp(Callback), Delay)
```

<a id="sym-1503724"></a>

## FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay::__anon0d19f7d10402

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 600 · function

```
FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay::__anon0d19f7d10402()
```

Лямбда AST · строки 600–621

```
600 Захват лямбды — [RequestWeakPtr, bWasSucceeded]
601 Если (TSharedPtr<FRequest, ESPMode::ThreadSafe> RequestPtr = RequestWeakPtr.Pin())
603   Если (TSharedPtr<FManager, ESPMode::ThreadSafe> RetryManagerPtr = RequestPtr->RetryManager.Pin())
605     Объявляет — FScopeLock ScopeLock(&RetryManagerPtr->RequestListLock);
606     Объявляет — uint32 EntryIndex = RetryManagerPtr->RequestList.IndexOfByPredicate([RequestPtr](const FManager::FHttpRetryRequestEntry& Entry) { return Entry.Request == RequestPtr; });
607     Если (EntryIndex != INDEX_NONE)
609       Объявляет — FManager::FHttpRetryRequestEntry* HttpRetryRequestEntry = &RetryManagerPtr->RequestList[EntryIndex];
610       Если (HttpRetryRequestEntry->CurrentRetryCount > 0)
612         Вызывает FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get().DecrementRetriedRequests()
614       Вызывает RetryManagerPtr->RequestList.RemoveAtSwap(EntryIndex)
619   Вызывает RequestPtr->OnProcessRequestComplete().ExecuteIfBound(RequestPtr, RequestPtr->GetResponse(), bWasSucceeded)
```

<a id="sym-1503725"></a>

## FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay::__anon0d19f7d10402::__anon0d19f7d10502

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 606 · function

```
FHttpRetrySystem::FManager::HttpRequestTimeoutAfterDelay::__anon0d19f7d10402::__anon0d19f7d10502(const FManager::FHttpRetryRequestEntry& Entry)
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [RequestPtr]
606 Возвращает Entry.Request == RequestPtr
```

<a id="sym-1503726"></a>

## FHttpRetrySystem::FManager::GetLockoutPeriodSeconds

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 633 · function

```
float FHttpRetrySystem::FManager::GetLockoutPeriodSeconds(const FHttpRetryRequestEntry & HttpRetryRequestEntry)
```

Границы Ctags · строки 633–656

```
635 Объявляет — float LockoutPeriod = 0.0f;
636 Объявляет — TOptional<double> ResponseLockoutPeriod = FHttpRetrySystem::ReadThrottledTimeFromResponseInSeconds(HttpRetryRequestEntry.Request->GetResponse());
637 Если (ResponseLockoutPeriod.IsSet())
639   Записывает в LockoutPeriod значение static_cast<float>(ResponseLockoutPeriod.GetValue())
642 Если (LockoutPeriod <= 0.0f)
644   Объявляет — const bool bFailedToConnect = (HttpRetryRequestEntry.Request->GetStatus() == EHttpRequestStatus::Failed && HttpRetryRequestEntry.Request->GetFailureReason() == EHttpFailureReason::ConnectionError);
645   Объявляет — const bool bHasRetryDomains = HttpRetryRequestEntry.Request->RetryDomains.IsValid();
647   Если (bFailedToConnect && bHasRetryDomains)
649     Возвращает 0.0f
652   Записывает в LockoutPeriod значение HttpRetryRequestEntry.Request->RetryExponentialBackoffCurve.Compute(HttpRetryRequestEntry.CurrentRetryCount+1)
655 Возвращает LockoutPeriod
```

<a id="sym-1503727"></a>

## FHttpRetrySystem::FManager::FHttpRetryRequestEntry::FHttpRetryRequestEntry

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 660 · function

```
FHttpRetrySystem::FManager::FHttpRetryRequestEntry::FHttpRetryRequestEntry(TSharedRef<FHttpRetrySystem::FRequest,ESPMode::ThreadSafe> & InRequest)
```

Границы Ctags · строки 660–665

```
665 Пустое тело функции.
```

<a id="sym-1503728"></a>

## FHttpRetrySystem::FManager::ProcessRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 667 · function

```
bool FHttpRetrySystem::FManager::ProcessRequest(TSharedRef<FHttpRetrySystem::FRequest,ESPMode::ThreadSafe> & HttpRetryRequest)
```

Границы Ctags · строки 667–687

```
669 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpRetrySystem_FManager_ProcessRequest)
672 Если (HttpRetryRequest->RetryTimeoutRelativeSecondsOverride.IsSet())
674   Вызывает HttpRetryRequest->SetTimeout(HttpRetryRequest->RetryTimeoutRelativeSecondsOverride.GetValue())
676 Иначе
676   Если (RetryTimeoutRelativeSecondsDefault.IsSet())
678     Вызывает HttpRetryRequest->SetTimeout(RetryTimeoutRelativeSecondsDefault.GetValue())
681 Объявляет — FScopeLock ScopeLock(&RequestListLock);
682 Вызывает RequestList.Add(FHttpRetryRequestEntry(HttpRetryRequest))
683 Записывает в HttpRetryRequest->RetryStatus значение FHttpRetrySystem::FRequest::EStatus::Processing
684 Вызывает HttpRetryRequest->HttpRequest->ProcessRequest()
686 Возвращает true
```

<a id="sym-1503729"></a>

## FHttpRetrySystem::FManager::CancelRequest

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 689 · function

```
void FHttpRetrySystem::FManager::CancelRequest(TSharedRef<FHttpRetrySystem::FRequest,ESPMode::ThreadSafe> & HttpRetryRequest)
```

Границы Ctags · строки 689–719

```
691 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, HttpRetryRequest)
718 Операция — ;
```

<a id="sym-1503730"></a>

## FHttpRetrySystem::FManager::BlockUntilFlushed

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 723 · function

```
void FHttpRetrySystem::FManager::BlockUntilFlushed(float InTimeoutSec)
```

Границы Ctags · строки 723–743

```
725 Объявляет — const float SleepInterval = 0.016f;
726 Объявляет — float TimeElapsed = 0.0f;
728 Цикл с условием — while (TimeElapsed < InTimeoutSec)
731   Объявляет — FScopeLock ScopeLock(&RequestListLock);
732   Если (RequestList.IsEmpty())
734     Выходит из ближайшего цикла или switch — break;
738   Вызывает FHttpModule::Get().GetHttpManager().Tick(SleepInterval)
740   Вызывает FPlatformProcess::Sleep(SleepInterval)
741   Обновляет TimeElapsed операцией += с SleepInterval
```

<a id="sym-1503731"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 745 · function

```
FHttpRetrySystem::FManager::FHttpLogVerbosityTracker & FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::Get()
```

Границы Ctags · строки 745–749

```
747 Объявляет — static FHttpLogVerbosityTracker Tracker;
748 Возвращает Tracker
```

<a id="sym-1503732"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::FHttpLogVerbosityTracker

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 751 · function

```
FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::FHttpLogVerbosityTracker()
```

Границы Ctags · строки 751–755

```
753 Вызывает UpdateSettingsFromConfig()
754 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddRaw(this, &FHttpLogVerbosityTracker::OnConfigSectionsChanged)
```

<a id="sym-1503733"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::~FHttpLogVerbosityTracker

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 757 · function

```
FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::~FHttpLogVerbosityTracker()
```

Границы Ctags · строки 757–760

```
759 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
```

<a id="sym-1503734"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::IncrementRetriedRequests

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 762 · function

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::IncrementRetriedRequests()
```

Границы Ctags · строки 762–779

```
764 Объявляет — FScopeLock ScopeLock(&NumRetriedRequestsLock);
766 Операция — ++NumRetriedRequests
767 Если (NumRetriedRequests == 1)
769   Записывает в OriginalVerbosity значение UE_GET_LOG_VERBOSITY(LogHttp)
770   Если (TargetVerbosity != ELogVerbosity::NoLogging)
772     Вызывает UE_LOGF(LogHttp, Warning, "HttpRetry: Increasing log verbosity from %ls to %ls due to requests being retried", ToString(OriginalVerbosity), ToString(TargetVerbosity))
774     Ветка препроцессора — #if !NO_LOGGING
775       Вызывает LogHttp.SetVerbosity(TargetVerbosity)
```

<a id="sym-1503735"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::DecrementRetriedRequests

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 781 · function

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::DecrementRetriedRequests()
```

Границы Ctags · строки 781–795

```
783 Объявляет — FScopeLock ScopeLock(&NumRetriedRequestsLock);
785 Операция — --NumRetriedRequests
786 Вызывает check(NumRetriedRequests >= 0)
787 Если (NumRetriedRequests == 0)
789   Вызывает UE_LOGF(LogHttp, Warning, "HttpRetry: Resetting log verbosity to %ls due to requests being retried", ToString(OriginalVerbosity))
791   Ветка препроцессора — #if !NO_LOGGING
792     Вызывает LogHttp.SetVerbosity(OriginalVerbosity)
```

<a id="sym-1503736"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::UpdateSettingsFromConfig

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 797 · function

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::UpdateSettingsFromConfig()
```

Границы Ctags · строки 797–808

```
799 Объявляет — FString TargetVerbosityAsString;
800 Если (GConfig->GetString(TEXT("HTTP.Retry"), TEXT("RetryManagerVerbosityLevel"), TargetVerbosityAsString, GEngineIni))
802   Записывает в TargetVerbosity значение ParseLogVerbosityFromString(TargetVerbosityAsString)
804 Иначе
806   Записывает в TargetVerbosity значение ELogVerbosity::NoLogging
```

<a id="sym-1503737"></a>

## FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::OnConfigSectionsChanged

Source/Runtime/Online/HTTP/Private/HttpRetrySystem.cpp, строка 810 · function

```
void FHttpRetrySystem::FManager::FHttpLogVerbosityTracker::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionName)
```

Границы Ctags · строки 810–816

```
812 Если (IniFilename == GEngineIni && SectionName.Contains(TEXT("HTTP.Retry")))
814   Вызывает UpdateSettingsFromConfig()
```

<a id="sym-1503738"></a>

## FHttpTest::FHttpTest

Source/Runtime/Online/HTTP/Private/HttpTests.cpp, строка 9 · function

```
FHttpTest::FHttpTest(const FString & InVerb,const FString & InPayload,const FString & InUrl,int32 InIterations)
```

AST · строки 9–16

```
10 Инициализирует — : Verb(InVerb) , Payload(InPayload) , Url(InUrl) , TestsToRun(InIterations)
14 Пустое тело функции.
```

<a id="sym-1503739"></a>

## FHttpTest::Run

Source/Runtime/Online/HTTP/Private/HttpTests.cpp, строка 18 · function

```
void FHttpTest::Run(void)
```

AST · строки 18–35

```
20 Вызывает UE_LOGF(LogHttp, Log, "Starting test [%ls] Url=[%ls]", *Verb, *Url)
23 Цикл — for (int Idx=0; Idx < TestsToRun; Idx++)
25   Объявляет — TSharedPtr<IHttpRequest, ESPMode::ThreadSafe> Request = FHttpModule::Get().CreateRequest();
26   Вызывает Request->OnProcessRequestComplete().BindRaw(this, &FHttpTest::RequestComplete)
27   Вызывает Request->SetURL(Url)
28   Если (Payload.Len() > 0)
30     Вызывает Request->SetContentAsString(Payload)
32   Вызывает Request->SetVerb(Verb)
33   Вызывает Request->ProcessRequest()
```

<a id="sym-1503740"></a>

## FHttpTest::RequestComplete

Source/Runtime/Online/HTTP/Private/HttpTests.cpp, строка 37 · function

```
void FHttpTest::RequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 37–58

```
39 Если (!HttpResponse.IsValid())
41   Вызывает UE_LOGF(LogHttp, Log, "Test failed. NULL response")
43 Иначе
45   Вызывает UE_LOGF(LogHttp, Log, "Completed test [%ls] Url=[%ls] Response=[%d] [%ls]", *HttpRequest->GetVerb(), *HttpRequest->GetURL(), HttpResponse->GetResponseCode(), *HttpResponse->GetContentAsString())
52 Если ((--TestsToRun) <= 0)
54   Вызывает HttpRequest->OnProcessRequestComplete().Unbind()
56   Операция — delete this
```

<a id="sym-1503741"></a>

## FHttpTest::FHttpTest

Source/Runtime/Online/HTTP/Private/HttpTests.h, строка 23 · prototype

```
FHttpTest::FHttpTest(const FString & InVerb,const FString & InPayload,const FString & InUrl,int32 InIterations)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503738)

Комментарий исходника

```
Constructor

@param Verb - verb to use for request (GET,POST,DELETE,etc)
@param Payload - optional payload string
@param Url - url address to connect to
@param InIterations - total test iterations to run
```

<a id="sym-1503742"></a>

## FHttpTest::Run

Source/Runtime/Online/HTTP/Private/HttpTests.h, строка 28 · prototype

```
void FHttpTest::Run(void)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503739)

Комментарий исходника

```
Kick off the Http request for the test and wait for delegate to be called
```

<a id="sym-1503743"></a>

## FHttpTest::RequestComplete

Source/Runtime/Online/HTTP/Private/HttpTests.h, строка 37 · prototype

```
void FHttpTest::RequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503740)

Комментарий исходника

```
Delegate called when the request completes

@param HttpRequest - object that started/processed the request
@param HttpResponse - optional response object if request completed
@param bSucceeded - true if Url connection was made and response was received
```

<a id="sym-1503744"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 22 · prototype

```
CSV_DEFINE_CATEGORY(HttpRequest,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1503745"></a>

## CsvRegion

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 51 · function

```
void CsvRegion(const FHttpRequestCommon * Request,bool bBegin)
```

AST · строки 51–78

```
53 Ветка препроцессора — #if CSV_PROFILER_STATS && !UE_BUILD_SHIPPING
54   Если (CVarHttpCsvRegions.GetValueOnAnyThread(true) && FCsvProfiler::Get()->IsCategoryEnabled(CSV_CATEGORY_INDEX(HttpRequest)))
57     Объявляет — FString Name = Request->GetURL();
58     Если (Name.StartsWith(TEXT("https://")))
60       Вызывает Name.RightChopInline(8)
62     Объявляет — int32 Index;
63     Если (Name.FindChar(TCHAR('?'), Index))
65       Вызывает Name.MidInline(0, Index)
67     Записывает в Name значение FString::Printf(TEXT("%s (%s)"), *Name, *Request->GetVerb())
68     Если (bBegin)
70       Вызывает CSV_REGION_BEGIN(HttpRequest, *Name)
72     Иначе
74       Вызывает CSV_REGION_END(HttpRequest, *Name)
```

<a id="sym-1503746"></a>

## FHttpTaskTimerHandleFTSTicker::FHttpTaskTimerHandleFTSTicker

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 123 · function

```
FHttpTaskTimerHandleFTSTicker::FHttpTaskTimerHandleFTSTicker(FTSTicker::FDelegateHandle InHandle)
```

AST · строки 123–126

```
124 Инициализирует — : Handle(InHandle)
125 Пустое тело функции.
```

<a id="sym-1503747"></a>

## FHttpTaskTimerHandleFTSTicker::RemoveTaskFrom

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 128 · function

```
void FHttpTaskTimerHandleFTSTicker::RemoveTaskFrom(FHttpThreadBase * HttpThreadBase)
```

Передаёт управление HttpThreadBase->RemoveTimerHandle с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает HttpThreadBase->RemoveTimerHandle(Handle)
```

<a id="sym-1503748"></a>

## FHttpThreadBase::FHttpThreadBase

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 139 · function

```
FHttpThreadBase::FHttpThreadBase()
```

AST · строки 139–147

```
140 Инициализирует — : Thread(nullptr) , bIsSingleThread(false) , bIsStopped(true) , CurrentThreadPriority(EThreadPriority::TPri_Num) , MaxConcurrentRequests(CVarHttpMaxConcurrentRequests.GetValueOnAnyThread())
146 Вызывает UE_LOGF(LogInit, Log, "Creating http thread with maximum %d concurrent requests", MaxConcurrentRequests)
```

<a id="sym-1503749"></a>

## FHttpThreadBase::~FHttpThreadBase

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 149 · function

```
FHttpThreadBase::~FHttpThreadBase()
```

Передаёт управление StopThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает StopThread()
```

<a id="sym-1503750"></a>

## FHttpThreadBase::StartThread

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 154 · function

```
void FHttpThreadBase::StartThread()
```

AST · строки 154–180

```
156 Записывает в bIsSingleThread значение false
158 Объявляет — const bool bDisableForkedHTTPThread = FParse::Param(FCommandLine::Get(), TEXT("DisableForkedHTTPThread"));
161 Записывает в CurrentThreadPriority значение (EThreadPriority)GHttpThreadPriorities[FMath::Clamp(GHttpThreadPriorityIndex, 0, UE_ARRAY_COUNT(GHttpThreadPriorities)-1)]
163 Если (FForkProcessHelper::IsForkedMultithreadInstance() && bDisableForkedHTTPThread == false)
166   Записывает в Thread значение FForkProcessHelper::CreateForkableThread(this, TEXT("HttpManagerThread"), 128 * 1024, CurrentThreadPriority)
168 Иначе
171   Если (FGenericPlatformProcess::SupportsMultithreading() == false)
173     Записывает в bIsSingleThread значение true
176   Записывает в Thread значение FRunnableThread::Create(this, TEXT("HttpManagerThread"), 128 * 1024, CurrentThreadPriority)
179 Записывает в bIsStopped значение false
```

<a id="sym-1503751"></a>

## FHttpThreadBase::UpdateThreadPriorityIfNeeded

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 182 · function

```
void FHttpThreadBase::UpdateThreadPriorityIfNeeded()
```

AST · строки 182–195

```
184 Если ( !bIsSingleThread && ensure(!IsInGameThread()))
186   Объявляет — int32 ThreadPriorityIndex = FMath::Clamp(GHttpThreadPriorityIndex, 0, UE_ARRAY_COUNT(GHttpThreadPriorities) - 1);
187   Объявляет — EThreadPriority DesiredThreadPriority = (EThreadPriority)GHttpThreadPriorities[ThreadPriorityIndex];
188   Если (DesiredThreadPriority != CurrentThreadPriority)
190     Вызывает UE_LOGF(LogHttp, Display, "Updating HTTP thread priority to %ls", GHttpThreadPriortyNames[ThreadPriorityIndex])
191     Вызывает FPlatformProcess::SetThreadPriority(DesiredThreadPriority)
192     Записывает в CurrentThreadPriority значение DesiredThreadPriority
```

<a id="sym-1503752"></a>

## FHttpThreadBase::StopThread

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 197 · function

```
void FHttpThreadBase::StopThread()
```

AST · строки 197–208

```
199 Если (Thread != nullptr)
201   Вызывает Thread->Kill(true)
202   Операция — delete Thread
203   Записывает в Thread значение nullptr
206 Записывает в bIsStopped значение true
207 Записывает в bIsSingleThread значение true
```

<a id="sym-1503753"></a>

## FHttpThreadBase::AddRequest

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 210 · function

```
void FHttpThreadBase::AddRequest(FHttpRequestCommon * Request)
```

AST · строки 210–214

```
212 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpThreadBase_AddRequest)
213 Вызывает NewThreadedRequests.Enqueue(Request)
```

<a id="sym-1503754"></a>

## FHttpThreadBase::CancelRequest

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 216 · function

```
void FHttpThreadBase::CancelRequest(FHttpRequestCommon * Request)
```

Передаёт управление CancelledThreadedRequests.Enqueue с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает CancelledThreadedRequests.Enqueue(Request)
```

<a id="sym-1503755"></a>

## FHttpThreadBase::GetCompletedRequests

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 221 · function

```
void FHttpThreadBase::GetCompletedRequests(TArray<FHttpRequestCommon * > & OutCompletedRequests)
```

AST · строки 221–228

```
223 Объявляет — FHttpRequestCommon* Request = nullptr;
224 Цикл с условием — while (CompletedThreadedRequests.Dequeue(Request))
226   Вызывает OutCompletedRequests.Add(Request)
```

<a id="sym-1503756"></a>

## FHttpThreadBase::Init

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 230 · function

```
bool FHttpThreadBase::Init()
```

AST · строки 230–235

```
232 Записывает в LastTime значение FPlatformTime::Seconds()
233 Вызывает UpdateConfigs()
234 Возвращает true
```

<a id="sym-1503757"></a>

## FHttpThreadBase::Run

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 237 · function

```
uint32 FHttpThreadBase::Run()
```

AST · строки 237–240

```
239 Возвращает 0
```

<a id="sym-1503758"></a>

## FHttpThreadBase::Tick

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 242 · function

```
void FHttpThreadBase::Tick()
```

AST · строки 242–248

```
244 Объявляет — const double AppTime = FPlatformTime::Seconds();
245 Объявляет — const double ElapsedTime = AppTime - LastTime;
246 Записывает в LastTime значение AppTime
247 Вызывает HttpThreadTick(ElapsedTime)
```

<a id="sym-1503759"></a>

## FHttpThreadBase::NeedsSingleThreadTick

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 250 · function

```
bool FHttpThreadBase::NeedsSingleThreadTick() const
```

AST · строки 250–253

```
252 Возвращает bIsSingleThread
```

<a id="sym-1503760"></a>

## FHttpThreadBase::UpdateConfigs

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 255 · function

```
void FHttpThreadBase::UpdateConfigs()
```

AST · строки 255–257

```
256 Пустое тело функции.
```

<a id="sym-1503761"></a>

## FHttpThreadBase::HttpThreadTick

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 259 · function

```
void FHttpThreadBase::HttpThreadTick(float DeltaSeconds)
```

AST · строки 259–261

```
260 Пустое тело функции.
```

<a id="sym-1503762"></a>

## FHttpThreadBase::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 263 · function

```
bool FHttpThreadBase::StartThreadedRequest(FHttpRequestCommon * Request)
```

Возвращает результат Request->StartThreadedRequest без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает Request->StartThreadedRequest()
```

<a id="sym-1503763"></a>

## FHttpThreadBase::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 268 · function

```
void FHttpThreadBase::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 268–271

```
269 Пустое тело функции.
```

<a id="sym-1503764"></a>

## FHttpThreadBase::Stop

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 273 · function

```
void FHttpThreadBase::Stop()
```

AST · строки 273–276

```
274 Пустое тело функции.
```

<a id="sym-1503765"></a>

## FHttpThreadBase::Exit

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 278 · function

```
void FHttpThreadBase::Exit()
```

AST · строки 278–281

```
279 Пустое тело функции.
```

<a id="sym-1503766"></a>

## FHttpThreadBase::ConsumeCanceledRequestsAndNewRequests

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 283 · function

```
void FHttpThreadBase::ConsumeCanceledRequestsAndNewRequests(TArray<FHttpRequestCommon * > & RequestsToCancel,TArray<FHttpRequestCommon * > & RequestsToComplete)
```

AST · строки 283–320

```
287 Объявляет — FHttpRequestCommon* Request = nullptr;
289 Вызывает RequestsToCancel.Reset()
290 Цикл с условием — while (CancelledThreadedRequests.Dequeue(Request))
292   Вызывает RequestsToCancel.Add(Request)
295 Цикл с условием — while (NewThreadedRequests.Dequeue(Request))
297   Вызывает Request->StartWaitingInQueue()
299   Вызывает InsertToRateLimitedRequestsAccordingToPriority(Request)
304 Перебор — for (FHttpRequestCommon* Request : RequestsToCancel)
306   Если (RunningThreadedRequests.Remove(Request) > 0)
308     Вызывает RequestsToComplete.AddUnique(Request)
310   Иначе
310     Если (RateLimitedThreadedRequests.Remove(Request) > 0)
312       Вызывает RequestsToComplete.AddUnique(Request)
314     Иначе
317       Вызывает UE_LOGF(LogHttp, Log, "Unable to find request (%p) in HttpThread", Request)
```

<a id="sym-1503767"></a>

## FHttpThreadBase::InsertToRateLimitedRequestsAccordingToPriority

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 322 · function

```
void FHttpThreadBase::InsertToRateLimitedRequestsAccordingToPriority(FHttpRequestCommon * Request)
```

AST · строки 322–340

```
324 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHttpThreadBase_InsertToRateLimitedRequestsAccordingToPriority)
326 Если (CVarHttpRequestPriorityEnabled.GetValueOnAnyThread())
328   Цикл — for (int32 i = 0; i < RateLimitedThreadedRequests.Num(); ++i)
330     Объявляет — FHttpRequestCommon* ExistingRequest = RateLimitedThreadedRequests[i];
331     Если (ExistingRequest->GetPriority() < Request->GetPriority())
333       Вызывает RateLimitedThreadedRequests.Insert(Request, i)
334       Завершает вызов без значения
339 Вызывает RateLimitedThreadedRequests.Add(Request)
```

<a id="sym-1503768"></a>

## FHttpThreadBase::StartRequestsWaitingInQueue

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 342 · function

```
void FHttpThreadBase::StartRequestsWaitingInQueue(TArray<FHttpRequestCommon * > & RequestsToComplete)
```

AST с фрагментами · строки 342–397

```
344 Объявляет — FHttpManager& HttpManager = FHttpModule::Get().GetHttpManager();
349 Объявляет — int32 RunningThreadedRequestsCounter = RunningThreadedRequests.Num();
351 Ветка препроцессора — #if !UE_HTTP_SUPPORT_TO_INCREASE_MAX_REQUESTS_AT_RUNTIME
353   Если (CVarHttpMaxConcurrentRequests.GetValueOnAnyThread() < MaxConcurrentRequests)
353     Операция — 
356 Записывает в MaxConcurrentRequests значение CVarHttpMaxConcurrentRequests.GetValueOnAnyThread()
359 Если (RunningThreadedRequestsCounter < MaxConcurrentRequests)
361   Цикл с условием — while(RunningThreadedRequestsCounter < MaxConcurrentRequests && !RateLimitedThreadedRequests.IsEmpty())
363     Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_StartThreadedRequest)
365     Объявляет — FHttpRequestCommon* ReadyThreadedRequest = RateLimitedThreadedRequests[0];
366     Вызывает RateLimitedThreadedRequests.RemoveAt(0)
368     Объявляет — const double DurationInQueue = FPlatformTime::Seconds() - ReadyThreadedRequest->GetTimeStartedWaitingInQueue();
369     Вызывает UE_CLOGF(!FApp::IsUnattended() && DurationInQueue > CVarHttpDurationInQueueToWarnInSeconds.GetValueOnAnyThread(), LogHttp, Warning, "Request (%p) %ls %ls waited in queue for %.2fs before starting", ReadyThreadedRequest, *ReadyThreadedRequest->GetVerb(), *ReadyThreadedRequest->GetURL(), DurationInQueue)
370     Объявляет — constexpr float StartImmediately = 0.01f;
371     Если (DurationInQueue > StartImmediately)
373       Вызывает HttpManager.RecordMaxTimeToWaitInQueue(DurationInQueue)
376     Вызывает CsvRegion(ReadyThreadedRequest, true)
377     Если (StartThreadedRequest(ReadyThreadedRequest))
379       Операция — RunningThreadedRequestsCounter++
380       Вызывает RunningThreadedRequests.Add(ReadyThreadedRequest)
381       Вызывает ReadyThreadedRequest->TickThreadedRequest(0.0f)
382       Вызывает UE_LOGF(LogHttp, Verbose, "Started http request in thread (%p). Waited in queue for (%.2fs) Running threaded requests (%d) Rate limited threaded requests (%d)", ReadyThreadedRequest, DurationInQueue, RunningThreadedRequests.Num(), RateLimitedThreadedRequests.Num())
385     Иначе
387       Вызывает RequestsToComplete.AddUnique(ReadyThreadedRequest)
392 Вызывает HttpManager.RecordStatRequestsInFlight(RunningThreadedRequestsCounter)
393 Если (!RateLimitedThreadedRequests.IsEmpty())
395   Вызывает HttpManager.RecordStatRequestsInQueue(RateLimitedThreadedRequests.Num())
```

<a id="sym-1503769"></a>

## FHttpThreadBase::MoveCompletingRequestsToCompletedRequests

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 399 · function

```
void FHttpThreadBase::MoveCompletingRequestsToCompletedRequests(TArray<FHttpRequestCommon * > & RequestsToComplete)
```

AST · строки 399–437

```
401 Объявляет — const double AppTime = FPlatformTime::Seconds();
402 Объявляет — const double ElapsedTime = AppTime - LastTime;
403 Записывает в LastTime значение AppTime
407 Перебор — for (FHttpRequestCommon* Request : RunningThreadedRequests)
409   Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_TickThreadedRequest)
411   Вызывает Request->TickThreadedRequest(ElapsedTime)
415 Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_HttpThreadTick)
419 Вызывает HttpThreadTick(ElapsedTime)
423 Цикл — for (int32 Index = 0; Index < RunningThreadedRequests.Num(); ++Index)
425   Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_IsThreadedRequestComplete)
427   Объявляет — FHttpRequestCommon* Request = RunningThreadedRequests[Index];
429   Если (Request->IsThreadedRequestComplete())
431     Вызывает RequestsToComplete.AddUnique(Request)
432     Вызывает RunningThreadedRequests.RemoveAtSwap(Index)
433     Операция — --Index
434     Вызывает UE_LOGF(LogHttp, Verbose, "Threaded request (%p) completed. Running threaded requests (%d)", Request, RunningThreadedRequests.Num())
```

<a id="sym-1503770"></a>

## FHttpThreadBase::FinishRequestsFromHttpThreadWithCallbacks

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 439 · function

```
void FHttpThreadBase::FinishRequestsFromHttpThreadWithCallbacks(TArray<FHttpRequestCommon * > & RequestsToComplete)
```

AST · строки 439–472

```
441 Если (RequestsToComplete.Num() > 0)
443   Перебор — for (FHttpRequestCommon* Request : RequestsToComplete)
445     Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_CompleteThreadedRequest)
447     Вызывает CsvRegion(Request, false)
448     Вызывает CompleteThreadedRequest(Request)
450     Объявляет — FHttpRequestRef RequestRef = Request->AsShared();
452     Если (Request->GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
454       Объявляет — FHttpManager& HttpManager = FHttpModule::Get().GetHttpManager();
455       Если (CVarHttpRemoveRequestUsingHttpThreadPolicyOnHttpThread.GetValueOnAnyThread())
457         Вызывает HttpManager.RemoveRequest(RequestRef)
459       Вызывает HttpManager.MarkCurrentThreadCompletingRequest(true)
460       Вызывает Request->FinishRequest()
461       Вызывает HttpManager.BroadcastHttpRequestCompleted(RequestRef)
462       Вызывает HttpManager.MarkCurrentThreadCompletingRequest(false)
465     Если (!CVarHttpRemoveRequestUsingHttpThreadPolicyOnHttpThread.GetValueOnAnyThread() || RequestRef->GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
467       Вызывает CompletedThreadedRequests.Enqueue(Request)
470   Вызывает RequestsToComplete.Reset()
```

<a id="sym-1503771"></a>

## FHttpThreadBase::Process

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 474 · function

```
void FHttpThreadBase::Process(TArray<FHttpRequestCommon * > & RequestsToCancel,TArray<FHttpRequestCommon * > & RequestsToComplete)
```

AST · строки 474–487

```
476 Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_Process)
478 Вызывает UpdateThreadPriorityIfNeeded()
480 Вызывает ConsumeCanceledRequestsAndNewRequests(RequestsToCancel, RequestsToComplete)
482 Вызывает MoveCompletingRequestsToCompletedRequests(RequestsToComplete)
484 Вызывает StartRequestsWaitingInQueue(RequestsToComplete)
486 Вызывает FinishRequestsFromHttpThreadWithCallbacks(RequestsToComplete)
```

<a id="sym-1503772"></a>

## FLegacyHttpThread::FLegacyHttpThread

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 489 · function

```
FLegacyHttpThread::FLegacyHttpThread()
```

AST · строки 489–499

```
491 Вызывает FPlatformHttp::AddDefaultUserAgentProjectComment(TEXT("http-legacy"))
493 Записывает в HttpThreadActiveFrameTimeInSeconds значение FHttpModule::Get().GetHttpThreadActiveFrameTimeInSeconds()
494 Записывает в HttpThreadActiveMinimumSleepTimeInSeconds значение FHttpModule::Get().GetHttpThreadActiveMinimumSleepTimeInSeconds()
495 Записывает в HttpThreadIdleFrameTimeInSeconds значение FHttpModule::Get().GetHttpThreadIdleFrameTimeInSeconds()
496 Записывает в HttpThreadIdleMinimumSleepTimeInSeconds значение FHttpModule::Get().GetHttpThreadIdleMinimumSleepTimeInSeconds()
498 Вызывает UE_LOGF(LogHttp, Log, "HTTP thread active frame time %.1f ms. Minimum active sleep time is %.1f ms. HTTP thread idle frame time %.1f ms. Minimum idle sleep time is %.1f ms.", HttpThreadActiveFrameTimeInSeconds * 1000.0, HttpThreadActiveMinimumSleepTimeInSeconds * 1000.0, HttpThreadIdleFrameTimeInSeconds * 1000.0, HttpThreadIdleMinimumSleepTimeInSeconds * 1000.0)
```

<a id="sym-1503773"></a>

## FLegacyHttpThread::~FLegacyHttpThread

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 501 · function

```
FLegacyHttpThread::~FLegacyHttpThread()
```

AST · строки 501–503

```
502 Пустое тело функции.
```

<a id="sym-1503774"></a>

## FLegacyHttpThread::StartThread

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 505 · function

```
void FLegacyHttpThread::StartThread()
```

Передаёт управление FHttpThreadBase::StartThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает FHttpThreadBase::StartThread()
```

<a id="sym-1503775"></a>

## FLegacyHttpThread::StopThread

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 510 · function

```
void FLegacyHttpThread::StopThread()
```

Передаёт управление FHttpThreadBase::StopThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает FHttpThreadBase::StopThread()
```

<a id="sym-1503776"></a>

## FLegacyHttpThread::AddRequest

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 515 · function

```
void FLegacyHttpThread::AddRequest(FHttpRequestCommon * Request)
```

Передаёт управление FHttpThreadBase::AddRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает FHttpThreadBase::AddRequest(Request)
```

<a id="sym-1503777"></a>

## FLegacyHttpThread::CancelRequest

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 520 · function

```
void FLegacyHttpThread::CancelRequest(FHttpRequestCommon * Request)
```

Передаёт управление FHttpThreadBase::CancelRequest с аргументами Request. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает FHttpThreadBase::CancelRequest(Request)
```

<a id="sym-1503778"></a>

## FLegacyHttpThread::GetCompletedRequests

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 525 · function

```
void FLegacyHttpThread::GetCompletedRequests(TArray<FHttpRequestCommon * > & OutCompletedRequests)
```

Передаёт управление FHttpThreadBase::GetCompletedRequests с аргументами OutCompletedRequests. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает FHttpThreadBase::GetCompletedRequests(OutCompletedRequests)
```

<a id="sym-1503779"></a>

## FLegacyHttpThread::Tick

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 530 · function

```
void FLegacyHttpThread::Tick()
```

AST · строки 530–540

```
532 Вызывает FHttpThreadBase::Tick()
534 Если (ensure(NeedsSingleThreadTick()))
536   Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
537   Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
538   Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1503780"></a>

## FLegacyHttpThread::AddHttpThreadTask

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 542 · function

```
TSharedPtr<IHttpTaskTimerHandle> FLegacyHttpThread::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay)
```

AST · строки 542–548

```
544 Возвращает MakeShared<FHttpTaskTimerHandleFTSTicker>(Ticker.AddTicker(FTickerDelegate::CreateLambda([this, Task=MoveTemp(Task)](float) { Task(); return false; }), InDelay))
```

<a id="sym-1503781"></a>

## FLegacyHttpThread::AddHttpThreadTask::__anon633c09ce0102

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 544 · function

```
FLegacyHttpThread::AddHttpThreadTask::__anon633c09ce0102(float)
```

Лямбда AST · строки 544–547

```
544 Захват лямбды — [this, Task=MoveTemp(Task)]
545 Вызывает Task()
546 Возвращает false
```

<a id="sym-1503782"></a>

## FLegacyHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 550 · function

```
void FLegacyHttpThread::RemoveTimerHandle(FTSTicker::FDelegateHandle DelegateHandle)
```

Передаёт управление Ticker.RemoveTicker с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает Ticker.RemoveTicker(DelegateHandle)
```

<a id="sym-1503783"></a>

## FLegacyHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 555 · function

```
void FLegacyHttpThread::RemoveTimerHandle(UE::EventLoop::FTimerHandle EventLoopTimerHandle)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает checkNoEntry()
```

<a id="sym-1503784"></a>

## FLegacyHttpThread::HttpThreadTick

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 560 · function

```
void FLegacyHttpThread::HttpThreadTick(float DeltaSeconds)
```

AST · строки 560–565

```
562 Вызывает FHttpThreadBase::HttpThreadTick(DeltaSeconds)
564 Вызывает Ticker.Tick(DeltaSeconds)
```

<a id="sym-1503785"></a>

## FLegacyHttpThread::Init

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 567 · function

```
bool FLegacyHttpThread::Init()
```

AST · строки 567–571

```
569 Вызывает ExitRequest.Set(false)
570 Возвращает FHttpThreadBase::Init()
```

<a id="sym-1503786"></a>

## FLegacyHttpThread::Run

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 574 · function

```
UE_DISABLE_OPTIMIZATION_SHIP uint32 FLegacyHttpThread::Run()
```

AST с фрагментами · строки 574–631

```
577 Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
578 Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
579 Цикл с условием — while (!ExitRequest.GetValue())
581   Если (ensureMsgf(!NeedsSingleThreadTick(), TEXT("HTTP Thread was set to singlethread mode while it was running autonomously!")))
583     Объявляет — const double OuterLoopBegin = FPlatformTime::Seconds();
584     Объявляет — double OuterLoopEnd = 0.0;
585     Объявляет — bool bKeepProcessing = true;
586     Цикл с условием — while (bKeepProcessing)
588       Объявляет — const double InnerLoopBegin = FPlatformTime::Seconds();
590       Вызывает Process(RequestsToCancel, RequestsToComplete)
592       Если (RunningThreadedRequests.Num() == 0)
594         Записывает в bKeepProcessing значение false
597       Объявляет — const double InnerLoopEnd = FPlatformTime::Seconds();
598       Если (bKeepProcessing)
600         Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_ActiveSleep)
601         Объявляет — double InnerLoopTime = InnerLoopEnd - InnerLoopBegin;
607         Если (InnerLoopTime < 0.0)
609           Записывает в InnerLoopTime значение 0.0
612         Объявляет — double InnerSleep = FMath::Max(HttpThreadActiveFrameTimeInSeconds - InnerLoopTime, HttpThreadActiveMinimumSleepTimeInSeconds);
613         Вызывает FPlatformProcess::SleepNoStats(InnerSleep)
615       Иначе
617         Записывает в OuterLoopEnd значение InnerLoopEnd
620     Вызывает SCOPE_CYCLE_COUNTER(STAT_HTTPThread_IdleSleep)
621     Объявляет — double OuterLoopTime = OuterLoopEnd - OuterLoopBegin;
622     Объявляет — double OuterSleep = FMath::Max(HttpThreadIdleFrameTimeInSeconds - OuterLoopTime, HttpThreadIdleMinimumSleepTimeInSeconds);
623     Вызывает FPlatformProcess::SleepNoStats(OuterSleep)
625   Иначе
627     Выходит из ближайшего цикла или switch — break;
630 Возвращает 0
```

<a id="sym-1503787"></a>

## FLegacyHttpThread::Stop

Source/Runtime/Online/HTTP/Private/HttpThread.cpp, строка 634 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void FLegacyHttpThread::Stop()
```

AST · строки 634–638

```
636 Вызывает FHttpThreadBase::Stop()
637 Вызывает ExitRequest.Set(true)
```

<a id="sym-1503788"></a>

## IHttpTaskTimerHandle::~IHttpTaskTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 24 · prototype

```
IHttpTaskTimerHandle::~IHttpTaskTimerHandle()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1503789"></a>

## IHttpTaskTimerHandle::RemoveTaskFrom

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 26 · prototype

```
void IHttpTaskTimerHandle::RemoveTaskFrom(FHttpThreadBase * HttpThreadBase)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503790"></a>

## FHttpThreadBase::FHttpThreadBase

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 38 · prototype

```
FHttpThreadBase::FHttpThreadBase()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503748)

<a id="sym-1503791"></a>

## FHttpThreadBase::~FHttpThreadBase

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 39 · prototype

```
FHttpThreadBase::~FHttpThreadBase()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503749)

<a id="sym-1503792"></a>

## FHttpThreadBase::StartThread

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 44 · prototype

```
void FHttpThreadBase::StartThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503750)

Комментарий исходника

```
Start the HTTP thread.
```

<a id="sym-1503793"></a>

## FHttpThreadBase::StopThread

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 49 · prototype

```
void FHttpThreadBase::StopThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503752)

Комментарий исходника

```
Stop the HTTP thread.  Blocks until thread has stopped.
```

<a id="sym-1503794"></a>

## FHttpThreadBase::IsStopped

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 54 · function

```
bool FHttpThreadBase::IsStopped() const
```

AST · строки 54–54

```
54 Возвращает bIsStopped
```

<a id="sym-1503795"></a>

## FHttpThreadBase::AddRequest

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 61 · prototype

```
void FHttpThreadBase::AddRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503753)

Комментарий исходника

```
Add a request to begin processing on HTTP thread.

@param Request the request to be processed on the HTTP thread
```

<a id="sym-1503796"></a>

## FHttpThreadBase::CancelRequest

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 68 · prototype

```
void FHttpThreadBase::CancelRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503754)

Комментарий исходника

```
Mark a request as cancelled.    Called on non-HTTP thread.

@param Request the request to be processed on the HTTP thread
```

<a id="sym-1503797"></a>

## FHttpThreadBase::GetCompletedRequests

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 75 · prototype

```
void FHttpThreadBase::GetCompletedRequests(TArray<FHttpRequestCommon * > & OutCompletedRequests)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503755)

Комментарий исходника

```
Get completed requests.  Clears internal arrays.  Called on non-HTTP thread.

@param OutCompletedRequests array of requests that have been completed
```

<a id="sym-1503798"></a>

## FHttpThreadBase::Tick

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 78 · prototype

```
void FHttpThreadBase::Tick()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503758)

Комментарий исходника

```
~ Begin FSingleThreadRunnable Interface
```

<a id="sym-1503799"></a>

## FHttpThreadBase::NeedsSingleThreadTick

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 85 · prototype

```
bool FHttpThreadBase::NeedsSingleThreadTick() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503759)

Комментарий исходника

```
When true the owner of the HTTPThread needs to manually call Tick() since no automomous threads are
executing the runnable object
```

<a id="sym-1503800"></a>

## FHttpThreadBase::UpdateConfigs

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 90 · prototype

```
void FHttpThreadBase::UpdateConfigs()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503760)

Комментарий исходника

```
Update configuration. Called when config has been updated and we need to apply any changes.
```

<a id="sym-1503801"></a>

## FHttpThreadBase::AddHttpThreadTask

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 99 · prototype

```
TSharedPtr<IHttpTaskTimerHandle> FHttpThreadBase::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503802"></a>

## FHttpThreadBase::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 101 · prototype

```
void FHttpThreadBase::RemoveTimerHandle(FTSTicker::FDelegateHandle DelegateHandle)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503803"></a>

## FHttpThreadBase::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 103 · prototype

```
void FHttpThreadBase::RemoveTimerHandle(UE::EventLoop::FTimerHandle EventLoopTimerHandle)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1503804"></a>

## FHttpThreadBase::HttpThreadTick

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 110 · prototype

```
void FHttpThreadBase::HttpThreadTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503761)

Комментарий исходника

```
Tick on http thread
```

<a id="sym-1503805"></a>

## FHttpThreadBase::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 115 · prototype

```
bool FHttpThreadBase::StartThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503762)

Комментарий исходника

```
Start processing a request on the http thread
```

<a id="sym-1503806"></a>

## FHttpThreadBase::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 120 · prototype

```
void FHttpThreadBase::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503763)

Комментарий исходника

```
Complete a request on the http thread
```

<a id="sym-1503807"></a>

## FHttpThreadBase::Init

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 127 · prototype

```
bool FHttpThreadBase::Init()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503756)

Комментарий исходника

```
~ Begin FRunnable Interface
```

<a id="sym-1503808"></a>

## FHttpThreadBase::Run

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 128 · prototype

```
uint32 FHttpThreadBase::Run()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503757)

<a id="sym-1503809"></a>

## FHttpThreadBase::Stop

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 129 · prototype

```
void FHttpThreadBase::Stop()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503764)

<a id="sym-1503810"></a>

## FHttpThreadBase::Exit

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 130 · prototype

```
void FHttpThreadBase::Exit()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503765)

<a id="sym-1503811"></a>

## FHttpThreadBase::Process

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 133 · prototype

```
void FHttpThreadBase::Process(TArray<FHttpRequestCommon * > & RequestsToCancel,TArray<FHttpRequestCommon * > & RequestsToComplete)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503771)

<a id="sym-1503812"></a>

## FHttpThreadBase::GetSingleThreadInterface

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 139 · function

```
class:FSingleThreadRunnable * FHttpThreadBase::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 139–139

```
139 Возвращает this
```

<a id="sym-1503813"></a>

## FHttpThreadBase::ConsumeCanceledRequestsAndNewRequests

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 142 · prototype

```
void FHttpThreadBase::ConsumeCanceledRequestsAndNewRequests(TArray<FHttpRequestCommon * > & RequestsToCancel,TArray<FHttpRequestCommon * > & RequestsToComplete)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503766)

<a id="sym-1503814"></a>

## FHttpThreadBase::InsertToRateLimitedRequestsAccordingToPriority

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 143 · prototype

```
void FHttpThreadBase::InsertToRateLimitedRequestsAccordingToPriority(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503767)

<a id="sym-1503815"></a>

## FHttpThreadBase::MoveCompletingRequestsToCompletedRequests

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 144 · prototype

```
void FHttpThreadBase::MoveCompletingRequestsToCompletedRequests(TArray<FHttpRequestCommon * > & RequestsToComplete)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503769)

<a id="sym-1503816"></a>

## FHttpThreadBase::StartRequestsWaitingInQueue

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 145 · prototype

```
void FHttpThreadBase::StartRequestsWaitingInQueue(TArray<FHttpRequestCommon * > & RequestsToComplete)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503768)

<a id="sym-1503817"></a>

## FHttpThreadBase::FinishRequestsFromHttpThreadWithCallbacks

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 146 · prototype

```
void FHttpThreadBase::FinishRequestsFromHttpThreadWithCallbacks(TArray<FHttpRequestCommon * > & RequestsToComplete)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503770)

<a id="sym-1503818"></a>

## FHttpThreadBase::UpdateThreadPriorityIfNeeded

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 147 · prototype

```
void FHttpThreadBase::UpdateThreadPriorityIfNeeded()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503751)

<a id="sym-1503819"></a>

## FLegacyHttpThread::FLegacyHttpThread

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 205 · prototype

```
FLegacyHttpThread::FLegacyHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503772)

<a id="sym-1503820"></a>

## FLegacyHttpThread::~FLegacyHttpThread

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 206 · prototype

```
FLegacyHttpThread::~FLegacyHttpThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503773)

<a id="sym-1503821"></a>

## FLegacyHttpThread::StartThread

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 208 · prototype

```
void FLegacyHttpThread::StartThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503774)

<a id="sym-1503822"></a>

## FLegacyHttpThread::StopThread

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 209 · prototype

```
void FLegacyHttpThread::StopThread()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503775)

<a id="sym-1503823"></a>

## FLegacyHttpThread::AddRequest

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 210 · prototype

```
void FLegacyHttpThread::AddRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503776)

<a id="sym-1503824"></a>

## FLegacyHttpThread::CancelRequest

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 211 · prototype

```
void FLegacyHttpThread::CancelRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503777)

<a id="sym-1503825"></a>

## FLegacyHttpThread::GetCompletedRequests

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 212 · prototype

```
void FLegacyHttpThread::GetCompletedRequests(TArray<FHttpRequestCommon * > & OutCompletedRequests)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503778)

<a id="sym-1503826"></a>

## FLegacyHttpThread::Tick

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 216 · prototype

```
void FLegacyHttpThread::Tick()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503779)

Комментарий исходника

```
~ Begin FSingleThreadRunnable Interface
Cannot be overridden to ensure identical behavior with the threaded tick
```

<a id="sym-1503827"></a>

## FLegacyHttpThread::Init

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 221 · prototype

```
bool FLegacyHttpThread::Init()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503785)

Комментарий исходника

```
~ Begin FRunnable Interface
```

<a id="sym-1503828"></a>

## FLegacyHttpThread::Run

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 223 · prototype

```
uint32 FLegacyHttpThread::Run()
```

Комментарий исходника

```
Cannot be overridden to ensure identical behavior with the single threaded tick
```

<a id="sym-1503829"></a>

## FLegacyHttpThread::Stop

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 224 · prototype

```
void FLegacyHttpThread::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1503830"></a>

## FLegacyHttpThread::AddHttpThreadTask

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 227 · prototype

```
TSharedPtr<IHttpTaskTimerHandle> FLegacyHttpThread::AddHttpThreadTask(TFunction<void ()> && Task,float InDelay)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503780)

<a id="sym-1503831"></a>

## FLegacyHttpThread::HttpThreadTick

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 228 · prototype

```
void FLegacyHttpThread::HttpThreadTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503784)

<a id="sym-1503832"></a>

## FLegacyHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 230 · prototype

```
void FLegacyHttpThread::RemoveTimerHandle(FTSTicker::FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503782)

<a id="sym-1503833"></a>

## FLegacyHttpThread::RemoveTimerHandle

Source/Runtime/Online/HTTP/Private/HttpThread.h, строка 231 · prototype

```
void FLegacyHttpThread::RemoveTimerHandle(UE::EventLoop::FTimerHandle EventLoopTimerHandle)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503783)

<a id="sym-1503834"></a>

## LexToString

Source/Runtime/Online/HTTP/Private/Interfaces/IHttpRequest.cpp, строка 15 · function

```
const TCHAR * LexToString(EHttpRequestMode Mode)
```

AST · строки 15–26

```
17 Выбор ветви — switch (Mode)
19   Ветка EHttpRequestMode::ThreadedRequest
19     Возвращает TEXT("ThreadedRequest")
20   Ветка EHttpRequestMode::ImmediateRequest
20     Возвращает TEXT("ImmediateRequest")
22   Ветка default
23     Вызывает checkf(false, TEXT("Please, implement new modes here"))
24     Возвращает TEXT("Unknown")
```

<a id="sym-1503835"></a>

## FArchiveWithDelegateV2::FArchiveWithDelegateV2

Source/Runtime/Online/HTTP/Private/Interfaces/IHttpRequest.cpp, строка 31 · function

```
FArchiveWithDelegateV2::FArchiveWithDelegateV2(FHttpRequestStreamDelegateV2 InStreamDelegateV2)
```

AST · строки 31–34

```
32 Инициализирует — : StreamDelegateV2(InStreamDelegateV2)
33 Пустое тело функции.
```

<a id="sym-1503836"></a>

## FArchiveWithDelegateV2::Serialize

Source/Runtime/Online/HTTP/Private/Interfaces/IHttpRequest.cpp, строка 36 · function

```
void FArchiveWithDelegateV2::Serialize(void * V,int64 Length)
```

AST · строки 36–44

```
38 Объявляет — int64 LengthProcessed = Length;
39 Вызывает StreamDelegateV2.ExecuteIfBound(V, LengthProcessed)
40 Если (LengthProcessed != Length)
42   Вызывает SetError()
```

<a id="sym-1503837"></a>

## IHttpRequest::SetResponseBodyReceiveStreamDelegateV2

Source/Runtime/Online/HTTP/Private/Interfaces/IHttpRequest.cpp, строка 50 · function

```
bool IHttpRequest::SetResponseBodyReceiveStreamDelegateV2(FHttpRequestStreamDelegateV2 StreamDelegate)
```

AST · строки 50–53

```
52 Возвращает SetResponseBodyReceiveStream(MakeShared<FArchiveWithDelegateV2>(StreamDelegate))
```

<a id="sym-1503838"></a>

## FNullHttpRequest::GetURL

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 10 · function

```
const FString & FNullHttpRequest::GetURL() const
```

Границы Ctags · строки 10–13

```
12 Возвращает Url
```

<a id="sym-1503839"></a>

## FNullHttpRequest::GetURLParameter

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 15 · function

```
FString FNullHttpRequest::GetURLParameter(const FString & ParameterName) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FString()
```

<a id="sym-1503840"></a>

## FNullHttpRequest::GetHeader

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 20 · function

```
FString FNullHttpRequest::GetHeader(const FString & HeaderName) const
```

AST · строки 20–28

```
22 Объявляет — const FString* Header = Headers.Find(HeaderName);
23 Если (Header != NULL)
25   Возвращает *Header
27 Возвращает FString()
```

<a id="sym-1503841"></a>

## FNullHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 30 · function

```
TArray<FString> FNullHttpRequest::GetAllHeaders() const
```

AST · строки 30–38

```
32 Объявляет — TArray<FString> Result;
33 Цикл — for (TMap<FString, FString>::TConstIterator It(Headers); It; ++It)
35   Вызывает Result.Add(It.Key() + TEXT(": ") + It.Value())
37 Возвращает Result
```

<a id="sym-1503842"></a>

## FNullHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 40 · function

```
FString FNullHttpRequest::GetContentType() const
```

AST · строки 40–43

```
42 Возвращает GetHeader(TEXT("Content-Type"))
```

<a id="sym-1503843"></a>

## FNullHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 45 · function

```
uint64 FNullHttpRequest::GetContentLength() const
```

Возвращает результат Payload.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Payload.Num()
```

<a id="sym-1503844"></a>

## FNullHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 50 · function

```
const TArray<uint8> & FNullHttpRequest::GetContent() const
```

Границы Ctags · строки 50–53

```
52 Возвращает Payload
```

<a id="sym-1503845"></a>

## FNullHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 55 · function

```
FString FNullHttpRequest::GetVerb() const
```

AST · строки 55–58

```
57 Возвращает Verb
```

<a id="sym-1503846"></a>

## FNullHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 60 · function

```
void FNullHttpRequest::SetVerb(const FString & InVerb)
```

Выполняет присваивание Verb из InVerb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Verb значение InVerb
```

<a id="sym-1503847"></a>

## FNullHttpRequest::SetURL

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 65 · function

```
void FNullHttpRequest::SetURL(const FString & InURL)
```

Выполняет присваивание Url из InURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в Url значение InURL
```

<a id="sym-1503848"></a>

## FNullHttpRequest::GetOption

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 70 · function

```
FString FNullHttpRequest::GetOption(const FName Option) const
```

AST · строки 70–78

```
72 Объявляет — const FString* OptionValue = Options.Find(Option);
73 Если (OptionValue)
75   Возвращает *OptionValue
77 Возвращает TEXT("")
```

<a id="sym-1503849"></a>

## FNullHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 80 · function

```
void FNullHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

Передаёт управление Options.Add с аргументами Option, OptionValue. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Options.Add(Option, OptionValue)
```

<a id="sym-1503850"></a>

## FNullHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 85 · function

```
void FNullHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

Выполняет присваивание Payload из ContentPayload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в Payload значение ContentPayload
```

<a id="sym-1503851"></a>

## FNullHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 90 · function

```
void FNullHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

AST · строки 90–93

```
92 Записывает в Payload значение MoveTemp(ContentPayload)
```

<a id="sym-1503852"></a>

## FNullHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 95 · function

```
void FNullHttpRequest::SetContentAsString(const FString & ContentString)
```

AST · строки 95–100

```
97 Объявляет — int32 Utf8Length = FPlatformString::ConvertedLength<UTF8CHAR>(*ContentString, ContentString.Len());
98 Вызывает Payload.SetNumUninitialized(Utf8Length)
99 Вызывает FPlatformString::Convert((UTF8CHAR*)Payload.GetData(), Payload.Num(), *ContentString, ContentString.Len())
```

<a id="sym-1503853"></a>

## FNullHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 102 · function

```
bool FNullHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

AST · строки 102–106

```
104 Вызывает UE_LOGF(LogHttp, Warning, "FNullHttpRequest::SetContentAsStreamedFile is not implemented")
105 Возвращает false
```

<a id="sym-1503854"></a>

## FNullHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 108 · function

```
bool FNullHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

AST · строки 108–113

```
111 Вызывает UE_LOGF(LogHttp, Warning, "FNullHttpRequest::SetContentFromStream is not implemented")
112 Возвращает false
```

<a id="sym-1503855"></a>

## FNullHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 115 · function

```
bool FNullHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

AST · строки 115–119

```
117 Вызывает UE_LOGF(LogHttp, Warning, "FNullHttpRequest::SetResponseBodyReceiveStream is not implemented")
118 Возвращает false
```

<a id="sym-1503856"></a>

## FNullHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 121 · function

```
void FNullHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Передаёт управление Headers.Add с аргументами HeaderName, HeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Headers.Add(HeaderName, HeaderValue)
```

<a id="sym-1503857"></a>

## FNullHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 126 · function

```
void FNullHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

AST · строки 126–140

```
128 Если (HeaderName.Len() > 0 && AdditionalHeaderValue.Len() > 0)
130   Объявляет — FString* PreviousValue = Headers.Find(HeaderName);
131   Объявляет — FString NewValue;
132   Если (PreviousValue != NULL && PreviousValue->Len() > 0)
134     Записывает в NewValue значение (*PreviousValue) + TEXT(", ")
136   Обновляет NewValue операцией += с AdditionalHeaderValue
138   Вызывает SetHeader(HeaderName, NewValue)
```

<a id="sym-1503858"></a>

## FNullHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 142 · function

```
bool FNullHttpRequest::ProcessRequest()
```

AST · строки 142–149

```
144 Записывает в ElapsedTime значение 0
145 Записывает в CompletionStatus значение EHttpRequestStatus::Processing
147 Вызывает UE_LOGF(LogHttp, Log, "Start request. %p %ls url=%ls", this, *GetVerb(), *GetURL())
148 Возвращает true
```

<a id="sym-1503859"></a>

## FNullHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 151 · function

```
void FNullHttpRequest::CancelRequest()
```

AST · строки 151–164

```
153 Если (!IsInGameThread())
155   Вызывает FHttpModule::Get().GetHttpManager().AddGameThreadTask([StrongThis = StaticCastSharedRef<FNullHttpRequest>(AsShared())]() { StrongThis->FinishedRequest(); })
160 Иначе
162   Вызывает FinishedRequest()
```

<a id="sym-1503860"></a>

## FNullHttpRequest::CancelRequest::__anon77494a310102

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 156 · function

```
FNullHttpRequest::CancelRequest::__anon77494a310102()
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — [StrongThis = StaticCastSharedRef<FNullHttpRequest>(AsShared())]
157 Вызывает StrongThis->FinishedRequest()
```

<a id="sym-1503861"></a>

## FNullHttpRequest::GetStatus

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 166 · function

```
EHttpRequestStatus::Type FNullHttpRequest::GetStatus() const
```

AST · строки 166–169

```
168 Возвращает CompletionStatus
```

<a id="sym-1503862"></a>

## FNullHttpRequest::GetFailureReason

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 171 · function

```
EHttpFailureReason FNullHttpRequest::GetFailureReason() const
```

AST · строки 171–174

```
173 Возвращает FailureReason
```

<a id="sym-1503863"></a>

## FNullHttpRequest::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 176 · function

```
const FString & FNullHttpRequest::GetEffectiveURL() const
```

Границы Ctags · строки 176–179

```
178 Возвращает EffectiveUrl
```

<a id="sym-1503864"></a>

## FNullHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 181 · function

```
const FHttpResponsePtr FNullHttpRequest::GetResponse() const
```

Возвращает результат FHttpResponsePtr с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FHttpResponsePtr(nullptr)
```

<a id="sym-1503865"></a>

## FNullHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 186 · function

```
void FNullHttpRequest::Tick(float DeltaSeconds)
```

AST · строки 186–200

```
188 Если (CompletionStatus == EHttpRequestStatus::Processing)
190   Обновляет ElapsedTime операцией += с DeltaSeconds
191   Объявляет — const float HttpTimeout = GetTimeout().Get(FHttpModule::Get().GetHttpTotalTimeout());
192   Если (HttpTimeout > 0 && ElapsedTime >= HttpTimeout)
194     Вызывает UE_LOGF(LogHttp, Warning, "Timeout processing Http request. %p", this)
197     Вызывает FinishedRequest()
```

<a id="sym-1503866"></a>

## FNullHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 202 · function

```
float FNullHttpRequest::GetElapsedTime() const
```

AST · строки 202–205

```
204 Возвращает ElapsedTime
```

<a id="sym-1503867"></a>

## FNullHttpRequest::FinishedRequest

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 207 · function

```
void FNullHttpRequest::FinishedRequest()
```

AST · строки 207–216

```
209 Записывает в CompletionStatus значение EHttpRequestStatus::Failed
210 Записывает в FailureReason значение EHttpFailureReason::Other
212 Вызывает UE_LOGF(LogHttp, Log, "Finished request %p. no response %ls url=%ls elapsed=%.3f", this, *GetVerb(), *GetURL(), ElapsedTime)
215 Вызывает OnProcessRequestComplete().ExecuteIfBound(SharedThis(this), NULL, false)
```

<a id="sym-1503868"></a>

## FNullHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 218 · function

```
void FNullHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

AST · строки 218–220

```
219 Пустое тело функции.
```

<a id="sym-1503869"></a>

## FNullHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 222 · function

```
EHttpRequestDelegateThreadPolicy FNullHttpRequest::GetDelegateThreadPolicy() const
```

AST · строки 222–225

```
224 Возвращает EHttpRequestDelegateThreadPolicy::CompleteOnGameThread
```

<a id="sym-1503870"></a>

## FNullHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 227 · function

```
void FNullHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-1503871"></a>

## FNullHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 231 · function

```
EHttpRequestPriority FNullHttpRequest::GetPriority() const
```

AST · строки 231–234

```
233 Возвращает EHttpRequestPriority::Normal
```

<a id="sym-1503872"></a>

## FNullHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 236 · function

```
void FNullHttpRequest::SetTimeout(float InTimeoutSecs)
```

Выполняет присваивание TimeoutSecs из InTimeoutSecs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–239

```
238 Записывает в TimeoutSecs значение InTimeoutSecs
```

<a id="sym-1503873"></a>

## FNullHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 241 · function

```
void FNullHttpRequest::ClearTimeout()
```

Передаёт управление TimeoutSecs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает TimeoutSecs.Reset()
```

<a id="sym-1503874"></a>

## FNullHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 246 · function

```
void FNullHttpRequest::ResetTimeoutStatus()
```

AST · строки 246–248

```
247 Пустое тело функции.
```

<a id="sym-1503875"></a>

## FNullHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 250 · function

```
TOptional<float> FNullHttpRequest::GetTimeout() const
```

AST · строки 250–253

```
252 Возвращает TimeoutSecs
```

<a id="sym-1503876"></a>

## FNullHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 255 · function

```
void FNullHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

AST · строки 255–257

```
256 Пустое тело функции.
```

<a id="sym-1503877"></a>

## FNullHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 259 · function

```
void FNullHttpRequest::ProcessRequestUntilComplete()
```

AST · строки 259–261

```
260 Пустое тело функции.
```

<a id="sym-1503878"></a>

## FNullHttpResponse::GetURL

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 265 · function

```
const FString & FNullHttpResponse::GetURL() const
```

Границы Ctags · строки 265–268

```
267 Возвращает URL
```

<a id="sym-1503879"></a>

## FNullHttpResponse::GetURLParameter

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 270 · function

```
FString FNullHttpResponse::GetURLParameter(const FString & ParameterName) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает FString()
```

<a id="sym-1503880"></a>

## FNullHttpResponse::GetHeader

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 275 · function

```
FString FNullHttpResponse::GetHeader(const FString & HeaderName) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FString()
```

<a id="sym-1503881"></a>

## FNullHttpResponse::GetAllHeaders

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 280 · function

```
TArray<FString> FNullHttpResponse::GetAllHeaders() const
```

AST · строки 280–283

```
282 Возвращает TArray<FString>()
```

<a id="sym-1503882"></a>

## FNullHttpResponse::GetContentType

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 285 · function

```
FString FNullHttpResponse::GetContentType() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает FString()
```

<a id="sym-1503883"></a>

## FNullHttpResponse::GetContentLength

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 290 · function

```
uint64 FNullHttpResponse::GetContentLength() const
```

AST · строки 290–293

```
292 Возвращает 0
```

<a id="sym-1503884"></a>

## FNullHttpResponse::GetContent

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 295 · function

```
const TArray<uint8> & FNullHttpResponse::GetContent() const
```

Границы Ctags · строки 295–298

```
297 Возвращает Payload
```

<a id="sym-1503885"></a>

## FNullHttpResponse::GetResponseCode

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 300 · function

```
int32 FNullHttpResponse::GetResponseCode() const
```

AST · строки 300–303

```
302 Возвращает 0
```

<a id="sym-1503886"></a>

## FNullHttpResponse::GetContentAsString

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 305 · function

```
FString FNullHttpResponse::GetContentAsString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает FString()
```

<a id="sym-1503887"></a>

## FNullHttpResponse::GetContentAsUtf8StringView

Source/Runtime/Online/HTTP/Private/NullHttp.cpp, строка 310 · function

```
FUtf8StringView FNullHttpResponse::GetContentAsUtf8StringView() const
```

Возвращает результат FUtf8StringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает FUtf8StringView()
```

<a id="sym-1503888"></a>

## FNullHttpRequest::GetURL

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 17 · prototype

```
const FString & FNullHttpRequest::GetURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503838)

Комментарий исходника

```
IHttpBase
```

<a id="sym-1503889"></a>

## FNullHttpRequest::GetURLParameter

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 18 · prototype

```
FString FNullHttpRequest::GetURLParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503839)

<a id="sym-1503890"></a>

## FNullHttpRequest::GetHeader

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 19 · prototype

```
FString FNullHttpRequest::GetHeader(const FString & HeaderName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503840)

<a id="sym-1503891"></a>

## FNullHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 20 · prototype

```
TArray<FString> FNullHttpRequest::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503841)

<a id="sym-1503892"></a>

## FNullHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 21 · prototype

```
FString FNullHttpRequest::GetContentType() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503842)

<a id="sym-1503893"></a>

## FNullHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 22 · prototype

```
uint64 FNullHttpRequest::GetContentLength() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503843)

<a id="sym-1503894"></a>

## FNullHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 23 · prototype

```
const TArray<uint8> & FNullHttpRequest::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503844)

<a id="sym-1503895"></a>

## FNullHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 25 · prototype

```
FString FNullHttpRequest::GetVerb() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503845)

Комментарий исходника

```
IHttpRequest
```

<a id="sym-1503896"></a>

## FNullHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 26 · prototype

```
void FNullHttpRequest::SetVerb(const FString & InVerb)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503846)

<a id="sym-1503897"></a>

## FNullHttpRequest::SetURL

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 27 · prototype

```
void FNullHttpRequest::SetURL(const FString & InURL)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503847)

<a id="sym-1503898"></a>

## FNullHttpRequest::GetOption

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 28 · prototype

```
FString FNullHttpRequest::GetOption(const FName Option) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503848)

<a id="sym-1503899"></a>

## FNullHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 29 · prototype

```
void FNullHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503849)

<a id="sym-1503900"></a>

## FNullHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 30 · prototype

```
void FNullHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503850)

<a id="sym-1503901"></a>

## FNullHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 31 · prototype

```
void FNullHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503851)

<a id="sym-1503902"></a>

## FNullHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 32 · prototype

```
void FNullHttpRequest::SetContentAsString(const FString & ContentString)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503852)

<a id="sym-1503903"></a>

## FNullHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 33 · prototype

```
bool FNullHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503853)

<a id="sym-1503904"></a>

## FNullHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 34 · prototype

```
bool FNullHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503854)

<a id="sym-1503905"></a>

## FNullHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 35 · prototype

```
bool FNullHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503855)

<a id="sym-1503906"></a>

## FNullHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 36 · prototype

```
void FNullHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503856)

<a id="sym-1503907"></a>

## FNullHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 37 · prototype

```
void FNullHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503857)

<a id="sym-1503908"></a>

## FNullHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 38 · prototype

```
bool FNullHttpRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503858)

<a id="sym-1503909"></a>

## FNullHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 39 · prototype

```
void FNullHttpRequest::CancelRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503859)

<a id="sym-1503910"></a>

## FNullHttpRequest::GetStatus

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 40 · prototype

```
EHttpRequestStatus::Type FNullHttpRequest::GetStatus() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503861)

<a id="sym-1503911"></a>

## FNullHttpRequest::GetFailureReason

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 41 · prototype

```
EHttpFailureReason FNullHttpRequest::GetFailureReason() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503862)

<a id="sym-1503912"></a>

## FNullHttpRequest::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 42 · prototype

```
const FString & FNullHttpRequest::GetEffectiveURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503863)

<a id="sym-1503913"></a>

## FNullHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 43 · prototype

```
const FHttpResponsePtr FNullHttpRequest::GetResponse() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503864)

<a id="sym-1503914"></a>

## FNullHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 44 · prototype

```
void FNullHttpRequest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503865)

<a id="sym-1503915"></a>

## FNullHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 45 · prototype

```
float FNullHttpRequest::GetElapsedTime() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503866)

<a id="sym-1503916"></a>

## FNullHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 46 · prototype

```
void FNullHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503868)

<a id="sym-1503917"></a>

## FNullHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 47 · prototype

```
EHttpRequestDelegateThreadPolicy FNullHttpRequest::GetDelegateThreadPolicy() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503869)

<a id="sym-1503918"></a>

## FNullHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 48 · prototype

```
void FNullHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503870)

<a id="sym-1503919"></a>

## FNullHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 49 · prototype

```
EHttpRequestPriority FNullHttpRequest::GetPriority() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503871)

<a id="sym-1503920"></a>

## FNullHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 50 · prototype

```
void FNullHttpRequest::SetTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503872)

<a id="sym-1503921"></a>

## FNullHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 51 · prototype

```
void FNullHttpRequest::ClearTimeout()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503873)

<a id="sym-1503922"></a>

## FNullHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 52 · prototype

```
void FNullHttpRequest::ResetTimeoutStatus()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503874)

<a id="sym-1503923"></a>

## FNullHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 53 · prototype

```
TOptional<float> FNullHttpRequest::GetTimeout() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503875)

<a id="sym-1503924"></a>

## FNullHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 54 · prototype

```
void FNullHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

[Разбор связанной реализации](symbols-1504.md#sym-1503876)

<a id="sym-1503925"></a>

## FNullHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 55 · prototype

```
void FNullHttpRequest::ProcessRequestUntilComplete()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503877)

<a id="sym-1503926"></a>

## FNullHttpRequest::FNullHttpRequest

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 57 · function

```
FNullHttpRequest::FNullHttpRequest()
```

AST · строки 57–61

```
58 Инициализирует — : CompletionStatus(EHttpRequestStatus::NotStarted) , FailureReason(EHttpFailureReason::None) , ElapsedTime(0)
61 Пустое тело функции.
```

<a id="sym-1503927"></a>

## FNullHttpRequest::~FNullHttpRequest

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 62 · prototype

```
FNullHttpRequest::~FNullHttpRequest()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1503928"></a>

## FNullHttpRequest::FinishedRequest

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 65 · prototype

```
void FNullHttpRequest::FinishedRequest()
```

[Разбор связанной реализации](symbols-1504.md#sym-1503867)

<a id="sym-1503929"></a>

## FNullHttpResponse::GetURL

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 85 · prototype

```
const FString & FNullHttpResponse::GetURL() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503878)

Комментарий исходника

```
IHttpBase
```

<a id="sym-1503930"></a>

## FNullHttpResponse::GetURLParameter

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 86 · prototype

```
FString FNullHttpResponse::GetURLParameter(const FString & ParameterName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503879)

<a id="sym-1503931"></a>

## FNullHttpResponse::GetHeader

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 87 · prototype

```
FString FNullHttpResponse::GetHeader(const FString & HeaderName) const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503880)

<a id="sym-1503932"></a>

## FNullHttpResponse::GetAllHeaders

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 88 · prototype

```
TArray<FString> FNullHttpResponse::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503881)

<a id="sym-1503933"></a>

## FNullHttpResponse::GetContentType

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 89 · prototype

```
FString FNullHttpResponse::GetContentType() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503882)

<a id="sym-1503934"></a>

## FNullHttpResponse::GetContentLength

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 90 · prototype

```
uint64 FNullHttpResponse::GetContentLength() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503883)

<a id="sym-1503935"></a>

## FNullHttpResponse::GetContent

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 91 · prototype

```
const TArray<uint8> & FNullHttpResponse::GetContent() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503884)

<a id="sym-1503936"></a>

## FNullHttpResponse::GetResponseCode

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 93 · prototype

```
int32 FNullHttpResponse::GetResponseCode() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503885)

Комментарий исходника

```
~ Begin IHttpResponse Interface
```

<a id="sym-1503937"></a>

## FNullHttpResponse::GetContentAsString

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 94 · prototype

```
FString FNullHttpResponse::GetContentAsString() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503886)

<a id="sym-1503938"></a>

## FNullHttpResponse::GetContentAsUtf8StringView

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 95 · prototype

```
FUtf8StringView FNullHttpResponse::GetContentAsUtf8StringView() const
```

[Разбор связанной реализации](symbols-1504.md#sym-1503887)

<a id="sym-1503939"></a>

## FNullHttpResponse::FNullHttpResponse

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 97 · function

```
FNullHttpResponse::FNullHttpResponse()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1503940"></a>

## FNullHttpResponse::~FNullHttpResponse

Source/Runtime/Online/HTTP/Private/NullHttp.h, строка 98 · prototype

```
FNullHttpResponse::~FNullHttpResponse()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1503941"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::FClosedHttpRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 19 · function

```
FTransactionallySafeHttpRequest::FClosedHttpRequest::FClosedHttpRequest(FTransactionallySafeHttpRequest * Owner)
```

AST · строки 19–92

```
21 Вызывает AutoRTFM::PushOnCommitHandler(this, [this, Owner] { TSharedPtr<IHttpRequest> Req{FPlatformHttp::ConstructRequest()}; Req->SetDelegateThreadPolicy(ThreadPolicy); Req->SetPriority(Priority); Req->SetVerb(MoveTemp(Verb)); if (!Url.IsEmpty()) { Req->SetURL(MoveTemp(Url)); } for (TPair<const FName, FString>& Option : Options) { Req->SetOption(Option.Key, MoveTemp(Option.Value)); } for (TPair<FString, FString>& Header : Headers) { Req->SetHeader(MoveTemp(Header.Key), MoveTemp(Header.Value)); } if (ResponseBodyReceiveStream) { Req->SetResponseBodyReceiveStream(ResponseBodyReceiveStream.ToSharedRef()); } if (TimeoutSecs.IsSet()) { Req->SetTimeout(TimeoutSecs.GetValue()); } if (ActivityTimeoutSecs.IsSet()) { Req->SetActivityTimeout(ActivityTimeoutSecs.GetValue()); } if (CompleteDelegate.IsSet()) { Req->OnProcessRequestComplete() = MoveTemp(CompleteDelegate.GetValue()); } if (ProgressDelegate.IsSet()) { Req->OnRequestProgress64() = MoveTemp(ProgressDelegate.GetValue()); } if (WillRetryDelegate.IsSet()) { Req->OnRequestWillRetry() = MoveTemp(WillRetryDelegate.GetValue()); } if (HeaderReceivedDelegate.IsSet()) { Req->OnHeaderReceived() = MoveTemp(HeaderReceivedDelegate.GetValue()); } if (StatusCodeReceivedDelegate.IsSet()) { Req->OnStatusCodeReceived() = MoveTemp(StatusCodeReceivedDelegate.GetValue()); } if (Payload.IsType<RawPayload>()) { Req->SetContent(MoveTemp(Payload.Get<RawPayload>().Content)); } else if (Payload.IsType<FilePayload>()) { Req->SetContentAsStreamedFile(Payload.Get<FilePayload>().Filename); } else if (Payload.IsType<StreamPayload>()) { Req->SetContentFromStream(MoveTemp(Payload.Get<StreamPayload>().Stream)); } if (bProcessRequest) { Req->ProcessRequest(); } Owner->InnerRequest = MoveTemp(Req); })
```

<a id="sym-1503942"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::FClosedHttpRequest::__anon8a12d0b60102

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 22 · function

```
FTransactionallySafeHttpRequest::FClosedHttpRequest::FClosedHttpRequest::__anon8a12d0b60102
```

Лямбда AST · строки 22–91

```
21 Захват лямбды — [this, Owner]
23 Объявляет — TSharedPtr<IHttpRequest> Req{FPlatformHttp::ConstructRequest()};
25 Вызывает Req->SetDelegateThreadPolicy(ThreadPolicy)
26 Вызывает Req->SetPriority(Priority)
27 Вызывает Req->SetVerb(MoveTemp(Verb))
29 Если (!Url.IsEmpty())
31   Вызывает Req->SetURL(MoveTemp(Url))
33 Перебор — for (TPair<const FName, FString>& Option : Options)
35   Вызывает Req->SetOption(Option.Key, MoveTemp(Option.Value))
37 Перебор — for (TPair<FString, FString>& Header : Headers)
39   Вызывает Req->SetHeader(MoveTemp(Header.Key), MoveTemp(Header.Value))
41 Если (ResponseBodyReceiveStream)
43   Вызывает Req->SetResponseBodyReceiveStream(ResponseBodyReceiveStream.ToSharedRef())
45 Если (TimeoutSecs.IsSet())
47   Вызывает Req->SetTimeout(TimeoutSecs.GetValue())
49 Если (ActivityTimeoutSecs.IsSet())
51   Вызывает Req->SetActivityTimeout(ActivityTimeoutSecs.GetValue())
53 Если (CompleteDelegate.IsSet())
55   Записывает в Req->OnProcessRequestComplete() значение MoveTemp(CompleteDelegate.GetValue())
57 Если (ProgressDelegate.IsSet())
59   Записывает в Req->OnRequestProgress64() значение MoveTemp(ProgressDelegate.GetValue())
61 Если (WillRetryDelegate.IsSet())
63   Записывает в Req->OnRequestWillRetry() значение MoveTemp(WillRetryDelegate.GetValue())
65 Если (HeaderReceivedDelegate.IsSet())
67   Записывает в Req->OnHeaderReceived() значение MoveTemp(HeaderReceivedDelegate.GetValue())
69 Если (StatusCodeReceivedDelegate.IsSet())
71   Записывает в Req->OnStatusCodeReceived() значение MoveTemp(StatusCodeReceivedDelegate.GetValue())
73 Если (Payload.IsType<RawPayload>())
75   Вызывает Req->SetContent(MoveTemp(Payload.Get<RawPayload>().Content))
77 Иначе
77   Если (Payload.IsType<FilePayload>())
79     Вызывает Req->SetContentAsStreamedFile(Payload.Get<FilePayload>().Filename)
81   Иначе
81     Если (Payload.IsType<StreamPayload>())
83       Вызывает Req->SetContentFromStream(MoveTemp(Payload.Get<StreamPayload>().Stream))
85 Если (bProcessRequest)
87   Вызывает Req->ProcessRequest()
90 Записывает в Owner->InnerRequest значение MoveTemp(Req)
```

<a id="sym-1503943"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::~FClosedHttpRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 94 · function

```
FTransactionallySafeHttpRequest::FClosedHttpRequest::~FClosedHttpRequest()
```

Передаёт управление AutoRTFM::PopOnCommitHandler с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 94–99

```
98 Вызывает AutoRTFM::PopOnCommitHandler(this)
```

<a id="sym-1503944"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 101 · function

```
const FString & FTransactionallySafeHttpRequest::FClosedHttpRequest::GetURL() const
```

Границы Ctags · строки 101–104

```
103 Возвращает Url
```

<a id="sym-1503945"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 106 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetURL(const FString & InURL)
```

Выполняет присваивание Url из InURL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в Url значение InURL
```

<a id="sym-1503946"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 111 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Передаёт управление Headers.Add с аргументами HeaderName, HeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Headers.Add(HeaderName, HeaderValue)
```

<a id="sym-1503947"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 116 · function

```
FString FTransactionallySafeHttpRequest::FClosedHttpRequest::GetHeader(const FString & HeaderName) const
```

AST · строки 116–120

```
118 Объявляет — const FString* Header = Headers.Find(HeaderName);
119 Возвращает Header ? *Header : FString()
```

<a id="sym-1503948"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 122 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

AST · строки 122–125

```
124 Вызывает ensure(!"Implement AddToHeader() if it becomes necessary.")
```

<a id="sym-1503949"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 127 · function

```
TArray<FString> FTransactionallySafeHttpRequest::FClosedHttpRequest::GetAllHeaders() const
```

AST · строки 127–131

```
129 Вызывает ensure(!"Implement GetAllHeaders() if it becomes necessary.")
130 Возвращает TArray<FString>{}
```

<a id="sym-1503950"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 133 · function

```
FString FTransactionallySafeHttpRequest::FClosedHttpRequest::GetVerb() const
```

AST · строки 133–136

```
135 Возвращает Verb
```

<a id="sym-1503951"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 138 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetVerb(const FString & InVerb)
```

Выполняет присваивание Verb из InVerb. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в Verb значение InVerb
```

<a id="sym-1503952"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetOption

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 143 · function

```
FString FTransactionallySafeHttpRequest::FClosedHttpRequest::GetOption(const FName Option) const
```

AST · строки 143–147

```
145 Объявляет — const FString* OptionValue = Options.Find(Option);
146 Возвращает OptionValue ? *OptionValue : FString()
```

<a id="sym-1503953"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 149 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

Передаёт управление Options.Add с аргументами Option, OptionValue. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Options.Add(Option, OptionValue)
```

<a id="sym-1503954"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 154 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContent(const TArray<uint8> & InPayload)
```

AST · строки 154–157

```
156 Вызывает Payload.Set<RawPayload>({ InPayload })
```

<a id="sym-1503955"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 159 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContent(TArray<uint8> && InPayload)
```

AST · строки 159–162

```
161 Вызывает Payload.Set<RawPayload>({ MoveTemp(InPayload) })
```

<a id="sym-1503956"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 164 · function

```
const TArray<uint8> & FTransactionallySafeHttpRequest::FClosedHttpRequest::GetContent() const
```

Границы Ctags · строки 164–168

```
166 Возвращает Payload.IsType<RawPayload>() ? Payload.Get<RawPayload>().Content : EmptyContent
```

<a id="sym-1503957"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 170 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContentAsString(const FString & ContentString)
```

AST · строки 170–177

```
172 Объявляет — FTCHARToUTF8 Converter(*ContentString);
173 Объявляет — TArray<uint8> ContentStringAsUTF8;
174 Вызывает ContentStringAsUTF8.SetNum(Converter.Length())
175 Вызывает FMemory::Memcpy(ContentStringAsUTF8.GetData(), (const uint8*)Converter.Get(), ContentStringAsUTF8.Num())
176 Вызывает Payload.Set<RawPayload>({ MoveTemp(ContentStringAsUTF8) })
```

<a id="sym-1503958"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 179 · function

```
bool FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

AST · строки 179–183

```
181 Вызывает Payload.Set<FilePayload>({Filename})
182 Возвращает true
```

<a id="sym-1503959"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 185 · function

```
bool FTransactionallySafeHttpRequest::FClosedHttpRequest::SetContentFromStream(TSharedRef<FArchive,ESPMode::ThreadSafe> Stream)
```

AST · строки 185–189

```
187 Вызывает Payload.Set<StreamPayload>({MoveTemp(Stream)})
188 Возвращает true
```

<a id="sym-1503960"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetStatus

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 191 · function

```
EHttpRequestStatus::Type FTransactionallySafeHttpRequest::FClosedHttpRequest::GetStatus() const
```

AST · строки 191–194

```
193 Возвращает EHttpRequestStatus::NotStarted
```

<a id="sym-1503961"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetEffectiveURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 196 · function

```
const FString & FTransactionallySafeHttpRequest::FClosedHttpRequest::GetEffectiveURL() const
```

Границы Ctags · строки 196–200

```
199 Возвращает EmptyString
```

<a id="sym-1503962"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetURLParameter

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 202 · function

```
FString FTransactionallySafeHttpRequest::FClosedHttpRequest::GetURLParameter(const FString & ParameterName) const
```

AST · строки 202–206

```
204 Объявляет — TOptional<FString> Param = FGenericPlatformHttp::GetUrlParameter(Url, ParameterName);
205 Возвращает Param.Get(FString())
```

<a id="sym-1503963"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 208 · function

```
uint64 FTransactionallySafeHttpRequest::FClosedHttpRequest::GetContentLength() const
```

AST · строки 208–219

```
210 Если (Payload.IsType<RawPayload>())
212   Возвращает Payload.Get<RawPayload>().Content.Num()
214 Если (Payload.IsType<StreamPayload>())
216   Возвращает Payload.Get<StreamPayload>().Stream->TotalSize()
218 Возвращает 0
```

<a id="sym-1503964"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 221 · function

```
FString FTransactionallySafeHttpRequest::FClosedHttpRequest::GetContentType() const
```

AST · строки 221–224

```
223 Возвращает GetHeader(TEXT("Content-Type"))
```

<a id="sym-1503965"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetResponseBodyReceiveStream

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 226 · function

```
bool FTransactionallySafeHttpRequest::FClosedHttpRequest::SetResponseBodyReceiveStream(TSharedRef<FArchive> Stream)
```

AST · строки 226–230

```
228 Записывает в ResponseBodyReceiveStream значение MoveTemp(Stream)
229 Возвращает true
```

<a id="sym-1503966"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetFailureReason

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 232 · function

```
EHttpFailureReason FTransactionallySafeHttpRequest::FClosedHttpRequest::GetFailureReason() const
```

AST · строки 232–235

```
234 Возвращает EHttpFailureReason::None
```

<a id="sym-1503967"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetResponse

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 237 · function

```
const FHttpResponsePtr FTransactionallySafeHttpRequest::FClosedHttpRequest::GetResponse() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 237–240

```
239 Возвращает nullptr
```

<a id="sym-1503968"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 242 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::Tick(float)
```

AST · строки 242–245

```
244 Вызывает ensure(!"Tick() shouldn't be called on a FClosedHttpRequest.")
```

<a id="sym-1503969"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetElapsedTime

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 247 · function

```
float FTransactionallySafeHttpRequest::FClosedHttpRequest::GetElapsedTime() const
```

AST · строки 247–250

```
249 Возвращает 0.0f
```

<a id="sym-1503970"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 252 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetDelegateThreadPolicy(EHttpRequestDelegateThreadPolicy InThreadPolicy)
```

Выполняет присваивание ThreadPolicy из InThreadPolicy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в ThreadPolicy значение InThreadPolicy
```

<a id="sym-1503971"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetDelegateThreadPolicy

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 257 · function

```
EHttpRequestDelegateThreadPolicy FTransactionallySafeHttpRequest::FClosedHttpRequest::GetDelegateThreadPolicy() const
```

AST · строки 257–260

```
259 Возвращает ThreadPolicy
```

<a id="sym-1503972"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetPriority

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 262 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetPriority(EHttpRequestPriority InPriority)
```

Выполняет присваивание Priority из InPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–265

```
264 Записывает в Priority значение InPriority
```

<a id="sym-1503973"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetPriority

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 267 · function

```
EHttpRequestPriority FTransactionallySafeHttpRequest::FClosedHttpRequest::GetPriority() const
```

AST · строки 267–270

```
269 Возвращает Priority
```

<a id="sym-1503974"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 272 · function

```
bool FTransactionallySafeHttpRequest::FClosedHttpRequest::ProcessRequest()
```

AST · строки 272–276

```
274 Записывает в bProcessRequest значение true
275 Возвращает true
```

<a id="sym-1503975"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::CancelRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 278 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::CancelRequest()
```

AST · строки 278–281

```
280 Вызывает check(!"CancelRequest() shouldn't be called on a FClosedHttpRequest.")
```

<a id="sym-1503976"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::ProcessRequestUntilComplete

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 283 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::ProcessRequestUntilComplete()
```

AST · строки 283–290

```
288 Вызывает check(!"ProcessRequestUntilComplete shouldn't be called on a FClosedHttpRequest.")
289 Вызывает abort()
```

<a id="sym-1503977"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 292 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetTimeout(float InTimeoutSecs)
```

Выполняет присваивание TimeoutSecs из InTimeoutSecs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–295

```
294 Записывает в TimeoutSecs значение InTimeoutSecs
```

<a id="sym-1503978"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::SetActivityTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 297 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::SetActivityTimeout(float InTimeoutSecs)
```

Выполняет присваивание ActivityTimeoutSecs из InTimeoutSecs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 297–300

```
299 Записывает в ActivityTimeoutSecs значение InTimeoutSecs
```

<a id="sym-1503979"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::ClearTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 302 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::ClearTimeout()
```

Передаёт управление TimeoutSecs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает TimeoutSecs.Reset()
```

<a id="sym-1503980"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::ResetTimeoutStatus

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 307 · function

```
void FTransactionallySafeHttpRequest::FClosedHttpRequest::ResetTimeoutStatus()
```

AST · строки 307–309

```
308 Пустое тело функции.
```

<a id="sym-1503981"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::GetTimeout

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 311 · function

```
TOptional<float> FTransactionallySafeHttpRequest::FClosedHttpRequest::GetTimeout() const
```

AST · строки 311–314

```
313 Возвращает TimeoutSecs
```

<a id="sym-1503982"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::OnProcessRequestComplete

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 316 · function

```
FHttpRequestCompleteDelegate & FTransactionallySafeHttpRequest::FClosedHttpRequest::OnProcessRequestComplete()
```

Границы Ctags · строки 316–320

```
318 Возвращает CompleteDelegate.IsSet() ? CompleteDelegate.GetValue() : CompleteDelegate.Emplace()
```

<a id="sym-1503983"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::OnRequestProgress64

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 322 · function

```
FHttpRequestProgressDelegate64 & FTransactionallySafeHttpRequest::FClosedHttpRequest::OnRequestProgress64()
```

Границы Ctags · строки 322–326

```
324 Возвращает ProgressDelegate.IsSet() ? ProgressDelegate.GetValue() : ProgressDelegate.Emplace()
```

<a id="sym-1503984"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::OnRequestWillRetry

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 328 · function

```
FHttpRequestWillRetryDelegate & FTransactionallySafeHttpRequest::FClosedHttpRequest::OnRequestWillRetry()
```

Границы Ctags · строки 328–332

```
330 Возвращает WillRetryDelegate.IsSet() ? WillRetryDelegate.GetValue() : WillRetryDelegate.Emplace()
```

<a id="sym-1503985"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::OnHeaderReceived

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 334 · function

```
FHttpRequestHeaderReceivedDelegate & FTransactionallySafeHttpRequest::FClosedHttpRequest::OnHeaderReceived()
```

Границы Ctags · строки 334–338

```
336 Возвращает HeaderReceivedDelegate.IsSet() ? HeaderReceivedDelegate.GetValue() : HeaderReceivedDelegate.Emplace()
```

<a id="sym-1503986"></a>

## FTransactionallySafeHttpRequest::FClosedHttpRequest::OnStatusCodeReceived

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 340 · function

```
FHttpRequestStatusCodeReceivedDelegate & FTransactionallySafeHttpRequest::FClosedHttpRequest::OnStatusCodeReceived()
```

Границы Ctags · строки 340–344

```
342 Возвращает StatusCodeReceivedDelegate.IsSet() ? StatusCodeReceivedDelegate.GetValue() : StatusCodeReceivedDelegate.Emplace()
```

<a id="sym-1503987"></a>

## FTransactionallySafeHttpRequest::FTransactionallySafeHttpRequest

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 375 · function

```
FTransactionallySafeHttpRequest::FTransactionallySafeHttpRequest()
```

AST · строки 375–379

```
377 Записывает в InnerRequest значение AutoRTFM::IsClosed() ? MakeShared<FTransactionallySafeHttpRequest::FClosedHttpRequest>(this) : TSharedPtr<IHttpRequest>(FPlatformHttp::ConstructRequest())
```

<a id="sym-1503988"></a>

## FTransactionallySafeHttpRequest::GetURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 381 · function

```
const FString & FTransactionallySafeHttpRequest::GetURL() const
```

Возвращает результат InnerRequest->GetURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 381–384

```
383 Возвращает InnerRequest->GetURL()
```

<a id="sym-1503989"></a>

## FTransactionallySafeHttpRequest::SetURL

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 386 · function

```
void FTransactionallySafeHttpRequest::SetURL(const FString & InURL)
```

Передаёт управление InnerRequest->SetURL с аргументами InURL. Сам вызов записан как отдельная инструкция.

AST · строки 386–389

```
388 Вызывает InnerRequest->SetURL(InURL)
```

<a id="sym-1503990"></a>

## FTransactionallySafeHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 391 · function

```
void FTransactionallySafeHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

Передаёт управление InnerRequest->SetHeader с аргументами HeaderName, HeaderValue. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает InnerRequest->SetHeader(HeaderName, HeaderValue)
```

<a id="sym-1503991"></a>

## FTransactionallySafeHttpRequest::GetHeader

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 396 · function

```
FString FTransactionallySafeHttpRequest::GetHeader(const FString & HeaderName) const
```

Возвращает результат InnerRequest->GetHeader с аргументами HeaderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает InnerRequest->GetHeader(HeaderName)
```

<a id="sym-1503992"></a>

## FTransactionallySafeHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 401 · function

```
TArray<FString> FTransactionallySafeHttpRequest::GetAllHeaders() const
```

Возвращает результат InnerRequest->GetAllHeaders без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает InnerRequest->GetAllHeaders()
```

<a id="sym-1503993"></a>

## FTransactionallySafeHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 406 · function

```
FString FTransactionallySafeHttpRequest::GetVerb() const
```

Возвращает результат InnerRequest->GetVerb без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает InnerRequest->GetVerb()
```

<a id="sym-1503994"></a>

## FTransactionallySafeHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 411 · function

```
void FTransactionallySafeHttpRequest::SetVerb(const FString & InVerb)
```

Передаёт управление InnerRequest->SetVerb с аргументами InVerb. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает InnerRequest->SetVerb(InVerb)
```

<a id="sym-1503995"></a>

## FTransactionallySafeHttpRequest::GetOption

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 416 · function

```
FString FTransactionallySafeHttpRequest::GetOption(const FName Option) const
```

Возвращает результат InnerRequest->GetOption с аргументами Option. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает InnerRequest->GetOption(Option)
```

<a id="sym-1503996"></a>

## FTransactionallySafeHttpRequest::SetOption

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 421 · function

```
void FTransactionallySafeHttpRequest::SetOption(const FName Option,const FString & OptionValue)
```

Передаёт управление InnerRequest->SetOption с аргументами Option, OptionValue. Сам вызов записан как отдельная инструкция.

AST · строки 421–424

```
423 Вызывает InnerRequest->SetOption(Option, OptionValue)
```

<a id="sym-1503997"></a>

## FTransactionallySafeHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 426 · function

```
void FTransactionallySafeHttpRequest::SetContent(const TArray<uint8> & InPayload)
```

Передаёт управление InnerRequest->SetContent с аргументами InPayload. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает InnerRequest->SetContent(InPayload)
```

<a id="sym-1503998"></a>

## FTransactionallySafeHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 431 · function

```
void FTransactionallySafeHttpRequest::SetContent(TArray<uint8> && InPayload)
```

AST · строки 431–434

```
433 Вызывает InnerRequest->SetContent(MoveTemp(InPayload))
```

<a id="sym-1503999"></a>

## FTransactionallySafeHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 436 · function

```
const TArray<uint8> & FTransactionallySafeHttpRequest::GetContent() const
```

Возвращает результат InnerRequest->GetContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 436–439

```
438 Возвращает InnerRequest->GetContent()
```

<a id="sym-1504000"></a>

## FTransactionallySafeHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/TransactionallySafeHttpRequest.cpp, строка 441 · function

```
void FTransactionallySafeHttpRequest::SetContentAsString(const FString & ContentString)
```

Передаёт управление InnerRequest->SetContentAsString с аргументами ContentString. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает InnerRequest->SetContentAsString(ContentString)
```

