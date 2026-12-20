# Записи 942001–943000

[По модулям](README.md) · [Предыдущий том](symbols-0942.md) · [Следующий том](symbols-0944.md)

<a id="sym-942001"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 428 · function

```
void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCachePutValueRequest> Requests,TConstArrayView<FCachePutValueResponse> Responses,EPriority Priority)
```

AST · строки 428–433

```
430 Объявляет — TCbWriter<512> Writer;
431 Вызывает SaveBatchToCompactBinary(Writer, Requests, Responses, ECacheMethod::PutValue, Priority)
432 Вызывает SerializeBatch(Writer)
```

<a id="sym-942002"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 435 · function

```
void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCacheGetValueRequest> Requests,TConstArrayView<FCacheGetValueResponse> Responses,EPriority Priority)
```

AST · строки 435–440

```
437 Объявляет — TCbWriter<512> Writer;
438 Вызывает SaveBatchToCompactBinary(Writer, Requests, Responses, ECacheMethod::GetValue, Priority)
439 Вызывает SerializeBatch(Writer)
```

<a id="sym-942003"></a>

## UE::DerivedData::ICacheReplayWriter::Write

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 442 · function

```
void UE::DerivedData::ICacheReplayWriter::Write(TConstArrayView<FCacheGetChunkRequest> Requests,TConstArrayView<FCacheGetChunkResponse> Responses,EPriority Priority)
```

AST · строки 442–447

```
444 Объявляет — TCbWriter<512> Writer;
445 Вызывает SaveBatchToCompactBinary(Writer, Requests, Responses, ECacheMethod::GetChunks, Priority)
446 Вызывает SerializeBatch(Writer)
```

<a id="sym-942004"></a>

## UE::DerivedData::LoadBatchArraysFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 452 · function

```
bool UE::DerivedData::LoadBatchArraysFromCompactBinary(const FCbFieldView Field,TArray<RequestType,TInlineAllocator<16>> & OutRequests,TArray<TCacheResponseFor<RequestType>,TInlineAllocator<16>> & OutResponses)
```

AST · строки 452–498

```
457 Операция — using ResponseType = TCacheResponseFor<RequestType>;
458 Если (!std::is_default_constructible_v<RequestType> && !std::is_default_constructible_v<ResponseType>)
460   Объявляет — TOptional<RequestType> Request;
461   Объявляет — TOptional<ResponseType> Response;
462   Если (LoadFromCompactBinary(Field, Request, &Response))
464     Вызывает OutRequests.Emplace(MoveTemp(Request.GetValue()))
465     Вызывает OutResponses.Emplace(MoveTemp(Response.GetValue()))
466     Возвращает true
468   Возвращает false
470 Иначе
470   Если (!std::is_default_constructible_v<RequestType>)
472     Объявляет — TOptional<RequestType> Request;
473     Объявляет — ResponseType& Response = OutResponses.AddDefaulted_GetRef();
474     Если (LoadFromCompactBinary(Field, Request, &Response))
476       Вызывает OutRequests.Emplace(MoveTemp(Request.GetValue()))
477       Возвращает true
479     Возвращает false
481   Иначе
481     Если (!std::is_default_constructible_v<ResponseType>)
483       Объявляет — RequestType& Request = OutRequests.AddDefaulted_GetRef();
484       Объявляет — TOptional<ResponseType> Response;
485       Если (LoadFromCompactBinary(Field, Request, &Response))
487         Вызывает OutResponses.Emplace(MoveTemp(Response.GetValue()))
488         Возвращает true
490       Возвращает false
492     Иначе
494       Объявляет — RequestType& Request = OutRequests.AddDefaulted_GetRef();
495       Объявляет — ResponseType& Response = OutResponses.AddDefaulted_GetRef();
496       Возвращает LoadFromCompactBinary(Field, Request, &Response)
```

<a id="sym-942005"></a>

## UE::DerivedData::LoadBatchFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 501 · function

```
bool UE::DerivedData::LoadBatchFromCompactBinary(ICacheReplayReader & Reader,const FCbObjectView Batch)
```

AST · строки 501–524

```
503 Объявляет — EPriority Priority;
504 Вызывает LoadFromCompactBinary(Batch[ANSITEXTVIEW("Priority")], Priority, EPriority::Normal)
506 Объявляет — TArray<RequestType, TInlineAllocator<16>> Requests;
507 Объявляет — TArray<TCacheResponseFor<RequestType>, TInlineAllocator<16>> Responses;
509 Объявляет — const FCbArrayView Array = Batch[ANSITEXTVIEW("Requests")].AsArrayView();
510 Объявляет — const int32 BatchSize = IntCastChecked<int32>(Array.Num());
511 Вызывает Requests.Reserve(BatchSize)
512 Вызывает Responses.Reserve(BatchSize)
513 Перебор — for (FCbFieldView Field : Array)
515   Если (!LoadBatchArraysFromCompactBinary<RequestType>(Field, Requests, Responses))
517     Возвращает false
522 Вызывает Reader.Read(Requests, Responses, Priority)
523 Возвращает true
```

<a id="sym-942006"></a>

## UE::DerivedData::ICacheReplayReader::SerializeBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 526 · function

```
bool UE::DerivedData::ICacheReplayReader::SerializeBatch(const FCbObjectView Batch)
```

AST · строки 526–549

```
528 Объявляет — ECacheMethod Method{};
529 Если (!LoadFromCompactBinary(Batch[ANSITEXTVIEW("Method")], Method))
531   Возвращает false
534 Выбор ветви — switch (Method)
536   Ветка ECacheMethod::Put
537     Возвращает LoadBatchFromCompactBinary<FCachePutRequest>(*this, Batch)
538   Ветка ECacheMethod::Get
539     Возвращает LoadBatchFromCompactBinary<FCacheGetRequest>(*this, Batch)
540   Ветка ECacheMethod::PutValue
541     Возвращает LoadBatchFromCompactBinary<FCachePutValueRequest>(*this, Batch)
542   Ветка ECacheMethod::GetValue
543     Возвращает LoadBatchFromCompactBinary<FCacheGetValueRequest>(*this, Batch)
544   Ветка ECacheMethod::GetChunks
545     Возвращает LoadBatchFromCompactBinary<FCacheGetChunkRequest>(*this, Batch)
546   Ветка default
547     Возвращает false
```

<a id="sym-942007"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::FCacheReplayArchiveWriter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 556 · prototype

```
UE::DerivedData::FCacheReplayArchiveWriter::FCacheReplayArchiveWriter(TNotNull<TUniquePtr<FArchive>> Ar,uint64 CompressionBlockSize=256* 1024)
```

[Разбор связанной реализации](symbols-0943.md#sym-942013)

<a id="sym-942008"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::FCacheReplayArchiveWriter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 559 · prototype

```
UE::DerivedData::FCacheReplayArchiveWriter::FCacheReplayArchiveWriter(const FCacheReplayArchiveWriter &)
```

Явное объявление · строки 559–559

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942009"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::operator =

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 560 · prototype

```
FCacheReplayArchiveWriter & UE::DerivedData::FCacheReplayArchiveWriter::operator =(const FCacheReplayArchiveWriter &)
```

Явное объявление · строки 560–560

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942010"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::SerializeBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 562 · prototype

```
void UE::DerivedData::FCacheReplayArchiveWriter::SerializeBatch(const FCbWriter & Batch)
```

[Разбор связанной реализации](symbols-0943.md#sym-942015)

<a id="sym-942011"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::WriteCompressedBinaryToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 565 · prototype

```
void UE::DerivedData::FCacheReplayArchiveWriter::WriteCompressedBinaryToArchive(const FSharedBuffer & RawBinary)
```

[Разбор связанной реализации](symbols-0943.md#sym-942016)

<a id="sym-942012"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::FlushCompressedBinaryToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 566 · prototype

```
void UE::DerivedData::FCacheReplayArchiveWriter::FlushCompressedBinaryToArchive()
```

[Разбор связанной реализации](symbols-0943.md#sym-942017)

<a id="sym-942013"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::FCacheReplayArchiveWriter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 574 · function

```
UE::DerivedData::FCacheReplayArchiveWriter::FCacheReplayArchiveWriter(TNotNull<TUniquePtr<FArchive>> InAr,uint64 InCompressionBlockSize)
```

AST · строки 574–582

```
575 Инициализирует — : Ar(MoveTemp(InAr))
577 Если (InCompressionBlockSize)
579   Записывает в RawBlock значение FUniqueBuffer::Alloc(InCompressionBlockSize)
580   Записывает в RawBlockTail значение RawBlock
```

<a id="sym-942014"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::~FCacheReplayArchiveWriter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 584 · function

```
UE::DerivedData::FCacheReplayArchiveWriter::~FCacheReplayArchiveWriter()
```

Передаёт управление FlushCompressedBinaryToArchive без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает FlushCompressedBinaryToArchive()
```

<a id="sym-942015"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::SerializeBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 589 · function

```
void UE::DerivedData::FCacheReplayArchiveWriter::SerializeBatch(const FCbWriter & Batch)
```

AST · строки 589–618

```
591 Объявляет — TUniqueLock Lock(Mutex);
593 Если (!RawBlock)
596   Вызывает Batch.Save(*Ar)
597   Завершает вызов без значения
600 Объявляет — const uint64 SaveSize = Batch.GetSaveSize();
601 Если (RawBlockTail.GetSize() < SaveSize)
604   Вызывает FlushCompressedBinaryToArchive()
607 Если (RawBlockTail.GetSize() < SaveSize)
610   Вызывает WriteCompressedBinaryToArchive(Batch.Save().AsObject().GetBuffer().ToShared())
612 Иначе
615   Вызывает Batch.Save(RawBlockTail.Left(SaveSize))
616   Обновляет RawBlockTail операцией += с SaveSize
```

<a id="sym-942016"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::WriteCompressedBinaryToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 620 · function

```
void UE::DerivedData::FCacheReplayArchiveWriter::WriteCompressedBinaryToArchive(const FSharedBuffer & RawBinary)
```

AST · строки 620–626

```
622 Объявляет — const FValue CompressedBinary = FValue::Compress(RawBinary, RawBlock.GetSize());
623 Объявляет — TCbWriter<64> BinaryWriter;
624 Вызывает BinaryWriter.AddBinary(CompressedBinary.GetData().GetCompressed())
625 Вызывает BinaryWriter.Save(*Ar)
```

<a id="sym-942017"></a>

## UE::DerivedData::FCacheReplayArchiveWriter::FlushCompressedBinaryToArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 628 · function

```
void UE::DerivedData::FCacheReplayArchiveWriter::FlushCompressedBinaryToArchive()
```

AST · строки 628–636

```
630 Объявляет — const FSharedBuffer RawBlockHead = FSharedBuffer::MakeView(RawBlock.GetView().LeftChop(RawBlockTail.GetSize()));
631 Если (RawBlockHead.GetSize() > 0)
633   Вызывает WriteCompressedBinaryToArchive(RawBlockHead)
634   Записывает в RawBlockTail значение RawBlock
```

<a id="sym-942018"></a>

## UE::DerivedData::CreateReplayArchiveWriter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 638 · function

```
TUniquePtr<ICacheReplayWriter> UE::DerivedData::CreateReplayArchiveWriter(TNotNull<TUniquePtr<FArchive>> Ar,uint64 CompressionBlockSize)
```

AST · строки 638–641

```
640 Возвращает MakeUnique<FCacheReplayArchiveWriter>(MoveTemp(Ar), CompressionBlockSize)
```

<a id="sym-942019"></a>

## UE::DerivedData::ReadReplayFromArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 645 · function

```
bool UE::DerivedData::ReadReplayFromArchive(ICacheReplayReader & Reader,FArchive & Ar,FUniqueBuffer & Scratch,ECbValidateMode ValidateMode)
```

AST с фрагментами · строки 645–741

```
647 Объявляет — const auto Alloc = [&Scratch](const uint64 Size) -> FMutableMemoryView { if (UNLIKELY(Scratch.GetSize() < Size)) { Scratch = FUniqueBuffer::Alloc(FMath::RoundUpToPowerOfTwo64(Size)); } return Scratch.GetView().Left(Size); };
657 Объявляет — FUniqueBuffer BlockScratch;
659 Объявляет — bool bOk = true;
660 Цикл — for (int64 Offset = Ar.Tell(); Offset < Ar.TotalSize(); Offset = Ar.Tell())
662   Объявляет — FCbFieldView Field = LoadAndValidateCompactBinaryView(Ar, Alloc, ValidateMode);
663   Если (!Field)
665     Вызывает UE_LOG(LogDerivedDataCache, Error, TEXT("Replay: Failed to load compact binary at offset %" INT64_FMT ". " "Archive is at offset %" INT64_FMT " and has total size %" INT64_FMT "."), Offset, Ar.Tell(), Ar.TotalSize())
669     Возвращает false
673   Если (Field.IsBinary())
675     Объявляет — FCompressedBuffer CompressedBuffer = FCompressedBuffer::FromCompressed(FSharedBuffer::MakeView(Field.AsBinaryView()));
676     Если (!CompressedBuffer)
678       Вызывает UE_LOG(LogDerivedDataCache, Warning, TEXT("Replay: Failed to load compressed buffer from binary field at offset %" INT64_FMT ". " "Archive is at offset %" INT64_FMT " and has total size %" INT64_FMT "."), Offset, Ar.Tell(), Ar.TotalSize())
682       Записывает в bOk значение false
683       Переходит к следующей итерации — continue;
686     Объявляет — const uint64 RawBlockSize = CompressedBuffer.GetRawSize();
687     Если (BlockScratch.GetSize() < RawBlockSize)
690       Объявляет — ECompressedBufferCompressor Compressor;
691       Объявляет — ECompressedBufferCompressionLevel CompressionLevel;
692       Объявляет — uint64 CompressionBlockSize = 0;
693       Операция — (void)CompressedBuffer.TryGetCompressParameters(Compressor, CompressionLevel, CompressionBlockSize)
694       Записывает в BlockScratch значение FUniqueBuffer::Alloc(FMath::Max(RawBlockSize, CompressionBlockSize))
697     Объявляет — const FMutableMemoryView RawBlockView = BlockScratch.GetView().Left(RawBlockSize);
698     Если (!CompressedBuffer.TryDecompressTo(RawBlockView))
700       Вызывает UE_LOG(LogDerivedDataCache, Warning, TEXT("Replay: Failed to decompress compressed buffer from binary field at offset %" INT64_FMT ". " "Archive is at offset %" INT64_FMT " and has total size %" INT64_FMT "."), Offset, Ar.Tell(), Ar.TotalSize())
704       Записывает в bOk значение false
705       Переходит к следующей итерации — continue;
708     Объявляет — const FIoHash RawBlockHash = FIoHash::HashBuffer(RawBlockView);
709     Если (RawBlockHash != CompressedBuffer.GetRawHash())
711       Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Replay: Failed to decompress compressed buffer from binary field at offset {FieldOffset}. " "Decompressed buffer has raw hash {ActualHash} when {ExpectedHash} was expected. " "Archive is at offset {ArchiveOffset} and has total size {ArchiveSize}.", Offset, RawBlockHash, CompressedBuffer.GetRawHash(), Ar.Tell(), Ar.TotalSize())
716       Записывает в bOk значение false
717       Переходит к следующей итерации — continue;
721     Объявляет — FMemoryReaderView InnerAr(RawBlockView);
722     Если (!ReadReplayFromArchive(Reader, InnerAr, Scratch, ECbValidateMode::None))
724       Записывает в bOk значение false
725       Переходит к следующей итерации — continue;
730   Если (Field.IsObject() && !Reader.SerializeBatch(Field.AsObjectView()))
732     Вызывает UE_LOG(LogDerivedDataCache, Warning, TEXT("Replay: Failed to load cache request from object field at offset %" INT64_FMT ". " "Archive is at offset %" INT64_FMT " and has total size %" INT64_FMT "."), Offset, Ar.Tell(), Ar.TotalSize())
736     Записывает в bOk значение false
737     Переходит к следующей итерации — continue;
740 Возвращает bOk
```

<a id="sym-942020"></a>

## UE::DerivedData::ReadReplayFromArchive::__anon388a29f30702

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 648 · function

```
FMutableMemoryView UE::DerivedData::ReadReplayFromArchive::__anon388a29f30702(const uint64 Size)
```

Лямбда AST · строки 648–654

```
647 Захват лямбды — [&Scratch]
649 Если (UNLIKELY(Scratch.GetSize() < Size))
651   Записывает в Scratch значение FUniqueBuffer::Alloc(FMath::RoundUpToPowerOfTwo64(Size))
653 Возвращает Scratch.GetView().Left(Size)
```

<a id="sym-942021"></a>

## UE::DerivedData::ReadReplayFromArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 743 · function

```
bool UE::DerivedData::ReadReplayFromArchive(ICacheReplayReader & Reader,FArchive & Ar)
```

AST · строки 743–748

```
746 Объявляет — FUniqueBuffer Scratch = FUniqueBuffer::Alloc(256 * 1024);
747 Возвращает ReadReplayFromArchive(Reader, Ar, Scratch, ECbValidateMode::Default)
```

<a id="sym-942022"></a>

## UE::DerivedData::ReadReplayFromFile

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 750 · function

```
bool UE::DerivedData::ReadReplayFromFile(ICacheReplayReader & Reader,const TCHAR * Path)
```

AST · строки 750–757

```
752 Если (TUniquePtr<FArchive> ReplayAr{IFileManager::Get().CreateFileReader(Path, FILEREAD_Silent)})
754   Возвращает ReadReplayFromArchive(Reader, *ReplayAr)
756 Возвращает false
```

<a id="sym-942023"></a>

## UE::DerivedData::FCacheReplayReader::FState::Read

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 766 · function

```
void UE::DerivedData::FCacheReplayReader::FState::Read(TConstArrayView<FCachePutRequest> Requests,TConstArrayView<FCachePutResponse> Responses,EPriority Priority)
```

AST · строки 766–776

```
769 Объявляет — TArray<FCacheGetRequest, TInlineAllocator<16>> GetRequests;
770 Вызывает GetRequests.Reserve(Requests.Num())
771 Перебор — for (const FCachePutRequest& Request : Requests)
773   Вызывает GetRequests.Add({Request.Name, Request.Record.GetKey(), Request.Policy, Request.UserData})
775 Вызывает DispatchRequests(MakeConstArrayView(GetRequests), ECacheMethod::Put, Priority)
```

<a id="sym-942024"></a>

## UE::DerivedData::FCacheReplayReader::FState::Read

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 778 · function

```
void UE::DerivedData::FCacheReplayReader::FState::Read(TConstArrayView<FCacheGetRequest> Requests,TConstArrayView<FCacheGetResponse> Responses,EPriority Priority)
```

Передаёт управление DispatchRequests с аргументами Requests, ECacheMethod::Get, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 778–781

```
780 Вызывает DispatchRequests(Requests, ECacheMethod::Get, Priority)
```

<a id="sym-942025"></a>

## UE::DerivedData::FCacheReplayReader::FState::Read

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 783 · function

```
void UE::DerivedData::FCacheReplayReader::FState::Read(TConstArrayView<FCachePutValueRequest> Requests,TConstArrayView<FCachePutValueResponse> Responses,EPriority Priority)
```

AST · строки 783–793

```
786 Объявляет — TArray<FCacheGetValueRequest, TInlineAllocator<16>> GetRequests;
787 Вызывает GetRequests.Reserve(Requests.Num())
788 Перебор — for (const FCachePutValueRequest& Request : Requests)
790   Вызывает GetRequests.Add({Request.Name, Request.Key, Request.Policy, Request.UserData})
792 Вызывает DispatchRequests(MakeConstArrayView(GetRequests), ECacheMethod::PutValue, Priority)
```

<a id="sym-942026"></a>

## UE::DerivedData::FCacheReplayReader::FState::Read

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 795 · function

```
void UE::DerivedData::FCacheReplayReader::FState::Read(TConstArrayView<FCacheGetValueRequest> Requests,TConstArrayView<FCacheGetValueResponse> Responses,EPriority Priority)
```

Передаёт управление DispatchRequests с аргументами Requests, ECacheMethod::GetValue, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает DispatchRequests(Requests, ECacheMethod::GetValue, Priority)
```

<a id="sym-942027"></a>

## UE::DerivedData::FCacheReplayReader::FState::Read

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 800 · function

```
void UE::DerivedData::FCacheReplayReader::FState::Read(TConstArrayView<FCacheGetChunkRequest> Requests,TConstArrayView<FCacheGetChunkResponse> Responses,EPriority Priority)
```

Передаёт управление DispatchRequests с аргументами Requests, ECacheMethod::GetChunks, Priority. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает DispatchRequests(Requests, ECacheMethod::GetChunks, Priority)
```

<a id="sym-942028"></a>

## UE::DerivedData::FCacheReplayReader::FState::SerializeBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 805 · prototype

```
bool UE::DerivedData::FCacheReplayReader::FState::SerializeBatch(FCbObjectView Batch)
```

[Разбор связанной реализации](symbols-0943.md#sym-942048)

<a id="sym-942029"></a>

## UE::DerivedData::FCacheReplayReader::FState::WaitForAsyncReads

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 807 · prototype

```
void UE::DerivedData::FCacheReplayReader::FState::WaitForAsyncReads()
```

[Разбор связанной реализации](symbols-0943.md#sym-942047)

<a id="sym-942030"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromFileAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 809 · prototype

```
void UE::DerivedData::FCacheReplayReader::FState::ReadFromFileAsync(const TCHAR * ReplayPath,ICacheStoreOwner & Owner,uint64 ScratchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-942031"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromFile

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 810 · prototype

```
bool UE::DerivedData::FCacheReplayReader::FState::ReadFromFile(const TCHAR * ReplayPath,uint64 ScratchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-942032"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 811 · prototype

```
bool UE::DerivedData::FCacheReplayReader::FState::ReadFromArchive(FArchive & ReplayAr,uint64 ScratchSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942061)

<a id="sym-942033"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromObject

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 812 · prototype

```
bool UE::DerivedData::FCacheReplayReader::FState::ReadFromObject(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-0943.md#sym-942062)

<a id="sym-942034"></a>

## UE::DerivedData::FCacheReplayReader::FState::uint8

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 814 · prototype

```
static_assert (==0) UE::DerivedData::FCacheReplayReader::FState::uint8(EPriority::Lowest)
```

Реализация для этой записи пока не установлена.

<a id="sym-942035"></a>

## UE::DerivedData::FCacheReplayReader::FState::uint8

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 815 · prototype

```
static_assert (==1) UE::DerivedData::FCacheReplayReader::FState::uint8(EPriority::Low)
```

Реализация для этой записи пока не установлена.

<a id="sym-942036"></a>

## UE::DerivedData::FCacheReplayReader::FState::uint8

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 816 · prototype

```
static_assert (==2) UE::DerivedData::FCacheReplayReader::FState::uint8(EPriority::Normal)
```

Реализация для этой записи пока не установлена.

<a id="sym-942037"></a>

## UE::DerivedData::FCacheReplayReader::FState::uint8

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 817 · prototype

```
static_assert (==3) UE::DerivedData::FCacheReplayReader::FState::uint8(EPriority::High)
```

Реализация для этой записи пока не установлена.

<a id="sym-942038"></a>

## UE::DerivedData::FCacheReplayReader::FState::uint8

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 818 · prototype

```
static_assert (==4) UE::DerivedData::FCacheReplayReader::FState::uint8(EPriority::Highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-942039"></a>

## UE::DerivedData::FCacheReplayReader::FState::uint8

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 819 · prototype

```
static_assert (==5) UE::DerivedData::FCacheReplayReader::FState::uint8(EPriority::Blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-942040"></a>

## UE::DerivedData::FCacheReplayReader::FState::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 838 · prototype

```
bool UE::DerivedData::FCacheReplayReader::FState::DispatchRequests(TConstArrayView<RequestType> Requests,ECacheMethod Method,EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942050)

<a id="sym-942041"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 840 · prototype

```
void UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform(FCacheGetRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942054)

<a id="sym-942042"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 841 · prototype

```
void UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform(FCacheGetValueRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942056)

<a id="sym-942043"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 842 · prototype

```
void UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform(FCacheGetChunkRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942057)

<a id="sym-942044"></a>

## UE::DerivedData::FCacheReplayReader::FState::FDispatchScope::FDispatchScope

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 855 · function

```
UE::DerivedData::FCacheReplayReader::FState::FDispatchScope::FDispatchScope(FState & InState)
```

AST · строки 855–863

```
856 Инициализирует — : State(InState)
858 Если (State.DispatchScope++ == 0)
860   Записывает в StartTime значение FPlatformTime::Seconds()
861   Записывает в StartDispatchCount значение State.DispatchCount
```

<a id="sym-942045"></a>

## UE::DerivedData::FCacheReplayReader::FState::FDispatchScope::~FDispatchScope

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 865 · function

```
UE::DerivedData::FCacheReplayReader::FState::FDispatchScope::~FDispatchScope()
```

AST · строки 865–872

```
867 Если (--State.DispatchScope == 0)
869   Вызывает UE_LOGF(LogDerivedDataCache, Display, "Replay: Dispatched %d requests in %.3lf seconds.", State.DispatchCount - StartDispatchCount, FPlatformTime::Seconds() - StartTime)
```

<a id="sym-942046"></a>

## UE::DerivedData::FCacheReplayReader::FState::~FState

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 880 · function

```
UE::DerivedData::FCacheReplayReader::FState::~FState()
```

Границы Ctags · строки 880–891

```
882 Вызывает WaitForAsyncReads()
884 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_RequestWait)
885 Вызывает Tasks::Wait(BlockingTasks)
887 Перебор — for (FRequestOwner& Owner : Owners)
889   Вызывает Owner.Wait()
```

<a id="sym-942047"></a>

## UE::DerivedData::FCacheReplayReader::FState::WaitForAsyncReads

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 893 · function

```
void UE::DerivedData::FCacheReplayReader::FState::WaitForAsyncReads()
```

Границы Ctags · строки 893–900

```
895 Если (ReadAsyncPipe.HasWork())
897   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_DispatchWait)
898   Вызывает ReadAsyncPipe.WaitUntilEmpty()
```

<a id="sym-942048"></a>

## UE::DerivedData::FCacheReplayReader::FState::SerializeBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 902 · function

```
bool UE::DerivedData::FCacheReplayReader::FState::SerializeBatch(FCbObjectView Batch)
```

Границы Ctags · строки 902–922

```
904 Если (UE_LOG_ACTIVE(LogDerivedDataCache, Verbose))
906   Объявляет — ECacheMethod Method;
907   Если (LoadFromCompactBinary(Batch[ANSITEXTVIEW("Method")], Method) && MethodFilter.IsMatch(Method) && Algo::AnyOf(Batch[ANSITEXTVIEW("Requests")], [this](FCbFieldView Request) { FCacheKey Key; return LoadFromCompactBinary(Request[ANSITEXTVIEW("Key")], Key) && KeyFilter.IsMatch(Key); }))
915     Объявляет — TStringBuilder<1024> Text;
916     Вызывает CompactBinaryToCompactJson(Batch, Text)
917     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Replay: %ls", *Text)
921 Возвращает ICacheReplayReader::SerializeBatch(Batch)
```

<a id="sym-942049"></a>

## UE::DerivedData::FCacheReplayReader::FState::SerializeBatch::__anon388a29f30802

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 910 · function

```
UE::DerivedData::FCacheReplayReader::FState::SerializeBatch::__anon388a29f30802(FCbFieldView Request)
```

Лямбда AST · строки 910–913

```
909 Захват лямбды — [this]
911 Объявляет — FCacheKey Key;
912 Возвращает LoadFromCompactBinary(Request[ANSITEXTVIEW("Key")], Key) && KeyFilter.IsMatch(Key)
```

<a id="sym-942050"></a>

## UE::DerivedData::FCacheReplayReader::FState::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 925 · function

```
bool UE::DerivedData::FCacheReplayReader::FState::DispatchRequests(const TConstArrayView<RequestType> Requests,const ECacheMethod Method,const EPriority Priority)
```

Границы Ctags · строки 925–968

```
927 Если (!MethodFilter.IsMatch(Method))
929   Возвращает true
932 Объявляет — TArray<RequestType, TInlineAllocator<16>> FilteredRequests;
933 Перебор — for (const RequestType& Request : Requests)
935   Если (KeyFilter.IsMatch(Request.Key))
937     Объявляет — RequestType& FilteredRequest = FilteredRequests.Emplace_GetRef(Request);
938     Вызывает ApplyPolicyTransform(FilteredRequest)
942 Если (!FilteredRequests.IsEmpty())
944   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_Dispatch)
946   Обновляет DispatchCount операцией += с FilteredRequests.Num()
948   Объявляет — FRequestOwner& Owner = Owners[uint8(Priority)];
949   Если (Owner.GetPriority() < EPriority::Blocking)
952     Объявляет — FRequestBarrier Barrier(Owner);
953     Вызывает Invoke(CacheStoreFunctionFor<RequestType>, TargetCache, FilteredRequests, Owner, [](TCacheResponseFor<RequestType>&&){})
955   Иначе
958     Вызывает BlockingTasks.Add(Tasks::Launch(TEXT("CacheReplayTask"), [this, Requests = MoveTemp(FilteredRequests)] { FRequestOwner BlockingOwner(EPriority::Blocking); Invoke(CacheStoreFunctionFor<RequestType>, TargetCache, Requests, BlockingOwner, [](TCacheResponseFor<RequestType>&&){}); BlockingOwner.Wait(); }))
967 Возвращает true
```

<a id="sym-942051"></a>

## UE::DerivedData::FCacheReplayReader::FState::DispatchRequests::__anon388a29f30902

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 953 · function

```
UE::DerivedData::FCacheReplayReader::FState::DispatchRequests::__anon388a29f30902(TCacheResponseFor<RequestType>&&)
```

Лямбда AST · строки 953–953

```
953 Захват лямбды — []
953 Пустое тело функции.
```

<a id="sym-942052"></a>

## UE::DerivedData::FCacheReplayReader::FState::DispatchRequests::__anon388a29f30a02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 959 · function

```
UE::DerivedData::FCacheReplayReader::FState::DispatchRequests::__anon388a29f30a02
```

Лямбда AST · строки 959–963

```
958 Захват лямбды — [this, Requests = MoveTemp(FilteredRequests)]
960 Объявляет — FRequestOwner BlockingOwner(EPriority::Blocking);
961 Вызывает Invoke(CacheStoreFunctionFor<RequestType>, TargetCache, Requests, BlockingOwner, [](TCacheResponseFor<RequestType>&&){})
962 Вызывает BlockingOwner.Wait()
```

<a id="sym-942053"></a>

## UE::DerivedData::FCacheReplayReader::FState::DispatchRequests::__anon388a29f30a02::__anon388a29f30b02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 961 · function

```
UE::DerivedData::FCacheReplayReader::FState::DispatchRequests::__anon388a29f30a02::__anon388a29f30b02(TCacheResponseFor<RequestType>&&)
```

Лямбда AST · строки 961–961

```
961 Захват лямбды — []
961 Пустое тело функции.
```

<a id="sym-942054"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 970 · function

```
void UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform(FCacheGetRequest & Request)
```

Границы Ctags · строки 970–978

```
972 Записывает в Request.Policy значение Request.Policy.Transform([this](ECachePolicy Policy) { EnumAddFlags(Policy, PolicyFlagsToAdd); EnumRemoveFlags(Policy, PolicyFlagsToRemove); return Policy; })
```

<a id="sym-942055"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform::__anon388a29f30c02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 973 · function

```
UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform::__anon388a29f30c02(ECachePolicy Policy)
```

Лямбда AST · строки 973–977

```
972 Захват лямбды — [this]
974 Вызывает EnumAddFlags(Policy, PolicyFlagsToAdd)
975 Вызывает EnumRemoveFlags(Policy, PolicyFlagsToRemove)
976 Возвращает Policy
```

<a id="sym-942056"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 980 · function

```
void UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform(FCacheGetValueRequest & Request)
```

Границы Ctags · строки 980–984

```
982 Вызывает EnumAddFlags(Request.Policy, PolicyFlagsToAdd)
983 Вызывает EnumRemoveFlags(Request.Policy, PolicyFlagsToRemove)
```

<a id="sym-942057"></a>

## UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 986 · function

```
void UE::DerivedData::FCacheReplayReader::FState::ApplyPolicyTransform(FCacheGetChunkRequest & Request)
```

Границы Ctags · строки 986–990

```
988 Вызывает EnumAddFlags(Request.Policy, PolicyFlagsToAdd)
989 Вызывает EnumRemoveFlags(Request.Policy, PolicyFlagsToRemove)
```

<a id="sym-942058"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromFileAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 992 · function

```
void UE::DerivedData::FCacheReplayReader::FState::ReadFromFileAsync(const TCHAR * const ReplayPath,ICacheStoreOwner & Owner,const uint64 ScratchSize)
```

Границы Ctags · строки 992–1001

```
994 Вызывает Owner.AddToAsyncTaskCounter(1)
995 Вызывает ReadAsyncPipe.Launch(TEXT("CacheReplayReadFromFileAsync"), [this, ReplayPath = FString(ReplayPath), &Owner, ScratchSize] { TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_ReadFromFileAsync); ReadFromFile(*ReplayPath, ScratchSize); Owner.AddToAsyncTaskCounter(-1); })
```

<a id="sym-942059"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromFileAsync::__anon388a29f30d02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 996 · function

```
UE::DerivedData::FCacheReplayReader::FState::ReadFromFileAsync::__anon388a29f30d02
```

Лямбда AST · строки 996–1000

```
995 Захват лямбды — [this, ReplayPath = FString(ReplayPath), &Owner, ScratchSize]
997 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_ReadFromFileAsync)
998 Вызывает ReadFromFile(*ReplayPath, ScratchSize)
999 Вызывает Owner.AddToAsyncTaskCounter(-1)
```

<a id="sym-942060"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromFile

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1003 · function

```
bool UE::DerivedData::FCacheReplayReader::FState::ReadFromFile(const TCHAR * const ReplayPath,const uint64 ScratchSize)
```

Границы Ctags · строки 1003–1007

```
1005 Объявляет — FDispatchScope Dispatch(*this);
1006 Возвращает ReadReplayFromFile(*this, ReplayPath)
```

<a id="sym-942061"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1009 · function

```
bool UE::DerivedData::FCacheReplayReader::FState::ReadFromArchive(FArchive & ReplayAr,const uint64 ScratchSize)
```

Границы Ctags · строки 1009–1013

```
1011 Объявляет — FDispatchScope Dispatch(*this);
1012 Возвращает ReadReplayFromArchive(*this, ReplayAr)
```

<a id="sym-942062"></a>

## UE::DerivedData::FCacheReplayReader::FState::ReadFromObject

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1015 · function

```
bool UE::DerivedData::FCacheReplayReader::FState::ReadFromObject(const FCbObjectView Object)
```

Границы Ctags · строки 1015–1019

```
1017 Объявляет — FDispatchScope Dispatch(*this);
1018 Возвращает SerializeBatch(Object)
```

<a id="sym-942063"></a>

## UE::DerivedData::FCacheReplayReader::FCacheReplayReader

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1021 · function

```
UE::DerivedData::FCacheReplayReader::FCacheReplayReader(ILegacyCacheStore * const TargetCache)
```

AST · строки 1021–1025

```
1022 Инициализирует — : State(MakePimpl<FState>())
1024 Записывает в State->TargetCache значение TargetCache
```

<a id="sym-942064"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromFileAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1027 · function

```
void UE::DerivedData::FCacheReplayReader::ReadFromFileAsync(const TCHAR * ReplayPath,ICacheStoreOwner & Owner,const uint64 ScratchSize)
```

Возвращает результат State->ReadFromFileAsync с аргументами ReplayPath, Owner, ScratchSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1030

```
1029 Возвращает State->ReadFromFileAsync(ReplayPath, Owner, ScratchSize)
```

<a id="sym-942065"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromFile

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1032 · function

```
bool UE::DerivedData::FCacheReplayReader::ReadFromFile(const TCHAR * ReplayPath,const uint64 ScratchSize)
```

AST · строки 1032–1037

```
1034 Вызывает State->WaitForAsyncReads()
1035 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_ReadFromFile)
1036 Возвращает State->ReadFromFile(ReplayPath, ScratchSize)
```

<a id="sym-942066"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromArchive

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1039 · function

```
bool UE::DerivedData::FCacheReplayReader::ReadFromArchive(FArchive & ReplayAr,const uint64 ScratchSize)
```

AST · строки 1039–1044

```
1041 Вызывает State->WaitForAsyncReads()
1042 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_ReadFromArchive)
1043 Возвращает State->ReadFromArchive(ReplayAr, ScratchSize)
```

<a id="sym-942067"></a>

## UE::DerivedData::FCacheReplayReader::ReadFromObject

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1046 · function

```
bool UE::DerivedData::FCacheReplayReader::ReadFromObject(const FCbObjectView Object)
```

AST · строки 1046–1051

```
1048 Вызывает State->WaitForAsyncReads()
1049 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReplayDDC_ReadFromObject)
1050 Возвращает State->ReadFromObject(Object)
```

<a id="sym-942068"></a>

## UE::DerivedData::FCacheReplayReader::WaitForAsyncReads

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1053 · function

```
void UE::DerivedData::FCacheReplayReader::WaitForAsyncReads()
```

Передаёт управление State->WaitForAsyncReads без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1053–1056

```
1055 Вызывает State->WaitForAsyncReads()
```

<a id="sym-942069"></a>

## UE::DerivedData::FCacheReplayReader::SetKeyFilter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1058 · function

```
void UE::DerivedData::FCacheReplayReader::SetKeyFilter(FCacheKeyFilter KeyFilter)
```

AST · строки 1058–1061

```
1060 Записывает в State->KeyFilter значение MoveTemp(KeyFilter)
```

<a id="sym-942070"></a>

## UE::DerivedData::FCacheReplayReader::SetMethodFilter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1063 · function

```
void UE::DerivedData::FCacheReplayReader::SetMethodFilter(FCacheMethodFilter MethodFilter)
```

AST · строки 1063–1066

```
1065 Записывает в State->MethodFilter значение MoveTemp(MethodFilter)
```

<a id="sym-942071"></a>

## UE::DerivedData::FCacheReplayReader::SetPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1068 · function

```
void UE::DerivedData::FCacheReplayReader::SetPolicyTransform(ECachePolicy AddFlags,ECachePolicy RemoveFlags)
```

AST · строки 1068–1072

```
1070 Записывает в State->PolicyFlagsToAdd значение AddFlags
1071 Записывает в State->PolicyFlagsToRemove значение RemoveFlags
```

<a id="sym-942072"></a>

## UE::DerivedData::FCacheReplayReader::SetPriorityOverride

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1074 · function

```
void UE::DerivedData::FCacheReplayReader::SetPriorityOverride(EPriority Priority)
```

AST · строки 1074–1080

```
1076 Перебор — for (FRequestOwner& Owner : State->Owners)
1078   Вызывает Owner.SetPriority(Priority)
```

<a id="sym-942073"></a>

## UE::DerivedData::ParseReplayMethodFilter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1084 · function

```
FCacheMethodFilter UE::DerivedData::ParseReplayMethodFilter(const TCHAR * const CommandLine)
```

AST · строки 1084–1093

```
1086 Объявляет — FCacheMethodFilter MethodFilter;
1087 Объявляет — FString MethodNames;
1088 Если (FParse::Value(CommandLine, TEXT("-DDC-ReplayMethods="), MethodNames))
1090   Записывает в MethodFilter значение FCacheMethodFilter::Parse(MethodNames)
1092 Возвращает MethodFilter
```

<a id="sym-942074"></a>

## UE::DerivedData::ParseReplayKeyFilter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1095 · function

```
FCacheKeyFilter UE::DerivedData::ParseReplayKeyFilter(const TCHAR * const CommandLine)
```

AST · строки 1095–1123

```
1097 Объявляет — const bool bDefaultMatch = String::FindFirst(CommandLine, TEXT("-DDC-ReplayTypes="), ESearchCase::IgnoreCase) == INDEX_NONE && String::FindFirst(CommandLine, TEXT("-DDC-ReplayKeys="), ESearchCase::IgnoreCase) == INDEX_NONE;
1100 Объявляет — float DefaultRate = bDefaultMatch ? 100.0f : 0.0f;
1101 Вызывает FParse::Value(CommandLine, TEXT("-DDC-ReplayRate="), DefaultRate)
1103 Объявляет — FCacheKeyFilter KeyFilter = FCacheKeyFilter::Parse(CommandLine, TEXT("-DDC-ReplayTypes="), TEXT("-DDC-ReplayKeys="), DefaultRate);
1105 Объявляет — uint32 Salt;
1106 Если (FParse::Value(CommandLine, TEXT("-DDC-ReplaySalt="), Salt))
1108   Если (Salt == 0)
1110     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Replay: Ignoring salt of 0. The salt must be a positive integer.")
1113   Иначе
1115     Вызывает KeyFilter.SetSalt(Salt)
1119 Вызывает UE_CLOGF(KeyFilter.RequiresSalt(), LogDerivedDataCache, Display, "Replay: Using salt -DDC-ReplaySalt=%u to filter cache keys to replay.", KeyFilter.GetSalt())
1122 Возвращает KeyFilter
```

<a id="sym-942075"></a>

## UE::DerivedData::ParseReplayPolicyTransform

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1125 · function

```
void UE::DerivedData::ParseReplayPolicyTransform(const TCHAR * const CommandLine,FCacheReplayReader & Reader)
```

AST · строки 1125–1142

```
1127 Объявляет — ECachePolicy FlagsToAdd = ECachePolicy::None;
1128 Объявляет — FString FlagNamesToAdd;
1129 Если (FParse::Value(CommandLine, TEXT("-DDC-ReplayLoadAddPolicy="), FlagNamesToAdd))
1131   Вызывает TryLexFromString(FlagsToAdd, FlagNamesToAdd)
1134 Объявляет — ECachePolicy FlagsToRemove = ECachePolicy::None;
1135 Объявляет — FString FlagNamesToRemove;
1136 Если (FParse::Value(CommandLine, TEXT("-DDC-ReplayLoadRemovePolicy="), FlagNamesToRemove))
1138   Вызывает TryLexFromString(FlagsToRemove, FlagNamesToRemove)
1141 Вызывает Reader.SetPolicyTransform(FlagsToAdd, FlagsToRemove)
```

<a id="sym-942076"></a>

## UE::DerivedData::TryCreateCacheStoreReplay

Source/Developer/DerivedDataCache/Private/DerivedDataCacheReplay.cpp, строка 1146 · function

```
ILegacyCacheStore * UE::DerivedData::TryCreateCacheStoreReplay(ILegacyCacheStore * InnerCache,ICacheStoreOwner & Owner)
```

AST · строки 1146–1211

```
1148 Объявляет — const TCHAR* const CommandLine = FCommandLine::Get();
1149 Объявляет — const bool bHasReplayLoad = String::FindFirst(CommandLine, TEXT("-DDC-ReplayLoad=")) != INDEX_NONE;
1151 Объявляет — FString ReplaySavePath;
1152 Если (!FParse::Value(CommandLine, TEXT("-DDC-ReplaySave="), ReplaySavePath) && !bHasReplayLoad)
1154   Возвращает nullptr
1157 Объявляет — ILegacyCacheStore* ReplayTarget = InnerCache;
1158 Объявляет — FCacheStoreReplay* ReplayStore = nullptr;
1160 Объявляет — const FCacheKeyFilter KeyFilter = ParseReplayKeyFilter(CommandLine);
1161 Объявляет — const FCacheMethodFilter MethodFilter = ParseReplayMethodFilter(CommandLine);
1163 Если (!ReplaySavePath.IsEmpty())
1166   Объявляет — const uint64 BlockSize = FParse::Param(CommandLine, TEXT("DDC-ReplayNoCompress")) ? 0 : GCacheReplayCompressionBlockSize;
1167   Записывает в ReplayTarget значение ReplayStore = new FCacheStoreReplay(InnerCache, KeyFilter, MethodFilter, MoveTemp(ReplaySavePath), BlockSize)
1169 Иначе
1172   Записывает в ReplayStore значение new FCacheStoreReplay(InnerCache, {}, {}, {}, {})
1176 Если (bHasReplayLoad)
1178   Объявляет — FCacheReplayReader Reader(ReplayTarget);
1179   Вызывает Reader.SetKeyFilter(KeyFilter)
1180   Вызывает Reader.SetMethodFilter(MethodFilter)
1181   Вызывает ParseReplayPolicyTransform(CommandLine, Reader)
1183   Объявляет — EPriority ReplayLoadPriority = EPriority::Lowest;
1184   Объявляет — FString ReplayLoadPriorityName;
1185   Если (FParse::Value(CommandLine, TEXT("-DDC-ReplayLoadPriority="), ReplayLoadPriorityName) && TryLexFromString(ReplayLoadPriority, ReplayLoadPriorityName))
1188     Вызывает Reader.SetPriorityOverride(ReplayLoadPriority)
1191   Объявляет — const TCHAR* Tokens = CommandLine;
1192   Цикл — for (FString Token; FParse::Token(Tokens, Token, /*UseEscape*/ false);)
1194     Объявляет — FString ReplayLoadPath;
1195     Если (FParse::Value(*Token, TEXT("-DDC-ReplayLoad="), ReplayLoadPath))
1197       Вызывает UE_LOGF(LogDerivedDataCache, Display, "Replay: Loading cache replay from '%ls'", *ReplayLoadPath)
1198       Вызывает Reader.ReadFromFileAsync(*ReplayLoadPath, Owner)
1202   Если (FParse::Param(CommandLine, TEXT("DDC-ReplayLoadSync")))
1204     Вызывает Reader.WaitForAsyncReads()
1207   Вызывает ReplayStore->SetReader(MoveTemp(Reader))
1210 Возвращает ReplayStore
```

<a id="sym-942077"></a>

## UE::DerivedData::FRequestCounter::AddRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 11 · function

```
void UE::DerivedData::FRequestCounter::AddRequest(const ERequestType Type,const ERequestOp Op,const EStatus Status)
```

AST · строки 11–44

```
13 Выбор ветви — switch (Type)
15   Ветка ERequestType::Record
16     Выбор ветви — switch (Op)
18       Ветка ERequestOp::Put
19         Операция — ++(Status == EStatus::Ok ? PutRecord.Hits : PutRecord.Misses)
20         Выходит из ближайшего цикла или switch — break;
21       Ветка ERequestOp::Get
22         Операция — ++(Status == EStatus::Ok ? GetRecord.Hits : GetRecord.Misses)
23         Выходит из ближайшего цикла или switch — break;
24       Ветка ERequestOp::GetChunk
25         Операция — ++(Status == EStatus::Ok ? GetRecordChunk.Hits : GetRecordChunk.Misses)
26         Выходит из ближайшего цикла или switch — break;
28     Выходит из ближайшего цикла или switch — break;
29   Ветка ERequestType::Value
30     Выбор ветви — switch (Op)
32       Ветка ERequestOp::Put
33         Операция — ++(Status == EStatus::Ok ? PutValue.Hits : PutValue.Misses)
34         Выходит из ближайшего цикла или switch — break;
35       Ветка ERequestOp::Get
36         Операция — ++(Status == EStatus::Ok ? GetValue.Hits : GetValue.Misses)
37         Выходит из ближайшего цикла или switch — break;
38       Ветка ERequestOp::GetChunk
39         Операция — ++(Status == EStatus::Ok ? GetValueChunk.Hits : GetValueChunk.Misses)
40         Выходит из ближайшего цикла или switch — break;
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-942078"></a>

## UE::DerivedData::FTimeAveragedStat::Add

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 48 · function

```
void UE::DerivedData::FTimeAveragedStat::Add(FMonotonicTimePoint StartTime,FMonotonicTimePoint EndTime,double Value)
```

AST · строки 48–117

```
50 Вызывает checkf(StartTime <= EndTime, TEXT("StartTime %.3f is later than EndTime %.3f."), StartTime.ToSeconds(), EndTime.ToSeconds())
52 Объявляет — TUniqueLock Lock(Mutex);
54 Если (EndTime <= LastTime - Period)
57   Завершает вызов без значения
59 Иначе
62   Объявляет — const int32 Index = Algo::LowerBoundBy(EndValues, EndTime, &FValue::Time);
63   Вызывает EndValues.Insert({EndTime, Value}, Index)
66 Если (StartTime < LastTime)
69   Обновляет AccumulatedValue операцией += с Value
70   Операция — ++AccumulatedValueCount
72 Иначе
75   Объявляет — const int32 Index = Algo::LowerBoundBy(StartValues, StartTime, &FValue::Time);
76   Вызывает StartValues.Insert({StartTime, Value}, Index)
79 Объявляет — const int32 Count = ActiveRanges.Num();
80 Объявляет — const int32 StartIndex = Algo::LowerBoundBy(ActiveRanges, StartTime, &FRange::EndTime);
81 Если (StartIndex == Count)
84   Вызывает ActiveRanges.Add({StartTime, EndTime})
86 Иначе
88   Объявляет — FRange& StartRange = ActiveRanges[StartIndex];
89   Если (EndTime < StartRange.StartTime)
92     Вызывает ActiveRanges.Insert({StartTime, EndTime}, StartIndex)
94   Иначе
94     Если (StartTime != EndTime)
97       Записывает в StartRange.StartTime значение FMath::Min(StartTime, StartRange.StartTime)
100       Объявляет — const int32 EndIndex = Algo::LowerBoundBy(ActiveRanges, EndTime, &FRange::StartTime) - 1;
101       Записывает в StartRange.EndTime значение FMath::Max(EndTime, ActiveRanges[EndIndex].EndTime)
104       Вызывает ActiveRanges.RemoveAt(StartIndex + 1, EndIndex - StartIndex, EAllowShrinking::No)
109 Если (LastTime + Period < EndTime)
111   Вызывает Update(EndTime)
113 Иначе
115   Записывает в bUpdatePending значение true
```

<a id="sym-942079"></a>

## UE::DerivedData::FTimeAveragedStat::GetRate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 119 · function

```
double UE::DerivedData::FTimeAveragedStat::GetRate(FMonotonicTimePoint Time)
```

AST · строки 119–127

```
121 Объявляет — TUniqueLock Lock(Mutex);
122 Если (LastTime < Time || bUpdatePending)
124   Вызывает Update(FMath::Max(LastTime, Time))
126 Возвращает AverageRate
```

<a id="sym-942080"></a>

## UE::DerivedData::FTimeAveragedStat::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 129 · function

```
double UE::DerivedData::FTimeAveragedStat::GetValue(FMonotonicTimePoint Time)
```

AST · строки 129–137

```
131 Объявляет — TUniqueLock Lock(Mutex);
132 Если (LastTime < Time || bUpdatePending)
134   Вызывает Update(FMath::Max(LastTime, Time))
136 Возвращает AverageValue
```

<a id="sym-942081"></a>

## UE::DerivedData::FTimeAveragedStat::Update

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 139 · function

```
void UE::DerivedData::FTimeAveragedStat::Update(FMonotonicTimePoint Time)
```

AST · строки 139–205

```
141 Записывает в bUpdatePending значение false
142 Записывает в LastTime значение Time
144 Объявляет — const FMonotonicTimePoint StartTime = Time - Period;
145 Объявляет — const FMonotonicTimePoint EndTime = Time;
152 Объявляет — int32 StartCount = 0;
153 Перебор — for (const FValue& Value : StartValues)
155   Если (EndTime < Value.Time)
157     Выходит из ближайшего цикла или switch — break;
159   Обновляет AccumulatedValue операцией += с Value.Value
160   Операция — ++AccumulatedValueCount
161   Операция — ++StartCount
163 Вызывает StartValues.RemoveAt(0, StartCount, EAllowShrinking::No)
166 Объявляет — int32 EndCount = 0;
167 Перебор — for (const FValue& Value : EndValues)
169   Если (StartTime < Value.Time)
171     Выходит из ближайшего цикла или switch — break;
173   Обновляет AccumulatedValue операцией -= с Value.Value
174   Операция — --AccumulatedValueCount
175   Операция — ++EndCount
177 Вызывает EndValues.RemoveAt(0, EndCount, EAllowShrinking::No)
180 Объявляет — int32 RangeCount = 0;
181 Перебор — for (const FRange& Range : ActiveRanges)
183   Если (StartTime < Range.EndTime)
185     Выходит из ближайшего цикла или switch — break;
187   Операция — ++RangeCount
189 Вызывает ActiveRanges.RemoveAt(0, RangeCount, EAllowShrinking::No)
192 Объявляет — FMonotonicTimeSpan ActiveTime;
193 Перебор — for (const FRange& Range : ActiveRanges)
195   Объявляет — const FMonotonicTimePoint RangeStart = FMath::Max(Range.StartTime, StartTime);
196   Объявляет — const FMonotonicTimePoint RangeEnd = FMath::Min(Range.EndTime, EndTime);
197   Обновляет ActiveTime операцией += с RangeEnd - RangeStart
200 Если (AccumulatedValueCount)
202   Записывает в AverageRate значение !ActiveTime.IsZero() ? AccumulatedValue / ActiveTime.ToSeconds() : 0.0
203   Записывает в AverageValue значение AccumulatedValue / AccumulatedValueCount
```

<a id="sym-942082"></a>

## UE::DerivedData::FCacheStoreStats::FCacheStoreStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 209 · function

```
UE::DerivedData::FCacheStoreStats::FCacheStoreStats(FCacheStats & InCacheStats,ECacheStoreFlags InFlags,FStringView InType,FStringView InName,FStringView InPath)
```

AST · строки 209–220

```
210 Инициализирует — : Type(InType) , Name(InName) , Path(InPath) , Flags(InFlags) , CacheStats(InCacheStats)
216 Объявляет — const FMonotonicTimeSpan Period = FMonotonicTimeSpan::FromSeconds(60.0);
217 Вызывает AverageLatency.SetPeriod(Period)
218 Вызывает AveragePhysicalReadSize.SetPeriod(Period)
219 Вызывает AveragePhysicalWriteSize.SetPeriod(Period)
```

<a id="sym-942083"></a>

## UE::DerivedData::FCacheStoreStats::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 222 · function

```
void UE::DerivedData::FCacheStoreStats::SetFlags(ECacheStoreFlags InFlags)
```

AST · строки 222–226

```
224 Объявляет — TUniqueLock Lock(Mutex);
225 Записывает в Flags значение InFlags
```

<a id="sym-942084"></a>

## UE::DerivedData::FCacheStoreStats::SetStatus

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 228 · function

```
void UE::DerivedData::FCacheStoreStats::SetStatus(ECacheStoreStatusCode InStatusCode,const FText & InStatus)
```

AST · строки 228–233

```
230 Объявляет — TUniqueLock Lock(Mutex);
231 Записывает в Status значение InStatus
232 Записывает в StatusCode значение InStatusCode
```

<a id="sym-942085"></a>

## UE::DerivedData::FCacheStoreStats::SetAttribute

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 235 · function

```
void UE::DerivedData::FCacheStoreStats::SetAttribute(FStringView Key,FStringView Value)
```

AST · строки 235–239

```
237 Объявляет — TUniqueLock Lock(Mutex);
238 Вызывает Attributes.Emplace(Key, Value)
```

<a id="sym-942086"></a>

## UE::DerivedData::FCacheStoreStats::AddRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 241 · function

```
void UE::DerivedData::FCacheStoreStats::AddRequest(const FCacheStoreRequestStats & Stats)
```

AST · строки 241–324

```
243 Вызывает checkf(Stats.Bucket.IsValid(), TEXT("Stats for request '%s' did not set a bucket."), *Stats.Name)
245 Ветка препроцессора — #if ENABLE_COOK_STATS
246   Операция — using FCallStats = FCookStats::CallStats;
247   Операция — using EHitOrMiss = FCallStats::EHitOrMiss;
248   Операция — using EStatType = FCallStats::EStatType;
250   Объявляет — const EHitOrMiss HitOrMiss = Stats.Status == EStatus::Ok ? EHitOrMiss::Hit : EHitOrMiss::Miss;
251   Объявляет — const bool bIsCanceled = Stats.Status == EStatus::Canceled;
252   Объявляет — const bool bIsGet = Stats.Op != ECacheStoreRequestOp::Put;
253   Объявляет — const bool bIsInGameThread = IsInGameThread();
260 Объявляет — FCacheBucketStats& BucketStats = CacheStats.GetBucket(Stats.Bucket);
261 Объявляет — TUniqueLock Lock(BucketStats.Mutex);
263 Обновляет BucketStats.PhysicalReadSize операцией += с Stats.PhysicalReadSize
264 Обновляет BucketStats.PhysicalWriteSize операцией += с Stats.PhysicalWriteSize
265 Обновляет BucketStats.MainThreadTime операцией += с Stats.MainThreadTime
266 Обновляет BucketStats.OtherThreadTime операцией += с Stats.OtherThreadTime
268 Ветка препроцессора — #if ENABLE_COOK_STATS
271   Если (!bIsCanceled)
273     Объявляет — FCallStats& CallStats = bIsGet ? BucketStats.GetStats : BucketStats.PutStats;
274     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Cycles, int64(Stats.MainThreadTime.ToSeconds() / FPlatformTime::GetSecondsPerCycle64()), /*bIsInGameThread*/ true)
275     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Cycles, int64(Stats.OtherThreadTime.ToSeconds() / FPlatformTime::GetSecondsPerCycle64()), /*bIsInGameThread*/ false)
276     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Bytes, bIsGet ? Stats.PhysicalReadSize : Stats.PhysicalWriteSize, bIsInGameThread)
281 Объявляет — TUniqueLock Lock(Mutex);
283 Обновляет LogicalReadSize операцией += с Stats.LogicalReadSize
284 Обновляет LogicalWriteSize операцией += с Stats.LogicalWriteSize
285 Обновляет PhysicalReadSize операцией += с Stats.PhysicalReadSize
286 Обновляет PhysicalWriteSize операцией += с Stats.PhysicalWriteSize
288 Обновляет MainThreadTime операцией += с Stats.MainThreadTime
289 Обновляет OtherThreadTime операцией += с Stats.OtherThreadTime
291 Вызывает RequestCount.AddRequest(Stats.Type, Stats.Op, Stats.Status)
293 Если (!Stats.Latency.IsInfinity())
295   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Adding request latency of %.2fms from %ls on %ls with status %ls", *Name, Stats.Latency.ToMilliseconds(), LexToString(Stats.Op), LexToString(Stats.Type), *WriteToString<32>(Stats.Status))
297   Вызывает AverageLatency.Add(Stats.StartTime, Stats.EndTime, Stats.Latency.ToSeconds())
300 Если (Stats.PhysicalReadSize && !Stats.LogicalWriteSize)
303   Вызывает AveragePhysicalReadSize.Add(Stats.StartTime, Stats.EndTime, double(Stats.PhysicalReadSize))
306 Если (Stats.PhysicalWriteSize && !Stats.LogicalReadSize)
309   Вызывает AveragePhysicalWriteSize.Add(Stats.StartTime, Stats.EndTime, double(Stats.PhysicalWriteSize))
312 Ветка препроцессора — #if ENABLE_COOK_STATS
315   Если (!bIsCanceled)
317     Объявляет — FCookStats::CallStats& CallStats = bIsGet ? GetStats : PutStats;
318     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Counter, 1, bIsInGameThread)
319     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Cycles, int64(Stats.MainThreadTime.ToSeconds() / FPlatformTime::GetSecondsPerCycle64()), /*bIsInGameThread*/ true)
320     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Cycles, int64(Stats.OtherThreadTime.ToSeconds() / FPlatformTime::GetSecondsPerCycle64()), /*bIsInGameThread*/ false)
321     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Bytes, bIsGet ? Stats.PhysicalReadSize : Stats.PhysicalWriteSize, bIsInGameThread)
```

<a id="sym-942087"></a>

## UE::DerivedData::FCacheStoreStats::AddLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 326 · function

```
void UE::DerivedData::FCacheStoreStats::AddLatency(FMonotonicTimePoint StartTime,FMonotonicTimePoint EndTime,FMonotonicTimeSpan Latency)
```

AST · строки 326–334

```
328 Если (!Latency.IsInfinity())
330   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Adding non-request latency of %.2fms", *Name, Latency.ToMilliseconds())
332   Вызывает AverageLatency.Add(StartTime, EndTime, Latency.ToSeconds())
```

<a id="sym-942088"></a>

## UE::DerivedData::FCacheStoreStats::GetAverageLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 336 · function

```
double UE::DerivedData::FCacheStoreStats::GetAverageLatency()
```

AST · строки 336–340

```
338 Объявляет — TUniqueLock Lock(Mutex);
339 Возвращает AverageLatency.GetValue(FMonotonicTimePoint::Now())
```

<a id="sym-942089"></a>

## UE::DerivedData::FCacheStoreStats::SetTotalPhysicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 342 · function

```
void UE::DerivedData::FCacheStoreStats::SetTotalPhysicalSize(uint64 InTotalPhysicalSize)
```

AST · строки 342–346

```
344 Объявляет — TUniqueLock Lock(Mutex);
345 Записывает в TotalPhysicalSize значение InTotalPhysicalSize
```

<a id="sym-942090"></a>

## UE::DerivedData::FCacheStats::GetBucket

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.cpp, строка 350 · function

```
FCacheBucketStats & UE::DerivedData::FCacheStats::GetBucket(FCacheBucket Bucket)
```

Границы Ctags · строки 350–361

```
352 Объявляет — TUniqueLock Lock(Mutex);
353 Объявляет — const int32 Index = Algo::LowerBoundBy(BucketStats, Bucket, &FCacheBucketStats::Bucket);
354 Если (!BucketStats.IsValidIndex(Index) || BucketStats[Index]->Bucket != Bucket)
356   Объявляет — FCacheBucketStats* Stats = new FCacheBucketStats;
357   Записывает в Stats->Bucket значение Bucket
358   Вызывает BucketStats.EmplaceAt(Index, Stats)
360 Возвращает *BucketStats[Index]
```

<a id="sym-942091"></a>

## UE::DerivedData::FRequestCounter::AddRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 31 · prototype

```
void UE::DerivedData::FRequestCounter::AddRequest(ERequestType Type,ERequestOp Op,EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942077)

<a id="sym-942092"></a>

## UE::DerivedData::FRequestCounter::Puts

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 33 · function

```
uint64 UE::DerivedData::FRequestCounter::Puts() const
```

AST · строки 33–33

```
33 Возвращает PutHits() + PutMisses()
```

<a id="sym-942093"></a>

## UE::DerivedData::FRequestCounter::PutHits

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 34 · function

```
uint64 UE::DerivedData::FRequestCounter::PutHits() const
```

AST · строки 34–34

```
34 Возвращает PutRecord.Hits + PutValue.Hits
```

<a id="sym-942094"></a>

## UE::DerivedData::FRequestCounter::PutMisses

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 35 · function

```
uint64 UE::DerivedData::FRequestCounter::PutMisses() const
```

AST · строки 35–35

```
35 Возвращает PutRecord.Misses + PutValue.Misses
```

<a id="sym-942095"></a>

## UE::DerivedData::FRequestCounter::Gets

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 37 · function

```
uint64 UE::DerivedData::FRequestCounter::Gets() const
```

AST · строки 37–37

```
37 Возвращает GetHits() + GetMisses()
```

<a id="sym-942096"></a>

## UE::DerivedData::FRequestCounter::GetHits

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 38 · function

```
uint64 UE::DerivedData::FRequestCounter::GetHits() const
```

AST · строки 38–38

```
38 Возвращает GetRecord.Hits + GetValue.Hits + GetRecordChunk.Hits + GetValueChunk.Hits
```

<a id="sym-942097"></a>

## UE::DerivedData::FRequestCounter::GetMisses

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 39 · function

```
uint64 UE::DerivedData::FRequestCounter::GetMisses() const
```

AST · строки 39–39

```
39 Возвращает GetRecord.Misses + GetValue.Misses + GetRecordChunk.Misses + GetValueChunk.Misses
```

<a id="sym-942098"></a>

## UE::DerivedData::FRequestCounter::Total

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 41 · function

```
uint64 UE::DerivedData::FRequestCounter::Total() const
```

AST · строки 41–41

```
41 Возвращает Puts() + Gets()
```

<a id="sym-942099"></a>

## UE::DerivedData::FRequestCounter::TotalHits

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 42 · function

```
uint64 UE::DerivedData::FRequestCounter::TotalHits() const
```

AST · строки 42–42

```
42 Возвращает PutHits() + GetHits()
```

<a id="sym-942100"></a>

## UE::DerivedData::FRequestCounter::TotalMisses

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 43 · function

```
uint64 UE::DerivedData::FRequestCounter::TotalMisses() const
```

AST · строки 43–43

```
43 Возвращает PutMisses() + GetMisses()
```

<a id="sym-942101"></a>

## UE::DerivedData::FTimeAveragedStat::SetPeriod

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 57 · function

```
void UE::DerivedData::FTimeAveragedStat::SetPeriod(FMonotonicTimeSpan NewPeriod)
```

Выполняет присваивание Period из NewPeriod. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в Period значение NewPeriod
```

<a id="sym-942102"></a>

## UE::DerivedData::FTimeAveragedStat::Add

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 59 · prototype

```
void UE::DerivedData::FTimeAveragedStat::Add(FMonotonicTimePoint StartTime,FMonotonicTimePoint EndTime,double Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942078)

<a id="sym-942103"></a>

## UE::DerivedData::FTimeAveragedStat::GetRate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 62 · prototype

```
double UE::DerivedData::FTimeAveragedStat::GetRate(FMonotonicTimePoint Time)
```

[Разбор связанной реализации](symbols-0943.md#sym-942079)

Комментарий исходника

```
Calculate and return the average rate at the time. Time must be monotonically increasing.
```

<a id="sym-942104"></a>

## UE::DerivedData::FTimeAveragedStat::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 65 · prototype

```
double UE::DerivedData::FTimeAveragedStat::GetValue(FMonotonicTimePoint Time)
```

[Разбор связанной реализации](symbols-0943.md#sym-942080)

Комментарий исходника

```
Calculate and return the average value at the time. Time must be monotonically increasing.
```

<a id="sym-942105"></a>

## UE::DerivedData::FTimeAveragedStat::Update

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 68 · prototype

```
void UE::DerivedData::FTimeAveragedStat::Update(FMonotonicTimePoint Time)
```

[Разбор связанной реализации](symbols-0943.md#sym-942081)

<a id="sym-942106"></a>

## UE::DerivedData::FCacheStoreStats::FCacheStoreStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 139 · prototype

```
UE::DerivedData::FCacheStoreStats::FCacheStoreStats(FCacheStats & CacheStats,ECacheStoreFlags Flags,FStringView Type,FStringView Name,FStringView Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942082)

<a id="sym-942107"></a>

## UE::DerivedData::FCacheStoreStats::GetType

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 180 · function

```
FStringView UE::DerivedData::FCacheStoreStats::GetType() const
```

AST · строки 180–180

```
180 Возвращает Type
```

<a id="sym-942108"></a>

## UE::DerivedData::FCacheStoreStats::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 181 · function

```
FStringView UE::DerivedData::FCacheStoreStats::GetName() const
```

AST · строки 181–181

```
181 Возвращает Name
```

<a id="sym-942109"></a>

## UE::DerivedData::FCacheStoreStats::GetPath

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 182 · function

```
FStringView UE::DerivedData::FCacheStoreStats::GetPath() const
```

AST · строки 182–182

```
182 Возвращает Path
```

<a id="sym-942110"></a>

## UE::DerivedData::FCacheStoreStats::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 183 · prototype

```
void UE::DerivedData::FCacheStoreStats::SetFlags(ECacheStoreFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942083)

<a id="sym-942111"></a>

## UE::DerivedData::FCacheStoreStats::SetStatus

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 184 · prototype

```
void UE::DerivedData::FCacheStoreStats::SetStatus(ECacheStoreStatusCode StatusCode,const FText & Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942084)

<a id="sym-942112"></a>

## UE::DerivedData::FCacheStoreStats::SetAttribute

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 185 · prototype

```
void UE::DerivedData::FCacheStoreStats::SetAttribute(FStringView Key,FStringView Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942085)

<a id="sym-942113"></a>

## UE::DerivedData::FCacheStoreStats::AddRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 186 · prototype

```
void UE::DerivedData::FCacheStoreStats::AddRequest(const FCacheStoreRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942086)

<a id="sym-942114"></a>

## UE::DerivedData::FCacheStoreStats::AddLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 187 · prototype

```
void UE::DerivedData::FCacheStoreStats::AddLatency(FMonotonicTimePoint StartTime,FMonotonicTimePoint EndTime,FMonotonicTimeSpan Latency)
```

[Разбор связанной реализации](symbols-0943.md#sym-942087)

<a id="sym-942115"></a>

## UE::DerivedData::FCacheStoreStats::GetAverageLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 188 · prototype

```
double UE::DerivedData::FCacheStoreStats::GetAverageLatency()
```

[Разбор связанной реализации](symbols-0943.md#sym-942088)

<a id="sym-942116"></a>

## UE::DerivedData::FCacheStoreStats::SetTotalPhysicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 189 · prototype

```
void UE::DerivedData::FCacheStoreStats::SetTotalPhysicalSize(uint64 TotalPhysicalSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942089)

<a id="sym-942117"></a>

## UE::DerivedData::FCacheStats::GetBucket

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStats.h, строка 199 · prototype

```
FCacheBucketStats & UE::DerivedData::FCacheStats::GetBucket(FCacheBucket Bucket)
```

[Разбор связанной реализации](symbols-0943.md#sym-942090)

<a id="sym-942118"></a>

## UE::DerivedData::FCacheStoreRequestTimer::FCacheStoreRequestTimer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.cpp, строка 14 · function

```
UE::DerivedData::FCacheStoreRequestTimer::FCacheStoreRequestTimer(FCacheStoreRequestStats & OutStats)
```

AST · строки 14–18

```
15 Инициализирует — : Stats(OutStats) , StartTime(FMonotonicTimePoint::Now())
17 Пустое тело функции.
```

<a id="sym-942119"></a>

## UE::DerivedData::FCacheStoreRequestTimer::Stop

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.cpp, строка 20 · function

```
void UE::DerivedData::FCacheStoreRequestTimer::Stop()
```

AST · строки 20–33

```
22 Если (StartTime.IsInfinity())
24   Завершает вызов без значения
26 Объявляет — const FMonotonicTimePoint EndTime = FMonotonicTimePoint::Now();
27 Объявляет — const bool bIsInGameThread = IsInGameThread();
28 Объявляет — TUniqueLock Lock(Stats.Mutex.Get());
29 Обновляет (bIsInGameThread ? Stats.MainThreadTime : Stats.OtherThreadTime) операцией += с EndTime - StartTime
30 Записывает в Stats.StartTime значение FMath::Min(Stats.StartTime, StartTime)
31 Записывает в Stats.EndTime значение FMath::Max(Stats.EndTime, EndTime)
32 Записывает в StartTime значение FMonotonicTimePoint::Infinity()
```

<a id="sym-942120"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.cpp, строка 35 · function

```
void UE::DerivedData::FCacheStoreRequestStats::AddLatency(const FMonotonicTimeSpan InLatency)
```

AST · строки 35–41

```
37 Если (Latency > InLatency)
39   Записывает в Latency значение InLatency
```

<a id="sym-942121"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.cpp, строка 43 · function

```
void UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead(const FCacheRecord & Record)
```

AST · строки 43–54

```
45 Если (const FCbObject& Meta = Record.GetMeta())
47   Обновляет LogicalReadSize операцией += с Meta.GetSize()
50 Перебор — for (const FValueWithId& Value : Record.GetValues())
52   Вызывает AddLogicalRead(Value)
```

<a id="sym-942122"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.cpp, строка 56 · function

```
void UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead(const FValue & Value)
```

AST · строки 56–62

```
58 Если (Value.HasData())
60   Обновляет LogicalReadSize операцией += с Value.GetRawSize()
```

<a id="sym-942123"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLogicalWrite

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.cpp, строка 64 · function

```
void UE::DerivedData::FCacheStoreRequestStats::AddLogicalWrite(const FValue & Value)
```

AST · строки 64–70

```
66 Если (Value.HasData())
68   Обновляет LogicalWriteSize операцией += с Value.GetRawSize()
```

<a id="sym-942124"></a>

## UE::DerivedData::ICacheStore::~ICacheStore

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 37 · prototype

```
UE::DerivedData::ICacheStore::~ICacheStore()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942125"></a>

## UE::DerivedData::ICacheStore::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 51 · prototype

```
void UE::DerivedData::ICacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942126"></a>

## UE::DerivedData::ICacheStore::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 69 · prototype

```
void UE::DerivedData::ICacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942127"></a>

## UE::DerivedData::ICacheStore::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 81 · prototype

```
void UE::DerivedData::ICacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942128"></a>

## UE::DerivedData::ICacheStore::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 93 · prototype

```
void UE::DerivedData::ICacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942129"></a>

## UE::DerivedData::ICacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 105 · prototype

```
void UE::DerivedData::ICacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942130"></a>

## UE::DerivedData::LexToString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 126 · function

```
const TCHAR * UE::DerivedData::LexToString(ECacheStoreRequestType CacheStoreRequestType)
```

AST · строки 126–140

```
128 Выбор ветви — switch (CacheStoreRequestType)
130   Ветка ECacheStoreRequestType::None
131     Возвращает TEXT("None")
132   Ветка ECacheStoreRequestType::Record
133     Возвращает TEXT("Record")
134   Ветка ECacheStoreRequestType::Value
135     Возвращает TEXT("Value")
138 Вызывает checkNoEntry()
139 Возвращает TEXT("Unknown value! (Update LexToString!)")
```

<a id="sym-942131"></a>

## UE::DerivedData::LexToString

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 153 · function

```
const TCHAR * UE::DerivedData::LexToString(ECacheStoreRequestOp CacheStoreRequestOp)
```

AST · строки 153–169

```
155 Выбор ветви — switch (CacheStoreRequestOp)
157   Ветка ECacheStoreRequestOp::None
158     Возвращает TEXT("None")
159   Ветка ECacheStoreRequestOp::Put
160     Возвращает TEXT("Put")
161   Ветка ECacheStoreRequestOp::Get
162     Возвращает TEXT("Get")
163   Ветка ECacheStoreRequestOp::GetChunk
164     Возвращает TEXT("GetChunk")
167 Вызывает checkNoEntry()
168 Возвращает TEXT("Unknown value! (Update LexToString!)")
```

<a id="sym-942132"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 196 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(ECacheStoreFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-942133"></a>

## UE::DerivedData::ICacheStoreOwner::~ICacheStoreOwner

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 201 · prototype

```
UE::DerivedData::ICacheStoreOwner::~ICacheStoreOwner()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942134"></a>

## UE::DerivedData::ICacheStoreOwner::Add

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 203 · prototype

```
void UE::DerivedData::ICacheStoreOwner::Add(const FSharedString & Name,ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942135"></a>

## UE::DerivedData::ICacheStoreOwner::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 204 · prototype

```
void UE::DerivedData::ICacheStoreOwner::SetFlags(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942136"></a>

## UE::DerivedData::ICacheStoreOwner::RemoveNotSafe

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 205 · prototype

```
void UE::DerivedData::ICacheStoreOwner::RemoveNotSafe(ILegacyCacheStore * CacheStore)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942137"></a>

## UE::DerivedData::ICacheStoreOwner::HasAllFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 208 · prototype

```
bool UE::DerivedData::ICacheStoreOwner::HasAllFlags(ECacheStoreFlags Flags) const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942138"></a>

## UE::DerivedData::ICacheStoreOwner::AddMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 210 · prototype

```
void UE::DerivedData::ICacheStoreOwner::AddMaintainer(ICacheStoreMaintainer * Maintainer)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942139"></a>

## UE::DerivedData::ICacheStoreOwner::RemoveMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 211 · prototype

```
void UE::DerivedData::ICacheStoreOwner::RemoveMaintainer(ICacheStoreMaintainer * Maintainer)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942140"></a>

## UE::DerivedData::ICacheStoreOwner::AddToAsyncTaskCounter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 213 · prototype

```
int32 UE::DerivedData::ICacheStoreOwner::AddToAsyncTaskCounter(int32 Value)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942141"></a>

## UE::DerivedData::ICacheStoreOwner::CreateStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 215 · prototype

```
ICacheStoreStats * UE::DerivedData::ICacheStoreOwner::CreateStats(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags,FStringView Type,FStringView Name,FStringView Path={})
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942142"></a>

## UE::DerivedData::ICacheStoreOwner::DestroyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 216 · prototype

```
void UE::DerivedData::ICacheStoreOwner::DestroyStats(ICacheStoreStats * Stats)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942143"></a>

## UE::DerivedData::ICacheStoreOwner::LegacyResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 218 · prototype

```
void UE::DerivedData::ICacheStoreOwner::LegacyResourceStats(TArray<FDerivedDataCacheResourceStat> & OutStats) const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942144"></a>

## UE::DerivedData::ICacheStoreOwner::SetShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 220 · prototype

```
void UE::DerivedData::ICacheStoreOwner::SetShuttingDown()
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942145"></a>

## UE::DerivedData::ICacheStoreOwner::IsShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 221 · prototype

```
bool UE::DerivedData::ICacheStoreOwner::IsShuttingDown() const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942146"></a>

## UE::DerivedData::ICacheStoreOwner::WaitForIdle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 222 · prototype

```
void UE::DerivedData::ICacheStoreOwner::WaitForIdle() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942147"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 268 · prototype

```
void UE::DerivedData::FCacheStoreRequestStats::AddLatency(FMonotonicTimeSpan Latency)
```

[Разбор связанной реализации](symbols-0943.md#sym-942120)

<a id="sym-942148"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 271 · prototype

```
void UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead(const FCacheRecord & Record)
```

[Разбор связанной реализации](symbols-0943.md#sym-942121)

Комментарий исходника

```
Record a logical read of the metadata and values in the record.
```

<a id="sym-942149"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 273 · prototype

```
void UE::DerivedData::FCacheStoreRequestStats::AddLogicalRead(const FValue & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942122)

Комментарий исходника

```
Record a logical read of the value. Recorded as 0 if the value has no data.
```

<a id="sym-942150"></a>

## UE::DerivedData::FCacheStoreRequestStats::AddLogicalWrite

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 275 · prototype

```
void UE::DerivedData::FCacheStoreRequestStats::AddLogicalWrite(const FValue & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942123)

Комментарий исходника

```
Record a logical write of the value. Recorded as 0 if the value has no data.
```

<a id="sym-942151"></a>

## UE::DerivedData::FCacheStoreRequestTimer::FCacheStoreRequestTimer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 282 · prototype

```
UE::DerivedData::FCacheStoreRequestTimer::FCacheStoreRequestTimer(FCacheStoreRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942118)

<a id="sym-942152"></a>

## UE::DerivedData::FCacheStoreRequestTimer::~FCacheStoreRequestTimer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 283 · function

```
UE::DerivedData::FCacheStoreRequestTimer::~FCacheStoreRequestTimer()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–283

```
283 Вызывает Stop()
```

<a id="sym-942153"></a>

## UE::DerivedData::FCacheStoreRequestTimer::Stop

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 285 · prototype

```
void UE::DerivedData::FCacheStoreRequestTimer::Stop()
```

[Разбор связанной реализации](symbols-0943.md#sym-942119)

<a id="sym-942154"></a>

## UE::DerivedData::FCacheStoreRequestTimer::FCacheStoreRequestTimer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 287 · prototype

```
UE::DerivedData::FCacheStoreRequestTimer::FCacheStoreRequestTimer(const FCacheStoreRequestTimer &)
```

Явное объявление · строки 287–287

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942155"></a>

## UE::DerivedData::FCacheStoreRequestTimer::operator =

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 288 · prototype

```
FCacheStoreRequestTimer & UE::DerivedData::FCacheStoreRequestTimer::operator =(const FCacheStoreRequestTimer &)
```

Явное объявление · строки 288–288

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942156"></a>

## UE::DerivedData::ICacheStoreStats::~ICacheStoreStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 301 · prototype

```
UE::DerivedData::ICacheStoreStats::~ICacheStoreStats()
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942157"></a>

## UE::DerivedData::ICacheStoreStats::GetType

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 304 · prototype

```
FStringView UE::DerivedData::ICacheStoreStats::GetType() const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942158"></a>

## UE::DerivedData::ICacheStoreStats::GetName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 306 · prototype

```
FStringView UE::DerivedData::ICacheStoreStats::GetName() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942159"></a>

## UE::DerivedData::ICacheStoreStats::GetPath

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 308 · prototype

```
FStringView UE::DerivedData::ICacheStoreStats::GetPath() const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942160"></a>

## UE::DerivedData::ICacheStoreStats::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 311 · prototype

```
void UE::DerivedData::ICacheStoreStats::SetFlags(ECacheStoreFlags Flags)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942161"></a>

## UE::DerivedData::ICacheStoreStats::SetStatus

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 313 · prototype

```
void UE::DerivedData::ICacheStoreStats::SetStatus(ECacheStoreStatusCode StatusCode,const FText & Status)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942162"></a>

## UE::DerivedData::ICacheStoreStats::SetAttribute

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 315 · prototype

```
void UE::DerivedData::ICacheStoreStats::SetAttribute(FStringView Key,FStringView Value)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942163"></a>

## UE::DerivedData::ICacheStoreStats::AddRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 318 · prototype

```
void UE::DerivedData::ICacheStoreStats::AddRequest(const FCacheStoreRequestStats & Stats)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942164"></a>

## UE::DerivedData::ICacheStoreStats::AddLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 321 · prototype

```
void UE::DerivedData::ICacheStoreStats::AddLatency(FMonotonicTimePoint StartTime,FMonotonicTimePoint EndTime,FMonotonicTimeSpan Latency)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942165"></a>

## UE::DerivedData::ICacheStoreStats::GetAverageLatency

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 324 · prototype

```
double UE::DerivedData::ICacheStoreStats::GetAverageLatency()
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942166"></a>

## UE::DerivedData::ICacheStoreStats::SetTotalPhysicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 326 · prototype

```
void UE::DerivedData::ICacheStoreStats::SetTotalPhysicalSize(uint64 TotalPhysicalSize)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942167"></a>

## UE::DerivedData::CompleteWithStatus

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStore.h, строка 330 · function

```
void UE::DerivedData::CompleteWithStatus(RequestRangeType && Requests,OnCompleteType && OnComplete,EStatus Status)
```

AST · строки 330–336

```
332 Перебор — for (const auto& Request : Requests)
334   Вызывает OnComplete(Request.MakeResponse(Status))
```

<a id="sym-942168"></a>

## UE::DerivedData::FCacheStoreAsync::FCacheStoreAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 28 · prototype

```
UE::DerivedData::FCacheStoreAsync::FCacheStoreAsync(ICacheStoreOwner & StoreOwner,ILegacyCacheStore * InnerCache,IMemoryCacheStore * MemoryCache,bool bDeleteInnerCache)
```

[Разбор связанной реализации](symbols-0943.md#sym-942180)

<a id="sym-942169"></a>

## UE::DerivedData::FCacheStoreAsync::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 31 · function

```
void UE::DerivedData::FCacheStoreAsync::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST с фрагментами · строки 31–50

```
36 Если (MemoryCache)
38   Вызывает MemoryCache->Put(Requests, Owner, [](auto&&){})
39   Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimePut,) Requests, Owner, [this, OnComplete = MoveTemp(OnComplete)](FCachePutResponse&& Response) { MemoryCache->Delete(Response.Record.GetKey(), Response.Name); OnComplete(MoveTemp(Response)); }, &ICacheStore::Put)
46 Иначе
48   Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimePut,) Requests, Owner, MoveTemp(OnComplete), &ICacheStore::Put)
```

<a id="sym-942170"></a>

## UE::DerivedData::FCacheStoreAsync::Put::__anon106518f10102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 38 · function

```
UE::DerivedData::FCacheStoreAsync::Put::__anon106518f10102(auto&&)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Пустое тело функции.
```

<a id="sym-942171"></a>

## UE::DerivedData::FCacheStoreAsync::Put::__anon106518f10202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 41 · function

```
UE::DerivedData::FCacheStoreAsync::Put::__anon106518f10202(FCachePutResponse&& Response)
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
42 Вызывает MemoryCache->Delete(Response.Record.GetKey(), Response.Name)
43 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942172"></a>

## UE::DerivedData::FCacheStoreAsync::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 52 · function

```
void UE::DerivedData::FCacheStoreAsync::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST с фрагментами · строки 52–58

```
57 Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimeGet,) Requests, Owner, MoveTemp(OnComplete), &ICacheStore::Get)
```

<a id="sym-942173"></a>

## UE::DerivedData::FCacheStoreAsync::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 60 · function

```
void UE::DerivedData::FCacheStoreAsync::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST с фрагментами · строки 60–79

```
65 Если (MemoryCache)
67   Вызывает MemoryCache->PutValue(Requests, Owner, [](auto&&){})
68   Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimePut,) Requests, Owner, [this, OnComplete = MoveTemp(OnComplete)](FCachePutValueResponse&& Response) { MemoryCache->DeleteValue(Response.Key, Response.Name); OnComplete(MoveTemp(Response)); }, &ICacheStore::PutValue)
75 Иначе
77   Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimePut,) Requests, Owner, MoveTemp(OnComplete), &ICacheStore::PutValue)
```

<a id="sym-942174"></a>

## UE::DerivedData::FCacheStoreAsync::PutValue::__anon106518f10302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 67 · function

```
UE::DerivedData::FCacheStoreAsync::PutValue::__anon106518f10302(auto&&)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Пустое тело функции.
```

<a id="sym-942175"></a>

## UE::DerivedData::FCacheStoreAsync::PutValue::__anon106518f10402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 70 · function

```
UE::DerivedData::FCacheStoreAsync::PutValue::__anon106518f10402(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [this, OnComplete = MoveTemp(OnComplete)]
71 Вызывает MemoryCache->DeleteValue(Response.Key, Response.Name)
72 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942176"></a>

## UE::DerivedData::FCacheStoreAsync::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 81 · function

```
void UE::DerivedData::FCacheStoreAsync::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST с фрагментами · строки 81–87

```
86 Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimeGet,) Requests, Owner, MoveTemp(OnComplete), &ICacheStore::GetValue)
```

<a id="sym-942177"></a>

## UE::DerivedData::FCacheStoreAsync::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 89 · function

```
void UE::DerivedData::FCacheStoreAsync::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST с фрагментами · строки 89–95

```
94 Вызывает Execute(COOK_STAT(&FDerivedDataCacheUsageStats::TimeGet,) Requests, Owner, MoveTemp(OnComplete), &ICacheStore::GetChunks)
```

<a id="sym-942178"></a>

## UE::DerivedData::FCacheStoreAsync::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 97 · prototype

```
void UE::DerivedData::FCacheStoreAsync::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0943.md#sym-942182)

<a id="sym-942179"></a>

## UE::DerivedData::FCacheStoreAsync::COOK_STAT

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 100 · prototype

```
UE::DerivedData::FCacheStoreAsync::COOK_STAT(using CookStatsFunction=FCookStats::FScopedStatsCounter (FDerivedDataCacheUsageStats::*)())
```

[Одноимённые определения макроса](macros.md#macro-190)

<a id="sym-942180"></a>

## UE::DerivedData::FCacheStoreAsync::FCacheStoreAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 117 · function

```
UE::DerivedData::FCacheStoreAsync::FCacheStoreAsync(ICacheStoreOwner & InStoreOwner,ILegacyCacheStore * InInnerCache,IMemoryCacheStore * InMemoryCache,bool bInDeleteInnerCache)
```

AST · строки 117–124

```
118 Инициализирует — : StoreOwner(InStoreOwner) , InnerCache(InInnerCache) , MemoryCache(InMemoryCache) , bDeleteInnerCache(bInDeleteInnerCache)
123 Вызывает check(InnerCache)
```

<a id="sym-942181"></a>

## UE::DerivedData::FCacheStoreAsync::~FCacheStoreAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 126 · function

```
UE::DerivedData::FCacheStoreAsync::~FCacheStoreAsync()
```

AST · строки 126–132

```
128 Если (bDeleteInnerCache)
130   Операция — delete InnerCache
```

<a id="sym-942182"></a>

## UE::DerivedData::FCacheStoreAsync::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 134 · function

```
void UE::DerivedData::FCacheStoreAsync::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

AST · строки 134–140

```
136 Записывает в OutNode значение {TEXT("Async"), TEXT(""), /*bIsLocal*/ true}
137 Вызывает OutNode.UsageStats.Add(TEXT(""), UsageStats)
139 Вызывает InnerCache->LegacyStats(OutNode.Children.Add_GetRef(MakeShared<FDerivedDataCacheStatsNode>()).Get())
```

<a id="sym-942183"></a>

## UE::DerivedData::__anon106518f10502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 151 · function

```
UE::DerivedData::__anon106518f10502(TConstArrayView<RequestType> Requests, IRequestOwner& Owner, OnCompleteType&& OnComplete)
```

Лямбда AST с фрагментами · строки 151–167

```
150 Захват лямбды — [this, COOK_STAT
152 Вызывает Invoke(OnExecute, *InnerCache, Requests, Owner, [this, COOK_STAT(OnAddStats,) OnComplete = MoveTemp(OnComplete)](auto&& Response) { if (COOK_STAT(auto Timer = Invoke(OnAddStats, UsageStats);) Response.Status == EStatus::Ok) { COOK_STAT(Timer.AddHit(0)); } else if (Response.Status == EStatus::Canceled) { // The request was cancelled so only track the cycles lost, rather than adding a miss COOK_STAT(Timer.TrackCyclesOnly()); } OnComplete(MoveTemp(Response)); StoreOwner.AddToAsyncTaskCounter(-1); })
```

<a id="sym-942184"></a>

## UE::DerivedData::__anon106518f10502::__anon106518f10602

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 153 · function

```
UE::DerivedData::__anon106518f10502::__anon106518f10602(auto&& Response)
```

Лямбда AST с фрагментами · строки 153–166

```
152 Захват лямбды — [this, COOK_STAT
154 Если (COOK_STAT(auto Timer = Invoke(OnAddStats, UsageStats);) Response.Status == EStatus::Ok)
156   Вызывает COOK_STAT(Timer.AddHit(0))
158 Иначе
158   Если (Response.Status == EStatus::Canceled)
161     Вызывает COOK_STAT(Timer.TrackCyclesOnly())
164 Вызывает OnComplete(MoveTemp(Response))
165 Вызывает StoreOwner.AddToAsyncTaskCounter(-1)
```

<a id="sym-942185"></a>

## UE::DerivedData::__anon106518f10702

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 181 · function

```
UE::DerivedData::__anon106518f10702()
```

Лямбда AST · строки 181–191

```
176 Захват лямбды — [this, &Owner, Requests = TArray<RequestType>(Requests), OnComplete = MoveTemp(OnComplete), ExecuteWithStats = MoveTemp(ExecuteWithStats)]
182 Если (!Owner.IsCanceled())
184   Вызывает ExecuteWithStats(Requests, Owner, MoveTemp(OnComplete))
186 Иначе
188   Вызывает CompleteWithStatus(Requests, MoveTemp(OnComplete), EStatus::Canceled)
189   Вызывает StoreOwner.AddToAsyncTaskCounter(-Requests.Num())
```

<a id="sym-942186"></a>

## UE::DerivedData::CreateCacheStoreAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreAsync.cpp, строка 194 · function

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreAsync(ICacheStoreOwner & Owner,ILegacyCacheStore * InnerCache,IMemoryCacheStore * MemoryCache,bool bDeleteInnerCache)
```

AST · строки 194–197

```
196 Возвращает new FCacheStoreAsync(Owner, InnerCache, MemoryCache, bDeleteInnerCache)
```

<a id="sym-942187"></a>

## UE::DerivedData::FCacheStoreDebug::TryCreate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 26 · function

```
FCacheStoreDebug * UE::DerivedData::FCacheStoreDebug::TryCreate(const TCHAR * Name,ICacheStoreOwner & Owner)
```

AST · строки 26–34

```
28 Объявляет — FCacheKeyFilter Filter;
29 Если (ParseFilter(Filter, Name, FCommandLine::Get()) || ParseDefaultFilter(Filter))
31   Возвращает new FCacheStoreDebug(Owner, MoveTemp(Filter))
33 Возвращает nullptr
```

<a id="sym-942188"></a>

## UE::DerivedData::FCacheStoreDebug::~FCacheStoreDebug

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 36 · function

```
UE::DerivedData::FCacheStoreDebug::~FCacheStoreDebug()
```

Передаёт управление DestroyInnerStore без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–40

```
39 Вызывает DestroyInnerStore()
```

<a id="sym-942189"></a>

## UE::DerivedData::FCacheStoreDebug::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 44 · function

```
void UE::DerivedData::FCacheStoreDebug::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 44–54

```
49 Перебор — for (const FCachePutRequest& Request : Requests)
51   Вызывает ShouldSimulatePutMiss(Request.Record.GetKey())
53 Вызывает GetInnerStore()->Put(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942190"></a>

## UE::DerivedData::FCacheStoreDebug::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 56 · function

```
void UE::DerivedData::FCacheStoreDebug::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 56–83

```
61 Объявляет — TArray<FCacheGetRequest, TInlineAllocator<1>> ForwardRequests;
62 Вызывает ForwardRequests.Reserve(Requests.Num())
64 Перебор — for (const FCacheGetRequest& Request : Requests)
66   Если (ShouldSimulateGetMiss(Request.Key))
68     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Simulated miss for get of %s from '%ls'", *GetInnerStoreName(), *WriteToAnsiString<96>(Request.Key), *Request.Name)
70     Вызывает AddMissStats(Request.Name, Request.Key.Bucket, ECacheStoreRequestType::Record, ECacheStoreRequestOp::Get)
71     Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
73   Иначе
75     Вызывает ForwardRequests.Add(Request)
79 Если (!ForwardRequests.IsEmpty())
81   Вызывает GetInnerStore()->Get(ForwardRequests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942191"></a>

## UE::DerivedData::FCacheStoreDebug::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 85 · function

```
void UE::DerivedData::FCacheStoreDebug::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 85–95

```
90 Перебор — for (const FCachePutValueRequest& Request : Requests)
92   Вызывает ShouldSimulatePutMiss(Request.Key)
94 Вызывает GetInnerStore()->PutValue(Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942192"></a>

## UE::DerivedData::FCacheStoreDebug::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 97 · function

```
void UE::DerivedData::FCacheStoreDebug::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 97–124

```
102 Объявляет — TArray<FCacheGetValueRequest, TInlineAllocator<1>> ForwardRequests;
103 Вызывает ForwardRequests.Reserve(Requests.Num())
105 Перебор — for (const FCacheGetValueRequest& Request : Requests)
107   Если (ShouldSimulateGetMiss(Request.Key))
109     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Simulated miss for get of %s from '%ls'", *GetInnerStoreName(), *WriteToAnsiString<96>(Request.Key), *Request.Name)
111     Вызывает AddMissStats(Request.Name, Request.Key.Bucket, ECacheStoreRequestType::Value, ECacheStoreRequestOp::Get)
112     Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
114   Иначе
116     Вызывает ForwardRequests.Add(Request)
120 Если (!ForwardRequests.IsEmpty())
122   Вызывает GetInnerStore()->GetValue(ForwardRequests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942193"></a>

## UE::DerivedData::FCacheStoreDebug::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 126 · function

```
void UE::DerivedData::FCacheStoreDebug::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 126–153

```
131 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<1>> ForwardRequests;
132 Вызывает ForwardRequests.Reserve(Requests.Num())
134 Перебор — for (const FCacheGetChunkRequest& Request : Requests)
136   Если (ShouldSimulateGetMiss(Request.Key))
138     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Simulated miss for get of %s from '%ls'", *GetInnerStoreName(), *WriteToAnsiString<96>(Request.Key), *Request.Name)
140     Вызывает AddMissStats(Request.Name, Request.Key.Bucket, Request.Id.IsValid() ? ECacheStoreRequestType::Record : ECacheStoreRequestType::Value, ECacheStoreRequestOp::GetChunk)
141     Вызывает OnComplete(Request.MakeResponse(EStatus::Error))
143   Иначе
145     Вызывает ForwardRequests.Add(Request)
149 Если (!ForwardRequests.IsEmpty())
151   Вызывает GetInnerStore()->GetChunks(ForwardRequests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942194"></a>

## UE::DerivedData::FCacheStoreDebug::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 157 · function

```
void UE::DerivedData::FCacheStoreDebug::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

AST · строки 157–160

```
159 Вызывает GetInnerStore()->LegacyStats(OutNode)
```

<a id="sym-942195"></a>

## UE::DerivedData::FCacheStoreDebug::CreateStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 164 · function

```
ICacheStoreStats * UE::DerivedData::FCacheStoreDebug::CreateStats(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags,FStringView Type,FStringView Name,FStringView Path)
```

AST · строки 164–170

```
166 Объявляет — ICacheStoreStats* Stats = FCacheStoreProxy::CreateStats(CacheStore, Flags, Type, Name, Path);
167 Объявляет — TUniqueLock Lock(StoreStatsMutex);
168 Вызывает StoreStats.Add(Stats)
169 Возвращает Stats
```

<a id="sym-942196"></a>

## UE::DerivedData::FCacheStoreDebug::DestroyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 172 · function

```
void UE::DerivedData::FCacheStoreDebug::DestroyStats(ICacheStoreStats * Stats)
```

AST · строки 172–179

```
175 Объявляет — TUniqueLock Lock(StoreStatsMutex);
176 Вызывает verify(StoreStats.RemoveSingle(Stats) == 1)
178 Вызывает FCacheStoreProxy::DestroyStats(Stats)
```

<a id="sym-942197"></a>

## UE::DerivedData::FCacheStoreDebug::FCacheStoreDebug

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 189 · function

```
UE::DerivedData::FCacheStoreDebug::FCacheStoreDebug(ICacheStoreOwner & InOuterOwner,FCacheKeyFilter && InFilter)
```

AST · строки 189–193

```
190 Инициализирует — : FCacheStoreProxy(InOuterOwner) , Filter(MoveTemp(InFilter))
192 Пустое тело функции.
```

<a id="sym-942198"></a>

## UE::DerivedData::FCacheStoreDebug::ParseFilter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 195 · function

```
bool UE::DerivedData::FCacheStoreDebug::ParseFilter(FCacheKeyFilter & OutFilter,const TCHAR * NodeName,const TCHAR * Tokens)
```

AST · строки 195–226

```
198 Объявляет — TStringBuilder<64> Prefix(InPlace, TEXTVIEW("-DDC-"), NodeName, '-');
199 Если (String::FindFirst(Tokens, Prefix, ESearchCase::IgnoreCase) == INDEX_NONE)
201   Возвращает false
205 Объявляет — float MissRate = 0.0f;
206 Вызывает FParse::Value(Tokens, *WriteToString<64>(Prefix, TEXTVIEW("MissRate=")), MissRate)
210 Записывает в OutFilter значение FCacheKeyFilter::Parse(Tokens, *WriteToString<64>(Prefix, TEXTVIEW("MissTypes=")), *WriteToString<64>(Prefix, TEXTVIEW("MissKeys=")), MissRate)
215 Объявляет — uint32 Salt = 0;
216 Если (FParse::Value(Tokens, *WriteToString<64>(Prefix, TEXTVIEW("MissSalt=")), Salt))
218   Вызывает OutFilter.SetSalt(Salt)
221 Вызывает UE_CLOGF(OutFilter.RequiresSalt(), LogDerivedDataCache, Display, "%ls: Using salt %lsMissSalt=%u to filter cache keys to simulate misses on.", NodeName, *Prefix, OutFilter.GetSalt())
225 Возвращает true
```

<a id="sym-942199"></a>

## UE::DerivedData::FCacheStoreDebug::ParseDefaultFilter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 228 · function

```
bool UE::DerivedData::FCacheStoreDebug::ParseDefaultFilter(FCacheKeyFilter & OutFilter)
```

AST · строки 228–234

```
230 Объявляет — static FCacheKeyFilter DefaultFilter;
231 Объявляет — static bool bHasDefaultFilter = ParseFilter(DefaultFilter, TEXT("All"), FCommandLine::Get());
232 Записывает в OutFilter значение DefaultFilter
233 Возвращает bHasDefaultFilter
```

<a id="sym-942200"></a>

## UE::DerivedData::FCacheStoreDebug::ShouldSimulatePutMiss

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 236 · function

```
bool UE::DerivedData::FCacheStoreDebug::ShouldSimulatePutMiss(const FCacheKey & Key)
```

AST · строки 236–247

```
238 Если (!Filter.IsMatch(Key))
240   Возвращает false
243 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
244 Объявляет — TUniqueLock Lock(KeyStatesMutex);
245 Вызывает KeyStates.AddByHash(KeyHash, Key, EKeyState::HitGet)
246 Возвращает false
```

<a id="sym-942201"></a>

## UE::DerivedData::FCacheStoreDebug::ShouldSimulateGetMiss

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 249 · function

```
bool UE::DerivedData::FCacheStoreDebug::ShouldSimulateGetMiss(const FCacheKey & Key)
```

AST · строки 249–259

```
251 Если (!Filter.IsMatch(Key))
253   Возвращает false
256 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
257 Объявляет — TUniqueLock Lock(KeyStatesMutex);
258 Возвращает KeyStates.FindOrAddByHash(KeyHash, Key, EKeyState::MissGet) == EKeyState::MissGet
```

<a id="sym-942202"></a>

## UE::DerivedData::FCacheStoreDebug::AddMissStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 261 · function

```
void UE::DerivedData::FCacheStoreDebug::AddMissStats(const FSharedString & Name,const FCacheBucket & Bucket,ECacheStoreRequestType Type,ECacheStoreRequestOp Op)
```

AST · строки 261–277

```
263 Объявляет — TSharedLock Lock(StoreStatsMutex);
264 Если (!StoreStats.IsEmpty())
266   Объявляет — FRequestStats RequestStats;
267   Записывает в RequestStats.Name значение Name
268   Записывает в RequestStats.Bucket значение Bucket
269   Записывает в RequestStats.Type значение Type
270   Записывает в RequestStats.Op значение Op
271   Записывает в RequestStats.Status значение EStatus::Error
272   Перебор — for (ICacheStoreStats* Stats : StoreStats)
274     Вызывает Stats->AddRequest(RequestStats)
```

<a id="sym-942203"></a>

## UE::DerivedData::CreateCacheStoreDebug

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreDebug.cpp, строка 286 · function

```
ICacheStoreOwner * UE::DerivedData::CreateCacheStoreDebug(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

Возвращает результат FCacheStoreDebug::TryCreate с аргументами Name, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает FCacheStoreDebug::TryCreate(Name, Owner)
```

<a id="sym-942204"></a>

## GatherDerivedDataCacheResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 36 · prototype

```
void GatherDerivedDataCacheResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-942205"></a>

## UE::DerivedData::CreateCacheStoreAsync

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 41 · prototype

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreAsync(ICacheStoreOwner & Owner,ILegacyCacheStore * InnerCache,IMemoryCacheStore * MemoryCache,bool bDeleteInnerCache)
```

[Разбор связанной реализации](symbols-0943.md#sym-942186)

<a id="sym-942206"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheStoreHierarchy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 48 · prototype

```
UE::DerivedData::FCacheStoreHierarchy::FCacheStoreHierarchy(ICacheStoreOwner * & OutOwner,ICacheStoreMaintainer * & OutMaintainer,TFunctionRef<void (IMemoryCacheStore * &)> MemoryCacheCreator)
```

[Разбор связанной реализации](symbols-0943.md#sym-942266)

<a id="sym-942207"></a>

## UE::DerivedData::FCacheStoreHierarchy::Add

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 56 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::Add(const FSharedString & Name,ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942268)

<a id="sym-942208"></a>

## UE::DerivedData::FCacheStoreHierarchy::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 57 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::SetFlags(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942269)

<a id="sym-942209"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemoveNotSafe

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 58 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::RemoveNotSafe(ILegacyCacheStore * CacheStore)
```

[Разбор связанной реализации](symbols-0943.md#sym-942270)

<a id="sym-942210"></a>

## UE::DerivedData::FCacheStoreHierarchy::HasAllFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 60 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::HasAllFlags(ECacheStoreFlags Flags) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942271)

<a id="sym-942211"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 62 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::AddMaintainer(ICacheStoreMaintainer * Maintainer)
```

[Разбор связанной реализации](symbols-0943.md#sym-942272)

<a id="sym-942212"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemoveMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 63 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::RemoveMaintainer(ICacheStoreMaintainer * Maintainer)
```

[Разбор связанной реализации](symbols-0943.md#sym-942273)

<a id="sym-942213"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddToAsyncTaskCounter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 65 · prototype

```
int32 UE::DerivedData::FCacheStoreHierarchy::AddToAsyncTaskCounter(int32 Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942276)

<a id="sym-942214"></a>

## UE::DerivedData::FCacheStoreHierarchy::CreateStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 67 · prototype

```
ICacheStoreStats * UE::DerivedData::FCacheStoreHierarchy::CreateStats(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags,FStringView Type,FStringView Name,FStringView Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942278)

<a id="sym-942215"></a>

## UE::DerivedData::FCacheStoreHierarchy::DestroyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 68 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::DestroyStats(ICacheStoreStats * Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942279)

<a id="sym-942216"></a>

## UE::DerivedData::FCacheStoreHierarchy::LegacyResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 70 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::LegacyResourceStats(TArray<FDerivedDataCacheResourceStat> & OutStats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942281)

<a id="sym-942217"></a>

## UE::DerivedData::FCacheStoreHierarchy::SetShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 72 · function

```
void UE::DerivedData::FCacheStoreHierarchy::SetShuttingDown()
```

Передаёт управление bShuttingDown.store с аргументами true, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает bShuttingDown.store(true, std::memory_order_relaxed)
```

<a id="sym-942218"></a>

## UE::DerivedData::FCacheStoreHierarchy::IsShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 73 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::IsShuttingDown() const
```

Возвращает результат bShuttingDown.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает bShuttingDown.load(std::memory_order_relaxed)
```

<a id="sym-942219"></a>

## UE::DerivedData::FCacheStoreHierarchy::WaitForIdle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 74 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::WaitForIdle() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942282)

<a id="sym-942220"></a>

## UE::DerivedData::FCacheStoreHierarchy::IsIdle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 78 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::IsIdle() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942274)

<a id="sym-942221"></a>

## UE::DerivedData::FCacheStoreHierarchy::BoostPriority

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 79 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::BoostPriority()
```

[Разбор связанной реализации](symbols-0943.md#sym-942275)

<a id="sym-942222"></a>

## UE::DerivedData::FCacheStoreHierarchy::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 83 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942333)

<a id="sym-942223"></a>

## UE::DerivedData::FCacheStoreHierarchy::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 88 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942334)

<a id="sym-942224"></a>

## UE::DerivedData::FCacheStoreHierarchy::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 93 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942345)

<a id="sym-942225"></a>

## UE::DerivedData::FCacheStoreHierarchy::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 98 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942346)

<a id="sym-942226"></a>

## UE::DerivedData::FCacheStoreHierarchy::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 103 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942357)

<a id="sym-942227"></a>

## UE::DerivedData::FCacheStoreHierarchy::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 108 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0943.md#sym-942359)

<a id="sym-942228"></a>

## UE::DerivedData::FCacheStoreHierarchy::UpdateNodeFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 116 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::UpdateNodeFlags()
```

[Разбор связанной реализации](symbols-0943.md#sym-942277)

Комментарий исходника

```
Caller must hold a write lock on CacheStoresLock.
```

<a id="sym-942229"></a>

## UE::DerivedData::FCacheStoreHierarchy::RecordStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 118 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::RecordStats(FCacheBucket Bucket,ERequestType Type,ERequestOp Op,EStatus Status,uint64 LogicalReadSize,uint64 LogicalWriteSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942360)

<a id="sym-942230"></a>

## UE::DerivedData::FCacheStoreHierarchy::FRIEND_ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 130 · prototype

```
UE::DerivedData::FCacheStoreHierarchy::FRIEND_ENUM_CLASS_FLAGS(ECacheStoreNodeFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-942231"></a>

## UE::DerivedData::FCacheStoreHierarchy::GetCombinedPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 132 · function

```
ECachePolicy UE::DerivedData::FCacheStoreHierarchy::GetCombinedPolicy(const ECachePolicy Policy)
```

AST · строки 132–132

```
132 Возвращает Policy
```

<a id="sym-942232"></a>

## UE::DerivedData::FCacheStoreHierarchy::GetCombinedPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 133 · function

```
ECachePolicy UE::DerivedData::FCacheStoreHierarchy::GetCombinedPolicy(const FCacheRecordPolicy & Policy)
```

Возвращает результат Policy.GetRecordPolicy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает Policy.GetRecordPolicy()
```

<a id="sym-942233"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 135 · function

```
ECachePolicy UE::DerivedData::FCacheStoreHierarchy::AddPolicy(ECachePolicy BasePolicy,ECachePolicy Policy)
```

AST · строки 135–135

```
135 Возвращает BasePolicy | (Policy & ~FCacheValuePolicy::PolicyMask)
```

<a id="sym-942234"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemovePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 136 · function

```
ECachePolicy UE::DerivedData::FCacheStoreHierarchy::RemovePolicy(ECachePolicy BasePolicy,ECachePolicy Policy)
```

AST · строки 136–136

```
136 Возвращает BasePolicy & ~Policy
```

<a id="sym-942235"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 137 · prototype

```
FCacheRecordPolicy UE::DerivedData::FCacheStoreHierarchy::AddPolicy(const FCacheRecordPolicy & BasePolicy,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942283)

<a id="sym-942236"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemovePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 138 · prototype

```
FCacheRecordPolicy UE::DerivedData::FCacheStoreHierarchy::RemovePolicy(const FCacheRecordPolicy & BasePolicy,ECachePolicy Policy)
```

[Разбор связанной реализации](symbols-0943.md#sym-942285)

<a id="sym-942237"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanQuery

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 140 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::CanQuery(ECachePolicy Policy,ECacheStoreFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942287)

<a id="sym-942238"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanStore

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 141 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::CanStore(ECachePolicy Policy,ECacheStoreFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942288)

<a id="sym-942239"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanStoreIfOk

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 142 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::CanStoreIfOk(ECachePolicy Policy,ECacheStoreNodeFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942289)

<a id="sym-942240"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanQueryIfError

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 143 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::CanQueryIfError(ECachePolicy Policy,ECacheStoreNodeFlags Flags)
```

[Разбор связанной реализации](symbols-0943.md#sym-942290)

<a id="sym-942241"></a>

## UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalRecordSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 145 · prototype

```
uint64 UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalRecordSize(const FCacheRecord & Record)
```

[Разбор связанной реализации](symbols-0943.md#sym-942361)

<a id="sym-942242"></a>

## UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalValueSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 146 · prototype

```
uint64 UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalValueSize(const FValue & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942362)

<a id="sym-942243"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheStoreNode::SetCacheFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 150 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FCacheStoreNode::SetCacheFlags(ECacheStoreFlags NewCacheFlags)
```

AST · строки 150–154

```
152 Операция — using InternalType = std::make_signed_t<std::underlying_type_t<ECacheStoreFlags>>;
153 Вызывает FPlatformAtomics::AtomicStore(reinterpret_cast<InternalType*>(&CacheFlags), static_cast<InternalType>(NewCacheFlags))
```

<a id="sym-942244"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheStoreNode::GetCacheFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 155 · function

```
ECacheStoreFlags UE::DerivedData::FCacheStoreHierarchy::FCacheStoreNode::GetCacheFlags() const
```

AST · строки 155–158

```
157 Возвращает (ECacheStoreFlags)static_cast<std::underlying_type_t<ECacheStoreFlags>>(FPlatformAtomics::AtomicRead(reinterpret_cast<const std::make_signed_t<std::underlying_type_t<ECacheStoreFlags>>*>(&CacheFlags)))
```

<a id="sym-942245"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCounterEvent::Reset

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 185 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FCounterEvent::Reset(int32 NewCount)
```

Передаёт управление Count.store с аргументами NewCount, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Count.store(NewCount, std::memory_order_relaxed)
```

<a id="sym-942246"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCounterEvent::Signal

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 190 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::FCounterEvent::Signal()
```

AST · строки 190–193

```
192 Возвращает Count.fetch_sub(1, std::memory_order_acq_rel) == 1
```

<a id="sym-942247"></a>

## UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::FDynamicRequestBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 202 · prototype

```
UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::FDynamicRequestBarrier()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942248"></a>

## UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::FDynamicRequestBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 203 · prototype

```
UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::FDynamicRequestBarrier(const FDynamicRequestBarrier &)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942249"></a>

## UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::operator =

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 204 · prototype

```
FDynamicRequestBarrier & UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::operator =(const FDynamicRequestBarrier &)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942250"></a>

## UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 206 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FDynamicRequestBarrier::Begin(IRequestOwner & NewOwner)
```

AST · строки 206–214

```
208 Если (!Owner)
210   Записывает в Owner значение &NewOwner
211   Вызывает Barrier.Emplace(NewOwner, ERequestBarrierFlags::Priority)
213 Вызывает check(Owner == &NewOwner)
```

<a id="sym-942251"></a>

## UE::DerivedData::FCacheStoreHierarchy::FBatchBase::~FBatchBase

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 224 · prototype

```
UE::DerivedData::FCacheStoreHierarchy::FBatchBase::~FBatchBase()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942252"></a>

## UE::DerivedData::FCacheStoreHierarchy::FBatchBase::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 226 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FBatchBase::AddRef()
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-942253"></a>

## UE::DerivedData::FCacheStoreHierarchy::FBatchBase::Release

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 231 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FBatchBase::Release()
```

AST · строки 231–237

```
233 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
235   Операция — delete this
```

<a id="sym-942254"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 254 · prototype

```
PutFunctionType UE::DerivedData::FCacheStoreHierarchy::TBatchParams::Put()
```

Реализация для этой записи пока не установлена.

<a id="sym-942255"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 255 · prototype

```
GetFunctionType UE::DerivedData::FCacheStoreHierarchy::TBatchParams::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-942256"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::HasResponseData

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 256 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::TBatchParams::HasResponseData(const FGetResponse & Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-942257"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MergeFromResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 257 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MergeFromResponse(FGetResponse & OutResponse,const FGetResponse & Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-942258"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::ModifyPolicyForResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 258 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TBatchParams::ModifyPolicyForResponse(decltype(FGetRequest::Policy) & Policy,const FGetResponse & Response)
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-942259"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::FilterResponseByRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 259 · prototype

```
FGetResponse UE::DerivedData::FCacheStoreHierarchy::TBatchParams::FilterResponseByRequest(const FGetResponse & Response,const FGetRequest & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-942260"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MakePutRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 260 · prototype

```
FPutRequest UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MakePutRequest(const FGetResponse & Response,const FGetRequest & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-942261"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MakeGetRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 261 · prototype

```
FGetRequest UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MakeGetRequest(const FPutRequest & Request,int32 RequestIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-942262"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MeasureLogicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 262 · prototype

```
uint64 UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MeasureLogicalSize(const FGetResponse & Response)
```

Реализация для этой записи пока не установлена.

<a id="sym-942263"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MeasureLogicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 263 · prototype

```
uint64 UE::DerivedData::FCacheStoreHierarchy::TBatchParams::MeasureLogicalSize(const FPutRequest & Request)
```

Реализация для этой записи пока не установлена.

<a id="sym-942264"></a>

## UE::DerivedData::FCacheStoreHierarchy::TBatchParams::GetBatchType

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 264 · prototype

```
ERequestType UE::DerivedData::FCacheStoreHierarchy::TBatchParams::GetBatchType()
```

Реализация для этой записи пока не установлена.

<a id="sym-942265"></a>

## UE::DerivedData::ENUM_CLASS_FLAGS

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 288 · prototype

```
UE::DerivedData::ENUM_CLASS_FLAGS(FCacheStoreHierarchy::ECacheStoreNodeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-942266"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheStoreHierarchy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 292 · function

```
UE::DerivedData::FCacheStoreHierarchy::FCacheStoreHierarchy(ICacheStoreOwner * & OutOwner,ICacheStoreMaintainer * & OutMaintainer,TFunctionRef<void (IMemoryCacheStore * &)> MemoryCacheCreator)
```

AST · строки 292–301

```
298 Записывает в OutOwner значение this
299 Записывает в OutMaintainer значение this
300 Вызывает MemoryCacheCreator(MemoryCache)
```

<a id="sym-942267"></a>

## UE::DerivedData::FCacheStoreHierarchy::~FCacheStoreHierarchy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 303 · function

```
UE::DerivedData::FCacheStoreHierarchy::~FCacheStoreHierarchy()
```

AST · строки 303–336

```
306 Цикл с условием — while (!Nodes.IsEmpty())
308   Объявляет — const int32 NodeIndex = Nodes.Num() - 1;
309   Объявляет — FCacheStoreNode& Node = Nodes[NodeIndex];
311   Если (Node.AsyncCache != Node.Cache)
313     Операция — delete Node.AsyncCache
316     Записывает в Node.AsyncCache значение Node.Cache
318   Операция — delete Node.Cache
320   Если (Nodes.Num() <= NodeIndex)
323     Переходит к следующей итерации — continue;
326   Если (UNLIKELY(!Node.CacheStats.IsEmpty()))
328     Объявляет — FCacheStoreStats* Stats = Node.CacheStats[0];
329     Вызывает UE_LOGFMT(LogDerivedDataCache, Fatal, "Leaked stats for {Type} cache store '{Name}' with path '{Path}'.", Stats->Type, Stats->Name, Stats->Path)
334   Вызывает Nodes.Pop(EAllowShrinking::No)
```

<a id="sym-942268"></a>

## UE::DerivedData::FCacheStoreHierarchy::Add

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 338 · function

```
void UE::DerivedData::FCacheStoreHierarchy::Add(const FSharedString & Name,ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

AST · строки 338–347

```
340 Объявляет — TUniqueLock Lock(NodesMutex);
341 Вызывает checkf(!Algo::FindBy(Nodes, CacheStore, &FCacheStoreNode::Cache), TEXT("Attempting to add a cache store that was previously registered to the hierarchy."))
343 Объявляет — ILegacyCacheStore* AsyncCacheStore = EnumHasAnyFlags(Flags, ECacheStoreFlags::NativeAsync) ? CacheStore : CreateCacheStoreAsync(*this, CacheStore, /*MemoryCache*/ nullptr, /*bDeleteInnerCache*/ false);
345 Вызывает Nodes.Emplace(Name, CacheStore, Flags, ECacheStoreNodeFlags::None, AsyncCacheStore, TArray<FCacheStoreStats*>{})
346 Вызывает UpdateNodeFlags()
```

<a id="sym-942269"></a>

## UE::DerivedData::FCacheStoreHierarchy::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 349 · function

```
void UE::DerivedData::FCacheStoreHierarchy::SetFlags(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

AST · строки 349–358

```
353 Объявляет — TSharedLock Lock(NodesMutex);
354 Объявляет — FCacheStoreNode* Node = Algo::FindBy(Nodes, CacheStore, &FCacheStoreNode::Cache);
355 Вызывает checkf(!!Node, TEXT("Attempting to set flags on a cache store that is not registered to the hierarchy."))
356 Вызывает Node->SetCacheFlags(Flags)
357 Вызывает UpdateNodeFlags()
```

<a id="sym-942270"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemoveNotSafe

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 360 · function

```
void UE::DerivedData::FCacheStoreHierarchy::RemoveNotSafe(ILegacyCacheStore * CacheStore)
```

AST · строки 360–379

```
362 Объявляет — TUniqueLock Lock(NodesMutex);
363 Объявляет — FCacheStoreNode* Node = Algo::FindBy(Nodes, CacheStore, &FCacheStoreNode::Cache);
364 Вызывает checkf(!!Node, TEXT("Attempting to remove a cache store that is not registered to the hierarchy."))
365 Объявляет — const int32 NodeIndex = UE_PTRDIFF_TO_INT32(Node - Nodes.GetData());
366 Если (UNLIKELY(!Nodes[NodeIndex].CacheStats.IsEmpty()))
368   Объявляет — FCacheStoreStats* Stats = Nodes[NodeIndex].CacheStats[0];
369   Вызывает UE_LOGFMT(LogDerivedDataCache, Fatal, "Leaked stats for {Type} cache store '{Name}' with path '{Path}'.", Stats->Type, Stats->Name, Stats->Path)
373 Если (Node->AsyncCache != Node->Cache)
375   Операция — delete Node->AsyncCache
377 Вызывает Nodes.RemoveAt(NodeIndex)
378 Вызывает UpdateNodeFlags()
```

<a id="sym-942271"></a>

## UE::DerivedData::FCacheStoreHierarchy::HasAllFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 381 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::HasAllFlags(ECacheStoreFlags Flags) const
```

AST · строки 381–393

```
383 Объявляет — TSharedLock Lock(NodesMutex);
384 Объявляет — ECacheStoreFlags CombinedFlags = ECacheStoreFlags::None;
385 Перебор — for (const FCacheStoreNode& Node : Nodes)
387   Если (Node.Cache != MemoryCache)
389     Обновляет CombinedFlags операцией |= с Node.GetCacheFlags()
392 Возвращает EnumHasAllFlags(CombinedFlags, Flags)
```

<a id="sym-942272"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 395 · function

```
void UE::DerivedData::FCacheStoreHierarchy::AddMaintainer(ICacheStoreMaintainer * Maintainer)
```

AST · строки 395–399

```
397 Объявляет — TUniqueLock Lock(CacheStoreMaintainerMutex);
398 Вызывает CacheStoreMaintainers.Add(Maintainer)
```

<a id="sym-942273"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemoveMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 401 · function

```
void UE::DerivedData::FCacheStoreHierarchy::RemoveMaintainer(ICacheStoreMaintainer * Maintainer)
```

AST · строки 401–405

```
403 Объявляет — TUniqueLock Lock(CacheStoreMaintainerMutex);
404 Вызывает CacheStoreMaintainers.Remove(Maintainer)
```

<a id="sym-942274"></a>

## UE::DerivedData::FCacheStoreHierarchy::IsIdle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 407 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::IsIdle() const
```

AST · строки 407–411

```
409 Объявляет — TSharedLock Lock(CacheStoreMaintainerMutex);
410 Возвращает Algo::AllOf(CacheStoreMaintainers, &ICacheStoreMaintainer::IsIdle)
```

<a id="sym-942275"></a>

## UE::DerivedData::FCacheStoreHierarchy::BoostPriority

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 413 · function

```
void UE::DerivedData::FCacheStoreHierarchy::BoostPriority()
```

AST · строки 413–420

```
415 Объявляет — TSharedLock Lock(CacheStoreMaintainerMutex);
416 Перебор — for (ICacheStoreMaintainer* Maintainer : CacheStoreMaintainers)
418   Вызывает Maintainer->BoostPriority()
```

<a id="sym-942276"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddToAsyncTaskCounter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 422 · function

```
int32 UE::DerivedData::FCacheStoreHierarchy::AddToAsyncTaskCounter(int32 Value)
```

Возвращает результат AsyncTaskCounter.fetch_add с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает AsyncTaskCounter.fetch_add(Value)
```

<a id="sym-942277"></a>

## UE::DerivedData::FCacheStoreHierarchy::UpdateNodeFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 427 · function

```
void UE::DerivedData::FCacheStoreHierarchy::UpdateNodeFlags()
```

AST · строки 427–467

```
429 Объявляет — ECacheStoreNodeFlags OriginalCombinedFlags = CombinedNodeFlags.load();
431 Объявляет — ECacheStoreNodeFlags StoreFlags = ECacheStoreNodeFlags::None;
432 Цикл — for (int32 Index = 0, Count = Nodes.Num(); Index < Count; ++Index)
434   Объявляет — FCacheStoreNode& Node = Nodes[Index];
435   Записывает в Node.NodeFlags значение StoreFlags
436   Объявляет — ECacheStoreFlags CacheFlags = Node.GetCacheFlags();
437   Если (EnumHasAllFlags(CacheFlags, ECacheStoreFlags::Store | ECacheStoreFlags::Local))
439     Обновляет StoreFlags операцией |= с ECacheStoreNodeFlags::HasStoreLocalNode
441   Если (EnumHasAllFlags(CacheFlags, ECacheStoreFlags::Store | ECacheStoreFlags::Remote))
443     Обновляет StoreFlags операцией |= с ECacheStoreNodeFlags::HasStoreRemoteNode
447 Объявляет — ECacheStoreNodeFlags QueryFlags = ECacheStoreNodeFlags::None;
448 Цикл — for (int32 Index = Nodes.Num() - 1; Index >= 0; --Index)
450   Объявляет — FCacheStoreNode& Node = Nodes[Index];
451   Обновляет Node.NodeFlags операцией |= с QueryFlags
452   Объявляет — ECacheStoreFlags CacheFlags = Node.GetCacheFlags();
453   Если (EnumHasAllFlags(CacheFlags, ECacheStoreFlags::Query | ECacheStoreFlags::Local))
455     Обновляет QueryFlags операцией |= с ECacheStoreNodeFlags::HasQueryLocalNode
457   Если (EnumHasAllFlags(CacheFlags, ECacheStoreFlags::Query | ECacheStoreFlags::Remote))
459     Обновляет QueryFlags операцией |= с ECacheStoreNodeFlags::HasQueryRemoteNode
463 Если (!CombinedNodeFlags.compare_exchange_strong(OriginalCombinedFlags, StoreFlags | QueryFlags))
465   Вызывает UpdateNodeFlags()
```

<a id="sym-942278"></a>

## UE::DerivedData::FCacheStoreHierarchy::CreateStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 469 · function

```
ICacheStoreStats * UE::DerivedData::FCacheStoreHierarchy::CreateStats(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags,FStringView Type,FStringView Name,FStringView Path)
```

AST · строки 469–490

```
471 Объявляет — TUniqueLock Lock(NodesMutex);
472 Перебор — for (FCacheStoreNode& Node : Nodes)
474   Если (Node.Cache == CacheStore)
476     Объявляет — TUniquePtr<FCacheStoreStats> StoreStats(new FCacheStoreStats(CacheStats, Flags, Type, Name, Path));
477     Вызывает Node.CacheStats.Emplace(StoreStats.Get())
479     Объявляет — TUniqueLock StatsLock(CacheStats.Mutex);
480     Вызывает CacheStats.StoreStats.Emplace(MoveTemp(StoreStats))
482     Возвращает Node.CacheStats.Last()
485 Цикл — for (;;)
487   Вызывает UE_LOGFMT(LogDerivedDataCache, Fatal, "Failed to find {Type} cache store '{Name}' with path '{Path}' when creating stats.", Type, Name, Path)
```

<a id="sym-942279"></a>

## UE::DerivedData::FCacheStoreHierarchy::DestroyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 492 · function

```
void UE::DerivedData::FCacheStoreHierarchy::DestroyStats(ICacheStoreStats * Stats)
```

AST · строки 492–510

```
494 Объявляет — TUniqueLock Lock(NodesMutex);
495 Перебор — for (FCacheStoreNode& Node : Nodes)
497   Если (Node.CacheStats.RemoveSingle((FCacheStoreStats*)Stats))
499     Объявляет — TUniqueLock StatsLock(CacheStats.Mutex);
500     Вызывает CacheStats.StoreStats.RemoveAll([Stats](TUniquePtr<FCacheStoreStats>& Match) { return Match.Get() == (FCacheStoreStats*)Stats; })
504     Завершает вызов без значения
507 Вызывает UE_LOGFMT(LogDerivedDataCache, Fatal, "Failed to find {Type} cache store '{Name}' with path '{Path}' when destroying stats.", Stats->GetType(), Stats->GetName(), Stats->GetPath())
```

<a id="sym-942280"></a>

## UE::DerivedData::FCacheStoreHierarchy::DestroyStats::__anon2bd610520102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 501 · function

```
UE::DerivedData::FCacheStoreHierarchy::DestroyStats::__anon2bd610520102(TUniquePtr<FCacheStoreStats>& Match)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [Stats]
502 Возвращает Match.Get() == (FCacheStoreStats*)Stats
```

<a id="sym-942281"></a>

## UE::DerivedData::FCacheStoreHierarchy::LegacyResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 512 · function

```
void UE::DerivedData::FCacheStoreHierarchy::LegacyResourceStats(TArray<FDerivedDataCacheResourceStat> & OutStats) const
```

AST · строки 512–608

```
514 Ветка препроцессора — #if ENABLE_COOK_STATS
515   Операция — using FCallStats = FCookStats::CallStats;
516   Операция — using EHitOrMiss = FCallStats::EHitOrMiss;
517   Операция — using EStatType = FCallStats::EStatType;
519   Объявляет — TArray<const FCacheBucketStats*, TInlineAllocator<64>> Buckets;
521   Объявляет — TUniqueLock StatsLock(CacheStats.Mutex);
522   Перебор — for (const TUniquePtr<FCacheBucketStats>& Bucket : CacheStats.BucketStats)
524     Вызывает Buckets.Add(Bucket.Get())
528   Объявляет — TMap<FString, int32> BucketNameToIndex;
530   Перебор — for (const FCacheBucketStats* BucketStats : Buckets)
532     Объявляет — TUniqueLock Lock(BucketStats->Mutex);
534     Объявляет — TStringBuilder<64> DisplayName;
535     Вызывает BucketStats->Bucket.ToDisplayName(DisplayName)
536     Объявляет — FString BucketName(DisplayName);
538     Объявляет — int32 Index;
539     Если (const int32* IndexPtr = BucketNameToIndex.Find(BucketName))
541       Записывает в Index значение *IndexPtr
543     Иначе
545       Записывает в Index значение OutStats.Emplace(BucketName)
546       Вызывает BucketNameToIndex.Add(BucketName, Index)
549     Объявляет — const int64 BuildCycles = BucketStats->GetStats.GetAccumulatedValueAnyThread(EHitOrMiss::Miss, EStatType::Cycles) + BucketStats->PutStats.GetAccumulatedValueAnyThread(EHitOrMiss::Hit, EStatType::Cycles);
552     Обновляет OutStats[Index] операцией += с FDerivedDataCacheResourceStat(BucketName, /*bIsGameThreadTime*/ false, double(BucketStats->GetStats.GetAccumulatedValueAnyThread(EHitOrMiss::Hit, EStatType::Cycles)) * FPlatformTime::GetSecondsPerCycle(), double(BucketStats->GetStats.GetAccumulatedValueAnyThread(EHitOrMiss::Hit, EStatType::Bytes)) / 1024.0 / 1024.0, BucketStats->GetStats.GetAccumulatedValueAnyThread(EHitOrMiss::Hit, EStatType::Counter), double(BuildCycles) * FPlatformTime::GetSecondsPerCycle(), double(BucketStats->PutStats.GetAccumulatedValueAnyThread(EHitOrMiss::Miss, EStatType::Bytes)) / 1024.0 / 1024.0, BucketStats->PutStats.GetAccumulatedValueAnyThread(EHitOrMiss::Hit, EStatType::Counter))
560     Объявляет — const int64 MainThreadCycles = BucketStats->GetStats.GetAccumulatedValue(EHitOrMiss::Hit, EStatType::Cycles, /*bIsInGameThread*/ true) + BucketStats->GetStats.GetAccumulatedValue(EHitOrMiss::Miss, EStatType::Cycles, /*bIsInGameThread*/ true) + BucketStats->PutStats.GetAccumulatedValue(EHitOrMiss::Hit, EStatType::Cycles, /*bIsInGameThread*/ true) + BucketStats->PutStats.GetAccumulatedValue(EHitOrMiss::Miss, EStatType::Cycles, /*bIsInGameThread*/ true);
565     Обновляет OutStats[Index].GameThreadTimeSec операцией += с double(MainThreadCycles) * FPlatformTime::GetSecondsPerCycle()
569   Объявляет — TArray<FDerivedDataCacheResourceStat> ResourceStats;
570   Вызывает GatherDerivedDataCacheResourceStats(ResourceStats)
572   Объявляет — TMultiMap<FString, int32> LegacyNameToIndex;
573   Цикл — for (auto It = ResourceStats.CreateConstIterator(); It; ++It)
575     Если (int32 ParenIndex; It->AssetType.FindChar(TEXT('('), ParenIndex))
577       Вызывает LegacyNameToIndex.Add(It->AssetType.Left(ParenIndex - 1), It.GetIndex())
579     Иначе
581       Вызывает LegacyNameToIndex.Add(It->AssetType, It.GetIndex())
585   Перебор — for (FDerivedDataCacheResourceStat& Stat : OutStats)
587     Объявляет — double ResourceBuildTimeSec = 0.0;
588     Объявляет — double ResourceGameThreadTimeSec = 0.0;
590     Объявляет — TArray<int32, TInlineAllocator<4>> ResourceStatsForType;
591     Вызывает LegacyNameToIndex.MultiFind(Stat.AssetType, ResourceStatsForType)
592     Перебор — for (int32 Index : ResourceStatsForType)
594       Объявляет — const FDerivedDataCacheResourceStat& ResourceStat = ResourceStats[Index];
595       Обновляет ResourceBuildTimeSec операцией += с ResourceStat.BuildTimeSec
596       Обновляет ResourceGameThreadTimeSec операцией += с ResourceStat.GameThreadTimeSec
599     Обновляет Stat.BuildTimeSec операцией += с ResourceBuildTimeSec
600     Если (Stat.GameThreadTimeSec < ResourceGameThreadTimeSec)
604       Обновляет Stat.GameThreadTimeSec операцией += с ResourceGameThreadTimeSec - Stat.GameThreadTimeSec
```

<a id="sym-942282"></a>

## UE::DerivedData::FCacheStoreHierarchy::WaitForIdle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 610 · function

```
void UE::DerivedData::FCacheStoreHierarchy::WaitForIdle() const
```

AST · строки 610–626

```
612 Объявляет — const double StartTime = FPlatformTime::Seconds();
613 Объявляет — double LastPrint = StartTime;
614 Цикл с условием — while (const int32 Counter = AsyncTaskCounter.load(std::memory_order_relaxed))
616   Вызывает check(Counter > 0)
617   Вызывает FPlatformProcess::Sleep(0.1f)
618   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
619   Если (CurrentTime - LastPrint > 5.0)
621     Вызывает UE_LOGFMT(LogDerivedDataCache, Log, "Waited {WaitTime}s for Derived Data Dache to finish {TaskCount} tasks...", int32(CurrentTime - StartTime), Counter)
623     Записывает в LastPrint значение CurrentTime
```

<a id="sym-942283"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddPolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 628 · function

```
FCacheRecordPolicy UE::DerivedData::FCacheStoreHierarchy::AddPolicy(const FCacheRecordPolicy & BasePolicy,ECachePolicy Policy)
```

AST · строки 628–631

```
630 Возвращает BasePolicy.Transform([Policy](ECachePolicy P) { return P | Policy; })
```

<a id="sym-942284"></a>

## UE::DerivedData::FCacheStoreHierarchy::AddPolicy::__anon2bd610520202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 630 · function

```
UE::DerivedData::FCacheStoreHierarchy::AddPolicy::__anon2bd610520202(ECachePolicy P)
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — [Policy]
630 Возвращает P | Policy
```

<a id="sym-942285"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemovePolicy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 633 · function

```
FCacheRecordPolicy UE::DerivedData::FCacheStoreHierarchy::RemovePolicy(const FCacheRecordPolicy & BasePolicy,ECachePolicy Policy)
```

AST · строки 633–636

```
635 Возвращает BasePolicy.Transform([Policy](ECachePolicy P) { return P & ~Policy; })
```

<a id="sym-942286"></a>

## UE::DerivedData::FCacheStoreHierarchy::RemovePolicy::__anon2bd610520302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 635 · function

```
UE::DerivedData::FCacheStoreHierarchy::RemovePolicy::__anon2bd610520302(ECachePolicy P)
```

Лямбда AST · строки 635–635

```
635 Захват лямбды — [Policy]
635 Возвращает P & ~Policy
```

<a id="sym-942287"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanQuery

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 638 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::CanQuery(const ECachePolicy Policy,const ECacheStoreFlags Flags)
```

AST · строки 638–644

```
640 Объявляет — const ECacheStoreFlags LocationFlags = (EnumHasAnyFlags(Policy, ECachePolicy::QueryLocal) ? ECacheStoreFlags::Local : ECacheStoreFlags::None) | (EnumHasAnyFlags(Policy, ECachePolicy::QueryRemote) ? ECacheStoreFlags::Remote : ECacheStoreFlags::None);
643 Возвращает EnumHasAnyFlags(Flags, LocationFlags) && EnumHasAnyFlags(Flags, ECacheStoreFlags::Query)
```

<a id="sym-942288"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanStore

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 646 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::CanStore(const ECachePolicy Policy,const ECacheStoreFlags Flags)
```

AST · строки 646–652

```
648 Объявляет — const ECacheStoreFlags LocationFlags = (EnumHasAnyFlags(Policy, ECachePolicy::StoreLocal) ? ECacheStoreFlags::Local : ECacheStoreFlags::None) | (EnumHasAnyFlags(Policy, ECachePolicy::StoreRemote) ? ECacheStoreFlags::Remote : ECacheStoreFlags::None);
651 Возвращает EnumHasAnyFlags(Flags, LocationFlags) && EnumHasAnyFlags(Flags, ECacheStoreFlags::Store)
```

<a id="sym-942289"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanStoreIfOk

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 654 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::CanStoreIfOk(const ECachePolicy Policy,const ECacheStoreNodeFlags Flags)
```

AST · строки 654–660

```
656 Объявляет — const ECacheStoreNodeFlags LocationFlags = (EnumHasAnyFlags(Policy, ECachePolicy::StoreLocal) ? ECacheStoreNodeFlags::HasStoreLocalNode : ECacheStoreNodeFlags::None) | (EnumHasAnyFlags(Policy, ECachePolicy::StoreRemote) ? ECacheStoreNodeFlags::HasStoreRemoteNode : ECacheStoreNodeFlags::None);
659 Возвращает EnumHasAnyFlags(Flags, LocationFlags)
```

<a id="sym-942290"></a>

## UE::DerivedData::FCacheStoreHierarchy::CanQueryIfError

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 662 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::CanQueryIfError(const ECachePolicy Policy,const ECacheStoreNodeFlags Flags)
```

AST · строки 662–668

```
664 Объявляет — const ECacheStoreNodeFlags LocationFlags = (EnumHasAnyFlags(Policy, ECachePolicy::QueryLocal) ? ECacheStoreNodeFlags::HasQueryLocalNode : ECacheStoreNodeFlags::None) | (EnumHasAnyFlags(Policy, ECachePolicy::QueryRemote) ? ECacheStoreNodeFlags::HasQueryRemoteNode : ECacheStoreNodeFlags::None);
667 Возвращает EnumHasAnyFlags(Flags, LocationFlags)
```

<a id="sym-942291"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 688 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::Begin(FCacheStoreHierarchy & Hierarchy,TConstArrayView<FPutRequest> Requests,IRequestOwner & Owner,FOnPutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942299)

<a id="sym-942292"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::TPutBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 695 · function

```
UE::DerivedData::FCacheStoreHierarchy::TPutBatch::TPutBatch(FCacheStoreHierarchy & InHierarchy,const TConstArrayView<FPutRequest> InRequests,IRequestOwner & InOwner,FOnPutComplete && InOnComplete)
```

AST · строки 695–708

```
700 Инициализирует — : Hierarchy(InHierarchy) , Requests(InRequests) , BatchOwner(InOwner) , OnComplete(MoveTemp(InOnComplete)) , AsyncOwner(FPlatformMath::Min(InOwner.GetPriority(), EPriority::Highest))
706 Вызывает AsyncOwner.KeepAlive()
707 Вызывает States.SetNum(Requests.Num())
```

<a id="sym-942293"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 710 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchRequests()
```

[Разбор связанной реализации](symbols-0943.md#sym-942300)

<a id="sym-942294"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchGetRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 712 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchGetRequests()
```

[Разбор связанной реализации](symbols-0943.md#sym-942301)

<a id="sym-942295"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompleteGetRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 713 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompleteGetRequest(FGetResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942303)

<a id="sym-942296"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 715 · prototype

```
bool UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests()
```

[Разбор связанной реализации](symbols-0943.md#sym-942304)

<a id="sym-942297"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompletePutRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 716 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompletePutRequest(FPutResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942307)

<a id="sym-942298"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::FinishRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 718 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::FinishRequest(FPutResponse && Response,const FPutRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942308)

<a id="sym-942299"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 740 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::Begin(FCacheStoreHierarchy & InHierarchy,const TConstArrayView<FPutRequest> InRequests,IRequestOwner & InOwner,FOnPutComplete && InOnComplete)
```

Границы Ctags · строки 740–753

```
746 Если (InRequests.IsEmpty() || !EnumHasAnyFlags(InHierarchy.CombinedNodeFlags.load(), ECacheStoreNodeFlags::HasStoreNode))
748   Возвращает CompleteWithStatus(InRequests, InOnComplete, EStatus::Error)
751 Объявляет — TRefCountPtr<TPutBatch> State = new TPutBatch(InHierarchy, InRequests, InOwner, MoveTemp(InOnComplete));
752 Вызывает State->DispatchRequests()
```

<a id="sym-942300"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 756 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchRequests()
```

Границы Ctags · строки 756–781

```
758 Объявляет — TSharedLock Lock(Hierarchy.NodesMutex);
759 Объявляет — FDynamicRequestBarrier Barrier;
761 Цикл — for (const int32 NodeCount = Hierarchy.Nodes.Num(); NodePutIndex < NodeCount && !BatchOwner.IsCanceled(); ++NodePutIndex)
763   Если (DispatchGetRequests() || DispatchPutRequests())
765     Завершает вызов без значения
767   Вызывает Barrier.Begin(BatchOwner)
770 Объявляет — int32 RequestIndex = 0;
771 Перебор — for (const FPutRequest& Request : Requests)
773   Объявляет — const FRequestState& State = States[RequestIndex];
774   Если (!State.bFinished)
776     Объявляет — const EStatus Status = BatchOwner.IsCanceled() ? EStatus::Canceled : (State.bOk ? EStatus::Ok : EStatus::Error);
777     Вызывает FinishRequest(Request.MakeResponse(Status), Request)
779   Операция — ++RequestIndex
```

<a id="sym-942301"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchGetRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 784 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchGetRequests()
```

Границы Ctags · строки 784–825

```
786 Если (NodeGetIndex >= NodePutIndex)
788   Возвращает false
791 Записывает в NodeGetIndex значение NodePutIndex
793 Объявляет — const FCacheStoreNode& Node = Hierarchy.Nodes[NodeGetIndex];
794 Объявляет — ECacheStoreFlags CacheFlags = Node.GetCacheFlags();
795 Если (!EnumHasAnyFlags(CacheFlags, ECacheStoreFlags::StopPutStore))
797   Возвращает false
800 Объявляет — TArray<FGetRequest, TInlineAllocator<1>> NodeRequests;
801 Вызывает NodeRequests.Reserve(Requests.Num())
803 Объявляет — int32 RequestIndex = 0;
804 Перебор — for (const FPutRequest& Request : Requests)
806   Если (!States[RequestIndex].bStop && CanQuery(GetCombinedPolicy(Request.Policy), CacheFlags))
808     Вызывает NodeRequests.Add(MakeGetRequest(Request, RequestIndex))
810   Операция — ++RequestIndex
813 Если (const int32 NodeRequestsCount = NodeRequests.Num())
815   Вызывает RemainingRequestCount.Reset(NodeRequestsCount + 1)
816   Вызывает Invoke(Get(), Node.Cache, NodeRequests, BatchOwner, [State = TRefCountPtr(this)](FGetResponse&& Response) { State->CompleteGetRequest(MoveTemp(Response)); })
821   Возвращает !RemainingRequestCount.Signal()
824 Возвращает false
```

<a id="sym-942302"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchGetRequests::__anon2bd610520402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 818 · function

```
UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchGetRequests::__anon2bd610520402(FGetResponse&& Response)
```

Лямбда AST · строки 818–820

```
817 Захват лямбды — [State = TRefCountPtr(this)]
819 Вызывает State->CompleteGetRequest(MoveTemp(Response))
```

<a id="sym-942303"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompleteGetRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 828 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompleteGetRequest(FGetResponse && Response)
```

Границы Ctags · строки 828–847

```
830 Если (Response.Status == EStatus::Ok)
832   Объявляет — const int32 RequestIndex = int32(Response.UserData);
833   Объявляет — FRequestState& State = States[RequestIndex];
834   Вызывает check(!State.bStop)
835   Записывает в State.bStop значение true
836   Если (!State.bFinished)
838     Записывает в State.bFinished значение true
839     Объявляет — const FPutRequest& Request = Requests[RequestIndex];
840     Вызывает FinishRequest(Request.MakeResponse(Response.Status), Request)
843 Если (RemainingRequestCount.Signal())
845   Вызывает DispatchRequests()
```

<a id="sym-942304"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 850 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests()
```

Границы Ctags · строки 850–895

```
852 Объявляет — const FCacheStoreNode& Node = Hierarchy.Nodes[NodePutIndex];
853 Объявляет — ECacheStoreFlags CacheFlags = Node.GetCacheFlags();
854 Если (!EnumHasAnyFlags(CacheFlags, ECacheStoreFlags::Store))
856   Возвращает false
859 Объявляет — TArray<FPutRequest, TInlineAllocator<1>> NodeRequests;
860 Объявляет — TArray<FPutRequest, TInlineAllocator<1>> AsyncNodeRequests;
862 Объявляет — const int32 RequestCount = Requests.Num();
863 Вызывает NodeRequests.Reserve(RequestCount)
864 Вызывает AsyncNodeRequests.Reserve(RequestCount)
866 Объявляет — int32 RequestIndex = 0;
867 Перебор — for (const FPutRequest& Request : Requests)
869   Объявляет — const FRequestState& State = States[RequestIndex];
870   Если (!State.bStop && CanStore(GetCombinedPolicy(Request.Policy), CacheFlags))
872     Записывает в (State.bFinished ? AsyncNodeRequests : NodeRequests).Add_GetRef(Request).UserData значение uint64(RequestIndex)
874   Операция — ++RequestIndex
877 Если (!AsyncNodeRequests.IsEmpty())
879   Объявляет — FRequestBarrier Barrier(AsyncOwner);
880   Вызывает Invoke(Put(), Node.AsyncCache, AsyncNodeRequests, AsyncOwner, [](auto&&){})
883 Если (const int32 NodeRequestsCount = NodeRequests.Num())
885   Вызывает RemainingRequestCount.Reset(NodeRequestsCount + 1)
886   Вызывает Invoke(Put(), Node.Cache, NodeRequests, BatchOwner, [State = TRefCountPtr(this)](FPutResponse&& Response) { State->CompletePutRequest(MoveTemp(Response)); })
891   Возвращает !RemainingRequestCount.Signal()
894 Возвращает false
```

<a id="sym-942305"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests::__anon2bd610520502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 880 · function

```
UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests::__anon2bd610520502(auto&&)
```

Лямбда AST · строки 880–880

```
880 Захват лямбды — []
880 Пустое тело функции.
```

<a id="sym-942306"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests::__anon2bd610520602

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 888 · function

```
UE::DerivedData::FCacheStoreHierarchy::TPutBatch::DispatchPutRequests::__anon2bd610520602(FPutResponse&& Response)
```

Лямбда AST · строки 888–890

```
887 Захват лямбды — [State = TRefCountPtr(this)]
889 Вызывает State->CompletePutRequest(MoveTemp(Response))
```

<a id="sym-942307"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompletePutRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 898 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::CompletePutRequest(FPutResponse && Response)
```

Границы Ctags · строки 898–924

```
900 Если (Response.Status == EStatus::Ok)
902   Объявляет — const int32 RequestIndex = int32(Response.UserData);
903   Объявляет — FRequestState& State = States[RequestIndex];
904   Записывает в State.bOk значение true
905   Вызывает check(!State.bFinished)
906   Объявляет — bool bCanQuery;
908   Объявляет — TSharedLock Lock(Hierarchy.NodesMutex);
909   Записывает в bCanQuery значение EnumHasAnyFlags(Hierarchy.Nodes[NodePutIndex].GetCacheFlags(), ECacheStoreFlags::Query)
911   Если (bCanQuery)
913     Записывает в State.bFinished значение true
914     Объявляет — const FPutRequest& Request = Requests[RequestIndex];
915     Записывает в Response.UserData значение Request.UserData
916     Вызывает FinishRequest(MoveTemp(Response), Request)
919 Если (RemainingRequestCount.Signal())
921   Операция — ++NodePutIndex
922   Вызывает DispatchRequests()
```

<a id="sym-942308"></a>

## UE::DerivedData::FCacheStoreHierarchy::TPutBatch::FinishRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 927 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TPutBatch::FinishRequest(FPutResponse && Response,const FPutRequest & Request)
```

Границы Ctags · строки 927–931

```
929 Вызывает Hierarchy.RecordStats(GetCacheKey(Response).Bucket, GetBatchType(), ERequestOp::Put, Response.Status, 0, MeasureLogicalSize(Request))
930 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942309"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 955 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::Begin(FCacheStoreHierarchy & Hierarchy,TConstArrayView<FGetRequest> Requests,IRequestOwner & Owner,FOnGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942314)

<a id="sym-942310"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::TGetBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 962 · function

```
UE::DerivedData::FCacheStoreHierarchy::TGetBatch::TGetBatch(FCacheStoreHierarchy & InHierarchy,const TConstArrayView<FGetRequest> InRequests,IRequestOwner & InOwner,FOnGetComplete && InOnComplete)
```

AST · строки 962–978

```
967 Инициализирует — : Hierarchy(InHierarchy) , OnComplete(MoveTemp(InOnComplete)) , Owner(InOwner) , AsyncOwner(FPlatformMath::Min(InOwner.GetPriority(), EPriority::Highest))
972 Вызывает AsyncOwner.KeepAlive()
973 Вызывает States.Reserve(InRequests.Num())
974 Перебор — for (const FGetRequest& Request : InRequests)
976   Вызывает States.Add({Request, Request.MakeResponse(EStatus::Error)})
```

<a id="sym-942311"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 980 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests()
```

[Разбор связанной реализации](symbols-0943.md#sym-942315)

<a id="sym-942312"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::CompleteRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 981 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::CompleteRequest(FGetResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942318)

<a id="sym-942313"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::FinishRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 983 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::FinishRequest(FGetResponse && Response,const FGetRequest & Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942320)

<a id="sym-942314"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1002 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::Begin(FCacheStoreHierarchy & InHierarchy,const TConstArrayView<FGetRequest> InRequests,IRequestOwner & InOwner,FOnGetComplete && InOnComplete)
```

Границы Ctags · строки 1002–1015

```
1008 Если (InRequests.IsEmpty() || !EnumHasAnyFlags(InHierarchy.CombinedNodeFlags.load(), ECacheStoreNodeFlags::HasQueryNode))
1010   Возвращает CompleteWithStatus(InRequests, InOnComplete, EStatus::Error)
1013 Объявляет — TRefCountPtr<TGetBatch> State = new TGetBatch(InHierarchy, InRequests, InOwner, MoveTemp(InOnComplete));
1014 Вызывает State->DispatchRequests()
```

<a id="sym-942315"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1018 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests()
```

Границы Ctags с фрагментами · строки 1018–1124

```
1020 Объявляет — TSharedLock Lock(Hierarchy.NodesMutex);
1021 Объявляет — FDynamicRequestBarrier Barrier;
1023 Объявляет — TArray<FGetRequest, TInlineAllocator<8>> NodeRequests;
1024 Объявляет — TArray<FPutRequest, TInlineAllocator<8>> AsyncNodeRequests;
1026 Объявляет — const int32 RequestCount = States.Num();
1027 Вызывает NodeRequests.Reserve(RequestCount)
1028 Вызывает AsyncNodeRequests.Reserve(RequestCount)
1030 Цикл — for (const int32 NodeCount = Hierarchy.Nodes.Num(); !Owner.IsCanceled();)
1032   Объявляет — const int32 NodeIndex = Algo::MinElementBy(States, &FState::NodeIndex)->NodeIndex;
1033   Если (NodeIndex >= NodeCount)
1035     Выходит из ближайшего цикла или switch — break;
1038   Объявляет — const FCacheStoreNode& Node = Hierarchy.Nodes[NodeIndex];
1039   Объявляет — ECacheStoreFlags CacheFlags = Node.GetCacheFlags();
1041   Объявляет — uint64 StateIndex = 0;
1042   Перебор — for (FState& State : States)
1044     Операция — ON_SCOPE_EXIT { ++StateIndex; }
1046     Если (NodeIndex < State.NodeIndex)
1048       Переходит к следующей итерации — continue;
1051     Объявляет — const FGetRequest& Request = State.Request;
1052     Объявляет — const FGetResponse& Response = State.Response;
1053     Если (Response.Status == EStatus::Ok)
1055       Если (HasResponseData(Response) && CanStore(GetCombinedPolicy(Request.Policy), CacheFlags))
1057         Вызывает AsyncNodeRequests.Add(MakePutRequest(Response, Request))
1058         Операция — ++State.NodeIndex
1060       Иначе
1060         Если (EnumHasAnyFlags(CacheFlags, ECacheStoreFlags::StopGetStore) && CanQuery(GetCombinedPolicy(Request.Policy), CacheFlags))
1062           Вызывает NodeRequests.Add({Request.Name, Request.Key, AddPolicy(Request.Policy, ECachePolicy::SkipData), StateIndex})
1064         Иначе
1066           Операция — ++State.NodeIndex
1069     Иначе
1071       Если (const ECachePolicy CombinedPolicy = GetCombinedPolicy(Request.Policy); CanQuery(CombinedPolicy, CacheFlags))
1073         Объявляет — auto Policy = Request.Policy;
1074         Если (CanStoreIfOk(CombinedPolicy, Node.NodeFlags))
1076           Записывает в Policy значение RemovePolicy(Policy, ECachePolicy::SkipData | ECachePolicy::SkipMeta)
1078         Если (CanQueryIfError(CombinedPolicy, Node.NodeFlags))
1080           Записывает в Policy значение AddPolicy(Policy, ECachePolicy::PartialRecord)
1082         Вызывает ModifyPolicyForResponse(Policy, Response)
1083         Вызывает NodeRequests.Add({Request.Name, Request.Key, Policy, StateIndex})
1085       Иначе
1087         Операция — ++State.NodeIndex
1092   Если (!AsyncNodeRequests.IsEmpty())
1094     Объявляет — FRequestBarrier AsyncBarrier(AsyncOwner);
1095     Вызывает Invoke(Put(), Node.AsyncCache, AsyncNodeRequests, AsyncOwner, [](auto&&){})
1096     Вызывает AsyncNodeRequests.Reset()
1099   Если (const int32 NodeRequestsCount = NodeRequests.Num())
1101     Вызывает RemainingRequestCount.Reset(NodeRequestsCount + 1)
1102     Вызывает Invoke(Get(), Node.Cache, NodeRequests, Owner, [State = TRefCountPtr(this)](FGetResponse&& Response) { State->CompleteRequest(MoveTemp(Response)); })
1107     Вызывает NodeRequests.Reset()
1108     Если (!RemainingRequestCount.Signal())
1110       Завершает вызов без значения
1114   Вызывает Barrier.Begin(Owner)
1117 Перебор — for (FState& State : States)
1119   Если (State.Response.Status != EStatus::Ok)
1121     Вызывает FinishRequest(FilterResponseByRequest(State.Response, State.Request), State.Request)
```

<a id="sym-942316"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests::__anon2bd610520702

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1095 · function

```
UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests::__anon2bd610520702(auto&&)
```

Лямбда AST · строки 1095–1095

```
1095 Захват лямбды — []
1095 Пустое тело функции.
```

<a id="sym-942317"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests::__anon2bd610520802

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1104 · function

```
UE::DerivedData::FCacheStoreHierarchy::TGetBatch::DispatchRequests::__anon2bd610520802(FGetResponse&& Response)
```

Лямбда AST · строки 1104–1106

```
1103 Захват лямбды — [State = TRefCountPtr(this)]
1105 Вызывает State->CompleteRequest(MoveTemp(Response))
```

<a id="sym-942318"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::CompleteRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1127 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::CompleteRequest(FGetResponse && Response)
```

Границы Ctags с фрагментами · строки 1127–1192

```
1129 Операция — ON_SCOPE_EXIT { if (RemainingRequestCount.Signal()) { DispatchRequests(); } }
1137 Объявляет — FState& State = States[int32(Response.UserData)];
1138 Записывает в Response.UserData значение State.Request.UserData
1139 Объявляет — const EStatus PreviousStatus = State.Response.Status;
1140 Объявляет — const int32 PreviousNodeIndex = State.NodeIndex;
1143 Если (!MergeFromResponse(State.Response, Response))
1145   Завершает вызов без значения
1148 Объявляет — TSharedLock Lock(Hierarchy.NodesMutex);
1150 Объявляет — const FCacheStoreNode& Node = Hierarchy.Nodes[State.NodeIndex];
1151 Объявляет — const bool bFirstOk = State.Response.Status == EStatus::Ok && PreviousStatus == EStatus::Error;
1152 Объявляет — const bool bLastQuery = bFirstOk || !CanQueryIfError(GetCombinedPolicy(State.Request.Policy), Node.NodeFlags);
1154 Если (bLastQuery && CanStoreIfOk(GetCombinedPolicy(State.Request.Policy), Node.NodeFlags) && HasResponseData(State.Response))
1157   Объявляет — FPutRequest PutRequest = MakePutRequest(State.Response, State.Request);
1158   Записывает в PutRequest.Policy значение RemovePolicy(PutRequest.Policy, ECachePolicy::Query)
1159   Цикл — for (int32 PutNodeIndex = 0; PutNodeIndex < PreviousNodeIndex; ++PutNodeIndex)
1161     Объявляет — const FCacheStoreNode& PutNode = Hierarchy.Nodes[PutNodeIndex];
1162     Если (CanStore(GetCombinedPolicy(State.Request.Policy), PutNode.GetCacheFlags()))
1164       Объявляет — FRequestBarrier AsyncBarrier(AsyncOwner);
1165       Вызывает Invoke(Put(), PutNode.AsyncCache, MakeArrayView(&PutRequest, 1), AsyncOwner, [](auto&&){})
1170 Если (bFirstOk)
1173   Вызывает FinishRequest(FilterResponseByRequest(State.Response, State.Request), State.Request)
1176 Если (Response.Status == EStatus::Ok)
1178   Если (EnumHasAnyFlags(Node.GetCacheFlags(), ECacheStoreFlags::StopGetStore))
1181     Записывает в State.Request.Policy значение RemovePolicy(State.Request.Policy, ECachePolicy::Default)
1183   Иначе
1187     Записывает в State.Request.Policy значение RemovePolicy(State.Request.Policy, ECachePolicy::Remote)
1191 Операция — ++State.NodeIndex
```

<a id="sym-942319"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::CompleteRequest::__anon2bd610520902

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1165 · function

```
UE::DerivedData::FCacheStoreHierarchy::TGetBatch::CompleteRequest::__anon2bd610520902(auto&&)
```

Лямбда AST · строки 1165–1165

```
1165 Захват лямбды — []
1165 Пустое тело функции.
```

<a id="sym-942320"></a>

## UE::DerivedData::FCacheStoreHierarchy::TGetBatch::FinishRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1195 · function

```
void UE::DerivedData::FCacheStoreHierarchy::TGetBatch::FinishRequest(FGetResponse && Response,const FGetRequest & Request)
```

Границы Ctags · строки 1195–1199

```
1197 Вызывает Hierarchy.RecordStats(Request.Key.Bucket, GetBatchType(), ERequestOp::Get, Response.Status, MeasureLogicalSize(Response), 0)
1198 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942321"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1204 · function

```
PutFunctionType UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::Put()
```

Применяет унарный оператор & к ICacheStore::Put и возвращает результат.

Границы Ctags · строки 1204–1207

```
1206 Возвращает &ICacheStore::Put
```

<a id="sym-942322"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1210 · function

```
GetFunctionType UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::Get()
```

Применяет унарный оператор & к ICacheStore::Get и возвращает результат.

Границы Ctags · строки 1210–1213

```
1212 Возвращает &ICacheStore::Get
```

<a id="sym-942323"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::HasResponseData

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1216 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::HasResponseData(const FCacheGetResponse & Response)
```

Границы Ctags · строки 1216–1219

```
1218 Возвращает Algo::AnyOf(Response.Record.GetValues(), &FValue::HasData) || Response.Record.GetMeta()
```

<a id="sym-942324"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MergeFromResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1222 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MergeFromResponse(FCacheGetResponse & OutResponse,const FCacheGetResponse & Response)
```

Границы Ctags · строки 1222–1277

```
1226 Если (OutResponse.Status == EStatus::Ok)
1228   Возвращает true
1231 Если (Response.Record.GetValues().IsEmpty() && !OutResponse.Record.GetValues().IsEmpty())
1233   Возвращает true
1236 Объявляет — const FCacheRecord& NewRecord = Response.Record;
1237 Объявляет — const FCacheRecord ExistingRecord = MoveTemp(OutResponse.Record);
1239 Записывает в OutResponse значение Response
1241 Если (ExistingRecord.GetValues().IsEmpty())
1243   Возвращает true
1246 Объявляет — bool bOk = true;
1247 Объявляет — FCacheRecordBuilder Builder(ExistingRecord.GetKey());
1248 Вызывает Builder.SetMeta(CopyTemp(NewRecord.GetMeta() ? NewRecord.GetMeta() : ExistingRecord.GetMeta()))
1249 Перебор — for (const FValueWithId& Value : NewRecord.GetValues())
1251   Если (Value.HasData())
1253     Вызывает Builder.AddValue(Value)
1255   Иначе
1255     Если (const FValueWithId& ExistingValue = ExistingRecord.GetValue(Value.GetId()); ExistingValue && ExistingValue.HasData())
1257       Если (Value == ExistingValue)
1260         Вызывает Builder.AddValue(ExistingValue)
1262       Иначе
1265         Вызывает Builder.AddValue(Value)
1266         Записывает в OutResponse.Status значение EStatus::Error
1267         Записывает в bOk значение false
1270     Иначе
1272       Вызывает Builder.AddValue(Value)
1275 Записывает в OutResponse.Record значение Builder.Build()
1276 Возвращает bOk
```

<a id="sym-942325"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::ModifyPolicyForResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1280 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::ModifyPolicyForResponse(FCacheRecordPolicy & Policy,const FCacheGetResponse & Response)
```

Границы Ctags · строки 1280–1311

```
1284 Объявляет — const TConstArrayView<FValueWithId> Values = Response.Record.GetValues();
1285 Если (Values.IsEmpty())
1287   Завершает вызов без значения
1290 Объявляет — FCacheRecordPolicyBuilder Builder(Policy.GetBasePolicy());
1293 Перебор — for (const FValueWithId& Value : Values)
1295   Если (Value.HasData())
1297     Вызывает Builder.AddValuePolicy(Value.GetId(), ECachePolicy::None)
1302 Перебор — for (const FCacheValuePolicy& ValuePolicy : Policy.GetValuePolicies())
1304   Если (!Response.Record.GetValue(ValuePolicy.Id).HasData())
1306     Вызывает Builder.AddValuePolicy(ValuePolicy)
1310 Записывает в Policy значение Builder.Build()
```

<a id="sym-942326"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::FilterResponseByRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1314 · function

```
FCacheGetResponse UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::FilterResponseByRequest(const FCacheGetResponse & Response,const FCacheGetRequest & Request)
```

Границы Ctags · строки 1314–1324

```
1318 Объявляет — const bool bCreateEmptyRecord = Response.Status != EStatus::Ok && !EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::PartialRecord) && (Response.Record.GetMeta() || !Response.Record.GetValues().IsEmpty());
1322 Объявляет — FCacheRecord Record(bCreateEmptyRecord ? FCacheRecord(Response.Record.GetKey()) : ApplySkipPolicy(Response.Record, Request.Policy));
1323 Возвращает {Response.Name, MoveTemp(Record), Response.UserData, Response.Status}
```

<a id="sym-942327"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MakePutRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1327 · function

```
FCachePutRequest UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MakePutRequest(const FCacheGetResponse & Response,const FCacheGetRequest & Request)
```

Границы Ctags · строки 1327–1338

```
1331 Объявляет — FCacheRecordPolicy Policy = Request.Policy;
1332 Если (!Algo::AllOf(Response.Record.GetValues(), &FValue::HasData) && !EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::PartialRecord))
1335   Записывает в Policy значение Policy.Transform([](ECachePolicy P) { return P | ECachePolicy::PartialRecord; })
1337 Возвращает {Response.Name, Response.Record, MoveTemp(Policy)}
```

<a id="sym-942328"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MakePutRequest::__anon2bd610520a02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1335 · function

```
UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MakePutRequest::__anon2bd610520a02(ECachePolicy P)
```

Лямбда AST · строки 1335–1335

```
1335 Захват лямбды — []
1335 Возвращает P | ECachePolicy::PartialRecord
```

<a id="sym-942329"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MakeGetRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1341 · function

```
FCacheGetRequest UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MakeGetRequest(const FCachePutRequest & Request,const int32 RequestIndex)
```

Границы Ctags · строки 1341–1346

```
1345 Возвращает {Request.Name, Request.Record.GetKey(), AddPolicy(Request.Policy, ECachePolicy::SkipData), uint64(RequestIndex)}
```

<a id="sym-942330"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MeasureLogicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1349 · function

```
uint64 UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MeasureLogicalSize(const FGetResponse & Response)
```

Возвращает результат MeasureLogicalRecordSize с аргументами Response.Record. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1349–1352

```
1351 Возвращает MeasureLogicalRecordSize(Response.Record)
```

<a id="sym-942331"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MeasureLogicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1355 · function

```
uint64 UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::MeasureLogicalSize(const FPutRequest & Request)
```

Возвращает результат MeasureLogicalRecordSize с аргументами Request.Record. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1355–1358

```
1357 Возвращает MeasureLogicalRecordSize(Request.Record)
```

<a id="sym-942332"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::GetBatchType

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1361 · function

```
ECacheStoreRequestType UE::DerivedData::FCacheStoreHierarchy::FCacheRecordBatchParams::GetBatchType()
```

Границы Ctags · строки 1361–1364

```
1363 Возвращает ERequestType::Record
```

<a id="sym-942333"></a>

## UE::DerivedData::FCacheStoreHierarchy::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1366 · function

```
void UE::DerivedData::FCacheStoreHierarchy::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 1366–1372

```
1371 Вызывает TPutBatch<FCacheRecordBatchParams>::Begin(*this, Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942334"></a>

## UE::DerivedData::FCacheStoreHierarchy::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1374 · function

```
void UE::DerivedData::FCacheStoreHierarchy::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 1374–1380

```
1379 Вызывает TGetBatch<FCacheRecordBatchParams>::Begin(*this, Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942335"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1385 · function

```
PutFunctionType UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::Put()
```

Применяет унарный оператор & к ICacheStore::PutValue и возвращает результат.

Границы Ctags · строки 1385–1388

```
1387 Возвращает &ICacheStore::PutValue
```

<a id="sym-942336"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1391 · function

```
GetFunctionType UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::Get()
```

Применяет унарный оператор & к ICacheStore::GetValue и возвращает результат.

Границы Ctags · строки 1391–1394

```
1393 Возвращает &ICacheStore::GetValue
```

<a id="sym-942337"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::HasResponseData

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1397 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::HasResponseData(const FCacheGetValueResponse & Response)
```

Возвращает результат Response.Value.HasData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1397–1400

```
1399 Возвращает Response.Value.HasData()
```

<a id="sym-942338"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MergeFromResponse

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1403 · function

```
bool UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MergeFromResponse(FGetResponse & OutResponse,const FGetResponse & Response)
```

Границы Ctags · строки 1403–1412

```
1407 Если (OutResponse.Status == EStatus::Error)
1409   Записывает в OutResponse значение Response
1411 Возвращает true
```

<a id="sym-942339"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::FilterResponseByRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1415 · function

```
FCacheGetValueResponse UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::FilterResponseByRequest(const FCacheGetValueResponse & Response,const FCacheGetValueRequest & Request)
```

Границы Ctags · строки 1415–1424

```
1419 Если (Response.Value.HasData() && EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData))
1421   Возвращает {Response.Name, Response.Key, Response.Value.RemoveData(), Response.UserData, Response.Status}
1423 Возвращает Response
```

<a id="sym-942340"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MakePutRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1427 · function

```
FCachePutValueRequest UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MakePutRequest(const FCacheGetValueResponse & Response,const FCacheGetValueRequest & Request)
```

Границы Ctags · строки 1427–1432

```
1431 Возвращает {Response.Name, Response.Key, Response.Value, Request.Policy}
```

<a id="sym-942341"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MakeGetRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1435 · function

```
FCacheGetValueRequest UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MakeGetRequest(const FCachePutValueRequest & Request,const int32 RequestIndex)
```

Границы Ctags · строки 1435–1440

```
1439 Возвращает {Request.Name, Request.Key, AddPolicy(Request.Policy, ECachePolicy::SkipData), uint64(RequestIndex)}
```

<a id="sym-942342"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MeasureLogicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1443 · function

```
uint64 UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MeasureLogicalSize(const FGetResponse & Response)
```

Возвращает результат MeasureLogicalValueSize с аргументами Response.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1443–1446

```
1445 Возвращает MeasureLogicalValueSize(Response.Value)
```

<a id="sym-942343"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MeasureLogicalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1449 · function

```
uint64 UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::MeasureLogicalSize(const FPutRequest & Request)
```

Возвращает результат MeasureLogicalValueSize с аргументами Request.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1449–1452

```
1451 Возвращает MeasureLogicalValueSize(Request.Value)
```

<a id="sym-942344"></a>

## UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::GetBatchType

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1455 · function

```
ECacheStoreRequestType UE::DerivedData::FCacheStoreHierarchy::FCacheValueBatchParams::GetBatchType()
```

Границы Ctags · строки 1455–1458

```
1457 Возвращает ERequestType::Value
```

<a id="sym-942345"></a>

## UE::DerivedData::FCacheStoreHierarchy::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1460 · function

```
void UE::DerivedData::FCacheStoreHierarchy::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 1460–1466

```
1465 Вызывает TPutBatch<FCacheValueBatchParams>::Begin(*this, Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942346"></a>

## UE::DerivedData::FCacheStoreHierarchy::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1468 · function

```
void UE::DerivedData::FCacheStoreHierarchy::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 1468–1474

```
1473 Вызывает TGetBatch<FCacheValueBatchParams>::Begin(*this, Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942347"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1481 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::Begin(FCacheStoreHierarchy & Hierarchy,TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942352)

<a id="sym-942348"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::FGetChunksBatch

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1488 · function

```
UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::FGetChunksBatch(FCacheStoreHierarchy & InHierarchy,const TConstArrayView<FCacheGetChunkRequest> InRequests,IRequestOwner & InOwner,FOnCacheGetChunkComplete && InOnComplete)
```

AST · строки 1488–1502

```
1493 Инициализирует — : Hierarchy(InHierarchy) , OnComplete(MoveTemp(InOnComplete)) , Owner(InOwner)
1497 Вызывает States.Reserve(InRequests.Num())
1498 Перебор — for (const FCacheGetChunkRequest& Request : InRequests)
1500   Вызывает States.Add({Request})
```

<a id="sym-942349"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1504 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::DispatchRequests()
```

[Разбор связанной реализации](symbols-0943.md#sym-942353)

<a id="sym-942350"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::CompleteRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1505 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::CompleteRequest(FCacheGetChunkResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942355)

<a id="sym-942351"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::FinishRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1507 · prototype

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::FinishRequest(FCacheGetChunkResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942356)

<a id="sym-942352"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1524 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::Begin(FCacheStoreHierarchy & InHierarchy,const TConstArrayView<FCacheGetChunkRequest> InRequests,IRequestOwner & InOwner,FOnCacheGetChunkComplete && InOnComplete)
```

Границы Ctags · строки 1524–1537

```
1530 Если (InRequests.IsEmpty() || !EnumHasAnyFlags(InHierarchy.CombinedNodeFlags.load(), ECacheStoreNodeFlags::HasQueryNode))
1532   Возвращает CompleteWithStatus(InRequests, InOnComplete, EStatus::Error)
1535 Объявляет — TRefCountPtr<FGetChunksBatch> State = new FGetChunksBatch(InHierarchy, InRequests, InOwner, MoveTemp(InOnComplete));
1536 Вызывает State->DispatchRequests()
```

<a id="sym-942353"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::DispatchRequests

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1539 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::DispatchRequests()
```

Границы Ctags · строки 1539–1588

```
1541 Объявляет — TSharedLock Lock(Hierarchy.NodesMutex);
1542 Объявляет — FDynamicRequestBarrier Barrier;
1544 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<8>> NodeRequests;
1545 Вызывает NodeRequests.Reserve(States.Num())
1547 Цикл — for (const int32 NodeCount = Hierarchy.Nodes.Num(); NodeIndex < NodeCount && !Owner.IsCanceled(); ++NodeIndex)
1549   Объявляет — const FCacheStoreNode& Node = Hierarchy.Nodes[NodeIndex];
1550   Объявляет — ECacheStoreFlags CacheFlags = Node.GetCacheFlags();
1552   Объявляет — uint64 StateIndex = 0;
1553   Перебор — for (const FState& State : States)
1555     Объявляет — const FCacheGetChunkRequest& Request = State.Request;
1556     Если (State.Status == EStatus::Error && CanQuery(Request.Policy, CacheFlags))
1558       Записывает в NodeRequests.Add_GetRef(Request).UserData значение StateIndex
1560     Операция — ++StateIndex
1563   Если (const int32 NodeRequestsCount = NodeRequests.Num())
1565     Вызывает RemainingRequestCount.Reset(NodeRequestsCount + 1)
1566     Вызывает Node.Cache->GetChunks(NodeRequests, Owner, [State = TRefCountPtr(this)](FCacheGetChunkResponse&& Response) { State->CompleteRequest(MoveTemp(Response)); })
1571     Вызывает NodeRequests.Reset()
1572     Если (!RemainingRequestCount.Signal())
1574       Завершает вызов без значения
1578   Вызывает Barrier.Begin(Owner)
1581 Перебор — for (const FState& State : States)
1583   Если (State.Status != EStatus::Ok)
1585     Вызывает FinishRequest(State.Request.MakeResponse(Owner.IsCanceled() ? EStatus::Canceled : EStatus::Error))
```

<a id="sym-942354"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::DispatchRequests::__anon2bd610520b02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1568 · function

```
UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::DispatchRequests::__anon2bd610520b02(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 1568–1570

```
1567 Захват лямбды — [State = TRefCountPtr(this)]
1569 Вызывает State->CompleteRequest(MoveTemp(Response))
```

<a id="sym-942355"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::CompleteRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1590 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::CompleteRequest(FCacheGetChunkResponse && Response)
```

Границы Ctags · строки 1590–1606

```
1592 Объявляет — FState& State = States[int32(Response.UserData)];
1593 Если (Response.Status == EStatus::Ok)
1595   Вызывает check(State.Status == EStatus::Error)
1596   Записывает в Response.UserData значение State.Request.UserData
1597   Вызывает FinishRequest(MoveTemp(Response))
1599 Записывает в State.Status значение Response.Status
1601 Если (RemainingRequestCount.Signal())
1603   Операция — ++NodeIndex
1604   Вызывает DispatchRequests()
```

<a id="sym-942356"></a>

## UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::FinishRequest

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1608 · function

```
void UE::DerivedData::FCacheStoreHierarchy::FGetChunksBatch::FinishRequest(FCacheGetChunkResponse && Response)
```

Границы Ctags · строки 1608–1613

```
1610 Объявляет — const ERequestType RequestType = Response.Id.IsNull() ? ERequestType::Value : ERequestType::Record;
1611 Вызывает Hierarchy.RecordStats(Response.Key.Bucket, RequestType, ERequestOp::GetChunk, Response.Status, Response.RawData.GetSize(), 0)
1612 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942357"></a>

## UE::DerivedData::FCacheStoreHierarchy::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1615 · function

```
void UE::DerivedData::FCacheStoreHierarchy::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 1615–1621

```
1620 Вызывает FGetChunksBatch::Begin(*this, Requests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942358"></a>

## UE::DerivedData::ConvertToLegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1625 · function

```
void UE::DerivedData::ConvertToLegacyStats(FDerivedDataCacheStatsNode & OutNode,FCacheStoreStats & Stats)
```

AST · строки 1625–1664

```
1627 Объявляет — EDerivedDataCacheStatus StatusCode;
1628 Выбор ветви — switch (Stats.StatusCode)
1630   Ветка default
1631     Вызывает checkNoEntry()
1632     Операция — [[fallthrough]];
1633   Ветка ECacheStoreStatusCode::None
1634     Записывает в StatusCode значение EDerivedDataCacheStatus::None
1635     Выходит из ближайшего цикла или switch — break;
1636   Ветка ECacheStoreStatusCode::Warning
1637     Записывает в StatusCode значение EDerivedDataCacheStatus::Warning
1638     Выходит из ближайшего цикла или switch — break;
1639   Ветка ECacheStoreStatusCode::Error
1640     Записывает в StatusCode значение EDerivedDataCacheStatus::Error
1641     Выходит из ближайшего цикла или switch — break;
1644 Объявляет — TUniqueLock StatsLock(Stats.Mutex);
1645 Записывает в OutNode значение FDerivedDataCacheStatsNode(Stats.Type, Stats.Path, EnumHasAnyFlags(Stats.Flags, ECacheStoreFlags::Local), StatusCode, *Stats.Status.ToString())
1647 Ветка препроцессора — #if ENABLE_COOK_STATS
1648   Объявляет — FDerivedDataCacheUsageStats& UsageStats = OutNode.UsageStats.FindOrAdd({});
1649   Записывает в UsageStats.GetStats значение Stats.GetStats
1650   Записывает в UsageStats.PutStats значение Stats.PutStats
1652   Перебор — for (const TTuple<FString, FString>& Attribute : Stats.Attributes)
1654     Вызывает OutNode.CustomStats.Emplace(WriteToString<64>(Stats.Name, TEXT('.'), Attribute.Key), Attribute.Value)
1658 Объявляет — FMonotonicTimePoint Now = FMonotonicTimePoint::Now();
1659 Записывает в OutNode.SpeedStats.LatencyMS значение Stats.AverageLatency.GetValue(Now) * 1000.0
1660 Записывает в OutNode.SpeedStats.ReadSpeedMBs значение Stats.AveragePhysicalReadSize.GetRate(Now) / 1024.0 / 1024.0
1661 Записывает в OutNode.SpeedStats.WriteSpeedMBs значение Stats.AveragePhysicalWriteSize.GetRate(Now) / 1024.0 / 1024.0
1663 Вызывает OutNode.SetTotalPhysicalSize(Stats.TotalPhysicalSize)
```

<a id="sym-942359"></a>

## UE::DerivedData::FCacheStoreHierarchy::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1666 · function

```
void UE::DerivedData::FCacheStoreHierarchy::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

AST · строки 1666–1677

```
1668 Объявляет — TSharedLock Lock(NodesMutex);
1669 Вызывает OutNode.Children.Reserve(Nodes.Num())
1670 Перебор — for (const FCacheStoreNode& Node : Nodes)
1672   Перебор — for (FCacheStoreStats* Stats : Node.CacheStats)
1674     Вызывает ConvertToLegacyStats(OutNode.Children.Add_GetRef(MakeShared<FDerivedDataCacheStatsNode>()).Get(), *Stats)
```

<a id="sym-942360"></a>

## UE::DerivedData::FCacheStoreHierarchy::RecordStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1679 · function

```
void UE::DerivedData::FCacheStoreHierarchy::RecordStats(FCacheBucket Bucket,ERequestType Type,ERequestOp Op,EStatus Status,uint64 LogicalReadSize,uint64 LogicalWriteSize)
```

AST · строки 1679–1707

```
1684 Объявляет — FCacheBucketStats& BucketStats = CacheStats.GetBucket(Bucket);
1685 Объявляет — TUniqueLock Lock(BucketStats.Mutex);
1686 Обновляет BucketStats.LogicalReadSize операцией += с LogicalReadSize
1687 Обновляет BucketStats.LogicalWriteSize операцией += с LogicalWriteSize
1688 Вызывает BucketStats.RequestCount.AddRequest(Type, Op, Status)
1690 Ветка препроцессора — #if ENABLE_COOK_STATS
1691   Операция — using FCallStats = FCookStats::CallStats;
1692   Операция — using EHitOrMiss = FCallStats::EHitOrMiss;
1693   Операция — using EStatType = FCallStats::EStatType;
1695   Объявляет — const bool bIsInGameThread = IsInGameThread();
1696   Объявляет — const bool bIsCanceled = Status == EStatus::Canceled;
1697   Объявляет — const EHitOrMiss HitOrMiss = Status == EStatus::Ok ? EHitOrMiss::Hit : EHitOrMiss::Miss;
1701   Если (!bIsCanceled)
1703     Объявляет — FCallStats& CallStats = (Op == ERequestOp::Put) ? BucketStats.PutStats : BucketStats.GetStats;
1704     Вызывает CallStats.Accumulate(HitOrMiss, EStatType::Counter, 1, bIsInGameThread)
```

<a id="sym-942361"></a>

## UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalRecordSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1709 · function

```
uint64 UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalRecordSize(const FCacheRecord & Record)
```

AST · строки 1709–1721

```
1711 Объявляет — uint64 LogicalSize = 0;
1712 Если (const FCbObject& Meta = Record.GetMeta())
1714   Обновляет LogicalSize операцией += с Meta.GetSize()
1716 Перебор — for (const FValueWithId& Value : Record.GetValues())
1718   Обновляет LogicalSize операцией += с MeasureLogicalValueSize(Value)
1720 Возвращает LogicalSize
```

<a id="sym-942362"></a>

## UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalValueSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1723 · function

```
uint64 UE::DerivedData::FCacheStoreHierarchy::MeasureLogicalValueSize(const FValue & Value)
```

AST · строки 1723–1726

```
1725 Возвращает Value.HasData() ? Value.GetRawSize() : 0
```

<a id="sym-942363"></a>

## UE::DerivedData::CreateCacheStoreHierarchy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreHierarchy.cpp, строка 1730 · function

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreHierarchy(ICacheStoreOwner * & OutOwner,ICacheStoreMaintainer * & OutMaintainer,TFunctionRef<void (IMemoryCacheStore * &)> MemoryCacheCreator)
```

AST · строки 1730–1736

```
1735 Возвращает new FCacheStoreHierarchy(OutOwner, OutMaintainer, MemoryCacheCreator)
```

<a id="sym-942364"></a>

## UE::DerivedData::FCacheStoreProxy::FCacheStoreProxy

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 21 · function

```
UE::DerivedData::FCacheStoreProxy::FCacheStoreProxy(ICacheStoreOwner & InOuterOwner)
```

AST · строки 21–24

```
22 Инициализирует — : OuterOwner(InOuterOwner)
23 Пустое тело функции.
```

<a id="sym-942365"></a>

## UE::DerivedData::FCacheStoreProxy::Add

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 26 · function

```
void UE::DerivedData::FCacheStoreProxy::Add(const FSharedString & Name,ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

AST · строки 26–32

```
28 Вызывает check(!InnerStore)
29 Вызывает InnerStore.Reset(CacheStore)
30 Записывает в InnerStoreName значение Name
31 Вызывает OuterOwner.Add(Name, this, Flags)
```

<a id="sym-942366"></a>

## UE::DerivedData::FCacheStoreProxy::SetFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 34 · function

```
void UE::DerivedData::FCacheStoreProxy::SetFlags(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags)
```

AST · строки 34–38

```
36 Вызывает check(CacheStore == InnerStore.Get())
37 Вызывает OuterOwner.SetFlags(this, Flags)
```

<a id="sym-942367"></a>

## UE::DerivedData::FCacheStoreProxy::RemoveNotSafe

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 40 · function

```
void UE::DerivedData::FCacheStoreProxy::RemoveNotSafe(ILegacyCacheStore * CacheStore)
```

AST · строки 40–46

```
42 Вызывает check(CacheStore == InnerStore.Get())
43 Вызывает OuterOwner.RemoveNotSafe(this)
44 Вызывает InnerStore.Reset()
45 Вызывает InnerStoreName.Reset()
```

<a id="sym-942368"></a>

## UE::DerivedData::FCacheStoreProxy::HasAllFlags

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 48 · function

```
bool UE::DerivedData::FCacheStoreProxy::HasAllFlags(ECacheStoreFlags Flags) const
```

Возвращает результат OuterOwner.HasAllFlags с аргументами Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает OuterOwner.HasAllFlags(Flags)
```

<a id="sym-942369"></a>

## UE::DerivedData::FCacheStoreProxy::AddMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 53 · function

```
void UE::DerivedData::FCacheStoreProxy::AddMaintainer(ICacheStoreMaintainer * Maintainer)
```

Передаёт управление OuterOwner.AddMaintainer с аргументами Maintainer. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает OuterOwner.AddMaintainer(Maintainer)
```

<a id="sym-942370"></a>

## UE::DerivedData::FCacheStoreProxy::RemoveMaintainer

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 58 · function

```
void UE::DerivedData::FCacheStoreProxy::RemoveMaintainer(ICacheStoreMaintainer * Maintainer)
```

Передаёт управление OuterOwner.RemoveMaintainer с аргументами Maintainer. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает OuterOwner.RemoveMaintainer(Maintainer)
```

<a id="sym-942371"></a>

## UE::DerivedData::FCacheStoreProxy::AddToAsyncTaskCounter

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 63 · function

```
int32 UE::DerivedData::FCacheStoreProxy::AddToAsyncTaskCounter(int32 Value)
```

Возвращает результат OuterOwner.AddToAsyncTaskCounter с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает OuterOwner.AddToAsyncTaskCounter(Value)
```

<a id="sym-942372"></a>

## UE::DerivedData::FCacheStoreProxy::CreateStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 68 · function

```
ICacheStoreStats * UE::DerivedData::FCacheStoreProxy::CreateStats(ILegacyCacheStore * CacheStore,ECacheStoreFlags Flags,FStringView Type,FStringView Name,FStringView Path)
```

AST · строки 68–72

```
70 Вызывает check(CacheStore == InnerStore.Get())
71 Возвращает OuterOwner.CreateStats(this, Flags, Type, Name, Path)
```

<a id="sym-942373"></a>

## UE::DerivedData::FCacheStoreProxy::DestroyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 74 · function

```
void UE::DerivedData::FCacheStoreProxy::DestroyStats(ICacheStoreStats * Stats)
```

Передаёт управление OuterOwner.DestroyStats с аргументами Stats. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает OuterOwner.DestroyStats(Stats)
```

<a id="sym-942374"></a>

## UE::DerivedData::FCacheStoreProxy::LegacyResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 79 · function

```
void UE::DerivedData::FCacheStoreProxy::LegacyResourceStats(TArray<FDerivedDataCacheResourceStat> & OutStats) const
```

Передаёт управление OuterOwner.LegacyResourceStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает OuterOwner.LegacyResourceStats(OutStats)
```

<a id="sym-942375"></a>

## UE::DerivedData::FCacheStoreProxy::SetShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 84 · function

```
void UE::DerivedData::FCacheStoreProxy::SetShuttingDown()
```

Передаёт управление OuterOwner.SetShuttingDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает OuterOwner.SetShuttingDown()
```

<a id="sym-942376"></a>

## UE::DerivedData::FCacheStoreProxy::IsShuttingDown

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 89 · function

```
bool UE::DerivedData::FCacheStoreProxy::IsShuttingDown() const
```

Возвращает результат OuterOwner.IsShuttingDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает OuterOwner.IsShuttingDown()
```

<a id="sym-942377"></a>

## UE::DerivedData::FCacheStoreProxy::WaitForIdle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 94 · function

```
void UE::DerivedData::FCacheStoreProxy::WaitForIdle() const
```

Передаёт управление OuterOwner.WaitForIdle без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает OuterOwner.WaitForIdle()
```

<a id="sym-942378"></a>

## UE::DerivedData::FCacheStoreProxy::GetInnerStore

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 100 · function

```
ILegacyCacheStore * UE::DerivedData::FCacheStoreProxy::GetInnerStore() const
```

AST · строки 100–104

```
102 Вызывает check(InnerStore)
103 Возвращает InnerStore.Get()
```

<a id="sym-942379"></a>

## UE::DerivedData::FCacheStoreProxy::GetInnerStoreName

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 106 · function

```
const FSharedString & UE::DerivedData::FCacheStoreProxy::GetInnerStoreName() const
```

Границы Ctags · строки 106–110

```
108 Вызывает check(InnerStore)
109 Возвращает InnerStoreName
```

<a id="sym-942380"></a>

## UE::DerivedData::FCacheStoreProxy::DestroyInnerStore

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreProxy.h, строка 112 · function

```
void UE::DerivedData::FCacheStoreProxy::DestroyInnerStore()
```

AST · строки 112–116

```
114 Вызывает InnerStore.Reset()
115 Вызывает InnerStoreName.Reset()
```

<a id="sym-942381"></a>

## UE::DerivedData::FCacheStoreThrottle::TryCreate

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 25 · function

```
FCacheStoreThrottle * UE::DerivedData::FCacheStoreThrottle::TryCreate(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 25–36

```
27 Объявляет — uint32 LatencyMS = 0;
28 Вызывает FParse::Value(Config, TEXT("LatencyMS="), LatencyMS)
29 Объявляет — uint32 MaxBytesPerSecond = 0;
30 Вызывает FParse::Value(Config, TEXT("MaxBytesPerSecond="), MaxBytesPerSecond)
31 Если (LatencyMS != 0 || MaxBytesPerSecond != 0)
33   Возвращает new FCacheStoreThrottle(Owner, LatencyMS, MaxBytesPerSecond)
35 Возвращает nullptr
```

<a id="sym-942382"></a>

## UE::DerivedData::FCacheStoreThrottle::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 38 · function

```
void UE::DerivedData::FCacheStoreThrottle::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 38–62

```
43 Операция — struct FRecordSize { FCacheKey Key; uint64 Size; }
48 Объявляет — TArray<FRecordSize, TInlineAllocator<1>> RecordSizes;
49 Вызывает RecordSizes.Reserve(Requests.Num())
50 Вызывает Algo::Transform(Requests, RecordSizes, [](const FCachePutRequest& Request) -> FRecordSize { return {Request.Record.GetKey(), Private::GetCacheRecordCompressedSize(Request.Record)}; })
55 Вызывает GetInnerStore()->Put(Requests, Owner, [this, RecordSizes = MoveTemp(RecordSizes), State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)](FCachePutResponse&& Response) { const FRecordSize* Size = Algo::FindBy(RecordSizes, Response.Record.GetKey(), &FRecordSize::Key); CloseThrottlingScope(State, FThrottlingState(this, Size ? Size->Size : 0)); OnComplete(MoveTemp(Response)); })
```

<a id="sym-942383"></a>

## UE::DerivedData::FCacheStoreThrottle::Put::__anon90197fa90102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 51 · function

```
FRecordSize UE::DerivedData::FCacheStoreThrottle::Put::__anon90197fa90102(const FCachePutRequest& Request)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — []
52 Возвращает {Request.Record.GetKey(), Private::GetCacheRecordCompressedSize(Request.Record)}
```

<a id="sym-942384"></a>

## UE::DerivedData::FCacheStoreThrottle::Put::__anon90197fa90202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 57 · function

```
UE::DerivedData::FCacheStoreThrottle::Put::__anon90197fa90202(FCachePutResponse&& Response)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [this, RecordSizes = MoveTemp(RecordSizes), State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)]
58 Объявляет — const FRecordSize* Size = Algo::FindBy(RecordSizes, Response.Record.GetKey(), &FRecordSize::Key);
59 Вызывает CloseThrottlingScope(State, FThrottlingState(this, Size ? Size->Size : 0))
60 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942385"></a>

## UE::DerivedData::FCacheStoreThrottle::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 64 · function

```
void UE::DerivedData::FCacheStoreThrottle::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 64–75

```
69 Вызывает GetInnerStore()->Get(Requests, Owner, [this, State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)](FCacheGetResponse&& Response) { CloseThrottlingScope(State, FThrottlingState(this, Private::GetCacheRecordCompressedSize(Response.Record))); OnComplete(MoveTemp(Response)); })
```

<a id="sym-942386"></a>

## UE::DerivedData::FCacheStoreThrottle::Get::__anon90197fa90302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 71 · function

```
UE::DerivedData::FCacheStoreThrottle::Get::__anon90197fa90302(FCacheGetResponse&& Response)
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this, State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)]
72 Вызывает CloseThrottlingScope(State, FThrottlingState(this, Private::GetCacheRecordCompressedSize(Response.Record)))
73 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942387"></a>

## UE::DerivedData::FCacheStoreThrottle::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 77 · function

```
void UE::DerivedData::FCacheStoreThrottle::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 77–101

```
82 Операция — struct FValueSize { FCacheKey Key; uint64 Size; }
87 Объявляет — TArray<FValueSize, TInlineAllocator<1>> ValueSizes;
88 Вызывает ValueSizes.Reserve(Requests.Num())
89 Вызывает Algo::Transform(Requests, ValueSizes, [](const FCachePutValueRequest& Request) -> FValueSize { return {Request.Key, Request.Value.GetData().GetCompressedSize()}; })
94 Вызывает GetInnerStore()->PutValue(Requests, Owner, [this, ValueSizes = MoveTemp(ValueSizes), State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)](FCachePutValueResponse&& Response) { const FValueSize* Size = Algo::FindBy(ValueSizes, Response.Key, &FValueSize::Key); CloseThrottlingScope(State, FThrottlingState(this, Size ? Size->Size : 0)); OnComplete(MoveTemp(Response)); })
```

<a id="sym-942388"></a>

## UE::DerivedData::FCacheStoreThrottle::PutValue::__anon90197fa90402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 90 · function

```
FValueSize UE::DerivedData::FCacheStoreThrottle::PutValue::__anon90197fa90402(const FCachePutValueRequest& Request)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — []
91 Возвращает {Request.Key, Request.Value.GetData().GetCompressedSize()}
```

<a id="sym-942389"></a>

## UE::DerivedData::FCacheStoreThrottle::PutValue::__anon90197fa90502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 96 · function

```
UE::DerivedData::FCacheStoreThrottle::PutValue::__anon90197fa90502(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — [this, ValueSizes = MoveTemp(ValueSizes), State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)]
97 Объявляет — const FValueSize* Size = Algo::FindBy(ValueSizes, Response.Key, &FValueSize::Key);
98 Вызывает CloseThrottlingScope(State, FThrottlingState(this, Size ? Size->Size : 0))
99 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942390"></a>

## UE::DerivedData::FCacheStoreThrottle::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 103 · function

```
void UE::DerivedData::FCacheStoreThrottle::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 103–114

```
108 Вызывает GetInnerStore()->GetValue(Requests, Owner, [this, State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)](FCacheGetValueResponse&& Response) { CloseThrottlingScope(State, FThrottlingState(this, Response.Value.GetData().GetCompressedSize())); OnComplete(MoveTemp(Response)); })
```

<a id="sym-942391"></a>

## UE::DerivedData::FCacheStoreThrottle::GetValue::__anon90197fa90602

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 110 · function

```
UE::DerivedData::FCacheStoreThrottle::GetValue::__anon90197fa90602(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this, State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)]
111 Вызывает CloseThrottlingScope(State, FThrottlingState(this, Response.Value.GetData().GetCompressedSize()))
112 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942392"></a>

## UE::DerivedData::FCacheStoreThrottle::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 116 · function

```
void UE::DerivedData::FCacheStoreThrottle::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 116–127

```
121 Вызывает GetInnerStore()->GetChunks(Requests, Owner, [this, State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)](FCacheGetChunkResponse&& Response) { CloseThrottlingScope(State, FThrottlingState(this, Response.RawData.GetSize())); OnComplete(MoveTemp(Response)); })
```

<a id="sym-942393"></a>

## UE::DerivedData::FCacheStoreThrottle::GetChunks::__anon90197fa90702

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 123 · function

```
UE::DerivedData::FCacheStoreThrottle::GetChunks::__anon90197fa90702(FCacheGetChunkResponse&& Response)
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this, State = EnterThrottlingScope(), OnComplete = MoveTemp(OnComplete)]
124 Вызывает CloseThrottlingScope(State, FThrottlingState(this, Response.RawData.GetSize()))
125 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942394"></a>

## UE::DerivedData::FCacheStoreThrottle::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 129 · function

```
void UE::DerivedData::FCacheStoreThrottle::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

AST · строки 129–132

```
131 Вызывает GetInnerStore()->LegacyStats(OutNode)
```

<a id="sym-942395"></a>

## UE::DerivedData::FCacheStoreThrottle::FThrottlingState::FThrottlingState

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 140 · function

```
UE::DerivedData::FCacheStoreThrottle::FThrottlingState::FThrottlingState(FCacheStoreThrottle * ThrottleWrapper)
```

AST · строки 140–144

```
141 Инициализирует — : Time(FPlatformTime::Seconds()) , TotalBytesTransferred(ThrottleWrapper->TotalBytesTransferred.load(std::memory_order_relaxed))
143 Пустое тело функции.
```

<a id="sym-942396"></a>

## UE::DerivedData::FCacheStoreThrottle::FThrottlingState::FThrottlingState

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 146 · function

```
UE::DerivedData::FCacheStoreThrottle::FThrottlingState::FThrottlingState(FCacheStoreThrottle * ThrottleWrapper,uint64 BytesTransferred)
```

AST · строки 146–150

```
147 Инициализирует — : Time(FPlatformTime::Seconds()) , TotalBytesTransferred(ThrottleWrapper->TotalBytesTransferred.fetch_add(BytesTransferred, std::memory_order_relaxed) + BytesTransferred)
149 Пустое тело функции.
```

<a id="sym-942397"></a>

## UE::DerivedData::FCacheStoreThrottle::FCacheStoreThrottle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 153 · function

```
UE::DerivedData::FCacheStoreThrottle::FCacheStoreThrottle(ICacheStoreOwner & InOuterOwner,uint32 InLatencyMS,uint32 InMaxBytesPerSecond)
```

AST · строки 153–158

```
154 Инициализирует — : FCacheStoreProxy(InOuterOwner) , Latency(float(InLatencyMS) / 1000.0f) , MaxBytesPerSecond(InMaxBytesPerSecond)
157 Пустое тело функции.
```

<a id="sym-942398"></a>

## UE::DerivedData::FCacheStoreThrottle::EnterThrottlingScope

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 160 · function

```
FThrottlingState UE::DerivedData::FCacheStoreThrottle::EnterThrottlingScope()
```

AST · строки 160–168

```
162 Если (Latency > 0)
164   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ThrottlingLatency)
165   Вызывает FPlatformProcess::Sleep(Latency)
167 Возвращает FThrottlingState(this)
```

<a id="sym-942399"></a>

## UE::DerivedData::FCacheStoreThrottle::CloseThrottlingScope

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 170 · function

```
void UE::DerivedData::FCacheStoreThrottle::CloseThrottlingScope(FThrottlingState PreviousState,FThrottlingState CurrentState)
```

AST · строки 170–183

```
172 Если (MaxBytesPerSecond)
175   Объявляет — const double ExpectedTime = double(CurrentState.TotalBytesTransferred - PreviousState.TotalBytesTransferred) / MaxBytesPerSecond;
176   Объявляет — const double ActualTime = CurrentState.Time - PreviousState.Time;
177   Если (ExpectedTime > ActualTime)
179     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ThrottlingBandwidth)
180     Вызывает FPlatformProcess::Sleep(float(ExpectedTime - ActualTime))
```

<a id="sym-942400"></a>

## UE::DerivedData::CreateCacheStoreThrottle

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreThrottle.cpp, строка 190 · function

```
ICacheStoreOwner * UE::DerivedData::CreateCacheStoreThrottle(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

Возвращает результат FCacheStoreThrottle::TryCreate с аргументами Name, Config, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FCacheStoreThrottle::TryCreate(Name, Config, Owner)
```

<a id="sym-942401"></a>

## UE::DerivedData::FCacheStoreVerify::FCacheStoreVerify

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 34 · function

```
UE::DerivedData::FCacheStoreVerify::FCacheStoreVerify(ILegacyCacheStore * InInnerCache,bool bInPutOnError)
```

AST · строки 34–70

```
35 Инициализирует — : InnerCache(InInnerCache) , bPutOnError(bInPutOnError)
38 Вызывает check(InnerCache)
40 Объявляет — const TCHAR* const CommandLine = FCommandLine::Get();
42 Объявляет — const bool bDefaultMatch = FParse::Param(CommandLine, TEXT("DDC-Verify")) || (String::FindFirst(CommandLine, TEXT("-DDC-Verify="), ESearchCase::IgnoreCase) == INDEX_NONE && String::FindFirst(CommandLine, TEXT("-DDC-VerifyKeys="), ESearchCase::IgnoreCase) == INDEX_NONE);
45 Объявляет — float DefaultRate = bDefaultMatch ? 100.0f : 0.0f;
46 Вызывает FParse::Value(CommandLine, TEXT("-DDC-VerifyRate="), DefaultRate)
48 Записывает в KeyFilter значение FCacheKeyFilter::Parse(CommandLine, TEXT("-DDC-Verify="), TEXT("-DDC-VerifyKeys="), DefaultRate)
50 Объявляет — uint32 Salt;
51 Если (FParse::Value(CommandLine, TEXT("-DDC-VerifySalt="), Salt))
53   Если (Salt == 0)
55     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Verify: Ignoring salt of 0. The salt must be a positive integer.")
58   Иначе
60     Вызывает KeyFilter.SetSalt(Salt)
64 Вызывает UE_CLOGF(KeyFilter.RequiresSalt(), LogDerivedDataCache, Display, "Verify: Using salt -DDC-VerifySalt=%u to filter cache keys to verify.", KeyFilter.GetSalt())
67 Записывает в bPutOnError значение bPutOnError || FParse::Param(CommandLine, TEXT("DDC-VerifyFix"))
68 Вызывает UE_CLOGF(bPutOnError, LogDerivedDataCache, Display, "Verify: Any record or value that differs will be overwritten.")
```

<a id="sym-942402"></a>

## UE::DerivedData::FCacheStoreVerify::~FCacheStoreVerify

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 72 · function

```
UE::DerivedData::FCacheStoreVerify::~FCacheStoreVerify()
```

AST · строки 72–75

```
74 Операция — delete InnerCache
```

<a id="sym-942403"></a>

## UE::DerivedData::FCacheStoreVerify::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 77 · prototype

```
void UE::DerivedData::FCacheStoreVerify::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942420)

<a id="sym-942404"></a>

## UE::DerivedData::FCacheStoreVerify::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 82 · prototype

```
void UE::DerivedData::FCacheStoreVerify::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942432)

<a id="sym-942405"></a>

## UE::DerivedData::FCacheStoreVerify::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 87 · prototype

```
void UE::DerivedData::FCacheStoreVerify::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942433)

<a id="sym-942406"></a>

## UE::DerivedData::FCacheStoreVerify::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 92 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942445)

<a id="sym-942407"></a>

## UE::DerivedData::FCacheStoreVerify::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 97 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942446)

<a id="sym-942408"></a>

## UE::DerivedData::FCacheStoreVerify::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 102 · function

```
void UE::DerivedData::FCacheStoreVerify::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление InnerCache->LegacyStats с аргументами OutNode. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает InnerCache->LegacyStats(OutNode)
```

<a id="sym-942409"></a>

## UE::DerivedData::FCacheStoreVerify::GatherVerificationStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 107 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942453)

<a id="sym-942410"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 128 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetMetaComplete(IRequestOwner & Owner,FVerifyPutState * State,FCacheGetResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942423)

<a id="sym-942411"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 129 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetDataComplete(IRequestOwner & Owner,FVerifyPutState * State,FCacheGetResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942428)

<a id="sym-942412"></a>

## UE::DerivedData::FCacheStoreVerify::GetComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 130 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetComplete(IRequestOwner & Owner,FVerifyPutState * State)
```

[Разбор связанной реализации](symbols-0943.md#sym-942431)

<a id="sym-942413"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 132 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetMetaComplete(IRequestOwner & Owner,FVerifyPutValueState * State,FCacheGetValueResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942436)

<a id="sym-942414"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 133 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetDataComplete(IRequestOwner & Owner,FVerifyPutValueState * State,FCacheGetValueResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942440)

<a id="sym-942415"></a>

## UE::DerivedData::FCacheStoreVerify::GetComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 134 · prototype

```
void UE::DerivedData::FCacheStoreVerify::GetComplete(IRequestOwner & Owner,FVerifyPutValueState * State)
```

[Разбор связанной реализации](symbols-0943.md#sym-942444)

<a id="sym-942416"></a>

## UE::DerivedData::FCacheStoreVerify::CompareRecords

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 136 · prototype

```
bool UE::DerivedData::FCacheStoreVerify::CompareRecords(const FCacheRecord & PutRecord,const FCacheRecord & GetRecord,const FCacheRecordPolicy & Policy,const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0943.md#sym-942447)

<a id="sym-942417"></a>

## UE::DerivedData::FCacheStoreVerify::LogChangedValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 142 · prototype

```
void UE::DerivedData::FCacheStoreVerify::LogChangedValue(const FSharedString & Name,const FCacheKey & Key,const FValueId & Id,const FIoHash & NewRawHash,const FIoHash & OldRawHash,const FCompositeBuffer & NewRawData,const FCompositeBuffer & OldRawData)
```

[Разбор связанной реализации](symbols-0943.md#sym-942451)

<a id="sym-942418"></a>

## UE::DerivedData::FCacheStoreVerify::FTrackedEntryStats::Modify

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 158 · function

```
void UE::DerivedData::FCacheStoreVerify::FTrackedEntryStats::Modify(FCacheBucket Bucket,ModifyT DoModification)
```

AST · строки 158–165

```
160 Объявляет — TUniqueLock DoLock(Lock);
163 Объявляет — FDerivedDataCacheVerificationStat& StatsRef = PerBucketStats.FindOrAdd(Bucket);
164 Вызывает DoModification(StatsRef)
```

<a id="sym-942419"></a>

## UE::DerivedData::GetValuesTotalSize

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 181 · function

```
uint64 UE::DerivedData::GetValuesTotalSize(const TConstArrayView<FValueWithId> & Values)
```

AST · строки 181–189

```
183 Объявляет — uint64 TotalSize = 0;
184 Перебор — for (const FValueWithId& Value : Values)
186   Обновляет TotalSize операцией += с Value.GetRawSize()
188 Возвращает TotalSize
```

<a id="sym-942420"></a>

## UE::DerivedData::FCacheStoreVerify::Put

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 191 · function

```
void UE::DerivedData::FCacheStoreVerify::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 191–243

```
196 Объявляет — TUniquePtr<FVerifyPutState> State = MakeUnique<FVerifyPutState>();
197 Вызывает State->VerifyRequests.Reserve(Requests.Num())
199 Объявляет — FScopeLock Lock(&AlreadyTestedLock);
200 Перебор — for (const FCachePutRequest& Request : Requests)
202   Объявляет — const FCacheKey& Key = Request.Record.GetKey();
203   Объявляет — bool bForward = EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::NonDeterministic) || !KeyFilter.IsMatch(Key);
204   Если (!bForward)
206     Вызывает AlreadyTested.Add(Key, &bForward)
208   Вызывает (bForward ? State->ForwardRequests : State->VerifyRequests).Add(Request)
209   Если (!bForward)
211     Вызывает BucketStats.Modify(Request.Record.GetKey().Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.RecordsTested++; BucketStat.ValuesTested += Request.Record.GetValues().Num(); BucketStat.ValuesTestedBytes += GetValuesTotalSize(Request.Record.GetValues()); })
221 Если (State->VerifyRequests.IsEmpty())
223   Возвращает InnerCache->Put(State->ForwardRequests, Owner, MoveTemp(OnComplete))
226 Объявляет — TArray<FCacheGetRequest> GetMetaRequests;
227 Вызывает GetMetaRequests.Reserve(State->VerifyRequests.Num())
229 Объявляет — uint64 PutIndex = 0;
230 Объявляет — const ECachePolicy GetPolicy = ECachePolicy::Query | ECachePolicy::PartialRecord | ECachePolicy::SkipData;
231 Перебор — for (const FCachePutRequest& PutRequest : State->VerifyRequests)
233   Вызывает GetMetaRequests.Add({PutRequest.Name, PutRequest.Record.GetKey(), GetPolicy, PutIndex++})
237 Записывает в State->OnComplete значение MoveTemp(OnComplete)
238 Записывает в State->ActiveRequests значение GetMetaRequests.Num()
239 Вызывает InnerCache->Get(GetMetaRequests, Owner, [this, &Owner, State = State.Release()](FCacheGetResponse&& MetaResponse) { GetMetaComplete(Owner, State, MoveTemp(MetaResponse)); })
```

<a id="sym-942421"></a>

## UE::DerivedData::FCacheStoreVerify::Put::__anon28974f880102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 212 · function

```
UE::DerivedData::FCacheStoreVerify::Put::__anon28974f880102(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 212–216

```
211 Захват лямбды — [&Request]
213 Операция — BucketStat.RecordsTested++
214 Обновляет BucketStat.ValuesTested операцией += с Request.Record.GetValues().Num()
215 Обновляет BucketStat.ValuesTestedBytes операцией += с GetValuesTotalSize(Request.Record.GetValues())
```

<a id="sym-942422"></a>

## UE::DerivedData::FCacheStoreVerify::Put::__anon28974f880202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 240 · function

```
UE::DerivedData::FCacheStoreVerify::Put::__anon28974f880202(FCacheGetResponse&& MetaResponse)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this, &Owner, State = State.Release()]
241 Вызывает GetMetaComplete(Owner, State, MoveTemp(MetaResponse))
```

<a id="sym-942423"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 245 · function

```
void UE::DerivedData::FCacheStoreVerify::GetMetaComplete(IRequestOwner & Owner,FVerifyPutState * State,FCacheGetResponse && Response)
```

AST · строки 245–295

```
247 Объявляет — FCachePutRequest& Request = State->VerifyRequests[int32(Response.UserData)];
249 Если ((Response.Status == EStatus::Ok) || (Response.Status == EStatus::Error && !Response.Record.GetValues().IsEmpty()))
252   Объявляет — const auto MakeValueTuple = [](const FValueWithId& Value) -> TTuple<FValueId, FIoHash> { return MakeTuple(Value.GetId(), Value.GetRawHash()); };
256   Если (Algo::CompareBy(Request.Record.GetValues(), Response.Record.GetValues(), MakeValueTuple))
258     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Verify: Data in the cache matches newly generated data for %ls from '%ls'.", *WriteToString<96>(Request.Record.GetKey()), *Request.Name)
261     Вызывает State->OnComplete(Request.MakeResponse(EStatus::Ok))
262     Вызывает BucketStats.Modify(Response.Record.GetKey().Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.RecordsMatchedCache++; BucketStat.ValuesMatchedCache += Request.Record.GetValues().Num(); BucketStat.ValuesMatchedCacheBytes += GetValuesTotalSize(Request.Record.GetValues()); })
269   Иначе
271     Объявляет — const ECachePolicy Policy = ECachePolicy::Default | ECachePolicy::PartialRecord;
272     Объявляет — const FCacheGetRequest GetDataRequests[]{{Response.Name, Response.Record.GetKey(), Policy, Response.UserData}};
273     Возвращает InnerCache->Get(GetDataRequests, Owner, [this, &Owner, State](FCacheGetResponse&& DataResponse) { GetDataComplete(Owner, State, MoveTemp(DataResponse)); })
279 Иначе
281   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Verify: Cache did not contain a record for %ls from '%ls'.", *WriteToString<96>(Request.Record.GetKey()), *Request.Name)
284   Вызывает BucketStats.Modify(Response.Record.GetKey().Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.RecordsNotInCache++; BucketStat.ValuesNotInCache += Request.Record.GetValues().Num(); BucketStat.ValuesNotInCacheBytes += GetValuesTotalSize(Request.Record.GetValues()); })
290   Объявляет — FWriteScopeLock Lock(State->Lock);
291   Вызывает State->ForwardRequests.Add(MoveTemp(Request))
294 Вызывает GetComplete(Owner, State)
```

<a id="sym-942424"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 253 · function

```
TTuple<FValueId,FIoHash> UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880302(const FValueWithId& Value)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — []
254 Возвращает MakeTuple(Value.GetId(), Value.GetRawHash())
```

<a id="sym-942425"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 263 · function

```
UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880402(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 263–267

```
262 Захват лямбды — [&Request]
264 Операция — BucketStat.RecordsMatchedCache++
265 Обновляет BucketStat.ValuesMatchedCache операцией += с Request.Record.GetValues().Num()
266 Обновляет BucketStat.ValuesMatchedCacheBytes операцией += с GetValuesTotalSize(Request.Record.GetValues())
```

<a id="sym-942426"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 274 · function

```
UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880502(FCacheGetResponse&& DataResponse)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [this, &Owner, State]
275 Вызывает GetDataComplete(Owner, State, MoveTemp(DataResponse))
```

<a id="sym-942427"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880602

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 285 · function

```
UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880602(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 285–289

```
284 Захват лямбды — [&Request]
286 Операция — BucketStat.RecordsNotInCache++
287 Обновляет BucketStat.ValuesNotInCache операцией += с Request.Record.GetValues().Num()
288 Обновляет BucketStat.ValuesNotInCacheBytes операцией += с GetValuesTotalSize(Request.Record.GetValues())
```

<a id="sym-942428"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 297 · function

```
void UE::DerivedData::FCacheStoreVerify::GetDataComplete(IRequestOwner & Owner,FVerifyPutState * State,FCacheGetResponse && Response)
```

AST · строки 297–342

```
299 Объявляет — FCachePutRequest& Request = State->VerifyRequests[int32(Response.UserData)];
301 Если ((Response.Status == EStatus::Ok) || (Response.Status == EStatus::Error && !Response.Record.GetValues().IsEmpty()))
304   Если (CompareRecords(Request.Record, Response.Record, Request.Policy, Request.Name))
306     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Verify: Data in the cache matches newly generated data for %ls from '%ls'.", *WriteToString<96>(Request.Record.GetKey()), *Request.Name)
309     Вызывает State->OnComplete(Request.MakeResponse(EStatus::Ok))
311   Иначе
311     Если (bPutOnError)
314       Вызывает UE_LOGF(LogDerivedDataCache, Display, "Verify: Writing newly generated data to the cache for %ls from '%ls'.", *WriteToString<96>(Request.Record.GetKey()), *Request.Name)
317       Записывает в Request.Policy значение Request.Policy.Transform([](ECachePolicy P) { return P & ~ECachePolicy::Query; })
318       Объявляет — FWriteScopeLock Lock(State->Lock);
319       Вызывает State->ForwardRequests.Add(MoveTemp(Request))
321     Иначе
323       Вызывает State->OnComplete(Request.MakeResponse(EStatus::Ok))
326 Иначе
328   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "Verify: Cache did not contain a record for %ls from '%ls'.", *WriteToString<96>(Request.Record.GetKey()), *Request.Name)
331   Вызывает BucketStats.Modify(Request.Record.GetKey().Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.RecordsNotInCache++; BucketStat.ValuesNotInCache += Request.Record.GetValues().Num(); BucketStat.ValuesNotInCacheBytes += GetValuesTotalSize(Request.Record.GetValues()); })
337   Объявляет — FWriteScopeLock Lock(State->Lock);
338   Вызывает State->ForwardRequests.Add(MoveTemp(Request))
341 Вызывает GetComplete(Owner, State)
```

<a id="sym-942429"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880702

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 317 · function

```
UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880702(ECachePolicy P)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — []
317 Возвращает P & ~ECachePolicy::Query
```

<a id="sym-942430"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880802

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 332 · function

```
UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880802(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 332–336

```
331 Захват лямбды — [&Request]
333 Операция — BucketStat.RecordsNotInCache++
334 Обновляет BucketStat.ValuesNotInCache операцией += с Request.Record.GetValues().Num()
335 Обновляет BucketStat.ValuesNotInCacheBytes операцией += с GetValuesTotalSize(Request.Record.GetValues())
```

<a id="sym-942431"></a>

## UE::DerivedData::FCacheStoreVerify::GetComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 344 · function

```
void UE::DerivedData::FCacheStoreVerify::GetComplete(IRequestOwner & Owner,FVerifyPutState * State)
```

AST · строки 344–355

```
346 Если (FWriteScopeLock Lock(State->Lock); --State->ActiveRequests > 0)
348   Завершает вызов без значения
350 Если (!State->ForwardRequests.IsEmpty())
352   Вызывает InnerCache->Put(State->ForwardRequests, Owner, MoveTemp(State->OnComplete))
354 Операция — delete State
```

<a id="sym-942432"></a>

## UE::DerivedData::FCacheStoreVerify::Get

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 357 · function

```
void UE::DerivedData::FCacheStoreVerify::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 357–382

```
362 Объявляет — TArray<FCacheGetRequest, TInlineAllocator<8>> ForwardRequests;
363 Объявляет — TArray<FCacheGetRequest, TInlineAllocator<8>> VerifyRequests;
364 Вызывает ForwardRequests.Reserve(Requests.Num())
365 Вызывает VerifyRequests.Reserve(Requests.Num())
367 Объявляет — FScopeLock Lock(&AlreadyTestedLock);
368 Перебор — for (const FCacheGetRequest& Request : Requests)
370   Объявляет — const bool bForward = EnumHasAnyFlags(Request.Policy.GetRecordPolicy(), ECachePolicy::NonDeterministic) || !KeyFilter.IsMatch(Request.Key) || AlreadyTested.Contains(Request.Key);
372   Вызывает (bForward ? ForwardRequests : VerifyRequests).Add(Request)
376 Вызывает CompleteWithStatus(VerifyRequests, OnComplete, EStatus::Error)
378 Если (!ForwardRequests.IsEmpty())
380   Вызывает InnerCache->Get(ForwardRequests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942433"></a>

## UE::DerivedData::FCacheStoreVerify::PutValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 384 · function

```
void UE::DerivedData::FCacheStoreVerify::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 384–434

```
389 Объявляет — TUniquePtr<FVerifyPutValueState> State = MakeUnique<FVerifyPutValueState>();
390 Вызывает State->VerifyRequests.Reserve(Requests.Num())
392 Объявляет — FScopeLock Lock(&AlreadyTestedLock);
393 Перебор — for (const FCachePutValueRequest& Request : Requests)
395   Объявляет — bool bForward = EnumHasAnyFlags(Request.Policy, ECachePolicy::NonDeterministic) || !KeyFilter.IsMatch(Request.Key);
396   Если (!bForward)
398     Вызывает AlreadyTested.Add(Request.Key, &bForward)
400   Вызывает (bForward ? State->ForwardRequests : State->VerifyRequests).Add(Request)
401   Если (!bForward)
403     Вызывает BucketStats.Modify(Request.Key.Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.ValuesTested++; BucketStat.ValuesTestedBytes += Request.Value.GetRawSize(); })
412 Если (State->VerifyRequests.IsEmpty())
414   Возвращает InnerCache->PutValue(State->ForwardRequests, Owner, MoveTemp(OnComplete))
417 Объявляет — TArray<FCacheGetValueRequest> GetMetaRequests;
418 Вызывает GetMetaRequests.Reserve(State->VerifyRequests.Num())
420 Объявляет — uint64 PutIndex = 0;
421 Объявляет — const ECachePolicy GetPolicy = ECachePolicy::Query | ECachePolicy::SkipData;
422 Перебор — for (const FCachePutValueRequest& PutRequest : State->VerifyRequests)
424   Вызывает GetMetaRequests.Add({PutRequest.Name, PutRequest.Key, GetPolicy, PutIndex++})
428 Записывает в State->OnComplete значение MoveTemp(OnComplete)
429 Записывает в State->ActiveRequests значение GetMetaRequests.Num()
430 Вызывает InnerCache->GetValue(GetMetaRequests, Owner, [this, &Owner, State = State.Release()](FCacheGetValueResponse&& MetaResponse) { GetMetaComplete(Owner, State, MoveTemp(MetaResponse)); })
```

<a id="sym-942434"></a>

## UE::DerivedData::FCacheStoreVerify::PutValue::__anon28974f880902

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 404 · function

```
UE::DerivedData::FCacheStoreVerify::PutValue::__anon28974f880902(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 404–407

```
403 Захват лямбды — [&Request]
405 Операция — BucketStat.ValuesTested++
406 Обновляет BucketStat.ValuesTestedBytes операцией += с Request.Value.GetRawSize()
```

<a id="sym-942435"></a>

## UE::DerivedData::FCacheStoreVerify::PutValue::__anon28974f880a02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 431 · function

```
UE::DerivedData::FCacheStoreVerify::PutValue::__anon28974f880a02(FCacheGetValueResponse&& MetaResponse)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [this, &Owner, State = State.Release()]
432 Вызывает GetMetaComplete(Owner, State, MoveTemp(MetaResponse))
```

<a id="sym-942436"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 436 · function

```
void UE::DerivedData::FCacheStoreVerify::GetMetaComplete(IRequestOwner & Owner,FVerifyPutValueState * State,FCacheGetValueResponse && Response)
```

AST · строки 436–478

```
438 Объявляет — FCachePutValueRequest& Request = State->VerifyRequests[int32(Response.UserData)];
440 Если (Response.Status == EStatus::Ok)
442   Если (Request.Value.GetRawHash() == Response.Value.GetRawHash())
444     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Verify: Data in the cache matches newly generated data for %ls from '%ls'.", *WriteToString<96>(Request.Key), *Request.Name)
447     Вызывает State->OnComplete(Request.MakeResponse(EStatus::Ok))
448     Вызывает BucketStats.Modify(Response.Key.Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.ValuesMatchedCache++; BucketStat.ValuesMatchedCacheBytes += Request.Value.GetRawSize(); })
454   Иначе
456     Объявляет — const FCacheGetValueRequest GetDataRequests[]{{Response.Name, Response.Key, ECachePolicy::Default, Response.UserData}};
457     Возвращает InnerCache->GetValue(GetDataRequests, Owner, [this, &Owner, State](FCacheGetValueResponse&& DataResponse) { GetDataComplete(Owner, State, MoveTemp(DataResponse)); })
463 Иначе
465   Вызывает UE_LOGF(LogDerivedDataCache, Display, "Verify: Cache did not contain a value for %ls from '%ls'.", *WriteToString<96>(Request.Key), *Request.Name)
468   Вызывает BucketStats.Modify(Response.Key.Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.ValuesNotInCache++; BucketStat.ValuesNotInCacheBytes += Request.Value.GetRawSize(); })
473   Объявляет — FWriteScopeLock Lock(State->Lock);
474   Вызывает State->ForwardRequests.Add(MoveTemp(Request))
477 Вызывает GetComplete(Owner, State)
```

<a id="sym-942437"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880b02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 449 · function

```
UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880b02(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 449–452

```
448 Захват лямбды — [&Request]
450 Операция — BucketStat.ValuesMatchedCache++
451 Обновляет BucketStat.ValuesMatchedCacheBytes операцией += с Request.Value.GetRawSize()
```

<a id="sym-942438"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880c02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 458 · function

```
UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880c02(FCacheGetValueResponse&& DataResponse)
```

Лямбда AST · строки 458–460

```
457 Захват лямбды — [this, &Owner, State]
459 Вызывает GetDataComplete(Owner, State, MoveTemp(DataResponse))
```

<a id="sym-942439"></a>

## UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880d02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 469 · function

```
UE::DerivedData::FCacheStoreVerify::GetMetaComplete::__anon28974f880d02(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 469–472

```
468 Захват лямбды — [&Request]
470 Операция — BucketStat.ValuesNotInCache++
471 Обновляет BucketStat.ValuesNotInCacheBytes операцией += с Request.Value.GetRawSize()
```

<a id="sym-942440"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 480 · function

```
void UE::DerivedData::FCacheStoreVerify::GetDataComplete(IRequestOwner & Owner,FVerifyPutValueState * State,FCacheGetValueResponse && Response)
```

AST · строки 480–539

```
482 Объявляет — FCachePutValueRequest& Request = State->VerifyRequests[int32(Response.UserData)];
484 Если (Response.Status == EStatus::Ok)
486   Если (Request.Value.GetRawHash() == Response.Value.GetRawHash())
488     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Verify: Data in the cache matches newly generated data for %ls from '%ls'.", *WriteToString<96>(Request.Key), *Request.Name)
491     Вызывает State->OnComplete(Request.MakeResponse(EStatus::Ok))
492     Вызывает BucketStats.Modify(Response.Key.Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.ValuesMatchedCache++; BucketStat.ValuesMatchedCacheBytes += Request.Value.GetRawSize(); })
498   Иначе
500     Вызывает LogChangedValue(Request.Name, Request.Key, FValueId::Null, Request.Value.GetRawHash(), Response.Value.GetRawHash(), Request.Value.GetData().DecompressToComposite(), Response.Value.GetData().DecompressToComposite())
503     Вызывает BucketStats.Modify(Response.Key.Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.ValuesChanged++; BucketStat.ValuesChangedBytes += Request.Value.GetRawSize(); })
508     Если (bPutOnError)
511       Вызывает UE_LOGF(LogDerivedDataCache, Display, "Verify: Writing newly generated data to the cache for %ls from '%ls'.", *WriteToString<96>(Request.Key), *Request.Name)
514       Обновляет Request.Policy операцией &= с ~ECachePolicy::Query
515       Объявляет — FWriteScopeLock Lock(State->Lock);
516       Вызывает State->ForwardRequests.Add(MoveTemp(Request))
518     Иначе
520       Вызывает State->OnComplete(Request.MakeResponse(EStatus::Ok))
524 Иначе
526   Вызывает UE_LOGF(LogDerivedDataCache, Display, "Verify: Cache did not contain a value for %ls from '%ls'.", *WriteToString<96>(Request.Key), *Request.Name)
529   Вызывает BucketStats.Modify(Response.Key.Bucket, [&Request](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.ValuesNotInCache++; BucketStat.ValuesNotInCacheBytes += Request.Value.GetRawSize(); })
534   Объявляет — FWriteScopeLock Lock(State->Lock);
535   Вызывает State->ForwardRequests.Add(MoveTemp(Request))
538 Вызывает GetComplete(Owner, State)
```

<a id="sym-942441"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880e02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 493 · function

```
UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880e02(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 493–496

```
492 Захват лямбды — [&Request]
494 Операция — BucketStat.ValuesMatchedCache++
495 Обновляет BucketStat.ValuesMatchedCacheBytes операцией += с Request.Value.GetRawSize()
```

<a id="sym-942442"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880f02

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 504 · function

```
UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f880f02(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 504–507

```
503 Захват лямбды — [&Request]
505 Операция — BucketStat.ValuesChanged++
506 Обновляет BucketStat.ValuesChangedBytes операцией += с Request.Value.GetRawSize()
```

<a id="sym-942443"></a>

## UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f881002

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 530 · function

```
UE::DerivedData::FCacheStoreVerify::GetDataComplete::__anon28974f881002(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 530–533

```
529 Захват лямбды — [&Request]
531 Операция — BucketStat.ValuesNotInCache++
532 Обновляет BucketStat.ValuesNotInCacheBytes операцией += с Request.Value.GetRawSize()
```

<a id="sym-942444"></a>

## UE::DerivedData::FCacheStoreVerify::GetComplete

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 541 · function

```
void UE::DerivedData::FCacheStoreVerify::GetComplete(IRequestOwner & Owner,FVerifyPutValueState * State)
```

AST · строки 541–552

```
543 Если (FWriteScopeLock Lock(State->Lock); --State->ActiveRequests > 0)
545   Завершает вызов без значения
547 Если (!State->ForwardRequests.IsEmpty())
549   Вызывает InnerCache->PutValue(State->ForwardRequests, Owner, MoveTemp(State->OnComplete))
551 Операция — delete State
```

<a id="sym-942445"></a>

## UE::DerivedData::FCacheStoreVerify::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 554 · function

```
void UE::DerivedData::FCacheStoreVerify::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 554–579

```
559 Объявляет — TArray<FCacheGetValueRequest, TInlineAllocator<8>> ForwardRequests;
560 Объявляет — TArray<FCacheGetValueRequest, TInlineAllocator<8>> VerifyRequests;
561 Вызывает ForwardRequests.Reserve(Requests.Num())
562 Вызывает VerifyRequests.Reserve(Requests.Num())
564 Объявляет — FScopeLock Lock(&AlreadyTestedLock);
565 Перебор — for (const FCacheGetValueRequest& Request : Requests)
567   Объявляет — const bool bForward = EnumHasAnyFlags(Request.Policy, ECachePolicy::NonDeterministic) || !KeyFilter.IsMatch(Request.Key) || AlreadyTested.Contains(Request.Key);
569   Вызывает (bForward ? ForwardRequests : VerifyRequests).Add(Request)
573 Вызывает CompleteWithStatus(VerifyRequests, OnComplete, EStatus::Error)
575 Если (!ForwardRequests.IsEmpty())
577   Вызывает InnerCache->GetValue(ForwardRequests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942446"></a>

## UE::DerivedData::FCacheStoreVerify::GetChunks

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 581 · function

```
void UE::DerivedData::FCacheStoreVerify::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 581–606

```
586 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<8>> ForwardRequests;
587 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<8>> VerifyRequests;
588 Вызывает ForwardRequests.Reserve(Requests.Num())
589 Вызывает VerifyRequests.Reserve(Requests.Num())
591 Объявляет — FScopeLock Lock(&AlreadyTestedLock);
592 Перебор — for (const FCacheGetChunkRequest& Request : Requests)
594   Объявляет — const bool bForward = EnumHasAnyFlags(Request.Policy, ECachePolicy::NonDeterministic) || !KeyFilter.IsMatch(Request.Key) || AlreadyTested.Contains(Request.Key);
596   Вызывает (bForward ? ForwardRequests : VerifyRequests).Add(Request)
600 Вызывает CompleteWithStatus(VerifyRequests, OnComplete, EStatus::Error)
602 Если (!ForwardRequests.IsEmpty())
604   Вызывает InnerCache->GetChunks(ForwardRequests, Owner, MoveTemp(OnComplete))
```

<a id="sym-942447"></a>

## UE::DerivedData::FCacheStoreVerify::CompareRecords

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 608 · function

```
bool UE::DerivedData::FCacheStoreVerify::CompareRecords(const FCacheRecord & PutRecord,const FCacheRecord & GetRecord,const FCacheRecordPolicy & Policy,const FSharedString & Name)
```

AST · строки 608–716

```
614 Объявляет — bool bEqual = true;
616 Объявляет — const FCacheKey& Key = PutRecord.GetKey();
617 Объявляет — const TConstArrayView<FValueWithId> PutValues = PutRecord.GetValues();
618 Объявляет — const TConstArrayView<FValueWithId> GetValues = GetRecord.GetValues();
619 Объявляет — const FValueWithId* PutIt = PutValues.GetData();
620 Объявляет — const FValueWithId* GetIt = GetValues.GetData();
621 Объявляет — const FValueWithId* const PutEnd = PutIt + PutValues.Num();
622 Объявляет — const FValueWithId* const GetEnd = GetIt + GetValues.Num();
623 Объявляет — uint32 ValuesDifferent = 0, ValuesMatch = 0, NewValues = 0, MissingValues = 0;
624 Объявляет — uint64 ValuesDifferentBytes = 0, ValuesMatchBytes = 0, NewValuesBytes = 0, MissingValuesBytes = 0;
626 Объявляет — const auto LogNewValue = [&Name, &Key, &NewValues, &NewValuesBytes](const FValueWithId& Value) { UE_LOGF(LogDerivedDataCache, Error, "Verify: Value %ls with hash %ls is in the new record but does not exist in the cache for %ls from '%ls'.", *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), *Name); NewValues++; NewValuesBytes += Value.GetRawSize(); };
635 Объявляет — const auto LogOldValue = [&Name, &Key, &MissingValues, &MissingValuesBytes](const FValueWithId& Value) { UE_LOGF(LogDerivedDataCache, Error, "Verify: Value %ls with hash %ls is in the cache but does not exist in the new record for %ls from '%ls'.", *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), *Name); MissingValues++; MissingValuesBytes += Value.GetRawSize(); };
644 Цикл с условием — while (PutIt != PutEnd && GetIt != GetEnd)
646   Если (PutIt->GetId() == GetIt->GetId())
648     Если (PutIt->GetRawHash() != GetIt->GetRawHash())
650       Если (!EnumHasAnyFlags(Policy.GetValuePolicy(PutIt->GetId()), ECachePolicy::NonDeterministic))
652         Вызывает LogChangedValue(Name, Key, PutIt->GetId(), PutIt->GetRawHash(), GetIt->GetRawHash(), PutIt->GetData().DecompressToComposite(), GetIt->GetData().DecompressToComposite())
655         Записывает в bEqual значение false
656         Операция — ValuesDifferent++
657         Обновляет ValuesDifferentBytes операцией += с PutIt->GetRawSize()
659       Иначе
661         Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "Verify: Value %ls has hash %ls in the newly generated data and hash %ls in the cache for %ls from '%ls'. " "The value is expected to be non-deterministic.", *WriteToString<32>(PutIt->GetId()), *WriteToString<48>(PutIt->GetRawHash()), *WriteToString<48>(GetIt->GetRawHash()), *WriteToString<96>(Key), *Name)
666         Операция — ValuesMatch++
667         Обновляет ValuesMatchBytes операцией += с PutIt->GetRawSize()
670     Иначе
672       Операция — ValuesMatch++
673       Обновляет ValuesMatchBytes операцией += с PutIt->GetRawSize()
675     Операция — ++PutIt
676     Операция — ++GetIt
678   Иначе
678     Если (PutIt->GetId() < GetIt->GetId())
680       Вызывает LogNewValue(*PutIt++)
681       Записывает в bEqual значение false
683     Иначе
685       Вызывает LogOldValue(*GetIt++)
686       Записывает в bEqual значение false
690 Цикл с условием — while (PutIt != PutEnd)
692   Вызывает LogNewValue(*PutIt++)
693   Записывает в bEqual значение false
696 Цикл с условием — while (GetIt != GetEnd)
698   Вызывает LogOldValue(*GetIt++)
699   Записывает в bEqual значение false
702 Вызывает BucketStats.Modify(PutRecord.GetKey().Bucket, [&](FDerivedDataCacheVerificationStat& BucketStat) { BucketStat.RecordsMatchedCache += bEqual ? 1 : 0; BucketStat.ValuesMatchedCache += ValuesMatch; BucketStat.ValuesMatchedCacheBytes += ValuesMatchBytes; BucketStat.ValuesNotInCache += NewValues; BucketStat.ValuesNotInCacheBytes += NewValuesBytes; BucketStat.ValuesChanged += ValuesDifferent; BucketStat.ValuesChangedBytes += ValuesDifferentBytes; BucketStat.ValuesNotInRequest += MissingValues; BucketStat.ValuesNotInRequestBytes += MissingValuesBytes; })
715 Возвращает bEqual
```

<a id="sym-942448"></a>

## UE::DerivedData::FCacheStoreVerify::CompareRecords::__anon28974f881102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 627 · function

```
UE::DerivedData::FCacheStoreVerify::CompareRecords::__anon28974f881102(const FValueWithId& Value)
```

Лямбда AST · строки 627–633

```
626 Захват лямбды — [&Name, &Key, &NewValues, &NewValuesBytes]
628 Вызывает UE_LOGF(LogDerivedDataCache, Error, "Verify: Value %ls with hash %ls is in the new record but does not exist in the cache for %ls from '%ls'.", *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), *Name)
631 Операция — NewValues++
632 Обновляет NewValuesBytes операцией += с Value.GetRawSize()
```

<a id="sym-942449"></a>

## UE::DerivedData::FCacheStoreVerify::CompareRecords::__anon28974f881202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 636 · function

```
UE::DerivedData::FCacheStoreVerify::CompareRecords::__anon28974f881202(const FValueWithId& Value)
```

Лямбда AST · строки 636–642

```
635 Захват лямбды — [&Name, &Key, &MissingValues, &MissingValuesBytes]
637 Вызывает UE_LOGF(LogDerivedDataCache, Error, "Verify: Value %ls with hash %ls is in the cache but does not exist in the new record for %ls from '%ls'.", *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), *Name)
640 Операция — MissingValues++
641 Обновляет MissingValuesBytes операцией += с Value.GetRawSize()
```

<a id="sym-942450"></a>

## UE::DerivedData::FCacheStoreVerify::CompareRecords::__anon28974f881302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 703 · function

```
UE::DerivedData::FCacheStoreVerify::CompareRecords::__anon28974f881302(FDerivedDataCacheVerificationStat& BucketStat)
```

Лямбда AST · строки 703–713

```
702 Захват лямбды — [&]
704 Обновляет BucketStat.RecordsMatchedCache операцией += с bEqual ? 1 : 0
705 Обновляет BucketStat.ValuesMatchedCache операцией += с ValuesMatch
706 Обновляет BucketStat.ValuesMatchedCacheBytes операцией += с ValuesMatchBytes
707 Обновляет BucketStat.ValuesNotInCache операцией += с NewValues
708 Обновляет BucketStat.ValuesNotInCacheBytes операцией += с NewValuesBytes
709 Обновляет BucketStat.ValuesChanged операцией += с ValuesDifferent
710 Обновляет BucketStat.ValuesChangedBytes операцией += с ValuesDifferentBytes
711 Обновляет BucketStat.ValuesNotInRequest операцией += с MissingValues
712 Обновляет BucketStat.ValuesNotInRequestBytes операцией += с MissingValuesBytes
```

<a id="sym-942451"></a>

## UE::DerivedData::FCacheStoreVerify::LogChangedValue

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 718 · function

```
void UE::DerivedData::FCacheStoreVerify::LogChangedValue(const FSharedString & Name,const FCacheKey & Key,const FValueId & Id,const FIoHash & NewRawHash,const FIoHash & OldRawHash,const FCompositeBuffer & NewRawData,const FCompositeBuffer & OldRawData)
```

AST · строки 718–766

```
727 Объявляет — TStringBuilder<32> IdString;
728 Если (Id.IsValid())
730   Операция — IdString << TEXT(' ') << Id
733 Объявляет — const auto LogDataToFile = [&Name, &Key, &Id, &IdString](const FIoHash& RawHash, const FCompositeBuffer& RawData, FStringView Extension) { if (!RawData.IsNull()) { TStringBuilder<256> Path; FPathViews::Append(Path, FPaths::ProjectSavedDir(), TEXT("VerifyDDC"), TEXT("")); Path << Key.Bucket << TEXT('_') << Key.Hash; if (Id.IsValid()) { Path << TEXT('_') << Id; } Path << Extension; if (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent)}) { for (const FSharedBuffer& Segment : RawData.GetSegments()) { Ar->Serialize(const_cast<void*>(Segment.GetData()), int64(Segment.GetSize())); } } } else { UE_LOGF(LogDerivedDataCache, Log, "Verify: Value%ls does not have data with hash %ls to save to disk for %ls from '%ls'.", *IdString, *WriteToString<48>(RawHash), *WriteToString<96>(Key), *Name); } };
761 Вызывает UE_LOGF(LogDerivedDataCache, Error, "Verify: Value%ls has hash %ls in the newly generated data and hash %ls in the cache for %ls from '%ls'.", *IdString, *WriteToString<48>(NewRawHash), *WriteToString<48>(OldRawHash), *WriteToString<96>(Key), *Name)
764 Вызывает LogDataToFile(NewRawHash, NewRawData, TEXTVIEW(".verify"))
765 Вызывает LogDataToFile(OldRawHash, OldRawData, TEXTVIEW(".fromcache"))
```

<a id="sym-942452"></a>

## UE::DerivedData::FCacheStoreVerify::LogChangedValue::__anon28974f881402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 734 · function

```
UE::DerivedData::FCacheStoreVerify::LogChangedValue::__anon28974f881402(const FIoHash& RawHash, const FCompositeBuffer& RawData, FStringView Extension)
```

Лямбда AST · строки 734–759

```
733 Захват лямбды — [&Name, &Key, &Id, &IdString]
735 Если (!RawData.IsNull())
737   Объявляет — TStringBuilder<256> Path;
738   Вызывает FPathViews::Append(Path, FPaths::ProjectSavedDir(), TEXT("VerifyDDC"), TEXT(""))
739   Операция — Path << Key.Bucket << TEXT('_') << Key.Hash
740   Если (Id.IsValid())
742     Операция — Path << TEXT('_') << Id
744   Операция — Path << Extension
745   Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent)})
747     Перебор — for (const FSharedBuffer& Segment : RawData.GetSegments())
749       Вызывает Ar->Serialize(const_cast<void*>(Segment.GetData()), int64(Segment.GetSize()))
753 Иначе
755   Вызывает UE_LOGF(LogDerivedDataCache, Log, "Verify: Value%ls does not have data with hash %ls to save to disk for %ls from '%ls'.", *IdString, *WriteToString<48>(RawHash), *WriteToString<96>(Key), *Name)
```

<a id="sym-942453"></a>

## UE::DerivedData::FCacheStoreVerify::GatherVerificationStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 768 · function

```
void UE::DerivedData::FCacheStoreVerify::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

AST · строки 768–787

```
771 Объявляет — TUniqueLock DoLock(BucketStats.Lock);
772 Перебор — for (const TPair<FCacheBucket, FDerivedDataCacheVerificationStat>& Entry : BucketStats.PerBucketStats)
774   Объявляет — TStringBuilder<64> BucketName;
775   Вызывает Entry.Key.ToDisplayName(BucketName)
776   Объявляет — FDerivedDataCacheVerificationStat* StatToRecord = Algo::FindBy(OutStats.Entries, BucketName.ToView(), &FDerivedDataCacheVerificationStat::BucketName);
777   Если (StatToRecord != nullptr)
779     Обновляет *StatToRecord операцией += с Entry.Value
781   Иначе
783     Объявляет — FDerivedDataCacheVerificationStat& NewEntry = OutStats.Entries.Emplace_GetRef(Entry.Value);
784     Записывает в NewEntry.BucketName значение BucketName
```

<a id="sym-942454"></a>

## UE::DerivedData::CreateCacheStoreVerify

Source/Developer/DerivedDataCache/Private/DerivedDataCacheStoreVerify.cpp, строка 789 · function

```
ILegacyCacheStore * UE::DerivedData::CreateCacheStoreVerify(ILegacyCacheStore * InnerCache,bool bPutOnError)
```

AST · строки 789–792

```
791 Возвращает new FCacheStoreVerify(InnerCache, bPutOnError)
```

<a id="sym-942455"></a>

## GatherDerivedDataCacheResourceStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 7 · function

```
void GatherDerivedDataCacheResourceStats(TArray<FDerivedDataCacheResourceStat> & DDCResourceStats)
```

AST · строки 7–113

```
9 Ветка препроцессора — #if ENABLE_COOK_STATS
11   Объявляет — TSet<FDerivedDataCacheResourceStat, FDerivedDataCacheResourceStatKeyFuncs> DDCResourceStatsSet;
14   Объявляет — auto LogStatsFunc = [&DDCResourceStatsSet] (const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes) { if (StatName.EndsWith(TEXT(".Usage"), ESearchCase::IgnoreCase)) { // Anything that ends in .Usage is assumed to be an instance of FCookStats.FDDCResourceUsageStats. We'll log that using custom formatting. FString AssetType = StatName; AssetType.RemoveFromEnd(TEXT(".Usage"), ESearchCase::IgnoreCase); // See if the asset has a subtype (found via the "Node" parameter")
			const FCookStatsManager::StringKeyValue* AssetSubType = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("Node"); });
			if (AssetSubType && AssetSubType->Value.Len() > 0)
			{
				AssetType += FString::Printf(TEXT(" (%s)"), *AssetSubType->Value);
			}

			if (AssetType.Contains("DDC"))
				return;

			int64 AssetCount = 0;

			const FCookStatsManager::StringKeyValue* CountAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("Count"); });

			if (CountAttr)
			{
				LexFromString(AssetCount, *CountAttr->Value);
			}

			if (AssetCount == 0)
				return;

			// Pull the Time and Size attributes and AddOrAccumulate them into the set of stats. Ugly string/container manipulation code courtesy of UE4/C++.
			const FCookStatsManager::StringKeyValue* AssetTimeSecAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("TimeSec"); });
			double AssetTimeSec = 0.0;

			if (AssetTimeSecAttr)
			{
				LexFromString(AssetTimeSec, *AssetTimeSecAttr->Value);
			}

			const FCookStatsManager::StringKeyValue* AssetSizeMBAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("MB"); });
			double AssetSizeMB = 0.0;

			if (AssetSizeMBAttr)
			{
				LexFromString(AssetSizeMB, *AssetSizeMBAttr->Value);
			}

			const FCookStatsManager::StringKeyValue* ThreadNameAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("ThreadName"); });
			bool bIsGameThreadTime = ThreadNameAttr != nullptr && ThreadNameAttr->Value == TEXT("GameThread");

			const FCookStatsManager::StringKeyValue* HitOrMissAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("HitOrMiss"); });
			bool bWasMiss = HitOrMissAttr != nullptr && HitOrMissAttr->Value == TEXT("Miss");

			const FCookStatsManager::StringKeyValue* Call = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("Call"); });
			bool bWasGet = Call != nullptr && Call->Value == TEXT("Get"); FDerivedDataCacheResourceStat Stat(AssetType); if (bWasMiss) { Stat = FDerivedDataCacheResourceStat(AssetType, bIsGameThreadTime, 0, 0, 0, AssetTimeSec, AssetSizeMB, AssetCount); } else { Stat = FDerivedDataCacheResourceStat(AssetType, bIsGameThreadTime, AssetTimeSec, AssetSizeMB, AssetCount, 0, 0, 0); } FDerivedDataCacheResourceStat* ExistingStat = DDCResourceStatsSet.Find(AssetType); if (ExistingStat) { *ExistingStat += Stat; } else { DDCResourceStatsSet.Add(Stat); } } };
95   Вызывает FCookStatsManager::LogCookStats(LogStatsFunc)
98   Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceStatsSet)
100     Вызывает DDCResourceStats.Add(Stat)
104   Объявляет — FDerivedDataCacheResourceStat StatTotal(TEXT("Total"));
106   Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceStats)
108     Обновляет StatTotal операцией += с Stat
111   Вызывает DDCResourceStats.Emplace(StatTotal)
```

<a id="sym-942456"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 16 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102(const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes)
```

Лямбда AST · строки 16–92

```
14 Захват лямбды — [&DDCResourceStatsSet]
17 Если (StatName.EndsWith(TEXT(".Usage"), ESearchCase::IgnoreCase))
20   Объявляет — FString AssetType = StatName;
21   Вызывает AssetType.RemoveFromEnd(TEXT(".Usage"), ESearchCase::IgnoreCase)
23   Объявляет — const FCookStatsManager::StringKeyValue* AssetSubType = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("Node"); });
24   Если (AssetSubType && AssetSubType->Value.Len() > 0)
26     Обновляет AssetType операцией += с FString::Printf(TEXT(" (%s)"), *AssetSubType->Value)
29   Если (AssetType.Contains("DDC"))
30     Завершает вызов без значения
32   Объявляет — int64 AssetCount = 0;
34   Объявляет — const FCookStatsManager::StringKeyValue* CountAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("Count"); });
36   Если (CountAttr)
38     Вызывает LexFromString(AssetCount, *CountAttr->Value)
41   Если (AssetCount == 0)
42     Завершает вызов без значения
45   Объявляет — const FCookStatsManager::StringKeyValue* AssetTimeSecAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("TimeSec"); });
46   Объявляет — double AssetTimeSec = 0.0;
48   Если (AssetTimeSecAttr)
50     Вызывает LexFromString(AssetTimeSec, *AssetTimeSecAttr->Value)
53   Объявляет — const FCookStatsManager::StringKeyValue* AssetSizeMBAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("MB"); });
54   Объявляет — double AssetSizeMB = 0.0;
56   Если (AssetSizeMBAttr)
58     Вызывает LexFromString(AssetSizeMB, *AssetSizeMBAttr->Value)
61   Объявляет — const FCookStatsManager::StringKeyValue* ThreadNameAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("ThreadName"); });
62   Объявляет — bool bIsGameThreadTime = ThreadNameAttr != nullptr && ThreadNameAttr->Value == TEXT("GameThread");
64   Объявляет — const FCookStatsManager::StringKeyValue* HitOrMissAttr = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("HitOrMiss"); });
65   Объявляет — bool bWasMiss = HitOrMissAttr != nullptr && HitOrMissAttr->Value == TEXT("Miss");
67   Объявляет — const FCookStatsManager::StringKeyValue* Call = StatAttributes.FindByPredicate([](const FCookStatsManager::StringKeyValue& Item) { return Item.Key == TEXT("Call"); });
68   Объявляет — bool bWasGet = Call != nullptr && Call->Value == TEXT("Get");
70   Объявляет — FDerivedDataCacheResourceStat Stat(AssetType);
72   Если (bWasMiss)
74     Записывает в Stat значение FDerivedDataCacheResourceStat(AssetType, bIsGameThreadTime, 0, 0, 0, AssetTimeSec, AssetSizeMB, AssetCount)
76   Иначе
78     Записывает в Stat значение FDerivedDataCacheResourceStat(AssetType, bIsGameThreadTime, AssetTimeSec, AssetSizeMB, AssetCount, 0, 0, 0)
81   Объявляет — FDerivedDataCacheResourceStat* ExistingStat = DDCResourceStatsSet.Find(AssetType);
83   Если (ExistingStat)
85     Обновляет *ExistingStat операцией += с Stat
87   Иначе
89     Вызывает DDCResourceStatsSet.Add(Stat)
```

<a id="sym-942457"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0202

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 23 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0202(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — []
23 Возвращает Item.Key == TEXT("Node")
```

<a id="sym-942458"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0302

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 34 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0302(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает Item.Key == TEXT("Count")
```

<a id="sym-942459"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0402

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 45 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0402(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает Item.Key == TEXT("TimeSec")
```

<a id="sym-942460"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0502

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 53 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0502(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает Item.Key == TEXT("MB")
```

<a id="sym-942461"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0602

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 61 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0602(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — []
61 Возвращает Item.Key == TEXT("ThreadName")
```

<a id="sym-942462"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0702

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 64 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0702(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Возвращает Item.Key == TEXT("HitOrMiss")
```

<a id="sym-942463"></a>

## GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0802

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 67 · function

```
GatherDerivedDataCacheResourceStats::__anonc3e82e4a0102::__anonc3e82e4a0802(const FCookStatsManager::StringKeyValue& Item)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Item.Key == TEXT("Call")
```

<a id="sym-942464"></a>

## GatherDerivedDataCacheSummaryStats

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 115 · function

```
void GatherDerivedDataCacheSummaryStats(FDerivedDataCacheSummaryStats & DDCSummaryStats)
```

AST · строки 115–131

```
117 Ветка препроцессора — #if ENABLE_COOK_STATS
119   Объявляет — auto LogStatsFunc = [&DDCSummaryStats] (const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes) { if (StatName == TEXT("DDC.Summary")) { DDCSummaryStats.Stats.Append(StatAttributes); } };
129   Вызывает FCookStatsManager::LogCookStats(LogStatsFunc)
```

<a id="sym-942465"></a>

## GatherDerivedDataCacheSummaryStats::__anonc3e82e4a0902

Source/Developer/DerivedDataCache/Private/DerivedDataCacheUsageStats.cpp, строка 121 · function

```
GatherDerivedDataCacheSummaryStats::__anonc3e82e4a0902(const FString& StatName, const TArray<FCookStatsManager::StringKeyValue>& StatAttributes)
```

Лямбда AST · строки 121–126

```
119 Захват лямбды — [&DDCSummaryStats]
122 Если (StatName == TEXT("DDC.Summary"))
124   Вызывает DDCSummaryStats.Stats.Append(StatAttributes)
```

<a id="sym-942466"></a>

## UE::DerivedData::Config::FConfigIterator::FConfigIterator

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 30 · function

```
UE::DerivedData::Config::FConfigIterator::FConfigIterator(FStringView Config)
```

AST · строки 30–43

```
32 Записывает в Config значение FAsciiSet::TrimPrefixWith(Config, WhiteSpaceSet)
33 Если (Config.StartsWith(ObjectStartChar))
35   Записывает в Tail значение Config.RightChop(1)
36   Операция — ++*this
38 Иначе
40   Записывает в bAtEnd значение true
41   Записывает в bError значение true
```

<a id="sym-942467"></a>

## UE::DerivedData::Config::FConfigIterator::operator ++

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 45 · function

```
FConfigIterator & UE::DerivedData::Config::FConfigIterator::operator ++()
```

Границы Ctags · строки 45–128

```
47 Если (bLastField)
49   Записывает в bAtEnd значение true
52 Если (bAtEnd)
54   Возвращает *this
58 Объявляет — FStringView Config = Tail;
59 Записывает в Config значение FAsciiSet::TrimPrefixWith(Config, WhiteSpaceSet)
60 Записывает в Name значение FAsciiSet::FindPrefixWith(Config, FieldNameSet)
61 Если (!Name.IsEmpty())
63   Объявляет — FStringView Rest = Config.RightChop(Name.Len());
64   Записывает в Rest значение FAsciiSet::TrimPrefixWith(Rest, WhiteSpaceSet)
65   Если (Rest.StartsWith(ValueDelimiterChar))
67     Записывает в Config значение Rest.RightChop(1)
68     Записывает в Config значение FAsciiSet::TrimPrefixWith(Config, WhiteSpaceSet)
70   Иначе
72     Вызывает Name.Reset()
77 Объявляет — FStringView NextTail = Config;
78 Цикл — for (int32 ObjectCount = 0;;)
80   Если (ObjectCount)
82     Записывает в NextTail значение FAsciiSet::TrimPrefixWithout(NextTail, ObjectStartSet | ObjectEndSet | QuoteSet)
84   Иначе
86     Записывает в NextTail значение FAsciiSet::TrimPrefixWithout(NextTail, FieldDelimiterSet | ObjectStartSet | ObjectEndSet | QuoteSet)
89   Если (NextTail.IsEmpty())
91     Записывает в bAtEnd значение true
92     Записывает в bError значение true
93     Возвращает *this
96   Объявляет — const TCHAR Control = *NextTail.GetData();
97   Записывает в bLastField значение (Control == ObjectEndChar)
98   Вызывает NextTail.RightChopInline(1)
100   Если (bLastField || Control == FieldDelimiterChar)
102     Если (ObjectCount == 0)
104       Выходит из ближайшего цикла или switch — break;
106     Операция — --ObjectCount
108   Иначе
108     Если (Control == ObjectStartChar)
110       Операция — ++ObjectCount
112     Иначе
112       Если (Control == QuoteChar)
114         Цикл — for (bool bFoundEnd = false; !bFoundEnd;)
116           Записывает в NextTail значение FAsciiSet::TrimPrefixWithout(NextTail, QuoteSet | EscapeSet)
117           Записывает в bFoundEnd значение NextTail.IsEmpty() || NextTail.StartsWith(QuoteChar)
118           Вызывает NextTail.RightChopInline(bFoundEnd ? 1 : 2)
123 Записывает в Tail значение NextTail
124 Записывает в Value значение Config.LeftChop(NextTail.Len() + 1)
125 Записывает в Value значение FAsciiSet::TrimSuffixWith(Value, WhiteSpaceSet)
126 Записывает в bAtEnd значение Name.IsEmpty() && Value.IsEmpty()
127 Возвращает *this
```

<a id="sym-942468"></a>

## UE::DerivedData::Config::ParseQuotedString

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 130 · function

```
FStringView UE::DerivedData::Config::ParseQuotedString(FStringView String,FStringBuilderBase & OutScratch)
```

AST · строки 130–177

```
132 Объявляет — const bool bStartsWithQuote = String.StartsWith(QuoteChar);
133 Объявляет — const bool bEndsWithQuote = String.EndsWith(QuoteChar);
134 Если (!bStartsWithQuote && !bEndsWithQuote)
137   Возвращает String
139 Вызывает String.RightChopInline(bStartsWithQuote ? 1 : 0)
140 Вызывает String.LeftChopInline(bEndsWithQuote ? 1 : 0)
142 Объявляет — FStringView Prefix = FAsciiSet::FindPrefixWithout(String, EscapeSet);
143 Если (Prefix.Len() == String.Len())
146   Возвращает String
149 Вызывает OutScratch.Reset()
150 Тело цикла — do
152   Вызывает OutScratch.Append(Prefix)
153   Вызывает String.RightChopInline(Prefix.Len() + 1)
154   Если (String.Len() > 0)
156     Выбор ветви — switch (TCHAR C = String.GetData()[0])
158       Ветка '\''
158         Вызывает OutScratch.AppendChar('\'')
158         Выходит из ближайшего цикла или switch — break;
159       Ветка '\"'
159         Вызывает OutScratch.AppendChar('\"')
159         Выходит из ближайшего цикла или switch — break;
160       Ветка '\?'
160         Вызывает OutScratch.AppendChar('\?')
160         Выходит из ближайшего цикла или switch — break;
161       Ветка '\\'
161         Вызывает OutScratch.AppendChar('\\')
161         Выходит из ближайшего цикла или switch — break;
162       Ветка 'a'
162         Вызывает OutScratch.AppendChar('\a')
162         Выходит из ближайшего цикла или switch — break;
163       Ветка 'b'
163         Вызывает OutScratch.AppendChar('\b')
163         Выходит из ближайшего цикла или switch — break;
164       Ветка 'f'
164         Вызывает OutScratch.AppendChar('\f')
164         Выходит из ближайшего цикла или switch — break;
165       Ветка 'n'
165         Вызывает OutScratch.AppendChar('\n')
165         Выходит из ближайшего цикла или switch — break;
166       Ветка 'r'
166         Вызывает OutScratch.AppendChar('\r')
166         Выходит из ближайшего цикла или switch — break;
167       Ветка 't'
167         Вызывает OutScratch.AppendChar('\t')
167         Выходит из ближайшего цикла или switch — break;
168       Ветка 'v'
168         Вызывает OutScratch.AppendChar('\v')
168         Выходит из ближайшего цикла или switch — break;
169       Ветка default
169         Вызывает OutScratch.AppendChar(C)
169         Выходит из ближайшего цикла или switch — break;
171     Вызывает String.RightChopInline(1)
173   Записывает в Prefix значение FAsciiSet::FindPrefixWithout(String, EscapeSet)
150 Условие продолжения — (!String.IsEmpty())
176 Возвращает OutScratch
```

<a id="sym-942469"></a>

## UE::DerivedData::Config::FindFirstFieldValue

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 179 · function

```
bool UE::DerivedData::Config::FindFirstFieldValue(FStringView Config,FStringView Name,FStringView & OutValue)
```

AST · строки 179–191

```
181 Объявляет — FConfigIterator It(Config);
182 Цикл — for (; It; ++It)
184   Если (Name == It.GetName())
186     Записывает в OutValue значение It.GetValue()
187     Возвращает true
190 Возвращает false
```

<a id="sym-942470"></a>

## UE::DerivedData::Config::VisitFieldValues

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 193 · function

```
bool UE::DerivedData::Config::VisitFieldValues(FStringView Config,FStringView Name,TFunctionWithContext<void (FStringView)> OnValue)
```

AST · строки 193–204

```
195 Объявляет — FConfigIterator It(Config);
196 Цикл — for (; It; ++It)
198   Если (Name == It.GetName())
200     Вызывает OnValue(It.GetValue())
203 Возвращает !It.HasError()
```

<a id="sym-942471"></a>

## UE::DerivedData::Config::TrySplitNameAndConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 206 · function

```
bool UE::DerivedData::Config::TrySplitNameAndConfig(FStringView Value,FStringView & OutName,FStringView & OutConfig)
```

AST · строки 206–224

```
208 Записывает в Value значение FAsciiSet::TrimPrefixWith(Value, WhiteSpaceSet)
209 Записывает в Value значение FAsciiSet::TrimSuffixWith(Value, WhiteSpaceSet)
210 Объявляет — const FStringView Name = FAsciiSet::FindPrefixWith(Value, FieldNameSet);
212 Вызывает Value.RightChopInline(Name.Len())
213 Записывает в Value значение FAsciiSet::TrimPrefixWith(Value, WhiteSpaceSet)
215 Объявляет — const bool bHasValue = Value.StartsWith(ObjectStartChar) && Value.EndsWith(ObjectEndChar);
216 Объявляет — const bool bHasName = !Name.IsEmpty() && (bHasValue || Value.IsEmpty());
217 Если (bHasName || bHasValue)
219   Записывает в OutName значение Name
220   Записывает в OutConfig значение Value
221   Возвращает true
223 Возвращает false
```

<a id="sym-942472"></a>

## UE::DerivedData::Config::AppendConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 226 · function

```
void UE::DerivedData::Config::AppendConfig(FStringBuilderBase & OutConfig,FStringView Name,FStringView Value)
```

AST · строки 226–262

```
228 Если (!Name.IsEmpty())
230   Вызывает OutConfig.Append(Name)
231   Вызывает OutConfig.AppendChar(ValueDelimiterChar)
234 Если (FStringView ValueName, Config; TrySplitNameAndConfig(Value, ValueName, Config))
236   Вызывает OutConfig.Append(ValueName)
237   Если (!Config.IsEmpty())
239     Объявляет — FConfigIterator It(Config);
240     Объявляет — const int32 ResetSize = OutConfig.Len();
241     Вызывает OutConfig.AppendChar(ObjectStartChar)
242     Цикл — for (bool bDelimit = false; It; ++It, bDelimit = true)
244       Если (bDelimit)
246         Вызывает OutConfig.Append(FieldDelimiter)
248       Вызывает AppendConfig(OutConfig, It.GetName(), It.GetValue())
250     Вызывает OutConfig.AppendChar(ObjectEndChar)
251     Если (It.HasError())
253       Вызывает OutConfig.RemoveSuffix(OutConfig.Len() - ResetSize)
254       Вызывает OutConfig.Append(Config)
258 Иначе
260   Вызывает OutConfig.Append(Value)
```

<a id="sym-942473"></a>

## UE::DerivedData::Config::FConfigBuilder::FConfigBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 267 · function

```
UE::DerivedData::Config::FConfigBuilder::FConfigBuilder(FStringBuilderBase & OutConfig)
```

AST · строки 267–271

```
268 Инициализирует — : Out(OutConfig)
270 Вызывает Out.AppendChar(ObjectStartChar)
```

<a id="sym-942474"></a>

## UE::DerivedData::Config::FConfigBuilder::~FConfigBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 273 · function

```
UE::DerivedData::Config::FConfigBuilder::~FConfigBuilder()
```

AST · строки 273–286

```
275 Если (Out.ToView().EndsWith(FieldDelimiter, ESearchCase::CaseSensitive))
277   Вызывает Out.RemoveSuffix(FieldDelimiter.Len())
280 Вызывает Out.AppendChar(ObjectEndChar)
282 Если (bError)
284   Вызывает Out.RemoveSuffix(Out.Len() - StartIndex)
```

<a id="sym-942475"></a>

## UE::DerivedData::Config::FConfigBuilder::Append

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 288 · function

```
void UE::DerivedData::Config::FConfigBuilder::Append(FStringView Name,FStringView Value)
```

AST · строки 288–292

```
290 Вызывает AppendConfig(Out, Name, Value)
291 Вызывает Out.Append(FieldDelimiter)
```

<a id="sym-942476"></a>

## UE::DerivedData::Config::FConfigBuilder::SetError

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 294 · function

```
void UE::DerivedData::Config::FConfigBuilder::SetError()
```

Выполняет присваивание bError из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 294–294

```
294 Записывает в bError значение true
```

<a id="sym-942477"></a>

## UE::DerivedData::Config::FConfigBuilder::HasError

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 295 · function

```
bool UE::DerivedData::Config::FConfigBuilder::HasError() const
```

AST · строки 295–295

```
295 Возвращает bError
```

<a id="sym-942478"></a>

## UE::DerivedData::TryConvertLegacyCacheStoreConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 308 · prototype

```
bool UE::DerivedData::TryConvertLegacyCacheStoreConfig(FStringView StoreName,FStringView GraphName,Config::FConfigBuilder & Builder)
```

[Разбор связанной реализации](symbols-0943.md#sym-942490)

<a id="sym-942479"></a>

## UE::DerivedData::TryConvertLegacyCacheGraphConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 310 · function

```
bool UE::DerivedData::TryConvertLegacyCacheGraphConfig(FStringView GraphName,FStringView StoreName,FStringView StoreConfig,Config::FConfigBuilder & Builder)
```

AST · строки 310–349

```
312 Если (FStringView StoreType; Config::FindFirstFieldValue(StoreConfig, TEXTVIEW("Type"), StoreType))
314   Объявляет — bool bIsHierarchy = (StoreType == TEXTVIEW("Hierarchical"));
315   Если (bIsHierarchy || (StoreType == TEXTVIEW("AsyncPut") || StoreType == TEXTVIEW("KeyLength") || StoreType == TEXTVIEW("Verify")))
317     Вызывает UE_CLOGFMT(!bIsHierarchy, LogDerivedDataCache, Warning, "The cache graph '{Graph}' contains cache store '{Store}' of deprecated type '{StoreType}'.", GraphName, StoreName, StoreType)
320     Объявляет — int32 InnerCount = 0;
321     Объявляет — Config::FConfigIterator It(StoreConfig);
322     Цикл — for (; It && (bIsHierarchy || InnerCount == 0); ++It)
324       Если (It.GetName() == TEXTVIEW("Inner"))
326         Операция — ++InnerCount
327         Если (!TryConvertLegacyCacheStoreConfig(It.GetValue(), GraphName, Builder))
329           Возвращает false
333     Если (!bIsHierarchy && InnerCount == 0)
335       Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Failed to parse inner cache store in '{Store}' from cache graph '{Graph}'.", StoreName, GraphName)
337       Возвращает false
339     Возвращает !It.HasError()
341   Вызывает Builder.Append({}, StoreName)
342   Возвращает true
344 Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Failed to parse cache store '{Store}' from cache graph '{Graph}' in config section [{Graph}] of the '{Config}' config. " "Migrate the configuration to the [DerivedDataCacheGraphs] section of the '{Config}' config.", ("Graph", GraphName), ("Store", StoreName), ("Config", GEngineIni))
348 Возвращает false
```

<a id="sym-942480"></a>

## UE::DerivedData::TryFindCacheGraphConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 351 · function

```
bool UE::DerivedData::TryFindCacheGraphConfig(FStringView GraphNameOrConfig,FStringBuilderBase & OutConfig)
```

AST · строки 351–415

```
353 Объявляет — FStringView GraphName;
354 Объявляет — FStringView GraphConfig;
355 Если (!GraphNameOrConfig.IsEmpty() && !Config::TrySplitNameAndConfig(GraphNameOrConfig, GraphName, GraphConfig))
357   Возвращает false
360 Если (!GraphName.IsEmpty() && !GraphConfig.IsEmpty())
362   Возвращает false
366 Если (FString LegacyConfig; !GraphName.IsEmpty() && GConfig->GetString(*WriteToString<64>(GraphName), TEXT("Root"), LegacyConfig, GEngineIni))
368   Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "Configuring cache graph '{Graph}' in config section [{Graph}] of the '{Config}' config is deprecated. " "Migrate the configuration to the [DerivedDataCacheGraphs] section of the '{Config}' config.", ("Graph", GraphNameOrConfig), ("Config", GEngineIni))
372   Объявляет — Config::FConfigBuilder Builder(OutConfig);
373   Возвращает TryConvertLegacyCacheGraphConfig(GraphName, TEXTVIEW("Root"), LegacyConfig, Builder)
376 Объявляет — FString GraphConfigStorage;
377 Если (!GraphName.IsEmpty() && GConfig->GetString(TEXT("DerivedDataCacheGraphs"), *WriteToString<64>(GraphName), GraphConfigStorage, GEngineIni))
379   Записывает в GraphConfig значение GraphConfigStorage
382 Если (GraphConfig.IsEmpty())
384   Возвращает false
387 Объявляет — Config::FConfigBuilder Builder(OutConfig);
388 Объявляет — Config::FConfigIterator It(GraphConfig);
389 Цикл — for (; It; ++It)
391   Если (It.GetName() == TEXTVIEW("Deprecated"))
393     Объявляет — TStringBuilder<128> MessageScratch;
394     Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "The cache graph '{Graph}' is deprecated. {Message}", GraphName, Config::ParseQuotedString(It.GetValue(), MessageScratch))
397   Иначе
397     Если (FStringView StoreName = It.GetName(); !StoreName.IsEmpty())
399       Вызывает Builder.Append({}, StoreName)
401     Иначе
401       Если (FStringView StoreConfig; Config::TrySplitNameAndConfig(It.GetValue(), StoreName, StoreConfig))
403         Вызывает Builder.Append({}, StoreName)
405       Иначе
407         Вызывает Builder.SetError()
410 Если (It.HasError())
412   Вызывает Builder.SetError()
414 Возвращает !Builder.HasError()
```

<a id="sym-942481"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::FCacheStoreConfigBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 420 · prototype

```
UE::DerivedData::FCacheStoreConfigBuilder::FCacheStoreConfigBuilder(FStringBuilderBase & OutConfig,bool bLogLegacyConfig=true)
```

[Разбор связанной реализации](symbols-0943.md#sym-942485)

<a id="sym-942482"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::TryFind

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 422 · prototype

```
bool UE::DerivedData::FCacheStoreConfigBuilder::TryFind(FStringView StoreName,FStringView GraphNameOrConfig)
```

[Разбор связанной реализации](symbols-0943.md#sym-942486)

<a id="sym-942483"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::TryQuery

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 425 · prototype

```
bool UE::DerivedData::FCacheStoreConfigBuilder::TryQuery(FStringView StoreName,FStringView GraphNameOrConfig={})
```

[Разбор связанной реализации](symbols-0943.md#sym-942487)

<a id="sym-942484"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::TryBuild

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 426 · prototype

```
bool UE::DerivedData::FCacheStoreConfigBuilder::TryBuild(FStringView StoreName,FStringView StoreConfig)
```

[Разбор связанной реализации](symbols-0943.md#sym-942488)

<a id="sym-942485"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::FCacheStoreConfigBuilder

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 432 · function

```
UE::DerivedData::FCacheStoreConfigBuilder::FCacheStoreConfigBuilder(FStringBuilderBase & OutConfig,bool bInLogLegacyConfig)
```

AST · строки 432–436

```
433 Инициализирует — : Builder(OutConfig) , bLogLegacyConfig(bInLogLegacyConfig)
435 Пустое тело функции.
```

<a id="sym-942486"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::TryFind

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 438 · function

```
bool UE::DerivedData::FCacheStoreConfigBuilder::TryFind(FStringView StoreName,FStringView GraphNameOrConfig)
```

AST · строки 438–446

```
440 Объявляет — const bool bOk = TryQuery(StoreName, GraphNameOrConfig);
441 Если (!bOk)
443   Вызывает Builder.SetError()
445 Возвращает bOk
```

<a id="sym-942487"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::TryQuery

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 448 · function

```
bool UE::DerivedData::FCacheStoreConfigBuilder::TryQuery(FStringView StoreName,FStringView GraphNameOrConfig)
```

AST · строки 448–514

```
450 Объявляет — FStringView GraphName;
451 Объявляет — FStringView GraphConfig;
452 Если (!GraphNameOrConfig.IsEmpty() && !Config::TrySplitNameAndConfig(GraphNameOrConfig, GraphName, GraphConfig))
454   Возвращает false
457 Если (!GraphName.IsEmpty() && !GraphConfig.IsEmpty())
459   Возвращает false
463 Объявляет — FString LegacyConfig;
464 Если (!GraphName.IsEmpty() && GConfig->GetString(*WriteToString<64>(GraphName), *WriteToString<64>(StoreName), LegacyConfig, GEngineIni))
466   Вызывает UE_CLOGFMT(bLogLegacyConfig, LogDerivedDataCache, Warning, "Configuring cache store '{Store}' in config section [{Graph}] of the '{Config}' config is deprecated. " "Migrate the configuration to the [DerivedDataCacheStores] section of the '{Config}' config.", ("Graph", GraphNameOrConfig), ("Store", StoreName), ("Config", GEngineIni))
470   Возвращает TryBuild(StoreName, LegacyConfig)
473 Объявляет — bool bOk = true;
474 Объявляет — bool bHasConfig = false;
476 Объявляет — FString GraphConfigStorage;
477 Если (!GraphName.IsEmpty() && GConfig->GetString(TEXT("DerivedDataCacheGraphs"), *WriteToString<64>(GraphName), GraphConfigStorage, GEngineIni))
479   Записывает в GraphConfig значение GraphConfigStorage
482 Если (!GraphConfig.IsEmpty())
484   Объявляет — Config::FConfigIterator It(GraphConfig);
485   Цикл — for (; It; ++It)
487     Объявляет — FStringView GraphStoreName, GraphStoreConfig;
488     Если (Config::TrySplitNameAndConfig(It.GetValue(), GraphStoreName, GraphStoreConfig) && (It.GetName() == StoreName || (It.GetName().IsEmpty() && GraphStoreName == StoreName)))
491       Если (!GraphStoreConfig.IsEmpty())
493         Записывает в bHasConfig значение true
494         Обновляет bOk операцией &= с TryBuild(StoreName, GraphStoreConfig)
496       Записывает в StoreName значение GraphStoreName
497       Если (StoreName.IsEmpty())
499         Возвращает bOk && bHasConfig
501       Выходит из ближайшего цикла или switch — break;
506 Объявляет — FString StoreConfig;
507 Если (GConfig->GetString(TEXT("DerivedDataCacheStores"), *WriteToString<64>(StoreName), StoreConfig, GEngineIni))
509   Записывает в bHasConfig значение true
510   Обновляет bOk операцией &= с TryBuild(StoreName, StoreConfig)
513 Возвращает bOk && bHasConfig
```

<a id="sym-942488"></a>

## UE::DerivedData::FCacheStoreConfigBuilder::TryBuild

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 516 · function

```
bool UE::DerivedData::FCacheStoreConfigBuilder::TryBuild(FStringView StoreName,FStringView StoreConfig)
```

AST · строки 516–549

```
518 Объявляет — bool bOk = true;
519 Объявляет — FStringView BaseName;
521 Объявляет — Config::FConfigIterator It(StoreConfig);
522 Цикл — for (; It; ++It)
524   Если (It.GetName() == TEXTVIEW("Base"))
526     Обновляет bOk операцией &= с BaseName.IsEmpty()
527     Записывает в BaseName значение It.GetValue()
529   Иначе
529     Если (It.GetName() == TEXTVIEW("Deprecated"))
531       Объявляет — TStringBuilder<128> MessageScratch;
532       Вызывает UE_LOGFMT(LogDerivedDataCache, Warning, "The cache store '{Store}' is deprecated. {Message}", StoreName, Config::ParseQuotedString(It.GetValue(), MessageScratch))
535     Иначе
537       Вызывает Builder.Append(It.GetName(), It.GetValue())
540 Обновляет bOk операцией &= с !It.HasError()
543 Если (bOk && !BaseName.IsEmpty())
545   Обновляет bOk операцией &= с TryQuery(BaseName)
548 Возвращает bOk
```

<a id="sym-942489"></a>

## UE::DerivedData::TryFindCacheStoreConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 551 · function

```
bool UE::DerivedData::TryFindCacheStoreConfig(FStringView StoreName,FStringView GraphNameOrConfig,FStringBuilderBase & OutConfig)
```

AST · строки 551–555

```
553 Объявляет — FCacheStoreConfigBuilder Builder(OutConfig);
554 Возвращает Builder.TryFind(StoreName, GraphNameOrConfig)
```

<a id="sym-942490"></a>

## UE::DerivedData::TryConvertLegacyCacheStoreConfig

Source/Developer/DerivedDataCache/Private/DerivedDataConfig.cpp, строка 557 · function

```
bool UE::DerivedData::TryConvertLegacyCacheStoreConfig(FStringView StoreName,FStringView GraphName,Config::FConfigBuilder & Builder)
```

AST · строки 557–562

```
559 Объявляет — TStringBuilder<256> StoreConfig;
560 Объявляет — bool bOk = FCacheStoreConfigBuilder(StoreConfig, /*bLogLegacyConfig*/ false).TryFind(StoreName, GraphName);
561 Возвращает bOk && TryConvertLegacyCacheGraphConfig(GraphName, StoreName, StoreConfig, Builder)
```

<a id="sym-942491"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::FQueueRequest

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 16 · function

```
UE::DerivedData::FHttpRequestQueue::FQueueRequest::FQueueRequest(IRequestOwner & InOwner,FOnRequest && InOnRequest)
```

AST · строки 16–22

```
17 Инициализирует — : Owner(InOwner) , OnRequest(MoveTemp(InOnRequest))
20 Вызывает AddRef()
21 Вызывает Owner.Begin(this)
```

<a id="sym-942492"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::TryClaimRequest

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 24 · function

```
bool UE::DerivedData::FHttpRequestQueue::FQueueRequest::TryClaimRequest(THttpUniquePtr<IHttpRequest> && Request)
```

AST с фрагментами · строки 24–28

```
26 Операция — ON_SCOPE_EXIT{ Release(); }
27 Возвращает TryComplete(MoveTemp(Request))
```

<a id="sym-942493"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::TryComplete

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 31 · function

```
bool UE::DerivedData::FHttpRequestQueue::FQueueRequest::TryComplete(THttpUniquePtr<IHttpRequest> && Request)
```

AST · строки 31–43

```
33 Если (bComplete.exchange(true))
35   Возвращает false
37 Вызывает Owner.End(this, [this](THttpUniquePtr<IHttpRequest>&& Request) { OnRequest(MoveTemp(Request)); OnComplete.Notify(); }, MoveTemp(Request))
42 Возвращает true
```

<a id="sym-942494"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::TryComplete::__anon4a0ff2e00102

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 38 · function

```
UE::DerivedData::FHttpRequestQueue::FQueueRequest::TryComplete::__anon4a0ff2e00102(THttpUniquePtr<IHttpRequest>&& Request)
```

Лямбда AST · строки 38–41

```
37 Захват лямбды — [this]
39 Вызывает OnRequest(MoveTemp(Request))
40 Вызывает OnComplete.Notify()
```

<a id="sym-942495"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 45 · function

```
void UE::DerivedData::FHttpRequestQueue::FQueueRequest::SetPriority(EPriority Priority)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-942496"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 49 · function

```
void UE::DerivedData::FHttpRequestQueue::FQueueRequest::Cancel()
```

AST · строки 49–56

```
51 Если (!TryComplete({}))
53   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_CancelOperation)
54   Вызывает OnComplete.Wait()
```

<a id="sym-942497"></a>

## UE::DerivedData::FHttpRequestQueue::FQueueRequest::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 58 · function

```
void UE::DerivedData::FHttpRequestQueue::FQueueRequest::Wait()
```

AST · строки 58–62

```
60 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_WaitOperation)
61 Вызывает OnComplete.Wait()
```

<a id="sym-942498"></a>

## UE::DerivedData::FHttpRequestQueue::Initialize

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 70 · function

```
void UE::DerivedData::FHttpRequestQueue::Initialize(IHttpConnectionPool & ConnectionPool,const FHttpClientParams & ClientParams)
```

AST · строки 70–88

```
72 Объявляет — FHttpClientParams QueueParams = ClientParams;
73 Записывает в QueueParams.OnDestroyRequest значение [this, OnDestroyRequest = MoveTemp(QueueParams.OnDestroyRequest)] { if (OnDestroyRequest) { OnDestroyRequest(); } if (!Queue.IsEmpty()) { if (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest({})) { TryGiveRequestToQueue(MoveTemp(Request)); } } }
87 Записывает в Client значение ConnectionPool.CreateClient(QueueParams)
```

<a id="sym-942499"></a>

## UE::DerivedData::FHttpRequestQueue::Initialize::__anon4a0ff2e00202

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 74 · function

```
UE::DerivedData::FHttpRequestQueue::Initialize::__anon4a0ff2e00202
```

Лямбда AST · строки 74–86

```
73 Захват лямбды — [this, OnDestroyRequest = MoveTemp(QueueParams.OnDestroyRequest)]
75 Если (OnDestroyRequest)
77   Вызывает OnDestroyRequest()
79 Если (!Queue.IsEmpty())
81   Если (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest({}))
83     Вызывает TryGiveRequestToQueue(MoveTemp(Request))
```

<a id="sym-942500"></a>

## UE::DerivedData::FHttpRequestQueue::CreateRequestAsync

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 90 · function

```
void UE::DerivedData::FHttpRequestQueue::CreateRequestAsync(IRequestOwner & Owner,const FHttpRequestParams & Params,FOnRequest && OnRequest)
```

AST · строки 90–118

```
92 Если (Params.bIgnoreMaxRequests)
94   Объявляет — THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest(Params);
95   Вызывает checkf(Request, TEXT("IHttpClient::TryCreateRequest returned null in spite of bIgnoreMaxRequests."))
96   Вызывает OnRequest(MoveTemp(Request))
97   Завершает вызов без значения
100 Цикл с условием — while (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest(Params))
102   Если (!TryGiveRequestToQueue(MoveTemp(Request)))
104     Вызывает OnRequest(MoveTemp(Request))
105     Завершает вызов без значения
109 Вызывает Queue.Push(new FQueueRequest(Owner, MoveTemp(OnRequest)))
111 Цикл с условием — while (THttpUniquePtr<IHttpRequest> Request = Client->TryCreateRequest(Params))
113   Если (!TryGiveRequestToQueue(MoveTemp(Request)))
115     Завершает вызов без значения
```

<a id="sym-942501"></a>

## UE::DerivedData::FHttpRequestQueue::TryGiveRequestToQueue

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.cpp, строка 120 · function

```
bool UE::DerivedData::FHttpRequestQueue::TryGiveRequestToQueue(THttpUniquePtr<IHttpRequest> && Request)
```

AST · строки 120–130

```
122 Цикл с условием — while (FQueueRequest* Waiter = Queue.Pop())
124   Если (Waiter->TryClaimRequest(MoveTemp(Request)))
126     Возвращает true
129 Возвращает false
```

<a id="sym-942502"></a>

## UE::DerivedData::FHttpRequestQueue::Initialize

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.h, строка 20 · prototype

```
void UE::DerivedData::FHttpRequestQueue::Initialize(IHttpConnectionPool & ConnectionPool,const FHttpClientParams & ClientParams)
```

[Разбор связанной реализации](symbols-0943.md#sym-942498)

<a id="sym-942503"></a>

## UE::DerivedData::FHttpRequestQueue::CreateRequestAsync

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.h, строка 22 · prototype

```
void UE::DerivedData::FHttpRequestQueue::CreateRequestAsync(IRequestOwner & Owner,const FHttpRequestParams & Params,FOnRequest && OnRequest)
```

[Разбор связанной реализации](symbols-0943.md#sym-942500)

<a id="sym-942504"></a>

## UE::DerivedData::FHttpRequestQueue::TryGiveRequestToQueue

Source/Developer/DerivedDataCache/Private/DerivedDataHttpRequestQueue.h, строка 25 · prototype

```
bool UE::DerivedData::FHttpRequestQueue::TryGiveRequestToQueue(THttpUniquePtr<IHttpRequest> && Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942501)

<a id="sym-942505"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyPut

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 10 · function

```
void UE::DerivedData::ILegacyCacheStore::LegacyPut(const TConstArrayView<FLegacyCachePutRequest> Requests,IRequestOwner & Owner,FOnLegacyCachePutComplete && OnComplete)
```

AST · строки 10–38

```
15 Операция — struct FKeyWithUserData { FLegacyCacheKey Key; uint64 UserData; }
21 Объявляет — TArray<FKeyWithUserData, TInlineAllocator<1>> LegacyRequests;
22 Объявляет — TArray<FCachePutValueRequest, TInlineAllocator<1>> ValueRequests;
23 Вызывает LegacyRequests.Reserve(Requests.Num())
24 Вызывает ValueRequests.Reserve(Requests.Num())
26 Объявляет — uint64 RequestIndex = 0;
27 Перебор — for (const FLegacyCachePutRequest& Request : Requests)
29   Вызывает LegacyRequests.Add({Request.Key, Request.UserData})
30   Вызывает ValueRequests.Add({Request.Name, Request.Key.GetKey(), Request.Value.GetValue(), Request.Policy, RequestIndex++})
33 Вызывает PutValue(ValueRequests, Owner, [LegacyRequests = MoveTemp(LegacyRequests), OnComplete = MoveTemp(OnComplete)](FCachePutValueResponse&& Response) { const FKeyWithUserData& LegacyRequest = LegacyRequests[int32(Response.UserData)]; OnComplete({Response.Name, LegacyRequest.Key, LegacyRequest.UserData, Response.Status}); })
```

<a id="sym-942506"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyPut::__anonc21ea0280102

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 34 · function

```
UE::DerivedData::ILegacyCacheStore::LegacyPut::__anonc21ea0280102(FCachePutValueResponse&& Response)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — [LegacyRequests = MoveTemp(LegacyRequests), OnComplete = MoveTemp(OnComplete)]
35 Объявляет — const FKeyWithUserData& LegacyRequest = LegacyRequests[int32(Response.UserData)];
36 Вызывает OnComplete({Response.Name, LegacyRequest.Key, LegacyRequest.UserData, Response.Status})
```

<a id="sym-942507"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyGet

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 40 · function

```
void UE::DerivedData::ILegacyCacheStore::LegacyGet(const TConstArrayView<FLegacyCacheGetRequest> Requests,IRequestOwner & Owner,FOnLegacyCacheGetComplete && OnComplete)
```

AST · строки 40–68

```
45 Операция — struct FKeyWithUserData { FLegacyCacheKey Key; uint64 UserData; }
51 Объявляет — TArray<FKeyWithUserData, TInlineAllocator<1>> LegacyRequests;
52 Объявляет — TArray<FCacheGetValueRequest, TInlineAllocator<1>> ValueRequests;
53 Вызывает LegacyRequests.Reserve(Requests.Num())
54 Вызывает ValueRequests.Reserve(Requests.Num())
56 Объявляет — uint64 RequestIndex = 0;
57 Перебор — for (const FLegacyCacheGetRequest& Request : Requests)
59   Вызывает LegacyRequests.Add({Request.Key, Request.UserData})
60   Вызывает ValueRequests.Add({Request.Name, Request.Key.GetKey(), Request.Policy, RequestIndex++})
63 Вызывает GetValue(ValueRequests, Owner, [LegacyRequests = MoveTemp(LegacyRequests), OnComplete = MoveTemp(OnComplete)](FCacheGetValueResponse&& Response) { const FKeyWithUserData& LegacyRequest = LegacyRequests[int32(Response.UserData)]; OnComplete({Response.Name, LegacyRequest.Key, FLegacyCacheValue(Response.Value), LegacyRequest.UserData, Response.Status}); })
```

<a id="sym-942508"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyGet::__anonc21ea0280202

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 64 · function

```
UE::DerivedData::ILegacyCacheStore::LegacyGet::__anonc21ea0280202(FCacheGetValueResponse&& Response)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [LegacyRequests = MoveTemp(LegacyRequests), OnComplete = MoveTemp(OnComplete)]
65 Объявляет — const FKeyWithUserData& LegacyRequest = LegacyRequests[int32(Response.UserData)];
66 Вызывает OnComplete({Response.Name, LegacyRequest.Key, FLegacyCacheValue(Response.Value), LegacyRequest.UserData, Response.Status})
```

<a id="sym-942509"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyDelete

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 70 · function

```
void UE::DerivedData::ILegacyCacheStore::LegacyDelete(const TConstArrayView<FLegacyCacheDeleteRequest> Requests,IRequestOwner & Owner,FOnLegacyCacheDeleteComplete && OnComplete)
```

Передаёт управление CompleteWithStatus с аргументами Requests, OnComplete, EStatus::Error. Сам вызов записан как отдельная инструкция.

AST · строки 70–76

```
75 Вызывает CompleteWithStatus(Requests, OnComplete, EStatus::Error)
```

<a id="sym-942510"></a>

## UE::DerivedData::FLegacyCacheKey::FLegacyCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 78 · function

```
UE::DerivedData::FLegacyCacheKey::FLegacyCacheKey(const FStringView InFullKey)
```

AST · строки 78–82

```
79 Инициализирует — : Key(ConvertLegacyCacheKey(InFullKey)) , FullKey(InFullKey)
81 Пустое тело функции.
```

<a id="sym-942511"></a>

## UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 84 · function

```
UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue(const FValue & Value)
```

AST · строки 84–90

```
86 Если (Value.HasData() || !Value.GetRawHash().IsZero())
88   Записывает в Shared значение new Private::FLegacyCacheValueShared(Value)
```

<a id="sym-942512"></a>

## UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 92 · function

```
UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue(const FCompositeBuffer & RawData)
```

AST · строки 92–98

```
94 Если (RawData)
96   Записывает в Shared значение new Private::FLegacyCacheValueShared(RawData)
```

<a id="sym-942513"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 100 · function

```
UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared(const FValue & InValue)
```

Границы Ctags · строки 100–103

```
102 Пустое тело функции.
```

<a id="sym-942514"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 105 · function

```
UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared(const FCompositeBuffer & InRawData)
```

Границы Ctags · строки 105–108

```
107 Пустое тело функции.
```

<a id="sym-942515"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 110 · function

```
const FValue & UE::DerivedData::Private::FLegacyCacheValueShared::GetValue()
```

Границы Ctags · строки 110–118

```
112 Объявляет — TUniqueLock Lock(Mutex);
113 Если (!Value.HasData() && !RawData.IsNull())
115   Записывает в Value значение FValue::Compress(RawData)
117 Возвращает Value
```

<a id="sym-942516"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetRawData

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 120 · function

```
const FCompositeBuffer & UE::DerivedData::Private::FLegacyCacheValueShared::GetRawData()
```

Границы Ctags · строки 120–128

```
122 Объявляет — TUniqueLock Lock(Mutex);
123 Если (RawData.IsNull() && Value.HasData())
125   Записывает в RawData значение Value.GetData().DecompressToComposite()
127 Возвращает RawData
```

<a id="sym-942517"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetRawHash

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 130 · function

```
FIoHash UE::DerivedData::Private::FLegacyCacheValueShared::GetRawHash() const
```

Границы Ctags · строки 130–133

```
132 Возвращает Value.HasData() ? Value.GetRawHash() : FIoHash::HashBuffer(RawData)
```

<a id="sym-942518"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 135 · function

```
uint64 UE::DerivedData::Private::FLegacyCacheValueShared::GetRawSize() const
```

Границы Ctags · строки 135–138

```
137 Возвращает Value.HasData() ? Value.GetRawSize() : RawData.GetSize()
```

<a id="sym-942519"></a>

## UE::DerivedData::FLegacyCachePutRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 140 · function

```
FLegacyCachePutResponse UE::DerivedData::FLegacyCachePutRequest::MakeResponse(const EStatus Status) const
```

AST · строки 140–143

```
142 Возвращает {Name, Key, UserData, Status}
```

<a id="sym-942520"></a>

## UE::DerivedData::FLegacyCacheGetRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 145 · function

```
FLegacyCacheGetResponse UE::DerivedData::FLegacyCacheGetRequest::MakeResponse(const EStatus Status) const
```

AST · строки 145–148

```
147 Возвращает {Name, Key, {}, UserData, Status}
```

<a id="sym-942521"></a>

## UE::DerivedData::FLegacyCacheDeleteRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.cpp, строка 150 · function

```
FLegacyCacheDeleteResponse UE::DerivedData::FLegacyCacheDeleteRequest::MakeResponse(const EStatus Status) const
```

AST · строки 150–153

```
152 Возвращает {Name, Key, UserData, Status}
```

<a id="sym-942522"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyPut

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 33 · prototype

```
void UE::DerivedData::ILegacyCacheStore::LegacyPut(TConstArrayView<FLegacyCachePutRequest> Requests,IRequestOwner & Owner,FOnLegacyCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942505)

<a id="sym-942523"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyGet

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 38 · prototype

```
void UE::DerivedData::ILegacyCacheStore::LegacyGet(TConstArrayView<FLegacyCacheGetRequest> Requests,IRequestOwner & Owner,FOnLegacyCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942507)

<a id="sym-942524"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyDelete

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 43 · prototype

```
void UE::DerivedData::ILegacyCacheStore::LegacyDelete(TConstArrayView<FLegacyCacheDeleteRequest> Requests,IRequestOwner & Owner,FOnLegacyCacheDeleteComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942509)

<a id="sym-942525"></a>

## UE::DerivedData::ILegacyCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 48 · prototype

```
void UE::DerivedData::ILegacyCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-942526"></a>

## UE::DerivedData::ILegacyCacheStore::GatherVerificationStats

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 50 · function

```
void UE::DerivedData::ILegacyCacheStore::GatherVerificationStats(FDerivedDataCacheVerificationStats & OutStats) const
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-942527"></a>

## UE::DerivedData::FLegacyCacheKey::FLegacyCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 56 · prototype

```
UE::DerivedData::FLegacyCacheKey::FLegacyCacheKey()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942528"></a>

## UE::DerivedData::FLegacyCacheKey::FLegacyCacheKey

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 57 · prototype

```
UE::DerivedData::FLegacyCacheKey::FLegacyCacheKey(FStringView FullKey)
```

[Разбор связанной реализации](symbols-0943.md#sym-942510)

<a id="sym-942529"></a>

## UE::DerivedData::FLegacyCacheKey::GetKey

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 59 · function

```
const FCacheKey & UE::DerivedData::FLegacyCacheKey::GetKey() const
```

Границы Ctags · строки 59–59

```
59 Возвращает Key
```

<a id="sym-942530"></a>

## UE::DerivedData::FLegacyCacheKey::GetFullKey

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 60 · function

```
const FSharedString & UE::DerivedData::FLegacyCacheKey::GetFullKey() const
```

Границы Ctags · строки 60–60

```
60 Возвращает FullKey
```

<a id="sym-942531"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 70 · prototype

```
UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared(const FValue & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942513)

<a id="sym-942532"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 71 · prototype

```
UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared(const FCompositeBuffer & RawData)
```

[Разбор связанной реализации](symbols-0943.md#sym-942514)

<a id="sym-942533"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 73 · prototype

```
UE::DerivedData::Private::FLegacyCacheValueShared::FLegacyCacheValueShared(const FLegacyCacheValueShared &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942534"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::operator =

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 74 · prototype

```
FLegacyCacheValueShared & UE::DerivedData::Private::FLegacyCacheValueShared::operator =(const FLegacyCacheValueShared &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942535"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::HasData

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 76 · function

```
bool UE::DerivedData::Private::FLegacyCacheValueShared::HasData() const
```

AST · строки 76–76

```
76 Возвращает Value.HasData() || RawData
```

<a id="sym-942536"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 77 · prototype

```
const FValue & UE::DerivedData::Private::FLegacyCacheValueShared::GetValue()
```

[Разбор связанной реализации](symbols-0943.md#sym-942515)

<a id="sym-942537"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetRawData

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 78 · prototype

```
const FCompositeBuffer & UE::DerivedData::Private::FLegacyCacheValueShared::GetRawData()
```

[Разбор связанной реализации](symbols-0943.md#sym-942516)

<a id="sym-942538"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetRawHash

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 79 · prototype

```
FIoHash UE::DerivedData::Private::FLegacyCacheValueShared::GetRawHash() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942517)

<a id="sym-942539"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::GetRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 80 · prototype

```
uint64 UE::DerivedData::Private::FLegacyCacheValueShared::GetRawSize() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942518)

<a id="sym-942540"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::AddRef

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 82 · function

```
void UE::DerivedData::Private::FLegacyCacheValueShared::AddRef()
```

Передаёт управление ReferenceCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ReferenceCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-942541"></a>

## UE::DerivedData::Private::FLegacyCacheValueShared::Release

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 87 · function

```
void UE::DerivedData::Private::FLegacyCacheValueShared::Release()
```

AST · строки 87–93

```
89 Если (ReferenceCount.fetch_sub(1, std::memory_order_acq_rel) == 1)
91   Операция — delete this
```

<a id="sym-942542"></a>

## UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 105 · prototype

```
UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942543"></a>

## UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 106 · prototype

```
UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue(const FValue & Value)
```

[Разбор связанной реализации](symbols-0943.md#sym-942511)

<a id="sym-942544"></a>

## UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 107 · prototype

```
UE::DerivedData::FLegacyCacheValue::FLegacyCacheValue(const FCompositeBuffer & RawData)
```

[Разбор связанной реализации](symbols-0943.md#sym-942512)

<a id="sym-942545"></a>

## UE::DerivedData::FLegacyCacheValue::Reset

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 109 · function

```
void UE::DerivedData::FLegacyCacheValue::Reset()
```

Передаёт управление Shared.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает Shared.SafeRelease()
```

<a id="sym-942546"></a>

## UE::DerivedData::FLegacyCacheValue::operator bool

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 111 · function

```
UE::DerivedData::FLegacyCacheValue::operator bool() const
```

Границы Ctags · строки 111–111

```
111 Возвращает !IsNull()
```

<a id="sym-942547"></a>

## UE::DerivedData::FLegacyCacheValue::IsNull

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 112 · function

```
bool UE::DerivedData::FLegacyCacheValue::IsNull() const
```

Возвращает результат применения оператора ! к Shared.

AST · строки 112–112

```
112 Возвращает !Shared
```

<a id="sym-942548"></a>

## UE::DerivedData::FLegacyCacheValue::HasData

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 114 · function

```
bool UE::DerivedData::FLegacyCacheValue::HasData() const
```

AST · строки 114–114

```
114 Возвращает Shared ? Shared->HasData() : false
```

<a id="sym-942549"></a>

## UE::DerivedData::FLegacyCacheValue::GetValue

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 115 · function

```
const FValue & UE::DerivedData::FLegacyCacheValue::GetValue() const
```

Границы Ctags · строки 115–115

```
115 Возвращает Shared ? Shared->GetValue() : FValue::Null
```

<a id="sym-942550"></a>

## UE::DerivedData::FLegacyCacheValue::GetRawData

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 116 · function

```
const FCompositeBuffer & UE::DerivedData::FLegacyCacheValue::GetRawData() const
```

Границы Ctags · строки 116–116

```
116 Возвращает Shared ? Shared->GetRawData() : FCompositeBuffer::Null
```

<a id="sym-942551"></a>

## UE::DerivedData::FLegacyCacheValue::GetRawHash

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 117 · function

```
FIoHash UE::DerivedData::FLegacyCacheValue::GetRawHash() const
```

AST · строки 117–117

```
117 Возвращает Shared ? Shared->GetRawHash() : FIoHash()
```

<a id="sym-942552"></a>

## UE::DerivedData::FLegacyCacheValue::GetRawSize

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 118 · function

```
uint64 UE::DerivedData::FLegacyCacheValue::GetRawSize() const
```

AST · строки 118–118

```
118 Возвращает Shared ? Shared->GetRawSize() : 0
```

<a id="sym-942553"></a>

## UE::DerivedData::FLegacyCachePutRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 132 · prototype

```
FLegacyCachePutResponse UE::DerivedData::FLegacyCachePutRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942519)

<a id="sym-942554"></a>

## UE::DerivedData::FLegacyCacheGetRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 150 · prototype

```
FLegacyCacheGetResponse UE::DerivedData::FLegacyCacheGetRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942520)

<a id="sym-942555"></a>

## UE::DerivedData::FLegacyCacheDeleteRequest::MakeResponse

Source/Developer/DerivedDataCache/Private/DerivedDataLegacyCacheStore.h, строка 170 · prototype

```
FLegacyCacheDeleteResponse UE::DerivedData::FLegacyCacheDeleteRequest::MakeResponse(EStatus Status) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942521)

<a id="sym-942556"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/DerivedDataCache/Private/DerivedDataPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDerivedDataCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-942557"></a>

## UE::DerivedData::LLM_DECLARE_TAG

Source/Developer/DerivedDataCache/Private/DerivedDataPrivate.h, строка 13 · prototype

```
UE::DerivedData::LLM_DECLARE_TAG(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-942558"></a>

## UE::DerivedData::LLM_DECLARE_TAG

Source/Developer/DerivedDataCache/Private/DerivedDataPrivate.h, строка 14 · prototype

```
UE::DerivedData::LLM_DECLARE_TAG(DerivedDataBuild)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-942559"></a>

## UE::DerivedData::LLM_DECLARE_TAG

Source/Developer/DerivedDataCache/Private/DerivedDataPrivate.h, строка 15 · prototype

```
UE::DerivedData::LLM_DECLARE_TAG(DerivedDataCache)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-942560"></a>

## UE::DerivedData::Private::FRequestOwnerShared::FRequestOwnerShared

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 23 · prototype

```
UE::DerivedData::Private::FRequestOwnerShared::FRequestOwnerShared(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942574)

<a id="sym-942561"></a>

## UE::DerivedData::Private::FRequestOwnerShared::~FRequestOwnerShared

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 24 · prototype

```
UE::DerivedData::Private::FRequestOwnerShared::~FRequestOwnerShared()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-942562"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 26 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::Begin(IRequest * Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942575)

<a id="sym-942563"></a>

## UE::DerivedData::Private::FRequestOwnerShared::End

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 27 · prototype

```
TRefCountPtr<IRequest> UE::DerivedData::Private::FRequestOwnerShared::End(IRequest * Request)
```

[Разбор связанной реализации](symbols-0943.md#sym-942576)

<a id="sym-942564"></a>

## UE::DerivedData::Private::FRequestOwnerShared::BeginBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 29 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::BeginBarrier(const FRequestBarrier & Barrier)
```

[Разбор связанной реализации](symbols-0943.md#sym-942577)

<a id="sym-942565"></a>

## UE::DerivedData::Private::FRequestOwnerShared::EndBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 30 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::EndBarrier(const FRequestBarrier & Barrier)
```

[Разбор связанной реализации](symbols-0943.md#sym-942578)

<a id="sym-942566"></a>

## UE::DerivedData::Private::FRequestOwnerShared::GetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 32 · function

```
EPriority UE::DerivedData::Private::FRequestOwnerShared::GetPriority() const
```

Возвращает результат Priority.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Priority.load(std::memory_order_relaxed)
```

<a id="sym-942567"></a>

## UE::DerivedData::Private::FRequestOwnerShared::IsCanceled

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 33 · function

```
bool UE::DerivedData::Private::FRequestOwnerShared::IsCanceled() const
```

Возвращает результат bIsCanceled.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает bIsCanceled.load(std::memory_order_relaxed)
```

<a id="sym-942568"></a>

## UE::DerivedData::Private::FRequestOwnerShared::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 35 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::SetPriority(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942579)

<a id="sym-942569"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 36 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::Cancel()
```

[Разбор связанной реализации](symbols-0943.md#sym-942580)

<a id="sym-942570"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 37 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::Wait()
```

[Разбор связанной реализации](symbols-0943.md#sym-942581)

<a id="sym-942571"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Poll

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 38 · prototype

```
bool UE::DerivedData::Private::FRequestOwnerShared::Poll() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942582)

<a id="sym-942572"></a>

## UE::DerivedData::Private::FRequestOwnerShared::KeepAlive

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 40 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::KeepAlive()
```

[Разбор связанной реализации](symbols-0943.md#sym-942583)

<a id="sym-942573"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Destroy

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 41 · prototype

```
void UE::DerivedData::Private::FRequestOwnerShared::Destroy()
```

[Разбор связанной реализации](symbols-0943.md#sym-942584)

<a id="sym-942574"></a>

## UE::DerivedData::Private::FRequestOwnerShared::FRequestOwnerShared

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 56 · function

```
UE::DerivedData::Private::FRequestOwnerShared::FRequestOwnerShared(EPriority NewPriority)
```

AST · строки 56–62

```
57 Инициализирует — : Priority(NewPriority) , bPriorityChangedInBarrier(false) , bBeginExecuted(false)
61 Вызывает AddRef()
```

<a id="sym-942575"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Begin

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 64 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::Begin(IRequest * Request)
```

AST · строки 64–97

```
66 Вызывает AddRef()
67 Объявляет — EPriority NewPriority;
69 Объявляет — FWriteScopeLock WriteLock(Lock);
70 Вызывает checkf(BarrierCount > 0 || !bBeginExecuted, TEXT("At least one FRequestBarrier must be in scope when beginning a request after the first request. " "The overload of End that invokes a callback handles this automatically for most use cases."))
73 Вызывает check(Request)
74 Вызывает Requests.Add(Request)
75 Записывает в bBeginExecuted значение true
76 Если (!bPriorityChangedInBarrier)
78   Завершает вызов без значения
80 Записывает в NewPriority значение GetPriority()
83 Цикл — for (EPriority CheckPriority; ; NewPriority = CheckPriority)
85   Вызывает Request->SetPriority(NewPriority)
88   Объявляет — FReadScopeLock ScopeLock(Lock);
89   Записывает в CheckPriority значение GetPriority()
92   Если (CheckPriority == NewPriority)
94     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-942576"></a>

## UE::DerivedData::Private::FRequestOwnerShared::End

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 99 · function

```
TRefCountPtr<IRequest> UE::DerivedData::Private::FRequestOwnerShared::End(IRequest * Request)
```

AST с фрагментами · строки 99–109

```
101 Операция — ON_SCOPE_EXIT { Release(); }
102 Объявляет — FWriteScopeLock WriteLock(Lock);
103 Вызывает check(Request)
104 Объявляет — TRefCountPtr<IRequest>* RequestPtr = Requests.FindByKey(Request);
105 Вызывает check(RequestPtr)
106 Объявляет — TRefCountPtr<IRequest> RequestRef = MoveTemp(*RequestPtr);
107 Вызывает Requests.RemoveAtSwap(UE_PTRDIFF_TO_INT32(RequestPtr - Requests.GetData()), EAllowShrinking::No)
108 Возвращает RequestRef
```

<a id="sym-942577"></a>

## UE::DerivedData::Private::FRequestOwnerShared::BeginBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 111 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::BeginBarrier(const FRequestBarrier & Barrier)
```

AST · строки 111–120

```
113 Вызывает AddRef()
114 Объявляет — FWriteScopeLock WriteLock(Lock);
115 Операция — ++BarrierCount
116 Если (EnumHasAnyFlags(Barrier.GetFlags(), ERequestBarrierFlags::Priority))
118   Операция — ++PriorityBarrierCount
```

<a id="sym-942578"></a>

## UE::DerivedData::Private::FRequestOwnerShared::EndBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 122 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::EndBarrier(const FRequestBarrier & Barrier)
```

AST с фрагментами · строки 122–141

```
124 Операция — ON_SCOPE_EXIT { Release(); }
125 Объявляет — bool bNotifyBarrier = false;
127 Объявляет — FWriteScopeLock WriteLock(Lock);
128 Если (EnumHasAnyFlags(Barrier.GetFlags(), ERequestBarrierFlags::Priority) && --PriorityBarrierCount == 0)
130   Записывает в bPriorityChangedInBarrier значение false
132 Если (--BarrierCount == 0)
134   Записывает в bNotifyBarrier значение true
137 Если (bNotifyBarrier)
139   Вызывает BarrierEvent.Notify()
```

<a id="sym-942579"></a>

## UE::DerivedData::Private::FRequestOwnerShared::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 143 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::SetPriority(EPriority NewPriority)
```

AST · строки 143–161

```
145 Объявляет — TArray<TRefCountPtr<IRequest>, TInlineAllocator<16>> LocalRequests;
146 Если (FWriteScopeLock WriteLock(Lock); GetPriority() == NewPriority)
148   Завершает вызов без значения
150 Иначе
152   Вызывает Priority.store(NewPriority, std::memory_order_relaxed)
153   Записывает в LocalRequests значение Requests
154   Записывает в bPriorityChangedInBarrier значение (PriorityBarrierCount > 0)
157 Перебор — for (IRequest* Request : LocalRequests)
159   Вызывает Request->SetPriority(NewPriority)
```

<a id="sym-942580"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 163 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::Cancel()
```

AST · строки 163–201

```
165 Цикл — for (;;)
167   Объявляет — TRefCountPtr<IRequest> LocalRequest;
168   Объявляет — FEventCountToken BarrierToken;
171   Объявляет — FWriteScopeLock WriteLock(Lock);
172   Вызывает bIsCanceled.store(true, std::memory_order_relaxed)
174   Если (!Requests.IsEmpty())
176     Записывает в LocalRequest значение Requests.Last()
178   Иначе
178     Если (BarrierCount > 0)
180       Записывает в BarrierToken значение BarrierEvent.PrepareWait()
182     Иначе
184       Завершает вызов без значения
188   Если (LocalRequest)
190     Вызывает LocalRequest->Cancel()
192   Иначе
194     Вызывает checkf(!FRequestBarrier::HasBarrierForOwnerOnCallingThread(*this), TEXT("Called Cancel() on a request owner while the calling thread holds a FRequestBarrier for it. " "This will cause a deadlock. To destroy a request owner from within a completion callback, " "first call KeepAlive() on the request owner to disable the auto-cancel mechanism."))
198     Вызывает BarrierEvent.Wait(BarrierToken)
```

<a id="sym-942581"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 203 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::Wait()
```

AST · строки 203–239

```
205 Цикл — for (;;)
207   Объявляет — TRefCountPtr<IRequest> LocalRequest;
208   Объявляет — FEventCountToken BarrierToken;
211   Объявляет — FWriteScopeLock WriteLock(Lock);
213   Если (!Requests.IsEmpty())
215     Записывает в LocalRequest значение Requests.Last()
217   Иначе
217     Если (BarrierCount > 0)
219       Записывает в BarrierToken значение BarrierEvent.PrepareWait()
221     Иначе
223       Завершает вызов без значения
227   Если (LocalRequest)
229     Вызывает LocalRequest->Wait()
231   Иначе
233     Вызывает checkf(!FRequestBarrier::HasBarrierForOwnerOnCallingThread(*this), TEXT("Called Wait() on a request owner while the calling thread holds a FRequestBarrier for it. " "This will cause a deadlock. Narrow the scope of the barrier or move the wait outside of it."))
236     Вызывает BarrierEvent.Wait(BarrierToken)
```

<a id="sym-942582"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Poll

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 241 · function

```
bool UE::DerivedData::Private::FRequestOwnerShared::Poll() const
```

AST · строки 241–245

```
243 Объявляет — FReadScopeLock ReadLock(Lock);
244 Возвращает Requests.IsEmpty() && BarrierCount == 0
```

<a id="sym-942583"></a>

## UE::DerivedData::Private::FRequestOwnerShared::KeepAlive

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 247 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::KeepAlive()
```

Выполняет присваивание bKeepAlive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в bKeepAlive значение true
```

<a id="sym-942584"></a>

## UE::DerivedData::Private::FRequestOwnerShared::Destroy

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 252 · function

```
void UE::DerivedData::Private::FRequestOwnerShared::Destroy()
```

AST · строки 252–259

```
254 Если (!bKeepAlive)
256   Вызывает Cancel()
258 Вызывает Release()
```

<a id="sym-942585"></a>

## UE::DerivedData::FRequestOwner::FRequestOwner

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 266 · function

```
UE::DerivedData::FRequestOwner::FRequestOwner(EPriority Priority)
```

AST · строки 266–266

```
266 Инициализирует — : Owner(new Private::FRequestOwnerShared(Priority))
266 Пустое тело функции.
```

<a id="sym-942586"></a>

## UE::DerivedData::ToSharedOwner

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 267 · function

```
Private::FRequestOwnerShared * UE::DerivedData::ToSharedOwner(IRequestOwner * Owner)
```

AST · строки 267–267

```
267 Возвращает static_cast<Private::FRequestOwnerShared*>(Owner)
```

<a id="sym-942587"></a>

## UE::DerivedData::FRequestOwner::KeepAlive

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 268 · function

```
void UE::DerivedData::FRequestOwner::KeepAlive()
```

AST · строки 268–268

```
268 Возвращает ToSharedOwner(Owner.Get())->KeepAlive()
```

<a id="sym-942588"></a>

## UE::DerivedData::FRequestOwner::GetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 269 · function

```
EPriority UE::DerivedData::FRequestOwner::GetPriority() const
```

AST · строки 269–269

```
269 Возвращает ToSharedOwner(Owner.Get())->GetPriority()
```

<a id="sym-942589"></a>

## UE::DerivedData::FRequestOwner::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 270 · function

```
void UE::DerivedData::FRequestOwner::SetPriority(EPriority Priority)
```

AST · строки 270–270

```
270 Возвращает ToSharedOwner(Owner.Get())->SetPriority(Priority)
```

<a id="sym-942590"></a>

## UE::DerivedData::FRequestOwner::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 271 · function

```
void UE::DerivedData::FRequestOwner::Cancel()
```

AST · строки 271–271

```
271 Возвращает ToSharedOwner(Owner.Get())->Cancel()
```

<a id="sym-942591"></a>

## UE::DerivedData::FRequestOwner::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 272 · function

```
void UE::DerivedData::FRequestOwner::Wait()
```

AST · строки 272–272

```
272 Возвращает ToSharedOwner(Owner.Get())->Wait()
```

<a id="sym-942592"></a>

## UE::DerivedData::FRequestOwner::Poll

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 273 · function

```
bool UE::DerivedData::FRequestOwner::Poll() const
```

AST · строки 273–273

```
273 Возвращает ToSharedOwner(Owner.Get())->Poll()
```

<a id="sym-942593"></a>

## UE::DerivedData::FRequestOwner::operator IRequest*

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 274 · function

```
UE::DerivedData::FRequestOwner::operator IRequest*()
```

Границы Ctags · строки 274–274

```
274 Возвращает ToSharedOwner(Owner.Get())
```

<a id="sym-942594"></a>

## UE::DerivedData::FRequestOwner::Destroy

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 275 · function

```
void UE::DerivedData::FRequestOwner::Destroy(IRequestOwner & SharedOwner)
```

AST · строки 275–275

```
275 Возвращает ToSharedOwner(&SharedOwner)->Destroy()
```

<a id="sym-942595"></a>

## UE::DerivedData::IRequestOwner::LaunchTask

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 277 · function

```
void UE::DerivedData::IRequestOwner::LaunchTask(const TCHAR * DebugName,TUniqueFunction<void ()> && TaskBody)
```

AST · строки 277–315

```
279 Объявляет — using namespace Tasks;
281 Операция — struct FTaskRequest final : public FRequestBase { void SetPriority(EPriority Priority) final {} void Cancel() final { Task.Wait(); } void Wait() final { Task.Wait(); } FTask Task; }
289 Объявляет — Tasks::FTaskEvent TaskEvent(TEXT("LaunchTaskRequest"));
290 Объявляет — FTaskRequest* Request = new FTaskRequest;
291 Объявляет — ETaskPriority TaskPriority;
292 Выбор ветви — switch (GetPriority())
294   Ветка EPriority::Highest
295   Ветка EPriority::Blocking
296     Записывает в TaskPriority значение ETaskPriority::High
297     Выходит из ближайшего цикла или switch — break;
298   Ветка EPriority::High
299     Записывает в TaskPriority значение ETaskPriority::BackgroundHigh
300     Выходит из ближайшего цикла или switch — break;
301   Ветка default
302     Записывает в TaskPriority значение ETaskPriority::BackgroundNormal
303     Выходит из ближайшего цикла или switch — break;
305 Записывает в Request->Task значение Launch( DebugName, [this, Request, TaskBody = MoveTemp(TaskBody)] { End(Request, TaskBody); }, TaskEvent, TaskPriority)
313 Вызывает Begin(Request)
314 Вызывает TaskEvent.Trigger()
```

<a id="sym-942596"></a>

## UE::DerivedData::IRequestOwner::LaunchTask::FTaskRequest::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 283 · function

```
void UE::DerivedData::IRequestOwner::LaunchTask::FTaskRequest::SetPriority(EPriority Priority)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-942597"></a>

## UE::DerivedData::IRequestOwner::LaunchTask::FTaskRequest::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 284 · function

```
void UE::DerivedData::IRequestOwner::LaunchTask::FTaskRequest::Cancel()
```

Передаёт управление Task.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–284

```
284 Вызывает Task.Wait()
```

<a id="sym-942598"></a>

## UE::DerivedData::IRequestOwner::LaunchTask::FTaskRequest::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 285 · function

```
void UE::DerivedData::IRequestOwner::LaunchTask::FTaskRequest::Wait()
```

Передаёт управление Task.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 285–285

```
285 Вызывает Task.Wait()
```

<a id="sym-942599"></a>

## UE::DerivedData::IRequestOwner::LaunchTask::__anon227b91460102

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 308 · function

```
UE::DerivedData::IRequestOwner::LaunchTask::__anon227b91460102
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [this, Request, TaskBody = MoveTemp(TaskBody)]
309 Вызывает End(Request, TaskBody)
```

<a id="sym-942600"></a>

## UE::DerivedData::FRequestBarrier::FRequestBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 319 · function

```
UE::DerivedData::FRequestBarrier::FRequestBarrier(IRequestOwner & InOwner,ERequestBarrierFlags InFlags)
```

AST · строки 319–326

```
320 Инициализирует — : Owner(InOwner) , NextOnThread(GRequestBarriersByThread) , Flags(InFlags)
324 Записывает в GRequestBarriersByThread значение this
325 Вызывает Owner.BeginBarrier(*this)
```

<a id="sym-942601"></a>

## UE::DerivedData::FRequestBarrier::~FRequestBarrier

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 328 · function

```
UE::DerivedData::FRequestBarrier::~FRequestBarrier()
```

AST · строки 328–334

```
330 Вызывает Owner.EndBarrier(*this)
331 Вызывает checkf(GRequestBarriersByThread == this, TEXT("Barriers on a thread must be destroyed in the reverse of their creation order."))
333 Записывает в GRequestBarriersByThread значение NextOnThread
```

<a id="sym-942602"></a>

## UE::DerivedData::FRequestBarrier::HasBarrierForOwnerOnCallingThread

Source/Developer/DerivedDataCache/Private/DerivedDataRequestOwner.cpp, строка 336 · function

```
bool UE::DerivedData::FRequestBarrier::HasBarrierForOwnerOnCallingThread(IRequestOwner & QueryOwner)
```

AST · строки 336–346

```
338 Цикл — for (FRequestBarrier* It = GRequestBarriersByThread; It; It = It->NextOnThread)
340   Если (&It->Owner == &QueryOwner)
342     Возвращает true
345 Возвращает false
```

<a id="sym-942603"></a>

## UE::DerivedData::Private::PriorityToString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 14 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::Private::PriorityToString(TStringBuilderBase<CharType> & Builder,const EPriority Priority)
```

Границы Ctags · строки 14–26

```
16 Выбор ветви — switch (Priority)
18   Ветка EPriority::Lowest
18     Возвращает Builder << ANSITEXTVIEW("Lowest")
19   Ветка EPriority::Low
19     Возвращает Builder << ANSITEXTVIEW("Low")
20   Ветка EPriority::Normal
20     Возвращает Builder << ANSITEXTVIEW("Normal")
21   Ветка EPriority::High
21     Возвращает Builder << ANSITEXTVIEW("High")
22   Ветка EPriority::Highest
22     Возвращает Builder << ANSITEXTVIEW("Highest")
23   Ветка EPriority::Blocking
23     Возвращает Builder << ANSITEXTVIEW("Blocking")
25 Возвращает Builder << ANSITEXTVIEW("Unknown")
```

<a id="sym-942604"></a>

## UE::DerivedData::Private::PriorityFromString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 29 · function

```
bool UE::DerivedData::Private::PriorityFromString(EPriority & OutPriority,const TStringView<CharType> String)
```

AST · строки 29–61

```
31 Объявляет — const auto ConvertedString = StringCast<UTF8CHAR, 16>(String.GetData(), String.Len());
32 Если (ConvertedString == UTF8TEXTVIEW("Lowest"))
34   Записывает в OutPriority значение EPriority::Lowest
36 Иначе
36   Если (ConvertedString == UTF8TEXTVIEW("Low"))
38     Записывает в OutPriority значение EPriority::Low
40   Иначе
40     Если (ConvertedString == UTF8TEXTVIEW("Normal"))
42       Записывает в OutPriority значение EPriority::Normal
44     Иначе
44       Если (ConvertedString == UTF8TEXTVIEW("High"))
46         Записывает в OutPriority значение EPriority::High
48       Иначе
48         Если (ConvertedString == UTF8TEXTVIEW("Highest"))
50           Записывает в OutPriority значение EPriority::Highest
52         Иначе
52           Если (ConvertedString == UTF8TEXTVIEW("Blocking"))
54             Записывает в OutPriority значение EPriority::Blocking
56           Иначе
58             Возвращает false
60 Возвращает true
```

<a id="sym-942605"></a>

## UE::DerivedData::Private::StatusToString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 64 · function

```
TStringBuilderBase<CharType> & UE::DerivedData::Private::StatusToString(TStringBuilderBase<CharType> & Builder,const EStatus Status)
```

Границы Ctags · строки 64–73

```
66 Выбор ветви — switch (Status)
68   Ветка EStatus::Ok
68     Возвращает Builder << ANSITEXTVIEW("Ok")
69   Ветка EStatus::Error
69     Возвращает Builder << ANSITEXTVIEW("Error")
70   Ветка EStatus::Canceled
70     Возвращает Builder << ANSITEXTVIEW("Canceled")
72 Возвращает Builder << ANSITEXTVIEW("Unknown")
```

<a id="sym-942606"></a>

## UE::DerivedData::Private::StatusFromString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 76 · function

```
bool UE::DerivedData::Private::StatusFromString(EStatus & OutStatus,const TStringView<CharType> String)
```

AST · строки 76–96

```
78 Объявляет — const auto ConvertedString = StringCast<UTF8CHAR, 16>(String.GetData(), String.Len());
79 Если (ConvertedString == UTF8TEXTVIEW("Ok"))
81   Записывает в OutStatus значение EStatus::Ok
83 Иначе
83   Если (ConvertedString == UTF8TEXTVIEW("Error"))
85     Записывает в OutStatus значение EStatus::Error
87   Иначе
87     Если (ConvertedString == UTF8TEXTVIEW("Canceled"))
89       Записывает в OutStatus значение EStatus::Canceled
91     Иначе
93       Возвращает false
95 Возвращает true
```

<a id="sym-942607"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 103 · function

```
FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,EPriority Priority)
```

Возвращает результат Private::PriorityToString с аргументами Builder, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает Private::PriorityToString(Builder, Priority)
```

<a id="sym-942608"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 104 · function

```
FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,EPriority Priority)
```

Возвращает результат Private::PriorityToString с аргументами Builder, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–104

```
104 Возвращает Private::PriorityToString(Builder, Priority)
```

<a id="sym-942609"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 105 · function

```
FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EPriority Priority)
```

Возвращает результат Private::PriorityToString с аргументами Builder, Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–105

```
105 Возвращает Private::PriorityToString(Builder, Priority)
```

<a id="sym-942610"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 107 · function

```
bool UE::DerivedData::TryLexFromString(EPriority & OutPriority,FUtf8StringView String)
```

Возвращает результат Private::PriorityFromString с аргументами OutPriority, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает Private::PriorityFromString(OutPriority, String)
```

<a id="sym-942611"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 108 · function

```
bool UE::DerivedData::TryLexFromString(EPriority & OutPriority,FWideStringView String)
```

Возвращает результат Private::PriorityFromString с аргументами OutPriority, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Private::PriorityFromString(OutPriority, String)
```

<a id="sym-942612"></a>

## UE::DerivedData::ConvertToQueuedWorkPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 110 · function

```
EQueuedWorkPriority UE::DerivedData::ConvertToQueuedWorkPriority(EPriority Priority)
```

AST · строки 110–122

```
112 Выбор ветви — switch (Priority)
114   Ветка EPriority::Blocking
114     Возвращает EQueuedWorkPriority::Blocking
115   Ветка EPriority::Highest
115     Возвращает EQueuedWorkPriority::Highest
116   Ветка EPriority::High
116     Возвращает EQueuedWorkPriority::High
117   Ветка EPriority::Normal
117     Возвращает EQueuedWorkPriority::Normal
118   Ветка EPriority::Low
118     Возвращает EQueuedWorkPriority::Low
119   Ветка EPriority::Lowest
119     Возвращает EQueuedWorkPriority::Lowest
120   Ветка default
120     Вызывает checkNoEntry()
120     Возвращает EQueuedWorkPriority::Normal
```

<a id="sym-942613"></a>

## UE::DerivedData::ConvertFromQueuedWorkPriority

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 124 · function

```
EPriority UE::DerivedData::ConvertFromQueuedWorkPriority(EQueuedWorkPriority Priority)
```

AST · строки 124–136

```
126 Выбор ветви — switch (Priority)
128   Ветка EQueuedWorkPriority::Blocking
128     Возвращает EPriority::Blocking
129   Ветка EQueuedWorkPriority::Highest
129     Возвращает EPriority::Highest
130   Ветка EQueuedWorkPriority::High
130     Возвращает EPriority::High
131   Ветка EQueuedWorkPriority::Normal
131     Возвращает EPriority::Normal
132   Ветка EQueuedWorkPriority::Low
132     Возвращает EPriority::Low
133   Ветка EQueuedWorkPriority::Lowest
133     Возвращает EPriority::Lowest
134   Ветка default
134     Вызывает checkNoEntry()
134     Возвращает EPriority::Normal
```

<a id="sym-942614"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 138 · function

```
FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,EStatus Status)
```

Возвращает результат Private::StatusToString с аргументами Builder, Status. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–138

```
138 Возвращает Private::StatusToString(Builder, Status)
```

<a id="sym-942615"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 139 · function

```
FWideStringBuilderBase & UE::DerivedData::operator <<(FWideStringBuilderBase & Builder,EStatus Status)
```

Возвращает результат Private::StatusToString с аргументами Builder, Status. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–139

```
139 Возвращает Private::StatusToString(Builder, Status)
```

<a id="sym-942616"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 140 · function

```
FUtf8StringBuilderBase & UE::DerivedData::operator <<(FUtf8StringBuilderBase & Builder,EStatus Status)
```

Возвращает результат Private::StatusToString с аргументами Builder, Status. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 140–140

```
140 Возвращает Private::StatusToString(Builder, Status)
```

<a id="sym-942617"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 142 · function

```
bool UE::DerivedData::TryLexFromString(EStatus & OutStatus,FUtf8StringView String)
```

Возвращает результат Private::StatusFromString с аргументами OutStatus, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает Private::StatusFromString(OutStatus, String)
```

<a id="sym-942618"></a>

## UE::DerivedData::TryLexFromString

Source/Developer/DerivedDataCache/Private/DerivedDataRequestTypes.cpp, строка 143 · function

```
bool UE::DerivedData::TryLexFromString(EStatus & OutStatus,FWideStringView String)
```

Возвращает результат Private::StatusFromString с аргументами OutStatus, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает Private::StatusFromString(OutStatus, String)
```

<a id="sym-942619"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 27 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheGetRequest & Request)
```

Границы Ctags · строки 27–31

```
29 Вызывает SaveToCompactBinary(Writer, Request)
30 Возвращает Writer
```

<a id="sym-942620"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 33 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheGetValueRequest & Request)
```

Границы Ctags · строки 33–37

```
35 Вызывает SaveToCompactBinary(Writer, Request)
36 Возвращает Writer
```

<a id="sym-942621"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 39 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheGetChunkRequest & Request)
```

Границы Ctags · строки 39–43

```
41 Вызывает SaveToCompactBinary(Writer, Request)
42 Возвращает Writer
```

<a id="sym-942622"></a>

## UE::DerivedData::SaveMetaToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 47 · function

```
void UE::DerivedData::SaveMetaToCompactBinary(FCbWriter & Writer,const FCbObject & Meta,EMetaSaveFormat MetaFormat,FSaveAttachmentFn SaveAttachment)
```

AST · строки 47–66

```
49 Если (Meta)
51   Если (MetaFormat == EMetaSaveFormat::Object)
53     Вызывает Writer.AddObject(ANSITEXTVIEW("Meta"), Meta)
55   Иначе
57     Объявляет — FCbAttachment MetaAttachment(Meta);
58     Вызывает Writer.AddObjectAttachment(ANSITEXTVIEW("MetaHash"), MetaAttachment.GetHash())
59     Вызывает Writer.AddInteger(ANSITEXTVIEW("MetaSize"), MetaAttachment.AsObject().GetSize())
60     Если (SaveAttachment)
62       Вызывает SaveAttachment(MoveTemp(MetaAttachment))
```

<a id="sym-942623"></a>

## UE::DerivedData::LoadMetaFromObject

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 68 · function

```
bool UE::DerivedData::LoadMetaFromObject(FCbValue Value,FCbObject & OutMeta)
```

AST · строки 68–76

```
70 Если (FCbFieldType::IsObject(Value.GetType()))
72   Записывает в OutMeta значение FCbObject::Clone(Value.AsObjectView())
73   Возвращает true
75 Возвращает false
```

<a id="sym-942624"></a>

## UE::DerivedData::LoadMetaFromHashAndSize

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 78 · function

```
bool UE::DerivedData::LoadMetaFromHashAndSize(FCbValue Hash,FCbValue Size,FCbObject & OutMeta,TNotNull<FLoadAttachmentFn> LoadAttachment)
```

AST · строки 78–90

```
80 Если (FCbFieldType::IsHash(Hash.GetType()) && Size.GetType() == ECbFieldType::IntegerPositive)
82   Объявляет — FCbObject Meta = LoadAttachment(Hash.AsHash()).AsObject();
83   Если (Meta.GetSize() == Size.AsIntegerPositive())
85     Записывает в OutMeta значение MoveTemp(Meta)
86     Возвращает true
89 Возвращает false
```

<a id="sym-942625"></a>

## UE::DerivedData::LoadMetaFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 92 · function

```
bool UE::DerivedData::LoadMetaFromCompactBinary(FCbFieldView Field,FCbObject & OutMeta,FLoadAttachmentFn LoadAttachment)
```

AST · строки 92–106

```
94 Если (LoadMetaFromObject(Field[ANSITEXTVIEW("Meta")], OutMeta))
96   Возвращает true
98 Иначе
98   Если (LoadAttachment)
100     Если (LoadMetaFromHashAndSize(Field[ANSITEXTVIEW("MetaHash")], Field[ANSITEXTVIEW("MetaSize")], OutMeta, LoadAttachment))
102       Возвращает true
105 Возвращает false
```

<a id="sym-942626"></a>

## UE::DerivedData::LoadMetaFromCompactBinaryIterator

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 109 · function

```
void UE::DerivedData::LoadMetaFromCompactBinaryIterator(FoundMaskType & FoundMask,FCbFieldViewIterator & It,FCbValue & MetaObjectValue,FCbValue & MetaHashValue,FCbValue & MetaSizeValue)
```

AST · строки 109–137

```
116 Если (!(FoundMask & FoundMeta) && It.GetName() == ANSITEXTVIEW("Meta"))
118   Записывает в MetaObjectValue значение It
119   Обновляет FoundMask операцией |= с FoundMeta
120   Операция — ++It
122 Иначе
124   Если (!(FoundMask & FoundMetaHash) && It.GetName() == ANSITEXTVIEW("MetaHash"))
126     Записывает в MetaHashValue значение It
127     Обновляет FoundMask операцией |= с FoundMetaHash
128     Операция — ++It
130   Если (!(FoundMask & FoundMetaSize) && It.GetName() == ANSITEXTVIEW("MetaSize"))
132     Записывает в MetaSizeValue значение It
133     Обновляет FoundMask операцией |= с FoundMetaSize
134     Операция — ++It
```

<a id="sym-942627"></a>

## UE::DerivedData::LoadMetaFromCompactBinaryValues

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 139 · function

```
bool UE::DerivedData::LoadMetaFromCompactBinaryValues(FCbValue & MetaObjectValue,FCbValue & MetaHashValue,FCbValue & MetaSizeValue,FCbObject & OutMeta,FLoadAttachmentFn LoadAttachment)
```

AST · строки 139–155

```
146 Если (MetaObjectValue)
148   Возвращает LoadMetaFromObject(MetaObjectValue, OutMeta)
150 Иначе
150   Если (LoadAttachment && MetaHashValue && MetaSizeValue)
152     Возвращает LoadMetaFromHashAndSize(MetaHashValue, MetaSizeValue, OutMeta, LoadAttachment)
154 Возвращает false
```

<a id="sym-942628"></a>

## UE::DerivedData::LoadValuesFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 159 · function

```
bool UE::DerivedData::LoadValuesFromCompactBinary(FCbArrayView ValuesArray,TArray<FValueWithId> & OutValues,FLoadAttachmentFn LoadAttachment)
```

AST · строки 159–173

```
161 Объявляет — bool bOk = true;
162 Вызывает OutValues.Reset(int32(ValuesArray.Num()))
163 Перебор — for (FCbFieldView ValueField : ValuesArray)
165   Объявляет — FValueWithId& Value = OutValues.AddDefaulted_GetRef();
166   Обновляет bOk операцией &= с LoadFromCompactBinary(ValueField, Value, LoadAttachment)
168 Если (UNLIKELY(!Algo::IsSorted(OutValues)))
170   Вызывает Algo::Sort(OutValues)
172 Возвращает bOk
```

<a id="sym-942629"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 177 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCachePutRequest & Request,const FCachePutResponse * Response,FSaveAttachmentFn SaveAttachment)
```

AST · строки 177–230

```
179 Вызывает check(!Response || Request.Record.GetKey() == Response->Record.GetKey())
180 Вызывает check(!Response || Request.UserData == Response->UserData)
181 Вызывает Writer.BeginObject()
182 Если (!Request.Name.IsEmpty())
184   Операция — Writer << ANSITEXTVIEW("Name") << Request.Name
186 Операция — Writer << ANSITEXTVIEW("Key") << Request.Record.GetKey()
187 Вызывает SaveMetaToCompactBinary(Writer, Request.Record.GetMeta(), EMetaSaveFormat::Attachment, SaveAttachment)
188 Если (const TConstArrayView<FValueWithId> Values = Request.Record.GetValues(); !Values.IsEmpty())
190   Вызывает Writer.BeginArray(ANSITEXTVIEW("Values"))
191   Перебор — for (const FValueWithId& Value : Values)
193     Вызывает SaveToCompactBinary(Writer, Value, SaveAttachment)
195   Вызывает Writer.EndArray()
197 Если (!Request.Policy.IsDefault())
199   Операция — Writer << ANSITEXTVIEW("Policy") << Request.Policy
201 Если (Request.UserData != 0)
203   Операция — Writer << ANSITEXTVIEW("UserData") << Request.UserData
205 Если (Response && Response->Status != EStatus::Ok)
207   Операция — Writer << ANSITEXTVIEW("Status") << Response->Status
209 Если (Response)
211   Объявляет — const bool bMetaConflict = !Response->Record.GetMeta().Equals(Request.Record.GetMeta());
212   Объявляет — const bool bValueConflict = !Algo::Compare(Response->Record.GetValues(), Request.Record.GetValues());
213   Если (bMetaConflict || bValueConflict)
215     Вызывает Writer.BeginObject(ANSITEXTVIEW("Conflict"))
216     Вызывает SaveMetaToCompactBinary(Writer, Response->Record.GetMeta(), EMetaSaveFormat::Attachment, SaveAttachment)
217     Если (const TConstArrayView<FValueWithId> Values = Response->Record.GetValues(); !Values.IsEmpty())
219       Вызывает Writer.BeginArray(ANSITEXTVIEW("Values"))
220       Перебор — for (const FValueWithId& Value : Values)
222         Вызывает SaveToCompactBinary(Writer, Value, SaveAttachment)
224       Вызывает Writer.EndArray()
226     Вызывает Writer.EndObject()
229 Вызывает Writer.EndObject()
```

<a id="sym-942630"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 232 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,TOptional<FCachePutRequest> & OutRequest,TOptional<FCachePutResponse> * OutResponse,FLoadAttachmentFn LoadAttachment)
```

AST · строки 232–372

```
234 Объявляет — bool bOk = Field.IsObject();
236 Объявляет — FSharedString Name;
237 Объявляет — FCacheKey Key;
238 Объявляет — FCbValue MetaObjectValue;
239 Объявляет — FCbValue MetaHashValue;
240 Объявляет — FCbValue MetaSizeValue;
241 Объявляет — FCbArrayView ValuesArray;
242 Объявляет — FCacheRecordPolicy Policy;
243 Объявляет — uint64 UserData = 0;
244 Объявляет — EStatus Status = EStatus::Ok;
246 Объявляет — FCbValue ConflictMetaObjectValue;
247 Объявляет — FCbValue ConflictMetaHashValue;
248 Объявляет — FCbValue ConflictMetaSizeValue;
249 Объявляет — FCbArrayView ConflictValuesArray;
251 Объявляет — constexpr static uint32 FoundName = 1 << 0;
252 Объявляет — constexpr static uint32 FoundKey = 1 << 1;
253 Объявляет — constexpr static uint32 FoundMeta = 1 << 2;
254 Объявляет — constexpr static uint32 FoundMetaHash = 1 << 3;
255 Объявляет — constexpr static uint32 FoundMetaSize = 1 << 4;
256 Объявляет — constexpr static uint32 FoundValues = 1 << 5;
257 Объявляет — constexpr static uint32 FoundPolicy = 1 << 6;
258 Объявляет — constexpr static uint32 FoundUserData = 1 << 7;
259 Объявляет — constexpr static uint32 FoundStatus = 1 << 8;
260 Объявляет — constexpr static uint32 FoundConflict = 1 << 9;
262 Объявляет — constexpr static uint32 FoundConflictMeta = 1 << 28;
263 Объявляет — constexpr static uint32 FoundConflictMetaHash = 1 << 29;
264 Объявляет — constexpr static uint32 FoundConflictMetaSize = 1 << 30;
265 Объявляет — constexpr static uint32 FoundConflictValues = 1 << 31;
267 Объявляет — uint32 FoundMask = 0;
268 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
270   Объявляет — const uint32 LastFoundMask = FoundMask;
271   Если (!(FoundMask & FoundName) && It.GetName() == ANSITEXTVIEW("Name"))
273     Вызывает LoadFromCompactBinary(It, Name)
274     Обновляет FoundMask операцией |= с FoundName
275     Операция — ++It
277   Если (!(FoundMask & FoundKey) && It.GetName() == ANSITEXTVIEW("Key"))
279     Обновляет bOk операцией &= с LoadFromCompactBinary(It, Key)
280     Обновляет FoundMask операцией |= с FoundKey
281     Операция — ++It
283   Вызывает LoadMetaFromCompactBinaryIterator<uint32, FoundMeta, FoundMetaHash, FoundMetaSize>(FoundMask, It, MetaObjectValue, MetaHashValue, MetaSizeValue)
284   Если (!(FoundMask & FoundValues) && It.GetName() == ANSITEXTVIEW("Values"))
286     Записывает в ValuesArray значение It.AsArrayView()
287     Обновляет FoundMask операцией |= с FoundValues
288     Операция — ++It
290   Если (!(FoundMask & FoundPolicy) && It.GetName() == ANSITEXTVIEW("Policy"))
292     Вызывает LoadFromCompactBinary(It, Policy)
293     Обновляет FoundMask операцией |= с FoundPolicy
294     Операция — ++It
296   Если (!(FoundMask & FoundUserData) && It.GetName() == ANSITEXTVIEW("UserData"))
298     Вызывает LoadFromCompactBinary(It, UserData, 0)
299     Обновляет FoundMask операцией |= с FoundUserData
300     Операция — ++It
302   Если (!(FoundMask & FoundStatus) && It.GetName() == ANSITEXTVIEW("Status"))
304     Вызывает LoadFromCompactBinary(It, Status, EStatus::Ok)
305     Обновляет FoundMask операцией |= с FoundStatus
306     Операция — ++It
308   Если (!(FoundMask & FoundConflict) && It.GetName() == ANSITEXTVIEW("Conflict"))
310     Цикл — for (FCbFieldViewIterator ConflictIt = It.CreateViewIterator(); ConflictIt;)
312       Объявляет — const uint32 LastFoundConflictMask = FoundMask;
313       Вызывает LoadMetaFromCompactBinaryIterator<uint32, FoundConflictMeta, FoundConflictMetaHash, FoundConflictMetaSize>( FoundMask, ConflictIt, ConflictMetaObjectValue, ConflictMetaHashValue, ConflictMetaSizeValue)
315       Если (!(FoundMask & FoundConflictValues) && ConflictIt.GetName() == ANSITEXTVIEW("Values"))
317         Записывает в ConflictValuesArray значение ConflictIt.AsArrayView()
318         Обновляет FoundMask операцией |= с FoundConflictValues
319         Операция — ++ConflictIt
321       Если (LastFoundConflictMask == FoundMask)
323         Операция — ++ConflictIt
326     Обновляет FoundMask операцией |= с FoundConflict
327     Операция — ++It
329   Если (LastFoundMask == FoundMask)
331     Операция — ++It
335 Объявляет — FCbObject Meta;
336 Вызывает LoadMetaFromCompactBinaryValues(MetaObjectValue, MetaHashValue, MetaSizeValue, Meta, LoadAttachment)
338 Объявляет — TArray<FValueWithId> Values;
339 Обновляет bOk операцией &= с LoadValuesFromCompactBinary(ValuesArray, Values, LoadAttachment)
341 Объявляет — const bool bConflict = !!(FoundMask & FoundConflict);
342 Объявляет — FCbObject ConflictMeta;
343 Объявляет — TArray<FValueWithId> ConflictValues;
344 Если (OutResponse && bConflict)
346   Вызывает LoadMetaFromCompactBinaryValues(ConflictMetaObjectValue, ConflictMetaHashValue, ConflictMetaSizeValue, ConflictMeta, LoadAttachment)
347   Обновляет bOk операцией &= с LoadValuesFromCompactBinary(ConflictValuesArray, ConflictValues, LoadAttachment)
350 Если (bOk)
352   Объявляет — FCacheRecord Record = FCacheRecord::CreateByMove(Key, MoveTemp(Meta), MoveTemp(Values));
353   Если (OutResponse)
355     Объявляет — FCacheRecord ResponseRecord = bConflict ? FCacheRecord::CreateByMove(Key, MoveTemp(ConflictMeta), MoveTemp(ConflictValues)) : Record;
356     Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
357     Записывает в *OutResponse значение {Name, Key, MoveTemp(ResponseRecord), UserData, Status}
358     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
360   Записывает в OutRequest значение {Name, MoveTemp(Record), Policy, UserData}
362 Иначе
364   Если (OutResponse)
366     Вызывает OutResponse->Reset()
368   Вызывает OutRequest.Reset()
371 Возвращает bOk
```

<a id="sym-942631"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 374 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheGetRequest & Request,const FCacheGetResponse * Response,FSaveAttachmentFn SaveAttachment)
```

AST · строки 374–410

```
376 Вызывает check(!Response || Request.Key == Response->Record.GetKey())
377 Вызывает check(!Response || Request.UserData == Response->UserData)
378 Вызывает Writer.BeginObject()
379 Если (!Request.Name.IsEmpty())
381   Операция — Writer << ANSITEXTVIEW("Name") << Request.Name
383 Операция — Writer << ANSITEXTVIEW("Key") << Request.Key
384 Если (Response)
386   Вызывает SaveMetaToCompactBinary(Writer, Response->Record.GetMeta(), EMetaSaveFormat::Attachment, SaveAttachment)
387   Если (const TConstArrayView<FValueWithId> Values = Response->Record.GetValues(); !Values.IsEmpty())
389     Вызывает Writer.BeginArray(ANSITEXTVIEW("Values"))
390     Перебор — for (const FValueWithId& Value : Values)
392       Вызывает SaveToCompactBinary(Writer, Value, SaveAttachment)
394     Вызывает Writer.EndArray()
397 Если (!Request.Policy.IsDefault())
399   Операция — Writer << ANSITEXTVIEW("Policy") << Request.Policy
401 Если (Request.UserData != 0)
403   Операция — Writer << ANSITEXTVIEW("UserData") << Request.UserData
405 Если (Response && Response->Status != EStatus::Ok)
407   Операция — Writer << ANSITEXTVIEW("Status") << Response->Status
409 Вызывает Writer.EndObject()
```

<a id="sym-942632"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 412 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheGetRequest & OutRequest,TOptional<FCacheGetResponse> * OutResponse,FLoadAttachmentFn LoadAttachment)
```

AST · строки 412–498

```
414 Объявляет — bool bOk = Field.IsObject();
416 Объявляет — FCbValue MetaObjectValue;
417 Объявляет — FCbValue MetaHashValue;
418 Объявляет — FCbValue MetaSizeValue;
419 Объявляет — FCbArrayView ValuesArray;
420 Объявляет — EStatus Status = EStatus::Ok;
422 Объявляет — constexpr static uint32 FoundName = 1 << 0;
423 Объявляет — constexpr static uint32 FoundKey = 1 << 1;
424 Объявляет — constexpr static uint32 FoundMeta = 1 << 2;
425 Объявляет — constexpr static uint32 FoundMetaHash = 1 << 3;
426 Объявляет — constexpr static uint32 FoundMetaSize = 1 << 4;
427 Объявляет — constexpr static uint32 FoundValues = 1 << 5;
428 Объявляет — constexpr static uint32 FoundPolicy = 1 << 6;
429 Объявляет — constexpr static uint32 FoundUserData = 1 << 7;
430 Объявляет — constexpr static uint32 FoundStatus = 1 << 8;
432 Объявляет — uint32 FoundMask = 0;
433 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
435   Объявляет — const uint32 LastFoundMask = FoundMask;
436   Если (!(FoundMask & FoundName) && It.GetName() == ANSITEXTVIEW("Name"))
438     Вызывает LoadFromCompactBinary(It, OutRequest.Name)
439     Обновляет FoundMask операцией |= с FoundName
440     Операция — ++It
442   Если (!(FoundMask & FoundKey) && It.GetName() == ANSITEXTVIEW("Key"))
444     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.Key)
445     Обновляет FoundMask операцией |= с FoundKey
446     Операция — ++It
448   Вызывает LoadMetaFromCompactBinaryIterator<uint32, FoundMeta, FoundMetaHash, FoundMetaSize>(FoundMask, It, MetaObjectValue, MetaHashValue, MetaSizeValue)
449   Если (!(FoundMask & FoundValues) && It.GetName() == ANSITEXTVIEW("Values"))
451     Записывает в ValuesArray значение It.AsArrayView()
452     Обновляет FoundMask операцией |= с FoundValues
453     Операция — ++It
455   Если (!(FoundMask & FoundPolicy) && It.GetName() == ANSITEXTVIEW("Policy"))
457     Вызывает LoadFromCompactBinary(It, OutRequest.Policy)
458     Обновляет FoundMask операцией |= с FoundPolicy
459     Операция — ++It
461   Если (!(FoundMask & FoundUserData) && It.GetName() == ANSITEXTVIEW("UserData"))
463     Вызывает LoadFromCompactBinary(It, OutRequest.UserData, 0)
464     Обновляет FoundMask операцией |= с FoundUserData
465     Операция — ++It
467   Если (!(FoundMask & FoundStatus) && It.GetName() == ANSITEXTVIEW("Status"))
469     Вызывает LoadFromCompactBinary(It, Status, EStatus::Ok)
470     Обновляет FoundMask операцией |= с FoundStatus
471     Операция — ++It
473   Если (LastFoundMask == FoundMask)
475     Операция — ++It
479 Если (OutResponse)
481   Объявляет — FCbObject Meta;
482   Вызывает LoadMetaFromCompactBinaryValues(MetaObjectValue, MetaHashValue, MetaSizeValue, Meta, LoadAttachment)
484   Объявляет — TArray<FValueWithId> Values;
485   Обновляет bOk операцией &= с LoadValuesFromCompactBinary(ValuesArray, Values, LoadAttachment)
487   Если (bOk)
489     Записывает в *OutResponse значение {OutRequest.Name, FCacheRecord::CreateByMove(OutRequest.Key, MoveTemp(Meta), MoveTemp(Values)), OutRequest.UserData, Status}
491   Иначе
493     Вызывает OutResponse->Reset()
497 Возвращает bOk
```

<a id="sym-942633"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 502 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCachePutValueRequest & Request,const FCachePutValueResponse * Response,FSaveAttachmentFn SaveAttachment)
```

AST · строки 502–540

```
504 Вызывает check(!Response || Request.Key == Response->Key)
505 Вызывает check(!Response || Request.UserData == Response->UserData)
506 Вызывает Writer.BeginObject()
507 Если (!Request.Name.IsEmpty())
509   Операция — Writer << ANSITEXTVIEW("Name") << Request.Name
511 Операция — Writer << ANSITEXTVIEW("Key") << Request.Key
512 Если (Request.Value != FValue::Null)
514   Вызывает Writer.SetName(ANSITEXTVIEW("Value"))
515   Вызывает SaveToCompactBinary(Writer, Request.Value, SaveAttachment)
517 Если (Request.Policy != ECachePolicy::Default)
519   Операция — Writer << ANSITEXTVIEW("Policy") << Request.Policy
521 Если (Request.UserData != 0)
523   Операция — Writer << ANSITEXTVIEW("UserData") << Request.UserData
525 Если (Response && Response->Status != EStatus::Ok)
527   Операция — Writer << ANSITEXTVIEW("Status") << Response->Status
529 Если (Response && Request.Value != Response->Value)
531   Вызывает Writer.BeginObject(ANSITEXTVIEW("Conflict"))
532   Если (Response->Value != FValue::Null)
534     Вызывает Writer.SetName(ANSITEXTVIEW("Value"))
535     Вызывает SaveToCompactBinary(Writer, Response->Value, SaveAttachment)
537   Вызывает Writer.EndObject()
539 Вызывает Writer.EndObject()
```

<a id="sym-942634"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 542 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCachePutValueRequest & OutRequest,FCachePutValueResponse * OutResponse,FLoadAttachmentFn LoadAttachment)
```

AST · строки 542–622

```
544 Объявляет — bool bOk = Field.IsObject();
546 Объявляет — FValue ConflictValue;
547 Объявляет — EStatus Status = EStatus::Ok;
549 Объявляет — constexpr static uint32 FoundName = 1 << 0;
550 Объявляет — constexpr static uint32 FoundKey = 1 << 1;
551 Объявляет — constexpr static uint32 FoundValue = 1 << 2;
552 Объявляет — constexpr static uint32 FoundPolicy = 1 << 3;
553 Объявляет — constexpr static uint32 FoundUserData = 1 << 4;
554 Объявляет — constexpr static uint32 FoundStatus = 1 << 5;
555 Объявляет — constexpr static uint32 FoundConflict = 1 << 6;
557 Объявляет — uint32 FoundMask = 0;
558 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
560   Объявляет — const uint32 LastFoundMask = FoundMask;
561   Если (!(FoundMask & FoundName) && It.GetName() == ANSITEXTVIEW("Name"))
563     Вызывает LoadFromCompactBinary(It, OutRequest.Name)
564     Обновляет FoundMask операцией |= с FoundName
565     Операция — ++It
567   Если (!(FoundMask & FoundKey) && It.GetName() == ANSITEXTVIEW("Key"))
569     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.Key)
570     Обновляет FoundMask операцией |= с FoundKey
571     Операция — ++It
573   Если (!(FoundMask & FoundValue) && It.GetName() == ANSITEXTVIEW("Value"))
575     Вызывает LoadFromCompactBinary(It, OutRequest.Value, LoadAttachment)
576     Обновляет FoundMask операцией |= с FoundValue
577     Операция — ++It
579   Если (!(FoundMask & FoundPolicy) && It.GetName() == ANSITEXTVIEW("Policy"))
581     Вызывает LoadFromCompactBinary(It, OutRequest.Policy, ECachePolicy::Default)
582     Обновляет FoundMask операцией |= с FoundPolicy
583     Операция — ++It
585   Если (!(FoundMask & FoundUserData) && It.GetName() == ANSITEXTVIEW("UserData"))
587     Вызывает LoadFromCompactBinary(It, OutRequest.UserData, 0)
588     Обновляет FoundMask операцией |= с FoundUserData
589     Операция — ++It
591   Если (!(FoundMask & FoundStatus) && It.GetName() == ANSITEXTVIEW("Status"))
593     Вызывает LoadFromCompactBinary(It, Status, EStatus::Ok)
594     Обновляет FoundMask операцией |= с FoundStatus
595     Операция — ++It
597   Если (!(FoundMask & FoundConflict) && It.GetName() == ANSITEXTVIEW("Conflict"))
599     Если (OutResponse)
601       Если (FCbFieldViewIterator ConflictIt = It.CreateViewIterator(); ConflictIt && ConflictIt.GetName() == ANSITEXTVIEW("Value"))
603         Вызывает LoadFromCompactBinary(ConflictIt, ConflictValue, LoadAttachment)
606     Обновляет FoundMask операцией |= с FoundConflict
607     Операция — ++It
609   Если (LastFoundMask == FoundMask)
611     Операция — ++It
615 Если (OutResponse)
617   Объявляет — FValue ResponseValue = (FoundMask & FoundConflict) ? MoveTemp(ConflictValue) : CopyTemp(OutRequest.Value);
618   Записывает в *OutResponse значение {OutRequest.Name, OutRequest.Key, MoveTemp(ResponseValue), OutRequest.UserData, Status}
621 Возвращает bOk
```

<a id="sym-942635"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 624 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheGetValueRequest & Request,const FCacheGetValueResponse * Response,FSaveAttachmentFn SaveAttachment)
```

AST · строки 624–652

```
626 Вызывает check(!Response || Request.Key == Response->Key)
627 Вызывает check(!Response || Request.UserData == Response->UserData)
628 Вызывает Writer.BeginObject()
629 Если (!Request.Name.IsEmpty())
631   Операция — Writer << ANSITEXTVIEW("Name") << Request.Name
633 Операция — Writer << ANSITEXTVIEW("Key") << Request.Key
634 Если (Response && Response->Value != FValue::Null)
636   Вызывает Writer.SetName(ANSITEXTVIEW("Value"))
637   Вызывает SaveToCompactBinary(Writer, Response->Value, SaveAttachment)
639 Если (Request.Policy != ECachePolicy::Default)
641   Операция — Writer << ANSITEXTVIEW("Policy") << Request.Policy
643 Если (Request.UserData != 0)
645   Операция — Writer << ANSITEXTVIEW("UserData") << Request.UserData
647 Если (Response && Response->Status != EStatus::Ok)
649   Операция — Writer << ANSITEXTVIEW("Status") << Response->Status
651 Вызывает Writer.EndObject()
```

<a id="sym-942636"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 654 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheGetValueRequest & OutRequest,FCacheGetValueResponse * OutResponse,FLoadAttachmentFn LoadAttachment)
```

AST · строки 654–720

```
656 Объявляет — bool bOk = Field.IsObject();
658 Объявляет — FValue Value;
659 Объявляет — EStatus Status = EStatus::Ok;
661 Объявляет — constexpr static uint32 FoundName = 1 << 0;
662 Объявляет — constexpr static uint32 FoundKey = 1 << 1;
663 Объявляет — constexpr static uint32 FoundValue = 1 << 2;
664 Объявляет — constexpr static uint32 FoundPolicy = 1 << 3;
665 Объявляет — constexpr static uint32 FoundUserData = 1 << 4;
666 Объявляет — constexpr static uint32 FoundStatus = 1 << 5;
668 Объявляет — uint32 FoundMask = 0;
669 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
671   Объявляет — const uint32 LastFoundMask = FoundMask;
672   Если (!(FoundMask & FoundName) && It.GetName() == ANSITEXTVIEW("Name"))
674     Вызывает LoadFromCompactBinary(It, OutRequest.Name)
675     Обновляет FoundMask операцией |= с FoundName
676     Операция — ++It
678   Если (!(FoundMask & FoundKey) && It.GetName() == ANSITEXTVIEW("Key"))
680     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.Key)
681     Обновляет FoundMask операцией |= с FoundKey
682     Операция — ++It
684   Если (!(FoundMask & FoundValue) && It.GetName() == ANSITEXTVIEW("Value"))
686     Вызывает LoadFromCompactBinary(It, Value, LoadAttachment)
687     Обновляет FoundMask операцией |= с FoundValue
688     Операция — ++It
690   Если (!(FoundMask & FoundPolicy) && It.GetName() == ANSITEXTVIEW("Policy"))
692     Вызывает LoadFromCompactBinary(It, OutRequest.Policy, ECachePolicy::Default)
693     Обновляет FoundMask операцией |= с FoundPolicy
694     Операция — ++It
696   Если (!(FoundMask & FoundUserData) && It.GetName() == ANSITEXTVIEW("UserData"))
698     Вызывает LoadFromCompactBinary(It, OutRequest.UserData, 0)
699     Обновляет FoundMask операцией |= с FoundUserData
700     Операция — ++It
702   Если (!(FoundMask & FoundStatus) && It.GetName() == ANSITEXTVIEW("Status"))
704     Вызывает LoadFromCompactBinary(It, Status, EStatus::Ok)
705     Обновляет FoundMask операцией |= с FoundStatus
706     Операция — ++It
708   Если (LastFoundMask == FoundMask)
710     Операция — ++It
714 Если (OutResponse)
716   Записывает в *OutResponse значение {OutRequest.Name, OutRequest.Key, Value, OutRequest.UserData, Status}
719 Возвращает bOk
```

<a id="sym-942637"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 724 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheGetChunkRequest & Request,const FCacheGetChunkResponse * Response,FSaveAttachmentFn SaveAttachment)
```

AST · строки 724–777

```
726 Вызывает check(!Response || Request.Key == Response->Key)
727 Вызывает check(!Response || Request.UserData == Response->UserData)
728 Вызывает Writer.BeginObject()
729 Если (!Request.Name.IsEmpty())
731   Операция — Writer << ANSITEXTVIEW("Name") << Request.Name
733 Операция — Writer << ANSITEXTVIEW("Key") << Request.Key
734 Если (Request.Id.IsValid())
736   Операция — Writer << ANSITEXTVIEW("Id") << Request.Id
738 Если (Request.RawOffset != 0)
740   Операция — Writer << ANSITEXTVIEW("RawOffset") << Request.RawOffset
742 Если (Request.RawSize != MAX_uint64)
744   Операция — Writer << ANSITEXTVIEW("RawSize") << Request.RawSize
746 Если (!Request.RawHash.IsZero())
748   Операция — Writer << ANSITEXTVIEW("RawHash") << Request.RawHash
750 Если (Response && !Response->RawHash.IsZero())
752   Операция — Writer << ANSITEXTVIEW("Value") << FValue(Response->RawHash, Response->RawSize)
753   Если (SaveAttachment && Response->RawData)
755     Объявляет — const FIoHash FragmentHash = FIoHash::HashBuffer(Response->RawData);
756     Объявляет — FCbAttachment Attachment(Response->RawData, FragmentHash);
757     Если (FragmentHash != Response->RawHash)
759       Вызывает Writer.AddAttachment(ANSITEXTVIEW("FragmentHash"), Attachment)
761     Вызывает SaveAttachment(MoveTemp(Attachment))
764 Если (Request.Policy != ECachePolicy::Default)
766   Операция — Writer << ANSITEXTVIEW("Policy") << Request.Policy
768 Если (Request.UserData != 0)
770   Операция — Writer << ANSITEXTVIEW("UserData") << Request.UserData
772 Если (Response && Response->Status != EStatus::Ok)
774   Операция — Writer << ANSITEXTVIEW("Status") << Response->Status
776 Вызывает Writer.EndObject()
```

<a id="sym-942638"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 779 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheGetChunkRequest & OutRequest,FCacheGetChunkResponse * OutResponse,FLoadAttachmentFn LoadAttachment)
```

AST · строки 779–912

```
781 Объявляет — bool bOk = Field.IsObject();
783 Объявляет — FValue Value;
784 Объявляет — FIoHash FragmentHash;
785 Объявляет — EStatus Status = EStatus::Ok;
787 Объявляет — constexpr static uint32 FoundName = 1 << 0;
788 Объявляет — constexpr static uint32 FoundKey = 1 << 1;
789 Объявляет — constexpr static uint32 FoundId = 1 << 2;
790 Объявляет — constexpr static uint32 FoundRawOffset = 1 << 3;
791 Объявляет — constexpr static uint32 FoundRawSize = 1 << 4;
792 Объявляет — constexpr static uint32 FoundRawHash = 1 << 5;
793 Объявляет — constexpr static uint32 FoundValue = 1 << 6;
794 Объявляет — constexpr static uint32 FoundFragmentHash = 1 << 7;
795 Объявляет — constexpr static uint32 FoundPolicy = 1 << 8;
796 Объявляет — constexpr static uint32 FoundUserData = 1 << 9;
797 Объявляет — constexpr static uint32 FoundStatus = 1 << 10;
799 Объявляет — uint32 FoundMask = 0;
800 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
802   Объявляет — const uint32 LastFoundMask = FoundMask;
803   Если (!(FoundMask & FoundName) && It.GetName() == ANSITEXTVIEW("Name"))
805     Вызывает LoadFromCompactBinary(It, OutRequest.Name)
806     Обновляет FoundMask операцией |= с FoundName
807     Операция — ++It
809   Если (!(FoundMask & FoundKey) && It.GetName() == ANSITEXTVIEW("Key"))
811     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.Key)
812     Обновляет FoundMask операцией |= с FoundKey
813     Операция — ++It
815   Если (!(FoundMask & FoundId) && It.GetName() == ANSITEXTVIEW("Id"))
817     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.Id)
818     Обновляет FoundMask операцией |= с FoundId
819     Операция — ++It
821   Если (!(FoundMask & FoundRawOffset) && It.GetName() == ANSITEXTVIEW("RawOffset"))
823     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.RawOffset, 0)
824     Обновляет FoundMask операцией |= с FoundRawOffset
825     Операция — ++It
827   Если (!(FoundMask & FoundRawSize) && It.GetName() == ANSITEXTVIEW("RawSize"))
829     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.RawSize, MAX_uint64)
830     Обновляет FoundMask операцией |= с FoundRawSize
831     Операция — ++It
833   Если (!(FoundMask & FoundRawHash) && It.GetName() == ANSITEXTVIEW("RawHash"))
835     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutRequest.RawHash)
836     Обновляет FoundMask операцией |= с FoundRawHash
837     Операция — ++It
839   Если (!(FoundMask & FoundValue) && It.GetName() == ANSITEXTVIEW("Value"))
841     Если (OutResponse)
843       Вызывает LoadFromCompactBinary(It, Value)
845     Обновляет FoundMask операцией |= с FoundValue
846     Операция — ++It
848   Если (!(FoundMask & FoundFragmentHash) && It.GetName() == ANSITEXTVIEW("FragmentHash"))
850     Если (OutResponse)
852       Вызывает LoadFromCompactBinary(It, FragmentHash)
854     Обновляет FoundMask операцией |= с FoundFragmentHash
855     Операция — ++It
857   Если (!(FoundMask & FoundPolicy) && It.GetName() == ANSITEXTVIEW("Policy"))
859     Вызывает LoadFromCompactBinary(It, OutRequest.Policy, ECachePolicy::Default)
860     Обновляет FoundMask операцией |= с FoundPolicy
861     Операция — ++It
863   Если (!(FoundMask & FoundUserData) && It.GetName() == ANSITEXTVIEW("UserData"))
865     Вызывает LoadFromCompactBinary(It, OutRequest.UserData, 0)
866     Обновляет FoundMask операцией |= с FoundUserData
867     Операция — ++It
869   Если (!(FoundMask & FoundStatus) && It.GetName() == ANSITEXTVIEW("Status"))
871     Если (OutResponse)
873       Вызывает LoadFromCompactBinary(It, Status, EStatus::Ok)
875     Обновляет FoundMask операцией |= с FoundStatus
876     Операция — ++It
878   Если (LastFoundMask == FoundMask)
880     Операция — ++It
884 Если (OutResponse)
886   Записывает в OutResponse->Name значение OutRequest.Name
887   Записывает в OutResponse->Key значение OutRequest.Key
888   Записывает в OutResponse->Id значение OutRequest.Id
889   Записывает в OutResponse->RawOffset значение OutRequest.RawOffset
890   Записывает в OutResponse->UserData значение OutRequest.UserData
891   Записывает в OutResponse->Status значение Status
892   Записывает в OutResponse->RawHash значение Value.GetRawHash()
893   Записывает в OutResponse->RawSize значение Value.GetRawSize()
894   Если (LoadAttachment && !OutResponse->RawHash.IsZero())
896     Объявляет — const FCbAttachment Attachment = LoadAttachment(!FragmentHash.IsZero() ? FragmentHash : OutResponse->RawHash);
897     Если (FSharedBuffer Data = Attachment.AsBinary())
899       Записывает в OutResponse->RawData значение MoveTemp(Data)
901     Иначе
901       Если (const FCompressedBuffer& CompressedData = Attachment.AsCompressedBinary())
903         Если (CompressedData.GetRawHash() == OutResponse->RawHash && CompressedData.GetRawSize() == OutResponse->RawSize)
905           Записывает в OutResponse->RawData значение CompressedData.Decompress()
911 Возвращает bOk
```

<a id="sym-942639"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 916 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheBucket Bucket)
```

Границы Ctags · строки 916–920

```
918 Вызывает Writer.AddString(Bucket.ToString())
919 Возвращает Writer
```

<a id="sym-942640"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 922 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheBucket & OutBucket)
```

AST · строки 922–931

```
924 Если (const FUtf8StringView Bucket = Field.AsString(); !Field.HasError() && FCacheBucket::IsValidName(Bucket))
926   Записывает в OutBucket значение FCacheBucket(Bucket)
927   Возвращает true
929 Вызывает OutBucket.Reset()
930 Возвращает false
```

<a id="sym-942641"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 933 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheKey & Key)
```

Границы Ctags · строки 933–940

```
935 Вызывает Writer.BeginObject()
936 Операция — Writer << ANSITEXTVIEW("Bucket") << Key.Bucket
937 Операция — Writer << ANSITEXTVIEW("Hash") << Key.Hash
938 Вызывает Writer.EndObject()
939 Возвращает Writer
```

<a id="sym-942642"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 942 · function

```
bool UE::DerivedData::LoadFromCompactBinary(const FCbFieldView Field,FCacheKey & OutKey)
```

AST · строки 942–972

```
944 Объявляет — bool bOk = Field.IsObject();
946 Объявляет — constexpr static uint32 FoundBucket = 1 << 0;
947 Объявляет — constexpr static uint32 FoundHash = 1 << 1;
949 Объявляет — uint32 FoundMask = 0;
950 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
952   Объявляет — const uint32 LastFoundMask = FoundMask;
953   Если (!(FoundMask & FoundBucket) && It.GetName() == ANSITEXTVIEW("Bucket"))
955     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutKey.Bucket)
956     Обновляет FoundMask операцией |= с FoundBucket
957     Операция — ++It
959   Если (!(FoundMask & FoundHash) && It.GetName() == ANSITEXTVIEW("Hash"))
961     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutKey.Hash)
962     Обновляет FoundMask операцией |= с FoundHash
963     Операция — ++It
965   Если (LastFoundMask == FoundMask)
967     Операция — ++It
971 Возвращает bOk
```

<a id="sym-942643"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 976 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const ECacheMethod Method)
```

Границы Ctags · строки 976–980

```
978 Вызывает Writer.AddString(WriteToUtf8String<16>(Method))
979 Возвращает Writer
```

<a id="sym-942644"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 982 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,ECacheMethod & OutMethod)
```

AST · строки 982–990

```
984 Если (TryLexFromString(OutMethod, Field.AsString()))
986   Возвращает true
988 Записывает в OutMethod значение {}
989 Возвращает false
```

<a id="sym-942645"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 994 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const ECachePolicy Policy)
```

Границы Ctags · строки 994–998

```
996 Вызывает Writer.AddString(WriteToUtf8String<64>(Policy))
997 Возвращает Writer
```

<a id="sym-942646"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1000 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,ECachePolicy & OutPolicy,const ECachePolicy Default)
```

AST · строки 1000–1008

```
1002 Если (TryLexFromString(OutPolicy, Field.AsString()))
1004   Возвращает true
1006 Записывает в OutPolicy значение Default
1007 Возвращает false
```

<a id="sym-942647"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1010 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheValuePolicy & Policy)
```

Границы Ctags · строки 1010–1017

```
1012 Вызывает Writer.BeginObject()
1013 Операция — Writer << ANSITEXTVIEW("Id") << Policy.Id
1014 Операция — Writer << ANSITEXTVIEW("Policy") << Policy.Policy
1015 Вызывает Writer.EndObject()
1016 Возвращает Writer
```

<a id="sym-942648"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1019 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheValuePolicy & OutPolicy)
```

AST · строки 1019–1049

```
1021 Объявляет — bool bOk = Field.IsObject();
1023 Объявляет — constexpr static uint32 FoundId = 1 << 0;
1024 Объявляет — constexpr static uint32 FoundPolicy = 1 << 1;
1026 Объявляет — uint32 FoundMask = 0;
1027 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
1029   Объявляет — const uint32 LastFoundMask = FoundMask;
1030   Если (!(FoundMask & FoundId) && It.GetName() == ANSITEXTVIEW("Id"))
1032     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutPolicy.Id)
1033     Обновляет FoundMask операцией |= с FoundId
1034     Операция — ++It
1036   Если (!(FoundMask & FoundPolicy) && It.GetName() == ANSITEXTVIEW("Policy"))
1038     Обновляет bOk операцией &= с LoadFromCompactBinary(It, OutPolicy.Policy, ECachePolicy::Default)
1039     Обновляет FoundMask операцией |= с FoundPolicy
1040     Операция — ++It
1042   Если (LastFoundMask == FoundMask)
1044     Операция — ++It
1048 Возвращает bOk
```

<a id="sym-942649"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1051 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FCacheRecordPolicy & Policy)
```

Границы Ctags · строки 1051–1066

```
1053 Вызывает Writer.BeginObject()
1054 Операция — Writer << ANSITEXTVIEW("BasePolicy") << Policy.GetBasePolicy()
1055 Если (!Policy.IsUniform())
1057   Вызывает Writer.BeginArray(ANSITEXTVIEW("ValuePolicies"))
1058   Перебор — for (const FCacheValuePolicy& Value : Policy.GetValuePolicies())
1060     Операция — Writer << Value
1062   Вызывает Writer.EndArray()
1064 Вызывает Writer.EndObject()
1065 Возвращает Writer
```

<a id="sym-942650"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1068 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FCacheRecordPolicy & OutPolicy)
```

AST · строки 1068–1093

```
1070 Объявляет — ECachePolicy BasePolicy;
1071 Если (!LoadFromCompactBinary(Field[ANSITEXTVIEW("BasePolicy")], BasePolicy, ECachePolicy::Default))
1073   Записывает в OutPolicy значение {}
1074   Возвращает false
1076 Объявляет — FCacheRecordPolicyBuilder Builder(BasePolicy);
1078 Перебор — for (FCbFieldView Value : Field[ANSITEXTVIEW("ValuePolicies")])
1080   Объявляет — FCacheValuePolicy ValuePolicy;
1081   Если (!LoadFromCompactBinary(Value, ValuePolicy) || ValuePolicy.Id.IsNull() || EnumHasAnyFlags(ValuePolicy.Policy, ~FCacheValuePolicy::PolicyMask))
1085     Записывает в OutPolicy значение {}
1086     Возвращает false
1088   Вызывает Builder.AddValuePolicy(ValuePolicy)
1091 Записывает в OutPolicy значение Builder.Build()
1092 Возвращает true
```

<a id="sym-942651"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1097 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FCacheRecord & Record,EMetaSaveFormat MetaFormat,FSaveAttachmentFn SaveAttachment)
```

AST · строки 1097–1112

```
1099 Операция — Writer << ANSITEXTVIEW("Key") << Record.GetKey()
1101 Вызывает SaveMetaToCompactBinary(Writer, Record.GetMeta(), MetaFormat, SaveAttachment)
1103 Если (const TConstArrayView<FValueWithId> Values = Record.GetValues(); !Values.IsEmpty())
1105   Вызывает Writer.BeginArray(ANSITEXTVIEW("Values"))
1106   Перебор — for (const FValueWithId& Value : Values)
1108     Вызывает SaveToCompactBinary(Writer, Value, SaveAttachment)
1110   Вызывает Writer.EndArray()
```

<a id="sym-942652"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1114 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FOptionalCacheRecord & OutRecord,FLoadAttachmentFn LoadAttachment)
```

AST · строки 1114–1146

```
1116 Объявляет — FCacheKey Key;
1117 Объявляет — FCbObject Meta;
1118 Объявляет — TArray<FValueWithId> Values;
1120 Если (!LoadFromCompactBinary(Field[ANSITEXTVIEW("Key")], Key))
1122   Возвращает false
1125 Если (FCbValue MetaValue = Field[ANSITEXTVIEW("Meta")])
1127   Вызывает LoadMetaFromObject(MetaValue, Meta)
1129 Иначе
1129   Если (LoadAttachment)
1131     Объявляет — FCbValue MetaHashValue = Field[ANSITEXTVIEW("MetaHash")];
1132     Объявляет — FCbValue MetaSizeValue = Field[ANSITEXTVIEW("MetaSize")];
1133     Если (MetaHashValue && MetaSizeValue)
1135       Вызывает LoadMetaFromHashAndSize(MetaHashValue, MetaSizeValue, Meta, LoadAttachment)
1139 Если (!LoadValuesFromCompactBinary(Field[ANSITEXTVIEW("Values")].AsArrayView(), Values, LoadAttachment))
1141   Возвращает false
1144 Записывает в OutRecord значение FCacheRecord::CreateByMove(Key, MoveTemp(Meta), MoveTemp(Values))
1145 Возвращает true
```

<a id="sym-942653"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1150 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const EPriority Priority)
```

Границы Ctags · строки 1150–1154

```
1152 Вызывает Writer.AddString(WriteToUtf8String<16>(Priority))
1153 Возвращает Writer
```

<a id="sym-942654"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1156 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,EPriority & OutPriority,const EPriority Default)
```

AST · строки 1156–1164

```
1158 Если (TryLexFromString(OutPriority, Field.AsString()))
1160   Возвращает true
1162 Записывает в OutPriority значение Default
1163 Возвращает false
```

<a id="sym-942655"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1166 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const EStatus Status)
```

Границы Ctags · строки 1166–1170

```
1168 Вызывает Writer.AddString(WriteToUtf8String<16>(Status))
1169 Возвращает Writer
```

<a id="sym-942656"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1172 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,EStatus & OutStatus,const EStatus Default)
```

AST · строки 1172–1180

```
1174 Если (TryLexFromString(OutStatus, Field.AsString()))
1176   Возвращает true
1178 Записывает в OutStatus значение Default
1179 Возвращает false
```

<a id="sym-942657"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1184 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FValue & Value)
```

Границы Ctags · строки 1184–1188

```
1186 Вызывает SaveToCompactBinary(Writer, Value)
1187 Возвращает Writer
```

<a id="sym-942658"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1190 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FValue & Value,FSaveAttachmentFn SaveAttachment)
```

AST · строки 1190–1200

```
1192 Если (SaveAttachment && Value.GetData())
1194   Вызывает SaveAttachment(FCbAttachment(Value.GetData()))
1196 Вызывает Writer.BeginObject()
1197 Вызывает Writer.AddBinaryAttachment(ANSITEXTVIEW("RawHash"), Value.GetRawHash())
1198 Вызывает Writer.AddInteger(ANSITEXTVIEW("RawSize"), Value.GetRawSize())
1199 Вызывает Writer.EndObject()
```

<a id="sym-942659"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1202 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FValue & OutValue,FLoadAttachmentFn LoadAttachment)
```

AST · строки 1202–1247

```
1204 Объявляет — bool bOk = Field.IsObject();
1206 Объявляет — FIoHash RawHash;
1207 Объявляет — uint64 RawSize = 0;
1209 Объявляет — constexpr static uint32 FoundRawHash = 1 << 0;
1210 Объявляет — constexpr static uint32 FoundRawSize = 1 << 1;
1212 Объявляет — uint32 FoundMask = 0;
1213 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
1215   Объявляет — const uint32 LastFoundMask = FoundMask;
1216   Если (!(FoundMask & FoundRawHash) && It.GetName() == ANSITEXTVIEW("RawHash"))
1218     Обновляет bOk операцией &= с LoadFromCompactBinary(It, RawHash)
1219     Обновляет FoundMask операцией |= с FoundRawHash
1220     Операция — ++It
1222   Если (!(FoundMask & FoundRawSize) && It.GetName() == ANSITEXTVIEW("RawSize"))
1224     Обновляет bOk операцией &= с LoadFromCompactBinary(It, RawSize)
1225     Обновляет FoundMask операцией |= с FoundRawSize
1226     Операция — ++It
1228   Если (LastFoundMask == FoundMask)
1230     Операция — ++It
1234 Если (bOk && LoadAttachment)
1236   Объявляет — const FCbAttachment Attachment = LoadAttachment(RawHash);
1237   Объявляет — const FCompressedBuffer& Compressed = Attachment.AsCompressedBinary();
1238   Если (Compressed.GetRawHash() == RawHash && Compressed.GetRawSize() == RawSize)
1240     Записывает в OutValue значение FValue(Compressed)
1241     Возвращает bOk
1245 Записывает в OutValue значение FValue(RawHash, RawSize)
1246 Возвращает bOk
```

<a id="sym-942660"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1249 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FValueWithId & Value)
```

Границы Ctags · строки 1249–1253

```
1251 Вызывает SaveToCompactBinary(Writer, Value)
1252 Возвращает Writer
```

<a id="sym-942661"></a>

## UE::DerivedData::SaveToCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1255 · function

```
void UE::DerivedData::SaveToCompactBinary(FCbWriter & Writer,const FValueWithId & Value,FSaveAttachmentFn SaveAttachment)
```

AST · строки 1255–1266

```
1257 Если (SaveAttachment && Value.GetData())
1259   Вызывает SaveAttachment(FCbAttachment(Value.GetData()))
1261 Вызывает Writer.BeginObject()
1262 Вызывает Writer.AddObjectId(ANSITEXTVIEW("Id"), Value.GetId())
1263 Вызывает Writer.AddBinaryAttachment(ANSITEXTVIEW("RawHash"), Value.GetRawHash())
1264 Вызывает Writer.AddInteger(ANSITEXTVIEW("RawSize"), Value.GetRawSize())
1265 Вызывает Writer.EndObject()
```

<a id="sym-942662"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1268 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FValueWithId & OutValue,FLoadAttachmentFn LoadAttachment)
```

AST · строки 1268–1327

```
1270 Объявляет — bool bOk = Field.IsObject();
1272 Объявляет — FValueId Id;
1273 Объявляет — FIoHash RawHash;
1274 Объявляет — uint64 RawSize = 0;
1276 Объявляет — constexpr static uint32 FoundId = 1 << 0;
1277 Объявляет — constexpr static uint32 FoundRawHash = 1 << 1;
1278 Объявляет — constexpr static uint32 FoundRawSize = 1 << 2;
1280 Объявляет — uint32 FoundMask = 0;
1281 Цикл — for (FCbFieldViewIterator It = Field.CreateViewIterator(); It;)
1283   Объявляет — const uint32 LastFoundMask = FoundMask;
1284   Если (!(FoundMask & FoundId) && It.GetName() == ANSITEXTVIEW("Id"))
1286     Обновляет bOk операцией &= с LoadFromCompactBinary(It, Id)
1287     Обновляет FoundMask операцией |= с FoundId
1288     Операция — ++It
1290   Если (!(FoundMask & FoundRawHash) && It.GetName() == ANSITEXTVIEW("RawHash"))
1292     Обновляет bOk операцией &= с LoadFromCompactBinary(It, RawHash)
1293     Обновляет FoundMask операцией |= с FoundRawHash
1294     Операция — ++It
1296   Если (!(FoundMask & FoundRawSize) && It.GetName() == ANSITEXTVIEW("RawSize"))
1298     Обновляет bOk операцией &= с LoadFromCompactBinary(It, RawSize)
1299     Обновляет FoundMask операцией |= с FoundRawSize
1300     Операция — ++It
1302   Если (LastFoundMask == FoundMask)
1304     Операция — ++It
1308 Если (Id.IsNull())
1311   Возвращает false
1314 Если (bOk && LoadAttachment)
1316   Объявляет — const FCbAttachment Attachment = LoadAttachment(RawHash);
1317   Объявляет — const FCompressedBuffer& Compressed = Attachment.AsCompressedBinary();
1318   Если (Compressed.GetRawHash() == RawHash && Compressed.GetRawSize() == RawSize)
1320     Записывает в OutValue значение FValueWithId(Id, Compressed)
1321     Возвращает bOk
1325 Записывает в OutValue значение FValueWithId(Id, RawHash, RawSize)
1326 Возвращает bOk
```

<a id="sym-942663"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1331 · function

```
FCbWriter & UE::DerivedData::operator <<(FCbWriter & Writer,const FValueId & Id)
```

Границы Ctags · строки 1331–1335

```
1333 Вызывает Writer.AddObjectId(Id)
1334 Возвращает Writer
```

<a id="sym-942664"></a>

## UE::DerivedData::LoadFromCompactBinary

Source/Developer/DerivedDataCache/Private/DerivedDataSerialization.cpp, строка 1337 · function

```
bool UE::DerivedData::LoadFromCompactBinary(FCbFieldView Field,FValueId & OutId)
```

AST · строки 1337–1346

```
1339 Если (const FCbObjectId ObjectId = Field.AsObjectId(); !Field.HasError())
1341   Записывает в OutId значение ObjectId
1342   Возвращает true
1344 Вызывает OutId.Reset()
1345 Возвращает false
```

<a id="sym-942665"></a>

## UE::DerivedData::FThreadPoolTaskRequest::FThreadPoolTaskRequest

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 20 · prototype

```
UE::DerivedData::FThreadPoolTaskRequest::FThreadPoolTaskRequest(uint64 MemoryEstimate,const TCHAR * DebugName,IRequestOwner & Owner,FQueuedThreadPool & ThreadPool,TUniqueFunction<void ()> && TaskBody)
```

[Разбор связанной реализации](symbols-0943.md#sym-942678)

<a id="sym-942666"></a>

## UE::DerivedData::FThreadPoolTaskRequest::~FThreadPoolTaskRequest

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 26 · prototype

```
UE::DerivedData::FThreadPoolTaskRequest::~FThreadPoolTaskRequest()
```

[Разбор связанной реализации](symbols-0943.md#sym-942679)

<a id="sym-942667"></a>

## UE::DerivedData::FThreadPoolTaskRequest::TryEnd

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 29 · prototype

```
TRefCountPtr<IRequest> UE::DerivedData::FThreadPoolTaskRequest::TryEnd()
```

[Разбор связанной реализации](symbols-0943.md#sym-942680)

<a id="sym-942668"></a>

## UE::DerivedData::FThreadPoolTaskRequest::Execute

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 30 · prototype

```
void UE::DerivedData::FThreadPoolTaskRequest::Execute()
```

[Разбор связанной реализации](symbols-0943.md#sym-942682)

<a id="sym-942669"></a>

## UE::DerivedData::FThreadPoolTaskRequest::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 32 · prototype

```
void UE::DerivedData::FThreadPoolTaskRequest::SetPriority(EPriority Priority)
```

[Разбор связанной реализации](symbols-0943.md#sym-942683)

<a id="sym-942670"></a>

## UE::DerivedData::FThreadPoolTaskRequest::Cancel

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 33 · function

```
void UE::DerivedData::FThreadPoolTaskRequest::Cancel()
```

Передаёт управление Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает Wait()
```

<a id="sym-942671"></a>

## UE::DerivedData::FThreadPoolTaskRequest::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 34 · prototype

```
void UE::DerivedData::FThreadPoolTaskRequest::Wait()
```

[Разбор связанной реализации](symbols-0943.md#sym-942684)

<a id="sym-942672"></a>

## UE::DerivedData::FThreadPoolTaskRequest::DoThreadedWork

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 36 · function

```
void UE::DerivedData::FThreadPoolTaskRequest::DoThreadedWork()
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает Execute()
```

<a id="sym-942673"></a>

## UE::DerivedData::FThreadPoolTaskRequest::Abandon

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 37 · function

```
void UE::DerivedData::FThreadPoolTaskRequest::Abandon()
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает Execute()
```

<a id="sym-942674"></a>

## UE::DerivedData::FThreadPoolTaskRequest::GetQueuedWorkFlags

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 38 · function

```
EQueuedWorkFlags UE::DerivedData::FThreadPoolTaskRequest::GetQueuedWorkFlags() const
```

AST · строки 38–41

```
40 Возвращает EQueuedWorkFlags::DoNotRunInsideBusyWait
```

<a id="sym-942675"></a>

## UE::DerivedData::FThreadPoolTaskRequest::GetRequiredMemory

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 43 · function

```
int64 UE::DerivedData::FThreadPoolTaskRequest::GetRequiredMemory() const
```

Возвращает результат int64 с аргументами MemoryEstimate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает int64(MemoryEstimate)
```

<a id="sym-942676"></a>

## UE::DerivedData::FThreadPoolTaskRequest::GetDebugName

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 48 · function

```
const TCHAR * UE::DerivedData::FThreadPoolTaskRequest::GetDebugName() const
```

AST · строки 48–51

```
50 Возвращает DebugName
```

<a id="sym-942677"></a>

## UE::DerivedData::FThreadPoolTaskRequest::GetStatId

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 53 · function

```
TStatId UE::DerivedData::FThreadPoolTaskRequest::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FThreadPoolTaskRequest, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FThreadPoolTaskRequest, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-942678"></a>

## UE::DerivedData::FThreadPoolTaskRequest::FThreadPoolTaskRequest

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 68 · function

```
UE::DerivedData::FThreadPoolTaskRequest::FThreadPoolTaskRequest(const uint64 InMemoryEstimate,const TCHAR * InDebugName,IRequestOwner & InOwner,FQueuedThreadPool & InThreadPool,TUniqueFunction<void ()> && InTaskBody)
```

AST · строки 68–85

```
74 Инициализирует — : MemoryEstimate(InMemoryEstimate) , DebugName(InDebugName) , Owner(InOwner) , ThreadPool(InThreadPool) , TaskBody(MoveTemp(InTaskBody))
80 Вызывает check(MemoryEstimate <= MAX_int64)
81 Вызывает CaptureInheritedContext()
82 Вызывает AddRef()
83 Вызывает Owner.Begin(this)
84 Вызывает ThreadPool.AddQueuedWork(this, ConvertToQueuedWorkPriority(Owner.GetPriority()))
```

<a id="sym-942679"></a>

## UE::DerivedData::FThreadPoolTaskRequest::~FThreadPoolTaskRequest

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 87 · function

```
UE::DerivedData::FThreadPoolTaskRequest::~FThreadPoolTaskRequest()
```

AST · строки 87–90

```
89 Вызывает check(bClaimed.load(std::memory_order_relaxed))
```

<a id="sym-942680"></a>

## UE::DerivedData::FThreadPoolTaskRequest::TryEnd

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 92 · function

```
TRefCountPtr<IRequest> UE::DerivedData::FThreadPoolTaskRequest::TryEnd()
```

AST · строки 92–101

```
94 Возвращает bClaimed.exchange(true) ? nullptr : Owner.End(this, [this] { FInheritedContextScope InheritedContextScope = RestoreInheritedContext(); FScopeCycleCounter Scope(GetStatId(), /*bAlways*/ true); TaskBody(); Event.Notify(); })
```

<a id="sym-942681"></a>

## UE::DerivedData::FThreadPoolTaskRequest::TryEnd::__anon1cfe07770102

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 95 · function

```
UE::DerivedData::FThreadPoolTaskRequest::TryEnd::__anon1cfe07770102
```

Лямбда AST · строки 95–100

```
94 Захват лямбды — [this]
96 Объявляет — FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
97 Объявляет — FScopeCycleCounter Scope(GetStatId(), /*bAlways*/ true);
98 Вызывает TaskBody()
99 Вызывает Event.Notify()
```

<a id="sym-942682"></a>

## UE::DerivedData::FThreadPoolTaskRequest::Execute

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 103 · function

```
void UE::DerivedData::FThreadPoolTaskRequest::Execute()
```

AST · строки 103–108

```
105 Вызывает TryEnd()
106 Вызывает Release()
```

<a id="sym-942683"></a>

## UE::DerivedData::FThreadPoolTaskRequest::SetPriority

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 110 · function

```
void UE::DerivedData::FThreadPoolTaskRequest::SetPriority(EPriority Priority)
```

AST · строки 110–116

```
112 Если (ThreadPool.RetractQueuedWork(this))
114   Вызывает ThreadPool.AddQueuedWork(this, ConvertToQueuedWorkPriority(Priority))
```

<a id="sym-942684"></a>

## UE::DerivedData::FThreadPoolTaskRequest::Wait

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 118 · function

```
void UE::DerivedData::FThreadPoolTaskRequest::Wait()
```

AST · строки 118–132

```
120 Если (TRefCountPtr<IRequest> Self = TryEnd())
122   Если (ThreadPool.RetractQueuedWork(this))
124     Вызывает Release()
127 Иначе
129   Объявляет — FScopeCycleCounter Scope(GetStatId());
130   Вызывает Event.Wait()
```

<a id="sym-942685"></a>

## UE::DerivedData::LaunchTaskInThreadPool

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 134 · function

```
void UE::DerivedData::LaunchTaskInThreadPool(uint64 MemoryEstimate,const TCHAR * DebugName,IRequestOwner & Owner,FQueuedThreadPool * ThreadPool,TUniqueFunction<void ()> && TaskBody)
```

AST · строки 134–150

```
141 Если (ThreadPool)
144   Операция — new FThreadPoolTaskRequest(MemoryEstimate, DebugName, Owner, *ThreadPool, MoveTemp(TaskBody))
146 Иначе
148   Вызывает TaskBody()
```

<a id="sym-942686"></a>

## UE::DerivedData::LaunchTaskInThreadPool

Source/Developer/DerivedDataCache/Private/DerivedDataThreadPoolTask.cpp, строка 152 · function

```
void UE::DerivedData::LaunchTaskInThreadPool(IRequestOwner & Owner,FQueuedThreadPool * ThreadPool,TUniqueFunction<void ()> && TaskBody)
```

AST · строки 152–158

```
157 Вызывает LaunchTaskInThreadPool(0, TEXT("LaunchTaskInThreadPool"), Owner, ThreadPool, MoveTemp(TaskBody))
```

<a id="sym-942687"></a>

## UE::DerivedData::FValue::Compress

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 18 · function

```
FValue UE::DerivedData::FValue::Compress(const FCompositeBuffer & Buffer,const uint64 BlockSize)
```

AST · строки 18–21

```
20 Возвращает FValue(FCompressedBuffer::Compress(Buffer, GDefaultCompressor, GDefaultCompressionLevel, BlockSize))
```

<a id="sym-942688"></a>

## UE::DerivedData::FValue::Compress

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 23 · function

```
FValue UE::DerivedData::FValue::Compress(const FSharedBuffer & Buffer,const uint64 BlockSize)
```

AST · строки 23–26

```
25 Возвращает FValue(FCompressedBuffer::Compress(Buffer, GDefaultCompressor, GDefaultCompressionLevel, BlockSize))
```

<a id="sym-942689"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 28 · function

```
UE::DerivedData::FValueId::FValueId(const FMemoryView Id)
```

AST с фрагментами · строки 28–33

```
30 Вызывает checkf(Id.GetSize() == sizeof(ByteArray), TEXT("FValueId cannot be constructed from a view of %" UINT64_FMT " bytes."), Id.GetSize())
32 Вызывает FMemory::Memcpy(Bytes, Id.GetData(), sizeof(ByteArray))
```

<a id="sym-942690"></a>

## UE::DerivedData::FValueId::FValueId

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 35 · function

```
UE::DerivedData::FValueId::FValueId(const FCbObjectId & Id)
```

AST · строки 35–38

```
36 Инициализирует — : FValueId(ImplicitConv<const ByteArray&>(Id))
37 Пустое тело функции.
```

<a id="sym-942691"></a>

## UE::DerivedData::FValueId::operator FCbObjectId

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 40 · function

```
UE::DerivedData::FValueId::operator FCbObjectId() const
```

Границы Ctags · строки 40–43

```
42 Возвращает FCbObjectId(GetBytes())
```

<a id="sym-942692"></a>

## UE::DerivedData::FValueId::FromHash

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 45 · function

```
FValueId UE::DerivedData::FValueId::FromHash(const FIoHash & Hash)
```

AST · строки 45–49

```
47 Вызывает checkf(!Hash.IsZero(), TEXT("FValueId requires a non-zero hash."))
48 Возвращает FValueId(MakeMemoryView(Hash.GetBytes()).Left(sizeof(ByteArray)))
```

<a id="sym-942693"></a>

## UE::DerivedData::FValueId::FromName

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 51 · function

```
FValueId UE::DerivedData::FValueId::FromName(const FUtf8StringView Name)
```

AST · строки 51–57

```
53 Вызывает checkf(!Name.IsEmpty(), TEXT("FValueId requires a non-empty name."))
54 Объявляет — uint8 HashBytes[16];
55 Вызывает FXxHash128::HashBuffer(Name.GetData(), Name.Len()).ToByteArray(HashBytes)
56 Возвращает FValueId(MakeMemoryView(HashBytes, sizeof(ByteArray)))
```

<a id="sym-942694"></a>

## UE::DerivedData::FValueId::FromName

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 59 · function

```
FValueId UE::DerivedData::FValueId::FromName(const FWideStringView Name)
```

AST · строки 59–62

```
61 Возвращает FValueId::FromName(FTCHARToUTF8(Name))
```

<a id="sym-942695"></a>

## UE::DerivedData::FValueId::MakeIndexed

Source/Developer/DerivedDataCache/Private/DerivedDataValue.cpp, строка 64 · function

```
FValueId UE::DerivedData::FValueId::MakeIndexed(int32 Index) const
```

AST · строки 64–73

```
66 Объявляет — alignas(int32) ByteArray IndexedBytes;
68 Объявляет — FMemoryView Prefix = MakeMemoryView(Bytes).Left(sizeof(ByteArray) - sizeof(int32));
69 Объявляет — FMutableMemoryView IndexView = MakeMemoryView(IndexedBytes).CopyFrom(Prefix);
71 Записывает в *(int32*)IndexView.GetData() значение NETWORK_ORDER32(Index)
72 Возвращает FValueId(IndexedBytes)
```

<a id="sym-942696"></a>

## UE::DerivedData::BuildPathForCachePackage

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 91 · function

```
void UE::DerivedData::BuildPathForCachePackage(const FCacheKey & CacheKey,FStringBuilderBase & Path)
```

AST · строки 91–97

```
93 Объявляет — const FIoHash::ByteArray& Bytes = CacheKey.Hash.GetBytes();
94 Вызывает Path.Appendf(TEXT("%s/%hs/%02x/%02x/"), GBucketsDirectoryName, CacheKey.Bucket.ToCString(), Bytes[0], Bytes[1])
95 Вызывает UE::String::BytesToHexLower(MakeArrayView(Bytes).RightChop(2), Path)
96 Операция — Path << TEXTVIEW(".udd")
```

<a id="sym-942697"></a>

## UE::DerivedData::BuildPathForCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 99 · function

```
void UE::DerivedData::BuildPathForCacheContent(const FIoHash & RawHash,FStringBuilderBase & Path)
```

AST · строки 99–105

```
101 Объявляет — const FIoHash::ByteArray& Bytes = RawHash.GetBytes();
102 Вызывает Path.Appendf(TEXT("%s/%02x/%02x/"), GContentDirectoryName, Bytes[0], Bytes[1])
103 Вызывает UE::String::BytesToHexLower(MakeArrayView(Bytes).RightChop(2), Path)
104 Операция — Path << TEXTVIEW(".udd")
```

<a id="sym-942698"></a>

## UE::DerivedData::RandFromGuid

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 109 · function

```
uint64 UE::DerivedData::RandFromGuid()
```

AST · строки 109–113

```
111 Объявляет — const FGuid Guid = FGuid::NewGuid();
112 Возвращает FXxHash64::HashBuffer(&Guid, sizeof(FGuid)).Hash
```

<a id="sym-942699"></a>

## UE::DerivedData::TLinearCongruentialGenerator::TLinearCongruentialGenerator

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 123 · function

```
UE::DerivedData::TLinearCongruentialGenerator::TLinearCongruentialGenerator(T InMultiplier,T InIncrement)
```

AST · строки 123–127

```
124 Инициализирует — : Multiplier(InMultiplier) , Increment(InIncrement)
126 Пустое тело функции.
```

<a id="sym-942700"></a>

## UE::DerivedData::TLinearCongruentialGenerator::GetNext

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 129 · function

```
T UE::DerivedData::TLinearCongruentialGenerator::GetNext(T & Value)
```

AST · строки 129–133

```
131 Записывает в Value значение (Value * Multiplier + Increment) & (Modulus - 1)
132 Возвращает Value
```

<a id="sym-942701"></a>

## UE::DerivedData::FRandomStream::FRandomStream

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 143 · function

```
UE::DerivedData::FRandomStream::FRandomStream(const uint32 Seed)
```

AST · строки 143–147

```
144 Инициализирует — : Random(1103515245, 12345) // From ANSI C , Value(Seed)
146 Пустое тело функции.
```

<a id="sym-942702"></a>

## UE::DerivedData::FRandomStream::GetRandRange

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 150 · function

```
uint32 UE::DerivedData::FRandomStream::GetRandRange(const uint32 Min,const uint32 Max)
```

AST · строки 150–153

```
152 Возвращает Min + uint32((uint64(Max - Min) * Random.GetNext(Value)) >> 32)
```

<a id="sym-942703"></a>

## UE::DerivedData::TRandomOrder::TRandomOrder

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 167 · function

```
UE::DerivedData::TRandomOrder::TRandomOrder(FRandomStream & Stream)
```

AST · строки 167–172

```
168 Инициализирует — : Random(Stream.GetRandRange(0, Modulus / 16) * 8 + 5, 12345) , First(Stream.GetRandRange(0, Count)) , Value(First)
171 Пустое тело функции.
```

<a id="sym-942704"></a>

## UE::DerivedData::TRandomOrder::GetFirst

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 174 · function

```
uint32 UE::DerivedData::TRandomOrder::GetFirst() const
```

AST · строки 174–177

```
176 Возвращает First
```

<a id="sym-942705"></a>

## UE::DerivedData::TRandomOrder::GetNext

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 179 · function

```
uint32 UE::DerivedData::TRandomOrder::GetNext()
```

AST · строки 179–195

```
181 Если (Count < Modulus)
183   Цикл — for (;;)
185     Если (const uint32 Next = Random.GetNext(Value); Next < Count)
187       Возвращает Next
191 Иначе
193   Возвращает Random.GetNext(Value)
```

<a id="sym-942706"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::FFileSystemCacheStoreMaintainer

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 222 · prototype

```
UE::DerivedData::FFileSystemCacheStoreMaintainer::FFileSystemCacheStoreMaintainer(const FFileSystemCacheStoreMaintainerParams & Params,FStringView CachePath,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942730)

<a id="sym-942707"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::~FFileSystemCacheStoreMaintainer

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 226 · prototype

```
UE::DerivedData::FFileSystemCacheStoreMaintainer::~FFileSystemCacheStoreMaintainer()
```

[Разбор связанной реализации](symbols-0943.md#sym-942731)

<a id="sym-942708"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::IsIdle

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 228 · function

```
bool UE::DerivedData::FFileSystemCacheStoreMaintainer::IsIdle() const
```

AST · строки 228–228

```
228 Возвращает bIdle
```

<a id="sym-942709"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::WaitForIdle

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 229 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::WaitForIdle() const
```

Передаёт управление IdleEvent.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–229

```
229 Вызывает IdleEvent.Wait()
```

<a id="sym-942710"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::BoostPriority

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 230 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::BoostPriority()
```

[Разбор связанной реализации](symbols-0943.md#sym-942732)

<a id="sym-942711"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::Tick

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 233 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::Tick()
```

[Разбор связанной реализации](symbols-0943.md#sym-942733)

<a id="sym-942712"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::Loop

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 234 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::Loop()
```

[Разбор связанной реализации](symbols-0943.md#sym-942734)

<a id="sym-942713"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::Scan

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 235 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::Scan()
```

[Разбор связанной реализации](symbols-0943.md#sym-942735)

<a id="sym-942714"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateContentRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 237 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateContentRoot()
```

[Разбор связанной реализации](symbols-0943.md#sym-942736)

<a id="sym-942715"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateBucketRoots

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 238 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateBucketRoots()
```

[Разбор связанной реализации](symbols-0943.md#sym-942737)

<a id="sym-942716"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 239 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashRoot(uint32 RootIndex)
```

[Разбор связанной реализации](symbols-0943.md#sym-942739)

<a id="sym-942717"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 240 · prototype

```
TStaticBitArray<256> UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashDirectory(FStringBuilderBase & BasePath)
```

[Разбор связанной реализации](symbols-0943.md#sym-942740)

<a id="sym-942718"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 242 · prototype

```
TStaticBitArray<10> UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyDirectory(FStringBuilderBase & BasePath)
```

[Разбор связанной реализации](symbols-0943.md#sym-942742)

<a id="sym-942719"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateLegacyRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 243 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateLegacyRoot()
```

[Разбор связанной реализации](symbols-0943.md#sym-942744)

<a id="sym-942720"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 244 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyRoot()
```

[Разбор связанной реализации](symbols-0943.md#sym-942745)

<a id="sym-942721"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ResetRoots

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 246 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ResetRoots()
```

[Разбор связанной реализации](symbols-0943.md#sym-942746)

<a id="sym-942722"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 248 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessDirectory(const TCHAR * Path)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 531](symbols-0943.md#sym-942739) · [строка 641](symbols-0943.md#sym-942745)

<a id="sym-942723"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessFile

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 249 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessFile(const TCHAR * Path,const FFileStatData & Stat,bool & bOutDeletedFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-942724"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessWait

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 250 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessWait()
```

[Разбор связанной реализации](symbols-0943.md#sym-942750)

<a id="sym-942725"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::DeleteDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 252 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::DeleteDirectory(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942751)

<a id="sym-942726"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::FRoot::FRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 296 · function

```
UE::DerivedData::FFileSystemCacheStoreMaintainer::FRoot::FRoot(const FStringView RootPath,FRandomStream & Stream)
```

AST · строки 296–300

```
297 Инициализирует — : Order(Stream)
299 Вызывает Path.Append(RootPath)
```

<a id="sym-942727"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::FLegacyRoot::FLegacyRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 318 · function

```
UE::DerivedData::FFileSystemCacheStoreMaintainer::FLegacyRoot::FLegacyRoot(FRandomStream & Stream)
```

AST · строки 318–321

```
319 Инициализирует — : Order(Stream)
320 Пустое тело функции.
```

<a id="sym-942728"></a>

## UE::DerivedData::__anon9540911b0102

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 348 · function

```
UE::DerivedData::__anon9540911b0102
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [this]
348 Вызывает Loop()
```

<a id="sym-942729"></a>

## UE::DerivedData::__anon9540911b0202

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 349 · function

```
UE::DerivedData::__anon9540911b0202
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — [this]
349 Вызывает Tick()
```

<a id="sym-942730"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::FFileSystemCacheStoreMaintainer

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 337 · function

```
UE::DerivedData::FFileSystemCacheStoreMaintainer::FFileSystemCacheStoreMaintainer(const FFileSystemCacheStoreMaintainerParams & InParams,const FStringView InCachePath,ICacheStoreOwner & InOwner)
```

AST · строки 337–354

```
341 Инициализирует — : StoreOwner(InOwner) , Params(InParams) , CachePath(InCachePath) , bExitAfterScan(Params.ScanFrequency.GetTotalDays() > MaxScanFrequencyDays) , WaitEvent(EEventMode::AutoReset) , Thread( TEXT("FileSystemCacheStoreMaintainer"), [this] { Loop(); }, [this] { Tick(); }, /*StackSize*/ 32 * 1024, TPri_BelowNormal)
353 Вызывает StoreOwner.AddMaintainer(this)
```

<a id="sym-942731"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::~FFileSystemCacheStoreMaintainer

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 356 · function

```
UE::DerivedData::FFileSystemCacheStoreMaintainer::~FFileSystemCacheStoreMaintainer()
```

AST · строки 356–362

```
358 Записывает в bExit значение true
359 Вызывает StoreOwner.RemoveMaintainer(this)
360 Вызывает WaitEvent->Trigger()
361 Вызывает Thread.Join()
```

<a id="sym-942732"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::BoostPriority

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 364 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::BoostPriority()
```

AST · строки 364–368

```
366 Записывает в bIgnoreScanRate значение true
367 Вызывает WaitEvent->Trigger()
```

<a id="sym-942733"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::Tick

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 370 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::Tick()
```

AST · строки 370–380

```
373 Если (bIgnoreScanRate)
375   Записывает в bExitAfterScan значение true
376   Вызывает Loop()
378 Записывает в bIdle значение true
379 Вызывает IdleEvent.Notify()
```

<a id="sym-942734"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::Loop

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 382 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::Loop()
```

AST с фрагментами · строки 382–425

```
384 Вызывает WaitEvent->Wait(Params.TimeToWaitAfterInit, /*bIgnoreThreadIdleStats*/ true)
386 Цикл с условием — while (!bExit)
388   Объявляет — const FDateTime ScanStart = FDateTime::Now();
389   Записывает в FileCount значение 0
390   Записывает в FolderCount значение 0
391   Записывает в DeleteFileCount значение 0
392   Записывает в DeleteFolderCount значение 0
393   Записывает в DeleteSize значение 0
394   Записывает в ScannedSize значение 0
395   Вызывает IdleEvent.Reset()
396   Записывает в bIdle значение false
397   Вызывает Scan()
398   Записывает в bIdle значение true
399   Вызывает IdleEvent.Notify()
400   Записывает в bIgnoreScanRate значение false
401   Объявляет — const FDateTime ScanEnd = FDateTime::Now();
403   Вызывает UE_LOG(LogDerivedDataCache, Log, TEXT("%s: Maintenance finished in %s and deleted %u files with total size %" UINT64_FMT " MiB " "and %u empty folders. Scanned %u files in %u folders with total size %" UINT64_FMT " MiB."), *CachePath, *(ScanEnd - ScanStart).ToString(), DeleteFileCount, DeleteSize / 1024 / 1024, DeleteFolderCount, FileCount, FolderCount, ScannedSize / 1024 / 1024)
409   Если (bExit || bExitAfterScan)
411     Выходит из ближайшего цикла или switch — break;
414   Объявляет — const FDateTime ScanTime = ScanStart + Params.ScanFrequency;
415   Вызывает UE_CLOG(ScanEnd < ScanTime, LogDerivedDataCache, Verbose, TEXT("%s: Maintenance is paused until the next scan at %s."), *CachePath, *ScanTime.ToString())
417   Цикл — for (FDateTime Now = ScanEnd; !bExit && Now < ScanTime; Now = FDateTime::Now())
419     Вызывает WaitEvent->Wait(ScanTime - Now, /*bIgnoreThreadIdleStats*/ true)
423 Записывает в bIdle значение true
424 Вызывает IdleEvent.Notify()
```

<a id="sym-942735"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::Scan

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 427 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::Scan()
```

AST · строки 427–452

```
429 Вызывает CreateContentRoot()
430 Вызывает CreateBucketRoots()
431 Вызывает CreateLegacyRoot()
433 Цикл с условием — while (!bExit)
435   Объявляет — const uint32 RootCount = uint32(Roots.Num());
436   Объявляет — const uint32 TotalRootCount = uint32(RootCount + LegacyRoot.IsValid());
437   Если (TotalRootCount == 0)
439     Выходит из ближайшего цикла или switch — break;
441   Если (const uint32 RootIndex = Random.GetRandRange(0, TotalRootCount); RootIndex < RootCount)
443     Вызывает ScanHashRoot(RootIndex)
445   Иначе
447     Вызывает ScanLegacyRoot()
451 Вызывает ResetRoots()
```

<a id="sym-942736"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateContentRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 454 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateContentRoot()
```

AST · строки 454–462

```
456 Объявляет — TStringBuilder<256> ContentPath;
457 Вызывает FPathViews::Append(ContentPath, CachePath, GContentDirectoryName)
458 Если (FileManager.DirectoryExists(*ContentPath))
460   Вызывает Roots.Add(MakeUnique<FRoot>(ContentPath, Random))
```

<a id="sym-942737"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateBucketRoots

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 464 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateBucketRoots()
```

AST · строки 464–485

```
466 Объявляет — TStringBuilder<256> BucketsPath;
467 Вызывает FPathViews::Append(BucketsPath, CachePath, GBucketsDirectoryName)
468 Если (FileManager.DirectoryExists(*BucketsPath))
470   Операция — ++FolderCount
471   Объявляет — const int32 StartRootCount = Roots.Num();
472   Вызывает FileManager.IterateDirectoryStat(*BucketsPath, [this](const TCHAR* Path, const FFileStatData& Stat) -> bool { if (Stat.bIsDirectory) { Roots.Add(MakeUnique<FRoot>(Path, Random)); } return !bExit; })
480   Если (StartRootCount == Roots.Num())
482     Вызывает DeleteDirectory(*BucketsPath)
```

<a id="sym-942738"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateBucketRoots::__anon9540911b0302

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 473 · function

```
bool UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateBucketRoots::__anon9540911b0302(const TCHAR* Path, const FFileStatData& Stat)
```

Лямбда AST · строки 473–479

```
472 Захват лямбды — [this]
474 Если (Stat.bIsDirectory)
476   Вызывает Roots.Add(MakeUnique<FRoot>(Path, Random))
478 Возвращает !bExit
```

<a id="sym-942739"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 487 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashRoot(const uint32 RootIndex)
```

AST с фрагментами · строки 487–534

```
489 Объявляет — FRoot& Root = *Roots[int32(RootIndex)];
490 Объявляет — const uint32 DirectoryIndex = Root.Order.GetNext();
491 Объявляет — const uint32 IndexLevel0 = DirectoryIndex / 256;
492 Объявляет — const uint32 IndexLevel1 = DirectoryIndex % 256;
494 Объявляет — bool bScanned = false;
495 Операция — ON_SCOPE_EXIT { if ((DirectoryIndex == Root.Order.GetFirst()) || (bScanned && ++Root.DirectoryScanCount >= Params.MaxDirectoryScanCount)) { UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Maintenance finished scanning %ls.", *CachePath, *Root.Path); Roots.RemoveAt(int32(RootIndex)); } }
506 Если (!Root.bScannedRoot)
508   Записывает в Root.ExistsLevel0 значение ScanHashDirectory(Root.Path)
509   Записывает в Root.bScannedRoot значение true
512 Если (!Root.ExistsLevel0[IndexLevel0])
514   Завершает вызов без значения
516 Если (!Root.ScannedLevel0[IndexLevel0])
518   Объявляет — TStringBuilder<256> Path;
519   Вызывает Path.Appendf(TEXT("%s/%02x"), *Root.Path, IndexLevel0)
520   Записывает в Root.ExistsLevel1[IndexLevel0] значение ScanHashDirectory(Path)
521   Записывает в Root.ScannedLevel0[IndexLevel0] значение true
524 Если (!Root.ExistsLevel1[IndexLevel0][IndexLevel1])
526   Завершает вызов без значения
529 Объявляет — TStringBuilder<256> Path;
530 Вызывает Path.Appendf(TEXT("%s/%02x/%02x"), *Root.Path, IndexLevel0, IndexLevel1)
531 Вызывает ProcessDirectory(*Path)
533 Записывает в bScanned значение true
```

<a id="sym-942740"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 536 · function

```
TStaticBitArray<256> UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashDirectory(FStringBuilderBase & BasePath)
```

AST · строки 536–558

```
538 Операция — ++FolderCount
539 Объявляет — TStaticBitArray<256> Exists;
540 Вызывает FileManager.IterateDirectoryStat(*BasePath, [this, &Exists](const TCHAR* Path, const FFileStatData& Stat) -> bool { FStringView View = FPathViews::GetCleanFilename(Path); if (Stat.bIsDirectory && View.Len() == 2 && Algo::AllOf(View, FChar::IsHexDigit)) { uint8 Byte; if (String::HexToBytes(View, &Byte) == 1) { Exists[Byte] = true; } } return !bExit; })
553 Если (Exists.FindFirstSetBit() == INDEX_NONE)
555   Вызывает DeleteDirectory(*BasePath)
557 Возвращает Exists
```

<a id="sym-942741"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashDirectory::__anon9540911b0402

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 541 · function

```
bool UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanHashDirectory::__anon9540911b0402(const TCHAR* Path, const FFileStatData& Stat)
```

Лямбда AST · строки 541–552

```
540 Захват лямбды — [this, &Exists]
542 Объявляет — FStringView View = FPathViews::GetCleanFilename(Path);
543 Если (Stat.bIsDirectory && View.Len() == 2 && Algo::AllOf(View, FChar::IsHexDigit))
545   Объявляет — uint8 Byte;
546   Если (String::HexToBytes(View, &Byte) == 1)
548     Записывает в Exists[Byte] значение true
551 Возвращает !bExit
```

<a id="sym-942742"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 560 · function

```
TStaticBitArray<10> UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyDirectory(FStringBuilderBase & BasePath)
```

AST · строки 560–578

```
562 Операция — ++FolderCount
563 Объявляет — TStaticBitArray<10> Exists;
564 Вызывает FileManager.IterateDirectoryStat(*BasePath, [this, &Exists](const TCHAR* Path, const FFileStatData& Stat) -> bool { FStringView View = FPathViews::GetCleanFilename(Path); if (Stat.bIsDirectory && View.Len() == 1 && Algo::AllOf(View, FChar::IsDigit)) { Exists[FChar::ConvertCharDigitToInt(View[0])] = true; } return !bExit; })
573 Если (Exists.FindFirstSetBit() == INDEX_NONE && BasePath.Len() > CachePath.Len())
575   Вызывает DeleteDirectory(*BasePath)
577 Возвращает Exists
```

<a id="sym-942743"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyDirectory::__anon9540911b0502

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 565 · function

```
bool UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyDirectory::__anon9540911b0502(const TCHAR* Path, const FFileStatData& Stat)
```

Лямбда AST · строки 565–572

```
564 Захват лямбды — [this, &Exists]
566 Объявляет — FStringView View = FPathViews::GetCleanFilename(Path);
567 Если (Stat.bIsDirectory && View.Len() == 1 && Algo::AllOf(View, FChar::IsDigit))
569   Записывает в Exists[FChar::ConvertCharDigitToInt(View[0])] значение true
571 Возвращает !bExit
```

<a id="sym-942744"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateLegacyRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 580 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::CreateLegacyRoot()
```

AST · строки 580–590

```
582 Объявляет — TStringBuilder<256> Path;
583 Вызывает FPathViews::Append(Path, CachePath)
584 Объявляет — TStaticBitArray<10> Exists = ScanLegacyDirectory(Path);
585 Если (Exists.FindFirstSetBit() != INDEX_NONE)
587   Записывает в LegacyRoot значение MakeUnique<FLegacyRoot>(Random)
588   Записывает в LegacyRoot->ExistsLevel0 значение Exists
```

<a id="sym-942745"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyRoot

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 592 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ScanLegacyRoot()
```

AST с фрагментами · строки 592–644

```
594 Объявляет — FLegacyRoot& Root = *LegacyRoot;
595 Объявляет — const uint32 DirectoryIndex = Root.Order.GetNext();
596 Объявляет — const int32 IndexLevel0 = int32(DirectoryIndex / 100) % 10;
597 Объявляет — const int32 IndexLevel1 = int32(DirectoryIndex / 10) % 10;
598 Объявляет — const int32 IndexLevel2 = int32(DirectoryIndex / 1) % 10;
600 Объявляет — bool bScanned = false;
601 Операция — ON_SCOPE_EXIT { if ((DirectoryIndex == Root.Order.GetFirst()) || (bScanned && ++Root.DirectoryScanCount >= Params.MaxDirectoryScanCount)) { LegacyRoot.Reset(); }
610 Если (!Root.ExistsLevel0[IndexLevel0])
612   Завершает вызов без значения
614 Если (!Root.ScannedLevel0[IndexLevel0])
616   Объявляет — TStringBuilder<256> Path;
617   Вызывает FPathViews::Append(Path, CachePath, IndexLevel0)
618   Записывает в Root.ExistsLevel1[IndexLevel0] значение ScanLegacyDirectory(Path)
619   Записывает в Root.ScannedLevel0[IndexLevel0] значение true
622 Если (!Root.ExistsLevel1[IndexLevel0][IndexLevel1])
624   Завершает вызов без значения
626 Если (!Root.ScannedLevel1[IndexLevel0][IndexLevel1])
628   Объявляет — TStringBuilder<256> Path;
629   Вызывает FPathViews::Append(Path, CachePath, IndexLevel0, IndexLevel1)
630   Записывает в Root.ExistsLevel2[IndexLevel0][IndexLevel1] значение ScanLegacyDirectory(Path)
631   Записывает в Root.ScannedLevel1[IndexLevel0][IndexLevel1] значение true
634 Если (!Root.ExistsLevel2[IndexLevel0][IndexLevel1][IndexLevel2])
636   Завершает вызов без значения
639 Объявляет — TStringBuilder<256> Path;
640 Вызывает FPathViews::Append(Path, CachePath, IndexLevel0, IndexLevel1, IndexLevel2)
641 Вызывает ProcessDirectory(*Path)
643 Записывает в bScanned значение true
```

<a id="sym-942746"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ResetRoots

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 646 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ResetRoots()
```

AST · строки 646–650

```
648 Вызывает Roots.Empty()
649 Вызывает LegacyRoot.Reset()
```

<a id="sym-942747"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 652 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessDirectory(const TCHAR * const Path)
```

AST · строки 652–672

```
654 Операция — ++FolderCount
656 Объявляет — bool bTryDelete = true;
658 Вызывает FileManager.IterateDirectoryStat(Path, [this, &bTryDelete](const TCHAR* const Path, const FFileStatData& Stat) -> bool { bool bDeletedFile = false; ProcessFile(Path, Stat, bDeletedFile); bTryDelete &= bDeletedFile; return !bExit; })
666 Если (bTryDelete)
668   Вызывает DeleteDirectory(Path)
671 Вызывает ProcessWait()
```

<a id="sym-942748"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessDirectory::__anon9540911b0602

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 659 · function

```
bool UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessDirectory::__anon9540911b0602(const TCHAR* const Path, const FFileStatData& Stat)
```

Лямбда AST · строки 659–664

```
658 Захват лямбды — [this, &bTryDelete]
660 Объявляет — bool bDeletedFile = false;
661 Вызывает ProcessFile(Path, Stat, bDeletedFile)
662 Обновляет bTryDelete операцией &= с bDeletedFile
663 Возвращает !bExit
```

<a id="sym-942749"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessFile

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 674 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessFile(const TCHAR * const Path,const FFileStatData & Stat,bool & bOutDeletedFile)
```

AST · строки 674–707

```
676 Записывает в bOutDeletedFile значение false
678 Если (Stat.bIsDirectory)
680   Завершает вызов без значения
683 Операция — ++FileCount
684 Обновляет ScannedSize операцией += с Stat.FileSize > 0 ? uint64(Stat.FileSize) : 0
686 Объявляет — const FDateTime Now = FDateTime::UtcNow();
687 Если (Stat.ModificationTime + Params.MaxFileAge < Now && Stat.AccessTime + Params.MaxFileAge < Now)
689   Операция — ++DeleteFileCount
690   Обновляет DeleteSize операцией += с Stat.FileSize > 0 ? uint64(Stat.FileSize) : 0
691   Если (FileManager.Delete(Path, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true))
693     Записывает в bOutDeletedFile значение true
694     Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Maintenance deleted file %ls that was last modified at %ls.", *CachePath, Path, *Stat.ModificationTime.ToIso8601())
698   Иначе
700     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Maintenance failed to delete file %ls that was last modified at %ls.", *CachePath, Path, *Stat.ModificationTime.ToIso8601())
706 Вызывает ProcessWait()
```

<a id="sym-942750"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessWait

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 709 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::ProcessWait()
```

AST · строки 709–724

```
711 Если (!bExit && !bIgnoreScanRate && Params.MaxScanRate && ++ProcessCount % Params.MaxScanRate == 0)
713   Объявляет — const double BatchEndTime = FPlatformTime::Seconds();
714   Если (const double BatchWaitTime = 1.0 - (BatchEndTime - BatchStartTime); BatchWaitTime > 0.0)
716     Вызывает WaitEvent->Wait(FTimespan::FromSeconds(BatchWaitTime), /*bIgnoreThreadIdleStats*/ true)
717     Записывает в BatchStartTime значение FPlatformTime::Seconds()
719   Иначе
721     Записывает в BatchStartTime значение BatchEndTime
```

<a id="sym-942751"></a>

## UE::DerivedData::FFileSystemCacheStoreMaintainer::DeleteDirectory

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 726 · function

```
void UE::DerivedData::FFileSystemCacheStoreMaintainer::DeleteDirectory(const TCHAR * Path)
```

AST · строки 726–733

```
728 Если (FileManager.DeleteDirectory(Path))
730   Операция — ++DeleteFolderCount
731   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Maintenance deleted empty directory %ls.", *CachePath, Path)
```

<a id="sym-942752"></a>

## UE::DerivedData::FAccessLogWriter::FAccessLogWriter

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 740 · prototype

```
UE::DerivedData::FAccessLogWriter::FAccessLogWriter(const TCHAR * FileName,const FString & CachePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-942753"></a>

## UE::DerivedData::FAccessLogWriter::Append

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 742 · prototype

```
void UE::DerivedData::FAccessLogWriter::Append(const FIoHash & RawHash,FStringView Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942757)

<a id="sym-942754"></a>

## UE::DerivedData::FAccessLogWriter::Append

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 743 · prototype

```
void UE::DerivedData::FAccessLogWriter::Append(const FCacheKey & CacheKey,FStringView Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942758)

<a id="sym-942755"></a>

## UE::DerivedData::FAccessLogWriter::AppendPath

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 746 · prototype

```
void UE::DerivedData::FAccessLogWriter::AppendPath(FStringView Path)
```

[Разбор связанной реализации](symbols-0943.md#sym-942759)

<a id="sym-942756"></a>

## UE::DerivedData::FAccessLogWriter::FAccessLogWriter

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 755 · function

```
UE::DerivedData::FAccessLogWriter::FAccessLogWriter(const TCHAR * const FileName,const FString & CachePath)
```

AST · строки 755–759

```
756 Инициализирует — : Archive(IFileManager::Get().CreateFileWriter(FileName, FILEWRITE_AllowRead)) , BasePath(CachePath / TEXT(""))
758 Пустое тело функции.
```

<a id="sym-942757"></a>

## UE::DerivedData::FAccessLogWriter::Append

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 761 · function

```
void UE::DerivedData::FAccessLogWriter::Append(const FIoHash & RawHash,const FStringView Path)
```

AST · строки 761–771

```
763 Объявляет — FScopeLock Lock(&CriticalSection);
765 Объявляет — bool bIsAlreadyInSet = false;
766 Вызывает ContentKeys.FindOrAdd(RawHash, &bIsAlreadyInSet)
767 Если (!bIsAlreadyInSet)
769   Вызывает AppendPath(Path)
```

<a id="sym-942758"></a>

## UE::DerivedData::FAccessLogWriter::Append

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 773 · function

```
void UE::DerivedData::FAccessLogWriter::Append(const FCacheKey & CacheKey,const FStringView Path)
```

AST · строки 773–783

```
775 Объявляет — FScopeLock Lock(&CriticalSection);
777 Объявляет — bool bIsAlreadyInSet = false;
778 Вызывает RecordKeys.FindOrAdd(CacheKey, &bIsAlreadyInSet)
779 Если (!bIsAlreadyInSet)
781   Вызывает AppendPath(Path)
```

<a id="sym-942759"></a>

## UE::DerivedData::FAccessLogWriter::AppendPath

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 785 · function

```
void UE::DerivedData::FAccessLogWriter::AppendPath(const FStringView Path)
```

AST · строки 785–793

```
787 Если (Path.StartsWith(BasePath))
789   Объявляет — const FTCHARToUTF8 PathUtf8(Path.RightChop(BasePath.Len()));
790   Вызывает Archive->Serialize(const_cast<ANSICHAR*>(PathUtf8.Get()), PathUtf8.Length())
791   Вызывает Archive->Serialize(const_cast<ANSICHAR*>(LINE_TERMINATOR_ANSI), sizeof(LINE_TERMINATOR_ANSI) - 1)
```

<a id="sym-942760"></a>

## UE::DerivedData::FFileSystemCacheStoreParams::Parse

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 854 · prototype

```
void UE::DerivedData::FFileSystemCacheStoreParams::Parse(const TCHAR * Name,const TCHAR * Config)
```

[Разбор связанной реализации](symbols-0943.md#sym-942853)

<a id="sym-942761"></a>

## UE::DerivedData::FFileSystemCacheStore::TryCreate

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 862 · prototype

```
ILegacyCacheStore * UE::DerivedData::FFileSystemCacheStore::TryCreate(const FFileSystemCacheStoreParams & Params,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0943.md#sym-942796)

<a id="sym-942762"></a>

## UE::DerivedData::FFileSystemCacheStore::FFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 867 · prototype

```
UE::DerivedData::FFileSystemCacheStore::FFileSystemCacheStore(ICacheStoreOwner & Owner,const FFileSystemCacheStoreParams & Params,const FDerivedDataCacheSpeedStats & SpeedStats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942798)

<a id="sym-942763"></a>

## UE::DerivedData::FFileSystemCacheStore::~FFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 871 · prototype

```
UE::DerivedData::FFileSystemCacheStore::~FFileSystemCacheStore()
```

[Разбор связанной реализации](symbols-0943.md#sym-942799)

<a id="sym-942764"></a>

## UE::DerivedData::FFileSystemCacheStore::RunSpeedTest

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 873 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::RunSpeedTest(FString CachePath,bool bReadOnly,bool bSeekTimeOnly,double & OutSeekTimeMS,double & OutReadSpeedMBs,double & OutWriteSpeedMBs,std::atomic<uint32> * NumLatencyTestsCompleted,std::atomic<bool> * AbandonRequest)
```

[Разбор связанной реализации](symbols-0943.md#sym-942800)

<a id="sym-942765"></a>

## UE::DerivedData::FFileSystemCacheStore::Put

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 885 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942803)

<a id="sym-942766"></a>

## UE::DerivedData::FFileSystemCacheStore::Get

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 889 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942804)

<a id="sym-942767"></a>

## UE::DerivedData::FFileSystemCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 893 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942805)

<a id="sym-942768"></a>

## UE::DerivedData::FFileSystemCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 897 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942806)

<a id="sym-942769"></a>

## UE::DerivedData::FFileSystemCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 901 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942807)

<a id="sym-942770"></a>

## UE::DerivedData::FFileSystemCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 908 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0943.md#sym-942802)

<a id="sym-942771"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 911 · prototype

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::PutCacheRecord(FStringView Name,const FCacheRecord & Record,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942808)

<a id="sym-942772"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecordOnly

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 913 · prototype

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::GetCacheRecordOnly(FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942816)

<a id="sym-942773"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecord

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 918 · prototype

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::GetCacheRecord(FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942818)

<a id="sym-942774"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecordContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 924 · prototype

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::GetCacheRecordContent(const FStringView Name,const FCacheRecord & Record,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942819)

<a id="sym-942775"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 931 · prototype

```
TOptional<FValue> UE::DerivedData::FFileSystemCacheStore::PutCacheValue(FStringView Name,const FCacheKey & Key,const FValue & Value,ECachePolicy Policy,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942820)

<a id="sym-942776"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheValueOnly

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 933 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheValueOnly(FStringView Name,const FCacheKey & Key,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942823)

<a id="sym-942777"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 934 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheValue(FStringView Name,const FCacheKey & Key,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942825)

<a id="sym-942778"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 936 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::PutCacheContent(FStringView Name,const FCompressedBuffer & Content,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942826)

<a id="sym-942779"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContentExists

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 938 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheContentExists(const FCacheKey & Key,const FIoHash & RawHash,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942828)

<a id="sym-942780"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 939 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheContent(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942829)

<a id="sym-942781"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 947 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheContent(FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,ECachePolicy Policy,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942831)

<a id="sym-942782"></a>

## UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 957 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent(FStringView Name,const FValue & Value) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942834)

<a id="sym-942783"></a>

## UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 958 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent(FStringView Name,const FValue & Value,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942835)

<a id="sym-942784"></a>

## UE::DerivedData::FFileSystemCacheStore::BuildCachePackagePath

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 960 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::BuildCachePackagePath(const FCacheKey & CacheKey,FStringBuilderBase & Path) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942836)

<a id="sym-942785"></a>

## UE::DerivedData::FFileSystemCacheStore::BuildCacheContentPath

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 961 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::BuildCacheContentPath(const FIoHash & RawHash,FStringBuilderBase & Path) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942837)

<a id="sym-942786"></a>

## UE::DerivedData::FFileSystemCacheStore::SaveFileWithHash

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 963 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::SaveFileWithHash(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> WriteFunction,bool bReplaceExisting=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-942787"></a>

## UE::DerivedData::FFileSystemCacheStore::LoadFileWithHash

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 964 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::LoadFileWithHash(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> ReadFunction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-942788"></a>

## UE::DerivedData::FFileSystemCacheStore::SaveFile

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 965 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::SaveFile(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> WriteFunction,bool bReplaceExisting=false) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2612](symbols-0943.md#sym-942838)

<a id="sym-942789"></a>

## UE::DerivedData::FFileSystemCacheStore::LoadFile

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 966 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::LoadFile(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats,TFunctionRef<void (FArchive &)> ReadFunction) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2627](symbols-0943.md#sym-942840)

<a id="sym-942790"></a>

## UE::DerivedData::FFileSystemCacheStore::OpenFileWrite

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 967 · prototype

```
TUniquePtr<FArchive> UE::DerivedData::FFileSystemCacheStore::OpenFileWrite(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942844)

<a id="sym-942791"></a>

## UE::DerivedData::FFileSystemCacheStore::OpenFileRead

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 968 · prototype

```
TUniquePtr<FArchive> UE::DerivedData::FFileSystemCacheStore::OpenFileRead(FStringBuilderBase & Path,FStringView DebugName,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942845)

<a id="sym-942792"></a>

## UE::DerivedData::FFileSystemCacheStore::FileExists

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 970 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::FileExists(FStringBuilderBase & Path,FRequestStats & Stats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942847)

<a id="sym-942793"></a>

## UE::DerivedData::FFileSystemCacheStore::IsDeactivatedForPerformance

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 972 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::IsDeactivatedForPerformance()
```

[Разбор связанной реализации](symbols-0943.md#sym-942848)

<a id="sym-942794"></a>

## UE::DerivedData::FFileSystemCacheStore::UpdateStatus

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 973 · prototype

```
void UE::DerivedData::FFileSystemCacheStore::UpdateStatus()
```

[Разбор связанной реализации](symbols-0943.md#sym-942850)

<a id="sym-942795"></a>

## UE::DerivedData::FFileSystemCacheStore::RunInitialSpeedTest

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 975 · prototype

```
bool UE::DerivedData::FFileSystemCacheStore::RunInitialSpeedTest(const FFileSystemCacheStoreParams & Params,FDerivedDataCacheSpeedStats & OutSpeedStats)
```

[Разбор связанной реализации](symbols-0943.md#sym-942851)

<a id="sym-942796"></a>

## UE::DerivedData::FFileSystemCacheStore::TryCreate

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1024 · function

```
ILegacyCacheStore * UE::DerivedData::FFileSystemCacheStore::TryCreate(const FFileSystemCacheStoreParams & Params,ICacheStoreOwner & Owner)
```

AST · строки 1024–1093

```
1029 Вызывает checkf(GMaxCacheRootLen + GMaxCacheKeyLen <= FPlatformMisc::GetMaxPathLength(), TEXT("Not enough room left for cache keys in max path."))
1032 Если (Params.CachePath.IsEmpty())
1034   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Disabled because no path is configured.", *Params.CacheName)
1035   Возвращает nullptr
1037 Иначе
1037   Если (Params.CachePath == TEXTVIEW("None"))
1039     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Disabled because the path is configured to 'None'", *Params.CacheName)
1040     Возвращает nullptr
1043 Объявляет — const auto HasSameCachePath = [&Params](const FFileSystemCacheStore* ActiveStore) { return FPaths::IsSamePath(Params.CachePath, ActiveStore->CachePath); };
1048 Объявляет — bool bRetryOnFailure;
1049 Тело цикла — do
1051   Записывает в bRetryOnFailure значение false
1053   Если (TUniqueLock Lock(ActiveStoresMutex); Algo::FindByPredicate(ActiveStores, HasSameCachePath))
1055     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Process has an existing cache store at path %ls, and the duplicate is being ignored.", *Params.CacheName, *Params.CachePath)
1056     Возвращает nullptr
1060   Если (!Params.bRemote || IFileManager::Get().DirectoryExists(*Params.CachePath))
1062     Объявляет — FDerivedDataCacheSpeedStats LocalSpeedStats;
1063     Записывает в LocalSpeedStats.ReadSpeedMBs значение 999
1064     Записывает в LocalSpeedStats.WriteSpeedMBs значение 999
1065     Записывает в LocalSpeedStats.LatencyMS значение 0
1066     Если (Params.bSkipSpeedTest || RunInitialSpeedTest(Params, LocalSpeedStats))
1068       Вызывает UE_CLOGF(Params.bSkipSpeedTest, LogDerivedDataCache, Log, "%ls: Skipping speed test at path %ls and assuming local performance.", *Params.CacheName, *Params.CachePath)
1070       Объявляет — FFileSystemCacheStore* CacheStore = new FFileSystemCacheStore(Owner, Params, LocalSpeedStats);
1072       Объявляет — TUniqueLock Lock(ActiveStoresMutex);
1073       Вызывает ActiveStores.Add(CacheStore)
1075       Возвращает CacheStore
1078     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: No read or write access to %ls, or the speed test was abandoned due to slow progress.", *Params.CacheName, *Params.CachePath)
1082   Если (Params.bPromptIfMissing && !FApp::IsUnattended() && !IS_PROGRAM)
1084     Объявляет — TStringBuilder<512> Message(InPlace, Params.CacheName, TEXTVIEW(" cache store path "), Params.CachePath, TEXTVIEW(" is not available and this cache store will be disabled.\n\nRetry connection to "), Params.CachePath, TEXTVIEW("?"));
1086     Записывает в bRetryOnFailure значение FPlatformMisc::MessageBoxExt(EAppMsgType::YesNo, *Message, TEXT("Failed to access Derived Data Cache")) == EAppReturnType::Yes
1049 Условие продолжения — (bRetryOnFailure)
1091 Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Path %ls is not available and this cache store will be disabled.", *Params.CacheName, *Params.CachePath)
1092 Возвращает nullptr
```

<a id="sym-942797"></a>

## UE::DerivedData::FFileSystemCacheStore::TryCreate::__anon9540911b0702

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1044 · function

```
UE::DerivedData::FFileSystemCacheStore::TryCreate::__anon9540911b0702(const FFileSystemCacheStore* ActiveStore)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — [&Params]
1045 Возвращает FPaths::IsSamePath(Params.CachePath, ActiveStore->CachePath)
```

<a id="sym-942798"></a>

## UE::DerivedData::FFileSystemCacheStore::FFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1095 · function

```
UE::DerivedData::FFileSystemCacheStore::FFileSystemCacheStore(ICacheStoreOwner & Owner,const FFileSystemCacheStoreParams & Params,const FDerivedDataCacheSpeedStats & InSpeedStats)
```

AST · строки 1095–1282

```
1099 Инициализирует — : CachePath(Params.CachePath) , StoreOwner(Owner) , bRemote(Params.bRemote) , bReadOnly(Params.bReadOnly) , bTouch(Params.bTouch) , MaxFileAgeInDays(Params.MaxFileAgeInDays) , SpeedStats(InSpeedStats) , DeactivateAtMs(Params.DeactivateAtMs)
1108 Ветка препроцессора — #if PLATFORM_WINDOWS
1109   Если (!bRemote)
1113     Если (HANDLE CacheHandle = CreateFile(*CachePath, GENERIC_READ, FILE_SHARE_DELETE | FILE_SHARE_READ | FILE_SHARE_WRITE, nullptr, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, nullptr); CacheHandle != INVALID_HANDLE_VALUE)
1116       Объявляет — FILE_REMOTE_PROTOCOL_INFO RemoteProtocolInfo;
1117       Записывает в bRemote значение !!GetFileInformationByHandleEx(CacheHandle, FileRemoteProtocolInfo, &RemoteProtocolInfo, sizeof(RemoteProtocolInfo))
1118       Вызывает CloseHandle(CacheHandle)
1123 Вызывает LastPerformanceEvaluationTicks.store(FDateTime::UtcNow().GetTicks(), std::memory_order_relaxed)
1125 Объявляет — bool bReadTestPassed = SpeedStats.ReadSpeedMBs > 0.0;
1126 Объявляет — bool bWriteTestPassed = SpeedStats.WriteSpeedMBs > 0.0;
1129 Записывает в bReadOnly значение bReadOnly || !bWriteTestPassed
1131 Объявляет — const bool bLocalDeactivatedForPerformance = (Params.DeactivateAtMs > 0.f) && (SpeedStats.LatencyMS >= Params.DeactivateAtMs);
1132 Вызывает bDeactivatedForPerformance.store(bLocalDeactivatedForPerformance, std::memory_order_relaxed)
1135 Объявляет — EBackendSpeedClass SpeedClass;
1136 Если (SpeedStats.LatencyMS < 1)
1138   Записывает в SpeedClass значение EBackendSpeedClass::Local
1140 Иначе
1140   Если (SpeedStats.LatencyMS <= Params.ConsiderFastAtMs)
1142     Записывает в SpeedClass значение EBackendSpeedClass::Fast
1144   Иначе
1144     Если (SpeedStats.LatencyMS >= Params.ConsiderSlowAtMs)
1146       Записывает в SpeedClass значение EBackendSpeedClass::Slow
1148     Иначе
1150       Записывает в SpeedClass значение EBackendSpeedClass::Ok
1153 Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance: Latency=%.02fms. RandomReadSpeed=%.02fMBs, RandomWriteSpeed=%.02fMBs. Assigned SpeedClass '%ls'", *CachePath, SpeedStats.LatencyMS, SpeedStats.ReadSpeedMBs, SpeedStats.WriteSpeedMBs, LexToString(SpeedClass))
1157 Если (bLocalDeactivatedForPerformance)
1159   Если (GIsBuildMachine)
1161     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance does not meet minimum criteria. " "It will be deactivated until performance measurements improve. " "If this is consistent, consider disabling this cache store through " "environment variables or other configuration.", *CachePath)
1168   Иначе
1170     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Performance does not meet minimum criteria. " "It will be deactivated until performance measurements improve. " "If this is consistent, consider disabling this cache store through " "environment variables or other configuration.", *CachePath)
1179 Если (SpeedClass <= EBackendSpeedClass::Slow && !bReadOnly)
1181   Если (GIsBuildMachine)
1183     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Access is slow. " "'Touch' will be disabled and queries/writes will be limited.", *CachePath)
1186   Иначе
1188     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Access is slow. " "'Touch' will be disabled and queries/writes will be limited.", *CachePath)
1191   Записывает в bTouch значение false
1195 Если (FString(FCommandLine::Get()).Contains(TEXT("Run=DerivedDataCache")))
1197   Записывает в bTouch значение true
1200 Если (bTouch)
1202   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Files will be touched when accessed.", *CachePath)
1206 Если (!bReadOnly && Params.bFlush)
1208   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileSystemDDC_Flush)
1209   Вызывает IFileManager::Get().DeleteDirectory(*(CachePath / TEXT("")), /*bRequireExists*/ false, /*bTree*/ true)
1212 Если (Params.bClean && bLocalDeactivatedForPerformance)
1214   Записывает в bDeactivationDeferredClean значение true
1217 Если (Params.bClean || Params.bDeleteUnused)
1219   Объявляет — FFileSystemCacheStoreMaintainerParams* MaintainerParams;
1220   Объявляет — FFileSystemCacheStoreMaintainerParams LocalMaintainerParams;
1221   Если (bLocalDeactivatedForPerformance)
1223     Записывает в DeactivationDeferredMaintainerParams значение MakeUnique<FFileSystemCacheStoreMaintainerParams>()
1224     Записывает в MaintainerParams значение DeactivationDeferredMaintainerParams.Get()
1226   Иначе
1228     Записывает в MaintainerParams значение &LocalMaintainerParams
1230   Записывает в MaintainerParams->MaxFileAge значение FTimespan::FromDays(MaxFileAgeInDays)
1231   Если (Params.bDeleteUnused)
1233     Записывает в MaintainerParams->MaxScanRate значение Params.MaxScanRate
1234     Записывает в MaintainerParams->MaxDirectoryScanCount значение Params.MaxDirectoryScanCount
1236   Иначе
1238     Записывает в MaintainerParams->ScanFrequency значение FTimespan::MaxValue()
1240   Если (Params.bClean)
1242     Записывает в MaintainerParams->TimeToWaitAfterInit значение FTimespan::Zero()
1244   Иначе
1246     Записывает в MaintainerParams->TimeToWaitAfterInit значение FTimespan::FromSeconds(Params.MaintenanceDelayInSeconds)
1249   Если (!bLocalDeactivatedForPerformance)
1251     Записывает в Maintainer значение MakeUnique<FFileSystemCacheStoreMaintainer>(*MaintainerParams, CachePath, StoreOwner)
1253     Если (Params.bClean)
1255       Вызывает Maintainer->BoostPriority()
1256       Вызывает Maintainer->WaitForIdle()
1261 Если (!Params.AccessLogPath.IsEmpty())
1263   Вызывает AccessLogWriter.Reset(new FAccessLogWriter(*Params.AccessLogPath, CachePath))
1266 Объявляет — ECacheStoreFlags Flags = ECacheStoreFlags::None;
1267 Обновляет Flags операцией |= с Params.bDeleteOnly ? ECacheStoreFlags::None : ECacheStoreFlags::Query
1268 Обновляет Flags операцией |= с Params.bDeleteOnly || bReadOnly ? ECacheStoreFlags::None : ECacheStoreFlags::Store
1269 Обновляет Flags операцией |= с bRemote ? ECacheStoreFlags::Remote : ECacheStoreFlags::Local
1271 Вызывает StoreOwner.Add({Params.CacheName}, this, Flags)
1272 Если (!Params.bDeleteOnly)
1274   Записывает в StoreStats значение StoreOwner.CreateStats(this, Flags, TEXTVIEW("File System"), Params.CacheName, CachePath)
1277 Вызывает UpdateStatus()
1279 Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Using data cache path %ls: %ls", *Params.CacheName, *CachePath, EnumHasAnyFlags(Flags, ECacheStoreFlags::Store) ? TEXT("Writable") : EnumHasAnyFlags(Flags, ECacheStoreFlags::Query) ? TEXT("ReadOnly") : TEXT("DeleteOnly"))
```

<a id="sym-942799"></a>

## UE::DerivedData::FFileSystemCacheStore::~FFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1284 · function

```
UE::DerivedData::FFileSystemCacheStore::~FFileSystemCacheStore()
```

AST · строки 1284–1293

```
1286 Если (StoreStats)
1288   Вызывает StoreOwner.DestroyStats(StoreStats)
1291 Объявляет — TUniqueLock Lock(ActiveStoresMutex);
1292 Вызывает ActiveStores.Remove(this)
```

<a id="sym-942800"></a>

## UE::DerivedData::FFileSystemCacheStore::RunSpeedTest

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1295 · function

```
bool UE::DerivedData::FFileSystemCacheStore::RunSpeedTest(FString CachePath,bool bReadOnly,bool bSeekTimeOnly,double & OutSeekTimeMS,double & OutReadSpeedMBs,double & OutWriteSpeedMBs,std::atomic<uint32> * NumLatencyTestsCompleted,std::atomic<bool> * AbandonRequest)
```

AST с фрагментами · строки 1295–1534

```
1305 Вызывает SCOPED_BOOT_TIMING("RunSpeedTest")
1306 Вызывает UE_SCOPED_ENGINE_ACTIVITY("Running IO speed test")
1310 Объявляет — const int FileSizes[] = { 4, 8, 16, 64, 128, 256 };
1311 Объявляет — const int NumTestFolders = 2;
1312 Объявляет — const int FileSizeCount = UE_ARRAY_COUNT(FileSizes);
1314 Объявляет — bool bWriteTestPassed = true;
1315 Объявляет — bool bReadTestPassed = true;
1316 Объявляет — bool bTestDataExists = true;
1318 Объявляет — double TotalSeekTime = 0;
1319 Объявляет — double TotalReadTime = 0;
1320 Объявляет — double TotalWriteTime = 0;
1321 Объявляет — int TotalDataRead = 0;
1322 Объявляет — int TotalDataWritten = 0;
1324 Объявляет — TArray<FString> Paths;
1325 Объявляет — TArray<FString> MissingFiles;
1327 Вызывает MissingFiles.Reserve(NumTestFolders * FileSizeCount)
1329 Объявляет — const FString TestDataPath = FPaths::Combine(CachePath, TEXT("TestData"));
1334 Объявляет — TMap<FString, int> TestFileEntries;
1335 Цикл — for (int iSize = 0; iSize < FileSizeCount; iSize++)
1338   Цикл — for (int iFolder = 0; iFolder < NumTestFolders; iFolder++)
1340     Объявляет — int FileSizeKB = FileSizes[iSize];
1341     Объявляет — FString Path = FPaths::Combine(CachePath, TEXT("TestData"), *FString::FromInt(iFolder), *FString::Printf(TEXT("TestData_%dkb.dat"), FileSizeKB));
1343     Вызывает TestFileEntries.Add(Path, FileSizeKB * 1024)
1348 Объявляет — const double StatStartTime = FPlatformTime::Seconds();
1349 Перебор — for (auto& KV : TestFileEntries)
1351   Объявляет — FFileStatData StatData = IFileManager::Get().GetStatData(*KV.Key);
1353   Если (NumLatencyTestsCompleted)
1355     Вызывает NumLatencyTestsCompleted->fetch_add(1, std::memory_order_release)
1358   Если (AbandonRequest && AbandonRequest->load(std::memory_order_relaxed))
1360     Объявляет — const double TotalTestTime = FPlatformTime::Seconds() - StatStartTime;
1361     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Speed tests abandoned on request after %.02f seconds.", *CachePath, TotalTestTime)
1362     Возвращает false
1365   Если (!StatData.bIsValid || StatData.FileSize != KV.Value)
1367     Вызывает MissingFiles.Add(KV.Key)
1372 Записывает в TotalSeekTime значение (FPlatformTime::Seconds() - StatStartTime)
1375 Записывает в OutSeekTimeMS значение (TotalSeekTime / TestFileEntries.Num()) * 1000
1377 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Stat tests took %.02f seconds.", *CachePath, TotalSeekTime)
1379 Если (bSeekTimeOnly)
1381   Возвращает true
1385 Если (!bReadOnly)
1387   Объявляет — TArray<uint8> Data;
1388   Перебор — for (auto& File : MissingFiles)
1390     Объявляет — const int DesiredSize = TestFileEntries[File];
1391     Вызывает Data.SetNumUninitialized(DesiredSize)
1393     Если (!FFileHelper::SaveArrayToFile(Data, *File, &IFileManager::Get(), FILEWRITE_Silent))
1398       Если (!IFileManager::Get().FileExists(*File))
1400         Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
1401         Объявляет — TCHAR ErrorBuffer[1024];
1402         Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, ErrorCode)
1403         Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to create %ls, this cache store will be read-only. " "WriteError: %u (%ls)", *CachePath, *File, ErrorCode, ErrorBuffer)
1406         Записывает в bTestDataExists значение false
1407         Записывает в bWriteTestPassed значение false
1408         Выходит из ближайшего цикла или switch — break;
1412     Если (AbandonRequest && AbandonRequest->load(std::memory_order_relaxed))
1414       Объявляет — const double TotalTestTime = FPlatformTime::Seconds() - StatStartTime;
1415       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Speed tests abandoned on request after %.02f seconds.", *CachePath, TotalTestTime)
1416       Возвращает false
1423 Объявляет — const int ArraySize = UE_ARRAY_COUNT(FileSizes);
1424 Объявляет — TArray<uint8> TempData;
1425 Вызывает TempData.Empty(FileSizes[ArraySize - 1] * 1024)
1427 Объявляет — const double ReadStartTime = FPlatformTime::Seconds();
1429 Перебор — for (auto& KV : TestFileEntries)
1431   Объявляет — const int FileSize = KV.Value;
1432   Объявляет — const FString& FilePath = KV.Key;
1434   Если (!FFileHelper::LoadFileToArray(TempData, *FilePath, FILEREAD_Silent))
1436     Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
1437     Объявляет — TCHAR ErrorBuffer[1024];
1438     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, ErrorCode)
1439     Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to read from %ls. ReadError: %u (%ls)", *CachePath, *FilePath, ErrorCode, ErrorBuffer)
1442     Записывает в bReadTestPassed значение false
1443     Выходит из ближайшего цикла или switch — break;
1446   Обновляет TotalDataRead операцией += с TempData.Num()
1448   Если (AbandonRequest && AbandonRequest->load(std::memory_order_relaxed))
1450     Объявляет — const double TotalTestTime = FPlatformTime::Seconds() - StatStartTime;
1451     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Speed tests abandoned on request after %.02f seconds.", *CachePath, TotalTestTime)
1452     Возвращает false
1456 Записывает в TotalReadTime значение FPlatformTime::Seconds() - ReadStartTime
1458 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Read tests %ls and took %.02f seconds.", *CachePath, bReadTestPassed ? TEXT("passed") : TEXT("failed"), TotalReadTime)
1463 Если (bReadTestPassed && !bReadOnly)
1466   Объявляет — FString CustomPath = FPaths::Combine(CachePath, TEXT("TestData"), *FGuid::NewGuid().ToString());
1468   Объявляет — const int ArraySize = UE_ARRAY_COUNT(FileSizes);
1469   Объявляет — TArray<uint8> TempData;
1470   Вызывает TempData.Empty(FileSizes[ArraySize - 1] * 1024)
1472   Объявляет — const double WriteStartTime = FPlatformTime::Seconds();
1474   Перебор — for (auto& KV : TestFileEntries)
1476     Объявляет — const int FileSize = KV.Value;
1477     Объявляет — FString FilePath = KV.Key;
1479     Вызывает TempData.SetNumUninitialized(FileSize)
1481     Записывает в FilePath значение FilePath.Replace(*CachePath, *CustomPath)
1483     Если (!FFileHelper::SaveArrayToFile(TempData, *FilePath, &IFileManager::Get(), FILEWRITE_Silent))
1485       Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
1486       Объявляет — TCHAR ErrorBuffer[1024];
1487       Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, ErrorCode)
1488       Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to write to %ls. WriteError: %u (%ls)", *CachePath, *FilePath, ErrorCode, ErrorBuffer)
1491       Записывает в bWriteTestPassed значение false
1492       Выходит из ближайшего цикла или switch — break;
1495     Обновляет TotalDataWritten операцией += с TempData.Num()
1497     Если (AbandonRequest && AbandonRequest->load(std::memory_order_relaxed))
1499       Объявляет — const double TotalTestTime = FPlatformTime::Seconds() - StatStartTime;
1500       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Speed tests abandoned on request after %.02f seconds.", *CachePath, TotalTestTime)
1501       Возвращает false
1505   Записывает в TotalWriteTime значение FPlatformTime::Seconds() - WriteStartTime
1507   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Write tests %ls and took %.02f seconds.", *CachePath, bWriteTestPassed ? TEXT("passed") : TEXT("failed"), TotalReadTime)
1511   Если (AbandonRequest && AbandonRequest->load(std::memory_order_relaxed))
1513     Объявляет — const double TotalTestTime = FPlatformTime::Seconds() - StatStartTime;
1514     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Speed tests abandoned on request after %.02f seconds.", *CachePath, TotalTestTime)
1515     Возвращает false
1519   Вызывает AsyncTask(ENamedThreads::AnyThread, [CustomPath] { IFileManager::Get().DeleteDirectory(*CustomPath, false, true); })
1525 Объявляет — const double TotalTestTime = FPlatformTime::Seconds() - StatStartTime;
1527 Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Speed tests took %.02f seconds.", *CachePath, TotalTestTime)
1530 Записывает в OutReadSpeedMBs значение (bReadTestPassed ? (TotalDataRead / TotalReadTime) : 0) / (1024 * 1024)
1531 Записывает в OutWriteSpeedMBs значение (bWriteTestPassed ? (TotalDataWritten / TotalWriteTime) : 0) / (1024 * 1024)
1533 Возвращает bWriteTestPassed || bReadTestPassed
```

<a id="sym-942801"></a>

## UE::DerivedData::FFileSystemCacheStore::RunSpeedTest::__anon9540911b0802

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1520 · function

```
UE::DerivedData::FFileSystemCacheStore::RunSpeedTest::__anon9540911b0802
```

Лямбда AST · строки 1520–1522

```
1519 Захват лямбды — [CustomPath]
1521 Вызывает IFileManager::Get().DeleteDirectory(*CustomPath, false, true)
```

<a id="sym-942802"></a>

## UE::DerivedData::FFileSystemCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1536 · function

```
void UE::DerivedData::FFileSystemCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1536–1539

```
1538 Вызывает checkNoEntry()
```

<a id="sym-942803"></a>

## UE::DerivedData::FFileSystemCacheStore::Put

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1541 · function

```
void UE::DerivedData::FFileSystemCacheStore::Put(const TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

AST · строки 1541–1580

```
1546 Перебор — for (const FCachePutRequest& Request : Requests)
1548   Объявляет — FOptionalCacheRecord Record;
1549   Объявляет — FRequestStats RequestStats;
1550   Записывает в RequestStats.Name значение Request.Name
1551   Записывает в RequestStats.Bucket значение Request.Record.GetKey().Bucket
1552   Записывает в RequestStats.Type значение ERequestType::Record
1553   Записывает в RequestStats.Op значение ERequestOp::Put
1555   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileSystemDDC_Put)
1556   Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_Put)
1557   Объявляет — FRequestTimer RequestTimer(RequestStats);
1558   Объявляет — uint64 WriteSize = 0;
1559   Записывает в Record значение PutCacheRecord(Request.Name, Request.Record, Request.Policy, RequestStats)
1560   Если (Record)
1562     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put complete for %ls from '%ls'", *CachePath, *WriteToString<96>(Record.Get().GetKey()), *Request.Name)
1564     Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_PutHit)
1565     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesRead, RequestStats.PhysicalReadSize)
1566     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesWritten, RequestStats.PhysicalWriteSize)
1569   Объявляет — const EStatus Status = Record ? EStatus::Ok : EStatus::Error;
1570   Записывает в RequestStats.Status значение Status
1571   Вызывает StoreStats->AddRequest(RequestStats)
1572   Если (!Record)
1574     Записывает в Record значение FCacheRecord(Request.Record.GetKey())
1576   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1577   Вызывает OnComplete({Request.Name, Record.Get().GetKey(), Record.Get(), Request.UserData, Status})
1578   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-942804"></a>

## UE::DerivedData::FFileSystemCacheStore::Get

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1582 · function

```
void UE::DerivedData::FFileSystemCacheStore::Get(const TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

AST · строки 1582–1618

```
1587 Перебор — for (const FCacheGetRequest& Request : Requests)
1589   Объявляет — EStatus Status = EStatus::Error;
1590   Объявляет — FOptionalCacheRecord Record;
1591   Объявляет — FRequestStats RequestStats;
1592   Записывает в RequestStats.Name значение Request.Name
1593   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1594   Записывает в RequestStats.Type значение ERequestType::Record
1595   Записывает в RequestStats.Op значение ERequestOp::Get
1597   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileSystemDDC_Get)
1598   Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_Get)
1599   Объявляет — FRequestTimer RequestTimer(RequestStats);
1600   Если ((Record = GetCacheRecord(Request.Name, Request.Key, Request.Policy, Status, RequestStats)))
1602     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key), *Request.Name)
1604     Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_GetHit)
1605     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesRead, RequestStats.PhysicalReadSize)
1606     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesWritten, RequestStats.PhysicalWriteSize)
1608   Иначе
1610     Записывает в Record значение FCacheRecord(Request.Key)
1613   Вызывает RequestStats.AddLogicalRead(Record.Get())
1614   Записывает в RequestStats.Status значение Status
1615   Вызывает StoreStats->AddRequest(RequestStats)
1616   Вызывает OnComplete({Request.Name, MoveTemp(Record).Get(), Request.UserData, Status})
```

<a id="sym-942805"></a>

## UE::DerivedData::FFileSystemCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1620 · function

```
void UE::DerivedData::FFileSystemCacheStore::PutValue(const TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

AST · строки 1620–1653

```
1625 Перебор — for (const FCachePutValueRequest& Request : Requests)
1627   Объявляет — TOptional<FValue> Value;
1628   Объявляет — FRequestStats RequestStats;
1629   Записывает в RequestStats.Name значение Request.Name
1630   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1631   Записывает в RequestStats.Type значение ERequestType::Value
1632   Записывает в RequestStats.Op значение ERequestOp::Put
1634   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileSystemDDC_PutValue)
1635   Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_Put)
1636   Объявляет — FRequestTimer RequestTimer(RequestStats);
1637   Объявляет — uint64 WriteSize = 0;
1638   Записывает в Value значение PutCacheValue(Request.Name, Request.Key, Request.Value, Request.Policy, RequestStats)
1639   Если (Value)
1641     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put complete for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key), *Request.Name)
1643     Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_PutHit)
1644     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesRead, RequestStats.PhysicalReadSize)
1645     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesWritten, RequestStats.PhysicalWriteSize)
1648   Объявляет — const EStatus Status = Value ? EStatus::Ok : EStatus::Error;
1649   Записывает в RequestStats.Status значение Status
1650   Вызывает StoreStats->AddRequest(RequestStats)
1651   Вызывает OnComplete({Request.Name, Request.Key, Value.Get({}), Request.UserData, Status})
```

<a id="sym-942806"></a>

## UE::DerivedData::FFileSystemCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1655 · function

```
void UE::DerivedData::FFileSystemCacheStore::GetValue(const TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

AST · строки 1655–1688

```
1660 Перебор — for (const FCacheGetValueRequest& Request : Requests)
1662   Объявляет — bool bOk;
1663   Объявляет — FValue Value;
1664   Объявляет — FRequestStats RequestStats;
1665   Записывает в RequestStats.Name значение Request.Name
1666   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1667   Записывает в RequestStats.Type значение ERequestType::Value
1668   Записывает в RequestStats.Op значение ERequestOp::Get
1670   Объявляет — FRequestTimer RequestTimer(RequestStats);
1671   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileSystemDDC_GetValue)
1672   Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_Get)
1673   Записывает в bOk значение GetCacheValue(Request.Name, Request.Key, Request.Policy, Value, RequestStats)
1674   Если (bOk)
1676     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key), *Request.Name)
1678     Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_GetHit)
1679     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesRead, RequestStats.PhysicalReadSize)
1680     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesWritten, RequestStats.PhysicalWriteSize)
1683   Вызывает RequestStats.AddLogicalRead(Value)
1684   Записывает в RequestStats.Status значение bOk ? EStatus::Ok : EStatus::Error
1685   Вызывает StoreStats->AddRequest(RequestStats)
1686   Вызывает OnComplete({Request.Name, Request.Key, Value, Request.UserData, bOk ? EStatus::Ok : EStatus::Error})
```

<a id="sym-942807"></a>

## UE::DerivedData::FFileSystemCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1690 · function

```
void UE::DerivedData::FFileSystemCacheStore::GetChunks(const TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

AST · строки 1690–1791

```
1695 Объявляет — TArray<FCacheGetChunkRequest, TInlineAllocator<16>> SortedRequests(Requests);
1696 Вызывает SortedRequests.StableSort(TChunkLess())
1698 Объявляет — bool bHasValue = false;
1699 Объявляет — FValue Value;
1700 Объявляет — FValueId ValueId;
1701 Объявляет — FCacheKey ValueKey;
1702 Объявляет — TUniquePtr<FArchive> ValueAr;
1703 Объявляет — FCompressedBufferReader ValueReader;
1704 Объявляет — FOptionalCacheRecord Record;
1705 Перебор — for (const FCacheGetChunkRequest& Request : SortedRequests)
1707   Объявляет — EStatus Status = EStatus::Error;
1708   Объявляет — FSharedBuffer Buffer;
1709   Объявляет — uint64 RawSize = 0;
1710   Объявляет — FRequestStats RequestStats;
1711   Записывает в RequestStats.Name значение Request.Name
1712   Записывает в RequestStats.Bucket значение Request.Key.Bucket
1713   Записывает в RequestStats.Type значение Request.Id.IsNull() ? ERequestType::Value : ERequestType::Record
1714   Записывает в RequestStats.Op значение ERequestOp::GetChunk
1716   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FileSystemDDC_GetChunks)
1717   Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_Get)
1718   Объявляет — const bool bExistsOnly = EnumHasAnyFlags(Request.Policy, ECachePolicy::SkipData);
1719   Объявляет — FRequestTimer RequestTimer(RequestStats);
1720   Если (!(bHasValue && ValueKey == Request.Key && ValueId == Request.Id) || ValueReader.HasSource() < !bExistsOnly)
1722     Вызывает ValueReader.ResetSource()
1723     Вызывает ValueAr.Reset()
1724     Записывает в ValueKey значение {}
1725     Вызывает ValueId.Reset()
1726     Вызывает Value.Reset()
1727     Записывает в bHasValue значение false
1728     Если (Request.Id.IsValid())
1730       Если (!(Record && Record.Get().GetKey() == Request.Key))
1732         Объявляет — FCacheRecordPolicyBuilder PolicyBuilder(ECachePolicy::None);
1733         Вызывает PolicyBuilder.AddValuePolicy(Request.Id, Request.Policy)
1734         Вызывает Record.Reset()
1735         Записывает в Record значение GetCacheRecordOnly(Request.Name, Request.Key, PolicyBuilder.Build(), RequestStats)
1737       Если (Record)
1739         Если (const FValueWithId& ValueWithId = Record.Get().GetValue(Request.Id))
1741           Записывает в Value значение ValueWithId
1742           Записывает в ValueId значение Request.Id
1743           Записывает в ValueKey значение Request.Key
1744           Записывает в bHasValue значение GetCacheContent(Request.Name, Request.Key, ValueId, Value, Request.Policy, ValueReader, ValueAr, RequestStats)
1748     Иначе
1750       Записывает в ValueKey значение Request.Key
1751       Записывает в bHasValue значение GetCacheValueOnly(Request.Name, Request.Key, Request.Policy, Value, RequestStats)
1752       Если (bHasValue)
1754         Записывает в bHasValue значение GetCacheContent(Request.Name, Request.Key, Request.Id, Value, Request.Policy, ValueReader, ValueAr, RequestStats)
1758   Если (bHasValue)
1760     Объявляет — const uint64 RawOffset = FMath::Min(Value.GetRawSize(), Request.RawOffset);
1761     Записывает в RawSize значение FMath::Min(Value.GetRawSize() - RawOffset, Request.RawSize)
1762     Вызывает TRACE_COUNTER_INCREMENT(FileSystemDDC_GetHit)
1763     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesRead, RequestStats.PhysicalReadSize)
1764     Вызывает TRACE_COUNTER_ADD(FileSystemDDC_BytesWritten, RequestStats.PhysicalWriteSize)
1765     Если (!bExistsOnly)
1767       Записывает в Buffer значение ValueReader.Decompress(RawOffset, RawSize)
1768       Обновляет RequestStats.LogicalReadSize операцией += с Buffer.GetSize()
1769       Если (!Buffer)
1771         Вызывает UE_LOGFMT(LogDerivedDataCache, Display, "{Cache}: Cache miss with corrupted value {Id} with hash {RawHash} for {Key} from '{Name}'", CachePath, Request.Id, Value.GetRawHash(), Request.Key, Request.Name)
1774         Вызывает DeleteCacheContent(Request.Name, Value, ValueReader, ValueAr)
1777     Объявляет — const bool bRawHashMatches = Request.RawHash.IsZero() || Request.RawHash == Value.GetRawHash();
1778     Записывает в Status значение bRawHashMatches && (bExistsOnly || Buffer.GetSize() == RawSize) ? EStatus::Ok : EStatus::Error
1779     Вызывает UE_CLOGFMT(!bRawHashMatches, LogDerivedDataCache, Verbose, "{Cache}: Cache miss with mismatched value {Id} received hash {ReceivedHash} when expected hash {RawHash} for {Key} from '{Name}'", CachePath, Request.Id, Value.GetRawHash(), Request.RawHash, Request.Key, Request.Name)
1784   Записывает в RequestStats.Status значение Status
1785   Вызывает StoreStats->AddRequest(RequestStats)
1786   Вызывает UE_CLOGF(Status == EStatus::Ok, LogDerivedDataCache, Verbose, "%ls: Cache hit for %ls from '%ls'", *CachePath, *WriteToString<96>(Request.Key, '/', Request.Id), *Request.Name)
1788   Вызывает OnComplete({Request.Name, Request.Key, Request.Id, Request.RawOffset, RawSize, Value.GetRawHash(), MoveTemp(Buffer), Request.UserData, Status})
```

<a id="sym-942808"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1793 · function

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::PutCacheRecord(const FStringView Name,const FCacheRecord & Record,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

AST · строки 1793–1985

```
1799 Объявляет — const bool bLocalDeactivatedForPerformance = IsDeactivatedForPerformance();
1800 Если (bLocalDeactivatedForPerformance || bReadOnly)
1802   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%.*ls' because this cache store is %ls", *CachePath, *WriteToString<96>(Record.GetKey()), Name.Len(), Name.GetData(), bLocalDeactivatedForPerformance ? TEXT("deactivated due to low performance") : TEXT("read-only"))
1809   Возвращает {}
1812 Объявляет — const FCacheKey& Key = Record.GetKey();
1813 Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
1816 Объявляет — const ECachePolicy StoreFlag = bRemote ? ECachePolicy::StoreRemote : ECachePolicy::StoreLocal;
1817 Если (!EnumHasAnyFlags(RecordPolicy, StoreFlag))
1819   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%.*ls' due to cache policy", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1821   Возвращает {}
1824 Объявляет — TStringBuilder<256> Path;
1825 Вызывает BuildCachePackagePath(Key, Path)
1828 Объявляет — FOptionalCacheRecord ExistingRecord;
1829 Объявляет — FCbPackage ExistingPackage;
1830 Объявляет — const ECachePolicy QueryFlag = bRemote ? ECachePolicy::QueryRemote : ECachePolicy::QueryLocal;
1831 Объявляет — bool bReplaceExisting = !EnumHasAnyFlags(RecordPolicy, QueryFlag);
1832 Объявляет — bool bSavePackage = bReplaceExisting;
1833 Если (const bool bLoadPackage = !bReplaceExisting || !Algo::AllOf(Record.GetValues(), &FValue::HasData))
1837   Обновляет bSavePackage операцией |= с !LoadFileWithHash(Path, Name, Stats, [&ExistingPackage](FArchive& Ar) { ExistingPackage.TryLoad(Ar); })
1838   Если (!bSavePackage)
1841     Записывает в ExistingRecord значение FCacheRecord::Load(ExistingPackage)
1842     Обновляет bSavePackage операцией |= с !ExistingRecord
1843     Если (ExistingRecord && !Algo::Compare(ExistingRecord.Get().GetValues(), Record.GetValues()))
1846       Объявляет — const bool bReportConflicts = !EnumHasAnyFlags(Policy.GetBasePolicy(), ECachePolicy::NonDeterministic) && Algo::NoneOf(Policy.GetValuePolicies(), [](const FCacheValuePolicy& Value) { return EnumHasAnyFlags(Value.Policy, ECachePolicy::NonDeterministic); });
1848       Объявляет — const auto MakeCompareValue = [&Policy](const FValueWithId& Value) -> FValueWithId { return !EnumHasAnyFlags(Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? Value : FValueWithId(Value.GetId(), FIoHash::Zero, 0); };
1853       Вызывает UE_CLOGF(bReportConflicts && !Algo::CompareBy(ExistingRecord.Get().GetValues(), Record.GetValues(), MakeCompareValue), LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic record for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
1856       Объявляет — const auto HasValueContent = [this, Name, &Key, &Stats](const FValueWithId& Value) -> bool { if (!Value.HasData() && !GetCacheContentExists(Key, Value.GetRawHash(), Stats)) { UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache put of non-deterministic record will overwrite existing record due to " "missing value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), Name.Len(), Name.GetData()); return false; } return true; };
1870       Обновляет bSavePackage операцией |= с !Algo::AllOf(ExistingRecord.Get().GetValues(), HasValueContent)
1872     Обновляет bReplaceExisting операцией |= с bSavePackage
1877 Объявляет — FCbPackage Package = Record.Save();
1878 Объявляет — TArray<FCompressedBuffer, TInlineAllocator<8>> ExternalContent;
1879 Если (ExistingPackage && !bSavePackage)
1882   Объявляет — TArray<FCompressedBuffer, TInlineAllocator<8>> AllContent;
1883   Вызывает Algo::Transform(Package.GetAttachments(), AllContent, &FCbAttachment::AsCompressedBinary)
1884   Перебор — for (FCompressedBuffer& Content : AllContent)
1886     Объявляет — const FIoHash RawHash = Content.GetRawHash();
1887     Если (!ExistingPackage.FindAttachment(RawHash))
1889       Вызывает Package.RemoveAttachment(RawHash)
1890       Вызывает ExternalContent.Add(MoveTemp(Content))
1894 Иначе
1897   Если (ExistingPackage)
1899     Перебор — for (const FValue& Value : Record.GetValues())
1901       Если (!Value.HasData())
1903         Если (const FCbAttachment* Attachment = ExistingPackage.FindAttachment(Value.GetRawHash()))
1905           Вызывает Package.AddAttachment(*Attachment)
1912   Объявляет — TArray<FCompressedBuffer, TInlineAllocator<8>> AllContent;
1913   Вызывает Algo::Transform(Package.GetAttachments(), AllContent, &FCbAttachment::AsCompressedBinary)
1914   Объявляет — uint64 TotalSize = Algo::TransformAccumulate(AllContent, &FCompressedBuffer::GetCompressedSize, uint64(0));
1915   Объявляет — const uint64 MaxSize = (Record.GetValues().Num() == 1 ? MaxValueSizeKB : MaxRecordSizeKB) * 1024;
1916   Если (TotalSize > MaxSize)
1918     Вызывает Algo::StableSortBy(AllContent, &FCompressedBuffer::GetCompressedSize, TGreater<>())
1919     Перебор — for (FCompressedBuffer& Content : AllContent)
1921       Объявляет — const uint64 CompressedSize = Content.GetCompressedSize();
1922       Вызывает Package.RemoveAttachment(Content.GetRawHash())
1923       Вызывает ExternalContent.Add(MoveTemp(Content))
1924       Обновляет TotalSize операцией -= с CompressedSize
1925       Если (TotalSize <= MaxSize)
1927         Выходит из ближайшего цикла или switch — break;
1934 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord))
1936   Перебор — for (const FValueWithId& Value : Record.GetValues())
1938     Если (!Value.HasData() && !ExistingPackage.FindAttachment(Value.GetRawHash()) && !GetCacheContentExists(Key, Value.GetRawHash(), Stats))
1942       Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed due to missing value %ls with hash %ls for put of %ls from '%.*ls'", *CachePath, *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1946       Возвращает {}
1952 Перебор — for (FCompressedBuffer& Content : ExternalContent)
1954   Если (!PutCacheContent(Name, Content, Stats))
1956     Возвращает {}
1961 Объявляет — const auto WritePackage = [&Package](FArchive& Ar) { Package.Save(Ar); };
1962 Если (bSavePackage)
1964   Если (!SaveFileWithHash(Path, Name, Stats, WritePackage, bReplaceExisting))
1966     Возвращает {}
1968   Если (const FCbObject& Meta = Record.GetMeta())
1970     Обновляет Stats.LogicalWriteSize операцией += с Meta.GetSize()
1972   Обновляет Stats.LogicalWriteSize операцией += с Algo::TransformAccumulate(Package.GetAttachments(), [](const FCbAttachment& Attachment) { return Attachment.AsCompressedBinary().GetRawSize(); }, uint64(0))
1976 Если (AccessLogWriter)
1978   Вызывает AccessLogWriter->Append(Key, Path)
1982 Объявляет — EStatus Status;
1983 Объявляет — const FCacheRecordPolicy GetPolicy = Policy.Transform([](ECachePolicy P) { return P | ECachePolicy::Query; });
1984 Возвращает GetCacheRecordContent(Name, bSavePackage ? Record : ExistingRecord.Get(), GetPolicy, Status, Stats)
```

<a id="sym-942809"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0902

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1837 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0902(FArchive& Ar)
```

Лямбда AST · строки 1837–1837

```
1837 Захват лямбды — [&ExistingPackage]
1837 Вызывает ExistingPackage.TryLoad(Ar)
```

<a id="sym-942810"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0a02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1847 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0a02(const FCacheValuePolicy& Value)
```

Лямбда AST · строки 1847–1847

```
1847 Захват лямбды — []
1847 Возвращает EnumHasAnyFlags(Value.Policy, ECachePolicy::NonDeterministic)
```

<a id="sym-942811"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0b02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1849 · function

```
FValueWithId UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0b02(const FValueWithId& Value)
```

Лямбда AST · строки 1849–1852

```
1848 Захват лямбды — [&Policy]
1850 Возвращает !EnumHasAnyFlags(Policy.GetValuePolicy(Value.GetId()), ECachePolicy::NonDeterministic) ? Value : FValueWithId(Value.GetId(), FIoHash::Zero, 0)
```

<a id="sym-942812"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0c02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1857 · function

```
bool UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0c02(const FValueWithId& Value)
```

Лямбда AST · строки 1857–1868

```
1856 Захват лямбды — [this, Name, &Key, &Stats]
1858 Если (!Value.HasData() && !GetCacheContentExists(Key, Value.GetRawHash(), Stats))
1860   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache put of non-deterministic record will overwrite existing record due to " "missing value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<32>(Value.GetId()), *WriteToString<48>(Value.GetRawHash()), *WriteToString<96>(Key), Name.Len(), Name.GetData())
1865   Возвращает false
1867 Возвращает true
```

<a id="sym-942813"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0d02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1961 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0d02(FArchive& Ar)
```

Лямбда AST · строки 1961–1961

```
1961 Захват лямбды — [&Package]
1961 Вызывает Package.Save(Ar)
```

<a id="sym-942814"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0e02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1973 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0e02(const FCbAttachment& Attachment)
```

Лямбда AST · строки 1973–1973

```
1973 Захват лямбды — []
1973 Возвращает Attachment.AsCompressedBinary().GetRawSize()
```

<a id="sym-942815"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0f02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1983 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheRecord::__anon9540911b0f02(ECachePolicy P)
```

Лямбда AST · строки 1983–1983

```
1983 Захват лямбды — []
1983 Возвращает P | ECachePolicy::Query
```

<a id="sym-942816"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecordOnly

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 1987 · function

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::GetCacheRecordOnly(const FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,FRequestStats & Stats)
```

AST с фрагментами · строки 1987–2054

```
1994 Объявляет — const ECachePolicy QueryFlag = bRemote ? ECachePolicy::QueryRemote : ECachePolicy::QueryLocal;
1995 Объявляет — const bool bLocalDeactivatedForPerformance = IsDeactivatedForPerformance();
1996 Если (bLocalDeactivatedForPerformance || !EnumHasAnyFlags(Policy.GetRecordPolicy(), QueryFlag))
1998   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' %ls", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData(), bLocalDeactivatedForPerformance ? TEXT("because this cache store is deactivated due to low performance") : TEXT("due to cache policy"))
2006   Возвращает FOptionalCacheRecord()
2009 Объявляет — TStringBuilder<256> Path;
2010 Вызывает BuildCachePackagePath(Key, Path)
2012 Объявляет — bool bDeletePackage = true;
2013 Операция — ON_SCOPE_EXIT { if (bDeletePackage && !bReadOnly) { IFileManager::Get().Delete(*Path, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true); } }
2021 Объявляет — FOptionalCacheRecord Record;
2023 Объявляет — FCbPackage Package;
2024 Если (!LoadFileWithHash(Path, Name, Stats, [&Package](FArchive& Ar) { Package.TryLoad(Ar); }))
2026   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing package for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2028   Возвращает Record
2031 Если (ValidateCompactBinary(Package, ECbValidateMode::Default | ECbValidateMode::Package) != ECbValidateError::None)
2033   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2035   Возвращает Record
2038 Записывает в Record значение FCacheRecord::Load(Package)
2039 Если (Record.IsNull())
2041   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with record load failure for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2043   Возвращает Record
2047 Если (AccessLogWriter)
2049   Вызывает AccessLogWriter->Append(Key, Path)
2052 Записывает в bDeletePackage значение false
2053 Возвращает Record
```

<a id="sym-942817"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecordOnly::__anon9540911b1002

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2024 · function

```
UE::DerivedData::FFileSystemCacheStore::GetCacheRecordOnly::__anon9540911b1002(FArchive& Ar)
```

Лямбда AST · строки 2024–2024

```
2024 Захват лямбды — [&Package]
2024 Вызывает Package.TryLoad(Ar)
```

<a id="sym-942818"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecord

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2056 · function

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::GetCacheRecord(const FStringView Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

AST · строки 2056–2070

```
2063 Объявляет — FOptionalCacheRecord Record = GetCacheRecordOnly(Name, Key, Policy, Stats);
2064 Если (Record)
2066   Возвращает GetCacheRecordContent(Name, Record.Get(), Policy, OutStatus, Stats)
2068 Записывает в OutStatus значение EStatus::Error
2069 Возвращает Record
```

<a id="sym-942819"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheRecordContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2072 · function

```
FOptionalCacheRecord UE::DerivedData::FFileSystemCacheStore::GetCacheRecordContent(const FStringView Name,const FCacheRecord & Record,const FCacheRecordPolicy & Policy,EStatus & OutStatus,FRequestStats & Stats)
```

AST · строки 2072–2106

```
2079 Записывает в OutStatus значение EStatus::Ok
2081 Объявляет — const FCacheKey& Key = Record.GetKey();
2082 Объявляет — FCbObject Meta;
2083 Объявляет — TArray<FValueWithId> Values(Record.GetValues());
2085 Объявляет — const ECachePolicy RecordPolicy = Policy.GetRecordPolicy();
2086 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::SkipMeta))
2088   Записывает в Meta значение Record.GetMeta()
2091 Перебор — for (FValueWithId& Value : Values)
2093   Объявляет — const FValueId& Id = Value.GetId();
2094   Объявляет — const ECachePolicy ValuePolicy = Policy.GetValuePolicy(Id);
2095   Если (!GetCacheContent(Name, Key, Id, Value, ValuePolicy, Value, Stats))
2097     Записывает в OutStatus значение EStatus::Error
2098     Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::PartialRecord))
2100       Возвращает {}
2105 Возвращает FCacheRecord::CreateByMove(Key, MoveTemp(Meta), MoveTemp(Values))
```

<a id="sym-942820"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2108 · function

```
TOptional<FValue> UE::DerivedData::FFileSystemCacheStore::PutCacheValue(const FStringView Name,const FCacheKey & Key,const FValue & Value,const ECachePolicy Policy,FRequestStats & Stats)
```

AST · строки 2108–2276

```
2115 Объявляет — const bool bLocalDeactivatedForPerformance = IsDeactivatedForPerformance();
2116 Если (bLocalDeactivatedForPerformance || bReadOnly)
2118   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%.*ls' because this cache store is %ls", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData(), bLocalDeactivatedForPerformance ? TEXT("deactivated due to low performance") : TEXT("read-only"))
2127   Возвращает {}
2131 Объявляет — const ECachePolicy StoreFlag = bRemote ? ECachePolicy::StoreRemote : ECachePolicy::StoreLocal;
2132 Если (!EnumHasAnyFlags(Policy, StoreFlag))
2134   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped put of %ls from '%.*ls' due to cache policy", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2136   Возвращает {}
2140 Объявляет — FValue ExistingValue;
2141 Объявляет — FCbPackage ExistingPackage;
2142 Объявляет — TStringBuilder<256> Path;
2143 Вызывает BuildCachePackagePath(Key, Path)
2144 Объявляет — const ECachePolicy QueryFlag = bRemote ? ECachePolicy::QueryRemote : ECachePolicy::QueryLocal;
2145 Объявляет — bool bReplaceExisting = !EnumHasAnyFlags(Policy, QueryFlag);
2146 Объявляет — bool bSavePackage = bReplaceExisting;
2147 Если (const bool bLoadPackage = !bReplaceExisting || !Value.HasData())
2151   Обновляет bSavePackage операцией |= с !LoadFileWithHash(Path, Name, Stats, [&ExistingPackage](FArchive& Ar) { ExistingPackage.TryLoad(Ar); })
2152   Если (!bSavePackage)
2154     Объявляет — const FCbObjectView Object = ExistingPackage.GetObject();
2155     Объявляет — const FIoHash RawHash = Object["RawHash"].AsHash();
2156     Объявляет — const uint64 RawSize = Object["RawSize"].AsUInt64(MAX_uint64);
2157     Записывает в ExistingValue значение FValue(RawHash, RawSize)
2158     Если (RawHash.IsZero() || RawSize == MAX_uint64)
2161       Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache put found invalid existing value for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2163       Записывает в bSavePackage значение true
2165     Иначе
2165       Если (!(RawHash == Value.GetRawHash() && RawSize == Value.GetRawSize()))
2168         Вызывает UE_CLOGF(!EnumHasAnyFlags(Policy, ECachePolicy::NonDeterministic), LogDerivedDataCache, Display, "%ls: Cache put found non-deterministic value " "with new hash %ls and existing hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<48>(Value.GetRawHash()), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
2173         Если (!ExistingPackage.FindAttachment(RawHash) && !GetCacheContentExists(Key, RawHash, Stats))
2176           Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Cache put of non-deterministic value will overwrite existing value due to " "missing value with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
2180           Записывает в bSavePackage значение true
2183     Обновляет bReplaceExisting операцией |= с bSavePackage
2188 Объявляет — FCbPackage Package;
2189 Объявляет — uint64 LogicalPackageSize = 0;
2190 Объявляет — TArray<FCompressedBuffer, TInlineAllocator<1>> ExternalContent;
2191 Если (ExistingPackage && !bSavePackage)
2193   Если (Value.HasData() && !ExistingPackage.FindAttachment(Value.GetRawHash()))
2195     Вызывает ExternalContent.Add(Value.GetData())
2198 Иначе
2200   Объявляет — FCbWriter Writer;
2201   Вызывает Writer.BeginObject()
2202   Вызывает Writer.AddBinaryAttachment("RawHash", Value.GetRawHash())
2203   Вызывает Writer.AddInteger("RawSize", Value.GetRawSize())
2204   Вызывает Writer.EndObject()
2206   Вызывает Package.SetObject(Writer.Save().AsObject())
2207   Если (!Value.HasData())
2210     Если (!GetCacheContentExists(Key, Value.GetRawHash(), Stats))
2212       Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache put failed due to missing data for put of %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2214       Возвращает {}
2217   Иначе
2217     Если (Value.GetData().GetCompressedSize() <= MaxValueSizeKB * 1024)
2220       Обновляет LogicalPackageSize операцией += с Value.GetRawSize()
2221       Вызывает Package.AddAttachment(FCbAttachment(Value.GetData()))
2223     Иначе
2225       Вызывает ExternalContent.Add(Value.GetData())
2230 Перебор — for (FCompressedBuffer& Content : ExternalContent)
2232   Если (!PutCacheContent(Name, Content, Stats))
2234     Возвращает {}
2239 Объявляет — const auto WritePackage = [&Package](FArchive& Ar) { Package.Save(Ar); };
2240 Если (bSavePackage)
2242   Если (!SaveFileWithHash(Path, Name, Stats, WritePackage, bReplaceExisting))
2244     Возвращает {}
2246   Обновляет Stats.LogicalWriteSize операцией += с LogicalPackageSize
2249 Если (AccessLogWriter)
2251   Вызывает AccessLogWriter->Append(Key, Path)
2255 Если (!bSavePackage)
2257   Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
2259     Возвращает ExistingValue
2261   Если (const FCbAttachment* const Attachment = ExistingPackage.FindAttachment(ExistingValue.GetRawHash()))
2263     Объявляет — const FCompressedBuffer& Data = Attachment->AsCompressedBinary();
2264     Если (Data.GetRawHash() == ExistingValue.GetRawHash() && Data.GetRawSize() == ExistingValue.GetRawSize())
2266       Возвращает FValue(Data)
2270 Объявляет — FValue OutValue;
2271 Если (GetCacheContent(Name, Key, {}, bSavePackage ? Value : ExistingValue, Policy | ECachePolicy::Query, OutValue, Stats))
2273   Возвращает OutValue
2275 Возвращает {}
```

<a id="sym-942821"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheValue::__anon9540911b1102

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2151 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheValue::__anon9540911b1102(FArchive& Ar)
```

Лямбда AST · строки 2151–2151

```
2151 Захват лямбды — [&ExistingPackage]
2151 Вызывает ExistingPackage.TryLoad(Ar)
```

<a id="sym-942822"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheValue::__anon9540911b1202

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2239 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheValue::__anon9540911b1202(FArchive& Ar)
```

Лямбда AST · строки 2239–2239

```
2239 Захват лямбды — [&Package]
2239 Вызывает Package.Save(Ar)
```

<a id="sym-942823"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheValueOnly

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2278 · function

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheValueOnly(const FStringView Name,const FCacheKey & Key,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST с фрагментами · строки 2278–2362

```
2286 Объявляет — const ECachePolicy QueryFlag = bRemote ? ECachePolicy::QueryRemote : ECachePolicy::QueryLocal;
2287 Объявляет — const bool bLocalDeactivatedForPerformance = IsDeactivatedForPerformance();
2288 Если (bLocalDeactivatedForPerformance || !EnumHasAnyFlags(Policy, QueryFlag))
2290   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%.*ls' %ls", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData(), bLocalDeactivatedForPerformance ? TEXT("because this cache store is deactivated due to low performance") : TEXT("due to cache policy"))
2298   Возвращает false
2301 Объявляет — TStringBuilder<256> Path;
2302 Вызывает BuildCachePackagePath(Key, Path)
2304 Объявляет — bool bDeletePackage = true;
2305 Операция — ON_SCOPE_EXIT { if (bDeletePackage && !bReadOnly) { IFileManager::Get().Delete(*Path, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true); } }
2313 Объявляет — FCbPackage Package;
2314 Если (!LoadFileWithHash(Path, Name, Stats, [&Package](FArchive& Ar) { Package.TryLoad(Ar); }))
2316   Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing package for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2318   Возвращает false
2321 Если (ValidateCompactBinary(Package, ECbValidateMode::Default | ECbValidateMode::Package) != ECbValidateError::None)
2323   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid package for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2325   Возвращает false
2328 Объявляет — const FCbObjectView Object = Package.GetObject();
2329 Объявляет — const FIoHash RawHash = Object["RawHash"].AsHash();
2330 Объявляет — const uint64 RawSize = Object["RawSize"].AsUInt64(MAX_uint64);
2331 Если (RawHash.IsZero() || RawSize == MAX_uint64)
2333   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2335   Возвращает false
2338 Если (const FCbAttachment* const Attachment = Package.FindAttachment(RawHash))
2340   Объявляет — const FCompressedBuffer& Data = Attachment->AsCompressedBinary();
2341   Если (Data.GetRawHash() != RawHash || Data.GetRawSize() != RawSize)
2343     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with invalid value attachment for %ls from '%.*ls'", *CachePath, *WriteToString<96>(Key), Name.Len(), Name.GetData())
2346     Возвращает false
2348   Записывает в OutValue значение FValue(Data)
2350 Иначе
2352   Записывает в OutValue значение FValue(RawHash, RawSize)
2355 Если (AccessLogWriter)
2357   Вызывает AccessLogWriter->Append(Key, Path)
2360 Записывает в bDeletePackage значение false
2361 Возвращает true
```

<a id="sym-942824"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheValueOnly::__anon9540911b1302

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2314 · function

```
UE::DerivedData::FFileSystemCacheStore::GetCacheValueOnly::__anon9540911b1302(FArchive& Ar)
```

Лямбда AST · строки 2314–2314

```
2314 Захват лямбды — [&Package]
2314 Вызывает Package.TryLoad(Ar)
```

<a id="sym-942825"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheValue

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2364 · function

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheValue(const FStringView Name,const FCacheKey & Key,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats)
```

AST · строки 2364–2372

```
2371 Возвращает GetCacheValueOnly(Name, Key, Policy, OutValue, Stats) && GetCacheContent(Name, Key, {}, OutValue, Policy, OutValue, Stats)
```

<a id="sym-942826"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2374 · function

```
bool UE::DerivedData::FFileSystemCacheStore::PutCacheContent(const FStringView Name,const FCompressedBuffer & Content,FRequestStats & Stats) const
```

AST · строки 2374–2396

```
2379 Объявляет — const FIoHash& RawHash = Content.GetRawHash();
2380 Объявляет — TStringBuilder<256> Path;
2381 Вызывает BuildCacheContentPath(RawHash, Path)
2382 Объявляет — const auto WriteContent = [&Content](FArchive& Ar) { Content.Save(Ar); };
2383 Если (!FileExists(Path, Stats))
2385   Если (!SaveFileWithHash(Path, Name, Stats, WriteContent))
2387     Возвращает false
2389   Обновляет Stats.LogicalWriteSize операцией += с Content.GetRawSize()
2391 Если (AccessLogWriter)
2393   Вызывает AccessLogWriter->Append(RawHash, Path)
2395 Возвращает true
```

<a id="sym-942827"></a>

## UE::DerivedData::FFileSystemCacheStore::PutCacheContent::__anon9540911b1402

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2382 · function

```
UE::DerivedData::FFileSystemCacheStore::PutCacheContent::__anon9540911b1402(FArchive& Ar)
```

Лямбда AST · строки 2382–2382

```
2382 Захват лямбды — [&Content]
2382 Вызывает Content.Save(Ar)
```

<a id="sym-942828"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContentExists

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2398 · function

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheContentExists(const FCacheKey & Key,const FIoHash & RawHash,FRequestStats & Stats) const
```

AST · строки 2398–2403

```
2400 Объявляет — TStringBuilder<256> Path;
2401 Вызывает BuildCacheContentPath(RawHash, Path)
2402 Возвращает FileExists(Path, Stats)
```

<a id="sym-942829"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2405 · function

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FValue & OutValue,FRequestStats & Stats) const
```

AST · строки 2405–2470

```
2414 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
2416   Записывает в OutValue значение Value.RemoveData()
2417   Возвращает true
2420 Если (Value.HasData())
2422   Записывает в OutValue значение ApplySkipPolicy(Value, Policy)
2423   Возвращает true
2426 Объявляет — const FIoHash& RawHash = Value.GetRawHash();
2428 Объявляет — TStringBuilder<256> Path;
2429 Вызывает BuildCacheContentPath(RawHash, Path)
2430 Если (EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
2432   Если (FileExists(Path, Stats))
2434     Если (AccessLogWriter)
2436       Вызывает AccessLogWriter->Append(RawHash, Path)
2438     Записывает в OutValue значение Value
2439     Возвращает true
2442 Иначе
2444   Объявляет — FCompressedBuffer CompressedBuffer;
2445   Если (LoadFileWithHash(Path, Name, Stats, [&CompressedBuffer](FArchive& Ar) { CompressedBuffer = FCompressedBuffer::Load(Ar); }))
2447     Если (CompressedBuffer.GetRawHash() == RawHash)
2449       Если (AccessLogWriter)
2451         Вызывает AccessLogWriter->Append(RawHash, Path)
2453       Записывает в OutValue значение FValue(MoveTemp(CompressedBuffer))
2454       Возвращает true
2456     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<32>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
2460     Вызывает DeleteCacheContent(Name, Value)
2461     Возвращает false
2465 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
2469 Возвращает false
```

<a id="sym-942830"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent::__anon9540911b1502

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2445 · function

```
UE::DerivedData::FFileSystemCacheStore::GetCacheContent::__anon9540911b1502(FArchive& Ar)
```

Лямбда AST · строки 2445–2445

```
2445 Захват лямбды — [&CompressedBuffer]
2445 Записывает в CompressedBuffer значение FCompressedBuffer::Load(Ar)
```

<a id="sym-942831"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2472 · function

```
bool UE::DerivedData::FFileSystemCacheStore::GetCacheContent(const FStringView Name,const FCacheKey & Key,const FValueId & Id,const FValue & Value,const ECachePolicy Policy,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive,FRequestStats & Stats) const
```

AST · строки 2472–2564

```
2482 Операция — class FStatsArchive final : TUniquePtr<FArchive>, public FArchiveProxy { public: FStatsArchive(FArchive& InArchive, FRequestStats& InStats) : TUniquePtr<FArchive>(&InArchive) , FArchiveProxy(InArchive) , Stats(InStats) { } void Serialize(void* V, int64 Length) final { Stats.PhysicalReadSize += uint64(Length); FArchiveProxy::Serialize(V, Length); } private: FRequestStats& Stats; }
2502 Если (!EnumHasAnyFlags(Policy, ECachePolicy::Query))
2504   Возвращает true
2507 Если (Value.HasData())
2509   Если (!EnumHasAnyFlags(Policy, ECachePolicy::SkipData))
2511     Вызывает Reader.SetSource(Value.GetData())
2513   Вызывает OutArchive.Reset()
2514   Возвращает true
2517 Объявляет — const FIoHash& RawHash = Value.GetRawHash();
2519 Объявляет — TStringBuilder<256> Path;
2520 Вызывает BuildCacheContentPath(RawHash, Path)
2521 Если (EnumHasAllFlags(Policy, ECachePolicy::SkipData))
2523   Если (FileExists(Path, Stats))
2525     Если (AccessLogWriter)
2527       Вызывает AccessLogWriter->Append(RawHash, Path)
2529     Возвращает true
2532 Иначе
2534   Записывает в OutArchive значение OpenFileRead(Path, Name, Stats)
2535   Если (OutArchive)
2537     Вызывает OutArchive.Reset(new FStatsArchive(*OutArchive.Release(), Stats))
2538     Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Opened %ls from '%.*ls'", *CachePath, *Path, Name.Len(), Name.GetData())
2541     Вызывает Reader.SetSource(*OutArchive)
2542     Если (Reader.GetRawHash() == RawHash)
2544       Если (AccessLogWriter)
2546         Вызывает AccessLogWriter->Append(RawHash, Path)
2548       Возвращает true
2550     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache miss with corrupted value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
2554     Вызывает DeleteCacheContent(Name, Value, Reader, OutArchive)
2555     Возвращает false
2559 Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "%ls: Cache miss with missing value %ls with hash %ls for %ls from '%.*ls'", *CachePath, *WriteToString<16>(Id), *WriteToString<48>(RawHash), *WriteToString<96>(Key), Name.Len(), Name.GetData())
2563 Возвращает false
```

<a id="sym-942832"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent::FStatsArchive::FStatsArchive

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2485 · function

```
UE::DerivedData::FFileSystemCacheStore::GetCacheContent::FStatsArchive::FStatsArchive(FArchive & InArchive,FRequestStats & InStats)
```

AST · строки 2485–2490

```
2486 Инициализирует — : TUniquePtr<FArchive>(&InArchive) , FArchiveProxy(InArchive) , Stats(InStats)
2489 Пустое тело функции.
```

<a id="sym-942833"></a>

## UE::DerivedData::FFileSystemCacheStore::GetCacheContent::FStatsArchive::Serialize

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2492 · function

```
void UE::DerivedData::FFileSystemCacheStore::GetCacheContent::FStatsArchive::Serialize(void * V,int64 Length)
```

AST · строки 2492–2496

```
2494 Обновляет Stats.PhysicalReadSize операцией += с uint64(Length)
2495 Вызывает FArchiveProxy::Serialize(V, Length)
```

<a id="sym-942834"></a>

## UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2566 · function

```
void UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent(const FStringView Name,const FValue & Value) const
```

AST · строки 2566–2577

```
2568 Если (!bReadOnly)
2570   Объявляет — TStringBuilder<256> Path;
2571   Вызывает BuildCacheContentPath(Value.GetRawHash(), Path)
2572   Если (IFileManager::Get().Delete(*Path, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true))
2574     Вызывает UE_LOGFMT(LogDerivedDataCache, VeryVerbose, "{Cache}: Deleted {Path} from '{Name}'", CachePath, Path, Name)
```

<a id="sym-942835"></a>

## UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2579 · function

```
void UE::DerivedData::FFileSystemCacheStore::DeleteCacheContent(const FStringView Name,const FValue & Value,FCompressedBufferReader & Reader,TUniquePtr<FArchive> & OutArchive) const
```

AST · строки 2579–2591

```
2585 Если (OutArchive)
2587   Вызывает Reader.ResetSource()
2588   Вызывает OutArchive.Reset()
2590 Вызывает DeleteCacheContent(Name, Value)
```

<a id="sym-942836"></a>

## UE::DerivedData::FFileSystemCacheStore::BuildCachePackagePath

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2593 · function

```
void UE::DerivedData::FFileSystemCacheStore::BuildCachePackagePath(const FCacheKey & CacheKey,FStringBuilderBase & Path) const
```

AST · строки 2593–2597

```
2595 Операция — Path << CachePath << TEXT('/')
2596 Вызывает BuildPathForCachePackage(CacheKey, Path)
```

<a id="sym-942837"></a>

## UE::DerivedData::FFileSystemCacheStore::BuildCacheContentPath

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2599 · function

```
void UE::DerivedData::FFileSystemCacheStore::BuildCacheContentPath(const FIoHash & RawHash,FStringBuilderBase & Path) const
```

AST · строки 2599–2603

```
2601 Операция — Path << CachePath << TEXT('/')
2602 Вызывает BuildPathForCacheContent(RawHash, Path)
```

<a id="sym-942838"></a>

## UE::DerivedData::FFileSystemCacheStore::SaveFileWithHash

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2605 · function

```
bool UE::DerivedData::FFileSystemCacheStore::SaveFileWithHash(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats,const TFunctionRef<void (FArchive &)> WriteFunction,const bool bReplaceExisting) const
```

AST · строки 2605–2619

```
2612 Возвращает SaveFile(Path, DebugName, Stats, [&WriteFunction](FArchive& Ar) { THashingArchiveProxy<FBlake3> HashAr(Ar); WriteFunction(HashAr); FBlake3Hash Hash = HashAr.GetHash(); Ar << Hash; }, bReplaceExisting)
```

<a id="sym-942839"></a>

## UE::DerivedData::FFileSystemCacheStore::SaveFileWithHash::__anon9540911b1602

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2613 · function

```
UE::DerivedData::FFileSystemCacheStore::SaveFileWithHash::__anon9540911b1602(FArchive& Ar)
```

Лямбда AST · строки 2613–2618

```
2612 Захват лямбды — [&WriteFunction]
2614 Объявляет — THashingArchiveProxy<FBlake3> HashAr(Ar);
2615 Вызывает WriteFunction(HashAr)
2616 Объявляет — FBlake3Hash Hash = HashAr.GetHash();
2617 Операция — Ar << Hash
```

<a id="sym-942840"></a>

## UE::DerivedData::FFileSystemCacheStore::LoadFileWithHash

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2621 · function

```
bool UE::DerivedData::FFileSystemCacheStore::LoadFileWithHash(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats,const TFunctionRef<void (FArchive & Ar)> ReadFunction) const
```

AST · строки 2621–2644

```
2627 Возвращает LoadFile(Path, DebugName, Stats, [this, &Path, &DebugName, &ReadFunction](FArchive& Ar) { THashingArchiveProxy<FBlake3> HashAr(Ar); ReadFunction(HashAr); const FBlake3Hash Hash = HashAr.GetHash(); FBlake3Hash SavedHash; Ar << SavedHash; if (Hash != SavedHash && !Ar.IsError()) { Ar.SetError(); UE_LOGF(LogDerivedDataCache, Display, "%ls: File %ls from '%.*ls' is corrupted and has hash %ls when %ls is expected.", *CachePath, *Path, DebugName.Len(), DebugName.GetData(), *WriteToString<80>(Hash), *WriteToString<80>(SavedHash)); } })
```

<a id="sym-942841"></a>

## UE::DerivedData::FFileSystemCacheStore::LoadFileWithHash::__anon9540911b1702

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2628 · function

```
UE::DerivedData::FFileSystemCacheStore::LoadFileWithHash::__anon9540911b1702(FArchive& Ar)
```

Лямбда AST · строки 2628–2643

```
2627 Захват лямбды — [this, &Path, &DebugName, &ReadFunction]
2629 Объявляет — THashingArchiveProxy<FBlake3> HashAr(Ar);
2630 Вызывает ReadFunction(HashAr)
2631 Объявляет — const FBlake3Hash Hash = HashAr.GetHash();
2632 Объявляет — FBlake3Hash SavedHash;
2633 Операция — Ar << SavedHash
2635 Если (Hash != SavedHash && !Ar.IsError())
2637   Вызывает Ar.SetError()
2638   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: File %ls from '%.*ls' is corrupted and has hash %ls when %ls is expected.", *CachePath, *Path, DebugName.Len(), DebugName.GetData(), *WriteToString<80>(Hash), *WriteToString<80>(SavedHash))
```

<a id="sym-942842"></a>

## UE::DerivedData::FFileSystemCacheStore::SaveFile

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2646 · function

```
bool UE::DerivedData::FFileSystemCacheStore::SaveFile(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats,const TFunctionRef<void (FArchive &)> WriteFunction,const bool bReplaceExisting) const
```

AST с фрагментами · строки 2646–2701

```
2653 Объявляет — const double StartTime = FPlatformTime::Seconds();
2655 Объявляет — TStringBuilder<256> TempPath;
2656 Операция — TempPath << FPathViews::GetPath(Path) << TEXT("/Temp.") << FGuid::NewGuid()
2658 Объявляет — TUniquePtr<FArchive> Ar = OpenFileWrite(TempPath, DebugName, Stats);
2659 Если (!Ar)
2661   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Failed to open temp file %ls for writing when saving %ls from '%.*ls'. Error 0x%08x.", *CachePath, *TempPath, *Path, DebugName.Len(), DebugName.GetData(), FPlatformMisc::GetLastError())
2664   Возвращает false
2667 Вызывает WriteFunction(*Ar)
2668 Объявляет — const int64 WriteSize = Ar->Tell();
2670 Если (!Ar->Close() || WriteSize == 0 || WriteSize != IFileManager::Get().FileSize(*TempPath))
2672   Вызывает UE_LOG(LogDerivedDataCache, Warning, TEXT("%s: Failed to write to temp file %s when saving %s from '%.*s'. Error 0x%08x. " "File is %" INT64_FMT " bytes when %" INT64_FMT " bytes are expected."), *CachePath, *TempPath, *Path, DebugName.Len(), DebugName.GetData(), FPlatformMisc::GetLastError(), IFileManager::Get().FileSize(*TempPath), WriteSize)
2677   Вызывает IFileManager::Get().Delete(*TempPath, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true)
2678   Возвращает false
2681 Если (!IFileManager::Get().Move(*Path, *TempPath, bReplaceExisting, /*bEvenIfReadOnly*/ false, /*bAttributes*/ false, /*bDoNotRetryOrError*/ true))
2683   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Move collision when writing file %ls from '%.*ls'.", *CachePath, *Path, DebugName.Len(), DebugName.GetData())
2686   Вызывает IFileManager::Get().Delete(*TempPath, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true)
2689 Объявляет — const double WriteDuration = FPlatformTime::Seconds() - StartTime;
2690 Объявляет — const double WriteSpeed = WriteDuration > 0.001 ? (double(WriteSize) / WriteDuration) / (1024.0 * 1024.0) : 0.0;
2691 Вызывает UE_LOG(LogDerivedDataCache, VeryVerbose, TEXT("%s: Saved %s from '%.*s' (%" INT64_FMT " bytes, %.02f secs, %.2f MiB/s)"), *CachePath, *Path, DebugName.Len(), DebugName.GetData(), WriteSize, WriteDuration, WriteSpeed)
2695 Если (WriteSize > 0)
2697   Обновляет Stats.PhysicalWriteSize операцией += с uint64(WriteSize)
2700 Возвращает true
```

<a id="sym-942843"></a>

## UE::DerivedData::FFileSystemCacheStore::LoadFile

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2703 · function

```
bool UE::DerivedData::FFileSystemCacheStore::LoadFile(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats,const TFunctionRef<void (FArchive & Ar)> ReadFunction) const
```

AST с фрагментами · строки 2703–2756

```
2709 Объявляет — const double StartTime = FPlatformTime::Seconds();
2711 Объявляет — TUniquePtr<FArchive> Ar = OpenFileRead(Path, DebugName, Stats);
2712 Если (!Ar)
2714   Возвращает false
2717 Вызывает ReadFunction(*Ar)
2718 Объявляет — const int64 ReadSize = Ar->Tell();
2719 Объявляет — const bool bError = !Ar->Close();
2721 Если (bError)
2723   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Failed to load file %ls from '%.*ls'.", *CachePath, *Path, DebugName.Len(), DebugName.GetData())
2727   Если (!bReadOnly)
2729     Вызывает IFileManager::Get().Delete(*Path, /*bRequireExists*/ false, /*bEvenReadOnly*/ false, /*bQuiet*/ true)
2732 Иначе
2734   Объявляет — const double ReadDuration = FPlatformTime::Seconds() - StartTime;
2735   Объявляет — const double ReadSpeed = ReadDuration > 0.001 ? (double(ReadSize) / ReadDuration) / (1024.0 * 1024.0) : 0.0;
2737   Вызывает UE_LOG(LogDerivedDataCache, VeryVerbose, TEXT("%s: Loaded %s from '%.*s' (%" INT64_FMT " bytes, %.02f secs, %.2f MiB/s)"), *CachePath, *Path, DebugName.Len(), DebugName.GetData(), ReadSize, ReadDuration, ReadSpeed)
2741   Если (!GIsBuildMachine && ReadDuration > 5.0)
2744     Вызывает UE_CLOG(ReadSpeed < 0.5, LogDerivedDataCache, Warning, TEXT("%s: Loading %s from '%.*s' is very slow (%.2f MiB/s); consider disabling this cache store."), *CachePath, *Path, DebugName.Len(), DebugName.GetData(), ReadSpeed)
2750 Если (ReadSize > 0)
2752   Обновляет Stats.PhysicalReadSize операцией += с uint64(ReadSize)
2755 Возвращает !bError && ReadSize > 0
```

<a id="sym-942844"></a>

## UE::DerivedData::FFileSystemCacheStore::OpenFileWrite

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2758 · function

```
TUniquePtr<FArchive> UE::DerivedData::FFileSystemCacheStore::OpenFileWrite(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats) const
```

AST с фрагментами · строки 2758–2773

```
2760 Объявляет — const FMonotonicTimePoint StartTime = FMonotonicTimePoint::Now();
2761 Операция — ON_SCOPE_EXIT { Stats.AddLatency(FMonotonicTimePoint::Now() - StartTime); }
2764 Объявляет — constexpr int32 MaxAttemptCount = 3;
2765 Цикл — for (int32 AttemptCount = 0; AttemptCount < MaxAttemptCount; ++AttemptCount)
2767   Если (TUniquePtr<FArchive> Ar{IFileManager::Get().CreateFileWriter(*Path, FILEWRITE_Silent)})
2769     Возвращает Ar
2772 Возвращает nullptr
```

<a id="sym-942845"></a>

## UE::DerivedData::FFileSystemCacheStore::OpenFileRead

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2775 · function

```
TUniquePtr<FArchive> UE::DerivedData::FFileSystemCacheStore::OpenFileRead(FStringBuilderBase & Path,const FStringView DebugName,FRequestStats & Stats) const
```

AST с фрагментами · строки 2775–2800

```
2779 Если (IsInGameThread() && FStringView(CachePath).StartsWith(TEXTVIEW("//"), ESearchCase::CaseSensitive))
2781   Объявляет — FRequestOwner AsyncOwner(EPriority::Normal);
2782   Вызывает Private::LaunchTaskInCacheThreadPool(AsyncOwner, [this, Path = MakeShared<TStringBuilder<256>>(InPlace, Path)]() mutable { FRequestStats UnusedStats; (void)FileExists(*Path, UnusedStats); })
2787   Вызывает AsyncOwner.KeepAlive()
2789 Иначе
2791   Если (!FileExists(Path, Stats))
2793     Возвращает nullptr
2797 Объявляет — const FMonotonicTimePoint StartTime = FMonotonicTimePoint::Now();
2798 Операция — ON_SCOPE_EXIT { Stats.AddLatency(FMonotonicTimePoint::Now() - StartTime); }
2799 Возвращает TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*Path, FILEREAD_Silent))
```

<a id="sym-942846"></a>

## UE::DerivedData::FFileSystemCacheStore::OpenFileRead::__anon9540911b1802

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2783 · function

```
UE::DerivedData::FFileSystemCacheStore::OpenFileRead::__anon9540911b1802()
```

Лямбда AST · строки 2783–2786

```
2782 Захват лямбды — [this, Path = MakeShared<TStringBuilder<256>>(InPlace, Path)]
2784 Объявляет — FRequestStats UnusedStats;
2785 Операция — (void)FileExists(*Path, UnusedStats)
```

<a id="sym-942847"></a>

## UE::DerivedData::FFileSystemCacheStore::FileExists

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2802 · function

```
bool UE::DerivedData::FFileSystemCacheStore::FileExists(FStringBuilderBase & Path,FRequestStats & Stats) const
```

AST · строки 2802–2816

```
2804 Объявляет — const FMonotonicTimePoint StartTime = FMonotonicTimePoint::Now();
2805 Объявляет — const FDateTime TimeStamp = IFileManager::Get().GetTimeStamp(*Path);
2806 Вызывает Stats.AddLatency(FMonotonicTimePoint::Now() - StartTime)
2807 Если (TimeStamp == FDateTime::MinValue())
2809   Возвращает false
2811 Если (bTouch || (!bReadOnly && (FDateTime::UtcNow() - TimeStamp).GetTotalDays() > (MaxFileAgeInDays / 4)))
2813   Вызывает IFileManager::Get().SetTimeStamp(*Path, FDateTime::UtcNow())
2815 Возвращает true
```

<a id="sym-942848"></a>

## UE::DerivedData::FFileSystemCacheStore::IsDeactivatedForPerformance

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2818 · function

```
bool UE::DerivedData::FFileSystemCacheStore::IsDeactivatedForPerformance()
```

AST · строки 2818–2932

```
2820 Если ((DeactivateAtMs <= 0.f) || !bDeactivatedForPerformance.load(std::memory_order_relaxed))
2822   Возвращает false
2827 Объявляет — FReadScopeLock ReadLock(PerformanceReEvaluationTaskLock);
2828 Если (PerformanceReEvaluationTask.IsValid())
2830   Если (PerformanceReEvaluationTask.IsCompleted())
2832     Объявляет — EPerformanceReEvaluationResult Result = PerformanceReEvaluationTask.GetResult().exchange( EPerformanceReEvaluationResult::Invalid, std::memory_order_relaxed);
2837     Если (Result != EPerformanceReEvaluationResult::Invalid)
2839       Вызывает LastPerformanceEvaluationTicks.store(FDateTime::UtcNow().GetTicks(), std::memory_order_relaxed)
2840       Объявляет — bool bLocalDeactivatedForPerformance = Result == EPerformanceReEvaluationResult::PerformanceDeactivate;
2843       Если (!bLocalDeactivatedForPerformance)
2846         Если (FFileSystemCacheStoreMaintainerParams* MaintainerParams = DeactivationDeferredMaintainerParams.Get())
2848           Записывает в Maintainer значение MakeUnique<FFileSystemCacheStoreMaintainer>(*MaintainerParams, CachePath, StoreOwner)
2849           Вызывает DeactivationDeferredMaintainerParams.Reset()
2851           Если (bDeactivationDeferredClean)
2853             Вызывает Maintainer->BoostPriority()
2854             Вызывает Maintainer->WaitForIdle()
2858         Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Performance has improved and meets minimum performance criteria. " "It will be reactivated now.", *CachePath)
2864       Вызывает bDeactivatedForPerformance.store(bLocalDeactivatedForPerformance, std::memory_order_relaxed)
2865       Вызывает UpdateStatus()
2866       Возвращает bLocalDeactivatedForPerformance
2869   Иначе
2872     Возвращает true
2878 Объявляет — FTimespan TimespanSinceLastPerfEval = FDateTime::UtcNow() - FDateTime(LastPerformanceEvaluationTicks.load(std::memory_order_relaxed));
2881 Если (TimespanSinceLastPerfEval > FTimespan::FromMinutes(1))
2883   Объявляет — FWriteScopeLock WriteLock(PerformanceReEvaluationTaskLock);
2890   Если (!PerformanceReEvaluationTask.IsValid() || (PerformanceReEvaluationTask.IsCompleted() && (PerformanceReEvaluationTask.GetResult().load(std::memory_order_relaxed) == EPerformanceReEvaluationResult::Invalid) ))
2896     Записывает в TimespanSinceLastPerfEval значение FDateTime::UtcNow() - FDateTime(LastPerformanceEvaluationTicks.load(std::memory_order_relaxed))
2899     Если (TimespanSinceLastPerfEval > FTimespan::FromMinutes(1))
2901       Записывает в PerformanceReEvaluationTask значение Tasks::Launch(TEXT("FFileSystemCacheStore::ReEvaluatePerformance"), [CachePath = this->CachePath, DeactivateAtMs = this->DeactivateAtMs]() -> std::atomic<EPerformanceReEvaluationResult> { check(DeactivateAtMs > 0.f); FDerivedDataCacheSpeedStats LocalSpeedStats; LocalSpeedStats.ReadSpeedMBs = 999; LocalSpeedStats.WriteSpeedMBs = 999; LocalSpeedStats.LatencyMS = 0; RunSpeedTest(CachePath, true /* bReadOnly */, true /* bSeekTimeOnly */, LocalSpeedStats.LatencyMS, LocalSpeedStats.ReadSpeedMBs, LocalSpeedStats.WriteSpeedMBs, nullptr, nullptr); if (LocalSpeedStats.LatencyMS >= DeactivateAtMs) { return EPerformanceReEvaluationResult::PerformanceDeactivate; } return EPerformanceReEvaluationResult::PerformanceActivate; })
2931 Возвращает true
```

<a id="sym-942849"></a>

## UE::DerivedData::FFileSystemCacheStore::IsDeactivatedForPerformance::__anon9540911b1902

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2904 · function

```
std::atomic<EPerformanceReEvaluationResult> UE::DerivedData::FFileSystemCacheStore::IsDeactivatedForPerformance::__anon9540911b1902()
```

Лямбда AST · строки 2904–2926

```
2902 Захват лямбды — [CachePath = this->CachePath, DeactivateAtMs = this->DeactivateAtMs]
2905 Вызывает check(DeactivateAtMs > 0.f)
2907 Объявляет — FDerivedDataCacheSpeedStats LocalSpeedStats;
2908 Записывает в LocalSpeedStats.ReadSpeedMBs значение 999
2909 Записывает в LocalSpeedStats.WriteSpeedMBs значение 999
2910 Записывает в LocalSpeedStats.LatencyMS значение 0
2912 Вызывает RunSpeedTest(CachePath, true /* bReadOnly */, true /* bSeekTimeOnly */, LocalSpeedStats.LatencyMS, LocalSpeedStats.ReadSpeedMBs, LocalSpeedStats.WriteSpeedMBs, nullptr, nullptr)
2921 Если (LocalSpeedStats.LatencyMS >= DeactivateAtMs)
2923   Возвращает EPerformanceReEvaluationResult::PerformanceDeactivate
2925 Возвращает EPerformanceReEvaluationResult::PerformanceActivate
```

<a id="sym-942850"></a>

## UE::DerivedData::FFileSystemCacheStore::UpdateStatus

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2934 · function

```
void UE::DerivedData::FFileSystemCacheStore::UpdateStatus()
```

AST · строки 2934–2947

```
2936 Если (StoreStats)
2938   Если (bDeactivatedForPerformance.load(std::memory_order_relaxed))
2940     Вызывает StoreStats->SetStatus(ECacheStoreStatusCode::Warning, NSLOCTEXT("DerivedDataCache", "DeactivatedForPerformance", "Deactivated for performance"))
2942   Иначе
2944     Вызывает StoreStats->SetStatus(ECacheStoreStatusCode::None, {})
```

<a id="sym-942851"></a>

## UE::DerivedData::FFileSystemCacheStore::RunInitialSpeedTest

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2949 · function

```
bool UE::DerivedData::FFileSystemCacheStore::RunInitialSpeedTest(const FFileSystemCacheStoreParams & Params,FDerivedDataCacheSpeedStats & OutSpeedStats)
```

AST · строки 2949–3003

```
2951 Операция — struct FSpeedTestState : public FRefCountedObject { FDerivedDataCacheSpeedStats SpeedStats; std::atomic<uint32> NumLatencyTestsCompleted = 0; std::atomic<bool> AbandonRequest = false; bool bResult = false; FManualResetEvent CompletionEvent; }
2960 Объявляет — TRefCountPtr<FSpeedTestState> SpeedTestState = new FSpeedTestState();
2961 Вызывает Tasks::Launch(TEXT("FFileSystemCacheStore::InitialEvaluation"), [CachePath = Params.CachePath, bReadOnly = Params.bReadOnly, SpeedTestState]() { SpeedTestState->bResult = RunSpeedTest(CachePath, bReadOnly, false /* bSeekTimeOnly */, SpeedTestState->SpeedStats.LatencyMS, SpeedTestState->SpeedStats.ReadSpeedMBs, SpeedTestState->SpeedStats.WriteSpeedMBs, &SpeedTestState->NumLatencyTestsCompleted, &SpeedTestState->AbandonRequest); SpeedTestState->CompletionEvent.Notify(); })
2975 Если (!GIsBuildMachine && FPlatformProcess::SupportsMultithreading() && (Params.DeactivateAtMs > 0.f))
2977   Если (SpeedTestState->CompletionEvent.WaitFor(FMonotonicTimeSpan::FromMilliseconds(Params.DeactivateAtMs * 2.f)))
2980     Записывает в OutSpeedStats значение SpeedTestState->SpeedStats
2981     Возвращает SpeedTestState->bResult
2983   Иначе
2987     Если (SpeedTestState->NumLatencyTestsCompleted.load(std::memory_order_acquire) < 2)
2989       Вызывает SpeedTestState->AbandonRequest.store(true, std::memory_order_relaxed)
2990       Записывает в OutSpeedStats.ReadSpeedMBs значение 0.0
2991       Записывает в OutSpeedStats.WriteSpeedMBs значение 0.0
2992       Записывает в OutSpeedStats.LatencyMS значение 999.0
2993       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Skipping speed test due to slow test progress. Assuming poor performance.", *Params.CachePath)
2994       Возвращает true
3000 Вызывает SpeedTestState->CompletionEvent.Wait()
3001 Записывает в OutSpeedStats значение SpeedTestState->SpeedStats
3002 Возвращает SpeedTestState->bResult
```

<a id="sym-942852"></a>

## UE::DerivedData::FFileSystemCacheStore::RunInitialSpeedTest::__anon9540911b1a02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 2963 · function

```
UE::DerivedData::FFileSystemCacheStore::RunInitialSpeedTest::__anon9540911b1a02()
```

Лямбда AST · строки 2963–2973

```
2962 Захват лямбды — [CachePath = Params.CachePath, bReadOnly = Params.bReadOnly, SpeedTestState]
2964 Записывает в SpeedTestState->bResult значение RunSpeedTest(CachePath, bReadOnly, false /* bSeekTimeOnly */, SpeedTestState->SpeedStats.LatencyMS, SpeedTestState->SpeedStats.ReadSpeedMBs, SpeedTestState->SpeedStats.WriteSpeedMBs, &SpeedTestState->NumLatencyTestsCompleted, &SpeedTestState->AbandonRequest)
2972 Вызывает SpeedTestState->CompletionEvent.Notify()
```

<a id="sym-942853"></a>

## UE::DerivedData::FFileSystemCacheStoreParams::Parse

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 3005 · function

```
void UE::DerivedData::FFileSystemCacheStoreParams::Parse(const TCHAR * Name,const TCHAR * Config)
```

AST · строки 3005–3115

```
3007 Объявляет — auto RegisterInheritedCommandlineArg = [](const FStringView ArgName) { FCommandLine::RegisterArgument(ArgName, ECommandLineArgumentFlags::EditorContext | ECommandLineArgumentFlags::CommandletContext | ECommandLineArgumentFlags::Inherit); };
3011 Записывает в CacheName значение Name
3014 Записывает в bRemote значение CacheName == TEXTVIEW("Shared")
3016 Объявляет — FString Key;
3020 Вызывает FParse::Value(Config, TEXT("Path="), CachePath)
3022 Если (FParse::Value(Config, TEXT("EnvPathOverride="), Key))
3024   Если (FString Value = FPlatformMisc::GetEnvironmentVariable(*Key); !Value.IsEmpty())
3026     Записывает в CachePath значение MoveTemp(Value)
3027     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found environment variable %ls=%ls", Name, *Key, *CachePath)
3029   Если (FString Value; FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), *Key, Value) && !Value.IsEmpty())
3031     Записывает в CachePath значение MoveTemp(Value)
3032     Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found registry key GlobalDataCachePath %ls=%ls", Name, *Key, *CachePath)
3036 Если (FParse::Value(Config, TEXT("CommandLineOverride="), Key) && FParse::Value(FCommandLine::Get(), *(Key + TEXT("=")), CachePath))
3039   Вызывает RegisterInheritedCommandlineArg(Key)
3040   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found command line override %ls=%ls", Name, *Key, *CachePath)
3043 Если (FParse::Value(Config, TEXT("EditorOverrideSetting="), Key))
3045   Если (FString Setting; GConfig->GetString(TEXT("/Script/UnrealEd.EditorSettings"), *Key, Setting, GEditorSettingsIni) && !Setting.IsEmpty())
3047     Если (FString Value; FParse::Value(*Setting, TEXT("Path="), Value))
3049       Вызывает Value.TrimQuotesInline()
3050       Вызывает Value.ReplaceEscapedCharWithCharInline()
3051       Если (!Value.IsEmpty())
3053         Записывает в CachePath значение MoveTemp(Value)
3054         Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Found editor settings override %ls=%ls", Name, *Key, *CachePath)
3061 Если (CachePath.StartsWith(TEXT("?")) && !GConfig->GetString(TEXT("DerivedDataCacheSettings"), *CachePath + 1, CachePath, GEngineIni))
3063   Вызывает CachePath.Empty()
3066 Вызывает FPaths::NormalizeFilename(CachePath)
3068 Если (const FString AbsoluteCachePath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*CachePath); AbsoluteCachePath.Len() >= GMaxCacheRootLen)
3070   Объявляет — const FText ErrorMessage = FText::Format(NSLOCTEXT("DerivedDataCache", "PathTooLong", "Cache path {0} is longer than {1} characters. Shorten the path to leave more characters for cache keys."), FText::FromString(AbsoluteCachePath), FText::AsNumber(GMaxCacheRootLen));
3072   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage)
3073   Вызывает UE_LOGF(LogDerivedDataCache, Fatal, "%ls", *ErrorMessage.ToString())
3078 Вызывает FParse::Value(Config, TEXT("WriteAccessLog="), AccessLogPath)
3079 Вызывает FParse::Value(Config, TEXT("MaxRecordSizeKB="), MaxRecordSizeKB)
3080 Вызывает FParse::Value(Config, TEXT("MaxValueSizeKB="), MaxValueSizeKB)
3081 Вызывает FParse::Value(Config, TEXT("UnusedFileAge="), MaxFileAgeInDays)
3082 Вызывает FParse::Value(Config, TEXT("ConsiderSlowAt="), ConsiderSlowAtMs)
3083 Вызывает FParse::Value(Config, TEXT("DeactivateAt="), DeactivateAtMs)
3084 Вызывает FParse::Bool(Config, TEXT("PromptIfMissing="), bPromptIfMissing)
3085 Вызывает FParse::Bool(Config, TEXT("DeleteOnly="), bDeleteOnly)
3086 Вызывает FParse::Bool(Config, TEXT("ReadOnly="), bReadOnly)
3087 Вызывает FParse::Bool(Config, TEXT("Remote="), bRemote)
3088 Вызывает FParse::Bool(Config, TEXT("Clean="), bClean)
3089 Вызывает FParse::Bool(Config, TEXT("Flush="), bFlush)
3091 Вызывает FParse::Bool(Config, TEXT("Touch="), bTouch)
3092 Записывает в bTouch значение bTouch || FParse::Param(FCommandLine::Get(), TEXT("DDCTOUCH"))
3094 Записывает в bSkipSpeedTest значение bSkipSpeedTest || FParse::Param(FCommandLine::Get(), TEXT("DDCSkipSpeedTest"))
3096 Записывает в bDeleteUnused значение !bReadOnly
3097 Вызывает FParse::Bool(Config, TEXT("DeleteUnused="), bDeleteUnused)
3098 Записывает в bDeleteUnused значение bDeleteUnused && !FParse::Param(FCommandLine::Get(), TEXT("NoDDCCleanup"))
3100 Если (!FParse::Value(Config, TEXT("MaxFileChecksPerSec="), MaxScanRate))
3102   Объявляет — int32 MaxFileScanRate;
3103   Если (GConfig->GetInt(TEXT("DDCCleanup"), TEXT("MaxFileChecksPerSec"), MaxFileScanRate, GEngineIni))
3105     Записывает в MaxScanRate значение uint32(MaxFileScanRate)
3109 Вызывает FParse::Value(Config, TEXT("FoldersToClean="), MaxDirectoryScanCount)
3111 Вызывает GConfig->GetDouble(TEXT("DDCCleanup"), TEXT("TimeToWaitAfterInit"), MaintenanceDelayInSeconds, GEngineIni)
3113 Вызывает FParse::Value(Config, TEXT("RedirectionFileName="), RedirectionFileName)
3114 Вызывает FParse::Value(Config, TEXT("RedirectionKeyName="), RedirectionKeyName)
```

<a id="sym-942854"></a>

## UE::DerivedData::FFileSystemCacheStoreParams::Parse::__anon9540911b1b02

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 3008 · function

```
UE::DerivedData::FFileSystemCacheStoreParams::Parse::__anon9540911b1b02(const FStringView ArgName)
```

Лямбда AST · строки 3008–3010

```
3007 Захват лямбды — []
3009 Вызывает FCommandLine::RegisterArgument(ArgName, ECommandLineArgumentFlags::EditorContext | ECommandLineArgumentFlags::CommandletContext | ECommandLineArgumentFlags::Inherit)
```

<a id="sym-942855"></a>

## UE::DerivedData::CreateFileSystemCacheStore

Source/Developer/DerivedDataCache/Private/FileSystemCacheStore.cpp, строка 3117 · function

```
ILegacyCacheStore * UE::DerivedData::CreateFileSystemCacheStore(const TCHAR * Name,const TCHAR * Config,ICacheStoreOwner & Owner)
```

AST · строки 3117–3122

```
3119 Объявляет — FFileSystemCacheStoreParams Params;
3120 Вызывает Params.Parse(Name, Config)
3121 Возвращает FFileSystemCacheStore::TryCreate(Params, Owner)
```

<a id="sym-942856"></a>

## UE::DerivedData::GetDomainFromUri

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 98 · function

```
FAnsiStringView UE::DerivedData::GetDomainFromUri(const FAnsiStringView Uri)
```

AST · строки 98–136

```
100 Объявляет — FAnsiStringView Domain = Uri;
101 Если (const int32 SchemeIndex = String::FindFirst(Domain, ANSITEXTVIEW("://")); SchemeIndex != INDEX_NONE)
103   Вызывает Domain.RightChopInline(SchemeIndex + ANSITEXTVIEW("://").Len())
105 Если (const int32 SlashIndex = String::FindFirstChar(Domain, '/'); SlashIndex != INDEX_NONE)
107   Вызывает Domain.LeftInline(SlashIndex)
109 Если (const int32 AtIndex = String::FindFirstChar(Domain, '@'); AtIndex != INDEX_NONE)
111   Вызывает Domain.RightChopInline(AtIndex + 1)
113 Объявляет — const auto RemovePort = [](FAnsiStringView& Authority) { if (const int32 ColonIndex = String::FindLastChar(Authority, ':'); ColonIndex != INDEX_NONE) { Authority.LeftInline(ColonIndex); } };
120 Если (Domain.StartsWith('['))
122   Если (const int32 LastBracketIndex = String::FindLastChar(Domain, ']'); LastBracketIndex != INDEX_NONE)
124     Вызывает Domain.MidInline(1, LastBracketIndex - 1)
126   Иначе
128     Вызывает RemovePort(Domain)
131 Иначе
133   Вызывает RemovePort(Domain)
135 Возвращает Domain
```

<a id="sym-942857"></a>

## UE::DerivedData::GetDomainFromUri::__anon6a2b26560102

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 114 · function

```
UE::DerivedData::GetDomainFromUri::__anon6a2b26560102(FAnsiStringView& Authority)
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — []
115 Если (const int32 ColonIndex = String::FindLastChar(Authority, ':'); ColonIndex != INDEX_NONE)
117   Вызывает Authority.LeftInline(ColonIndex)
```

<a id="sym-942858"></a>

## UE::DerivedData::TryResolveCanonicalHost

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 138 · function

```
bool UE::DerivedData::TryResolveCanonicalHost(const FAnsiStringView Uri,FAnsiStringBuilderBase & OutUri)
```

AST с фрагментами · строки 138–166

```
141 Объявляет — const FAnsiStringView Domain = GetDomainFromUri(Uri);
142 Объявляет — const int32 OutUriIndex = OutUri.Len();
143 Объявляет — const int32 DomainIndex = int32(Domain.GetData() - Uri.GetData());
144 Объявляет — const int32 DomainEndIndex = DomainIndex + Domain.Len();
145 Вызывает OutUri.Append(Uri.Left(DomainEndIndex))
148 Операция — ON_SCOPE_EXIT { OutUri.Append(Uri.RightChop(DomainEndIndex)); }
151 Объявляет — ::addrinfo* Result = nullptr;
152 Объявляет — ::addrinfo Hints{};
153 Записывает в Hints.ai_flags значение AI_CANONNAME
154 Записывает в Hints.ai_family значение AF_UNSPEC
155 Если (::getaddrinfo(*OutUri + OutUriIndex + DomainIndex, nullptr, &Hints, &Result) == 0)
157   Операция — ON_SCOPE_EXIT { ::freeaddrinfo(Result); }
158   Если (Result->ai_canonname)
160     Вызывает OutUri.RemoveSuffix(Domain.Len())
161     Вызывает OutUri.Append(Result->ai_canonname)
162     Возвращает true
165 Возвращает false
```

<a id="sym-942859"></a>

## UE::DerivedData::FHttpAccessToken::SetToken

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 174 · prototype

```
void UE::DerivedData::FHttpAccessToken::SetToken(FStringView Scheme,FStringView Token)
```

[Разбор связанной реализации](symbols-0943.md#sym-942861)

<a id="sym-942860"></a>

## UE::DerivedData::FHttpAccessToken::GetSerial

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 175 · function

```
uint32 UE::DerivedData::FHttpAccessToken::GetSerial() const
```

Возвращает результат Serial.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Serial.load(std::memory_order_relaxed)
```

<a id="sym-942861"></a>

## UE::DerivedData::FHttpAccessToken::SetToken

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 184 · function

```
void UE::DerivedData::FHttpAccessToken::SetToken(const FStringView Scheme,const FStringView Token)
```

AST · строки 184–201

```
186 Объявляет — FWriteScopeLock WriteLock(Lock);
187 Объявляет — const int32 SchemeLen = FPlatformString::ConvertedLength<ANSICHAR>(Scheme.GetData(), Scheme.Len());
188 Объявляет — const int32 TokenLen = FPlatformString::ConvertedLength<ANSICHAR>(Token.GetData(), Token.Len());
190 Вызывает Header.Empty(SchemeLen + 1 + TokenLen)
192 Объявляет — const int32 SchemeIndex = Header.AddUninitialized(SchemeLen);
193 Вызывает FPlatformString::Convert(Header.GetData() + SchemeIndex, SchemeLen, Scheme.GetData(), Scheme.Len())
195 Объявляет — const FAnsiStringView Seperator = ANSITEXTVIEW(" ");
196 Вызывает Header.Append(Seperator.GetData(), Seperator.Len())
198 Объявляет — const int32 TokenIndex = Header.AddUninitialized(TokenLen);
199 Вызывает FPlatformString::Convert(Header.GetData() + TokenIndex, TokenLen, Token.GetData(), Token.Len())
200 Вызывает Serial.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-942862"></a>

## UE::DerivedData::operator <<

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 203 · function

```
FAnsiStringBuilderBase & UE::DerivedData::operator <<(FAnsiStringBuilderBase & Builder,const FHttpAccessToken & Token)
```

Границы Ctags · строки 203–207

```
205 Объявляет — FReadScopeLock ReadLock(Token.Lock);
206 Возвращает Builder.Append(Token.Header)
```

<a id="sym-942863"></a>

## UE::DerivedData::FHttpCacheStoreParams::Parse

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 232 · prototype

```
void UE::DerivedData::FHttpCacheStoreParams::Parse(const TCHAR * NodeName,const TCHAR * Config)
```

[Разбор связанной реализации](symbols-0944.md#sym-943088)

<a id="sym-942864"></a>

## UE::DerivedData::FHttpCacheStore::FHttpCacheStore

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 249 · prototype

```
UE::DerivedData::FHttpCacheStore::FHttpCacheStore(const FHttpCacheStoreParams & Params,ICacheStoreOwner & Owner)
```

[Разбор связанной реализации](symbols-0944.md#sym-943036)

Комментарий исходника

```
Creates the cache store client, checks health status and attempts to acquire an access token.
```

<a id="sym-942865"></a>

## UE::DerivedData::FHttpCacheStore::~FHttpCacheStore

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 251 · prototype

```
UE::DerivedData::FHttpCacheStore::~FHttpCacheStore()
```

[Разбор связанной реализации](symbols-0944.md#sym-943037)

<a id="sym-942866"></a>

## UE::DerivedData::FHttpCacheStore::IsUsable

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 257 · function

```
bool UE::DerivedData::FHttpCacheStore::IsUsable() const
```

AST · строки 257–257

```
257 Возвращает bIsUsable
```

<a id="sym-942867"></a>

## UE::DerivedData::FHttpCacheStore::Put

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 259 · prototype

```
void UE::DerivedData::FHttpCacheStore::Put(TConstArrayView<FCachePutRequest> Requests,IRequestOwner & Owner,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943071)

<a id="sym-942868"></a>

## UE::DerivedData::FHttpCacheStore::Get

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 263 · prototype

```
void UE::DerivedData::FHttpCacheStore::Get(TConstArrayView<FCacheGetRequest> Requests,IRequestOwner & Owner,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943073)

<a id="sym-942869"></a>

## UE::DerivedData::FHttpCacheStore::PutValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 267 · prototype

```
void UE::DerivedData::FHttpCacheStore::PutValue(TConstArrayView<FCachePutValueRequest> Requests,IRequestOwner & Owner,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943077)

<a id="sym-942870"></a>

## UE::DerivedData::FHttpCacheStore::GetValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 271 · prototype

```
void UE::DerivedData::FHttpCacheStore::GetValue(TConstArrayView<FCacheGetValueRequest> Requests,IRequestOwner & Owner,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943079)

<a id="sym-942871"></a>

## UE::DerivedData::FHttpCacheStore::GetChunks

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 275 · prototype

```
void UE::DerivedData::FHttpCacheStore::GetChunks(TConstArrayView<FCacheGetChunkRequest> Requests,IRequestOwner & Owner,FOnCacheGetChunkComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943083)

<a id="sym-942872"></a>

## UE::DerivedData::FHttpCacheStore::LegacyStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 280 · prototype

```
void UE::DerivedData::FHttpCacheStore::LegacyStats(FDerivedDataCacheStatsNode & OutNode)
```

[Разбор связанной реализации](symbols-0944.md#sym-943070)

<a id="sym-942873"></a>

## UE::DerivedData::FHttpCacheStore::GetAny

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 282 · function

```
FHttpCacheStore * UE::DerivedData::FHttpCacheStore::GetAny()
```

AST · строки 282–285

```
284 Возвращает AnyInstance
```

<a id="sym-942874"></a>

## UE::DerivedData::FHttpCacheStore::GetDomain

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 287 · function

```
const FString & UE::DerivedData::FHttpCacheStore::GetDomain() const
```

Границы Ctags · строки 287–287

```
287 Возвращает Domain
```

<a id="sym-942875"></a>

## UE::DerivedData::FHttpCacheStore::GetNamespace

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 288 · function

```
const FString & UE::DerivedData::FHttpCacheStore::GetNamespace() const
```

Границы Ctags · строки 288–288

```
288 Возвращает Namespace
```

<a id="sym-942876"></a>

## UE::DerivedData::FHttpCacheStore::GetAccessToken

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 290 · function

```
const FString UE::DerivedData::FHttpCacheStore::GetAccessToken() const
```

AST · строки 290–298

```
292 Объявляет — TAnsiStringBuilder<128> AccessTokenBuilder;
293 Если (Access.IsValid())
295   Операция — AccessTokenBuilder << *Access
297 Возвращает FString(AccessTokenBuilder)
```

<a id="sym-942877"></a>

## UE::DerivedData::FHttpCacheStore::GetDefaultClientParams

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 346 · prototype

```
FHttpClientParams UE::DerivedData::FHttpCacheStore::GetDefaultClientParams() const
```

[Разбор связанной реализации](symbols-0944.md#sym-943041)

<a id="sym-942878"></a>

## UE::DerivedData::FHttpCacheStore::AcquireAccessToken

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 348 · prototype

```
bool UE::DerivedData::FHttpCacheStore::AcquireAccessToken(IHttpClient * Client=nullptr)
```

[Разбор связанной реализации](symbols-0944.md#sym-943042)

<a id="sym-942879"></a>

## UE::DerivedData::FHttpCacheStore::SetAccessTokenAndUnlock

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 349 · prototype

```
void UE::DerivedData::FHttpCacheStore::SetAccessTokenAndUnlock(FScopeLock & Lock,FStringView Token,double RefreshDelay=0.0)
```

[Разбор связанной реализации](symbols-0944.md#sym-943043)

<a id="sym-942880"></a>

## UE::DerivedData::FHttpCacheStore::PickRequestQueue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 363 · prototype

```
FHttpRequestQueue & UE::DerivedData::FHttpCacheStore::PickRequestQueue(EOperationCategory Category)
```

[Разбор связанной реализации](symbols-0944.md#sym-943045)

<a id="sym-942881"></a>

## UE::DerivedData::FHttpCacheStore::WaitForHttpOperationAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 366 · prototype

```
void UE::DerivedData::FHttpCacheStore::WaitForHttpOperationAsync(IRequestOwner & Owner,EOperationCategory Category,TUniqueFunction<void (TUniquePtr<FHttpOperation> &&)> && OnOperation)
```

[Разбор связанной реализации](symbols-0944.md#sym-943046)

Комментарий исходника

```
Invokes the callback when an operation is available, or with null if canceled.
```

<a id="sym-942882"></a>

## UE::DerivedData::FHttpCacheStore::WaitForHttpRequestAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 369 · prototype

```
void UE::DerivedData::FHttpCacheStore::WaitForHttpRequestAsync(IRequestOwner & Owner,EOperationCategory Category,TUniqueFunction<void (THttpUniquePtr<IHttpRequest> &&)> && OnRequest)
```

[Разбор связанной реализации](symbols-0944.md#sym-943048)

Комментарий исходника

```
Invokes the callback when a request is available, or with null if canceled.
```

<a id="sym-942883"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 371 · prototype

```
void UE::DerivedData::FHttpCacheStore::PutCacheRecordAsync(IRequestOwner & Owner,const FCachePutRequest & Request,FOnCachePutComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943049)

<a id="sym-942884"></a>

## UE::DerivedData::FHttpCacheStore::PutCacheValueAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 372 · prototype

```
void UE::DerivedData::FHttpCacheStore::PutCacheValueAsync(IRequestOwner & Owner,const FCachePutValueRequest & Request,FOnCachePutValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943055)

<a id="sym-942885"></a>

## UE::DerivedData::FHttpCacheStore::GetCacheRecordAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 374 · prototype

```
void UE::DerivedData::FHttpCacheStore::GetCacheRecordAsync(IRequestOwner & Owner,const FSharedString & Name,const FCacheKey & Key,const FCacheRecordPolicy & Policy,uint64 UserData,FOnCacheGetComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943061)

<a id="sym-942886"></a>

## UE::DerivedData::FHttpCacheStore::GetCacheValueAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 382 · prototype

```
void UE::DerivedData::FHttpCacheStore::GetCacheValueAsync(IRequestOwner & Owner,FSharedString Name,const FCacheKey & Key,ECachePolicy Policy,ERequestOp RequestOp,uint64 UserData,FOnCacheGetValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943059)

<a id="sym-942887"></a>

## UE::DerivedData::FHttpCacheStore::FinishChunkRequest

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 391 · prototype

```
void UE::DerivedData::FHttpCacheStore::FinishChunkRequest(const FCacheGetChunkRequest & Request,EStatus Status,const FValue & Value,FCompressedBufferReader & ValueReader,const TSharedRef<FOnCacheGetChunkComplete> & SharedOnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943063)

<a id="sym-942888"></a>

## UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 398 · prototype

```
void UE::DerivedData::FHttpCacheStore::GetChunkGroupAsync(IRequestOwner & Owner,const FCacheGetChunkRequest * StartRequest,const FCacheGetChunkRequest * EndRequest,TSharedRef<FOnCacheGetChunkComplete> & SharedOnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943064)

<a id="sym-942889"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperation

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 420 · prototype

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperation(const FHttpOperation &)
```

Явное объявление · строки 420–420

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942890"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::operator =

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 421 · prototype

```
FHttpOperation & UE::DerivedData::FHttpCacheStore::FHttpOperation::operator =(const FHttpOperation &)
```

Явное объявление · строки 421–421

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942891"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperation

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 423 · function

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperation(THttpUniquePtr<IHttpRequest> && InRequest,const ICacheStoreOwner & InStoreOwner)
```

AST · строки 423–427

```
424 Инициализирует — : Request(MoveTemp(InRequest)) , StoreOwner(InStoreOwner)
426 Пустое тело функции.
```

<a id="sym-942892"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SetUri

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 431 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SetUri(FAnsiStringView Uri)
```

Передаёт управление Request->SetUri с аргументами Uri. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает Request->SetUri(Uri)
```

<a id="sym-942893"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SetUnixSocketPath

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 432 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SetUnixSocketPath(FAnsiStringView SocketPath)
```

Передаёт управление Request->SetUnixSocketPath с аргументами SocketPath. Сам вызов записан как отдельная инструкция.

AST · строки 432–432

```
432 Вызывает Request->SetUnixSocketPath(SocketPath)
```

<a id="sym-942894"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SetMethod

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 433 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SetMethod(EHttpMethod Method)
```

Передаёт управление Request->SetMethod с аргументами Method. Сам вызов записан как отдельная инструкция.

AST · строки 433–433

```
433 Вызывает Request->SetMethod(Method)
```

<a id="sym-942895"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::AddHeader

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 434 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::AddHeader(FAnsiStringView Name,FAnsiStringView Value)
```

Передаёт управление Request->AddHeader с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 434–434

```
434 Вызывает Request->AddHeader(Name, Value)
```

<a id="sym-942896"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SetBody

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 435 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SetBody(const FCompositeBuffer & Body)
```

Передаёт управление Request->SetBody с аргументами Body. Сам вызов записан как отдельная инструкция.

AST · строки 435–435

```
435 Вызывает Request->SetBody(Body)
```

<a id="sym-942897"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SetContentType

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 436 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SetContentType(EHttpMediaType Type)
```

Передаёт управление Request->SetContentType с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 436–436

```
436 Вызывает Request->SetContentType(Type)
```

<a id="sym-942898"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::AddAcceptType

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 437 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::AddAcceptType(EHttpMediaType Type)
```

Передаёт управление Request->AddAcceptType с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 437–437

```
437 Вызывает Request->AddAcceptType(Type)
```

<a id="sym-942899"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SetExpectedStatusCodes

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 438 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SetExpectedStatusCodes(TConstArrayView<int32> Codes)
```

Выполняет присваивание ExpectedStatusCodes из Codes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–438

```
438 Записывает в ExpectedStatusCodes значение Codes
```

<a id="sym-942900"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::Send

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 442 · prototype

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::Send()
```

[Разбор связанной реализации](symbols-0943.md#sym-942931)

<a id="sym-942901"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SendAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 443 · prototype

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SendAsync(IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942932)

<a id="sym-942902"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::ShouldAbortForShutdown

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 445 · function

```
bool UE::DerivedData::FHttpCacheStore::FHttpOperation::ShouldAbortForShutdown() const
```

AST · строки 445–445

```
445 Возвращает !GIsBuildMachine && StoreOwner.IsShuttingDown()
```

<a id="sym-942903"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetStatusCode

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 449 · function

```
int32 UE::DerivedData::FHttpCacheStore::FHttpOperation::GetStatusCode() const
```

Возвращает результат Response->GetStatusCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–449

```
449 Возвращает Response->GetStatusCode()
```

<a id="sym-942904"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetErrorCode

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 450 · function

```
EHttpErrorCode UE::DerivedData::FHttpCacheStore::FHttpOperation::GetErrorCode() const
```

Возвращает результат Response->GetErrorCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает Response->GetErrorCode()
```

<a id="sym-942905"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetContentType

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 451 · function

```
EHttpMediaType UE::DerivedData::FHttpCacheStore::FHttpOperation::GetContentType() const
```

Возвращает результат Response->GetContentType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает Response->GetContentType()
```

<a id="sym-942906"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetHeader

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 452 · function

```
FAnsiStringView UE::DerivedData::FHttpCacheStore::FHttpOperation::GetHeader(FAnsiStringView Name) const
```

Возвращает результат Response->GetHeader с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–452

```
452 Возвращает Response->GetHeader(Name)
```

<a id="sym-942907"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBody

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 453 · function

```
FSharedBuffer UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBody() const
```

AST · строки 453–453

```
453 Возвращает ResponseBody
```

<a id="sym-942908"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsString

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 454 · prototype

```
FString UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsString() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942933)

<a id="sym-942909"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsJson

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 455 · prototype

```
TSharedPtr<FJsonObject> UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsJson() const
```

[Разбор связанной реализации](symbols-0943.md#sym-942934)

<a id="sym-942910"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 456 · prototype

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::GetStats(FRequestStats & OutStats) const
```

[Разбор связанной реализации](symbols-0943.md#sym-942935)

<a id="sym-942911"></a>

## UE::DerivedData::FHttpCacheStore::operator <<

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 458 · function

```
FStringBuilderBase & UE::DerivedData::FHttpCacheStore::operator <<(FStringBuilderBase & Builder,const FHttpOperation & Operation)
```

Границы Ctags · строки 458–462

```
460 Вызывает check(Operation.Response)
461 Возвращает Builder << *Operation.Response
```

<a id="sym-942912"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::FHttpOperationReceiver

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 479 · prototype

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::FHttpOperationReceiver(const FHttpOperationReceiver &)
```

Явное объявление · строки 479–479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942913"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::operator =

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 480 · prototype

```
FHttpOperationReceiver & UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::operator =(const FHttpOperationReceiver &)
```

Явное объявление · строки 480–480

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942914"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::FHttpOperationReceiver

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 482 · function

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::FHttpOperationReceiver(FHttpOperation * InOperation,IHttpReceiver * InNext=nullptr)
```

AST · строки 482–487

```
483 Инициализирует — : Operation(InOperation) , Next(InNext) , BodyReceiver(BodyArray, this)
486 Пустое тело функции.
```

<a id="sym-942915"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::GetOperation

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 489 · function

```
FHttpOperation * UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::GetOperation() const
```

AST · строки 489–489

```
489 Возвращает Operation
```

<a id="sym-942916"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::OnCreate

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 492 · function

```
IHttpReceiver * UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::OnCreate(IHttpResponse & LocalResponse)
```

AST · строки 492–496

```
494 Операция — ++Operation->AttemptCount
495 Возвращает &BodyReceiver
```

<a id="sym-942917"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::OnComplete

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 498 · function

```
IHttpReceiver * UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::OnComplete(IHttpResponse & LocalResponse)
```

AST · строки 498–510

```
500 Записывает в Operation->ResponseBody значение MakeSharedBufferFromArray(MoveTemp(BodyArray))
502 Вызывает LogResponse(LocalResponse)
504 Если (!ShouldRetry(LocalResponse))
506   Вызывает Operation->Request.Reset()
509 Возвращает Next
```

<a id="sym-942918"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::ShouldRetry

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 512 · function

```
bool UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::ShouldRetry(IHttpResponse & LocalResponse) const
```

AST · строки 512–534

```
514 Если (Operation->AttemptCount >= UE_HTTPDDC_MAX_ATTEMPTS || Operation->ShouldAbortForShutdown())
516   Возвращает false
519 Объявляет — EHttpErrorCode ErrorCode = LocalResponse.GetErrorCode();
520 Если ((ErrorCode == EHttpErrorCode::TimedOut) || (ErrorCode == EHttpErrorCode::Unknown))
522   Возвращает true
527 Объявляет — int32 StatusCode = LocalResponse.GetStatusCode();
528 Если (StatusCode == 429)
530   Возвращает true
533 Возвращает false
```

<a id="sym-942919"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::LogResponse

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 536 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::FHttpOperationReceiver::LogResponse(IHttpResponse & LocalResponse) const
```

AST · строки 536–584

```
538 Если (UE_LOG_ACTIVE(LogDerivedDataCache, Display))
540   Объявляет — EHttpErrorCode ErrorCode = LocalResponse.GetErrorCode();
541   Объявляет — const int32 StatusCode = LocalResponse.GetStatusCode();
542   Объявляет — bool bUnexpectedError = false;
543   Если (ErrorCode == EHttpErrorCode::None)
545     Записывает в bUnexpectedError значение !((StatusCode >= 200 && StatusCode < 300) || Operation->ExpectedStatusCodes.Contains(StatusCode))
547   Иначе
547     Если (ErrorCode == EHttpErrorCode::Canceled)
551     Иначе
553       Записывает в bUnexpectedError значение true
556   Объявляет — TStringBuilder<80> StatsText;
557   Если (bUnexpectedError || UE_LOG_ACTIVE(LogDerivedDataCache, Verbose))
559     Объявляет — const FHttpResponseStats& Stats = LocalResponse.GetStats();
560     Если (Stats.SendSize)
562       Операция — StatsText << TEXTVIEW("sent ") << Stats.SendSize << TEXTVIEW(" bytes, ")
564     Если (Stats.RecvSize)
566       Операция — StatsText << TEXTVIEW("received ") << Stats.RecvSize << TEXTVIEW(" bytes, ")
568     Вызывает StatsText.Appendf(TEXT("%.3f seconds %.3f|%.3f|%.3f|%.3f"), Stats.TotalTime, Stats.NameResolveTime, Stats.ConnectTime, Stats.TlsConnectTime, Stats.StartTransferTime)
571   Если (bUnexpectedError)
573     Объявляет — FString Body = Operation->GetBodyAsString();
574     Вызывает Body.ReplaceCharInline(TEXT('\r'), TEXT(' '))
575     Вызывает Body.ReplaceCharInline(TEXT('\n'), TEXT(' '))
576     Вызывает UE_LOGF(LogDerivedDataCache, Display, "HTTP: %ls (%ls) %ls", *WriteToString<256>(LocalResponse), *StatsText, *Body)
579   Иначе
581     Вызывает UE_LOGF(LogDerivedDataCache, Verbose, "HTTP: %ls (%ls)", *WriteToString<256>(LocalResponse), *StatsText)
```

<a id="sym-942920"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::FAsyncHttpOperationReceiver

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 596 · prototype

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::FAsyncHttpOperationReceiver(const FAsyncHttpOperationReceiver &)
```

Явное объявление · строки 596–596

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-942921"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::operator =

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 597 · prototype

```
FAsyncHttpOperationReceiver & UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::operator =(const FAsyncHttpOperationReceiver &)
```

Явное объявление · строки 597–597

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-942922"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::FAsyncHttpOperationReceiver

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 599 · function

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::FAsyncHttpOperationReceiver(FHttpOperation * InOperation,IRequestOwner * InOwner,TUniqueFunction<void ()> && InOperationComplete)
```

AST · строки 599–603

```
600 Инициализирует — : Owner(InOwner) , BaseReceiver(InOperation, this) , OperationComplete(MoveTemp(InOperationComplete))
603 Пустое тело функции.
```

<a id="sym-942923"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::SetPriority

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 608 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::SetPriority(EPriority Priority)
```

AST · строки 608–608

```
608 Пустое тело функции.
```

<a id="sym-942924"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::Cancel

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 609 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::Cancel()
```

AST · строки 609–609

```
609 Вызывает CopyMonitorRef()->Cancel()
```

<a id="sym-942925"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::Wait

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 610 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::Wait()
```

AST · строки 610–610

```
610 Вызывает CopyMonitorRef()->Wait()
```

<a id="sym-942926"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnCreate

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 614 · function

```
IHttpReceiver * UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnCreate(IHttpResponse & LocalResponse)
```

AST · строки 614–622

```
617 Объявляет — TUniqueLock Lock(MonitorMutex);
618 Записывает в Monitor значение LocalResponse.GetMonitor()
620 Вызывает Owner->Begin(this)
621 Возвращает &BaseReceiver
```

<a id="sym-942927"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnComplete

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 624 · function

```
IHttpReceiver * UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnComplete(IHttpResponse & LocalResponse)
```

AST · строки 624–645

```
626 Вызывает Owner->End(this, [Self = this] { FHttpOperation* Operation = Self->BaseReceiver.GetOperation(); if (IHttpRequest* LocalRequest = Operation->Request.Get()) { // Retry as indicated by the request not being reset. TRefCountPtr<FAsyncHttpOperationReceiver> Receiver = new FAsyncHttpOperationReceiver(Operation, Self->Owner, MoveTemp(Self->OperationComplete)); LocalRequest->SendAsync(Receiver, Operation->Response); } else if (Self->OperationComplete) { // Launch a task for the completion function since it can execute arbitrary code. Self->Owner->LaunchTask(TEXT("HttpOperationComplete"), [Self = TRefCountPtr(Self)] { Self->OperationComplete(); }); } })
644 Возвращает nullptr
```

<a id="sym-942928"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnComplete::__anon6a2b26560202

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 627 · function

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnComplete::__anon6a2b26560202
```

Лямбда AST · строки 627–643

```
626 Захват лямбды — [Self = this]
628 Объявляет — FHttpOperation* Operation = Self->BaseReceiver.GetOperation();
629 Если (IHttpRequest* LocalRequest = Operation->Request.Get())
632   Объявляет — TRefCountPtr<FAsyncHttpOperationReceiver> Receiver = new FAsyncHttpOperationReceiver(Operation, Self->Owner, MoveTemp(Self->OperationComplete));
633   Вызывает LocalRequest->SendAsync(Receiver, Operation->Response)
635 Иначе
635   Если (Self->OperationComplete)
638     Вызывает Self->Owner->LaunchTask(TEXT("HttpOperationComplete"), [Self = TRefCountPtr(Self)] { Self->OperationComplete(); })
```

<a id="sym-942929"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnComplete::__anon6a2b26560202::__anon6a2b26560302

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 639 · function

```
UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::OnComplete::__anon6a2b26560202::__anon6a2b26560302
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — [Self = TRefCountPtr(Self)]
640 Вызывает Self->OperationComplete()
```

<a id="sym-942930"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::CopyMonitorRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 648 · function

```
TRefCountPtr<IHttpResponseMonitor> UE::DerivedData::FHttpCacheStore::FHttpOperation::FAsyncHttpOperationReceiver::CopyMonitorRef()
```

AST · строки 648–652

```
650 Объявляет — TUniqueLock Lock(MonitorMutex);
651 Возвращает Monitor
```

<a id="sym-942931"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::Send

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 661 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::Send()
```

Границы Ctags · строки 661–669

```
663 Объявляет — FHttpOperationReceiver Receiver(this);
664 Тело цикла — do
666   Вызывает Request->Send(&Receiver, Response)
664 Условие продолжения — (Request)
```

<a id="sym-942932"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::SendAsync

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 671 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::SendAsync(IRequestOwner & Owner,TUniqueFunction<void ()> && OnComplete)
```

Границы Ctags · строки 671–675

```
673 Объявляет — TRefCountPtr<FAsyncHttpOperationReceiver> Receiver = new FAsyncHttpOperationReceiver(this, &Owner, MoveTemp(OnComplete));
674 Вызывает Request->SendAsync(Receiver, Response)
```

<a id="sym-942933"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsString

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 677 · function

```
FString UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsString() const
```

Границы Ctags с фрагментами · строки 677–709

```
679 Операция — static_assert(sizeof(uint8) == sizeof(UTF8CHAR));
680 Объявляет — uint64 ResponseBodySize = ResponseBody.GetSize();
681 Объявляет — EHttpMediaType ContentType = GetContentType();
682 Выбор ветви — switch (ContentType)
684   Ветка EHttpMediaType::Text
685   Ветка EHttpMediaType::Json
686   Ветка EHttpMediaType::Yaml
687     Возвращает FString::ConstructFromPtrSize((const UTF8CHAR*)ResponseBody.GetData(), int32(FMath::Clamp<uint64>(ResponseBodySize, 0, MAX_int32)))
688   Ветка EHttpMediaType::CbObject
689     Если (ValidateCompactBinary(ResponseBody, ECbValidateMode::Default) == ECbValidateError::None)
691       Объявляет — TUtf8StringBuilder<1024> JsonStringBuilder;
692       Объявляет — const FCbObject ResponseObject(ResponseBody);
693       Вызывает CompactBinaryToCompactJson(ResponseObject, JsonStringBuilder)
694       Возвращает FString(JsonStringBuilder)
696     Возвращает FString::Printf(TEXT("Invalid compact binary object of size %" UINT64_FMT), ResponseBodySize)
697   Ветка EHttpMediaType::CompressedBinary
699     Объявляет — FCompressedBuffer Buffer = FCompressedBuffer::FromCompressed(ResponseBody);
700     Если (!Buffer.IsNull())
702       Возвращает FString::Printf(TEXT("CompressedBuffer rawhash:%s, rawsize:%" UINT64_FMT ", compressedsize:%" UINT64_FMT), *WriteToString<32>(Buffer.GetRawHash()), Buffer.GetRawSize(), Buffer.GetCompressedSize())
704     Возвращает FString::Printf(TEXT("Invalid compressed buffer of size %" UINT64_FMT), ResponseBodySize)
706   Ветка default
707     Возвращает FString::Printf(TEXT("Content type '%s' of size %" UINT64_FMT), *WriteToString<32>(LexToString(ContentType)), ResponseBodySize)
```

<a id="sym-942934"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsJson

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 711 · function

```
TSharedPtr<FJsonObject> UE::DerivedData::FHttpCacheStore::FHttpOperation::GetBodyAsJson() const
```

Границы Ctags · строки 711–717

```
713 Объявляет — TSharedPtr<FJsonObject> JsonObject;
714 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(GetBodyAsString());
715 Вызывает FJsonSerializer::Deserialize(JsonReader, JsonObject)
716 Возвращает JsonObject
```

<a id="sym-942935"></a>

## UE::DerivedData::FHttpCacheStore::FHttpOperation::GetStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 719 · function

```
void UE::DerivedData::FHttpCacheStore::FHttpOperation::GetStats(FRequestStats & OutStats) const
```

Границы Ctags · строки 719–729

```
721 Объявляет — const FHttpResponseStats& Stats = Response->GetStats();
722 Объявляет — TUniqueLock Lock(OutStats.Mutex.Get());
723 Обновляет OutStats.PhysicalReadSize операцией += с Stats.RecvSize
724 Обновляет OutStats.PhysicalWriteSize операцией += с Stats.SendSize
725 Если (const EHttpMethod Method = Response->GetMethod(); Method == EHttpMethod::Get || Method == EHttpMethod::Head)
727   Вызывает OutStats.AddLatency(FMonotonicTimeSpan::FromSeconds(Stats.GetLatency()))
```

<a id="sym-942936"></a>

## UE::DerivedData::FHttpCacheStore::FHealthCheckOp::FHealthCheckOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 737 · function

```
UE::DerivedData::FHttpCacheStore::FHealthCheckOp::FHealthCheckOp(FHttpCacheStore & CacheStore,IHttpClient & Client,const ICacheStoreOwner & StoreOwner)
```

AST · строки 737–745

```
738 Инициализирует — : Operation(Client.TryCreateRequest({}), StoreOwner) , Owner(EPriority::High) , NodeName(*CacheStore.NodeName)
742 Вызывает Operation.SetUri(WriteToAnsiString<256>(CacheStore.EffectiveDomain, ANSITEXTVIEW("/health/ready")))
743 Вызывает Operation.SetUnixSocketPath(StringCast<ANSICHAR>(*CacheStore.UnixSocketPath))
744 Вызывает Operation.SendAsync(Owner, []{})
```

<a id="sym-942937"></a>

## UE::DerivedData::FHttpCacheStore::FHealthCheckOp::FHealthCheckOp::__anon6a2b26560402

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 744 · function

```
UE::DerivedData::FHttpCacheStore::FHealthCheckOp::FHealthCheckOp::__anon6a2b26560402
```

Лямбда AST · строки 744–744

```
744 Захват лямбды — []
744 Пустое тело функции.
```

<a id="sym-942938"></a>

## UE::DerivedData::FHttpCacheStore::FHealthCheckOp::IsReady

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 747 · function

```
bool UE::DerivedData::FHttpCacheStore::FHealthCheckOp::IsReady()
```

AST · строки 747–762

```
749 Вызывает Owner.Wait()
750 Объявляет — const FString Body = Operation.GetBodyAsString();
751 Если (Operation.GetStatusCode() == 200)
753   Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: HTTP DDC: %ls", NodeName, *Body)
754   Возвращает true
756 Иначе
758   Вызывает UE_LOGF(LogDerivedDataCache, Warning, "%ls: Unable to reach HTTP DDC at %ls. %ls", NodeName, *WriteToString<256>(Operation), *Body)
760   Возвращает false
```

<a id="sym-942939"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::New

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 783 · function

```
TRefCountPtr<FPutPackageOp> UE::DerivedData::FHttpCacheStore::FPutPackageOp::New(FHttpCacheStore & CacheStore,IRequestOwner & Owner,const FSharedString & Name)
```

AST · строки 783–786

```
785 Возвращает new FPutPackageOp(CacheStore, Owner, Name)
```

<a id="sym-942940"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::Put

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 788 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::Put(const FCacheKey & Key,const FCacheRecordPolicy & Policy,FCbPackage && Package,FOnPackageComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942953)

<a id="sym-942941"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::GetOwner

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 790 · function

```
IRequestOwner & UE::DerivedData::FHttpCacheStore::FPutPackageOp::GetOwner() const
```

Границы Ctags · строки 790–790

```
790 Возвращает Owner
```

<a id="sym-942942"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::ReadStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 792 · function

```
const FRequestStats & UE::DerivedData::FHttpCacheStore::FPutPackageOp::ReadStats() const
```

Границы Ctags · строки 792–792

```
792 Возвращает RequestStats
```

<a id="sym-942943"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EditStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 793 · function

```
FRequestStats & UE::DerivedData::FHttpCacheStore::FPutPackageOp::EditStats()
```

Границы Ctags · строки 793–793

```
793 Возвращает RequestStats
```

<a id="sym-942944"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::FPutPackageOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 820 · prototype

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::FPutPackageOp(FHttpCacheStore & CacheStore,IRequestOwner & Owner,const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0943.md#sym-942952)

<a id="sym-942945"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginOperation

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 822 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginOperation(bool bFinalize,bool bAllowOverwrite,FOnCachePutRefComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942955)

<a id="sym-942946"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 824 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutRef(TUniquePtr<FHttpOperation> Operation,bool bFinalize,bool bAllowOverwrite,FOnCachePutRefComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942957)

<a id="sym-942947"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 825 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRef(TUniquePtr<FHttpOperation> Operation,bool bFinalize,FOnCachePutRefComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942959)

<a id="sym-942948"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 827 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs(FCbPackage && Package,FCachePutRefResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942961)

<a id="sym-942949"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutBlob

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 828 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutBlob(FHttpOperation * Operation,uint64 LogicalSize)
```

[Разбор связанной реализации](symbols-0943.md#sym-942964)

<a id="sym-942950"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRefFinalize

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 830 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRefFinalize(FCachePutRefResponse && Response)
```

[Разбор связанной реализации](symbols-0943.md#sym-942966)

<a id="sym-942951"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPut

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 832 · prototype

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPut(EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942967)

<a id="sym-942952"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::FPutPackageOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 835 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::FPutPackageOp(FHttpCacheStore & InCacheStore,IRequestOwner & InOwner,const FSharedString & InName)
```

Выполняет присваивание RequestStats.Name из Name. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 835–841

```
840 Записывает в RequestStats.Name значение Name
```

<a id="sym-942953"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::Put

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 843 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::Put(const FCacheKey & InKey,const FCacheRecordPolicy & Policy,FCbPackage && Package,FOnPackageComplete && OnComplete)
```

Границы Ctags · строки 843–854

```
845 Объявляет — const bool bAllowOverwrite = !EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::QueryRemote);
846 Записывает в Key значение InKey
847 Записывает в Object значение Package.GetObject()
848 Записывает в ObjectHash значение Package.GetObjectHash()
849 Записывает в OnPackageComplete значение MoveTemp(OnComplete)
850 Вызывает BeginOperation(/*bFinalize*/ false, bAllowOverwrite, [Self = TRefCountPtr(this), Package = MoveTemp(Package)](FCachePutRefResponse&& Response) mutable { Self->BeginPutBlobs(MoveTemp(Package), MoveTemp(Response)); })
```

<a id="sym-942954"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::Put::__anon6a2b26560502

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 851 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::Put::__anon6a2b26560502(FCachePutRefResponse&& Response)
```

Лямбда AST · строки 851–853

```
850 Захват лямбды — [Self = TRefCountPtr(this), Package = MoveTemp(Package)]
852 Вызывает Self->BeginPutBlobs(MoveTemp(Package), MoveTemp(Response))
```

<a id="sym-942955"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginOperation

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 856 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginOperation(bool bFinalize,bool bAllowOverwrite,FOnCachePutRefComplete && OnComplete)
```

Границы Ctags · строки 856–863

```
858 Вызывает CacheStore.WaitForHttpOperationAsync(Owner, bFinalize ? EOperationCategory::PutFinalize : EOperationCategory::PutRef, [Self = TRefCountPtr(this), bFinalize, bAllowOverwrite, OnComplete = MoveTemp(OnComplete)](TUniquePtr<FHttpOperation>&& Operation) mutable { Self->BeginPutRef(MoveTemp(Operation), bFinalize, bAllowOverwrite, MoveTemp(OnComplete)); })
```

<a id="sym-942956"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginOperation::__anon6a2b26560602

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 860 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginOperation::__anon6a2b26560602(TUniquePtr<FHttpOperation>&& Operation)
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [Self = TRefCountPtr(this), bFinalize, bAllowOverwrite, OnComplete = MoveTemp(OnComplete)]
861 Вызывает Self->BeginPutRef(MoveTemp(Operation), bFinalize, bAllowOverwrite, MoveTemp(OnComplete))
```

<a id="sym-942957"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 865 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutRef(TUniquePtr<FHttpOperation> Operation,bool bFinalize,bool bAllowOverwrite,FOnCachePutRefComplete && OnComplete)
```

Границы Ctags · строки 865–925

```
871 Если (UNLIKELY(!Operation))
873   Вызывает OnComplete({{}, EStatus::Canceled})
874   Завершает вызов без значения
877 Объявляет — FRequestTimer RequestTimer(RequestStats);
879 Объявляет — TAnsiStringBuilder<64> Bucket;
880 Вызывает Algo::Transform(Key.Bucket.ToString(), AppendChars(Bucket), FCharAnsi::ToLower)
882 Объявляет — TAnsiStringBuilder<256> RefsUri;
883 Операция — RefsUri << CacheStore.EffectiveDomain << ANSITEXTVIEW("/api/v1/refs/") << CacheStore.Namespace << '/' << Bucket << '/' << Key.Hash
884 Если (bFinalize)
886   Операция — RefsUri << ANSITEXTVIEW("/finalize/") << ObjectHash
889 Объявляет — FHttpOperation& LocalOperation = *Operation;
890 Вызывает LocalOperation.SetUri(RefsUri)
891 Вызывает LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*CacheStore.UnixSocketPath))
892 Если (bFinalize)
894   Вызывает LocalOperation.SetMethod(EHttpMethod::Post)
895   Вызывает LocalOperation.SetContentType(EHttpMediaType::FormUrlEncoded)
897 Иначе
899   Вызывает LocalOperation.SetMethod(EHttpMethod::Put)
900   Вызывает LocalOperation.SetContentType(EHttpMediaType::CbObject)
901   Вызывает LocalOperation.AddHeader(ANSITEXTVIEW("X-Jupiter-IoHash"), WriteToAnsiString<48>(ObjectHash))
902   Вызывает LocalOperation.SetBody(Object.GetBuffer())
908   Если (bAllowOverwrite)
910     Вызывает LocalOperation.AddHeader(ANSITEXTVIEW("X-Jupiter-Allow-Overwrite"), WriteToAnsiString<8>(bAllowOverwrite))
912   Иначе
914     Вызывает LocalOperation.SetExpectedStatusCodes({409})
917 Вызывает LocalOperation.AddAcceptType(EHttpMediaType::Json)
919 Вызывает RequestTimer.Stop()
920 Вызывает LocalOperation.SendAsync(Owner, [Self = TRefCountPtr(this), Operation = MoveTemp(Operation), bFinalize, OnComplete = MoveTemp(OnComplete)]() mutable { Operation->GetStats(Self->RequestStats); Self->EndPutRef(MoveTemp(Operation), bFinalize, MoveTemp(OnComplete)); })
```

<a id="sym-942958"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutRef::__anon6a2b26560702

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 921 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutRef::__anon6a2b26560702()
```

Лямбда AST · строки 921–924

```
920 Захват лямбды — [Self = TRefCountPtr(this), Operation = MoveTemp(Operation), bFinalize, OnComplete = MoveTemp(OnComplete)]
922 Вызывает Operation->GetStats(Self->RequestStats)
923 Вызывает Self->EndPutRef(MoveTemp(Operation), bFinalize, MoveTemp(OnComplete))
```

<a id="sym-942959"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 927 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRef(TUniquePtr<FHttpOperation> Operation,bool bFinalize,FOnCachePutRefComplete && OnComplete)
```

Границы Ctags · строки 927–993

```
932 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_PutPackage_EndPutRef)
934 Если (const EHttpErrorCode ErrorCode = Operation->GetErrorCode(); ErrorCode != EHttpErrorCode::None)
936   Если (ErrorCode != EHttpErrorCode::Canceled)
938     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Cache put failed due to error or retry exhaustion on record for %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
941   Вызывает OnComplete({{}, ErrorCode == EHttpErrorCode::Canceled ? EStatus::Canceled : EStatus::Error})
942   Завершает вызов без значения
945 Если (const int32 StatusCode = Operation->GetStatusCode(); StatusCode < 200 || StatusCode > 204)
947   Если (StatusCode == 409 && Operation->GetContentType() == EHttpMediaType::CbObject && ValidateCompactBinary(Operation->GetBody(), ECbValidateMode::Default) == ECbValidateError::None)
950     Записывает в ExistingObject значение FCbObject(Operation->GetBody())
952   Вызывает OnComplete({{}, StatusCode == 409 ? EStatus::Ok : EStatus::Error})
953   Завершает вызов без значения
956 Объявляет — FRequestTimer RequestTimer(RequestStats);
958 Объявляет — TArray<FIoHash> NeededBlobHashes;
961 Объявляет — static const bool bHttpCacheAlwaysPut = FParse::Param(FCommandLine::Get(), TEXT("HttpCacheAlwaysPut"));
963 Если (bHttpCacheAlwaysPut && !bFinalize)
965   Вызывает Object.IterateAttachments([&NeededBlobHashes](FCbFieldView AttachmentFieldView) { FIoHash AttachmentHash = AttachmentFieldView.AsHash(); if (!AttachmentHash.IsZero()) { NeededBlobHashes.Add(AttachmentHash); } })
974 Иначе
974   Если (TSharedPtr<FJsonObject> ResponseObject = Operation->GetBodyAsJson())
976     Объявляет — TArray<FString> NeedsArrayStrings;
977     Вызывает ResponseObject->TryGetStringArrayField(TEXT("needs"), NeedsArrayStrings)
979     Вызывает NeededBlobHashes.Reserve(NeedsArrayStrings.Num())
980     Перебор — for (const FString& NeededString : NeedsArrayStrings)
982       Объявляет — FIoHash BlobHash;
983       Вызывает LexFromString(BlobHash, *NeededString)
984       Если (!BlobHash.IsZero())
986         Вызывает NeededBlobHashes.Add(BlobHash)
991 Вызывает RequestTimer.Stop()
992 Вызывает OnComplete({NeededBlobHashes, EStatus::Ok})
```

<a id="sym-942960"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRef::__anon6a2b26560802

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 966 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRef::__anon6a2b26560802(FCbFieldView AttachmentFieldView)
```

Лямбда AST · строки 966–972

```
965 Захват лямбды — [&NeededBlobHashes]
967 Объявляет — FIoHash AttachmentHash = AttachmentFieldView.AsHash();
968 Если (!AttachmentHash.IsZero())
970   Вызывает NeededBlobHashes.Add(AttachmentHash)
```

<a id="sym-942961"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 995 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs(FCbPackage && Package,FCachePutRefResponse && Response)
```

Границы Ctags · строки 995–1095

```
997 Если (Response.Status != EStatus::Ok)
999   Если (Response.Status == EStatus::Error)
1001     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Failed to put reference object for put of %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1004   Вызывает EndPut(Response.Status)
1005   Завершает вызов без значения
1008 Объявляет — FRequestTimer RequestTimer(RequestStats);
1011 Объявляет — TStringBuilder<128> ExpectedHashes;
1012 Объявляет — bool bExpectedHashesSerialized = false;
1015 Объявляет — TArray<FCompressedBuffer> Blobs;
1016 Перебор — for (const FIoHash& NeededBlobHash : Response.NeededBlobHashes)
1018   Если (const FCbAttachment* Attachment = Package.FindAttachment(NeededBlobHash))
1020     Объявляет — FCompressedBuffer Blob;
1021     Если (Attachment->IsCompressedBinary())
1023       Записывает в Blob значение Attachment->AsCompressedBinary()
1025     Иначе
1025       Если (Attachment->IsBinary())
1027         Записывает в Blob значение FValue::Compress(Attachment->AsCompositeBinary()).GetData()
1029       Иначе
1031         Записывает в Blob значение FValue::Compress(Attachment->AsObject().GetBuffer()).GetData()
1033     Вызывает Blobs.Emplace(MoveTemp(Blob))
1035   Иначе
1037     Если (!bExpectedHashesSerialized)
1039       Перебор — for (const FCbAttachment& PackageAttachment : Package.GetAttachments())
1041         Операция — ExpectedHashes << PackageAttachment.GetHash() << TEXTVIEW(", ")
1043       Если (ExpectedHashes.Len() >= 2)
1045         Вызывает ExpectedHashes.RemoveSuffix(2)
1047       Записывает в bExpectedHashesSerialized значение true
1049     Вызывает UE_LOGF(LogDerivedDataCache, Display, "%ls: Server reported needed hash '%ls' that is outside the set of expected hashes (%ls) for put of %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(NeededBlobHash), *ExpectedHashes, *WriteToString<96>(Key), *Name)
1054 Если (Blobs.IsEmpty())
1056   Вызывает RequestTimer.Stop()
1057   Вызывает EndPut(EStatus::Ok)
1058   Завершает вызов без значения
1061 Записывает в TotalBlobUploads значение Blobs.Num()
1062 Вызывает PendingBlobUploads.store(TotalBlobUploads, std::memory_order_relaxed)
1064 Объявляет — FRequestBarrier Barrier(Owner);
1065 Перебор — for (const FCompressedBuffer& Blob : Blobs)
1067   Вызывает CacheStore.WaitForHttpOperationAsync(Owner, EOperationCategory::PutBlobs, [Self = TRefCountPtr(this), Blob](TUniquePtr<FHttpOperation>&& Operation) { if (UNLIKELY(!Operation)) { Self->EndPutBlob(nullptr, 0); return; } FHttpOperation& LocalOperation = *Operation; if (GDerivedDataCacheHttpUseOldBlobEndpoints.GetValueOnAnyThread()) { LocalOperation.SetUri(WriteToAnsiString<256>(Self->CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/compressed-blobs/"), Self->CacheStore.Namespace, '/', Blob.GetRawHash())); } else { LocalOperation.SetUri(WriteToAnsiString<256>(Self->CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), Self->CacheStore.Namespace, '/', Self->Key.Bucket, '/', Self->Key.Hash, ANSITEXTVIEW("/blobs/"), Blob.GetRawHash())); } LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*Self->CacheStore.UnixSocketPath)); LocalOperation.SetMethod(EHttpMethod::Put); LocalOperation.SetContentType(EHttpMediaType::CompressedBinary); LocalOperation.SetBody(Blob.GetCompressed()); LocalOperation.SendAsync(Self->Owner, [Self, Operation = MoveTemp(Operation), LogicalSize = Blob.GetRawSize()] { Operation->GetStats(Self->RequestStats); Self->EndPutBlob(Operation.Get(), LogicalSize); }); })
```

<a id="sym-942962"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs::__anon6a2b26560902

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1068 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs::__anon6a2b26560902(TUniquePtr<FHttpOperation>&& Operation)
```

Лямбда AST · строки 1068–1093

```
1067 Захват лямбды — [Self = TRefCountPtr(this), Blob]
1069 Если (UNLIKELY(!Operation))
1071   Вызывает Self->EndPutBlob(nullptr, 0)
1072   Завершает вызов без значения
1075 Объявляет — FHttpOperation& LocalOperation = *Operation;
1076 Если (GDerivedDataCacheHttpUseOldBlobEndpoints.GetValueOnAnyThread())
1078   Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(Self->CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/compressed-blobs/"), Self->CacheStore.Namespace, '/', Blob.GetRawHash()))
1080 Иначе
1082   Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(Self->CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), Self->CacheStore.Namespace, '/', Self->Key.Bucket, '/', Self->Key.Hash, ANSITEXTVIEW("/blobs/"), Blob.GetRawHash()))
1084 Вызывает LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*Self->CacheStore.UnixSocketPath))
1085 Вызывает LocalOperation.SetMethod(EHttpMethod::Put)
1086 Вызывает LocalOperation.SetContentType(EHttpMediaType::CompressedBinary)
1087 Вызывает LocalOperation.SetBody(Blob.GetCompressed())
1088 Вызывает LocalOperation.SendAsync(Self->Owner, [Self, Operation = MoveTemp(Operation), LogicalSize = Blob.GetRawSize()] { Operation->GetStats(Self->RequestStats); Self->EndPutBlob(Operation.Get(), LogicalSize); })
```

<a id="sym-942963"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs::__anon6a2b26560902::__anon6a2b26560a02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1089 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::BeginPutBlobs::__anon6a2b26560902::__anon6a2b26560a02
```

Лямбда AST · строки 1089–1092

```
1088 Захват лямбды — [Self, Operation = MoveTemp(Operation), LogicalSize = Blob.GetRawSize()]
1090 Вызывает Operation->GetStats(Self->RequestStats)
1091 Вызывает Self->EndPutBlob(Operation.Get(), LogicalSize)
```

<a id="sym-942964"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutBlob

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1097 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutBlob(FHttpOperation * Operation,uint64 LogicalSize)
```

Границы Ctags · строки 1097–1132

```
1099 Если (Operation)
1101   Объявляет — const int32 StatusCode = Operation->GetStatusCode();
1102   Если (Operation->GetErrorCode() == EHttpErrorCode::None && StatusCode >= 200 && StatusCode <= 204)
1104     Вызывает SuccessfulBlobUploads.fetch_add(1, std::memory_order_relaxed)
1105     Объявляет — TUniqueLock Lock(RequestStats.Mutex.Get());
1106     Обновляет RequestStats.LogicalWriteSize операцией += с LogicalSize
1110 Если (PendingBlobUploads.fetch_sub(1, std::memory_order_relaxed) == 1)
1112   Объявляет — const uint32 LocalSuccessfulBlobUploads = SuccessfulBlobUploads.load(std::memory_order_relaxed);
1113   Если (Owner.IsCanceled())
1115     Вызывает EndPut(EStatus::Canceled)
1117   Иначе
1117     Если (LocalSuccessfulBlobUploads == TotalBlobUploads)
1119       Вызывает BeginOperation(/*bFinalize*/ true, /*bAllowOverwrite*/ false, [Self = TRefCountPtr(this)](FCachePutRefResponse&& Response) { Self->EndPutRefFinalize(MoveTemp(Response)); })
1124     Иначе
1126       Объявляет — const uint32 FailedBlobUploads = TotalBlobUploads - LocalSuccessfulBlobUploads;
1127       Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Failed to put %d/%d blobs for put of %ls from '%ls'", *CacheStore.NodeName, FailedBlobUploads, TotalBlobUploads, *WriteToString<96>(Key), *Name)
1129       Вызывает EndPut(EStatus::Error)
```

<a id="sym-942965"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutBlob::__anon6a2b26560b02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1120 · function

```
UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutBlob::__anon6a2b26560b02(FCachePutRefResponse&& Response)
```

Лямбда AST · строки 1120–1122

```
1119 Захват лямбды — [Self = TRefCountPtr(this)]
1121 Вызывает Self->EndPutRefFinalize(MoveTemp(Response))
```

<a id="sym-942966"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRefFinalize

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1134 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPutRefFinalize(FCachePutRefResponse && Response)
```

Границы Ctags · строки 1134–1143

```
1136 Если (Response.Status == EStatus::Error)
1138   Вызывает UE_LOGF(LogDerivedDataCache, Log, "%ls: Failed to finalize reference object for put of %ls from '%ls'", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1142 Вызывает EndPut(Response.Status)
```

<a id="sym-942967"></a>

## UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPut

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1145 · function

```
void UE::DerivedData::FHttpCacheStore::FPutPackageOp::EndPut(EStatus Status)
```

Границы Ctags · строки 1145–1156

```
1147 Записывает в RequestStats.EndTime значение FMonotonicTimePoint::Now()
1148 Записывает в RequestStats.Status значение Status
1150 Объявляет — FOnPackageComplete LocalOnComplete = MoveTemp(OnPackageComplete);
1151 Вызывает LocalOnComplete({Status, MoveTemp(ExistingObject)})
1152 Если (CacheStore.StoreStats)
1154   Вызывает CacheStore.StoreStats->AddRequest(RequestStats)
```

<a id="sym-942968"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::New

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1164 · function

```
TRefCountPtr<FGetRecordOp> UE::DerivedData::FHttpCacheStore::FGetRecordOp::New(FHttpCacheStore & CacheStore,IRequestOwner & Owner,const FSharedString & Name)
```

AST · строки 1164–1167

```
1166 Возвращает new FGetRecordOp(CacheStore, Owner, Name)
```

<a id="sym-942969"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1176 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly(const FCacheKey & Key,const ECachePolicy RecordPolicy,FOnRecordComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942986)

<a id="sym-942970"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecord

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1177 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecord(const FCacheKey & Key,const FCacheRecordPolicy & Policy,FOnRecordComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942990)

<a id="sym-942971"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1186 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetValues(TConstArrayView<FValueWithId> Values,FOnValueComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942997)

<a id="sym-942972"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::ReadStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1188 · function

```
const FRequestStats & UE::DerivedData::FHttpCacheStore::FGetRecordOp::ReadStats() const
```

Границы Ctags · строки 1188–1188

```
1188 Возвращает RequestStats
```

<a id="sym-942973"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EditStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1189 · function

```
FRequestStats & UE::DerivedData::FHttpCacheStore::FGetRecordOp::EditStats()
```

Границы Ctags · строки 1189–1189

```
1189 Возвращает RequestStats
```

<a id="sym-942974"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::RecordStats

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1190 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::RecordStats(EStatus Status)
```

[Разбор связанной реализации](symbols-0944.md#sym-943002)

<a id="sym-942975"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetFailedValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1192 · function

```
int32 UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetFailedValues() const
```

AST · строки 1192–1192

```
1192 Возвращает FailedValues
```

<a id="sym-942976"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::PrepareForPendingValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1193 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::PrepareForPendingValues(int32 InPendingValues)
```

Выполняет присваивание PendingValues из InPendingValues. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1193–1193

```
1193 Записывает в PendingValues значение InPendingValues
```

<a id="sym-942977"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueFetch

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1194 · prototype

```
bool UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueFetch(const FValueWithId & Value,bool bAppendToPackage)
```

[Разбор связанной реализации](symbols-0943.md#sym-942992)

<a id="sym-942978"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueExists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1195 · prototype

```
bool UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueExists(EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942993)

<a id="sym-942979"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::FGetRecordOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1198 · prototype

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::FGetRecordOp(FHttpCacheStore & CacheStore,IRequestOwner & Owner,const FSharedString & Name)
```

[Разбор связанной реализации](symbols-0943.md#sym-942985)

<a id="sym-942980"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1200 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetRef(TUniquePtr<FHttpOperation> Operation)
```

[Разбор связанной реализации](symbols-0943.md#sym-942989)

<a id="sym-942981"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1202 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValues(const FCacheRecord & Record,const FCacheRecordPolicy & Policy,FOnRecordComplete && OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942994)

<a id="sym-942982"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1203 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValues(const FCacheRecordPolicy & Policy,EStatus Status)
```

[Разбор связанной реализации](symbols-0943.md#sym-942996)

<a id="sym-942983"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1205 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValue(TUniquePtr<FHttpOperation> && Operation,const FValueWithId & Value,const TSharedRef<FOnValueComplete> & OnComplete)
```

[Разбор связанной реализации](symbols-0943.md#sym-942999)

<a id="sym-942984"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1206 · prototype

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValue(FHttpOperation & Operation,const FValueWithId & Value,const FOnValueComplete & OnComplete)
```

[Разбор связанной реализации](symbols-0944.md#sym-943001)

<a id="sym-942985"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::FGetRecordOp

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1222 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::FGetRecordOp(FHttpCacheStore & InCacheStore,IRequestOwner & InOwner,const FSharedString & InName)
```

Выполняет присваивание RequestStats.Name из Name. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1222–1228

```
1227 Записывает в RequestStats.Name значение Name
```

<a id="sym-942986"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1230 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly(const FCacheKey & InKey,const ECachePolicy RecordPolicy,FOnRecordComplete && InOnComplete)
```

Границы Ctags · строки 1230–1284

```
1232 Объявляет — FRequestTimer RequestTimer(RequestStats);
1234 Записывает в Key значение InKey
1236 Если (!CacheStore.IsUsable())
1238   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%ls' because this cache store is not available", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1241   Возвращает InOnComplete({FCacheRecord(Key), EStatus::Error})
1245 Если (!EnumHasAnyFlags(RecordPolicy, ECachePolicy::QueryRemote))
1247   Вызывает UE_LOGF(LogDerivedDataCache, VeryVerbose, "%ls: Skipped get of %ls from '%ls' due to cache policy", *CacheStore.NodeName, *WriteToString<96>(Key), *Name)
1249   Возвращает InOnComplete({FCacheRecord(Key), EStatus::Error})
1252 Записывает в OnRecordComplete значение MoveTemp(InOnComplete)
1253 Записывает в RequestStats.Bucket значение Key.Bucket
1255 Вызывает RequestTimer.Stop()
1256 Вызывает CacheStore.WaitForHttpOperationAsync(Owner, EOperationCategory::GetRef, [Self = TRefCountPtr(this)](TUniquePtr<FHttpOperation>&& Operation) { if (UNLIKELY(!Operation)) { Self->EndGetRef(MoveTemp(Operation)); return; } TAnsiStringBuilder<64> Bucket; Algo::Transform(Self->Key.Bucket.ToString(), AppendChars(Bucket), FCharAnsi::ToLower); FHttpOperation& LocalOperation = *Operation; LocalOperation.SetUri(WriteToAnsiString<256>(Self->CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), Self->CacheStore.Namespace, '/', Bucket, '/', Self->Key.Hash)); LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*Self->CacheStore.UnixSocketPath)); LocalOperation.SetMethod(EHttpMethod::Get); LocalOperation.AddAcceptType(EHttpMediaType::CbObject); if (TUniqueLock Lock(Self->CacheStore.OverwriteKeysMutex); Self->CacheStore.OverwriteKeys.Contains(Self->Key)) { LocalOperation.AddHeader(ANSITEXTVIEW("X-Jupiter-Force-Consistent-Read"), ANSITEXTVIEW("true")); } LocalOperation.SetExpectedStatusCodes({404}); LocalOperation.SendAsync(Self->Owner, [Self, Operation = MoveTemp(Operation)]() mutable { Operation->GetStats(Self->RequestStats); Self->EndGetRef(MoveTemp(Operation)); }); })
```

<a id="sym-942987"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly::__anon6a2b26560c02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1257 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly::__anon6a2b26560c02(TUniquePtr<FHttpOperation>&& Operation)
```

Лямбда AST · строки 1257–1283

```
1256 Захват лямбды — [Self = TRefCountPtr(this)]
1258 Если (UNLIKELY(!Operation))
1260   Вызывает Self->EndGetRef(MoveTemp(Operation))
1261   Завершает вызов без значения
1264 Объявляет — TAnsiStringBuilder<64> Bucket;
1265 Вызывает Algo::Transform(Self->Key.Bucket.ToString(), AppendChars(Bucket), FCharAnsi::ToLower)
1267 Объявляет — FHttpOperation& LocalOperation = *Operation;
1268 Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(Self->CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), Self->CacheStore.Namespace, '/', Bucket, '/', Self->Key.Hash))
1269 Вызывает LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*Self->CacheStore.UnixSocketPath))
1270 Вызывает LocalOperation.SetMethod(EHttpMethod::Get)
1271 Вызывает LocalOperation.AddAcceptType(EHttpMediaType::CbObject)
1272 Если (TUniqueLock Lock(Self->CacheStore.OverwriteKeysMutex); Self->CacheStore.OverwriteKeys.Contains(Self->Key))
1274   Вызывает LocalOperation.AddHeader(ANSITEXTVIEW("X-Jupiter-Force-Consistent-Read"), ANSITEXTVIEW("true"))
1276 Вызывает LocalOperation.SetExpectedStatusCodes({404})
1278 Вызывает LocalOperation.SendAsync(Self->Owner, [Self, Operation = MoveTemp(Operation)]() mutable { Operation->GetStats(Self->RequestStats); Self->EndGetRef(MoveTemp(Operation)); })
```

<a id="sym-942988"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly::__anon6a2b26560c02::__anon6a2b26560d02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1279 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecordOnly::__anon6a2b26560c02::__anon6a2b26560d02()
```

Лямбда AST · строки 1279–1282

```
1278 Захват лямбды — [Self, Operation = MoveTemp(Operation)]
1280 Вызывает Operation->GetStats(Self->RequestStats)
1281 Вызывает Self->EndGetRef(MoveTemp(Operation))
```

<a id="sym-942989"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetRef

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1286 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetRef(TUniquePtr<FHttpOperation> Operation)
```

Границы Ctags с фрагментами · строки 1286–1365

```
1288 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HttpDDC_GetPackage_EndGetRef)
1290 Объявляет — FRequestTimer RequestTimer(RequestStats);
1292 Объявляет — FOptionalCacheRecord Record;
1293 Объявляет — EStatus Status = Operation ? EStatus::Error : EStatus::Canceled;
1294 Операция — ON_SCOPE_EXIT { Operation.Reset()
1297 Если (Record.IsNull())
1299   Записывает в Record значение FCacheRecord(Key)
1301 Вызывает RequestTimer.Stop()
1303 Объявляет — FOnRecordComplete LocalOnComplete = MoveTemp(OnRecordComplete);
1304 Вызывает LocalOnComplete({MoveTemp(Record).Get(), Status})
```

<a id="sym-942990"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecord

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1367 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecord(const FCacheKey & LocalKey,const FCacheRecordPolicy & Policy,FOnRecordComplete && OnComplete)
```

Границы Ctags · строки 1367–1380

```
1369 Вызывает GetRecordOnly(LocalKey, Policy.GetRecordPolicy(), [Self = TRefCountPtr(this), Policy, OnComplete = MoveTemp(OnComplete)](FRecordResponse&& Response) mutable { if (Response.Status == EStatus::Ok) { Self->BeginGetValues(Response.Record, Policy, MoveTemp(OnComplete)); } else { OnComplete(MoveTemp(Response)); } })
```

<a id="sym-942991"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecord::__anon6a2b26560e02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1370 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetRecord::__anon6a2b26560e02(FRecordResponse&& Response)
```

Лямбда AST · строки 1370–1379

```
1369 Захват лямбды — [Self = TRefCountPtr(this), Policy, OnComplete = MoveTemp(OnComplete)]
1371 Если (Response.Status == EStatus::Ok)
1373   Вызывает Self->BeginGetValues(Response.Record, Policy, MoveTemp(OnComplete))
1375 Иначе
1377   Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-942992"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueFetch

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1382 · function

```
bool UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueFetch(const FValueWithId & Value,bool bAppendToPackage)
```

Границы Ctags · строки 1382–1398

```
1384 Объявляет — TDynamicUniqueLock Lock(Mutex);
1385 Объявляет — const bool bComplete = --PendingValues == 0;
1386 Если (Value.HasData())
1388   Если (bAppendToPackage)
1390     Вызывает Package.AddAttachment(FCbAttachment(Value.GetData()))
1393 Иначе
1395   Операция — ++FailedValues
1397 Возвращает bComplete
```

<a id="sym-942993"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueExists

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1400 · function

```
bool UE::DerivedData::FHttpCacheStore::FGetRecordOp::FinishPendingValueExists(EStatus Status)
```

Границы Ctags · строки 1400–1409

```
1402 Объявляет — TDynamicUniqueLock Lock(Mutex);
1403 Объявляет — const bool bComplete = --PendingValues == 0;
1404 Если (Status != EStatus::Ok)
1406   Операция — ++FailedValues
1408 Возвращает bComplete
```

<a id="sym-942994"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1411 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValues(const FCacheRecord & Record,const FCacheRecordPolicy & Policy,FOnRecordComplete && OnComplete)
```

Границы Ctags · строки 1411–1445

```
1413 Объявляет — FRequestTimer RequestTimer(RequestStats);
1415 Записывает в OnRecordComplete значение MoveTemp(OnComplete)
1417 Объявляет — TArray<FValueWithId> RequiredGets;
1419 Перебор — for (const FValueWithId& Value : Record.GetValues())
1421   Объявляет — const ECachePolicy ValuePolicy = Policy.GetValuePolicy(Value.GetId());
1422   Если (EnumHasAnyFlags(ValuePolicy, ECachePolicy::QueryRemote) && !EnumHasAnyFlags(ValuePolicy, ECachePolicy::SkipData))
1424     Вызывает RequiredGets.Emplace(Value)
1428 Вызывает PrepareForPendingValues(RequiredGets.Num())
1430 Вызывает RequestTimer.Stop()
1432 Если (PendingValues == 0)
1434   Вызывает EndGetValues(Policy, EStatus::Ok)
1435   Завершает вызов без значения
1438 Вызывает GetValues(RequiredGets, [Self = TRefCountPtr(this), Policy](FValueResponse&& Response) { if (Self->FinishPendingValueFetch(Response.Value, true)) { Self->EndGetValues(Policy, Response.Status); } })
```

<a id="sym-942995"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValues::__anon6a2b26560f02

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1439 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValues::__anon6a2b26560f02(FValueResponse&& Response)
```

Лямбда AST · строки 1439–1444

```
1438 Захват лямбды — [Self = TRefCountPtr(this), Policy]
1440 Если (Self->FinishPendingValueFetch(Response.Value, true))
1442   Вызывает Self->EndGetValues(Policy, Response.Status)
```

<a id="sym-942996"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1447 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::EndGetValues(const FCacheRecordPolicy & Policy,EStatus Status)
```

Границы Ctags · строки 1447–1482

```
1449 Объявляет — FCacheRecordBuilder RecordBuilder(Key);
1450 Если (FOptionalCacheRecord Record = FCacheRecord::Load(Package))
1452   Если (!EnumHasAnyFlags(Policy.GetRecordPolicy(), ECachePolicy::SkipMeta))
1454     Вызывает RecordBuilder.SetMeta(CopyTemp(Record.Get().GetMeta()))
1456   Перебор — for (const FValueWithId& Value : Record.Get().GetValues())
1458     Объявляет — const ECachePolicy ValuePolicy = Policy.GetValuePolicy(Value.GetId());
1459     Если (EnumHasAnyFlags(ValuePolicy, ECachePolicy::QueryRemote) && !EnumHasAnyFlags(ValuePolicy, ECachePolicy::SkipData))
1461       Если (Status == EStatus::Ok && !Value.HasData())
1463         Записывает в Status значение EStatus::Error
1465       Вызывает RecordBuilder.AddValue(Value)
1467     Иначе
1469       Вызывает RecordBuilder.AddValue(Value.RemoveData())
1474 Если (FailedValues)
1476   Записывает в Status значение EStatus::Error
1480 Объявляет — FOnRecordComplete LocalOnComplete = MoveTemp(OnRecordComplete);
1481 Вызывает LocalOnComplete({RecordBuilder.Build(), Status})
```

<a id="sym-942997"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetValues

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1484 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetValues(TConstArrayView<FValueWithId> Values,FOnValueComplete && OnComplete)
```

Границы Ctags · строки 1484–1522

```
1486 Объявляет — int32 MissingDataCount = 0;
1487 Перебор — for (const FValueWithId& Value : Values)
1489   Если (Value.HasData())
1491     Вызывает OnComplete({Value, EStatus::Ok})
1492     Переходит к следующей итерации — continue;
1494   Операция — ++MissingDataCount
1497 Если (MissingDataCount == 0)
1499   Завершает вызов без значения
1504 Объявляет — FRequestTimer RequestTimer(RequestStats);
1505 Вызывает RequestTimer.Stop()
1507 Объявляет — FRequestBarrier Barrier(Owner);
1508 Объявляет — TSharedRef<FOnValueComplete> SharedOnComplete = MakeShared<FOnValueComplete>(MoveTemp(OnComplete));
1509 Перебор — for (const FValueWithId& Value : Values)
1511   Если (Value.HasData())
1513     Вызывает (*SharedOnComplete)({Value, EStatus::Ok})
1514     Переходит к следующей итерации — continue;
1517   Вызывает CacheStore.WaitForHttpOperationAsync(Owner, EOperationCategory::GetBlobs, [Self = TRefCountPtr(this), SharedOnComplete, Value](TUniquePtr<FHttpOperation>&& Operation) { Self->BeginGetValue(MoveTemp(Operation), Value, SharedOnComplete); })
```

<a id="sym-942998"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetValues::__anon6a2b26561002

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1518 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::GetValues::__anon6a2b26561002(TUniquePtr<FHttpOperation>&& Operation)
```

Лямбда AST · строки 1518–1520

```
1517 Захват лямбды — [Self = TRefCountPtr(this), SharedOnComplete, Value]
1519 Вызывает Self->BeginGetValue(MoveTemp(Operation), Value, SharedOnComplete)
```

<a id="sym-942999"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValue

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1524 · function

```
void UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValue(TUniquePtr<FHttpOperation> && Operation,const FValueWithId & Value,const TSharedRef<FOnValueComplete> & OnComplete)
```

Границы Ctags · строки 1524–1552

```
1529 Если (UNLIKELY(!Operation))
1531   Вызывает (*OnComplete)({Value, EStatus::Canceled})
1532   Завершает вызов без значения
1535 Объявляет — FHttpOperation& LocalOperation = *Operation;
1536 Если (GDerivedDataCacheHttpUseOldBlobEndpoints.GetValueOnAnyThread())
1538   Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/compressed-blobs/"), CacheStore.Namespace, '/', Value.GetRawHash()))
1540 Иначе
1542   Вызывает LocalOperation.SetUri(WriteToAnsiString<256>(CacheStore.EffectiveDomain, ANSITEXTVIEW("/api/v1/refs/"), CacheStore.Namespace, '/', Key.Bucket, '/', Key.Hash, ANSITEXTVIEW("/blobs/"), Value.GetRawHash()))
1544 Вызывает LocalOperation.SetUnixSocketPath(StringCast<ANSICHAR>(*CacheStore.UnixSocketPath))
1545 Вызывает LocalOperation.SetMethod(EHttpMethod::Get)
1546 Вызывает LocalOperation.AddAcceptType(EHttpMediaType::Any)
1547 Вызывает LocalOperation.SetExpectedStatusCodes({404})
1548 Вызывает LocalOperation.SendAsync(Owner, [Self = TRefCountPtr(this), Operation = MoveTemp(Operation), OnComplete, Value] { Self->EndGetValue(*Operation, Value, *OnComplete); })
```

<a id="sym-943000"></a>

## UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValue::__anon6a2b26561102

Source/Developer/DerivedDataCache/Private/HttpCacheStore.cpp, строка 1549 · function

```
UE::DerivedData::FHttpCacheStore::FGetRecordOp::BeginGetValue::__anon6a2b26561102
```

Лямбда AST · строки 1549–1551

```
1548 Захват лямбды — [Self = TRefCountPtr(this), Operation = MoveTemp(Operation), OnComplete, Value]
1550 Вызывает Self->EndGetValue(*Operation, Value, *OnComplete)
```

