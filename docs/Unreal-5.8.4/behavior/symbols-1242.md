# Записи 1241001–1242000

[По модулям](README.md) · [Предыдущий том](symbols-1241.md) · [Следующий том](symbols-1243.md)

<a id="sym-1241001"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 759 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::Dispatch(FIoResponse & Response,FDerivedDataIoPriority Priority)
```

AST с фрагментами · строки 759–818

```
761 Ветка препроцессора — #if WITH_EDITORONLY_DATA
762   Объявляет — FRequestBarrier Barrier(Response.Owner);
765 Объявляет — FIoResponseDispatcher Dispatcher;
766 Записывает в Dispatcher.Priority значение Priority
768 Объявляет — int32 RequestIndex = -1;
769 Перебор — for (FIoRequestState& Request : Response.Requests)
771   Операция — ++RequestIndex
772   Если (FIoCookedState* CookedState = Request.State.TryGet<FIoCookedState>())
774     Вызывает Dispatcher.DispatchCooked(Response, Request, *CookedState)
776   Ветка препроцессора — #if WITH_EDITORONLY_DATA
777     Вложенное определение — else if (FIoEditorState* EditorState = Request.State.TryGet<FIoEditorState>())
782   Операция — else { Request.SetStatus(EDerivedDataIoStatus::Error)
```

<a id="sym-1241002"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::Dispatch::__anon4fbec3210202

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 795 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::Dispatch::__anon4fbec3210202(FCacheGetResponse&& CacheResponse)
```

Лямбда AST · строки 795–797

```
794 Захват лямбды — [Response = &Response]
796 Вызывает OnCacheRecordRequestComplete(*Response, MoveTemp(CacheResponse))
```

<a id="sym-1241003"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::Dispatch::__anon4fbec3210302

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 804 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::Dispatch::__anon4fbec3210302(FCacheGetValueResponse&& CacheResponse)
```

Лямбда AST · строки 804–806

```
803 Захват лямбды — [Response = &Response]
805 Вызывает OnCacheValueRequestComplete(*Response, MoveTemp(CacheResponse))
```

<a id="sym-1241004"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::Dispatch::__anon4fbec3210402

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 813 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::Dispatch::__anon4fbec3210402(FCacheGetChunkResponse&& CacheResponse)
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [Response = &Response]
814 Вызывает OnCacheChunkRequestComplete(*Response, MoveTemp(CacheResponse))
```

<a id="sym-1241005"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchCooked

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 820 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchCooked(FIoResponse & Response,FIoRequestState & Request,FIoCookedState & State)
```

AST · строки 820–852

```
822 Объявляет — FIoChunkId ChunkId;
823 Вызывает ChunkId.Set(MakeMemoryView(State.CookedData.ChunkId))
824 Если (Request.Type == EIoRequestType::Read)
826   Вызывает Response.BeginRequest()
827   Записывает в State.Request значение Batch.ReadWithCallback( ChunkId, MakeIoReadOptions(State, Request.Options), ConvertToIoDispatcherPriority(Priority), [Response = &Response, &Request](TIoStatusOr<FIoBuffer> Buffer) { OnIoRequestComplete(*Response, Request, MoveTemp(Buffer)); })
836 Иначе
838   Объявляет — TIoStatusOr<uint64> Size = FIoDispatcher::Get().GetSizeForChunk(ChunkId);
839   Если (Size.IsOk())
841     Объявляет — const uint64 TotalSize = Size.ValueOrDie();
842     Объявляет — const uint64 RequestOffset = Request.Options.GetOffset();
843     Объявляет — const uint64 AvailableSize = RequestOffset <= TotalSize ? TotalSize - RequestOffset : 0;
844     Записывает в Request.Size значение FMath::Min(Request.Options.GetSize(), AvailableSize)
845     Вызывает Request.SetStatus(EDerivedDataIoStatus::Ok)
847   Иначе
849     Вызывает Request.SetStatus(EDerivedDataIoStatus::Error)
```

<a id="sym-1241006"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchCooked::__anon4fbec3210502

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 832 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::DispatchCooked::__anon4fbec3210502(TIoStatusOr<FIoBuffer> Buffer)
```

Лямбда AST · строки 832–834

```
831 Захват лямбды — [Response = &Response, &Request]
833 Вызывает OnIoRequestComplete(*Response, Request, MoveTemp(Buffer))
```

<a id="sym-1241007"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::MakeIoReadOptions

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 854 · function

```
FIoReadOptions UE::DerivedData::Private::FIoResponseDispatcher::MakeIoReadOptions(const FIoCookedState & State,const FDerivedDataIoOptions & Options)
```

AST · строки 854–882

```
858 Объявляет — const FCookedData& CookedData = State.CookedData;
859 Объявляет — const uint64 LocalOffset = Options.GetOffset();
860 Объявляет — const uint64 TotalOffset = CookedData.ChunkOffset + LocalOffset;
862 Объявляет — FIoReadOptions ReadOptions;
863 Вызывает ReadOptions.SetTargetVa(Options.GetTarget())
865 Если (Options.GetSize() == MAX_uint64)
867   Если (CookedData.ChunkSize == MAX_uint64)
869     Вызывает ReadOptions.SetRange(TotalOffset, MAX_uint64)
871   Иначе
873     Вызывает ReadOptions.SetRange(TotalOffset, LocalOffset <= CookedData.ChunkSize ? CookedData.ChunkSize - LocalOffset : 0)
876 Иначе
878   Вызывает ReadOptions.SetRange(TotalOffset, Options.GetSize())
881 Возвращает ReadOptions
```

<a id="sym-1241008"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnIoRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 884 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnIoRequestComplete(FIoResponse & Response,FIoRequestState & Request,TIoStatusOr<FIoBuffer> StatusOrBuffer)
```

AST · строки 884–918

```
889 Объявляет — FIoCookedState& State = Request.State.Get<FIoCookedState>();
891 Если (StatusOrBuffer.IsOk())
893   Объявляет — FIoBuffer Data = StatusOrBuffer.ConsumeValueOrDie();
894   Объявляет — const uint64 DataSize = Data.GetSize();
897   Если (Request.Options.GetTarget())
899     Записывает в Request.Data значение FSharedBuffer::MakeView(Request.Options.GetTarget(), DataSize)
901   Иначе
903     Записывает в Request.Data значение FSharedBuffer::TakeOwnership(Data.Release().ConsumeValueOrDie(), DataSize, FMemory::Free)
906   Записывает в Request.Size значение DataSize
908   Вызывает Request.SetStatus(EDerivedDataIoStatus::Ok)
910 Иначе
912   Объявляет — const bool bCanceled = StatusOrBuffer.Status().GetErrorCode() == EIoErrorCode::Cancelled;
913   Вызывает Request.SetStatus(bCanceled ? EDerivedDataIoStatus::Canceled : EDerivedDataIoStatus::Error)
916 Вызывает State.Request.Release()
917 Вызывает Response.EndRequest()
```

<a id="sym-1241009"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 922 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor(FIoResponse & Response,FIoRequestState & Request,FIoEditorState & Editor,int32 RequestIndex)
```

AST · строки 922–1098

```
928 Операция — struct FVisitor { void operator()(const FCompositeBufferWithHash& BufferWithHash) const { const uint64 TotalSize = BufferWithHash.Buffer.GetSize(); Editor->Hash = BufferWithHash.Hash; const uint64 RequestOffset = Request->Options.GetOffset(); const uint64 AvailableSize = RequestOffset <= TotalSize ? TotalSize - RequestOffset : 0; const uint64 RequestSize = FMath::Min(Request->Options.GetSize(), AvailableSize); Request->Size = RequestSize; if (Request->Type == EIoRequestType::Read) { auto Execute = [Response = Response, Request = Request, &BufferWithHash, RequestSize] { if (void* Target = Request->Options.GetTarget()) { const FMutableMemoryView TargetView(Target, RequestSize); BufferWithHash.Buffer.CopyTo(TargetView, Request->Options.GetOffset()); Request->Data = FSharedBuffer::MakeView(TargetView); } else { Request->Data = BufferWithHash.Buffer.Mid(Request->Options.GetOffset(), RequestSize).ToShared(); } Request->SetStatus(EDerivedDataIoStatus::Ok); Response->EndRequest(); }; // Execute small copy tasks inline to avoid task overhead. Response->BeginRequest(); if (RequestSize <= 64 * 1024) { Execute(); } else { FRequestBarrier Barrier(Response->Owner); Response->Owner.LaunchTask(TEXT("DerivedDataCopy"), MoveTemp(Execute)); } } else if (Request->Type == EIoRequestType::Compress) { Response->BeginRequest(); FRequestBarrier Barrier(Response->Owner); Response->Owner.LaunchTask(TEXT("DerivedDataCompress"), [Response = Response, Request = Request, &BufferWithHash] { Request->State.Get<FIoEditorState>().CompressedData = FValue::Compress(BufferWithHash.Buffer).GetData(); Request->SetStatus(EDerivedDataIoStatus::Ok); Response->EndRequest(); }); } else { Request->SetStatus(EDerivedDataIoStatus::Ok); } } void operator()(const FCompressedBuffer& Buffer) const { const uint64 TotalSize = Buffer.GetRawSize(); Editor->Hash = Buffer.GetRawHash(); const uint64 RequestOffset = Request->Options.GetOffset(); const uint64 AvailableSize = RequestOffset <= TotalSize ? TotalSize - RequestOffset : 0; const uint64 RequestSize = FMath::Min(Request->Options.GetSize(), AvailableSize); Request->Size = RequestSize; if (Request->Type == EIoRequestType::Read) { auto Execute = [Response = Response, Request = Request, &Buffer, RequestSize] { FCompressedBufferReader Reader(Buffer); if (void* Target = Request->Options.GetTarget()) { const FMutableMemoryView TargetView(Target, RequestSize); if (Reader.TryDecompressTo(TargetView, Request->Options.GetOffset())) { Request->Data = FSharedBuffer::MakeView(TargetView); } } else { Request->Data = Reader.Decompress(Request->Options.GetOffset(), RequestSize); } Request->SetStatus(Request->Data ? EDerivedDataIoStatus::Ok : EDerivedDataIoStatus::Error); Response->EndRequest(); }; // Execute small decompression tasks inline to avoid task overhead. Response->BeginRequest(); if (RequestSize <= 16 * 1024) { Execute(); } else { FRequestBarrier Barrier(Response->Owner); Response->Owner.LaunchTask(TEXT("DerivedDataDecompress"), MoveTemp(Execute)); } } else if (Request->Type == EIoRequestType::Compress) { Request->State.Get<FIoEditorState>().CompressedData = Buffer; Request->SetStatus(EDerivedDataIoStatus::Ok); } else { Request->SetStatus(EDerivedDataIoStatus::Ok); } } void operator()(const FCacheKeyWithId& CacheKeyWithId) const { Editor->CacheKey = CacheKeyWithId.Key; Editor->CacheValueId = CacheKeyWithId.Id; if (Request->Type == EIoRequestType::Compress) { if (CacheKeyWithId.Id.IsValid()) { // Requesting multiple values from the same record can be optimized by making // one request for the record with a policy that requests each of the values, // rather than one record request for each value. FCacheRecordPolicyBuilder Policy(ECachePolicy::None | ECachePolicy::SkipMeta); Policy.AddValuePolicy(CacheKeyWithId.Id, ECachePolicy::Default); FCacheGetRequest& CacheRequest = Dispatcher->CacheRecordRequests.AddDefaulted_GetRef(); CacheRequest.Name = Editor->EditorData.GetName(); CacheRequest.Key = CacheKeyWithId.Key; CacheRequest.Policy = Policy.Build(); CacheRequest.UserData = uint64(RequestIndex); } else { FCacheGetValueRequest& CacheRequest = Dispatcher->CacheValueRequests.AddDefaulted_GetRef(); CacheRequest.Name = Editor->EditorData.GetName(); CacheRequest.Key = CacheKeyWithId.Key; CacheRequest.UserData = uint64(RequestIndex); } } else { FCacheGetChunkRequest& CacheRequest = Dispatcher->CacheChunkRequests.AddDefaulted_GetRef(); CacheRequest.Name = Editor->EditorData.GetName(); CacheRequest.Key = CacheKeyWithId.Key; CacheRequest.Id = CacheKeyWithId.Id; CacheRequest.RawOffset = Request->Options.GetOffset(); CacheRequest.RawSize = Request->Options.GetSize(); CacheRequest.Policy = Request->Type == EIoRequestType::Read ? (ECachePolicy::Default) : Request->Type == EIoRequestType::Cache ? (ECachePolicy::Default | ECachePolicy::SkipData) : (ECachePolicy::Query | ECachePolicy::SkipData); CacheRequest.UserData = uint64(RequestIndex); } Response->BeginRequest(); } FIoResponseDispatcher* Dispatcher; FIoResponse* Response; FIoRequestState* Request; FIoEditorState* Editor; int32 RequestIndex; }
1096 Объявляет — FVisitor Visitor{this, &Response, &Request, &Editor, RequestIndex};
1097 Вызывает Editor.EditorData.Visit(Visitor)
```

<a id="sym-1241010"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 930 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()(const FCompositeBufferWithHash & BufferWithHash) const
```

AST · строки 930–985

```
932 Объявляет — const uint64 TotalSize = BufferWithHash.Buffer.GetSize();
933 Записывает в Editor->Hash значение BufferWithHash.Hash
935 Объявляет — const uint64 RequestOffset = Request->Options.GetOffset();
936 Объявляет — const uint64 AvailableSize = RequestOffset <= TotalSize ? TotalSize - RequestOffset : 0;
937 Объявляет — const uint64 RequestSize = FMath::Min(Request->Options.GetSize(), AvailableSize);
938 Записывает в Request->Size значение RequestSize
940 Если (Request->Type == EIoRequestType::Read)
942   Объявляет — auto Execute = [Response = Response, Request = Request, &BufferWithHash, RequestSize] { if (void* Target = Request->Options.GetTarget()) { const FMutableMemoryView TargetView(Target, RequestSize); BufferWithHash.Buffer.CopyTo(TargetView, Request->Options.GetOffset()); Request->Data = FSharedBuffer::MakeView(TargetView); } else { Request->Data = BufferWithHash.Buffer.Mid(Request->Options.GetOffset(), RequestSize).ToShared(); } Request->SetStatus(EDerivedDataIoStatus::Ok); Response->EndRequest(); };
959   Вызывает Response->BeginRequest()
960   Если (RequestSize <= 64 * 1024)
962     Вызывает Execute()
964   Иначе
966     Объявляет — FRequestBarrier Barrier(Response->Owner);
967     Вызывает Response->Owner.LaunchTask(TEXT("DerivedDataCopy"), MoveTemp(Execute))
970 Иначе
970   Если (Request->Type == EIoRequestType::Compress)
972     Вызывает Response->BeginRequest()
973     Объявляет — FRequestBarrier Barrier(Response->Owner);
974     Вызывает Response->Owner.LaunchTask(TEXT("DerivedDataCompress"), [Response = Response, Request = Request, &BufferWithHash] { Request->State.Get<FIoEditorState>().CompressedData = FValue::Compress(BufferWithHash.Buffer).GetData(); Request->SetStatus(EDerivedDataIoStatus::Ok); Response->EndRequest(); })
981   Иначе
983     Вызывает Request->SetStatus(EDerivedDataIoStatus::Ok)
```

<a id="sym-1241011"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()::__anon4fbec3210602

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 943 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()::__anon4fbec3210602
```

Лямбда AST · строки 943–956

```
942 Захват лямбды — [Response = Response, Request = Request, &BufferWithHash, RequestSize]
944 Если (void* Target = Request->Options.GetTarget())
946   Объявляет — const FMutableMemoryView TargetView(Target, RequestSize);
947   Вызывает BufferWithHash.Buffer.CopyTo(TargetView, Request->Options.GetOffset())
948   Записывает в Request->Data значение FSharedBuffer::MakeView(TargetView)
950 Иначе
952   Записывает в Request->Data значение BufferWithHash.Buffer.Mid(Request->Options.GetOffset(), RequestSize).ToShared()
954 Вызывает Request->SetStatus(EDerivedDataIoStatus::Ok)
955 Вызывает Response->EndRequest()
```

<a id="sym-1241012"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()::__anon4fbec3210702

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 975 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()::__anon4fbec3210702
```

Лямбда AST · строки 975–979

```
974 Захват лямбды — [Response = Response, Request = Request, &BufferWithHash]
976 Записывает в Request->State.Get<FIoEditorState>().CompressedData значение FValue::Compress(BufferWithHash.Buffer).GetData()
977 Вызывает Request->SetStatus(EDerivedDataIoStatus::Ok)
978 Вызывает Response->EndRequest()
```

<a id="sym-1241013"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 987 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()(const FCompressedBuffer & Buffer) const
```

AST · строки 987–1039

```
989 Объявляет — const uint64 TotalSize = Buffer.GetRawSize();
990 Записывает в Editor->Hash значение Buffer.GetRawHash()
992 Объявляет — const uint64 RequestOffset = Request->Options.GetOffset();
993 Объявляет — const uint64 AvailableSize = RequestOffset <= TotalSize ? TotalSize - RequestOffset : 0;
994 Объявляет — const uint64 RequestSize = FMath::Min(Request->Options.GetSize(), AvailableSize);
995 Записывает в Request->Size значение RequestSize
997 Если (Request->Type == EIoRequestType::Read)
999   Объявляет — auto Execute = [Response = Response, Request = Request, &Buffer, RequestSize] { FCompressedBufferReader Reader(Buffer); if (void* Target = Request->Options.GetTarget()) { const FMutableMemoryView TargetView(Target, RequestSize); if (Reader.TryDecompressTo(TargetView, Request->Options.GetOffset())) { Request->Data = FSharedBuffer::MakeView(TargetView); } } else { Request->Data = Reader.Decompress(Request->Options.GetOffset(), RequestSize); } Request->SetStatus(Request->Data ? EDerivedDataIoStatus::Ok : EDerivedDataIoStatus::Error); Response->EndRequest(); };
1019   Вызывает Response->BeginRequest()
1020   Если (RequestSize <= 16 * 1024)
1022     Вызывает Execute()
1024   Иначе
1026     Объявляет — FRequestBarrier Barrier(Response->Owner);
1027     Вызывает Response->Owner.LaunchTask(TEXT("DerivedDataDecompress"), MoveTemp(Execute))
1030 Иначе
1030   Если (Request->Type == EIoRequestType::Compress)
1032     Записывает в Request->State.Get<FIoEditorState>().CompressedData значение Buffer
1033     Вызывает Request->SetStatus(EDerivedDataIoStatus::Ok)
1035   Иначе
1037     Вызывает Request->SetStatus(EDerivedDataIoStatus::Ok)
```

<a id="sym-1241014"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()::__anon4fbec3210802

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1000 · function

```
UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()::__anon4fbec3210802
```

Лямбда AST · строки 1000–1016

```
999 Захват лямбды — [Response = Response, Request = Request, &Buffer, RequestSize]
1001 Объявляет — FCompressedBufferReader Reader(Buffer);
1002 Если (void* Target = Request->Options.GetTarget())
1004   Объявляет — const FMutableMemoryView TargetView(Target, RequestSize);
1005   Если (Reader.TryDecompressTo(TargetView, Request->Options.GetOffset()))
1007     Записывает в Request->Data значение FSharedBuffer::MakeView(TargetView)
1010 Иначе
1012   Записывает в Request->Data значение Reader.Decompress(Request->Options.GetOffset(), RequestSize)
1014 Вызывает Request->SetStatus(Request->Data ? EDerivedDataIoStatus::Ok : EDerivedDataIoStatus::Error)
1015 Вызывает Response->EndRequest()
```

<a id="sym-1241015"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1041 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::DispatchEditor::FVisitor::operator ()(const FCacheKeyWithId & CacheKeyWithId) const
```

AST · строки 1041–1087

```
1043 Записывает в Editor->CacheKey значение CacheKeyWithId.Key
1044 Записывает в Editor->CacheValueId значение CacheKeyWithId.Id
1046 Если (Request->Type == EIoRequestType::Compress)
1048   Если (CacheKeyWithId.Id.IsValid())
1054     Объявляет — FCacheRecordPolicyBuilder Policy(ECachePolicy::None | ECachePolicy::SkipMeta);
1055     Вызывает Policy.AddValuePolicy(CacheKeyWithId.Id, ECachePolicy::Default)
1057     Объявляет — FCacheGetRequest& CacheRequest = Dispatcher->CacheRecordRequests.AddDefaulted_GetRef();
1058     Записывает в CacheRequest.Name значение Editor->EditorData.GetName()
1059     Записывает в CacheRequest.Key значение CacheKeyWithId.Key
1060     Записывает в CacheRequest.Policy значение Policy.Build()
1061     Записывает в CacheRequest.UserData значение uint64(RequestIndex)
1063   Иначе
1065     Объявляет — FCacheGetValueRequest& CacheRequest = Dispatcher->CacheValueRequests.AddDefaulted_GetRef();
1066     Записывает в CacheRequest.Name значение Editor->EditorData.GetName()
1067     Записывает в CacheRequest.Key значение CacheKeyWithId.Key
1068     Записывает в CacheRequest.UserData значение uint64(RequestIndex)
1071 Иначе
1073   Объявляет — FCacheGetChunkRequest& CacheRequest = Dispatcher->CacheChunkRequests.AddDefaulted_GetRef();
1074   Записывает в CacheRequest.Name значение Editor->EditorData.GetName()
1075   Записывает в CacheRequest.Key значение CacheKeyWithId.Key
1076   Записывает в CacheRequest.Id значение CacheKeyWithId.Id
1077   Записывает в CacheRequest.RawOffset значение Request->Options.GetOffset()
1078   Записывает в CacheRequest.RawSize значение Request->Options.GetSize()
1079   Записывает в CacheRequest.Policy значение Request->Type == EIoRequestType::Read ? (ECachePolicy::Default) : Request->Type == EIoRequestType::Cache ? (ECachePolicy::Default | ECachePolicy::SkipData) : (ECachePolicy::Query | ECachePolicy::SkipData)
1083   Записывает в CacheRequest.UserData значение uint64(RequestIndex)
1086 Вызывает Response->BeginRequest()
```

<a id="sym-1241016"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnCacheRecordRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1100 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnCacheRecordRequestComplete(FIoResponse & Response,FCacheGetResponse && CacheResponse)
```

AST · строки 1100–1110

```
1102 Объявляет — FIoRequestState& Request = Response.Requests[int32(CacheResponse.UserData)];
1103 Объявляет — FIoEditorState& Editor = Request.State.Get<FIoEditorState>();
1104 Объявляет — const FValue& Value = CacheResponse.Record.GetValue(Editor.CacheValueId);
1105 Записывает в Editor.CompressedData значение Value.GetData()
1106 Записывает в Editor.Hash значение Value.GetRawHash()
1107 Записывает в Request.Size значение Value.GetRawSize()
1108 Вызывает Request.SetStatus(ConvertToIoStatus(CacheResponse.Status))
1109 Вызывает Response.EndRequest()
```

<a id="sym-1241017"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnCacheValueRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1112 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnCacheValueRequestComplete(FIoResponse & Response,FCacheGetValueResponse && CacheResponse)
```

AST · строки 1112–1121

```
1114 Объявляет — FIoRequestState& Request = Response.Requests[int32(CacheResponse.UserData)];
1115 Объявляет — FIoEditorState& Editor = Request.State.Get<FIoEditorState>();
1116 Записывает в Editor.CompressedData значение CacheResponse.Value.GetData()
1117 Записывает в Editor.Hash значение CacheResponse.Value.GetRawHash()
1118 Записывает в Request.Size значение CacheResponse.Value.GetRawSize()
1119 Вызывает Request.SetStatus(ConvertToIoStatus(CacheResponse.Status))
1120 Вызывает Response.EndRequest()
```

<a id="sym-1241018"></a>

## UE::DerivedData::Private::FIoResponseDispatcher::OnCacheChunkRequestComplete

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1123 · function

```
void UE::DerivedData::Private::FIoResponseDispatcher::OnCacheChunkRequestComplete(FIoResponse & Response,FCacheGetChunkResponse && CacheResponse)
```

AST · строки 1123–1132

```
1125 Объявляет — FIoRequestState& Request = Response.Requests[int32(CacheResponse.UserData)];
1126 Объявляет — FIoEditorState& Editor = Request.State.Get<FIoEditorState>();
1127 Записывает в Editor.Hash значение CacheResponse.RawHash
1128 Записывает в Request.Size значение CacheResponse.RawSize
1129 Записывает в Request.Data значение MoveTemp(CacheResponse.RawData)
1130 Вызывает Request.SetStatus(ConvertToIoStatus(CacheResponse.Status))
1131 Вызывает Response.EndRequest()
```

<a id="sym-1241019"></a>

## UE::FDerivedDataIoResponse::SetPriority

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1143 · function

```
void UE::FDerivedDataIoResponse::SetPriority(FDerivedDataIoPriority Priority)
```

AST · строки 1143–1149

```
1145 Если (Response)
1147   Вызывает Response->SetPriority(Priority)
```

<a id="sym-1241020"></a>

## UE::FDerivedDataIoResponse::Cancel

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1151 · function

```
bool UE::FDerivedDataIoResponse::Cancel()
```

AST · строки 1151–1154

```
1153 Возвращает Response ? Response->Cancel() : true
```

<a id="sym-1241021"></a>

## UE::FDerivedDataIoResponse::Poll

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1156 · function

```
bool UE::FDerivedDataIoResponse::Poll() const
```

AST · строки 1156–1159

```
1158 Возвращает Response ? Response->Poll() : true
```

<a id="sym-1241022"></a>

## UE::FDerivedDataIoResponse::GetOverallStatus

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1161 · function

```
EDerivedDataIoStatus UE::FDerivedDataIoResponse::GetOverallStatus() const
```

AST · строки 1161–1164

```
1163 Возвращает Response ? Response->GetOverallStatus() : EDerivedDataIoStatus::Ok
```

<a id="sym-1241023"></a>

## UE::FDerivedDataIoResponse::GetStatus

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1166 · function

```
EDerivedDataIoStatus UE::FDerivedDataIoResponse::GetStatus(FDerivedDataIoRequest Handle) const
```

AST · строки 1166–1174

```
1168 Объявляет — using namespace DerivedData::Private;
1169 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1171   Возвращает Request->Status.load(std::memory_order_relaxed)
1173 Возвращает EDerivedDataIoStatus::Error
```

<a id="sym-1241024"></a>

## UE::FDerivedDataIoResponse::GetData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1176 · function

```
FSharedBuffer UE::FDerivedDataIoResponse::GetData(FDerivedDataIoRequest Handle) const
```

AST · строки 1176–1187

```
1178 Объявляет — using namespace DerivedData::Private;
1179 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1181   Если (Request->Status.load(std::memory_order_acquire) == EDerivedDataIoStatus::Ok)
1183     Возвращает Request->Data
1186 Возвращает FSharedBuffer()
```

<a id="sym-1241025"></a>

## UE::FDerivedDataIoResponse::GetSize

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1189 · function

```
uint64 UE::FDerivedDataIoResponse::GetSize(FDerivedDataIoRequest Handle) const
```

AST · строки 1189–1200

```
1191 Объявляет — using namespace DerivedData::Private;
1192 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1194   Если (Request->Status.load(std::memory_order_acquire) == EDerivedDataIoStatus::Ok)
1196     Возвращает Request->Size
1199 Возвращает 0
```

<a id="sym-1241026"></a>

## UE::FDerivedDataIoResponse::GetHash

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1203 · function

```
const FIoHash * UE::FDerivedDataIoResponse::GetHash(FDerivedDataIoRequest Handle) const
```

AST · строки 1203–1217

```
1205 Объявляет — using namespace DerivedData::Private;
1206 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1208   Если (Request->Status.load(std::memory_order_acquire) == EDerivedDataIoStatus::Ok)
1210     Если (FIoEditorState* EditorState = Request->State.TryGet<FIoEditorState>())
1212       Возвращает &EditorState->Hash
1216 Возвращает nullptr
```

<a id="sym-1241027"></a>

## UE::FDerivedDataIoResponse::GetCacheKey

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1221 · function

```
const DerivedData::FCacheKey * UE::FDerivedDataIoResponse::GetCacheKey(FDerivedDataIoRequest Handle) const
```

AST · строки 1221–1239

```
1223 Объявляет — using namespace DerivedData;
1224 Объявляет — using namespace DerivedData::Private;
1225 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1227   Если (Request->Status.load(std::memory_order_acquire) == EDerivedDataIoStatus::Ok)
1229     Если (FIoEditorState* EditorState = Request->State.TryGet<FIoEditorState>())
1231       Если (EditorState->CacheKey != FCacheKey::Empty)
1233         Возвращает &EditorState->CacheKey
1238 Возвращает nullptr
```

<a id="sym-1241028"></a>

## UE::FDerivedDataIoResponse::GetCacheValueId

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1243 · function

```
const DerivedData::FValueId * UE::FDerivedDataIoResponse::GetCacheValueId(FDerivedDataIoRequest Handle) const
```

AST · строки 1243–1261

```
1245 Объявляет — using namespace DerivedData;
1246 Объявляет — using namespace DerivedData::Private;
1247 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1249   Если (Request->Status.load(std::memory_order_acquire) == EDerivedDataIoStatus::Ok)
1251     Если (FIoEditorState* EditorState = Request->State.TryGet<FIoEditorState>())
1253       Если (EditorState->CacheValueId != FValueId::Null)
1255         Возвращает &EditorState->CacheValueId
1260 Возвращает nullptr
```

<a id="sym-1241029"></a>

## UE::FDerivedDataIoResponse::GetCompressedData

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1265 · function

```
const FCompressedBuffer * UE::FDerivedDataIoResponse::GetCompressedData(FDerivedDataIoRequest Handle) const
```

AST · строки 1265–1282

```
1267 Объявляет — using namespace DerivedData::Private;
1268 Если (FIoRequestState* Request = FIoResponse::TryGetRequest(Response, Handle))
1270   Если (Request->Status.load(std::memory_order_acquire) == EDerivedDataIoStatus::Ok)
1272     Если (FIoEditorState* EditorState = Request->State.TryGet<FIoEditorState>())
1274       Если (EditorState->CompressedData)
1276         Возвращает &EditorState->CompressedData
1281 Возвращает nullptr
```

<a id="sym-1241030"></a>

## UE::FDerivedDataIoBatch::Read

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1287 · function

```
FDerivedDataIoRequest UE::FDerivedDataIoBatch::Read(const FDerivedData & Data,const FDerivedDataIoOptions & Options)
```

AST · строки 1287–1291

```
1289 Объявляет — using namespace DerivedData::Private;
1290 Возвращает FIoResponse::Queue(Response, Data, Options, EIoRequestType::Read)
```

<a id="sym-1241031"></a>

## UE::FDerivedDataIoBatch::Cache

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1293 · function

```
FDerivedDataIoRequest UE::FDerivedDataIoBatch::Cache(const FDerivedData & Data,const FDerivedDataIoOptions & Options)
```

AST · строки 1293–1298

```
1295 Объявляет — using namespace DerivedData::Private;
1296 Вызывает checkf(!Options.GetTarget(), TEXT("Target is not supported by Cache. %s"), *WriteToString<256>(Data))
1297 Возвращает FIoResponse::Queue(Response, Data, Options, EIoRequestType::Cache)
```

<a id="sym-1241032"></a>

## UE::FDerivedDataIoBatch::Exists

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1300 · function

```
FDerivedDataIoRequest UE::FDerivedDataIoBatch::Exists(const FDerivedData & Data,const FDerivedDataIoOptions & Options)
```

AST · строки 1300–1305

```
1302 Объявляет — using namespace DerivedData::Private;
1303 Вызывает checkf(!Options.GetTarget(), TEXT("Target is not supported by Exists. %s"), *WriteToString<256>(Data))
1304 Возвращает FIoResponse::Queue(Response, Data, Options, EIoRequestType::Exists)
```

<a id="sym-1241033"></a>

## UE::FDerivedDataIoBatch::Compress

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1308 · function

```
FDerivedDataIoRequest UE::FDerivedDataIoBatch::Compress(const FDerivedData & Data)
```

AST · строки 1308–1312

```
1310 Объявляет — using namespace DerivedData::Private;
1311 Возвращает FIoResponse::Queue(Response, Data, {}, EIoRequestType::Compress)
```

<a id="sym-1241034"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1315 · function

```
void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse)
```

Передаёт управление Dispatch с аргументами OutResponse, {}, {}. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1318

```
1317 Вызывает Dispatch(OutResponse, {}, {})
```

<a id="sym-1241035"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1320 · function

```
void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse,FDerivedDataIoPriority Priority)
```

Передаёт управление Dispatch с аргументами OutResponse, Priority, {}. Сам вызов записан как отдельная инструкция.

AST · строки 1320–1323

```
1322 Вызывает Dispatch(OutResponse, Priority, {})
```

<a id="sym-1241036"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1325 · function

```
void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse,FDerivedDataIoComplete && OnComplete)
```

AST · строки 1325–1328

```
1327 Вызывает Dispatch(OutResponse, {}, MoveTemp(OnComplete))
```

<a id="sym-1241037"></a>

## UE::FDerivedDataIoBatch::Dispatch

Source/Runtime/CoreUObject/Private/Serialization/DerivedData.cpp, строка 1330 · function

```
void UE::FDerivedDataIoBatch::Dispatch(FDerivedDataIoResponse & OutResponse,FDerivedDataIoPriority Priority,FDerivedDataIoComplete && OnComplete)
```

AST · строки 1330–1337

```
1335 Объявляет — using namespace DerivedData::Private;
1336 Вызывает FIoResponse::Dispatch(Response, OutResponse, Priority, MoveTemp(OnComplete))
```

<a id="sym-1241038"></a>

## FDuplicateDataReader::FDuplicateDataReader

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 23 · function

```
FDuplicateDataReader::FDuplicateDataReader(FDuplicatedObjectAnnotation & InDuplicatedObjects,const FLargeMemoryData & InObjectData,uint32 InPortFlags,UObject * InDestOuter)
```

AST · строки 23–40

```
24 Инициализирует — : DuplicatedObjectAnnotation(InDuplicatedObjects) , ObjectData(InObjectData) , Offset(0)
28 Вызывает this->SetIsLoading(true)
29 Вызывает this->SetIsPersistent(true)
30 Вызывает this->SetUseUnversionedPropertySerialization(((InPortFlags & PPF_DuplicateForPIE) == 0))
31 Записывает в this->ArNoIntraPropertyDelta значение true
32 Обновляет ArPortFlags операцией |= с PPF_Duplicate | InPortFlags
34 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
35   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
37     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(InDestOuter))
```

<a id="sym-1241039"></a>

## FDuplicateDataReader::SetDuplicatedCells

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 42 · function

```
void FDuplicateDataReader::SetDuplicatedCells(Verse::FDuplicationContext & InDuplicatedCells)
```

AST · строки 42–45

```
44 Записывает в DuplicatedCells значение &InDuplicatedCells
```

<a id="sym-1241040"></a>

## FDuplicateDataReader::SerializeFail

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 47 · function

```
void FDuplicateDataReader::SerializeFail()
```

AST · строки 47–50

```
49 Вызывает UE_LOGF(LogObj, Fatal, "FDuplicateDataReader Overread. SerializedObject = %ls SerializedProperty = %ls", *GetFullNameSafe(FUObjectThreadContext::Get().GetSerializeContext()->SerializedObject), *GetFullNameSafe(GetSerializedProperty()))
```

<a id="sym-1241041"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 52 · function

```
FArchive & FDuplicateDataReader::operator <<(FName & N)
```

Границы Ctags · строки 52–63

```
54 Объявляет — FNameEntryId ComparisonIndex;
55 Объявляет — FNameEntryId DisplayIndex;
56 Объявляет — int32 Number;
57 Вызывает ByteOrderSerialize(&ComparisonIndex, sizeof(ComparisonIndex))
58 Вызывает ByteOrderSerialize(&DisplayIndex, sizeof(DisplayIndex))
59 Вызывает ByteOrderSerialize(&Number, sizeof(Number))
61 Записывает в N значение FName(ComparisonIndex, DisplayIndex, Number)
62 Возвращает *this
```

<a id="sym-1241042"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 65 · function

```
FArchive & FDuplicateDataReader::operator <<(UObject * & Object)
```

Границы Ctags · строки 65–81

```
67 Объявляет — UObject* SourceObject = Object;
68 Вызывает Serialize(&SourceObject,sizeof(UObject*))
70 Объявляет — FDuplicatedObject ObjectInfo = SourceObject ? DuplicatedObjectAnnotation.GetAnnotation(SourceObject) : FDuplicatedObject();
71 Если ( !ObjectInfo.IsDefault() )
73   Записывает в Object значение ObjectInfo.DuplicatedObject.GetEvenIfUnreachable()
75 Иначе
77   Записывает в Object значение SourceObject
80 Возвращает *this
```

<a id="sym-1241043"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 84 · function

```
FArchive & FDuplicateDataReader::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 84–90

```
86 Объявляет — Verse::VCell* SourceCell = Cell;
87 Вызывает Serialize(&SourceCell, sizeof(Verse::VCell*))
88 Записывает в Cell значение DuplicatedCells->ReadCellReference(SourceCell)
89 Возвращает *this
```

<a id="sym-1241044"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 93 · function

```
FArchive & FDuplicateDataReader::operator <<(FObjectPtr & ObjectPtr)
```

Границы Ctags · строки 93–108

```
95 Объявляет — FObjectHandle& Handle = ObjectPtr.GetHandleRef();
96 Вызывает Serialize(&Handle, sizeof(FObjectHandle))
98 Если (!IsObjectHandleNull(Handle) && IsObjectHandleResolved(Handle))
100   Объявляет — UObject* SourceObject = UE::CoreUObject::Private::ReadObjectHandlePointerNoCheck(Handle);
101   Объявляет — FDuplicatedObject ObjectInfo = DuplicatedObjectAnnotation.GetAnnotation(SourceObject);
102   Если (!ObjectInfo.IsDefault())
104     Записывает в ObjectPtr значение ObjectInfo.DuplicatedObject.GetEvenIfUnreachable()
107 Возвращает *this
```

<a id="sym-1241045"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 110 · function

```
FArchive & FDuplicateDataReader::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 110–123

```
112 Объявляет — FArchive& Ar = *this;
113 Объявляет — FUniqueObjectGuid ID;
114 Операция — Ar << ID
116 Если (Ar.GetPortFlags()&PPF_DuplicateForPIE)
119   Записывает в ID значение ID.FixupForPIE()
121 Записывает в LazyObjectPtr значение ID
122 Возвращает Ar
```

<a id="sym-1241046"></a>

## FDuplicateDataReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataReader.cpp, строка 125 · function

```
FArchive & FDuplicateDataReader::operator <<(FSoftObjectPath & SoftObjectPath)
```

Границы Ctags · строки 125–138

```
127 Вызывает FArchiveUObject::operator<<(SoftObjectPath)
130 Объявляет — UObject* SourceObject = SoftObjectPath.ResolveObject();
131 Объявляет — FDuplicatedObject ObjectInfo = SourceObject ? DuplicatedObjectAnnotation.GetAnnotation(SourceObject) : FDuplicatedObject();
132 Если (!ObjectInfo.IsDefault())
134   Записывает в SoftObjectPath значение FSoftObjectPath::GetOrCreateIDForObject(ObjectInfo.DuplicatedObject.GetEvenIfUnreachable())
137 Возвращает *this
```

<a id="sym-1241047"></a>

## FDuplicateDataWriter::FDuplicateDataWriter

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 27 · function

```
FDuplicateDataWriter::FDuplicateDataWriter(FDuplicatedObjectAnnotation & InDuplicatedObjects,FLargeMemoryData & InObjectData,UObject * SourceObject,UObject * DestObject,EObjectFlags InFlagMask,EObjectFlags InApplyFlags,EInternalObjectFlags InInternalFlagMask,EInternalObjectFlags InApplyInternalFlags,FObjectInstancingGraph * InInstanceGraph,uint32 InPortFlags,bool InAssignExternalPackages)
```

AST · строки 27–48

```
30 Инициализирует — : DuplicatedObjectAnnotation(InDuplicatedObjects) , ObjectData(InObjectData) , Offset(0) , FlagMask(InFlagMask) , ApplyFlags(InApplyFlags) , InternalFlagMask(InInternalFlagMask) , ApplyInternalFlags(InApplyInternalFlags) , bAssignExternalPackages(InAssignExternalPackages) , InstanceGraph(InInstanceGraph)
40 Вызывает this->SetIsSaving(true)
41 Вызывает this->SetIsPersistent(true)
42 Вызывает this->SetUseUnversionedPropertySerialization(((InPortFlags & PPF_DuplicateForPIE) == 0))
43 Записывает в this->ArNoIntraPropertyDelta значение true
44 Записывает в ArAllowLazyLoading значение false
45 Обновляет ArPortFlags операцией |= с PPF_Duplicate | InPortFlags
47 Вызывает AddDuplicate(SourceObject,DestObject)
```

<a id="sym-1241048"></a>

## FDuplicateDataWriter::SetDuplicatedCells

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 50 · function

```
void FDuplicateDataWriter::SetDuplicatedCells(Verse::FDuplicationContext & InDuplicatedCells)
```

AST · строки 50–53

```
52 Записывает в DuplicatedCells значение &InDuplicatedCells
```

<a id="sym-1241049"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 58 · function

```
FArchive & FDuplicateDataWriter::operator <<(FName & N)
```

Границы Ctags · строки 58–67

```
60 Объявляет — FNameEntryId ComparisonIndex = N.GetComparisonIndex();
61 Объявляет — FNameEntryId DisplayIndex = N.GetDisplayIndex();
62 Объявляет — int32 Number = N.GetNumber();
63 Вызывает ByteOrderSerialize(&ComparisonIndex, sizeof(ComparisonIndex))
64 Вызывает ByteOrderSerialize(&DisplayIndex, sizeof(DisplayIndex))
65 Вызывает ByteOrderSerialize(&Number, sizeof(Number))
66 Возвращает *this
```

<a id="sym-1241050"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 69 · function

```
FArchive & FDuplicateDataWriter::operator <<(UObject * & Object)
```

Границы Ctags · строки 69–86

```
71 Если (Object && !Object->HasAnyFlags(RF_DuplicateTransient) && (!Object->HasAnyFlags(RF_NonPIEDuplicateTransient) || HasAnyPortFlags(PPF_DuplicateForPIE)))
75   Вызывает GetDuplicatedObject(Object)
78   Вызывает Serialize(&Object, sizeof(UObject*))
80 Иначе
82   Объявляет — UObject* NullObject = nullptr;
83   Вызывает Serialize(&NullObject, sizeof(UObject*))
85 Возвращает *this
```

<a id="sym-1241051"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 89 · function

```
FArchive & FDuplicateDataWriter::operator <<(Verse::VCell * & Cell)
```

Границы Ctags · строки 89–94

```
91 Вызывает DuplicatedCells->WriteCellReference(Cell)
92 Вызывает Serialize(&Cell, sizeof(Verse::VCell*))
93 Возвращает *this
```

<a id="sym-1241052"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 98 · function

```
FArchive & FDuplicateDataWriter::operator <<(FObjectPtr & ObjectPtr)
```

Границы Ctags · строки 98–111

```
100 Если (ObjectPtr.IsResolved())
102   Объявляет — UObject* Object = ObjectPtr.Get();
103   Операция — *this << Object
105 Иначе
107   Объявляет — FObjectHandle& Handle = ObjectPtr.GetHandleRef();
108   Вызывает Serialize(&Handle, sizeof(FObjectHandle))
110 Возвращает *this
```

<a id="sym-1241053"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 113 · function

```
FArchive & FDuplicateDataWriter::operator <<(FLazyObjectPtr & LazyObjectPtr)
```

Границы Ctags · строки 113–126

```
115 Если ( (GetPortFlags() & PPF_DuplicateForPIE) == 0 )
117   Если (UObject* DuplicatedObject = GetDuplicatedObject(LazyObjectPtr.Get(), false))
119     Объявляет — FLazyObjectPtr Ptr(DuplicatedObject);
120     Возвращает *this << Ptr.GetUniqueID()
124 Объявляет — FUniqueObjectGuid ID = LazyObjectPtr.GetUniqueID();
125 Возвращает *this << ID
```

<a id="sym-1241054"></a>

## FDuplicateDataWriter::AddDuplicate

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 128 · function

```
void FDuplicateDataWriter::AddDuplicate(UObject * SourceObject,UObject * DupObject)
```

AST · строки 128–149

```
130 Если ( DupObject && !DupObject->IsTemplate() )
133   Вызывает DupObject->SetFlags(RF_NeedPostLoad|RF_NeedPostLoadSubobjects)
137 Объявляет — FDuplicatedObject Info = DuplicatedObjectAnnotation.GetAnnotation( SourceObject );
138 Если ( Info.IsDefault() )
140   Вызывает DuplicatedObjectAnnotation.AddAnnotation( SourceObject, FDuplicatedObject( DupObject ) )
142 Иначе
144   Записывает в Info.DuplicatedObject значение DupObject
148 Вызывает UnserializedObjects.Add(SourceObject)
```

<a id="sym-1241055"></a>

## FDuplicateDataWriter::GetDuplicatedObject

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 158 · function

```
UObject * FDuplicateDataWriter::GetDuplicatedObject(UObject * Object,bool bCreateIfMissing)
```

AST · строки 158–195

```
160 Объявляет — UObject* Result = nullptr;
161 Если (IsValid(Object))
164   Объявляет — FDuplicatedObject DupObjectInfo = DuplicatedObjectAnnotation.GetAnnotation( Object );
165   Если ( !DupObjectInfo.IsDefault() )
167     Записывает в Result значение DupObjectInfo.DuplicatedObject.GetEvenIfUnreachable()
169   Иначе
169     Если (bCreateIfMissing)
172       Объявляет — UObject* DupOuter = GetDuplicatedObject(Object->GetOuter());
173       Если (DupOuter != nullptr)
176         Объявляет — FStaticConstructObjectParameters Params(Object->GetClass());
177         Записывает в Params.Outer значение DupOuter
178         Записывает в Params.Name значение Object->GetFName()
179         Записывает в Params.SetFlags значение ApplyFlags | Object->GetMaskedFlags(FlagMask)
180         Записывает в Params.InternalSetFlags значение ApplyInternalFlags | (Object->GetInternalFlags() & InternalFlagMask)
181         Записывает в Params.Template значение Object->GetArchetype()
182         Записывает в Params.bCopyTransientsFromClassDefaults значение true
183         Записывает в Params.InstanceGraph значение InstanceGraph
184         Записывает в Result значение StaticConstructObject_Internal(Params)
187         Вызывает Result->SetExternalPackage(bAssignExternalPackages ? Cast<UPackage>(GetDuplicatedObject(Object->GetExternalPackage(), false)) : nullptr)
189         Вызывает AddDuplicate(Object, Result)
194 Возвращает Result
```

<a id="sym-1241056"></a>

## FDuplicateDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/DuplicateDataWriter.cpp, строка 197 · function

```
FArchive & FDuplicateDataWriter::operator <<(FField * & Field)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 197–210

```
209 Возвращает *this
```

<a id="sym-1241057"></a>

## UE::Serialization::ShouldSaveToPackageSidecar

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 82 · function

```
bool UE::Serialization::ShouldSaveToPackageSidecar()
```

AST · строки 82–95

```
84 Объявляет — static const struct FSaveToPackageSidecar { bool bEnabled = false; FSaveToPackageSidecar() { GConfig->GetBool(TEXT("Core.System.Experimental"), TEXT("EnablePackageSidecarSaving"), bEnabled, GEngineIni); } } ConfigSetting;
94 Возвращает ConfigSetting.bEnabled
```

<a id="sym-1241058"></a>

## UE::Serialization::ShouldSaveToPackageSidecar::FSaveToPackageSidecar::FSaveToPackageSidecar

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 88 · function

```
UE::Serialization::ShouldSaveToPackageSidecar::FSaveToPackageSidecar::FSaveToPackageSidecar()
```

AST · строки 88–91

```
90 Вызывает GConfig->GetBool(TEXT("Core.System.Experimental"), TEXT("EnablePackageSidecarSaving"), bEnabled, GEngineIni)
```

<a id="sym-1241059"></a>

## UE::Serialization::ShouldLogCookedStatus

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 101 · function

```
bool UE::Serialization::ShouldLogCookedStatus()
```

AST · строки 101–114

```
103 Объявляет — static const struct FShouldLogCookedStatus { bool bEnabled = false; FShouldLogCookedStatus() { GConfig->GetBool(TEXT("EditorBulkData"), TEXT("LogCookedStatus"), bEnabled, GEditorIni); } } ConfigSetting;
113 Возвращает ConfigSetting.bEnabled
```

<a id="sym-1241060"></a>

## UE::Serialization::ShouldLogCookedStatus::FShouldLogCookedStatus::FShouldLogCookedStatus

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 107 · function

```
UE::Serialization::ShouldLogCookedStatus::FShouldLogCookedStatus::FShouldLogCookedStatus()
```

AST · строки 107–110

```
109 Вызывает GConfig->GetBool(TEXT("EditorBulkData"), TEXT("LogCookedStatus"), bEnabled, GEditorIni)
```

<a id="sym-1241061"></a>

## UE::Serialization::LogPackageOpenFailureMessage

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 117 · function

```
void UE::Serialization::LogPackageOpenFailureMessage(const FPackagePath & PackagePath,EPackageSegment PackageSegment)
```

AST · строки 117–133

```
120 Объявляет — const uint32 SystemError = FPlatformMisc::GetLastError();
123 Если (SystemError != 0)
125   Объявляет — TCHAR SystemErrorMsg[2048] = { 0 };
126   Вызывает FPlatformMisc::GetSystemErrorMessage(SystemErrorMsg, UE_ARRAY_COUNT(SystemErrorMsg), SystemError)
127   Вызывает UE_LOGF(LogSerialization, Error, "Could not open the file '%ls' for reading due to system error: '%ls' (%d))", *PackagePath.GetLocalFullPath(PackageSegment), SystemErrorMsg, SystemError)
129 Иначе
131   Вызывает UE_LOGF(LogSerialization, Error, "Could not open (%ls) to read FEditorBulkData with an unknown error", *PackagePath.GetLocalFullPath(PackageSegment))
```

<a id="sym-1241062"></a>

## UE::Serialization::IsDataValid

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 142 · function

```
bool UE::Serialization::IsDataValid(const FEditorBulkData & BulkData,const FCompressedBuffer & Payload)
```

AST · строки 142–158

```
144 Если (!Payload.IsNull())
146   Если (!BulkData.HasPlaceholderPayloadId() && BulkData.GetPayloadId() != FIoHash(Payload.GetRawHash()))
148     Возвращает false
151   Если (Payload.GetRawSize() != BulkData.GetPayloadSize())
153     Возвращает false
157 Возвращает true
```

<a id="sym-1241063"></a>

## UE::Serialization::GetLinkerLoadFromOwner

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 161 · function

```
const FLinkerLoad * UE::Serialization::GetLinkerLoadFromOwner(UObject * Owner)
```

AST · строки 161–174

```
163 Если (Owner != nullptr)
165   Объявляет — UPackage* Package = Owner->GetOutermost();
166   Вызывает checkf(Package != nullptr, TEXT("Owner was not a valid UPackage!"))
168   Возвращает FLinkerLoad::FindExistingLinkerForPackage(Package)
170 Иначе
172   Возвращает nullptr
```

<a id="sym-1241064"></a>

## UE::Serialization::GetPackagePathFromOwner

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 177 · function

```
FPackagePath UE::Serialization::GetPackagePathFromOwner(UObject * Owner)
```

AST · строки 177–189

```
179 Объявляет — const FLinkerLoad* Linker = GetLinkerLoadFromOwner(Owner);
181 Если (Linker != nullptr)
183   Возвращает Linker->GetPackagePath()
185 Иначе
187   Возвращает FPackagePath()
```

<a id="sym-1241065"></a>

## UE::Serialization::FindPackageTrailer

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 199 · function

```
const FPackageTrailer * UE::Serialization::FindPackageTrailer(UObject * Owner,FArchive & Ar)
```

AST · строки 199–211

```
201 Объявляет — const FLinkerLoad* Linker = GCVarLegacyLinkerDiscovery ? GetLinkerLoadFromOwner(Owner) : Cast<FLinkerLoad>(Ar.GetLinker());
203 Если (Linker != nullptr)
205   Возвращает Linker->GetPackageTrailer()
207 Иначе
209   Возвращает nullptr
```

<a id="sym-1241066"></a>

## UE::Serialization::FindPackagePath

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 214 · function

```
FPackagePath UE::Serialization::FindPackagePath(UObject * Owner,FArchive & Ar)
```

AST · строки 214–226

```
216 Объявляет — const FLinkerLoad* Linker = GCVarLegacyLinkerDiscovery ? GetLinkerLoadFromOwner(Owner) : Cast<FLinkerLoad>(Ar.GetLinker());
218 Если (Linker != nullptr)
220   Возвращает Linker->GetPackagePath()
222 Иначе
224   Возвращает FPackagePath()
```

<a id="sym-1241067"></a>

## UE::Serialization::GetDebugNameFromOwner

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 229 · function

```
FString UE::Serialization::GetDebugNameFromOwner(UObject * Owner)
```

AST · строки 229–239

```
231 Если (Owner != nullptr)
233   Возвращает Owner->GetFullName()
235 Иначе
237   Возвращает FString("Unknown")
```

<a id="sym-1241068"></a>

## UE::Serialization::ShouldGenerateNewIdentifier

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 248 · function

```
bool UE::Serialization::ShouldGenerateNewIdentifier(FArchive & Ar,UObject * Owner)
```

AST · строки 248–264

```
250 Объявляет — UPackage* Package = Owner != nullptr ? Owner->GetPackage() : nullptr;
251 Если (Package != nullptr && Package->HasAnyFlags(RF_Transient))
253   Возвращает true
256 Объявляет — const FLinkerLoad* LinkerLoad = Cast<FLinkerLoad>(Ar.GetLinker());
258 Если (Ar.HasAllPortFlags(PPF_Duplicate) || (LinkerLoad && LinkerLoad->GetInstancingContext().IsInstanced()))
260   Возвращает true
263 Возвращает false
```

<a id="sym-1241069"></a>

## UE::Serialization::HashPayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 267 · function

```
FIoHash UE::Serialization::HashPayload(const FSharedBuffer & InPayload)
```

AST · строки 267–279

```
269 Если (InPayload.GetSize() > 0)
271   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EditorBulkData.HashPayload)
273   Возвращает FIoHash::HashBuffer(InPayload)
275 Иначе
277   Возвращает FIoHash()
```

<a id="sym-1241070"></a>

## UE::Serialization::GuidToIoHash

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 282 · function

```
FIoHash UE::Serialization::GuidToIoHash(const FGuid & Guid)
```

AST · строки 282–302

```
284 Если (Guid.IsValid())
289   Объявляет — FBlake3 Hash;
291   Вызывает Hash.Update(&Guid[0], sizeof(uint32))
292   Вызывает Hash.Update(&Guid[1], sizeof(uint32))
293   Вызывает Hash.Update(&Guid[2], sizeof(uint32))
294   Вызывает Hash.Update(&Guid[3], sizeof(uint32))
296   Возвращает FIoHash(Hash.Finalize())
298 Иначе
300   Возвращает FIoHash()
```

<a id="sym-1241071"></a>

## UE::Serialization::IoHashToGuid

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 304 · function

```
FGuid UE::Serialization::IoHashToGuid(const FIoHash & Hash)
```

AST · строки 304–313

```
311 Объявляет — uint32* HashBytes = (uint32*)Hash.GetBytes();
312 Возвращает FGuid(HashBytes[0], HashBytes[1], HashBytes[2], HashBytes[3])
```

<a id="sym-1241072"></a>

## UE::Serialization::UpdateArchiveData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 317 · function

```
void UE::Serialization::UpdateArchiveData(FArchive & Ar,int64 DataPosition,DataType & Data)
```

AST · строки 317–325

```
319 Объявляет — const int64 OriginalPosition = Ar.Tell();
321 Вызывает Ar.Seek(DataPosition)
322 Операция — Ar << Data
324 Вызывает Ar.Seek(OriginalPosition)
```

<a id="sym-1241073"></a>

## UE::Serialization::operator <<

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 327 · function

```
FArchive & UE::Serialization::operator <<(FArchive & Ar,FSharedBuffer & Buffer)
```

Границы Ctags · строки 327–375

```
334 Если (Ar.IsLoading())
336   Вызывает Buffer.Reset()
338   Объявляет — int64 BufferLength;
339   Операция — Ar << BufferLength
341   Если (BufferLength >= 0)
343     Если (const int64 SpaceRemaining = Ar.TotalSize() - Ar.Tell(); SpaceRemaining >= BufferLength)
345       Объявляет — FUniqueBuffer MutableBuffer = FUniqueBuffer::Alloc(BufferLength);
346       Вызывает Ar.Serialize(MutableBuffer.GetData(), BufferLength)
348       Записывает в Buffer значение MutableBuffer.MoveToShared()
350     Иначе
352       Вызывает Ar.SetError()
353       Вызывает UE_LOGF(LogSerialization, Error, "Not enough data remaining in archive (%ls) to load the payload. Bytes required: %lld vs bytes remaining %lld", *Ar.GetArchiveName(), BufferLength, SpaceRemaining)
357 Иначе
357   Если (Ar.IsSaving())
359     Если (!Buffer.IsNull())
361       Объявляет — int64 BufferLength = (int64)Buffer.GetSize();
362       Операция — Ar << BufferLength
365       Вызывает Ar.Serialize(const_cast<void*>(Buffer.GetData()), BufferLength)
367     Иначе
369       Объявляет — int64 InvalidLength = INDEX_NONE;
370       Операция — Ar << InvalidLength
374 Возвращает Ar
```

<a id="sym-1241074"></a>

## UE::Serialization::GetSourceControlInterface

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 378 · function

```
UE::Virtualization::Experimental::IVirtualizationSourceControlUtilities * UE::Serialization::GetSourceControlInterface()
```

AST · строки 378–381

```
380 Возвращает (UE::Virtualization::Experimental::IVirtualizationSourceControlUtilities*)IModularFeatures::Get().GetModularFeatureImplementation(FName("VirtualizationSourceControlUtilities"), 0)
```

<a id="sym-1241075"></a>

## UE::Serialization::Private::FCompressionSettings::FCompressionSettings

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 386 · function

```
UE::Serialization::Private::FCompressionSettings::FCompressionSettings()
```

AST · строки 386–392

```
387 Инициализирует — : Compressor(ECompressedBufferCompressor::NotSet) , CompressionLevel(ECompressedBufferCompressionLevel::None) , bIsSet(false)
390 Пустое тело функции.
```

<a id="sym-1241076"></a>

## UE::Serialization::Private::FCompressionSettings::FCompressionSettings

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 394 · function

```
UE::Serialization::Private::FCompressionSettings::FCompressionSettings(const FCompressedBuffer & Buffer)
```

AST · строки 394–407

```
398 Объявляет — uint64 BlockSize;
399 Если (!Buffer.TryGetCompressParameters(Compressor, CompressionLevel, BlockSize))
401   Вызывает Reset()
403 Иначе
405   Записывает в bIsSet значение true
```

<a id="sym-1241077"></a>

## UE::Serialization::Private::FCompressionSettings::operator ==

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 409 · function

```
bool UE::Serialization::Private::FCompressionSettings::operator ==(const FCompressionSettings & Other) const
```

AST · строки 409–414

```
411 Возвращает Compressor == Other.Compressor && CompressionLevel == Other.CompressionLevel && bIsSet == Other.bIsSet
```

<a id="sym-1241078"></a>

## UE::Serialization::Private::FCompressionSettings::operator !=

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 416 · function

```
bool UE::Serialization::Private::FCompressionSettings::operator !=(const FCompressionSettings & Other) const
```

AST · строки 416–419

```
418 Возвращает !(*this == Other)
```

<a id="sym-1241079"></a>

## UE::Serialization::Private::FCompressionSettings::Reset

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 421 · function

```
void UE::Serialization::Private::FCompressionSettings::Reset()
```

AST · строки 421–426

```
423 Записывает в Compressor значение ECompressedBufferCompressor::NotSet
424 Записывает в CompressionLevel значение ECompressedBufferCompressionLevel::None
425 Записывает в bIsSet значение false
```

<a id="sym-1241080"></a>

## UE::Serialization::Private::FCompressionSettings::Set

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 428 · function

```
void UE::Serialization::Private::FCompressionSettings::Set(ECompressedBufferCompressor InCompressor,ECompressedBufferCompressionLevel InCompressionLevel)
```

AST · строки 428–433

```
430 Записывает в Compressor значение InCompressor
431 Записывает в CompressionLevel значение InCompressionLevel
432 Записывает в bIsSet значение true
```

<a id="sym-1241081"></a>

## UE::Serialization::Private::FCompressionSettings::SetToDefault

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 435 · function

```
void UE::Serialization::Private::FCompressionSettings::SetToDefault()
```

AST · строки 435–440

```
437 Записывает в Compressor значение ECompressedBufferCompressor::Kraken
438 Записывает в CompressionLevel значение ECompressedBufferCompressionLevel::Fast
439 Записывает в bIsSet значение true
```

<a id="sym-1241082"></a>

## UE::Serialization::Private::FCompressionSettings::SetToDisabled

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 442 · function

```
void UE::Serialization::Private::FCompressionSettings::SetToDisabled()
```

AST · строки 442–447

```
444 Записывает в Compressor значение ECompressedBufferCompressor::NotSet
445 Записывает в CompressionLevel значение ECompressedBufferCompressionLevel::None
446 Записывает в bIsSet значение true
```

<a id="sym-1241083"></a>

## UE::Serialization::Private::FCompressionSettings::IsSet

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 449 · function

```
bool UE::Serialization::Private::FCompressionSettings::IsSet() const
```

AST · строки 449–452

```
451 Возвращает bIsSet
```

<a id="sym-1241084"></a>

## UE::Serialization::Private::FCompressionSettings::IsCompressed

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 454 · function

```
bool UE::Serialization::Private::FCompressionSettings::IsCompressed() const
```

AST · строки 454–457

```
456 Возвращает bIsSet == true && CompressionLevel != ECompressedBufferCompressionLevel::None
```

<a id="sym-1241085"></a>

## UE::Serialization::Private::FCompressionSettings::GetCompressor

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 459 · function

```
ECompressedBufferCompressor UE::Serialization::Private::FCompressionSettings::GetCompressor() const
```

AST · строки 459–462

```
461 Возвращает Compressor
```

<a id="sym-1241086"></a>

## UE::Serialization::Private::FCompressionSettings::GetCompressionLevel

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 464 · function

```
ECompressedBufferCompressionLevel UE::Serialization::Private::FCompressionSettings::GetCompressionLevel()
```

AST · строки 464–467

```
466 Возвращает CompressionLevel
```

<a id="sym-1241087"></a>

## UE::Serialization::FEditorBulkData::~FEditorBulkData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 471 · function

```
UE::Serialization::FEditorBulkData::~FEditorBulkData()
```

AST · строки 471–483

```
473 Если (HasAttachedArchive())
475   Вызывает AttachedAr->DetachBulkData(this, false)
476   Записывает в AttachedAr значение nullptr
482 Вызывает OnExitMemory()
```

<a id="sym-1241088"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 485 · function

```
UE::Serialization::FEditorBulkData::FEditorBulkData(FEditorBulkData && Other)
```

AST · строки 485–488

```
487 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1241089"></a>

## UE::Serialization::FEditorBulkData::operator =

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 490 · function

```
FEditorBulkData & UE::Serialization::FEditorBulkData::operator =(FEditorBulkData && Other)
```

Границы Ctags · строки 490–523

```
492 Объявляет — UE::TMultiUniqueLock<FRecursiveMutex> _({&Mutex, &Other.Mutex });
495 Вызывает Unregister()
496 Вызывает Other.Unregister()
498 Если (HasAttachedArchive())
500   Вызывает AttachedAr->DetachBulkData(this, false)
503 Записывает в BulkDataId значение MoveTemp(Other.BulkDataId)
504 Записывает в PayloadContentId значение MoveTemp(Other.PayloadContentId)
505 Записывает в Payload значение MoveTemp(Other.Payload)
506 Записывает в PayloadSize значение MoveTemp(Other.PayloadSize)
507 Записывает в AttachedAr значение Other.AttachedAr
508 Записывает в OffsetInFile значение MoveTemp(Other.OffsetInFile)
509 Записывает в PackagePath значение MoveTemp(Other.PackagePath)
510 Записывает в Flags значение MoveTemp(Other.Flags)
511 Записывает в CompressionSettings значение MoveTemp(Other.CompressionSettings)
513 Если (HasAttachedArchive())
515   Вызывает AttachedAr->AttachBulkData(this)
518 Вызывает Other.Reset()
520 Вызывает Register(nullptr, TEXT("operator=(FEditorBulkData &&)"), false /* bAllowUpdateId */)
522 Возвращает *this
```

<a id="sym-1241090"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 525 · function

```
UE::Serialization::FEditorBulkData::FEditorBulkData(const FEditorBulkData & Other)
```

AST · строки 525–528

```
527 Записывает в *this значение Other
```

<a id="sym-1241091"></a>

## UE::Serialization::FEditorBulkData::operator =

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 530 · function

```
FEditorBulkData & UE::Serialization::FEditorBulkData::operator =(const FEditorBulkData & Other)
```

Границы Ctags · строки 530–587

```
532 Объявляет — UE::TMultiUniqueLock<FRecursiveMutex> _({ &Mutex, &Other.Mutex });
537 Объявляет — bool bTornOff = false;
538 Если (EnumHasAnyFlags(Flags, EFlags::IsTornOff))
540   Вызывает check(!EnumHasAnyFlags(Flags, EFlags::HasRegistered))
541   Записывает в BulkDataId значение Other.BulkDataId
542   Записывает в bTornOff значение true
544 Иначе
546   Вызывает Unregister()
547   Если (EnumHasAnyFlags(Other.Flags, EFlags::IsTornOff))
549     Записывает в BulkDataId значение Other.BulkDataId
550     Записывает в bTornOff значение true
552   Иначе
552     Если (!BulkDataId.IsValid() && Other.BulkDataId.IsValid())
554       Записывает в BulkDataId значение FGuid::NewGuid()
558 Если (HasAttachedArchive())
560   Вызывает AttachedAr->DetachBulkData(this, false)
563 Записывает в PayloadContentId значение Other.PayloadContentId
564 Записывает в Payload значение Other.Payload
565 Записывает в PayloadSize значение Other.PayloadSize
566 Записывает в OffsetInFile значение Other.OffsetInFile
567 Записывает в PackagePath значение Other.PackagePath
568 Записывает в Flags значение Other.Flags
569 Записывает в CompressionSettings значение Other.CompressionSettings
571 Если (HasAttachedArchive())
573   Вызывает AttachedAr->AttachBulkData(this)
576 Вызывает EnumRemoveFlags(Flags, TransientFlags)
578 Если (bTornOff)
580   Вызывает EnumAddFlags(Flags, EFlags::IsTornOff)
582 Иначе
584   Вызывает Register(nullptr, TEXT("operator=(const FEditorBulkData&)"), false /* bAllowUpdateId */)
586 Возвращает *this
```

<a id="sym-1241092"></a>

## UE::Serialization::FEditorBulkData::FEditorBulkData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 589 · function

```
UE::Serialization::FEditorBulkData::FEditorBulkData(const FEditorBulkData & Other,ETornOff)
```

AST · строки 589–595

```
591 Объявляет — UE::TMultiUniqueLock<FRecursiveMutex> _({ &Mutex, &Other.Mutex });
593 Вызывает EnumAddFlags(Flags, EFlags::IsTornOff)
594 Записывает в *this значение Other
```

<a id="sym-1241093"></a>

## UE::Serialization::FEditorBulkData::TearOff

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 597 · function

```
void UE::Serialization::FEditorBulkData::TearOff()
```

AST · строки 597–603

```
599 Объявляет — UE::TUniqueLock _(Mutex);
601 Вызывает Unregister()
602 Вызывает EnumAddFlags(Flags, EFlags::IsTornOff)
```

<a id="sym-1241094"></a>

## UE::Serialization::FEditorBulkData::UpdateRegistrationOwner

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 605 · function

```
void UE::Serialization::FEditorBulkData::UpdateRegistrationOwner(UObject * Owner)
```

AST · строки 605–610

```
607 Объявляет — UE::TUniqueLock _(Mutex);
609 Вызывает UpdateRegistrationData(Owner, TEXT("UpdateRegistrationOwner"), false /* bAllowUpdateId */)
```

<a id="sym-1241095"></a>

## UE::Serialization::CreateUniqueGuid

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 612 · function

```
FGuid UE::Serialization::CreateUniqueGuid(const FGuid & NonUniqueGuid,const UObject * Owner,const TCHAR * DebugName)
```

AST · строки 612–635

```
614 Если (NonUniqueGuid.IsValid() && Owner)
616   Объявляет — TStringBuilder<256> PathName;
617   Вызывает Owner->GetPathName(nullptr, PathName)
618   Объявляет — FBlake3 Builder;
619   Вызывает Builder.Update(&NonUniqueGuid, sizeof(NonUniqueGuid))
620   Вызывает Builder.Update(PathName.GetData(), PathName.Len() * sizeof(*PathName.GetData()))
621   Объявляет — FBlake3Hash Hash = Builder.Finalize();
625   Объявляет — uint32* HashBytes = (uint32*)Hash.GetBytes();
626   Возвращает FGuid(HashBytes[0], HashBytes[1], HashBytes[2], HashBytes[3])
628 Иначе
630   Вызывает UE_LOGF(LogSerialization, Warning, "CreateFromBulkData received an invalid FGuid. A temporary one will be generated until the package is next re-saved! Package: '%ls'", DebugName)
633   Возвращает FGuid::NewGuid()
```

<a id="sym-1241096"></a>

## UE::Serialization::FEditorBulkData::Register

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 637 · function

```
void UE::Serialization::FEditorBulkData::Register(UObject * Owner,const TCHAR * ErrorLogCaller,bool bAllowUpdateId)
```

AST · строки 637–675

```
639 Ветка препроцессора — #if WITH_EDITOR
640   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::Register)
642   Если (BulkDataId.IsValid() && PayloadSize > 0 && !EnumHasAnyFlags(Flags, EFlags::IsTornOff))
644     Объявляет — UPackage* OwnerPackage = Owner ? Owner->GetPackage() : nullptr;
645     Объявляет — UE::BulkDataRegistry::ERegisterResult Result = IBulkDataRegistry::Get().TryRegister(OwnerPackage, *this);
646     Если (Result == UE::BulkDataRegistry::ERegisterResult::Success)
648       Вызывает EnumAddFlags(Flags, EFlags::HasRegistered)
650     Иначе
652       Объявляет — UE::BulkDataRegistry::ERegisterResult SecondResult = UE::BulkDataRegistry::ERegisterResult::InvalidResultCode;
653       Если (Result == UE::BulkDataRegistry::ERegisterResult::AlreadyExists && bAllowUpdateId)
655         Объявляет — FGuid OldBulkDataId(BulkDataId);
656         Записывает в BulkDataId значение CreateUniqueGuid(OldBulkDataId, Owner, TEXT("BulkDataRegistryGuidCollision"))
657         Записывает в SecondResult значение IBulkDataRegistry::Get().TryRegister(OwnerPackage, *this)
658         Если (SecondResult == UE::BulkDataRegistry::ERegisterResult::Success)
660           Вызывает EnumAddFlags(Flags, EFlags::HasRegistered)
661           Вызывает LogRegisterError(Result, Owner, OldBulkDataId, ErrorLogCaller, true/* bHandledByCreateUniqueGuid */)
663         Иначе
665           Записывает в BulkDataId значение OldBulkDataId
668       Если (SecondResult != UE::BulkDataRegistry::ERegisterResult::Success)
670         Вызывает LogRegisterError(Result, Owner, BulkDataId, ErrorLogCaller, false /* bHandledByCreateUniqueGuid */)
```

<a id="sym-1241097"></a>

## UE::Serialization::FEditorBulkData::OnExitMemory

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 677 · function

```
void UE::Serialization::FEditorBulkData::OnExitMemory()
```

AST · строки 677–686

```
679 Ветка препроцессора — #if WITH_EDITOR
680   Если (EnumHasAnyFlags(Flags, EFlags::HasRegistered))
682     Вызывает check(!EnumHasAnyFlags(Flags, EFlags::IsTornOff))
683     Вызывает IBulkDataRegistry::Get().OnExitMemory(*this)
```

<a id="sym-1241098"></a>

## UE::Serialization::FEditorBulkData::Unregister

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 688 · function

```
void UE::Serialization::FEditorBulkData::Unregister()
```

AST · строки 688–700

```
690 Ветка препроцессора — #if WITH_EDITOR
691   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::Unregister)
693   Если (EnumHasAnyFlags(Flags, EFlags::HasRegistered))
695     Вызывает check(!EnumHasAnyFlags(Flags, EFlags::IsTornOff))
696     Вызывает IBulkDataRegistry::Get().Unregister(*this)
697     Вызывает EnumRemoveFlags(Flags, EFlags::HasRegistered)
```

<a id="sym-1241099"></a>

## UE::Serialization::FEditorBulkData::UpdateRegistrationData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 702 · function

```
void UE::Serialization::FEditorBulkData::UpdateRegistrationData(UObject * Owner,const TCHAR * ErrorLogCaller,bool bAllowUpdateId)
```

AST · строки 702–726

```
704 Ветка препроцессора — #if WITH_EDITOR
705   Объявляет — UPackage* OwnerPackage = Owner ? Owner->GetPackage() : nullptr;
706   Объявляет — bool bShouldRegister = BulkDataId.IsValid() && PayloadSize > 0 && !EnumHasAnyFlags(Flags, EFlags::IsTornOff);
707   Если (EnumHasAnyFlags(Flags, EFlags::HasRegistered))
709     Если (bShouldRegister)
711       Вызывает IBulkDataRegistry::Get().UpdateRegistrationData(OwnerPackage, *this)
713     Иначе
715       Вызывает Unregister()
718   Иначе
720     Если (bShouldRegister)
722       Вызывает Register(Owner, ErrorLogCaller, bAllowUpdateId)
```

<a id="sym-1241100"></a>

## UE::Serialization::FEditorBulkData::LogRegisterError

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 728 · function

```
void UE::Serialization::FEditorBulkData::LogRegisterError(UE::BulkDataRegistry::ERegisterResult Value,UObject * Owner,const FGuid & FailedBulkDataId,const TCHAR * CallerName,bool bHandledByCreateUniqueGuid) const
```

AST с фрагментами · строки 728–802

```
731 Ветка препроцессора — #if WITH_EDITOR
732   Если (Value == UE::BulkDataRegistry::ERegisterResult::Success)
734     Завершает вызов без значения
736   Объявляет — bool bMessageLogged = false;
737   Объявляет — FString OwnerPathName = Owner ? Owner->GetPathName() : TEXT("<unknown>");
738   Объявляет — UPackage* OwnerPackage = Owner ? Owner->GetPackage() : nullptr;
739   Записывает в CallerName значение CallerName ? CallerName : TEXT("<unknown>")
740   Если (Value == UE::BulkDataRegistry::ERegisterResult::AlreadyExists)
742     Объявляет — FEditorBulkData OtherBulkData;
743     Объявляет — FName OtherOwnerPackageFName;
744     Объявляет — bool bOtherExists = IBulkDataRegistry::Get().TryGetBulkData(FailedBulkDataId, &OtherBulkData, &OtherOwnerPackageFName);
745     Объявляет — FString OtherOwnerPackageName = !OtherOwnerPackageFName.IsNone() ? OtherOwnerPackageFName.ToString() : TEXT("<unknown>");
747     Если (bHandledByCreateUniqueGuid)
749       Если (UE::SavePackageUtilities::OnAddResaveOnDemandPackage.IsBound() && OwnerPackage)
751         Объявляет — static FName BulkDataDuplicatesSystemName("BulkDataDuplicates");
752         Вызывает UE::SavePackageUtilities::OnAddResaveOnDemandPackage.Execute(BulkDataDuplicatesSystemName, OwnerPackage->GetFName())
753         Вызывает UE_LOGF(LogBulkDataRegistry, Display, "AddPackageToResave %ls: BulkData %ls collided with an ID in package %ls.", *OwnerPathName, *FailedBulkDataId.ToString(), *OtherOwnerPackageName)
756       Иначе
758         Объявляет — FString SilenceWarningMessage;
759         Если (OwnerPackage)
765           Записывает в SilenceWarningMessage значение FString::Printf(TEXT(" To silence this warning, run the ResavePackagesCommandlet with ") TEXT("\"-autocheckout -resaveondemand=bulkdataduplicates -SaveAll -Package=%s -Package=%s\"."), *FPackageName::ObjectPathToPackageName(OwnerPathName), *OtherOwnerPackageName)
771         Объявляет — bool bSuppressWarning = true;
772         Вызывает GConfig->GetBool(TEXT("CookSettings"), TEXT("BulkDataRegistrySuppressDuplicateWarning"), bSuppressWarning, GEditorIni)
773         Объявляет — FString LogMessage = FString::Printf(TEXT("%s updated BulkData %s on load because it collided with an ID in package %s.%s"), *OwnerPathName, *FailedBulkDataId.ToString(), *OtherOwnerPackageName, *SilenceWarningMessage);
775         Если (bSuppressWarning)
777           Вызывает UE_LOGF(LogBulkDataRegistry, Verbose, "%ls", *LogMessage)
779         Иначе
781           Вызывает UE_LOGF(LogBulkDataRegistry, Warning, "%ls", *LogMessage)
784       Записывает в bMessageLogged значение true
786     Иначе
786       Если (bOtherExists)
788         Вызывает UE_LOGF(LogBulkDataRegistry, Verbose, "%ls failed to register BulkData %ls from %ls in the BulkDataRegistry: it already exists with owner %ls.\n" "            Payload: %ls\n" "    ExistingPayload: %ls", *OwnerPathName, *FailedBulkDataId.ToString(), CallerName, *OtherOwnerPackageName, *WriteToString<64>(GetPayloadId()), *WriteToString<64>(OtherBulkData.GetPayloadId()))
792         Записывает в bMessageLogged значение true
795   Если (!bMessageLogged)
797     Вызывает UE_LOGF(LogBulkDataRegistry, Warning, "%ls failed to register BulkData %ls from %ls in the BulkDataRegistry: %ls.", *OwnerPathName, *FailedBulkDataId.ToString(), CallerName, LexToString(Value))
```

<a id="sym-1241101"></a>

## UE::Serialization::FEditorBulkData::CreateFromBulkData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 805 · function

```
void UE::Serialization::FEditorBulkData::CreateFromBulkData(FBulkData & InBulkData,const FGuid & InGuid,UObject * Owner)
```

AST · строки 805–857

```
807 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::CreateFromBulkData)
809 Объявляет — UE::TUniqueLock _(Mutex);
811 Вызывает Reset()
813 Ветка препроцессора — #if UE_ALLOW_LINKERLOADER_ATTACHMENT
814   Вызывает check(!HasAttachedArchive())
815   Записывает в AttachedAr значение InBulkData.AttachedAr
816   Если (HasAttachedArchive())
818     Вызывает AttachedAr->AttachBulkData(this)
823 Объявляет — bool bWasKeyGuidDerived = false;
824 Если (InBulkData.GetBulkDataSize() > 0)
826   Записывает в BulkDataId значение CreateUniqueGuid(InGuid, Owner, *InBulkData.GetDebugName())
827   Записывает в PayloadContentId значение GuidToIoHash(BulkDataId)
828   Записывает в bWasKeyGuidDerived значение true
831 Записывает в PayloadSize значение InBulkData.GetBulkDataSize()
833 Записывает в PackagePath значение GetPackagePathFromOwner(Owner)
835 Записывает в OffsetInFile значение InBulkData.GetBulkDataOffsetInFile()
839 Вызывает EnumAddFlags(Flags, EFlags::ReferencesLegacyFile)
841 Если (InBulkData.IsStoredCompressedOnDisk())
843   Вызывает EnumAddFlags(Flags, EFlags::LegacyFileIsCompressed)
845 Иначе
847   Вызывает EnumAddFlags(Flags, EFlags::DisablePayloadCompression)
849 Если (bWasKeyGuidDerived)
851   Вызывает EnumAddFlags(Flags, EFlags::LegacyKeyWasGuidDerived)
856 Вызывает Register(Owner, TEXT("CreateFromBulkData"), true /* bAllowUpdateId */)
```

<a id="sym-1241102"></a>

## UE::Serialization::FEditorBulkData::CreateLegacyUniqueIdentifier

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 859 · function

```
void UE::Serialization::FEditorBulkData::CreateLegacyUniqueIdentifier(UObject * Owner)
```

AST · строки 859–872

```
861 Объявляет — UE::TUniqueLock _(Mutex);
863 Если (BulkDataId.IsValid())
865   Вызывает Unregister()
866   Записывает в BulkDataId значение CreateUniqueGuid(BulkDataId, Owner, TEXT("Unknown"))
870   Вызывает Register(Owner, TEXT("CreateLegacyUniqueIdentifier"), true /* bAllowUpdateId */)
```

<a id="sym-1241103"></a>

## UE::Serialization::FEditorBulkData::Serialize

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 874 · function

```
void UE::Serialization::FEditorBulkData::Serialize(FArchive & Ar,UObject * Owner,bool bAllowRegister)
```

AST · строки 874–1276

```
876 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::Serialize)
878 Объявляет — UE::TUniqueLock _(Mutex);
880 Если (Ar.IsTransacting())
884   Вызывает check(!Ar.IsPersistent())
886   Объявляет — bool bNeedsTransaction = Ar.IsSaving() && (!Owner || !Owner->HasAnyFlags(RF_NeedLoad));
888   Операция — Ar << bNeedsTransaction
890   Если (bNeedsTransaction)
892     Объявляет — EFlags FlagsToPreserve = EFlags::None;
894     Если (Ar.IsLoading())
896       Вызывает Unregister()
898       Записывает в FlagsToPreserve значение Flags & TransientFlags
901     Операция — Ar << Flags
905     Операция — Ar << PayloadContentId
906     Операция — Ar << PayloadSize
907     Операция — Ar << PackagePath
908     Операция — Ar << OffsetInFile
916     Объявляет — const uint32 TagValue = 0x12345678;
917     Объявляет — uint32 Tag1 = TagValue;
918     Операция — Ar << Tag1
919     Вызывает check( Tag1 == TagValue )
921     Если (Ar.IsSaving())
923       Если ( PayloadSize == 0 )
927       Иначе
927         Если (Payload.IsNull() && !IsDataVirtualized())
932           Объявляет — FCompressedBuffer CompressedPayload = GetDataInternal();
933           Объявляет — bool bIsCompressedBuffer = true;
934           Операция — Ar << bIsCompressedBuffer
935           Операция — Ar << CompressedPayload
937         Иначе
939           Объявляет — bool bIsCompressedBuffer = false;
940           Операция — Ar << bIsCompressedBuffer
941           Операция — Ar << Payload
944     Иначе
946       Обновляет Flags операцией |= с FlagsToPreserve
948       Если (PayloadSize > 0 && !BulkDataId.IsValid())
950         Записывает в BulkDataId значение FGuid::NewGuid()
953       Если ( PayloadSize == 0 )
956         Вызывает Payload.Reset()
958       Иначе
960         Объявляет — bool bIsCompressedBuffer = false;
961         Операция — Ar << bIsCompressedBuffer
963         Если ( bIsCompressedBuffer )
965           Объявляет — FCompressedBuffer CompressedPayload;
966           Операция — Ar << CompressedPayload
972           Если ( CanUnloadData() )
975             Вызывает Payload.Reset()
977           Иначе
979             Записывает в Payload значение CompressedPayload.Decompress()
982         Иначе
984           Операция — Ar << Payload
991       Вызывает Register(Owner, TEXT("Serialize/Transacting"), false /* bAllowUpdateId */)
994     Объявляет — uint32 Tag2 = TagValue;
995     Операция — Ar << Tag2
996     Вызывает check( Tag2 == TagValue )
1006     Вызывает UnloadData()
1009 Иначе
1009   Если (Ar.IsPersistent() && !Ar.IsObjectReferenceCollector() && !Ar.ShouldSkipBulkData())
1011     Объявляет — FLinkerSave* LinkerSave = nullptr;
1012     Объявляет — bool bKeepFileDataByReference = false;
1013     Если (Ar.IsSaving())
1015       Записывает в LinkerSave значение Cast<FLinkerSave>(Ar.GetLinker())
1018       Записывает в bKeepFileDataByReference значение LinkerSave != nullptr && LinkerSave->bProceduralSave && !Ar.IsCooking()
1019       Если (!bKeepFileDataByReference)
1021         Вызывает UpdateKeyIfNeeded()
1024       Если (bAllowVirtualizationOnSave)
1026         Объявляет — const bool bCanAttemptVirtualization = LinkerSave != nullptr;
1027         Если (bCanAttemptVirtualization)
1029           Объявляет — FPackagePath LinkerPackagePath;
1030           Вызывает FPackagePath::TryFromPackageName(LinkerSave->LinkerRoot->GetName(), LinkerPackagePath)
1032           Вызывает PushData(LinkerPackagePath)
1036     Иначе
1038       Вызывает Unregister()
1042     Объявляет — const int64 SavedFlagsPos = Ar.Tell();
1043     Операция — Ar << Flags
1044     Если (Ar.IsLoading())
1046       Вызывает EnumRemoveFlags(Flags, TransientFlags)
1050     Вызывает check(!Ar.IsSaving() || GetPayloadSize() == 0 || BulkDataId.IsValid() || EnumHasAnyFlags(Flags, EFlags::IsCooked))
1051     Вызывает check(!Ar.IsSaving() || GetPayloadSize() == 0 || !PayloadContentId.IsZero() || EnumHasAnyFlags(Flags, EFlags::IsCooked))
1053     Операция — Ar << BulkDataId
1054     Операция — Ar << PayloadContentId
1055     Операция — Ar << PayloadSize
1058     Вызывает check(!Ar.IsLoading() || GetPayloadSize() == 0 || BulkDataId.IsValid() || EnumHasAnyFlags(Flags, EFlags::IsCooked))
1059     Вызывает check(!Ar.IsLoading() || GetPayloadSize() == 0 || !PayloadContentId.IsZero() || EnumHasAnyFlags(Flags, EFlags::IsCooked))
1061     Если (Ar.IsSaving())
1063       Объявляет — EFlags UpdatedFlags = BuildFlagsForSerialization(Ar, bKeepFileDataByReference);
1066       Объявляет — bool bWriteOutPayload = true;
1068       Если (EnumHasAnyFlags(UpdatedFlags, EFlags::IsCooked))
1072         Записывает в bWriteOutPayload значение false
1074       Иначе
1074         Если (IsReferencingByPackagePath(UpdatedFlags))
1077           Если (!IsStoredInPackageTrailer(UpdatedFlags))
1079             Операция — Ar << OffsetInFile
1082           Записывает в bWriteOutPayload значение false
1084         Иначе
1086           Записывает в bWriteOutPayload значение !IsDataVirtualized(UpdatedFlags)
1089       Если (bWriteOutPayload)
1092         Объявляет — FCompressedBuffer PayloadToSerialize = GetDataInternal();
1094         Если (!TryPayloadValidationForSaving(PayloadToSerialize, LinkerSave))
1096           Вызывает Ar.SetError()
1097           Завершает вызов без значения
1100         Вызывает RecompressForSerialization(PayloadToSerialize, UpdatedFlags)
1104         Вызывает checkf(PayloadToSerialize || GetPayloadSize() == 0, TEXT("Failed to acquire the payload for saving!"))
1110         Если (LinkerSave != nullptr && !LinkerSave->IsTextFormat())
1112           Если (IsStoredInPackageTrailer(UpdatedFlags))
1115             Вызывает SerializeToPackageTrailer(*LinkerSave, PayloadToSerialize, UpdatedFlags, Owner)
1117           Иначе
1120             Вызывает SerializeToLegacyPath(*LinkerSave, PayloadToSerialize, UpdatedFlags, Owner)
1123         Иначе
1126           Вызывает check(IsStoredInPackageTrailer(UpdatedFlags) == false)
1128           Объявляет — const int64 OffsetPos = Ar.Tell();
1131           Объявляет — int64 PlaceholderValue = INDEX_NONE;
1132           Операция — Ar << PlaceholderValue
1134           Объявляет — int64 DataStartOffset = Ar.Tell();
1136           Вызывает SerializeData(Ar, PayloadToSerialize, UpdatedFlags)
1138           Вызывает UpdateArchiveData(Ar, OffsetPos, DataStartOffset)
1142       Если (IsStoredInPackageTrailer(UpdatedFlags) && IsDataVirtualized(UpdatedFlags))
1144         Вызывает LinkerSave->PackageTrailerBuilder->AddVirtualizedPayload(PayloadContentId, PayloadSize)
1150       Вызывает ValidatePackageTrailerBuilder(LinkerSave, PayloadContentId, UpdatedFlags)
1154       Если (IsStoredInPackageTrailer(UpdatedFlags))
1156         Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::IsVirtualized)
1160       Вызывает UpdateArchiveData(Ar, SavedFlagsPos, UpdatedFlags)
1162       Если (CanUnloadData())
1164         Вызывает this->CompressionSettings.Reset()
1165         Вызывает Payload.Reset()
1168     Иначе
1168       Если (Ar.IsLoading())
1170         Если (BulkDataId.IsValid() && ShouldGenerateNewIdentifier(Ar, Owner))
1172           Записывает в BulkDataId значение FGuid::NewGuid()
1175         Записывает в OffsetInFile значение INDEX_NONE
1176         Вызывает PackagePath.Empty()
1178         Объявляет — const FPackageTrailer* Trailer = FindPackageTrailer(Owner, Ar);
1180         Если (IsStoredInPackageTrailer())
1182           Вызывает checkf(Trailer != nullptr, TEXT("Payload was stored in a package trailer, but there no trailer loaded. [%s]"), *GetDebugNameFromOwner(Owner))
1185           Записывает в OffsetInFile значение Trailer->FindPayloadOffsetInFile(PayloadContentId)
1190           Если (IsDataVirtualized() && Trailer->FindPayloadStatus(PayloadContentId) != EPayloadStatus::StoredVirtualized)
1192             Вызывает UE_LOGF(LogSerialization, Warning, "Payload was saved with an invalid flag and required fixing. Please re-save the package! [%ls]", *GetDebugNameFromOwner(Owner))
1193             Вызывает EnumRemoveFlags(Flags, EFlags::IsVirtualized)
1196         Иначе
1201           Вызывает UE_CLOGF(IsDataVirtualized() && Ar.GetLinker() != nullptr, LogSerialization, Warning, "Payload is virtualized in an older format and should be re-saved! [%ls]", *GetDebugNameFromOwner(Owner))
1202           Если (!IsDataVirtualized() && !EnumHasAnyFlags(Flags, EFlags::IsCooked))
1204             Операция — Ar << OffsetInFile
1209         Если (Trailer != nullptr && Trailer->FindPayloadStatus(PayloadContentId) == EPayloadStatus::StoredVirtualized)
1213           Вызывает EnumAddFlags(Flags, EFlags::IsVirtualized)
1214           Записывает в OffsetInFile значение INDEX_NONE
1217         Вызывает checkf(!(IsDataVirtualized() && IsReferencingByPackagePath()), TEXT("Payload cannot be both virtualized and a reference"))
1218         Вызывает checkf(!IsDataVirtualized() || OffsetInFile == INDEX_NONE, TEXT("Virtualized payloads should have an invalid offset"))
1220         Если (!IsDataVirtualized())
1223           Объявляет — FArchive* CacheableArchive = Ar.GetCacheableArchive();
1224           Если (Ar.IsAllowingLazyLoading() && CacheableArchive != nullptr)
1226             Записывает в PackagePath значение FindPackagePath(Owner, Ar)
1228           Иначе
1230             Вызывает PackagePath.Empty()
1233           Если (!PackagePath.IsEmpty() && CacheableArchive != nullptr)
1235             Ветка препроцессора — #if UE_ALLOW_LINKERLOADER_ATTACHMENT
1236               Если (HasAttachedArchive())
1239                 Вызывает AttachedAr->DetachBulkData(this, false)
1242               Записывает в AttachedAr значение CacheableArchive
1243               Вызывает AttachedAr->AttachBulkData(this)
1246           Иначе
1246             Если (!EnumHasAnyFlags(Flags, EFlags::IsCooked))
1248               Вызывает checkf(Ar.Tell() == OffsetInFile, TEXT("Attempting to load an inline payload but the offset does not match"))
1253               Объявляет — FCompressedBuffer CompressedPayload;
1254               Вызывает SerializeData(Ar, CompressedPayload, Flags)
1258               Если (CompressedPayload.GetRawSize() > 0)
1261                 Записывает в Payload значение CompressedPayload.Decompress()
1263               Иначе
1265                 Вызывает Payload.Reset()
1270         Если (bAllowRegister)
1272           Вызывает Register(Owner, TEXT("Serialize/Persistent"), true /* bAllowUpdateId */)
```

<a id="sym-1241104"></a>

## UE::Serialization::FEditorBulkData::SerializeForRegistry

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1278 · function

```
void UE::Serialization::FEditorBulkData::SerializeForRegistry(FArchive & Ar)
```

AST · строки 1278–1318

```
1280 Объявляет — UE::TUniqueLock _(Mutex);
1282 Если (Ar.IsSaving())
1284   Вызывает check(CanSaveForRegistry())
1285   Объявляет — EFlags FlagsForSerialize = Flags;
1286   Вызывает EnumRemoveFlags(FlagsForSerialize, TransientFlags)
1287   Операция — Ar << FlagsForSerialize
1289 Иначе
1291   Операция — Ar << Flags
1292   Вызывает EnumRemoveFlags(Flags, TransientFlags)
1293   Вызывает EnumAddFlags(Flags, EFlags::IsTornOff)
1296 Операция — Ar << BulkDataId
1297 Операция — Ar << PayloadContentId
1298 Операция — Ar << PayloadSize
1299 Если (Ar.IsSaving())
1301   Объявляет — FString PackageName = PackagePath.GetPackageName();
1302   Операция — Ar << PackageName
1304 Иначе
1306   Объявляет — FString PackageName;
1307   Операция — Ar << PackageName
1308   Если (PackageName.IsEmpty())
1310     Вызывает PackagePath.Empty()
1312   Иначе
1314     Вызывает ensure(FPackagePath::TryFromPackageName(PackageName, PackagePath))
1317 Операция — Ar << OffsetInFile
```

<a id="sym-1241105"></a>

## UE::Serialization::FEditorBulkData::CanSaveForRegistry

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1320 · function

```
bool UE::Serialization::FEditorBulkData::CanSaveForRegistry() const
```

AST · строки 1320–1326

```
1322 Объявляет — UE::TUniqueLock _(Mutex);
1324 Возвращает BulkDataId.IsValid() && PayloadSize > 0 && !IsMemoryOnlyPayload() && EnumHasAnyFlags(Flags, EFlags::IsTornOff) && !EnumHasAnyFlags(Flags, EFlags::HasRegistered)
```

<a id="sym-1241106"></a>

## UE::Serialization::FEditorBulkData::LoadFromDisk

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1329 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromDisk() const
```

AST · строки 1329–1393

```
1331 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::LoadFromDisk)
1333 Если (PackagePath.IsEmpty())
1336   Вызывает UE_LOGF(LogSerialization, Error, "Cannot load a payload as the package path is empty!")
1337   Возвращает FCompressedBuffer()
1340 Если (HasPayloadSidecarFile() && CVarShouldLoadFromSidecar.GetValueOnAnyThread())
1342   Возвращает LoadFromSidecarFile()
1344 Иначе
1344   Если (!CanLoadDataFromDisk())
1346     Если (IsReferencingOldBulkData())
1348       Вызывает UE_LOGF(LogSerialization, Error, "Cannot attempt to load the payload '%ls' from '%ls' as the package is no longer attached to the file on disk and the payload is in an old style bulkdata structure", *LexToString(PayloadContentId), *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1353       Возвращает FCompressedBuffer()
1356     Если (!IsStoredInPackageTrailer())
1358       Вызывает UE_LOGF(LogSerialization, Error, "Cannot attempt to load the payload '%ls' from '%ls' as the package is no longer attached to the file on disk and the payload is not stored in a package trailer", *LexToString(PayloadContentId), *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1363       Возвращает FCompressedBuffer()
1366     Объявляет — FCompressedBuffer CompressedPayload = LoadFromPackageTrailer();
1367     Если (!CompressedPayload.IsNull())
1369       Возвращает CompressedPayload
1371     Иначе
1373       Вызывает UE_LOGF(LogSerialization, Error, "Cannot attempt to load the payload '%ls' from '%ls' as the package is no longer attached to the file on disk and the payload was not found in the package trailer", *LexToString(PayloadContentId), *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1378       Возвращает FCompressedBuffer()
1382   Иначе
1384     Если (CVarShouldLoadFromTrailer.GetValueOnAnyThread() && IsStoredInPackageTrailer())
1386       Возвращает LoadFromPackageTrailer()
1388     Иначе
1390       Возвращает LoadFromPackageFile()
```

<a id="sym-1241107"></a>

## UE::Serialization::FEditorBulkData::LoadFromPackageFile

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1395 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromPackageFile() const
```

AST · строки 1395–1438

```
1397 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::LoadFromPackageFile)
1399 Вызывает UE_LOGF(LogSerialization, Verbose, "Attempting to load payload from the package file '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1402 Объявляет — TUniquePtr<FArchive> BulkArchive;
1403 Если (!IsReferencingByPackagePath())
1405   Объявляет — FOpenPackageResult Result = IPackageResourceManager::Get().OpenReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header);
1406   Если (Result.Format == EPackageFormat::Binary)
1408     Записывает в BulkArchive значение MoveTemp(Result.Archive)
1411 Иначе
1417   Записывает в BulkArchive значение IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackagePath.GetPackageName())
1420 Если (!BulkArchive.IsValid())
1422   Вызывает LogPackageOpenFailureMessage(PackagePath, EPackageSegment::Header)
1423   Возвращает FCompressedBuffer()
1426 Вызывает checkf(OffsetInFile != INDEX_NONE, TEXT("Attempting to load from the package file '%s' with an invalid OffsetInFile!"), *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1428 Вызывает BulkArchive->Seek(OffsetInFile)
1431 Объявляет — FCompressedBuffer PayloadFromDisk;
1432 Вызывает SerializeData(*BulkArchive, PayloadFromDisk, Flags)
1435 Вызывает UpdateKeyIfNeeded(PayloadFromDisk)
1437 Возвращает PayloadFromDisk
```

<a id="sym-1241108"></a>

## UE::Serialization::FEditorBulkData::LoadFromPackageTrailer

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1440 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromPackageTrailer() const
```

AST · строки 1440–1491

```
1442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::LoadFromPackageTrailer)
1444 Вызывает UE_LOGF(LogSerialization, Verbose, "Attempting to load a payload via the package trailer from file '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1449 Объявляет — TUniquePtr<FArchive> BulkArchive;
1450 Если (!IsReferencingByPackagePath())
1452   Объявляет — FOpenPackageResult Result = IPackageResourceManager::Get().OpenReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header);
1453   Если (Result.Format == EPackageFormat::Binary)
1455     Записывает в BulkArchive значение MoveTemp(Result.Archive)
1458 Иначе
1464   Записывает в BulkArchive значение IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackagePath.GetPackageName())
1467 Если (!BulkArchive.IsValid())
1469   Вызывает LogPackageOpenFailureMessage(PackagePath, EPackageSegment::Header)
1470   Возвращает FCompressedBuffer()
1473 Вызывает BulkArchive->Seek(BulkArchive->TotalSize())
1475 Объявляет — FPackageTrailer Trailer;
1476 Если (Trailer.TryLoadBackwards(*BulkArchive))
1478   Объявляет — FCompressedBuffer CompressedPayload = Trailer.LoadLocalPayload(PayloadContentId, *BulkArchive);
1480   Вызывает UE_CLOGF(CompressedPayload.IsNull(), LogSerialization, Error, "Could not find the payload '%ls' in the package trailer of file '%ls'", *LexToString(PayloadContentId ), *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1484   Возвращает CompressedPayload
1486 Иначе
1488   Вызывает UE_LOGF(LogSerialization, Error, "Could not read the package trailer from file '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::Header))
1489   Возвращает FCompressedBuffer()
```

<a id="sym-1241109"></a>

## UE::Serialization::FEditorBulkData::LoadFromSidecarFileInternal

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1493 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromSidecarFileInternal(ErrorVerbosity Verbosity) const
```

AST · строки 1493–1521

```
1495 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::LoadFromSidecarFileInternal)
1497 Объявляет — FOpenPackageResult Result = IPackageResourceManager::Get().OpenReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::PayloadSidecar);
1498 Если (Result.Archive.IsValid() && Result.Format == EPackageFormat::Binary)
1500   Объявляет — FPackageTrailer Trailer;
1501   Если (!FPackageTrailer::TryLoadFromArchive(*Result.Archive, Trailer))
1503     Вызывает UE_CLOGF(Verbosity > ErrorVerbosity::None, LogSerialization, Error, "Unable to parse FPackageTrailer in '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar))
1504     Возвращает FCompressedBuffer()
1507   Объявляет — FCompressedBuffer CompressedPayload = Trailer.LoadLocalPayload(PayloadContentId, *Result.Archive);
1509   Вызывает UE_CLOGF(CompressedPayload.IsNull(), LogSerialization, Error, "Could not find the payload '%ls' in '%ls'", *LexToString(PayloadContentId), *PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar))
1513   Возвращает CompressedPayload
1515 Иначе
1515   Если (Verbosity > ErrorVerbosity::None)
1517     Вызывает LogPackageOpenFailureMessage(PackagePath, EPackageSegment::PayloadSidecar)
1520 Возвращает FCompressedBuffer()
```

<a id="sym-1241110"></a>

## UE::Serialization::FEditorBulkData::LoadFromSidecarFile

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1523 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::LoadFromSidecarFile() const
```

AST · строки 1523–1559

```
1525 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::LoadFromSidecarFile)
1527 Вызывает UE_LOGF(LogSerialization, Verbose, "Attempting to load payload from the sidecar file: '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar))
1530 Если (CVarShouldAllowSidecarSyncing.GetValueOnAnyThread())
1532   Объявляет — FCompressedBuffer PayloadFromDisk = LoadFromSidecarFileInternal(ErrorVerbosity::None);
1533   Если (PayloadFromDisk.IsNull())
1535     Вызывает UE_LOGF(LogSerialization, Verbose, "Initial load from sidecar failed, attempting to sync the file: '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar))
1538     Если (UE::Virtualization::Experimental::IVirtualizationSourceControlUtilities* SourceControlInterface = GetSourceControlInterface())
1541       Если (SourceControlInterface->SyncPayloadSidecarFile(PackagePath))
1543         Записывает в PayloadFromDisk значение LoadFromSidecarFileInternal(ErrorVerbosity::All)
1546     Иначе
1548       Вызывает UE_LOGF(LogSerialization, Error, "Failed to find IVirtualizationSourceControlUtilities, unable to try and sync: '%ls'", *PackagePath.GetLocalFullPath(EPackageSegment::PayloadSidecar))
1553   Возвращает PayloadFromDisk
1555 Иначе
1557   Возвращает LoadFromSidecarFileInternal(ErrorVerbosity::All)
```

<a id="sym-1241111"></a>

## UE::Serialization::FEditorBulkData::SerializeData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1561 · function

```
bool UE::Serialization::FEditorBulkData::SerializeData(FArchive & Ar,FCompressedBuffer & InPayload,const EFlags PayloadFlags) const
```

AST · строки 1561–1607

```
1563 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::SerializeData)
1565 Если (Ar.IsSaving())
1567   Операция — Ar << InPayload
1568   Возвращает true
1570 Иначе
1570   Если (Ar.IsLoading() && !IsReferencingOldBulkData(PayloadFlags))
1572     Операция — Ar << InPayload
1573     Возвращает InPayload.IsNull()
1575   Иначе
1575     Если (Ar.IsLoading())
1578       Объявляет — const int64 Size = GetPayloadSize();
1580       Объявляет — FUniqueBuffer LoadPayload;
1581       Если (EnumHasAnyFlags(PayloadFlags, EFlags::LegacyFileIsCompressed))
1583         Записывает в LoadPayload значение FUniqueBuffer::Alloc(Size)
1584         Вызывает Ar.SerializeCompressed(LoadPayload.GetData(), Size, NAME_Zlib, COMPRESS_NoFlags, false)
1586       Иначе
1586         Если (const int64 SpaceRemaining = Ar.TotalSize() - Ar.Tell(); SpaceRemaining >= Size)
1588           Записывает в LoadPayload значение FUniqueBuffer::Alloc(Size)
1589           Вызывает Ar.Serialize(LoadPayload.GetData(), Size)
1591         Иначе
1593           Вызывает Ar.SetError()
1594           Вызывает UE_LOGF(LogSerialization, Error, "Not enough data remaining in archive (%ls) to load the payload. Bytes required: %lld vs bytes remaining %lld", *Ar.GetArchiveName(), Size, SpaceRemaining)
1596           Возвращает false
1599       Записывает в InPayload значение FCompressedBuffer::Compress(LoadPayload.MoveToShared(), ECompressedBufferCompressor::NotSet, ECompressedBufferCompressionLevel::None)
1601       Возвращает true
1603     Иначе
1605       Возвращает false
```

<a id="sym-1241112"></a>

## UE::Serialization::FEditorBulkData::PushData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1609 · function

```
void UE::Serialization::FEditorBulkData::PushData(const FPackagePath & InPackagePath)
```

AST · строки 1609–1649

```
1611 Вызывает checkf(IsDataVirtualized() == false || Payload.IsNull(), TEXT("Cannot have a valid payload in memory if the payload is virtualized!"))
1617 Объявляет — UE::Virtualization::IVirtualizationSystem& VirtualizationSystem = UE::Virtualization::IVirtualizationSystem::Get();
1618 Если (!IsDataVirtualized() && GetPayloadSize() > 0 && VirtualizationSystem.IsEnabled())
1620   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::PushData)
1627   Вызывает UpdateKeyIfNeeded()
1628   Объявляет — FCompressedBuffer PayloadToPush = GetDataInternal();
1631   Вызывает RecompressForSerialization(PayloadToPush, Flags)
1634   Если (VirtualizationSystem.PushData(PayloadContentId, PayloadToPush, InPackagePath.GetPackageName(), UE::Virtualization::EStorageType::Cache))
1636     Вызывает EnumAddFlags(Flags, EFlags::IsVirtualized)
1637     Вызывает EnumRemoveFlags(Flags, EFlags::ReferencesLegacyFile | EFlags::ReferencesWorkspaceDomain | EFlags::LegacyFileIsCompressed)
1638     Вызывает check(!EnumHasAnyFlags(Flags, EFlags::LegacyKeyWasGuidDerived))
1642     Вызывает PackagePath.Empty()
1643     Записывает в OffsetInFile значение INDEX_NONE
1646     Вызывает UpdateRegistrationData(nullptr, TEXT("PushData"), false /* bAllowUpdateId */)
```

<a id="sym-1241113"></a>

## UE::Serialization::FEditorBulkData::PullData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1651 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::PullData() const
```

AST с фрагментами · строки 1651–1693

```
1653 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::PullData)
1657 Объявляет — auto PostFixStatus = [](EFlags InFlags) { if (ShouldLogCookedStatus()) { return EnumHasAnyFlags(InFlags, EFlags::IsCooked) ? TEXT(" [Cooked]") : TEXT(" [Uncooked]"); } else { return TEXT(""); } };
1669 Объявляет — UE::Virtualization::IVirtualizationSystem& System = UE::Virtualization::IVirtualizationSystem::Get();
1670 Если (System.IsEnabled())
1672   Объявляет — FCompressedBuffer PulledPayload = UE::Virtualization::IVirtualizationSystem::Get().PullData(PayloadContentId);
1674   Вызывает checkf(!PulledPayload || PayloadSize == PulledPayload.GetRawSize(), TEXT("Mismatch between serialized length (%" INT64_FMT ") and virtualized data length (%" UINT64_FMT ")"), PayloadSize, PulledPayload.GetRawSize())
1679   Вызывает UE_CLOGF(PulledPayload.IsNull(), LogSerialization, Error, "Failed to pull payload '%ls'%ls", *LexToString(PayloadContentId), PostFixStatus(Flags))
1683   Возвращает PulledPayload
1685 Иначе
1687   Вызывает UE_LOGF(LogSerialization, Error, "Failed to pull payload '%ls' as the virtualization system is disabled%ls", *LexToString(PayloadContentId), PostFixStatus(Flags))
1691   Возвращает FCompressedBuffer()
```

<a id="sym-1241114"></a>

## UE::Serialization::FEditorBulkData::PullData::__anonb7dad7330102

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1658 · function

```
UE::Serialization::FEditorBulkData::PullData::__anonb7dad7330102(EFlags InFlags)
```

Лямбда AST · строки 1658–1667

```
1657 Захват лямбды — []
1659 Если (ShouldLogCookedStatus())
1661   Возвращает EnumHasAnyFlags(InFlags, EFlags::IsCooked) ? TEXT(" [Cooked]") : TEXT(" [Uncooked]")
1663 Иначе
1665   Возвращает TEXT("")
```

<a id="sym-1241115"></a>

## UE::Serialization::FEditorBulkData::CanUnloadData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1695 · function

```
bool UE::Serialization::FEditorBulkData::CanUnloadData() const
```

AST · строки 1695–1702

```
1701 Возвращает IsDataVirtualized() || CanLoadDataFromDisk()
```

<a id="sym-1241116"></a>

## UE::Serialization::FEditorBulkData::CanLoadDataFromDisk

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1704 · function

```
bool UE::Serialization::FEditorBulkData::CanLoadDataFromDisk() const
```

AST · строки 1704–1707

```
1706 Возвращает !PackagePath.IsEmpty() && !EnumHasAnyFlags(Flags, EFlags::WasDetached)
```

<a id="sym-1241117"></a>

## UE::Serialization::FEditorBulkData::IsMemoryOnlyPayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1709 · function

```
bool UE::Serialization::FEditorBulkData::IsMemoryOnlyPayload() const
```

AST · строки 1709–1713

```
1711 Объявляет — UE::TUniqueLock _(Mutex);
1712 Возвращает !Payload.IsNull() && !IsDataVirtualized() && PackagePath.IsEmpty()
```

<a id="sym-1241118"></a>

## UE::Serialization::FEditorBulkData::Reset

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1715 · function

```
void UE::Serialization::FEditorBulkData::Reset()
```

AST · строки 1715–1736

```
1717 Объявляет — UE::TUniqueLock _(Mutex);
1720 Вызывает Unregister()
1722 Если (HasAttachedArchive())
1724   Вызывает AttachedAr->DetachBulkData(this, false)
1725   Записывает в AttachedAr значение nullptr
1728 Вызывает PayloadContentId.Reset()
1729 Вызывает Payload.Reset()
1730 Записывает в PayloadSize значение 0
1731 Записывает в OffsetInFile значение INDEX_NONE
1732 Вызывает PackagePath.Empty()
1733 Записывает в Flags значение EFlags::None
1735 Вызывает CompressionSettings.Reset()
```

<a id="sym-1241119"></a>

## UE::Serialization::FEditorBulkData::UnloadData

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1738 · function

```
void UE::Serialization::FEditorBulkData::UnloadData()
```

AST · строки 1738–1755

```
1740 Объявляет — UE::TUniqueLock _(Mutex);
1751 Если ( ! Payload.IsNull() && CanUnloadData())
1753   Вызывает Payload.Reset()
```

<a id="sym-1241120"></a>

## UE::Serialization::FEditorBulkData::DetachFromDisk

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1757 · function

```
void UE::Serialization::FEditorBulkData::DetachFromDisk(FArchive * Ar,bool bEnsurePayloadIsLoaded)
```

AST · строки 1757–1803

```
1759 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::DetachFromDisk)
1761 Объявляет — UE::TUniqueLock _(Mutex);
1763 Вызывает check(Ar != nullptr)
1764 Вызывает check(Ar == AttachedAr || HasAttachedArchive() == false || AttachedAr->IsProxyOf(Ar))
1773 Если (!IsDataVirtualized() && !PackagePath.IsEmpty())
1775   Если (Payload.IsNull() && bEnsurePayloadIsLoaded)
1777     Объявляет — FCompressedBuffer CompressedPayload = GetDataInternal();
1778     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DecompressPayload)
1779     Записывает в Payload значение CompressedPayload.Decompress()
1782   Записывает в OffsetInFile значение INDEX_NONE
1784   Если (EnumHasAnyFlags(Flags, EFlags::HasRegistered))
1786     Если (bEnsurePayloadIsLoaded)
1789       Вызывает UpdateRegistrationData(nullptr, TEXT("DetachFromDisk"), false /* bAllowUpdateId */)
1791     Иначе
1795       Вызывает OnExitMemory()
1800 Записывает в AttachedAr значение nullptr
1802 Вызывает EnumAddFlags(Flags, EFlags::WasDetached)
```

<a id="sym-1241121"></a>

## UE::Serialization::FEditorBulkData::GetIdentifier

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1805 · function

```
FGuid UE::Serialization::FEditorBulkData::GetIdentifier() const
```

AST · строки 1805–1811

```
1807 Объявляет — UE::TUniqueLock _(Mutex);
1809 Вызывает checkf(GetPayloadSize() == 0 || BulkDataId.IsValid(), TEXT("If bulkdata has a valid payload then it should have a valid BulkDataId"))
1810 Возвращает BulkDataId
```

<a id="sym-1241122"></a>

## UE::Serialization::FEditorBulkData::GetPayloadId

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1813 · function

```
const FIoHash & UE::Serialization::FEditorBulkData::GetPayloadId() const
```

Границы Ctags · строки 1813–1818

```
1815 Объявляет — UE::TUniqueLock _(Mutex);
1817 Возвращает PayloadContentId
```

<a id="sym-1241123"></a>

## UE::Serialization::FEditorBulkData::SerializeToLegacyPath

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1820 · function

```
void UE::Serialization::FEditorBulkData::SerializeToLegacyPath(FLinkerSave & LinkerSave,FCompressedBuffer PayloadToSerialize,EFlags UpdatedFlags,UObject * Owner)
```

AST · строки 1820–1889

```
1822 Объявляет — const int64 OffsetPos = LinkerSave.Tell();
1825 Объявляет — int64 PlaceholderValue = INDEX_NONE;
1826 Операция — LinkerSave << PlaceholderValue
1829 Объявляет — auto SerializePayload = [this, OffsetPos, PayloadToSerialize, UpdatedFlags, Owner](FLinkerSave& LinkerSave, FArchive& ExportsArchive, FArchive& DataArchive, int64 DataStartOffset) mutable { checkf(ExportsArchive.IsCooking() == false, TEXT("FEditorBulkData payload should not be written during a cook")); SerializeData(DataArchive, PayloadToSerialize, UpdatedFlags); UpdateArchiveData(ExportsArchive, OffsetPos, DataStartOffset); // If we are saving the package to disk (we have access to FLinkerSave and its filepath is valid) // then we should register a callback to be received once the package has actually been saved to // disk so that we can update the object's members to be redirected to the saved file.
		if (!LinkerSave.GetFilename().IsEmpty())
		{
			// At some point saving to the sidecar file will be mutually exclusive with saving to the asset file, at that point
			// we can split these code paths entirely for clarity. (might need to update ::BuildFlagsForSerialization at that point too!)
			if (ShouldSaveToPackageSidecar())
			{
				FLinkerSave::FSidecarStorageInfo& SidecarData = LinkerSave.SidecarDataToAppend.AddZeroed_GetRef();
				SidecarData.Identifier = PayloadContentId;
				SidecarData.Payload = PayloadToSerialize;
			}

			auto OnSavePackage = [this, DataStartOffset, UpdatedFlags, Owner](const FPackagePath& InPackagePath, FObjectPostSaveContext ObjectSaveContext)
			{
				if (!ObjectSaveContext.IsUpdatingLoadedPath())
				{
					return;
				}

				// Mark the bulkdata as detached so that we don't try to load the payload from the newly saved package // or unload the current payload as under the existing system it is not safe to load from a package // that we are not attached to. EnumAddFlags(this->Flags, EFlags::WasDetached); this->PackagePath = InPackagePath; check(!this->PackagePath.IsEmpty()); // LinkerSave guarantees a valid PackagePath if we're updating loaded path this->OffsetInFile = DataStartOffset; this->Flags = (this->Flags & TransientFlags) | (UpdatedFlags & ~TransientFlags); if (CanUnloadData()) { this->CompressionSettings.Reset(); this->Payload.Reset(); } // Update our information in the registry UpdateRegistrationData(Owner, TEXT("SerializeToLegacyPath"), false /* bAllowUpdateId */); }; LinkerSave.PostSaveCallbacks.Add(MoveTemp(OnSavePackage)); } };
1882 Объявляет — auto AdditionalDataCallback = [SerializePayload = MoveTemp(SerializePayload)](FLinkerSave& ExportsArchive, FArchive& DataArchive, int64 DataStartOffset) mutable { SerializePayload(ExportsArchive, ExportsArchive, DataArchive, DataStartOffset); };
1887 Вызывает LinkerSave.AdditionalDataToAppend.Add(MoveTemp(AdditionalDataCallback))
```

<a id="sym-1241124"></a>

## UE::Serialization::FEditorBulkData::SerializeToLegacyPath::__anonb7dad7330202

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1830 · function

```
UE::Serialization::FEditorBulkData::SerializeToLegacyPath::__anonb7dad7330202(FLinkerSave& LinkerSave, FArchive& ExportsArchive, FArchive& DataArchive, int64 DataStartOffset)
```

Лямбда AST · строки 1830–1880

```
1829 Захват лямбды — [this, OffsetPos, PayloadToSerialize, UpdatedFlags, Owner]
1831 Вызывает checkf(ExportsArchive.IsCooking() == false, TEXT("FEditorBulkData payload should not be written during a cook"))
1833 Вызывает SerializeData(DataArchive, PayloadToSerialize, UpdatedFlags)
1835 Вызывает UpdateArchiveData(ExportsArchive, OffsetPos, DataStartOffset)
1840 Если (!LinkerSave.GetFilename().IsEmpty())
1844   Если (ShouldSaveToPackageSidecar())
1846     Объявляет — FLinkerSave::FSidecarStorageInfo& SidecarData = LinkerSave.SidecarDataToAppend.AddZeroed_GetRef();
1847     Записывает в SidecarData.Identifier значение PayloadContentId
1848     Записывает в SidecarData.Payload значение PayloadToSerialize
1851   Объявляет — auto OnSavePackage = [this, DataStartOffset, UpdatedFlags, Owner](const FPackagePath& InPackagePath, FObjectPostSaveContext ObjectSaveContext) { if (!ObjectSaveContext.IsUpdatingLoadedPath()) { return; } // Mark the bulkdata as detached so that we don't try to load the payload from the newly saved package
				// or unload the current payload as under the existing system it is not safe to load from a package
				// that we are not attached to.
				EnumAddFlags(this->Flags, EFlags::WasDetached);

				this->PackagePath = InPackagePath;
				check(!this->PackagePath.IsEmpty()); // LinkerSave guarantees a valid PackagePath if we're updating loaded path this->OffsetInFile = DataStartOffset; this->Flags = (this->Flags & TransientFlags) | (UpdatedFlags & ~TransientFlags); if (CanUnloadData()) { this->CompressionSettings.Reset(); this->Payload.Reset(); } // Update our information in the registry UpdateRegistrationData(Owner, TEXT("SerializeToLegacyPath"), false /* bAllowUpdateId */); };
1878   Вызывает LinkerSave.PostSaveCallbacks.Add(MoveTemp(OnSavePackage))
```

<a id="sym-1241125"></a>

## UE::Serialization::FEditorBulkData::SerializeToLegacyPath::__anonb7dad7330202::__anonb7dad7330302

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1852 · function

```
UE::Serialization::FEditorBulkData::SerializeToLegacyPath::__anonb7dad7330202::__anonb7dad7330302(const FPackagePath& InPackagePath, FObjectPostSaveContext ObjectSaveContext)
```

Лямбда AST · строки 1852–1876

```
1851 Захват лямбды — [this, DataStartOffset, UpdatedFlags, Owner]
1853 Если (!ObjectSaveContext.IsUpdatingLoadedPath())
1855   Завершает вызов без значения
1861 Вызывает EnumAddFlags(this->Flags, EFlags::WasDetached)
1863 Записывает в this->PackagePath значение InPackagePath
1864 Вызывает check(!this->PackagePath.IsEmpty())
1865 Записывает в this->OffsetInFile значение DataStartOffset
1866 Записывает в this->Flags значение (this->Flags & TransientFlags) | (UpdatedFlags & ~TransientFlags)
1868 Если (CanUnloadData())
1870   Вызывает this->CompressionSettings.Reset()
1871   Вызывает this->Payload.Reset()
1875 Вызывает UpdateRegistrationData(Owner, TEXT("SerializeToLegacyPath"), false /* bAllowUpdateId */)
```

<a id="sym-1241126"></a>

## UE::Serialization::FEditorBulkData::SerializeToLegacyPath::__anonb7dad7330402

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1883 · function

```
UE::Serialization::FEditorBulkData::SerializeToLegacyPath::__anonb7dad7330402(FLinkerSave& ExportsArchive, FArchive& DataArchive, int64 DataStartOffset)
```

Лямбда AST · строки 1883–1885

```
1882 Захват лямбды — [SerializePayload = MoveTemp(SerializePayload)]
1884 Вызывает SerializePayload(ExportsArchive, ExportsArchive, DataArchive, DataStartOffset)
```

<a id="sym-1241127"></a>

## UE::Serialization::FEditorBulkData::SerializeToPackageTrailer

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1891 · function

```
void UE::Serialization::FEditorBulkData::SerializeToPackageTrailer(FLinkerSave & LinkerSave,FCompressedBuffer PayloadToSerialize,EFlags UpdatedFlags,UObject * Owner)
```

AST · строки 1891–1959

```
1893 Объявляет — auto OnPayloadWritten = [this, UpdatedFlags, Owner](FLinkerSave& LinkerSave, const FPackageTrailer& Trailer) mutable { checkf(LinkerSave.IsCooking() == false, TEXT("FEditorBulkData payload should not be written to a package trailer during a cook")); int64 PayloadOffset = Trailer.FindPayloadOffsetInFile(PayloadContentId); // If we are saving the package to disk (we have access to FLinkerSave and its filepath is valid) // then we should register a callback to be received once the package has actually been saved to // disk so that we can update the object's members to be redirected to the saved file.
		if (!LinkerSave.GetFilename().IsEmpty())
		{
			auto OnSavePackage = [this, PayloadOffset, UpdatedFlags, Owner](const FPackagePath& InPackagePath, FObjectPostSaveContext ObjectSaveContext)
			{
				if (!ObjectSaveContext.IsUpdatingLoadedPath())
				{
					return;
				}

				this->OffsetInFile = PayloadOffset;
				this->Flags = (this->Flags & TransientFlags) | (UpdatedFlags & ~TransientFlags);

				// If the payload is valid we might want to fix up the package path or virtualization flags now
				// that the package has saved.
				if (!this->PayloadContentId.IsZero())
				{
					if (PayloadOffset != INDEX_NONE)
					{
						// Mark the bulkdata as detached so that we don't try to load the payload from the newly saved package // or unload the current payload as under the existing system it is not safe to load from a package // that we are not attached to. EnumAddFlags(this->Flags, EFlags::WasDetached); this->PackagePath = InPackagePath; check(!this->PackagePath.IsEmpty()); // LinkerSave guarantees a valid PackagePath if we're updating loaded path } else { // If the payload offset we are given is INDEX_NONE it means that the payload was discarded as there was an identical // virtualized entry and the virtualized version takes priority. Since we know that the payload is in the // virtualization system at this point we can set the virtualization flag allowing us to unload any existing payload // in memory to help reduce bloat. EnumAddFlags(this->Flags, EFlags::IsVirtualized); } } if (CanUnloadData()) { this->CompressionSettings.Reset(); this->Payload.Reset(); } // Update our information in the registry UpdateRegistrationData(Owner, TEXT("SerializeToPackageTrailer"), false /* bAllowUpdateId */); }; LinkerSave.PostSaveCallbacks.Add(MoveTemp(OnSavePackage)); } };
1952 Объявляет — UE::Virtualization::EPayloadFilterReason PayloadFilter = UE::Virtualization::EPayloadFilterReason::None;
1953 Если (UE::Virtualization::IVirtualizationSystem::IsInitialized())
1955   Записывает в PayloadFilter значение UE::Virtualization::IVirtualizationSystem::Get().FilterPayload(Owner)
1958 Вызывает LinkerSave.PackageTrailerBuilder->AddPayload(PayloadContentId, MoveTemp(PayloadToSerialize), PayloadFilter, MoveTemp(OnPayloadWritten))
```

<a id="sym-1241128"></a>

## UE::Serialization::FEditorBulkData::SerializeToPackageTrailer::__anonb7dad7330502

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1894 · function

```
UE::Serialization::FEditorBulkData::SerializeToPackageTrailer::__anonb7dad7330502(FLinkerSave& LinkerSave, const FPackageTrailer& Trailer)
```

Лямбда AST · строки 1894–1950

```
1893 Захват лямбды — [this, UpdatedFlags, Owner]
1895 Вызывает checkf(LinkerSave.IsCooking() == false, TEXT("FEditorBulkData payload should not be written to a package trailer during a cook"))
1897 Объявляет — int64 PayloadOffset = Trailer.FindPayloadOffsetInFile(PayloadContentId);
1902 Если (!LinkerSave.GetFilename().IsEmpty())
1904   Объявляет — auto OnSavePackage = [this, PayloadOffset, UpdatedFlags, Owner](const FPackagePath& InPackagePath, FObjectPostSaveContext ObjectSaveContext) { if (!ObjectSaveContext.IsUpdatingLoadedPath()) { return; } this->OffsetInFile = PayloadOffset; this->Flags = (this->Flags & TransientFlags) | (UpdatedFlags & ~TransientFlags); // If the payload is valid we might want to fix up the package path or virtualization flags now // that the package has saved. if (!this->PayloadContentId.IsZero()) { if (PayloadOffset != INDEX_NONE) { // Mark the bulkdata as detached so that we don't try to load the payload from the newly saved package
						// or unload the current payload as under the existing system it is not safe to load from a package
						// that we are not attached to.
						EnumAddFlags(this->Flags, EFlags::WasDetached);

						this->PackagePath = InPackagePath;
						check(!this->PackagePath.IsEmpty()); // LinkerSave guarantees a valid PackagePath if we're updating loaded path } else { // If the payload offset we are given is INDEX_NONE it means that the payload was discarded as there was an identical // virtualized entry and the virtualized version takes priority. Since we know that the payload is in the // virtualization system at this point we can set the virtualization flag allowing us to unload any existing payload // in memory to help reduce bloat. EnumAddFlags(this->Flags, EFlags::IsVirtualized); } } if (CanUnloadData()) { this->CompressionSettings.Reset(); this->Payload.Reset(); } // Update our information in the registry UpdateRegistrationData(Owner, TEXT("SerializeToPackageTrailer"), false /* bAllowUpdateId */); };
1948   Вызывает LinkerSave.PostSaveCallbacks.Add(MoveTemp(OnSavePackage))
```

<a id="sym-1241129"></a>

## UE::Serialization::FEditorBulkData::SerializeToPackageTrailer::__anonb7dad7330502::__anonb7dad7330602

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1905 · function

```
UE::Serialization::FEditorBulkData::SerializeToPackageTrailer::__anonb7dad7330502::__anonb7dad7330602(const FPackagePath& InPackagePath, FObjectPostSaveContext ObjectSaveContext)
```

Лямбда AST · строки 1905–1946

```
1904 Захват лямбды — [this, PayloadOffset, UpdatedFlags, Owner]
1906 Если (!ObjectSaveContext.IsUpdatingLoadedPath())
1908   Завершает вызов без значения
1911 Записывает в this->OffsetInFile значение PayloadOffset
1912 Записывает в this->Flags значение (this->Flags & TransientFlags) | (UpdatedFlags & ~TransientFlags)
1916 Если (!this->PayloadContentId.IsZero())
1918   Если (PayloadOffset != INDEX_NONE)
1923     Вызывает EnumAddFlags(this->Flags, EFlags::WasDetached)
1925     Записывает в this->PackagePath значение InPackagePath
1926     Вызывает check(!this->PackagePath.IsEmpty())
1928   Иначе
1934     Вызывает EnumAddFlags(this->Flags, EFlags::IsVirtualized)
1938 Если (CanUnloadData())
1940   Вызывает this->CompressionSettings.Reset()
1941   Вызывает this->Payload.Reset()
1945 Вызывает UpdateRegistrationData(Owner, TEXT("SerializeToPackageTrailer"), false /* bAllowUpdateId */)
```

<a id="sym-1241130"></a>

## UE::Serialization::FEditorBulkData::UpdatePayloadImpl

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 1961 · function

```
void UE::Serialization::FEditorBulkData::UpdatePayloadImpl(FSharedBuffer && InPayload,const FIoHash & InPayloadID,UObject * Owner)
```

AST · строки 1961–2004

```
1963 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::UpdatePayloadImpl)
1965 Объявляет — UE::TUniqueLock _(Mutex);
1969 Вызывает Unregister()
1970 Если (HasAttachedArchive())
1972   Вызывает AttachedAr->DetachBulkData(this, false)
1973   Записывает в AttachedAr значение nullptr
1978 Если (InPayload.GetSize() > 0)
1980   Записывает в Payload значение MoveTemp(InPayload).MakeOwned()
1982 Иначе
1984   Вызывает Payload.Reset()
1987 Записывает в PayloadSize значение (int64)Payload.GetSize()
1988 Записывает в PayloadContentId значение InPayloadID
1990 Вызывает EnumRemoveFlags(Flags, EFlags::IsVirtualized | EFlags::ReferencesLegacyFile | EFlags::ReferencesWorkspaceDomain | EFlags::LegacyFileIsCompressed | EFlags::LegacyKeyWasGuidDerived)
1996 Вызывает PackagePath.Empty()
1997 Записывает в OffsetInFile значение INDEX_NONE
1999 Если (PayloadSize > 0 && !BulkDataId.IsValid())
2001   Записывает в BulkDataId значение FGuid::NewGuid()
2003 Вызывает UpdateRegistrationData(Owner, TEXT("UpdatePayloadImpl"), false /* bAllowUpdateId */)
```

<a id="sym-1241131"></a>

## UE::Serialization::FEditorBulkData::GetDataInternal

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2006 · function

```
FCompressedBuffer UE::Serialization::FEditorBulkData::GetDataInternal() const
```

AST · строки 2006–2049

```
2008 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::GetDataInternal)
2011 Если (GetPayloadSize() == 0)
2013   Возвращает FCompressedBuffer()
2017 Если (Payload)
2021   Возвращает FCompressedBuffer::Compress(Payload, ECompressedBufferCompressor::NotSet, ECompressedBufferCompressionLevel::None)
2024 Если (IsDataVirtualized())
2026   Объявляет — FCompressedBuffer CompressedPayload = PullData();
2028   Вызывает checkf(Payload.IsNull(), TEXT("Pulling data somehow assigned it to the bulk data object!"))
2030   Вызывает UE_CLOGF(!IsDataValid(*this, CompressedPayload), LogSerialization, UE_CORRUPTED_DATA_SEVERITY, "Virtualized payload '%ls' is corrupt! Check the backend storage.", *LexToString(PayloadContentId))
2032   Вызывает TRACE_COUNTER_ADD(EditorBulkData_PayloadDataPulled, (int64)CompressedPayload.GetCompressedSize())
2033   Возвращает CompressedPayload
2035 Иначе
2037   Объявляет — FCompressedBuffer CompressedPayload = LoadFromDisk();
2039   Вызывает check(Payload.IsNull())
2041   Вызывает UE_CLOGF(CompressedPayload.IsNull(), LogSerialization, Error, "Failed to load payload '%ls", *LexToString(PayloadContentId))
2042   Вызывает UE_CLOGF(!IsDataValid(*this, CompressedPayload), LogSerialization, UE_CORRUPTED_DATA_SEVERITY, "Payload '%ls' loaded from package '%ls' is corrupt! Check the package file on disk.", *LexToString(PayloadContentId), *PackagePath.GetDebugName())
2046   Вызывает TRACE_COUNTER_ADD(EditorBulkData_PayloadDataLoaded, (int64)CompressedPayload.GetCompressedSize())
2047   Возвращает CompressedPayload
```

<a id="sym-1241132"></a>

## UE::Serialization::FEditorBulkData::IsPayloadLoaded

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2051 · function

```
bool UE::Serialization::FEditorBulkData::IsPayloadLoaded() const
```

AST · строки 2051–2058

```
2053 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::IsPayloadLoaded)
2056 Объявляет — UE::TUniqueLock _(Mutex);
2057 Возвращает !Payload.IsNull()
```

<a id="sym-1241133"></a>

## UE::Serialization::FEditorBulkData::DoesPayloadNeedLoading

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2060 · function

```
bool UE::Serialization::FEditorBulkData::DoesPayloadNeedLoading() const
```

AST · строки 2060–2068

```
2062 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::DoesPayloadNeedLoading)
2066 Объявляет — UE::TUniqueLock _(Mutex);
2067 Возвращает Payload.IsNull() && PayloadSize > 0
```

<a id="sym-1241134"></a>

## UE::Serialization::FEditorBulkData::GetPayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2070 · function

```
TFuture<FSharedBuffer> UE::Serialization::FEditorBulkData::GetPayload() const
```

AST · строки 2070–2105

```
2072 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::GetPayload)
2076 Объявляет — UE::TUniqueLock _(Mutex);
2078 Объявляет — TPromise<FSharedBuffer> Promise;
2080 Если (GetPayloadSize() == 0)
2083   Вызывает Promise.SetValue(FSharedBuffer())
2085 Иначе
2085   Если (Payload)
2088     Вызывает Promise.SetValue(Payload)
2090   Иначе
2092     Объявляет — FCompressedBuffer CompressedPayload = GetDataInternal();
2094     Объявляет — FSharedBuffer DecompressedPayload = CompressedPayload.Decompress();
2101     Вызывает Promise.SetValue(DecompressedPayload)
2104 Возвращает Promise.GetFuture()
```

<a id="sym-1241135"></a>

## UE::Serialization::FEditorBulkData::GetCompressedPayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2107 · function

```
TFuture<FCompressedBuffer> UE::Serialization::FEditorBulkData::GetCompressedPayload() const
```

AST · строки 2107–2119

```
2109 Объявляет — UE::TUniqueLock _(Mutex);
2111 Объявляет — TPromise<FCompressedBuffer> Promise;
2113 Объявляет — FCompressedBuffer CompressedPayload = GetDataInternal();
2116 Вызывает Promise.SetValue(MoveTemp(CompressedPayload))
2118 Возвращает Promise.GetFuture()
```

<a id="sym-1241136"></a>

## UE::Serialization::FEditorBulkData::UpdatePayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2121 · function

```
void UE::Serialization::FEditorBulkData::UpdatePayload(FSharedBuffer InPayload,UObject * Owner)
```

AST · строки 2121–2127

```
2123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::UpdatePayload (FSharedBuffer))
2124 Объявляет — FIoHash NewPayloadId = HashPayload(InPayload);
2126 Вызывает UpdatePayloadImpl(MoveTemp(InPayload), NewPayloadId, Owner)
```

<a id="sym-1241137"></a>

## UE::Serialization::FEditorBulkData::UpdatePayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2129 · function

```
void UE::Serialization::FEditorBulkData::UpdatePayload(FCompressedBuffer InPayload,UObject * Owner)
```

AST · строки 2129–2137

```
2131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEditorBulkData::UpdatePayload(FCompressedBuffer))
2133 Объявляет — FIoHash NewPayloadId = InPayload.GetRawSize() > 0 ? InPayload.GetRawHash() : FIoHash();
2134 Объявляет — FSharedBuffer NewPayload = InPayload.DecompressToComposite().ToShared();
2136 Вызывает UpdatePayloadImpl(MoveTemp(NewPayload), NewPayloadId, Owner)
```

<a id="sym-1241138"></a>

## UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2139 · function

```
UE::Serialization::FEditorBulkData::FSharedBufferWithID::FSharedBufferWithID(FSharedBuffer InPayload)
```

Границы Ctags · строки 2139–2143

```
2142 Пустое тело функции.
```

<a id="sym-1241139"></a>

## UE::Serialization::FEditorBulkData::UpdatePayload

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2145 · function

```
void UE::Serialization::FEditorBulkData::UpdatePayload(FSharedBufferWithID InPayload,UObject * Owner)
```

AST · строки 2145–2148

```
2147 Вызывает UpdatePayloadImpl(MoveTemp(InPayload.Payload), InPayload.PayloadId, Owner)
```

<a id="sym-1241140"></a>

## UE::Serialization::FEditorBulkData::SetCompressionOptions

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2150 · function

```
void UE::Serialization::FEditorBulkData::SetCompressionOptions(ECompressionOptions Option)
```

AST · строки 2150–2174

```
2152 Объявляет — UE::TUniqueLock _(Mutex);
2154 Выбор ветви — switch (Option)
2156   Ветка ECompressionOptions::Disabled
2157     Вызывает CompressionSettings.SetToDisabled()
2158     Выходит из ближайшего цикла или switch — break;
2159   Ветка ECompressionOptions::Default
2160     Вызывает CompressionSettings.Reset()
2161     Выходит из ближайшего цикла или switch — break;
2162   Ветка default
2163     Вызывает checkNoEntry()
2166 Если (CompressionSettings.GetCompressionLevel() == ECompressedBufferCompressionLevel::None)
2168   Вызывает EnumAddFlags(Flags, EFlags::DisablePayloadCompression)
2170 Иначе
2172   Вызывает EnumRemoveFlags(Flags, EFlags::DisablePayloadCompression)
```

<a id="sym-1241141"></a>

## UE::Serialization::FEditorBulkData::SetCompressionOptions

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2176 · function

```
void UE::Serialization::FEditorBulkData::SetCompressionOptions(ECompressedBufferCompressor Compressor,ECompressedBufferCompressionLevel CompressionLevel)
```

AST · строки 2176–2190

```
2178 Объявляет — UE::TUniqueLock _(Mutex);
2180 Вызывает CompressionSettings.Set(Compressor, CompressionLevel)
2182 Если (CompressionSettings.GetCompressionLevel() == ECompressedBufferCompressionLevel::None)
2184   Вызывает EnumAddFlags(Flags, EFlags::DisablePayloadCompression)
2186 Иначе
2188   Вызывает EnumRemoveFlags(Flags, EFlags::DisablePayloadCompression)
```

<a id="sym-1241142"></a>

## UE::Serialization::FEditorBulkData::GetBulkDataVersions

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2192 · function

```
void UE::Serialization::FEditorBulkData::GetBulkDataVersions(FArchive & InlineArchive,FPackageFileVersion & OutUEVersion,int32 & OutLicenseeUEVersion,FCustomVersionContainer & OutCustomVersions) const
```

AST · строки 2192–2223

```
2195 Объявляет — TUniquePtr<FArchive> ExternalArchive;
2198 Объявляет — UE::TUniqueLock _(Mutex);
2199 Если (EnumHasAnyFlags(Flags, EFlags::ReferencesWorkspaceDomain))
2202   Записывает в ExternalArchive значение IPackageResourceManager::Get().OpenReadExternalResource(EPackageExternalResource::WorkspaceDomainFile, PackagePath.GetPackageName())
2206 Если (ExternalArchive.IsValid())
2208   Объявляет — FPackageFileSummary PackageFileSummary;
2209   Операция — *ExternalArchive << PackageFileSummary
2210   Если (PackageFileSummary.Tag == PACKAGE_FILE_TAG && !ExternalArchive->IsError())
2212     Записывает в OutUEVersion значение PackageFileSummary.GetFileVersionUE()
2213     Записывает в OutLicenseeUEVersion значение PackageFileSummary.GetFileVersionLicenseeUE()
2214     Записывает в OutCustomVersions значение PackageFileSummary.GetCustomVersionContainer()
2216     Завершает вызов без значения
2220 Записывает в OutUEVersion значение InlineArchive.UEVer()
2221 Записывает в OutLicenseeUEVersion значение InlineArchive.LicenseeUEVer()
2222 Записывает в OutCustomVersions значение InlineArchive.GetCustomVersions()
```

<a id="sym-1241143"></a>

## UE::Serialization::FEditorBulkData::UpdatePayloadId

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2225 · function

```
void UE::Serialization::FEditorBulkData::UpdatePayloadId()
```

AST · строки 2225–2230

```
2227 Объявляет — UE::TUniqueLock _(Mutex);
2229 Вызывает UpdateKeyIfNeeded()
```

<a id="sym-1241144"></a>

## UE::Serialization::FEditorBulkData::LocationMatches

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2232 · function

```
bool UE::Serialization::FEditorBulkData::LocationMatches(const FEditorBulkData & Other) const
```

AST · строки 2232–2276

```
2234 Объявляет — UE::TMultiUniqueLock<FRecursiveMutex> _({ &Mutex, &Other.Mutex });
2236 Если (GetIdentifier() != Other.GetIdentifier())
2239   Возвращает false
2241 Если (GetPayloadSize() == 0 || Other.GetPayloadSize() == 0)
2244   Возвращает GetPayloadSize() == 0 && Other.GetPayloadSize() == 0
2246 Иначе
2246   Если (IsDataVirtualized() || Other.IsDataVirtualized())
2249     Возвращает IsDataVirtualized() && Other.IsDataVirtualized() && PayloadContentId == Other.PayloadContentId
2252   Иначе
2252     Если (!PackagePath.IsEmpty() || !Other.PackagePath.IsEmpty())
2254       Если (Other.PackagePath != PackagePath)
2256         Возвращает false
2258       Если ((HasPayloadSidecarFile() && CVarShouldLoadFromSidecar.GetValueOnAnyThread()) || CVarShouldLoadFromTrailer.GetValueOnAnyThread())
2263         Возвращает PayloadContentId == Other.PayloadContentId
2265       Иначе
2268         Возвращает OffsetInFile == Other.OffsetInFile
2271     Иначе
2274       Возвращает PayloadContentId == Other.PayloadContentId
```

<a id="sym-1241145"></a>

## UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2278 · function

```
void UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded()
```

AST · строки 2278–2302

```
2282 Если (EnumHasAnyFlags(Flags, EFlags::LegacyKeyWasGuidDerived))
2284   Вызывает checkf(IsDataVirtualized() == false, TEXT("Cannot have a virtualized payload if loaded from legacy BulkData"))
2288   Объявляет — FSharedBuffer LocalPayload = GetDataInternal().Decompress();
2290   Если (EnumHasAnyFlags(Flags, EFlags::LegacyKeyWasGuidDerived))
2292     Вызывает ensureMsgf(false, TEXT("EditorBulkData logic error: LegacyKeyWasGuidDerived was not removed by GetDataInternal; this is unexpected and a minor performance problem."))
2293     Вызывает UpdateKeyIfNeeded(FCompressedBuffer::Compress(LocalPayload, ECompressedBufferCompressor::NotSet, ECompressedBufferCompressionLevel::None))
2295     Вызывает check(!EnumHasAnyFlags(Flags, EFlags::LegacyKeyWasGuidDerived))
2300   Записывает в Payload значение LocalPayload
```

<a id="sym-1241146"></a>

## UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2304 · function

```
void UE::Serialization::FEditorBulkData::UpdateKeyIfNeeded(FCompressedBuffer CompressedPayload) const
```

AST · строки 2304–2320

```
2306 Если (EnumHasAnyFlags(Flags, EFlags::LegacyKeyWasGuidDerived))
2310   Записывает в const_cast<FEditorBulkData&>(*this).PayloadContentId значение CompressedPayload.GetRawHash()
2312   Вызывает EnumRemoveFlags(const_cast<FEditorBulkData&>(*this).Flags, EFlags::LegacyKeyWasGuidDerived)
2313   Ветка препроцессора — #if WITH_EDITOR
2314     Если (EnumHasAnyFlags(Flags, EFlags::HasRegistered))
2316       Вызывает IBulkDataRegistry::Get().UpdatePlaceholderPayloadId(*this)
```

<a id="sym-1241147"></a>

## UE::Serialization::FEditorBulkData::RecompressForSerialization

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2322 · function

```
void UE::Serialization::FEditorBulkData::RecompressForSerialization(FCompressedBuffer & InOutPayload,EFlags PayloadFlags) const
```

AST · строки 2322–2362

```
2324 Объявляет — Private::FCompressionSettings CurrentSettings(InOutPayload);
2325 Объявляет — Private::FCompressionSettings TargetSettings;
2327 Если (EnumHasAnyFlags(PayloadFlags, EFlags::DisablePayloadCompression))
2330   Вызывает TargetSettings.SetToDisabled()
2332 Иначе
2332   Если (CompressionSettings.IsSet())
2335     Записывает в TargetSettings значение CompressionSettings
2337   Иначе
2337     Если (!CurrentSettings.IsCompressed())
2341       Вызывает TargetSettings.SetToDefault()
2343     Иначе
2347       Записывает в TargetSettings значение CurrentSettings
2351 Если (TargetSettings != CurrentSettings)
2353   Объявляет — FCompositeBuffer DecompressedBuffer = InOutPayload.DecompressToComposite();
2358   Вызывает InOutPayload.Reset()
2360   Записывает в InOutPayload значение FCompressedBuffer::Compress(DecompressedBuffer, TargetSettings.GetCompressor(), TargetSettings.GetCompressionLevel())
```

<a id="sym-1241148"></a>

## UE::Serialization::FEditorBulkData::BuildFlagsForSerialization

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2364 · function

```
FEditorBulkData::EFlags UE::Serialization::FEditorBulkData::BuildFlagsForSerialization(FArchive & Ar,bool bKeepFileDataByReference) const
```

AST · строки 2364–2447

```
2366 Если (Ar.IsSaving())
2368   Объявляет — EFlags UpdatedFlags = Flags;
2370   Объявляет — const FLinkerSave* LinkerSave = Cast<FLinkerSave>(Ar.GetLinker());
2377   Объявляет — bool bIsReferencingByPackagePath = IsReferencingByPackagePath(UpdatedFlags);
2378   Объявляет — bool bCanKeepFileDataByReference = bIsReferencingByPackagePath || !PackagePath.IsEmpty();
2379   Если (bKeepFileDataByReference && bCanKeepFileDataByReference)
2381     Если (!bIsReferencingByPackagePath)
2383       Вызывает EnumAddFlags(UpdatedFlags, EFlags::ReferencesWorkspaceDomain)
2385     Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::HasPayloadSidecarFile | EFlags::IsVirtualized)
2387   Иначе
2389     Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::ReferencesLegacyFile | EFlags::ReferencesWorkspaceDomain | EFlags::LegacyFileIsCompressed | EFlags::LegacyKeyWasGuidDerived)
2392     Если (LinkerSave != nullptr && !LinkerSave->GetFilename().IsEmpty() && ShouldSaveToPackageSidecar())
2394       Вызывает EnumAddFlags(UpdatedFlags, EFlags::HasPayloadSidecarFile)
2395       Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::IsVirtualized)
2397     Иначе
2399       Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::HasPayloadSidecarFile)
2408       Если ( LinkerSave != nullptr && (LinkerSave->bRehydratePayloads || CVarShouldRehydrateOnSave.GetValueOnAnyThread()) && !bKeepFileDataByReference)
2412         Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::IsVirtualized)
2420   Объявляет — const bool bForceLegacyPath = bKeepFileDataByReference && bCanKeepFileDataByReference == false && !IsDataVirtualized(UpdatedFlags);
2422   Если (ShouldUseLegacySerialization(LinkerSave) == true || bForceLegacyPath == true)
2424     Вызывает EnumRemoveFlags(UpdatedFlags, EFlags::StoredInPackageTrailer)
2426   Иначе
2428     Вызывает EnumAddFlags(UpdatedFlags, EFlags::StoredInPackageTrailer)
2433   Если (Ar.IsCooking())
2435     Вызывает EnumAddFlags(UpdatedFlags, EFlags::IsCooked)
2439   Вызывает EnumRemoveFlags(UpdatedFlags, TransientFlags)
2441   Возвращает UpdatedFlags
2443 Иначе
2445   Возвращает Flags
```

<a id="sym-1241149"></a>

## UE::Serialization::FEditorBulkData::TryPayloadValidationForSaving

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2449 · function

```
bool UE::Serialization::FEditorBulkData::TryPayloadValidationForSaving(const FCompressedBuffer & PayloadForSaving,FLinkerSave * LinkerSave) const
```

AST · строки 2449–2472

```
2451 Если (!IsDataValid(*this, PayloadForSaving) || (GetPayloadSize() > 0 && PayloadForSaving.IsNull()))
2453   Объявляет — const FString ErrorMessage = GetCorruptedPayloadErrorMsgForSave(LinkerSave).ToString();
2455   Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMessage)
2457   Если (LinkerSave != nullptr && LinkerSave->GetOutputDevice() != nullptr)
2459     Вызывает LinkerSave->GetOutputDevice()->Logf(ELogVerbosity::Error, TEXT("%s"), *ErrorMessage)
2461   Иначе
2463     Вызывает UE_LOGF(LogSerialization, Error, "%ls", *ErrorMessage)
2466   Возвращает false
2468 Иначе
2470   Возвращает true
```

<a id="sym-1241150"></a>

## UE::Serialization::FEditorBulkData::GetCorruptedPayloadErrorMsgForSave

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2474 · function

```
FText UE::Serialization::FEditorBulkData::GetCorruptedPayloadErrorMsgForSave(FLinkerSave * Linker) const
```

AST · строки 2474–2500

```
2476 Объявляет — const FText GuidID = FText::FromString(GetIdentifier().ToString());
2478 Если (Linker != nullptr)
2481   Объявляет — const FText PackageName = FText::FromString(Linker->LinkerRoot->GetName());
2483   Возвращает FText::Format( NSLOCTEXT("Core", "Serialization_InvalidPayloadToPkg", "Attempting to save bulkdata {0} with an invalid payload to package '{1}'. The package probably needs to be reverted/recreated to fix this."), GuidID, PackageName)
2486 Иначе
2486   Если (!PackagePath.IsEmpty())
2489     Объявляет — const FText PackageName = FText::FromString(PackagePath.GetDebugName());
2491     Возвращает FText::Format( NSLOCTEXT("Core", "Serialization_InvalidPayloadFromPkg", "Attempting to save bulkdata {0} with an invalid payload from package '{1}'. The package probably needs to be reverted/recreated to fix this."), GuidID, PackageName)
2494   Иначе
2497     Возвращает FText::Format( NSLOCTEXT("Core", "Serialization_InvalidPayloadPath", "Attempting to save bulkdata {0} with an invalid payload, source unknown"), GuidID)
```

<a id="sym-1241151"></a>

## UE::Serialization::FEditorBulkData::ValidatePackageTrailerBuilder

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2502 · function

```
void UE::Serialization::FEditorBulkData::ValidatePackageTrailerBuilder(const FLinkerSave * LinkerSave,const FIoHash & Id,EFlags PayloadFlags)
```

AST · строки 2502–2523

```
2504 Если (IsStoredInPackageTrailer(PayloadFlags) && !Id.IsZero())
2506   Вызывает check(LinkerSave != nullptr)
2507   Вызывает check(LinkerSave->PackageTrailerBuilder.IsValid())
2508   Вызывает checkf(!(IsDataVirtualized(PayloadFlags) && IsReferencingByPackagePath(PayloadFlags)), TEXT("Payload cannot be both virtualized and a reference"))
2510   Если (IsReferencingByPackagePath(PayloadFlags))
2512     Вызывает check(LinkerSave->PackageTrailerBuilder->IsReferencedPayloadEntry(Id))
2514   Иначе
2514     Если (IsDataVirtualized(PayloadFlags))
2516       Вызывает check(LinkerSave->PackageTrailerBuilder->IsVirtualizedPayloadEntry(Id))
2518     Иначе
2520       Вызывает check(LinkerSave->PackageTrailerBuilder->IsLocalPayloadEntry(Id))
```

<a id="sym-1241152"></a>

## UE::Serialization::FEditorBulkData::ShouldUseLegacySerialization

Source/Runtime/CoreUObject/Private/Serialization/EditorBulkData.cpp, строка 2525 · function

```
bool UE::Serialization::FEditorBulkData::ShouldUseLegacySerialization(const FLinkerSave * LinkerSave) const
```

AST · строки 2525–2538

```
2527 Если (LinkerSave == nullptr)
2529   Возвращает true
2532 Если (ShouldSaveToPackageSidecar())
2534   Возвращает true
2537 Возвращает !LinkerSave->PackageTrailerBuilder.IsValid()
```

<a id="sym-1241153"></a>

## FFindReferencersArchive::FFindReferencersArchive

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 17 · function

```
FFindReferencersArchive::FFindReferencersArchive(UObject * InPotentialReferencer,TArrayView<UObject * > InTargetObjects,bool bFindAlsoWeakReferences)
```

AST · строки 17–42

```
20 Записывает в ArIsObjectReferenceCollector значение true
23 Записывает в ArIsModifyingWeakAndStrongReferences значение bFindAlsoWeakReferences
26 Записывает в ArIgnoreOuterRef значение true
29 Вызывает TargetObjects.Reserve(InTargetObjects.Num())
30 Цикл — for (int32 ObjIndex = 0; ObjIndex < InTargetObjects.Num(); ObjIndex++)
32   Объявляет — UObject* TargetObject = InTargetObjects[ObjIndex];
33   Если (TargetObject != nullptr)
35     Вызывает TargetObjects.AddObject(TargetObject)
38 Вызывает TargetObjects.Freeze()
40 Записывает в PotentialReferencer значение nullptr
41 Вызывает ResetPotentialReferencer(InPotentialReferencer)
```

<a id="sym-1241154"></a>

## FFindReferencersArchive::ResetPotentialReferencer

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 44 · function

```
void FFindReferencersArchive::ResetPotentialReferencer(UObject * InPotentialReferencer)
```

AST · строки 44–92

```
46 Если (PotentialReferencer)
49   Вызывает TargetObjects.ResetRefCounts()
52 Записывает в PotentialReferencer значение InPotentialReferencer
54 Если (PotentialReferencer)
57   Вызывает PotentialReferencer->Serialize(*this)
60   Объявляет — class FArchiveProxyCollector : public FReferenceCollector { /** Archive we are a proxy for */ FArchive& Archive; public: FArchiveProxyCollector(FArchive& InArchive) : Archive(InArchive) { } virtual void HandleObjectReference(UObject*& Object, const UObject* ReferencingObject, const FProperty* ReferencingProperty) override { Archive << Object; } virtual void HandleObjectReferences(UObject** InObjects, const int32 ObjectNum, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex) { UObject*& Object = InObjects[ObjectIndex]; Archive << Object; } } virtual bool IsIgnoringArchetypeRef() const override { return false; } virtual bool IsIgnoringTransient() const override { return false; } } ArchiveProxyCollector(*this);
90   Вызывает PotentialReferencer->GetClass()->CallAddReferencedObjects(PotentialReferencer, ArchiveProxyCollector)
```

<a id="sym-1241155"></a>

## FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::FArchiveProxyCollector

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 65 · function

```
FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::FArchiveProxyCollector(FArchive & InArchive)
```

AST · строки 65–68

```
66 Инициализирует — : Archive(InArchive)
67 Пустое тело функции.
```

<a id="sym-1241156"></a>

## FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 69 · function

```
void FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 69–72

```
71 Операция — Archive << Object
```

<a id="sym-1241157"></a>

## FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 73 · function

```
void FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 73–80

```
75 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
77   Объявляет — UObject*& Object = InObjects[ObjectIndex];
78   Операция — Archive << Object
```

<a id="sym-1241158"></a>

## FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 81 · function

```
bool FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–84

```
83 Возвращает false
```

<a id="sym-1241159"></a>

## FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 85 · function

```
bool FFindReferencersArchive::ResetPotentialReferencer::FArchiveProxyCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1241160"></a>

## FFindReferencersArchive::GetReferenceCount

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 104 · function

```
int32 FFindReferencersArchive::GetReferenceCount(UObject * TargetObject,TArray<FProperty * > * out_ReferencingProperties) const
```

AST · строки 104–128

```
106 Объявляет — int32 Result = 0;
107 Если ( TargetObject != nullptr && PotentialReferencer != TargetObject )
109   Объявляет — const int32* pCount = TargetObjects.TryGetRefCountPtr(TargetObject);
110   Если ( pCount != nullptr && ( *pCount ) > 0 )
112     Записывает в Result значение *pCount
113     Если ( out_ReferencingProperties != nullptr )
115       Объявляет — TArray<FProperty*> PropertiesReferencingObj;
116       Вызывает ReferenceMap.MultiFind(TargetObject, PropertiesReferencingObj)
118       Вызывает out_ReferencingProperties->Empty(PropertiesReferencingObj.Num())
119       Цикл — for ( int32 PropIndex = PropertiesReferencingObj.Num() - 1; PropIndex >= 0; PropIndex-- )
121         Вызывает out_ReferencingProperties->Add(PropertiesReferencingObj[PropIndex])
127 Возвращает Result
```

<a id="sym-1241161"></a>

## FFindReferencersArchive::GetReferenceCounts

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 137 · function

```
int32 FFindReferencersArchive::GetReferenceCounts(TMap<class UObject *,int32> & out_ReferenceCounts) const
```

AST · строки 137–141

```
139 Вызывает out_ReferenceCounts.Empty()
140 Возвращает AppendReferenceCounts(out_ReferenceCounts)
```

<a id="sym-1241162"></a>

## FFindReferencersArchive::AppendReferenceCounts

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 143 · function

```
int32 FFindReferencersArchive::AppendReferenceCounts(TMap<class UObject *,int32> & out_ReferenceCounts) const
```

AST · строки 143–154

```
145 Цикл — for (int32 Index = 0; Index < TargetObjects.RefCountNum(); ++Index)
147   Если (TargetObjects.GetRefCount(Index) > 0 && TargetObjects.GetObject(Index) != PotentialReferencer)
149     Вызывает out_ReferenceCounts.Add(TargetObjects.GetObject(Index), TargetObjects.GetRefCount(Index))
153 Возвращает out_ReferenceCounts.Num()
```

<a id="sym-1241163"></a>

## FFindReferencersArchive::GetReferenceCounts

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 164 · function

```
int32 FFindReferencersArchive::GetReferenceCounts(TMap<class UObject *,int32> & out_ReferenceCounts,TMultiMap<class UObject *,class FProperty * > & out_ReferencingProperties) const
```

AST · строки 164–185

```
166 Вызывает GetReferenceCounts(out_ReferenceCounts)
167 Если ( out_ReferenceCounts.Num() > 0 )
169   Вызывает out_ReferencingProperties.Empty()
170   Цикл — for ( TMap<UObject*,int32>::TIterator It(out_ReferenceCounts); It; ++It )
172     Объявляет — UObject* Object = It.Key();
174     Объявляет — TArray<FProperty*> PropertiesReferencingObj;
175     Вызывает ReferenceMap.MultiFind(Object, PropertiesReferencingObj)
177     Цикл — for ( int32 PropIndex = PropertiesReferencingObj.Num() - 1; PropIndex >= 0; PropIndex-- )
179       Вызывает out_ReferencingProperties.Add(Object, PropertiesReferencingObj[PropIndex])
184 Возвращает out_ReferenceCounts.Num()
```

<a id="sym-1241164"></a>

## FFindReferencersArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/FindReferencersArchive.cpp, строка 190 · function

```
FArchive & FFindReferencersArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 190–209

```
192 Если ( Obj != nullptr && Obj != PotentialReferencer )
194   Объявляет — int32* pReferenceCount = TargetObjects.GetRefCountPtr(Obj);
195   Если ( pReferenceCount != nullptr )
198     Если (GetSerializedProperty() != nullptr)
200       Вызывает ReferenceMap.AddUnique(Obj, GetSerializedProperty())
204     Операция — (*pReferenceCount)++
208 Возвращает *this
```

<a id="sym-1241165"></a>

## FJsonArchiveInputFormatter::FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 21 · function

```
FJsonArchiveInputFormatter::FJsonArchiveInputFormatter(FArchive & InInner,TFunction<UObject * (const FPackageIndex)> InResolveObject)
```

AST · строки 21–35

```
22 Инициализирует — : Inner(InInner) , ResolveObject(InResolveObject)
25 Вызывает Inner.SetIsTextFormat(true)
26 Записывает в Inner.ArAllowLazyLoading значение false
28 Объявляет — TSharedPtr< FJsonObject > RootObject;
29 Объявляет — TSharedRef< TJsonReader<UTF8CHAR> > Reader = TJsonReaderFactory<UTF8CHAR>::Create(&InInner);
30 Вызывает ensure(FJsonSerializer::Deserialize(Reader, RootObject, FJsonSerializer::EFlags::StoreNumbersAsStrings))
31 Вызывает ValueStack.Add(MakeShared<FJsonValueObject>(RootObject))
33 Вызывает ValueStack.Reserve(64)
34 Вызывает ArrayValuesRemainingStack.Reserve(64)
```

<a id="sym-1241166"></a>

## FJsonArchiveInputFormatter::FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 37 · function

```
FJsonArchiveInputFormatter::FJsonArchiveInputFormatter(FArchive & InInner,TFunction<UObject * (const FPackageIndex)> && InResolveObject,TSharedPtr<FJsonValue> && RootObject)
```

AST · строки 37–43

```
38 Инициализирует — : Inner(InInner) , ResolveObject(MoveTemp(InResolveObject))
41 Вызывает ValueStack.Reserve(64)
42 Вызывает ValueStack.Push(MoveTemp(RootObject))
```

<a id="sym-1241167"></a>

## FJsonArchiveInputFormatter::~FJsonArchiveInputFormatter

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 45 · function

```
FJsonArchiveInputFormatter::~FJsonArchiveInputFormatter()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1241168"></a>

## FJsonArchiveInputFormatter::GetUnderlyingArchive

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 49 · function

```
FArchive & FJsonArchiveInputFormatter::GetUnderlyingArchive()
```

Границы Ctags · строки 49–52

```
51 Возвращает Inner
```

<a id="sym-1241169"></a>

## FJsonArchiveInputFormatter::CreateSubtreeReader

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 54 · function

```
FStructuredArchiveFormatter * FJsonArchiveInputFormatter::CreateSubtreeReader()
```

AST · строки 54–61

```
56 Объявляет — FJsonArchiveInputFormatter* Cloned = new FJsonArchiveInputFormatter(this->Inner, CopyTemp(this->ResolveObject), CopyTemp(ValueStack.Top()));
57 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
58   Вызывает Cloned->SetResolveCell(CopyTemp(this->ResolveCell))
60 Возвращает Cloned
```

<a id="sym-1241170"></a>

## FJsonArchiveInputFormatter::HasDocumentTree

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 63 · function

```
bool FJsonArchiveInputFormatter::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1241171"></a>

## FJsonArchiveInputFormatter::EnterRecord

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 68 · function

```
void FJsonArchiveInputFormatter::EnterRecord()
```

AST · строки 68–72

```
70 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
71 Вызывает ObjectStack.Emplace(Value->AsObject(), ValueStack.Num())
```

<a id="sym-1241172"></a>

## FJsonArchiveInputFormatter::LeaveRecord

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 74 · function

```
void FJsonArchiveInputFormatter::LeaveRecord()
```

AST · строки 74–78

```
76 Вызывает check(ValueStack.Num() == ObjectStack.Top().ValueCountOnCreation)
77 Вызывает ObjectStack.Pop()
```

<a id="sym-1241173"></a>

## FJsonArchiveInputFormatter::EnterField

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 80 · function

```
void FJsonArchiveInputFormatter::EnterField(FArchiveFieldName Name)
```

AST · строки 80–86

```
82 Объявляет — TSharedPtr<FJsonObject>& NewObject = ObjectStack.Top().JsonObject;
83 Объявляет — TSharedPtr<FJsonValue> Field = NewObject->TryGetField(EscapeFieldName(Name.Name));
84 Вызывает check(Field.IsValid())
85 Вызывает ValueStack.Add(Field)
```

<a id="sym-1241174"></a>

## FJsonArchiveInputFormatter::LeaveField

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 88 · function

```
void FJsonArchiveInputFormatter::LeaveField()
```

Передаёт управление ValueStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает ValueStack.Pop()
```

<a id="sym-1241175"></a>

## FJsonArchiveInputFormatter::TryEnterField

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 93 · function

```
bool FJsonArchiveInputFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

AST · строки 93–103

```
95 Объявляет — TSharedPtr<FJsonObject>& NewObject = ObjectStack.Top().JsonObject;
96 Объявляет — TSharedPtr<FJsonValue> Field = NewObject->TryGetField(EscapeFieldName(Name.Name));
97 Если (Field.IsValid())
99   Вызывает ValueStack.Add(Field)
100   Возвращает true
102 Возвращает false
```

<a id="sym-1241176"></a>

## FJsonArchiveInputFormatter::EnterArray

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 105 · function

```
void FJsonArchiveInputFormatter::EnterArray(int32 & NumElements)
```

AST · строки 105–117

```
107 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
109 Объявляет — const TArray<TSharedPtr<FJsonValue>>& ArrayValue = Value->AsArray();
110 Цикл — for(int Idx = ArrayValue.Num() - 1; Idx >= 0; Idx--)
112   Вызывает ValueStack.Add(ArrayValue[Idx])
115 Записывает в NumElements значение ArrayValue.Num()
116 Вызывает ArrayValuesRemainingStack.Add(NumElements)
```

<a id="sym-1241177"></a>

## FJsonArchiveInputFormatter::LeaveArray

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 119 · function

```
void FJsonArchiveInputFormatter::LeaveArray()
```

AST · строки 119–130

```
121 Вызывает check(ArrayValuesRemainingStack.Num() > 0)
122 Объявляет — int32 Remaining = ArrayValuesRemainingStack.Top();
123 Вызывает ArrayValuesRemainingStack.Pop()
124 Вызывает check(Remaining >= 0)
125 Вызывает check(Remaining <= ValueStack.Num())
126 Цикл с условием — while (Remaining-- > 0)
128   Вызывает ValueStack.Pop()
```

<a id="sym-1241178"></a>

## FJsonArchiveInputFormatter::EnterArrayElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 132 · function

```
void FJsonArchiveInputFormatter::EnterArrayElement()
```

AST · строки 132–136

```
134 Вызывает check(ArrayValuesRemainingStack.Num() > 0)
135 Вызывает check(ArrayValuesRemainingStack.Top() > 0)
```

<a id="sym-1241179"></a>

## FJsonArchiveInputFormatter::LeaveArrayElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 138 · function

```
void FJsonArchiveInputFormatter::LeaveArrayElement()
```

AST · строки 138–142

```
140 Вызывает ValueStack.Pop()
141 Операция — ArrayValuesRemainingStack.Top()--
```

<a id="sym-1241180"></a>

## FJsonArchiveInputFormatter::EnterStream

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 144 · function

```
void FJsonArchiveInputFormatter::EnterStream()
```

AST · строки 144–148

```
146 Объявляет — int32 NumElements = 0;
147 Вызывает EnterArray(NumElements)
```

<a id="sym-1241181"></a>

## FJsonArchiveInputFormatter::LeaveStream

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 150 · function

```
void FJsonArchiveInputFormatter::LeaveStream()
```

Передаёт управление LeaveArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает LeaveArray()
```

<a id="sym-1241182"></a>

## FJsonArchiveInputFormatter::EnterStreamElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 155 · function

```
void FJsonArchiveInputFormatter::EnterStreamElement()
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-1241183"></a>

## FJsonArchiveInputFormatter::LeaveStreamElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 159 · function

```
void FJsonArchiveInputFormatter::LeaveStreamElement()
```

Передаёт управление LeaveArrayElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает LeaveArrayElement()
```

<a id="sym-1241184"></a>

## FJsonArchiveInputFormatter::EnterMap

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 164 · function

```
void FJsonArchiveInputFormatter::EnterMap(int32 & NumElements)
```

AST · строки 164–170

```
166 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
167 Объявляет — TSharedPtr<FJsonObject> Object = Value->AsObject();
168 Вызывает MapIteratorStack.Add(Object->Values.CreateConstIterator())
169 Записывает в NumElements значение Object->Values.Num()
```

<a id="sym-1241185"></a>

## FJsonArchiveInputFormatter::LeaveMap

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 172 · function

```
void FJsonArchiveInputFormatter::LeaveMap()
```

Передаёт управление MapIteratorStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает MapIteratorStack.Pop()
```

<a id="sym-1241186"></a>

## FJsonArchiveInputFormatter::EnterMapElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 177 · function

```
void FJsonArchiveInputFormatter::EnterMapElement(FString & OutName)
```

AST · строки 177–181

```
179 Записывает в OutName значение UnescapeFieldName(*MapIteratorStack.Top()->Key)
180 Вызывает ValueStack.Add(MapIteratorStack.Top()->Value)
```

<a id="sym-1241187"></a>

## FJsonArchiveInputFormatter::LeaveMapElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 183 · function

```
void FJsonArchiveInputFormatter::LeaveMapElement()
```

AST · строки 183–187

```
185 Вызывает ValueStack.Pop()
186 Операция — ++MapIteratorStack.Top()
```

<a id="sym-1241188"></a>

## FJsonArchiveInputFormatter::EnterAttributedValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 189 · function

```
void FJsonArchiveInputFormatter::EnterAttributedValue()
```

AST · строки 189–206

```
191 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
192 Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr = nullptr;
193 Если (Value->TryGetObject(ObjectPtr))
195   Объявляет — FJsonObject& ObjectRef = **ObjectPtr;
197   Объявляет — TSharedPtr<FJsonValue> Field = ObjectRef.TryGetField(EscapeFieldName(TEXT("_Value")));
198   Если (Field.IsValid())
200     Вызывает ObjectStack.Emplace(*ObjectPtr, ValueStack.Num())
201     Завершает вызов без значения
205 Вызывает ObjectStack.Emplace(nullptr, ValueStack.Num())
```

<a id="sym-1241189"></a>

## FJsonArchiveInputFormatter::EnterAttribute

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 208 · function

```
void FJsonArchiveInputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 208–214

```
210 Объявляет — TSharedPtr<FJsonObject>& NewObject = ObjectStack.Top().JsonObject;
211 Объявляет — TSharedPtr<FJsonValue> Field = NewObject->TryGetField(EscapeFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name)));
212 Вызывает check(Field.IsValid())
213 Вызывает ValueStack.Add(Field)
```

<a id="sym-1241190"></a>

## FJsonArchiveInputFormatter::EnterAttributedValueValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 216 · function

```
void FJsonArchiveInputFormatter::EnterAttributedValueValue()
```

AST · строки 216–228

```
218 Если (TSharedPtr<FJsonObject>& Object = ObjectStack.Top().JsonObject)
220   Объявляет — TSharedPtr<FJsonValue> Field = Object->TryGetField(EscapeFieldName(TEXT("_Value")));
221   Вызывает checkSlow(Field)
222   Вызывает ValueStack.Add(Field)
224 Иначе
226   Вызывает ValueStack.Add(CopyTemp(ValueStack.Top()))
```

<a id="sym-1241191"></a>

## FJsonArchiveInputFormatter::TryEnterAttributedValueValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 230 · function

```
bool FJsonArchiveInputFormatter::TryEnterAttributedValueValue()
```

AST · строки 230–248

```
232 Объявляет — TSharedPtr<FJsonValue>& Value = ValueStack.Top();
233 Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr = nullptr;
234 Если (Value->TryGetObject(ObjectPtr))
236   Объявляет — FJsonObject& ObjectRef = **ObjectPtr;
238   Объявляет — TSharedPtr<FJsonValue> Field = ObjectRef.TryGetField(EscapeFieldName(TEXT("_Value")));
239   Если (Field.IsValid())
241     Вызывает ObjectStack.Emplace(*ObjectPtr, ValueStack.Num())
242     Вызывает ValueStack.Add(Field)
243     Возвращает true
247 Возвращает false
```

<a id="sym-1241192"></a>

## FJsonArchiveInputFormatter::LeaveAttribute

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 250 · function

```
void FJsonArchiveInputFormatter::LeaveAttribute()
```

Передаёт управление ValueStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает ValueStack.Pop()
```

<a id="sym-1241193"></a>

## FJsonArchiveInputFormatter::LeaveAttributedValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 255 · function

```
void FJsonArchiveInputFormatter::LeaveAttributedValue()
```

AST · строки 255–259

```
257 Вызывает check(ValueStack.Num() == ObjectStack.Top().ValueCountOnCreation)
258 Вызывает ObjectStack.Pop()
```

<a id="sym-1241194"></a>

## FJsonArchiveInputFormatter::TryEnterAttribute

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 261 · function

```
bool FJsonArchiveInputFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

AST · строки 261–276

```
263 Если (TSharedPtr<FJsonObject>& Object = ObjectStack.Top().JsonObject)
265   Если (TSharedPtr<FJsonValue> Field = Object->TryGetField(EscapeFieldName(TEXT("_Value"))))
267     Объявляет — TSharedPtr<FJsonValue> Attribute = Object->TryGetField(EscapeFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name)));
268     Если (Attribute.IsValid())
270       Вызывает ValueStack.Add(Attribute)
271       Возвращает true
275 Возвращает false
```

<a id="sym-1241195"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 278 · function

```
void FJsonArchiveInputFormatter::Serialize(uint8 & Value)
```

AST · строки 278–281

```
280 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241196"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 283 · function

```
void FJsonArchiveInputFormatter::Serialize(uint16 & Value)
```

AST · строки 283–286

```
285 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241197"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 288 · function

```
void FJsonArchiveInputFormatter::Serialize(uint32 & Value)
```

AST · строки 288–291

```
290 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241198"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 293 · function

```
void FJsonArchiveInputFormatter::Serialize(uint64 & Value)
```

AST · строки 293–296

```
295 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241199"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 298 · function

```
void FJsonArchiveInputFormatter::Serialize(int8 & Value)
```

AST · строки 298–301

```
300 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241200"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 303 · function

```
void FJsonArchiveInputFormatter::Serialize(int16 & Value)
```

AST · строки 303–306

```
305 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241201"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 308 · function

```
void FJsonArchiveInputFormatter::Serialize(int32 & Value)
```

AST · строки 308–311

```
310 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241202"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 313 · function

```
void FJsonArchiveInputFormatter::Serialize(int64 & Value)
```

AST · строки 313–316

```
315 Вызывает verify(ValueStack.Top()->TryGetNumber(Value))
```

<a id="sym-1241203"></a>

## __anoncd8f01ba0111::ParseFPSpecial

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 321 · function

```
bool __anoncd8f01ba0111::ParseFPSpecial(const FString & String,FloatType & OutValue,IntType SignMask,IntType ExponentMask,IntType SignificandMask)
```

AST · строки 321–383

```
323 Объявляет — FStringView ResidualString{String};
326 Объявляет — FStringView SpecialStringPrefix = TEXT("Number:");
327 Если (!ResidualString.StartsWith(SpecialStringPrefix))
329   Возвращает false
331 Вызывает ResidualString.MidInline(SpecialStringPrefix.Len())
334 Если (!ResidualString.Len())
336   Возвращает false
338 Если (ResidualString[0] != TEXT('+') && ResidualString[0] != TEXT('-'))
340   Возвращает false
342 Объявляет — const bool bIsNegative = ResidualString[0] == TEXT('-');
343 Вызывает ResidualString.MidInline(1)
345 Если (ResidualString == TEXT("inf"))
347   Записывает в OutValue значение bIsNegative ? -std::numeric_limits<FloatType>::infinity() : +std::numeric_limits<FloatType>::infinity()
350   Возвращает true
352 Иначе
352   Если (ResidualString.StartsWith(TEXT("nan:0x")))
354     Вызывает ResidualString.MidInline(6)
357     Вызывает check(*ResidualString.end() == 0)
360     Объявляет — TCHAR* SignificandEnd = nullptr;
361     Объявляет — uint64 Significand64 = FCString::Strtoui64(ResidualString.begin(), &SignificandEnd, 16);
362     Если (SignificandEnd != ResidualString.end() || Significand64 == 0 || Significand64 > static_cast<uint64>(SignificandMask))
366       Возвращает false
368     Объявляет — const IntType Significand = static_cast<IntType>(Significand64);
371     Объявляет — IntType ValueAsInt = ExponentMask | Significand;
372     Если (bIsNegative)
374       Обновляет ValueAsInt операцией |= с SignMask
376     Записывает в OutValue значение BitCast<FloatType>(ValueAsInt)
377     Возвращает true
379   Иначе
381     Возвращает false
```

<a id="sym-1241204"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 386 · function

```
void FJsonArchiveInputFormatter::Serialize(float & Value)
```

AST · строки 386–399

```
388 Если (!ValueStack.Top()->TryGetNumber(Value))
390   Объявляет — FString SpecialString;
391   Вызывает verify(ValueStack.Top()->TryGetString(SpecialString))
393   Если (!ParseFPSpecial<float, uint32>(SpecialString, Value, 0x80000000, 0x7f800000, 0x007fffff))
395     Записывает в Value значение 0.0f
396     Вызывает checkf(false, TEXT("Expected float special but got string \"%s\""), *SpecialString)
```

<a id="sym-1241205"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 401 · function

```
void FJsonArchiveInputFormatter::Serialize(double & Value)
```

AST · строки 401–414

```
403 Если (!ValueStack.Top()->TryGetNumber(Value))
405   Объявляет — FString SpecialString;
406   Вызывает verify(ValueStack.Top()->TryGetString(SpecialString))
408   Если (!ParseFPSpecial<double, uint64>(SpecialString, Value, 0x8000000000000000, 0x7ff0000000000000, 0x000fffffffffffff))
410     Записывает в Value значение 0.0f
411     Вызывает checkf(false, TEXT("Expected double special but got string \"%s\""), *SpecialString)
```

<a id="sym-1241206"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 416 · function

```
void FJsonArchiveInputFormatter::Serialize(bool & Value)
```

AST · строки 416–419

```
418 Записывает в Value значение ValueStack.Top()->AsBool()
```

<a id="sym-1241207"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 421 · function

```
void FJsonArchiveInputFormatter::Serialize(UTF32CHAR & Value)
```

AST · строки 421–424

```
423 Вызывает verify(ValueStack.Top()->TryGetNumber(*(uint32*)&Value))
```

<a id="sym-1241208"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 426 · function

```
void FJsonArchiveInputFormatter::Serialize(FString & Value)
```

AST с фрагментами · строки 426–437

```
429 Ветка препроцессора — #if DO_CHECK
430   Объявляет — bool bSuccess = #endif ValueStack.Top()->TryGetString(Value);
433   Ветка препроцессора — #if DO_CHECK
434     Вызывает check(bSuccess || ValueStack.Top()->IsNull())
436   Вызывает Value.RemoveFromStart(TEXT("String:"))
```

<a id="sym-1241209"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 439 · function

```
void FJsonArchiveInputFormatter::Serialize(FName & Value)
```

AST · строки 439–443

```
441 Объявляет — FString StringValue = ValueStack.Top()->AsString();
442 Записывает в Value значение FName(*StringValue)
```

<a id="sym-1241210"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 445 · function

```
void FJsonArchiveInputFormatter::Serialize(UObject * & Value)
```

AST · строки 445–458

```
447 Объявляет — FString StringValue;
448 Если (ValueStack.Top()->TryGetString(StringValue))
450   Объявляет — FPackageIndex ObjectIndex;
451   Вызывает LexFromString(ObjectIndex, *StringValue)
452   Записывает в Value значение ResolveObject(ObjectIndex)
454 Иначе
456   Записывает в Value значение nullptr
```

<a id="sym-1241211"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 461 · function

```
void FJsonArchiveInputFormatter::Serialize(Verse::VCell * & Value)
```

AST · строки 461–474

```
463 Объявляет — FString StringValue;
464 Если (ValueStack.Top()->TryGetString(StringValue))
466   Объявляет — FPackageIndex CellIndex;
467   Вызывает LexFromString(CellIndex, *StringValue)
468   Записывает в Value значение ResolveCell(CellIndex)
470 Иначе
472   Записывает в Value значение nullptr
```

<a id="sym-1241212"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 477 · function

```
void FJsonArchiveInputFormatter::Serialize(FText & Value)
```

AST · строки 477–482

```
479 Объявляет — FStructuredArchive ChildArchive(*this);
480 Вызывает FText::SerializeText(ChildArchive.Open(), Value)
481 Вызывает ChildArchive.Close()
```

<a id="sym-1241213"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 484 · function

```
void FJsonArchiveInputFormatter::Serialize(FWeakObjectPtr & Value)
```

AST · строки 484–489

```
486 Объявляет — UObject* Object = nullptr;
487 Вызывает Serialize(Object)
488 Записывает в Value значение Object
```

<a id="sym-1241214"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 491 · function

```
void FJsonArchiveInputFormatter::Serialize(FSoftObjectPtr & Value)
```

AST · строки 491–496

```
493 Объявляет — FSoftObjectPath Path;
494 Вызывает Serialize(Path)
495 Записывает в Value значение Path
```

<a id="sym-1241215"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 498 · function

```
void FJsonArchiveInputFormatter::Serialize(FSoftObjectPath & Value)
```

AST · строки 498–510

```
500 Объявляет — FString StringValue;
501 Объявляет — const auto& Prefix = TEXT("Object:");
502 Если (ValueStack.Top()->TryGetString(StringValue) && StringValue.StartsWith(Prefix))
504   Вызывает Value.SetPath(*StringValue + UE_ARRAY_COUNT(Prefix) - 1)
506 Иначе
508   Вызывает Value.Reset()
```

<a id="sym-1241216"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 512 · function

```
void FJsonArchiveInputFormatter::Serialize(FLazyObjectPtr & Value)
```

AST · строки 512–526

```
514 Объявляет — FString StringValue;
515 Объявляет — const auto& Prefix = TEXT("Lazy:");
516 Если (ValueStack.Top()->TryGetString(StringValue) && StringValue.StartsWith(Prefix))
518   Объявляет — FUniqueObjectGuid Guid;
519   Вызывает Guid.FromString(*StringValue + UE_ARRAY_COUNT(Prefix) - 1)
520   Записывает в Value значение Guid
522 Иначе
524   Вызывает Value.Reset()
```

<a id="sym-1241217"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 528 · function

```
void FJsonArchiveInputFormatter::Serialize(FObjectPtr & Value)
```

AST · строки 528–533

```
530 Объявляет — UObject* Object;
531 Вызывает Serialize(Object)
532 Записывает в Value значение Object
```

<a id="sym-1241218"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 535 · function

```
void FJsonArchiveInputFormatter::Serialize(TArray<uint8> & Data)
```

AST · строки 535–592

```
537 Объявляет — const FJsonValue& Value = *ValueStack.Top();
538 Если (Value.Type == EJson::String)
541   Объявляет — FString RawData = ValueStack.Top()->AsString();
542   Вызывает ensure(RawData.RemoveFromStart(TEXT("Base64:")))
543   Вызывает FBase64::Decode(RawData, Data)
545 Иначе
545   Если (Value.Type == EJson::Object)
548     Объявляет — FJsonObject& Object = *Value.AsObject();
551     Объявляет — TSharedPtr<FJsonValue> DigestField = Object.TryGetField(TEXT("Digest"));
552     Вызывает checkf(DigestField.IsValid() && DigestField->Type == EJson::String, TEXT("Missing or invalid 'Digest' field for raw data"))
553     Объявляет — FString Digest = DigestField->AsString();
556     Объявляет — TSharedPtr<FJsonValue> Base64Field = Object.TryGetField(TEXT("Base64"));
557     Вызывает checkf(Base64Field.IsValid() && Base64Field->Type == EJson::Array, TEXT("Missing or invalid 'Base64' field for raw data"))
558     Объявляет — const TArray<TSharedPtr<FJsonValue>>& Base64Array = Base64Field->AsArray();
561     Объявляет — uint8 ExpectedDigest[FSHA1::DigestSize];
562     Вызывает verify(FString::ToHexBlob(DigestField->AsString(), ExpectedDigest, sizeof(ExpectedDigest)))
565     Объявляет — uint32 DecodedSize = 0;
566     Перебор — for(const TSharedPtr<FJsonValue>& Base64Line : Base64Array)
568       Обновляет DecodedSize операцией += с FBase64::GetDecodedDataSize(Base64Line->AsString())
572     Вызывает Data.SetNum(DecodedSize)
575     Объявляет — uint32 DecodedPos = 0;
576     Перебор — for(const TSharedPtr<FJsonValue>& Base64Line : Base64Array)
578       Объявляет — FString Base64String = Base64Line->AsString();
579       Вызывает verify(FBase64::Decode(*Base64String, Base64String.Len(), Data.GetData() + DecodedPos))
580       Обновляет DecodedPos операцией += с FBase64::GetDecodedDataSize(Base64String)
584     Объявляет — uint8 ActualDigest[FSHA1::DigestSize];
585     Вызывает FSHA1::HashBuffer(Data.GetData(), Data.Num(), ActualDigest)
586     Вызывает checkf(FMemory::Memcmp(ExpectedDigest, ActualDigest, FSHA1::DigestSize) == 0, TEXT("Digest does not match for raw data. Check that this file was merged correctly."))
588   Иначе
590     Вызывает checkf(false, TEXT("Invalid value type for raw data"))
```

<a id="sym-1241219"></a>

## FJsonArchiveInputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 594 · function

```
void FJsonArchiveInputFormatter::Serialize(void * Data,uint64 DataSize)
```

AST · строки 594–603

```
596 Объявляет — TArray<uint8> Buffer;
597 Вызывает Serialize(Buffer)
598 Вызывает check(Buffer.Num() == DataSize)
599 Если (DataSize)
601   Вызывает memcpy(Data, Buffer.GetData(), DataSize)
```

<a id="sym-1241220"></a>

## FJsonArchiveInputFormatter::EscapeFieldName

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 605 · function

```
FString FJsonArchiveInputFormatter::EscapeFieldName(const TCHAR * Name)
```

AST · строки 605–615

```
607 Если (FCString::Stricmp(Name, TEXT("Base64")) == 0 || FCString::Stricmp(Name, TEXT("Digest")) == 0 || Name[0] == '_')
609   Возвращает FString::Printf(TEXT("_%s"), Name)
611 Иначе
613   Возвращает Name
```

<a id="sym-1241221"></a>

## FJsonArchiveInputFormatter::UnescapeFieldName

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 617 · function

```
FString FJsonArchiveInputFormatter::UnescapeFieldName(const TCHAR * Name)
```

AST · строки 617–627

```
619 Если (Name[0] == '_')
621   Возвращает Name + 1
623 Иначе
625   Возвращает Name
```

<a id="sym-1241222"></a>

## FJsonArchiveInputFormatter::GetValueType

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 629 · function

```
EArchiveValueType FJsonArchiveInputFormatter::GetValueType(const FJsonValue & Value)
```

AST · строки 629–706

```
631 Выбор ветви — switch (Value.Type)
633   Ветка EJson::String
634     Если (Value.AsString().StartsWith(TEXT("Object:")))
636       Возвращает EArchiveValueType::Object
638     Иначе
638       Если (Value.AsString().StartsWith(TEXT("Base64:")))
640         Возвращает EArchiveValueType::RawData
642       Иначе
644         Возвращает EArchiveValueType::String
646   Ветка EJson::Number
648     Объявляет — double Number = Value.AsNumber();
649     Объявляет — int64 NumberInt64 = (int64)Number;
650     Если ((double)NumberInt64 == Number)
652       Если ((int16)NumberInt64 == NumberInt64)
654         Если ((int8)NumberInt64 == NumberInt64)
656           Возвращает EArchiveValueType::Int8
658         Иначе
660           Возвращает EArchiveValueType::Int16
663       Иначе
665         Если ((int32)NumberInt64 == NumberInt64)
667           Возвращает EArchiveValueType::Int32
669         Иначе
671           Возвращает EArchiveValueType::Int64
675     Иначе
677       Если ((double)(float)Number == Number)
679         Возвращает EArchiveValueType::Float
681       Иначе
683         Возвращает EArchiveValueType::Double
687   Ветка EJson::Boolean
688     Возвращает EArchiveValueType::Bool
689   Ветка EJson::Array
690     Возвращает EArchiveValueType::Array
691   Ветка EJson::Object
692     Если (Value.AsObject()->HasField(TEXT("Base64")))
694       Возвращает EArchiveValueType::RawData
696     Иначе
698       Возвращает EArchiveValueType::Record
700   Ветка EJson::Null
701     Возвращает EArchiveValueType::Object
702   Ветка default
703     Вызывает checkf(false, TEXT("Unhandled value type in JSON archive (%d)"), (int)Value.Type)
704     Возвращает EArchiveValueType::None
```

<a id="sym-1241223"></a>

## FJsonArchiveInputFormatter::SetResolveCell

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveInputFormatter.cpp, строка 709 · function

```
void FJsonArchiveInputFormatter::SetResolveCell(TFunction<Verse::VCell * (const FPackageIndex)> && InResolveCell)
```

AST · строки 709–712

```
711 Записывает в ResolveCell значение MoveTemp(InResolveCell)
```

<a id="sym-1241224"></a>

## FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 17 · function

```
FJsonArchiveOutputFormatter::FJsonArchiveOutputFormatter(FArchive & InInner)
```

AST · строки 17–22

```
18 Инициализирует — : Inner(InInner) , Newline(LINE_TERMINATOR_ANSI, UE_ARRAY_COUNT(LINE_TERMINATOR_ANSI) - 1)
21 Вызывает Inner.SetIsTextFormat(true)
```

<a id="sym-1241225"></a>

## FJsonArchiveOutputFormatter::~FJsonArchiveOutputFormatter

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 24 · function

```
FJsonArchiveOutputFormatter::~FJsonArchiveOutputFormatter()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1241226"></a>

## FJsonArchiveOutputFormatter::GetUnderlyingArchive

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 28 · function

```
FArchive & FJsonArchiveOutputFormatter::GetUnderlyingArchive()
```

Границы Ctags · строки 28–31

```
30 Возвращает Inner
```

<a id="sym-1241227"></a>

## FJsonArchiveOutputFormatter::HasDocumentTree

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 33 · function

```
bool FJsonArchiveOutputFormatter::HasDocumentTree() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-1241228"></a>

## FJsonArchiveOutputFormatter::EnterRecord

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 38 · function

```
void FJsonArchiveOutputFormatter::EnterRecord()
```

AST · строки 38–46

```
40 Вызывает WriteOptionalComma()
41 Вызывает WriteOptionalNewline()
42 Вызывает Write("{")
43 Вызывает Newline.Add('\t')
44 Записывает в bNeedsNewline значение true
45 Вызывает TextStartPosStack.Push(Inner.Tell())
```

<a id="sym-1241229"></a>

## FJsonArchiveOutputFormatter::LeaveRecord

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 48 · function

```
void FJsonArchiveOutputFormatter::LeaveRecord()
```

AST · строки 48–59

```
50 Вызывает Newline.Pop(EAllowShrinking::No)
51 Если (TextStartPosStack.Pop() == Inner.Tell())
53   Записывает в bNeedsNewline значение false
55 Вызывает WriteOptionalNewline()
56 Вызывает Write("}")
57 Записывает в bNeedsComma значение true
58 Записывает в bNeedsNewline значение true
```

<a id="sym-1241230"></a>

## FJsonArchiveOutputFormatter::EnterField

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 61 · function

```
void FJsonArchiveOutputFormatter::EnterField(FArchiveFieldName Name)
```

AST · строки 61–66

```
63 Вызывает WriteOptionalComma()
64 Вызывает WriteOptionalNewline()
65 Вызывает WriteFieldName(Name.Name)
```

<a id="sym-1241231"></a>

## FJsonArchiveOutputFormatter::LeaveField

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 68 · function

```
void FJsonArchiveOutputFormatter::LeaveField()
```

AST · строки 68–72

```
70 Записывает в bNeedsComma значение true
71 Записывает в bNeedsNewline значение true
```

<a id="sym-1241232"></a>

## FJsonArchiveOutputFormatter::TryEnterField

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 74 · function

```
bool FJsonArchiveOutputFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenSaving)
```

AST · строки 74–81

```
76 Если (bEnterWhenSaving)
78   Вызывает EnterField(Name)
80 Возвращает bEnterWhenSaving
```

<a id="sym-1241233"></a>

## FJsonArchiveOutputFormatter::EnterArray

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 83 · function

```
void FJsonArchiveOutputFormatter::EnterArray(int32 & NumElements)
```

Передаёт управление EnterStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает EnterStream()
```

<a id="sym-1241234"></a>

## FJsonArchiveOutputFormatter::LeaveArray

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 88 · function

```
void FJsonArchiveOutputFormatter::LeaveArray()
```

Передаёт управление LeaveStream без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает LeaveStream()
```

<a id="sym-1241235"></a>

## FJsonArchiveOutputFormatter::EnterArrayElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 93 · function

```
void FJsonArchiveOutputFormatter::EnterArrayElement()
```

Передаёт управление EnterStreamElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает EnterStreamElement()
```

<a id="sym-1241236"></a>

## FJsonArchiveOutputFormatter::LeaveArrayElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 98 · function

```
void FJsonArchiveOutputFormatter::LeaveArrayElement()
```

Передаёт управление LeaveStreamElement без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает LeaveStreamElement()
```

<a id="sym-1241237"></a>

## FJsonArchiveOutputFormatter::EnterStream

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 103 · function

```
void FJsonArchiveOutputFormatter::EnterStream()
```

AST · строки 103–111

```
105 Вызывает WriteOptionalComma()
106 Вызывает WriteOptionalNewline()
107 Вызывает Write("[")
108 Вызывает Newline.Add('\t')
109 Записывает в bNeedsNewline значение true
110 Вызывает TextStartPosStack.Push(Inner.Tell())
```

<a id="sym-1241238"></a>

## FJsonArchiveOutputFormatter::LeaveStream

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 113 · function

```
void FJsonArchiveOutputFormatter::LeaveStream()
```

AST · строки 113–124

```
115 Вызывает Newline.Pop(EAllowShrinking::No)
116 Если (TextStartPosStack.Pop() == Inner.Tell())
118   Записывает в bNeedsNewline значение false
120 Вызывает WriteOptionalNewline()
121 Вызывает Write("]")
122 Записывает в bNeedsComma значение true
123 Записывает в bNeedsNewline значение true
```

<a id="sym-1241239"></a>

## FJsonArchiveOutputFormatter::EnterStreamElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 126 · function

```
void FJsonArchiveOutputFormatter::EnterStreamElement()
```

AST · строки 126–130

```
128 Вызывает WriteOptionalComma()
129 Вызывает WriteOptionalNewline()
```

<a id="sym-1241240"></a>

## FJsonArchiveOutputFormatter::LeaveStreamElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 132 · function

```
void FJsonArchiveOutputFormatter::LeaveStreamElement()
```

AST · строки 132–136

```
134 Записывает в bNeedsComma значение true
135 Записывает в bNeedsNewline значение true
```

<a id="sym-1241241"></a>

## FJsonArchiveOutputFormatter::EnterMap

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 138 · function

```
void FJsonArchiveOutputFormatter::EnterMap(int32 & NumElements)
```

Передаёт управление EnterRecord без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает EnterRecord()
```

<a id="sym-1241242"></a>

## FJsonArchiveOutputFormatter::LeaveMap

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 143 · function

```
void FJsonArchiveOutputFormatter::LeaveMap()
```

Передаёт управление LeaveRecord без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает LeaveRecord()
```

<a id="sym-1241243"></a>

## FJsonArchiveOutputFormatter::EnterMapElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 148 · function

```
void FJsonArchiveOutputFormatter::EnterMapElement(FString & Name)
```

AST · строки 148–151

```
150 Вызывает EnterField(FArchiveFieldName(*Name))
```

<a id="sym-1241244"></a>

## FJsonArchiveOutputFormatter::LeaveMapElement

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 153 · function

```
void FJsonArchiveOutputFormatter::LeaveMapElement()
```

Передаёт управление LeaveField без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает LeaveField()
```

<a id="sym-1241245"></a>

## FJsonArchiveOutputFormatter::EnterAttributedValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 158 · function

```
void FJsonArchiveOutputFormatter::EnterAttributedValue()
```

Передаёт управление NumAttributesStack.Push с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает NumAttributesStack.Push(0)
```

<a id="sym-1241246"></a>

## FJsonArchiveOutputFormatter::EnterAttribute

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 163 · function

```
void FJsonArchiveOutputFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

AST · строки 163–173

```
165 Вызывает WriteOptionalComma()
166 Вызывает WriteOptionalNewline()
167 Вызывает WriteOptionalAttributedBlockOpening()
168 Вызывает WriteOptionalComma()
169 Вызывает WriteOptionalNewline()
170 Вызывает checkf(FCString::Strcmp(AttributeName.Name, TEXT("Value")) != 0, TEXT("Attributes called 'Value' are reserved by the implementation"))
171 Вызывает WriteFieldName(*FString::Printf(TEXT("_%s"), AttributeName.Name))
172 Операция — ++NumAttributesStack.Top()
```

<a id="sym-1241247"></a>

## FJsonArchiveOutputFormatter::LeaveAttribute

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 175 · function

```
void FJsonArchiveOutputFormatter::LeaveAttribute()
```

AST · строки 175–179

```
177 Записывает в bNeedsComma значение true
178 Записывает в bNeedsNewline значение true
```

<a id="sym-1241248"></a>

## FJsonArchiveOutputFormatter::LeaveAttributedValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 181 · function

```
void FJsonArchiveOutputFormatter::LeaveAttributedValue()
```

AST · строки 181–187

```
183 Вызывает WriteOptionalAttributedBlockClosing()
184 Вызывает NumAttributesStack.Pop()
185 Записывает в bNeedsComma значение true
186 Записывает в bNeedsNewline значение true
```

<a id="sym-1241249"></a>

## FJsonArchiveOutputFormatter::EnterAttributedValueValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 189 · function

```
void FJsonArchiveOutputFormatter::EnterAttributedValueValue()
```

AST · строки 189–194

```
191 Вызывает WriteOptionalComma()
192 Вызывает WriteOptionalNewline()
193 Вызывает WriteOptionalAttributedBlockValue()
```

<a id="sym-1241250"></a>

## FJsonArchiveOutputFormatter::TryEnterAttributedValueValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 196 · function

```
bool FJsonArchiveOutputFormatter::TryEnterAttributedValueValue()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 196–199

```
198 Возвращает false
```

<a id="sym-1241251"></a>

## FJsonArchiveOutputFormatter::TryEnterAttribute

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 201 · function

```
bool FJsonArchiveOutputFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenSaving)
```

AST · строки 201–208

```
203 Если (bEnterWhenSaving)
205   Вызывает EnterAttribute(AttributeName)
207 Возвращает bEnterWhenSaving
```

<a id="sym-1241252"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 210 · function

```
void FJsonArchiveOutputFormatter::Serialize(uint8 & Value)
```

AST · строки 210–213

```
212 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241253"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 215 · function

```
void FJsonArchiveOutputFormatter::Serialize(uint16 & Value)
```

AST · строки 215–218

```
217 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241254"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 220 · function

```
void FJsonArchiveOutputFormatter::Serialize(uint32 & Value)
```

AST · строки 220–223

```
222 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241255"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 225 · function

```
void FJsonArchiveOutputFormatter::Serialize(uint64 & Value)
```

AST · строки 225–228

```
227 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241256"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 230 · function

```
void FJsonArchiveOutputFormatter::Serialize(int8 & Value)
```

AST · строки 230–233

```
232 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241257"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 235 · function

```
void FJsonArchiveOutputFormatter::Serialize(int16 & Value)
```

AST · строки 235–238

```
237 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241258"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 240 · function

```
void FJsonArchiveOutputFormatter::Serialize(int32 & Value)
```

AST · строки 240–243

```
242 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241259"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 245 · function

```
void FJsonArchiveOutputFormatter::Serialize(int64 & Value)
```

AST · строки 245–248

```
247 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241260"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 250 · function

```
void FJsonArchiveOutputFormatter::Serialize(float & Value)
```

AST с фрагментами · строки 250–273

```
252 Если (FPlatformMath::IsFinite(Value))
254   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
255   Ветка препроцессора — #if DO_GUARD_SLOW
256     Объявляет — float RoundTripped;
257     Вызывает LexFromString(RoundTripped, *String)
258     Вызывает check(RoundTripped == Value)
260   Вызывает WriteValue(String)
262 Иначе
262   Если (FPlatformMath::IsNaN(Value))
264     Объявляет — const uint32 ValueAsInt = BitCast<uint32>(Value);
265     Объявляет — const bool bIsNegative = !!(ValueAsInt & 0x80000000);
266     Объявляет — const uint32 Significand = ValueAsInt & 0x007fffff;
267     Вызывает WriteValue(FString::Printf(TEXT("\"Number:%snan:0x%" PRIx32 "\""), bIsNegative ? TEXT("-") : TEXT("+"), Significand))
269   Иначе
271     Вызывает WriteValue(Value < 0.0f ? TEXT("\"Number:-inf\"") : TEXT("\"Number:+inf\""))
```

<a id="sym-1241261"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 275 · function

```
void FJsonArchiveOutputFormatter::Serialize(double & Value)
```

AST с фрагментами · строки 275–298

```
277 Если (FPlatformMath::IsFinite(Value))
279   Объявляет — FString String = FString::Printf(TEXT("%.17g"), Value);
280   Ветка препроцессора — #if DO_GUARD_SLOW
281     Объявляет — double RoundTripped;
282     Вызывает LexFromString(RoundTripped, *String)
283     Вызывает check(RoundTripped == Value)
285   Вызывает WriteValue(String)
287 Иначе
287   Если (FPlatformMath::IsNaN(Value))
289     Объявляет — const uint64 ValueAsInt = BitCast<uint64>(Value);
290     Объявляет — const bool bIsNegative = !!(ValueAsInt & 0x8000000000000000);
291     Объявляет — const uint64 Significand = ValueAsInt & 0x000fffffffffffff;
292     Вызывает WriteValue(FString::Printf(TEXT("\"Number:%snan:0x%" PRIx64 "\""), bIsNegative ? TEXT("-") : TEXT("+"), Significand))
294   Иначе
296     Вызывает WriteValue(Value < 0.0 ? TEXT("\"Number:-inf\"") : TEXT("\"Number:+inf\""))
```

<a id="sym-1241262"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 300 · function

```
void FJsonArchiveOutputFormatter::Serialize(bool & Value)
```

AST · строки 300–303

```
302 Вызывает WriteValue(LexToString(Value))
```

<a id="sym-1241263"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 305 · function

```
void FJsonArchiveOutputFormatter::Serialize(UTF32CHAR & Value)
```

AST · строки 305–308

```
307 Вызывает WriteValue(LexToString(*(uint32*)&Value))
```

<a id="sym-1241264"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 310 · function

```
void FJsonArchiveOutputFormatter::Serialize(FString & Value)
```

AST · строки 310–321

```
313 Если (Value.StartsWith(TEXT("Object:")) || Value.StartsWith(TEXT("String:")) || Value.StartsWith(TEXT("Base64:")))
315   Вызывает SerializeStringInternal(FString::Printf(TEXT("String:%s"), *Value))
317 Иначе
319   Вызывает SerializeStringInternal(Value)
```

<a id="sym-1241265"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 323 · function

```
void FJsonArchiveOutputFormatter::Serialize(FName & Value)
```

AST · строки 323–326

```
325 Вызывает SerializeStringInternal(*Value.ToString())
```

<a id="sym-1241266"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 328 · function

```
void FJsonArchiveOutputFormatter::Serialize(UObject * & Value)
```

AST · строки 328–339

```
330 Если (Value != nullptr && IsObjectAllowed(Value))
332   Объявляет — FPackageIndex ObjectIndex = ObjectIndicesMap->FindChecked(Value);
333   Вызывает SerializeStringInternal(LexToString(ObjectIndex))
335 Иначе
337   Вызывает WriteValue(TEXT("null"))
```

<a id="sym-1241267"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 342 · function

```
void FJsonArchiveOutputFormatter::Serialize(Verse::VCell * & Value)
```

AST · строки 342–353

```
344 Если (Value != nullptr && IsCellAllowed(Value))
346   Объявляет — FPackageIndex CellIndex = CellIndicesMap->FindChecked(Value);
347   Вызывает SerializeStringInternal(LexToString(CellIndex))
349 Иначе
351   Вызывает WriteValue(TEXT("null"))
```

<a id="sym-1241268"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 356 · function

```
void FJsonArchiveOutputFormatter::Serialize(FText & Value)
```

AST · строки 356–361

```
358 Объявляет — FStructuredArchive ChildArchive(*this);
359 Вызывает FText::SerializeText(ChildArchive.Open(), Value)
360 Вызывает ChildArchive.Close()
```

<a id="sym-1241269"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 363 · function

```
void FJsonArchiveOutputFormatter::Serialize(FWeakObjectPtr & Value)
```

AST · строки 363–367

```
365 Объявляет — UObject* Ptr = Value.IsValid() ? Value.Get() : nullptr;
366 Вызывает Serialize(Ptr)
```

<a id="sym-1241270"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 369 · function

```
void FJsonArchiveOutputFormatter::Serialize(FSoftObjectPtr & Value)
```

AST · строки 369–373

```
371 Объявляет — FSoftObjectPath Path = Value.ToSoftObjectPath();
372 Вызывает Serialize(Path)
```

<a id="sym-1241271"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 375 · function

```
void FJsonArchiveOutputFormatter::Serialize(FSoftObjectPath & Value)
```

AST · строки 375–385

```
377 Если (Value.IsValid())
379   Вызывает SerializeStringInternal(FString::Printf(TEXT("Object:%s"), *Value.ToString()))
381 Иначе
383   Вызывает WriteValue(TEXT("null"))
```

<a id="sym-1241272"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 387 · function

```
void FJsonArchiveOutputFormatter::Serialize(FLazyObjectPtr & Value)
```

AST · строки 387–397

```
389 Если (Value.IsValid() && IsObjectAllowed(Value.Get()))
391   Вызывает SerializeStringInternal(FString::Printf(TEXT("Lazy:%s"), *Value.GetUniqueID().ToString()))
393 Иначе
395   Вызывает WriteValue(TEXT("null"))
```

<a id="sym-1241273"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 399 · function

```
void FJsonArchiveOutputFormatter::Serialize(FObjectPtr & Value)
```

AST · строки 399–403

```
401 Объявляет — UObject* Object = Value.Get();
402 Вызывает Serialize(Object)
```

<a id="sym-1241274"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 405 · function

```
void FJsonArchiveOutputFormatter::Serialize(TArray<uint8> & Data)
```

AST · строки 405–408

```
407 Вызывает Serialize(Data.GetData(), Data.Num())
```

<a id="sym-1241275"></a>

## FJsonArchiveOutputFormatter::Serialize

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 410 · function

```
void FJsonArchiveOutputFormatter::Serialize(void * Data,uint64 DataSize)
```

AST · строки 410–469

```
412 Объявляет — static const int32 MaxLineChars = 120;
413 Объявляет — static const int32 MaxLineBytes = FBase64::GetMaxDecodedDataSize(MaxLineChars);
415 Если (DataSize < MaxLineBytes)
418   Вызывает WriteValue(FString::Printf(TEXT("\"Base64:%s\""), *FBase64::Encode((const uint8*)Data, static_cast<uint32>(DataSize))))
420 Иначе
423   Вызывает EnterRecord()
424   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
427   Объявляет — uint8 Digest[FSHA1::DigestSize];
428   Вызывает FSHA1::HashBuffer(Data, DataSize, Digest)
431   Объявляет — ANSICHAR DigestString[(FSHA1::DigestSize * 2) + 1];
432   Цикл — for(int32 Idx = 0; Idx < UE_ARRAY_COUNT(Digest); Idx++)
434     Объявляет — static const ANSICHAR HexDigits[] = "0123456789abcdef";
435     Записывает в DigestString[(Idx * 2) + 0] значение HexDigits[Digest[Idx] >> 4]
436     Записывает в DigestString[(Idx * 2) + 1] значение HexDigits[Digest[Idx] & 15]
438   Записывает в DigestString[UE_ARRAY_COUNT(DigestString) - 1] значение 0
441   Вызывает Write("\"Digest\": \"")
442   Вызывает Write(DigestString)
443   Вызывает Write("\",")
444   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
447   Вызывает Write("\"Base64\": ")
448   Цикл — for(uint64 DataPos = 0; DataPos < DataSize; DataPos += MaxLineBytes)
450     Вызывает Write((DataPos > 0)? ',' : '[')
451     Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
452     Вызывает Write("\t\"")
454     Объявляет — ANSICHAR LineData[MaxLineChars + 1];
455     Объявляет — uint64 NumLineChars = FBase64::Encode((const uint8*)Data + DataPos, FMath::Min<uint32>(IntCastChecked<uint32>(DataSize - DataPos), MaxLineBytes), LineData);
456     Вызывает Inner.Serialize(LineData, NumLineChars)
458     Вызывает Write("\"")
462   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
463   Вызывает Write(']')
464   Записывает в bNeedsNewline значение true
467   Вызывает LeaveRecord()
```

<a id="sym-1241276"></a>

## FJsonArchiveOutputFormatter::Write

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 471 · function

```
void FJsonArchiveOutputFormatter::Write(ANSICHAR Character)
```

AST · строки 471–474

```
473 Вызывает Inner.Serialize((void*)&Character, 1)
```

<a id="sym-1241277"></a>

## FJsonArchiveOutputFormatter::Write

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 476 · function

```
void FJsonArchiveOutputFormatter::Write(const ANSICHAR * Text)
```

AST · строки 476–479

```
478 Вызывает Inner.Serialize((void*)Text, TCString<ANSICHAR>::Strlen(Text))
```

<a id="sym-1241278"></a>

## FJsonArchiveOutputFormatter::Write

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 481 · function

```
void FJsonArchiveOutputFormatter::Write(const FString & Text)
```

AST · строки 481–484

```
483 Вызывает Write(TCHAR_TO_UTF8(*Text))
```

<a id="sym-1241279"></a>

## FJsonArchiveOutputFormatter::WriteFieldName

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 486 · function

```
void FJsonArchiveOutputFormatter::WriteFieldName(const TCHAR * Name)
```

AST · строки 486–500

```
488 Если (FCString::Stricmp(Name, TEXT("Base64")) == 0 || FCString::Stricmp(Name, TEXT("Digest")) == 0)
490   Вызывает Write(FString::Printf(TEXT("\"_%s\": "), Name))
492 Иначе
492   Если (Name[0] == '_')
494     Вызывает Write(FString::Printf(TEXT("\"_%s\": "), Name))
496   Иначе
498     Вызывает Write(FString::Printf(TEXT("\"%s\": "), Name))
```

<a id="sym-1241280"></a>

## FJsonArchiveOutputFormatter::WriteValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 502 · function

```
void FJsonArchiveOutputFormatter::WriteValue(const FString & Text)
```

Передаёт управление Write с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает Write(Text)
```

<a id="sym-1241281"></a>

## FJsonArchiveOutputFormatter::WriteOptionalComma

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 507 · function

```
void FJsonArchiveOutputFormatter::WriteOptionalComma()
```

AST · строки 507–514

```
509 Если (bNeedsComma)
511   Вызывает Write(',')
512   Записывает в bNeedsComma значение false
```

<a id="sym-1241282"></a>

## FJsonArchiveOutputFormatter::WriteOptionalNewline

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 516 · function

```
void FJsonArchiveOutputFormatter::WriteOptionalNewline()
```

AST · строки 516–523

```
518 Если (bNeedsNewline)
520   Вызывает Inner.Serialize(Newline.GetData(), Newline.Num())
521   Записывает в bNeedsNewline значение false
```

<a id="sym-1241283"></a>

## FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockOpening

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 525 · function

```
void FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockOpening()
```

AST · строки 525–533

```
527 Если (NumAttributesStack.Top() == 0)
529   Вызывает Write('{')
530   Вызывает Newline.Add('\t')
531   Записывает в bNeedsNewline значение true
```

<a id="sym-1241284"></a>

## FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockValue

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 535 · function

```
void FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockValue()
```

AST · строки 535–541

```
537 Если (NumAttributesStack.Top() != 0)
539   Вызывает WriteFieldName(TEXT("_Value"))
```

<a id="sym-1241285"></a>

## FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockClosing

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 543 · function

```
void FJsonArchiveOutputFormatter::WriteOptionalAttributedBlockClosing()
```

AST · строки 543–553

```
545 Если (NumAttributesStack.Top() != 0)
547   Вызывает Newline.Pop(EAllowShrinking::No)
548   Вызывает WriteOptionalNewline()
549   Вызывает Write("}")
550   Записывает в bNeedsComma значение true
551   Записывает в bNeedsNewline значение true
```

<a id="sym-1241286"></a>

## FJsonArchiveOutputFormatter::SerializeStringInternal

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 555 · function

```
void FJsonArchiveOutputFormatter::SerializeStringInternal(const FString & String)
```

AST · строки 555–600

```
557 Объявляет — FString Result = "\"";
560 Цикл — for (int32 Idx = 0; Idx < String.Len(); Idx++)
562   Выбор ветви — switch (String[Idx])
564     Ветка '\"'
565       Обновляет Result операцией += с "\\\""
566       Выходит из ближайшего цикла или switch — break;
567     Ветка '\\'
568       Обновляет Result операцией += с "\\\\"
569       Выходит из ближайшего цикла или switch — break;
570     Ветка '\b'
571       Обновляет Result операцией += с "\\b"
572       Выходит из ближайшего цикла или switch — break;
573     Ветка '\f'
574       Обновляет Result операцией += с "\\f"
575       Выходит из ближайшего цикла или switch — break;
576     Ветка '\n'
577       Обновляет Result операцией += с "\\n"
578       Выходит из ближайшего цикла или switch — break;
579     Ветка '\r'
580       Обновляет Result операцией += с "\\r"
581       Выходит из ближайшего цикла или switch — break;
582     Ветка '\t'
583       Обновляет Result операцией += с "\\t"
584       Выходит из ближайшего цикла или switch — break;
585     Ветка default
586       Если (String[Idx] <= 0x1f || String[Idx] >= 0x7f)
588         Обновляет Result операцией += с FString::Printf(TEXT("\\u%04x"), String[Idx])
590       Иначе
592         Вызывает Result.AppendChar(String[Idx])
594       Выходит из ближайшего цикла или switch — break;
597 Обновляет Result операцией += с TEXT("\"")
599 Вызывает WriteValue(Result)
```

<a id="sym-1241287"></a>

## FJsonArchiveOutputFormatter::IsObjectAllowed

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 602 · function

```
bool FJsonArchiveOutputFormatter::IsObjectAllowed(UObject * InObject) const
```

AST · строки 602–605

```
604 Возвращает ObjectIndicesMap && ObjectIndicesMap->Contains(InObject)
```

<a id="sym-1241288"></a>

## FJsonArchiveOutputFormatter::IsCellAllowed

Source/Runtime/CoreUObject/Private/Serialization/Formatters/JsonArchiveOutputFormatter.cpp, строка 608 · function

```
bool FJsonArchiveOutputFormatter::IsCellAllowed(Verse::VCell * InCell) const
```

AST · строки 608–611

```
610 Возвращает CellIndicesMap && CellIndicesMap->Contains(InCell)
```

<a id="sym-1241289"></a>

## UE::Serialization::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ImportTypeHierarchy.cpp, строка 9 · function

```
FArchive & UE::Serialization::Private::operator <<(FArchive & Ar,FTypeResource & TypeResource)
```

Границы Ctags · строки 9–13

```
11 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << TypeResource
12 Возвращает Ar
```

<a id="sym-1241290"></a>

## UE::Serialization::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ImportTypeHierarchy.cpp, строка 15 · function

```
void UE::Serialization::Private::operator <<(FStructuredArchive::FSlot Slot,FTypeResource & TypeResource)
```

AST · строки 15–23

```
17 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
19 Операция — Record << SA_VALUE(TEXT("TypeName"), TypeResource.TypeName)
20 Операция — Record << SA_VALUE(TEXT("PackageName"), TypeResource.PackageName)
21 Операция — Record << SA_VALUE(TEXT("ClassName"), TypeResource.ClassName)
22 Операция — Record << SA_VALUE(TEXT("ClassPackageName"), TypeResource.ClassPackageName)
```

<a id="sym-1241291"></a>

## UE::Serialization::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ImportTypeHierarchy.cpp, строка 25 · function

```
FArchive & UE::Serialization::Private::operator <<(FArchive & Ar,FImportTypeHierarchy & I)
```

Границы Ctags · строки 25–29

```
27 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << I
28 Возвращает Ar
```

<a id="sym-1241292"></a>

## UE::Serialization::Private::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ImportTypeHierarchy.cpp, строка 31 · function

```
void UE::Serialization::Private::operator <<(FStructuredArchive::FSlot Slot,FImportTypeHierarchy & I)
```

AST · строки 31–61

```
33 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
35 Объявляет — int32 SuperTypeCount = I.SuperTypes.Num();
36 Операция — Record << SA_VALUE(TEXT("SuperTypeCount"), SuperTypeCount)
38 Если (!ensure(SuperTypeCount >= 0))
40   Записывает в SuperTypeCount значение 0
43 Объявляет — FArchive& BaseArchive = Slot.GetUnderlyingArchive();
44 Если (BaseArchive.IsLoading())
46   Вызывает I.SuperTypes.SetNum(SuperTypeCount)
49 Объявляет — FStructuredArchive::FStream SuperTypeStream = Record.EnterStream(TEXT("SuperTypes"));
50 Цикл — for (int32 i = 0; i < SuperTypeCount; ++i)
52   Если (BaseArchive.IsCriticalError())
54     Завершает вызов без значения
57   Объявляет — FStructuredArchiveRecord NameRecord = SuperTypeStream.EnterElement().EnterRecord();
59   Операция — NameRecord << SA_VALUE(TEXT("SuperType"), I.SuperTypes[i])
```

<a id="sym-1241293"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 18 · function

```
LoadTime,StartAsyncLoading,NoSync|Important UE_TRACE_EVENT_FIELD(uint64,Cycle)
```

Границы Ctags · строки 18–133

```
131 Операция — UE_TRACE_LOG(LoadTime, StartAsyncLoading, LoadTimeChannel) << StartAsyncLoading.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1241294"></a>

## FLoadTimeProfilerTracePrivate::OutputSuspendAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 136 · function

```
PRAGMA_DISABLE_SHADOW_VARIABLE_WARNINGS void FLoadTimeProfilerTracePrivate::OutputSuspendAsyncLoading()
```

AST · строки 136–140

```
138 Операция — UE_TRACE_LOG(LoadTime, SuspendAsyncLoading, LoadTimeChannel) << SuspendAsyncLoading.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1241295"></a>

## FLoadTimeProfilerTracePrivate::OutputResumeAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 142 · function

```
void FLoadTimeProfilerTracePrivate::OutputResumeAsyncLoading()
```

AST · строки 142–146

```
144 Операция — UE_TRACE_LOG(LoadTime, ResumeAsyncLoading, LoadTimeChannel) << ResumeAsyncLoading.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1241296"></a>

## FLoadTimeProfilerTracePrivate::OutputBeginRequest

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 149 · function

```
PRAGMA_ENABLE_SHADOW_VARIABLE_WARNINGS void FLoadTimeProfilerTracePrivate::OutputBeginRequest(uint64 RequestId)
```

AST · строки 149–154

```
151 Операция — UE_TRACE_LOG(LoadTime, BeginRequest, LoadTimeChannel) << BeginRequest.Cycle(FPlatformTime::Cycles64()) << BeginRequest.RequestId(RequestId)
```

<a id="sym-1241297"></a>

## FLoadTimeProfilerTracePrivate::OutputEndRequest

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 156 · function

```
void FLoadTimeProfilerTracePrivate::OutputEndRequest(uint64 RequestId)
```

AST · строки 156–161

```
158 Операция — UE_TRACE_LOG(LoadTime, EndRequest, LoadTimeChannel) << EndRequest.Cycle(FPlatformTime::Cycles64()) << EndRequest.RequestId(RequestId)
```

<a id="sym-1241298"></a>

## FLoadTimeProfilerTracePrivate::OutputNewAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 163 · function

```
void FLoadTimeProfilerTracePrivate::OutputNewAsyncPackage(const void * AsyncPackage)
```

AST · строки 163–167

```
165 Операция — UE_TRACE_LOG(LoadTime, NewAsyncPackage, LoadTimeChannel) << NewAsyncPackage.AsyncPackage(AsyncPackage)
```

<a id="sym-1241299"></a>

## FLoadTimeProfilerTracePrivate::OutputDestroyAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 169 · function

```
void FLoadTimeProfilerTracePrivate::OutputDestroyAsyncPackage(const void * AsyncPackage)
```

AST · строки 169–173

```
171 Операция — UE_TRACE_LOG(LoadTime, DestroyAsyncPackage, LoadTimeChannel) << DestroyAsyncPackage.AsyncPackage(AsyncPackage)
```

<a id="sym-1241300"></a>

## FLoadTimeProfilerTracePrivate::OutputNewLinker

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 175 · function

```
void FLoadTimeProfilerTracePrivate::OutputNewLinker(const void * Linker)
```

AST · строки 175–179

```
177 Операция — UE_TRACE_LOG(LoadTime, NewLinker, LoadTimeChannel) << NewLinker.Linker(Linker)
```

<a id="sym-1241301"></a>

## FLoadTimeProfilerTracePrivate::OutputDestroyLinker

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 181 · function

```
void FLoadTimeProfilerTracePrivate::OutputDestroyLinker(const void * Linker)
```

AST · строки 181–185

```
183 Операция — UE_TRACE_LOG(LoadTime, DestroyLinker, LoadTimeChannel) << DestroyLinker.Linker(Linker)
```

<a id="sym-1241302"></a>

## FLoadTimeProfilerTracePrivate::OutputPackageSummary

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 187 · function

```
void FLoadTimeProfilerTracePrivate::OutputPackageSummary(const void * AsyncPackage,const FName & PackageName,uint32 TotalHeaderSize,uint32 ImportCount,uint32 ExportCount,int Priority)
```

AST · строки 187–199

```
189 Объявляет — TCHAR Buffer[FName::StringBufferSize];
190 Объявляет — uint32 NameLength = PackageName.ToString(Buffer);
192 Операция — UE_TRACE_LOG(LoadTime, PackageSummary, LoadTimeChannel) << PackageSummary.AsyncPackage(AsyncPackage) << PackageSummary.TotalHeaderSize(TotalHeaderSize) << PackageSummary.ImportCount(ImportCount) << PackageSummary.ExportCount(ExportCount) << PackageSummary.Name(Buffer, NameLength) << PackageSummary.Priority(Priority)
```

<a id="sym-1241303"></a>

## FLoadTimeProfilerTracePrivate::OutputAsyncPackageRequestAssociation

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 201 · function

```
void FLoadTimeProfilerTracePrivate::OutputAsyncPackageRequestAssociation(const void * AsyncPackage,uint64 RequestId)
```

AST · строки 201–206

```
203 Операция — UE_TRACE_LOG(LoadTime, AsyncPackageRequestAssociation, LoadTimeChannel) << AsyncPackageRequestAssociation.AsyncPackage(AsyncPackage) << AsyncPackageRequestAssociation.RequestId(RequestId)
```

<a id="sym-1241304"></a>

## FLoadTimeProfilerTracePrivate::OutputAsyncPackageLinkerAssociation

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 208 · function

```
void FLoadTimeProfilerTracePrivate::OutputAsyncPackageLinkerAssociation(const void * AsyncPackage,const void * Linker)
```

AST · строки 208–213

```
210 Операция — UE_TRACE_LOG(LoadTime, AsyncPackageLinkerAssociation, LoadTimeChannel) << AsyncPackageLinkerAssociation.AsyncPackage(AsyncPackage) << AsyncPackageLinkerAssociation.Linker(Linker)
```

<a id="sym-1241305"></a>

## FLoadTimeProfilerTracePrivate::OutputAsyncPackageImportDependency

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 215 · function

```
void FLoadTimeProfilerTracePrivate::OutputAsyncPackageImportDependency(const void * Package,const void * ImportedPackage)
```

AST · строки 215–220

```
217 Операция — UE_TRACE_LOG(LoadTime, AsyncPackageImportDependency, LoadTimeChannel) << AsyncPackageImportDependency.AsyncPackage(Package) << AsyncPackageImportDependency.ImportedAsyncPackage(ImportedPackage)
```

<a id="sym-1241306"></a>

## FLoadTimeProfilerTracePrivate::OutputClassInfo

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 222 · function

```
void FLoadTimeProfilerTracePrivate::OutputClassInfo(const UClass * Class,const FName & Name)
```

AST · строки 222–229

```
224 Объявляет — TCHAR Buffer[FName::StringBufferSize];
225 Объявляет — uint16 NameLen = static_cast<uint16>(Name.ToString(Buffer));
226 Операция — UE_TRACE_LOG(LoadTime, ClassInfo, LoadTimeChannel, NameLen * sizeof(ANSICHAR)) << ClassInfo.Class(Class) << ClassInfo.Name(Buffer, NameLen)
```

<a id="sym-1241307"></a>

## FLoadTimeProfilerTracePrivate::OutputClassInfo

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 231 · function

```
void FLoadTimeProfilerTracePrivate::OutputClassInfo(const UClass * Class,const TCHAR * Name)
```

AST · строки 231–237

```
233 Объявляет — uint16 NameLen = uint16(FCString::Strlen(Name));
234 Операция — UE_TRACE_LOG(LoadTime, ClassInfo, LoadTimeChannel, NameLen * sizeof(ANSICHAR)) << ClassInfo.Class(Class) << ClassInfo.Name(Name, NameLen)
```

<a id="sym-1241308"></a>

## FLoadTimeProfilerTracePrivate::OutputBeginProcessSummary

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 239 · function

```
void FLoadTimeProfilerTracePrivate::OutputBeginProcessSummary(const void * AsyncPackage)
```

AST · строки 239–244

```
241 Операция — UE_TRACE_LOG(LoadTime, BeginProcessSummary, LoadTimeChannel) << BeginProcessSummary.Cycle(FPlatformTime::Cycles64()) << BeginProcessSummary.AsyncPackage(AsyncPackage)
```

<a id="sym-1241309"></a>

## FLoadTimeProfilerTracePrivate::OutputEndProcessSummary

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 246 · function

```
void FLoadTimeProfilerTracePrivate::OutputEndProcessSummary()
```

AST · строки 246–250

```
248 Операция — UE_TRACE_LOG(LoadTime, EndProcessSummary, LoadTimeChannel) << EndProcessSummary.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1241310"></a>

## FLoadTimeProfilerTracePrivate::FProcessSummaryScope::FProcessSummaryScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 252 · function

```
FLoadTimeProfilerTracePrivate::FProcessSummaryScope::FProcessSummaryScope(const void * AsyncPackage)
```

Передаёт управление FLoadTimeProfilerTracePrivate::OutputBeginProcessSummary с аргументами AsyncPackage. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 252–255

```
254 Вызывает FLoadTimeProfilerTracePrivate::OutputBeginProcessSummary(AsyncPackage)
```

<a id="sym-1241311"></a>

## FLoadTimeProfilerTracePrivate::FProcessSummaryScope::~FProcessSummaryScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 257 · function

```
FLoadTimeProfilerTracePrivate::FProcessSummaryScope::~FProcessSummaryScope()
```

Передаёт управление FLoadTimeProfilerTracePrivate::OutputEndProcessSummary без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 257–260

```
259 Вызывает FLoadTimeProfilerTracePrivate::OutputEndProcessSummary()
```

<a id="sym-1241312"></a>

## FLoadTimeProfilerTracePrivate::FCreateExportScope::FCreateExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 262 · function

```
FLoadTimeProfilerTracePrivate::FCreateExportScope::FCreateExportScope(const void * AsyncPackage,const UObject * const * InObject)
```

Границы Ctags · строки 262–268

```
265 Операция — UE_TRACE_LOG(LoadTime, BeginCreateExport, LoadTimeChannel) << BeginCreateExport.Cycle(FPlatformTime::Cycles64()) << BeginCreateExport.AsyncPackage(AsyncPackage)
```

<a id="sym-1241313"></a>

## FLoadTimeProfilerTracePrivate::FCreateExportScope::~FCreateExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 270 · function

```
FLoadTimeProfilerTracePrivate::FCreateExportScope::~FCreateExportScope()
```

Границы Ctags · строки 270–276

```
272 Операция — UE_TRACE_LOG(LoadTime, EndCreateExport, LoadTimeChannel) << EndCreateExport.Cycle(FPlatformTime::Cycles64()) << EndCreateExport.Object(*Object) << EndCreateExport.Class(*Object ? (*Object)->GetClass() : nullptr)
```

<a id="sym-1241314"></a>

## FLoadTimeProfilerTracePrivate::FSerializeExportScope::FSerializeExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 278 · function

```
FLoadTimeProfilerTracePrivate::FSerializeExportScope::FSerializeExportScope(const UObject * Object,uint64 SerialSize)
```

Границы Ctags · строки 278–284

```
280 Операция — UE_TRACE_LOG(LoadTime, BeginSerializeExport, LoadTimeChannel) << BeginSerializeExport.Cycle(FPlatformTime::Cycles64()) << BeginSerializeExport.Object(Object) << BeginSerializeExport.SerialSize(SerialSize)
```

<a id="sym-1241315"></a>

## FLoadTimeProfilerTracePrivate::FSerializeExportScope::~FSerializeExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 286 · function

```
FLoadTimeProfilerTracePrivate::FSerializeExportScope::~FSerializeExportScope()
```

Границы Ctags · строки 286–290

```
288 Операция — UE_TRACE_LOG(LoadTime, EndSerializeExport, LoadTimeChannel) << EndSerializeExport.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1241316"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadScope::FPostLoadScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 292 · function

```
FLoadTimeProfilerTracePrivate::FPostLoadScope::FPostLoadScope()
```

Передаёт управление UE_TRACE_LOG с аргументами LoadTime, BeginPostLoad, LoadTimeChannel. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 292–295

```
294 Вызывает UE_TRACE_LOG(LoadTime, BeginPostLoad, LoadTimeChannel)
```

<a id="sym-1241317"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadScope::~FPostLoadScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 297 · function

```
FLoadTimeProfilerTracePrivate::FPostLoadScope::~FPostLoadScope()
```

Передаёт управление UE_TRACE_LOG с аргументами LoadTime, EndPostLoad, LoadTimeChannel. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 297–300

```
299 Вызывает UE_TRACE_LOG(LoadTime, EndPostLoad, LoadTimeChannel)
```

<a id="sym-1241318"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::FPostLoadObjectScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 302 · function

```
FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::FPostLoadObjectScope(const UObject * Object)
```

Границы Ctags · строки 302–307

```
304 Операция — UE_TRACE_LOG(LoadTime, BeginPostLoadObject, LoadTimeChannel) << BeginPostLoadObject.Cycle(FPlatformTime::Cycles64()) << BeginPostLoadObject.Object(Object)
```

<a id="sym-1241319"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::~FPostLoadObjectScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTrace.cpp, строка 309 · function

```
FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::~FPostLoadObjectScope()
```

Границы Ctags · строки 309–313

```
311 Операция — UE_TRACE_LOG(LoadTime, EndPostLoadObject, LoadTimeChannel) << EndPostLoadObject.Cycle(FPlatformTime::Cycles64())
```

<a id="sym-1241320"></a>

## FLoadTimeProfilerTracePrivate::OutputStartAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 14 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputStartAsyncLoading()
```

Реализация для этой записи пока не установлена.

<a id="sym-1241321"></a>

## FLoadTimeProfilerTracePrivate::OutputSuspendAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 15 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputSuspendAsyncLoading()
```

Реализация для этой записи пока не установлена.

<a id="sym-1241322"></a>

## FLoadTimeProfilerTracePrivate::OutputResumeAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 16 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputResumeAsyncLoading()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241295)

<a id="sym-1241323"></a>

## FLoadTimeProfilerTracePrivate::OutputNewAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 17 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputNewAsyncPackage(const void * AsyncPackage)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241298)

<a id="sym-1241324"></a>

## FLoadTimeProfilerTracePrivate::OutputDestroyAsyncPackage

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 18 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputDestroyAsyncPackage(const void * AsyncPackage)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241299)

<a id="sym-1241325"></a>

## FLoadTimeProfilerTracePrivate::OutputNewLinker

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 19 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputNewLinker(const void * Linker)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241300)

<a id="sym-1241326"></a>

## FLoadTimeProfilerTracePrivate::OutputDestroyLinker

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 20 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputDestroyLinker(const void * Linker)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241301)

<a id="sym-1241327"></a>

## FLoadTimeProfilerTracePrivate::OutputBeginRequest

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 21 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputBeginRequest(uint64 RequestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1241328"></a>

## FLoadTimeProfilerTracePrivate::OutputEndRequest

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 22 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputEndRequest(uint64 RequestId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241297)

<a id="sym-1241329"></a>

## FLoadTimeProfilerTracePrivate::OutputPackageSummary

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 23 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputPackageSummary(const void * AsyncPackage,const FName & PackageName,uint32 TotalHeaderSize,uint32 ImportCount,uint32 ExportCount,int32 Priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1241330"></a>

## FLoadTimeProfilerTracePrivate::OutputAsyncPackageImportDependency

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 24 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputAsyncPackageImportDependency(const void * Package,const void * ImportedPackage)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241305)

<a id="sym-1241331"></a>

## FLoadTimeProfilerTracePrivate::OutputAsyncPackageRequestAssociation

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 25 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputAsyncPackageRequestAssociation(const void * AsyncPackage,uint64 RequestId)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241303)

<a id="sym-1241332"></a>

## FLoadTimeProfilerTracePrivate::OutputAsyncPackageLinkerAssociation

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 26 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputAsyncPackageLinkerAssociation(const void * AsyncPackage,const void * Linker)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241304)

<a id="sym-1241333"></a>

## FLoadTimeProfilerTracePrivate::OutputClassInfo

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 27 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputClassInfo(const UClass * Class,const FName & Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241306)

<a id="sym-1241334"></a>

## FLoadTimeProfilerTracePrivate::OutputClassInfo

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 28 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputClassInfo(const UClass * Class,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241307)

<a id="sym-1241335"></a>

## FLoadTimeProfilerTracePrivate::OutputBeginProcessSummary

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 29 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputBeginProcessSummary(const void * AsyncPackage)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241308)

<a id="sym-1241336"></a>

## FLoadTimeProfilerTracePrivate::OutputEndProcessSummary

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 30 · prototype

```
void FLoadTimeProfilerTracePrivate::OutputEndProcessSummary()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241309)

<a id="sym-1241337"></a>

## FLoadTimeProfilerTracePrivate::FProcessSummaryScope::FProcessSummaryScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 34 · prototype

```
FLoadTimeProfilerTracePrivate::FProcessSummaryScope::FProcessSummaryScope(const void * AsyncPackage)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241310)

<a id="sym-1241338"></a>

## FLoadTimeProfilerTracePrivate::FProcessSummaryScope::~FProcessSummaryScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 35 · prototype

```
FLoadTimeProfilerTracePrivate::FProcessSummaryScope::~FProcessSummaryScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241311)

<a id="sym-1241339"></a>

## FLoadTimeProfilerTracePrivate::FCreateExportScope::FCreateExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 40 · prototype

```
FLoadTimeProfilerTracePrivate::FCreateExportScope::FCreateExportScope(const void * AsyncPackage,const UObject * const * InObject)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241312)

<a id="sym-1241340"></a>

## FLoadTimeProfilerTracePrivate::FCreateExportScope::~FCreateExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 41 · prototype

```
FLoadTimeProfilerTracePrivate::FCreateExportScope::~FCreateExportScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241313)

<a id="sym-1241341"></a>

## FLoadTimeProfilerTracePrivate::FSerializeExportScope::FSerializeExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 49 · prototype

```
FLoadTimeProfilerTracePrivate::FSerializeExportScope::FSerializeExportScope(const UObject * Object,uint64 SerialSize)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241314)

<a id="sym-1241342"></a>

## FLoadTimeProfilerTracePrivate::FSerializeExportScope::~FSerializeExportScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 50 · prototype

```
FLoadTimeProfilerTracePrivate::FSerializeExportScope::~FSerializeExportScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241315)

<a id="sym-1241343"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadScope::FPostLoadScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 55 · prototype

```
FLoadTimeProfilerTracePrivate::FPostLoadScope::FPostLoadScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241316)

<a id="sym-1241344"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadScope::~FPostLoadScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 56 · prototype

```
FLoadTimeProfilerTracePrivate::FPostLoadScope::~FPostLoadScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241317)

<a id="sym-1241345"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::FPostLoadObjectScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 61 · prototype

```
FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::FPostLoadObjectScope(const UObject * Object)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241318)

<a id="sym-1241346"></a>

## FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::~FPostLoadObjectScope

Source/Runtime/CoreUObject/Private/Serialization/LoadTimeTracePrivate.h, строка 62 · prototype

```
FLoadTimeProfilerTracePrivate::FPostLoadObjectScope::~FPostLoadObjectScope()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241319)

<a id="sym-1241347"></a>

## FNullArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/NullArchive.h, строка 9 · function

```
FArchive & FNullArchive::operator <<(struct FObjectPtr & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 9–12

```
11 Возвращает *this
```

<a id="sym-1241348"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 11 · function

```
FArchive & FObjectReader::operator <<(FName & N)
```

Границы Ctags · строки 11–22

```
13 Объявляет — FNameEntryId ComparisonIndex;
14 Объявляет — FNameEntryId DisplayIndex;
15 Объявляет — int32 Number;
16 Вызывает ByteOrderSerialize(&ComparisonIndex, sizeof(ComparisonIndex))
17 Вызывает ByteOrderSerialize(&DisplayIndex, sizeof(DisplayIndex))
18 Вызывает ByteOrderSerialize(&Number, sizeof(Number))
20 Записывает в N значение FName(ComparisonIndex, DisplayIndex, Number)
21 Возвращает *this
```

<a id="sym-1241349"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 24 · function

```
FArchive & FObjectReader::operator <<(UObject * & Res)
```

Границы Ctags · строки 24–28

```
26 Вызывает ByteOrderSerialize(&Res, sizeof(Res))
27 Возвращает *this
```

<a id="sym-1241350"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 31 · function

```
FArchive & FObjectReader::operator <<(Verse::VCell * & Res)
```

Границы Ctags · строки 31–35

```
33 Вызывает ByteOrderSerialize(&Res, sizeof(Res))
34 Возвращает *this
```

<a id="sym-1241351"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 38 · function

```
FArchive & FObjectReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 38–42

```
40 Вызывает ByteOrderSerialize(&Value, sizeof(Value))
41 Возвращает *this
```

<a id="sym-1241352"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 44 · function

```
FArchive & FObjectReader::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 44–52

```
46 Объявляет — FArchive& Ar = *this;
47 Объявляет — FUniqueObjectGuid ID;
48 Операция — Ar << ID
50 Записывает в Value значение ID
51 Возвращает Ar
```

<a id="sym-1241353"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 54 · function

```
FArchive & FObjectReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 54–58

```
56 Вызывает Value.ResetWeakPtr()
57 Возвращает *this << Value.GetUniqueID()
```

<a id="sym-1241354"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 60 · function

```
FArchive & FObjectReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 60–64

```
62 Вызывает Value.SerializePath(*this)
63 Возвращает *this
```

<a id="sym-1241355"></a>

## FObjectReader::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 66 · function

```
FArchive & FObjectReader::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–69

```
68 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-1241356"></a>

## FObjectReader::GetArchiveName

Source/Runtime/CoreUObject/Private/Serialization/ObjectReader.cpp, строка 71 · function

```
FString FObjectReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FObjectReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает TEXT("FObjectReader")
```

<a id="sym-1241357"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 11 · function

```
FArchive & FObjectWriter::operator <<(class FName & N)
```

Границы Ctags · строки 11–20

```
13 Объявляет — FNameEntryId ComparisonIndex = N.GetComparisonIndex();
14 Объявляет — FNameEntryId DisplayIndex = N.GetDisplayIndex();
15 Объявляет — int32 Number = N.GetNumber();
16 Вызывает ByteOrderSerialize(&ComparisonIndex, sizeof(ComparisonIndex))
17 Вызывает ByteOrderSerialize(&DisplayIndex, sizeof(DisplayIndex))
18 Вызывает ByteOrderSerialize(&Number, sizeof(Number))
19 Возвращает *this
```

<a id="sym-1241358"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 22 · function

```
FArchive & FObjectWriter::operator <<(class UObject * & Res)
```

Границы Ctags · строки 22–26

```
24 Вызывает ByteOrderSerialize(&Res, sizeof(Res))
25 Возвращает *this
```

<a id="sym-1241359"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 29 · function

```
FArchive & FObjectWriter::operator <<(Verse::VCell * & Res)
```

Границы Ctags · строки 29–33

```
31 Вызывает ByteOrderSerialize(&Res, sizeof(Res))
32 Возвращает *this
```

<a id="sym-1241360"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 36 · function

```
FArchive & FObjectWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 36–40

```
38 Вызывает ByteOrderSerialize(&Value, sizeof(Value))
39 Возвращает *this
```

<a id="sym-1241361"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 42 · function

```
FArchive & FObjectWriter::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 42–46

```
44 Объявляет — FUniqueObjectGuid ID = Value.GetUniqueID();
45 Возвращает *this << ID
```

<a id="sym-1241362"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 48 · function

```
FArchive & FObjectWriter::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 48–51

```
50 Возвращает *this << Value.GetUniqueID()
```

<a id="sym-1241363"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 53 · function

```
FArchive & FObjectWriter::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 53–57

```
55 Вызывает Value.SerializePath(*this)
56 Возвращает *this
```

<a id="sym-1241364"></a>

## FObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 59 · function

```
FArchive & FObjectWriter::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–62

```
61 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-1241365"></a>

## FObjectWriter::GetArchiveName

Source/Runtime/CoreUObject/Private/Serialization/ObjectWriter.cpp, строка 64 · function

```
FString FObjectWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FObjectWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TEXT("FObjectWriter")
```

<a id="sym-1241366"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPackageStore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1241367"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 30 · function

```
const TCHAR * LexToString(EPackageStoreEntryStatus PackageLoader)
```

AST · строки 30–43

```
32 Выбор ветви — switch (PackageLoader)
34   Ветка EPackageStoreEntryStatus::None
34     Возвращает TEXT("None")
35   Ветка EPackageStoreEntryStatus::Missing
35     Возвращает TEXT("Missing")
36   Ветка EPackageStoreEntryStatus::NotInstalled
36     Возвращает TEXT("NotInstalled")
37   Ветка EPackageStoreEntryStatus::Pending
37     Возвращает TEXT("Pending")
38   Ветка EPackageStoreEntryStatus::Ok
38     Возвращает TEXT("Ok")
39   Ветка default
40     Вызывает checkNoEntry()
41     Возвращает TEXT("Not Implemented")
```

<a id="sym-1241368"></a>

## FLinkerLoadPackageStoreBackend::~FLinkerLoadPackageStoreBackend

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 52 · function

```
FLinkerLoadPackageStoreBackend::~FLinkerLoadPackageStoreBackend()
```

AST · строки 52–61

```
54 Если (OnAssetRemovedHandle.IsValid())
56   Если (IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr())
58     Вызывает AssetRegistry->UnregisterOnAssetsRemovedDelegate(OnAssetRemovedHandle)
```

<a id="sym-1241369"></a>

## FLinkerLoadPackageStoreBackend::OnAssetsRemoved

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 63 · function

```
void FLinkerLoadPackageStoreBackend::OnAssetsRemoved(TConstArrayView<FAssetData> RemovedAssets)
```

AST · строки 63–73

```
65 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FLinkerLoadPackageStoreBackend::OnAssetsRemoved)
66 Объявляет — const int32 MinBatchSize = 64;
67 Вызывает ParallelFor(TEXT("FLinkerLoadPackageStoreBackend::OnAssetsRemoved_PF"), RemovedAssets.Num(), MinBatchSize, [this, &RemovedAssets](int Index) { const FAssetData& AssetData = RemovedAssets[Index]; FPackageId PackageId = FPackageId::FromName(AssetData.PackageName); PackageStoreCache.Remove(PackageId); })
```

<a id="sym-1241370"></a>

## FLinkerLoadPackageStoreBackend::OnAssetsRemoved::__anon8477277d0102

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 68 · function

```
FLinkerLoadPackageStoreBackend::OnAssetsRemoved::__anon8477277d0102(int Index)
```

Лямбда AST · строки 68–72

```
67 Захват лямбды — [this, &RemovedAssets]
69 Объявляет — const FAssetData& AssetData = RemovedAssets[Index];
70 Объявляет — FPackageId PackageId = FPackageId::FromName(AssetData.PackageName);
71 Вызывает PackageStoreCache.Remove(PackageId)
```

<a id="sym-1241371"></a>

## FLinkerLoadPackageStoreBackend::OnMounted

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 75 · function

```
void FLinkerLoadPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext>)
```

AST · строки 75–88

```
78 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this]() { if (IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr()) { AssetRegistry->RegisterOnAssetsRemovedDelegate([this](TConstArrayView<FAssetData> RemovedAssets) { OnAssetsRemoved(RemovedAssets); } , OnAssetRemovedHandle); } })
```

<a id="sym-1241372"></a>

## FLinkerLoadPackageStoreBackend::OnMounted::__anon8477277d0202

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 79 · function

```
FLinkerLoadPackageStoreBackend::OnMounted::__anon8477277d0202()
```

Лямбда AST · строки 79–87

```
78 Захват лямбды — [this]
80 Если (IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr())
82   Вызывает AssetRegistry->RegisterOnAssetsRemovedDelegate([this](TConstArrayView<FAssetData> RemovedAssets) { OnAssetsRemoved(RemovedAssets); } , OnAssetRemovedHandle)
```

<a id="sym-1241373"></a>

## FLinkerLoadPackageStoreBackend::OnMounted::__anon8477277d0202::__anon8477277d0302

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 83 · function

```
FLinkerLoadPackageStoreBackend::OnMounted::__anon8477277d0202::__anon8477277d0302(TConstArrayView<FAssetData> RemovedAssets)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает OnAssetsRemoved(RemovedAssets)
```

<a id="sym-1241374"></a>

## FLinkerLoadPackageStoreBackend::GetSupportedLoaders

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 90 · function

```
EPackageLoader FLinkerLoadPackageStoreBackend::GetSupportedLoaders()
```

AST · строки 90–93

```
92 Возвращает EPackageLoader::LinkerLoad
```

<a id="sym-1241375"></a>

## FLinkerLoadPackageStoreBackend::BeginRead

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 95 · function

```
void FLinkerLoadPackageStoreBackend::BeginRead()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1241376"></a>

## FLinkerLoadPackageStoreBackend::EndRead

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 99 · function

```
void FLinkerLoadPackageStoreBackend::EndRead()
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-1241377"></a>

## FLinkerLoadPackageStoreBackend::GetPackageStoreEntryEx

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 103 · function

```
EPackageStoreEntryStatus FLinkerLoadPackageStoreBackend::GetPackageStoreEntryEx(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry,FPackagePath * OutPackagePath)
```

AST · строки 103–170

```
105 Объявляет — EPackageStoreEntryStatus Status = EPackageStoreEntryStatus::Missing;
106 Объявляет — bool bCacheHit = PackageStoreCache.FindAndApply(PackageId, [&](const FPackageStoreEntry& Entry) { if (Entry.LoaderType == EPackageLoader::LinkerLoad) { OutPackageStoreEntry = Entry; // can't get the package path without a name! (which is valid for cooked flows) if (OutPackagePath && !PackageName.IsNone()) { *OutPackagePath = FPackagePath::FromPackageNameUnchecked(PackageName); OutPackagePath->SetHeaderExtension(OutPackageStoreEntry.PackageExtension); } Status = EPackageStoreEntryStatus::Ok; } else { Status = EPackageStoreEntryStatus::Missing; } });
125 Если (bCacheHit)
127   Возвращает Status
130 Если (PackageName.IsNone())
132   Возвращает EPackageStoreEntryStatus::Missing
135 Ветка препроцессора — #if WITH_EDITORONLY_DATA
141   Объявляет — constexpr bool bMatchCaseOnDisk = true;
142   Ветка препроцессора — #else
143     Объявляет — constexpr bool bMatchCaseOnDisk = false;
146 Объявляет — FPackagePath LocalPackagePath;
147 Объявляет — FPackagePath* PackagePath = OutPackagePath ? OutPackagePath : &LocalPackagePath;
149 Записывает в *PackagePath значение FPackagePath::FromPackageNameUnchecked(PackageName)
151 Если (FPackageName::DoesPackageExistEx(*PackagePath, FPackageName::EPackageLocationFilter::FileSystem, bMatchCaseOnDisk, PackagePath) != FPackageName::EPackageLocationFilter::None)
154   Записывает в OutPackageStoreEntry.LoaderType значение EPackageLoader::LinkerLoad
155   Записывает в OutPackageStoreEntry.PackageExtension значение PackagePath->GetHeaderExtension()
156   Вызывает check(OutPackageStoreEntry.PackageExtension != EPackageExtension::Unspecified)
158   Ветка препроцессора — #if WITH_EDITORONLY_DATA
159     Записывает в OutPackageStoreEntry.LinkerLoadCaseCorrectedPackageName значение PackagePath->GetPackageFName()
162   Вызывает PackageStoreCache.Add(PackageId, OutPackageStoreEntry)
163   Возвращает EPackageStoreEntryStatus::Ok
169 Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1241378"></a>

## FLinkerLoadPackageStoreBackend::GetPackageStoreEntryEx::__anon8477277d0402

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 108 · function

```
FLinkerLoadPackageStoreBackend::GetPackageStoreEntryEx::__anon8477277d0402(const FPackageStoreEntry& Entry)
```

Лямбда AST · строки 108–124

```
107 Захват лямбды — [&]
109 Если (Entry.LoaderType == EPackageLoader::LinkerLoad)
111   Записывает в OutPackageStoreEntry значение Entry
113   Если (OutPackagePath && !PackageName.IsNone())
115     Записывает в *OutPackagePath значение FPackagePath::FromPackageNameUnchecked(PackageName)
116     Вызывает OutPackagePath->SetHeaderExtension(OutPackageStoreEntry.PackageExtension)
118   Записывает в Status значение EPackageStoreEntryStatus::Ok
120 Иначе
122   Записывает в Status значение EPackageStoreEntryStatus::Missing
```

<a id="sym-1241379"></a>

## FLinkerLoadPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 172 · function

```
EPackageStoreEntryStatus FLinkerLoadPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

Возвращает результат GetPackageStoreEntryEx с аргументами PackageId, PackageName, OutPackageStoreEntry, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает GetPackageStoreEntryEx(PackageId, PackageName, OutPackageStoreEntry, nullptr)
```

<a id="sym-1241380"></a>

## FLinkerLoadPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 177 · function

```
bool FLinkerLoadPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-1241381"></a>

## FHybridPackageStoreBackend::FHybridPackageStoreBackend

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 198 · function

```
FHybridPackageStoreBackend::FHybridPackageStoreBackend(TSharedPtr<IPackageStoreBackend> InLoosePackageStore,TSharedPtr<IPackageStoreBackend> InCookedPackageStore)
```

AST · строки 198–202

```
199 Инициализирует — : LoosePackageStore(InLoosePackageStore) , CookedPackageStore(InCookedPackageStore)
201 Пустое тело функции.
```

<a id="sym-1241382"></a>

## FHybridPackageStoreBackend::GetSupportedLoaders

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 204 · function

```
EPackageLoader FHybridPackageStoreBackend::GetSupportedLoaders()
```

AST · строки 204–207

```
206 Возвращает EPackageLoader::LinkerLoad | EPackageLoader::Zen
```

<a id="sym-1241383"></a>

## FHybridPackageStoreBackend::OnMounted

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 209 · function

```
void FHybridPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext>)
```

AST · строки 209–212

```
210 Пустое тело функции.
```

<a id="sym-1241384"></a>

## FHybridPackageStoreBackend::BeginRead

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 214 · function

```
void FHybridPackageStoreBackend::BeginRead()
```

AST · строки 214–218

```
216 Вызывает LoosePackageStore->BeginRead()
217 Вызывает CookedPackageStore->BeginRead()
```

<a id="sym-1241385"></a>

## FHybridPackageStoreBackend::EndRead

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 220 · function

```
void FHybridPackageStoreBackend::EndRead()
```

AST · строки 220–224

```
222 Вызывает LoosePackageStore->EndRead()
223 Вызывает CookedPackageStore->EndRead()
```

<a id="sym-1241386"></a>

## FHybridPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 226 · function

```
bool FHybridPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Возвращает результат CookedPackageStore->GetPackageRedirectInfo с аргументами PackageId, OutSourcePackageName, OutRedirectedToPackageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает CookedPackageStore->GetPackageRedirectInfo(PackageId, OutSourcePackageName, OutRedirectedToPackageId)
```

<a id="sym-1241387"></a>

## FHybridPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 231 · function

```
EPackageStoreEntryStatus FHybridPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 231–309

```
233 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HybridCookedEditor_GetPackageStoreEntry)
235 Объявляет — EPackageStoreEntryStatus InnerStatus = EPackageStoreEntryStatus::Missing;
237 Объявляет — bool bAllowZenLoad = true;
239 Если (ForcedLoosePackages.Contains(PackageId))
241   Записывает в bAllowZenLoad значение false
243 Иначе
246   Объявляет — FAssetPackageData AssetPackageData;
247   Объявляет — UE::AssetRegistry::EExists Result = UE::AssetRegistry::EExists::Unknown;
248   Объявляет — IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr();
249   Если (ensureMsgf(AssetRegistry, TEXT("It's expected we always have an AssetRegistry after Engine init when using Hybrid PackageStore")))
251     Записывает в Result значение AssetRegistry->TryGetAssetPackageData(PackageName, AssetPackageData)
262   Если (Result == UE::AssetRegistry::EExists::Exists && !AssetPackageData.IsReadOnly())
264     Записывает в bAllowZenLoad значение false
266   Если (Result == UE::AssetRegistry::EExists::Unknown)
268     Объявляет — FPackageStoreEntry TempLooseEntry;
269     Объявляет — FPackagePath TempPath;
270     Объявляет — TSharedPtr<FLinkerLoadPackageStoreBackend> LinkerLoadStore = StaticCastSharedPtr<FLinkerLoadPackageStoreBackend>(LoosePackageStore);
273     Если (LinkerLoadStore->GetPackageStoreEntryEx(PackageId, PackageName, TempLooseEntry, &TempPath) == EPackageStoreEntryStatus::Ok)
276       Если (!TempPath.IsEmpty())
278         Объявляет — const bool bIsReadOnly = PackageName == NAME_None || FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*TempPath.GetLocalFullPath());
279         Если (!bIsReadOnly)
282           Записывает в OutPackageStoreEntry значение TempLooseEntry
285           Записывает в InnerStatus значение EPackageStoreEntryStatus::Ok
286           Записывает в bAllowZenLoad значение false
292   Вызывает UE_LOGF(LogPackageStore, Verbose, "Hybrid Cooked Editor Discovery: Package: %ls, AssetPackageData.Exists: %d, bAllowZen: %d", *PackageName.ToString(), (int)Result, bAllowZenLoad)
296 Если (bAllowZenLoad)
298   Записывает в InnerStatus значение CookedPackageStore->GetPackageStoreEntry(PackageId, PackageName, OutPackageStoreEntry)
301 Если (InnerStatus == EPackageStoreEntryStatus::Missing)
304   Записывает в OutPackageStoreEntry значение {}
305   Записывает в InnerStatus значение LoosePackageStore->GetPackageStoreEntry(PackageId, PackageName, OutPackageStoreEntry)
308 Возвращает InnerStatus
```

<a id="sym-1241388"></a>

## FHybridPackageStoreBackend::ForceLoadPackageAsLoose

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 311 · function

```
void FHybridPackageStoreBackend::ForceLoadPackageAsLoose(FPackageId PackageId)
```

Передаёт управление ForcedLoosePackages.Add с аргументами PackageId. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает ForcedLoosePackages.Add(PackageId)
```

<a id="sym-1241389"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 322 · function

```
FArchive & operator <<(FArchive & Ar,FPackageStoreEntryResource & PackageStoreEntry)
```

Границы Ctags · строки 322–339

```
324 Объявляет — uint32 Flags = static_cast<uint32>(PackageStoreEntry.Flags);
326 Операция — Ar << Flags
327 Операция — Ar << PackageStoreEntry.PackageName
328 Операция — Ar << PackageStoreEntry.ImportedPackageIds
329 Операция — Ar << PackageStoreEntry.OptionalSegmentImportedPackageIds
330 Операция — Ar << PackageStoreEntry.SoftPackageReferences
332 Если (Ar.IsLoading())
334   Записывает в PackageStoreEntry.PackageId значение FPackageId::FromName(PackageStoreEntry.PackageName)
335   Записывает в PackageStoreEntry.Flags значение static_cast<EPackageStoreEntryFlags>(Flags)
338 Возвращает Ar
```

<a id="sym-1241390"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 341 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FPackageStoreEntryResource & PackageStoreEntry)
```

Границы Ctags · строки 341–391

```
343 Вызывает Writer.BeginObject()
345 Операция — Writer << "flags" << static_cast<uint32>(PackageStoreEntry.Flags)
346 Операция — Writer << "packagename" << PackageStoreEntry.PackageName.ToString()
348 Если (PackageStoreEntry.ImportedPackageIds.Num())
350   Вызывает Writer.BeginArray("importedpackageids")
351   Перебор — for (const FPackageId& ImportedPackageId : PackageStoreEntry.ImportedPackageIds)
353     Операция — Writer << ImportedPackageId.Value()
355   Вызывает Writer.EndArray()
358 Если (PackageStoreEntry.ShaderMapHashes.Num())
360   Вызывает Writer.BeginArray("shadermaphashes")
361   Перебор — for (const FShaderHash& ShaderMapHash : PackageStoreEntry.ShaderMapHashes)
363     Операция — Writer << ShaderMapHash.ToString()
365   Вызывает Writer.EndArray()
368 Если (PackageStoreEntry.OptionalSegmentImportedPackageIds.Num())
370   Вызывает Writer.BeginArray("optionalsegmentimportedpackageids")
371   Перебор — for (const FPackageId& ImportedPackageId : PackageStoreEntry.OptionalSegmentImportedPackageIds)
373     Операция — Writer << ImportedPackageId.Value()
375   Вызывает Writer.EndArray()
378 Если (PackageStoreEntry.SoftPackageReferences.Num())
380   Вызывает Writer.BeginArray("softpackagereferences")
381   Перебор — for (const FPackageId& SoftRef : PackageStoreEntry.SoftPackageReferences)
383     Операция — Writer << SoftRef.Value()
385   Вызывает Writer.EndArray()
388 Вызывает Writer.EndObject()
390 Возвращает Writer
```

<a id="sym-1241391"></a>

## FPackageStoreEntryResource::FromCbObject

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 393 · function

```
FPackageStoreEntryResource FPackageStoreEntryResource::FromCbObject(FCbObjectView Obj)
```

AST · строки 393–435

```
395 Объявляет — FPackageStoreEntryResource Entry;
397 Записывает в Entry.Flags значение static_cast<EPackageStoreEntryFlags>(Obj["flags"].AsUInt32())
398 Записывает в Entry.PackageName значение FName(Obj["packagename"].AsString())
399 Записывает в Entry.PackageId значение FPackageId::FromName(Entry.PackageName)
401 Если (Obj["importedpackageids"])
403   Перебор — for (FCbFieldView ArrayField : Obj["importedpackageids"])
405     Вызывает Entry.ImportedPackageIds.Add(FPackageId::FromValue(ArrayField .AsUInt64()))
409 Если (Obj["shadermaphashes"])
411   Перебор — for (FCbFieldView& ArrayField : Obj["shadermaphashes"].AsArrayView())
413     Объявляет — FShaderHash& ShaderMapHash = Entry.ShaderMapHashes.AddDefaulted_GetRef();
414     Вызывает ShaderMapHash.FromString(FUTF8ToTCHAR(ArrayField.AsString()))
418 Если (Obj["optionalsegmentimportedpackageids"])
420   Перебор — for (FCbFieldView ArrayField : Obj["optionalsegmentimportedpackageids"])
422     Вызывает Entry.OptionalSegmentImportedPackageIds.Add(FPackageId::FromValue(ArrayField.AsUInt64()))
426 Если (Obj["softpackagereferences"])
428   Перебор — for (FCbFieldView ArrayField : Obj["softpackagereferences"])
430     Вызывает Entry.SoftPackageReferences.Add(FPackageId::FromValue(ArrayField.AsUInt64()))
434 Возвращает Entry
```

<a id="sym-1241392"></a>

## FPackageStoreEntryResource::CreateEmptyPackage

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 437 · function

```
FPackageStoreEntryResource FPackageStoreEntryResource::CreateEmptyPackage(FName PackageName,bool bHasCookError)
```

AST · строки 437–444

```
439 Объявляет — FPackageStoreEntryResource Entry;
440 Записывает в Entry.PackageName значение PackageName
441 Записывает в Entry.PackageId значение FPackageId::FromName(PackageName)
442 Записывает в Entry.Flags значение bHasCookError ? EPackageStoreEntryFlags::HasCookError : EPackageStoreEntryFlags::None
443 Возвращает Entry
```

<a id="sym-1241393"></a>

## FPackageStoreReadScope::FPackageStoreReadScope

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 448 · function

```
FPackageStoreReadScope::FPackageStoreReadScope(FPackageStore & InPackageStore)
```

AST · строки 448–459

```
449 Инициализирует — : PackageStore(InPackageStore)
451 Если (!PackageStore.ThreadReadCount)
453   Перебор — for (const FPackageStore::FBackendAndPriority& Backend : PackageStore.Backends)
455     Вызывает Backend.Value->BeginRead()
458 Операция — ++PackageStore.ThreadReadCount
```

<a id="sym-1241394"></a>

## FPackageStoreReadScope::~FPackageStoreReadScope

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 461 · function

```
FPackageStoreReadScope::~FPackageStoreReadScope()
```

AST · строки 461–471

```
463 Вызывает check(PackageStore.ThreadReadCount > 0)
464 Если (--PackageStore.ThreadReadCount == 0)
466   Перебор — for (const FPackageStore::FBackendAndPriority& Backend : PackageStore.Backends)
468     Вызывает Backend.Value->EndRead()
```

<a id="sym-1241395"></a>

## FPackageStore::FPackageStore

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 473 · function

```
FPackageStore::FPackageStore()
```

AST · строки 473–507

```
474 Инициализирует — : BackendContext(MakeShared<FPackageStoreBackendContext>())
476 Объявляет — auto SetupLinkerLoadBackend = [this]() { // if loose file loading is enabled, make the package store that manages looking on disk for loose packages (cooked or uncooked) if (FAsyncLoadingThreadSettings::Get().bLooseFileLoadingEnabled) { LinkerLoadBackend = MakeShared<FLinkerLoadPackageStoreBackend>(); if (LinkerLoadBackend) { bool bLooseTakesPrecedence = false; // non-hybrid editors prefer loose over cooked, but editor -game would prefer cooked, if there was a way for // it to load cooked data without hybred if (GIsEditor) { bLooseTakesPrecedence = true; } // since most package stores are prio 0, we use -1 or 1 to put the loose store above or below the default, // depending on which order we prefer Mount(LinkerLoadBackend.ToSharedRef(), bLooseTakesPrecedence ? 1 : -1); } } };
498 Если (GConfig && GConfig->IsReadyForUse())
500   Вызывает SetupLinkerLoadBackend()
502 Иначе
505   Вызывает FCoreDelegates::TSConfigReadyForUse().AddLambda(SetupLinkerLoadBackend)
```

<a id="sym-1241396"></a>

## FPackageStore::FPackageStore::__anon8477277d0602

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 477 · function

```
FPackageStore::FPackageStore::__anon8477277d0602()
```

Лямбда AST · строки 477–496

```
476 Захват лямбды — [this]
479 Если (FAsyncLoadingThreadSettings::Get().bLooseFileLoadingEnabled)
481   Записывает в LinkerLoadBackend значение MakeShared<FLinkerLoadPackageStoreBackend>()
482   Если (LinkerLoadBackend)
484     Объявляет — bool bLooseTakesPrecedence = false;
487     Если (GIsEditor)
489       Записывает в bLooseTakesPrecedence значение true
493     Вызывает Mount(LinkerLoadBackend.ToSharedRef(), bLooseTakesPrecedence ? 1 : -1)
```

<a id="sym-1241397"></a>

## FPackageStore::Get

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 509 · function

```
FPackageStore & FPackageStore::Get()
```

Границы Ctags · строки 509–513

```
511 Объявляет — static FPackageStore Instance;
512 Возвращает Instance
```

<a id="sym-1241398"></a>

## FPackageStore::Mount

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 516 · function

```
void FPackageStore::Mount(TSharedRef<IPackageStoreBackend> Backend,int32 Priority)
```

AST · строки 516–563

```
518 Вызывает check(IsInGameThread())
520 Ветка препроцессора — #if WITH_EDITOR
523   Если (IsRunningHybridCookedEditor())
525     Если (!HybridBackend)
528       Объявляет — TSharedPtr<IPackageStoreBackend> LinkerLoad = LinkerLoadBackend;
529       Если (!LinkerLoad && !!(Backend->GetSupportedLoaders() & EPackageLoader::LinkerLoad))
531         Записывает в LinkerLoad значение Backend
533       Объявляет — TSharedPtr<IPackageStoreBackend> Zen;
534       Если (!!(Backend->GetSupportedLoaders() & EPackageLoader::Zen))
536         Записывает в Zen значение Backend
538       Если (!Zen && Backends.Num() > 0 && !!(Backends[0].Value->GetSupportedLoaders() & EPackageLoader::Zen))
540         Записывает в Zen значение Backends[0].Value
543       Если (LinkerLoad.IsValid() && Zen.IsValid())
546         Вызывает Backends.RemoveAll([LinkerLoad, Zen](const FBackendAndPriority& Pair) { return Pair.Value == LinkerLoad || Pair.Value == Zen; })
549         Записывает в HybridBackend значение MakeShared<FHybridPackageStoreBackend>(LinkerLoad, Zen)
550         Вызывает Mount(HybridBackend.ToSharedRef(), Priority)
553         Вызывает Backend->OnMounted(BackendContext)
554         Завершает вызов без значения
560 Объявляет — int32 Index = Algo::LowerBoundBy(Backends, Priority, &FBackendAndPriority::Key, TGreater<>());
561 Вызывает Backends.Insert(MakeTuple(Priority, Backend), Index)
562 Вызывает Backend->OnMounted(BackendContext)
```

<a id="sym-1241399"></a>

## FPackageStore::Mount::__anon8477277d0702

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 546 · function

```
FPackageStore::Mount::__anon8477277d0702(const FBackendAndPriority& Pair)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [LinkerLoad, Zen]
546 Возвращает Pair.Value == LinkerLoad || Pair.Value == Zen
```

<a id="sym-1241400"></a>

## FPackageStore::GetPackageStoreEntry

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 565 · function

```
EPackageStoreEntryStatus FPackageStore::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 565–581

```
567 Вызывает check(ThreadReadCount)
568 Перебор — for (const FBackendAndPriority& Backend : Backends)
570   Объявляет — EPackageStoreEntryStatus Status = Backend.Value->GetPackageStoreEntry(PackageId, PackageName, OutPackageStoreEntry);
571   Объявляет — const bool bContinueSearch = Status == EPackageStoreEntryStatus::None || Status == EPackageStoreEntryStatus::Missing;
573   Если (!bContinueSearch)
575     Вызывает checkSlow((Backend.Value->GetSupportedLoaders() & OutPackageStoreEntry.LoaderType))
576     Возвращает Status
580 Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1241401"></a>

## FPackageStore::GetPackageRedirectInfo

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 583 · function

```
bool FPackageStore::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

AST · строки 583–594

```
585 Вызывает check(ThreadReadCount)
586 Перебор — for (const FBackendAndPriority& Backend : Backends)
588   Если (Backend.Value->GetPackageRedirectInfo(PackageId, OutSourcePackageName, OutRedirectedToPackageId))
590     Возвращает true
593 Возвращает false
```

<a id="sym-1241402"></a>

## FPackageStore::GetSoftReferences

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 596 · function

```
TConstArrayView<uint32> FPackageStore::GetSoftReferences(FPackageId PackageId,TConstArrayView<FPackageId> & OutPackageIds)
```

AST · строки 596–607

```
598 Вызывает check(ThreadReadCount)
599 Перебор — for (const FBackendAndPriority& Backend : Backends)
601   Если (TConstArrayView<uint32> SoftRefs = Backend.Value->GetSoftReferences(PackageId, OutPackageIds); !SoftRefs.IsEmpty())
603     Возвращает SoftRefs
606 Возвращает TConstArrayView<uint32>()
```

<a id="sym-1241403"></a>

## FPackageStore::OnPendingEntriesAdded

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 609 · function

```
FPackageStoreBackendContext::FPendingEntriesAddedEvent & FPackageStore::OnPendingEntriesAdded()
```

Границы Ctags · строки 609–612

```
611 Возвращает BackendContext->PendingEntriesAdded
```

<a id="sym-1241404"></a>

## FPackageStore::HasAnyBackendsMounted

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 614 · function

```
bool FPackageStore::HasAnyBackendsMounted() const
```

AST · строки 614–617

```
616 Возвращает !Backends.IsEmpty()
```

<a id="sym-1241405"></a>

## FPackageStore::IterateBackends

Source/Runtime/CoreUObject/Private/Serialization/PackageStore.cpp, строка 619 · function

```
void FPackageStore::IterateBackends(FVisitPackageStoreBackend && Visit)
```

AST · строки 619–631

```
621 Вызывает check(ThreadReadCount)
622 Вызывает check(Visit != nullptr)
624 Перебор — for (const FBackendAndPriority& Backend : Backends)
626   Если (Visit(*Backend.Value) == false)
628     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1241406"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPackageWriter,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1241407"></a>

## IoBufferToSharedBuffer

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 10 · function

```
FSharedBuffer IoBufferToSharedBuffer(const FIoBuffer & InBuffer)
```

AST · строки 10–17

```
12 Вызывает InBuffer.EnsureOwned()
13 Объявляет — const uint64 DataSize = InBuffer.DataSize();
14 Объявляет — FIoBuffer MutableBuffer(InBuffer);
15 Объявляет — uint8* DataPtr = MutableBuffer.Release().ValueOrDie();
16 Возвращает FSharedBuffer::TakeOwnership(DataPtr, DataSize, FMemory::Free)
```

<a id="sym-1241408"></a>

## FPackageWriterRecords::BeginPackage

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 19 · function

```
void FPackageWriterRecords::BeginPackage(FPackage * Record,const IPackageWriter::FBeginPackageInfo & Info)
```

AST · строки 19–29

```
21 Вызывает checkf(Record, TEXT("TPackageWriterToSharedBuffer ConstructRecord must return non-null"))
23 Объявляет — FWriteScopeLock MapScopeLock(MapLock);
24 Объявляет — TUniquePtr<FPackage>& Existing = Map.FindOrAdd(Info.PackageName);
25 Вызывает checkf(!Existing, TEXT("IPackageWriter->BeginPackage must not be called twice without calling CommitPackage."))
26 Вызывает Existing.Reset(Record)
28 Записывает в Record->Begin значение Info
```

<a id="sym-1241409"></a>

## FPackageWriterRecords::WritePackageData

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 31 · function

```
void FPackageWriterRecords::WritePackageData(const IPackageWriter::FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

AST · строки 31–51

```
34 Объявляет — FPackage& Record = FindRecordChecked(Info.PackageName);
35 Объявляет — int64 DataSize = ExportsArchive.TotalSize();
36 Вызывает checkf(DataSize > 0, TEXT("IPackageWriter->WritePackageData must not be called with an empty ExportsArchive"))
37 Вызывает checkf(static_cast<uint64>(DataSize) >= Info.HeaderSize, TEXT("IPackageWriter->WritePackageData must not be called with HeaderSize > ExportsArchive.TotalSize"))
39 Если (Record.Packages.FindByPredicate( [&Info](const FWritePackage& Existing) { return Existing.Info.MultiOutputIndex == Info.MultiOutputIndex; }))
42   Вызывает UE_LOGF(LogPackageWriter, Error, "PackageWriter->WritePackageData called more than once for package (Package: %ls). Ignoring second value.", *Info.PackageName.ToString())
45   Завершает вызов без значения
48 Объявляет — FSharedBuffer Buffer = FSharedBuffer::TakeOwnership(ExportsArchive.ReleaseOwnership(), DataSize, FMemory::Free);
50 Вызывает Record.Packages.Insert(FWritePackage{ Info, MoveTemp(Buffer), FileRegions }, Info.MultiOutputIndex)
```

<a id="sym-1241410"></a>

## FPackageWriterRecords::WritePackageData::__anonefa4d7610102

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 40 · function

```
FPackageWriterRecords::WritePackageData::__anonefa4d7610102(const FWritePackage& Existing)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [&Info]
40 Возвращает Existing.Info.MultiOutputIndex == Info.MultiOutputIndex
```

<a id="sym-1241411"></a>

## FPackageWriterRecords::WriteBulkData

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 53 · function

```
void FPackageWriterRecords::WriteBulkData(const IPackageWriter::FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

AST · строки 53–58

```
56 Объявляет — FPackage& Record = FindRecordChecked(Info.PackageName);
57 Вызывает Record.BulkDatas.Add(FBulkData{ Info, IoBufferToSharedBuffer(BulkData), FileRegions })
```

<a id="sym-1241412"></a>

## FPackageWriterRecords::WriteAdditionalFile

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 60 · function

```
void FPackageWriterRecords::WriteAdditionalFile(const IPackageWriter::FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

AST · строки 60–74

```
63 Объявляет — FPackage& Record = FindRecordChecked(Info.PackageName);
64 Объявляет — FAdditionalFile& AdditionalFile = Record.AdditionalFiles.Add_GetRef(FAdditionalFile{ Info, IoBufferToSharedBuffer(FileData) });
65 Объявляет — FIoChunkId ChunkId = CreateExternalFileChunkId(AdditionalFile.Info.Filename);
66 Если (AdditionalFile.Info.ChunkId.IsValid() && AdditionalFile.Info.ChunkId != ChunkId)
68   Вызывает UE_LOGF(LogPackageWriter, Warning, "PackageWriter->WriteAdditionalFile called with an unexpected chunkid: Should match CreateExternalFileChunkId (Package: %ls Filename: %ls)", *Info.PackageName.ToString(), *AdditionalFile.Info.Filename)
70 Иначе
72   Записывает в AdditionalFile.Info.ChunkId значение ChunkId
```

<a id="sym-1241413"></a>

## FPackageWriterRecords::WriteLinkerAdditionalData

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 76 · function

```
void FPackageWriterRecords::WriteLinkerAdditionalData(const IPackageWriter::FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

AST · строки 76–82

```
79 Объявляет — FPackage& Record = FindRecordChecked(Info.PackageName);
80 Вызывает Record.LinkerAdditionalDatas.Add( FLinkerAdditionalData{ Info, IoBufferToSharedBuffer(Data), FileRegions })
```

<a id="sym-1241414"></a>

## FPackageWriterRecords::WritePackageTrailer

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 84 · function

```
void FPackageWriterRecords::WritePackageTrailer(const IPackageWriter::FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

AST · строки 84–96

```
86 Объявляет — FPackage& Record = FindRecordChecked(Info.PackageName);
87 Если (Record.PackageTrailers.FindByPredicate([&Info](const FPackageTrailer& Existing) { return Existing.Info.MultiOutputIndex == Info.MultiOutputIndex; }))
89   Вызывает UE_LOGF(LogPackageWriter, Error, "PackageWriter->WritePackageTrailer called more than once for package (Package: %ls). Ignoring second value.", *Info.PackageName.ToString())
92   Завершает вызов без значения
95 Вызывает Record.PackageTrailers.Emplace(FPackageTrailer { Info, IoBufferToSharedBuffer(Data) })
```

<a id="sym-1241415"></a>

## FPackageWriterRecords::WritePackageTrailer::__anonefa4d7610202

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 87 · function

```
FPackageWriterRecords::WritePackageTrailer::__anonefa4d7610202(const FPackageTrailer& Existing)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [&Info]
87 Возвращает Existing.Info.MultiOutputIndex == Info.MultiOutputIndex
```

<a id="sym-1241416"></a>

## FPackageWriterRecords::FindRecordChecked

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 98 · function

```
FPackageWriterRecords::FPackage & FPackageWriterRecords::FindRecordChecked(FName InPackageName) const
```

Границы Ctags · строки 98–108

```
100 Объявляет — const TUniquePtr<FPackage>* Record;
102 Объявляет — FReadScopeLock MapScopeLock(MapLock);
103 Записывает в Record значение Map.Find(InPackageName)
105 Вызывает checkf(Record && *Record, TEXT("IPackageWriter->BeginPackage must be called before any other functions on IPackageWriter"))
107 Возвращает **Record
```

<a id="sym-1241417"></a>

## FPackageWriterRecords::FindAndRemoveRecordChecked

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 110 · function

```
TUniquePtr<FPackageWriterRecords::FPackage> FPackageWriterRecords::FindAndRemoveRecordChecked(FName InPackageName)
```

AST · строки 110–119

```
112 Объявляет — TUniquePtr<FPackage> Record;
114 Объявляет — FWriteScopeLock MapScopeLock(MapLock);
115 Вызывает Map.RemoveAndCopyValue(InPackageName, Record)
117 Вызывает checkf(Record, TEXT("IPackageWriter->BeginPackage must be called before any other functions on IPackageWriter"))
118 Возвращает Record
```

<a id="sym-1241418"></a>

## FPackageWriterRecords::ValidateCommit

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 121 · function

```
void FPackageWriterRecords::ValidateCommit(FPackage & Record,const IPackageWriter::FCommitPackageInfo & Info) const
```

AST · строки 121–135

```
123 Если (EnumHasAnyFlags(Info.WriteOptions, IPackageWriter::EWriteOptions::Write | IPackageWriter::EWriteOptions::ComputeHash))
125   Вызывает checkf(Info.Status != IPackageWriter::ECommitStatus::Success || Record.Packages.Num() > 0, TEXT("IPackageWriter->WritePackageData must be called before Commit if the Package save was successful."))
127   Вызывает checkf(Info.Status != IPackageWriter::ECommitStatus::Success || Record.Packages.FindByPredicate([](const FPackageWriterRecords::FWritePackage& Package) { return Package.Info.MultiOutputIndex == 0; }), TEXT("SavePackage must provide output 0 when saving multioutput packages."))
129   Объявляет — uint8 HasBulkDataType[IPackageWriter::FBulkDataInfo::NumTypes]{};
130   Перебор — for (FBulkData& BulkRecord : Record.BulkDatas)
132     Обновляет HasBulkDataType[(int32)BulkRecord.Info.BulkDataType] операцией |= с 1 << BulkRecord.Info.MultiOutputIndex
```

<a id="sym-1241419"></a>

## FPackageWriterRecords::ValidateCommit::__anonefa4d7610302

Source/Runtime/CoreUObject/Private/Serialization/PackageWriterToSharedBuffer.cpp, строка 127 · function

```
FPackageWriterRecords::ValidateCommit::__anonefa4d7610302(const FPackageWriterRecords::FWritePackage& Package)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает Package.Info.MultiOutputIndex == 0
```

<a id="sym-1241420"></a>

## FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 19 · function

```
FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer(TArray<FGatherableTextData> & InOutGatherableTextDataArray,const UPackage * const InPackage,EPropertyLocalizationGathererResultFlags & OutResultFlags)
```

AST · строки 19–57

```
20 Инициализирует — : GatherableTextDataArray(InOutGatherableTextDataArray) , Package(InPackage) #if USE_STABLE_LOCALIZATION_KEYS , PackageNamespace(TextNamespaceUtil::GetPackageNamespace(InPackage)) #endif // USE_STABLE_LOCALIZATION_KEYS , ResultFlags(OutResultFlags) , AllObjectsInPackage()
29 Вызывает ForEachObjectWithPackage(Package, [this](UObject* Object) { AllObjectsInPackage.Add(Object); return true; }, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
38 Объявляет — TArray<UObject*> RootObjectsInPackage;
39 Вызывает GetObjectsWithPackage(Package, RootObjectsInPackage, EGetObjectsFlags::None, RF_Transient, EInternalObjectFlags::Garbage)
41 Перебор — for (const UObject* Object : RootObjectsInPackage)
43   Вызывает GatherLocalizationDataFromObjectWithCallbacks(Object, EPropertyLocalizationGathererTextFlags::None)
48 Перебор — for (const FObjectAndGatherFlags& BytecodeToGather : BytecodePendingGather)
50   Если (!EnumHasAnyFlags(BytecodeToGather.GatherTextFlags, EPropertyLocalizationGathererTextFlags::SkipScriptData))
52     Объявляет — const UStruct* Struct = CastChecked<UStruct>(BytecodeToGather.Object);
53     Вызывает GatherScriptBytecode(Struct->GetPathName(), Struct->Script, !!(BytecodeToGather.GatherTextFlags & EPropertyLocalizationGathererTextFlags::ForceEditorOnlyScriptData))
56 Вызывает BytecodePendingGather.Reset()
```

<a id="sym-1241421"></a>

## FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer::__anonf3bed8050102

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 30 · function

```
FPropertyLocalizationDataGatherer::FPropertyLocalizationDataGatherer::__anonf3bed8050102(UObject* Object)
```

Лямбда AST · строки 30–33

```
29 Захват лямбды — [this]
31 Вызывает AllObjectsInPackage.Add(Object)
32 Возвращает true
```

<a id="sym-1241422"></a>

## FPropertyLocalizationDataGatherer::ShouldProcessObject

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 59 · function

```
bool FPropertyLocalizationDataGatherer::ShouldProcessObject(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags) const
```

AST · строки 59–70

```
61 Если (Object->HasAnyFlags(RF_Transient))
64   Возвращает false
68 Объявляет — const bool bAlreadyProcessed = ProcessedObjects.Contains(FObjectAndGatherFlags(Object, GatherTextFlags));
69 Возвращает !bAlreadyProcessed
```

<a id="sym-1241423"></a>

## FPropertyLocalizationDataGatherer::MarkObjectProcessed

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 72 · function

```
void FPropertyLocalizationDataGatherer::MarkObjectProcessed(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 72–75

```
74 Вызывает ProcessedObjects.Add(FObjectAndGatherFlags(Object, GatherTextFlags))
```

<a id="sym-1241424"></a>

## FPropertyLocalizationDataGatherer::GetGatherableFieldsForType

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 77 · function

```
const FPropertyLocalizationDataGatherer::FGatherableFieldsForType & FPropertyLocalizationDataGatherer::GetGatherableFieldsForType(const UStruct * InType)
```

Границы Ctags · строки 77–89

```
79 Если (const TUniquePtr<FGatherableFieldsForType>* GatherableFieldsForTypePtr = GatherableFieldsForTypes.Find(InType))
82   Вызывает check(GatherableFieldsForTypePtr->IsValid())
83   Возвращает *GatherableFieldsForTypePtr->Get()
88 Возвращает CacheGatherableFieldsForType(InType)
```

<a id="sym-1241425"></a>

## FPropertyLocalizationDataGatherer::CacheGatherableFieldsForType

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 91 · function

```
const FPropertyLocalizationDataGatherer::FGatherableFieldsForType & FPropertyLocalizationDataGatherer::CacheGatherableFieldsForType(const UStruct * InType)
```

Границы Ctags · строки 91–175

```
93 Вызывает check(InType)
95 Объявляет — TUniquePtr<FGatherableFieldsForType> GatherableFieldsForType = MakeUnique<FGatherableFieldsForType>();
98 Если (const UStruct* SuperType = InType->GetSuperStruct())
100   Объявляет — const FGatherableFieldsForType& GatherableFieldsForSuperType = GetGatherableFieldsForType(SuperType);
101   Записывает в *GatherableFieldsForType значение GatherableFieldsForSuperType
105 Если (const UClass* Class = Cast<UClass>(InType))
107   Если (const FLocalizationDataObjectGatheringCallback* CustomCallback = GetTypeSpecificLocalizationDataObjectGatheringCallbacks().Find(Class))
109     Записывает в GatherableFieldsForType->CustomObjectCallback значение CustomCallback
112 Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InType))
114   Если (const FLocalizationDataStructGatheringCallback* CustomCallback = GetTypeSpecificLocalizationDataStructGatheringCallbacks().Find(Struct))
116     Записывает в GatherableFieldsForType->CustomStructCallback значение CustomCallback
121 Цикл — for (TFieldIterator<const FProperty> FieldIt(InType, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FieldIt; ++FieldIt)
123   Объявляет — auto ProcessInnerProperty = [this, &GatherableFieldsForType](const FProperty* InProp, const FProperty* InTypeProp) { if (CanGatherFromInnerProperty(InProp)) { checkSlow(!GatherableFieldsForType->Properties.Contains(InTypeProp)); GatherableFieldsForType->Properties.Add(InTypeProp); return true; } return false; };
134   Объявляет — const FProperty* PropertyField = *FieldIt;
135   Если (PropertyField)
137     Если (!ProcessInnerProperty(PropertyField, PropertyField))
139       Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(PropertyField))
141         Вызывает ProcessInnerProperty(ArrayProp->Inner, PropertyField)
143       Если (const FMapProperty* MapProp = CastField<const FMapProperty>(PropertyField))
145         Если (!ProcessInnerProperty(MapProp->KeyProp, PropertyField))
147           Вызывает ProcessInnerProperty(MapProp->ValueProp, PropertyField)
150       Если (const FSetProperty* SetProp = CastField<const FSetProperty>(PropertyField))
152         Вызывает ProcessInnerProperty(SetProp->ElementProp, PropertyField)
154       Если (const FOptionalProperty* OptionalProp = CastField<const FOptionalProperty>(PropertyField))
156         Вызывает ProcessInnerProperty(OptionalProp->GetValueProperty(), PropertyField)
163 Цикл — for (TFieldIterator<const UField> FieldIt(InType, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); FieldIt; ++FieldIt)
165   Объявляет — const UFunction* FunctionField = Cast<UFunction>(*FieldIt);
166   Если (FunctionField && FunctionField->Script.Num() > 0 && IsObjectValidForGather(FunctionField))
168     Вызывает checkSlow(!GatherableFieldsForType->Functions.Contains(FunctionField))
169     Вызывает GatherableFieldsForType->Functions.Add(FunctionField)
173 Вызывает check(GatherableFieldsForType.IsValid())
174 Возвращает *GatherableFieldsForTypes.Add(InType, MoveTemp(GatherableFieldsForType)).Get()
```

<a id="sym-1241426"></a>

## FPropertyLocalizationDataGatherer::CacheGatherableFieldsForType::__anonf3bed8050202

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 124 · function

```
FPropertyLocalizationDataGatherer::CacheGatherableFieldsForType::__anonf3bed8050202(const FProperty* InProp, const FProperty* InTypeProp)
```

Лямбда AST · строки 124–132

```
123 Захват лямбды — [this, &GatherableFieldsForType]
125 Если (CanGatherFromInnerProperty(InProp))
127   Вызывает checkSlow(!GatherableFieldsForType->Properties.Contains(InTypeProp))
128   Вызывает GatherableFieldsForType->Properties.Add(InTypeProp)
129   Возвращает true
131 Возвращает false
```

<a id="sym-1241427"></a>

## FPropertyLocalizationDataGatherer::CanGatherFromInnerProperty

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 177 · function

```
bool FPropertyLocalizationDataGatherer::CanGatherFromInnerProperty(const FProperty * InInnerProperty)
```

AST · строки 177–194

```
179 Если (InInnerProperty->IsA<FTextProperty>() || InInnerProperty->IsA<FObjectPropertyBase>())
181   Возвращает true
184 Если (const FStructProperty* StructInnerProp = CastField<const FStructProperty>(InInnerProperty))
186   Если (StructInnerProp->Struct)
189     Возвращает !GetGatherableFieldsForType(StructInnerProp->Struct).IsEmpty()
193 Возвращает false
```

<a id="sym-1241428"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectWithCallbacks

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 196 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectWithCallbacks(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 196–220

```
198 Объявляет — EPropertyLocalizationGathererTextFlags ObjectGatherTextFlags = GatherTextFlags;
199 Если (Object->GetClass()->GetPackage()->HasAnyPackageFlags(PKG_EditorOnly) || Object->GetClass()->HasAnyClassFlags(CLASS_Optional))
201   Обновляет ObjectGatherTextFlags операцией |= с EPropertyLocalizationGathererTextFlags::ForceEditorOnlyProperties
204 Объявляет — const FGatherableFieldsForType& GatherableFieldsForType = GetGatherableFieldsForType(Object->GetClass());
205 Если (GatherableFieldsForType.CustomObjectCallback)
207   Вызывает checkf(IsObjectValidForGather(Object), TEXT("Cannot gather for objects outside of the current package! Package: '%s'. Object: '%s'."), *Package->GetFullName(), *Object->GetFullName())
209   Если (ShouldProcessObject(Object, ObjectGatherTextFlags))
211     Вызывает MarkObjectProcessed(Object, ObjectGatherTextFlags)
212     Вызывает (*GatherableFieldsForType.CustomObjectCallback)(Object, *this, ObjectGatherTextFlags)
215 Иначе
215   Если (ShouldProcessObject(Object, ObjectGatherTextFlags))
217     Вызывает MarkObjectProcessed(Object, ObjectGatherTextFlags)
218     Вызывает GatherLocalizationDataFromObject(Object, ObjectGatherTextFlags)
```

<a id="sym-1241429"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObject

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 222 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObject(const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 222–277

```
224 Вызывает checkf(IsObjectValidForGather(Object), TEXT("Cannot gather for objects outside of the current package! Package: '%s'. Object: '%s'."), *Package->GetFullName(), *Object->GetFullName())
226 Объявляет — const FString Path = Object->GetPathName();
229 Вызывает GatherLocalizationDataFromObjectFields(Path, Object, GatherTextFlags)
232 Если (const UClass* Class = Cast<UClass>(Object))
234   Объявляет — const auto FilterTransientProperties = [](const FProperty* P) { return !P->HasAnyPropertyFlags(CPF_Transient); };
238   Если (UE::Reflection::DoesSparseClassDataOverrideArchetype(Class, FilterTransientProperties))
240     Объявляет — const UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
241     Объявляет — const void* SparseData = const_cast<UClass*>(Class)->GetOrCreateSparseClassData();
242     Объявляет — const void* ArchetypeSparseData = Class->GetArchetypeForSparseClassData();
243     Вызывает GatherLocalizationDataFromStructWithCallbacks(Path + TEXT(".SparseClassData"), SparseDataStruct, SparseData, ArchetypeSparseData, GatherTextFlags)
249 Если (!!(GatherTextFlags & EPropertyLocalizationGathererTextFlags::ForceHasScript))
251   Обновляет ResultFlags операцией |= с EPropertyLocalizationGathererResultFlags::HasScript
254 Если (const UStruct* Struct = Cast<UStruct>(Object))
256   Если (Struct->Script.Num() > 0)
258     Вызывает BytecodePendingGather.Add(FObjectAndGatherFlags(Struct, GatherTextFlags))
264 Если (!(GatherTextFlags & EPropertyLocalizationGathererTextFlags::SkipSubObjects))
266   Объявляет — TArray<UObject*> InnerObjects;
267   Вызывает GetObjectsWithOuter(Object, InnerObjects, EGetObjectsFlags::None, RF_Transient, EInternalObjectFlags::Garbage)
268   Перебор — for (UObject* ChildObject : InnerObjects)
271     Если (!ChildObject->GetExternalPackage())
273       Вызывает GatherLocalizationDataFromObjectWithCallbacks(ChildObject, GatherTextFlags)
```

<a id="sym-1241430"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObject::__anonf3bed8050302

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 235 · function

```
FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObject::__anonf3bed8050302(const FProperty* P)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — []
236 Возвращает !P->HasAnyPropertyFlags(CPF_Transient)
```

<a id="sym-1241431"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectFields

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 279 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromObjectFields(const FString & PathToParent,const UObject * Object,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 279–305

```
281 Объявляет — const UObject* ArchetypeObject = Object->GetArchetype();
282 Объявляет — const FGatherableFieldsForType& GatherableFieldsForType = GetGatherableFieldsForType(Object->GetClass());
285 Перебор — for (const FProperty* PropertyField : GatherableFieldsForType.Properties)
287   Если (!Object->IsA(PropertyField->GetOwner<UClass>()))
289     Переходит к следующей итерации — continue;
291   Объявляет — const void* ValueAddress = PropertyField->ContainerPtrToValuePtr<void>(Object);
292   Объявляет — const void* DefaultValueAddress = (ArchetypeObject && ArchetypeObject->IsA(PropertyField->GetOwnerClass())) ? PropertyField->ContainerPtrToValuePtr<void>(ArchetypeObject) : nullptr;
293   Вызывает GatherLocalizationDataFromChildTextProperties(PathToParent, PropertyField, ValueAddress, DefaultValueAddress, GatherTextFlags | (IsEditorOnlyProperty(PropertyField) ? EPropertyLocalizationGathererTextFlags::ForceEditorOnly : EPropertyLocalizationGathererTextFlags::None))
297 Перебор — for (const UFunction* FunctionField : GatherableFieldsForType.Functions)
299   Если (ShouldProcessObject(FunctionField, GatherTextFlags))
301     Вызывает MarkObjectProcessed(FunctionField, GatherTextFlags)
302     Вызывает GatherLocalizationDataFromObject(FunctionField, GatherTextFlags)
```

<a id="sym-1241432"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructWithCallbacks

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 307 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructWithCallbacks(const FString & PathToParent,const UScriptStruct * Struct,const void * StructData,const void * DefaultStructData,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 307–318

```
309 Объявляет — const FGatherableFieldsForType& GatherableFieldsForType = GetGatherableFieldsForType(Struct);
310 Если (GatherableFieldsForType.CustomStructCallback)
312   Вызывает (*GatherableFieldsForType.CustomStructCallback)(PathToParent, Struct, StructData, DefaultStructData, *this, GatherTextFlags)
314 Иначе
316   Вызывает GatherLocalizationDataFromStruct(PathToParent, Struct, StructData, DefaultStructData, GatherTextFlags)
```

<a id="sym-1241433"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStruct

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 320 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStruct(const FString & PathToParent,const UScriptStruct * Struct,const void * StructData,const void * DefaultStructData,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

Передаёт управление GatherLocalizationDataFromStructFields с аргументами PathToParent, Struct, StructData, DefaultStructData, GatherTextFlags. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает GatherLocalizationDataFromStructFields(PathToParent, Struct, StructData, DefaultStructData, GatherTextFlags)
```

<a id="sym-1241434"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructFields

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 325 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromStructFields(const FString & PathToParent,const UStruct * Struct,const void * StructData,const void * DefaultStructData,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 325–346

```
327 Объявляет — const FGatherableFieldsForType& GatherableFieldsForType = GetGatherableFieldsForType(Struct);
330 Перебор — for (const FProperty* PropertyField : GatherableFieldsForType.Properties)
332   Объявляет — const void* ValueAddress = PropertyField->ContainerPtrToValuePtr<void>(StructData);
333   Объявляет — const void* DefaultValueAddress = DefaultStructData ? PropertyField->ContainerPtrToValuePtr<void>(DefaultStructData) : nullptr;
334   Вызывает GatherLocalizationDataFromChildTextProperties(PathToParent, PropertyField, ValueAddress, DefaultValueAddress, GatherTextFlags | (IsEditorOnlyProperty(PropertyField) ? EPropertyLocalizationGathererTextFlags::ForceEditorOnly : EPropertyLocalizationGathererTextFlags::None))
338 Перебор — for (const UFunction* FunctionField : GatherableFieldsForType.Functions)
340   Если (ShouldProcessObject(FunctionField, GatherTextFlags))
342     Вызывает MarkObjectProcessed(FunctionField, GatherTextFlags)
343     Вызывает GatherLocalizationDataFromObject(FunctionField, GatherTextFlags)
```

<a id="sym-1241435"></a>

## FPropertyLocalizationDataGatherer::GatherLocalizationDataFromChildTextProperties

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 348 · function

```
void FPropertyLocalizationDataGatherer::GatherLocalizationDataFromChildTextProperties(const FString & PathToParent,const FProperty * const Property,const void * const ValueAddress,const void * const DefaultValueAddress,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 348–557

```
350 Если (Property->HasAnyPropertyFlags(CPF_Transient))
353   Завершает вызов без значения
357 Объявляет — const FTextProperty* const TextProperty = CastField<const FTextProperty>(Property);
358 Объявляет — const FArrayProperty* const ArrayProperty = CastField<const FArrayProperty>(Property);
359 Объявляет — const FMapProperty* const MapProperty = CastField<const FMapProperty>(Property);
360 Объявляет — const FSetProperty* const SetProperty = CastField<const FSetProperty>(Property);
361 Объявляет — const FStructProperty* const StructProperty = CastField<const FStructProperty>(Property);
362 Объявляет — const FObjectPropertyBase* const ObjectProperty = CastField<const FObjectPropertyBase>(Property);
363 Объявляет — const FOptionalProperty* const OptionalProperty = CastField<const FOptionalProperty>(Property);
365 Объявляет — const EPropertyLocalizationGathererTextFlags FixedChildPropertyGatherTextFlags = GatherTextFlags | (IsEditorOnlyProperty(Property) ? EPropertyLocalizationGathererTextFlags::ForceEditorOnly : EPropertyLocalizationGathererTextFlags::None);
367 Объявляет — FString PathToElementRoot;
369 Объявляет — const FString PropertyNameStr = Property->GetName();
371 Вызывает PathToElementRoot.Reserve(PathToParent.Len() + PropertyNameStr.Len() + 1)
372 Обновляет PathToElementRoot операцией += с PathToParent
373 Если (!PathToParent.IsEmpty())
375   Обновляет PathToElementRoot операцией += с TEXT('.')
377 Обновляет PathToElementRoot операцией += с PropertyNameStr
381 Объявляет — const bool IsFixedSizeArray = Property->ArrayDim > 1;
382 Цикл — for(int32 i = 0; i < Property->ArrayDim; ++i)
384   Объявляет — FString PathToFixedSizeArrayElement;
385   Если (IsFixedSizeArray)
387     Вызывает PathToFixedSizeArrayElement.Reserve(PathToElementRoot.Len() + 10)
388     Обновляет PathToFixedSizeArrayElement операцией += с PathToElementRoot
389     Обновляет PathToFixedSizeArrayElement операцией += с TEXT('[')
390     Вызывает PathToFixedSizeArrayElement.AppendInt(i)
391     Обновляет PathToFixedSizeArrayElement операцией += с TEXT(']')
394   Объявляет — const FString& PathToElement = IsFixedSizeArray ? PathToFixedSizeArrayElement : PathToElementRoot;
395   Объявляет — const void* const ElementValueAddress = reinterpret_cast<const uint8*>(ValueAddress) + Property->GetElementSize() * i;
396   Объявляет — const void* const DefaultElementValueAddress = DefaultValueAddress ? (reinterpret_cast<const uint8*>(DefaultValueAddress) + Property->GetElementSize() * i) : nullptr;
398   Объявляет — EPropertyLocalizationGathererTextFlags ElementChildPropertyGatherTextFlags = FixedChildPropertyGatherTextFlags;
399   Если (!EnumHasAnyFlags(ElementChildPropertyGatherTextFlags, EPropertyLocalizationGathererTextFlags::ForceIsDefaultValue))
401     Объявляет — const bool bIsDefaultValue = DefaultElementValueAddress && Property->Identical(ElementValueAddress, DefaultElementValueAddress, PPF_None);
402     Если (bIsDefaultValue)
404       Обновляет ElementChildPropertyGatherTextFlags операцией |= с EPropertyLocalizationGathererTextFlags::ForceIsDefaultValue
409   Если (TextProperty)
411     Объявляет — const FText* const TextElementValueAddress = static_cast<const FText*>(ElementValueAddress);
413     Объявляет — const bool bIsDefaultValue = EnumHasAnyFlags(ElementChildPropertyGatherTextFlags, EPropertyLocalizationGathererTextFlags::ForceIsDefaultValue);
414     Если (bIsDefaultValue)
416       Вызывает MarkDefaultTextInstance(*TextElementValueAddress)
418     Иначе
418       Если (!EnumHasAnyFlags(GatherTextFlags, EPropertyLocalizationGathererTextFlags::SkipProperties))
420         Объявляет — UPackage* const PropertyPackage = TextProperty->GetOutermost();
421         Если (FTextInspector::GetFlags(*TextElementValueAddress) & ETextFlag::ConvertedProperty)
423           Вызывает PropertyPackage->MarkPackageDirty()
426         Вызывает GatherTextInstance(*TextElementValueAddress, PathToElement, !!(GatherTextFlags & EPropertyLocalizationGathererTextFlags::ForceEditorOnlyProperties) || IsEditorOnlyProperty(TextProperty))
430   Иначе
430     Если (ArrayProperty)
433       Объявляет — FScriptArrayHelper ScriptArrayHelper(ArrayProperty, ElementValueAddress);
434       Объявляет — const int32 ElementCount = ScriptArrayHelper.Num();
435       Цикл — for(int32 j = 0; j < ElementCount; ++j)
437         Объявляет — FString PathToInnerElement;
439         Вызывает PathToInnerElement.Reserve(PathToElement.Len() + 10)
440         Обновляет PathToInnerElement операцией += с PathToElement
441         Обновляет PathToInnerElement операцией += с TEXT('(')
442         Вызывает PathToInnerElement.AppendInt(j)
443         Обновляет PathToInnerElement операцией += с TEXT(')')
446         Объявляет — const uint8* ElementPtr = ScriptArrayHelper.GetRawPtr(j);
447         Вызывает GatherLocalizationDataFromChildTextProperties(PathToInnerElement, ArrayProperty->Inner, ElementPtr, nullptr, ElementChildPropertyGatherTextFlags)
451     Иначе
451       Если (MapProperty)
453         Объявляет — const bool bGatherMapKey = CanGatherFromInnerProperty(MapProperty->KeyProp);
454         Объявляет — const bool bGatherMapValue = CanGatherFromInnerProperty(MapProperty->ValueProp);
457         Объявляет — FScriptMapHelper ScriptMapHelper(MapProperty, ElementValueAddress);
458         Цикл — for (FScriptMapHelper::FIterator It(ScriptMapHelper); It; ++It)
460           Объявляет — const uint8* MapPairPtr = ScriptMapHelper.GetPairPtr(It);
462           Если (bGatherMapKey)
464             Объявляет — FString PathToInnerElement;
466             Вызывает PathToInnerElement.Reserve(PathToElement.Len() + 20)
467             Обновляет PathToInnerElement операцией += с PathToElement
468             Обновляет PathToInnerElement операцией += с TEXT('(')
469             Вызывает PathToInnerElement.AppendInt(It.GetLogicalIndex())
470             Обновляет PathToInnerElement операцией += с TEXT(" - Key)")
473             Объявляет — const uint8* MapKeyPtr = MapPairPtr;
474             Вызывает GatherLocalizationDataFromChildTextProperties(PathToInnerElement, MapProperty->KeyProp, MapKeyPtr, nullptr, ElementChildPropertyGatherTextFlags)
477           Если (bGatherMapValue)
479             Объявляет — FString PathToInnerElement;
481             Вызывает PathToInnerElement.Reserve(PathToElement.Len() + 20)
482             Обновляет PathToInnerElement операцией += с PathToElement
483             Обновляет PathToInnerElement операцией += с TEXT('(')
484             Вызывает PathToInnerElement.AppendInt(It.GetLogicalIndex())
485             Обновляет PathToInnerElement операцией += с TEXT(" - Value)")
488             Объявляет — const uint8* MapValuePtr = MapPairPtr + MapProperty->MapLayout.ValueOffset;
489             Вызывает GatherLocalizationDataFromChildTextProperties(PathToInnerElement, MapProperty->ValueProp, MapValuePtr, nullptr, ElementChildPropertyGatherTextFlags)
494       Иначе
494         Если (SetProperty)
497           Объявляет — FScriptSetHelper ScriptSetHelper(SetProperty, ElementValueAddress);
498           Цикл — for (FScriptSetHelper::FIterator It(ScriptSetHelper); It; ++It)
500             Объявляет — FString PathToInnerElement;
502             Вызывает PathToInnerElement.Reserve(PathToElement.Len() + 10)
503             Обновляет PathToInnerElement операцией += с PathToElement
504             Обновляет PathToInnerElement операцией += с TEXT('(')
505             Вызывает PathToInnerElement.AppendInt(It.GetLogicalIndex())
506             Обновляет PathToInnerElement операцией += с TEXT(')')
509             Объявляет — const uint8* ElementPtr = ScriptSetHelper.GetElementPtr(It);
510             Вызывает GatherLocalizationDataFromChildTextProperties(PathToInnerElement, SetProperty->ElementProp, ElementPtr, nullptr, ElementChildPropertyGatherTextFlags)
514         Иначе
514           Если (StructProperty)
516             Если (StructProperty->Struct)
518               Вызывает GatherLocalizationDataFromStructWithCallbacks(PathToElement, StructProperty->Struct, ElementValueAddress, DefaultElementValueAddress, ElementChildPropertyGatherTextFlags)
522           Иначе
522             Если (ObjectProperty && !(GatherTextFlags & EPropertyLocalizationGathererTextFlags::SkipSubObjects))
526               Объявляет — const UObject* InnerObject = nullptr;
527               Если (auto ObjectPropertyPtr = CastField<FObjectProperty>(ObjectProperty))
529                 Объявляет — const TObjectPtr<UObject>& ObjectPtr = ObjectPropertyPtr->GetPropertyValue(ElementValueAddress);
530                 Если (ObjectPtr.IsResolved())
532                   Записывает в InnerObject значение ObjectPtr.Get()
535               Иначе
537                 Записывает в InnerObject значение ObjectProperty->GetObjectPropertyValue(ElementValueAddress)
539               Если (InnerObject && IsObjectValidForGather(InnerObject))
541                 Вызывает GatherLocalizationDataFromObjectWithCallbacks(InnerObject, FixedChildPropertyGatherTextFlags)
544             Иначе
544               Если (OptionalProperty)
546                 Если (const void* OptionalValueAddress = OptionalProperty->GetValuePointerForReadIfSet(ElementValueAddress))
548                   Вызывает GatherLocalizationDataFromChildTextProperties( FString::Printf(TEXT("%s?"), *PathToElement), OptionalProperty->GetValueProperty(), OptionalValueAddress, nullptr, ElementChildPropertyGatherTextFlags)
```

<a id="sym-1241436"></a>

## FPropertyLocalizationDataGatherer::GatherTextInstance

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 559 · function

```
void FPropertyLocalizationDataGatherer::GatherTextInstance(const FText & Text,const FString & Description,const bool bIsEditorOnly)
```

AST · строки 559–644

```
561 Объявляет — auto AddGatheredText = [this, &Description](const FString& InNamespace, const FString& InKey, const FTextSourceData& InSourceData, const bool InIsEditorOnly, const FString& InDevNotes) { FGatherableTextData* GatherableTextData = GatherableTextDataArray.FindByPredicate([&](const FGatherableTextData& Candidate) { return Candidate.NamespaceName.Equals(InNamespace, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(InSourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == InSourceData.SourceStringMetaData; }); if (!GatherableTextData) { GatherableTextData = &GatherableTextDataArray[GatherableTextDataArray.AddDefaulted()]; GatherableTextData->NamespaceName = InNamespace; GatherableTextData->SourceData = InSourceData; } // We might attempt to add the same text multiple times if we process the same object with slightly different flags - only add this source site once though. { static const FLocMetadataObject DefaultMetadataObject; const bool bFoundSourceSiteContext = GatherableTextData->SourceSiteContexts.ContainsByPredicate([&](const FTextSourceSiteContext& InSourceSiteContext) -> bool { return InSourceSiteContext.KeyName.Equals(InKey, ESearchCase::CaseSensitive) && InSourceSiteContext.SiteDescription.Equals(Description, ESearchCase::CaseSensitive) && InSourceSiteContext.IsEditorOnly == InIsEditorOnly && InSourceSiteContext.IsOptional == false && InSourceSiteContext.InfoMetaData == DefaultMetadataObject && InSourceSiteContext.KeyMetaData == DefaultMetadataObject; }); if (!bFoundSourceSiteContext) { FTextSourceSiteContext& SourceSiteContext = GatherableTextData->SourceSiteContexts[GatherableTextData->SourceSiteContexts.AddDefaulted()]; SourceSiteContext.KeyName = InKey; SourceSiteContext.SiteDescription = Description; SourceSiteContext.IsEditorOnly = InIsEditorOnly; SourceSiteContext.IsOptional = false; #if WITH_EDITORONLY_DATA SourceSiteContext.DevNotes = InDevNotes; #endif } } };
603 Если (Text.IsInitializedFromString())
606   Обновляет ResultFlags операцией |= с EPropertyLocalizationGathererResultFlags::HasTextInitializedFromString
607   Завершает вызов без значения
610 Объявляет — FString Namespace;
611 Объявляет — FString Key;
612 Если (!ExtractTextIdentity(Text, Namespace, Key, /*bCleanNamespace*/false))
614   Завершает вызов без значения
617 Обновляет ResultFlags операцией |= с EPropertyLocalizationGathererResultFlags::HasText
619 Объявляет — FTextSourceData SourceData;
621 Объявляет — const FString* SourceString = FTextInspector::GetSourceString(Text);
622 Записывает в SourceData.SourceString значение SourceString ? *SourceString : FString()
626 Объявляет — const FString CleanNamespace = TextNamespaceUtil::StripPackageNamespace(Namespace);
627 Ветка препроцессора — #if WITH_EDITORONLY_DATA
628   Вызывает AddGatheredText(CleanNamespace, Key, SourceData, bIsEditorOnly, Text.GetDevNotes())
629   Ветка препроцессора — #else
630     Объявляет — static const FString EmptyString = TEXT("");
631     Вызывает AddGatheredText(CleanNamespace, Key, SourceData, bIsEditorOnly, EmptyString)
634 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
637   Объявляет — const FString TextPackageNamespace = TextNamespaceUtil::ExtractPackageNamespace(Namespace);
638   Если (!TextPackageNamespace.IsEmpty() && !TextPackageNamespace.Equals(PackageNamespace, ESearchCase::CaseSensitive))
640     Обновляет ResultFlags операцией |= с EPropertyLocalizationGathererResultFlags::HasTextWithInvalidPackageLocalizationID
```

<a id="sym-1241437"></a>

## FPropertyLocalizationDataGatherer::GatherTextInstance::__anonf3bed8050402

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 562 · function

```
FPropertyLocalizationDataGatherer::GatherTextInstance::__anonf3bed8050402(const FString& InNamespace, const FString& InKey, const FTextSourceData& InSourceData, const bool InIsEditorOnly, const FString& InDevNotes)
```

Лямбда AST · строки 562–601

```
561 Захват лямбды — [this, &Description]
563 Объявляет — FGatherableTextData* GatherableTextData = GatherableTextDataArray.FindByPredicate([&](const FGatherableTextData& Candidate) { return Candidate.NamespaceName.Equals(InNamespace, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(InSourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == InSourceData.SourceStringMetaData; });
569 Если (!GatherableTextData)
571   Записывает в GatherableTextData значение &GatherableTextDataArray[GatherableTextDataArray.AddDefaulted()]
572   Записывает в GatherableTextData->NamespaceName значение InNamespace
573   Записывает в GatherableTextData->SourceData значение InSourceData
578 Объявляет — static const FLocMetadataObject DefaultMetadataObject;
579 Объявляет — const bool bFoundSourceSiteContext = GatherableTextData->SourceSiteContexts.ContainsByPredicate([&](const FTextSourceSiteContext& InSourceSiteContext) -> bool { return InSourceSiteContext.KeyName.Equals(InKey, ESearchCase::CaseSensitive) && InSourceSiteContext.SiteDescription.Equals(Description, ESearchCase::CaseSensitive) && InSourceSiteContext.IsEditorOnly == InIsEditorOnly && InSourceSiteContext.IsOptional == false && InSourceSiteContext.InfoMetaData == DefaultMetadataObject && InSourceSiteContext.KeyMetaData == DefaultMetadataObject; });
589 Если (!bFoundSourceSiteContext)
591   Объявляет — FTextSourceSiteContext& SourceSiteContext = GatherableTextData->SourceSiteContexts[GatherableTextData->SourceSiteContexts.AddDefaulted()];
592   Записывает в SourceSiteContext.KeyName значение InKey
593   Записывает в SourceSiteContext.SiteDescription значение Description
594   Записывает в SourceSiteContext.IsEditorOnly значение InIsEditorOnly
595   Записывает в SourceSiteContext.IsOptional значение false
596   Ветка препроцессора — #if WITH_EDITORONLY_DATA
597     Записывает в SourceSiteContext.DevNotes значение InDevNotes
```

<a id="sym-1241438"></a>

## FPropertyLocalizationDataGatherer::GatherTextInstance::__anonf3bed8050402::__anonf3bed8050502

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 564 · function

```
FPropertyLocalizationDataGatherer::GatherTextInstance::__anonf3bed8050402::__anonf3bed8050502(const FGatherableTextData& Candidate)
```

Лямбда AST · строки 564–568

```
563 Захват лямбды — [&]
565 Возвращает Candidate.NamespaceName.Equals(InNamespace, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceString.Equals(InSourceData.SourceString, ESearchCase::CaseSensitive) && Candidate.SourceData.SourceStringMetaData == InSourceData.SourceStringMetaData
```

<a id="sym-1241439"></a>

## FPropertyLocalizationDataGatherer::GatherTextInstance::__anonf3bed8050402::__anonf3bed8050602

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 580 · function

```
bool FPropertyLocalizationDataGatherer::GatherTextInstance::__anonf3bed8050402::__anonf3bed8050602(const FTextSourceSiteContext& InSourceSiteContext)
```

Лямбда AST · строки 580–587

```
579 Захват лямбды — [&]
581 Возвращает InSourceSiteContext.KeyName.Equals(InKey, ESearchCase::CaseSensitive) && InSourceSiteContext.SiteDescription.Equals(Description, ESearchCase::CaseSensitive) && InSourceSiteContext.IsEditorOnly == InIsEditorOnly && InSourceSiteContext.IsOptional == false && InSourceSiteContext.InfoMetaData == DefaultMetadataObject && InSourceSiteContext.KeyMetaData == DefaultMetadataObject
```

<a id="sym-1241440"></a>

## FGatherTextFromScriptBytecode::FGatherTextFromScriptBytecode

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 649 · function

```
FGatherTextFromScriptBytecode::FGatherTextFromScriptBytecode(const TCHAR * InSourceDescription,const TArray<uint8> & InScript,FPropertyLocalizationDataGatherer & InPropertyLocalizationDataGatherer,const bool InTreatAsEditorOnlyData)
```

AST · строки 649–663

```
650 Инициализирует — : SourceDescription(InSourceDescription) , Script(const_cast<TArray<uint8>&>(InScript)) // We won't change the script, but we have to lie so that the code in ScriptSerialization.h will compile :( , PropertyLocalizationDataGatherer(InPropertyLocalizationDataGatherer) , bTreatAsEditorOnlyData(InTreatAsEditorOnlyData) , bIsParsingText(false)
656 Объявляет — const int32 ScriptSizeBytes = Script.Num();
658 Объявляет — int32 iCode = 0;
659 Цикл с условием — while (iCode < ScriptSizeBytes)
661   Вызывает SerializeExpr(iCode, DummyArchive)
```

<a id="sym-1241441"></a>

## FGatherTextFromScriptBytecode::GetLinker

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 666 · function

```
FLinker * FGatherTextFromScriptBytecode::GetLinker()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 666–669

```
668 Возвращает nullptr
```

<a id="sym-1241442"></a>

## FGatherTextFromScriptBytecode::SerializeExpr

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 671 · function

```
EExprToken FGatherTextFromScriptBytecode::SerializeExpr(int32 & iCode,FArchive & Ar)
```

AST · строки 671–683

```
673 Операция — #define XFERSTRING() SerializeString(iCode, Ar)
674 Операция — #define XFERUNICODESTRING() SerializeUnicodeString(iCode, Ar)
675 Операция — #define XFERTEXT() SerializeText(iCode, Ar)
677 Операция — #define SERIALIZEEXPR_INC
678 Операция — #define SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
679 Операция — #include "UObject/ScriptSerialization.inl"
680 Возвращает Expr
681 Операция — #undef SERIALIZEEXPR_INC
682 Операция — #undef SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
```

<a id="sym-1241443"></a>

## FGatherTextFromScriptBytecode::SerializeString

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 685 · function

```
void FGatherTextFromScriptBytecode::SerializeString(int32 & iCode,FArchive & Ar)
```

AST · строки 685–707

```
687 Если (bIsParsingText)
689   Вызывает LastParsedString.Reset()
691   Тело цикла — do
693     Обновляет LastParsedString операцией += с (char)(Script[iCode])
695     Обновляет iCode операцией += с sizeof(uint8)
691   Условие продолжения — (Script[iCode-1])
699 Иначе
701   Тело цикла — do
703     Обновляет iCode операцией += с sizeof(uint8)
701   Условие продолжения — (Script[iCode-1])
```

<a id="sym-1241444"></a>

## FGatherTextFromScriptBytecode::SerializeUnicodeString

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 709 · function

```
void FGatherTextFromScriptBytecode::SerializeUnicodeString(int32 & iCode,FArchive & Ar)
```

AST · строки 709–732

```
711 Если (bIsParsingText)
713   Вызывает LastParsedString.Reset()
715   Тело цикла — do
717     Объявляет — uint16 UnicodeChar = FPlatformMemory::ReadUnaligned<uint16>(&Script[iCode]);
718     Обновляет LastParsedString операцией += с (TCHAR)UnicodeChar
720     Обновляет iCode операцией += с sizeof(uint16)
715   Условие продолжения — (Script[iCode-1] || Script[iCode-2])
724 Иначе
726   Тело цикла — do
728     Обновляет iCode операцией += с sizeof(uint16)
726   Условие продолжения — (Script[iCode-1] || Script[iCode-2])
```

<a id="sym-1241445"></a>

## FGatherTextFromScriptBytecode::SerializeText

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 734 · function

```
void FGatherTextFromScriptBytecode::SerializeText(int32 & iCode,FArchive & Ar)
```

AST · строки 734–801

```
737 Объявляет — const EBlueprintTextLiteralType TextLiteralType = (EBlueprintTextLiteralType)Script[iCode++];
739 Выбор ветви — switch (TextLiteralType)
741   Ветка EBlueprintTextLiteralType::Empty
743     Выходит из ближайшего цикла или switch — break;
745   Ветка EBlueprintTextLiteralType::LocalizedText
746   Ветка EBlueprintTextLiteralType::LocalizedTextWithNotes
748     Записывает в bIsParsingText значение true
750     Вызывает SerializeExpr(iCode, Ar)
751     Объявляет — FString SourceString = MoveTemp(LastParsedString);
753     Вызывает SerializeExpr(iCode, Ar)
754     Объявляет — const FString TextKey = MoveTemp(LastParsedString);
756     Вызывает SerializeExpr(iCode, Ar)
757     Объявляет — const FString TextNamespace = MoveTemp(LastParsedString);
759     Объявляет — FString DevNotes;
760     Если (TextLiteralType == EBlueprintTextLiteralType::LocalizedTextWithNotes)
762       Вызывает SerializeExpr(iCode, Ar)
763       Записывает в DevNotes значение MoveTemp(LastParsedString)
766     Записывает в bIsParsingText значение false
768     Ветка препроцессора — #if WITH_EDITORONLY_DATA
769       Объявляет — const FText TextInstance = FText::AsLocalizable_Advanced(TextNamespace, TextKey, MoveTemp(SourceString), DevNotes);
770       Ветка препроцессора — #else
771         Объявляет — const FText TextInstance = FText::AsLocalizable_Advanced(TextNamespace, TextKey, MoveTemp(SourceString));
773     Если (!PropertyLocalizationDataGatherer.IsDefaultTextInstance(TextInstance))
775       Вызывает PropertyLocalizationDataGatherer.GatherTextInstance(TextInstance, FString::Printf(TEXT("%s [Script Bytecode]"), SourceDescription), bTreatAsEditorOnlyData)
778     Выходит из ближайшего цикла или switch — break;
780   Ветка EBlueprintTextLiteralType::InvariantText
782     Вызывает SerializeExpr(iCode, Ar)
783     Выходит из ближайшего цикла или switch — break;
785   Ветка EBlueprintTextLiteralType::LiteralString
787     Вызывает SerializeExpr(iCode, Ar)
788     Выходит из ближайшего цикла или switch — break;
790   Ветка EBlueprintTextLiteralType::StringTableEntry
792     Обновляет iCode операцией += с sizeof(ScriptPointerType)
793     Вызывает SerializeExpr(iCode, Ar)
794     Вызывает SerializeExpr(iCode, Ar)
795     Выходит из ближайшего цикла или switch — break;
797   Ветка default
798     Вызывает checkf(false, TEXT("Unknown EBlueprintTextLiteralType! Please update FGatherTextFromScriptBytecode::SerializeText to handle this type of text."))
799     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1241446"></a>

## FPropertyLocalizationDataGatherer::GatherScriptBytecode

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 813 · function

```
void FPropertyLocalizationDataGatherer::GatherScriptBytecode(const FString & PathToScript,const TArray<uint8> & ScriptData,const bool bIsEditorOnly)
```

AST · строки 813–820

```
815 Если (ScriptData.Num() > 0)
817   Обновляет ResultFlags операцией |= с EPropertyLocalizationGathererResultFlags::HasScript
818   Вызывает FGatherTextFromScriptBytecode(*PathToScript, ScriptData, *this, bIsEditorOnly)
```

<a id="sym-1241447"></a>

## FPropertyLocalizationDataGatherer::IsDefaultTextInstance

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 822 · function

```
bool FPropertyLocalizationDataGatherer::IsDefaultTextInstance(const FText & Text) const
```

AST · строки 822–831

```
824 Объявляет — FString Namespace;
825 Объявляет — FString Key;
826 Если (ExtractTextIdentity(Text, Namespace, Key, /*bCleanNamespace*/true))
828   Возвращает DefaultTextInstances.Contains(FTextId(MoveTemp(Namespace), MoveTemp(Key)))
830 Возвращает false
```

<a id="sym-1241448"></a>

## FPropertyLocalizationDataGatherer::MarkDefaultTextInstance

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 833 · function

```
void FPropertyLocalizationDataGatherer::MarkDefaultTextInstance(const FText & Text)
```

AST · строки 833–841

```
835 Объявляет — FString Namespace;
836 Объявляет — FString Key;
837 Если (ExtractTextIdentity(Text, Namespace, Key, /*bCleanNamespace*/true))
839   Вызывает DefaultTextInstances.Add(FTextId(MoveTemp(Namespace), MoveTemp(Key)))
```

<a id="sym-1241449"></a>

## FPropertyLocalizationDataGatherer::IsEditorOnlyProperty

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 843 · function

```
bool FPropertyLocalizationDataGatherer::IsEditorOnlyProperty(const FProperty * Property)
```

AST · строки 843–861

```
845 Если (Property->HasAnyPropertyFlags(CPF_EditorOnly))
847   Возвращает true
850 Ветка препроцессора — #if WITH_METADATA
852   Объявляет — static const FName NAME_EditorOnlyLocalization = "EditorOnlyLocalization";
853   Если (Property->HasMetaData(NAME_EditorOnlyLocalization))
855     Возвращает true
860 Возвращает false
```

<a id="sym-1241450"></a>

## FPropertyLocalizationDataGatherer::ExtractTextIdentity

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 863 · function

```
bool FPropertyLocalizationDataGatherer::ExtractTextIdentity(const FText & Text,FString & OutNamespace,FString & OutKey,const bool bCleanNamespace)
```

AST · строки 863–877

```
865 Объявляет — const FTextId TextId = FTextInspector::GetTextId(Text);
866 Если (!TextId.IsEmpty() && Text.ShouldGatherForLocalization())
868   Вызывает TextId.GetNamespace().ToString(OutNamespace)
869   Вызывает TextId.GetKey().ToString(OutKey)
870   Если (bCleanNamespace)
872     Записывает в OutNamespace значение TextNamespaceUtil::StripPackageNamespace(OutNamespace)
874   Возвращает true
876 Возвращает false
```

<a id="sym-1241451"></a>

## FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataObjectGatheringCallbacks

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 879 · function

```
FPropertyLocalizationDataGatherer::FLocalizationDataObjectGatheringCallbackMap & FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataObjectGatheringCallbacks()
```

Границы Ctags · строки 879–883

```
881 Объявляет — static FLocalizationDataObjectGatheringCallbackMap TypeSpecificLocalizationDataGatheringCallbacks;
882 Возвращает TypeSpecificLocalizationDataGatheringCallbacks
```

<a id="sym-1241452"></a>

## FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataStructGatheringCallbacks

Source/Runtime/CoreUObject/Private/Serialization/PropertyLocalizationDataGathering.cpp, строка 885 · function

```
FPropertyLocalizationDataGatherer::FLocalizationDataStructGatheringCallbackMap & FPropertyLocalizationDataGatherer::GetTypeSpecificLocalizationDataStructGatheringCallbacks()
```

Границы Ctags · строки 885–889

```
887 Объявляет — static FLocalizationDataStructGatheringCallbackMap TypeSpecificLocalizationDataGatheringCallbacks;
888 Возвращает TypeSpecificLocalizationDataGatheringCallbacks
```

<a id="sym-1241453"></a>

## Ar

Source/Runtime/CoreUObject/Private/Serialization/StructuredArchiveTest.cpp, строка 25 · prototype

```
FMemoryWriter Ar(Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1241454"></a>

## Proxy

Source/Runtime/CoreUObject/Private/Serialization/StructuredArchiveTest.cpp, строка 28 · prototype

```
FObjectAndNameAsStringProxyArchive Proxy(Ar,false)
```

Комментарий исходника

```
Create a proxy archive which converts UObject pointers
```

<a id="sym-1241455"></a>

## Fmt

Source/Runtime/CoreUObject/Private/Serialization/StructuredArchiveTest.cpp, строка 31 · prototype

```
FJsonArchiveOutputFormatter Fmt(Proxy)
```

Комментарий исходника

```
Create a JSON formatter to write to the proxy and set the map on it to allow UObjects to be mapped to indices
```

<a id="sym-1241456"></a>

## StrAr

Source/Runtime/CoreUObject/Private/Serialization/StructuredArchiveTest.cpp, строка 35 · prototype

```
FStructuredArchive StrAr(Fmt)
```

Комментарий исходника

```
Create structured archive and open the root object as a record
```

<a id="sym-1241457"></a>

## Close

Source/Runtime/CoreUObject/Private/Serialization/StructuredArchiveTest.cpp, строка 43 · prototype

```
StrAr. Close()
```

Комментарий исходника

```
Flush to memory
```

<a id="sym-1241458"></a>

## FTextReferencesArchive::FTextReferencesArchive

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 14 · function

```
FTextReferencesArchive::FTextReferencesArchive(const UPackage * const InPackage,const FTextReferenceCollector::EComparisonMode InComparisonMode,const FString & InTextNamespace,const FString & InTextKey,const FString & InTextSource,int32 & OutCount)
```

AST · строки 14–45

```
15 Инициализирует — : ComparisonMode(InComparisonMode) , NamespaceToMatch(&InTextNamespace) , KeyToMatch(&InTextKey) , SourceToMatch(&InTextSource) , Count(&OutCount)
21 Вызывает this->SetIsSaving(true)
22 Вызывает this->SetIsPersistent(false)
23 Записывает в ArShouldSkipBulkData значение true
27 Объявляет — TArray<UObject*> AllObjectsInPackageArray;
28 Вызывает GetObjectsWithOuter(InPackage, AllObjectsInPackageArray, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
30 Вызывает AllObjectsInPackage.Reserve(AllObjectsInPackageArray.Num())
31 Перебор — for (UObject* Object : AllObjectsInPackageArray)
33   Вызывает AllObjectsInPackage.Add(Object)
37 Объявляет — TArray<UObject*> RootObjectsInPackage;
38 Вызывает GetObjectsWithOuter(InPackage, RootObjectsInPackage, EGetObjectsFlags::None, RF_Transient, EInternalObjectFlags::Garbage)
41 Перебор — for (UObject* Obj : RootObjectsInPackage)
43   Вызывает ProcessObject(Obj)
```

<a id="sym-1241459"></a>

## FTextReferencesArchive::ShouldSkipProperty

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 47 · function

```
bool FTextReferencesArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 47–51

```
49 Возвращает FArchiveUObject::ShouldSkipProperty(InProperty) || (InProperty->HasAnyPropertyFlags(CPF_Transient) && !IsSerializingDefaults())
```

<a id="sym-1241460"></a>

## FTextReferencesArchive::ProcessObject

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 53 · function

```
void FTextReferencesArchive::ProcessObject(UObject * Obj)
```

AST · строки 53–81

```
55 Если (!Obj || !AllObjectsInPackage.Contains(Obj) || ProcessedObjects.Contains(Obj))
57   Завершает вызов без значения
60 Вызывает ProcessedObjects.Add(Obj)
63 Объявляет — FTextReferenceCollector::FTextReferenceCollectorCallback* CustomCallback = nullptr;
64 Цикл — for (const UClass* Class = Obj->GetClass(); Class != nullptr; Class = Class->GetSuperClass())
66   Записывает в CustomCallback значение FTextReferenceCollector::GetTypeSpecificTextReferenceCollectorCallbacks().Find(Class)
67   Если (CustomCallback)
69     Выходит из ближайшего цикла или switch — break;
73 Если (CustomCallback)
75   Вызывает (*CustomCallback)(Obj, *this)
77 Иначе
79   Вызывает Obj->Serialize(*this)
```

<a id="sym-1241461"></a>

## FTextReferencesArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 85 · function

```
FArchive & FTextReferencesArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 85–89

```
87 Вызывает ProcessObject(Obj)
88 Возвращает *this
```

<a id="sym-1241462"></a>

## FTextReferencesArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 91 · function

```
FArchive & FTextReferencesArchive::operator <<(FText & Value)
```

Границы Ctags · строки 91–131

```
93 Объявляет — const FString TextNamespace = FTextInspector::GetNamespace(Value).Get(FString());
94 Объявляет — const FString TextKey = FTextInspector::GetKey(Value).Get(FString());
95 Если (TextNamespace.Equals(*NamespaceToMatch, ESearchCase::CaseSensitive) && TextKey.Equals(*KeyToMatch, ESearchCase::CaseSensitive))
97   Выбор ветви — switch (ComparisonMode)
99     Ветка FTextReferenceCollector::EComparisonMode::MatchId
101       Операция — ++(*Count)
103       Выходит из ближайшего цикла или switch — break;
105     Ветка FTextReferenceCollector::EComparisonMode::MatchSource
107       Объявляет — const FString* TextSource = FTextInspector::GetSourceString(Value);
108       Если (TextSource && TextSource->Equals(*SourceToMatch, ESearchCase::CaseSensitive))
110         Операция — ++(*Count)
113       Выходит из ближайшего цикла или switch — break;
115     Ветка FTextReferenceCollector::EComparisonMode::MismatchSource
117       Объявляет — const FString* TextSource = FTextInspector::GetSourceString(Value);
118       Если (TextSource && !TextSource->Equals(*SourceToMatch, ESearchCase::CaseSensitive))
120         Операция — ++(*Count)
123       Выходит из ближайшего цикла или switch — break;
125     Ветка default
126       Выходит из ближайшего цикла или switch — break;
130 Возвращает *this
```

<a id="sym-1241463"></a>

## FTextReferenceCollector::FTextReferenceCollector

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 144 · function

```
FTextReferenceCollector::FTextReferenceCollector(const UPackage * const InPackage,const EComparisonMode InComparisonMode,const FString & InTextNamespace,const FString & InTextKey,const FString & InTextSource,int32 & OutCount)
```

Передаёт управление FTextReferencesArchive с аргументами InPackage, InComparisonMode, InTextNamespace, InTextKey, InTextSource, OutCount. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает FTextReferencesArchive(InPackage, InComparisonMode, InTextNamespace, InTextKey, InTextSource, OutCount)
```

<a id="sym-1241464"></a>

## FTextReferenceCollector::GetTypeSpecificTextReferenceCollectorCallbacks

Source/Runtime/CoreUObject/Private/Serialization/TextReferenceCollector.cpp, строка 149 · function

```
FTextReferenceCollector::FTextReferenceCollectorCallbackMap & FTextReferenceCollector::GetTypeSpecificTextReferenceCollectorCallbacks()
```

Границы Ctags · строки 149–153

```
151 Объявляет — static FTextReferenceCollectorCallbackMap TypeSpecificTextReferenceCollectorCallbacks;
152 Возвращает TypeSpecificTextReferenceCollectorCallbacks
```

<a id="sym-1241465"></a>

## FTransactionallySafeAsyncPackageLoader::FTransactionallySafeAsyncPackageLoader

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 93 · function

```
FTransactionallySafeAsyncPackageLoader::FTransactionallySafeAsyncPackageLoader(IAsyncPackageLoader * const InWrappedPackageLoader)
```

AST · строки 93–93

```
93 Инициализирует — : WrappedPackageLoader(InWrappedPackageLoader)
93 Пустое тело функции.
```

<a id="sym-1241466"></a>

## FTransactionallySafeAsyncPackageLoader::~FTransactionallySafeAsyncPackageLoader

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 95 · function

```
FTransactionallySafeAsyncPackageLoader::~FTransactionallySafeAsyncPackageLoader()
```

AST · строки 95–98

```
97 Операция — delete WrappedPackageLoader
```

<a id="sym-1241467"></a>

## FTransactionallySafeAsyncPackageLoader::InitializeLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 100 · function

```
void FTransactionallySafeAsyncPackageLoader::InitializeLoading()
```

AST · строки 100–104

```
102 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
103 Вызывает WrappedPackageLoader->InitializeLoading()
```

<a id="sym-1241468"></a>

## FTransactionallySafeAsyncPackageLoader::ShutdownLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 106 · function

```
void FTransactionallySafeAsyncPackageLoader::ShutdownLoading()
```

AST · строки 106–110

```
108 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
109 Вызывает WrappedPackageLoader->ShutdownLoading()
```

<a id="sym-1241469"></a>

## FTransactionallySafeAsyncPackageLoader::StartThread

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 112 · function

```
void FTransactionallySafeAsyncPackageLoader::StartThread()
```

AST · строки 112–116

```
114 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
115 Вызывает WrappedPackageLoader->StartThread()
```

<a id="sym-1241470"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 118 · function

```
int32 FTransactionallySafeAsyncPackageLoader::LoadPackage(const FPackagePath & PackagePath,FName CustomPackageName,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InInstancingContext,uint32 InLoadFlags)
```

AST · строки 118–315

```
128 Если (CustomPackageName.IsNone())
130   Записывает в CustomPackageName значение PackagePath.GetPackageFName()
133 Если (AutoRTFM::IsClosed())
135   Возвращает AutoRTFM::Open([&] { FString PackagePathAsString = PackagePath.GetDebugNameWithExtension(); TOptional<FMapPayload> MapPayload; { UE::TScopeLock _(Mutex); // Check if we've cached the package previously.
					if (FMapPayload* const Result = PackageCache.Find(PackagePathAsString))
					{
						// Check if the result is still valid. It could become invalid if GC had collected
						// the underlying `UPackage` for instance.
						if (Result->IsStillValid())
						{
							// Need to copy it because as soon as we give up our mutex the package cache
							// could have been resized thus invalidating our underlying memory allocation.
							MapPayload = *Result;
						}
						else
						{
							UE_LOGF(LogStreaming, Display, "A previously loaded cached package `%ls` was garbage collected, and we are having to reload it.", *PackagePathAsString);
						}
					}
				}

				if (!MapPayload)
				{
					// We do not have the package cached and ready to be used in our transaction. So
					// we copy the required state into the open, and cache that so we can process it
					// later when the transaction has completed, or if we call `FlushLoading`, during
					// transaction retry.

					FPackagePath PackagePathClone = PackagePath;
					FName CustomPackageNameClone = FName(CustomPackageName.ToString());
					TOptional<FLinkerInstancingContext> LinkerInstancingContextClone;

					if (InInstancingContext)
					{
						LinkerInstancingContextClone = FLinkerInstancingContext::DuplicateContext(*InInstancingContext);
					}

					const bool bFirst = TransactionallyDeferredLoadPackages.IsEmpty();

					FTransactionallyDeferredLoadPackagePayload Payload;
					Payload.PackagePath = PackagePathClone;
					Payload.CustomPackageName = CustomPackageNameClone;
					Payload.CompletionDelegate = InCompletionDelegate;
					Payload.PackageFlags = InPackageFlags;
					Payload.PIEInstanceID = InPIEInstanceID;
					Payload.PackagePriority = InPackagePriority;
					Payload.InstancingContext = LinkerInstancingContextClone;
					Payload.LoadFlags = InLoadFlags;
					TransactionallyDeferredLoadPackages.Push(Payload);

					const int32 Index = TransactionallyDeferredLoadPackages.Num() - 1;

					if (LIKELY(bAutoRTFMUseNewAbort))
					{
						// We need to wipe out the completion delegate of our new deferred package load
						// entry if we abort. This is because that completion delegate could have
						// captured transactional local allocations that could be destroyed by the time
						// we came to destruct all the items in `TransactionallyDeferredLoadPackages`
						// when we empty it, causing use-after-frees.
						const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&]
						{
							AutoRTFM::OnAbort([this, Index]
							{
								TransactionallyDeferredLoadPackages[Index].CompletionDelegate.Unbind();
							});
						});
						ensure(Status == AutoRTFM::ETransactionStatus::Executing);
					}

					// If we are the first, we need to register our handlers so that
					// on-commit we issue the loads, and on-abort we purge the deferred
					// array of them.
					if (bFirst)
					{
						const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&]
						{
							AutoRTFM::OnCommit([this] { DrainTransactionallyDeferredLoadPackages(); });
							AutoRTFM::OnComplete([this]
							{
								if (!TransactionallyDeferredLoadPackages.IsEmpty())
								{
									for (const FTransactionallyDeferredLoadPackagePayload& Payload : TransactionallyDeferredLoadPackages)
									{
										UE_LOGF(LogStreaming, Display, "Ignoring aborted load for package '%ls'", *Payload.PackagePath.GetDebugNameWithExtension());
									}
									
									TransactionallyDeferredLoadPackages.Empty();
								}
							});
						});
						ensure(Status == AutoRTFM::ETransactionStatus::Executing);
					}

					return PackageCacheMiss;
				}
				else
				{
					// If we've got a package cache hit on a load that did not succeed we *only* want // to preserve this entry in the package cache until the transaction nest completes // Otherwise we could have a package load that fails, which a subsequent load could // have succeeded on (say the package became available on disk), and we'd never be
					// able to load that package.
					if (MapPayload->Result != EAsyncLoadingResult::Succeeded)
					{
						const bool bFirst = TransactionallyLoadedPackagesThatDidNotSucceed.IsEmpty();

						TransactionallyLoadedPackagesThatDidNotSucceed.Add(PackagePathAsString);

						if (bFirst)
						{
							AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&]
							{
								AutoRTFM::OnComplete([this]
								{
									UE::TScopeLock _(Mutex);

									for (const FString& PackagePathAsString : TransactionallyLoadedPackagesThatDidNotSucceed)
									{
										FMapPayload MapPayload;

										// This can return false if we've issued multiple async loads to the same failing // package within a transaction. The first would remove the element from the cache // then all subsequent wouldn't find a map payload.
										if (PackageCache.RemoveAndCopyValue(PackagePathAsString, MapPayload))
										{
											// We'll remove this later - but do an additional check that we definitely only // removed a package that did not succeed (as we intended). ensure(MapPayload.Result != EAsyncLoadingResult::Succeeded); } } TransactionallyLoadedPackagesThatDidNotSucceed.Empty(); }); }); ensure(Status == AutoRTFM::ETransactionStatus::Executing); } } // Whether we cause an abort in `InCompletionDelegate`, all we are doing in the open // after this call is to return from the wrapped open, which will do the right thing // and continue with the abort. That is why it is safe to ignore the result from the // close. (void)AutoRTFM::Close([&] { ensure(MapPayload->IsStillValid()); UPackage* const Package = MapPayload->GetPackage().Get(); // Now that the package has come into actual use we rename it to the actual // package name that it originally was conceived with, making it discoverable // in `FindObject` calls. if (Package) { Package->Rename(*CustomPackageName.ToString(), nullptr, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); } InCompletionDelegate.ExecuteIfBound(CustomPackageName, Package, MapPayload->Result); }); return PackageCacheHit; } })
304 Иначе
306   Возвращает LoadAndCachePackage(PackagePath, CustomPackageName, InCompletionDelegate, InPackageFlags, InPIEInstanceID, InPackagePriority, InInstancingContext, InLoadFlags)
```

<a id="sym-1241471"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 136 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202
```

Лямбда AST · строки 136–302

```
135 Захват лямбды — [&]
137 Объявляет — FString PackagePathAsString = PackagePath.GetDebugNameWithExtension();
139 Объявляет — TOptional<FMapPayload> MapPayload;
142 Объявляет — UE::TScopeLock _(Mutex);
145 Если (FMapPayload* const Result = PackageCache.Find(PackagePathAsString))
149   Если (Result->IsStillValid())
153     Записывает в MapPayload значение *Result
155   Иначе
157     Вызывает UE_LOGF(LogStreaming, Display, "A previously loaded cached package `%ls` was garbage collected, and we are having to reload it.", *PackagePathAsString)
162 Если (!MapPayload)
169   Объявляет — FPackagePath PackagePathClone = PackagePath;
170   Объявляет — FName CustomPackageNameClone = FName(CustomPackageName.ToString());
171   Объявляет — TOptional<FLinkerInstancingContext> LinkerInstancingContextClone;
173   Если (InInstancingContext)
175     Записывает в LinkerInstancingContextClone значение FLinkerInstancingContext::DuplicateContext(*InInstancingContext)
178   Объявляет — const bool bFirst = TransactionallyDeferredLoadPackages.IsEmpty();
180   Объявляет — FTransactionallyDeferredLoadPackagePayload Payload;
181   Записывает в Payload.PackagePath значение PackagePathClone
182   Записывает в Payload.CustomPackageName значение CustomPackageNameClone
183   Записывает в Payload.CompletionDelegate значение InCompletionDelegate
184   Записывает в Payload.PackageFlags значение InPackageFlags
185   Записывает в Payload.PIEInstanceID значение InPIEInstanceID
186   Записывает в Payload.PackagePriority значение InPackagePriority
187   Записывает в Payload.InstancingContext значение LinkerInstancingContextClone
188   Записывает в Payload.LoadFlags значение InLoadFlags
189   Вызывает TransactionallyDeferredLoadPackages.Push(Payload)
191   Объявляет — const int32 Index = TransactionallyDeferredLoadPackages.Num() - 1;
193   Если (LIKELY(bAutoRTFMUseNewAbort))
200     Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnAbort([this, Index] { TransactionallyDeferredLoadPackages[Index].CompletionDelegate.Unbind(); }); });
207     Вызывает ensure(Status == AutoRTFM::ETransactionStatus::Executing)
213   Если (bFirst)
215     Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnCommit([this] { DrainTransactionallyDeferredLoadPackages(); }); AutoRTFM::OnComplete([this] { if (!TransactionallyDeferredLoadPackages.IsEmpty()) { for (const FTransactionallyDeferredLoadPackagePayload& Payload : TransactionallyDeferredLoadPackages) { UE_LOGF(LogStreaming, Display, "Ignoring aborted load for package '%ls'", *Payload.PackagePath.GetDebugNameWithExtension()); } TransactionallyDeferredLoadPackages.Empty(); } }); });
231     Вызывает ensure(Status == AutoRTFM::ETransactionStatus::Executing)
234   Возвращает PackageCacheMiss
236 Иначе
243   Если (MapPayload->Result != EAsyncLoadingResult::Succeeded)
245     Объявляет — const bool bFirst = TransactionallyLoadedPackagesThatDidNotSucceed.IsEmpty();
247     Вызывает TransactionallyLoadedPackagesThatDidNotSucceed.Add(PackagePathAsString)
249     Если (bFirst)
251       Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnComplete([this] { UE::TScopeLock _(Mutex); for (const FString& PackagePathAsString : TransactionallyLoadedPackagesThatDidNotSucceed) { FMapPayload MapPayload; // This can return false if we've issued multiple async loads to the same failing
										// package within a transaction. The first would remove the element from the cache
										// then all subsequent wouldn't find a map payload. if (PackageCache.RemoveAndCopyValue(PackagePathAsString, MapPayload)) { // We'll remove this later - but do an additional check that we definitely only // removed a package that did not succeed (as we intended). ensure(MapPayload.Result != EAsyncLoadingResult::Succeeded); } } TransactionallyLoadedPackagesThatDidNotSucceed.Empty(); }); });
275       Вызывает ensure(Status == AutoRTFM::ETransactionStatus::Executing)
283   Операция — (void)AutoRTFM::Close([&] { ensure(MapPayload->IsStillValid()); UPackage* const Package = MapPayload->GetPackage().Get(); // Now that the package has come into actual use we rename it to the actual // package name that it originally was conceived with, making it discoverable // in `FindObject` calls. if (Package) { Package->Rename(*CustomPackageName.ToString(), nullptr, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); } InCompletionDelegate.ExecuteIfBound(CustomPackageName, Package, MapPayload->Result); })
300   Возвращает PackageCacheHit
```

<a id="sym-1241472"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70302

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 201 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70302
```

Лямбда AST · строки 201–206

```
200 Захват лямбды — [&]
202 Вызывает AutoRTFM::OnAbort([this, Index] { TransactionallyDeferredLoadPackages[Index].CompletionDelegate.Unbind(); })
```

<a id="sym-1241473"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70302::__anon1a06a2b70402

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 203 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70302::__anon1a06a2b70402
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [this, Index]
204 Вызывает TransactionallyDeferredLoadPackages[Index].CompletionDelegate.Unbind()
```

<a id="sym-1241474"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70502

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 216 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70502
```

Лямбда AST · строки 216–230

```
215 Захват лямбды — [&]
217 Вызывает AutoRTFM::OnCommit([this] { DrainTransactionallyDeferredLoadPackages(); })
218 Вызывает AutoRTFM::OnComplete([this] { if (!TransactionallyDeferredLoadPackages.IsEmpty()) { for (const FTransactionallyDeferredLoadPackagePayload& Payload : TransactionallyDeferredLoadPackages) { UE_LOGF(LogStreaming, Display, "Ignoring aborted load for package '%ls'", *Payload.PackagePath.GetDebugNameWithExtension()); } TransactionallyDeferredLoadPackages.Empty(); } })
```

<a id="sym-1241475"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70502::__anon1a06a2b70602

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 217 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70502::__anon1a06a2b70602
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [this]
217 Вызывает DrainTransactionallyDeferredLoadPackages()
```

<a id="sym-1241476"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70502::__anon1a06a2b70702

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 219 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70502::__anon1a06a2b70702
```

Лямбда AST · строки 219–229

```
218 Захват лямбды — [this]
220 Если (!TransactionallyDeferredLoadPackages.IsEmpty())
222   Перебор — for (const FTransactionallyDeferredLoadPackagePayload& Payload : TransactionallyDeferredLoadPackages)
224     Вызывает UE_LOGF(LogStreaming, Display, "Ignoring aborted load for package '%ls'", *Payload.PackagePath.GetDebugNameWithExtension())
227   Вызывает TransactionallyDeferredLoadPackages.Empty()
```

<a id="sym-1241477"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70802

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 252 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70802
```

Лямбда AST · строки 252–274

```
251 Захват лямбды — [&]
253 Вызывает AutoRTFM::OnComplete([this] { UE::TScopeLock _(Mutex); for (const FString& PackagePathAsString : TransactionallyLoadedPackagesThatDidNotSucceed) { FMapPayload MapPayload; // This can return false if we've issued multiple async loads to the same failing
										// package within a transaction. The first would remove the element from the cache
										// then all subsequent wouldn't find a map payload. if (PackageCache.RemoveAndCopyValue(PackagePathAsString, MapPayload)) { // We'll remove this later - but do an additional check that we definitely only // removed a package that did not succeed (as we intended). ensure(MapPayload.Result != EAsyncLoadingResult::Succeeded); } } TransactionallyLoadedPackagesThatDidNotSucceed.Empty(); })
```

<a id="sym-1241478"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70802::__anon1a06a2b70902

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 254 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70802::__anon1a06a2b70902
```

Лямбда AST · строки 254–273

```
253 Захват лямбды — [this]
255 Объявляет — UE::TScopeLock _(Mutex);
257 Перебор — for (const FString& PackagePathAsString : TransactionallyLoadedPackagesThatDidNotSucceed)
259   Объявляет — FMapPayload MapPayload;
264   Если (PackageCache.RemoveAndCopyValue(PackagePathAsString, MapPayload))
268     Вызывает ensure(MapPayload.Result != EAsyncLoadingResult::Succeeded)
272 Вызывает TransactionallyLoadedPackagesThatDidNotSucceed.Empty()
```

<a id="sym-1241479"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70a02

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 284 · function

```
FTransactionallySafeAsyncPackageLoader::LoadPackage::__anon1a06a2b70202::__anon1a06a2b70a02
```

Лямбда AST · строки 284–298

```
283 Захват лямбды — [&]
285 Вызывает ensure(MapPayload->IsStillValid())
287 Объявляет — UPackage* const Package = MapPayload->GetPackage().Get();
292 Если (Package)
294   Вызывает Package->Rename(*CustomPackageName.ToString(), nullptr, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
297 Вызывает InCompletionDelegate.ExecuteIfBound(CustomPackageName, Package, MapPayload->Result)
```

<a id="sym-1241480"></a>

## FTransactionallySafeAsyncPackageLoader::LoadPackage

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 317 · function

```
int32 FTransactionallySafeAsyncPackageLoader::LoadPackage(const FPackagePath & PackagePath,FLoadPackageAsyncOptionalParams OptionalParams)
```

AST · строки 317–334

```
319 Объявляет — FLoadPackageAsyncDelegate CompletionDelegate;
321 Если (OptionalParams.CompletionDelegate.IsValid())
323   Записывает в CompletionDelegate значение *OptionalParams.CompletionDelegate.Get()
326 Возвращает LoadPackage(PackagePath, OptionalParams.CustomPackageName, CompletionDelegate, OptionalParams.PackageFlags, OptionalParams.PIEInstanceID, OptionalParams.PackagePriority, OptionalParams.InstancingContext, OptionalParams.LoadFlags)
```

<a id="sym-1241481"></a>

## FTransactionallySafeAsyncPackageLoader::ProcessLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 336 · function

```
EAsyncPackageState::Type FTransactionallySafeAsyncPackageLoader::ProcessLoading(bool bUseTimeLimit,bool bUseFullTimeLimit,double TimeLimit)
```

AST · строки 336–340

```
338 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
339 Возвращает WrappedPackageLoader->ProcessLoading(bUseTimeLimit, bUseFullTimeLimit, TimeLimit)
```

<a id="sym-1241482"></a>

## FTransactionallySafeAsyncPackageLoader::ProcessLoadingUntilComplete

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 342 · function

```
EAsyncPackageState::Type FTransactionallySafeAsyncPackageLoader::ProcessLoadingUntilComplete(TFunctionRef<bool ()> CompletionPredicate,double TimeLimit)
```

AST · строки 342–346

```
344 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
345 Возвращает WrappedPackageLoader->ProcessLoadingUntilComplete(CompletionPredicate, TimeLimit)
```

<a id="sym-1241483"></a>

## FTransactionallySafeAsyncPackageLoader::CancelLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 348 · function

```
void FTransactionallySafeAsyncPackageLoader::CancelLoading()
```

AST · строки 348–352

```
350 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
351 Вызывает WrappedPackageLoader->CancelLoading()
```

<a id="sym-1241484"></a>

## FTransactionallySafeAsyncPackageLoader::SuspendLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 354 · function

```
void FTransactionallySafeAsyncPackageLoader::SuspendLoading()
```

AST · строки 354–358

```
356 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
357 Вызывает WrappedPackageLoader->SuspendLoading()
```

<a id="sym-1241485"></a>

## FTransactionallySafeAsyncPackageLoader::ResumeLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 360 · function

```
void FTransactionallySafeAsyncPackageLoader::ResumeLoading()
```

AST · строки 360–364

```
362 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
363 Вызывает WrappedPackageLoader->ResumeLoading()
```

<a id="sym-1241486"></a>

## FTransactionallySafeAsyncPackageLoader::FlushLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 366 · function

```
void FTransactionallySafeAsyncPackageLoader::FlushLoading(TConstArrayView<int32> RequestIds)
```

AST · строки 366–474

```
368 Если (AutoRTFM::IsClosed())
370   Вызывает AutoRTFM::Open([&] { if (RequestIds.IsEmpty() && TransactionallyDeferredLoadPackages.IsEmpty()) { const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnCommit([this] { WrappedPackageLoader->FlushLoading({}); }); }); check(Status == AutoRTFM::ETransactionStatus::Executing); return; } const int32 LastMaxFlushedRequestId = GetLastMaxFlushedRequestId(); bool bSkipRetry = true; for (const int32 RequestId : RequestIds) { if (PackageCacheHit == RequestId) { continue; } if ((RequestId <= LastMaxFlushedRequestId) && (PackageCacheMiss != RequestId)) { continue; } bSkipRetry = false; break; } if (!bSkipRetry) { TArray<int32> RequestIdsClone; for (const int32 RequestId : RequestIds) { // Filter out our special return status' for package cache hit and miss. // The wrapped underlying async package loader does not understand them. if ((PackageCacheHit == RequestId) || (PackageCacheMiss == RequestId)) { continue; } RequestIdsClone.Add(RequestId); } const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnRetry([this, RequestIdsClone = ::MoveTemp(RequestIdsClone)]() mutable { UE_LOGF(LogStreaming, Display, "A call to `FlushLoading` that is flushing non-cached packages is causing Verse to abort and retry."); DrainTransactionallyDeferredLoadPackages(&RequestIdsClone, true); UpdateMaxFlushedRequestId(RequestIdsClone); WrappedPackageLoader->FlushLoading(RequestIdsClone); UE_LOGF(LogStreaming, Display, "`FlushLoading` has completed after Verse aborted, and we are now retrying."); }); AutoRTFM::CascadingRetryTransaction(); }); check(Status == AutoRTFM::ETransactionStatus::AbortedByCascadingRetry); } })
436 Иначе
438   Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
439   Вызывает UpdateMaxFlushedRequestId(RequestIds)
441   Если (INDEX_NONE != RequestIds.Find(PackageCacheMiss))
448     Вызывает WrappedPackageLoader->FlushLoading({})
450   Иначе
450     Если (INDEX_NONE != RequestIds.Find(PackageCacheHit))
455       Объявляет — TArray<int32> SubsetOfRequestIds;
457       Перебор — for (const int32 RequestId : RequestIds)
459         Если (PackageCacheHit == RequestId)
461           Переходит к следующей итерации — continue;
464         Вызывает SubsetOfRequestIds.Add(RequestId)
467       Вызывает WrappedPackageLoader->FlushLoading(SubsetOfRequestIds)
469     Иначе
471       Вызывает WrappedPackageLoader->FlushLoading(RequestIds)
```

<a id="sym-1241487"></a>

## FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 371 · function

```
FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02
```

Лямбда AST · строки 371–434

```
370 Захват лямбды — [&]
372 Если (RequestIds.IsEmpty() && TransactionallyDeferredLoadPackages.IsEmpty())
374   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnCommit([this] { WrappedPackageLoader->FlushLoading({}); }); });
381   Вызывает check(Status == AutoRTFM::ETransactionStatus::Executing)
382   Завершает вызов без значения
385 Объявляет — const int32 LastMaxFlushedRequestId = GetLastMaxFlushedRequestId();
387 Объявляет — bool bSkipRetry = true;
388 Перебор — for (const int32 RequestId : RequestIds)
390   Если (PackageCacheHit == RequestId)
392     Переходит к следующей итерации — continue;
395   Если ((RequestId <= LastMaxFlushedRequestId) && (PackageCacheMiss != RequestId))
397     Переходит к следующей итерации — continue;
400   Записывает в bSkipRetry значение false
401   Выходит из ближайшего цикла или switch — break;
404 Если (!bSkipRetry)
406   Объявляет — TArray<int32> RequestIdsClone;
408   Перебор — for (const int32 RequestId : RequestIds)
412     Если ((PackageCacheHit == RequestId) || (PackageCacheMiss == RequestId))
414       Переходит к следующей итерации — continue;
417     Вызывает RequestIdsClone.Add(RequestId)
420   Объявляет — const AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { AutoRTFM::OnRetry([this, RequestIdsClone = ::MoveTemp(RequestIdsClone)]() mutable { UE_LOGF(LogStreaming, Display, "A call to `FlushLoading` that is flushing non-cached packages is causing Verse to abort and retry."); DrainTransactionallyDeferredLoadPackages(&RequestIdsClone, true); UpdateMaxFlushedRequestId(RequestIdsClone); WrappedPackageLoader->FlushLoading(RequestIdsClone); UE_LOGF(LogStreaming, Display, "`FlushLoading` has completed after Verse aborted, and we are now retrying."); }); AutoRTFM::CascadingRetryTransaction(); });
432   Вызывает check(Status == AutoRTFM::ETransactionStatus::AbortedByCascadingRetry)
```

<a id="sym-1241488"></a>

## FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70c02

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 375 · function

```
FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70c02
```

Лямбда AST · строки 375–380

```
374 Захват лямбды — [&]
376 Вызывает AutoRTFM::OnCommit([this] { WrappedPackageLoader->FlushLoading({}); })
```

<a id="sym-1241489"></a>

## FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70c02::__anon1a06a2b70d02

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 377 · function

```
FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70c02::__anon1a06a2b70d02
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [this]
378 Вызывает WrappedPackageLoader->FlushLoading({})
```

<a id="sym-1241490"></a>

## FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70e02

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 421 · function

```
FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70e02
```

Лямбда AST · строки 421–431

```
420 Захват лямбды — [&]
422 Вызывает AutoRTFM::OnRetry([this, RequestIdsClone = ::MoveTemp(RequestIdsClone)]() mutable { UE_LOGF(LogStreaming, Display, "A call to `FlushLoading` that is flushing non-cached packages is causing Verse to abort and retry."); DrainTransactionallyDeferredLoadPackages(&RequestIdsClone, true); UpdateMaxFlushedRequestId(RequestIdsClone); WrappedPackageLoader->FlushLoading(RequestIdsClone); UE_LOGF(LogStreaming, Display, "`FlushLoading` has completed after Verse aborted, and we are now retrying."); })
430 Вызывает AutoRTFM::CascadingRetryTransaction()
```

<a id="sym-1241491"></a>

## FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70e02::__anon1a06a2b70f02

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 423 · function

```
FTransactionallySafeAsyncPackageLoader::FlushLoading::__anon1a06a2b70b02::__anon1a06a2b70e02::__anon1a06a2b70f02()
```

Лямбда AST · строки 423–429

```
422 Захват лямбды — [this, RequestIdsClone = ::MoveTemp(RequestIdsClone)]
424 Вызывает UE_LOGF(LogStreaming, Display, "A call to `FlushLoading` that is flushing non-cached packages is causing Verse to abort and retry.")
425 Вызывает DrainTransactionallyDeferredLoadPackages(&RequestIdsClone, true)
426 Вызывает UpdateMaxFlushedRequestId(RequestIdsClone)
427 Вызывает WrappedPackageLoader->FlushLoading(RequestIdsClone)
428 Вызывает UE_LOGF(LogStreaming, Display, "`FlushLoading` has completed after Verse aborted, and we are now retrying.")
```

<a id="sym-1241492"></a>

## FTransactionallySafeAsyncPackageLoader::GetNumQueuedPackages

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 476 · function

```
int32 FTransactionallySafeAsyncPackageLoader::GetNumQueuedPackages()
```

Возвращает результат WrappedPackageLoader->GetNumQueuedPackages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает WrappedPackageLoader->GetNumQueuedPackages()
```

<a id="sym-1241493"></a>

## FTransactionallySafeAsyncPackageLoader::GetNumAsyncPackages

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 481 · function

```
int32 FTransactionallySafeAsyncPackageLoader::GetNumAsyncPackages()
```

Возвращает результат WrappedPackageLoader->GetNumAsyncPackages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает WrappedPackageLoader->GetNumAsyncPackages()
```

<a id="sym-1241494"></a>

## FTransactionallySafeAsyncPackageLoader::GetAsyncLoadPercentage

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 486 · function

```
float FTransactionallySafeAsyncPackageLoader::GetAsyncLoadPercentage(const FName & PackageName)
```

Возвращает результат WrappedPackageLoader->GetAsyncLoadPercentage с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 486–489

```
488 Возвращает WrappedPackageLoader->GetAsyncLoadPercentage(PackageName)
```

<a id="sym-1241495"></a>

## FTransactionallySafeAsyncPackageLoader::IsAsyncLoadingSuspended

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 491 · function

```
bool FTransactionallySafeAsyncPackageLoader::IsAsyncLoadingSuspended()
```

Возвращает результат WrappedPackageLoader->IsAsyncLoadingSuspended без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает WrappedPackageLoader->IsAsyncLoadingSuspended()
```

<a id="sym-1241496"></a>

## FTransactionallySafeAsyncPackageLoader::IsInAsyncLoadThread

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 496 · function

```
bool FTransactionallySafeAsyncPackageLoader::IsInAsyncLoadThread()
```

Возвращает результат WrappedPackageLoader->IsInAsyncLoadThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает WrappedPackageLoader->IsInAsyncLoadThread()
```

<a id="sym-1241497"></a>

## FTransactionallySafeAsyncPackageLoader::IsMultithreaded

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 501 · function

```
bool FTransactionallySafeAsyncPackageLoader::IsMultithreaded()
```

Возвращает результат WrappedPackageLoader->IsMultithreaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает WrappedPackageLoader->IsMultithreaded()
```

<a id="sym-1241498"></a>

## FTransactionallySafeAsyncPackageLoader::IsAsyncLoadingPackages

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 506 · function

```
bool FTransactionallySafeAsyncPackageLoader::IsAsyncLoadingPackages()
```

AST · строки 506–509

```
508 Возвращает !TransactionallyDeferredLoadPackages.IsEmpty() || WrappedPackageLoader->IsAsyncLoadingPackages()
```

<a id="sym-1241499"></a>

## FTransactionallySafeAsyncPackageLoader::NotifyConstructedDuringAsyncLoading

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 511 · function

```
void FTransactionallySafeAsyncPackageLoader::NotifyConstructedDuringAsyncLoading(UObject * Object,bool bSubObject)
```

AST · строки 511–515

```
513 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
514 Вызывает WrappedPackageLoader->NotifyConstructedDuringAsyncLoading(Object, bSubObject)
```

<a id="sym-1241500"></a>

## FTransactionallySafeAsyncPackageLoader::NotifyUnreachableObjects

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 517 · function

```
void FTransactionallySafeAsyncPackageLoader::NotifyUnreachableObjects(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

AST · строки 517–521

```
519 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
520 Вызывает WrappedPackageLoader->NotifyUnreachableObjects(UnreachableObjects)
```

<a id="sym-1241501"></a>

## FTransactionallySafeAsyncPackageLoader::NotifyRegistrationEvent

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 523 · function

```
void FTransactionallySafeAsyncPackageLoader::NotifyRegistrationEvent(FName PackageName,FName Name,ENotifyRegistrationType NotifyRegistrationType,ENotifyRegistrationPhase NotifyRegistrationPhase,FTypeConstructFunc * InRegister,bool InbDynamic,UObject * FinishedObject)
```

AST · строки 523–527

```
525 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
526 Вызывает WrappedPackageLoader->NotifyRegistrationEvent(PackageName, Name, NotifyRegistrationType, NotifyRegistrationPhase, InRegister, InbDynamic, FinishedObject)
```

<a id="sym-1241502"></a>

## FTransactionallySafeAsyncPackageLoader::NotifyScriptVersePackage

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 529 · function

```
void FTransactionallySafeAsyncPackageLoader::NotifyScriptVersePackage(Verse::VPackage * Package)
```

AST · строки 529–533

```
531 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
532 Вызывает WrappedPackageLoader->NotifyScriptVersePackage(Package)
```

<a id="sym-1241503"></a>

## FTransactionallySafeAsyncPackageLoader::NotifyRegistrationComplete

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 535 · function

```
void FTransactionallySafeAsyncPackageLoader::NotifyRegistrationComplete()
```

AST · строки 535–539

```
537 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
538 Вызывает WrappedPackageLoader->NotifyRegistrationComplete()
```

<a id="sym-1241504"></a>

## FTransactionallySafeAsyncPackageLoader::GetLoaderType

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 541 · function

```
ELoaderType FTransactionallySafeAsyncPackageLoader::GetLoaderType() const
```

Возвращает результат WrappedPackageLoader->GetLoaderType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает WrappedPackageLoader->GetLoaderType()
```

<a id="sym-1241505"></a>

## FTransactionallySafeAsyncPackageLoader::FMapPayload::FMapPayload

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 570 · prototype

```
FTransactionallySafeAsyncPackageLoader::FMapPayload::FMapPayload()
```

Явное объявление · строки 570–570

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1241506"></a>

## FTransactionallySafeAsyncPackageLoader::FMapPayload::FMapPayload

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 571 · function

```
FTransactionallySafeAsyncPackageLoader::FMapPayload::FMapPayload(UPackage * const LoadedPackage,EAsyncLoadingResult::Type Result)
```

AST · строки 571–572

```
571 Инициализирует — : LoadedPackages({ MakeWeakObjectPtr(LoadedPackage) }), Result(Result)
572 Пустое тело функции.
```

<a id="sym-1241507"></a>

## FTransactionallySafeAsyncPackageLoader::FMapPayload::IsStillValid

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 578 · function

```
bool FTransactionallySafeAsyncPackageLoader::FMapPayload::IsStillValid() const
```

AST · строки 578–598

```
582 Если (EAsyncLoadingResult::Succeeded == Result)
584   Объявляет — TWeakObjectPtr<UPackage> Package = GetPackage();
587   Если (!Package.IsValid())
589     Возвращает false
592   Возвращает true
594 Иначе
596   Возвращает true
```

<a id="sym-1241508"></a>

## FTransactionallySafeAsyncPackageLoader::FMapPayload::GetPackage

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 600 · function

```
TWeakObjectPtr<UPackage> FTransactionallySafeAsyncPackageLoader::FMapPayload::GetPackage() const
```

AST · строки 600–634

```
602 Если (LoadedPackages.IsEmpty())
604   Возвращает nullptr
607 Перебор — for (TWeakObjectPtr<UPackage> LoadedPackage : LoadedPackages)
609   Если (LoadedPackage.IsValid())
611     Объявляет — const FName NameWithoutNumber(LoadedPackage->GetFName(), 0);
614     Объявляет — const EName* const NameOrNull = NameWithoutNumber.ToEName();
616     Если (NameOrNull && (*NameOrNull == NAME_TrashedPackage))
618       Переходит к следующей итерации — continue;
623     Объявляет — static FString TrashedPackage = FName(NAME_TrashedPackage).ToString();
624     Объявляет — const bool bIsTrashedPackage = LoadedPackage->GetFName().ToString().StartsWith(TrashedPackage);
626     Если (ensureMsgf(!bIsTrashedPackage, TEXT("Loaded package named '%s'"), *LoadedPackage->GetFName().ToString()))
628       Возвращает LoadedPackage
633 Возвращает nullptr
```

<a id="sym-1241509"></a>

## FTransactionallySafeAsyncPackageLoader::UpdateMaxFlushedRequestId

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 641 · function

```
void FTransactionallySafeAsyncPackageLoader::UpdateMaxFlushedRequestId(const TConstArrayView<int32> RequestIds)
```

AST · строки 641–649

```
643 Объявляет — UE::TScopeLock _(Mutex);
645 Перебор — for (const int32 RequestId : RequestIds)
647   Записывает в MaxFlushedRequestId значение FMath::Max(MaxFlushedRequestId, RequestId)
```

<a id="sym-1241510"></a>

## FTransactionallySafeAsyncPackageLoader::GetLastMaxFlushedRequestId

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 651 · function

```
int32 FTransactionallySafeAsyncPackageLoader::GetLastMaxFlushedRequestId()
```

AST · строки 651–655

```
653 Объявляет — UE::TScopeLock _(Mutex);
654 Возвращает MaxFlushedRequestId
```

<a id="sym-1241511"></a>

## FTransactionallySafeAsyncPackageLoader::LoadAndCachePackage

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 657 · function

```
int32 FTransactionallySafeAsyncPackageLoader::LoadAndCachePackage(const FPackagePath & PackagePath,FName CustomPackageName,FLoadPackageAsyncDelegate InCompletionDelegate,EPackageFlags InPackageFlags,int32 InPIEInstanceID,int32 InPackagePriority,const FLinkerInstancingContext * InInstancingContext,uint32 InLoadFlags)
```

AST · строки 657–715

```
667 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
669 Объявляет — FString PackagePathStr = PackagePath.GetDebugNameWithExtension();
671 Объявляет — FLoadPackageAsyncDelegate WrapperDelegate;
672 Вызывает WrapperDelegate.BindLambda([this, PackagePathStr, CustomPackageName, CompletionDelegate = ::MoveTemp(InCompletionDelegate)]( const FName& Name, UPackage* const Package, EAsyncLoadingResult::Type Type) { const bool bRetrying = AutoRTFM::IsRetrying(); // If we are retrying the transaction we will cache everything but cancelled loads. const bool bShouldCacheIfRetrying = bRetrying && (EAsyncLoadingResult::Canceled != Type); // But if we are not (EG. we are outside a transaction nest), we only cache succeeded loads. const bool bShouldCacheIfNotRetrying = !bRetrying && (EAsyncLoadingResult::Succeeded == Type); if (bShouldCacheIfRetrying || bShouldCacheIfNotRetrying) { UE::TScopeLock _(Mutex); if (FMapPayload* const Payload = PackageCache.Find(PackagePathStr)) { // If we are not retrying it means we've done a package load outside of a transaction, // so we want to just forget all previous loaded packages, and start from a blank array. if (!bRetrying) { Payload->LoadedPackages.Empty(); } Payload->LoadedPackages.Add(Package); } else { PackageCache.FindOrAdd(PackagePathStr) = FMapPayload(Package, Type); } } CompletionDelegate.ExecuteIfBound(Name, Package, Type); })
707 Возвращает WrappedPackageLoader->LoadPackage(PackagePath, CustomPackageName, WrapperDelegate, InPackageFlags, InPIEInstanceID, InPackagePriority, InInstancingContext, InLoadFlags)
```

<a id="sym-1241512"></a>

## FTransactionallySafeAsyncPackageLoader::LoadAndCachePackage::__anon1a06a2b71002

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 674 · function

```
FTransactionallySafeAsyncPackageLoader::LoadAndCachePackage::__anon1a06a2b71002( const FName& Name, UPackage* const Package, EAsyncLoadingResult::Type Type)
```

Лямбда AST · строки 674–705

```
672 Захват лямбды — [this, PackagePathStr, CustomPackageName, CompletionDelegate = ::MoveTemp(InCompletionDelegate)]
675 Объявляет — const bool bRetrying = AutoRTFM::IsRetrying();
678 Объявляет — const bool bShouldCacheIfRetrying = bRetrying && (EAsyncLoadingResult::Canceled != Type);
681 Объявляет — const bool bShouldCacheIfNotRetrying = !bRetrying && (EAsyncLoadingResult::Succeeded == Type);
683 Если (bShouldCacheIfRetrying || bShouldCacheIfNotRetrying)
685   Объявляет — UE::TScopeLock _(Mutex);
687   Если (FMapPayload* const Payload = PackageCache.Find(PackagePathStr))
691     Если (!bRetrying)
693       Вызывает Payload->LoadedPackages.Empty()
696     Вызывает Payload->LoadedPackages.Add(Package)
698   Иначе
700     Записывает в PackageCache.FindOrAdd(PackagePathStr) значение FMapPayload(Package, Type)
704 Вызывает CompletionDelegate.ExecuteIfBound(Name, Package, Type)
```

<a id="sym-1241513"></a>

## FTransactionallySafeAsyncPackageLoader::DrainTransactionallyDeferredLoadPackages

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 717 · function

```
void FTransactionallySafeAsyncPackageLoader::DrainTransactionallyDeferredLoadPackages(TArray<int32> * RequestIds=nullptr,const bool bLogPackagePaths=false)
```

AST · строки 717–748

```
719 Вызывает AutoRTFM::UnreachableIfTransactional(UnreachableMessage)
720 Объявляет — const bool bIsRetrying = AutoRTFM::IsRetrying();
722 Перебор — for (const FTransactionallyDeferredLoadPackagePayload& Payload : TransactionallyDeferredLoadPackages)
724   Объявляет — const int32 RequestId = LoadAndCachePackage(Payload.PackagePath, bIsRetrying ? MakeUniqueObjectName(nullptr, UPackage::StaticClass(), NAME_AutoRTFMUnusedPackage) : Payload.CustomPackageName, bIsRetrying ? FLoadPackageAsyncDelegate() : Payload.CompletionDelegate, Payload.PackageFlags, Payload.PIEInstanceID, Payload.PackagePriority, Payload.InstancingContext.GetPtrOrNull(), Payload.LoadFlags);
733   Если (RequestIds)
735     Вызывает RequestIds->Add(RequestId)
739 Если (bLogPackagePaths)
741   Перебор — for (const FTransactionallyDeferredLoadPackagePayload& Payload : TransactionallyDeferredLoadPackages)
743     Вызывает UE_LOGF(LogStreaming, Display, "Loading and caching '%ls' in the transactionally-safe async loader.", *Payload.PackagePath.GetDebugNameWithExtension())
747 Вызывает TransactionallyDeferredLoadPackages.Empty()
```

<a id="sym-1241514"></a>

## MakeTransactionallySafeAsyncPackageLoader

Source/Runtime/CoreUObject/Private/Serialization/TransactionallySafeAsyncLoading.cpp, строка 755 · function

```
IAsyncPackageLoader * MakeTransactionallySafeAsyncPackageLoader(IAsyncPackageLoader * const InWrappedPackageLoader)
```

AST · строки 755–763

```
757 Ветка препроцессора — #if UE_AUTORTFM_ENABLED
758   Возвращает new FTransactionallySafeAsyncPackageLoader(InWrappedPackageLoader)
759   Ветка препроцессора — #else
760     Вызывает checkf(UE_AUTORTFM_ENABLED, TEXT("MakeTransactionallySafeAsyncPackageLoader() called without AutoRTFM instrumentation enabled for CoreUObject"))
761     Возвращает InWrappedPackageLoader
```

<a id="sym-1241515"></a>

## FDefaultStruct::FDefaultStruct

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 43 · function

```
FDefaultStruct::FDefaultStruct(const uint8 * InData,const UStruct * InStruct)
```

AST · строки 43–60

```
44 Инициализирует — : Data(InData)
46 Записывает в StructStart значение 0
47 Записывает в StructEnd значение 0
48 Если (InData)
50   Если (const UClass* StructAsClass = Cast<const UClass>(InStruct))
52     Записывает в StructStart значение StructAsClass->GetPropertiesStartOffset()
53     Записывает в StructEnd значение InStruct->GetPropertiesSize() + StructStart
55   Иначе
57     Записывает в StructEnd значение InStruct->GetPropertiesSize()
```

<a id="sym-1241516"></a>

## FDefaultStruct::FDefaultStruct

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 64 · function

```
FDefaultStruct::FDefaultStruct(const uint8 * InData,const UStruct * InStruct)
```

AST · строки 64–64

```
64 Инициализирует — : Data(InData), Struct(InStruct)
64 Пустое тело функции.
```

<a id="sym-1241517"></a>

## FUnversionedPropertySerializer::FUnversionedPropertySerializer

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 76 · function

```
FUnversionedPropertySerializer::FUnversionedPropertySerializer(FProperty * InProperty,int32 InArrayIndex)
```

AST · строки 76–94

```
77 Инициализирует — : Property(InProperty) #if CACHE_UNVERSIONED_PROPERTY_SCHEMA , Offset(Property->GetOffset_ForInternal() + Property->GetElementSize() * InArrayIndex) , bSerializeAsInteger(CanSerializeAsInteger(Property)) , bIsOptional(IsOptional(Property->GetClass()->GetCastFlags())) #if WITH_EDITORONLY_DATA , bHasRequiredParam(Property->HasAnyPropertyFlags(CPF_RequiredParm)) #endif , IntType(GetIntType(Property->GetMinAlignment())) #else , ArrayIndex(InArrayIndex)
90 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
91   Объявляет — uint32 IntNum = GetIntNum(InProperty, IntType);
92   Записывает в FastZeroIntNum значение (CanSerializeAsZero(InProperty, IntType) & (IntNum < 256)) ? static_cast<uint8>(IntNum) : uint8(0)
```

<a id="sym-1241518"></a>

## FUnversionedPropertySerializer::GetProperty

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 96 · function

```
FProperty * FUnversionedPropertySerializer::GetProperty() const
```

AST · строки 96–99

```
98 Возвращает Property
```

<a id="sym-1241519"></a>

## FUnversionedPropertySerializer::GetValue

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 101 · function

```
void * FUnversionedPropertySerializer::GetValue(uint8 * Data) const
```

AST · строки 101–108

```
103 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
104   Возвращает Data + Offset
105   Ветка препроцессора — #else
106     Возвращает Property->ContainerPtrToValuePtr<uint8>(Data, ArrayIndex)
```

<a id="sym-1241520"></a>

## FUnversionedPropertySerializer::GetValue

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 110 · function

```
const void * FUnversionedPropertySerializer::GetValue(const uint8 * Data) const
```

AST · строки 110–113

```
112 Возвращает GetValue(const_cast<uint8*>(Data))
```

<a id="sym-1241521"></a>

## FUnversionedPropertySerializer::GetDefaultValue

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 115 · function

```
const void * FUnversionedPropertySerializer::GetDefaultValue(FDefaultStruct Defaults) const
```

AST · строки 115–122

```
117 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
118   Возвращает Offset >= Defaults.StructStart && Offset < Defaults.StructEnd ? Defaults.Data + Offset : nullptr
119   Ветка препроцессора — #else
120     Возвращает Property->ContainerPtrToValuePtrForDefaults<uint8>(Defaults.Struct, Defaults.Data)
```

<a id="sym-1241522"></a>

## FUnversionedPropertySerializer::Serialize

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 124 · function

```
void FUnversionedPropertySerializer::Serialize(FStructuredArchive::FSlot Slot,uint8 * Data,FDefaultStruct Defaults) const
```

AST · строки 124–146

```
126 Ветка препроцессора — #if !CACHE_UNVERSIONED_PROPERTY_SCHEMA
127   Объявляет — bool bSerializeAsInteger = CanSerializeAsInteger(Property);
130 Если (bSerializeAsInteger)
132   Ветка препроцессора — #if !CACHE_UNVERSIONED_PROPERTY_SCHEMA
133     Объявляет — EIntegerType IntType = GetIntType(Property->GetMinAlignment());
135   Вызывает SerializeAsInteger(Slot, GetValue(Data), IntType)
137 Иначе
144   Вызывает Property->SerializeItem(Slot, GetValue(Data), GetDefaultValue(Defaults))
```

<a id="sym-1241523"></a>

## FUnversionedPropertySerializer::LoadZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 148 · function

```
void FUnversionedPropertySerializer::LoadZero(uint8 * Data) const
```

AST · строки 148–173

```
150 Объявляет — void* ValueData = GetValue(Data);
152 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
154   Если (FastZeroIntNum == 0)
156     Вызывает checkf(bIsOptional && Property->GetElementSize() >= 256, TEXT("Only large unset optionals should hit this loading path"))
157     Вызывает FMemory::Memzero(ValueData, Property->GetElementSize())
158     Завершает вызов без значения
160   Ветка препроцессора — #else
161     Объявляет — EIntegerType IntType = GetIntType(Property->GetMinAlignment());
162     Объявляет — uint32 FastZeroIntNum = GetIntNum(Property, IntType);
165 Выбор ветви — switch (IntType)
167   Ветка EIntegerType::Uint8
167     Вызывает MemZeroRange<uint8 >(ValueData, FastZeroIntNum)
167     Выходит из ближайшего цикла или switch — break;
168   Ветка EIntegerType::Uint16
168     Вызывает MemZeroRange<uint16>(ValueData, FastZeroIntNum)
168     Выходит из ближайшего цикла или switch — break;
169   Ветка EIntegerType::Uint32
169     Вызывает MemZeroRange<uint32>(ValueData, FastZeroIntNum)
169     Выходит из ближайшего цикла или switch — break;
170   Ветка EIntegerType::Uint64
170     Вызывает MemZeroRange<uint64>(ValueData, FastZeroIntNum)
170     Выходит из ближайшего цикла или switch — break;
171   Ветка default
171     Вызывает UE_ASSUME(0)
```

<a id="sym-1241524"></a>

## FUnversionedPropertySerializer::ShouldSaveAsZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 175 · function

```
bool FUnversionedPropertySerializer::ShouldSaveAsZero(const uint8 * Data) const
```

AST · строки 175–195

```
177 Ветка препроцессора — #if !CACHE_UNVERSIONED_PROPERTY_SCHEMA
178   Объявляет — EIntegerType IntType = GetIntType(Property->GetMinAlignment());
179   Объявляет — bool bIsOptional = IsOptional(Property->GetClass()->GetCastFlags());
180   Объявляет — uint32 FastZeroIntNum = CanSerializeAsZero(Property, IntType) ? GetIntNum(Property, IntType) : uint32(0);
183 Если (bIsOptional)
185   Возвращает FastZeroIntNum > 0 && !static_cast<const FOptionalProperty*>(Property)->IsSet(GetValue(Data))
187 Иначе
187   Если (FastZeroIntNum == 1)
189     Возвращает IsIntZero(GetValue(Data), IntType)
191   Иначе
193     Возвращает FastZeroIntNum > 0 && IsIntRangeZero(GetValue(Data), FastZeroIntNum, IntType)
```

<a id="sym-1241525"></a>

## FUnversionedPropertySerializer::IsDefault

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 197 · function

```
bool FUnversionedPropertySerializer::IsDefault(const uint8 * Data,FDefaultStruct Defaults,uint32 PortFlags) const
```

AST · строки 197–200

```
199 Возвращает Property->Identical(GetValue(Data), GetDefaultValue(Defaults), PortFlags)
```

<a id="sym-1241526"></a>

## FUnversionedPropertySerializer::HasRequiredParam

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 203 · function

```
bool FUnversionedPropertySerializer::HasRequiredParam() const
```

AST · строки 203–210

```
205 Ветка препроцессора — #if WITH_EDITORONLY_DATA && CACHE_UNVERSIONED_PROPERTY_SCHEMA
206   Возвращает bHasRequiredParam
207   Ветка препроцессора — #else
208     Возвращает Property->HasAnyPropertyFlags(CPF_RequiredParm)
```

<a id="sym-1241527"></a>

## FUnversionedPropertySerializer::IsOptional

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 215 · function

```
bool FUnversionedPropertySerializer::IsOptional(uint64 CastFlags)
```

AST · строки 215–218

```
217 Возвращает !!(CastFlags & CASTCLASS_FOptionalProperty)
```

<a id="sym-1241528"></a>

## FUnversionedPropertySerializer::GetIntNum

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 220 · function

```
uint32 FUnversionedPropertySerializer::GetIntNum(const FProperty * Property,EIntegerType IntType)
```

AST · строки 220–223

```
222 Возвращает Property->GetElementSize() / GetSizeOf(IntType)
```

<a id="sym-1241529"></a>

## FUnversionedPropertySerializer::CanSerializeAsZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 225 · function

```
bool FUnversionedPropertySerializer::CanSerializeAsZero(const FProperty * Property,EIntegerType IntType)
```

AST · строки 225–250

```
227 Объявляет — static constexpr uint32 MaxZeroComparisons = 16;
229 Объявляет — uint64 CastFlags = Property->GetClass()->GetCastFlags();
231 Если ((CastFlags & (CASTCLASS_FStructProperty | CASTCLASS_FBoolProperty)) == 0)
233   Вызывает checkf(GetIntNum(Property, IntType) < MaxZeroComparisons || IsOptional(CastFlags), TEXT("Unexpectedly large property type encountered %s"), *Property->GetName())
239   Возвращает Property->HasAllPropertyFlags(CPF_ZeroConstructor | CPF_NoDestructor)
241 Иначе
241   Если ((CastFlags & CASTCLASS_FBoolProperty) != 0)
243     Возвращает static_cast<const FBoolProperty*>(Property)->IsNativeBool()
245   Иначе
247     Объявляет — bool bIsAtomic = !!(static_cast<const FStructProperty*>(Property)->Struct->StructFlags & STRUCT_Atomic);
248     Возвращает bIsAtomic && GetIntNum(Property, IntType) < MaxZeroComparisons
```

<a id="sym-1241530"></a>

## FUnversionedPropertySerializer::CanSerializeAsInteger

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 252 · function

```
bool FUnversionedPropertySerializer::CanSerializeAsInteger(FProperty * Property)
```

AST · строки 252–262

```
254 Объявляет — uint64 CastFlags = Property->GetClass()->GetCastFlags();
256 Если ((CastFlags & CASTCLASS_FBoolProperty) != 0)
258   Возвращает static_cast<const FBoolProperty*>(Property)->IsNativeBool()
261 Возвращает (CastFlags & (CASTCLASS_FNumericProperty | CASTCLASS_FEnumProperty)) != 0
```

<a id="sym-1241531"></a>

## FUnversionedPropertySerializer::SerializeAs

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 265 · function

```
void FUnversionedPropertySerializer::SerializeAs(FStructuredArchive::FSlot Slot,void * Value)
```

AST · строки 265–268

```
267 Операция — Slot << *reinterpret_cast<T*>(Value)
```

<a id="sym-1241532"></a>

## FUnversionedPropertySerializer::SerializeAsInteger

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 270 · function

```
void FUnversionedPropertySerializer::SerializeAsInteger(FStructuredArchive::FSlot Slot,void * Value,EIntegerType IntType)
```

AST · строки 270–280

```
272 Выбор ветви — switch (IntType)
274   Ветка EIntegerType::Uint8
274     Операция — Slot << *reinterpret_cast< uint8*>(Value)
274     Выходит из ближайшего цикла или switch — break;
275   Ветка EIntegerType::Uint16
275     Операция — Slot << *reinterpret_cast<uint16*>(Value)
275     Выходит из ближайшего цикла или switch — break;
276   Ветка EIntegerType::Uint32
276     Операция — Slot << *reinterpret_cast<uint32*>(Value)
276     Выходит из ближайшего цикла или switch — break;
277   Ветка EIntegerType::Uint64
277     Операция — Slot << *reinterpret_cast<uint64*>(Value)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка default
278     Вызывает UE_ASSUME(0)
```

<a id="sym-1241533"></a>

## FUnversionedPropertySerializer::IsZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 283 · function

```
bool FUnversionedPropertySerializer::IsZero(const void * Value)
```

AST · строки 283–286

```
285 Возвращает *reinterpret_cast<const T*>(Value) == 0
```

<a id="sym-1241534"></a>

## FUnversionedPropertySerializer::IsIntZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 288 · function

```
bool FUnversionedPropertySerializer::IsIntZero(const void * Value,EIntegerType IntType)
```

AST · строки 288–292

```
290 Объявляет — static constexpr bool (*Functions[4])(const void*) = { &IsZero<uint8>, &IsZero<uint16>, &IsZero<uint32>, &IsZero<uint64> };
291 Возвращает (*Functions[static_cast<uint32>(IntType)])(Value)
```

<a id="sym-1241535"></a>

## FUnversionedPropertySerializer::IsRangeZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 295 · function

```
bool FUnversionedPropertySerializer::IsRangeZero(const void * Value,uint32 Num)
```

AST · строки 295–303

```
297 Объявляет — T Out = 0;
298 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
300   Обновляет Out операцией |= с reinterpret_cast<const T*>(Value)[Idx]
302 Возвращает Out == 0
```

<a id="sym-1241536"></a>

## FUnversionedPropertySerializer::IsIntRangeZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 305 · function

```
bool FUnversionedPropertySerializer::IsIntRangeZero(const void * Value,uint32 Num,EIntegerType IntType)
```

AST · строки 305–309

```
307 Объявляет — static constexpr bool (*Functions[4])(const void*, uint32 Num) = { &IsRangeZero<uint8>, &IsRangeZero<uint16>, &IsRangeZero<uint32>, &IsRangeZero<uint64> };
308 Возвращает (*Functions[static_cast<uint32>(IntType)])(Value, Num)
```

<a id="sym-1241537"></a>

## FUnversionedPropertySerializer::MemZeroRange

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 312 · function

```
void FUnversionedPropertySerializer::MemZeroRange(void * Value,uint32 Num)
```

AST · строки 312–319

```
314 Вызывает UE_ASSUME(Num > 0)
315 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
317   Записывает в reinterpret_cast<T*>(Value)[Idx] значение 0
```

<a id="sym-1241538"></a>

## FUnversionedPropertySerializer::GetSizeOf

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 321 · function

```
uint32 FUnversionedPropertySerializer::GetSizeOf(EIntegerType Type)
```

AST · строки 321–324

```
323 Возвращает 1u << static_cast<uint32>(Type)
```

<a id="sym-1241539"></a>

## FUnversionedPropertySerializer::Log2For1248

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 327 · function

```
uint32 FUnversionedPropertySerializer::Log2For1248(uint32 Bytes)
```

AST · строки 327–330

```
329 Возвращает (Bytes >> 1) - (Bytes >> 3)
```

<a id="sym-1241540"></a>

## FUnversionedPropertySerializer::GetIntType

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 332 · function

```
EIntegerType FUnversionedPropertySerializer::GetIntType(uint32 Alignment)
```

AST · строки 332–340

```
334 Если (Alignment >= 8)
336   Возвращает EIntegerType::Uint64
339 Возвращает static_cast<EIntegerType>(Log2For1248(Alignment))
```

<a id="sym-1241541"></a>

## FUnversionedStructSchema::Create

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 368 · function

```
FUnversionedStructSchema * FUnversionedStructSchema::Create(const UStruct * Struct,bool bSkipEditorOnly)
```

Границы Ctags с фрагментами · строки 368–408

```
370 Вызывает CA_ASSUME(Struct != nullptr)
371 Ветка препроцессора — #if WITH_EDITORONLY_DATA
372   Объявляет — FBlake3 HashBuilder;
373   Вызывает AppendClassMetaData(Struct, HashBuilder)
375 Объявляет — TArray<FUnversionedPropertySerializer, TInlineAllocator<256>> Serializers;
376 Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
378   Ветка препроцессора — #if WITH_EDITORONLY_DATA
379     Если (!bSkipEditorOnly || !Property->IsEditorOnlyProperty())
379       Операция — 
382   Ветка препроцессора — #if WITH_EDITORONLY_DATA
383     Вызывает Property->AppendSchemaHash(HashBuilder, bSkipEditorOnly)
385   Цикл — for (int32 ArrayIdx = 0, ArrayDim = Property->ArrayDim; ArrayIdx < ArrayDim; ++ArrayIdx)
387     Вызывает Serializers.Add(FUnversionedPropertySerializer(Property, ArrayIdx))
392 Объявляет — uint32 Bytes = sizeof(FUnversionedStructSchema) + Serializers.Num() * sizeof(FUnversionedPropertySerializer);
393 Объявляет — FUnversionedStructSchema* Schema = reinterpret_cast<FUnversionedStructSchema*>(FMemory::Malloc(Bytes, alignof(FUnversionedPropertySerializer)));
395 Ветка препроцессора — #if WITH_EDITORONLY_DATA
396   Объявляет — const UClass* StructAsClass = Cast<const UClass>(Struct);
397   Если (StructAsClass)
399     Объявляет — FAppendToClassSchemaContext Context(&HashBuilder);
400     Вызывает StructAsClass->CallAppendToClassSchema(Context)
402   Записывает в Schema->SchemaHash значение HashBuilder.Finalize()
404 Записывает в Schema->Num значение Serializers.Num()
405 Вызывает FMemory::Memcpy(Schema->Serializers, Serializers.GetData(), Serializers.Num() * sizeof(FUnversionedPropertySerializer))
407 Возвращает Schema
```

<a id="sym-1241542"></a>

## FUnversionedStructSchema::Delete

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 410 · function

```
void FUnversionedStructSchema::Delete(FUnversionedStructSchema * Schema)
```

AST · строки 410–417

```
412 Если (Schema)
414   Вызывает Schema->~FUnversionedStructSchema()
415   Вызывает FMemory::Free(Schema)
```

<a id="sym-1241543"></a>

## FUnversionedStructSchema::AppendObjectPath

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 420 · function

```
void FUnversionedStructSchema::AppendObjectPath(const UObject * Object,FBlake3 & HashBuilder)
```

AST · строки 420–426

```
422 Цикл — for (const UObject* Outer = Object; Outer; Outer = Outer->GetOuter())
424   Вызывает AppendHash(HashBuilder, Outer->GetFName())
```

<a id="sym-1241544"></a>

## FUnversionedStructSchema::AppendClassMetaData

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 428 · function

```
void FUnversionedStructSchema::AppendClassMetaData(const UStruct * Struct,FBlake3 & HashBuilder)
```

AST · строки 428–467

```
432 Объявляет — const UObject* Outermost = nullptr;
433 Цикл — for (const UObject* Outer = Struct; Outer; Outer = Outer->GetOuter())
435   Вызывает AppendHash(HashBuilder, Outer->GetFName())
436   Записывает в Outermost значение Outer
439 Объявляет — const UClass* StructAsClass = Cast<const UClass>(Struct);
440 Если (StructAsClass)
442   Вызывает AppendObjectPath(StructAsClass->ClassWithin, HashBuilder)
445 Объявляет — const TMap<FName, FString>* MetaData = nullptr;
446 Если (Struct != UPackage::StaticClass())
448   Если (const UPackage* Package = Cast<UPackage>(Outermost))
451     Объявляет — FMetaData& MetaDataObject = const_cast<UPackage*>(Package)->GetMetaData();
452     Записывает в MetaData значение MetaDataObject.GetMapForObject(Struct)
455 Если (MetaData)
457   Объявляет — TArray<FName, TInlineAllocator<16>> MetaDataNames;
458   Вызывает MetaData->GenerateKeyArray(MetaDataNames)
459   Вызывает Algo::Sort(MetaDataNames, FNameLexicalLess())
460   Перебор — for (FName MetaDataName : MetaDataNames)
462     Вызывает AppendHash(HashBuilder, MetaDataName)
463     Объявляет — const FString& Value = MetaData->FindChecked(MetaDataName);
464     Вызывает HashBuilder.Update(*Value, Value.Len() * sizeof(**Value))
```

<a id="sym-1241545"></a>

## FUnversionedStructSchema::CalculateSchemaHash

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 469 · function

```
FBlake3Hash FUnversionedStructSchema::CalculateSchemaHash(UStruct * Struct,bool bSkipEditorOnly)
```

AST · строки 469–480

```
471 Объявляет — FBlake3 HashBuilder;
472 Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
474   Если (!bSkipEditorOnly || !Property->IsEditorOnlyProperty())
476     Вызывает Property->AppendSchemaHash(HashBuilder, bSkipEditorOnly)
479 Возвращает HashBuilder.Finalize()
```

<a id="sym-1241546"></a>

## GetUnversionedSchema

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 484 · function

```
std::atomic<const FUnversionedStructSchema * > & GetUnversionedSchema(const UStruct * Struct,bool bSkipEditorOnly)
```

Границы Ctags · строки 484–491

```
486 Ветка препроцессора — #if WITH_EDITORONLY_DATA
487   Возвращает bSkipEditorOnly ? Struct->UnversionedGameSchema : Struct->UnversionedEditorSchema
488   Ветка препроцессора — #else
489     Возвращает Struct->UnversionedGameSchema
```

<a id="sym-1241547"></a>

## GetOrCreateUnversionedSchema

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 493 · function

```
const FUnversionedStructSchema & GetOrCreateUnversionedSchema(const UStruct * Struct,bool bSkipEditorOnly)
```

Границы Ctags · строки 493–532

```
495 Объявляет — std::atomic<const FUnversionedStructSchema*>* ExistingSchemaPtr = &GetUnversionedSchema(Struct, bSkipEditorOnly);
496 Если (const FUnversionedStructSchema* ExistingSchema = ExistingSchemaPtr->load(std::memory_order_acquire))
498   Возвращает *ExistingSchema
501 Объявляет — FUnversionedStructSchema* CreatedSchema = FUnversionedStructSchema::Create(Struct, bSkipEditorOnly);
503 Объявляет — auto DedupSchema = [ExistingSchemaPtr, CreatedSchema]() -> const FUnversionedStructSchema* { const FUnversionedStructSchema* ExistingSchema = nullptr; if (!ExistingSchemaPtr->compare_exchange_strong(ExistingSchema, CreatedSchema, std::memory_order_acq_rel, std::memory_order_acquire)) { FUnversionedStructSchema::Delete(CreatedSchema); check(ExistingSchema); return ExistingSchema; } return CreatedSchema; };
515 Если (AutoRTFM::IsClosed())
525   Вызывает AutoRTFM::OnCommit([DedupSchema]() { DedupSchema(); })
528   Возвращает *CreatedSchema
531 Возвращает *DedupSchema()
```

<a id="sym-1241548"></a>

## GetOrCreateUnversionedSchema::__anon37ad3f790102

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 504 · function

```
const FUnversionedStructSchema * GetOrCreateUnversionedSchema::__anon37ad3f790102()
```

Лямбда AST · строки 504–513

```
503 Захват лямбды — [ExistingSchemaPtr, CreatedSchema]
505 Объявляет — const FUnversionedStructSchema* ExistingSchema = nullptr;
506 Если (!ExistingSchemaPtr->compare_exchange_strong(ExistingSchema, CreatedSchema, std::memory_order_acq_rel, std::memory_order_acquire))
508   Вызывает FUnversionedStructSchema::Delete(CreatedSchema)
509   Вызывает check(ExistingSchema)
510   Возвращает ExistingSchema
512 Возвращает CreatedSchema
```

<a id="sym-1241549"></a>

## GetOrCreateUnversionedSchema::__anon37ad3f790202

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 525 · function

```
GetOrCreateUnversionedSchema::__anon37ad3f790202()
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [DedupSchema]
525 Вызывает DedupSchema()
```

<a id="sym-1241550"></a>

## FLinkWalkingSchemaIterator::FLinkWalkingSchemaIterator

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 544 · function

```
FLinkWalkingSchemaIterator::FLinkWalkingSchemaIterator()
```

AST · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-1241551"></a>

## FLinkWalkingSchemaIterator::FLinkWalkingSchemaIterator

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 546 · function

```
FLinkWalkingSchemaIterator::FLinkWalkingSchemaIterator(FProperty * FirstProperty,bool bInSkipEditorOnly)
```

Границы Ctags · строки 546–550

```
549 Пустое тело функции.
```

<a id="sym-1241552"></a>

## FLinkWalkingSchemaIterator::operator ++

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 552 · function

```
void FLinkWalkingSchemaIterator::operator ++()
```

AST · строки 552–565

```
554 Вызывает check(Property)
556 Если (ArrayIndex + 1 == Property->ArrayDim)
558   Записывает в Property значение SkipEditorOnlyProperties(Property->PropertyLinkNext, bSkipEditorOnly)
559   Записывает в ArrayIndex значение 0
561 Иначе
563   Операция — ++ArrayIndex
```

<a id="sym-1241553"></a>

## FLinkWalkingSchemaIterator::operator +=

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 567 · function

```
void FLinkWalkingSchemaIterator::operator +=(uint32 Num)
```

AST с фрагментами · строки 567–573

```
569 Цикл с условием — while (Num--)
571   Вызывает this->operator++()
```

<a id="sym-1241554"></a>

## FLinkWalkingSchemaIterator::operator *

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 575 · function

```
FUnversionedPropertySerializer FLinkWalkingSchemaIterator::operator *() const
```

Возвращает результат FUnversionedPropertySerializer с аргументами Property, ArrayIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает FUnversionedPropertySerializer(Property, ArrayIndex)
```

<a id="sym-1241555"></a>

## FLinkWalkingSchemaIterator::operator !=

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 580 · function

```
bool FLinkWalkingSchemaIterator::operator !=(FLinkWalkingSchemaIterator Rhs) const
```

AST · строки 580–583

```
582 Возвращает (Property != Rhs.Property) | (ArrayIndex != Rhs.ArrayIndex)
```

<a id="sym-1241556"></a>

## FLinkWalkingSchemaIterator::SkipEditorOnlyProperties

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 585 · function

```
FProperty * FLinkWalkingSchemaIterator::SkipEditorOnlyProperties(FProperty * Property,bool bSkipEditorOnly)
```

AST · строки 585–597

```
587 Ветка препроцессора — #if WITH_EDITORONLY_DATA
588   Если (bSkipEditorOnly)
590     Цикл с условием — while (Property && Property->IsEditorOnlyProperty())
592       Записывает в Property значение Property->PropertyLinkNext
596 Возвращает Property
```

<a id="sym-1241557"></a>

## FUnversionedSchemaRange::FUnversionedSchemaRange

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 606 · function

```
FUnversionedSchemaRange::FUnversionedSchemaRange(const UStruct * Struct,bool bSkipEditorOnly)
```

AST · строки 606–616

```
608 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
609   Объявляет — const FUnversionedStructSchema& Schema = GetOrCreateUnversionedSchema(Struct, bSkipEditorOnly);
610   Записывает в Begin значение Schema.Serializers
611   Записывает в End значение Schema.Serializers + Schema.Num
612   Ветка препроцессора — #else
613     Записывает в Begin значение FUnversionedSchemaIterator(Struct->PropertyLink, bSkipEditorOnly)
```

<a id="sym-1241558"></a>

## FUnversionedSchemaRange::begin

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 618 · function

```
FUnversionedSchemaIterator FUnversionedSchemaRange::begin() const
```

AST · строки 618–618

```
618 Возвращает Begin
```

<a id="sym-1241559"></a>

## FUnversionedSchemaRange::end

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 619 · function

```
FUnversionedSchemaIterator FUnversionedSchemaRange::end() const
```

AST · строки 619–619

```
619 Возвращает End
```

<a id="sym-1241560"></a>

## FUnversionedHeader::Save

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 631 · function

```
void FUnversionedHeader::Save(FStructuredArchive::FStream Stream) const
```

AST · строки 631–643

```
633 Перебор — for (FFragment Fragment : Fragments)
635   Объявляет — uint16 Packed = Fragment.Pack();
636   Операция — Stream.EnterElement() << Packed
639 Если (ZeroMask.Num() > 0)
641   Вызывает SaveZeroMaskData(Stream, ZeroMask.Num(), ZeroMask.GetData())
```

<a id="sym-1241561"></a>

## FUnversionedHeader::Load

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 645 · function

```
void FUnversionedHeader::Load(FStructuredArchive::FStream Stream)
```

AST · строки 645–672

```
647 Объявляет — FFragment Fragment;
648 Объявляет — uint32 ZeroMaskNum = 0;
649 Объявляет — uint32 UnmaskedNum = 0;
650 Тело цикла — do
652   Объявляет — uint16 Packed;
653   Операция — Stream.EnterElement() << Packed
654   Записывает в Fragment значение FFragment::Unpack(Packed)
656   Вызывает Fragments.Add(Fragment)
658   Обновляет (Fragment.bHasAnyZeroes ? ZeroMaskNum : UnmaskedNum) операцией += с Fragment.ValueNum
650 Условие продолжения — (!Fragment.bIsLast)
662 Если (ZeroMaskNum > 0)
664   Вызывает ZeroMask.SetNumUninitialized(ZeroMaskNum)
665   Вызывает LoadZeroMaskData(Stream, ZeroMaskNum, ZeroMask.GetData())
666   Записывает в bHasNonZeroValues значение UnmaskedNum > 0 || ZeroMask.Find(false) != INDEX_NONE
668 Иначе
670   Записывает в bHasNonZeroValues значение UnmaskedNum > 0
```

<a id="sym-1241562"></a>

## FUnversionedHeader::HasValues

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 674 · function

```
bool FUnversionedHeader::HasValues() const
```

AST · строки 674–677

```
676 Возвращает bHasNonZeroValues | (ZeroMask.Num() > 0)
```

<a id="sym-1241563"></a>

## FUnversionedHeader::HasNonZeroValues

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 679 · function

```
bool FUnversionedHeader::HasNonZeroValues() const
```

AST · строки 679–682

```
681 Возвращает bHasNonZeroValues
```

<a id="sym-1241564"></a>

## FUnversionedHeader::FFragment::Pack

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 700 · function

```
uint16 FUnversionedHeader::FFragment::Pack() const
```

AST · строки 700–703

```
702 Возвращает SkipNum | (uint16)(bHasAnyZeroes ? HasZeroMask : 0) | (uint16)(ValueNum << ValueNumShift) | (uint16)(bIsLast ? IsLastMask : 0)
```

<a id="sym-1241565"></a>

## FUnversionedHeader::FFragment::Unpack

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 705 · function

```
FFragment FUnversionedHeader::FFragment::Unpack(uint16 Int)
```

AST · строки 705–713

```
707 Объявляет — FFragment Fragment;
708 Записывает в Fragment.SkipNum значение static_cast<uint8>(Int & SkipNumMask)
709 Записывает в Fragment.bHasAnyZeroes значение (Int & HasZeroMask) != 0
710 Записывает в Fragment.ValueNum значение static_cast<uint8>(Int >> ValueNumShift)
711 Записывает в Fragment.bIsLast значение (Int & IsLastMask) != 0
712 Возвращает Fragment
```

<a id="sym-1241566"></a>

## FUnversionedHeader::SaveZeroMaskData

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 722 · function

```
void FUnversionedHeader::SaveZeroMaskData(FStructuredArchive::FStream Stream,uint32 NumBits,const uint32 * Data) const
```

AST · строки 722–752

```
724 Вызывает check(NumBits > 0)
726 Объявляет — uint32 LastWordMask = ~0u >> ((32u - NumBits) % 32u);
727 Если (NumBits <= 8)
729   Объявляет — uint8 Word = static_cast<uint8>(*Data & LastWordMask);
730   Вызывает checkf(Word != 0, TEXT("Zero mask shouldn't be saved when no bits are set"))
731   Операция — Stream << Word
733 Иначе
733   Если (NumBits <= 16)
735     Объявляет — uint16 Word = static_cast<uint16>(*Data & LastWordMask);
736     Вызывает checkf(Word != 0, TEXT("Zero mask shouldn't be saved when no bits are set"))
737     Операция — Stream << Word
739   Иначе
741     Объявляет — uint32 NumWords = FMath::DivideAndRoundUp(NumBits, 32u);
743     Цикл — for (uint32 WordIdx = 0; WordIdx < NumWords - 1; ++WordIdx)
745       Объявляет — uint32 Word = Data[WordIdx];
746       Операция — Stream << Word
749     Объявляет — uint32 LastWord = Data[NumWords - 1] & LastWordMask;
750     Операция — Stream << LastWord
```

<a id="sym-1241567"></a>

## FUnversionedHeader::LoadZeroMaskData

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 754 · function

```
void FUnversionedHeader::LoadZeroMaskData(FStructuredArchive::FStream Stream,uint32 NumBits,uint32 * Data)
```

AST · строки 754–775

```
756 Если (NumBits <= 8)
758   Объявляет — uint8 Int;
759   Операция — Stream << Int
760   Записывает в *Data значение Int
762 Иначе
762   Если (NumBits <= 16)
764     Объявляет — uint16 Int;
765     Операция — Stream << Int
766     Записывает в *Data значение Int
768   Иначе
770     Цикл — for (uint32 Idx = 0, Num = FMath::DivideAndRoundUp(NumBits, 32u); Idx < Num; ++Idx)
772       Операция — Stream << Data[Idx]
```

<a id="sym-1241568"></a>

## FUnversionedHeader::FIterator::FIterator

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 781 · function

```
FUnversionedHeader::FIterator::FIterator(const FUnversionedHeader & Header,const FUnversionedSchemaRange & Schema)
```

Границы Ctags · строки 781–794

```
790 Если (!bDone)
792   Вызывает Skip()
```

<a id="sym-1241569"></a>

## FUnversionedHeader::FIterator::Next

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 796 · function

```
void FUnversionedHeader::FIterator::Next()
```

AST · строки 796–814

```
798 Операция — ++SchemaIt
799 Операция — --RemainingFragmentValues
800 Обновляет ZeroMaskIndex операцией += с FragmentIt->bHasAnyZeroes
802 Если (RemainingFragmentValues == 0)
804   Если (FragmentIt->bIsLast)
806     Записывает в bDone значение true
808   Иначе
810     Операция — ++FragmentIt
811     Вызывает Skip()
```

<a id="sym-1241570"></a>

## FUnversionedHeader::FIterator::operator bool

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 816 · function

```
FUnversionedHeader::FIterator::operator bool() const
```

Возвращает результат применения оператора ! к bDone.

Границы Ctags · строки 816–819

```
818 Возвращает !bDone
```

<a id="sym-1241571"></a>

## FUnversionedHeader::FIterator::GetSerializer

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 821 · function

```
FUnversionedPropertySerializer FUnversionedHeader::FIterator::GetSerializer() const
```

AST · строки 821–827

```
823 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
824   Вызывает check(SchemaIt != SchemaEnd)
826 Возвращает *SchemaIt
```

<a id="sym-1241572"></a>

## FUnversionedHeader::FIterator::IsNonZero

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 829 · function

```
bool FUnversionedHeader::FIterator::IsNonZero() const
```

AST · строки 829–832

```
831 Возвращает !FragmentIt->bHasAnyZeroes || !ZeroMask[ZeroMaskIndex]
```

<a id="sym-1241573"></a>

## FUnversionedHeader::FIterator::Skip

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 845 · function

```
void FUnversionedHeader::FIterator::Skip()
```

AST · строки 845–857

```
847 Обновляет SchemaIt операцией += с FragmentIt->SkipNum
849 Цикл с условием — while (FragmentIt->ValueNum == 0)
851   Вызывает check(!FragmentIt->bIsLast)
852   Операция — ++FragmentIt
853   Обновляет SchemaIt операцией += с FragmentIt->SkipNum
856 Записывает в RemainingFragmentValues значение FragmentIt->ValueNum
```

<a id="sym-1241574"></a>

## FUnversionedHeaderBuilder::FUnversionedHeaderBuilder

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 864 · function

```
FUnversionedHeaderBuilder::FUnversionedHeaderBuilder()
```

Передаёт управление Fragments.AddDefaulted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 864–867

```
866 Вызывает Fragments.AddDefaulted()
```

<a id="sym-1241575"></a>

## FUnversionedHeaderBuilder::IncludeProperty

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 869 · function

```
void FUnversionedHeaderBuilder::IncludeProperty(bool bIsZero)
```

AST · строки 869–881

```
871 Если (Fragments.Last().ValueNum == FFragment::ValueMax)
873   Вызывает TrimZeroMask(Fragments.Last())
874   Вызывает Fragments.AddDefaulted()
877 Операция — ++Fragments.Last().ValueNum
878 Обновляет Fragments.Last().bHasAnyZeroes операцией |= с bIsZero
879 Вызывает ZeroMask.Add(bIsZero)
880 Обновляет bHasNonZeroValues операцией |= с !bIsZero
```

<a id="sym-1241576"></a>

## FUnversionedHeaderBuilder::ExcludeProperty

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 883 · function

```
void FUnversionedHeaderBuilder::ExcludeProperty()
```

AST · строки 883–892

```
885 Если (Fragments.Last().ValueNum || Fragments.Last().SkipNum == FFragment::SkipMax)
887   Вызывает TrimZeroMask(Fragments.Last())
888   Вызывает Fragments.AddDefaulted()
891 Операция — ++Fragments.Last().SkipNum
```

<a id="sym-1241577"></a>

## FUnversionedHeaderBuilder::Finalize

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 894 · function

```
void FUnversionedHeaderBuilder::Finalize()
```

AST · строки 894–906

```
896 Вызывает TrimZeroMask(Fragments.Last())
899 Цикл с условием — while (Fragments.Num() > 1 && Fragments.Last().ValueNum == 0)
901   Вызывает checkf(!Fragments.Last().bHasAnyZeroes, TEXT("No values implies no zero-values"))
902   Вызывает Fragments.Pop(EAllowShrinking::No)
905 Записывает в Fragments.Last().bIsLast значение true
```

<a id="sym-1241578"></a>

## FUnversionedHeaderBuilder::TrimZeroMask

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 909 · function

```
void FUnversionedHeaderBuilder::TrimZeroMask(const FFragment & Fragment)
```

AST · строки 909–915

```
911 Если (!Fragment.bHasAnyZeroes)
913   Вызывает ZeroMask.RemoveAt(ZeroMask.Num() - Fragment.ValueNum, Fragment.ValueNum)
```

<a id="sym-1241579"></a>

## CanUseUnversionedPropertySerialization

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 918 · function

```
bool CanUseUnversionedPropertySerialization()
```

AST · строки 918–923

```
920 Объявляет — bool bTemp;
921 Объявляет — static bool bAllow = GConfig->GetBool(TEXT("Core.System"), TEXT("CanUseUnversionedPropertySerialization"), bTemp, GEngineIni) && bTemp;
922 Возвращает bAllow
```

<a id="sym-1241580"></a>

## CanUseUnversionedPropertySerialization

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 925 · function

```
bool CanUseUnversionedPropertySerialization(const FConfigFile & TargetIni)
```

AST · строки 925–929

```
927 Объявляет — bool bAllow;
928 Возвращает TargetIni.GetBool(TEXT("Core.System"), TEXT("CanUseUnversionedPropertySerialization"), /* out */ bAllow) && bAllow
```

<a id="sym-1241581"></a>

## CanUseUnversionedPropertySerializationForServerOnly

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 931 · function

```
bool CanUseUnversionedPropertySerializationForServerOnly(const FConfigFile & TargetIni)
```

AST · строки 931–935

```
933 Объявляет — bool bAllow;
934 Возвращает TargetIni.GetBool(TEXT("Core.System"), TEXT("CanUseUnversionedPropertySerializationForServerOnly"), /* out */ bAllow) && bAllow
```

<a id="sym-1241582"></a>

## CanUseUnversionedPropertySerialization

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 944 · function

```
bool CanUseUnversionedPropertySerialization(const ITargetPlatform * Target)
```

AST · строки 944–976

```
946 Объявляет — UE::ConfigAccessTracking::FIgnoreScope IgnoreScope;
948 Если (!Target)
951   Возвращает CanUseUnversionedPropertySerialization()
954 Объявляет — const bool bIsServerOnly = Target->IsServerOnly();
955 Объявляет — const int32 IsServerOnlyBit = bIsServerOnly << 31;
956 Объявляет — const int32 TargetID = IsServerOnlyBit | Target->GetPlatformOrdinal();
958 Объявляет — FWriteScopeLock Scope(GUPSIniValueCache.Lock);
960 Если (const bool* CachedValue = GUPSIniValueCache.PlatformValues.Find(TargetID))
962   Возвращает *CachedValue
965 Объявляет — const FConfigFile& TargetIni = *FConfigCacheIni::ForPlatform(*Target->IniPlatformName())->FindConfigFile(GEngineIni);
966 Объявляет — bool bTargetValue = CanUseUnversionedPropertySerialization(TargetIni);
967 Если (bIsServerOnly)
969   Записывает в bTargetValue значение bTargetValue && CanUseUnversionedPropertySerializationForServerOnly(TargetIni)
973 Вызывает GUPSIniValueCache.PlatformValues.Add(TargetID, bTargetValue)
975 Возвращает bTargetValue
```

<a id="sym-1241583"></a>

## DestroyUnversionedSchema

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 978 · function

```
void DestroyUnversionedSchema(const UStruct * Struct)
```

AST · строки 978–988

```
980 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
981   Вызывает FUnversionedStructSchema::Delete(const_cast<FUnversionedStructSchema*>(Struct->UnversionedGameSchema.load(std::memory_order_acquire)))
982   Записывает в Struct->UnversionedGameSchema значение nullptr
983   Ветка препроцессора — #if WITH_EDITORONLY_DATA
984     Вызывает FUnversionedStructSchema::Delete(const_cast<FUnversionedStructSchema*>(Struct->UnversionedEditorSchema.load(std::memory_order_acquire)))
985     Записывает в Struct->UnversionedEditorSchema значение nullptr
```

<a id="sym-1241584"></a>

## SkipEditorOnlyFields

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 991 · function

```
bool SkipEditorOnlyFields(FArchive & Ar)
```

Возвращает результат Ar.IsFilterEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 991–991

```
991 Возвращает Ar.IsFilterEditorOnly()
```

<a id="sym-1241585"></a>

## SkipEditorOnlyFields

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 993 · function

```
bool SkipEditorOnlyFields(FArchive & Ar)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 993–993

```
993 Возвращает true
```

<a id="sym-1241586"></a>

## SerializeUnversionedProperties

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 996 · function

```
void SerializeUnversionedProperties(const UStruct * Struct,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * DefaultsData)
```

AST · строки 996–1102

```
998 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
999 Объявляет — FStructuredArchive::FRecord StructRecord = Slot.EnterRecord();
1001 Если (UnderlyingArchive.IsLoading())
1003   Вызывает check(CanUseUnversionedPropertySerialization())
1005   Объявляет — FUnversionedHeader Header;
1006   Вызывает Header.Load(StructRecord.EnterStream(TEXT("Header")))
1008   Если (Header.HasValues())
1010     Объявляет — FUnversionedSchemaRange Schema(Struct, SkipEditorOnlyFields(UnderlyingArchive));
1012     Если (Header.HasNonZeroValues())
1014       Объявляет — FDefaultStruct Defaults(DefaultsData, DefaultsStruct);
1016       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1017         Объявляет — bool bTrackInitializedProperties = false;
1020         Если (UnderlyingArchive.DoDelta() && !UnderlyingArchive.IsTransacting())
1022           Записывает в bTrackInitializedProperties значение UE::FInitializedPropertyValueState(Struct, Data).IsTracking()
1026       Объявляет — FStructuredArchive::FStream ValueStream = StructRecord.EnterStream(TEXT("Values"));
1027       Цикл — for (FUnversionedHeader::FIterator It(Header, Schema); It; It.Next())
1029         Если (It.IsNonZero())
1031           Ветка препроцессора — #if WITH_EDITOR || UE_WITH_REMOTEOBJECTARCHIVE_DEBUGGING// Skip this scope to save time in the runtime; it is only needed for reference collection in editor
1032             Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, It.GetSerializer().GetProperty());
1035           Ветка препроцессора — #if WITH_EDITORONLY_DATA
1036             Если (bTrackInitializedProperties && It.GetSerializer().HasRequiredParam())
1038               Вызывает UE::FInitializedPropertyValueState(Struct, Data).Set(It.GetSerializer().GetProperty())
1042           Вызывает It.GetSerializer().Serialize(ValueStream.EnterElement(), Data, Defaults)
1044         Иначе
1046           Вызывает It.GetSerializer().LoadZero(Data)
1050     Иначе
1052       Цикл — for (FUnversionedHeader::FIterator It(Header, Schema); It; It.Next())
1054         Вызывает check(!It.IsNonZero())
1055         Вызывает It.GetSerializer().LoadZero(Data)
1061 Иначе
1063   Объявляет — FUnversionedPropertyTestRunner TestRunner({Struct, Data, DefaultsStruct, DefaultsData});
1064   Объявляет — FUnversionedPropertyTestCollector TestCollector;
1067   Объявляет — const bool bDense = !UnderlyingArchive.DoDelta() || UnderlyingArchive.IsTransacting() || (!DefaultsData && !dynamic_cast<const UClass*>(Struct));
1068   Объявляет — FDefaultStruct Defaults(DefaultsData, DefaultsStruct);
1070   Объявляет — FUnversionedSchemaRange Schema(Struct, SkipEditorOnlyFields(UnderlyingArchive));
1071   Объявляет — FUnversionedHeaderBuilder Header;
1072   Перебор — for (FUnversionedPropertySerializer Serializer : Schema)
1074     Если (Serializer.GetProperty()->ShouldSerializeValue(UnderlyingArchive) && (bDense || !Serializer.IsDefault(Data, Defaults, UnderlyingArchive.GetPortFlags())))
1077       Вызывает Header.IncludeProperty(Serializer.ShouldSaveAsZero(Data))
1078       Вызывает TestCollector.RecordSavedProperty(Serializer.GetProperty())
1080     Иначе
1082       Вызывает Header.ExcludeProperty()
1085   Вызывает Header.Finalize()
1088   Вызывает Header.Save(StructRecord.EnterStream(TEXT("Header")))
1089   Если (Header.HasNonZeroValues())
1091     Объявляет — FStructuredArchive::FStream ValueStream = StructRecord.EnterStream(TEXT("Values"));
1092     Цикл — for (FUnversionedHeader::FIterator It(Header, Schema); It; It.Next())
1094       Если (It.IsNonZero())
1096         Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, It.GetSerializer().GetProperty());
1097         Вызывает It.GetSerializer().Serialize(ValueStream.EnterElement(), Data, Defaults)
```

<a id="sym-1241587"></a>

## GetSchemaHash

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 1105 · function

```
const FBlake3Hash & GetSchemaHash(const UStruct * Struct,bool bSkipEditorOnly)
```

Границы Ctags · строки 1105–1113

```
1107 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
1108   Возвращает GetOrCreateUnversionedSchema(Struct, bSkipEditorOnly).SchemaHash
1109   Ветка препроцессора — #else
1110     Объявляет — static FBlake3Hash Placeholder;
1111     Возвращает Placeholder
```

<a id="sym-1241588"></a>

## DumpClassSchemas

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 1115 · function

```
void DumpClassSchemas(const TCHAR * Str,FOutputDevice & Ar)
```

AST · строки 1115–1149

```
1117 Ветка препроцессора — #if CACHE_UNVERSIONED_PROPERTY_SCHEMA
1118   Объявляет — TArray<FString> Lines;
1119   Объявляет — TArray<UStruct*> Structs;
1120   Цикл — for (TObjectIterator<UStruct> It; It; ++It)
1122     Вызывает Structs.Add(*It)
1124   Вызывает Algo::Sort(Structs, [](UStruct* A, UStruct* B) { FNameBuilder AName; FNameBuilder BName; A->GetPathName(nullptr, AName); B->GetPathName(nullptr, BName); return FStringView(AName).Compare(FStringView(BName), ESearchCase::IgnoreCase) < 0; })
1132   Объявляет — bool bSkipEditorOnly = false;
1133   Вызывает FParse::Bool(Str, TEXT("-SkipEditorOnly="), bSkipEditorOnly)
1134   Перебор — for (UStruct* Struct : Structs)
1136     Объявляет — const FBlake3Hash& ExistingHash = Struct->GetSchemaHash(bSkipEditorOnly);
1137     Объявляет — FBlake3Hash NewHash = FUnversionedStructSchema::CalculateSchemaHash(Struct, bSkipEditorOnly);
1138     Вызывает ensureMsgf(ExistingHash == NewHash, TEXT("Hash mismatch for %s. Stored hash=%s, Current hash=%s"), *Struct->GetFullName(nullptr), *LexToString(ExistingHash), *LexToString(NewHash))
1140     Вызывает Lines.Add(FString::Printf(TEXT("%-80s, %s"), *Struct->GetPathName(nullptr), *LexToString(ExistingHash)))
1142   Объявляет — FString DumpFilename;
1143   Вызывает FParse::Value(Str, TEXT("-FILE="), DumpFilename)
1144   Если (!DumpFilename.IsEmpty())
1146     Вызывает FFileHelper::SaveStringArrayToFile(Lines, *DumpFilename)
```

<a id="sym-1241589"></a>

## DumpClassSchemas::__anon37ad3f790402

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 1125 · function

```
DumpClassSchemas::__anon37ad3f790402(UStruct* A, UStruct* B)
```

Лямбда AST · строки 1125–1131

```
1124 Захват лямбды — []
1126 Объявляет — FNameBuilder AName;
1127 Объявляет — FNameBuilder BName;
1128 Вызывает A->GetPathName(nullptr, AName)
1129 Вызывает B->GetPathName(nullptr, BName)
1130 Возвращает FStringView(AName).Compare(FStringView(BName), ESearchCase::IgnoreCase) < 0
```

<a id="sym-1241590"></a>

## FAppendToClassSchemaContext::Update

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.cpp, строка 1151 · function

```
void FAppendToClassSchemaContext::Update(const void * Data,uint64 Size)
```

AST · строки 1151–1155

```
1153 Объявляет — FBlake3& Blake3Hasher = *(reinterpret_cast<FBlake3*>(Hasher));
1154 Вызывает Blake3Hasher.Update(Data, Size)
```

<a id="sym-1241591"></a>

## SerializeUnversionedProperties

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.h, строка 12 · prototype

```
void SerializeUnversionedProperties(const UStruct * Struct,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241586)

Комментарий исходника

```
Serialize sparse unversioned properties for a particular struct
```

<a id="sym-1241592"></a>

## DestroyUnversionedSchema

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.h, строка 14 · prototype

```
void DestroyUnversionedSchema(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241583)

<a id="sym-1241593"></a>

## GetSchemaHash

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerialization.h, строка 21 · prototype

```
const FBlake3Hash & GetSchemaHash(const UStruct * Struct,bool bSkipEditorOnly)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241587)

Комментарий исходника

```
Read the SchemaHash for the given struct, with our without editor-only properties.
This hash covers the Struct's data for both versioned and unversioned serialization.
```

<a id="sym-1241594"></a>

## PropertySerializationStats::__anon75df30390102

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 21 · function

```
PropertySerializationStats::__anon75df30390102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 21–29

```
20 Захват лямбды — []
22 Вызывает AddStat(TEXT("UnversionedProperties"), FCookStatsManager::CreateKeyValueArray( TEXT("SavedStructs"), Structs.Load(), TEXT("SavedMB"), static_cast<uint32>(UnversionedBytes.Load() >> 20), TEXT("EquivalentTaggedMB"), static_cast<uint32>(VersionedBytes.Load() >> 20), TEXT("CompressionRatio"), static_cast<float>(VersionedBytes.Load()) / static_cast<float>(UnversionedBytes.Load()), TEXT("BitfieldWasteKB"), static_cast<uint32>(UselessBytes.Load()) >> 10))
```

<a id="sym-1241595"></a>

## FUnversionedPropertyTest::FUnversionedPropertyTest

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 37 · function

```
FUnversionedPropertyTest::FUnversionedPropertyTest(const FUnversionedPropertyTestInput & Input)
```

AST · строки 37–37

```
37 Инициализирует — : FUnversionedPropertyTestInput(Input)
37 Пустое тело функции.
```

<a id="sym-1241596"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 44 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(FName & Value)
```

Границы Ctags · строки 44–56

```
46 Объявляет — uint32 UnstableInt = Value.GetDisplayIndex().ToUnstableInt();
47 Объявляет — int32 Number = Value.GetNumber();
48 Операция — InnerArchive << UnstableInt << Number
50 Если (IsLoading())
52   Записывает в Value значение FName::CreateFromDisplayId(FNameEntryId::FromUnstableInt(UnstableInt), Number)
55 Возвращает *this
```

<a id="sym-1241597"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 59 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 59–63

```
61 Операция — InnerArchive << reinterpret_cast<UPTRINT&>(Value)
62 Возвращает *this
```

<a id="sym-1241598"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 65 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(UObject * & Value)
```

Границы Ctags · строки 65–69

```
67 Операция — InnerArchive << reinterpret_cast<UPTRINT&>(Value)
68 Возвращает *this
```

<a id="sym-1241599"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 71 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-1241600"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 72 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–72

```
72 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-1241601"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 73 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-1241602"></a>

## FUnversionedPropertyTest::FTestLinker::operator <<

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 74 · function

```
FArchive & FUnversionedPropertyTest::FTestLinker::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 74–74

```
74 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-1241603"></a>

## FUnversionedPropertyTest::ToString

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 79 · function

```
const TCHAR * FUnversionedPropertyTest::ToString(EPath Path)
```

AST · строки 79–82

```
81 Возвращает Path == EPath::Unversioned ? TEXT("unversioned") : TEXT("versioned")
```

<a id="sym-1241604"></a>

## FUnversionedPropertyTest::Save

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 93 · function

```
FSaveResult FUnversionedPropertyTest::Save(EPath Path)
```

AST · строки 93–110

```
95 Объявляет — FSaveResult Result;
96 Записывает в Result.Path значение Path
98 Объявляет — FMemoryWriter Writer(Result.Data);
99 Вызывает Writer.SetUseUnversionedPropertySerialization(Path == EPath::Unversioned)
100 Объявляет — FTestLinker Linker(Writer);
101 Объявляет — FBinaryArchiveFormatter Formatter(Linker);
102 Объявляет — FStructuredArchive StructuredArchive(Formatter);
103 Объявляет — FStructuredArchive::FSlot Slot = StructuredArchive.Open();
105 Записывает в TlsSaveResult значение &Result
106 Вызывает Struct->SerializeTaggedProperties(Slot, OriginalInstance, DefaultsStruct, Defaults)
107 Вызывает check(TlsSaveResult == nullptr)
109 Возвращает Result
```

<a id="sym-1241605"></a>

## FUnversionedPropertyTest::FTestInstance::FTestInstance

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 114 · function

```
FUnversionedPropertyTest::FTestInstance::FTestInstance(const UStruct * InType)
```

AST · строки 114–119

```
115 Инициализирует — : Type(InType)
117 Записывает в Instance значение FMemory::Malloc(Type->GetStructureSize(), Type->GetMinAlignment())
118 Вызывает Type->InitializeStruct(Instance)
```

<a id="sym-1241606"></a>

## FUnversionedPropertyTest::FTestInstance::FTestInstance

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 121 · function

```
FUnversionedPropertyTest::FTestInstance::FTestInstance(FTestInstance && Other)
```

AST · строки 121–126

```
122 Инициализирует — : Type(Other.Type) , Instance(Other.Instance)
125 Записывает в Other.Instance значение nullptr
```

<a id="sym-1241607"></a>

## FUnversionedPropertyTest::FTestInstance::~FTestInstance

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 128 · function

```
FUnversionedPropertyTest::FTestInstance::~FTestInstance()
```

AST · строки 128–135

```
130 Если (Instance)
132   Вызывает Type->DestroyStruct(Instance)
133   Вызывает FMemory::Free(Instance)
```

<a id="sym-1241608"></a>

## FUnversionedPropertyTest::Load

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 141 · function

```
FTestInstance FUnversionedPropertyTest::Load(const FSaveResult & Saved)
```

AST · строки 141–160

```
143 Объявляет — FMemoryReader Reader(Saved.Data);
144 Вызывает Reader.SetUseUnversionedPropertySerialization(Saved.Path == EPath::Unversioned)
145 Объявляет — FTestLinker Linker(Reader);
146 Объявляет — FBinaryArchiveFormatter Formatter(Linker);
147 Объявляет — FStructuredArchive StructuredArchive(Formatter);
148 Объявляет — FStructuredArchive::FSlot Slot = StructuredArchive.Open();
150 Объявляет — TGuardValueAccessors<bool> IsSavingPackageGuard([]() { return UE::IsSavingPackage(); }, UE::SetIsSavingPackage, false);
151 Объявляет — FTestInstance Result(Struct);
155 Вызывает Struct->UStruct::SerializeTaggedProperties(Slot, (uint8*)Result.Instance, DefaultsStruct, Defaults)
157 Вызывает checkf(Reader.Tell() == Saved.Data.Num(), TEXT("Failed to consume all %s saved property data"), ToString(Saved.Path))
159 Возвращает Result
```

<a id="sym-1241609"></a>

## FUnversionedPropertyTest::Load::__anon75df30390202

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 150 · function

```
FUnversionedPropertyTest::Load::__anon75df30390202()
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает UE::IsSavingPackage()
```

<a id="sym-1241610"></a>

## FUnversionedPropertyTest::FPropertyDiff::GetType

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 171 · function

```
FString FUnversionedPropertyTest::FPropertyDiff::GetType() const
```

AST · строки 171–179

```
173 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
175   Возвращает StructProperty->Struct->GetName()
178 Возвращает Property->GetClass()->GetName()
```

<a id="sym-1241611"></a>

## FUnversionedPropertyTest::Equals

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 183 · function

```
bool FUnversionedPropertyTest::Equals(const FProperty * Property,const void * A,const void * B,FPropertyDiff & OutDiff)
```

AST · строки 183–212

```
185 Если (Property->GetPropertyFlags() & (CPF_EditorOnly | CPF_Transient | CPF_NonNullable))
187   Возвращает true
189 Иначе
189   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
191     Возвращает Equals(StructProperty, A, B, OutDiff)
193   Иначе
193     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
195       Возвращает Equals(ArrayProperty, A, B, OutDiff)
197     Иначе
197       Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
199         Возвращает Equals(SetProperty, A, B, OutDiff)
201       Иначе
201         Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
203           Возвращает Equals(MapProperty, A, B, OutDiff)
205         Иначе
205           Если (!Property->Identical(A, B, EqualsPortFlags))
207             Записывает в OutDiff значение {Property, A, B, TEXT("Identical()")}
208             Возвращает false
211 Возвращает true
```

<a id="sym-1241612"></a>

## FUnversionedPropertyTest::Equals

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 214 · function

```
bool FUnversionedPropertyTest::Equals(const FArrayProperty * Property,const void * A,const void * B,FPropertyDiff & OutDiff)
```

AST · строки 214–234

```
216 Объявляет — FScriptArrayHelper HelperA(Property, A);
217 Объявляет — FScriptArrayHelper HelperB(Property, B);
219 Если (HelperA.Num() != HelperB.Num())
221   Записывает в OutDiff значение {Property, A, B, TEXT("Num()")}
222   Возвращает false
225 Цикл — for (int32 Idx = 0, Num = HelperA.Num(); Idx < Num; ++Idx)
227   Если (!Equals(Property->Inner, HelperA.GetRawPtr(Idx), HelperB.GetRawPtr(Idx), OutDiff))
229     Возвращает false
233 Возвращает true
```

<a id="sym-1241613"></a>

## FUnversionedPropertyTest::FindElementPtr

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 236 · function

```
const uint8 * FUnversionedPropertyTest::FindElementPtr(const FScriptSetHelper & Helper,const uint8 * Element,FPropertyDiff & OutDiff)
```

AST · строки 236–243

```
238 Объявляет — const FProperty* ElemProp = Helper.GetElementProperty();
239 Объявляет — int32 Index = Helper.Set->FindIndex(Element, Helper.SetLayout, [ElemProp](const void* Element) { return ElemProp->GetValueTypeHash(Element); }, [ElemProp, &OutDiff](const void* A, const void* B) { return Equals(ElemProp, A, B, OutDiff); });
242 Возвращает Index >= 0 ? Helper.GetElementPtr(Index) : nullptr
```

<a id="sym-1241614"></a>

## FUnversionedPropertyTest::FindElementPtr::__anon75df30390302

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 240 · function

```
FUnversionedPropertyTest::FindElementPtr::__anon75df30390302(const void* Element)
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [ElemProp]
240 Возвращает ElemProp->GetValueTypeHash(Element)
```

<a id="sym-1241615"></a>

## FUnversionedPropertyTest::FindElementPtr::__anon75df30390402

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 241 · function

```
FUnversionedPropertyTest::FindElementPtr::__anon75df30390402(const void* A, const void* B)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [ElemProp, &OutDiff]
241 Возвращает Equals(ElemProp, A, B, OutDiff)
```

<a id="sym-1241616"></a>

## FUnversionedPropertyTest::Equals

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 245 · function

```
bool FUnversionedPropertyTest::Equals(const FSetProperty * Property,const void * A,const void * B,FPropertyDiff & OutDiff)
```

AST · строки 245–268

```
247 Объявляет — FScriptSetHelper HelperA(Property, A);
248 Объявляет — FScriptSetHelper HelperB(Property, B);
250 Если (HelperA.Num() != HelperB.Num())
252   Записывает в OutDiff значение {Property, A, B, TEXT("Num()")}
253   Возвращает false
256 Цикл — for (FScriptSetHelper::FIterator It(HelperA); It; ++It)
258   Объявляет — const uint8* ElemA = HelperA.GetElementPtr(It);
259   Объявляет — const uint8* ElemB = FindElementPtr(HelperB, ElemA, OutDiff);
261   Если (!ElemB)
263     Возвращает false
267 Возвращает true
```

<a id="sym-1241617"></a>

## FUnversionedPropertyTest::FindPairPtr

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 270 · function

```
const uint8 * FUnversionedPropertyTest::FindPairPtr(const FScriptMapHelper & Helper,const uint8 * Key,FPropertyDiff & OutDiff)
```

AST · строки 270–277

```
272 Объявляет — const FProperty* KeyProp = Helper.GetKeyProperty();
273 Объявляет — int32 Index = Helper.HeapMap->FindPairIndex(Key, Helper.MapLayout, [KeyProp](const void* Key) { return KeyProp->GetValueTypeHash(Key); }, [KeyProp, &OutDiff](const void* A, const void* B) { return Equals(KeyProp, A, B, OutDiff); });
276 Возвращает Index >= 0 ? Helper.GetPairPtr(Index) : nullptr
```

<a id="sym-1241618"></a>

## FUnversionedPropertyTest::FindPairPtr::__anon75df30390502

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 274 · function

```
FUnversionedPropertyTest::FindPairPtr::__anon75df30390502(const void* Key)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [KeyProp]
274 Возвращает KeyProp->GetValueTypeHash(Key)
```

<a id="sym-1241619"></a>

## FUnversionedPropertyTest::FindPairPtr::__anon75df30390602

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 275 · function

```
FUnversionedPropertyTest::FindPairPtr::__anon75df30390602(const void* A, const void* B)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [KeyProp, &OutDiff]
275 Возвращает Equals(KeyProp, A, B, OutDiff)
```

<a id="sym-1241620"></a>

## FUnversionedPropertyTest::Equals

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 279 · function

```
bool FUnversionedPropertyTest::Equals(const FMapProperty * Property,const void * A,const void * B,FPropertyDiff & OutDiff)
```

AST · строки 279–309

```
281 Объявляет — FScriptMapHelper HelperA(Property, A);
282 Объявляет — FScriptMapHelper HelperB(Property, B);
283 Объявляет — const FProperty* ValueProp = HelperA.GetValueProperty();
284 Объявляет — int32 ValueOffset = HelperA.MapLayout.ValueOffset;
286 Если (HelperA.Num() != HelperB.Num())
288   Записывает в OutDiff значение {Property, A, B, TEXT("Num()")}
289   Возвращает false
292 Цикл — for (FScriptMapHelper::FIterator It(HelperA); It; ++It)
294   Объявляет — const uint8* PairA = HelperA.GetPairPtr(It);
295   Объявляет — const uint8* PairB = FindPairPtr(HelperB, PairA, OutDiff);
297   Если (!PairB)
299     Возвращает false
302   Если (!Equals(ValueProp, PairA + ValueOffset, PairB + ValueOffset, OutDiff))
304     Возвращает false
308 Возвращает true
```

<a id="sym-1241621"></a>

## FUnversionedPropertyTest::Equals

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 311 · function

```
bool FUnversionedPropertyTest::Equals(const FStructProperty * Property,const void * A,const void * B,FPropertyDiff & OutDiff)
```

AST · строки 311–340

```
313 Объявляет — UScriptStruct* Struct = Property->Struct;
314 Если (Struct->StructFlags & STRUCT_IdenticalNative)
316   Объявляет — bool bResult = false;
317   Если (Struct->GetCppStructOps()->Identical(A, B, EqualsPortFlags, bResult))
319     Если (!bResult)
321       Записывает в OutDiff значение {Property, A, B, TEXT("native operator==")}
322       Возвращает false
324     Возвращает true
329 Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
331   Цикл — for (int32 Idx = 0, MaxIdx = It->ArrayDim; Idx < MaxIdx; ++Idx)
333     Если (!Equals_InContainer(*It, A, B, Idx, OutDiff))
335       Возвращает false
339 Возвращает true
```

<a id="sym-1241622"></a>

## FUnversionedPropertyTest::Equals_InContainer

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 342 · function

```
bool FUnversionedPropertyTest::Equals_InContainer(const FProperty * Property,const void * A,const void * B,uint32 Idx,FPropertyDiff & OutDiff)
```

AST · строки 342–345

```
344 Возвращает Equals(Property, Property->ContainerPtrToValuePtr<void>(A, Idx), Property->ContainerPtrToValuePtr<void>(B, Idx), OutDiff)
```

<a id="sym-1241623"></a>

## FUnversionedPropertyTest::GetValueAsText

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 347 · function

```
FString FUnversionedPropertyTest::GetValueAsText(const FProperty * Property,uint32 ArrayIdx,const void * Instance)
```

AST · строки 347–352

```
349 Объявляет — FString Value;
350 Вызывает Property->ExportText_InContainer(ArrayIdx, Value, Instance, nullptr, nullptr, 0)
351 Возвращает MoveTemp(Value)
```

<a id="sym-1241624"></a>

## FUnversionedPropertyTest::GetValueAsLimitedText

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 354 · function

```
FString FUnversionedPropertyTest::GetValueAsLimitedText(const FProperty * Property,uint32 ArrayIdx,const void * Instance)
```

AST · строки 354–363

```
356 Объявляет — FString Value = GetValueAsText(Property, ArrayIdx, Instance);
357 Если (Value.Len() > 100)
359   Вызывает Value.LeftInline(100)
360   Обновляет Value операцией += с TEXT(" ... shortened")
362 Возвращает MoveTemp(Value)
```

<a id="sym-1241625"></a>

## FUnversionedPropertyTest::CheckEqual

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 365 · function

```
void FUnversionedPropertyTest::CheckEqual(FProperty * Property,void * VersionedInstance,void * UnversionedInstance)
```

AST · строки 365–409

```
367 Цикл — for (int32 Idx = 0, Num = Property->ArrayDim; Idx < Num; ++Idx)
369   Объявляет — FPropertyDiff VersionedUnversionedDiff = {};
370   Если (!Equals_InContainer(Property, VersionedInstance, UnversionedInstance, Idx, VersionedUnversionedDiff))
372     Объявляет — FPropertyDiff VersionedOriginalDiff = {};
373     Объявляет — FPropertyDiff UnversionedOriginalDiff = {};
374     Объявляет — bool VersionedOk = Equals_InContainer(Property, VersionedInstance, OriginalInstance, Idx, VersionedOriginalDiff);
375     Объявляет — bool UnversionedOk = Equals_InContainer(Property, UnversionedInstance, OriginalInstance, Idx, UnversionedOriginalDiff);
376     Объявляет — const TCHAR* OkPaths = VersionedOk ? (UnversionedOk ? TEXT("Both paths") : TEXT("Versioned path")) : (UnversionedOk ? TEXT("Unversioned path") : TEXT("Neither path"));
379     Объявляет — FString VersionedValue = GetValueAsLimitedText(VersionedUnversionedDiff.Property, Idx, VersionedUnversionedDiff.A);
380     Объявляет — FString UnversionedValue = GetValueAsLimitedText(VersionedUnversionedDiff.Property, Idx, VersionedUnversionedDiff.B);
381     Объявляет — const FPropertyDiff& OriginalDiff = VersionedOk ? UnversionedOriginalDiff : VersionedOriginalDiff;
382     Объявляет — FString OriginalValue = OriginalDiff.Property == VersionedUnversionedDiff.Property ? GetValueAsText(OriginalDiff.Property, Idx, OriginalDiff.B) : "(missing)";
384     Если (FPlatformMisc::IsDebuggerPresent())
387       Объявляет — FString EntireVersionedValue = GetValueAsText(Property, Idx, VersionedInstance);
388       Объявляет — FString EntireUnversionedValue = GetValueAsText(Property, Idx, UnversionedInstance);
389       Объявляет — FString EntireOriginalValue = GetValueAsText(Property, Idx, OriginalInstance);
393       Объявляет — FSaveResult VersionedSaved2 = Save(EPath::Versioned);
394       Объявляет — FSaveResult UnversionedSaved2 = Save(EPath::Unversioned);
396       Объявляет — FTestInstance VersionedLoaded2 = Load(VersionedSaved2);
397       Объявляет — FTestInstance UnversionedLoaded2 = Load(UnversionedSaved2);
400     Вызывает checkf(false, TEXT("The %s %s.%s roundtripped differently in versioned / tagged vs unversioned property serialization. " "%s loaded an instance equal to the original. " "Inner mismatch in %s for the %s %s with UPS/TPS/Original values %s/%s/%s"), *Property->GetClass()->GetName(), *Struct->GetName(), *Property->GetName(), OkPaths, VersionedUnversionedDiff.MismatchKind, *VersionedUnversionedDiff.GetType(), VersionedUnversionedDiff.Property ? *VersionedUnversionedDiff.Property->GetName() : TEXT("(null)"), *VersionedValue, *UnversionedValue, *OriginalValue)
```

<a id="sym-1241626"></a>

## FUnversionedPropertyTest::ExcludeEditorOnlyProperties

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 411 · function

```
TArray<FProperty * > FUnversionedPropertyTest::ExcludeEditorOnlyProperties(const TArray<FProperty * > & Properties)
```

AST · строки 411–425

```
413 Объявляет — TArray<FProperty*> Out;
414 Вызывает Out.Reserve(Properties.Num())
416 Перебор — for (FProperty* Property : Properties)
418   Если (!Property->IsEditorOnlyProperty())
420     Вызывает Out.Add(Property)
424 Возвращает Out
```

<a id="sym-1241627"></a>

## FUnversionedPropertyTest::Run

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 427 · function

```
void FUnversionedPropertyTest::Run()
```

AST · строки 427–446

```
429 Объявляет — FSaveResult VersionedSaved = Save(EPath::Versioned);
430 Объявляет — FSaveResult UnversionedSaved = Save(EPath::Unversioned);
432 Вызывает check(VersionedSaved.Properties == UnversionedSaved.Properties || ExcludeEditorOnlyProperties(VersionedSaved.Properties) == UnversionedSaved.Properties)
434 Объявляет — FTestInstance VersionedLoaded = Load(VersionedSaved);
435 Объявляет — FTestInstance UnversionedLoaded = Load(UnversionedSaved);
437 Перебор — for (FProperty* Property : UnversionedSaved.Properties)
439   Вызывает CheckEqual(Property, VersionedLoaded.Instance, UnversionedLoaded.Instance)
440   Обновляет PropertySerializationStats::UselessBytes операцией += с Property->IsA<FBoolProperty>() && !CastField<FBoolProperty>(Property)->IsNativeBool()
443 Операция — ++PropertySerializationStats::Structs
444 Обновляет PropertySerializationStats::VersionedBytes операцией += с VersionedSaved.Data.Num()
445 Обновляет PropertySerializationStats::UnversionedBytes операцией += с UnversionedSaved.Data.Num()
```

<a id="sym-1241628"></a>

## RunUnversionedPropertyTest

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 452 · function

```
void RunUnversionedPropertyTest(const FUnversionedPropertyTestInput & Input)
```

AST · строки 452–456

```
454 Объявляет — FUnversionedPropertyTest Test(Input);
455 Вызывает Test.Run()
```

<a id="sym-1241629"></a>

## FUnversionedPropertyTestCollector::FUnversionedPropertyTestCollector

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.cpp, строка 458 · function

```
FUnversionedPropertyTestCollector::FUnversionedPropertyTestCollector()
```

AST · строки 458–471

```
460 Если (FUnversionedPropertyTest::FSaveResult* Result = FUnversionedPropertyTest::TlsSaveResult)
462   Записывает в Out значение &Result->Properties
465   Записывает в FUnversionedPropertyTest::TlsSaveResult значение nullptr
467 Иначе
469   Записывает в Out значение nullptr
```

<a id="sym-1241630"></a>

## RunUnversionedPropertyTest

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 19 · prototype

```
void RunUnversionedPropertyTest(const FUnversionedPropertyTestInput & Input)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241628)

<a id="sym-1241631"></a>

## FUnversionedPropertyTestRunner::FUnversionedPropertyTestRunner

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 28 · function

```
FUnversionedPropertyTestRunner::FUnversionedPropertyTestRunner(const FUnversionedPropertyTestInput & Input)
```

AST · строки 28–39

```
30 Объявляет — bool bTemp;
31 Объявляет — static bool bEnabled = GConfig->GetBool(TEXT("Core.System"), TEXT("TestUnversionedPropertySerializationWhenCooking"), bTemp, GEngineIni) && bTemp;
33 Если (bEnabled && !bTlsTesting)
35   Записывает в bTlsTesting значение true
36   Записывает в bStartedTest значение true
37   Вызывает RunUnversionedPropertyTest(Input)
```

<a id="sym-1241632"></a>

## FUnversionedPropertyTestRunner::~FUnversionedPropertyTestRunner

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 41 · function

```
FUnversionedPropertyTestRunner::~FUnversionedPropertyTestRunner()
```

AST · строки 41–47

```
43 Если (bStartedTest)
45   Записывает в bTlsTesting значение false
```

<a id="sym-1241633"></a>

## FUnversionedPropertyTestCollector::FUnversionedPropertyTestCollector

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 55 · prototype

```
FUnversionedPropertyTestCollector::FUnversionedPropertyTestCollector()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241629)

<a id="sym-1241634"></a>

## FUnversionedPropertyTestCollector::RecordSavedProperty

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 57 · function

```
void FUnversionedPropertyTestCollector::RecordSavedProperty(FProperty * Property)
```

AST · строки 57–63

```
59 Если (Out)
61   Вызывает Out->Add(Property)
```

<a id="sym-1241635"></a>

## FUnversionedPropertyTestRunner::FUnversionedPropertyTestRunner

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 70 · function

```
FUnversionedPropertyTestRunner::FUnversionedPropertyTestRunner(const FUnversionedPropertyTestInput & Input)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1241636"></a>

## FUnversionedPropertyTestCollector::RecordSavedProperty

Source/Runtime/CoreUObject/Private/Serialization/UnversionedPropertySerializationTest.h, строка 75 · function

```
void FUnversionedPropertyTestCollector::RecordSavedProperty(FProperty * Property)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1241637"></a>

## FZenPackageHeader::MakeView

Source/Runtime/CoreUObject/Private/Serialization/ZenPackageHeader.cpp, строка 7 · function

```
FZenPackageHeader FZenPackageHeader::MakeView(FMemoryView Memory)
```

AST · строки 7–16

```
9 Объявляет — FString Error;
10 Объявляет — FZenPackageHeader Result = MakeView(Memory, Error);
11 Если (!Error.IsEmpty())
13   Вызывает UE_LOGF(LogStreaming, Fatal, "%ls", *Error)
15 Возвращает Result
```

<a id="sym-1241638"></a>

## FZenPackageHeader::MakeView

Source/Runtime/CoreUObject/Private/Serialization/ZenPackageHeader.cpp, строка 18 · function

```
FZenPackageHeader FZenPackageHeader::MakeView(FMemoryView Memory,FString & OutError)
```

AST · строки 18–113

```
20 Вызывает OutError.Reset()
22 Объявляет — FZenPackageHeader PackageHeader;
23 Объявляет — const uint8* PackageHeaderDataPtr = reinterpret_cast<const uint8*>(Memory.GetData());
24 Объявляет — const FZenPackageSummary* PackageSummary = reinterpret_cast<const FZenPackageSummary*>(PackageHeaderDataPtr);
25 Записывает в PackageHeader.PackageSummary значение PackageSummary
26 Вызывает checkf(PackageSummary->HeaderSize <= Memory.GetSize(), TEXT("Corrupted package: HeaderSize=%u exceeds MemorySize=%llu"), PackageSummary->HeaderSize, Memory.GetSize())
28 Объявляет — TArrayView<const uint8> PackageHeaderDataView(PackageHeaderDataPtr + sizeof(FZenPackageSummary), PackageHeader.PackageSummary->HeaderSize - sizeof(FZenPackageSummary));
29 Объявляет — FMemoryReaderView PackageHeaderDataReader(PackageHeaderDataView);
30 Если (PackageHeader.PackageSummary->bHasVersioningInfo)
32   Вызывает PackageHeader.VersioningInfo.Emplace()
33   Операция — PackageHeaderDataReader << PackageHeader.VersioningInfo.GetValue()
35 Объявляет — const FZenPackageVersioningInfo* LocalVersioningInfo = PackageHeader.VersioningInfo.GetPtrOrNull();
37 Объявляет — FZenPackageCellOffsets CellOffsets;
38 Если (LocalVersioningInfo == nullptr || LocalVersioningInfo->PackageVersion >= EUnrealEngineObjectUE5Version::VERSE_CELLS)
40   Операция — PackageHeaderDataReader << CellOffsets.CellImportMapOffset
41   Операция — PackageHeaderDataReader << CellOffsets.CellExportMapOffset
43 Иначе
45   Записывает в CellOffsets.CellImportMapOffset значение PackageSummary->ExportBundleEntriesOffset
46   Записывает в CellOffsets.CellExportMapOffset значение PackageSummary->ExportBundleEntriesOffset
50 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadPackageNameMap)
51 Вызывает PackageHeader.NameMap.Load(PackageHeaderDataReader, FMappedName::EType::Package)
53 Записывает в PackageHeader.PackageName значение PackageHeader.NameMap.GetName(PackageHeader.PackageSummary->Name)
55 Если (LocalVersioningInfo == nullptr || LocalVersioningInfo->PackageVersion >= EUnrealEngineObjectUE5Version::DATA_RESOURCES)
57   Объявляет — int64 BulkDataMapSize = 0;
58   Объявляет — uint64 BulkDataPad = 0;
59   Операция — PackageHeaderDataReader << BulkDataPad
60   Объявляет — uint8 PadBytes[sizeof(uint64)] = {};
61   Вызывает PackageHeaderDataReader.Serialize(PadBytes, BulkDataPad)
62   Операция — PackageHeaderDataReader << BulkDataMapSize
63   Объявляет — const uint8* BulkDataMapData = PackageHeaderDataPtr + sizeof(FZenPackageSummary) + PackageHeaderDataReader.Tell();
64   Записывает в PackageHeader.BulkDataMap значение MakeArrayView(reinterpret_cast<const FBulkDataMapEntry*>(BulkDataMapData), BulkDataMapSize / sizeof(FBulkDataMapEntry))
67 Записывает в PackageHeader.ImportedPublicExportHashes значение TArrayView<const uint64>( reinterpret_cast<const uint64*>(PackageHeaderDataPtr + PackageSummary->ImportedPublicExportHashesOffset), (PackageSummary->ImportMapOffset - PackageSummary->ImportedPublicExportHashesOffset) / sizeof(uint64))
70 Записывает в PackageHeader.ImportMap значение TArrayView<const FPackageObjectIndex>( reinterpret_cast<const FPackageObjectIndex*>(PackageHeaderDataPtr + PackageSummary->ImportMapOffset), (PackageSummary->ExportMapOffset - PackageSummary->ImportMapOffset) / sizeof(FPackageObjectIndex))
73 Записывает в PackageHeader.ExportMap значение TArrayView<const FExportMapEntry>( reinterpret_cast<const FExportMapEntry*>(PackageHeaderDataPtr + PackageSummary->ExportMapOffset), (CellOffsets.CellImportMapOffset - PackageSummary->ExportMapOffset) / sizeof(FExportMapEntry))
76 Записывает в PackageHeader.CellImportMap значение TArrayView<const FPackageObjectIndex>( reinterpret_cast<const FPackageObjectIndex*>(PackageHeaderDataPtr + CellOffsets.CellImportMapOffset), (CellOffsets.CellExportMapOffset - CellOffsets.CellImportMapOffset) / sizeof(FPackageObjectIndex))
79 Записывает в PackageHeader.CellExportMap значение TArrayView<const FCellExportMapEntry>( reinterpret_cast<const FCellExportMapEntry*>(PackageHeaderDataPtr + CellOffsets.CellExportMapOffset), (PackageSummary->ExportBundleEntriesOffset - CellOffsets.CellExportMapOffset) / sizeof(FCellExportMapEntry))
82 Записывает в PackageHeader.ExportCount значение PackageHeader.ExportMap.Num()
84 Объявляет — const uint64 ExportBundleEntriesSize = PackageHeader.PackageSummary->DependencyBundleHeadersOffset - PackageHeader.PackageSummary->ExportBundleEntriesOffset;
85 Объявляет — const int32 ExportBundleEntriesCount = static_cast<int32>(ExportBundleEntriesSize / sizeof(FExportBundleEntry));
87 Если (ExportBundleEntriesCount != (PackageHeader.ExportCount + PackageHeader.CellExportMap.Num()) * FExportBundleEntry::ExportCommandType_Count)
89   Записывает в OutError значение FString::Printf(TEXT("Corrupt Zen header in package %s"), *PackageHeader.PackageName.ToString())
90   Возвращает PackageHeader
93 Записывает в PackageHeader.ExportBundleEntries значение TArrayView<const FExportBundleEntry>( reinterpret_cast<const FExportBundleEntry*>(PackageHeaderDataPtr + PackageHeader.PackageSummary->ExportBundleEntriesOffset), ExportBundleEntriesCount)
96 Записывает в PackageHeader.DependencyBundleHeaders значение TArrayView<const FDependencyBundleHeader>( reinterpret_cast<const FDependencyBundleHeader*>(PackageHeaderDataPtr + PackageSummary->DependencyBundleHeadersOffset), (PackageSummary->DependencyBundleEntriesOffset - PackageSummary->DependencyBundleHeadersOffset) / sizeof(FDependencyBundleHeader))
99 Записывает в PackageHeader.DependencyBundleEntries значение TArrayView<const FDependencyBundleEntry>( reinterpret_cast<const FDependencyBundleEntry*>(PackageHeaderDataPtr + PackageSummary->DependencyBundleEntriesOffset), (PackageSummary->ImportedPackageNamesOffset - PackageSummary->DependencyBundleEntriesOffset) / sizeof(FDependencyBundleEntry))
103 Ветка препроцессора — #if WITH_EDITOR
105   Объявляет — TArrayView<const uint8> ImportedPackageNamesDataView(PackageHeaderDataPtr + PackageSummary->ImportedPackageNamesOffset, PackageSummary->HeaderSize - PackageSummary->ImportedPackageNamesOffset);
106   Объявляет — FMemoryReaderView ImportedPackageNamesDataReader(ImportedPackageNamesDataView);
107   Объявляет — FZenPackageImportedPackageNamesContainer Container;
108   Операция — ImportedPackageNamesDataReader << Container
109   Записывает в PackageHeader.ImportedPackageNames значение MoveTemp(Container.Names)
112 Возвращает PackageHeader
```

<a id="sym-1241639"></a>

## FZenPackageHeader::Reset

Source/Runtime/CoreUObject/Private/Serialization/ZenPackageHeader.cpp, строка 115 · function

```
void FZenPackageHeader::Reset()
```

AST · строки 115–127

```
117 Записывает в PackageSummary значение nullptr
118 Записывает в ImportedPublicExportHashes значение TArrayView<const uint64>()
119 Записывает в ImportMap значение TArrayView<const FPackageObjectIndex>()
120 Записывает в ExportMap значение TArrayView<const FExportMapEntry>()
121 Записывает в CellImportMap значение TArrayView<const FPackageObjectIndex>()
122 Записывает в CellExportMap значение TArrayView<const FCellExportMapEntry>()
123 Записывает в BulkDataMap значение TArrayView<const FBulkDataMapEntry>()
124 Записывает в ExportBundleEntries значение TArrayView<const FExportBundleEntry>()
125 Записывает в DependencyBundleHeaders значение TArrayView<const FDependencyBundleHeader>()
126 Записывает в DependencyBundleEntries значение TArrayView<const FDependencyBundleEntry>()
```

<a id="sym-1241640"></a>

## FZenaphore::FZenaphore

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 8 · function

```
FZenaphore::FZenaphore()
```

AST · строки 8–11

```
10 Записывает в Event значение FPlatformProcess::GetSynchEventFromPool(true)
```

<a id="sym-1241641"></a>

## FZenaphore::~FZenaphore

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 13 · function

```
FZenaphore::~FZenaphore()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами Event. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1241642"></a>

## FZenaphore::NotifyInternal

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 18 · function

```
void FZenaphore::NotifyInternal(FZenaphoreWaiterNode * Waiter)
```

AST · строки 18–25

```
20 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ZenaphoreTrigger)
21 Вызывает check(Waiter)
22 Объявляет — FScopeLock Lock(&Mutex);
23 Записывает в Waiter->bTriggered значение true
24 Вызывает Event->Trigger()
```

<a id="sym-1241643"></a>

## FZenaphore::NotifyOne

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 27 · function

```
void FZenaphore::NotifyOne()
```

AST · строки 27–42

```
29 Цикл — for (;;)
31   Объявляет — FZenaphoreWaiterNode* Waiter = HeadWaiter.Load();
32   Если (!Waiter)
34     Завершает вызов без значения
36   Если (HeadWaiter.CompareExchange(Waiter, Waiter->Next))
38     Вызывает NotifyInternal(Waiter)
39     Завершает вызов без значения
```

<a id="sym-1241644"></a>

## FZenaphore::NotifyAll

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 44 · function

```
void FZenaphore::NotifyAll()
```

AST · строки 44–58

```
46 Цикл — for (;;)
48   Объявляет — FZenaphoreWaiterNode* Waiter = HeadWaiter.Load();
49   Если (!Waiter)
51     Завершает вызов без значения
53   Если (HeadWaiter.CompareExchange(Waiter, Waiter->Next))
55     Вызывает NotifyInternal(Waiter)
```

<a id="sym-1241645"></a>

## FZenaphoreWaiter::~FZenaphoreWaiter

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 60 · function

```
FZenaphoreWaiter::~FZenaphoreWaiter()
```

AST · строки 60–66

```
62 Если (SpinCount)
64   Вызывает WaitInternal()
```

<a id="sym-1241646"></a>

## FZenaphoreWaiter::WaitInternal

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 68 · function

```
void FZenaphoreWaiter::WaitInternal()
```

AST · строки 68–80

```
70 Цикл — for (;;)
72   Вызывает Outer.Event->Wait(INT32_MAX, true)
73   Объявляет — FScopeLock Lock(&Outer.Mutex);
74   Если (WaiterNode.bTriggered)
76     Вызывает Outer.Event->Reset()
77     Завершает вызов без значения
```

<a id="sym-1241647"></a>

## FZenaphoreWaiter::Wait

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.cpp, строка 82 · function

```
void FZenaphoreWaiter::Wait()
```

AST · строки 82–100

```
84 Если (SpinCount == 0)
86   Объявляет — FZenaphoreWaiterNode* OldHeadWaiter = nullptr;
87   Записывает в WaiterNode.bTriggered значение false
88   Записывает в WaiterNode.Next значение nullptr
89   Цикл с условием — while (!Outer.HeadWaiter.CompareExchange(OldHeadWaiter, &WaiterNode))
91     Записывает в WaiterNode.Next значение OldHeadWaiter
93   Операция — ++SpinCount
95 Иначе
97   Вызывает WaitInternal()
98   Записывает в SpinCount значение 0
```

<a id="sym-1241648"></a>

## FZenaphoreWaiter::FZenaphoreWaiter

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 18 · function

```
FZenaphoreWaiter::FZenaphoreWaiter(FZenaphore & Outer,const TCHAR * WaitCpuScopeName)
```

AST · строки 18–21

```
19 Инициализирует — : Outer(Outer)
20 Пустое тело функции.
```

<a id="sym-1241649"></a>

## FZenaphoreWaiter::~FZenaphoreWaiter

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 23 · prototype

```
FZenaphoreWaiter::~FZenaphoreWaiter()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241645)

<a id="sym-1241650"></a>

## FZenaphoreWaiter::Wait

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 25 · prototype

```
void FZenaphoreWaiter::Wait()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241647)

<a id="sym-1241651"></a>

## FZenaphoreWaiter::WaitInternal

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 30 · prototype

```
void FZenaphoreWaiter::WaitInternal()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241646)

<a id="sym-1241652"></a>

## FZenaphore::FZenaphore

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 40 · prototype

```
FZenaphore::FZenaphore()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241640)

<a id="sym-1241653"></a>

## FZenaphore::~FZenaphore

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 41 · prototype

```
FZenaphore::~FZenaphore()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241641)

<a id="sym-1241654"></a>

## FZenaphore::NotifyOne

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 42 · prototype

```
void FZenaphore::NotifyOne()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241643)

<a id="sym-1241655"></a>

## FZenaphore::NotifyAll

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 43 · prototype

```
void FZenaphore::NotifyAll()
```

[Разбор связанной реализации](symbols-1242.md#sym-1241644)

<a id="sym-1241656"></a>

## FZenaphore::NotifyInternal

Source/Runtime/CoreUObject/Private/Serialization/Zenaphore.h, строка 48 · prototype

```
void FZenaphore::NotifyInternal(FZenaphoreWaiterNode * Waiter)
```

[Разбор связанной реализации](symbols-1242.md#sym-1241642)

<a id="sym-1241657"></a>

## FInstancedStructCustomVersion::FInstancedStructCustomVersion

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 34 · function

```
FInstancedStructCustomVersion::FInstancedStructCustomVersion()
```

AST · строки 34–37

```
35 Инициализирует — : GUID{0xE21E1CAA, 0xAF47425E, 0x89BF6AD4, 0x4C44A8BB} , Registration(GUID, FInstancedStructCustomVersion::LatestVersion, TEXT("InstancedStructCustomVersion"))
37 Пустое тело функции.
```

<a id="sym-1241658"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 43 · function

```
FInstancedStruct::FInstancedStruct()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1241659"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 47 · function

```
FInstancedStruct::FInstancedStruct(const UScriptStruct * InScriptStruct)
```

Передаёт управление InitializeAs с аргументами InScriptStruct, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InitializeAs(InScriptStruct, nullptr)
```

<a id="sym-1241660"></a>

## FInstancedStruct::FInstancedStruct

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 52 · function

```
FInstancedStruct::FInstancedStruct(const FConstStructView InOther)
```

AST · строки 52–55

```
54 Вызывает InitializeAs(InOther.GetScriptStruct(), InOther.GetMemory())
```

<a id="sym-1241661"></a>

## FInstancedStruct::operator =

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 57 · function

```
FInstancedStruct & FInstancedStruct::operator =(const FConstStructView InOther)
```

Границы Ctags · строки 57–64

```
59 Если (FConstStructView(*this) != InOther)
61   Вызывает InitializeAs(InOther.GetScriptStruct(), InOther.GetMemory())
63 Возвращает *this
```

<a id="sym-1241662"></a>

## FInstancedStruct::InitializeAs

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 66 · function

```
void FInstancedStruct::InitializeAs(const UScriptStruct * InScriptStruct,const uint8 * InStructMemory)
```

AST · строки 66–104

```
68 Объявляет — const UScriptStruct* CurrentScriptStruct = GetScriptStruct();
69 Если (InScriptStruct && InScriptStruct == CurrentScriptStruct)
72   Если (InStructMemory)
75     Вызывает CurrentScriptStruct->CopyScriptStruct(GetMutableMemory(), InStructMemory)
77   Иначе
80     Вызывает CurrentScriptStruct->ClearScriptStruct(GetMutableMemory())
83 Иначе
86   Вызывает Reset()
89   Если (InScriptStruct)
91     Объявляет — const int32 MinAlignment = InScriptStruct->GetMinAlignment();
92     Объявляет — const int32 RequiredSize = InScriptStruct->GetStructureSize();
93     Объявляет — uint8* Memory = static_cast<uint8*>(FMemory::Malloc(FMath::Max(1, RequiredSize), MinAlignment));
94     Вызывает SetStructData(InScriptStruct, Memory)
96     Вызывает InScriptStruct->InitializeStruct(GetMutableMemory())
98     Если (InStructMemory)
100       Вызывает InScriptStruct->CopyScriptStruct(GetMutableMemory(), InStructMemory)
```

<a id="sym-1241663"></a>

## FInstancedStruct::Reset

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 106 · function

```
void FInstancedStruct::Reset()
```

AST · строки 106–120

```
108 Если (uint8* Memory = GetMutableMemory())
110   Вызывает check(StructMemory != nullptr)
113   Если (ScriptStruct != nullptr && !ScriptStruct->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed | RF_MirroredGarbage))
115     Вызывает ScriptStruct->DestroyStruct(GetMutableMemory())
117   Вызывает FMemory::Free(Memory)
119 Вызывает ResetStructData()
```

<a id="sym-1241664"></a>

## FInstancedStruct::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 122 · function

```
bool FInstancedStruct::Serialize(FArchive & Ar,UStruct * DefaultsStruct,const void * Defaults)
```

AST · строки 122–292

```
124 Вызывает Ar.UsingCustomVersion(GInstancedStructCustomVersion.GUID)
126 Объявляет — const bool bValidDefaults = DefaultsStruct && DefaultsStruct->IsChildOf(FInstancedStruct::StaticStruct());
127 Объявляет — const FInstancedStruct* DefaultInstancedStruct = bValidDefaults ? static_cast<const FInstancedStruct*>(Defaults) : nullptr;
129 Объявляет — auto SerializeWithDefaults = [Self = this, &Ar, DefaultInstancedStruct](UScriptStruct* ScriptStruct) { const bool bDuplicate = (0 != (Ar.GetPortFlags() & PPF_Duplicate)); const bool bSavingLoading = (Ar.IsSaving() || Ar.IsLoading()); const bool bUseDefaults = !bDuplicate && bSavingLoading && !Ar.IsCooking() && !Ar.WantBinaryPropertySerialization(); if (bUseDefaults) { const bool bSameStruct = DefaultInstancedStruct && DefaultInstancedStruct->GetScriptStruct() == ScriptStruct; if (bSameStruct) { // Use the parent Defaults ScriptStruct->SerializeItem(Ar, Self->GetMutableMemory(), DefaultInstancedStruct->GetMemory()); } else { // Create a temporary struct on the stack. The struct has default values. const int32 MinAlignment = ScriptStruct->GetMinAlignment(); const int32 RequiredSize = ScriptStruct->GetStructureSize(); TArray<uint8, TInlineAllocator<64>> TmpMemoryBuffer; TmpMemoryBuffer.SetNumUninitialized(FMath::Max(1, RequiredSize) + FMath::Max(0, MinAlignment - (int32)MIN_ALIGNMENT)); void* TempMemory = Align(TmpMemoryBuffer.GetData(), MinAlignment); ScriptStruct->InitializeStruct(TempMemory); ScriptStruct->SerializeItem(Ar, Self->GetMutableMemory(), TempMemory); ScriptStruct->DestroyStruct(TempMemory); } } else { // Serialize without defaults ScriptStruct->SerializeItem(Ar, Self->GetMutableMemory(), nullptr); } };
166 Если (Ar.IsLoading())
168   Объявляет — const int32 CustomVersion = Ar.CustomVer(GInstancedStructCustomVersion.GUID);
169   Если (CustomVersion < FInstancedStructCustomVersion::CustomVersionAdded)
173     Объявляет — const int64 HeaderOffset = Ar.Tell();
174     Объявляет — uint32 Header = 0;
175     Операция — Ar << Header
177     Объявляет — constexpr uint32 LegacyEditorHeader = 0xABABABAB;
178     Если (Header != LegacyEditorHeader)
180       Вызывает Ar.Seek(HeaderOffset)
183     Объявляет — uint8 Version = 0;
184     Операция — Ar << Version
188 Если (Ar.IsCountingMemory() || Ar.IsModifyingWeakAndStrongReferences() || Ar.IsObjectReferenceCollector())
191   Операция — Ar << ScriptStruct
194   Если (ScriptStruct != nullptr && ensureMsgf(GetMutableMemory() != nullptr, TEXT("A valid script struct should always have allocated memory")))
196     Вызывает SerializeWithDefaults(ConstCast(ScriptStruct))
199 Иначе
199   Если (Ar.IsLoading())
202     Объявляет — TObjectPtr<UScriptStruct> SerializedScriptStruct = nullptr;
203     Операция — Ar << SerializedScriptStruct
204     Если (SerializedScriptStruct)
206       Ветка препроцессора — #if WITH_EDITOR
209         Если (const UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance(); Reinstancer && Reinstancer->IsSerializingForReinstantiation())
212           Если (const UScriptStruct* CompiledStruct = Reinstancer->GetCompiledReinstantingStruct(SerializedScriptStruct))
214             Записывает в SerializedScriptStruct значение const_cast<UScriptStruct*>(CompiledStruct)
219       Вызывает Ar.Preload(SerializedScriptStruct)
224     Если (DefaultInstancedStruct && SerializedScriptStruct && SerializedScriptStruct == DefaultInstancedStruct->GetScriptStruct())
226       Вызывает InitializeAs(SerializedScriptStruct, DefaultInstancedStruct->GetMemory())
228     Иначе
230       Вызывает InitializeAs(SerializedScriptStruct)
234     Объявляет — int32 SerialSize = 0;
235     Операция — Ar << SerialSize
238     Если (ScriptStruct == nullptr && SerialSize > 0)
244       Вызывает UE_LOGF(LogCore, Warning, "Unable to find serialized UScriptStruct -> Advance %u bytes in the archive and reset to empty FInstancedStruct. SerializedProperty:%ls LinkerRoot:%ls", SerialSize, *GetPathNameSafe(Ar.GetSerializedProperty()), Ar.GetLinker() ? *GetPathNameSafe(Ar.GetLinker()->LinkerRoot) : TEXT("NoLinker"))
248       Вызывает Ar.Seek(Ar.Tell() + SerialSize)
250     Иначе
250       Если (ScriptStruct != nullptr && ensureMsgf(GetMutableMemory() != nullptr, TEXT("A valid script struct should always have allocated memory")))
252         Вызывает SerializeWithDefaults(ConstCast(ScriptStruct))
255   Иначе
262     Операция — Ar << ScriptStruct
265     Объявляет — const int64 SizeOffset = Ar.Tell();
266     Объявляет — int32 SerialSize = 0;
267     Если (SizeOffset != INDEX_NONE)
269       Операция — Ar << SerialSize
273     Объявляет — const int64 InitialOffset = Ar.Tell();
274     Если (ScriptStruct != nullptr && ensureMsgf(GetMutableMemory() != nullptr, TEXT("A valid script struct should always have allocated memory")))
276       Вызывает SerializeWithDefaults(ConstCast(ScriptStruct))
279     Если (SizeOffset != INDEX_NONE)
281       Объявляет — const int64 FinalOffset = Ar.Tell();
284       Вызывает Ar.Seek(SizeOffset)
285       Записывает в SerialSize значение static_cast<int32>(FinalOffset - InitialOffset)
286       Операция — Ar << SerialSize
287       Вызывает Ar.Seek(FinalOffset)
291 Возвращает true
```

<a id="sym-1241665"></a>

## FInstancedStruct::Serialize::__anon267adafa0102

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 130 · function

```
FInstancedStruct::Serialize::__anon267adafa0102(UScriptStruct* ScriptStruct)
```

Лямбда AST · строки 130–164

```
129 Захват лямбды — [Self = this, &Ar, DefaultInstancedStruct]
131 Объявляет — const bool bDuplicate = (0 != (Ar.GetPortFlags() & PPF_Duplicate));
132 Объявляет — const bool bSavingLoading = (Ar.IsSaving() || Ar.IsLoading());
133 Объявляет — const bool bUseDefaults = !bDuplicate && bSavingLoading && !Ar.IsCooking() && !Ar.WantBinaryPropertySerialization();
138 Если (bUseDefaults)
140   Объявляет — const bool bSameStruct = DefaultInstancedStruct && DefaultInstancedStruct->GetScriptStruct() == ScriptStruct;
141   Если (bSameStruct)
144     Вызывает ScriptStruct->SerializeItem(Ar, Self->GetMutableMemory(), DefaultInstancedStruct->GetMemory())
146   Иначе
149     Объявляет — const int32 MinAlignment = ScriptStruct->GetMinAlignment();
150     Объявляет — const int32 RequiredSize = ScriptStruct->GetStructureSize();
151     Объявляет — TArray<uint8, TInlineAllocator<64>> TmpMemoryBuffer;
152     Вызывает TmpMemoryBuffer.SetNumUninitialized(FMath::Max(1, RequiredSize) + FMath::Max(0, MinAlignment - (int32)MIN_ALIGNMENT))
153     Объявляет — void* TempMemory = Align(TmpMemoryBuffer.GetData(), MinAlignment);
154     Вызывает ScriptStruct->InitializeStruct(TempMemory)
155     Вызывает ScriptStruct->SerializeItem(Ar, Self->GetMutableMemory(), TempMemory)
156     Вызывает ScriptStruct->DestroyStruct(TempMemory)
159 Иначе
162   Вызывает ScriptStruct->SerializeItem(Ar, Self->GetMutableMemory(), nullptr)
```

<a id="sym-1241666"></a>

## FInstancedStruct::ExportTextItem

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 294 · function

```
bool FInstancedStruct::ExportTextItem(FString & ValueStr,FInstancedStruct const & DefaultValue,class UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

AST · строки 294–307

```
296 Если (const UScriptStruct* StructTypePtr = GetScriptStruct())
298   Обновляет ValueStr операцией += с StructTypePtr->GetPathName()
300   Вызывает StructTypePtr->ExportText(ValueStr, GetMemory(), GetMemory(), Parent, PortFlags, ExportRootScope)
302 Иначе
304   Обновляет ValueStr операцией += с TEXT("None")
306 Возвращает true
```

<a id="sym-1241667"></a>

## FInstancedStruct::ImportTextItem

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 309 · function

```
bool FInstancedStruct::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST · строки 309–367

```
311 Объявляет — FNameBuilder StructPathName;
312 Если (FCString::Strcmp(Buffer, TEXT("()")) == 0)
315   Обновляет Buffer операцией += с 2
317 Иначе
317   Если (const TCHAR* Result = FPropertyHelpers::ReadToken(Buffer, StructPathName, /*bDottedNames*/true))
319     Записывает в Buffer значение Result
321   Иначе
323     Возвращает false
326 Если (StructPathName.Len() == 0 || FCString::Stricmp(StructPathName.ToString(), TEXT("None")) == 0)
328   Вызывает InitializeAs(nullptr)
330 Иначе
333   Объявляет — FCoreRedirectObjectName OldName = FCoreRedirectObjectName(StructPathName.ToString());
334   Объявляет — FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Struct, OldName, ECoreRedirectMatchFlags::AllowPartialMatch);
335   Если (OldName != NewName)
337     Вызывает StructPathName.Reset()
338     Вызывает StructPathName.Append(NewName.ToString())
342   Если ((PortFlags & PPF_Copy) && !FPackageName::IsValidObjectPath(StructPathName.ToView()))
344     Возвращает false
349   Объявляет — UScriptStruct* StructTypePtr = LoadObject<UScriptStruct>(nullptr, StructPathName.ToString());
350   Если (!StructTypePtr)
352     Возвращает false
355   Вызывает InitializeAs(StructTypePtr)
356   Если (const TCHAR* Result = StructTypePtr->ImportText(Buffer, GetMutableMemory(), Parent, PortFlags, ErrorText, [StructTypePtr]() { return StructTypePtr->GetName(); }))
358     Записывает в Buffer значение Result
360   Иначе
362     Возвращает false
366 Возвращает true
```

<a id="sym-1241668"></a>

## FInstancedStruct::ImportTextItem::__anon267adafa0202

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 356 · function

```
FInstancedStruct::ImportTextItem::__anon267adafa0202()
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [StructTypePtr]
356 Возвращает StructTypePtr->GetName()
```

<a id="sym-1241669"></a>

## FInstancedStruct::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 369 · function

```
bool FInstancedStruct::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 369–451

```
371 Объявляет — static const FName NAME_StructVariant = "StructVariant";
372 Если (Tag.GetType().IsStruct(NAME_StructVariant))
374   Объявляет — auto SerializeStructVariant = [this, &Slot]() { FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive(); FStructuredArchive::FRecord Record = Slot.EnterRecord(); // Serialize the struct type UScriptStruct* StructTypePtr = nullptr; Record << SA_VALUE(TEXT("StructType"), StructTypePtr); if (StructTypePtr) { UnderlyingArchive.Preload(StructTypePtr); } InitializeAs(StructTypePtr); auto SerializeStructInstance = [this, StructTypePtr, &Record]() { if (StructTypePtr) { StructTypePtr->SerializeItem(Record.EnterField(TEXT("StructInstance")), GetMutableMemory(), nullptr); } }; // Serialize the struct instance, potentially tagging it with its serialized size // in-case the struct is deleted later and we need to step over the instance data if (!UnderlyingArchive.IsTextFormat()) { // Read the serialized size int64 StructInstanceSerializedSize = 0; UnderlyingArchive << StructInstanceSerializedSize; // Serialize the struct instance const int64 StructInstanceStartOffset = UnderlyingArchive.Tell(); SerializeStructInstance(); const int64 StructInstanceEndOffset = UnderlyingArchive.Tell(); // Ensure we're at the correct location after serializing the instance data const int64 ExpectedStructInstanceEndOffset = StructInstanceStartOffset + StructInstanceSerializedSize; if (StructInstanceEndOffset != ExpectedStructInstanceEndOffset) { if (StructTypePtr) { // We only expect a mismatch here if the underlying struct is no longer available! UnderlyingArchive.SetCriticalError(); UE_LOGF(LogCore, Error, "FStructVariant expected to read %lld bytes for struct %ls but read %lld bytes!", StructInstanceSerializedSize, *StructTypePtr->GetName(), StructInstanceEndOffset - StructInstanceStartOffset); } UnderlyingArchive.Seek(ExpectedStructInstanceEndOffset); } } else { SerializeStructInstance(); } };
428   Вызывает SerializeStructVariant()
429   Возвращает true
432 Если (Tag.Type == NAME_StructProperty)
434   Объявляет — FPropertyTag InnerPropertyTag;
435   Вызывает InnerPropertyTag.SetType(Tag.GetType().GetParameter(0))
436   Записывает в InnerPropertyTag.Name значение Tag.Name
437   Записывает в InnerPropertyTag.ArrayIndex значение 0
439   Объявляет — const FString StructName = *WriteToString<64>(Tag.GetType().GetParameter(0).GetName());
440   Если (UScriptStruct* StructTypePtr = FindFirstObject<UScriptStruct>(*StructName , EFindFirstObjectOptions::NativeFirst | EFindFirstObjectOptions::EnsureIfAmbiguous))
443     Вызывает InitializeAs(StructTypePtr)
444     Вызывает StructTypePtr->SerializeItem(Slot, GetMutableMemory(), /*Defaults*/nullptr)
446     Возвращает true
450 Возвращает false
```

<a id="sym-1241670"></a>

## FInstancedStruct::SerializeFromMismatchedTag::__anon267adafa0302

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 375 · function

```
FInstancedStruct::SerializeFromMismatchedTag::__anon267adafa0302()
```

Лямбда AST · строки 375–426

```
374 Захват лямбды — [this, &Slot]
376 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
377 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
380 Объявляет — UScriptStruct* StructTypePtr = nullptr;
381 Операция — Record << SA_VALUE(TEXT("StructType"), StructTypePtr)
382 Если (StructTypePtr)
384   Вызывает UnderlyingArchive.Preload(StructTypePtr)
386 Вызывает InitializeAs(StructTypePtr)
388 Объявляет — auto SerializeStructInstance = [this, StructTypePtr, &Record]() { if (StructTypePtr) { StructTypePtr->SerializeItem(Record.EnterField(TEXT("StructInstance")), GetMutableMemory(), nullptr); } };
398 Если (!UnderlyingArchive.IsTextFormat())
401   Объявляет — int64 StructInstanceSerializedSize = 0;
402   Операция — UnderlyingArchive << StructInstanceSerializedSize
405   Объявляет — const int64 StructInstanceStartOffset = UnderlyingArchive.Tell();
406   Вызывает SerializeStructInstance()
407   Объявляет — const int64 StructInstanceEndOffset = UnderlyingArchive.Tell();
410   Объявляет — const int64 ExpectedStructInstanceEndOffset = StructInstanceStartOffset + StructInstanceSerializedSize;
411   Если (StructInstanceEndOffset != ExpectedStructInstanceEndOffset)
413     Если (StructTypePtr)
416       Вызывает UnderlyingArchive.SetCriticalError()
417       Вызывает UE_LOGF(LogCore, Error, "FStructVariant expected to read %lld bytes for struct %ls but read %lld bytes!", StructInstanceSerializedSize, *StructTypePtr->GetName(), StructInstanceEndOffset - StructInstanceStartOffset)
419     Вызывает UnderlyingArchive.Seek(ExpectedStructInstanceEndOffset)
422 Иначе
424   Вызывает SerializeStructInstance()
```

<a id="sym-1241671"></a>

## FInstancedStruct::SerializeFromMismatchedTag::__anon267adafa0302::__anon267adafa0402

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 389 · function

```
FInstancedStruct::SerializeFromMismatchedTag::__anon267adafa0302::__anon267adafa0402()
```

Лямбда AST · строки 389–394

```
388 Захват лямбды — [this, StructTypePtr, &Record]
390 Если (StructTypePtr)
392   Вызывает StructTypePtr->SerializeItem(Record.EnterField(TEXT("StructInstance")), GetMutableMemory(), nullptr)
```

<a id="sym-1241672"></a>

## FInstancedStruct::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 453 · function

```
void FInstancedStruct::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 453–477

```
455 Если (ScriptStruct)
457   Вызывает OutDeps.Add(ConstCast(ScriptStruct))
460   Если (UScriptStruct::ICppStructOps* CppStructOps = GetScriptStruct()->GetCppStructOps())
462     Вызывает CppStructOps->GetPreloadDependencies(GetMutableMemory(), OutDeps)
467   Цикл — for (TPropertyValueIterator<FStructProperty> It(GetScriptStruct(), GetMutableMemory()); It; ++It)
469     Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
470     Если (UScriptStruct::ICppStructOps* CppStructOps = StructType->GetCppStructOps())
472       Объявляет — void* StructDataPtr = const_cast<void*>(It.Value());
473       Вызывает CppStructOps->GetPreloadDependencies(StructDataPtr, OutDeps)
```

<a id="sym-1241673"></a>

## FInstancedStruct::Identical

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 479 · function

```
bool FInstancedStruct::Identical(const FInstancedStruct * Other,uint32 PortFlags) const
```

AST · строки 479–505

```
481 Объявляет — const UScriptStruct* StructTypePtr = GetScriptStruct();
482 Если (!Other || StructTypePtr != Other->GetScriptStruct())
484   Возвращает false
487 Если (StructTypePtr)
489   Ветка препроцессора — #if WITH_EDITOR
491     Если (const UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance())
493       Если (Reinstancer->IsSerializingForReinstantiation() && Reinstancer->IsReinstanting(StructTypePtr))
496         Возвращает false
501   Возвращает StructTypePtr->CompareScriptStruct(GetMemory(), Other->GetMemory(), PortFlags)
504 Возвращает true
```

<a id="sym-1241674"></a>

## FInstancedStruct::AddStructReferencedObjects

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 507 · function

```
void FInstancedStruct::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 507–530

```
509 Ветка препроцессора — #if WITH_EDITOR
511   Если (UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance())
513     Если (ScriptStruct && Reinstancer->IsReinstanting(ScriptStruct))
515       Вызывает Reinstancer->MarkAsRequiresReinstantiation()
517       Если (const UScriptStruct* Duplicated = Reinstancer->GetDuplicatedReinstantingStruct(ScriptStruct))
519         Записывает в ScriptStruct значение Duplicated
525 Если (ScriptStruct != nullptr)
527   Вызывает Collector.AddReferencedObject(ScriptStruct)
528   Вызывает Collector.AddPropertyReferencesWithStructARO(ScriptStruct, GetMutableMemory())
```

<a id="sym-1241675"></a>

## FInstancedStruct::ReplaceScriptStructInternal

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 533 · function

```
void FInstancedStruct::ReplaceScriptStructInternal(const UScriptStruct * NewStruct)
```

Выполняет присваивание ScriptStruct из NewStruct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 533–536

```
535 Записывает в ScriptStruct значение NewStruct
```

<a id="sym-1241676"></a>

## FInstancedStruct::NetSerialize

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 539 · function

```
bool FInstancedStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 539–595

```
541 Объявляет — uint8 bValidData = Ar.IsSaving() ? IsValid() : 0;
542 Вызывает Ar.SerializeBits(&bValidData, 1)
544 Если (bValidData)
546   Если (Ar.IsLoading())
548     Объявляет — TObjectPtr<UScriptStruct> SerializedScriptStruct = nullptr;
550     Операция — Ar << SerializedScriptStruct
553     Если (ScriptStruct != SerializedScriptStruct)
555       Вызывает InitializeAs(SerializedScriptStruct)
558     Если (!IsValid())
560       Вызывает UE_LOGF(LogCore, Error, "FInstancedStruct::NetSerialize: Bad script struct serialized, cannot recover.")
561       Вызывает Ar.SetError()
562       Записывает в bOutSuccess значение false
565   Иначе
565     Если (Ar.IsSaving())
567       Вызывает check(::IsValid(ScriptStruct))
568       Операция — Ar << ScriptStruct
572   Если (ScriptStruct)
574     Если (ScriptStruct->StructFlags & STRUCT_NetSerializeNative)
576       Вызывает ScriptStruct->GetCppStructOps()->NetSerialize(Ar, Map, bOutSuccess, GetMutableMemory())
578     Иначе
578       Если (ensureMsgf(NetSerializeScriptStructDelegate.IsBound(), TEXT("NetSerialization delegate is required for structs not using the native serialization.")))
581         Записывает в bOutSuccess значение NetSerializeScriptStructDelegate.Execute(*this, Ar, Map)
585 Иначе
587   Если (Ar.IsLoading())
589     Вызывает Reset()
591   Записывает в bOutSuccess значение true
594 Возвращает true
```

<a id="sym-1241677"></a>

## FInstancedStruct::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 597 · function

```
bool FInstancedStruct::FindInnerPropertyInstance(FName PropertyName,const FProperty * & OutProp,const void * & OutData) const
```

AST · строки 597–615

```
599 Если (!ScriptStruct || !StructMemory)
601   Возвращает false
604 Перебор — for (const FProperty* Prop : TFieldRange<FProperty>(ScriptStruct))
606   Если ( Prop->GetAuthoredName() == PropertyName )
608     Записывает в OutProp значение Prop
609     Записывает в OutData значение StructMemory
610     Возвращает true
614 Возвращает false
```

<a id="sym-1241678"></a>

## FInstancedStruct::Visit

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 617 · function

```
EPropertyVisitorControlFlow FInstancedStruct::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 617–626

```
619 Если (!ScriptStruct || !StructMemory)
621   Возвращает EPropertyVisitorControlFlow::StepOver
624 Объявляет — FPropertyVisitorContext SubContext = Context.VisitPropertyData(StructMemory);
625 Возвращает ScriptStruct->Visit(SubContext, InFunc)
```

<a id="sym-1241679"></a>

## FInstancedStruct::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStruct.cpp, строка 628 · function

```
void * FInstancedStruct::ResolveVisitedPathInfo(const FPropertyVisitorInfo & Info) const
```

AST · строки 628–636

```
630 Если (!ScriptStruct || !StructMemory)
632   Возвращает nullptr
635 Возвращает ScriptStruct->ResolveVisitedPathInfo(StructMemory, Info)
```

<a id="sym-1241680"></a>

## FInstancedStructContainer::FInstancedStructContainer

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 12 · function

```
FInstancedStructContainer::FInstancedStructContainer()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1241681"></a>

## FInstancedStructContainer::FInstancedStructContainer

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 16 · function

```
FInstancedStructContainer::FInstancedStructContainer(const FInstancedStructContainer & InOther)
```

Передаёт управление Append с аргументами InOther. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Append(InOther)
```

<a id="sym-1241682"></a>

## FInstancedStructContainer::FInstancedStructContainer

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 21 · function

```
FInstancedStructContainer::FInstancedStructContainer(FInstancedStructContainer && InOther)
```

AST · строки 21–29

```
22 Инициализирует — : Memory(InOther.Memory) , AllocatedSize(InOther.AllocatedSize) , NumItems(InOther.NumItems)
26 Записывает в InOther.Memory значение nullptr
27 Записывает в InOther.AllocatedSize значение 0
28 Записывает в InOther.NumItems значение 0
```

<a id="sym-1241683"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 31 · function

```
FInstancedStructContainer & FInstancedStructContainer::operator =(const FInstancedStructContainer & InOther)
```

Границы Ctags · строки 31–39

```
33 Если (this != &InOther)
35   Вызывает Reset()
36   Вызывает Append(InOther)
38 Возвращает *this
```

<a id="sym-1241684"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 41 · function

```
FInstancedStructContainer & FInstancedStructContainer::operator =(FInstancedStructContainer && InOther)
```

Границы Ctags · строки 41–56

```
43 Если (this != &InOther)
45   Вызывает Empty()
47   Записывает в Memory значение InOther.Memory
48   Записывает в AllocatedSize значение InOther.AllocatedSize
49   Записывает в NumItems значение InOther.NumItems
51   Записывает в InOther.Memory значение nullptr
52   Записывает в InOther.AllocatedSize значение 0
53   Записывает в InOther.NumItems значение 0
55 Возвращает *this
```

<a id="sym-1241685"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 58 · function

```
FInstancedStructContainer & FInstancedStructContainer::operator =(TConstArrayView<FInstancedStruct> InItems)
```

Границы Ctags · строки 58–69

```
60 Вызывает Reset()
61 Объявляет — TArray<FConstStructView> Views;
62 Вызывает Views.Reserve(InItems.Num())
63 Перебор — for (const FInstancedStruct& Value : InItems)
65   Вызывает Views.Add(Value)
67 Вызывает InsertAt(0, Views)
68 Возвращает *this
```

<a id="sym-1241686"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 71 · function

```
FInstancedStructContainer & FInstancedStructContainer::operator =(TConstArrayView<FStructView> InItems)
```

Границы Ctags · строки 71–76

```
73 Вызывает Reset()
74 Вызывает InsertAt(0, InItems)
75 Возвращает *this
```

<a id="sym-1241687"></a>

## FInstancedStructContainer::operator =

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 78 · function

```
FInstancedStructContainer & FInstancedStructContainer::operator =(TConstArrayView<FConstStructView> InItems)
```

Границы Ctags · строки 78–83

```
80 Вызывает Reset()
81 Вызывает InsertAt(0, InItems)
82 Возвращает *this
```

<a id="sym-1241688"></a>

## FInstancedStructContainer::Append

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 86 · function

```
void FInstancedStructContainer::Append(const FInstancedStructContainer & Other)
```

AST · строки 86–95

```
88 Объявляет — TArray<FConstStructView> Views;
89 Вызывает Views.Reserve(Other.Num())
90 Цикл — for (int32 Index = 0; Index < Other.Num(); Index++)
92   Вызывает Views.Add(Other[Index])
94 Вызывает InsertAt(NumItems, Views)
```

<a id="sym-1241689"></a>

## FInstancedStructContainer::Append

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 97 · function

```
void FInstancedStructContainer::Append(TConstArrayView<FInstancedStruct> NewItemValues)
```

AST · строки 97–106

```
99 Объявляет — TArray<FConstStructView> Views;
100 Вызывает Views.Reserve(NewItemValues.Num())
101 Перебор — for (const FInstancedStruct& Value : NewItemValues)
103   Вызывает Views.Add(Value)
105 Вызывает InsertAt(NumItems, Views)
```

<a id="sym-1241690"></a>

## FInstancedStructContainer::Append

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 108 · function

```
void FInstancedStructContainer::Append(TConstArrayView<FConstStructView> NewItemValues)
```

Передаёт управление InsertAt с аргументами NumItems, NewItemValues. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает InsertAt(NumItems, NewItemValues)
```

<a id="sym-1241691"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 113 · function

```
void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,const FInstancedStructContainer & Other)
```

AST · строки 113–122

```
115 Объявляет — TArray<FConstStructView> Views;
116 Вызывает Views.Reserve(Other.Num())
117 Цикл — for (int32 Index = 0; Index < Other.Num(); Index++)
119   Вызывает Views.Add(Other[Index])
121 Вызывает InsertAt(InsertAtIndex, Views)
```

<a id="sym-1241692"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 124 · function

```
void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,TConstArrayView<FInstancedStruct> NewItemValues)
```

AST · строки 124–133

```
126 Объявляет — TArray<FConstStructView> Views;
127 Вызывает Views.Reserve(NewItemValues.Num())
128 Перебор — for (const FInstancedStruct& Value : NewItemValues)
130   Вызывает Views.Add(Value)
132 Вызывает InsertAt(InsertAtIndex, Views)
```

<a id="sym-1241693"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 135 · function

```
void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,TConstArrayView<FStructView> NewItemValues)
```

AST · строки 135–144

```
137 Объявляет — TArray<FConstStructView> Views;
138 Вызывает Views.Reserve(NewItemValues.Num())
139 Перебор — for (const FStructView Value : NewItemValues)
141   Вызывает Views.Add(Value)
143 Вызывает InsertAt(InsertAtIndex, Views)
```

<a id="sym-1241694"></a>

## FInstancedStructContainer::InsertAt

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 146 · function

```
void FInstancedStructContainer::InsertAt(const int32 InsertAtIndex,TConstArrayView<FConstStructView> ValuesToInsert)
```

AST · строки 146–256

```
148 Вызывает checkSlow((ValuesToInsert.Num() >= 0) & (InsertAtIndex >= 0) & (InsertAtIndex <= NumItems))
150 Объявляет — const int32 NumAddedItems = ValuesToInsert.Num();
151 Объявляет — const int32 NumHeadItems = InsertAtIndex;
152 Объявляет — const int32 NumTailItems = NumItems - InsertAtIndex;
154 Объявляет — TArray<FItem> NewItems;
155 Вызывает NewItems.Reserve(ValuesToInsert.Num())
158 Объявляет — int32 OldMinAlignment = DefaultMinAlignment;
159 Цикл — for (int32 Index = 0; Index < NumItems; Index++)
161   Записывает в OldMinAlignment значение FMath::Max(OldMinAlignment, GetItem(Index).GetMinAlignment())
164 Объявляет — int32 MinAlignment = OldMinAlignment;
165 Объявляет — int32 Offset = 0;
168 Если (NumHeadItems > 0)
170   Записывает в Offset значение GetItem(NumHeadItems - 1).GetEndOffset()
174 Перебор — for (const FConstStructView Value : ValuesToInsert)
176   Объявляет — FItem& NewItem = NewItems.Emplace_GetRef(Value.GetScriptStruct(), 0);
177   Записывает в MinAlignment значение FMath::Max(MinAlignment, NewItem.GetMinAlignment())
178   Записывает в Offset значение Align(Offset, NewItem.GetMinAlignment())
179   Записывает в NewItem.Offset значение Offset
180   Обновляет Offset операцией += с NewItem.GetStructureSize()
184 Объявляет — int32 NewTailOffset = 0;
185 Объявляет — int32 OldTailOffset = 0;
186 Объявляет — int32 TailSize = 0;
187 Если (NumTailItems > 0)
190   Записывает в Offset значение Align(Offset, OldMinAlignment)
193   Записывает в NewTailOffset значение Offset
194   Записывает в OldTailOffset значение GetItem(InsertAtIndex).Offset
195   Записывает в TailSize значение GetItem(NumItems-1).GetEndOffset() - OldTailOffset
198   Объявляет — const int32 DeltaOffset = Offset - GetItem(InsertAtIndex).Offset;
199   Цикл — for (int32 Index = InsertAtIndex; Index < NumItems; Index++)
201     Объявляет — FItem& OldItem = GetItem(Index);
202     Обновляет OldItem.Offset операцией += с DeltaOffset
206   Записывает в Offset значение GetItem(NumItems - 1).GetEndOffset()
209 Объявляет — const int32 NewNumItems = NumItems + NewItems.Num();
212 Объявляет — constexpr int32 ItemAlignment = alignof(FItem);
213 Записывает в MinAlignment значение FMath::Max(MinAlignment, ItemAlignment)
214 Обновляет Offset операцией += с NewNumItems * ItemStride
215 Записывает в Offset значение Align(Offset, ItemAlignment)
218 Объявляет — const int32 NewAllocatedSize = Offset;
219 Вызывает ReserveBytes(NewAllocatedSize, MinAlignment)
222 Записывает в NumItems значение NewNumItems
225 Если (NumTailItems > 0)
227   Вызывает FMemory::Memmove(Memory + NewTailOffset, Memory + OldTailOffset, TailSize)
229   Цикл — for (int32 Index = NumItems - 1; Index >= NumItems - NumTailItems; Index--)
231     Записывает в GetItem(Index) значение GetItem(Index - NumAddedItems)
236 Цикл — for (int32 Index = 0; Index < NewItems.Num(); Index++)
238   Записывает в GetItem(InsertAtIndex + Index) значение NewItems[Index]
242 Цикл — for (int32 Index = 0; Index < ValuesToInsert.Num(); Index++)
244   Объявляет — FConstStructView NewItemValue = ValuesToInsert[Index];
245   Объявляет — const FItem& Item = GetItem(InsertAtIndex + Index);
246   Если (Item.ScriptStruct != nullptr)
248     Вызывает check(Item.ScriptStruct == NewItemValue.GetScriptStruct())
249     Вызывает Item.ScriptStruct->InitializeStruct(Memory + Item.Offset)
250     Если (NewItemValue.GetMemory() != nullptr)
252       Вызывает Item.ScriptStruct->CopyScriptStruct(Memory + Item.Offset, NewItemValue.GetMemory())
```

<a id="sym-1241695"></a>

## FInstancedStructContainer::RemoveAt

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 258 · function

```
void FInstancedStructContainer::RemoveAt(const int32 RemoveAtIndex,const int32 Count)
```

AST · строки 258–309

```
260 Вызывает checkSlow((Count >= 0) & (RemoveAtIndex >= 0) & (RemoveAtIndex + Count <= NumItems))
263 Цикл — for (int32 Index = 0; Index < Count; Index++)
265   Объявляет — const FItem& Item = GetItem(RemoveAtIndex + Index);
266   Если (Item.ScriptStruct != nullptr)
268     Вызывает Item.ScriptStruct->DestroyStruct(Memory + Item.Offset)
273 Объявляет — const int32 FirstTailItem = RemoveAtIndex + Count;
274 Объявляет — const int32 ItemsToMove = NumItems - FirstTailItem;
275 Если (ItemsToMove > 0)
278   Объявляет — int32 MinAlignment = DefaultMinAlignment;
279   Цикл — for (int32 Index = FirstTailItem; Index < NumItems; Index++)
281     Записывает в MinAlignment значение FMath::Max(MinAlignment, GetItem(Index).GetMinAlignment())
285   Объявляет — int32 Offset = RemoveAtIndex > 0 ? GetItem(RemoveAtIndex - 1).GetEndOffset() : 0;
286   Записывает в Offset значение Align(Offset, MinAlignment)
289   Объявляет — const int32 NewTailOffset = Offset;
290   Объявляет — const int32 OldTailOffset = GetItem(FirstTailItem).Offset;
291   Объявляет — const int32 TailSize = GetItem(NumItems-1).GetEndOffset() - OldTailOffset;
292   Если (TailSize > 0)
294     Вызывает FMemory::Memmove(Memory + NewTailOffset, Memory + OldTailOffset, TailSize)
298   Объявляет — const int32 DeltaOffset = NewTailOffset - OldTailOffset;
299   Цикл — for (int32 Index = FirstTailItem; Index < NumItems; Index++)
301     Объявляет — FItem& NewItem = GetItem(Index - Count);
302     Объявляет — const FItem& OldItem = GetItem(Index);
303     Записывает в NewItem.ScriptStruct значение OldItem.ScriptStruct
304     Записывает в NewItem.Offset значение OldItem.Offset + DeltaOffset
308 Обновляет NumItems операцией -= с Count
```

<a id="sym-1241696"></a>

## FInstancedStructContainer::ReserveBytes

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 311 · function

```
void FInstancedStructContainer::ReserveBytes(const int32 NumBytes,const int32 MinAlignment)
```

AST · строки 311–335

```
313 Если (NumBytes > AllocatedSize || !IsAligned(Memory, MinAlignment))
315   Объявляет — const int32 NewSize = FMath::Max(AllocatedSize, NumBytes);
316   Объявляет — uint8* NewMemory = static_cast<uint8*>(FMemory::Malloc(NewSize, MinAlignment));
317   Если (NumItems > 0)
319     Вызывает check(Memory != nullptr)
321     Объявляет — const int32 ValuesSize = GetItem(NumItems - 1).GetEndOffset();
322     Вызывает check(ValuesSize <= AllocatedSize)
323     Вызывает FMemory::Memcpy(NewMemory, Memory, ValuesSize)
325     Объявляет — const int32 ItemsSize = NumItems * ItemStride;
326     Вызывает check(ItemsSize <= AllocatedSize)
327     Вызывает FMemory::Memcpy(NewMemory + NumBytes - ItemsSize, Memory + AllocatedSize - ItemsSize, ItemsSize)
330   Вызывает FMemory::Free(Memory)
332   Записывает в Memory значение NewMemory
333   Записывает в AllocatedSize значение NewSize
```

<a id="sym-1241697"></a>

## FInstancedStructContainer::SetNum

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 337 · function

```
void FInstancedStructContainer::SetNum(const int32 NewNum)
```

AST · строки 337–350

```
339 Вызывает checkSlow(NewNum >= 0 && NewNum <= NumItems)
341 Цикл — for (int32 Index = NewNum; Index < NumItems; Index++)
343   Объявляет — const FItem& Item = GetItem(Index);
344   Если (Item.ScriptStruct != nullptr)
346     Вызывает Item.ScriptStruct->DestroyStruct(Memory + Item.Offset)
349 Записывает в NumItems значение NewNum
```

<a id="sym-1241698"></a>

## FInstancedStructContainer::Reset

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 352 · function

```
void FInstancedStructContainer::Reset()
```

AST · строки 352–364

```
355 Цикл — for (int32 Index = 0; Index < NumItems; Index++)
357   Объявляет — const FItem& Item = GetItem(Index);
358   Если (Item.ScriptStruct != nullptr)
360     Вызывает Item.ScriptStruct->DestroyStruct(Memory + Item.Offset)
363 Записывает в NumItems значение 0
```

<a id="sym-1241699"></a>

## FInstancedStructContainer::Empty

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 366 · function

```
void FInstancedStructContainer::Empty()
```

AST · строки 366–374

```
368 Вызывает Reset()
371 Вызывает FMemory::Free(Memory)
372 Записывает в Memory значение nullptr
373 Записывает в AllocatedSize значение 0
```

<a id="sym-1241700"></a>

## FInstancedStructContainer::AddStructReferencedObjects

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 376 · function

```
void FInstancedStructContainer::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 376–407

```
378 Ветка препроцессора — #if WITH_EDITOR
380   Если (UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance())
382     Цикл — for (int32 Index = 0; Index < NumItems; ++Index)
384       Объявляет — TObjectPtr<const UScriptStruct>& ScriptStruct = GetItem(Index).ScriptStruct;
385       Если (ScriptStruct && Reinstancer->IsReinstanting(ScriptStruct))
387         Вызывает Reinstancer->MarkAsRequiresReinstantiation()
389         Если (const UScriptStruct* Duplicated = Reinstancer->GetDuplicatedReinstantingStruct(ScriptStruct))
391           Записывает в ScriptStruct значение Duplicated
398 Цикл — for (int32 Index = 0, Num = NumItems; Index < Num; Index++)
400   Объявляет — FItem& Item = GetItem(Index);
401   Если (Item.ScriptStruct != nullptr)
403     Вызывает Collector.AddReferencedObject(Item.ScriptStruct)
404     Вызывает Collector.AddPropertyReferencesWithStructARO(Item.ScriptStruct, Memory + Item.Offset)
```

<a id="sym-1241701"></a>

## FInstancedStructContainer::Identical

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 409 · function

```
bool FInstancedStructContainer::Identical(const FInstancedStructContainer * Other,uint32 PortFlags) const
```

AST · строки 409–474

```
411 Если (Other == nullptr)
413   Возвращает false
417 Если (!IsValid() && !Other->IsValid())
419   Возвращает true
423 Если (IsValid() != Other->IsValid())
425   Возвращает false
429 Если (NumItems != Other->NumItems)
431   Возвращает false
434 Объявляет — bool bResult = true;
436 Ветка препроцессора — #if WITH_EDITOR
437   Объявляет — const UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance();
441 Цикл — for (int32 Index = 0; Index < Num(); Index++)
443   Объявляет — const FItem& Item = GetItem(Index);
444   Объявляет — const FItem& OtherItem = Other->GetItem(Index);
445   Если (Item.ScriptStruct != OtherItem.ScriptStruct)
447     Записывает в bResult значение false
448     Выходит из ближайшего цикла или switch — break;
450   Если (Item.ScriptStruct != nullptr && OtherItem.ScriptStruct != nullptr)
452     Ветка препроцессора — #if WITH_EDITOR
454       Если (Reinstancer && Reinstancer->IsSerializingForReinstantiation() && Reinstancer->IsReinstanting(Item.ScriptStruct))
458         Записывает в bResult значение false
459         Выходит из ближайшего цикла или switch — break;
462     Объявляет — const uint8* ItemMemory = Memory + Item.Offset;
463     Объявляет — const uint8* OtherItemMemory = Other->Memory + OtherItem.Offset;
465     Если (Item.ScriptStruct->CompareScriptStruct(ItemMemory, OtherItemMemory, PortFlags) == false)
467       Записывает в bResult значение false
468       Выходит из ближайшего цикла или switch — break;
473 Возвращает bResult
```

<a id="sym-1241702"></a>

## FInstancedStructContainer::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 476 · function

```
bool FInstancedStructContainer::Serialize(FArchive & Ar,UStruct * DefaultsStruct,const void * Defaults)
```

AST · строки 476–680

```
478 Объявляет — const bool bValidDefaults = DefaultsStruct && DefaultsStruct->IsChildOf(FInstancedStructContainer::StaticStruct());
479 Объявляет — const FInstancedStructContainer* DefaultInstancedStructContainer = bValidDefaults ? static_cast<const FInstancedStructContainer*>(Defaults) : nullptr;
481 Операция — enum class EVersion : uint8 { InitialVersion = 0, // -----<new versions can be added above this line>----- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
489 Объявляет — EVersion Version = EVersion::LatestVersion;
490 Операция — Ar << Version
492 Если (Version > EVersion::LatestVersion)
494   Вызывает UE_LOGF(LogCore, Error, "Invalid Version: %hhu", int(Version))
495   Вызывает Ar.SetError()
496   Возвращает false
499 Объявляет — int32 NumItemsSerialized = NumItems;
500 Операция — Ar << NumItemsSerialized
502 Объявляет — auto SerializeWithDefaults = [Self = this, &Ar, DefaultInstancedStructContainer](const FItem& Item, int32 Index) { const bool bDuplicate = (0 != (Ar.GetPortFlags() & PPF_Duplicate)); const bool bSavingLoading = (Ar.IsSaving() || Ar.IsLoading()); const bool bUseDefaults = !bDuplicate && bSavingLoading && !Ar.IsCooking() && !Ar.WantBinaryPropertySerialization(); if (bUseDefaults) { const bool bSameStruct = DefaultInstancedStructContainer && DefaultInstancedStructContainer->IsValidIndex(Index) && DefaultInstancedStructContainer->GetItem(Index).ScriptStruct == Item.ScriptStruct; if (bSameStruct) { // Use the parent Defaults const void* DefaultMemory = DefaultInstancedStructContainer->Memory + DefaultInstancedStructContainer->GetItem(Index).Offset; if (Ar.IsLoading()) { ConstCast(Item.ScriptStruct)->CopyScriptStruct(Self->Memory + Item.Offset, DefaultMemory); } ConstCast(Item.ScriptStruct)->SerializeItem(Ar, Self->Memory + Item.Offset, DefaultMemory); } else { // Create a temporary struct on the stack. The struct has default values. const int32 MinAlignment = Item.ScriptStruct->GetMinAlignment(); const int32 RequiredSize = Item.ScriptStruct->GetStructureSize(); TArray<uint8, TInlineAllocator<64>> TmpMemoryBuffer; TmpMemoryBuffer.SetNumUninitialized(FMath::Max(1, RequiredSize) + FMath::Max(0, MinAlignment - (int32)MIN_ALIGNMENT)); void* TempMemory = Align(TmpMemoryBuffer.GetData(), MinAlignment); ConstCast(Item.ScriptStruct)->InitializeStruct(TempMemory); ConstCast(Item.ScriptStruct)->SerializeItem(Ar, Self->Memory + Item.Offset, TempMemory); ConstCast(Item.ScriptStruct)->DestroyStruct(TempMemory); } } else { // Serialize without defaults ConstCast(Item.ScriptStruct)->SerializeItem(Ar, Self->Memory + Item.Offset, nullptr); } };
548 Если (NumItemsSerialized > 0)
550   Если (Ar.IsCountingMemory() || Ar.IsModifyingWeakAndStrongReferences() || Ar.IsObjectReferenceCollector())
553     Цикл — for (int32 Index = 0; Index < NumItems; Index++)
555       Объявляет — const FItem& Item = GetItem(Index);
556       Операция — Ar << ConstCast(Item.ScriptStruct)
560     Цикл — for (int32 Index = 0; Index < NumItemsSerialized; Index++)
562       Объявляет — const FItem& Item = GetItem(Index);
563       Если (Item.ScriptStruct != nullptr)
565         Вызывает SerializeWithDefaults(Item, Index)
569   Иначе
569     Если (Ar.IsLoading())
571       Ветка препроцессора — #if WITH_EDITOR
572         Объявляет — const UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance();
576       Объявляет — TArray<FConstStructView> Views;
577       Вызывает Views.Reserve(NumItemsSerialized)
578       Цикл — for (int32 Index = 0; Index < NumItemsSerialized; Index++)
580         Объявляет — UScriptStruct* SerializedScriptStruct = nullptr;
581         Операция — Ar << SerializedScriptStruct
582         Если (SerializedScriptStruct)
584           Ветка препроцессора — #if WITH_EDITOR
587             Если (Reinstancer && Reinstancer->IsSerializingForReinstantiation())
589               Если (const UScriptStruct* CompiledStruct = Reinstancer->GetCompiledReinstantingStruct(SerializedScriptStruct))
591                 Записывает в SerializedScriptStruct значение const_cast<UScriptStruct*>(CompiledStruct)
595           Вызывает Ar.Preload(SerializedScriptStruct)
597         Вызывает Views.Add(FConstStructView(SerializedScriptStruct, nullptr))
601       Вызывает Empty()
602       Вызывает InsertAt(0, Views)
604       Вызывает check(NumItems == NumItemsSerialized)
607       Цикл — for (int32 Index = 0; Index < NumItemsSerialized; Index++)
609         Объявляет — const FItem& Item = GetItem(Index);
612         Объявляет — int32 SerialSize = 0;
613         Операция — Ar << SerialSize
616         Если (Item.ScriptStruct == nullptr && SerialSize > 0)
622           Вызывает UE_LOGF(LogCore, Warning, "Unable to find serialized UScriptStruct -> Advance %u bytes in the archive and reset to empty FInstancedStructContainer. LinkerRoot:%ls", SerialSize, Ar.GetLinker() ? *GetPathNameSafe(Ar.GetLinker()->LinkerRoot) : TEXT("NoLinker"))
623           Вызывает Ar.Seek(Ar.Tell() + SerialSize)
625         Иначе
625           Если (Item.ScriptStruct != nullptr)
627             Вызывает SerializeWithDefaults(Item, Index)
631     Иначе
639       Цикл — for (int32 Index = 0; Index < NumItems; Index++)
641         Объявляет — const FItem& Item = GetItem(Index);
642         Операция — Ar << ConstCast(Item.ScriptStruct)
646       Цикл — for (int32 Index = 0; Index < NumItemsSerialized; Index++)
648         Объявляет — const FItem& Item = GetItem(Index);
651         Объявляет — const int64 SizeOffset = Ar.Tell();
652         Объявляет — int32 SerialSize = 0;
653         Если (SizeOffset != INDEX_NONE)
655           Операция — Ar << SerialSize
659         Объявляет — const int64 InitialOffset = Ar.Tell();
660         Если (Item.ScriptStruct != nullptr)
662           Вызывает SerializeWithDefaults(Item, Index)
665         Если (SizeOffset != INDEX_NONE)
667           Объявляет — const int64 FinalOffset = Ar.Tell();
670           Вызывает Ar.Seek(SizeOffset)
671           Записывает в SerialSize значение static_cast<int32>(FinalOffset - InitialOffset)
672           Операция — Ar << SerialSize
673           Вызывает Ar.Seek(FinalOffset)
679 Возвращает true
```

<a id="sym-1241703"></a>

## FInstancedStructContainer::Serialize::__anone6b6f15d0102

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 503 · function

```
FInstancedStructContainer::Serialize::__anone6b6f15d0102(const FItem& Item, int32 Index)
```

Лямбда AST · строки 503–546

```
502 Захват лямбды — [Self = this, &Ar, DefaultInstancedStructContainer]
504 Объявляет — const bool bDuplicate = (0 != (Ar.GetPortFlags() & PPF_Duplicate));
505 Объявляет — const bool bSavingLoading = (Ar.IsSaving() || Ar.IsLoading());
506 Объявляет — const bool bUseDefaults = !bDuplicate && bSavingLoading && !Ar.IsCooking() && !Ar.WantBinaryPropertySerialization();
511 Если (bUseDefaults)
513   Объявляет — const bool bSameStruct = DefaultInstancedStructContainer && DefaultInstancedStructContainer->IsValidIndex(Index) && DefaultInstancedStructContainer->GetItem(Index).ScriptStruct == Item.ScriptStruct;
516   Если (bSameStruct)
519     Объявляет — const void* DefaultMemory = DefaultInstancedStructContainer->Memory + DefaultInstancedStructContainer->GetItem(Index).Offset;
521     Если (Ar.IsLoading())
523       Вызывает ConstCast(Item.ScriptStruct)->CopyScriptStruct(Self->Memory + Item.Offset, DefaultMemory)
526     Вызывает ConstCast(Item.ScriptStruct)->SerializeItem(Ar, Self->Memory + Item.Offset, DefaultMemory)
528   Иначе
531     Объявляет — const int32 MinAlignment = Item.ScriptStruct->GetMinAlignment();
532     Объявляет — const int32 RequiredSize = Item.ScriptStruct->GetStructureSize();
533     Объявляет — TArray<uint8, TInlineAllocator<64>> TmpMemoryBuffer;
534     Вызывает TmpMemoryBuffer.SetNumUninitialized(FMath::Max(1, RequiredSize) + FMath::Max(0, MinAlignment - (int32)MIN_ALIGNMENT))
535     Объявляет — void* TempMemory = Align(TmpMemoryBuffer.GetData(), MinAlignment);
536     Вызывает ConstCast(Item.ScriptStruct)->InitializeStruct(TempMemory)
537     Вызывает ConstCast(Item.ScriptStruct)->SerializeItem(Ar, Self->Memory + Item.Offset, TempMemory)
538     Вызывает ConstCast(Item.ScriptStruct)->DestroyStruct(TempMemory)
541 Иначе
544   Вызывает ConstCast(Item.ScriptStruct)->SerializeItem(Ar, Self->Memory + Item.Offset, nullptr)
```

<a id="sym-1241704"></a>

## FInstancedStructContainer::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 682 · function

```
void FInstancedStructContainer::GetPreloadDependencies(TArray<UObject * > & OutDeps) const
```

AST · строки 682–710

```
684 Цикл — for (int32 Index = 0; Index < NumItems; Index++)
686   Объявляет — FItem& Item = GetItem(Index);
687   Если (Item.ScriptStruct)
689     Вызывает OutDeps.Add(ConstCast(Item.ScriptStruct))
692     Если (UScriptStruct::ICppStructOps* CppStructOps = Item.ScriptStruct->GetCppStructOps())
694       Вызывает CppStructOps->GetPreloadDependencies(Memory + Item.Offset, OutDeps)
699     Цикл — for (TPropertyValueIterator<FStructProperty> It(Item.ScriptStruct, Memory + Item.Offset); It; ++It)
701       Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
702       Если (UScriptStruct::ICppStructOps* CppStructOps = StructType->GetCppStructOps())
704         Объявляет — void* StructDataPtr = const_cast<void*>(It.Value());
705         Вызывает CppStructOps->GetPreloadDependencies(StructDataPtr, OutDeps)
```

<a id="sym-1241705"></a>

## FInstancedStructContainer::ExportTextItem

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 712 · function

```
bool FInstancedStructContainer::ExportTextItem(FString & ValueStr,FInstancedStructContainer const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 712–749

```
715 Обновляет ValueStr операцией += с TEXT('(')
716 Цикл — for (int32 Index = 0; Index < NumItems; ++Index)
718   Если (Index > 0)
720     Обновляет ValueStr операцией += с TEXT(',')
723   Объявляет — FItem& Item = GetItem(Index);
726   Если (Item.ScriptStruct)
728     Обновляет ValueStr операцией += с Item.ScriptStruct->GetPathName()
730     Вызывает Item.ScriptStruct->ExportText( ValueStr, Memory + Item.Offset, DefaultValue.IsValidIndex(Index) && Item.ScriptStruct == DefaultValue.GetItem(Index).ScriptStruct ? DefaultValue.Memory + DefaultValue.GetItem(Index).Offset : nullptr, Parent, PortFlags, ExportRootScope )
741   Иначе
743     Обновляет ValueStr операцией += с TEXT("None")
747 Обновляет ValueStr операцией += с TEXT(')')
748 Возвращает true
```

<a id="sym-1241706"></a>

## FInstancedStructContainer::ImportTextItem

Source/Runtime/CoreUObject/Private/StructUtils/InstancedStructContainer.cpp, строка 751 · function

```
bool FInstancedStructContainer::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST · строки 751–798

```
756 Объявляет — TArray<FInstancedStruct, TInlineAllocator<64>> RawStructs;
758 Если (*Buffer != TEXT('('))
760   Вызывает ErrorText->Logf( ELogVerbosity::Warning, TEXT("FInstancedStructContainer: Missing opening \'(\' while importing property values.") )
765   Возвращает false
767 Операция — Buffer++
769 Объявляет — bool bFirst = true;
770 Цикл с условием — while (*Buffer != TEXT(')'))
772   Если (!bFirst)
774     Если (*Buffer == TEXT(','))
776       Операция — Buffer++
778     Иначе
780       Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("FInstancedStructContainer: Missing \',\' after item."))
781       Возвращает false
786   Объявляет — FInstancedStruct& InstancedStruct = RawStructs.AddDefaulted_GetRef();
787   Объявляет — const bool bSuccess = InstancedStruct.ImportTextItem(Buffer, PortFlags, Parent, ErrorText, InSerializingArchive);
788   Если (!bSuccess)
790     Возвращает false
793   Записывает в bFirst значение false
796 Записывает в *this значение RawStructs
797 Возвращает true
```

<a id="sym-1241707"></a>

## UE::StructUtils::Private::CanCastTo

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 64 · function

```
bool UE::StructUtils::Private::CanCastTo(const UStruct * From,const UStruct * To)
```

AST · строки 64–67

```
66 Возвращает From != nullptr && To != nullptr && From->IsChildOf(To)
```

<a id="sym-1241708"></a>

## UE::StructUtils::Private::IsTypeHashable

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 69 · function

```
bool UE::StructUtils::Private::IsTypeHashable(const EPropertyBagPropertyType InType,const UObject * InTypeObject)
```

AST · строки 69–89

```
71 Выбор ветви — switch (InType)
73   Ветка EPropertyBagPropertyType::Bool
74   Ветка EPropertyBagPropertyType::Text
75     Возвращает false
76   Ветка EPropertyBagPropertyType::Struct
78     Объявляет — const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(InTypeObject);
79     Если (!ScriptStruct)
81       Возвращает false
84     Возвращает ScriptStruct->GetCppStructOps() && ScriptStruct->GetCppStructOps()->HasGetTypeHash()
86   Ветка default
87     Возвращает true
```

<a id="sym-1241709"></a>

## UE::StructUtils::Private::IsNumericIntegralType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 91 · function

```
bool UE::StructUtils::Private::IsNumericIntegralType(const EPropertyBagPropertyType ValueType)
```

AST · строки 91–105

```
93 Выбор ветви — switch (ValueType)
95   Ветка EPropertyBagPropertyType::Int8
95     Возвращает true
96   Ветка EPropertyBagPropertyType::Byte
96     Возвращает true
97   Ветка EPropertyBagPropertyType::Int16
97     Возвращает true
98   Ветка EPropertyBagPropertyType::UInt16
98     Возвращает true
99   Ветка EPropertyBagPropertyType::Int32
99     Возвращает true
100   Ветка EPropertyBagPropertyType::UInt32
100     Возвращает true
101   Ветка EPropertyBagPropertyType::Int64
101     Возвращает true
102   Ветка EPropertyBagPropertyType::UInt64
102     Возвращает true
103   Ветка default
103     Возвращает false
```

<a id="sym-1241710"></a>

## UE::StructUtils::Private::GetContainerTypesFromProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 107 · function

```
FPropertyBagContainerTypes UE::StructUtils::Private::GetContainerTypesFromProperty(const FProperty * InSourceProperty)
```

AST · строки 107–154

```
109 Объявляет — FPropertyBagContainerTypes ContainerTypes;
111 Цикл с условием — while (InSourceProperty)
113   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InSourceProperty))
115     Если (ContainerTypes.Add(EPropertyBagContainerType::Array))
117       Записывает в InSourceProperty значение ArrayProperty->Inner
118       Переходит к следующей итерации — continue;
120     Иначе
122       Вызывает ContainerTypes.Reset()
125   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InSourceProperty))
127     Если (ContainerTypes.Add(EPropertyBagContainerType::Set))
129       Записывает в InSourceProperty значение SetProperty->ElementProp
130       Переходит к следующей итерации — continue;
132     Иначе
134       Вызывает ContainerTypes.Reset()
137   Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InSourceProperty))
139     Если (ContainerTypes.Add(EPropertyBagContainerType::Map))
141       Записывает в InSourceProperty значение MapProperty->ValueProp
142       Переходит к следующей итерации — continue;
144     Иначе
146       Вызывает ContainerTypes.Reset()
150   Записывает в InSourceProperty значение nullptr
153 Возвращает ContainerTypes
```

<a id="sym-1241711"></a>

## UE::StructUtils::Private::GetValueTypeFromProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 156 · function

```
EPropertyBagPropertyType UE::StructUtils::Private::GetValueTypeFromProperty(const FProperty * InSourceProperty)
```

AST · строки 156–262

```
158 Если (CastField<FBoolProperty>(InSourceProperty))
160   Возвращает EPropertyBagPropertyType::Bool
162 Если (CastField<FNumericProperty>(InSourceProperty))
164   Если (const FInt8Property* Int8Property = CastField<FInt8Property>(InSourceProperty))
166     Возвращает EPropertyBagPropertyType::Int8
168   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InSourceProperty))
170     Возвращает ByteProperty->IsEnum() ? EPropertyBagPropertyType::Enum : EPropertyBagPropertyType::Byte
172   Если (CastField<FInt16Property>(InSourceProperty))
174     Возвращает EPropertyBagPropertyType::Int16
176   Если (CastField<FUInt16Property>(InSourceProperty))
178     Возвращает EPropertyBagPropertyType::UInt16
180   Если (CastField<FIntProperty>(InSourceProperty))
182     Возвращает EPropertyBagPropertyType::Int32
184   Если (CastField<FUInt32Property>(InSourceProperty))
186     Возвращает EPropertyBagPropertyType::UInt32
188   Если (CastField<FInt64Property>(InSourceProperty))
190     Возвращает EPropertyBagPropertyType::Int64
192   Если (CastField<FUInt64Property>(InSourceProperty))
194     Возвращает EPropertyBagPropertyType::UInt64
196   Если (CastField<FFloatProperty>(InSourceProperty))
198     Возвращает EPropertyBagPropertyType::Float
200   Если (CastField<FDoubleProperty>(InSourceProperty))
202     Возвращает EPropertyBagPropertyType::Double
204   Возвращает EPropertyBagPropertyType::None
206 Если (CastField<FNameProperty>(InSourceProperty))
208   Возвращает EPropertyBagPropertyType::Name
210 Если (CastField<FStrProperty>(InSourceProperty))
212   Возвращает EPropertyBagPropertyType::String
214 Если (CastField<FTextProperty>(InSourceProperty))
216   Возвращает EPropertyBagPropertyType::Text
218 Если (CastField<FEnumProperty>(InSourceProperty))
220   Возвращает EPropertyBagPropertyType::Enum
222 Если (CastField<FStructProperty>(InSourceProperty))
224   Возвращает EPropertyBagPropertyType::Struct
226 Если (CastField<FObjectProperty>(InSourceProperty))
228   Если (CastField<FClassProperty>(InSourceProperty))
230     Возвращает EPropertyBagPropertyType::Class
233   Возвращает EPropertyBagPropertyType::Object
235 Если (CastField<FSoftObjectProperty>(InSourceProperty))
237   Если (CastField<FSoftClassProperty>(InSourceProperty))
239     Возвращает EPropertyBagPropertyType::SoftClass
242   Возвращает EPropertyBagPropertyType::SoftObject
246 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InSourceProperty))
248   Возвращает GetValueTypeFromProperty(ArrayProperty->Inner)
251 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InSourceProperty))
253   Возвращает GetValueTypeFromProperty(SetProperty->ElementProp)
256 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InSourceProperty))
258   Возвращает GetValueTypeFromProperty(MapProperty->ValueProp)
261 Возвращает EPropertyBagPropertyType::None
```

<a id="sym-1241712"></a>

## UE::StructUtils::Private::GetValueTypeObjectFromProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 264 · function

```
const UObject * UE::StructUtils::Private::GetValueTypeObjectFromProperty(const FProperty * InSourceProperty)
```

AST · строки 264–317

```
266 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InSourceProperty))
268   Если (ByteProperty->IsEnum())
270     Возвращает ByteProperty->Enum
273 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(InSourceProperty))
275   Возвращает EnumProp->GetEnum()
277 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InSourceProperty))
279   Возвращает StructProperty->Struct
281 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InSourceProperty))
283   Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InSourceProperty))
285     Возвращает ClassProperty->MetaClass
288   Возвращает ObjectProperty->PropertyClass
290 Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InSourceProperty))
292   Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InSourceProperty))
294     Возвращает SoftClassProperty->MetaClass
297   Возвращает SoftObjectProperty->PropertyClass
301 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InSourceProperty))
303   Возвращает GetValueTypeObjectFromProperty(ArrayProperty->Inner)
306 Если (const FSetProperty* SetProperty = CastField<FSetProperty>(InSourceProperty))
308   Возвращает GetValueTypeObjectFromProperty(SetProperty->ElementProp)
311 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InSourceProperty))
313   Возвращает GetValueTypeObjectFromProperty(MapProperty->ValueProp)
316 Возвращает nullptr
```

<a id="sym-1241713"></a>

## UE::StructUtils::Private::GetKeyTypeFromProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 319 · function

```
EPropertyBagPropertyType UE::StructUtils::Private::GetKeyTypeFromProperty(const FProperty * InSourceProperty)
```

AST · строки 319–327

```
321 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InSourceProperty))
323   Возвращает GetValueTypeFromProperty(MapProperty->KeyProp)
326 Возвращает EPropertyBagPropertyType::None
```

<a id="sym-1241714"></a>

## UE::StructUtils::Private::GetKeyTypeObjectFromProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 329 · function

```
const UObject * UE::StructUtils::Private::GetKeyTypeObjectFromProperty(const FProperty * InSourceProperty)
```

AST · строки 329–337

```
331 Если (const FMapProperty* MapProperty = CastField<FMapProperty>(InSourceProperty))
333   Возвращает GetValueTypeObjectFromProperty(MapProperty->KeyProp)
336 Возвращает nullptr
```

<a id="sym-1241715"></a>

## UE::StructUtils::Private::EnumUnderlyingTypeToPropertyBagPropertyType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 339 · function

```
EPropertyBagPropertyType UE::StructUtils::Private::EnumUnderlyingTypeToPropertyBagPropertyType(const UEnum::EUnderlyingType UnderlyingType)
```

AST · строки 339–353

```
341 Выбор ветви — switch (UnderlyingType)
343   Ветка UEnum::EUnderlyingType::uint8
343     Возвращает EPropertyBagPropertyType::Byte
344   Ветка UEnum::EUnderlyingType::int8
344     Возвращает EPropertyBagPropertyType::Int8
345   Ветка UEnum::EUnderlyingType::uint16
345     Возвращает EPropertyBagPropertyType::UInt16
346   Ветка UEnum::EUnderlyingType::int16
346     Возвращает EPropertyBagPropertyType::Int16
347   Ветка UEnum::EUnderlyingType::uint32
347     Возвращает EPropertyBagPropertyType::UInt32
348   Ветка UEnum::EUnderlyingType::int32
348     Возвращает EPropertyBagPropertyType::Int32
349   Ветка UEnum::EUnderlyingType::uint64
349     Возвращает EPropertyBagPropertyType::UInt64
350   Ветка UEnum::EUnderlyingType::int64
350     Возвращает EPropertyBagPropertyType::Int64
352 Возвращает EPropertyBagPropertyType::None
```

<a id="sym-1241716"></a>

## UE::StructUtils::Private::CreateIntegerPropertyFromDesc

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 355 · function

```
FNumericProperty * UE::StructUtils::Private::CreateIntegerPropertyFromDesc(const EPropertyBagPropertyType ValueType,const FFieldVariant PropertyScope,const FName PropertyName)
```

AST · строки 355–391

```
357 Объявляет — FNumericProperty* Prop = nullptr;
358 Выбор ветви — switch (ValueType)
360   Ветка EPropertyBagPropertyType::Int8
361     Записывает в Prop значение new FInt8Property(PropertyScope, PropertyName)
362     Выходит из ближайшего цикла или switch — break;
363   Ветка EPropertyBagPropertyType::Byte
364     Записывает в Prop значение new FByteProperty(PropertyScope, PropertyName)
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EPropertyBagPropertyType::Int16
367     Записывает в Prop значение new FInt16Property(PropertyScope, PropertyName)
368     Выходит из ближайшего цикла или switch — break;
369   Ветка EPropertyBagPropertyType::UInt16
370     Записывает в Prop значение new FUInt16Property(PropertyScope, PropertyName)
371     Выходит из ближайшего цикла или switch — break;
372   Ветка EPropertyBagPropertyType::Int32
373     Записывает в Prop значение new FIntProperty(PropertyScope, PropertyName)
374     Выходит из ближайшего цикла или switch — break;
375   Ветка EPropertyBagPropertyType::UInt32
376     Записывает в Prop значение new FUInt32Property(PropertyScope, PropertyName)
377     Выходит из ближайшего цикла или switch — break;
378   Ветка EPropertyBagPropertyType::Int64
379     Записывает в Prop значение new FInt64Property(PropertyScope, PropertyName)
380     Выходит из ближайшего цикла или switch — break;
381   Ветка EPropertyBagPropertyType::UInt64
382     Записывает в Prop значение new FUInt64Property(PropertyScope, PropertyName)
383     Выходит из ближайшего цикла или switch — break;
386 Если (Prop != nullptr)
388   Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
390 Возвращает Prop
```

<a id="sym-1241717"></a>

## UE::StructUtils::Private::CreatePropertyFromDesc

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 393 · function

```
FProperty * UE::StructUtils::Private::CreatePropertyFromDesc(const FPropertyBagPropertyDesc & Desc,const FFieldVariant PropertyScope)
```

AST · строки 393–609

```
396 Если (Desc.ContainerTypes.Num() > 0)
398   Объявляет — FProperty* Prop = nullptr;
401   Объявляет — FFieldVariant PropertyOwner = PropertyScope;
402   Объявляет — FProperty** ValuePropertyPtr = &Prop;
405   Перебор — for (EPropertyBagContainerType BagContainerType : Desc.ContainerTypes)
407     Выбор ветви — switch(BagContainerType)
409       Ветка EPropertyBagContainerType::Array
412         Объявляет — FArrayProperty* ArrayProperty = new FArrayProperty(PropertyOwner, Desc.Name);
413         Записывает в *ValuePropertyPtr значение ArrayProperty
414         Записывает в ValuePropertyPtr значение &ArrayProperty->Inner
415         Записывает в PropertyOwner значение ArrayProperty
416         Выходит из ближайшего цикла или switch — break;
418       Ветка EPropertyBagContainerType::Set
421         Объявляет — FSetProperty* SetProperty = new FSetProperty(PropertyOwner, Desc.Name);
422         Записывает в *ValuePropertyPtr значение SetProperty
423         Записывает в ValuePropertyPtr значение &SetProperty->ElementProp
424         Записывает в PropertyOwner значение SetProperty
425         Выходит из ближайшего цикла или switch — break;
427       Ветка EPropertyBagContainerType::Map
430         Объявляет — FMapProperty* MapProperty = new FMapProperty(PropertyOwner, Desc.Name);
431         Записывает в *ValuePropertyPtr значение MapProperty
432         Записывает в ValuePropertyPtr значение &MapProperty->ValueProp
433         Записывает в PropertyOwner значение MapProperty
436         Объявляет — FPropertyBagPropertyDesc KeyDesc;
437         Записывает в KeyDesc.ValueType значение Desc.KeyType
438         Записывает в KeyDesc.ValueTypeObject значение Desc.KeyTypeObject
439         Записывает в KeyDesc.Name значение Desc.Name
440         Записывает в MapProperty->KeyProp значение CreatePropertyFromDesc(KeyDesc, PropertyOwner)
441         Выходит из ближайшего цикла или switch — break;
443       Ветка default
444         Вызывает ensureMsgf(false, TEXT("Unsupported container type %s"), *UEnum::GetValueAsString(BagContainerType))
445         Выходит из ближайшего цикла или switch — break;
450   Объявляет — FPropertyBagPropertyDesc InnerDesc = Desc;
451   Вызывает InnerDesc.ContainerTypes.Reset()
452   Записывает в *ValuePropertyPtr значение CreatePropertyFromDesc(InnerDesc, PropertyOwner)
454   Возвращает Prop
457 Выбор ветви — switch (Desc.ValueType)
459   Ветка EPropertyBagPropertyType::Bool
461     Объявляет — FBoolProperty* Prop = new FBoolProperty(PropertyScope, Desc.Name);
462     Вызывает Prop->SetBoolSize(sizeof(bool), true)
463     Возвращает Prop
465   Ветка EPropertyBagPropertyType::Int8
466   Ветка EPropertyBagPropertyType::Byte
467   Ветка EPropertyBagPropertyType::Int16
468   Ветка EPropertyBagPropertyType::UInt16
469   Ветка EPropertyBagPropertyType::Int32
470   Ветка EPropertyBagPropertyType::UInt32
471   Ветка EPropertyBagPropertyType::Int64
472   Ветка EPropertyBagPropertyType::UInt64
473     Возвращает CreateIntegerPropertyFromDesc(Desc.ValueType, PropertyScope, Desc.Name)
474   Ветка EPropertyBagPropertyType::Float
476     Объявляет — FFloatProperty* Prop = new FFloatProperty(PropertyScope, Desc.Name);
477     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
478     Возвращает Prop
480   Ветка EPropertyBagPropertyType::Double
482     Объявляет — FDoubleProperty* Prop = new FDoubleProperty(PropertyScope, Desc.Name);
483     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
484     Возвращает Prop
486   Ветка EPropertyBagPropertyType::Name
488     Объявляет — FNameProperty* Prop = new FNameProperty(PropertyScope, Desc.Name);
489     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
490     Возвращает Prop
492   Ветка EPropertyBagPropertyType::String
494     Объявляет — FStrProperty* Prop = new FStrProperty(PropertyScope, Desc.Name);
495     Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
496     Возвращает Prop
498   Ветка EPropertyBagPropertyType::Text
500     Объявляет — FTextProperty* Prop = new FTextProperty(PropertyScope, Desc.Name);
501     Возвращает Prop
503   Ветка EPropertyBagPropertyType::Enum
504     Если (const UEnum* Enum = Cast<UEnum>(Desc.ValueTypeObject))
507       Если (Enum->GetCppForm() == UEnum::ECppForm::EnumClass)
509         Объявляет — const EPropertyBagPropertyType UnderlyingType = EnumUnderlyingTypeToPropertyBagPropertyType(Enum->GetUnderlyingType());
510         Если (IsNumericIntegralType(UnderlyingType))
512           Объявляет — FEnumProperty* Prop = new FEnumProperty(PropertyScope, Desc.Name);
513           Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
514           Вызывает Prop->SetEnum(const_cast<UEnum*>(Enum))
515           Объявляет — static FName NAME_UnderlyingType = "UnderlyingType";
516           Объявляет — FNumericProperty* UnderlyingProp = CreateIntegerPropertyFromDesc(UnderlyingType, Prop, NAME_UnderlyingType);
517           Вызывает checkf(UnderlyingProp, TEXT("The type was checked in IsNumericIntegralType."))
518           Вызывает Prop->AddCppProperty(UnderlyingProp)
519           Возвращает Prop
522       Иначе
524         Объявляет — FByteProperty* Prop = new FByteProperty(PropertyScope, Desc.Name);
525         Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
526         Записывает в Prop->Enum значение const_cast<UEnum*>(Enum)
527         Возвращает Prop
530     Выходит из ближайшего цикла или switch — break;
531   Ветка EPropertyBagPropertyType::Struct
532     Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Desc.ValueTypeObject))
534       Объявляет — FStructProperty* Prop = new FStructProperty(PropertyScope, Desc.Name);
535       Записывает в Prop->Struct значение const_cast<UScriptStruct*>(ScriptStruct)
537       Если (ScriptStruct->GetCppStructOps() && ScriptStruct->GetCppStructOps()->HasGetTypeHash())
539         Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
542       Если (ScriptStruct->StructFlags & STRUCT_HasInstancedReference)
544         Вызывает Prop->SetPropertyFlags(CPF_ContainsInstancedReference)
547       Возвращает Prop
549     Выходит из ближайшего цикла или switch — break;
550   Ветка EPropertyBagPropertyType::Class
551     Если (const UClass* Class = Cast<UClass>(Desc.ValueTypeObject))
553       Объявляет — FClassProperty* Prop = new FClassProperty(PropertyScope, Desc.Name);
554       Ветка препроцессора — #if WITH_EDITORONLY_DATA
555         Вызывает Prop->SetMetaClass(Desc.MetaClass ? Desc.MetaClass.Get() : const_cast<UClass*>(Class))
556         Ветка препроцессора — #else
557           Вызывает Prop->SetMetaClass(const_cast<UClass*>(Class))
559       Записывает в Prop->PropertyClass значение UClass::StaticClass()
560       Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
561       Возвращает Prop
563     Выходит из ближайшего цикла или switch — break;
564   Ветка EPropertyBagPropertyType::SoftClass
565     Если (const UClass* Class = Cast<UClass>(Desc.ValueTypeObject))
567       Объявляет — FSoftClassProperty* Prop = new FSoftClassProperty(PropertyScope, Desc.Name);
568       Ветка препроцессора — #if WITH_EDITORONLY_DATA
569         Вызывает Prop->SetMetaClass(Desc.MetaClass ? Desc.MetaClass.Get() : const_cast<UClass*>(Class))
570         Ветка препроцессора — #else
571           Вызывает Prop->SetMetaClass(const_cast<UClass*>(Class))
573       Записывает в Prop->PropertyClass значение UClass::StaticClass()
574       Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
575       Возвращает Prop
577     Выходит из ближайшего цикла или switch — break;
578   Ветка EPropertyBagPropertyType::Object
579     Если (const UClass* Class = Cast<UClass>(Desc.ValueTypeObject))
581       Объявляет — FObjectProperty* Prop = new FObjectProperty(PropertyScope, Desc.Name);
582       Если (Class->HasAnyClassFlags(CLASS_DefaultToInstanced))
584         Вызывает Prop->SetPropertyFlags(CPF_InstancedReference)
586       Вызывает Prop->SetPropertyClass(const_cast<UClass*>(Class))
587       Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash | CPF_TObjectPtr)
588       Возвращает Prop
590     Выходит из ближайшего цикла или switch — break;
591   Ветка EPropertyBagPropertyType::SoftObject
592     Если (const UClass* Class = Cast<UClass>(Desc.ValueTypeObject))
594       Объявляет — FSoftObjectProperty* Prop = new FSoftObjectProperty(PropertyScope, Desc.Name);
595       Если (Class->HasAnyClassFlags(CLASS_DefaultToInstanced))
597         Вызывает Prop->SetPropertyFlags(CPF_InstancedReference)
599       Вызывает Prop->SetPropertyClass(const_cast<UClass*>(Class))
600       Вызывает Prop->SetPropertyFlags(CPF_HasGetValueTypeHash)
601       Возвращает Prop
603     Выходит из ближайшего цикла или switch — break;
604   Ветка default
605     Вызывает ensureMsgf(false, TEXT("Unhandled type %s"), *UEnum::GetValueAsString(Desc.ValueType))
608 Возвращает nullptr
```

<a id="sym-1241718"></a>

## UE::StructUtils::Private::GetPropertyAsInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 617 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyAsInt64(const FPropertyBagPropertyDesc * Desc,const void * Address,int64 & OutValue)
```

AST · строки 617–639

```
619 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
621   Возвращает EPropertyBagResult::PropertyNotFound
623 Если (Address == nullptr)
625   Возвращает EPropertyBagResult::OutOfBounds
627 Если (Desc->ContainerTypes.Num() > 0)
629   Возвращает EPropertyBagResult::TypeMismatch
632 Объявляет — TValueOrError<int64, void> Result = UE::StructUtils::GetPropertyValueAsInt64(Desc->CachedProperty, Address);
633 Если (Result.HasValue())
635   Записывает в OutValue значение Result.GetValue()
636   Возвращает EPropertyBagResult::Success
638 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1241719"></a>

## UE::StructUtils::Private::GetPropertyAsUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 641 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyAsUInt64(const FPropertyBagPropertyDesc * Desc,const void * Address,uint64 & OutValue)
```

AST · строки 641–663

```
643 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
645   Возвращает EPropertyBagResult::PropertyNotFound
647 Если (Address == nullptr)
649   Возвращает EPropertyBagResult::OutOfBounds
651 Если (Desc->ContainerTypes.Num() > 0)
653   Возвращает EPropertyBagResult::TypeMismatch
656 Объявляет — TValueOrError<uint64, void> Result = UE::StructUtils::GetPropertyValueAsUInt64(Desc->CachedProperty, Address);
657 Если (Result.HasValue())
659   Записывает в OutValue значение Result.GetValue()
660   Возвращает EPropertyBagResult::Success
662 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1241720"></a>

## UE::StructUtils::Private::GetPropertyAsDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 665 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyAsDouble(const FPropertyBagPropertyDesc * Desc,const void * Address,double & OutValue)
```

AST · строки 665–687

```
667 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
669   Возвращает EPropertyBagResult::PropertyNotFound
671 Если (Address == nullptr)
673   Возвращает EPropertyBagResult::OutOfBounds
675 Если (Desc->ContainerTypes.Num() > 0)
677   Возвращает EPropertyBagResult::TypeMismatch
680 Объявляет — TValueOrError<double, void> Result = UE::StructUtils::GetPropertyValueAsDouble(Desc->CachedProperty, Address);
681 Если (Result.HasValue())
683   Записывает в OutValue значение Result.GetValue()
684   Возвращает EPropertyBagResult::Success
686 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1241721"></a>

## UE::StructUtils::Private::GetPropertyValue

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 691 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyValue(const FPropertyBagPropertyDesc * Desc,const void * Address,T & OutValue)
```

AST · строки 691–715

```
693 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
695   Возвращает EPropertyBagResult::PropertyNotFound
697 Если (Address == nullptr)
699   Возвращает EPropertyBagResult::OutOfBounds
701 Если (Desc->ContainerTypes.Num() > 0)
703   Возвращает EPropertyBagResult::TypeMismatch
706 Если (!Desc->CachedProperty->IsA<PropT>())
708   Возвращает EPropertyBagResult::TypeMismatch
711 Объявляет — const PropT* Property = CastFieldChecked<PropT>(Desc->CachedProperty);
712 Записывает в OutValue значение Property->GetPropertyValue(Address)
714 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241722"></a>

## UE::StructUtils::Private::GetPropertyValueAsEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 717 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyValueAsEnum(const FPropertyBagPropertyDesc * Desc,const UEnum * RequestedEnum,const void * Address,int64 & OutValue)
```

AST · строки 717–762

```
719 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
721   Возвращает EPropertyBagResult::PropertyNotFound
723 Если (Desc->ValueType != EPropertyBagPropertyType::Enum)
725   Возвращает EPropertyBagResult::TypeMismatch
727 Если (Address == nullptr)
729   Возвращает EPropertyBagResult::OutOfBounds
731 Если (Desc->ContainerTypes.Num() > 0)
733   Возвращает EPropertyBagResult::TypeMismatch
736 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Desc->CachedProperty))
738   Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
739   Вызывает check(UnderlyingProperty)
741   Если (RequestedEnum != EnumProperty->GetEnum())
743     Возвращает EPropertyBagResult::TypeMismatch
746   Записывает в OutValue значение UnderlyingProperty->GetSignedIntPropertyValue(Address)
748 Иначе
748   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Desc->CachedProperty))
750     Если (RequestedEnum != ByteProperty->Enum)
752       Возвращает EPropertyBagResult::TypeMismatch
754     Записывает в OutValue значение ByteProperty->GetPropertyValue(Address)
756   Иначе
758     Возвращает EPropertyBagResult::TypeMismatch
761 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241723"></a>

## UE::StructUtils::Private::GetPropertyValueAsStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 764 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyValueAsStruct(const FPropertyBagPropertyDesc * Desc,const UScriptStruct * RequestedStruct,const void * Address,FStructView & OutValue)
```

AST · строки 764–794

```
766 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
768   Возвращает EPropertyBagResult::PropertyNotFound
770 Если (Desc->ValueType != EPropertyBagPropertyType::Struct)
772   Возвращает EPropertyBagResult::TypeMismatch
774 Если (Address == nullptr)
776   Возвращает EPropertyBagResult::OutOfBounds
778 Если (Desc->ContainerTypes.Num() > 0)
780   Возвращает EPropertyBagResult::TypeMismatch
783 Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Desc->CachedProperty);
784 Вызывает check(StructProperty->Struct)
786 Если (RequestedStruct != nullptr && CanCastTo(StructProperty->Struct, RequestedStruct) == false)
788   Возвращает EPropertyBagResult::TypeMismatch
791 Записывает в OutValue значение FStructView(StructProperty->Struct, (uint8*)Address)
793 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241724"></a>

## UE::StructUtils::Private::GetPropertyValueAsObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 796 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyValueAsObject(const FPropertyBagPropertyDesc * Desc,const UClass * RequestedClass,const void * Address,UObject * & OutValue)
```

AST · строки 796–829

```
798 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
800   Возвращает EPropertyBagResult::PropertyNotFound
802 Если (Desc->ValueType != EPropertyBagPropertyType::Object && Desc->ValueType != EPropertyBagPropertyType::SoftObject && Desc->ValueType != EPropertyBagPropertyType::Class && Desc->ValueType != EPropertyBagPropertyType::SoftClass)
807   Возвращает EPropertyBagResult::TypeMismatch
809 Если (Address == nullptr)
811   Возвращает EPropertyBagResult::OutOfBounds
813 Если (Desc->ContainerTypes.Num() > 0)
815   Возвращает EPropertyBagResult::TypeMismatch
818 Объявляет — const FObjectPropertyBase* ObjectProperty = CastFieldChecked<FObjectPropertyBase>(Desc->CachedProperty);
819 Вызывает check(ObjectProperty->PropertyClass)
821 Если (RequestedClass != nullptr && CanCastTo(ObjectProperty->PropertyClass, RequestedClass) == false)
823   Возвращает EPropertyBagResult::TypeMismatch
826 Записывает в OutValue значение ObjectProperty->GetObjectPropertyValue(Address)
828 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241725"></a>

## UE::StructUtils::Private::GetPropertyValueAsSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 831 · function

```
EPropertyBagResult UE::StructUtils::Private::GetPropertyValueAsSoftPath(const FPropertyBagPropertyDesc * Desc,const void * Address,FSoftObjectPath & OutValue)
```

AST · строки 831–857

```
833 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
835   Возвращает EPropertyBagResult::PropertyNotFound
837 Если (Desc->ValueType != EPropertyBagPropertyType::SoftObject && Desc->ValueType != EPropertyBagPropertyType::SoftClass)
840   Возвращает EPropertyBagResult::TypeMismatch
842 Если (Address == nullptr)
844   Возвращает EPropertyBagResult::OutOfBounds
846 Если (Desc->ContainerTypes.Num() > 0)
848   Возвращает EPropertyBagResult::TypeMismatch
851 Объявляет — const FSoftObjectProperty* SoftObjectProperty = CastFieldChecked<FSoftObjectProperty>(Desc->CachedProperty);
852 Вызывает check(SoftObjectProperty->PropertyClass)
854 Записывает в OutValue значение SoftObjectProperty->GetPropertyValue(Address).ToSoftObjectPath()
856 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241726"></a>

## UE::StructUtils::Private::SetPropertyFromInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 863 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyFromInt64(const FPropertyBagPropertyDesc * Desc,void * Address,const int64 InValue)
```

AST · строки 863–880

```
865 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
867   Возвращает EPropertyBagResult::PropertyNotFound
869 Если (Address == nullptr)
871   Возвращает EPropertyBagResult::OutOfBounds
873 Если (Desc->ContainerTypes.Num() > 0)
875   Возвращает EPropertyBagResult::TypeMismatch
878 Объявляет — const bool bResult = UE::StructUtils::SetPropertyValueFromInt64(Desc->CachedProperty, Address, InValue);
879 Возвращает bResult ? EPropertyBagResult::Success : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241727"></a>

## UE::StructUtils::Private::SetPropertyFromUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 882 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyFromUInt64(const FPropertyBagPropertyDesc * Desc,void * Address,const uint64 InValue)
```

AST · строки 882–899

```
884 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
886   Возвращает EPropertyBagResult::PropertyNotFound
888 Если (Address == nullptr)
890   Возвращает EPropertyBagResult::OutOfBounds
892 Если (Desc->ContainerTypes.Num() > 0)
894   Возвращает EPropertyBagResult::TypeMismatch
897 Объявляет — const bool bResult = UE::StructUtils::SetPropertyValueFromUInt64(Desc->CachedProperty, Address, InValue);
898 Возвращает bResult ? EPropertyBagResult::Success : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241728"></a>

## UE::StructUtils::Private::SetPropertyFromDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 901 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyFromDouble(const FPropertyBagPropertyDesc * Desc,void * Address,const double InValue)
```

AST · строки 901–918

```
903 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
905   Возвращает EPropertyBagResult::PropertyNotFound
907 Если (Address == nullptr)
909   Возвращает EPropertyBagResult::OutOfBounds
911 Если (Desc->ContainerTypes.Num() > 0)
913   Возвращает EPropertyBagResult::TypeMismatch
916 Объявляет — const bool bResult = UE::StructUtils::SetPropertyValueFromDouble(Desc->CachedProperty, Address, InValue);
917 Возвращает bResult ? EPropertyBagResult::Success : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241729"></a>

## UE::StructUtils::Private::SetPropertyValue

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 922 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyValue(const FPropertyBagPropertyDesc * Desc,void * Address,const T & InValue)
```

AST · строки 922–946

```
924 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
926   Возвращает EPropertyBagResult::PropertyNotFound
928 Если (Address == nullptr)
930   Возвращает EPropertyBagResult::OutOfBounds
932 Если (Desc->ContainerTypes.Num() > 0)
934   Возвращает EPropertyBagResult::TypeMismatch
937 Если (!Desc->CachedProperty->IsA<PropT>())
939   Возвращает EPropertyBagResult::TypeMismatch
942 Объявляет — const PropT* Property = CastFieldChecked<PropT>(Desc->CachedProperty);
943 Вызывает Property->SetPropertyValue(Address, InValue)
945 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241730"></a>

## UE::StructUtils::Private::SetPropertyValueAsEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 948 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyValueAsEnum(const FPropertyBagPropertyDesc * Desc,void * Address,const int64 InValue,const UEnum * Enum)
```

AST · строки 948–994

```
950 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
952   Возвращает EPropertyBagResult::PropertyNotFound
954 Если (Desc->ValueType != EPropertyBagPropertyType::Enum)
956   Возвращает EPropertyBagResult::TypeMismatch
958 Если (Address == nullptr)
960   Возвращает EPropertyBagResult::OutOfBounds
962 Если (Desc->ContainerTypes.Num() > 0)
964   Возвращает EPropertyBagResult::TypeMismatch
967 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Desc->CachedProperty))
969   Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
970   Вызывает check(UnderlyingProperty)
972   Если (Enum != EnumProperty->GetEnum())
974     Возвращает EPropertyBagResult::TypeMismatch
977   Вызывает UnderlyingProperty->SetIntPropertyValue(Address, InValue)
979   Возвращает EPropertyBagResult::Success
981 Иначе
981   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(Desc->CachedProperty))
983     Если (Enum != ByteProperty->Enum)
985       Возвращает EPropertyBagResult::TypeMismatch
987     Вызывает ByteProperty->SetPropertyValue(Address, static_cast<uint8>(InValue))
988     Возвращает EPropertyBagResult::Success
990   Иначе
992     Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1241731"></a>

## UE::StructUtils::Private::SetPropertyValueAsStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 996 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyValueAsStruct(const FPropertyBagPropertyDesc * Desc,void * Address,const FConstStructView InValue)
```

AST · строки 996–1032

```
998 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
1000   Возвращает EPropertyBagResult::PropertyNotFound
1002 Если (Desc->ValueType != EPropertyBagPropertyType::Struct)
1004   Возвращает EPropertyBagResult::TypeMismatch
1006 Если (Address == nullptr)
1008   Возвращает EPropertyBagResult::OutOfBounds
1010 Если (Desc->ContainerTypes.Num() > 0)
1012   Возвращает EPropertyBagResult::TypeMismatch
1015 Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Desc->CachedProperty);
1016 Вызывает check(StructProperty->Struct)
1018 Если (InValue.IsValid())
1020   Если (InValue.GetScriptStruct() != StructProperty->Struct)
1022     Возвращает EPropertyBagResult::TypeMismatch
1024   Вызывает StructProperty->Struct->CopyScriptStruct(Address, InValue.GetMemory())
1026 Иначе
1028   Вызывает StructProperty->Struct->ClearScriptStruct(Address)
1031 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241732"></a>

## UE::StructUtils::Private::SetPropertyValueAsObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1034 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyValueAsObject(const FPropertyBagPropertyDesc * Desc,void * Address,UObject * InValue)
```

AST · строки 1034–1093

```
1036 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
1038   Возвращает EPropertyBagResult::PropertyNotFound
1040 Если (Desc->ValueType != EPropertyBagPropertyType::Object && Desc->ValueType != EPropertyBagPropertyType::SoftObject && Desc->ValueType != EPropertyBagPropertyType::Class && Desc->ValueType != EPropertyBagPropertyType::SoftClass)
1045   Возвращает EPropertyBagResult::TypeMismatch
1047 Если (Address == nullptr)
1049   Возвращает EPropertyBagResult::OutOfBounds
1051 Если (Desc->ContainerTypes.Num() > 0)
1053   Возвращает EPropertyBagResult::TypeMismatch
1056 Объявляет — const FObjectPropertyBase* ObjectProperty = CastFieldChecked<FObjectPropertyBase>(Desc->CachedProperty);
1057 Вызывает check(ObjectProperty->PropertyClass)
1058 Вызывает check(Desc->ValueTypeObject)
1060 Если (Desc->ValueType == EPropertyBagPropertyType::Object || Desc->ValueType == EPropertyBagPropertyType::SoftObject)
1063   Если (InValue && CanCastTo(InValue->GetClass(), ObjectProperty->PropertyClass) == false)
1065     Возвращает EPropertyBagResult::TypeMismatch
1068 Иначе
1070   Вызывает check(Desc->ValueType == EPropertyBagPropertyType::Class || Desc->ValueType == EPropertyBagPropertyType::SoftClass)
1072   Объявляет — const UClass* Class = Cast<UClass>(InValue);
1073   Объявляет — const UClass* PropClass = nullptr;
1075   Если (const FClassProperty* ClassProperty = CastFieldChecked<FClassProperty>(Desc->CachedProperty))
1077     Записывает в PropClass значение ClassProperty->MetaClass
1079   Иначе
1079     Если (const FSoftClassProperty* SoftClassProperty = CastFieldChecked<FSoftClassProperty>(Desc->CachedProperty))
1081       Записывает в PropClass значение SoftClassProperty->MetaClass
1084   Если (!Class || !PropClass || !Class->IsChildOf(PropClass))
1086     Возвращает EPropertyBagResult::TypeMismatch
1090 Вызывает ObjectProperty->SetObjectPropertyValue(Address, InValue)
1092 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241733"></a>

## UE::StructUtils::Private::SetPropertyValueAsSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1095 · function

```
EPropertyBagResult UE::StructUtils::Private::SetPropertyValueAsSoftPath(const FPropertyBagPropertyDesc * Desc,void * Address,const FSoftObjectPath & InPath,const UObject * InObject=nullptr)
```

AST · строки 1095–1150

```
1097 Если (Desc == nullptr || Desc->CachedProperty == nullptr)
1099   Возвращает EPropertyBagResult::PropertyNotFound
1101 Если (Desc->ValueType != EPropertyBagPropertyType::SoftObject && Desc->ValueType != EPropertyBagPropertyType::SoftClass)
1104   Возвращает EPropertyBagResult::TypeMismatch
1106 Если (Address == nullptr)
1108   Возвращает EPropertyBagResult::OutOfBounds
1110 Если (Desc->ContainerTypes.Num() > 0)
1112   Возвращает EPropertyBagResult::TypeMismatch
1115 Объявляет — const FSoftObjectProperty* SoftObjectProperty = CastFieldChecked<FSoftObjectProperty>(Desc->CachedProperty);
1116 Вызывает check(SoftObjectProperty->PropertyClass)
1117 Вызывает check(Desc->ValueTypeObject)
1120 Если (InObject)
1122   Если (Desc->ValueType == EPropertyBagPropertyType::SoftObject)
1124     Если (CanCastTo(InObject->GetClass(), SoftObjectProperty->PropertyClass) == false)
1126       Возвращает EPropertyBagResult::TypeMismatch
1129   Иначе
1131     Вызывает check(Desc->ValueType == EPropertyBagPropertyType::SoftClass)
1132     Объявляет — const UClass* Class = CastChecked<UClass>(InObject);
1133     Объявляет — const UClass* PropClass = nullptr;
1135     Если (const FSoftClassProperty* SoftClassProperty = CastFieldChecked<FSoftClassProperty>(Desc->CachedProperty))
1137       Записывает в PropClass значение SoftClassProperty->MetaClass
1140     Если (!Class || !PropClass || !Class->IsChildOf(PropClass))
1142       Возвращает EPropertyBagResult::TypeMismatch
1147 Вызывает SoftObjectProperty->SetPropertyValue(Address, FSoftObjectPtr(InPath))
1149 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241734"></a>

## UE::StructUtils::Private::CopyMatchingValues

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1158 · function

```
void UE::StructUtils::Private::CopyMatchingValues(const FConstStructView Source,FStructView Target,TFunctionRef<const FPropertyBagPropertyDesc * (TNotNull<const UPropertyBag * >,const FPropertyBagPropertyDesc &)> FindTargetPropertyFunction)
```

AST · строки 1158–1244

```
1163 Если (!Source.IsValid() || !Target.IsValid())
1165   Завершает вызов без значения
1168 Объявляет — const UPropertyBag* SourceBagStruct = Cast<const UPropertyBag>(Source.GetScriptStruct());
1169 Объявляет — const UPropertyBag* TargetBagStruct = Cast<const UPropertyBag>(Target.GetScriptStruct());
1171 Если (!SourceBagStruct || !TargetBagStruct)
1173   Завершает вызов без значения
1177 Перебор — for (const FPropertyBagPropertyDesc& SourceDesc : SourceBagStruct->GetPropertyDescs())
1179   Объявляет — const FPropertyBagPropertyDesc* PotentialTargetDesc = FindTargetPropertyFunction(TargetBagStruct, SourceDesc);
1180   Если (PotentialTargetDesc == nullptr || PotentialTargetDesc->CachedProperty == nullptr || SourceDesc.CachedProperty == nullptr)
1184     Переходит к следующей итерации — continue;
1187   Объявляет — const FPropertyBagPropertyDesc& TargetDesc = *PotentialTargetDesc;
1188   Объявляет — void* TargetAddress = Target.GetMemory() + TargetDesc.CachedProperty->GetOffset_ForInternal();
1189   Объявляет — const void* SourceAddress = Source.GetMemory() + SourceDesc.CachedProperty->GetOffset_ForInternal();
1191   Если (TargetDesc.CompatibleType(SourceDesc))
1193     Вызывает TargetDesc.CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
1195   Иначе
1195     Если (TargetDesc.ContainerTypes.Num() == 0 && SourceDesc.ContainerTypes.Num() == 0)
1198       Если (TargetDesc.IsNumericType() && SourceDesc.IsNumericType())
1201         Если (TargetDesc.IsNumericFloatType())
1203           Объявляет — double Value = 0;
1204           Если (GetPropertyAsDouble(&SourceDesc, SourceAddress, Value) == EPropertyBagResult::Success)
1206             Вызывает SetPropertyFromDouble(&TargetDesc, TargetAddress, Value)
1209         Иначе
1211           Если (TargetDesc.IsUnsignedNumericType())
1213             Объявляет — uint64 Value = 0;
1214             Если (GetPropertyAsUInt64(&SourceDesc, SourceAddress, Value) == EPropertyBagResult::Success)
1216               Вызывает SetPropertyFromUInt64(&TargetDesc, TargetAddress, Value)
1219           Иначе
1221             Объявляет — int64 Value = 0;
1222             Если (GetPropertyAsInt64(&SourceDesc, SourceAddress, Value) == EPropertyBagResult::Success)
1224               Вызывает SetPropertyFromInt64(&TargetDesc, TargetAddress, Value)
1229       Иначе
1229         Если ((TargetDesc.IsObjectType() && SourceDesc.IsObjectType()) || (TargetDesc.IsClassType() && SourceDesc.IsClassType()))
1233           Объявляет — const UClass* TargetObjectClass = Cast<const UClass>(TargetDesc.ValueTypeObject);
1234           Объявляет — const UClass* SourceObjectClass = Cast<const UClass>(SourceDesc.ValueTypeObject);
1235           Если (CanCastTo(SourceObjectClass, TargetObjectClass))
1237             Объявляет — const FObjectPropertyBase* TargetProp = CastFieldChecked<FObjectPropertyBase>(TargetDesc.CachedProperty);
1238             Объявляет — const FObjectPropertyBase* SourceProp = CastFieldChecked<FObjectPropertyBase>(SourceDesc.CachedProperty);
1239             Вызывает TargetProp->SetObjectPropertyValue(TargetAddress, SourceProp->GetObjectPropertyValue(SourceAddress))
```

<a id="sym-1241735"></a>

## UE::StructUtils::Private::CopyMatchingValuesByID

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1246 · function

```
void UE::StructUtils::Private::CopyMatchingValuesByID(const FConstStructView Source,FStructView Target)
```

AST · строки 1246–1255

```
1248 Вызывает CopyMatchingValues( Source, Target, [](TNotNull<const UPropertyBag*> TargetBagStruct, const FPropertyBagPropertyDesc& SourceDesc) { return TargetBagStruct->FindPropertyDescByID(SourceDesc.ID); })
```

<a id="sym-1241736"></a>

## UE::StructUtils::Private::CopyMatchingValuesByID::__anonf7e86c6b0102

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1252 · function

```
UE::StructUtils::Private::CopyMatchingValuesByID::__anonf7e86c6b0102(TNotNull<const UPropertyBag*> TargetBagStruct, const FPropertyBagPropertyDesc& SourceDesc)
```

Лямбда AST · строки 1252–1254

```
1251 Захват лямбды — []
1253 Возвращает TargetBagStruct->FindPropertyDescByID(SourceDesc.ID)
```

<a id="sym-1241737"></a>

## UE::StructUtils::Private::CopyMatchingValuesByIDWithOverrides

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1257 · function

```
void UE::StructUtils::Private::CopyMatchingValuesByIDWithOverrides(const FConstStructView Source,FStructView Target,TConstArrayView<FGuid> Overrides)
```

AST · строки 1257–1271

```
1259 Вызывает CopyMatchingValues( Source, Target, [&Overrides](TNotNull<const UPropertyBag*> TargetBagStruct, const FPropertyBagPropertyDesc& SourceDesc) -> const FPropertyBagPropertyDesc* { if (Overrides.Contains(SourceDesc.ID)) { return TargetBagStruct->FindPropertyDescByID(SourceDesc.ID); } return nullptr; })
```

<a id="sym-1241738"></a>

## UE::StructUtils::Private::CopyMatchingValuesByIDWithOverrides::__anonf7e86c6b0202

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1263 · function

```
const FPropertyBagPropertyDesc * UE::StructUtils::Private::CopyMatchingValuesByIDWithOverrides::__anonf7e86c6b0202(TNotNull<const UPropertyBag*> TargetBagStruct, const FPropertyBagPropertyDesc& SourceDesc)
```

Лямбда AST · строки 1263–1270

```
1262 Захват лямбды — [&Overrides]
1264 Если (Overrides.Contains(SourceDesc.ID))
1266   Возвращает TargetBagStruct->FindPropertyDescByID(SourceDesc.ID)
1269 Возвращает nullptr
```

<a id="sym-1241739"></a>

## UE::StructUtils::Private::RemovePropertyByName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1273 · function

```
void UE::StructUtils::Private::RemovePropertyByName(TArray<FPropertyBagPropertyDesc> & Descs,const FName PropertyName,const int32 StartIndex=0)
```

AST · строки 1273–1284

```
1276 Цикл — for (int32 Index = StartIndex; Index < Descs.Num(); Index++)
1278   Если (Descs[Index].Name == PropertyName)
1280     Вызывает Descs.RemoveAt(Index)
1281     Операция — Index--
```

<a id="sym-1241740"></a>

## UE::StructUtils::Private::RenameProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1286 · function

```
EPropertyBagAlterationResult UE::StructUtils::Private::RenameProperty(TArray<FPropertyBagPropertyDesc> & Descs,const FName SourcePropertyName,const FName TargetPropertyName)
```

AST · строки 1286–1334

```
1288 Объявляет — FName NewTargetPropertyName = TargetPropertyName;
1289 Если (CVarEnforceValidName.GetValueOnAnyThread())
1291   Если (SourcePropertyName.IsNone() || TargetPropertyName.IsNone())
1293     Возвращает EPropertyBagAlterationResult::PropertyNameEmpty
1295   Иначе
1295     Если (!FInstancedPropertyBag::IsPropertyNameValid(TargetPropertyName))
1297       Возвращает EPropertyBagAlterationResult::PropertyNameInvalidCharacters
1300 Иначе
1302   Записывает в NewTargetPropertyName значение FInstancedPropertyBag::SanitizePropertyName(NewTargetPropertyName)
1305 Объявляет — int32 RenamedPropertyIndex = INDEX_NONE;
1307 Цикл — for (int32 Index = 0; Index < Descs.Num(); ++Index)
1309   Если (Descs[Index].Name == NewTargetPropertyName)
1311     Возвращает EPropertyBagAlterationResult::TargetPropertyAlreadyExists
1313   Иначе
1313     Если (Descs[Index].Name == SourcePropertyName)
1315       Если (!ensure(RenamedPropertyIndex == INDEX_NONE))
1318         Возвращает EPropertyBagAlterationResult::InternalError
1321       Записывает в RenamedPropertyIndex значение Index
1325 Если (RenamedPropertyIndex != INDEX_NONE)
1327   Записывает в Descs[RenamedPropertyIndex].Name значение NewTargetPropertyName
1328   Возвращает EPropertyBagAlterationResult::Success
1330 Иначе
1332   Возвращает EPropertyBagAlterationResult::SourcePropertyNotFound
```

<a id="sym-1241741"></a>

## UE::StructUtils::Private::ReorderProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1336 · function

```
EPropertyBagAlterationResult UE::StructUtils::Private::ReorderProperty(TArray<FPropertyBagPropertyDesc> & Descs,const int32 SourcePropertyIndex,const int32 TargetPropertyIndex,const bool bInsertBefore)
```

AST · строки 1336–1369

```
1339 Если (SourcePropertyIndex == TargetPropertyIndex)
1341   Возвращает EPropertyBagAlterationResult::NoOperation
1343 Иначе
1343   Если (!Descs.IsValidIndex(SourcePropertyIndex))
1345     Возвращает EPropertyBagAlterationResult::SourcePropertyNotFound
1347   Иначе
1347     Если (!Descs.IsValidIndex(TargetPropertyIndex))
1349       Возвращает EPropertyBagAlterationResult::TargetPropertyNotFound
1352 Объявляет — FPropertyBagPropertyDesc SourceDesc = MoveTemp(Descs[SourcePropertyIndex]);
1353 Вызывает Descs.RemoveAt(SourcePropertyIndex)
1355 Объявляет — int32 NewTargetPropertyIndex = TargetPropertyIndex;
1356 Если (SourcePropertyIndex < TargetPropertyIndex)
1358   Операция — --NewTargetPropertyIndex
1361 Если (!bInsertBefore)
1363   Операция — ++NewTargetPropertyIndex
1366 Вызывает Descs.Insert(MoveTemp(SourceDesc), NewTargetPropertyIndex)
1368 Возвращает EPropertyBagAlterationResult::Success
```

<a id="sym-1241742"></a>

## FPropertyBagContainerTypes::PopHead

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1388 · function

```
EPropertyBagContainerType FPropertyBagContainerTypes::PopHead()
```

AST · строки 1388–1407

```
1390 Объявляет — EPropertyBagContainerType Head = EPropertyBagContainerType::None;
1392 Если (NumContainers > 0)
1394   Вызывает Swap(Head, Types[0])
1396   Объявляет — uint8 Index = NumContainers - 1;
1397   Цикл с условием — while (Index > 0)
1399     Записывает в Types[Index - 1] значение Types[Index]
1400     Записывает в Types[Index] значение EPropertyBagContainerType::None
1401     Операция — Index--
1403   Операция — NumContainers--
1406 Возвращает Head
```

<a id="sym-1241743"></a>

## FPropertyBagContainerTypes::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1409 · function

```
void FPropertyBagContainerTypes::Serialize(FArchive & Ar)
```

AST · строки 1409–1416

```
1411 Операция — Ar << NumContainers
1412 Цикл — for (int i = 0; i < NumContainers; ++i)
1414   Операция — Ar << Types[i]
```

<a id="sym-1241744"></a>

## FPropertyBagContainerTypes::operator ==

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1418 · function

```
bool FPropertyBagContainerTypes::operator ==(const FPropertyBagContainerTypes & Other) const
```

AST · строки 1418–1434

```
1420 Если (NumContainers != Other.NumContainers)
1422   Возвращает false
1425 Цикл — for (int i = 0; i < NumContainers; ++i)
1427   Если (Types[i] != Other.Types[i])
1429     Возвращает false
1433 Возвращает true
```

<a id="sym-1241745"></a>

## FPropertyBagPropertyDescMetaData::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1440 · function

```
void FPropertyBagPropertyDescMetaData::Serialize(FArchive & Ar)
```

AST · строки 1440–1444

```
1442 Операция — Ar << Key
1443 Операция — Ar << Value
```

<a id="sym-1241746"></a>

## FPropertyBagPropertyDesc::FPropertyBagPropertyDesc

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1446 · function

```
FPropertyBagPropertyDesc::FPropertyBagPropertyDesc(const FName InName,const FProperty * InSourceProperty)
```

AST · строки 1446–1476

```
1447 Инициализирует — : Name(InName)
1449 Записывает в ValueType значение UE::StructUtils::Private::GetValueTypeFromProperty(InSourceProperty)
1450 Записывает в ValueTypeObject значение UE::StructUtils::Private::GetValueTypeObjectFromProperty(InSourceProperty)
1452 Записывает в KeyType значение UE::StructUtils::Private::GetKeyTypeFromProperty(InSourceProperty)
1453 Записывает в KeyTypeObject значение UE::StructUtils::Private::GetKeyTypeObjectFromProperty(InSourceProperty)
1456 Записывает в ContainerTypes значение UE::StructUtils::Private::GetContainerTypesFromProperty(InSourceProperty)
1458 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1459   Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InSourceProperty))
1461     Записывает в MetaClass значение ClassProperty->MetaClass
1463   Иначе
1463     Если (const FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(InSourceProperty))
1465       Записывает в MetaClass значение SoftClassProperty->MetaClass
1468   Если (const TMap<FName, FString>* SourcePropertyMetaData = InSourceProperty->GetMetaDataMap())
1470     Перебор — for (const TPair<FName, FString>& MetaDataPair : *SourcePropertyMetaData)
1472       Вызывает MetaData.Add({ MetaDataPair.Key, MetaDataPair.Value })
```

<a id="sym-1241747"></a>

## operator <<

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1478 · function

```
FArchive & operator <<(FArchive & Ar,FPropertyBagPropertyDesc & Bag)
```

Границы Ctags · строки 1478–1545

```
1480 Операция — Ar << Bag.ValueTypeObject
1481 Операция — Ar << Bag.ID
1482 Операция — Ar << Bag.Name
1483 Операция — Ar << Bag.ValueType
1485 Если (Ar.CustomVer(FPropertyBagCustomVersion::GUID) >= FPropertyBagCustomVersion::ContainerTypes)
1487   Если (Ar.IsLoading() && Ar.CustomVer(FPropertyBagCustomVersion::GUID) < FPropertyBagCustomVersion::NestedContainerTypes)
1489     Объявляет — EPropertyBagContainerType TmpContainerType = EPropertyBagContainerType::None;
1490     Операция — Ar << TmpContainerType
1492     Если (TmpContainerType != EPropertyBagContainerType::None)
1494       Вызывает Bag.ContainerTypes.Add(TmpContainerType)
1497   Иначе
1499     Операция — Ar << Bag.ContainerTypes
1503 Объявляет — bool bHasMetaData = false;
1504 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1505   Если (Ar.IsSaving() && !Ar.IsCooking())
1507     Записывает в bHasMetaData значение Bag.MetaData.Num() > 0 || Bag.MetaClass
1510 Операция — Ar << bHasMetaData
1512 Если (bHasMetaData)
1514   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1515     Операция — Ar << Bag.MetaData
1517     Если (Ar.CustomVer(FPropertyBagCustomVersion::GUID) >= FPropertyBagCustomVersion::MetaClass)
1519       Операция — Ar << Bag.MetaClass
1521     Ветка препроцессора — #else
1522       Объявляет — TArray<FPropertyBagPropertyDescMetaData> TempMetaData;
1523       Операция — Ar << TempMetaData
1525       Если (Ar.CustomVer(FPropertyBagCustomVersion::GUID) >= FPropertyBagCustomVersion::MetaClass)
1527         Объявляет — TObjectPtr<UClass> TempMetaClass = nullptr;
1528         Операция — Ar << TempMetaClass
1533 Если (Ar.CustomVer(FPropertyBagCustomVersion::GUID) >= FPropertyBagCustomVersion::PropertyFlags)
1535   Операция — Ar << Bag.PropertyFlags
1538 Если (Ar.CustomVer(FPropertyBagCustomVersion::GUID) >= FPropertyBagCustomVersion::KeyTypes)
1540   Операция — Ar << Bag.KeyType
1541   Операция — Ar << Bag.KeyTypeObject
1544 Возвращает Ar
```

<a id="sym-1241748"></a>

## FPropertyBagPropertyDesc::IsNumericType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1547 · function

```
bool FPropertyBagPropertyDesc::IsNumericType() const
```

AST · строки 1547–1564

```
1549 Выбор ветви — switch (ValueType)
1551   Ветка EPropertyBagPropertyType::Bool
1551     Возвращает true
1552   Ветка EPropertyBagPropertyType::Int8
1552     Возвращает true
1553   Ветка EPropertyBagPropertyType::Byte
1553     Возвращает true
1554   Ветка EPropertyBagPropertyType::Int16
1554     Возвращает true
1555   Ветка EPropertyBagPropertyType::UInt16
1555     Возвращает true
1556   Ветка EPropertyBagPropertyType::Int32
1556     Возвращает true
1557   Ветка EPropertyBagPropertyType::UInt32
1557     Возвращает true
1558   Ветка EPropertyBagPropertyType::Int64
1558     Возвращает true
1559   Ветка EPropertyBagPropertyType::UInt64
1559     Возвращает true
1560   Ветка EPropertyBagPropertyType::Float
1560     Возвращает true
1561   Ветка EPropertyBagPropertyType::Double
1561     Возвращает true
1562   Ветка default
1562     Возвращает false
```

<a id="sym-1241749"></a>

## FPropertyBagPropertyDesc::IsUnsignedNumericType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1566 · function

```
bool FPropertyBagPropertyDesc::IsUnsignedNumericType() const
```

AST · строки 1566–1576

```
1568 Выбор ветви — switch (ValueType)
1570   Ветка EPropertyBagPropertyType::Byte
1570     Возвращает true
1571   Ветка EPropertyBagPropertyType::UInt16
1571     Возвращает true
1572   Ветка EPropertyBagPropertyType::UInt32
1572     Возвращает true
1573   Ветка EPropertyBagPropertyType::UInt64
1573     Возвращает true
1574   Ветка default
1574     Возвращает false
```

<a id="sym-1241750"></a>

## FPropertyBagPropertyDesc::IsNumericIntegralType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1578 · function

```
bool FPropertyBagPropertyDesc::IsNumericIntegralType() const
```

Возвращает результат UE::StructUtils::Private::IsNumericIntegralType с аргументами ValueType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1581

```
1580 Возвращает UE::StructUtils::Private::IsNumericIntegralType(ValueType)
```

<a id="sym-1241751"></a>

## FPropertyBagPropertyDesc::IsNumericFloatType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1583 · function

```
bool FPropertyBagPropertyDesc::IsNumericFloatType() const
```

AST · строки 1583–1591

```
1585 Выбор ветви — switch (ValueType)
1587   Ветка EPropertyBagPropertyType::Float
1587     Возвращает true
1588   Ветка EPropertyBagPropertyType::Double
1588     Возвращает true
1589   Ветка default
1589     Возвращает false
```

<a id="sym-1241752"></a>

## FPropertyBagPropertyDesc::IsObjectType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1593 · function

```
bool FPropertyBagPropertyDesc::IsObjectType() const
```

AST · строки 1593–1601

```
1595 Выбор ветви — switch (ValueType)
1597   Ветка EPropertyBagPropertyType::Object
1597     Возвращает true
1598   Ветка EPropertyBagPropertyType::SoftObject
1598     Возвращает true
1599   Ветка default
1599     Возвращает false
```

<a id="sym-1241753"></a>

## FPropertyBagPropertyDesc::IsClassType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1603 · function

```
bool FPropertyBagPropertyDesc::IsClassType() const
```

AST · строки 1603–1611

```
1605 Выбор ветви — switch (ValueType)
1607   Ветка EPropertyBagPropertyType::Class
1607     Возвращает true
1608   Ветка EPropertyBagPropertyType::SoftClass
1608     Возвращает true
1609   Ветка default
1609     Возвращает false
```

<a id="sym-1241754"></a>

## FPropertyBagPropertyDesc::operator ==

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1613 · function

```
bool FPropertyBagPropertyDesc::operator ==(const FPropertyBagPropertyDesc & OtherDesc) const
```

AST · строки 1613–1638

```
1615 Если (ID.IsValid() && ID == OtherDesc.ID)
1617   Ветка препроцессора — #if WITH_EDITOR
1618     Если (CVarValidatePropertyBagDescriptionEquality.GetValueOnAnyThread())
1620       Вызывает check(CachedProperty == OtherDesc.CachedProperty)
1621       Вызывает check(ValueType == OtherDesc.ValueType)
1622       Вызывает check(ValueTypeObject == OtherDesc.ValueTypeObject)
1623       Вызывает check(Name == OtherDesc.Name)
1624       Вызывает check(ContainerTypes == OtherDesc.ContainerTypes)
1625       Вызывает check(PropertyFlags == OtherDesc.PropertyFlags)
1626       Вызывает check(CachedIndex == OtherDesc.CachedIndex)
1627       Вызывает check(MetaData == OtherDesc.MetaData)
1628       Вызывает check(MetaClass == OtherDesc.MetaClass)
1632   Возвращает true
1634 Иначе
1636   Возвращает false
```

<a id="sym-1241755"></a>

## FPropertyBagPropertyDesc::CompatibleType

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1640 · function

```
bool FPropertyBagPropertyDesc::CompatibleType(const FPropertyBagPropertyDesc & Other) const
```

AST · строки 1640–1695

```
1643 Если (ContainerTypes != Other.ContainerTypes)
1645   Возвращает false
1649 Если (ValueType != Other.ValueType)
1651   Возвращает false
1655 Если (ValueType == EPropertyBagPropertyType::Enum || ValueType == EPropertyBagPropertyType::Struct)
1657   Если (ValueTypeObject != Other.ValueTypeObject)
1659     Возвращает false
1664 Если (ValueType == EPropertyBagPropertyType::Object)
1666   Объявляет — const UClass* ObjectClass = Cast<const UClass>(ValueTypeObject);
1667   Объявляет — const UClass* OtherObjectClass = Cast<const UClass>(Other.ValueTypeObject);
1668   Если (!UE::StructUtils::Private::CanCastTo(OtherObjectClass, ObjectClass))
1670     Возвращает false
1675 Если (KeyType != Other.KeyType)
1677   Возвращает false
1681 Если (KeyType == EPropertyBagPropertyType::Enum || KeyType == EPropertyBagPropertyType::Struct)
1683   Возвращает KeyTypeObject == Other.KeyTypeObject
1687 Если (KeyType == EPropertyBagPropertyType::Object)
1689   Объявляет — const UClass* ObjectClass = Cast<const UClass>(KeyTypeObject);
1690   Объявляет — const UClass* OtherObjectClass = Cast<const UClass>(Other.KeyTypeObject);
1691   Возвращает UE::StructUtils::Private::CanCastTo(OtherObjectClass, ObjectClass)
1694 Возвращает true
```

<a id="sym-1241756"></a>

## FPropertyBagPropertyDesc::HasMetaData

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1698 · function

```
bool FPropertyBagPropertyDesc::HasMetaData(FName SpecifierName) const
```

AST · строки 1698–1704

```
1700 Возвращает MetaData.ContainsByPredicate([SpecifierName](const FPropertyBagPropertyDescMetaData& MetaData) { return MetaData.Key == SpecifierName; })
```

<a id="sym-1241757"></a>

## FPropertyBagPropertyDesc::HasMetaData::__anonf7e86c6b0302

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1701 · function

```
FPropertyBagPropertyDesc::HasMetaData::__anonf7e86c6b0302(const FPropertyBagPropertyDescMetaData& MetaData)
```

Лямбда AST · строки 1701–1703

```
1700 Захват лямбды — [SpecifierName]
1702 Возвращает MetaData.Key == SpecifierName
```

<a id="sym-1241758"></a>

## FPropertyBagPropertyDesc::SetMetaData

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1706 · function

```
void FPropertyBagPropertyDesc::SetMetaData(FName SpecifierName,const FString & InValue)
```

AST · строки 1706–1717

```
1708 Если (FPropertyBagPropertyDescMetaData* Specifier = MetaData.FindByPredicate([SpecifierName](const FPropertyBagPropertyDescMetaData& InMetaData) { return InMetaData.Key == SpecifierName; }))
1711   Записывает в Specifier->Value значение InValue
1713 Иначе
1715   Вызывает MetaData.Emplace(FPropertyBagPropertyDescMetaData(SpecifierName, InValue))
```

<a id="sym-1241759"></a>

## FPropertyBagPropertyDesc::SetMetaData::__anonf7e86c6b0402

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1709 · function

```
FPropertyBagPropertyDesc::SetMetaData::__anonf7e86c6b0402(const FPropertyBagPropertyDescMetaData& InMetaData)
```

Лямбда AST · строки 1709–1709

```
1709 Захват лямбды — [SpecifierName]
1709 Возвращает InMetaData.Key == SpecifierName
```

<a id="sym-1241760"></a>

## FPropertyBagPropertyDesc::GetMetaData

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1719 · function

```
FString FPropertyBagPropertyDesc::GetMetaData(FName SpecifierName) const
```

AST · строки 1719–1730

```
1721 Если (const FPropertyBagPropertyDescMetaData* Specifier = MetaData.FindByPredicate( [SpecifierName](const FPropertyBagPropertyDescMetaData& MetaData) { return MetaData.Key == SpecifierName; }))
1724   Возвращает *Specifier->Value
1726 Иначе
1728   Возвращает {}
```

<a id="sym-1241761"></a>

## FPropertyBagPropertyDesc::GetMetaData::__anonf7e86c6b0502

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1722 · function

```
FPropertyBagPropertyDesc::GetMetaData::__anonf7e86c6b0502(const FPropertyBagPropertyDescMetaData& MetaData)
```

Лямбда AST · строки 1722–1722

```
1722 Захват лямбды — [SpecifierName]
1722 Возвращает MetaData.Key == SpecifierName
```

<a id="sym-1241762"></a>

## FPropertyBagPropertyDesc::RemoveMetadata

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1732 · function

```
void FPropertyBagPropertyDesc::RemoveMetadata(FName SpecifierName)
```

AST · строки 1732–1738

```
1734 Вызывает MetaData.RemoveAll([SpecifierName](const FPropertyBagPropertyDescMetaData& MetaData) { return MetaData.Key == SpecifierName; })
```

<a id="sym-1241763"></a>

## FPropertyBagPropertyDesc::RemoveMetadata::__anonf7e86c6b0602

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1735 · function

```
FPropertyBagPropertyDesc::RemoveMetadata::__anonf7e86c6b0602(const FPropertyBagPropertyDescMetaData& MetaData)
```

Лямбда AST · строки 1735–1737

```
1734 Захват лямбды — [SpecifierName]
1736 Возвращает MetaData.Key == SpecifierName
```

<a id="sym-1241764"></a>

## FInstancedPropertyBag::InitializeFromBagStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1745 · function

```
void FInstancedPropertyBag::InitializeFromBagStruct(const UPropertyBag * NewBagStruct)
```

Передаёт управление Value.InitializeAs с аргументами NewBagStruct. Сам вызов записан как отдельная инструкция.

AST · строки 1745–1748

```
1747 Вызывает Value.InitializeAs(NewBagStruct)
```

<a id="sym-1241765"></a>

## FInstancedPropertyBag::CopyMatchingValuesByID

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1750 · function

```
void FInstancedPropertyBag::CopyMatchingValuesByID(const FInstancedPropertyBag & Other,TOptional<TConstArrayView<FGuid>> OptionalPropertyIdsSubset)
```

AST · строки 1750–1760

```
1752 Если (OptionalPropertyIdsSubset.IsSet())
1754   Вызывает UE::StructUtils::Private::CopyMatchingValuesByIDWithOverrides(Other.Value, Value, OptionalPropertyIdsSubset.GetValue())
1756 Иначе
1758   Вызывает UE::StructUtils::Private::CopyMatchingValuesByID(Other.Value, Value)
```

<a id="sym-1241766"></a>

## FInstancedPropertyBag::CopyMatchingValuesByName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1762 · function

```
void FInstancedPropertyBag::CopyMatchingValuesByName(const FInstancedPropertyBag & Other,TOptional<TConstArrayView<FName>> OptionalPropertyNamesSubset)
```

AST · строки 1762–1778

```
1764 Вызывает UE::StructUtils::Private::CopyMatchingValues( Other.Value, Value, [&OptionalPropertyNamesSubset](TNotNull<const UPropertyBag*> TargetBagStruct, const FPropertyBagPropertyDesc& SourceDesc) -> const FPropertyBagPropertyDesc* { if (OptionalPropertyNamesSubset.IsSet() && !OptionalPropertyNamesSubset->Contains(SourceDesc.Name)) { return nullptr; } else { return TargetBagStruct->FindPropertyDescByName(SourceDesc.Name); } })
```

<a id="sym-1241767"></a>

## FInstancedPropertyBag::CopyMatchingValuesByName::__anonf7e86c6b0702

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1768 · function

```
const FPropertyBagPropertyDesc * FInstancedPropertyBag::CopyMatchingValuesByName::__anonf7e86c6b0702(TNotNull<const UPropertyBag*> TargetBagStruct, const FPropertyBagPropertyDesc& SourceDesc)
```

Лямбда AST · строки 1768–1777

```
1767 Захват лямбды — [&OptionalPropertyNamesSubset]
1769 Если (OptionalPropertyNamesSubset.IsSet() && !OptionalPropertyNamesSubset->Contains(SourceDesc.Name))
1771   Возвращает nullptr
1773 Иначе
1775   Возвращает TargetBagStruct->FindPropertyDescByName(SourceDesc.Name)
```

<a id="sym-1241768"></a>

## FInstancedPropertyBag::GetNumPropertiesInBag

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1780 · function

```
int32 FInstancedPropertyBag::GetNumPropertiesInBag() const
```

AST · строки 1780–1788

```
1782 Если (const UPropertyBag* BagStruct = GetPropertyBagStruct())
1784   Возвращает BagStruct->PropertyDescs.Num()
1787 Возвращает 0
```

<a id="sym-1241769"></a>

## FInstancedPropertyBag::AddProperties

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1790 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::AddProperties(const TConstArrayView<FPropertyBagPropertyDesc> NewDescs,const bool bOverwrite)
```

AST · строки 1790–1842

```
1792 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
1793 Если (const UPropertyBag* CurrentBagStruct = GetPropertyBagStruct())
1795   Записывает в Descs значение CurrentBagStruct->GetPropertyDescs()
1798 Перебор — for (const FPropertyBagPropertyDesc& NewDesc : NewDescs)
1800   Если (CVarEnforceValidName.GetValueOnAnyThread())
1802     Если (NewDesc.Name.IsNone())
1804       Возвращает EPropertyBagAlterationResult::PropertyNameEmpty
1806     Иначе
1806       Если (!IsPropertyNameValid(NewDesc.Name))
1808         Возвращает EPropertyBagAlterationResult::PropertyNameInvalidCharacters
1812   Если (!UE::StructUtils::Private::IsTypeHashable(NewDesc.KeyType, NewDesc.KeyTypeObject))
1814     Возвращает EPropertyBagAlterationResult::PropertyKeyTypeNotHashable
1817   Объявляет — FPropertyBagPropertyDesc* ExistingProperty = Descs.FindByPredicate([&NewDesc](const FPropertyBagPropertyDesc& Desc) { return Desc.Name == NewDesc.Name; });
1818   Если (ExistingProperty != nullptr)
1820     Если (bOverwrite)
1822       Объявляет — const FGuid ExistingID = ExistingProperty->ID;
1823       Записывает в *ExistingProperty значение NewDesc
1824       Записывает в ExistingProperty->ID значение ExistingID
1826     Иначе
1828       Возвращает EPropertyBagAlterationResult::TargetPropertyAlreadyExists
1831   Иначе
1831     Если (NewDesc.ValueType != EPropertyBagPropertyType::None)
1833       Объявляет — FPropertyBagPropertyDesc& Desc = Descs.Add_GetRef(NewDesc);
1834       Записывает в Desc.Name значение SanitizePropertyName(NewDesc.Name, /*ReplacementChar=*/TEXT('_'))
1838 Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(Descs);
1839 Вызывает MigrateToNewBagStruct(NewBagStruct)
1841 Возвращает EPropertyBagAlterationResult::Success
```

<a id="sym-1241770"></a>

## FInstancedPropertyBag::AddProperties::__anonf7e86c6b0802

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1817 · function

```
FInstancedPropertyBag::AddProperties::__anonf7e86c6b0802(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 1817–1817

```
1817 Захват лямбды — [&NewDesc]
1817 Возвращает Desc.Name == NewDesc.Name
```

<a id="sym-1241771"></a>

## FInstancedPropertyBag::AddProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1844 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::AddProperty(const FName InName,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject,const bool bOverwrite)
```

AST · строки 1844–1847

```
1846 Возвращает AddProperties({ FPropertyBagPropertyDesc(InName, InValueType, InValueTypeObject) }, bOverwrite)
```

<a id="sym-1241772"></a>

## FInstancedPropertyBag::AddContainerProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1849 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::AddContainerProperty(const FName InName,const EPropertyBagContainerType InContainerType,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject,const bool bOverwrite,const EPropertyBagPropertyType InKeyType,const UObject * InKeyTypeObject)
```

AST · строки 1849–1852

```
1851 Возвращает AddProperties({ FPropertyBagPropertyDesc(InName, InContainerType, InValueType, InValueTypeObject, CPF_Edit, InKeyType, InKeyTypeObject) }, bOverwrite)
```

<a id="sym-1241773"></a>

## FInstancedPropertyBag::AddContainerProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1854 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::AddContainerProperty(const FName InName,const FPropertyBagContainerTypes InContainerTypes,const EPropertyBagPropertyType InValueType,const UObject * InValueTypeObject,const bool bOverwrite,const EPropertyBagPropertyType InKeyType,const UObject * InKeyTypeObject)
```

AST · строки 1854–1857

```
1856 Возвращает AddProperties({ FPropertyBagPropertyDesc(InName, InContainerTypes, InValueType, InValueTypeObject, CPF_Edit, InKeyType, InKeyTypeObject) }, bOverwrite)
```

<a id="sym-1241774"></a>

## FInstancedPropertyBag::AddMapProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1859 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::AddMapProperty(const FName InName,const EPropertyBagPropertyType InKeyType,const EPropertyBagPropertyType InValueType,const UObject * InKeyTypeObject,const UObject * InValueTypeObject,const EPropertyBagContainerType InNestedContainerType,bool bOverwrite)
```

AST · строки 1859–1862

```
1861 Возвращает AddProperties({ FPropertyBagPropertyDesc(InName, { EPropertyBagContainerType::Map, InNestedContainerType }, InValueType, InValueTypeObject, CPF_Edit, InKeyType, InKeyTypeObject)}, bOverwrite)
```

<a id="sym-1241775"></a>

## FInstancedPropertyBag::AddProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1864 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::AddProperty(const FName InName,const FProperty * InSourceProperty,const bool bOverwrite)
```

AST · строки 1864–1867

```
1866 Возвращает AddProperties({ FPropertyBagPropertyDesc(InName, InSourceProperty ) }, bOverwrite)
```

<a id="sym-1241776"></a>

## FInstancedPropertyBag::DuplicateProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1869 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::DuplicateProperty(const FName InName,FName * InOutNewName)
```

AST · строки 1869–1913

```
1871 Если (const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(InName))
1873   Объявляет — FName NewName = InOutNewName ? *InOutNewName : NAME_None;
1874   Если (NewName.IsNone())
1876     Записывает в NewName значение InName
1878     Тело цикла — do
1881       Вызывает NewName.SetNumber(FMath::Max(NewName.GetNumber() + 1, 3))
1878     Условие продолжения — (FindPropertyDescByName(NewName))
1885     Если (InOutNewName)
1887       Записывает в *InOutNewName значение NewName
1891   Объявляет — FPropertyBagPropertyDesc NewDesc = *Desc;
1892   Записывает в NewDesc.ID значение FGuid()
1893   Записывает в NewDesc.Name значение NewName
1895   Объявляет — const EPropertyBagAlterationResult Result = AddProperties({ NewDesc }, false);
1896   Если (Result != EPropertyBagAlterationResult::Success)
1898     Возвращает Result
1901   Объявляет — const FPropertyBagPropertyDesc* OriginalDesc = FindPropertyDescByName(InName);
1902   Объявляет — const FPropertyBagPropertyDesc* AddedDesc = FindPropertyDescByName(NewName);
1903   Вызывает check(OriginalDesc && AddedDesc && OriginalDesc->CachedProperty && AddedDesc->CachedProperty)
1905   Объявляет — void* TargetAddress = Value.GetMutableMemory() + AddedDesc->CachedProperty->GetOffset_ForInternal();
1906   Объявляет — void const* SourceAddress = Value.GetMemory() + OriginalDesc->CachedProperty->GetOffset_ForInternal();
1907   Вызывает AddedDesc->CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
1909   Возвращает EPropertyBagAlterationResult::Success
1912 Возвращает EPropertyBagAlterationResult::SourcePropertyNotFound
```

<a id="sym-1241777"></a>

## FInstancedPropertyBag::ReplaceAllPropertiesAndValues

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1915 · function

```
EPropertyBagResult FInstancedPropertyBag::ReplaceAllPropertiesAndValues(const TConstArrayView<FPropertyBagPropertyDesc> InDescs,const TConstArrayView<TConstArrayView<uint8>> InValues)
```

AST · строки 1915–1945

```
1917 Если (InDescs.Num() != InValues.Num())
1919   Возвращает EPropertyBagResult::OutOfBounds
1922 Вызывает Reset()
1924 Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(InDescs);
1925 Вызывает InitializeFromBagStruct(NewBagStruct)
1927 Цикл — for (int32 Index = 0; Index < NewBagStruct->PropertyDescs.Num(); ++Index)
1929   Объявляет — const FPropertyBagPropertyDesc& Desc = NewBagStruct->PropertyDescs[Index];
1930   Объявляет — const TConstArrayView<uint8>& NewValue = InValues[Index];
1932   Если (NewValue.Num() == Desc.CachedProperty->GetSize())
1934     Объявляет — void* TargetAddress = Value.GetMutableMemory() + Desc.CachedProperty->GetOffset_ForInternal();
1935     Объявляет — void const* SourceAddress = NewValue.GetData();
1936     Вызывает Desc.CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
1938   Иначе
1940     Возвращает EPropertyBagResult::TypeMismatch
1944 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241778"></a>

## FInstancedPropertyBag::RemovePropertiesByName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1947 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::RemovePropertiesByName(const TConstArrayView<FName> PropertiesToRemove)
```

AST · строки 1947–1964

```
1949 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
1950 Если (const UPropertyBag* CurrentBagStruct = GetPropertyBagStruct())
1952   Записывает в Descs значение CurrentBagStruct->GetPropertyDescs()
1955 Перебор — for (const FName Name : PropertiesToRemove)
1957   Вызывает UE::StructUtils::Private::RemovePropertyByName(Descs, Name)
1960 Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(Descs);
1961 Вызывает MigrateToNewBagStruct(NewBagStruct)
1963 Возвращает EPropertyBagAlterationResult::Success
```

<a id="sym-1241779"></a>

## FInstancedPropertyBag::RemovePropertyByName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1966 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::RemovePropertyByName(const FName PropertyToRemove)
```

Возвращает результат RemovePropertiesByName с аргументами {PropertyToRemove}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1966–1969

```
1968 Возвращает RemovePropertiesByName({PropertyToRemove})
```

<a id="sym-1241780"></a>

## FInstancedPropertyBag::RenameProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1971 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::RenameProperty(const FName PropertyToRename,const FName NewName)
```

AST · строки 1971–1987

```
1973 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
1974 Если (const UPropertyBag* CurrentBagStruct = GetPropertyBagStruct())
1976   Записывает в Descs значение CurrentBagStruct->GetPropertyDescs()
1979 Объявляет — const EPropertyBagAlterationResult Result = UE::StructUtils::Private::RenameProperty(Descs, PropertyToRename, NewName);
1980 Если (Result == EPropertyBagAlterationResult::Success)
1982   Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(Descs);
1983   Вызывает MigrateToNewBagStruct(NewBagStruct)
1986 Возвращает Result
```

<a id="sym-1241781"></a>

## FInstancedPropertyBag::ReorderProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 1989 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::ReorderProperty(const FName SourcePropertyName,const FName TargetPropertyName,const bool bInsertBefore)
```

AST · строки 1989–2002

```
1991 Объявляет — int32 SourceIndex = INDEX_NONE;
1992 Объявляет — int32 TargetIndex = INDEX_NONE;
1993 Если (const UPropertyBag* CurrentBagStruct = GetPropertyBagStruct())
1995   Объявляет — const FPropertyBagPropertyDesc* SourceDesc = CurrentBagStruct->FindPropertyDescByName(SourcePropertyName);
1996   Записывает в SourceIndex значение SourceDesc ? SourceDesc->GetCachedIndex() : INDEX_NONE
1997   Объявляет — const FPropertyBagPropertyDesc* TargetDesc = CurrentBagStruct->FindPropertyDescByName(TargetPropertyName);
1998   Записывает в TargetIndex значение TargetDesc ? TargetDesc->GetCachedIndex() : INDEX_NONE
2001 Возвращает ReorderProperty(SourceIndex, TargetIndex, bInsertBefore)
```

<a id="sym-1241782"></a>

## FInstancedPropertyBag::ReorderProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2004 · function

```
EPropertyBagAlterationResult FInstancedPropertyBag::ReorderProperty(const int32 SourcePropertyIndex,const int32 TargetPropertyIndex,const bool bInsertBefore)
```

AST · строки 2004–2020

```
2006 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
2007 Если (const UPropertyBag* CurrentBagStruct = GetPropertyBagStruct())
2009   Записывает в Descs значение CurrentBagStruct->GetPropertyDescs()
2012 Объявляет — const EPropertyBagAlterationResult Result = UE::StructUtils::Private::ReorderProperty(Descs, SourcePropertyIndex, TargetPropertyIndex, bInsertBefore);
2013 Если (Result == EPropertyBagAlterationResult::Success)
2015   Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(Descs);
2016   Вызывает MigrateToNewBagStruct(NewBagStruct)
2019 Возвращает Result
```

<a id="sym-1241783"></a>

## FInstancedPropertyBag::MigrateToNewBagStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2022 · function

```
void FInstancedPropertyBag::MigrateToNewBagStruct(const UPropertyBag * NewBagStruct)
```

AST · строки 2022–2029

```
2024 Объявляет — FInstancedStruct NewValue(NewBagStruct);
2026 Вызывает UE::StructUtils::Private::CopyMatchingValuesByID(Value, NewValue)
2028 Записывает в Value значение MoveTemp(NewValue)
```

<a id="sym-1241784"></a>

## FInstancedPropertyBag::MigrateToNewBagInstance

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2031 · function

```
void FInstancedPropertyBag::MigrateToNewBagInstance(const FInstancedPropertyBag & NewBagInstance)
```

AST · строки 2031–2038

```
2033 Объявляет — FInstancedStruct NewValue(NewBagInstance.Value);
2035 Вызывает UE::StructUtils::Private::CopyMatchingValuesByID(Value, NewValue)
2037 Записывает в Value значение MoveTemp(NewValue)
```

<a id="sym-1241785"></a>

## FInstancedPropertyBag::MigrateToNewBagInstanceWithOverrides

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2040 · function

```
void FInstancedPropertyBag::MigrateToNewBagInstanceWithOverrides(const FInstancedPropertyBag & NewBagInstance,TConstArrayView<FGuid> OverriddenPropertyIDs)
```

AST · строки 2040–2047

```
2042 Объявляет — FInstancedStruct NewValue(NewBagInstance.Value);
2044 Вызывает UE::StructUtils::Private::CopyMatchingValuesByIDWithOverrides(Value, NewValue, OverriddenPropertyIDs)
2046 Записывает в Value значение MoveTemp(NewValue)
```

<a id="sym-1241786"></a>

## FInstancedPropertyBag::GetPropertyBagStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2049 · function

```
const UPropertyBag * FInstancedPropertyBag::GetPropertyBagStruct() const
```

AST · строки 2049–2052

```
2051 Возвращает Value.IsValid() ? Cast<const UPropertyBag>(Value.GetScriptStruct()) : nullptr
```

<a id="sym-1241787"></a>

## FInstancedPropertyBag::FindPropertyDescByID

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2054 · function

```
const FPropertyBagPropertyDesc * FInstancedPropertyBag::FindPropertyDescByID(const FGuid ID) const
```

AST · строки 2054–2061

```
2056 Если (const UPropertyBag* BagStruct = GetPropertyBagStruct())
2058   Возвращает BagStruct->FindPropertyDescByID(ID)
2060 Возвращает nullptr
```

<a id="sym-1241788"></a>

## FInstancedPropertyBag::FindPropertyDescByName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2063 · function

```
const FPropertyBagPropertyDesc * FInstancedPropertyBag::FindPropertyDescByName(const FName Name) const
```

AST · строки 2063–2070

```
2065 Если (const UPropertyBag* BagStruct = GetPropertyBagStruct())
2067   Возвращает BagStruct->FindPropertyDescByName(Name)
2069 Возвращает nullptr
```

<a id="sym-1241789"></a>

## FInstancedPropertyBag::OwnsPropertyDesc

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2072 · function

```
bool FInstancedPropertyBag::OwnsPropertyDesc(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2072–2079

```
2074 Если (const UPropertyBag* BagStruct = GetPropertyBagStruct())
2076   Возвращает BagStruct->OwnsPropertyDesc(Desc)
2078 Возвращает false
```

<a id="sym-1241790"></a>

## FInstancedPropertyBag::HasSameLayout

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2081 · function

```
bool FInstancedPropertyBag::HasSameLayout(const FInstancedPropertyBag & Other) const
```

AST · строки 2081–2088

```
2083 Объявляет — const UPropertyBag* BagStruct = GetPropertyBagStruct();
2084 Объявляет — const UPropertyBag* OtherBagStruct = Other.GetPropertyBagStruct();
2087 Возвращает FStructUtils::TheSameLayout(BagStruct, OtherBagStruct)
```

<a id="sym-1241791"></a>

## FInstancedPropertyBag::GetValueAddress

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2090 · function

```
const void * FInstancedPropertyBag::GetValueAddress(const FPropertyBagPropertyDesc * Desc) const
```

AST · строки 2090–2097

```
2092 Если (Desc == nullptr || !Value.IsValid())
2094   Возвращает nullptr
2096 Возвращает Value.GetMemory() + Desc->CachedProperty->GetOffset_ForInternal()
```

<a id="sym-1241792"></a>

## FInstancedPropertyBag::GetMutableValueAddress

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2099 · function

```
void * FInstancedPropertyBag::GetMutableValueAddress(const FPropertyBagPropertyDesc * Desc)
```

AST · строки 2099–2106

```
2101 Если (Desc == nullptr || !Value.IsValid())
2103   Возвращает nullptr
2105 Возвращает Value.GetMutableMemory() + Desc->CachedProperty->GetOffset_ForInternal()
```

<a id="sym-1241793"></a>

## FInstancedPropertyBag::Detach

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2108 · function

```
FInstancedStruct FInstancedPropertyBag::Detach()
```

AST · строки 2108–2111

```
2110 Возвращает FInstancedStruct(MoveTemp(Value))
```

<a id="sym-1241794"></a>

## FInstancedPropertyBag::GetValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2113 · function

```
TValueOrError<bool,EPropertyBagResult> FInstancedPropertyBag::GetValueBool(const FName Name) const
```

AST · строки 2113–2123

```
2115 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2116 Объявляет — int64 ReturnValue = 0;
2117 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsInt64(Desc, GetValueAddress(Desc), ReturnValue);
2118 Если (Result != EPropertyBagResult::Success)
2120   Возвращает MakeError(Result)
2122 Возвращает MakeValue(ReturnValue != 0)
```

<a id="sym-1241795"></a>

## FInstancedPropertyBag::GetNumericalValue

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2126 · function

```
TValueOrError<T,EPropertyBagResult> FInstancedPropertyBag::GetNumericalValue(const FName Name) const
```

AST · строки 2126–2159

```
2128 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2129 Если (std::is_floating_point_v<T>)
2131   Объявляет — double ReturnValue = 0;
2132   Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsDouble(Desc, GetValueAddress(Desc), ReturnValue);
2133   Если (Result != EPropertyBagResult::Success)
2135     Возвращает MakeError(Result)
2137   Возвращает MakeValue(static_cast<T>(ReturnValue))
2139 Иначе
2139   Если (std::is_unsigned_v<T>)
2141     Объявляет — uint64 ReturnValue = 0;
2142     Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsUInt64(Desc, GetValueAddress(Desc), ReturnValue);
2143     Если (Result != EPropertyBagResult::Success)
2145       Возвращает MakeError(Result)
2147     Возвращает MakeValue(static_cast<T>(ReturnValue))
2149   Иначе
2151     Объявляет — int64 ReturnValue = 0;
2152     Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsInt64(Desc, GetValueAddress(Desc), ReturnValue);
2153     Если (Result != EPropertyBagResult::Success)
2155       Возвращает MakeError(Result)
2157     Возвращает MakeValue(static_cast<T>(ReturnValue))
```

<a id="sym-1241796"></a>

## FInstancedPropertyBag::GetValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2161 · function

```
TValueOrError<int8,EPropertyBagResult> FInstancedPropertyBag::GetValueInt8(const FName Name) const
```

AST · строки 2161–2164

```
2163 Возвращает GetNumericalValue<int8>(Name)
```

<a id="sym-1241797"></a>

## FInstancedPropertyBag::GetValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2166 · function

```
TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueByte(const FName Name) const
```

AST · строки 2166–2169

```
2168 Возвращает GetNumericalValue<uint8>(Name)
```

<a id="sym-1241798"></a>

## FInstancedPropertyBag::GetValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2171 · function

```
TValueOrError<int16,EPropertyBagResult> FInstancedPropertyBag::GetValueInt16(const FName Name) const
```

AST · строки 2171–2174

```
2173 Возвращает GetNumericalValue<int16>(Name)
```

<a id="sym-1241799"></a>

## FInstancedPropertyBag::GetValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2176 · function

```
TValueOrError<uint16,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt16(const FName Name) const
```

AST · строки 2176–2179

```
2178 Возвращает GetNumericalValue<uint16>(Name)
```

<a id="sym-1241800"></a>

## FInstancedPropertyBag::GetValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2181 · function

```
TValueOrError<int32,EPropertyBagResult> FInstancedPropertyBag::GetValueInt32(const FName Name) const
```

AST · строки 2181–2184

```
2183 Возвращает GetNumericalValue<int32>(Name)
```

<a id="sym-1241801"></a>

## FInstancedPropertyBag::GetValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2186 · function

```
TValueOrError<uint32,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt32(const FName Name) const
```

AST · строки 2186–2189

```
2188 Возвращает GetNumericalValue<uint32>(Name)
```

<a id="sym-1241802"></a>

## FInstancedPropertyBag::GetValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2191 · function

```
TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueInt64(const FName Name) const
```

AST · строки 2191–2194

```
2193 Возвращает GetNumericalValue<int64>(Name)
```

<a id="sym-1241803"></a>

## FInstancedPropertyBag::GetValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2196 · function

```
TValueOrError<uint64,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt64(const FName Name) const
```

AST · строки 2196–2199

```
2198 Возвращает GetNumericalValue<uint64>(Name)
```

<a id="sym-1241804"></a>

## FInstancedPropertyBag::GetValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2201 · function

```
TValueOrError<float,EPropertyBagResult> FInstancedPropertyBag::GetValueFloat(const FName Name) const
```

AST · строки 2201–2204

```
2203 Возвращает GetNumericalValue<float>(Name)
```

<a id="sym-1241805"></a>

## FInstancedPropertyBag::GetValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2206 · function

```
TValueOrError<double,EPropertyBagResult> FInstancedPropertyBag::GetValueDouble(const FName Name) const
```

AST · строки 2206–2209

```
2208 Возвращает GetNumericalValue<double>(Name)
```

<a id="sym-1241806"></a>

## FInstancedPropertyBag::GetValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2211 · function

```
TValueOrError<FName,EPropertyBagResult> FInstancedPropertyBag::GetValueName(const FName Name) const
```

AST · строки 2211–2221

```
2213 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2214 Объявляет — FName ReturnValue;
2215 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FName, FNameProperty>(Desc, GetValueAddress(Desc), ReturnValue);
2216 Если (Result != EPropertyBagResult::Success)
2218   Возвращает MakeError(Result)
2220 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241807"></a>

## FInstancedPropertyBag::GetValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2223 · function

```
TValueOrError<FString,EPropertyBagResult> FInstancedPropertyBag::GetValueString(const FName Name) const
```

AST · строки 2223–2233

```
2225 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2226 Объявляет — FString ReturnValue;
2227 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FString, FStrProperty>(Desc, GetValueAddress(Desc), ReturnValue);
2228 Если (Result != EPropertyBagResult::Success)
2230   Возвращает MakeError(Result)
2232 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241808"></a>

## FInstancedPropertyBag::GetValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2235 · function

```
TValueOrError<FText,EPropertyBagResult> FInstancedPropertyBag::GetValueText(const FName Name) const
```

AST · строки 2235–2245

```
2237 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2238 Объявляет — FText ReturnValue;
2239 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FText, FTextProperty>(Desc, GetValueAddress(Desc), ReturnValue);
2240 Если (Result != EPropertyBagResult::Success)
2242   Возвращает MakeError(Result)
2244 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241809"></a>

## FInstancedPropertyBag::GetValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2247 · function

```
TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueEnum(const FName Name,const UEnum * RequestedEnum) const
```

AST · строки 2247–2255

```
2249 Объявляет — TValueOrError<int64, EPropertyBagResult> Result = GetValueEnumInt64(Name, RequestedEnum);
2250 Если (Result.HasValue())
2252   Возвращает MakeValue(static_cast<uint8>(Result.GetValue()))
2254 Возвращает MakeError(Result.GetError())
```

<a id="sym-1241810"></a>

## FInstancedPropertyBag::GetValueEnumInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2257 · function

```
TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueEnumInt64(const FName Name,const UEnum * RequestedEnum) const
```

AST · строки 2257–2267

```
2259 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2260 Объявляет — int64 ReturnValue;
2261 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsEnum(Desc, RequestedEnum, GetValueAddress(Desc), ReturnValue);
2262 Если (Result != EPropertyBagResult::Success)
2264   Возвращает MakeError(Result)
2266 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241811"></a>

## FInstancedPropertyBag::GetValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2269 · function

```
TValueOrError<FStructView,EPropertyBagResult> FInstancedPropertyBag::GetValueStruct(const FName Name,const UScriptStruct * RequestedStruct) const
```

AST · строки 2269–2279

```
2271 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2272 Объявляет — FStructView ReturnValue;
2273 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsStruct(Desc, RequestedStruct, GetValueAddress(Desc), ReturnValue);
2274 Если (Result != EPropertyBagResult::Success)
2276   Возвращает MakeError(Result)
2278 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241812"></a>

## FInstancedPropertyBag::GetValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2281 · function

```
TValueOrError<UObject *,EPropertyBagResult> FInstancedPropertyBag::GetValueObject(const FName Name,const UClass * RequestedClass) const
```

AST · строки 2281–2291

```
2283 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2284 Объявляет — UObject* ReturnValue = nullptr;
2285 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsObject(Desc, RequestedClass, GetValueAddress(Desc), ReturnValue);
2286 Если (Result != EPropertyBagResult::Success)
2288   Возвращает MakeError(Result)
2290 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241813"></a>

## FInstancedPropertyBag::GetValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2293 · function

```
TValueOrError<UClass *,EPropertyBagResult> FInstancedPropertyBag::GetValueClass(const FName Name) const
```

AST · строки 2293–2308

```
2295 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2296 Объявляет — UObject* ReturnValue = nullptr;
2297 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsObject(Desc, nullptr, GetValueAddress(Desc), ReturnValue);
2298 Если (Result != EPropertyBagResult::Success)
2300   Возвращает MakeError(Result)
2302 Объявляет — UClass* Class = Cast<UClass>(ReturnValue);
2303 Если (Class == nullptr && ReturnValue != nullptr)
2305   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2307 Возвращает MakeValue(Class)
```

<a id="sym-1241814"></a>

## FInstancedPropertyBag::GetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2310 · function

```
TValueOrError<FSoftObjectPath,EPropertyBagResult> FInstancedPropertyBag::GetValueSoftPath(const FName Name) const
```

AST · строки 2310–2321

```
2312 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2313 Объявляет — FSoftObjectPath ReturnValue;
2314 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsSoftPath(Desc, GetValueAddress(Desc), ReturnValue);
2315 Если (Result != EPropertyBagResult::Success)
2317   Возвращает MakeError(Result)
2320 Возвращает MakeValue(std::move(ReturnValue))
```

<a id="sym-1241815"></a>

## FInstancedPropertyBag::GetValueSerializedString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2323 · function

```
TValueOrError<FString,EPropertyBagResult> FInstancedPropertyBag::GetValueSerializedString(const FName Name) const
```

AST · строки 2323–2343

```
2325 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2326 Если (Desc == nullptr)
2328   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2331 Объявляет — const FProperty* Property = Desc->CachedProperty;
2332 Вызывает check(Property)
2334 Объявляет — const void* ValueAddress = GetValueAddress(Desc);
2335 Объявляет — FString OutStringValue;
2336 Если (!Property->ExportText_Direct(OutStringValue, ValueAddress, ValueAddress, nullptr, PPF_None))
2338   Вызывает UE_LOGF(LogCore, Warning, "PropertyBag: Getting the serialized value of the property '%ls' failed.", *Desc->Name.ToString())
2339   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2342 Возвращает MakeValue(OutStringValue)
```

<a id="sym-1241816"></a>

## FInstancedPropertyBag::GetValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2345 · function

```
TValueOrError<bool,EPropertyBagResult> FInstancedPropertyBag::GetValueBool(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2345–2359

```
2347 Если (!OwnsPropertyDesc(Desc))
2349   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2352 Объявляет — int64 ReturnValue = 0;
2353 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsInt64(&Desc, GetValueAddress(&Desc), ReturnValue);
2354 Если (Result != EPropertyBagResult::Success)
2356   Возвращает MakeError(Result)
2358 Возвращает MakeValue(ReturnValue != 0)
```

<a id="sym-1241817"></a>

## FInstancedPropertyBag::GetNumericalValue

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2362 · function

```
TValueOrError<T,EPropertyBagResult> FInstancedPropertyBag::GetNumericalValue(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2362–2399

```
2364 Если (!OwnsPropertyDesc(Desc))
2366   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2369 Если (std::is_floating_point<T>::value)
2371   Объявляет — double ReturnValue = 0.0;
2372   Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsDouble(&Desc, GetValueAddress(&Desc), ReturnValue);
2373   Если (Result != EPropertyBagResult::Success)
2375     Возвращает MakeError(Result)
2377   Возвращает MakeValue(static_cast<T>(ReturnValue))
2379 Иначе
2379   Если (std::is_unsigned<T>::value)
2381     Объявляет — uint64 ReturnValue = 0;
2382     Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsUInt64(&Desc, GetValueAddress(&Desc), ReturnValue);
2383     Если (Result != EPropertyBagResult::Success)
2385       Возвращает MakeError(Result)
2387     Возвращает MakeValue(static_cast<T>(ReturnValue))
2389   Иначе
2391     Объявляет — int64 ReturnValue = 0;
2392     Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsInt64(&Desc, GetValueAddress(&Desc), ReturnValue);
2393     Если (Result != EPropertyBagResult::Success)
2395       Возвращает MakeError(Result)
2397     Возвращает MakeValue(static_cast<T>(ReturnValue))
```

<a id="sym-1241818"></a>

## FInstancedPropertyBag::GetValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2401 · function

```
TValueOrError<int8,EPropertyBagResult> FInstancedPropertyBag::GetValueInt8(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2401–2404

```
2403 Возвращает GetNumericalValue<int8>(Desc)
```

<a id="sym-1241819"></a>

## FInstancedPropertyBag::GetValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2406 · function

```
TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueByte(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2406–2409

```
2408 Возвращает GetNumericalValue<uint8>(Desc)
```

<a id="sym-1241820"></a>

## FInstancedPropertyBag::GetValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2411 · function

```
TValueOrError<int16,EPropertyBagResult> FInstancedPropertyBag::GetValueInt16(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2411–2414

```
2413 Возвращает GetNumericalValue<int16>(Desc)
```

<a id="sym-1241821"></a>

## FInstancedPropertyBag::GetValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2416 · function

```
TValueOrError<uint16,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt16(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2416–2419

```
2418 Возвращает GetNumericalValue<uint16>(Desc)
```

<a id="sym-1241822"></a>

## FInstancedPropertyBag::GetValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2421 · function

```
TValueOrError<int32,EPropertyBagResult> FInstancedPropertyBag::GetValueInt32(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2421–2424

```
2423 Возвращает GetNumericalValue<int32>(Desc)
```

<a id="sym-1241823"></a>

## FInstancedPropertyBag::GetValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2426 · function

```
TValueOrError<uint32,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt32(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2426–2429

```
2428 Возвращает GetNumericalValue<uint32>(Desc)
```

<a id="sym-1241824"></a>

## FInstancedPropertyBag::GetValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2431 · function

```
TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueInt64(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2431–2435

```
2434 Возвращает GetNumericalValue<int64>(Desc)
```

<a id="sym-1241825"></a>

## FInstancedPropertyBag::GetValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2437 · function

```
TValueOrError<uint64,EPropertyBagResult> FInstancedPropertyBag::GetValueUInt64(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2437–2440

```
2439 Возвращает GetNumericalValue<uint64>(Desc)
```

<a id="sym-1241826"></a>

## FInstancedPropertyBag::GetValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2442 · function

```
TValueOrError<float,EPropertyBagResult> FInstancedPropertyBag::GetValueFloat(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2442–2445

```
2444 Возвращает GetNumericalValue<float>(Desc)
```

<a id="sym-1241827"></a>

## FInstancedPropertyBag::GetValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2447 · function

```
TValueOrError<double,EPropertyBagResult> FInstancedPropertyBag::GetValueDouble(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2447–2450

```
2449 Возвращает GetNumericalValue<double>(Desc)
```

<a id="sym-1241828"></a>

## FInstancedPropertyBag::GetValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2452 · function

```
TValueOrError<FName,EPropertyBagResult> FInstancedPropertyBag::GetValueName(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2452–2466

```
2454 Если (!OwnsPropertyDesc(Desc))
2456   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2459 Объявляет — FName ReturnValue;
2460 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FName, FNameProperty>(&Desc, GetValueAddress(&Desc), ReturnValue);
2461 Если (Result != EPropertyBagResult::Success)
2463   Возвращает MakeError(Result)
2465 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241829"></a>

## FInstancedPropertyBag::GetValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2468 · function

```
TValueOrError<FString,EPropertyBagResult> FInstancedPropertyBag::GetValueString(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2468–2482

```
2470 Если (!OwnsPropertyDesc(Desc))
2472   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2475 Объявляет — FString ReturnValue;
2476 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FString, FStrProperty>(&Desc, GetValueAddress(&Desc), ReturnValue);
2477 Если (Result != EPropertyBagResult::Success)
2479   Возвращает MakeError(Result)
2481 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241830"></a>

## FInstancedPropertyBag::GetValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2484 · function

```
TValueOrError<FText,EPropertyBagResult> FInstancedPropertyBag::GetValueText(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2484–2498

```
2486 Если (!OwnsPropertyDesc(Desc))
2488   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2491 Объявляет — FText ReturnValue;
2492 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FText, FTextProperty>(&Desc, GetValueAddress(&Desc), ReturnValue);
2493 Если (Result != EPropertyBagResult::Success)
2495   Возвращает MakeError(Result)
2497 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241831"></a>

## FInstancedPropertyBag::GetValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2500 · function

```
TValueOrError<uint8,EPropertyBagResult> FInstancedPropertyBag::GetValueEnum(const FPropertyBagPropertyDesc & Desc,const UEnum * RequestedEnum) const
```

AST · строки 2500–2508

```
2502 Объявляет — TValueOrError<int64, EPropertyBagResult> Result = GetValueEnumInt64(Desc, RequestedEnum);
2503 Если (Result.HasValue())
2505   Возвращает MakeValue(static_cast<uint8>(Result.GetValue()))
2507 Возвращает MakeError(Result.GetError())
```

<a id="sym-1241832"></a>

## FInstancedPropertyBag::GetValueEnumInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2510 · function

```
TValueOrError<int64,EPropertyBagResult> FInstancedPropertyBag::GetValueEnumInt64(const FPropertyBagPropertyDesc & Desc,const UEnum * RequestedEnum) const
```

AST · строки 2510–2524

```
2512 Если (!OwnsPropertyDesc(Desc))
2514   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2517 Объявляет — int64 ReturnValue;
2518 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsEnum(&Desc, RequestedEnum, GetValueAddress(&Desc), ReturnValue);
2519 Если (Result != EPropertyBagResult::Success)
2521   Возвращает MakeError(Result)
2523 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241833"></a>

## FInstancedPropertyBag::GetValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2526 · function

```
TValueOrError<FStructView,EPropertyBagResult> FInstancedPropertyBag::GetValueStruct(const FPropertyBagPropertyDesc & Desc,const UScriptStruct * RequestedStruct) const
```

AST · строки 2526–2540

```
2528 Если (!OwnsPropertyDesc(Desc))
2530   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2533 Объявляет — FStructView ReturnValue;
2534 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsStruct(&Desc, RequestedStruct, GetValueAddress(&Desc), ReturnValue);
2535 Если (Result != EPropertyBagResult::Success)
2537   Возвращает MakeError(Result)
2539 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241834"></a>

## FInstancedPropertyBag::GetValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2542 · function

```
TValueOrError<UObject *,EPropertyBagResult> FInstancedPropertyBag::GetValueObject(const FPropertyBagPropertyDesc & Desc,const UClass * RequestedClass) const
```

AST · строки 2542–2556

```
2544 Если (!OwnsPropertyDesc(Desc))
2546   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2549 Объявляет — UObject* ReturnValue = nullptr;
2550 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsObject(&Desc, RequestedClass, GetValueAddress(&Desc), ReturnValue);
2551 Если (Result != EPropertyBagResult::Success)
2553   Возвращает MakeError(Result)
2555 Возвращает MakeValue(ReturnValue)
```

<a id="sym-1241835"></a>

## FInstancedPropertyBag::GetValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2558 · function

```
TValueOrError<UClass *,EPropertyBagResult> FInstancedPropertyBag::GetValueClass(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2558–2577

```
2560 Если (!OwnsPropertyDesc(Desc))
2562   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2565 Объявляет — UObject* ReturnValue = nullptr;
2566 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsObject(&Desc, nullptr, GetValueAddress(&Desc), ReturnValue);
2567 Если (Result != EPropertyBagResult::Success)
2569   Возвращает MakeError(Result)
2571 Объявляет — UClass* Class = Cast<UClass>(ReturnValue);
2572 Если (Class == nullptr && ReturnValue != nullptr)
2574   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2576 Возвращает MakeValue(Class)
```

<a id="sym-1241836"></a>

## FInstancedPropertyBag::GetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2579 · function

```
TValueOrError<FSoftObjectPath,EPropertyBagResult> FInstancedPropertyBag::GetValueSoftPath(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2579–2594

```
2581 Если (!OwnsPropertyDesc(Desc))
2583   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2586 Объявляет — FSoftObjectPath ReturnValue;
2587 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsSoftPath(&Desc, GetValueAddress(&Desc), ReturnValue);
2588 Если (Result != EPropertyBagResult::Success)
2590   Возвращает MakeError(Result)
2593 Возвращает MakeValue(std::move(ReturnValue))
```

<a id="sym-1241837"></a>

## FInstancedPropertyBag::GetMutableArrayRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2596 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableArrayRef(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 2596–2616

```
2598 Если (!OwnsPropertyDesc(Desc))
2600   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2602 Вызывает check(Desc.CachedProperty)
2604 Если (Desc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
2606   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2609 Объявляет — const void* Address = GetValueAddress(&Desc);
2610 Если (Address == nullptr)
2612   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2615 Возвращает MakeValue(FPropertyBagArrayRef(Desc, Address))
```

<a id="sym-1241838"></a>

## FInstancedPropertyBag::GetArrayRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2618 · function

```
TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetArrayRef(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2618–2638

```
2620 Если (!OwnsPropertyDesc(Desc))
2622   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2624 Вызывает check(Desc.CachedProperty)
2626 Если (Desc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
2628   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2631 Объявляет — const void* Address = GetValueAddress(&Desc);
2632 Если (Address == nullptr)
2634   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2637 Возвращает MakeValue(FPropertyBagArrayRef(Desc, Address))
```

<a id="sym-1241839"></a>

## FInstancedPropertyBag::GetMutableSetRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2640 · function

```
TValueOrError<FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableSetRef(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 2640–2660

```
2642 Если (!OwnsPropertyDesc(Desc))
2644   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2646 Вызывает check(Desc.CachedProperty)
2648 Если (Desc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Set)
2650   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2653 Объявляет — const void* Address = GetValueAddress(&Desc);
2654 Если (Address == nullptr)
2656   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2659 Возвращает MakeValue(FPropertyBagSetRef(Desc, Address))
```

<a id="sym-1241840"></a>

## FInstancedPropertyBag::GetSetRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2662 · function

```
TValueOrError<const FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetSetRef(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2662–2682

```
2664 Если (!OwnsPropertyDesc(Desc))
2666   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2668 Вызывает check(Desc.CachedProperty)
2670 Если (Desc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Set)
2672   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2675 Объявляет — const void* Address = GetValueAddress(&Desc);
2676 Если (Address == nullptr)
2678   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2681 Возвращает MakeValue(FPropertyBagSetRef(Desc, Address))
```

<a id="sym-1241841"></a>

## FInstancedPropertyBag::GetMutableMapRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2684 · function

```
TValueOrError<FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableMapRef(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 2684–2704

```
2686 Если (!OwnsPropertyDesc(Desc))
2688   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2690 Вызывает check(Desc.CachedProperty)
2692 Если (Desc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Map)
2694   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2697 Объявляет — const void* Address = GetValueAddress(&Desc);
2698 Если (Address == nullptr)
2700   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2703 Возвращает MakeValue(FPropertyBagMapRef(Desc, Address))
```

<a id="sym-1241842"></a>

## FInstancedPropertyBag::GetMapRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2706 · function

```
TValueOrError<const FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMapRef(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 2706–2726

```
2708 Если (!OwnsPropertyDesc(Desc))
2710   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2712 Вызывает check(Desc.CachedProperty)
2714 Если (Desc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Map)
2716   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
2719 Объявляет — const void* Address = GetValueAddress(&Desc);
2720 Если (Address == nullptr)
2722   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
2725 Возвращает MakeValue(FPropertyBagMapRef(Desc, Address))
```

<a id="sym-1241843"></a>

## FInstancedPropertyBag::SetValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2728 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueBool(const FName Name,const bool bInValue)
```

AST · строки 2728–2732

```
2730 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2731 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(Desc, GetMutableValueAddress(Desc), bInValue ? 1 : 0)
```

<a id="sym-1241844"></a>

## FInstancedPropertyBag::SetValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2734 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt8(const FName Name,const int8 InValue)
```

AST · строки 2734–2738

```
2736 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2737 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241845"></a>

## FInstancedPropertyBag::SetValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2740 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueByte(const FName Name,const uint8 InValue)
```

AST · строки 2740–2744

```
2742 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2743 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241846"></a>

## FInstancedPropertyBag::SetValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2746 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt16(const FName Name,const int16 InValue)
```

AST · строки 2746–2750

```
2748 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2749 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241847"></a>

## FInstancedPropertyBag::SetValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2752 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueUInt16(const FName Name,const uint16 InValue)
```

AST · строки 2752–2756

```
2754 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2755 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241848"></a>

## FInstancedPropertyBag::SetValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2758 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt32(const FName Name,const int32 InValue)
```

AST · строки 2758–2762

```
2760 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2761 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241849"></a>

## FInstancedPropertyBag::SetValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2764 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueUInt32(const FName Name,const uint32 InValue)
```

AST · строки 2764–2768

```
2766 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2767 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241850"></a>

## FInstancedPropertyBag::SetValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2770 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt64(const FName Name,const int64 InValue)
```

AST · строки 2770–2774

```
2772 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2773 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241851"></a>

## FInstancedPropertyBag::SetValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2776 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueUInt64(const FName Name,const uint64 InValue)
```

AST · строки 2776–2780

```
2778 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2779 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241852"></a>

## FInstancedPropertyBag::SetValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2782 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueFloat(const FName Name,const float InValue)
```

AST · строки 2782–2786

```
2784 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2785 Возвращает UE::StructUtils::Private::SetPropertyFromDouble(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241853"></a>

## FInstancedPropertyBag::SetValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2788 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueDouble(const FName Name,const double InValue)
```

AST · строки 2788–2792

```
2790 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2791 Возвращает UE::StructUtils::Private::SetPropertyFromDouble(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241854"></a>

## FInstancedPropertyBag::SetValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2794 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueName(const FName Name,const FName InValue)
```

AST · строки 2794–2798

```
2796 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2797 Возвращает UE::StructUtils::Private::SetPropertyValue<FName, FNameProperty>(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241855"></a>

## FInstancedPropertyBag::SetValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2800 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueString(const FName Name,const FString & InValue)
```

AST · строки 2800–2804

```
2802 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2803 Возвращает UE::StructUtils::Private::SetPropertyValue<FString, FStrProperty>(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241856"></a>

## FInstancedPropertyBag::SetValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2806 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueText(const FName Name,const FText & InValue)
```

AST · строки 2806–2810

```
2808 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2809 Возвращает UE::StructUtils::Private::SetPropertyValue<FText, FTextProperty>(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241857"></a>

## FInstancedPropertyBag::SetValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2812 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueEnum(const FName Name,const int64 InValue,const UEnum * Enum)
```

AST · строки 2812–2816

```
2814 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2815 Возвращает UE::StructUtils::Private::SetPropertyValueAsEnum(Desc, GetMutableValueAddress(Desc), InValue, Enum)
```

<a id="sym-1241858"></a>

## FInstancedPropertyBag::SetValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2818 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueStruct(const FName Name,FConstStructView InValue)
```

AST · строки 2818–2822

```
2820 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2821 Возвращает UE::StructUtils::Private::SetPropertyValueAsStruct(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241859"></a>

## FInstancedPropertyBag::SetValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2824 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueObject(const FName Name,UObject * InValue)
```

AST · строки 2824–2828

```
2826 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2827 Возвращает UE::StructUtils::Private::SetPropertyValueAsObject(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241860"></a>

## FInstancedPropertyBag::SetValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2830 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueClass(const FName Name,UClass * InValue)
```

AST · строки 2830–2834

```
2832 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2833 Возвращает UE::StructUtils::Private::SetPropertyValueAsObject(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241861"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2836 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FName Name,const FSoftObjectPath & InValue)
```

AST · строки 2836–2840

```
2838 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2839 Возвращает UE::StructUtils::Private::SetPropertyValueAsSoftPath(Desc, GetMutableValueAddress(Desc), InValue)
```

<a id="sym-1241862"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2842 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FName Name,const UObject * InValue)
```

AST · строки 2842–2846

```
2844 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2845 Возвращает UE::StructUtils::Private::SetPropertyValueAsSoftPath(Desc, GetMutableValueAddress(Desc), InValue, InValue)
```

<a id="sym-1241863"></a>

## FInstancedPropertyBag::SetValueSerializedString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2848 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueSerializedString(const FName Name,const FString & InValue)
```

AST · строки 2848–2866

```
2850 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2851 Если (Desc == nullptr)
2853   Возвращает EPropertyBagResult::PropertyNotFound
2856 Объявляет — const FProperty* Property = Desc->CachedProperty;
2857 Вызывает check(Property)
2859 Если (!Property->ImportText_Direct(*InValue, GetMutableValueAddress(Desc), nullptr, PPF_None))
2861   Вызывает UE_LOGF(LogCore, Warning, "PropertyBag: Setting the value of the property '%ls' failed because the string representation provided was not accepted.", *Desc->Name.ToString())
2862   Возвращает EPropertyBagResult::TypeMismatch
2865 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241864"></a>

## FInstancedPropertyBag::SetValue

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2868 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValue(const FName Name,const FProperty * InSourceProperty,const void * InSourceContainerAddress)
```

AST · строки 2868–2890

```
2870 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
2871 Если (Desc == nullptr || InSourceProperty == nullptr || InSourceContainerAddress == nullptr)
2873   Возвращает EPropertyBagResult::PropertyNotFound
2875 Вызывает check(Desc->CachedProperty)
2877 Объявляет — void* TargetAddress = Value.GetMutableMemory() + Desc->CachedProperty->GetOffset_ForInternal();
2878 Объявляет — void const* SourceAddress = InSourceProperty->ContainerPtrToValuePtr<void>(InSourceContainerAddress);
2880 Если (InSourceProperty->GetClass() == Desc->CachedProperty->GetClass())
2882   Вызывает Desc->CachedProperty->CopyCompleteValue(TargetAddress, SourceAddress)
2884 Иначе
2886   Возвращает EPropertyBagResult::TypeMismatch
2889 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241865"></a>

## FInstancedPropertyBag::SetValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2892 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueBool(const FPropertyBagPropertyDesc & Desc,const bool bInValue)
```

AST · строки 2892–2899

```
2894 Если (!OwnsPropertyDesc(Desc))
2896   Возвращает EPropertyBagResult::PropertyNotFound
2898 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&Desc, GetMutableValueAddress(&Desc), bInValue ? 1 : 0)
```

<a id="sym-1241866"></a>

## FInstancedPropertyBag::SetValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2901 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt8(const FPropertyBagPropertyDesc & Desc,const int8 InValue)
```

AST · строки 2901–2908

```
2903 Если (!OwnsPropertyDesc(Desc))
2905   Возвращает EPropertyBagResult::PropertyNotFound
2907 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241867"></a>

## FInstancedPropertyBag::SetValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2910 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueByte(const FPropertyBagPropertyDesc & Desc,const uint8 InValue)
```

AST · строки 2910–2917

```
2912 Если (!OwnsPropertyDesc(Desc))
2914   Возвращает EPropertyBagResult::PropertyNotFound
2916 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241868"></a>

## FInstancedPropertyBag::SetValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2919 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt16(const FPropertyBagPropertyDesc & Desc,const int16 InValue)
```

AST · строки 2919–2926

```
2921 Если (!OwnsPropertyDesc(Desc))
2923   Возвращает EPropertyBagResult::PropertyNotFound
2925 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241869"></a>

## FInstancedPropertyBag::SetValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2928 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueUInt16(const FPropertyBagPropertyDesc & Desc,const uint16 InValue)
```

AST · строки 2928–2935

```
2930 Если (!OwnsPropertyDesc(Desc))
2932   Возвращает EPropertyBagResult::PropertyNotFound
2934 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241870"></a>

## FInstancedPropertyBag::SetValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2937 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt32(const FPropertyBagPropertyDesc & Desc,const int32 InValue)
```

AST · строки 2937–2944

```
2939 Если (!OwnsPropertyDesc(Desc))
2941   Возвращает EPropertyBagResult::PropertyNotFound
2943 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241871"></a>

## FInstancedPropertyBag::SetValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2946 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueUInt32(const FPropertyBagPropertyDesc & Desc,const uint32 InValue)
```

AST · строки 2946–2953

```
2948 Если (!OwnsPropertyDesc(Desc))
2950   Возвращает EPropertyBagResult::PropertyNotFound
2952 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241872"></a>

## FInstancedPropertyBag::SetValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2955 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueInt64(const FPropertyBagPropertyDesc & Desc,const int64 InValue)
```

AST · строки 2955–2962

```
2957 Если (!OwnsPropertyDesc(Desc))
2959   Возвращает EPropertyBagResult::PropertyNotFound
2961 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241873"></a>

## FInstancedPropertyBag::SetValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2964 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueUInt64(const FPropertyBagPropertyDesc & Desc,const uint64 InValue)
```

AST · строки 2964–2971

```
2966 Если (!OwnsPropertyDesc(Desc))
2968   Возвращает EPropertyBagResult::PropertyNotFound
2970 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241874"></a>

## FInstancedPropertyBag::SetValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2973 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueFloat(const FPropertyBagPropertyDesc & Desc,const float InValue)
```

AST · строки 2973–2980

```
2975 Если (!OwnsPropertyDesc(Desc))
2977   Возвращает EPropertyBagResult::PropertyNotFound
2979 Возвращает UE::StructUtils::Private::SetPropertyFromDouble(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241875"></a>

## FInstancedPropertyBag::SetValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2982 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueDouble(const FPropertyBagPropertyDesc & Desc,const double InValue)
```

AST · строки 2982–2989

```
2984 Если (!OwnsPropertyDesc(Desc))
2986   Возвращает EPropertyBagResult::PropertyNotFound
2988 Возвращает UE::StructUtils::Private::SetPropertyFromDouble(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241876"></a>

## FInstancedPropertyBag::SetValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 2991 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueName(const FPropertyBagPropertyDesc & Desc,const FName InValue)
```

AST · строки 2991–2998

```
2993 Если (!OwnsPropertyDesc(Desc))
2995   Возвращает EPropertyBagResult::PropertyNotFound
2997 Возвращает UE::StructUtils::Private::SetPropertyValue<FName, FNameProperty>(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241877"></a>

## FInstancedPropertyBag::SetValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3000 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueString(const FPropertyBagPropertyDesc & Desc,const FString & InValue)
```

AST · строки 3000–3007

```
3002 Если (!OwnsPropertyDesc(Desc))
3004   Возвращает EPropertyBagResult::PropertyNotFound
3006 Возвращает UE::StructUtils::Private::SetPropertyValue<FString, FStrProperty>(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241878"></a>

## FInstancedPropertyBag::SetValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3009 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueText(const FPropertyBagPropertyDesc & Desc,const FText & InValue)
```

AST · строки 3009–3016

```
3011 Если (!OwnsPropertyDesc(Desc))
3013   Возвращает EPropertyBagResult::PropertyNotFound
3015 Возвращает UE::StructUtils::Private::SetPropertyValue<FText, FTextProperty>(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241879"></a>

## FInstancedPropertyBag::SetValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3018 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueEnum(const FPropertyBagPropertyDesc & Desc,const int64 InValue,const UEnum * Enum)
```

AST · строки 3018–3025

```
3020 Если (!OwnsPropertyDesc(Desc))
3022   Возвращает EPropertyBagResult::PropertyNotFound
3024 Возвращает UE::StructUtils::Private::SetPropertyValueAsEnum(&Desc, GetMutableValueAddress(&Desc), InValue, Enum)
```

<a id="sym-1241880"></a>

## FInstancedPropertyBag::SetValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3027 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueStruct(const FPropertyBagPropertyDesc & Desc,FConstStructView InValue)
```

AST · строки 3027–3034

```
3029 Если (!OwnsPropertyDesc(Desc))
3031   Возвращает EPropertyBagResult::PropertyNotFound
3033 Возвращает UE::StructUtils::Private::SetPropertyValueAsStruct(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241881"></a>

## FInstancedPropertyBag::SetValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3036 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueObject(const FPropertyBagPropertyDesc & Desc,UObject * InValue)
```

AST · строки 3036–3043

```
3038 Если (!OwnsPropertyDesc(Desc))
3040   Возвращает EPropertyBagResult::PropertyNotFound
3042 Возвращает UE::StructUtils::Private::SetPropertyValueAsObject(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241882"></a>

## FInstancedPropertyBag::SetValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3045 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueClass(const FPropertyBagPropertyDesc & Desc,UClass * InValue)
```

AST · строки 3045–3052

```
3047 Если (!OwnsPropertyDesc(Desc))
3049   Возвращает EPropertyBagResult::PropertyNotFound
3051 Возвращает UE::StructUtils::Private::SetPropertyValueAsObject(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241883"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3054 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FPropertyBagPropertyDesc & Desc,const FSoftObjectPath & InValue)
```

AST · строки 3054–3061

```
3056 Если (!OwnsPropertyDesc(Desc))
3058   Возвращает EPropertyBagResult::PropertyNotFound
3060 Возвращает UE::StructUtils::Private::SetPropertyValueAsSoftPath(&Desc, GetMutableValueAddress(&Desc), InValue)
```

<a id="sym-1241884"></a>

## FInstancedPropertyBag::SetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3063 · function

```
EPropertyBagResult FInstancedPropertyBag::SetValueSoftPath(const FPropertyBagPropertyDesc & Desc,const UObject * InValue)
```

AST · строки 3063–3070

```
3065 Если (!OwnsPropertyDesc(Desc))
3067   Возвращает EPropertyBagResult::PropertyNotFound
3069 Возвращает UE::StructUtils::Private::SetPropertyValueAsSoftPath(&Desc, GetMutableValueAddress(&Desc), InValue, InValue)
```

<a id="sym-1241885"></a>

## FInstancedPropertyBag::GetMutableArrayRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3072 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableArrayRef(const FName Name)
```

AST · строки 3072–3093

```
3074 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
3075 Если (Desc == nullptr)
3077   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3079 Вызывает check(Desc->CachedProperty)
3081 Если (Desc->ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
3083   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3086 Объявляет — const void* Address = GetValueAddress(Desc);
3087 Если (Address == nullptr)
3089   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3092 Возвращает MakeValue(FPropertyBagArrayRef(*Desc, Address))
```

<a id="sym-1241886"></a>

## FInstancedPropertyBag::GetArrayRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3095 · function

```
TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FInstancedPropertyBag::GetArrayRef(const FName Name) const
```

AST · строки 3095–3116

```
3097 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
3098 Если (Desc == nullptr)
3100   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3102 Вызывает check(Desc->CachedProperty)
3104 Если (Desc->ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
3106   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3109 Объявляет — const void* Address = GetValueAddress(Desc);
3110 Если (Address == nullptr)
3112   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3115 Возвращает MakeValue(FPropertyBagArrayRef(*Desc, Address))
```

<a id="sym-1241887"></a>

## FInstancedPropertyBag::GetMutableSetRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3118 · function

```
TValueOrError<FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableSetRef(const FName Name)
```

AST · строки 3118–3139

```
3120 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
3121 Если (Desc == nullptr)
3123   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3125 Вызывает check(Desc->CachedProperty)
3127 Если (Desc->ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Set)
3129   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3132 Объявляет — const void* Address = GetValueAddress(Desc);
3133 Если (Address == nullptr)
3135   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3138 Возвращает MakeValue(FPropertyBagSetRef(*Desc, Address))
```

<a id="sym-1241888"></a>

## FInstancedPropertyBag::GetSetRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3142 · function

```
TValueOrError<const FPropertyBagSetRef,EPropertyBagResult> FInstancedPropertyBag::GetSetRef(const FName Name) const
```

AST · строки 3142–3163

```
3144 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
3145 Если (Desc == nullptr)
3147   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3149 Вызывает check(Desc->CachedProperty)
3151 Если (Desc->ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Set)
3153   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3156 Объявляет — const void* Address = GetValueAddress(Desc);
3157 Если (Address == nullptr)
3159   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3162 Возвращает MakeValue(FPropertyBagSetRef(*Desc, Address))
```

<a id="sym-1241889"></a>

## FInstancedPropertyBag::GetMutableMapRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3165 · function

```
TValueOrError<FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMutableMapRef(const FName Name)
```

AST · строки 3165–3186

```
3167 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
3168 Если (Desc == nullptr)
3170   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3172 Вызывает check(Desc->CachedProperty)
3174 Если (Desc->ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Map)
3176   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3179 Объявляет — const void* Address = GetValueAddress(Desc);
3180 Если (Address == nullptr)
3182   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3185 Возвращает MakeValue(FPropertyBagMapRef(*Desc, Address))
```

<a id="sym-1241890"></a>

## FInstancedPropertyBag::GetMapRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3188 · function

```
TValueOrError<const FPropertyBagMapRef,EPropertyBagResult> FInstancedPropertyBag::GetMapRef(const FName Name) const
```

AST · строки 3188–3209

```
3190 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByName(Name);
3191 Если (Desc == nullptr)
3193   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3195 Вызывает check(Desc->CachedProperty)
3197 Если (Desc->ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Map)
3199   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3202 Объявляет — const void* Address = GetValueAddress(Desc);
3203 Если (Address == nullptr)
3205   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3208 Возвращает MakeValue(FPropertyBagMapRef(*Desc, Address))
```

<a id="sym-1241891"></a>

## FInstancedPropertyBag::Identical

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3211 · function

```
bool FInstancedPropertyBag::Identical(const FInstancedPropertyBag * Other,const uint32 PortFlags) const
```

AST · строки 3211–3247

```
3213 Ветка препроцессора — #if WITH_EDITOR
3215   Объявляет — UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance();
3216   Если (Other && Reinstancer && Reinstancer->IsSerializingForReinstantiation())
3218     Если (const UPropertyBag* BagStruct = GetPropertyBagStruct())
3220       Объявляет — auto IsReinstanting = [Reinstancer](const UScriptStruct* Struct) { return Struct && Reinstancer->IsReinstanting(Struct); };
3224       Объявляет — TArrayView<const FPropertyBagPropertyDesc> PropertyDescs = BagStruct->PropertyDescs;
3225       Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyDescs)
3227         Если (Desc.ValueType == EPropertyBagPropertyType::Struct)
3229           Если (IsReinstanting(Cast<const UScriptStruct>(Desc.ValueTypeObject)))
3231             Возвращает false
3234         Если (Desc.KeyType == EPropertyBagPropertyType::Struct)
3236           Если (IsReinstanting(Cast<const UScriptStruct>(Desc.KeyTypeObject)))
3238             Возвращает false
3246 Возвращает Other && Value.Identical(&Other->Value, PortFlags)
```

<a id="sym-1241892"></a>

## FInstancedPropertyBag::Identical::__anonf7e86c6b0902

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3221 · function

```
FInstancedPropertyBag::Identical::__anonf7e86c6b0902(const UScriptStruct* Struct)
```

Лямбда AST · строки 3221–3223

```
3220 Захват лямбды — [Reinstancer]
3222 Возвращает Struct && Reinstancer->IsReinstanting(Struct)
```

<a id="sym-1241893"></a>

## FInstancedPropertyBag::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3249 · function

```
bool FInstancedPropertyBag::Serialize(FArchive & Ar)
```

AST · строки 3249–3435

```
3252 Операция — enum class EVersion : uint8 { InitialVersion = 0, SerializeStructSize, // -----<new versions can be added above this line>----- VersionPlusOne, LatestVersion = VersionPlusOne - 1 }
3260 Объявляет — EVersion Version = EVersion::LatestVersion;
3262 Вызывает Ar.UsingCustomVersion(FPropertyBagCustomVersion::GUID)
3264 Если (Ar.CustomVer(FPropertyBagCustomVersion::GUID) < FPropertyBagCustomVersion::ContainerTypes)
3266   Операция — Ar << Version
3269 Объявляет — UPropertyBag* BagStruct = Cast<UPropertyBag>(const_cast<UScriptStruct*>(Value.GetScriptStruct()));
3270 Объявляет — bool bHasData = (BagStruct != nullptr);
3272 Операция — Ar << bHasData
3274 Если (bHasData)
3277   Если (Ar.IsLoading())
3279     Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs;
3280     Операция — Ar << PropertyDescs
3282     Ветка препроцессора — #if WITH_EDITOR
3283       Объявляет — const UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance();
3286     Перебор — for (FPropertyBagPropertyDesc& PropDesc : PropertyDescs)
3288       Если (PropDesc.ValueTypeObject)
3290         Ветка препроцессора — #if WITH_EDITOR
3291           Если (Reinstancer && PropDesc.ValueType == EPropertyBagPropertyType::Struct)
3293             Если (const UScriptStruct* ValueStruct = Cast<const UScriptStruct>(PropDesc.ValueTypeObject); ValueStruct && Reinstancer->IsSerializingForReinstantiation())
3296               Если (const UScriptStruct* CompiledStruct = Reinstancer->GetCompiledReinstantingStruct(ValueStruct))
3298                 Записывает в PropDesc.ValueTypeObject значение CompiledStruct
3303         Вызывает Ar.Preload(const_cast<UObject*>(PropDesc.ValueTypeObject.Get()))
3305       Если (PropDesc.KeyTypeObject)
3307         Ветка препроцессора — #if WITH_EDITOR
3308           Если (Reinstancer && PropDesc.KeyType == EPropertyBagPropertyType::Struct)
3310             Если (const UScriptStruct* ValueStruct = Cast<const UScriptStruct>(PropDesc.KeyTypeObject); ValueStruct && Reinstancer->IsSerializingForReinstantiation())
3313               Если (const UScriptStruct* CompiledStruct = Reinstancer->GetCompiledReinstantingStruct(ValueStruct))
3315                 Записывает в PropDesc.KeyTypeObject значение CompiledStruct
3320         Вызывает Ar.Preload(const_cast<UObject*>(PropDesc.KeyTypeObject.Get()))
3324     Записывает в BagStruct значение const_cast<UPropertyBag*>(UPropertyBag::GetOrCreateFromDescs(PropertyDescs))
3325     Вызывает Value.InitializeAs(BagStruct)
3328     Объявляет — int32 SerialSize = 0;
3329     Если (Version >= EVersion::SerializeStructSize)
3331       Операция — Ar << SerialSize
3335     Если (BagStruct != nullptr && Value.GetMutableMemory() != nullptr)
3337       Вызывает BagStruct->SerializeItem(Ar, Value.GetMutableMemory(), /*Defaults*/nullptr)
3339     Иначе
3341       Вызывает UE_LOGF(LogCore, Warning, "Unable to create serialized UPropertyBag -> Advance %u bytes in the archive and reset to empty FInstancedPropertyBag", SerialSize)
3342       Вызывает Ar.Seek(Ar.Tell() + SerialSize)
3345   Иначе
3345     Если (Ar.IsSaving() || Ar.IsObjectReferenceCollector() || Ar.IsCountingMemory())
3347       Вызывает check(BagStruct)
3349       Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs = BagStruct->PropertyDescs;
3350       Операция — Ar << PropertyDescs
3352       Объявляет — const int64 SizeOffset = Ar.Tell();
3353       Объявляет — int32 SerialSize = 0;
3355       Операция — Ar << SerialSize
3357       Объявляет — const int64 InitialOffset = Ar.Tell();
3359       Вызывает check(Value.GetMutableMemory() != nullptr)
3360       Вызывает BagStruct->SerializeItem(Ar, Value.GetMutableMemory(), /*Defaults*/nullptr)
3362       Объявляет — const int64 FinalOffset = Ar.Tell();
3365       Вызывает Ar.Seek(SizeOffset)
3366       Записывает в SerialSize значение static_cast<int32>(FinalOffset - InitialOffset)
3367       Операция — Ar << SerialSize
3368       Вызывает Ar.Seek(FinalOffset)
3370       Ветка препроцессора — #if WITH_EDITOR
3372         Если (UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance())
3374           Если (Ar.IsSaving() && Reinstancer->IsSerializingForReinstantiation())
3376             Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyDescs)
3378               Если (Desc.ValueType == EPropertyBagPropertyType::Struct)
3380                 Если (const UScriptStruct* ValueStruct = Cast<const UScriptStruct>(Desc.ValueTypeObject); ValueStruct && Reinstancer->IsReinstanting(ValueStruct))
3383                   Вызывает Value.InitializeAs(nullptr)
3384                   Выходит из ближайшего цикла или switch — break;
3387               Если (Desc.KeyType == EPropertyBagPropertyType::Struct)
3389                 Если (const UScriptStruct* KeyStruct = Cast<const UScriptStruct>(Desc.KeyTypeObject); KeyStruct&& Reinstancer->IsReinstanting(KeyStruct))
3392                   Вызывает Value.InitializeAs(nullptr)
3393                   Выходит из ближайшего цикла или switch — break;
3401     Иначе
3414       Вызывает check(BagStruct)
3416       Объявляет — FName BagStructName = BagStruct->GetFName();
3417       Операция — Ar << BagStructName
3419       Если (Value.GetMutableMemory() != nullptr)
3421         Вызывает BagStruct->SerializeItem(Ar, Value.GetMutableMemory(), /*Defaults*/nullptr)
3425 Иначе
3427   Если (Ar.IsLoading())
3430     Вызывает Reset()
3434 Возвращает true
```

<a id="sym-1241894"></a>

## FInstancedPropertyBag::AddStructReferencedObjects

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3437 · function

```
void FInstancedPropertyBag::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 3437–3473

```
3439 Ветка препроцессора — #if WITH_EDITOR
3441   Если (UE::StructUtils::FStructReinstancer* Reinstancer = UE::StructUtils::FStructReinstancer::GetInstance())
3443     Если (UPropertyBag* BagStruct = Cast<UPropertyBag>(const_cast<UScriptStruct*>(Value.GetScriptStruct())))
3445       Объявляет — auto MarkAsRequiresReinstantiation = [Reinstancer](TObjectPtr<const UObject>& TypeObject) { const UScriptStruct* Struct = Cast<const UScriptStruct>(TypeObject); if (Struct && Reinstancer->IsReinstanting(Struct)) { Reinstancer->MarkAsRequiresReinstantiation(); // It is not necessary to change the struct to a duplicated one, but it helps with tracking mistakes and prevents memory stomps. if (const UScriptStruct* Duplicated = Reinstancer->GetDuplicatedReinstantingStruct(Struct)) { TypeObject = Duplicated; } } };
3458       Объявляет — TArrayView<FPropertyBagPropertyDesc> PropertyDescs = BagStruct->PropertyDescs;
3459       Перебор — for (FPropertyBagPropertyDesc& Desc : PropertyDescs)
3461         Если (Desc.ValueType == EPropertyBagPropertyType::Struct)
3463           Вызывает MarkAsRequiresReinstantiation(Desc.ValueTypeObject)
3465         Если (Desc.KeyType == EPropertyBagPropertyType::Struct)
3467           Вызывает MarkAsRequiresReinstantiation(Desc.KeyTypeObject)
```

<a id="sym-1241895"></a>

## FInstancedPropertyBag::AddStructReferencedObjects::__anonf7e86c6b0a02

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3446 · function

```
FInstancedPropertyBag::AddStructReferencedObjects::__anonf7e86c6b0a02(TObjectPtr<const UObject>& TypeObject)
```

Лямбда AST · строки 3446–3457

```
3445 Захват лямбды — [Reinstancer]
3447 Объявляет — const UScriptStruct* Struct = Cast<const UScriptStruct>(TypeObject);
3448 Если (Struct && Reinstancer->IsReinstanting(Struct))
3450   Вызывает Reinstancer->MarkAsRequiresReinstantiation()
3452   Если (const UScriptStruct* Duplicated = Reinstancer->GetDuplicatedReinstantingStruct(Struct))
3454     Записывает в TypeObject значение Duplicated
```

<a id="sym-1241896"></a>

## FInstancedPropertyBag::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3475 · function

```
void FInstancedPropertyBag::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 3475–3503

```
3477 Если (const UPropertyBag* BagStruct = GetPropertyBagStruct())
3479   Перебор — for (const FPropertyBagPropertyDesc& Desc : BagStruct->PropertyDescs)
3481     Если (Desc.ValueTypeObject)
3483       Вызывает OutDeps.Add(const_cast<UObject*>(Desc.ValueTypeObject.Get()))
3485     Если (Desc.KeyTypeObject)
3487       Вызывает OutDeps.Add(const_cast<UObject*>(Desc.KeyTypeObject.Get()))
3493   Цикл — for (TPropertyValueIterator<FStructProperty> It(BagStruct, Value.GetMutableMemory()); It; ++It)
3495     Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
3496     Если (UScriptStruct::ICppStructOps* CppStructOps = StructType->GetCppStructOps())
3498       Объявляет — void* StructDataPtr = const_cast<void*>(It.Value());
3499       Вызывает CppStructOps->GetPreloadDependencies(StructDataPtr, OutDeps)
```

<a id="sym-1241897"></a>

## FInstancedPropertyBag::IsPropertyNameValid

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3505 · function

```
bool FInstancedPropertyBag::IsPropertyNameValid(const FString & Name)
```

AST · строки 3505–3508

```
3507 Возвращает !Name.IsEmpty() && FName::IsValidXName(Name, UE::StructUtils::Private::Constants::MinimalInvalidNameCharacters)
```

<a id="sym-1241898"></a>

## FInstancedPropertyBag::IsPropertyNameValid

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3510 · function

```
bool FInstancedPropertyBag::IsPropertyNameValid(const FName Name)
```

AST · строки 3510–3513

```
3512 Возвращает IsPropertyNameValid(Name.ToString())
```

<a id="sym-1241899"></a>

## FInstancedPropertyBag::SanitizePropertyName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3515 · function

```
FName FInstancedPropertyBag::SanitizePropertyName(const FString & Name,const TCHAR ReplacementChar)
```

AST · строки 3515–3534

```
3517 Если (Name.IsEmpty())
3519   Возвращает FName("Property")
3522 Объявляет — FString SanitizedName = Name;
3523 Объявляет — constexpr TStringView InvalidChars = UE::StructUtils::Private::Constants::InvalidNameCharacters;
3526 Вызывает checkf(!InvalidChars.Contains(FString(1, &ReplacementChar)), TEXT("Invalid replacement character."))
3528 Перебор — for (const TCHAR Char : InvalidChars)
3530   Вызывает SanitizedName.ReplaceCharInline(Char, ReplacementChar)
3533 Возвращает FName(SanitizedName)
```

<a id="sym-1241900"></a>

## FInstancedPropertyBag::SanitizePropertyName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3536 · function

```
FName FInstancedPropertyBag::SanitizePropertyName(const FName Name,const TCHAR ReplacementChar)
```

AST · строки 3536–3539

```
3538 Возвращает SanitizePropertyName(Name.ToString(), ReplacementChar)
```

<a id="sym-1241901"></a>

## FPropertyBagArrayRef::GetValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3545 · function

```
TValueOrError<bool,EPropertyBagResult> FPropertyBagArrayRef::GetValueBool(const int32 Index) const
```

AST · строки 3545–3554

```
3547 Объявляет — int64 IntValue = 0;
3548 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsInt64(&ValueDesc, GetAddress(Index), IntValue);
3549 Если (Result != EPropertyBagResult::Success)
3551   Возвращает MakeError(Result)
3553 Возвращает MakeValue(IntValue != 0)
```

<a id="sym-1241902"></a>

## FPropertyBagArrayRef::GetNumericalValue

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3557 · function

```
TValueOrError<T,EPropertyBagResult> FPropertyBagArrayRef::GetNumericalValue(const int32 Index) const
```

AST · строки 3557–3589

```
3559 Если (std::is_floating_point_v<T>)
3561   Объявляет — double DblValue = 0.0;
3562   Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsDouble(&ValueDesc, GetAddress(Index), DblValue);
3563   Если (Result != EPropertyBagResult::Success)
3565     Возвращает MakeError(Result)
3567   Возвращает MakeValue(static_cast<T>(DblValue))
3569 Иначе
3569   Если (std::is_unsigned_v<T>)
3571     Объявляет — uint64 IntValue = 0;
3572     Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsUInt64(&ValueDesc, GetAddress(Index), IntValue);
3573     Если (Result != EPropertyBagResult::Success)
3575       Возвращает MakeError(Result)
3577     Возвращает MakeValue(static_cast<T>(IntValue))
3579   Иначе
3581     Объявляет — int64 IntValue = 0;
3582     Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyAsInt64(&ValueDesc, GetAddress(Index), IntValue);
3583     Если (Result != EPropertyBagResult::Success)
3585       Возвращает MakeError(Result)
3587     Возвращает MakeValue(static_cast<T>(IntValue))
```

<a id="sym-1241903"></a>

## FPropertyBagArrayRef::GetValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3591 · function

```
TValueOrError<int8,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt8(const int32 Index) const
```

AST · строки 3591–3594

```
3593 Возвращает GetNumericalValue<int8>(Index)
```

<a id="sym-1241904"></a>

## FPropertyBagArrayRef::GetValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3596 · function

```
TValueOrError<uint8,EPropertyBagResult> FPropertyBagArrayRef::GetValueByte(const int32 Index) const
```

AST · строки 3596–3599

```
3598 Возвращает GetNumericalValue<uint8>(Index)
```

<a id="sym-1241905"></a>

## FPropertyBagArrayRef::GetValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3601 · function

```
TValueOrError<int16,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt16(const int32 Index) const
```

AST · строки 3601–3604

```
3603 Возвращает GetNumericalValue<int16>(Index)
```

<a id="sym-1241906"></a>

## FPropertyBagArrayRef::GetValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3606 · function

```
TValueOrError<uint16,EPropertyBagResult> FPropertyBagArrayRef::GetValueUInt16(const int32 Index) const
```

AST · строки 3606–3609

```
3608 Возвращает GetNumericalValue<uint16>(Index)
```

<a id="sym-1241907"></a>

## FPropertyBagArrayRef::GetValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3611 · function

```
TValueOrError<int32,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt32(const int32 Index) const
```

AST · строки 3611–3614

```
3613 Возвращает GetNumericalValue<int32>(Index)
```

<a id="sym-1241908"></a>

## FPropertyBagArrayRef::GetValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3616 · function

```
TValueOrError<uint32,EPropertyBagResult> FPropertyBagArrayRef::GetValueUInt32(const int32 Index) const
```

AST · строки 3616–3619

```
3618 Возвращает GetNumericalValue<uint32>(Index)
```

<a id="sym-1241909"></a>

## FPropertyBagArrayRef::GetValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3621 · function

```
TValueOrError<int64,EPropertyBagResult> FPropertyBagArrayRef::GetValueInt64(const int32 Index) const
```

AST · строки 3621–3624

```
3623 Возвращает GetNumericalValue<int64>(Index)
```

<a id="sym-1241910"></a>

## FPropertyBagArrayRef::GetValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3626 · function

```
TValueOrError<uint64,EPropertyBagResult> FPropertyBagArrayRef::GetValueUInt64(const int32 Index) const
```

AST · строки 3626–3629

```
3628 Возвращает GetNumericalValue<uint64>(Index)
```

<a id="sym-1241911"></a>

## FPropertyBagArrayRef::GetValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3631 · function

```
TValueOrError<float,EPropertyBagResult> FPropertyBagArrayRef::GetValueFloat(const int32 Index) const
```

AST · строки 3631–3634

```
3633 Возвращает GetNumericalValue<float>(Index)
```

<a id="sym-1241912"></a>

## FPropertyBagArrayRef::GetValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3636 · function

```
TValueOrError<double,EPropertyBagResult> FPropertyBagArrayRef::GetValueDouble(const int32 Index) const
```

AST · строки 3636–3639

```
3638 Возвращает GetNumericalValue<double>(Index)
```

<a id="sym-1241913"></a>

## FPropertyBagArrayRef::GetValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3641 · function

```
TValueOrError<FName,EPropertyBagResult> FPropertyBagArrayRef::GetValueName(const int32 Index) const
```

AST · строки 3641–3650

```
3643 Объявляет — FName Value;
3644 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FName, FNameProperty>(&ValueDesc, GetAddress(Index), Value);
3645 Если (Result != EPropertyBagResult::Success)
3647   Возвращает MakeError(Result)
3649 Возвращает MakeValue(Value)
```

<a id="sym-1241914"></a>

## FPropertyBagArrayRef::GetValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3652 · function

```
TValueOrError<FString,EPropertyBagResult> FPropertyBagArrayRef::GetValueString(const int32 Index) const
```

AST · строки 3652–3661

```
3654 Объявляет — FString Value;
3655 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FString, FStrProperty>(&ValueDesc, GetAddress(Index), Value);
3656 Если (Result != EPropertyBagResult::Success)
3658   Возвращает MakeError(Result)
3660 Возвращает MakeValue(Value)
```

<a id="sym-1241915"></a>

## FPropertyBagArrayRef::GetValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3663 · function

```
TValueOrError<FText,EPropertyBagResult> FPropertyBagArrayRef::GetValueText(const int32 Index) const
```

AST · строки 3663–3672

```
3665 Объявляет — FText Value;
3666 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValue<FText, FTextProperty>(&ValueDesc, GetAddress(Index), Value);
3667 Если (Result != EPropertyBagResult::Success)
3669   Возвращает MakeError(Result)
3671 Возвращает MakeValue(Value)
```

<a id="sym-1241916"></a>

## FPropertyBagArrayRef::GetValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3674 · function

```
TValueOrError<uint8,EPropertyBagResult> FPropertyBagArrayRef::GetValueEnum(const int32 Index,const UEnum * RequestedEnum) const
```

AST · строки 3674–3683

```
3676 Объявляет — int64 Value;
3677 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsEnum(&ValueDesc, RequestedEnum, GetAddress(Index), Value);
3678 Если (Result != EPropertyBagResult::Success)
3680   Возвращает MakeError(Result)
3682 Возвращает MakeValue(static_cast<uint8>(Value))
```

<a id="sym-1241917"></a>

## FPropertyBagArrayRef::GetValueEnumInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3685 · function

```
TValueOrError<int64,EPropertyBagResult> FPropertyBagArrayRef::GetValueEnumInt64(const int32 Index,const UEnum * RequestedEnum) const
```

AST · строки 3685–3694

```
3687 Объявляет — int64 Value;
3688 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsEnum(&ValueDesc, RequestedEnum, GetAddress(Index), Value);
3689 Если (Result != EPropertyBagResult::Success)
3691   Возвращает MakeError(Result)
3693 Возвращает MakeValue(Value)
```

<a id="sym-1241918"></a>

## FPropertyBagArrayRef::GetValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3696 · function

```
TValueOrError<FStructView,EPropertyBagResult> FPropertyBagArrayRef::GetValueStruct(const int32 Index,const UScriptStruct * RequestedStruct) const
```

AST · строки 3696–3705

```
3698 Объявляет — FStructView Value;
3699 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsStruct(&ValueDesc, RequestedStruct, GetAddress(Index), Value);
3700 Если (Result != EPropertyBagResult::Success)
3702   Возвращает MakeError(Result)
3704 Возвращает MakeValue(Value)
```

<a id="sym-1241919"></a>

## FPropertyBagArrayRef::GetValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3707 · function

```
TValueOrError<UObject *,EPropertyBagResult> FPropertyBagArrayRef::GetValueObject(const int32 Index,const UClass * RequestedClass) const
```

AST · строки 3707–3716

```
3709 Объявляет — UObject* Value = nullptr;
3710 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsObject(&ValueDesc, RequestedClass, GetAddress(Index), Value);
3711 Если (Result != EPropertyBagResult::Success)
3713   Возвращает MakeError(Result)
3715 Возвращает MakeValue(Value)
```

<a id="sym-1241920"></a>

## FPropertyBagArrayRef::GetValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3718 · function

```
TValueOrError<UClass *,EPropertyBagResult> FPropertyBagArrayRef::GetValueClass(const int32 Index) const
```

AST · строки 3718–3732

```
3720 Объявляет — UObject* Value = nullptr;
3721 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsObject(&ValueDesc, nullptr, GetAddress(Index), Value);
3722 Если (Result != EPropertyBagResult::Success)
3724   Возвращает MakeError(Result)
3726 Объявляет — UClass* Class = Cast<UClass>(Value);
3727 Если (Class == nullptr && Value != nullptr)
3729   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3731 Возвращает MakeValue(Class)
```

<a id="sym-1241921"></a>

## FPropertyBagArrayRef::GetMutableNestedArrayRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3734 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> FPropertyBagArrayRef::GetMutableNestedArrayRef(const int32 Index) const
```

AST · строки 3734–3752

```
3736 Если (ValueDesc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
3738   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3741 Вызывает check(ValueDesc.CachedProperty)
3744 Объявляет — const void* Address = GetAddress(Index);
3745 Если (Address == nullptr)
3747   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3751 Возвращает MakeValue(FPropertyBagArrayRef(ValueDesc, Address))
```

<a id="sym-1241922"></a>

## FPropertyBagArrayRef::GetNestedArrayRef

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3754 · function

```
TValueOrError<const FPropertyBagArrayRef,EPropertyBagResult> FPropertyBagArrayRef::GetNestedArrayRef(const int32 Index) const
```

AST · строки 3754–3772

```
3756 Если (ValueDesc.ContainerTypes.GetFirstContainerType() != EPropertyBagContainerType::Array)
3758   Возвращает MakeError(EPropertyBagResult::TypeMismatch)
3761 Вызывает check(ValueDesc.CachedProperty)
3764 Объявляет — const void* Address = GetAddress(Index);
3765 Если (Address == nullptr)
3767   Возвращает MakeError(EPropertyBagResult::PropertyNotFound)
3771 Возвращает MakeValue(FPropertyBagArrayRef(ValueDesc, Address))
```

<a id="sym-1241923"></a>

## FPropertyBagArrayRef::GetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3774 · function

```
TValueOrError<FSoftObjectPath,EPropertyBagResult> FPropertyBagArrayRef::GetValueSoftPath(const int32 Index) const
```

AST · строки 3774–3783

```
3776 Объявляет — FSoftObjectPath ReturnValue;
3777 Объявляет — const EPropertyBagResult Result = UE::StructUtils::Private::GetPropertyValueAsSoftPath(&ValueDesc, GetAddress(Index), ReturnValue);
3778 Если (Result != EPropertyBagResult::Success)
3780   Возвращает MakeError(Result)
3782 Возвращает MakeValue(std::move(ReturnValue))
```

<a id="sym-1241924"></a>

## FPropertyBagArrayRef::SetValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3785 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueBool(const int32 Index,const bool bInValue)
```

AST · строки 3785–3788

```
3787 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&ValueDesc, GetMutableAddress(Index), bInValue ? 1 : 0)
```

<a id="sym-1241925"></a>

## FPropertyBagArrayRef::SetValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3790 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueInt8(const int32 Index,const int8 InValue)
```

AST · строки 3790–3793

```
3792 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241926"></a>

## FPropertyBagArrayRef::SetValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3795 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueByte(const int32 Index,const uint8 InValue)
```

AST · строки 3795–3798

```
3797 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241927"></a>

## FPropertyBagArrayRef::SetValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3800 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueInt16(const int32 Index,const int16 InValue)
```

AST · строки 3800–3803

```
3802 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241928"></a>

## FPropertyBagArrayRef::SetValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3805 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueUInt16(const int32 Index,const uint16 InValue)
```

AST · строки 3805–3808

```
3807 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241929"></a>

## FPropertyBagArrayRef::SetValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3810 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueInt32(const int32 Index,const int32 InValue)
```

AST · строки 3810–3813

```
3812 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241930"></a>

## FPropertyBagArrayRef::SetValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3815 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueUInt32(const int32 Index,const uint32 InValue)
```

AST · строки 3815–3818

```
3817 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241931"></a>

## FPropertyBagArrayRef::SetValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3820 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueInt64(const int32 Index,const int64 InValue)
```

AST · строки 3820–3823

```
3822 Возвращает UE::StructUtils::Private::SetPropertyFromInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241932"></a>

## FPropertyBagArrayRef::SetValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3825 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueUInt64(const int32 Index,const uint64 InValue)
```

AST · строки 3825–3828

```
3827 Возвращает UE::StructUtils::Private::SetPropertyFromUInt64(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241933"></a>

## FPropertyBagArrayRef::SetValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3830 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueFloat(const int32 Index,const float InValue)
```

AST · строки 3830–3833

```
3832 Возвращает UE::StructUtils::Private::SetPropertyFromDouble(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241934"></a>

## FPropertyBagArrayRef::SetValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3835 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueDouble(const int32 Index,const double InValue)
```

AST · строки 3835–3838

```
3837 Возвращает UE::StructUtils::Private::SetPropertyFromDouble(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241935"></a>

## FPropertyBagArrayRef::SetValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3840 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueName(const int32 Index,const FName InValue)
```

AST · строки 3840–3843

```
3842 Возвращает UE::StructUtils::Private::SetPropertyValue<FName, FNameProperty>(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241936"></a>

## FPropertyBagArrayRef::SetValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3845 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueString(const int32 Index,const FString & InValue)
```

AST · строки 3845–3848

```
3847 Возвращает UE::StructUtils::Private::SetPropertyValue<FString, FStrProperty>(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241937"></a>

## FPropertyBagArrayRef::SetValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3850 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueText(const int32 Index,const FText & InValue)
```

AST · строки 3850–3853

```
3852 Возвращает UE::StructUtils::Private::SetPropertyValue<FText, FTextProperty>(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241938"></a>

## FPropertyBagArrayRef::SetValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3855 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueEnum(const int32 Index,const int64 InValue,const UEnum * Enum)
```

AST · строки 3855–3858

```
3857 Возвращает UE::StructUtils::Private::SetPropertyValueAsEnum(&ValueDesc, GetMutableAddress(Index), InValue, Enum)
```

<a id="sym-1241939"></a>

## FPropertyBagArrayRef::SetValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3860 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueStruct(const int32 Index,FConstStructView InValue)
```

AST · строки 3860–3863

```
3862 Возвращает UE::StructUtils::Private::SetPropertyValueAsStruct(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241940"></a>

## FPropertyBagArrayRef::SetValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3865 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueObject(const int32 Index,UObject * InValue)
```

AST · строки 3865–3868

```
3867 Возвращает UE::StructUtils::Private::SetPropertyValueAsObject(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241941"></a>

## FPropertyBagArrayRef::SetValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3870 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueClass(const int32 Index,UClass * InValue)
```

AST · строки 3870–3873

```
3872 Возвращает UE::StructUtils::Private::SetPropertyValueAsObject(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241942"></a>

## FPropertyBagArrayRef::SetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3875 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueSoftPath(const int32 Index,const FSoftObjectPath & InValue)
```

AST · строки 3875–3878

```
3877 Возвращает UE::StructUtils::Private::SetPropertyValueAsSoftPath(&ValueDesc, GetMutableAddress(Index), InValue)
```

<a id="sym-1241943"></a>

## FPropertyBagArrayRef::SetValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3880 · function

```
EPropertyBagResult FPropertyBagArrayRef::SetValueSoftPath(const int32 Index,const UObject * InValue)
```

AST · строки 3880–3883

```
3882 Возвращает UE::StructUtils::Private::SetPropertyValueAsSoftPath(&ValueDesc, GetMutableAddress(Index), InValue, InValue)
```

<a id="sym-1241944"></a>

## FPropertyBagSetRef::AddValueBool

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3889 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueBool(const bool bInValue)
```

AST · строки 3889–3892

```
3891 Возвращает ValueDesc.IsNumericType() ? Add(bInValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241945"></a>

## FPropertyBagSetRef::AddValueInt8

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3894 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueInt8(const int8 InValue)
```

AST · строки 3894–3897

```
3896 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241946"></a>

## FPropertyBagSetRef::AddValueByte

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3899 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueByte(const uint8 InValue)
```

AST · строки 3899–3902

```
3901 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241947"></a>

## FPropertyBagSetRef::AddValueInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3904 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueInt16(const int16 InValue)
```

AST · строки 3904–3907

```
3906 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241948"></a>

## FPropertyBagSetRef::AddValueUInt16

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3909 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueUInt16(const uint16 InValue)
```

AST · строки 3909–3912

```
3911 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241949"></a>

## FPropertyBagSetRef::AddValueInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3914 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueInt32(const int32 InValue)
```

AST · строки 3914–3917

```
3916 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241950"></a>

## FPropertyBagSetRef::AddValueUInt32

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3919 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueUInt32(const uint32 InValue)
```

AST · строки 3919–3922

```
3921 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241951"></a>

## FPropertyBagSetRef::AddValueInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3924 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueInt64(const int64 InValue)
```

AST · строки 3924–3927

```
3926 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241952"></a>

## FPropertyBagSetRef::AddValueUInt64

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3929 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueUInt64(const uint64 InValue)
```

AST · строки 3929–3932

```
3931 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241953"></a>

## FPropertyBagSetRef::AddValueFloat

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3934 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueFloat(const float InValue)
```

AST · строки 3934–3937

```
3936 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241954"></a>

## FPropertyBagSetRef::AddValueDouble

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3939 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueDouble(const double InValue)
```

AST · строки 3939–3942

```
3941 Возвращает ValueDesc.IsNumericType() ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241955"></a>

## FPropertyBagSetRef::AddValueName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3944 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueName(const FName InValue)
```

AST · строки 3944–3947

```
3946 Возвращает ValueDesc.ValueType == EPropertyBagPropertyType::Name ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241956"></a>

## FPropertyBagSetRef::AddValueString

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3949 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueString(const FString & InValue)
```

AST · строки 3949–3952

```
3951 Возвращает ValueDesc.ValueType == EPropertyBagPropertyType::String ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241957"></a>

## FPropertyBagSetRef::AddValueText

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3954 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueText(const FText & InValue)
```

AST · строки 3954–3957

```
3956 Возвращает ValueDesc.ValueType == EPropertyBagPropertyType::Text ? Add(InValue) : EPropertyBagResult::TypeMismatch
```

<a id="sym-1241958"></a>

## FPropertyBagSetRef::AddValueEnum

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3959 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueEnum(const int64 InValue,const UEnum * Enum)
```

AST · строки 3959–3991

```
3961 Если (ValueDesc.ValueType != EPropertyBagPropertyType::Enum)
3963   Возвращает EPropertyBagResult::TypeMismatch
3966 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(ValueDesc.CachedProperty))
3968   Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
3969   Вызывает check(UnderlyingProperty)
3971   Если (Enum != EnumProperty->GetEnum())
3973     Возвращает EPropertyBagResult::TypeMismatch
3976   Возвращает Add(InValue)
3978 Иначе
3978   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(ValueDesc.CachedProperty))
3980     Если (Enum != ByteProperty->Enum)
3982       Возвращает EPropertyBagResult::TypeMismatch
3985     Возвращает Add(InValue)
3987   Иначе
3989     Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-1241959"></a>

## FPropertyBagSetRef::AddValueStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 3993 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueStruct(FConstStructView InValue)
```

AST · строки 3993–4007

```
3995 Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(ValueDesc.CachedProperty);
3996 Вызывает check(StructProperty->Struct)
3998 Если (InValue.IsValid())
4000   Если (InValue.GetScriptStruct() != StructProperty->Struct)
4002     Возвращает EPropertyBagResult::TypeMismatch
4006 Возвращает Add(InValue.GetMemory())
```

<a id="sym-1241960"></a>

## FPropertyBagSetRef::AddValueObject

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4009 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueObject(UObject * InValue)
```

AST · строки 4009–4054

```
4011 Если (ValueDesc.ValueType != EPropertyBagPropertyType::Object && ValueDesc.ValueType != EPropertyBagPropertyType::SoftObject && ValueDesc.ValueType != EPropertyBagPropertyType::Class && ValueDesc.ValueType != EPropertyBagPropertyType::SoftClass)
4016   Возвращает EPropertyBagResult::TypeMismatch
4019 Объявляет — const FObjectPropertyBase* ObjectProperty = CastFieldChecked<FObjectPropertyBase>(ValueDesc.CachedProperty);
4020 Вызывает check(ObjectProperty->PropertyClass)
4021 Вызывает check(ValueDesc.ValueTypeObject)
4023 Если (ValueDesc.ValueType == EPropertyBagPropertyType::Object || ValueDesc.ValueType == EPropertyBagPropertyType::SoftObject)
4026   Если (InValue && UE::StructUtils::Private::CanCastTo(InValue->GetClass(), ObjectProperty->PropertyClass) == false)
4028     Возвращает EPropertyBagResult::TypeMismatch
4031 Иначе
4033   Объявляет — const UClass* Class = Cast<UClass>(InValue);
4034   Объявляет — const UClass* PropClass = nullptr;
4036   Если (const FClassProperty* ClassProperty = CastFieldChecked<FClassProperty>(ValueDesc.CachedProperty))
4038     Записывает в PropClass значение ClassProperty->MetaClass
4040   Иначе
4040     Если (const FSoftClassProperty* SoftClassProperty = CastFieldChecked<FSoftClassProperty>(ValueDesc.CachedProperty))
4042       Записывает в PropClass значение SoftClassProperty->MetaClass
4045   Если (!Class || !PropClass || !Class->IsChildOf(PropClass))
4047     Возвращает EPropertyBagResult::TypeMismatch
4051 Вызывает Add(InValue)
4053 Возвращает EPropertyBagResult::Success
```

<a id="sym-1241961"></a>

## FPropertyBagSetRef::AddValueClass

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4056 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueClass(UClass * InValue)
```

Возвращает результат AddValueObject с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4056–4059

```
4058 Возвращает AddValueObject(InValue)
```

<a id="sym-1241962"></a>

## FPropertyBagSetRef::AddValueSoftPath

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4061 · function

```
EPropertyBagResult FPropertyBagSetRef::AddValueSoftPath(const FSoftObjectPath & InValue)
```

AST · строки 4061–4070

```
4063 Если (ValueDesc.ValueType != EPropertyBagPropertyType::SoftObject && ValueDesc.ValueType != EPropertyBagPropertyType::SoftClass)
4066   Возвращает EPropertyBagResult::TypeMismatch
4069 Возвращает Add(InValue)
```

<a id="sym-1241963"></a>

## UPropertyBag::SanitizePropertyDescs

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4082 · function

```
TArray<FPropertyBagPropertyDesc> UPropertyBag::SanitizePropertyDescs(const TArrayView<const FPropertyBagPropertyDesc> PropertyDescs)
```

AST · строки 4082–4147

```
4084 Объявляет — TArray<FPropertyBagPropertyDesc> Result = TArray<FPropertyBagPropertyDesc>(PropertyDescs.GetData(), PropertyDescs.Num());
4087 Объявляет — auto CheckType = [](const FName PropertyName, EPropertyBagPropertyType InType, TObjectPtr<const UObject>& InOutTypeObject) { if (InType == EPropertyBagPropertyType::Struct) { if (InOutTypeObject == nullptr || InOutTypeObject->GetClass()->IsChildOf(UScriptStruct::StaticClass()) == false) { UE_LOGF(LogCore, Warning, "PropertyBag: Struct property '%ls' is missing type.", *PropertyName.ToString()); InOutTypeObject = FPropertyBagMissingStruct::StaticStruct(); } } else if (InType == EPropertyBagPropertyType::Enum) { if (InOutTypeObject == nullptr || InOutTypeObject->GetClass()->IsChildOf(UEnum::StaticClass()) == false) { UE_LOGF(LogCore, Warning, "PropertyBag: Enum property '%ls' is missing type.", *PropertyName.ToString()); InOutTypeObject = StaticEnum<EPropertyBagMissingEnum>(); } } else if (InType == EPropertyBagPropertyType::Object || InType == EPropertyBagPropertyType::SoftObject) { if (InOutTypeObject == nullptr) { UE_LOGF(LogCore, Warning, "PropertyBag: Object property '%ls' is missing type.", *PropertyName.ToString()); InOutTypeObject = UPropertyBagMissingObject::StaticClass(); } } else if (InType == EPropertyBagPropertyType::Class || InType == EPropertyBagPropertyType::SoftClass) { if (InOutTypeObject == nullptr || InOutTypeObject->GetClass()->IsChildOf(UClass::StaticClass()) == false) { UE_LOGF(LogCore, Warning, "PropertyBag: Class property '%ls' is missing type.", *PropertyName.ToString()); InOutTypeObject = UPropertyBagMissingObject::StaticClass(); } } else { InOutTypeObject = nullptr; } };
4127 Перебор — for (FPropertyBagPropertyDesc& Desc : Result)
4129   Вызывает CheckType(Desc.Name, Desc.ValueType, Desc.ValueTypeObject)
4131   Если (Desc.KeyType != EPropertyBagPropertyType::None)
4133     Вызывает CheckType(Desc.Name, Desc.KeyType, Desc.KeyTypeObject)
4138 Цикл — for (int32 Index = 0; Index < Result.Num() - 1; Index++)
4140   Вызывает UE::StructUtils::Private::RemovePropertyByName(Result, Result[Index].Name, Index + 1)
4144 Вызывает Result.RemoveAll([](const FPropertyBagPropertyDesc& Desc) { return Desc.ValueType == EPropertyBagPropertyType::None; })
4146 Возвращает Result
```

<a id="sym-1241964"></a>

## UPropertyBag::SanitizePropertyDescs::__anonf7e86c6b0b02

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4088 · function

```
UPropertyBag::SanitizePropertyDescs::__anonf7e86c6b0b02(const FName PropertyName, EPropertyBagPropertyType InType, TObjectPtr<const UObject>& InOutTypeObject)
```

Лямбда AST · строки 4088–4125

```
4087 Захват лямбды — []
4089 Если (InType == EPropertyBagPropertyType::Struct)
4091   Если (InOutTypeObject == nullptr || InOutTypeObject->GetClass()->IsChildOf(UScriptStruct::StaticClass()) == false)
4093     Вызывает UE_LOGF(LogCore, Warning, "PropertyBag: Struct property '%ls' is missing type.", *PropertyName.ToString())
4094     Записывает в InOutTypeObject значение FPropertyBagMissingStruct::StaticStruct()
4097 Иначе
4097   Если (InType == EPropertyBagPropertyType::Enum)
4099     Если (InOutTypeObject == nullptr || InOutTypeObject->GetClass()->IsChildOf(UEnum::StaticClass()) == false)
4101       Вызывает UE_LOGF(LogCore, Warning, "PropertyBag: Enum property '%ls' is missing type.", *PropertyName.ToString())
4102       Записывает в InOutTypeObject значение StaticEnum<EPropertyBagMissingEnum>()
4105   Иначе
4105     Если (InType == EPropertyBagPropertyType::Object || InType == EPropertyBagPropertyType::SoftObject)
4107       Если (InOutTypeObject == nullptr)
4109         Вызывает UE_LOGF(LogCore, Warning, "PropertyBag: Object property '%ls' is missing type.", *PropertyName.ToString())
4110         Записывает в InOutTypeObject значение UPropertyBagMissingObject::StaticClass()
4113     Иначе
4113       Если (InType == EPropertyBagPropertyType::Class || InType == EPropertyBagPropertyType::SoftClass)
4115         Если (InOutTypeObject == nullptr || InOutTypeObject->GetClass()->IsChildOf(UClass::StaticClass()) == false)
4117           Вызывает UE_LOGF(LogCore, Warning, "PropertyBag: Class property '%ls' is missing type.", *PropertyName.ToString())
4118           Записывает в InOutTypeObject значение UPropertyBagMissingObject::StaticClass()
4121       Иначе
4123         Записывает в InOutTypeObject значение nullptr
```

<a id="sym-1241965"></a>

## UPropertyBag::SanitizePropertyDescs::__anonf7e86c6b0c02

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4144 · function

```
UPropertyBag::SanitizePropertyDescs::__anonf7e86c6b0c02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 4144–4144

```
4144 Захват лямбды — []
4144 Возвращает Desc.ValueType == EPropertyBagPropertyType::None
```

<a id="sym-1241966"></a>

## UPropertyBag::GetOrCreateFromDescs

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4149 · function

```
const UPropertyBag * UPropertyBag::GetOrCreateFromDescs(const TConstArrayView<FPropertyBagPropertyDesc> InPropertyDescs,const TCHAR * PrefixName)
```

AST · строки 4149–4214

```
4151 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs = SanitizePropertyDescs(InPropertyDescs);
4152 Объявляет — const uint64 BagHash = UE::StructUtils::CalcPropertyDescArrayHash(PropertyDescs);
4153 Объявляет — const FString ScriptStructName = PrefixName == nullptr ? FString::Printf(TEXT("PropertyBag_%llx"), BagHash) : FString::Printf(TEXT("%s_%llx"), PrefixName, BagHash);
4159 Объявляет — UE::TScopeLock ScopeLock(UE::StructUtils::Private::GPropertyBagLock);
4164 Если (UObject* ExistingObject = StaticFindObjectFastInternal(UPropertyBag::StaticClass(), GetTransientPackage(), *ScriptStructName, EFindObjectFlags::ExactClass, RF_NoFlags, EInternalObjectFlags::None))
4166   Если (const UPropertyBag* ExistingBag = Cast<UPropertyBag>(ExistingObject))
4168     Возвращает ExistingBag
4172 Объявляет — UPropertyBag* NewBag = NewObject<UPropertyBag>(GetTransientPackage(), *ScriptStructName, RF_Standalone | RF_Transient);
4174 Записывает в NewBag->PropertyDescs значение MoveTemp(PropertyDescs)
4177 Цикл — for (int32 DescIndex = NewBag->PropertyDescs.Num() - 1; DescIndex >= 0; DescIndex--)
4179   Объявляет — FPropertyBagPropertyDesc& Desc = NewBag->PropertyDescs[DescIndex];
4182   Если (!Desc.ID.IsValid())
4184     Записывает в Desc.ID значение FGuid::NewGuid()
4187   Если (FProperty* NewProperty = UE::StructUtils::Private::CreatePropertyFromDesc(Desc, NewBag))
4189     Ветка препроцессора — #if WITH_EDITORONLY_DATA
4191       Перебор — for (const FPropertyBagPropertyDescMetaData& PropertyDescMetaData : Desc.MetaData)
4193         Вызывает NewProperty->SetMetaData(*PropertyDescMetaData.Key.ToString(), *PropertyDescMetaData.Value)
4196     Вызывает NewProperty->SetPropertyFlags((EPropertyFlags)Desc.PropertyFlags)
4197     Вызывает NewBag->AddCppProperty(NewProperty)
4198     Записывает в Desc.CachedProperty значение NewProperty
4199     Записывает в Desc.CachedIndex значение DescIndex
4208 Вызывает NewBag->SetSuperStruct(nullptr)
4210 Вызывает NewBag->Bind()
4211 Вызывает NewBag->StaticLink(/*RelinkExistingProperties*/true)
4213 Возвращает NewBag
```

<a id="sym-1241967"></a>

## UPropertyBag::Link

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4216 · function

```
void UPropertyBag::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 4216–4225

```
4218 Вызывает Super::Link(Ar, bRelinkExistingProperties)
4224 Записывает в StructFlags значение static_cast<EStructFlags>(StructFlags & ~(STRUCT_ZeroConstructor | STRUCT_NoDestructor | STRUCT_IsPlainOldData))
```

<a id="sym-1241968"></a>

## UPropertyBag::ContainsUserDefinedStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4228 · function

```
bool UPropertyBag::ContainsUserDefinedStruct(const UUserDefinedStruct * UserDefinedStruct) const
```

AST · строки 4228–4269

```
4230 Если (!UserDefinedStruct)
4232   Возвращает false
4235 Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyDescs)
4237   Если (Desc.ValueType == EPropertyBagPropertyType::Struct)
4239     Если (const UUserDefinedStruct* OwnedUserDefinedStruct = Cast<UUserDefinedStruct>(Desc.ValueTypeObject))
4241       Если (OwnedUserDefinedStruct == UserDefinedStruct || OwnedUserDefinedStruct->PrimaryStruct == UserDefinedStruct || OwnedUserDefinedStruct == UserDefinedStruct->PrimaryStruct || (OwnedUserDefinedStruct->PrimaryStruct == UserDefinedStruct->PrimaryStruct && OwnedUserDefinedStruct->PrimaryStruct != nullptr) )
4248         Возвращает true
4252   Если (Desc.KeyType == EPropertyBagPropertyType::Struct)
4254     Если (const UUserDefinedStruct* OwnedUserDefinedStruct = Cast<UUserDefinedStruct>(Desc.KeyTypeObject))
4256       Если (OwnedUserDefinedStruct == UserDefinedStruct || OwnedUserDefinedStruct->PrimaryStruct == UserDefinedStruct || OwnedUserDefinedStruct == UserDefinedStruct->PrimaryStruct || (OwnedUserDefinedStruct->PrimaryStruct == UserDefinedStruct->PrimaryStruct && OwnedUserDefinedStruct->PrimaryStruct != nullptr) )
4263         Возвращает true
4268 Возвращает false
```

<a id="sym-1241969"></a>

## UPropertyBag::DecrementRefCount

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4272 · function

```
void UPropertyBag::DecrementRefCount() const
```

AST · строки 4272–4290

```
4277 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
4289 Операция — ;
```

<a id="sym-1241970"></a>

## UPropertyBag::IncrementRefCount

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4292 · function

```
void UPropertyBag::IncrementRefCount() const
```

AST · строки 4292–4313

```
4297 Объявляет — UPropertyBag* NonConstThis = const_cast<UPropertyBag*>(this);
4299 Объявляет — const int32 OldCount = AutoRTFM::Open([&] { return NonConstThis->RefCount.fetch_add(1, std::memory_order_acq_rel); });
4304 Вложенное определение — UE_AUTORTFM_ONABORT(NonConstThis)
4307 Операция — ;
4309 Если (OldCount == 0)
4311   Вызывает NonConstThis->AddToRoot()
```

<a id="sym-1241971"></a>

## UPropertyBag::IncrementRefCount::__anonf7e86c6b0d02

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4300 · function

```
UPropertyBag::IncrementRefCount::__anonf7e86c6b0d02
```

Лямбда AST · строки 4300–4302

```
4299 Захват лямбды — [&]
4301 Возвращает NonConstThis->RefCount.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-1241972"></a>

## UPropertyBag::InitializeStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4315 · function

```
void UPropertyBag::InitializeStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 4315–4320

```
4317 Вызывает Super::InitializeStruct(Dest, ArrayDim)
4319 Вызывает IncrementRefCount()
```

<a id="sym-1241973"></a>

## UPropertyBag::DestroyStruct

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4322 · function

```
void UPropertyBag::DestroyStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 4322–4327

```
4324 Вызывает Super::DestroyStruct(Dest, ArrayDim)
4326 Вызывает DecrementRefCount()
```

<a id="sym-1241974"></a>

## UPropertyBag::FinishDestroy

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4329 · function

```
void UPropertyBag::FinishDestroy()
```

AST · строки 4329–4338

```
4331 Объявляет — const int32 Count = RefCount.load();
4332 Если (Count > 0 && !IsEngineExitRequested())
4334   Вызывает UE_LOGF(LogCore, Error, "PropertyBag: Expecting RefCount to be zero on destructor, but it is %d.", Count)
4337 Вызывает Super::FinishDestroy()
```

<a id="sym-1241975"></a>

## UPropertyBag::FindPropertyDescByID

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4340 · function

```
const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByID(const FGuid ID) const
```

AST · строки 4340–4343

```
4342 Возвращает PropertyDescs.FindByPredicate([&ID](const FPropertyBagPropertyDesc& Desc) { return Desc.ID == ID; })
```

<a id="sym-1241976"></a>

## UPropertyBag::FindPropertyDescByID::__anonf7e86c6b0e02

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4342 · function

```
UPropertyBag::FindPropertyDescByID::__anonf7e86c6b0e02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 4342–4342

```
4342 Захват лямбды — [&ID]
4342 Возвращает Desc.ID == ID
```

<a id="sym-1241977"></a>

## UPropertyBag::FindPropertyDescByName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4345 · function

```
const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByName(const FName Name) const
```

AST · строки 4345–4348

```
4347 Возвращает PropertyDescs.FindByPredicate([&Name](const FPropertyBagPropertyDesc& Desc) { return Desc.Name == Name; })
```

<a id="sym-1241978"></a>

## UPropertyBag::FindPropertyDescByName::__anonf7e86c6b0f02

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4347 · function

```
UPropertyBag::FindPropertyDescByName::__anonf7e86c6b0f02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 4347–4347

```
4347 Захват лямбды — [&Name]
4347 Возвращает Desc.Name == Name
```

<a id="sym-1241979"></a>

## UPropertyBag::FindPropertyDescByPropertyName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4350 · function

```
const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByPropertyName(const FName PropertyName) const
```

AST · строки 4350–4353

```
4352 Возвращает PropertyDescs.FindByPredicate([&PropertyName](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty && Desc.CachedProperty->GetFName() == PropertyName; })
```

<a id="sym-1241980"></a>

## UPropertyBag::FindPropertyDescByPropertyName::__anonf7e86c6b1002

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4352 · function

```
UPropertyBag::FindPropertyDescByPropertyName::__anonf7e86c6b1002(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 4352–4352

```
4352 Захват лямбды — [&PropertyName]
4352 Возвращает Desc.CachedProperty && Desc.CachedProperty->GetFName() == PropertyName
```

<a id="sym-1241981"></a>

## UPropertyBag::FindPropertyDescByProperty

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4355 · function

```
const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByProperty(const FProperty * Property) const
```

AST · строки 4355–4358

```
4357 Возвращает Property ? PropertyDescs.FindByPredicate([&Property](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty == Property; }) : nullptr
```

<a id="sym-1241982"></a>

## UPropertyBag::FindPropertyDescByProperty::__anonf7e86c6b1102

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4357 · function

```
UPropertyBag::FindPropertyDescByProperty::__anonf7e86c6b1102(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 4357–4357

```
4357 Захват лямбды — [&Property]
4357 Возвращает Desc.CachedProperty == Property
```

<a id="sym-1241983"></a>

## UPropertyBag::FindPropertyDescByIndex

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4360 · function

```
const FPropertyBagPropertyDesc * UPropertyBag::FindPropertyDescByIndex(const int32 Index) const
```

AST · строки 4360–4363

```
4362 Возвращает PropertyDescs.IsValidIndex(Index) ? &PropertyDescs[Index] : nullptr
```

<a id="sym-1241984"></a>

## UPropertyBag::OwnsPropertyDesc

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4365 · function

```
bool UPropertyBag::OwnsPropertyDesc(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 4365–4370

```
4367 Объявляет — const FPropertyBagPropertyDesc* StartDesc = PropertyDescs.GetData();
4368 Объявляет — const FPropertyBagPropertyDesc* EndDesc = StartDesc + PropertyDescs.Num();
4369 Возвращает &Desc >= StartDesc && &Desc < EndDesc
```

<a id="sym-1241985"></a>

## UPropertyBag::FindPropertyNameFromGuid

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4372 · function

```
FName UPropertyBag::FindPropertyNameFromGuid(const FGuid & PropertyID) const
```

AST · строки 4372–4376

```
4374 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByID(PropertyID);
4375 Возвращает Desc ? Desc->Name : FName()
```

<a id="sym-1241986"></a>

## UPropertyBag::FindPropertyGuidFromName

Source/Runtime/CoreUObject/Private/StructUtils/PropertyBag.cpp, строка 4378 · function

```
FGuid UPropertyBag::FindPropertyGuidFromName(const FName PropertyName) const
```

AST · строки 4378–4382

```
4380 Объявляет — const FPropertyBagPropertyDesc* Desc = FindPropertyDescByPropertyName(PropertyName);
4381 Возвращает Desc ? Desc->ID : FGuid()
```

<a id="sym-1241987"></a>

## FConstSharedStruct::Identical

Source/Runtime/CoreUObject/Private/StructUtils/SharedStruct.cpp, строка 8 · function

```
bool FConstSharedStruct::Identical(const FConstSharedStruct * Other,uint32 PortFlags) const
```

AST · строки 8–14

```
11 Возвращает Other != nullptr && GetMemory() == Other->GetMemory() && GetScriptStruct() == Other->GetScriptStruct()
```

<a id="sym-1241988"></a>

## FConstSharedStruct::AddStructReferencedObjects

Source/Runtime/CoreUObject/Private/StructUtils/SharedStruct.cpp, строка 16 · function

```
void FConstSharedStruct::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 16–22

```
18 Если (auto* Struct = GetScriptStructPtr(); Struct && *Struct)
20   Вызывает Collector.AddReferencedObjects(*Struct, const_cast<uint8*>(GetMemory()))
```

<a id="sym-1241989"></a>

## FSharedStruct::Identical

Source/Runtime/CoreUObject/Private/StructUtils/SharedStruct.cpp, строка 26 · function

```
bool FSharedStruct::Identical(const FSharedStruct * Other,uint32 PortFlags) const
```

AST · строки 26–32

```
29 Возвращает Other != nullptr && GetMemory() == Other->GetMemory() && GetScriptStruct() == Other->GetScriptStruct()
```

<a id="sym-1241990"></a>

## FSharedStruct::AddStructReferencedObjects

Source/Runtime/CoreUObject/Private/StructUtils/SharedStruct.cpp, строка 34 · function

```
void FSharedStruct::AddStructReferencedObjects(class FReferenceCollector & Collector) const
```

AST · строки 34–40

```
36 Если (auto* Struct = GetScriptStructPtr(); Struct && *Struct)
38   Вызывает Collector.AddReferencedObjects(*Struct, const_cast<uint8*>(GetMemory()))
```

<a id="sym-1241991"></a>

## UE::StructUtils::FStructReinstancer::GetInstance

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 20 · function

```
FStructReinstancer * UE::StructUtils::FStructReinstancer::GetInstance()
```

AST · строки 20–23

```
22 Возвращает Private::CurrentReinstancer
```

<a id="sym-1241992"></a>

## UE::StructUtils::FStructReinstancer::AddStruct

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 25 · function

```
void UE::StructUtils::FStructReinstancer::AddStruct(TNotNull<const UScriptStruct * > Original,TNotNull<const UScriptStruct * > Duplicated)
```

Передаёт управление StructuresToReinstantiate.Emplace с аргументами Original, Duplicated, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает StructuresToReinstantiate.Emplace(Original, Duplicated, nullptr)
```

<a id="sym-1241993"></a>

## UE::StructUtils::FStructReinstancer::SetCompiledStruct

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 30 · function

```
void UE::StructUtils::FStructReinstancer::SetCompiledStruct(TNotNull<const UScriptStruct * > Original,TNotNull<const UScriptStruct * > NewStruct)
```

AST · строки 30–41

```
32 Объявляет — FStruct* Found = StructuresToReinstantiate.FindByPredicate( [Original](const FStruct& Other) { return Other.Original == Original; });
37 Если (ensure(Found))
39   Записывает в Found->New значение NewStruct
```

<a id="sym-1241994"></a>

## UE::StructUtils::FStructReinstancer::SetCompiledStruct::__anon236d095f0102

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 34 · function

```
UE::StructUtils::FStructReinstancer::SetCompiledStruct::__anon236d095f0102(const FStruct& Other)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [Original]
35 Возвращает Other.Original == Original
```

<a id="sym-1241995"></a>

## UE::StructUtils::FStructReinstancer::CollectObjects

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 43 · function

```
void UE::StructUtils::FStructReinstancer::CollectObjects()
```

AST · строки 43–170

```
45 Если (StructuresToReinstantiate.Num() == 0)
47   Завершает вызов без значения
53 Операция — class FVisitorReferenceCollector : public FReferenceCollector { public: virtual bool IsIgnoringArchetypeRef() const override { return false; } virtual bool IsIgnoringTransient() const override { return false; } virtual void HandleObjectReference(UObject*& Object, const UObject* ReferencingObject, const FProperty* ReferencingProperty) override { // Empty } }
69 Операция — struct FDataForReinstantiation { TNotNull<UObject*> Object; UObject* ClassGeneratedBy = nullptr; TNotNull<UStruct*> Struct; TNotNull<void*> Data; const UStruct* SuperStruct = nullptr; const void* SuperData = nullptr; }
79 Объявляет — FVisitorReferenceCollector Collector;
82 Вызывает check(bSerializingForReinstantiation == false)
83 Записывает в bRequiresReinstantiation значение false
85 Объявляет — TArray<FDataForReinstantiation> ReinstantiationDatas;
88 Цикл — for (TObjectIterator<UObject> ObjectIt; ObjectIt; ++ObjectIt)
90   Объявляет — UObject* Object = *ObjectIt;
92   Вызывает Object->CallAddReferencedObjects(Collector)
93   Вызывает Collector.AddPropertyReferencesWithStructARO(Object->GetClass(), Object)
95   Если (bRequiresReinstantiation)
97     Вызывает ReinstantiationDatas.Emplace(Object, Object->GetClass()->ClassGeneratedBy.Get(), Object->GetClass(), (void*)Object, Object->GetClass(), (const void*)Object->GetClass()->GetDefaultObject())
98     Записывает в bRequiresReinstantiation значение false
103 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
105   Объявляет — UClass* Class = *ClassIt;
108   Если (void* SparseData = const_cast<void*>(Class->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull)))
110     Объявляет — UScriptStruct* SparseDataStruct = Class->GetSparseClassDataStruct();
111     Вызывает Collector.AddPropertyReferencesWithStructARO(SparseDataStruct, SparseData)
113     Если (bRequiresReinstantiation)
115       Объявляет — UClass* SuperClass = Class->GetSuperClass();
116       Объявляет — const UScriptStruct* SuperSCDType = SuperClass ? SuperClass->GetSparseClassDataStruct() : nullptr;
117       Объявляет — const void* SuperSCD = SuperClass ? SuperClass->GetSparseClassData(EGetSparseClassDataMethod::ReturnIfNull) : nullptr;
118       Вызывает ReinstantiationDatas.Emplace(Class, Class->ClassGeneratedBy.Get(), SparseDataStruct, SparseData, SuperSCDType, (const void*)SuperSCD)
119       Записывает в bRequiresReinstantiation значение false
124   Если (UObject* CDO = Class->GetDefaultObject())
126     Вызывает Collector.AddPropertyReferencesWithStructARO(Class, CDO)
128     Если (bRequiresReinstantiation)
130       Объявляет — const UClass* SuperClass = Class->GetSuperClass();
131       Объявляет — const void* SuperData = SuperClass ? SuperClass->GetDefaultObject() : nullptr;
132       Вызывает ReinstantiationDatas.Emplace(CDO, Class->ClassGeneratedBy.Get(), Class, (void*)CDO, SuperClass, (const void*)SuperData)
133       Записывает в bRequiresReinstantiation значение false
138 Вызывает ensure(bRequiresReinstantiation == false)
140 Вызывает ObjectsToReinstantiate.Reset()
141 Вызывает ObjectsToReinstantiate.Reserve(ReinstantiationDatas.Num())
142 Перебор — for (FDataForReinstantiation& ReinstantiationData : ReinstantiationDatas)
144   Записывает в bSerializingForReinstantiation значение true
146   Вызывает UE_LOGFMT(LogClass, Verbose, "Serialize object {Name}", ReinstantiationData.Object->GetFullName())
148   Объявляет — TArray<uint8> Buffer;
149   Объявляет — FObjectWriter Writer(Buffer);
150   Вызывает ReinstantiationData.Struct->SerializeTaggedProperties( Writer, (uint8*)((void*)ReinstantiationData.Data), ReinstantiationData.SuperStruct, (uint8*)ReinstantiationData.SuperData, ReinstantiationData.Object )
158   Записывает в bSerializingForReinstantiation значение false
160   Вызывает ObjectsToReinstantiate.Emplace( FObjectKey(ReinstantiationData.Object), FObjectKey(ReinstantiationData.ClassGeneratedBy), TObjectKey<UStruct>(ReinstantiationData.Struct), ReinstantiationData.Data, TObjectKey<const UStruct>(ReinstantiationData.SuperStruct), ReinstantiationData.SuperData, MoveTemp(Buffer) )
```

<a id="sym-1241996"></a>

## UE::StructUtils::FStructReinstancer::CollectObjects::FVisitorReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 56 · function

```
bool UE::StructUtils::FStructReinstancer::CollectObjects::FVisitorReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-1241997"></a>

## UE::StructUtils::FStructReinstancer::CollectObjects::FVisitorReferenceCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 60 · function

```
bool UE::StructUtils::FStructReinstancer::CollectObjects::FVisitorReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-1241998"></a>

## UE::StructUtils::FStructReinstancer::CollectObjects::FVisitorReferenceCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 64 · function

```
void UE::StructUtils::FStructReinstancer::CollectObjects::FVisitorReferenceCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 64–67

```
65 Пустое тело функции.
```

<a id="sym-1241999"></a>

## UE::StructUtils::FStructReinstancer::ReinstanceObjects

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 172 · function

```
void UE::StructUtils::FStructReinstancer::ReinstanceObjects()
```

AST · строки 172–229

```
175 Операция — struct FSortedSavedData { UObject* Object; UObject* Archetype; int32 SavedDataIndex; }
182 Объявляет — TArray<FSortedSavedData> SortedDatas;
183 Вызывает SortedDatas.Reserve(ObjectsToReinstantiate.Num())
184 Цикл — for (int32 Index = 0; Index < ObjectsToReinstantiate.Num(); ++Index)
186   Если (UObject* SavedObject = ObjectsToReinstantiate[Index].Object.ResolveObjectPtr())
188     Вызывает SortedDatas.Emplace(SavedObject, SavedObject->GetArchetype(), Index)
192 Вызывает SortedDatas.Sort([](const FSortedSavedData& A, const FSortedSavedData& B) { return A.Archetype == nullptr || A.Object == B.Archetype; })
196 Перебор — for (FSortedSavedData& SortedData : SortedDatas)
198   Объявляет — const FSavedDataForReinstantiation& SavedData = ObjectsToReinstantiate[SortedData.SavedDataIndex];
199   Объявляет — UObject* SavedObject = SortedData.Object;
200   Объявляет — UStruct* SavedStruct = SavedData.Struct.ResolveObjectPtr();
201   Если (ensure(SavedStruct))
203     Если (const UClass* Class = Cast<const UClass>(SavedStruct); Class && Class->HasAnyClassFlags(CLASS_NewerVersionExists))
205       Переходит к следующей итерации — continue;
207     Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(SavedStruct); Struct && (Struct->StructFlags & STRUCT_NewerVersionExists) != 0)
209       Переходит к следующей итерации — continue;
212     Объявляет — const UStruct* SavedSuperStruct = SavedData.SuperStruct.ResolveObjectPtr();
213     Объявляет — const void* SavedSuperObjectData = SavedSuperStruct ? SavedData.SuperObjectData : nullptr;
215     Записывает в bSerializingForReinstantiation значение true
217     Вызывает UE_LOGFMT(LogClass, Verbose, "Reinstance object {Name}", SavedObject->GetFullName())
219     Объявляет — FObjectReader Reader(SavedData.Buffer);
220     Вызывает SavedStruct->SerializeTaggedProperties( Reader, (uint8*)(void*)SavedData.ObjectData, SavedSuperStruct, (const uint8*)SavedSuperObjectData)
226     Записывает в bSerializingForReinstantiation значение false
```

<a id="sym-1242000"></a>

## UE::StructUtils::FStructReinstancer::ReinstanceObjects::__anon236d095f0202

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 193 · function

```
UE::StructUtils::FStructReinstancer::ReinstanceObjects::__anon236d095f0202(const FSortedSavedData& A, const FSortedSavedData& B)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — []
194 Возвращает A.Archetype == nullptr || A.Object == B.Archetype
```

