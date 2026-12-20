# Записи 1490001–1491000

[По модулям](README.md) · [Предыдущий том](symbols-1490.md) · [Следующий том](symbols-1492.md)

<a id="sym-1490001"></a>

## UE::Net::Private::FNetRPC::InternalSerializeSubObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 55 · prototype

```
void UE::Net::Private::FNetRPC::InternalSerializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489967)

<a id="sym-1490002"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeSubObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 56 · prototype

```
void UE::Net::Private::FNetRPC::InternalDeserializeSubObjectReference(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489968)

<a id="sym-1490003"></a>

## UE::Net::Private::FNetRPC::InternalSerializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 58 · prototype

```
void UE::Net::Private::FNetRPC::InternalSerializeBlob(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489969)

<a id="sym-1490004"></a>

## UE::Net::Private::FNetRPC::InternalDeserializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 59 · prototype

```
void UE::Net::Private::FNetRPC::InternalDeserializeBlob(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489970)

<a id="sym-1490005"></a>

## UE::Net::Private::FNetRPC::ResolveFunctionAndObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 61 · prototype

```
bool UE::Net::Private::FNetRPC::ResolveFunctionAndObject(FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1490.md#sym-1489971)

<a id="sym-1490006"></a>

## UE::Net::Private::FNetRPC::IsServerAllowedToExecuteRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPC.h, строка 63 · prototype

```
bool UE::Net::Private::FNetRPC::IsServerAllowedToExecuteRPC(FNetSerializationContext & Context) const
```

[Разбор связанной реализации](symbols-1490.md#sym-1489977)

<a id="sym-1490007"></a>

## UNetRPCHandler::UNetRPCHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.cpp, строка 12 · function

```
UNetRPCHandler::UNetRPCHandler()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1490008"></a>

## UNetRPCHandler::~UNetRPCHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.cpp, строка 16 · function

```
UNetRPCHandler::~UNetRPCHandler()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1490009"></a>

## UNetRPCHandler::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.cpp, строка 20 · function

```
void UNetRPCHandler::Init(UReplicationSystem & InReplicationSystem)
```

AST · строки 20–23

```
22 Записывает в ReplicationSystem значение &InReplicationSystem
```

<a id="sym-1490010"></a>

## UNetRPCHandler::CreateRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.cpp, строка 25 · function

```
TRefCountPtr<UE::Net::Private::FNetRPC> UNetRPCHandler::CreateRPC(const UE::Net::FNetObjectReference & ObjectReference,const UFunction * Function,const void * Parameters) const
```

AST · строки 25–38

```
27 Объявляет — FNetBlobCreationInfo CreationInfo;
28 Записывает в CreationInfo.Type значение GetNetBlobType()
29 Записывает в CreationInfo.Flags значение ((Function->FunctionFlags & FUNC_NetReliable) != 0) ? UE::Net::ENetBlobFlags::Reliable : UE::Net::ENetBlobFlags::None
31 Если ((Function->FunctionFlags & FUNC_NetMulticast) == 0)
33   Обновляет CreationInfo.Flags операцией |= с UE::Net::ENetBlobFlags::Ordered
36 Объявляет — FNetRPC* RPC = FNetRPC::Create(ReplicationSystem, CreationInfo, ObjectReference, Function, Parameters);
37 Возвращает RPC
```

<a id="sym-1490011"></a>

## UNetRPCHandler::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.cpp, строка 40 · function

```
TRefCountPtr<UE::Net::FNetBlob> UNetRPCHandler::CreateNetBlob(const FNetBlobCreationInfo & CreationInfo) const
```

AST · строки 40–44

```
42 Объявляет — FNetRPC* RPC = new FNetRPC(CreationInfo);
43 Возвращает RPC
```

<a id="sym-1490012"></a>

## UNetRPCHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.cpp, строка 46 · function

```
void UNetRPCHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & NetContext,const TRefCountPtr<FNetBlob> & NetBlob)
```

AST · строки 46–52

```
48 Объявляет — const UE::Net::FForwardNetRPCCallMulticastDelegate& ForwardNetRPCCallDelegate = ReplicationSystem->GetReplicationSystemInternal()->GetForwardNetRPCCallMulticastDelegate();
49 Объявляет — UE::Net::FNetRPCCallContext CallContext(NetContext, ForwardNetRPCCallDelegate);
50 Объявляет — FNetRPC* RPC = static_cast<FNetRPC*>(NetBlob.GetReference());
51 Вызывает RPC->CallFunction(CallContext)
```

<a id="sym-1490013"></a>

## UE::Net::FNetRPCCallContext::FNetRPCCallContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 15 · prototype

```
UE::Net::FNetRPCCallContext::FNetRPCCallContext(FNetSerializationContext & NetContext,const FForwardNetRPCCallMulticastDelegate & ForwardNetRPCCallDelegate)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490022)

<a id="sym-1490014"></a>

## UE::Net::FNetRPCCallContext::GetNetSerializationContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 17 · prototype

```
FNetSerializationContext & UE::Net::FNetRPCCallContext::GetNetSerializationContext()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490023)

<a id="sym-1490015"></a>

## UE::Net::FNetRPCCallContext::GetForwardNetRPCCallDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 18 · prototype

```
const FForwardNetRPCCallMulticastDelegate & UE::Net::FNetRPCCallContext::GetForwardNetRPCCallDelegate() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490024)

<a id="sym-1490016"></a>

## UNetRPCHandler::UNetRPCHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 35 · prototype

```
UNetRPCHandler::UNetRPCHandler()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490007)

<a id="sym-1490017"></a>

## UNetRPCHandler::~UNetRPCHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 36 · prototype

```
UNetRPCHandler::~UNetRPCHandler()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490008)

<a id="sym-1490018"></a>

## UNetRPCHandler::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 38 · prototype

```
void UNetRPCHandler::Init(UReplicationSystem & ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490009)

<a id="sym-1490019"></a>

## UNetRPCHandler::CreateRPC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 40 · prototype

```
TRefCountPtr<UE::Net::Private::FNetRPC> UNetRPCHandler::CreateRPC(const UE::Net::FNetObjectReference & ObjectReference,const UFunction * Function,const void * Parameters) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490010)

<a id="sym-1490020"></a>

## UNetRPCHandler::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 43 · prototype

```
TRefCountPtr<FNetBlob> UNetRPCHandler::CreateNetBlob(const FNetBlobCreationInfo &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1490021"></a>

## UNetRPCHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 44 · prototype

```
void UNetRPCHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & NetBlob)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490012)

<a id="sym-1490022"></a>

## UE::Net::FNetRPCCallContext::FNetRPCCallContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 52 · function

```
UE::Net::FNetRPCCallContext::FNetRPCCallContext(FNetSerializationContext & InNetContext,const FForwardNetRPCCallMulticastDelegate & InForwardNetRPCCallDelegate)
```

AST · строки 52–56

```
53 Инициализирует — : NetContext(InNetContext) , ForwardNetRPCCallDelegate(InForwardNetRPCCallDelegate)
55 Пустое тело функции.
```

<a id="sym-1490023"></a>

## UE::Net::FNetRPCCallContext::GetNetSerializationContext

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 58 · function

```
FNetSerializationContext & UE::Net::FNetRPCCallContext::GetNetSerializationContext()
```

Границы Ctags · строки 58–61

```
60 Возвращает NetContext
```

<a id="sym-1490024"></a>

## UE::Net::FNetRPCCallContext::GetForwardNetRPCCallDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/NetRPCHandler.h, строка 63 · function

```
const FForwardNetRPCCallMulticastDelegate & UE::Net::FNetRPCCallContext::GetForwardNetRPCCallDelegate() const
```

Границы Ctags · строки 63–66

```
65 Возвращает ForwardNetRPCCallDelegate
```

<a id="sym-1490025"></a>

## UE::Net::FPartialNetBlob::FPartialNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 26 · function

```
UE::Net::FPartialNetBlob::FPartialNetBlob(const FNetBlobCreationInfo & CreationInfo)
```

AST · строки 26–30

```
27 Инициализирует — : FNetBlob(CreationInfo) , OriginalCreationInfo({})
29 Пустое тело функции.
```

<a id="sym-1490026"></a>

## UE::Net::FPartialNetBlob::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 32 · function

```
TArrayView<const FNetObjectReference> UE::Net::FPartialNetBlob::GetNetObjectReferenceExports() const
```

AST · строки 32–35

```
34 Возвращает MakeConstArrayView<>(ObjectReferenceExportsArray)
```

<a id="sym-1490027"></a>

## UE::Net::FPartialNetBlob::GetNetTokenExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 37 · function

```
TArrayView<const FNetToken> UE::Net::FPartialNetBlob::GetNetTokenExports() const
```

AST · строки 37–40

```
39 Возвращает MakeConstArrayView<>(NetTokenExportsArray)
```

<a id="sym-1490028"></a>

## UE::Net::FPartialNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 42 · function

```
void UE::Net::FPartialNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

Передаёт управление InternalSerialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает InternalSerialize(Context)
```

<a id="sym-1490029"></a>

## UE::Net::FPartialNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 47 · function

```
void UE::Net::FPartialNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

Передаёт управление InternalDeserialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InternalDeserialize(Context)
```

<a id="sym-1490030"></a>

## UE::Net::FPartialNetBlob::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 52 · function

```
void UE::Net::FPartialNetBlob::Serialize(FNetSerializationContext & Context) const
```

Передаёт управление InternalSerialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает InternalSerialize(Context)
```

<a id="sym-1490031"></a>

## UE::Net::FPartialNetBlob::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 57 · function

```
void UE::Net::FPartialNetBlob::Deserialize(FNetSerializationContext & Context)
```

Передаёт управление InternalDeserialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает InternalDeserialize(Context)
```

<a id="sym-1490032"></a>

## UE::Net::FPartialNetBlob::InternalSerialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 62 · function

```
void UE::Net::FPartialNetBlob::InternalSerialize(FNetSerializationContext & Context) const
```

AST · строки 62–100

```
64 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
67 Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(UserProvidedScope, &DebugName, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
68 Если (DebugName.Name == nullptr)
70   Вызывает UE_NET_TRACE_EXIT_NAMED_SCOPE(UserProvidedScope)
72 Вызывает UE_NET_TRACE_SCOPE(PartialNetBlob, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
73 Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(SequenceScope, static_cast<const TCHAR*>(nullptr), *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
74 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
75   Если (FNetTrace::GetNetTraceVerbosityEnabled(ENetTraceVerbosity::VeryVerbose))
77     Объявляет — TStringBuilder<64> Builder;
78     Если (IsFirstPart())
80       Вызывает Builder.Appendf(TEXT("Seq %u First part of %u"), SequenceNumber, PartCount)
82     Иначе
84       Вызывает Builder.Appendf(TEXT("Seq %u"), SequenceNumber)
86     Вызывает UE_NET_TRACE_SET_SCOPE_NAME(SequenceScope, Builder.ToString())
90 Вызывает WritePackedUint32(Writer, SequenceNumber)
91 Если (Writer->WriteBool(IsFirstPart()))
93   Вызывает WritePackedUint16(Writer, PartCount - 1U)
95   Вызывает UE_NET_TRACE_SCOPE(OriginalCreationInfo, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
96   Вызывает SerializeCreationInfo(Context, OriginalCreationInfo)
99 Вызывает InternalSerializeBlob(Context)
```

<a id="sym-1490033"></a>

## UE::Net::FPartialNetBlob::InternalDeserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 102 · function

```
void UE::Net::FPartialNetBlob::InternalDeserialize(FNetSerializationContext & Context)
```

AST · строки 102–136

```
104 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
105 Вызывает UE_NET_TRACE_SCOPE(PartialNetBlob, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
106 Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(SequenceScope, static_cast<const TCHAR*>(nullptr), *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
108 Записывает в SequenceNumber значение ReadPackedUint32(Reader)
109 Записывает в SequenceFlags значение ESequenceFlags::None
110 Если (Reader->ReadBool())
112   Записывает в SequenceFlags значение ESequenceFlags::IsFirstPart
113   Записывает в PartCount значение ReadPackedUint16(Reader) + 1U
115   Вызывает UE_NET_TRACE_SCOPE(OriginalCreationInfo, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
116   Вызывает DeserializeCreationInfo(Context, OriginalCreationInfo)
119 Вызывает InternalDeserializeBlob(Context)
121 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
122   Если (FNetTrace::GetNetTraceVerbosityEnabled(ENetTraceVerbosity::VeryVerbose))
124     Объявляет — TStringBuilder<64> Builder;
125     Если (IsFirstPart())
127       Вызывает Builder.Appendf(TEXT("Seq %u First part of %u"), SequenceNumber, PartCount)
129     Иначе
131       Вызывает Builder.Appendf(TEXT("Seq %u"), SequenceNumber)
133     Вызывает UE_NET_TRACE_SET_SCOPE_NAME(SequenceScope, Builder.ToString())
```

<a id="sym-1490034"></a>

## UE::Net::FPartialNetBlob::InternalSerializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 138 · function

```
void UE::Net::FPartialNetBlob::InternalSerializeBlob(FNetSerializationContext & Context) const
```

AST · строки 138–145

```
140 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
141 Вызывает UE_NET_TRACE_SCOPE(Payload, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
143 Вызывает WritePackedUint16(Writer, PayloadBitCount)
144 Вызывает Writer->WriteBitStream(Payload.GetData(), 0U, PayloadBitCount)
```

<a id="sym-1490035"></a>

## UE::Net::FPartialNetBlob::InternalDeserializeBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 147 · function

```
void UE::Net::FPartialNetBlob::InternalDeserializeBlob(FNetSerializationContext & Context)
```

AST · строки 147–155

```
149 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
150 Вызывает UE_NET_TRACE_SCOPE(Payload, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
152 Записывает в PayloadBitCount значение ReadPackedUint16(Reader)
153 Вызывает Payload.SetNumUninitialized((PayloadBitCount + 31U)/32U)
154 Вызывает Reader->ReadBitStream(Payload.GetData(), PayloadBitCount)
```

<a id="sym-1490036"></a>

## UE::Net::FPartialNetBlob::SplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 157 · function

```
bool UE::Net::FPartialNetBlob::SplitNetBlob(FNetSerializationContext & Context,const FNetBlobCreationInfo & CreationInfo,const FPartialNetBlob::FSplitParams & SplitParams,const TRefCountPtr<FNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs)
```

AST · строки 157–245

```
159 Вызывает check(SplitParams.MaxPartBitCount > 31U && SplitParams.MaxPartBitCount < 65536U && SplitParams.MaxPartCount > 0 && SplitParams.MaxPartCount < 65536U)
160 Если (!Blob.IsValid())
162   Возвращает false
167 Объявляет — const uint32 MaxTotalBitCount = (SplitParams.MaxPartBitCount*SplitParams.MaxPartCount) & ~31U;
170 Объявляет — const uint32 MaxPartBitCount = SplitParams.MaxPartBitCount & ~31U;
173 Объявляет — TArray<uint32> Payload;
174 Объявляет — constexpr uint32 InitialPayloadBitCountAttempt = 128U*1024U*8U;
175 Объявляет — uint32 CurrentPayloadBitCount = FPlatformMath::Min(MaxTotalBitCount, InitialPayloadBitCountAttempt);
178 Объявляет — bool bSuccess = false;
179 Тело цикла — do
181   Вызывает Payload.SetNumUninitialized(CurrentPayloadBitCount/32U)
183   Объявляет — FNetBitStreamWriter Writer;
184   Вызывает Writer.InitBytes(Payload.GetData(), static_cast<uint32>(Payload.Num())*4U)
186   Объявляет — FNetSerializationContext SubContext = Context.MakeSubContext(&Writer);
187   Объявляет — Private::FNetExportRollbackScope ExportRollBack(SubContext);
189   Если (SplitParams.bSerializeWithObject)
191     Вызывает Blob->SerializeWithObject(SubContext, SplitParams.NetObjectReference.GetRefHandle())
193   Иначе
195     Вызывает Blob->Serialize(SubContext)
199   Если (SubContext.HasError())
201     Возвращает false
205   Записывает в bSuccess значение !Writer.IsOverflown()
206   Если (!bSuccess)
209     Объявляет — const uint32 NewPayloadBitCount = FPlatformMath::Min(2U*CurrentPayloadBitCount, MaxTotalBitCount);
210     Если (NewPayloadBitCount <= CurrentPayloadBitCount)
213       Возвращает false
216     Записывает в CurrentPayloadBitCount значение NewPayloadBitCount
217     Переходит к следующей итерации — continue;
221   Вызывает Writer.CommitWrites()
222   Записывает в CurrentPayloadBitCount значение Writer.GetPosBits()
179 Условие продолжения — (!bSuccess)
227 Объявляет — FPayloadSplitParams PayloadSplitParams;
228 Записывает в PayloadSplitParams.DebugName значение SplitParams.DebugName
229 Записывает в PayloadSplitParams.CreationInfo значение CreationInfo
230 Записывает в PayloadSplitParams.OriginalBlob значение Blob.GetReference()
231 Записывает в PayloadSplitParams.OriginalCreationInfo значение Blob->GetCreationInfo()
232 Записывает в PayloadSplitParams.Payload значение Payload.GetData()
233 Записывает в PayloadSplitParams.PayloadBitCount значение CurrentPayloadBitCount
234 Записывает в PayloadSplitParams.PartBitCount значение MaxPartBitCount
235 Если (Private::FNetExportContext* ExportContext = Context.GetExportContext())
237   Записывает в PayloadSplitParams.ObjectReferencesPendingExport значение MakeConstArrayView<>(ExportContext->GetBatchExports().ReferencesPendingExportInCurrentBatch)
238   Записывает в PayloadSplitParams.NetTokensPendingExport значение MakeConstArrayView<>(ExportContext->GetBatchExports().NetTokensPendingExportInCurrentBatch)
241 Вызывает SplitPayload(PayloadSplitParams, OutPartialBlobs)
244 Возвращает true
```

<a id="sym-1490037"></a>

## UE::Net::FPartialNetBlob::SplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 247 · function

```
bool UE::Net::FPartialNetBlob::SplitNetBlob(const FNetBlobCreationInfo & CreationInfo,const FSplitParams & SplitParams,const TRefCountPtr<FRawDataNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs)
```

AST · строки 247–266

```
249 Вызывает check(SplitParams.MaxPartBitCount > 31U && SplitParams.MaxPartBitCount < 65536U && SplitParams.MaxPartCount > 0 && SplitParams.MaxPartCount < 65536U)
250 Если (!Blob.IsValid())
252   Возвращает false
255 Объявляет — FPayloadSplitParams PayloadSplitParams = {};
256 Записывает в PayloadSplitParams.DebugName значение SplitParams.DebugName
257 Записывает в PayloadSplitParams.CreationInfo значение CreationInfo
258 Записывает в PayloadSplitParams.OriginalBlob значение Blob.GetReference()
259 Записывает в PayloadSplitParams.OriginalCreationInfo значение Blob->GetCreationInfo()
260 Записывает в PayloadSplitParams.Payload значение Blob->GetRawData().GetData()
261 Записывает в PayloadSplitParams.PayloadBitCount значение Blob->GetRawDataBitCount()
262 Записывает в PayloadSplitParams.PartBitCount значение SplitParams.MaxPartBitCount & ~31U
264 Вызывает SplitPayload(PayloadSplitParams, OutPartialBlobs)
265 Возвращает true
```

<a id="sym-1490038"></a>

## UE::Net::FPartialNetBlob::SplitPayload

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetBlob.cpp, строка 268 · function

```
void UE::Net::FPartialNetBlob::SplitPayload(const FPartialNetBlob::FPayloadSplitParams & SplitParams,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs)
```

AST с фрагментами · строки 268–324

```
270 Объявляет — const uint32 PartialBlobCount = (SplitParams.PayloadBitCount + SplitParams.PartBitCount - 1U)/SplitParams.PartBitCount;
271 Вызывает OutPartialBlobs.Reserve(OutPartialBlobs.Num() + int32(PartialBlobCount))
274 Объявляет — uint32 SequenceNumber = 0;
277 Операция — UE_AUTORTFM_OPEN { SequenceNumber = Private::PartialNetBlobGlobalSequenceNumber
280 Обновляет Private::PartialNetBlobGlobalSequenceNumber операцией += с PartialBlobCount
```

<a id="sym-1490039"></a>

## UPartialNetObjectAttachmentHandler::UPartialNetObjectAttachmentHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.cpp, строка 14 · function

```
UPartialNetObjectAttachmentHandler::UPartialNetObjectAttachmentHandler()
```

AST · строки 14–17

```
15 Инициализирует — : USequentialPartialNetBlobHandler()
16 Пустое тело функции.
```

<a id="sym-1490040"></a>

## UPartialNetObjectAttachmentHandler::~UPartialNetObjectAttachmentHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.cpp, строка 19 · function

```
UPartialNetObjectAttachmentHandler::~UPartialNetObjectAttachmentHandler()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1490041"></a>

## UPartialNetObjectAttachmentHandler::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.cpp, строка 23 · function

```
void UPartialNetObjectAttachmentHandler::Init(const FPartialNetObjectAttachmentHandlerInitParams & InitParams)
```

AST · строки 23–31

```
25 Вызывает ensure(InitParams.Config->GetBitCountSplitThreshold() <= 65536)
27 Объявляет — FSequentialPartialNetBlobHandlerInitParams ParentInitParams = {};
28 Записывает в ParentInitParams.ReplicationSystem значение InitParams.ReplicationSystem
29 Записывает в ParentInitParams.Config значение InitParams.Config
30 Вызывает Super::Init(ParentInitParams)
```

<a id="sym-1490042"></a>

## UPartialNetObjectAttachmentHandler::PreSerializeAndSplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.cpp, строка 33 · function

```
bool UPartialNetObjectAttachmentHandler::PreSerializeAndSplitNetBlob(uint32 ConnectionId,const TRefCountPtr<UE::Net::FNetObjectAttachment> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,bool bSerializeWithObject)
```

AST · строки 33–102

```
35 Объявляет — using namespace UE::Net;
37 Объявляет — uint32 BitCountSplitThreshold = GetConfig()->GetBitCountSplitThreshold() & ~31U;
39 Объявляет — const FNetBlobCreationInfo& BlobCreationInfo = Blob->GetCreationInfo();
40 Объявляет — const bool bIsReliable = EnumHasAnyFlags(BlobCreationInfo.Flags, ENetBlobFlags::Reliable);
41 Если (!bIsReliable)
43   Записывает в BitCountSplitThreshold значение (ReplicationSystem->IsServer() ? GetConfig()->GetServerUnreliableBitCountSplitThreshold() : GetConfig()->GetClientUnreliableBitCountSplitThreshold()) & ~31U
46 Объявляет — TArray<uint32> Payload;
47 Вызывает Payload.AddUninitialized(BitCountSplitThreshold/32U)
49 Объявляет — FNetBitStreamWriter Writer;
50 Вызывает Writer.InitBytes(Payload.GetData(), Payload.Num()*4U)
52 Объявляет — Private::FInternalNetSerializationContext InternalContext(ReplicationSystem);
53 Объявляет — FNetSerializationContext SerializationContext(&Writer);
55 Вызывает SerializationContext.SetLocalConnectionId(ConnectionId)
56 Вызывает SerializationContext.SetInternalContext(&InternalContext)
59 Объявляет — Private::FNetExportContext::FBatchExports BatchExports;
60 Объявляет — Private::FNetExports::FExportScope ExportScope = NetExports.MakeExportScope(SerializationContext, BatchExports);
63 Объявляет — Private::FNetExportRollbackScope ExportRollBack(SerializationContext);
65 Если (bSerializeWithObject)
67   Вызывает Blob->SerializeWithObject(SerializationContext, Blob->GetNetObjectReference().GetRefHandle())
69 Иначе
71   Вызывает Blob->Serialize(SerializationContext)
75 Если (SerializationContext.HasError())
77   Возвращает false
81 Вызывает Writer.CommitWrites()
84 Если (Writer.IsOverflown())
87   Если (bSerializeWithObject)
89     Возвращает Super::SplitNetBlob(SerializationContext, Blob->GetNetObjectReference(), reinterpret_cast<const TRefCountPtr<FNetBlob>&>(Blob), OutPartialBlobs)
91   Иначе
93     Возвращает Super::SplitNetBlob(SerializationContext, reinterpret_cast<const TRefCountPtr<FNetBlob>&>(Blob), OutPartialBlobs)
96 Иначе
98   Объявляет — FShrinkWrapNetObjectAttachment* ShrinkWrapNetBlob = new FShrinkWrapNetObjectAttachment(SerializationContext, Blob, MoveTemp(Payload), Writer.GetPosBits());
99   Записывает в OutPartialBlobs.AddDefaulted_GetRef() значение ShrinkWrapNetBlob
100   Возвращает true
```

<a id="sym-1490043"></a>

## UPartialNetObjectAttachmentHandler::SplitRawDataNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.cpp, строка 104 · function

```
bool UPartialNetObjectAttachmentHandler::SplitRawDataNetBlob(const TRefCountPtr<UE::Net::FRawDataNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,const UE::Net::FNetDebugName * InDebugName) const
```

AST · строки 104–134

```
106 Объявляет — using namespace UE::Net;
108 Объявляет — const uint32 BitCountSplitThreshold = GetConfig()->GetBitCountSplitThreshold() & ~31U;
109 Если (Blob->GetRawDataBitCount() > BitCountSplitThreshold)
111   Объявляет — const UPartialNetObjectAttachmentHandlerConfig* ThisConfig = GetConfig();
113   Объявляет — FNetBlobCreationInfo CreationInfo = {};
114   Записывает в CreationInfo.Type значение GetNetBlobType()
115   Записывает в CreationInfo.Flags значение ENetBlobFlags::Reliable
117   Объявляет — FPartialNetBlob::FSplitParams SplitParams = {};
118   Записывает в SplitParams.MaxPartBitCount значение ThisConfig->GetMaxPartBitCount()
119   Записывает в SplitParams.MaxPartCount значение ThisConfig->GetMaxPartCount()
120   Записывает в SplitParams.bSerializeWithObject значение false
121   Если (InDebugName != nullptr)
123     Записывает в SplitParams.DebugName значение *InDebugName
126   Возвращает FPartialNetBlob::SplitNetBlob(CreationInfo, SplitParams, Blob, OutPartialBlobs)
129 Иначе
131   Записывает в OutPartialBlobs.AddDefaulted_GetRef() значение Blob.GetReference()
132   Возвращает true
```

<a id="sym-1490044"></a>

## UPartialNetObjectAttachmentHandlerConfig::GetBitCountSplitThreshold

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 15 · function

```
uint32 UPartialNetObjectAttachmentHandlerConfig::GetBitCountSplitThreshold() const
```

AST · строки 15–15

```
15 Возвращает BitCountSplitThreshold
```

<a id="sym-1490045"></a>

## UPartialNetObjectAttachmentHandlerConfig::GetClientUnreliableBitCountSplitThreshold

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 16 · function

```
uint32 UPartialNetObjectAttachmentHandlerConfig::GetClientUnreliableBitCountSplitThreshold() const
```

AST · строки 16–16

```
16 Возвращает ClientUnreliableBitCountSplitThreshold
```

<a id="sym-1490046"></a>

## UPartialNetObjectAttachmentHandlerConfig::GetServerUnreliableBitCountSplitThreshold

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 17 · function

```
uint32 UPartialNetObjectAttachmentHandlerConfig::GetServerUnreliableBitCountSplitThreshold() const
```

AST · строки 17–17

```
17 Возвращает ServerUnreliableBitCountSplitThreshold
```

<a id="sym-1490047"></a>

## UPartialNetObjectAttachmentHandler::UPartialNetObjectAttachmentHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 48 · prototype

```
UPartialNetObjectAttachmentHandler::UPartialNetObjectAttachmentHandler()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490039)

<a id="sym-1490048"></a>

## UPartialNetObjectAttachmentHandler::~UPartialNetObjectAttachmentHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 49 · prototype

```
UPartialNetObjectAttachmentHandler::~UPartialNetObjectAttachmentHandler()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490040)

<a id="sym-1490049"></a>

## UPartialNetObjectAttachmentHandler::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 51 · prototype

```
void UPartialNetObjectAttachmentHandler::Init(const FPartialNetObjectAttachmentHandlerInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490041)

<a id="sym-1490050"></a>

## UPartialNetObjectAttachmentHandler::PreSerializeAndSplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 54 · prototype

```
bool UPartialNetObjectAttachmentHandler::PreSerializeAndSplitNetBlob(uint32 ConnectionId,const TRefCountPtr<UE::Net::FNetObjectAttachment> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,bool bSerializeWithObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490042)

Комментарий исходника

```
Serializes the NetBlob and either store the serialized version in a new NetBlob or splits into multiple partial NetBlobs.
```

<a id="sym-1490051"></a>

## UPartialNetObjectAttachmentHandler::SplitRawDataNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 57 · prototype

```
bool UPartialNetObjectAttachmentHandler::SplitRawDataNetBlob(const TRefCountPtr<UE::Net::FRawDataNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,const UE::Net::FNetDebugName * InDebugName) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490043)

Комментарий исходника

```
Splits a RawDataNetBlob. The blob must have been created by a registered NetBlobHandler in order to be reconstructed on the receiving side.
```

<a id="sym-1490052"></a>

## UPartialNetObjectAttachmentHandler::GetConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 59 · prototype

```
const UPartialNetObjectAttachmentHandlerConfig * UPartialNetObjectAttachmentHandler::GetConfig() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490053)

<a id="sym-1490053"></a>

## UPartialNetObjectAttachmentHandler::GetConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/PartialNetObjectAttachmentHandler.h, строка 64 · function

```
const UPartialNetObjectAttachmentHandlerConfig * UPartialNetObjectAttachmentHandler::GetConfig() const
```

AST · строки 64–67

```
66 Возвращает CastChecked<const UPartialNetObjectAttachmentHandlerConfig>(Super::GetConfig(), ECastCheckedType::NullAllowed)
```

<a id="sym-1490054"></a>

## UE::Net::FRawDataNetBlob::FRawDataNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 13 · function

```
UE::Net::FRawDataNetBlob::FRawDataNetBlob(const FNetBlobCreationInfo & InCreationInfo)
```

AST · строки 13–16

```
14 Инициализирует — : FNetBlob(FNetBlobCreationInfo{InCreationInfo.Type, InCreationInfo.Flags | ENetBlobFlags::RawDataNetBlob})
15 Пустое тело функции.
```

<a id="sym-1490055"></a>

## UE::Net::FRawDataNetBlob::SetRawData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 18 · function

```
void UE::Net::FRawDataNetBlob::SetRawData(TArray<uint32> && InRawData,uint32 InRawDataBitCount)
```

AST · строки 18–22

```
20 Записывает в RawData значение MoveTemp(InRawData)
21 Записывает в RawDataBitCount значение InRawDataBitCount
```

<a id="sym-1490056"></a>

## UE::Net::FRawDataNetBlob::SetRawData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 24 · function

```
void UE::Net::FRawDataNetBlob::SetRawData(const TArrayView<const uint32> InRawData,uint32 InRawDataBitCount)
```

AST · строки 24–28

```
26 Записывает в RawData значение InRawData
27 Записывает в RawDataBitCount значение InRawDataBitCount
```

<a id="sym-1490057"></a>

## UE::Net::FRawDataNetBlob::InternalSerialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 30 · function

```
void UE::Net::FRawDataNetBlob::InternalSerialize(FNetSerializationContext & Context) const
```

AST · строки 30–36

```
32 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
33 Вызывает UE_NET_TRACE_SCOPE(RawDataNetBlob, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
34 Вызывает WritePackedUint32(Writer, RawDataBitCount)
35 Вызывает Writer->WriteBitStream(RawData.GetData(), 0, RawDataBitCount)
```

<a id="sym-1490058"></a>

## UE::Net::FRawDataNetBlob::InternalDeserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 38 · function

```
void UE::Net::FRawDataNetBlob::InternalDeserialize(FNetSerializationContext & Context)
```

AST · строки 38–45

```
40 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
41 Вызывает UE_NET_TRACE_SCOPE(RawDataNetBlob, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
42 Записывает в RawDataBitCount значение ReadPackedUint32(Reader)
43 Вызывает RawData.SetNumUninitialized((RawDataBitCount + 31U)/32U)
44 Вызывает Reader->ReadBitStream(RawData.GetData(), RawDataBitCount)
```

<a id="sym-1490059"></a>

## UE::Net::FRawDataNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 47 · function

```
void UE::Net::FRawDataNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

Передаёт управление InternalSerialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InternalSerialize(Context)
```

<a id="sym-1490060"></a>

## UE::Net::FRawDataNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 52 · function

```
void UE::Net::FRawDataNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

Передаёт управление InternalDeserialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает InternalDeserialize(Context)
```

<a id="sym-1490061"></a>

## UE::Net::FRawDataNetBlob::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 58 · function

```
void UE::Net::FRawDataNetBlob::Serialize(FNetSerializationContext & Context) const
```

Передаёт управление InternalSerialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает InternalSerialize(Context)
```

<a id="sym-1490062"></a>

## UE::Net::FRawDataNetBlob::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/RawDataNetBlob.cpp, строка 63 · function

```
void UE::Net::FRawDataNetBlob::Deserialize(FNetSerializationContext & Context)
```

Передаёт управление InternalDeserialize с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает InternalDeserialize(Context)
```

<a id="sym-1490063"></a>

## UE::Net::Private::FReliableNetBlobQueue::FReliableNetBlobQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 23 · function

```
UE::Net::Private::FReliableNetBlobQueue::FReliableNetBlobQueue()
```

AST · строки 23–30

```
24 Инициализирует — : Sent{} , Acked{} , FirstSeq(0) , LastSeq(0) , UnsentBlobCount(0)
29 Пустое тело функции.
```

<a id="sym-1490064"></a>

## UE::Net::Private::FReliableNetBlobQueue::~FReliableNetBlobQueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 32 · function

```
UE::Net::Private::FReliableNetBlobQueue::~FReliableNetBlobQueue()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1490065"></a>

## UE::Net::Private::FReliableNetBlobQueue::IsSafeToDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 37 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::IsSafeToDestroy() const
```

AST · строки 37–50

```
39 Если (FirstSeq != LastSeq)
41   Возвращает false
44 Если (SequenceToIndex(FirstSeq) != 0)
46   Возвращает false
49 Возвращает true
```

<a id="sym-1490066"></a>

## UE::Net::Private::FReliableNetBlobQueue::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 52 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::Serialize(FNetSerializationContext & Context,FReliableNetBlobQueue::FReplicationRecord & OutRecord)
```

AST · строки 52–57

```
54 Объявляет — FNetRefHandle InvalidNetHandle;
55 Объявляет — constexpr bool bSerializeWithObject = false;
56 Возвращает SerializeInternal(Context, InvalidNetHandle, OutRecord, bSerializeWithObject)
```

<a id="sym-1490067"></a>

## UE::Net::Private::FReliableNetBlobQueue::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 59 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReliableNetBlobQueue::FReplicationRecord & OutRecord)
```

AST · строки 59–63

```
61 Объявляет — constexpr bool bSerializeWithObject = true;
62 Возвращает SerializeInternal(Context, RefHandle, OutRecord, bSerializeWithObject)
```

<a id="sym-1490068"></a>

## UE::Net::Private::FReliableNetBlobQueue::SerializeInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 65 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::SerializeInternal(FNetSerializationContext & Context,FNetRefHandle RefHandle,FReliableNetBlobQueue::FReplicationRecord & OutRecord,const bool bSerializeWithObject)
```

AST · строки 65–189

```
67 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
68 Объявляет — const FObjectReferenceCache* ObjectReferenceCache = Context.GetInternalContext()->ObjectReferenceCache;
70 Объявляет — uint32 PrevHasMoreBlobsWritePos = 0;
71 Объявляет — uint32 SerializedCount = 0;
72 Объявляет — uint32 PrevWrittenSeq = ~0U;
73 Объявляет — uint32 WrittenIndex = 0;
74 Объявляет — uint32 WrittenCount[MaxWriteSequenceCount] = {};
75 Объявляет — uint32 WrittenSeq[MaxWriteSequenceCount];
76 Перебор — for (uint32& Sequence : WrittenSeq)
78   Записывает в Sequence значение ~0U
81 Цикл — for (uint32 Seq = FirstSeq, EndSeq = LastSeq; Seq < EndSeq; ++Seq)
83   Объявляет — const uint32 Index = SequenceToIndex(Seq);
84   Если (IsIndexSent(Index))
86     Переходит к следующей итерации — continue;
91   Если (WrittenSeq[WrittenIndex] == ~0U)
93     Записывает в WrittenSeq[WrittenIndex] значение Seq
96   Иначе
96     Если (PrevWrittenSeq + 1U != Seq)
98       Операция — ++WrittenIndex
100       Если (WrittenIndex >= UE_ARRAY_COUNT(WrittenCount))
102         Выходит из ближайшего цикла или switch — break;
104       Записывает в WrittenSeq[WrittenIndex] значение Seq
107   Объявляет — FNetBitStreamRollbackScope RollbackScope(*Writer);
108   Объявляет — FNetExportRollbackScope ExportRollbackScope(Context);
111   Объявляет — TRefCountPtr<FNetBlob>& Attachment = NetBlobs[Index];
115   Если (Writer->WriteBool(Seq != PrevWrittenSeq + 1U))
117     Вызывает Writer->WriteBits(Index, IndexBitCount)
121   Объявляет — const bool bHasData = Attachment.GetRefCount() > 0;
122   Если (Writer->WriteBool(bHasData))
124     Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(ReliabilityScope, GetReliabilityNetDebugName(Attachment->IsReliable()), *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
127     Объявляет — FNetExportContext* ExportContext = Attachment->HasExports() ? Context.GetExportContext() : nullptr;
128     Если (ExportContext)
130       Вызывает ObjectReferenceCache->AddPendingExports(Context, Attachment->CallGetNetObjectReferenceExports())
131       Вызывает ExportContext->AddPendingExports(Attachment->CallGetNetTokenExports())
134     Вызывает Attachment->SerializeCreationInfo(Context, Attachment->GetCreationInfo())
135     Если (bSerializeWithObject)
137       Вызывает Attachment->SerializeWithObject(Context, RefHandle)
139     Иначе
141       Вызывает Attachment->Serialize(Context)
145   Объявляет — const uint32 HasMoreBlobsWritePos = Writer->GetPosBits();
146   Вызывает Writer->WriteBool(false)
148   Если (Writer->IsOverflown())
150     Вызывает ExportRollbackScope.Rollback()
151     Выходит из ближайшего цикла или switch — break;
154   Иначе
156     Если (SerializedCount > 0)
158       Объявляет — FNetBitStreamWriteScope WriteScope(*Writer, PrevHasMoreBlobsWritePos);
159       Вызывает Writer->WriteBool(true)
162     Операция — ++SerializedCount
164     Операция — ++WrittenCount[WrittenIndex]
165     Если (WrittenCount[WrittenIndex] == MaxSequenceLength)
167       Операция — ++WrittenIndex
168       Если (WrittenIndex >= UE_ARRAY_COUNT(WrittenCount))
170         Выходит из ближайшего цикла или switch — break;
174     Записывает в PrevWrittenSeq значение Seq
175     Записывает в PrevHasMoreBlobsWritePos значение HasMoreBlobsWritePos
180 Объявляет — FReplicationRecord Record;
181 Цикл — for (uint32 Index = 0; Index < MaxWriteSequenceCount; ++Index)
183   Записывает в Record.Sequences[Index].Number значение WrittenSeq[Index] & (MaxUnackedBlobCount - 1U)
184   Записывает в Record.Sequences[Index].Count значение WrittenCount[Index] & MaxSequenceLength
186 Записывает в OutRecord значение Record
188 Возвращает SerializedCount
```

<a id="sym-1490069"></a>

## UE::Net::Private::FReliableNetBlobQueue::CommitReplicationRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 191 · function

```
void UE::Net::Private::FReliableNetBlobQueue::CommitReplicationRecord(const FReliableNetBlobQueue::FReplicationRecord & Record)
```

AST · строки 191–213

```
193 Цикл — for (uint32 Index = 0, EndIndex = MaxWriteSequenceCount; Index != EndIndex; ++Index)
195   Объявляет — const uint32 Count = Record.Sequences[Index].Count;
196   Обновляет UnsentBlobCount операцией -= с Count
197   Цикл — for (uint32 Seq = Record.Sequences[Index].Number, EndSeq = Seq + Count; Seq != EndSeq; ++Seq)
199     Объявляет — const uint32 BlobIndex = SequenceToIndex(Seq);
200     Вызывает SetIndexIsSent(BlobIndex)
203     Объявляет — TRefCountPtr<FNetBlob>& RefCountBlob = NetBlobs[BlobIndex];
204     Если (const FNetBlob* Blob = RefCountBlob.GetReference())
206       Если (!Blob->IsReliable())
208         Вызывает RefCountBlob.SafeRelease()
```

<a id="sym-1490070"></a>

## UE::Net::Private::FReliableNetBlobQueue::GetUnreliableCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 215 · function

```
SIZE_T UE::Net::Private::FReliableNetBlobQueue::GetUnreliableCount() const
```

AST · строки 215–230

```
217 Объявляет — SIZE_T UnreliableCount = 0U;
219 Цикл — for (uint32 Seq = FirstSeq; Seq < LastSeq; ++Seq)
221   Объявляет — const uint32 Index = SequenceToIndex(Seq);
222   Объявляет — const TRefCountPtr<FNetBlob>& RefCntBlob = NetBlobs[Index];
223   Если (const FNetBlob* Blob = RefCntBlob.GetReference())
225     Обновляет UnreliableCount операцией += с Blob && !Blob->IsReliable() ? 1 : 0
229 Возвращает UnreliableCount
```

<a id="sym-1490071"></a>

## UE::Net::Private::FReliableNetBlobQueue::DropUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 232 · function

```
void UE::Net::Private::FReliableNetBlobQueue::DropUnreliable()
```

AST · строки 232–245

```
234 Цикл — for (uint32 Seq = FirstSeq; Seq < LastSeq; ++Seq)
236   Объявляет — const uint32 Index = SequenceToIndex(Seq);
238   Объявляет — TRefCountPtr<FNetBlob>& RefCntBlob = NetBlobs[Index];
239   Объявляет — const FNetBlob* Blob = RefCntBlob.GetReference();
240   Если (Blob && !Blob->IsReliable())
242     Вызывает RefCntBlob.SafeRelease()
```

<a id="sym-1490072"></a>

## UE::Net::Private::FReliableNetBlobQueue::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 247 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::Deserialize(FNetSerializationContext & Context)
```

AST · строки 247–251

```
249 Объявляет — FNetRefHandle InvalidNetHandle;
250 Возвращает DeserializeInternal(Context, InvalidNetHandle, false)
```

<a id="sym-1490073"></a>

## UE::Net::Private::FReliableNetBlobQueue::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 253 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

Возвращает результат DeserializeInternal с аргументами Context, RefHandle, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает DeserializeInternal(Context, RefHandle, true)
```

<a id="sym-1490074"></a>

## UE::Net::Private::FReliableNetBlobQueue::DeserializeInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 258 · function

```
uint32 UE::Net::Private::FReliableNetBlobQueue::DeserializeInternal(FNetSerializationContext & Context,FNetRefHandle RefHandle,const bool bSerializeWithObject)
```

AST · строки 258–339

```
260 Объявляет — INetBlobReceiver* BlobReceiver = Context.GetNetBlobReceiver();
261 Вызывает checkSlow(BlobReceiver != nullptr)
263 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
264 Объявляет — FObjectReferenceCache* ObjectReferenceCache = Context.GetInternalContext()->ObjectReferenceCache;
266 Объявляет — uint32 Index = ~0U;
267 Объявляет — uint32 DeserializedCount = 0;
268 Объявляет — bool bHasMoreBlobs = false;
269 Тело цикла — do
271   Если (const bool bIsNewSequence = Reader->ReadBool())
273     Записывает в Index значение Reader->ReadBits(IndexBitCount)
275   Иначе
277     Записывает в Index значение (Index + 1) % MaxUnackedBlobCount
280   Объявляет — uint32 ReceivedSeq = FirstSeq - (FirstSeq % MaxUnackedBlobCount) + Index;
281   Если (ReceivedSeq < FirstSeq)
283     Обновляет ReceivedSeq операцией += с MaxUnackedBlobCount
286   Если (!IsValidReceiveSequence(ReceivedSeq) || IsIndexAcked(Index))
288     Вызывает UE_LOGF(LogIris, Warning, "Invalid reliable sequence number. ReceivedSeq: %u FirstSeq: %u LastSeq: %u IsAcked: %u", ReceivedSeq, FirstSeq, LastSeq, unsigned(IsIndexAcked(Index)))
289     Вызывает Context.SetError(NetError_InvalidSequence)
291     Возвращает DeserializedCount
294   Объявляет — TRefCountPtr<FNetBlob> Blob;
295   Если (const bool bHasData = Reader->ReadBool())
297     Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(ReliabilityScope, GetReliabilityNetDebugName(false), *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
299     Объявляет — FNetBlobCreationInfo CreationInfo;
300     Вызывает FNetBlob::DeserializeCreationInfo(Context, CreationInfo)
301     Записывает в Blob значение BlobReceiver->CreateNetBlob(CreationInfo)
302     Если (!Blob.IsValid())
304       Вызывает UE_LOGF(LogIris, Warning, "%s", "Unable to create blob.")
305       Вызывает Context.SetError(GNetError_UnsupportedNetBlob)
307       Возвращает DeserializedCount
310     Если (bSerializeWithObject)
312       Вызывает Blob->DeserializeWithObject(Context, RefHandle)
314     Иначе
316       Вызывает Blob->Deserialize(Context)
319     Вызывает UE_NET_TRACE_SET_SCOPE_NAME(ReliabilityScope, GetReliabilityNetDebugName(Blob->IsReliable()))
322   Записывает в bHasMoreBlobs значение Reader->ReadBool()
325   Если (Context.HasErrorOrOverflow())
327     Вызывает UE_LOGF(LogIris, Warning, "Failed to deserialize reliable attachments for %ls", *RefHandle.ToString())
328     Выходит из ближайшего цикла или switch — break;
331   Записывает в NetBlobs[Index] значение MoveTemp(Blob)
332   Записывает в LastSeq значение FMath::Max(LastSeq, ReceivedSeq + 1U)
333   Вызывает SetIndexIsAcked(Index)
335   Операция — ++DeserializedCount
269 Условие продолжения — (bHasMoreBlobs)
338 Возвращает DeserializedCount
```

<a id="sym-1490075"></a>

## UE::Net::Private::FReliableNetBlobQueue::Enqueue

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 341 · function

```
bool UE::Net::Private::FReliableNetBlobQueue::Enqueue(const TRefCountPtr<FNetBlob> & Blob)
```

AST · строки 341–355

```
343 Если (IsSendWindowFull())
345   Возвращает false
348 Операция — ++UnsentBlobCount
350 Объявляет — const uint32 Index = SequenceToIndex(LastSeq);
351 Операция — ++LastSeq
353 Записывает в NetBlobs[Index] значение Blob
354 Возвращает true
```

<a id="sym-1490076"></a>

## UE::Net::Private::FReliableNetBlobQueue::Peek

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 357 · function

```
const TRefCountPtr<FNetBlob> * UE::Net::Private::FReliableNetBlobQueue::Peek()
```

AST · строки 357–377

```
359 Цикл — for (; FirstSeq < LastSeq; ++FirstSeq)
361   Объявляет — const uint32 Index = SequenceToIndex(FirstSeq);
362   Если (!IsIndexAcked(Index))
364     Возвращает nullptr
367   Если (NetBlobs[Index].GetRefCount() > 0)
369     Возвращает &NetBlobs[Index]
373   Вызывает ClearIndexIsAcked(Index)
376 Возвращает nullptr
```

<a id="sym-1490077"></a>

## UE::Net::Private::FReliableNetBlobQueue::Pop

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 379 · function

```
void UE::Net::Private::FReliableNetBlobQueue::Pop()
```

AST · строки 379–388

```
381 Объявляет — const uint32 Index = SequenceToIndex(FirstSeq);
382 Вызывает checkSlow(IsIndexAcked(Index) && (FirstSeq < LastSeq))
383 Вызывает NetBlobs[Index].SafeRelease()
384 Вызывает ClearIndexIsAcked(Index)
385 Операция — ++FirstSeq
```

<a id="sym-1490078"></a>

## UE::Net::Private::FReliableNetBlobQueue::DequeueUnreliable

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 391 · function

```
void UE::Net::Private::FReliableNetBlobQueue::DequeueUnreliable(TArray<TRefCountPtr<FNetBlob>> & Unreliable)
```

AST · строки 391–417

```
393 Цикл — for (uint32 Seq = FirstSeq; Seq < LastSeq; ++Seq)
395   Объявляет — const uint32 Index = SequenceToIndex(Seq);
396   Если (!IsIndexAcked(Index))
398     Переходит к следующей итерации — continue;
401   Объявляет — TRefCountPtr<FNetBlob>& RefCntBlob = NetBlobs[Index];
402   Если (RefCntBlob.GetRefCount() > 0)
404     Если (const bool bIsUnReliable = !RefCntBlob->IsReliable())
406       Вызывает Unreliable.Emplace(MoveTemp(RefCntBlob))
409       Если (Seq == FirstSeq)
411         Вызывает ClearIndexIsAcked(Index)
412         Операция — ++FirstSeq
```

<a id="sym-1490079"></a>

## UE::Net::Private::FReliableNetBlobQueue::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 419 · function

```
void UE::Net::Private::FReliableNetBlobQueue::ProcessPacketDeliveryStatus(EPacketDeliveryStatus Status,const FReliableNetBlobQueue::FReplicationRecord & Record)
```

AST · строки 419–444

```
421 Выбор ветви — switch (Status)
423   Ветка EPacketDeliveryStatus::Delivered
425     Вызывает OnPacketDelivered(Record)
426     Выходит из ближайшего цикла или switch — break;
428   Ветка EPacketDeliveryStatus::Lost
430     Вызывает OnPacketDropped(Record)
431     Выходит из ближайшего цикла или switch — break;
433   Ветка EPacketDeliveryStatus::Discard
436     Вызывает OnPacketDelivered(Record)
437     Выходит из ближайшего цикла или switch — break;
439   Ветка default
441     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1490080"></a>

## UE::Net::Private::FReliableNetBlobQueue::OnPacketDelivered

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 446 · function

```
void UE::Net::Private::FReliableNetBlobQueue::OnPacketDelivered(const FReliableNetBlobQueue::FReplicationRecord & Record)
```

AST · строки 446–465

```
449 Цикл — for (uint32 SeqIt = 0, EndSeqIt = MaxWriteSequenceCount; SeqIt != EndSeqIt; ++SeqIt)
451   Объявляет — const uint32 Count = Record.Sequences[SeqIt].Count;
452   Цикл — for (uint32 Seq = Record.Sequences[SeqIt].Number, EndSeq = Seq + Count; Seq != EndSeq; ++Seq)
454     Объявляет — const uint32 Index = SequenceToIndex(Seq);
456     Вызывает SetIndexIsAcked(Index)
459     Вызывает NetBlobs[Index].SafeRelease()
464 Вызывает PopInOrderAckedBlobs()
```

<a id="sym-1490081"></a>

## UE::Net::Private::FReliableNetBlobQueue::OnPacketDropped

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 467 · function

```
void UE::Net::Private::FReliableNetBlobQueue::OnPacketDropped(const FReliableNetBlobQueue::FReplicationRecord & Record)
```

AST · строки 467–479

```
470 Цикл — for (uint32 SeqIt = 0, EndSeqIt = MaxWriteSequenceCount; SeqIt != EndSeqIt; ++SeqIt)
472   Объявляет — const uint32 Count = Record.Sequences[SeqIt].Count;
473   Обновляет UnsentBlobCount операцией += с Count
474   Цикл — for (uint32 Seq = Record.Sequences[SeqIt].Number, EndSeq = Seq + Count; Seq != EndSeq; ++Seq)
476     Вызывает ClearSequenceIsSent(Seq)
```

<a id="sym-1490082"></a>

## UE::Net::Private::FReliableNetBlobQueue::PopInOrderAckedBlobs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ReliableNetBlobQueue.cpp, строка 481 · function

```
void UE::Net::Private::FReliableNetBlobQueue::PopInOrderAckedBlobs()
```

AST · строки 481–496

```
483 Цикл — for (; FirstSeq != LastSeq; ++FirstSeq)
485   Объявляет — const uint32 Index = SequenceToIndex(FirstSeq);
486   Если (!IsIndexAcked(Index))
488     Завершает вызов без значения
491   Вызывает ClearIndexIsAcked(Index)
492   Вызывает ClearIndexIsSent(Index)
```

<a id="sym-1490083"></a>

## USequentialPartialNetBlobHandler::USequentialPartialNetBlobHandler

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.cpp, строка 12 · function

```
USequentialPartialNetBlobHandler::USequentialPartialNetBlobHandler()
```

AST · строки 12–16

```
13 Инициализирует — : ReplicationSystem(nullptr) , Config(nullptr)
15 Пустое тело функции.
```

<a id="sym-1490084"></a>

## USequentialPartialNetBlobHandler::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.cpp, строка 18 · function

```
void USequentialPartialNetBlobHandler::Init(const FSequentialPartialNetBlobHandlerInitParams & InitParams)
```

AST · строки 18–22

```
20 Записывает в ReplicationSystem значение InitParams.ReplicationSystem
21 Записывает в Config значение InitParams.Config
```

<a id="sym-1490085"></a>

## USequentialPartialNetBlobHandler::SplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.cpp, строка 24 · function

```
bool USequentialPartialNetBlobHandler::SplitNetBlob(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,const UE::Net::FNetDebugName * InDebugName) const
```

AST · строки 24–48

```
26 Объявляет — using namespace UE::Net;
28 Объявляет — FNetBlobCreationInfo CreationInfo = {};
29 Записывает в CreationInfo.Type значение GetNetBlobType()
30 Записывает в CreationInfo.Flags значение Blob->GetCreationInfo().Flags & (ENetBlobFlags::Ordered | ENetBlobFlags::Reliable)
32 Объявляет — FPartialNetBlob::FSplitParams SplitParams = {};
33 Записывает в SplitParams.MaxPartBitCount значение Config->GetMaxPartBitCount()
34 Записывает в SplitParams.MaxPartCount значение Config->GetMaxPartCount()
35 Если (InDebugName == nullptr)
37   Если (const FReplicationStateDescriptor* Descriptor = Blob->GetReplicationStateDescriptor())
39     Записывает в InDebugName значение Descriptor->DebugName
42 Если (InDebugName != nullptr)
44   Записывает в SplitParams.DebugName значение *InDebugName
47 Возвращает FPartialNetBlob::SplitNetBlob(Context, CreationInfo, SplitParams, Blob, OutPartialBlobs)
```

<a id="sym-1490086"></a>

## USequentialPartialNetBlobHandler::SplitNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.cpp, строка 50 · function

```
bool USequentialPartialNetBlobHandler::SplitNetBlob(UE::Net::FNetSerializationContext & Context,const UE::Net::FNetObjectReference & NetObjectReference,const TRefCountPtr<FNetBlob> & Blob,TArray<TRefCountPtr<FNetBlob>> & OutPartialBlobs,const UE::Net::FNetDebugName * InDebugName) const
```

AST · строки 50–76

```
52 Объявляет — using namespace UE::Net;
54 Объявляет — FNetBlobCreationInfo CreationInfo = {};
55 Записывает в CreationInfo.Type значение GetNetBlobType()
56 Записывает в CreationInfo.Flags значение Blob->GetCreationInfo().Flags & (ENetBlobFlags::Ordered | ENetBlobFlags::Reliable)
58 Объявляет — FPartialNetBlob::FSplitParams SplitParams = {};
59 Записывает в SplitParams.MaxPartBitCount значение Config->GetMaxPartBitCount()
60 Записывает в SplitParams.MaxPartCount значение Config->GetMaxPartCount()
61 Записывает в SplitParams.NetObjectReference значение NetObjectReference
62 Записывает в SplitParams.bSerializeWithObject значение true
63 Если (InDebugName == nullptr)
65   Если (const FReplicationStateDescriptor* Descriptor = Blob->GetReplicationStateDescriptor())
67     Записывает в InDebugName значение Descriptor->DebugName
70 Если (InDebugName != nullptr)
72   Записывает в SplitParams.DebugName значение *InDebugName
75 Возвращает FPartialNetBlob::SplitNetBlob(Context, CreationInfo, SplitParams, Blob, OutPartialBlobs)
```

<a id="sym-1490087"></a>

## USequentialPartialNetBlobHandler::CreateNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.cpp, строка 78 · function

```
TRefCountPtr<UE::Net::FNetBlob> USequentialPartialNetBlobHandler::CreateNetBlob(const FNetBlobCreationInfo & CreationInfo) const
```

AST · строки 78–84

```
80 Объявляет — using namespace UE::Net;
82 Объявляет — FPartialNetBlob* Blob = new FPartialNetBlob(CreationInfo);
83 Возвращает Blob
```

<a id="sym-1490088"></a>

## USequentialPartialNetBlobHandler::OnNetBlobReceived

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/SequentialPartialNetBlobHandler.cpp, строка 86 · function

```
void USequentialPartialNetBlobHandler::OnNetBlobReceived(UE::Net::FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & NetBlob)
```

AST · строки 86–90

```
88 Вызывает ensureMsgf(false, TEXT("%s"), TEXT("SequentialPartialNetBlobHandler expects the blobs to be assembled via FNetBlobAssembler and then further processed, e.g. via the original blob type's NetBlobHandler. This function is not expected to be called."))
89 Вызывает Context.SetError(UE::Net::GNetError_UnsupportedNetBlob)
```

<a id="sym-1490089"></a>

## UE::Net::FShrinkWrapNetBlob::FShrinkWrapNetBlob

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 14 · function

```
UE::Net::FShrinkWrapNetBlob::FShrinkWrapNetBlob(FNetSerializationContext & Context,const TRefCountPtr<FNetBlob> & InOriginalBlob,TArray<uint32> && Payload,uint32 PayloadBitCount)
```

AST · строки 14–22

```
15 Инициализирует — : FNetBlob(InOriginalBlob->GetCreationInfo()) , OriginalBlob(InOriginalBlob) , SerializedBlob(MoveTemp(Payload)) , SerializedBlobBitCount(PayloadBitCount)
20 Записывает в NetTokenExportsArray значение Context.GetExportContext()->GetBatchExports().NetTokensPendingExportInCurrentBatch
21 Обновляет CreationInfo.Flags операцией |= с NetTokenExportsArray.Num() ? ENetBlobFlags::HasExports : ENetBlobFlags::None
```

<a id="sym-1490090"></a>

## UE::Net::FShrinkWrapNetBlob::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 24 · function

```
TArrayView<const FNetObjectReference> UE::Net::FShrinkWrapNetBlob::GetNetObjectReferenceExports() const
```

Возвращает результат OriginalBlob->CallGetNetObjectReferenceExports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает OriginalBlob->CallGetNetObjectReferenceExports()
```

<a id="sym-1490091"></a>

## UE::Net::FShrinkWrapNetBlob::GetNetTokenExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 29 · function

```
TArrayView<const FNetToken> UE::Net::FShrinkWrapNetBlob::GetNetTokenExports() const
```

AST · строки 29–32

```
31 Возвращает MakeArrayView<const FNetToken>(NetTokenExportsArray.GetData(), NetTokenExportsArray.Num())
```

<a id="sym-1490092"></a>

## UE::Net::FShrinkWrapNetBlob::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 34 · function

```
void UE::Net::FShrinkWrapNetBlob::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

AST · строки 34–44

```
36 Если (Context.GetTraceCollector() != nullptr && OriginalBlob.IsValid())
38   Вызывает OriginalBlob->SerializeWithObject(Context, RefHandle)
40 Иначе
42   Вызывает InternalSerialize(Context)
```

<a id="sym-1490093"></a>

## UE::Net::FShrinkWrapNetBlob::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 46 · function

```
void UE::Net::FShrinkWrapNetBlob::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 46–49

```
48 Вызывает checkf(false, TEXT("%s"), TEXT("This function should not be called. Contact the networking team."))
```

<a id="sym-1490094"></a>

## UE::Net::FShrinkWrapNetBlob::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 51 · function

```
void UE::Net::FShrinkWrapNetBlob::Serialize(FNetSerializationContext & Context) const
```

AST · строки 51–61

```
53 Если (Context.GetTraceCollector() != nullptr && OriginalBlob.IsValid())
55   Вызывает OriginalBlob->Serialize(Context)
57 Иначе
59   Вызывает InternalSerialize(Context)
```

<a id="sym-1490095"></a>

## UE::Net::FShrinkWrapNetBlob::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 63 · function

```
void UE::Net::FShrinkWrapNetBlob::Deserialize(FNetSerializationContext & Context)
```

AST · строки 63–66

```
65 Вызывает checkf(false, TEXT("%s"), TEXT("This function should not be called. Contact the networking team."))
```

<a id="sym-1490096"></a>

## UE::Net::FShrinkWrapNetBlob::InternalSerialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 68 · function

```
void UE::Net::FShrinkWrapNetBlob::InternalSerialize(FNetSerializationContext & Context) const
```

AST · строки 68–76

```
70 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
71 Вызывает UE_NET_TRACE_SCOPE(ShrinkWrapNetBlob, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
74 Объявляет — constexpr uint32 SerializedBlobBitOffset = 0U;
75 Вызывает Writer->WriteBitStream(SerializedBlob.GetData(), SerializedBlobBitOffset, SerializedBlobBitCount)
```

<a id="sym-1490097"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::FShrinkWrapNetObjectAttachment

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 79 · function

```
UE::Net::FShrinkWrapNetObjectAttachment::FShrinkWrapNetObjectAttachment(FNetSerializationContext & Context,const TRefCountPtr<FNetObjectAttachment> & InOriginalBlob,TArray<uint32> && Payload,uint32 PayloadBitCount)
```

AST · строки 79–87

```
80 Инициализирует — : FNetBlob(InOriginalBlob->GetCreationInfo()) , OriginalBlob(InOriginalBlob) , SerializedBlob(MoveTemp(Payload)) , SerializedBlobBitCount(PayloadBitCount)
85 Записывает в NetTokenExportsArray значение Context.GetExportContext()->GetBatchExports().NetTokensPendingExportInCurrentBatch
86 Обновляет CreationInfo.Flags операцией |= с NetTokenExportsArray.Num() ? ENetBlobFlags::HasExports : ENetBlobFlags::None
```

<a id="sym-1490098"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::GetNetObjectReferenceExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 89 · function

```
TArrayView<const FNetObjectReference> UE::Net::FShrinkWrapNetObjectAttachment::GetNetObjectReferenceExports() const
```

Возвращает результат OriginalBlob->CallGetNetObjectReferenceExports без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает OriginalBlob->CallGetNetObjectReferenceExports()
```

<a id="sym-1490099"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::GetNetTokenExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 94 · function

```
TArrayView<const FNetToken> UE::Net::FShrinkWrapNetObjectAttachment::GetNetTokenExports() const
```

AST · строки 94–97

```
96 Возвращает MakeArrayView<const FNetToken>(NetTokenExportsArray.GetData(), NetTokenExportsArray.Num())
```

<a id="sym-1490100"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::SerializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 99 · function

```
void UE::Net::FShrinkWrapNetObjectAttachment::SerializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle) const
```

AST · строки 99–115

```
101 Если (Context.GetTraceCollector() != nullptr && OriginalBlob.IsValid())
103   Вызывает OriginalBlob->SerializeWithObject(Context, RefHandle)
105 Иначе
108   Если (Private::FNetExportContext* ExportContext = Context.GetExportContext())
110     Объявляет — const Private::FObjectReferenceCache* ObjectReferenceCache = Context.GetInternalContext()->ObjectReferenceCache;
111     Вызывает ObjectReferenceCache->AddPendingExport(*ExportContext, OriginalBlob->GetTargetObjectReference())
113   Вызывает InternalSerialize(Context)
```

<a id="sym-1490101"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::DeserializeWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 117 · function

```
void UE::Net::FShrinkWrapNetObjectAttachment::DeserializeWithObject(FNetSerializationContext & Context,FNetRefHandle RefHandle)
```

AST · строки 117–120

```
119 Вызывает checkf(false, TEXT("%s"), TEXT("This function should not be called. Contact the networking team."))
```

<a id="sym-1490102"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::Serialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 122 · function

```
void UE::Net::FShrinkWrapNetObjectAttachment::Serialize(FNetSerializationContext & Context) const
```

AST · строки 122–139

```
124 Если (Context.GetTraceCollector() != nullptr && OriginalBlob.IsValid())
126   Вызывает OriginalBlob->Serialize(Context)
128 Иначе
131   Если (Private::FNetExportContext* ExportContext = Context.GetExportContext())
133     Объявляет — const Private::FObjectReferenceCache* ObjectReferenceCache = Context.GetInternalContext()->ObjectReferenceCache;
134     Вызывает ObjectReferenceCache->AddPendingExport(*ExportContext, OriginalBlob->GetNetObjectReference())
135     Вызывает ObjectReferenceCache->AddPendingExport(*ExportContext, OriginalBlob->GetTargetObjectReference())
137   Вызывает InternalSerialize(Context)
```

<a id="sym-1490103"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::Deserialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 141 · function

```
void UE::Net::FShrinkWrapNetObjectAttachment::Deserialize(FNetSerializationContext & Context)
```

AST · строки 141–144

```
143 Вызывает checkf(false, TEXT("%s"), TEXT("This function should not be called. Contact the networking team."))
```

<a id="sym-1490104"></a>

## UE::Net::FShrinkWrapNetObjectAttachment::InternalSerialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetBlob/ShrinkWrapNetBlob.cpp, строка 146 · function

```
void UE::Net::FShrinkWrapNetObjectAttachment::InternalSerialize(FNetSerializationContext & Context) const
```

AST · строки 146–154

```
148 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
149 Вызывает UE_NET_TRACE_SCOPE(ShrinkWrapNetObjectAttachment, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
152 Объявляет — constexpr uint32 SerializedBlobBitOffset = 0U;
153 Вызывает Writer->WriteBitStream(SerializedBlob.GetData(), SerializedBlobBitOffset, SerializedBlobBitCount)
```

<a id="sym-1490105"></a>

## UE::Net::Private::FNetDependencyData::FNetDependencyData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 11 · function

```
UE::Net::Private::FNetDependencyData::FNetDependencyData()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1490106"></a>

## UE::Net::Private::FNetDependencyData::FreeStoredDependencyDataForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 15 · function

```
void UE::Net::Private::FNetDependencyData::FreeStoredDependencyDataForObject(FInternalNetRefIndex InternalIndex)
```

AST · строки 15–50

```
17 Если (FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex))
19   Перебор — for (const uint32 ArrayIndex : Entry->ArrayIndices)
21     Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
23       Вызывает checkSlow(DependentObjectsStorage[ArrayIndex].Num() == 0)
24       Вызывает DependentObjectsStorage.RemoveAt(ArrayIndex)
28   Если (Entry->SubObjectConditionalArrayIndex != FDependencyInfo::InvalidCacheIndex)
30     Вызывает SubObjectConditionalsStorage.RemoveAt(Entry->SubObjectConditionalArrayIndex)
33   Если (Entry->DependentObjectsInfoArrayIndex != FDependencyInfo::InvalidCacheIndex)
35     Вызывает DependentObjectInfosStorage.RemoveAt(Entry->DependentObjectsInfoArrayIndex)
38   Если (Entry->CreationDependentArrayIndex != FDependencyInfo::InvalidCacheIndex)
40     Вызывает CreationDependentInfosStorage.RemoveAt(Entry->CreationDependentArrayIndex)
43   Если (Entry->CreationDependencyArrayIndex != FDependencyInfo::InvalidCacheIndex)
45     Вызывает CreationDependencyInfosStorage.RemoveAt(Entry->CreationDependencyArrayIndex)
48   Вызывает DependencyInfos.Remove(InternalIndex)
```

<a id="sym-1490107"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateCacheEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 52 · function

```
FNetDependencyData::FDependencyInfo & UE::Net::Private::FNetDependencyData::GetOrCreateCacheEntry(FInternalNetRefIndex InternalIndex)
```

Границы Ctags · строки 52–63

```
54 Объявляет — FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
56 Если (!Entry)
58   Записывает в Entry значение &DependencyInfos.Add(InternalIndex)
59   Записывает в *Entry значение FDependencyInfo()
62 Возвращает *Entry
```

<a id="sym-1490108"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateDependentObjectInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 65 · function

```
FNetDependencyData::FDependentObjectInfoArray & UE::Net::Private::FNetDependencyData::GetOrCreateDependentObjectInfoArray(FInternalNetRefIndex OwnerIndex)
```

Границы Ctags · строки 65–82

```
67 Объявляет — FDependencyInfo& Entry = GetOrCreateCacheEntry(OwnerIndex);
69 Если (Entry.DependentObjectsInfoArrayIndex == FDependencyInfo::InvalidCacheIndex)
71   Объявляет — FSparseArrayAllocationInfo AllocInfo = DependentObjectInfosStorage.AddUninitialized();
72   Записывает в Entry.DependentObjectsInfoArrayIndex значение AllocInfo.Index
74   Объявляет — FDependentObjectInfoArray* DependentObjectsInfoArrayIndex = new (AllocInfo.Pointer) FDependentObjectInfoArray();
76   Возвращает *DependentObjectsInfoArrayIndex
78 Иначе
80   Возвращает DependentObjectInfosStorage[Entry.DependentObjectsInfoArrayIndex]
```

<a id="sym-1490109"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateSubObjectConditionalsArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 84 · function

```
FNetDependencyData::FSubObjectConditionalsArray & UE::Net::Private::FNetDependencyData::GetOrCreateSubObjectConditionalsArray(FInternalNetRefIndex OwnerIndex)
```

Границы Ctags · строки 84–107

```
86 Объявляет — FDependencyInfo& Entry = GetOrCreateCacheEntry(OwnerIndex);
87 Вызывает check(Entry.ArrayIndices[EArrayType::ChildSubObjects] != FDependencyInfo::InvalidCacheIndex)
89 Если (Entry.SubObjectConditionalArrayIndex == FDependencyInfo::InvalidCacheIndex)
91   Объявляет — FSparseArrayAllocationInfo AllocInfo = SubObjectConditionalsStorage.AddUninitialized();
92   Записывает в Entry.SubObjectConditionalArrayIndex значение AllocInfo.Index
94   Объявляет — FSubObjectConditionalsArray* SubObjectConditionalsArray = new (AllocInfo.Pointer) FSubObjectConditionalsArray();
97   Объявляет — const int32 NumChildSubObjects = DependentObjectsStorage[Entry.ArrayIndices[EArrayType::ChildSubObjects]].Num();
98   Операция — static_assert(COND_None == 0, "Can't use SetNumZeroed() to initialize COND_None");
99   Вызывает SubObjectConditionalsArray->SetNumZeroed(NumChildSubObjects)
101   Возвращает *SubObjectConditionalsArray
103 Иначе
105   Возвращает SubObjectConditionalsStorage[Entry.SubObjectConditionalArrayIndex]
```

<a id="sym-1490110"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateInternalChildSubObjectsArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 109 · function

```
FNetDependencyData::FInternalNetIndexArray & UE::Net::Private::FNetDependencyData::GetOrCreateInternalChildSubObjectsArray(FInternalNetRefIndex OwnerIndex,FSubObjectConditionalsArray * & OutSubObjectConditionals)
```

Границы Ctags · строки 109–127

```
111 Объявляет — FDependencyInfo& Entry = GetOrCreateCacheEntry(OwnerIndex);
112 Если (Entry.ArrayIndices[ChildSubObjects] == FDependencyInfo::InvalidCacheIndex)
115   Объявляет — FSparseArrayAllocationInfo AllocInfo = DependentObjectsStorage.AddUninitialized();
116   Записывает в Entry.ArrayIndices[ChildSubObjects] значение AllocInfo.Index
118   Объявляет — FInternalNetIndexArray* InternalIndexArray = new (AllocInfo.Pointer) FInternalNetIndexArray();
119   Записывает в OutSubObjectConditionals значение nullptr
120   Возвращает *InternalIndexArray
122 Иначе
124   Записывает в OutSubObjectConditionals значение Entry.SubObjectConditionalArrayIndex != FDependencyInfo::InvalidCacheIndex ? &SubObjectConditionalsStorage[Entry.SubObjectConditionalArrayIndex] : nullptr
125   Возвращает DependentObjectsStorage[Entry.ArrayIndices[ChildSubObjects]]
```

<a id="sym-1490111"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependentInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 129 · function

```
FNetDependencyData::FCreationDependentInfoArray & UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependentInfoArray(FInternalNetRefIndex ParentIndex)
```

Границы Ctags · строки 129–146

```
131 Объявляет — FDependencyInfo& Entry = GetOrCreateCacheEntry(ParentIndex);
133 Если (Entry.CreationDependentArrayIndex == FDependencyInfo::InvalidCacheIndex)
135   Объявляет — FSparseArrayAllocationInfo AllocInfo = CreationDependentInfosStorage.AddUninitialized();
136   Записывает в Entry.CreationDependentArrayIndex значение AllocInfo.Index
138   Объявляет — FCreationDependentInfoArray* InfoArray = new (AllocInfo.Pointer) FCreationDependentInfoArray();
140   Возвращает *InfoArray
142 Иначе
144   Возвращает CreationDependentInfosStorage[Entry.CreationDependentArrayIndex]
```

<a id="sym-1490112"></a>

## UE::Net::Private::FNetDependencyData::FreeCreationDependentInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 148 · function

```
void UE::Net::Private::FNetDependencyData::FreeCreationDependentInfoArray(FInternalNetRefIndex ParentIndex)
```

AST · строки 148–158

```
150 Если (FDependencyInfo* Entry = DependencyInfos.Find(ParentIndex))
152   Если (Entry->CreationDependentArrayIndex != FDependencyInfo::InvalidCacheIndex)
154     Вызывает CreationDependentInfosStorage.RemoveAt(Entry->CreationDependentArrayIndex)
155     Записывает в Entry->CreationDependentArrayIndex значение FDependencyInfo::InvalidCacheIndex
```

<a id="sym-1490113"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependencyInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 160 · function

```
FNetDependencyData::FCreationDependencyInfoArray & UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependencyInfoArray(FInternalNetRefIndex ChildIndex)
```

Границы Ctags · строки 160–177

```
162 Объявляет — FDependencyInfo& Entry = GetOrCreateCacheEntry(ChildIndex);
164 Если (Entry.CreationDependencyArrayIndex == FDependencyInfo::InvalidCacheIndex)
166   Объявляет — FSparseArrayAllocationInfo AllocInfo = CreationDependencyInfosStorage.AddUninitialized();
167   Записывает в Entry.CreationDependencyArrayIndex значение AllocInfo.Index
169   Объявляет — FCreationDependencyInfoArray* InfoArray = new (AllocInfo.Pointer) FCreationDependencyInfoArray();
171   Возвращает *InfoArray
173 Иначе
175   Возвращает CreationDependencyInfosStorage[Entry.CreationDependencyArrayIndex]
```

<a id="sym-1490114"></a>

## UE::Net::Private::FNetDependencyData::FreeCreationDependencyInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 179 · function

```
void UE::Net::Private::FNetDependencyData::FreeCreationDependencyInfoArray(FInternalNetRefIndex ChildIndex)
```

AST · строки 179–189

```
181 Если (FDependencyInfo* Entry = DependencyInfos.Find(ChildIndex))
183   Если (Entry->CreationDependencyArrayIndex != FDependencyInfo::InvalidCacheIndex)
185     Вызывает CreationDependencyInfosStorage.RemoveAt(Entry->CreationDependencyArrayIndex)
186     Записывает в Entry->CreationDependencyArrayIndex значение FDependencyInfo::InvalidCacheIndex
```

<a id="sym-1490115"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateInternalIndexArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.cpp, строка 191 · function

```
FNetDependencyData::FInternalNetIndexArray & UE::Net::Private::FNetDependencyData::GetOrCreateInternalIndexArray(FInternalNetRefIndex OwnerIndex,EArrayType ArrayType)
```

Границы Ctags · строки 191–208

```
193 Объявляет — FDependencyInfo& Entry = GetOrCreateCacheEntry(OwnerIndex);
194 Если (Entry.ArrayIndices[ArrayType] == FDependencyInfo::InvalidCacheIndex)
197   Объявляет — FSparseArrayAllocationInfo AllocInfo = DependentObjectsStorage.AddUninitialized();
198   Записывает в Entry.ArrayIndices[ArrayType] значение AllocInfo.Index
200   Объявляет — FInternalNetIndexArray* InternalIndexArray = new (AllocInfo.Pointer) FInternalNetIndexArray();
202   Возвращает *InternalIndexArray
204 Иначе
206   Возвращает DependentObjectsStorage[Entry.ArrayIndices[ArrayType]]
```

<a id="sym-1490116"></a>

## UE::Net::Private::FNetDependencyData::FNetDependencyData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 41 · prototype

```
UE::Net::Private::FNetDependencyData::FNetDependencyData()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490105)

<a id="sym-1490117"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateInternalIndexArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 59 · function

```
FInternalNetIndexArray & UE::Net::Private::FNetDependencyData::GetOrCreateInternalIndexArray(FInternalNetRefIndex InternalIndex)
```

Границы Ctags · строки 59–63

```
61 Операция — static_assert(TypeIndex != EArrayType::Count, "Invalid array type index");
62 Возвращает GetOrCreateInternalIndexArray(InternalIndex, TypeIndex)
```

<a id="sym-1490118"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateDependentObjectInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 65 · prototype

```
FDependentObjectInfoArray & UE::Net::Private::FNetDependencyData::GetOrCreateDependentObjectInfoArray(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490108)

<a id="sym-1490119"></a>

## UE::Net::Private::FNetDependencyData::GetDependentObjectInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 66 · function

```
FDependentObjectInfoArray * UE::Net::Private::FNetDependencyData::GetDependentObjectInfoArray(FInternalNetRefIndex InternalIndex)
```

AST · строки 66–75

```
68 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
69 Объявляет — const uint32 ArrayIndex = Entry ? Entry->DependentObjectsInfoArrayIndex : FDependencyInfo::InvalidCacheIndex;
70 Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
72   Возвращает &DependentObjectInfosStorage[ArrayIndex]
74 Возвращает nullptr
```

<a id="sym-1490120"></a>

## UE::Net::Private::FNetDependencyData::GetDependentObjectInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 77 · function

```
TArrayView<const FDependentObjectInfo> UE::Net::Private::FNetDependencyData::GetDependentObjectInfoArray(FInternalNetRefIndex InternalIndex) const
```

AST · строки 77–86

```
79 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
80 Объявляет — const uint32 ArrayIndex = Entry ? Entry->DependentObjectsInfoArrayIndex : FDependencyInfo::InvalidCacheIndex;
81 Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
83   Возвращает MakeArrayView(DependentObjectInfosStorage[ArrayIndex])
85 Возвращает MakeArrayView<const FDependentObjectInfo>(nullptr, 0)
```

<a id="sym-1490121"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateSubObjectConditionalsArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 88 · prototype

```
FSubObjectConditionalsArray & UE::Net::Private::FNetDependencyData::GetOrCreateSubObjectConditionalsArray(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490109)

<a id="sym-1490122"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateInternalChildSubObjectsArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 90 · prototype

```
FInternalNetIndexArray & UE::Net::Private::FNetDependencyData::GetOrCreateInternalChildSubObjectsArray(FInternalNetRefIndex InternalIndex,FSubObjectConditionalsArray * & OutSubObjectConditionals)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490110)

<a id="sym-1490123"></a>

## UE::Net::Private::FNetDependencyData::GetInternalChildSubObjectAndConditionalArrays

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 92 · function

```
bool UE::Net::Private::FNetDependencyData::GetInternalChildSubObjectAndConditionalArrays(FInternalNetRefIndex InternalIndex,FInternalNetIndexArray * & OutChildSubObjectsArray,FSubObjectConditionalsArray * & OutSubObjectConditionals)
```

AST · строки 92–105

```
94 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
95 Объявляет — const uint32 ArrayIndex = Entry ? Entry->ArrayIndices[ChildSubObjects] : FDependencyInfo::InvalidCacheIndex;
97 Если (ArrayIndex == FDependencyInfo::InvalidCacheIndex)
99   Возвращает false
102 Записывает в OutChildSubObjectsArray значение &DependentObjectsStorage[ArrayIndex]
103 Записывает в OutSubObjectConditionals значение Entry->SubObjectConditionalArrayIndex != FDependencyInfo::InvalidCacheIndex ? &SubObjectConditionalsStorage[Entry->SubObjectConditionalArrayIndex] : nullptr
104 Возвращает true
```

<a id="sym-1490124"></a>

## UE::Net::Private::FNetDependencyData::GetChildSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 107 · function

```
bool UE::Net::Private::FNetDependencyData::GetChildSubObjects(FInternalNetRefIndex InternalIndex,FChildSubObjectsInfo & OutInfo) const
```

AST · строки 107–120

```
109 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
110 Объявляет — const uint32 ArrayIndex = Entry ? Entry->ArrayIndices[ChildSubObjects] : FDependencyInfo::InvalidCacheIndex;
111 Если (ArrayIndex == FDependencyInfo::InvalidCacheIndex)
113   Возвращает false
116 Записывает в OutInfo.ChildSubObjects значение DependentObjectsStorage[ArrayIndex].GetData()
117 Записывает в OutInfo.SubObjectLifeTimeConditions значение Entry->SubObjectConditionalArrayIndex != FDependencyInfo::InvalidCacheIndex ? SubObjectConditionalsStorage[Entry->SubObjectConditionalArrayIndex].GetData() : nullptr
118 Записывает в OutInfo.NumSubObjects значение DependentObjectsStorage[ArrayIndex].Num()
119 Возвращает true
```

<a id="sym-1490125"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependentInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 122 · prototype

```
FCreationDependentInfoArray & UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependentInfoArray(FInternalNetRefIndex ParentIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490111)

<a id="sym-1490126"></a>

## UE::Net::Private::FNetDependencyData::FreeCreationDependentInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 124 · prototype

```
void UE::Net::Private::FNetDependencyData::FreeCreationDependentInfoArray(FInternalNetRefIndex ParentIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490112)

<a id="sym-1490127"></a>

## UE::Net::Private::FNetDependencyData::GetCreationDependentInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 126 · function

```
FCreationDependentInfoArray * UE::Net::Private::FNetDependencyData::GetCreationDependentInfoArray(FInternalNetRefIndex ParentIndex)
```

AST · строки 126–135

```
128 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(ParentIndex);
129 Объявляет — const uint32 ArrayIndex = Entry ? Entry->CreationDependentArrayIndex : FDependencyInfo::InvalidCacheIndex;
130 Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
132   Возвращает &CreationDependentInfosStorage[ArrayIndex]
134 Возвращает nullptr
```

<a id="sym-1490128"></a>

## UE::Net::Private::FNetDependencyData::GetCreationDependentInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 137 · function

```
const FCreationDependentInfoArray * UE::Net::Private::FNetDependencyData::GetCreationDependentInfoArray(FInternalNetRefIndex ParentIndex) const
```

AST · строки 137–140

```
139 Возвращает const_cast<FNetDependencyData*>(this)->GetCreationDependentInfoArray(ParentIndex)
```

<a id="sym-1490129"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependencyInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 143 · prototype

```
FCreationDependencyInfoArray & UE::Net::Private::FNetDependencyData::GetOrCreateCreationDependencyInfoArray(FInternalNetRefIndex ChildIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490113)

Комментарий исходника

```
Create or return the creation dependency list of an object
```

<a id="sym-1490130"></a>

## UE::Net::Private::FNetDependencyData::FreeCreationDependencyInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 146 · prototype

```
void UE::Net::Private::FNetDependencyData::FreeCreationDependencyInfoArray(FInternalNetRefIndex ChildIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490114)

Комментарий исходника

```
Liberate the creation dependency list assigned to an object
```

<a id="sym-1490131"></a>

## UE::Net::Private::FNetDependencyData::GetCreationDependencyInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 148 · function

```
FCreationDependencyInfoArray * UE::Net::Private::FNetDependencyData::GetCreationDependencyInfoArray(FInternalNetRefIndex ChildIndex)
```

AST · строки 148–157

```
150 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(ChildIndex);
151 Объявляет — const uint32 ArrayIndex = Entry ? Entry->CreationDependencyArrayIndex : FDependencyInfo::InvalidCacheIndex;
152 Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
154   Возвращает &CreationDependencyInfosStorage[ArrayIndex]
156 Возвращает nullptr
```

<a id="sym-1490132"></a>

## UE::Net::Private::FNetDependencyData::GetCreationDependencyInfoArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 159 · function

```
const FCreationDependencyInfoArray * UE::Net::Private::FNetDependencyData::GetCreationDependencyInfoArray(FInternalNetRefIndex ChildIndex) const
```

AST · строки 159–162

```
161 Возвращает const_cast<FNetDependencyData*>(this)->GetCreationDependencyInfoArray(ChildIndex)
```

<a id="sym-1490133"></a>

## UE::Net::Private::FNetDependencyData::GetInternalIndexArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 165 · function

```
FInternalNetIndexArray * UE::Net::Private::FNetDependencyData::GetInternalIndexArray(FInternalNetRefIndex InternalIndex)
```

AST · строки 165–175

```
167 Операция — static_assert(TypeIndex != EArrayType::Count, "Invalid array type index");
168 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
169 Объявляет — const uint32 ArrayIndex = Entry ? Entry->ArrayIndices[TypeIndex] : FDependencyInfo::InvalidCacheIndex;
170 Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
172   Возвращает &DependentObjectsStorage[ArrayIndex]
174 Возвращает nullptr
```

<a id="sym-1490134"></a>

## UE::Net::Private::FNetDependencyData::GetInternalIndexArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 178 · function

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetDependencyData::GetInternalIndexArray(FInternalNetRefIndex InternalIndex) const
```

AST · строки 178–189

```
180 Операция — static_assert(TypeIndex != EArrayType::Count, "Invalid array type index");
182 Объявляет — const FDependencyInfo* Entry = DependencyInfos.Find(InternalIndex);
183 Объявляет — const uint32 ArrayIndex = Entry ? Entry->ArrayIndices[TypeIndex] : FDependencyInfo::InvalidCacheIndex;
184 Если (ArrayIndex != FDependencyInfo::InvalidCacheIndex)
186   Возвращает MakeArrayView(DependentObjectsStorage[ArrayIndex])
188 Возвращает MakeArrayView<const FInternalNetRefIndex>(nullptr, 0)
```

<a id="sym-1490135"></a>

## UE::Net::Private::FNetDependencyData::FreeStoredDependencyDataForObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 191 · prototype

```
void UE::Net::Private::FNetDependencyData::FreeStoredDependencyDataForObject(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490106)

<a id="sym-1490136"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateInternalIndexArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 206 · prototype

```
FInternalNetIndexArray & UE::Net::Private::FNetDependencyData::GetOrCreateInternalIndexArray(FInternalNetRefIndex InternalIndex,EArrayType Type)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490115)

<a id="sym-1490137"></a>

## UE::Net::Private::FNetDependencyData::GetOrCreateCacheEntry

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetDependencyData.h, строка 207 · prototype

```
FDependencyInfo & UE::Net::Private::FNetDependencyData::GetOrCreateCacheEntry(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490107)

<a id="sym-1490138"></a>

## UE::Net::Private::FNetExports::InitExportRecordForPacket

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.cpp, строка 9 · function

```
void UE::Net::Private::FNetExports::InitExportRecordForPacket()
```

AST · строки 9–13

```
11 Записывает в CurrentExportInfo.NetHandleExportCount значение static_cast<uint32>(NetHandleExports.Count())
12 Записывает в CurrentExportInfo.NetTokenExportCount значение static_cast<uint32>(NetTokenExports.Count())
```

<a id="sym-1490139"></a>

## UE::Net::Private::FNetExports::CommitExportsToRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.cpp, строка 15 · function

```
void UE::Net::Private::FNetExports::CommitExportsToRecord(FExportScope & ExportScope)
```

AST · строки 15–26

```
17 Объявляет — const FNetExportContext::FBatchExports& BatchExports = ExportScope.ExportContext.GetBatchExports();
18 Перебор — for (FNetRefHandle Handle : BatchExports.HandlesExportedInCurrentBatch)
20   Вызывает NetHandleExports.Enqueue(Handle)
22 Перебор — for (FNetToken Token : BatchExports.NetTokensExportedInCurrentBatch)
24   Вызывает NetTokenExports.Enqueue(Token)
```

<a id="sym-1490140"></a>

## UE::Net::Private::FNetExports::PushExportRecordForPacket

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.cpp, строка 28 · function

```
void UE::Net::Private::FNetExports::PushExportRecordForPacket()
```

AST · строки 28–34

```
30 Объявляет — FExportInfo Info;
31 Записывает в Info.NetHandleExportCount значение static_cast<uint32>(NetHandleExports.Count()) - CurrentExportInfo.NetHandleExportCount
32 Записывает в Info.NetTokenExportCount значение static_cast<uint32>(NetTokenExports.Count()) - CurrentExportInfo.NetTokenExportCount
33 Вызывает ExportRecord.Enqueue(Info)
```

<a id="sym-1490141"></a>

## UE::Net::Private::FNetExports::AcknowledgeBatchExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.cpp, строка 36 · function

```
void UE::Net::Private::FNetExports::AcknowledgeBatchExports(const FNetExportContext::FBatchExports & BatchExports)
```

AST · строки 36–40

```
38 Вызывает AcknowledgedExports.AcknowledgedExportedHandles.Append(BatchExports.HandlesExportedInCurrentBatch)
39 Вызывает AcknowledgedExports.AcknowledgedExportedNetTokens.Append(BatchExports.NetTokensExportedInCurrentBatch)
```

<a id="sym-1490142"></a>

## UE::Net::Private::FNetExports::PopExportRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.cpp, строка 42 · function

```
FNetExports::FExportInfo UE::Net::Private::FNetExports::PopExportRecord()
```

AST · строки 42–50

```
44 Вызывает check(ExportRecord.Count())
46 Объявляет — const FExportInfo ExportInfo = ExportRecord.Peek();
47 Вызывает ExportRecord.Pop()
49 Возвращает ExportInfo
```

<a id="sym-1490143"></a>

## UE::Net::Private::FNetExports::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.cpp, строка 52 · function

```
void UE::Net::Private::FNetExports::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status)
```

AST · строки 52–79

```
54 Объявляет — FExportInfo ExportInfo = PopExportRecord();
55 Если (Status == UE::Net::EPacketDeliveryStatus::Delivered)
57   Объявляет — uint32 NetHandleExportCount = ExportInfo.NetHandleExportCount;
58   Цикл с условием — while (NetHandleExportCount)
60     Объявляет — FNetRefHandle Handle = NetHandleExports.PeekNoCheck();
61     Вызывает AcknowledgedExports.AcknowledgedExportedHandles.Add(Handle)
62     Вызывает NetHandleExports.PopNoCheck()
63     Операция — --NetHandleExportCount
65   Объявляет — uint32 NetTokenExportCount = ExportInfo.NetTokenExportCount;
66   Цикл с условием — while (NetTokenExportCount)
68     Объявляет — FNetToken Token = NetTokenExports.PeekNoCheck();
69     Вызывает AcknowledgedExports.AcknowledgedExportedNetTokens.Add(Token)
70     Вызывает NetTokenExports.PopNoCheck()
71     Операция — --NetTokenExportCount
74 Иначе
76   Вызывает NetHandleExports.PopNoCheck(ExportInfo.NetHandleExportCount)
77   Вызывает NetTokenExports.PopNoCheck(ExportInfo.NetTokenExportCount)
```

<a id="sym-1490144"></a>

## UE::Net::Private::FNetExports::FExportScope::~FExportScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 24 · prototype

```
UE::Net::Private::FNetExports::FExportScope::~FExportScope()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490154)

<a id="sym-1490145"></a>

## UE::Net::Private::FNetExports::FExportScope::FExportScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 29 · prototype

```
UE::Net::Private::FNetExports::FExportScope::FExportScope(FNetSerializationContext & InContext,const FNetExportContext::FAcknowledgedExports & InAcknowledgedExports,FNetExportContext::FBatchExports & BatchExports)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490153)

<a id="sym-1490146"></a>

## UE::Net::Private::FNetExports::InitExportRecordForPacket

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 39 · prototype

```
void UE::Net::Private::FNetExports::InitExportRecordForPacket()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490138)

Комментарий исходника

```
Call at the beginning of the packet to store the current state of exports
```

<a id="sym-1490147"></a>

## UE::Net::Private::FNetExports::CommitExportsToRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 42 · prototype

```
void UE::Net::Private::FNetExports::CommitExportsToRecord(FExportScope & ExportScope)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490139)

Комментарий исходника

```
Commit exports from exported during current batch
```

<a id="sym-1490148"></a>

## UE::Net::Private::FNetExports::PushExportRecordForPacket

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 45 · prototype

```
void UE::Net::Private::FNetExports::PushExportRecordForPacket()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490140)

Комментарий исходника

```
Call at the end of the packet to store record of any new exports committed during the frame
```

<a id="sym-1490149"></a>

## UE::Net::Private::FNetExports::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 47 · prototype

```
void UE::Net::Private::FNetExports::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490143)

<a id="sym-1490150"></a>

## UE::Net::Private::FNetExports::AcknowledgeBatchExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 50 · prototype

```
void UE::Net::Private::FNetExports::AcknowledgeBatchExports(const FNetExportContext::FBatchExports & BatchExports)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490141)

Комментарий исходника

```
Explicitly acknowledge exports, this is used for exports originating from out of band batches
```

<a id="sym-1490151"></a>

## UE::Net::Private::FNetExports::MakeExportScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 53 · function

```
FExportScope UE::Net::Private::FNetExports::MakeExportScope(UE::Net::FNetSerializationContext & Context,FNetExportContext::FBatchExports & BatchExports)
```

Возвращает результат FExportScope с аргументами Context, AcknowledgedExports, BatchExports. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FExportScope(Context, AcknowledgedExports, BatchExports)
```

<a id="sym-1490152"></a>

## UE::Net::Private::FNetExports::PopExportRecord

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 63 · prototype

```
FExportInfo UE::Net::Private::FNetExports::PopExportRecord()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490142)

<a id="sym-1490153"></a>

## UE::Net::Private::FNetExports::FExportScope::FExportScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 77 · function

```
UE::Net::Private::FNetExports::FExportScope::FExportScope(FNetSerializationContext & InContext,const FNetExportContext::FAcknowledgedExports & AcknowledgedExports,FNetExportContext::FBatchExports & BatchExports)
```

Передаёт управление Context.SetExportContext с аргументами &ExportContext. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 77–83

```
82 Вызывает Context.SetExportContext(&ExportContext)
```

<a id="sym-1490154"></a>

## UE::Net::Private::FNetExports::FExportScope::~FExportScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetExports.h, строка 85 · function

```
UE::Net::Private::FNetExports::FExportScope::~FExportScope()
```

Передаёт управление Context.SetExportContext с аргументами OldExportContext. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 85–88

```
87 Вызывает Context.SetExportContext(OldExportContext)
```

<a id="sym-1490155"></a>

## UNetObjectFactory::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 33 · function

```
void UNetObjectFactory::Init(UE::Net::FNetObjectFactoryId InId,UObjectReplicationBridge * InBridge)
```

AST · строки 33–39

```
35 Записывает в FactoryId значение InId
36 Записывает в Bridge значение InBridge
38 Вызывает OnInit()
```

<a id="sym-1490156"></a>

## UNetObjectFactory::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 41 · function

```
void UNetObjectFactory::Deinit()
```

AST · строки 41–46

```
43 Вызывает OnDeinit()
45 Записывает в Bridge значение nullptr
```

<a id="sym-1490157"></a>

## UNetObjectFactory::PostReceiveUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 48 · function

```
void UNetObjectFactory::PostReceiveUpdate()
```

Передаёт управление OnPostReceiveUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает OnPostReceiveUpdate()
```

<a id="sym-1490158"></a>

## UNetObjectFactory::CreateHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 53 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetObjectFactory::CreateHeader(UE::Net::FNetRefHandle Handle,UE::Net::FReplicationProtocolIdentifier ProtocolId)
```

AST с фрагментами · строки 53–88

```
55 Объявляет — using namespace UE::Net;
57 Объявляет — const bool bIsValid = Bridge->IsReplicatedHandle(Handle);
58 Если (UNLIKELY(!bIsValid))
60   Вызывает ensureMsgf(bIsValid, TEXT("%s::CreateLocalHeader received invalid or non-replicated handle: %s"), *GetNameSafe(GetClass()), *Handle.ToString())
61   Возвращает nullptr
65 Объявляет — TUniquePtr<FNetObjectCreationHeader> Header;
66 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
67   Если (UE::Net::Private::FBridgeSerialization::IsReplicatingTransactionally(Bridge) && !AutoRTFM::IsTransactional())
69     Вызывает UE::RemoteExecutor::ExecuteTransactional(UE::Net::Private::CreateAndFillHeaderTransactionName, [this, &Header, Handle]() { Header = CreateAndFillHeader(Handle); })
74   Фрагмент с неоднозначным синтаксисом — else
77 Записывает в Header значение CreateAndFillHeader(Handle)
80 Если (LIKELY(Header.IsValid()))
82   Вызывает Header->SetProtocolId(ProtocolId)
83   Вызывает Header->SetFactoryId(FactoryId)
84   Возвращает Header
87 Возвращает nullptr
```

<a id="sym-1490159"></a>

## UNetObjectFactory::CreateHeader::__anon7f2fc1790102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 70 · function

```
UNetObjectFactory::CreateHeader::__anon7f2fc1790102()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this, &Header, Handle]
71 Записывает в Header значение CreateAndFillHeader(Handle)
```

<a id="sym-1490160"></a>

## UNetObjectFactory::WriteHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 90 · function

```
bool UNetObjectFactory::WriteHeader(UE::Net::FNetRefHandle Handle,UE::Net::FNetSerializationContext & Serialization,const UE::Net::FNetObjectCreationHeader * Header)
```

AST · строки 90–124

```
92 Объявляет — using namespace UE::Net;
94 Объявляет — FNetBitStreamWriter* Writer = Serialization.GetBitStreamWriter();
95 Вызывает check(Writer)
97 Вызывает check(Header->GetNetFactoryId() == FactoryId)
98 Вызывает check(FactoryId != InvalidNetObjectFactoryId)
101 Вызывает Writer->WriteBits(Header->GetNetFactoryId(), FNetObjectFactoryRegistry::GetMaxBits())
102 Вызывает Writer->WriteBits(Header->GetProtocolId(), 32)
104 Ветка препроцессора — #if IRIS_CREATIONHEADER_BITGUARD
106   Объявляет — const uint32 StartPos = Writer->GetPosBits();
107   Вызывает Writer->WriteBits(0, 32)
111 Объявляет — const bool bSuccess = SerializeHeader(FCreationHeaderContext(Handle, Bridge, this, Serialization), Header);
113 Ветка препроцессора — #if IRIS_CREATIONHEADER_BITGUARD
114   Если (bSuccess && !Writer->IsOverflown())
117     Объявляет — const uint32 BitsWritten = Writer->GetPosBits() - StartPos;
118     Объявляет — FNetBitStreamWriteScope WriteScope(*Writer, StartPos);
119     Вызывает Writer->WriteBits(BitsWritten, 32)
123 Возвращает bSuccess && !Writer->IsOverflown()
```

<a id="sym-1490161"></a>

## UNetObjectFactory::ReadHeader

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 126 · function

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetObjectFactory::ReadHeader(UE::Net::FNetRefHandle Handle,UE::Net::FNetSerializationContext & Serialization)
```

AST · строки 126–163

```
128 Объявляет — using namespace UE::Net;
130 Объявляет — FNetBitStreamReader* Reader = Serialization.GetBitStreamReader();
131 Вызывает check(Reader)
134 Объявляет — const FReplicationProtocolIdentifier ProtocolId = Reader->ReadBits(32);
136 Ветка препроцессора — #if IRIS_CREATIONHEADER_BITGUARD
138   Объявляет — const uint32 StartPos = Reader->GetPosBits();
139   Объявляет — const uint32 ExpectedReadBits = Reader->ReadBits(32);
142 Объявляет — TUniquePtr<FNetObjectCreationHeader> Header = CreateAndDeserializeHeader(FCreationHeaderContext(Handle, Bridge, this, Serialization));
144 Ветка препроцессора — #if IRIS_CREATIONHEADER_BITGUARD
145   Объявляет — const uint32 ActualReadBits = Reader->GetPosBits() - StartPos;
146   Если (ActualReadBits != ExpectedReadBits)
148     Вызывает Reader->DoOverflow()
149     Вызывает UE_LOGF(LogIris, Error, "Found deserialization error in %ls for %ls. Header: %ls. Source wrote %u bits but we read %u bits (delta: %d)", *GetName(), *Handle.ToString(), Header.IsValid() ? *Header->ToString() : TEXT("invalid"), ExpectedReadBits, ActualReadBits, (ActualReadBits-ExpectedReadBits))
150     Вызывает ensureMsgf(ActualReadBits == ExpectedReadBits, TEXT("Found deserialization error in %s for %s"), *GetName(), *Handle.ToString())
151     Возвращает nullptr
155 Если (LIKELY(Header.IsValid() && !Reader->IsOverflown()))
157   Вызывает Header->SetFactoryId(FactoryId)
158   Вызывает Header->SetProtocolId(ProtocolId)
159   Возвращает Header
162 Возвращает nullptr
```

<a id="sym-1490162"></a>

## LexToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactory.cpp, строка 167 · function

```
const TCHAR * LexToString(UE::Net::EDetachReason Reason)
```

AST · строки 167–204

```
169 Объявляет — using namespace UE::Net;
171 Выбор ветви — switch (Reason)
173   Ветка EDetachReason::Stopped
175     Возвращает TEXT("Stopped")
178   Ветка EDetachReason::NoLongerRelevant
180     Возвращает TEXT("NoLongerRelevant")
183   Ветка EDetachReason::StaticDestroyed
185     Возвращает TEXT("StaticDestroyed")
188   Ветка EDetachReason::TornOff
190     Возвращает TEXT("TornOff")
193   Ветка EDetachReason::RootObjectStillRelevant
195     Возвращает TEXT("RootObjectStillRelevant")
198   Ветка default
200     Вызывает ensure(false)
201     Возвращает TEXT("Missing")
```

<a id="sym-1490163"></a>

## UE::Net::FNetObjectFactoryRegistry::SetFactoryRegistrationAllowed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactoryRegistry.cpp, строка 18 · function

```
void UE::Net::FNetObjectFactoryRegistry::SetFactoryRegistrationAllowed(bool bAllowed)
```

Выполняет присваивание UE::Net::Private::bIsFactoryRegistrationAllowed из bAllowed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в UE::Net::Private::bIsFactoryRegistrationAllowed значение bAllowed
```

<a id="sym-1490164"></a>

## UE::Net::FNetObjectFactoryRegistry::RegisterFactory

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactoryRegistry.cpp, строка 23 · function

```
void UE::Net::FNetObjectFactoryRegistry::RegisterFactory(UClass * FactoryClass,FName FactoryName)
```

AST · строки 23–94

```
25 Объявляет — using namespace UE::Net::Private;
28 Если (!bIsFactoryRegistrationAllowed)
30   Вызывает UE_LOGF(LogIris, Error, "FNetObjectFactoryRegistry::RegisterFactory cannot register factory: %ls name: %ls because it was called while Iris replication was already started", *GetNameSafe(FactoryClass), *FactoryName.ToString())
31   Вызывает check(bIsFactoryRegistrationAllowed)
32   Завершает вызов без значения
35 Вызывает check(FactoryClass)
37 Если (FactoryName.IsNone())
39   Вызывает checkf(!FactoryName.IsNone(), TEXT("FNetObjectFactoryRegistry::RegisterFactory cannot register %s due to invalid name"), *GetNameSafe(FactoryClass))
40   Завершает вызов без значения
43 Если (NetFactories.Num() >= MaxFactories)
45   Вызывает UE_LOGF(LogIris, Error, "FNetObjectFactoryRegistry::RegisterFactory already has %u factories registered. Cannot register factory: %ls with name: %ls", MaxFactories, *GetNameSafe(FactoryClass), *FactoryName.ToString())
46   Вызывает ensure(false)
47   Завершает вызов без значения
51 Перебор — for (const FFactoryData& FactoryData : NetFactories)
53   Если (FactoryData.Name == FactoryName)
55     Вызывает UE_LOGF(LogIris, Error, "FNetObjectFactoryRegistry::RegisterFactory cannot register factory: %ls with name: %ls. This name is already used by factory: %ls id: %u", *GetNameSafe(FactoryClass), *FactoryName.ToString(), *GetNameSafe(FactoryData.NetFactoryClass.Get()), FactoryData.Id)
56     Вызывает ensure(false)
57     Завершает вызов без значения
62 Если (!FactoryClass->IsChildOf<UNetObjectFactory>())
64   Вызывает checkf(FactoryClass->IsChildOf<UNetObjectFactory>(), TEXT("FNetObjectFactoryRegistry::RegisterFactory factory: %s name: %s is not derived from UNetObjectFactory."), *GetNameSafe(FactoryClass), *FactoryName.ToString())
65   Завершает вызов без значения
69 Объявляет — int32 Index = NetFactories.IndexOfByPredicate([](const FFactoryData& rhs) { return rhs.Name == NAME_None; });
74 Если (Index != INDEX_NONE)
76   Записывает в NetFactories[Index] значение FFactoryData { .Name = FactoryName, .Id = IntCastChecked<FNetObjectFactoryId>(Index), .NetFactoryClass = FactoryClass, }
83 Иначе
85   Записывает в Index значение NetFactories.Emplace(FFactoryData { .Name = FactoryName, .NetFactoryClass = FactoryClass, })
90   Записывает в NetFactories[Index].Id значение IntCastChecked<FNetObjectFactoryId>(Index)
93 Вызывает UE_LOGF(LogIris, Verbose, "FNetObjectFactoryRegistry::RegisterFactory has registered factory: %ls name: %ls id: %u", *GetNameSafe(NetFactories[Index].NetFactoryClass.Get()), *NetFactories[Index].Name.ToString(), NetFactories[Index].Id)
```

<a id="sym-1490165"></a>

## UE::Net::FNetObjectFactoryRegistry::RegisterFactory::__anoncce948120102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactoryRegistry.cpp, строка 70 · function

```
UE::Net::FNetObjectFactoryRegistry::RegisterFactory::__anoncce948120102(const FFactoryData& rhs)
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — []
71 Возвращает rhs.Name == NAME_None
```

<a id="sym-1490166"></a>

## UE::Net::FNetObjectFactoryRegistry::UnregisterFactory

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactoryRegistry.cpp, строка 96 · function

```
void UE::Net::FNetObjectFactoryRegistry::UnregisterFactory(FName FactoryName)
```

AST · строки 96–123

```
98 Объявляет — using namespace UE::Net::Private;
101 Если (!bIsFactoryRegistrationAllowed)
103   Вызывает UE_LOGF(LogIris, Error, "FNetObjectFactoryRegistry::UnregisterFactory cannot unregister factory name: %ls because it was called while Iris replication was already started", *FactoryName.ToString())
104   Вызывает check(bIsFactoryRegistrationAllowed)
105   Завершает вызов без значения
108 Цикл — for (int32 Index=0; Index < NetFactories.Num(); ++Index)
110   Объявляет — const FFactoryData& Data = NetFactories[Index];
111   Если (Data.Name == FactoryName)
113     Вызывает UE_LOGF(LogIris, Verbose, "FNetObjectFactoryRegistry::UnregisterFactory is unregistering factory: %ls name: %ls id: %u", *GetNameSafe(Data.NetFactoryClass.Get()), *Data.Name.ToString(), Data.Id)
116     Записывает в NetFactories[Index] значение FFactoryData{}
117     Завершает вызов без значения
121 Вызывает UE_LOGF(LogIris, Error, "FNetObjectFactoryRegistry::UnregisterFactory could not find any factories using name: %ls", *FactoryName.ToString())
122 Вызывает ensure(false)
```

<a id="sym-1490167"></a>

## UE::Net::FNetObjectFactoryRegistry::GetFactoryIdFromName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactoryRegistry.cpp, строка 125 · function

```
FNetObjectFactoryId UE::Net::FNetObjectFactoryRegistry::GetFactoryIdFromName(FName FactoryName)
```

AST · строки 125–136

```
127 Перебор — for (const FFactoryData& Data : NetFactories)
129   Если (Data.Name == FactoryName)
131     Возвращает Data.Id
135 Возвращает InvalidNetObjectFactoryId
```

<a id="sym-1490168"></a>

## UE::Net::FNetObjectFactoryRegistry::IsValidFactoryId

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetObjectFactoryRegistry.cpp, строка 138 · function

```
bool UE::Net::FNetObjectFactoryRegistry::IsValidFactoryId(FNetObjectFactoryId Id)
```

AST · строки 138–146

```
140 Если (NetFactories.IsValidIndex(Id))
142   Возвращает !NetFactories[Id].Name.IsNone()
145 Возвращает false
```

<a id="sym-1490169"></a>

## UE::Net::FNetRefHandle::ToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandle.cpp, строка 11 · function

```
FString UE::Net::FNetRefHandle::ToString() const
```

AST с фрагментами · строки 11–22

```
13 Если (IsCompleteHandle())
15   Объявляет — const uint32 ReplicationSystemIdToDisplay = GetReplicationSystemId();
16   Возвращает FString::Printf(TEXT("NetRefHandle (Id=%" UINT64_FMT "):(RepSystemId=%u)"), GetId(), ReplicationSystemIdToDisplay)
18 Иначе
20   Возвращает FString::Printf(TEXT("NetRefHandle (Id=%" UINT64_FMT "):(RepSystemId=?)"), GetId())
```

<a id="sym-1490170"></a>

## UE::Net::FNetRefHandle::ToCompactString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandle.cpp, строка 24 · function

```
FString UE::Net::FNetRefHandle::ToCompactString() const
```

AST с фрагментами · строки 24–35

```
26 Если (IsCompleteHandle())
28   Объявляет — const uint32 ReplicationSystemIdToDisplay = GetReplicationSystemId();
29   Возвращает FString::Printf(TEXT("%" UINT64_FMT ":%u"), GetId(), ReplicationSystemIdToDisplay)
31 Иначе
33   Возвращает FString::Printf(TEXT("%" UINT64_FMT ":?"), GetId())
```

<a id="sym-1490171"></a>

## operator <<

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandle.cpp, строка 39 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const UE::Net::FNetRefHandle & NetRefHandle)
```

Границы Ctags с фрагментами · строки 39–52

```
41 Если (NetRefHandle.IsCompleteHandle())
43   Объявляет — const uint32 ReplicationSystemIdToDisplay = NetRefHandle.GetReplicationSystemId();
44   Вызывает Builder.Appendf(TEXT("NetRefHandle (Id=%" UINT64_FMT "):(RepSystemId=%u)"), NetRefHandle.GetId(), ReplicationSystemIdToDisplay)
46 Иначе
48   Вызывает Builder.Appendf(TEXT("NetRefHandle (Id=%" UINT64_FMT "):(RepSystemId=?)"), NetRefHandle.GetId())
51 Возвращает Builder
```

<a id="sym-1490172"></a>

## operator <<

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandle.cpp, строка 54 · function

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,const UE::Net::FNetRefHandle & NetRefHandle)
```

Границы Ctags с фрагментами · строки 54–67

```
56 Если (NetRefHandle.IsCompleteHandle())
58   Объявляет — const uint32 ReplicationSystemIdToDisplay = NetRefHandle.GetReplicationSystemId();
59   Вызывает Builder.Appendf("NetRefHandle (Id=%" UINT64_FMT "):(RepSystemId=%u)", NetRefHandle.GetId(), ReplicationSystemIdToDisplay)
61 Иначе
63   Вызывает Builder.Appendf("NetRefHandle (Id=%" UINT64_FMT "):(RepSystemId=?)", NetRefHandle.GetId())
66 Возвращает Builder
```

<a id="sym-1490173"></a>

## operator <<

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandle.cpp, строка 69 · function

```
FArchive & operator <<(FArchive & Ar,UE::Net::FNetRefHandle & RefHandle)
```

Границы Ctags · строки 69–102

```
71 Объявляет — using namespace UE::Net;
73 Если (Ar.IsSaving())
75   Объявляет — bool bIsValid = RefHandle.IsValid();
76   Вызывает Ar.SerializeBits(&bIsValid, 1U)
77   Если (bIsValid)
79     Объявляет — uint64 IdBits = RefHandle.GetId();
80     Вызывает Ar.SerializeIntPacked64(IdBits)
83 Иначе
83   Если (Ar.IsLoading())
85     Объявляет — FNetRefHandle Handle;
87     Объявляет — bool bIsValid = false;
88     Вызывает Ar.SerializeBits(&bIsValid, 1U)
89     Если (bIsValid)
91       Объявляет — uint64 NetId = 0U;
92       Вызывает Ar.SerializeIntPacked64(NetId)
93       Если (!Ar.IsError())
95         Записывает в Handle значение Private::FNetRefHandleManager::MakeNetRefHandleFromId(NetId)
99     Записывает в RefHandle значение Handle
101 Возвращает Ar
```

<a id="sym-1490174"></a>

## URemoteObjectNetRefHandleGenerator::Bind

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleGenerator.cpp, строка 8 · function

```
void URemoteObjectNetRefHandleGenerator::Bind(UE::Net::FNetRefHandleGeneratorBindParams & Params)
```

AST · строки 8–43

```
10 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
11   Если (ensure(Params.ObjectToNetRefHandleSerial))
13     Вызывает Params.ObjectToNetRefHandleSerial->BindLambda([](const TObjectPtr<const UObject>& ObjectPtr) { const FRemoteObjectId RemoteObjectId = ObjectPtr.GetRemoteId(); const uint64 RemoteObjectIdValue = RemoteObjectId.GetIdNumber(); // Shift away the reserved bits in FRemoteObjectId so we're just left with the server id and serial number // which will be embedded in the NetRefHandle serial. const uint64 Serial = (RemoteObjectIdValue >> REMOTE_OBJECT_RESERVED_BIT_SIZE); UE_LOGF(LogIris, Verbose, "URemoteObjectNetRefHandleGenerator: Mapping FNetRefHandle from FRemoteObjectId for object %ls", *ObjectPtr->GetName()); return Serial; })
28   Если (ensure(Params.NetRefHandleSerialToObject))
30     Вызывает Params.NetRefHandleSerialToObject->BindLambda([](const uint64 Serial) { // Shift left to made room for the reserved bits on FRemoteObjectId. const uint64 RemoteObjectIdValue = (Serial << REMOTE_OBJECT_RESERVED_BIT_SIZE); const FRemoteObjectId RemoteObjectId = FRemoteObjectId::CreateFromInt(RemoteObjectIdValue).GetLocalized(); return TObjectPtr<UObject>(FObjectPtr(RemoteObjectId)); })
39   Ветка препроцессора — #else
40     Вызывает ensureMsgf(0, TEXT("URemoteObjectNetRefHandleGenerator: Requires UE_WITH_REMOTE_OBJECT_HANDLE to be defined."))
41     Вызывает UE_LOGF(LogIris, Error, "URemoteObjectNetRefHandleGenerator: Requires UE_WITH_REMOTE_OBJECT_HANDLE to be defined.")
```

<a id="sym-1490175"></a>

## URemoteObjectNetRefHandleGenerator::Bind::__anon5e929efa0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleGenerator.cpp, строка 14 · function

```
URemoteObjectNetRefHandleGenerator::Bind::__anon5e929efa0102(const TObjectPtr<const UObject>& ObjectPtr)
```

Лямбда AST · строки 14–25

```
13 Захват лямбды — []
15 Объявляет — const FRemoteObjectId RemoteObjectId = ObjectPtr.GetRemoteId();
16 Объявляет — const uint64 RemoteObjectIdValue = RemoteObjectId.GetIdNumber();
20 Объявляет — const uint64 Serial = (RemoteObjectIdValue >> REMOTE_OBJECT_RESERVED_BIT_SIZE);
22 Вызывает UE_LOGF(LogIris, Verbose, "URemoteObjectNetRefHandleGenerator: Mapping FNetRefHandle from FRemoteObjectId for object %ls", *ObjectPtr->GetName())
24 Возвращает Serial
```

<a id="sym-1490176"></a>

## URemoteObjectNetRefHandleGenerator::Bind::__anon5e929efa0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleGenerator.cpp, строка 31 · function

```
URemoteObjectNetRefHandleGenerator::Bind::__anon5e929efa0202(const uint64 Serial)
```

Лямбда AST · строки 31–37

```
30 Захват лямбды — []
33 Объявляет — const uint64 RemoteObjectIdValue = (Serial << REMOTE_OBJECT_RESERVED_BIT_SIZE);
34 Объявляет — const FRemoteObjectId RemoteObjectId = FRemoteObjectId::CreateFromInt(RemoteObjectIdValue).GetLocalized();
36 Возвращает TObjectPtr<UObject>(FObjectPtr(RemoteObjectId))
```

<a id="sym-1490177"></a>

## UMultiServerNetRefHandleGenerator::Bind

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleGenerator.cpp, строка 45 · function

```
void UMultiServerNetRefHandleGenerator::Bind(UE::Net::FNetRefHandleGeneratorBindParams & Params)
```

AST с фрагментами · строки 45–103

```
47 Записывает в NextSerial значение InitialSerial
49 Объявляет — const uint64 LocalNumServerIdBits = NumServerIdBits;
50 Объявляет — const uint32 LocalServerId = ServerId;
52 Если (LocalNumServerIdBits <= 0 || NumServerIdBits >= UE_NET_IRIS_NETREFHANDLE_SERIAL_SIZE)
54   Вызывает UE_LOGF(LogIris, Error, "UMultiServerNetRefHandleGenerator: An invalid value of NumServerIdBits was provided.")
55   Завершает вызов без значения
58 Объявляет — const uint64 NumSerialBits = UE_NET_IRIS_NETREFHANDLE_SERIAL_SIZE - NumServerIdBits;
59 Если (NumSerialBits <= 0)
61   Вызывает UE_LOGF(LogIris, Error, "UMultiServerNetRefHandleGenerator: No space has been reserved for the serial number.")
65 Вызывает check(UE_NET_IRIS_NETREFHANDLE_SERIAL_SIZE <= 64)
66 Вызывает check(LocalNumServerIdBits + NumSerialBits == UE_NET_IRIS_NETREFHANDLE_SERIAL_SIZE)
68 Объявляет — const uint64 LargestServerId = UE::Net::LargestBitValueForBits(LocalNumServerIdBits);
69 Объявляет — const uint64 LargestSerial = UE::Net::LargestBitValueForBits(NumSerialBits);
71 Если (!ensureMsgf(ServerId < LargestServerId, TEXT("UMultiServerNetRefHandleGenerator: The server id %u is larger than the largest supported value of %llu"), ServerId, LargestServerId))
73   Завершает вызов без значения
76 Вызывает UE_LOGF(LogIris, Log, "UMultiServerNetRefHandleGenerator: ServerId=%u NumServerIdBits=%llu InitialSerial=%llu", ServerId, LocalNumServerIdBits, NextSerial)
78 Если (ensure(Params.ObjectToNetRefHandleSerial))
80   Вызывает Params.ObjectToNetRefHandleSerial->BindLambda([this, LargestSerial, LocalNumServerIdBits, LocalServerId](const TObjectPtr<const UObject>& ObjectPtr) { const uint64 Serial = NextSerial; if (!ensureMsgf(Serial < LargestSerial, TEXT("UMultiServerNetRefHandleGenerator: The serial %llu is larger than the largest supported value of %llu"), Serial, LargestSerial)) { // This is equivelant to FNetRefHandle::GetInvalid(). return 0ULL; } NextSerial++; const uint64 FinalNetRefHandleSerial = (Serial << LocalNumServerIdBits) | LocalServerId; UE_LOGF(LogIris, Verbose, "UMultiServerNetRefHandleGenerator: Assigning FNetRefHandle serial %llu (ServerId=%u Serial=%llu) for object %ls", FinalNetRefHandleSerial, LocalServerId, Serial, *GetNameSafe(ObjectPtr)); return FinalNetRefHandleSerial; })
```

<a id="sym-1490178"></a>

## UMultiServerNetRefHandleGenerator::Bind::__anon5e929efa0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleGenerator.cpp, строка 81 · function

```
UMultiServerNetRefHandleGenerator::Bind::__anon5e929efa0302(const TObjectPtr<const UObject>& ObjectPtr)
```

Лямбда AST · строки 81–101

```
80 Захват лямбды — [this, LargestSerial, LocalNumServerIdBits, LocalServerId]
82 Объявляет — const uint64 Serial = NextSerial;
84 Если (!ensureMsgf(Serial < LargestSerial, TEXT("UMultiServerNetRefHandleGenerator: The serial %llu is larger than the largest supported value of %llu"), Serial, LargestSerial))
87   Возвращает 0ULL
90 Операция — NextSerial++
92 Объявляет — const uint64 FinalNetRefHandleSerial = (Serial << LocalNumServerIdBits) | LocalServerId;
94 Вызывает UE_LOGF(LogIris, Verbose, "UMultiServerNetRefHandleGenerator: Assigning FNetRefHandle serial %llu (ServerId=%u Serial=%llu) for object %ls", FinalNetRefHandleSerial, LocalServerId, Serial, *GetNameSafe(ObjectPtr))
100 Возвращает FinalNetRefHandleSerial
```

<a id="sym-1490179"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 31 · prototype

```
CSV_DEFINE_CATEGORY(IrisCommon,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1490180"></a>

## UE::Net::Private::GetDetachReasonBitsNeeded

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 50 · prototype

```
static_assert (<=8U,"EInternalDetachReason is a uint8") UE::Net::Private::GetDetachReasonBitsNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1490181"></a>

## UE::Net::Private::LexToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 52 · function

```
const TCHAR * UE::Net::Private::LexToString(EInternalDetachReason DetachReason)
```

AST · строки 52–77

```
54 Выбор ветви — switch (DetachReason)
56   Ветка EInternalDetachReason::Normal
57     Возвращает TEXT("Normal")
58   Ветка EInternalDetachReason::NotRelevant
59     Возвращает TEXT("NotRelevant")
60   Ветка EInternalDetachReason::StaticDestroyed
61     Возвращает TEXT("StaticDestroyed")
62   Ветка EInternalDetachReason::ProxyReuse
63     Возвращает TEXT("ProxyReuse")
64   Ветка EInternalDetachReason::TornOff
65     Возвращает TEXT("TornOff")
66   Ветка EInternalDetachReason::Max
68     Вызывает ensureMsgf(false, TEXT("Max entry should never be used except for calculating the bits needed"))
69     Возвращает TEXT("Max")
71   Ветка default
73     Вызывает ensure(false)
74     Возвращает TEXT("Missing")
75     Операция — ;
```

<a id="sym-1490182"></a>

## UE::Net::Private::IsValidIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 79 · function

```
bool UE::Net::Private::IsValidIndex(FInternalNetRefIndex InternalIndex)
```

Результат определяет оператор != для левого операнда InternalIndex и правого операнда InvalidInternalNetRefIndex.

AST · строки 79–82

```
81 Возвращает InternalIndex != InvalidInternalNetRefIndex
```

<a id="sym-1490183"></a>

## UE::Net::Private::FNetRefHandleManager::FNetRefHandleManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 84 · function

```
UE::Net::Private::FNetRefHandleManager::FNetRefHandleManager(FReplicationProtocolManager & InReplicationProtocolManager)
```

AST · строки 84–88

```
85 Инициализирует — : ReplicationProtocolManager(InReplicationProtocolManager)
87 Операция — static_assert(InvalidInternalNetRefIndex == 0, "InvalidInternalNetRefIndex has an unexpected value");
```

<a id="sym-1490184"></a>

## UE::Net::Private::FNetRefHandleManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 90 · function

```
void UE::Net::Private::FNetRefHandleManager::Init(const FInitParams & InitParams)
```

AST · строки 90–153

```
92 Если (InitParams.InitialNetRefHandleIndex > 0)
94   Записывает в NextStaticHandleIndex значение InitParams.InitialNetRefHandleIndex
97 Если (InitParams.InitialNetRefHandleIndex > 0)
99   Записывает в NextDynamicHandleIndex значение InitParams.InitialNetRefHandleIndex
102 Записывает в MaxActiveObjectCount значение FNetBitArray::RoundUpToMaxWordBitCount(InitParams.MaxActiveObjectCount)
103 Записывает в InternalNetRefIndexGrowSize значение InitParams.InternalNetRefIndexGrowSize > 0 ? FNetBitArray::RoundUpToMaxWordBitCount(InitParams.InternalNetRefIndexGrowSize) : MaxActiveObjectCount
105 Записывает в ReplicationSystemId значение InitParams.ReplicationSystemId
108 Объявляет — uint32 PreAllocatedNetChunkedArrayCount = FMath::Clamp(InitParams.NetChunkedArrayCount, 1U, MaxActiveObjectCount);
111 Записывает в HighestNetChunkedArrayInternalIndex значение PreAllocatedNetChunkedArrayCount - 1
114 Записывает в CurrentMaxInternalNetRefIndex значение InitParams.InternalNetRefIndexInitSize > 0 ? FMath::Min(InitParams.InternalNetRefIndexInitSize, MaxActiveObjectCount) : MaxActiveObjectCount
115 Записывает в CurrentMaxInternalNetRefIndex значение FNetBitArray::RoundUpToMaxWordBitCount(CurrentMaxInternalNetRefIndex)
117 Вызывает UE_LOGF(LogIris, Log, "NetRefHandleManager: Configured with MaxActiveObjectCount=%d, MaxInternalNetRefIndex: %u, Grow=%u, NetChunkedArray: Init=%u|Highest=%u", MaxActiveObjectCount, CurrentMaxInternalNetRefIndex, InternalNetRefIndexGrowSize, PreAllocatedNetChunkedArrayCount, HighestNetChunkedArrayInternalIndex)
121 Записывает в ReplicatedObjectData значение TNetChunkedArray<FReplicatedObjectData>(PreAllocatedNetChunkedArrayCount, EInitMemory::Constructor)
122 Записывает в ReplicatedObjectRefCount значение TNetChunkedArray<uint16>(PreAllocatedNetChunkedArrayCount, EInitMemory::Zero)
123 Записывает в ReplicatedObjectStateBuffers значение TNetChunkedArray<uint8*>(PreAllocatedNetChunkedArrayCount, EInitMemory::Zero)
124 Записывает в ReplicatedInstances значение TNetChunkedArray<TObjectPtr<UObject>>(PreAllocatedNetChunkedArrayCount, EInitMemory::Zero)
127 Вызывает ReplicatedObjectData[InvalidInternalNetRefIndex].Reset()
131 Вызывает InitNetBitArray(&ScopeFrameData.CurrentFrameScopableInternalIndices)
132 Вызывает InitNetBitArray(&ScopeFrameData.PrevFrameScopableInternalIndices)
133 Вызывает InitNetBitArray(&GlobalScopableInternalIndices)
134 Вызывает InitNetBitArray(&RelevantObjectsInternalIndices)
135 Вызывает InitNetBitArray(&PolledObjectsInternalIndices)
136 Вызывает InitNetBitArray(&DirtyObjectsToQuantize)
137 Вызывает InitNetBitArray(&AssignedInternalIndices)
138 Вызывает InitNetBitArray(&SubObjectInternalIndices)
139 Вызывает InitNetBitArray(&DependentObjectInternalIndices)
140 Вызывает InitNetBitArray(&ObjectsWithCreationDependents)
141 Вызывает InitNetBitArray(&ObjectsWithCreationDependencies)
142 Вызывает InitNetBitArray(&ObjectsWithDirtyCreationDependencies)
143 Вызывает InitNetBitArray(&ObjectsWithDependentObjectsInternalIndices)
144 Вызывает InitNetBitArray(&DestroyedStartupObjectInternalIndices)
145 Вызывает InitNetBitArray(&WantToBeDormantInternalIndices)
146 Вызывает InitNetBitArray(&ObjectsWithPreUpdate)
147 Вызывает InitNetBitArray(&DormantObjectsPendingFlushNet)
148 Вызывает InitNetBitArray(&ObjectsWithFullPushBasedDirtiness)
152 Вызывает AssignedInternalIndices.SetBit(0)
```

<a id="sym-1490185"></a>

## UE::Net::Private::FNetRefHandleManager::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 155 · function

```
void UE::Net::Private::FNetRefHandleManager::Deinit()
```

AST · строки 155–166

```
157 Вызывает AssignedInternalIndices.ClearBit(0)
158 Вызывает AssignedInternalIndices.ForAllSetBits([this](uint32 InternalIndex) { this->InternalDestroyNetObject(InternalIndex); })
163 Вызывает OwnedNetBitArrays.Empty()
165 Вызывает ensureMsgf(OnMaxInternalNetRefIndexIncreased.IsBound() == false, TEXT("FNetRefHandleManager still has delegates registered to OnMaxInternalNetRefIndexIncreased while deinitializing."))
```

<a id="sym-1490186"></a>

## UE::Net::Private::FNetRefHandleManager::Deinit::__anone1e2626e0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 159 · function

```
UE::Net::Private::FNetRefHandleManager::Deinit::__anone1e2626e0102(uint32 InternalIndex)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает this->InternalDestroyNetObject(InternalIndex)
```

<a id="sym-1490187"></a>

## UE::Net::Private::FNetRefHandleManager::InitNetBitArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 168 · function

```
void UE::Net::Private::FNetRefHandleManager::InitNetBitArray(FNetBitArray * NetBitArray)
```

AST · строки 168–172

```
170 Вызывает NetBitArray->Init(CurrentMaxInternalNetRefIndex)
171 Вызывает OwnedNetBitArrays.Add(NetBitArray)
```

<a id="sym-1490188"></a>

## UE::Net::Private::FNetRefHandleManager::GrowNetObjectLists

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 174 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GrowNetObjectLists()
```

AST · строки 174–200

```
176 Вызывает check(AssignedInternalIndices.GetNumBits() == CurrentMaxInternalNetRefIndex)
179 Объявляет — const FInternalNetRefIndex NextFreeIndex = CurrentMaxInternalNetRefIndex;
182 Если (CurrentMaxInternalNetRefIndex >= MaxActiveObjectCount)
184   Возвращает InvalidInternalNetRefIndex
187 Обновляет CurrentMaxInternalNetRefIndex операцией += с InternalNetRefIndexGrowSize
189 Если (CurrentMaxInternalNetRefIndex > MaxActiveObjectCount)
192   Записывает в CurrentMaxInternalNetRefIndex значение MaxActiveObjectCount
195 Вызывает UE_LOGF(LogIris, Log, "FNetRefHandleManager::GrowNetObjectLists grew MaxInternalIndex from %u to %u (+%u)", NextFreeIndex, CurrentMaxInternalNetRefIndex, CurrentMaxInternalNetRefIndex - NextFreeIndex)
197 Вызывает MaxInternalNetRefIndexIncreased(CurrentMaxInternalNetRefIndex)
199 Возвращает NextFreeIndex
```

<a id="sym-1490189"></a>

## UE::Net::Private::FNetRefHandleManager::MaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 202 · function

```
void UE::Net::Private::FNetRefHandleManager::MaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalNetRefIndex)
```

AST · строки 202–215

```
204 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FNetRefHandleManager_MaxInternalNetRefIndexIncreased)
205 Вызывает CSV_CUSTOM_STAT(IrisCommon, MaxInternalIndexIncreasedCount, 1, ECsvCustomStatOp::Accumulate)
208 Перебор — for (FNetBitArray* NetBitArray : OwnedNetBitArrays)
210   Вызывает NetBitArray->SetNumBits(NewMaxInternalNetRefIndex)
214 Вызывает OnMaxInternalNetRefIndexIncreased.Broadcast(NewMaxInternalNetRefIndex)
```

<a id="sym-1490190"></a>

## UE::Net::Private::FNetRefHandleManager::GrowNetChunkedArrayBuffers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 217 · function

```
void UE::Net::Private::FNetRefHandleManager::GrowNetChunkedArrayBuffers(FInternalNetRefIndex InternalIndex)
```

AST · строки 217–240

```
219 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FNetRefHandleManager_GrowNetChunkedArrayBuffers)
220 Вызывает CSV_CUSTOM_STAT(IrisCommon, DynamicNetChunkedArrayGrowCount, 1, ECsvCustomStatOp::Accumulate)
229 Вызывает ReplicatedObjectRefCount.AddToIndexUninitialized(InternalIndex)
230 Объявляет — const int32 LargestIndexInCurrentChunk = ReplicatedObjectRefCount.Capacity() - 1;
232 Вызывает ReplicatedObjectRefCount.AddToIndexUninitialized(LargestIndexInCurrentChunk)
233 Вызывает ReplicatedObjectStateBuffers.AddToIndexZeroed(LargestIndexInCurrentChunk)
234 Вызывает ReplicatedInstances.AddToIndexZeroed(LargestIndexInCurrentChunk)
235 Вызывает ReplicatedObjectData.AddToIndexZeroed(LargestIndexInCurrentChunk)
237 Записывает в HighestNetChunkedArrayInternalIndex значение static_cast<uint32>(LargestIndexInCurrentChunk)
239 Вызывает OnNetChunkedArrayIncrease.Broadcast(HighestNetChunkedArrayInternalIndex)
```

<a id="sym-1490191"></a>

## UE::Net::Private::FNetRefHandleManager::GetNextNetRefHandleSerial

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 242 · function

```
uint64 UE::Net::Private::FNetRefHandleManager::GetNextNetRefHandleSerial(uint64 HandleId) const
```

AST · строки 242–255

```
244 Если (FNetRefHandle::MaxSerial == 0)
246   Возвращает 0
249 Объявляет — uint64 NextHandleId = (HandleId + 1) % FNetRefHandle::MaxSerial;
250 Если (NextHandleId == 0)
252   Операция — ++NextHandleId
254 Возвращает NextHandleId
```

<a id="sym-1490192"></a>

## UE::Net::Private::FNetRefHandleManager::GetNextFreeInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 257 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetNextFreeInternalIndex() const
```

AST · строки 257–261

```
259 Объявляет — const uint32 NextFreeIndex = AssignedInternalIndices.FindFirstZero();
260 Возвращает NextFreeIndex != FNetBitArray::InvalidIndex ? NextFreeIndex : InvalidInternalNetRefIndex
```

<a id="sym-1490193"></a>

## UE::Net::Private::FNetRefHandleManager::InternalCreateNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 263 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::InternalCreateNetObject(const FNetRefHandle NetRefHandle,const FNetHandle GlobalHandle,const FCreateNetObjectParams & Params)
```

AST · строки 263–367

```
265 Если (ActiveObjectCount >= MaxActiveObjectCount)
267   Вызывает UE_LOGF(LogIris, Error, "NetRefHandleManager: Maximum active object count reached (%d/%d).", ActiveObjectCount, MaxActiveObjectCount)
268   Вызывает ensureMsgf(false, TEXT("NetRefHandleManager: Maximum active object count reached (%d/%d)."), ActiveObjectCount, MaxActiveObjectCount)
269   Возвращает InvalidInternalNetRefIndex
273 Если (RefHandleToInternalIndex.Contains(NetRefHandle))
275   Вызывает UE_LOGF(LogIris, Error, "NetRefHandleManager::InternalCreateNetObject %ls already exists", *NetRefHandle.ToString())
276   Вызывает ensureMsgf(false, TEXT("NetRefHandleManager::InternalCreateNetObject %s already exists"), *NetRefHandle.ToString())
277   Возвращает InvalidInternalNetRefIndex
281 Перебор — for (const FPendingDestroyInfo& PendingDestroyInfo : PendingDestroyInfos)
283   Если (PendingDestroyInfo.RefHandle == NetRefHandle)
285     Если (ReplicatedObjectRefCount[PendingDestroyInfo.InternalIndex] > 0)
287       Если (!bAllowCreateNetObjectForNetRefHandlePendingDestroy)
289         Вызывает UE_LOGF(LogIris, Error, "NetRefHandleManager::InternalCreateNetObject Cannot create NetObject %ls for object already replicated as %ls marked for destroy. Only supported if using AsyncStopReplication.", *NetRefHandle.ToString(), *PrintObjectFromIndex(PendingDestroyInfo.InternalIndex))
290         Вызывает ensureMsgf(false, TEXT("NetRefHandleManager::InternalCreateNetObject Cannot create NetObject %s for object marked for destroy. Only supported if using AsyncStopReplication."), *NetRefHandle.ToString())
291         Возвращает InvalidInternalNetRefIndex
293       Иначе
295         Вызывает UE_LOGF(LogIris, Verbose, "NetRefHandleManager::InternalCreateNetObject Created NetObject %ls for object already replicated as %ls marked for destroy.", *NetRefHandle.ToString(), *PrintObjectFromIndex(PendingDestroyInfo.InternalIndex))
296         Выходит из ближайшего цикла или switch — break;
302 Объявляет — uint32 InternalIndex = GetNextFreeInternalIndex();
305 Если (InternalIndex == InvalidInternalNetRefIndex)
307   Записывает в InternalIndex значение GrowNetObjectLists()
310   Если (InternalIndex == InvalidInternalNetRefIndex)
312     Вызывает UE_LOGF(LogIris, Fatal, "NetRefHandleManager: Hit the maximum limit of active replicated objects: %u. Aborting since we cannot replicate %ls", MaxActiveObjectCount, Params.ReplicationProtocol->DebugName->Name)
313     Возвращает InvalidInternalNetRefIndex
317 Вызывает UE_LOGF(LogIris, Verbose, "FNetRefHandleManager::InternalCreateNetObject: (InternalIndex: %u) (%ls)", InternalIndex, *NetRefHandle.ToString())
320 Если (InternalIndex > HighestNetChunkedArrayInternalIndex)
322   Вызывает GrowNetChunkedArrayBuffers(InternalIndex)
326 Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
327 Вызывает Data.Reset()
328 Записывает в Data.RefHandle значение NetRefHandle
329 Записывает в Data.NetHandle значение GlobalHandle
330 Записывает в Data.Protocol значение Params.ReplicationProtocol
331 Записывает в Data.bShouldPropagateChangedStates значение 1U
332 Записывает в Data.NetFactoryId значение Params.NetFactoryId
333 Записывает в Data.IrisAsyncLoadingPriority значение Params.IrisAsyncLoadingPriority
335 Вызывает ObjectsWithPreUpdate.ClearBit(InternalIndex)
336 Вызывает ObjectsWithFullPushBasedDirtiness.ClearBit(InternalIndex)
338 Записывает в ReplicatedObjectStateBuffers[InternalIndex] значение nullptr
340 Операция — ++ActiveObjectCount
343 Вызывает RefHandleToInternalIndex.Add(NetRefHandle, InternalIndex)
346 Если (GlobalHandle.IsValid())
348   Вызывает NetHandleToInternalIndex.Add(GlobalHandle, InternalIndex)
352 Вызывает AssignedInternalIndices.SetBit(InternalIndex)
353 Вызывает GlobalScopableInternalIndices.SetBit(InternalIndex)
356 Вызывает SubObjectInternalIndices.ClearBit(InternalIndex)
359 Записывает в Data.bNeedsFullCopyAndQuantize значение 1U
362 Записывает в Data.bWantsFullPoll значение 1U
364 Записывает в ReplicatedObjectRefCount[InternalIndex] значение 0
366 Возвращает InternalIndex
```

<a id="sym-1490194"></a>

## UE::Net::Private::FNetRefHandleManager::AttachInstanceProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 369 · function

```
void UE::Net::Private::FNetRefHandleManager::AttachInstanceProtocol(FInternalNetRefIndex InternalIndex,const FReplicationInstanceProtocol * InstanceProtocol,UObject * Instance)
```

AST · строки 369–382

```
371 Если (ensure((InternalIndex != InvalidInternalNetRefIndex) && InstanceProtocol))
373   Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
374   Записывает в Data.InstanceProtocol значение InstanceProtocol
376   Вызывает check(ReplicatedInstances[InternalIndex] == nullptr)
377   Записывает в ReplicatedInstances[InternalIndex] значение Instance
379   Вызывает ObjectsWithPreUpdate.SetBitValue(InternalIndex, EnumHasAnyFlags(InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::NeedsPreSendUpdate))
380   Вызывает ObjectsWithFullPushBasedDirtiness.SetBitValue(InternalIndex, EnumHasAnyFlags(InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::HasFullPushBasedDirtiness))
```

<a id="sym-1490195"></a>

## UE::Net::Private::FNetRefHandleManager::DetachInstanceProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 384 · function

```
const FReplicationInstanceProtocol * UE::Net::Private::FNetRefHandleManager::DetachInstanceProtocol(FInternalNetRefIndex InternalIndex)
```

AST · строки 384–401

```
386 Если (ensure(InternalIndex != InvalidInternalNetRefIndex))
388   Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
389   Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = Data.InstanceProtocol;
391   Записывает в Data.InstanceProtocol значение nullptr
392   Записывает в ReplicatedInstances[InternalIndex] значение nullptr
394   Вызывает ObjectsWithPreUpdate.ClearBit(InternalIndex)
395   Вызывает ObjectsWithFullPushBasedDirtiness.ClearBit(InternalIndex)
397   Возвращает InstanceProtocol
400 Возвращает nullptr
```

<a id="sym-1490196"></a>

## UE::Net::Private::FNetRefHandleManager::HasInstanceProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 403 · function

```
bool UE::Net::Private::FNetRefHandleManager::HasInstanceProtocol(FInternalNetRefIndex InternalIndex) const
```

AST · строки 403–407

```
405 Вызывает check(InternalIndex == InvalidInternalNetRefIndex || AssignedInternalIndices.GetBit(InternalIndex))
406 Возвращает ReplicatedObjectData[InternalIndex].InstanceProtocol != nullptr
```

<a id="sym-1490197"></a>

## UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 409 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandle(bool bIsStatic)
```

AST с фрагментами · строки 409–420

```
411 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock Lock(HandleSerialCriticalSection))
411 Операция — ;
412 Объявляет — uint64& NextHandleSerial = bIsStatic ? NextStaticHandleIndex : NextDynamicHandleIndex;
414 Объявляет — FNetRefHandle NewHandle = AllocateNetRefHandleFromSerial(NextHandleSerial, bIsStatic);
417 Записывает в NextHandleSerial значение GetNextNetRefHandleSerial(NextHandleSerial)
419 Возвращает NewHandle
```

<a id="sym-1490198"></a>

## UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandleFromSerial

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 422 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandleFromSerial(uint64 Serial,bool bIsStatic)
```

AST с фрагментами · строки 422–436

```
424 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock Lock(HandleSerialCriticalSection))
424 Операция — ;
425 Объявляет — FNetRefHandle NewHandle = MakeNetRefHandleFromSerial(Serial, bIsStatic, ReplicationSystemId);
428 Если (RefHandleToInternalIndex.Contains(NewHandle))
430   Вызывает checkf(false, TEXT("FNetRefHandleManager::AllocateNetHandle - Handle %s already exists!"), *NewHandle.ToString())
432   Возвращает FNetRefHandle()
435 Возвращает NewHandle
```

<a id="sym-1490199"></a>

## UE::Net::Private::FNetRefHandleManager::CreateNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 438 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::CreateNetObject(FNetRefHandle WantedHandle,FNetHandle GlobalHandle,const FCreateNetObjectParams & Params)
```

AST · строки 438–461

```
440 Объявляет — FNetRefHandle NetRefHandle = WantedHandle;
442 Объявляет — const FInternalNetRefIndex InternalIndex = InternalCreateNetObject(NetRefHandle, GlobalHandle, Params);
443 Если (InternalIndex != InvalidInternalNetRefIndex)
445   Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
446   Записывает в Data.bIsLocal значение 1
448   Объявляет — const UE::Net::FReplicationProtocol* ReplicationProtocol = Params.ReplicationProtocol;
450   Вызывает ReplicationProtocol->AddRef()
453   Записывает в ReplicatedObjectStateBuffers[InternalIndex] значение AllocateStateBuffer(EStateBufferType::Outgoing, ReplicationProtocol)
455   Возвращает NetRefHandle
457 Иначе
459   Возвращает FNetRefHandle()
```

<a id="sym-1490200"></a>

## UE::Net::Private::FNetRefHandleManager::CreateNetObjectFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 464 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::CreateNetObjectFromRemote(FNetRefHandle WantedHandle,const FCreateNetObjectParams & Params)
```

AST · строки 464–493

```
466 Если (!ensureMsgf(WantedHandle.IsValid() && !WantedHandle.IsCompleteHandle(), TEXT("FNetRefHandleManager::CreateNetObjectFromRemote Expected WantedHandle %s to be valid and incomplete"), *WantedHandle.ToString()))
468   Возвращает FNetRefHandle()
471 Вызывает check(Params.NetFactoryId != UE::Net::InvalidNetObjectFactoryId)
473 Объявляет — FNetRefHandle NetRefHandle = MakeNetRefHandle(WantedHandle.GetId(), ReplicationSystemId);
475 Объявляет — const FInternalNetRefIndex InternalIndex = InternalCreateNetObject(NetRefHandle, FNetHandle(), Params);
476 Если (InternalIndex != InvalidInternalNetRefIndex)
478   Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
480   Объявляет — const UE::Net::FReplicationProtocol* ReplicationProtocol = Params.ReplicationProtocol;
482   Вызывает ReplicationProtocol->AddRef()
485   Записывает в Data.ReceiveStateBuffer значение AllocateStateBuffer(EStateBufferType::Incoming, ReplicationProtocol)
487   Возвращает NetRefHandle
489 Иначе
491   Возвращает FNetRefHandle()
```

<a id="sym-1490201"></a>

## UE::Net::Private::FNetRefHandleManager::ResetDestroyedStartupObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 495 · function

```
void UE::Net::Private::FNetRefHandleManager::ResetDestroyedStartupObject(FInternalNetRefIndex InternalIndex)
```

AST · строки 495–507

```
498 Если (DestroyedStartupObjectInternalIndices.GetBit(InternalIndex))
500   Вызывает DestroyedStartupObjectInternalIndices.ClearBit(InternalIndex)
501   Объявляет — uint32 OtherInternalIndex = 0U;
502   Если (DestroyedStartupObject.RemoveAndCopyValue(InternalIndex, OtherInternalIndex))
504     Вызывает DestroyedStartupObject.Remove(OtherInternalIndex)
```

<a id="sym-1490202"></a>

## UE::Net::Private::FNetRefHandleManager::InternalDestroyNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 509 · function

```
void UE::Net::Private::FNetRefHandleManager::InternalDestroyNetObject(FInternalNetRefIndex InternalIndex)
```

AST · строки 509–592

```
511 Вызывает UE_LOGF(LogIris, Verbose, "FNetRefHandleManager::InternalDestroyNetObject: %ls", *PrintObjectFromIndex(InternalIndex))
513 Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
515 Объявляет — uint8* StateBuffer = ReplicatedObjectStateBuffers[InternalIndex];
517 Если (EnumHasAnyFlags(Data.Protocol->ProtocolTraits, EReplicationProtocolTraits::HasDynamicState))
519   Объявляет — FNetSerializationContext FreeContext;
520   Объявляет — FInternalNetSerializationContext InternalContext;
521   Вызывает FreeContext.SetInternalContext(&InternalContext)
522   Если (StateBuffer != nullptr)
524     Вызывает FReplicationProtocolOperationsInternal::FreeDynamicState(FreeContext, StateBuffer, Data.Protocol)
526   Если (Data.ReceiveStateBuffer != nullptr)
528     Вызывает FReplicationProtocolOperationsInternal::FreeDynamicState(FreeContext, Data.ReceiveStateBuffer, Data.Protocol)
533 Если (FNetDependencyData::FInternalNetIndexArray* SubObjectArray = SubObjects.GetInternalIndexArray<FNetDependencyData::EArrayType::SubObjects>(InternalIndex))
535   Перебор — for (FInternalNetRefIndex SubObjectInternalIndex : *SubObjectArray)
537     Вызывает InternalRemoveSubObject(InternalIndex, SubObjectInternalIndex, false)
539   Вызывает SubObjectArray->Reset(0U)
542 Если (FNetDependencyData::FInternalNetIndexArray* ChildSubObjectArray = SubObjects.GetInternalIndexArray<FNetDependencyData::EArrayType::ChildSubObjects>(InternalIndex))
544   Вызывает ChildSubObjectArray->Reset(0U)
548 Если (Data.SubObjectRootIndex != InvalidInternalNetRefIndex)
550   Вызывает InternalRemoveSubObject(Data.SubObjectRootIndex, InternalIndex)
554 Вызывает InternalRemoveAllDependencies(InternalIndex)
557 Вызывает SubObjects.FreeStoredDependencyDataForObject(InternalIndex)
560 Вызывает Data.Protocol->Release()
561 Если (Data.Protocol->GetRefCount() == 0)
563   Вызывает ReplicationProtocolManager.DestroyReplicationProtocol(Data.Protocol)
566 Вызывает FMemory::Free(StateBuffer)
567 Вызывает FMemory::Free(Data.ReceiveStateBuffer)
570 Записывает в ReplicatedObjectStateBuffers[InternalIndex] значение nullptr
573 Если (Data.bHasCachedCreationInfo)
575   Вызывает CachedCreationHeaders.Remove(InternalIndex)
578 Вызывает UE_NET_TRACE_NETHANDLE_DESTROYED(Data.RefHandle)
580 Вызывает Data.Reset()
583 Вызывает AssignedInternalIndices.ClearBit(InternalIndex)
586 Вызывает ClearStateForFreedInternalIndex(InternalIndex)
589 Вызывает ResetDestroyedStartupObject(InternalIndex)
591 Операция — --ActiveObjectCount
```

<a id="sym-1490203"></a>

## UE::Net::Private::FNetRefHandleManager::ClearStateForFreedInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 594 · function

```
void UE::Net::Private::FNetRefHandleManager::ClearStateForFreedInternalIndex(FInternalNetRefIndex FreedInternalIndex)
```

AST · строки 594–603

```
596 Вызывает GlobalScopableInternalIndices.ClearBit(FreedInternalIndex)
597 Вызывает ObjectsWithPreUpdate.ClearBit(FreedInternalIndex)
598 Вызывает SubObjectInternalIndices.ClearBit(FreedInternalIndex)
599 Вызывает ObjectsWithDependentObjectsInternalIndices.ClearBit(FreedInternalIndex)
600 Вызывает WantToBeDormantInternalIndices.ClearBit(FreedInternalIndex)
601 Вызывает DormantObjectsPendingFlushNet.ClearBit(FreedInternalIndex)
602 Вызывает ObjectsWithFullPushBasedDirtiness.ClearBit(FreedInternalIndex)
```

<a id="sym-1490204"></a>

## UE::Net::Private::FNetRefHandleManager::CreateHandleForDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 605 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::CreateHandleForDestructionInfo(FNetRefHandle Handle,const FCreateNetObjectParams & Params)
```

AST · строки 605–633

```
608 Объявляет — constexpr bool bIsStaticHandle = false;
609 Объявляет — FNetRefHandle AllocatedHandle = AllocateNetRefHandle(bIsStaticHandle);
610 Объявляет — FNetRefHandle DestructionInfoHandle = CreateNetObject(AllocatedHandle, FNetHandle(), Params);
612 Если (DestructionInfoHandle.IsValid())
614   Объявляет — const uint32 DestructionInfoInternalIndex = GetInternalIndex(DestructionInfoHandle);
615   Объявляет — const uint32 DestroyedInternalIndex = GetInternalIndex(Handle);
618   Записывает в GetReplicatedObjectDataNoCheck(DestructionInfoInternalIndex).bIsDestructionInfo значение true
619   Вызывает DestroyedStartupObjectInternalIndices.SetBit(DestructionInfoInternalIndex)
622   Если (DestroyedInternalIndex)
624     Вызывает DestroyedStartupObject.FindOrAdd(DestructionInfoInternalIndex, DestroyedInternalIndex)
627     Вызывает DestroyedStartupObjectInternalIndices.SetBit(DestroyedInternalIndex)
628     Вызывает DestroyedStartupObject.FindOrAdd(DestroyedInternalIndex, DestructionInfoInternalIndex)
632 Возвращает DestructionInfoHandle
```

<a id="sym-1490205"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveFromScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 635 · function

```
void UE::Net::Private::FNetRefHandleManager::RemoveFromScope(FInternalNetRefIndex InternalIndex)
```

AST · строки 635–642

```
638 Если (ensure(AssignedInternalIndices.GetBit(InternalIndex)))
640   Вызывает GlobalScopableInternalIndices.ClearBit(InternalIndex)
```

<a id="sym-1490206"></a>

## UE::Net::Private::FNetRefHandleManager::DestroyNetObjectByIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 644 · function

```
void UE::Net::Private::FNetRefHandleManager::DestroyNetObjectByIndex(FInternalNetRefIndex InternalIndex,bool bKeepInScopeAndMarkForFlush)
```

AST · строки 644–686

```
646 Если (ensure(AssignedInternalIndices.GetBit(InternalIndex)))
648   Объявляет — FReplicatedObjectData& Data = ReplicatedObjectData[InternalIndex];
651   Если (!(Data.bFlush || Data.bNetObjectIsPendingDestroy))
654     Объявляет — FInternalNetRefIndex FoundInternalIndex = RefHandleToInternalIndex.FindAndRemoveChecked(Data.RefHandle);
655     Если (FoundInternalIndex != InternalIndex)
657       Вызывает UE_LOGF(LogIris, Error, "FNetRefHandleManager::DestroyNetObjectByIndex: Trying to destroy NetObject with conflicting InternalIndex: ( %u ) != ( %u) . Please fix calling code.", InternalIndex, FoundInternalIndex)
658       Вызывает ensureMsgf(false, TEXT("Trying to destroy NetObject with conflicting InternalIndex"))
659       Завершает вызов без значения
663     Вызывает NetHandleToInternalIndex.Remove(Data.NetHandle)
666     Вызывает PendingDestroyInfos.Emplace(InternalIndex, Data.RefHandle, UpdatePendingDestroyCounter)
669     Вызывает InternalIndicesReplicatingNetRefHandle.FindOrAdd(Data.RefHandle).Add(InternalIndex)
672     Записывает в Data.bNetObjectIsPendingDestroy значение true
675   Если (bKeepInScopeAndMarkForFlush)
678     Записывает в Data.bFlush значение true
680   Иначе
683     Вызывает GlobalScopableInternalIndices.ClearBit(InternalIndex)
```

<a id="sym-1490207"></a>

## UE::Net::Private::FNetRefHandleManager::DestroyObjectsPendingDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 688 · function

```
void UE::Net::Private::FNetRefHandleManager::DestroyObjectsPendingDestroy()
```

AST · строки 688–744

```
690 Вызывает IRIS_PROFILER_SCOPE(FNetRefHandleManager_DestroyObjectsPendingDestroy)
692 Объявляет — TArray<FInternalNetRefIndex> FreedInternalIndices;
693 Вызывает FreedInternalIndices.Reserve(PendingDestroyInfos.Num())
696 Цикл — for (int32 It = PendingDestroyInfos.Num() - 1; It >= 0; --It)
698   Объявляет — const FInternalNetRefIndex InternalIndex = PendingDestroyInfos[It].InternalIndex;
704   Если (!GlobalScopableInternalIndices.GetBit(InternalIndex) && ReplicatedObjectRefCount[InternalIndex] == 0 && GetSubObjects(InternalIndex).Num() <= 0)
706     Вызывает FreedInternalIndices.Add(InternalIndex)
708     Вызывает InternalDestroyNetObject(InternalIndex)
711     Если (TArray<FInternalNetRefIndex, TInlineAllocator<2>>* Entry = InternalIndicesReplicatingNetRefHandle.Find(PendingDestroyInfos[It].RefHandle))
713       Вызывает Entry->Remove(InternalIndex)
714       Если (Entry->IsEmpty())
716         Вызывает InternalIndicesReplicatingNetRefHandle.Remove(PendingDestroyInfos[It].RefHandle)
720     Вызывает PendingDestroyInfos.RemoveAtSwap(It)
722   Иначе
722     Если ((WarnIfPendingDestroyUpdateCount > 0) && uint32(UpdatePendingDestroyCounter - PendingDestroyInfos[It].PendingDestroyUpdateCount) >= uint32(WarnIfPendingDestroyUpdateCount))
724       Вызывает UE_LOGF(LogIris, Warning, "FNetRefHandleManager::DestroyObjectsPendingDestroy: Object %ls IsReferenced %u", *PrintObjectFromIndex(InternalIndex), ReplicatedObjectRefCount[InternalIndex])
725       Если (ReplicatedObjectRefCount[InternalIndex] == 0)
727         Перебор — for (FInternalNetRefIndex SubObjectIndex : GetSubObjects(InternalIndex))
729           Вызывает UE_LOGF(LogIris, Warning, "FNetRefHandleManager::DestroyObjectsPendingDestroy: Due to SubObjectsObject %ls IsReferenced %u", *PrintObjectFromIndex(SubObjectIndex), ReplicatedObjectRefCount[SubObjectIndex])
732       Записывает в PendingDestroyInfos[It].PendingDestroyUpdateCount значение UpdatePendingDestroyCounter
735 Вызывает CSV_CUSTOM_STAT(IrisCommon, PendingDestroyInternalIndicesCount, (float)PendingDestroyInfos.Num(), ECsvCustomStatOp::Set)
737 Если (OnInternalNetRefIndicesFreed.IsBound())
739   Вызывает OnInternalNetRefIndicesFreed.Broadcast(MakeConstArrayView(FreedInternalIndices))
743 Операция — ++UpdatePendingDestroyCounter
```

<a id="sym-1490208"></a>

## UE::Net::Private::FNetRefHandleManager::AddSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 746 · function

```
bool UE::Net::Private::FNetRefHandleManager::AddSubObject(FNetRefHandle ParentObjectHandle,FNetRefHandle SubObjectHandle,FNetRefHandle RelativeOtherSubObjectHandle,EAddSubObjectFlags Flags)
```

AST · строки 746–771

```
748 Вызывает check(ParentObjectHandle != SubObjectHandle)
751 Объявляет — const FInternalNetRefIndex ParentObjectInternalIndex = GetInternalIndex(ParentObjectHandle);
752 Объявляет — const FInternalNetRefIndex SubObjectInternalIndex = GetInternalIndex(SubObjectHandle);
754 Объявляет — const bool bIsValidParent = ensure(ParentObjectInternalIndex != InvalidInternalNetRefIndex);
755 Объявляет — const bool bIsValidSubObject = ensure(SubObjectInternalIndex != InvalidInternalNetRefIndex);
757 Если (!bIsValidParent || !bIsValidSubObject)
759   Возвращает false
762 Объявляет — const FInternalNetRefIndex RootObjectInternalIndex = GetRootObjectInternalIndexOfAnyObject(ParentObjectInternalIndex);
764 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
765   Объявляет — const FNetRefHandle RootObjectHandle = GetReplicatedObjectDataNoCheck(RootObjectInternalIndex).RefHandle;
766   Вызывает UE_NET_TRACE_SUBOBJECT(RootObjectHandle, SubObjectHandle)
769 Объявляет — const FInternalNetRefIndex RelativeOtherSubObjectInternalIndex = EnumHasAnyFlags(Flags, EAddSubObjectFlags::InsertAtStartOrAfterOther) ? GetInternalIndex(RelativeOtherSubObjectHandle) : InvalidInternalNetRefIndex;
770 Возвращает InternalAddSubObject(RootObjectInternalIndex, ParentObjectInternalIndex, SubObjectInternalIndex, RelativeOtherSubObjectInternalIndex, Flags)
```

<a id="sym-1490209"></a>

## UE::Net::Private::FNetRefHandleManager::InternalAddSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 773 · function

```
bool UE::Net::Private::FNetRefHandleManager::InternalAddSubObject(FInternalNetRefIndex RootObjectInternalIndex,FInternalNetRefIndex OptionalParentSubObjectInternalIndex,FInternalNetRefIndex SubObjectInternalIndex,FInternalNetRefIndex RelativeOtherSubObjectInternalIndex,EAddSubObjectFlags Flags)
```

AST · строки 773–849

```
775 Объявляет — using namespace UE::Net::Private;
777 Объявляет — FReplicatedObjectData& SubObjectData = GetReplicatedObjectDataNoCheck(SubObjectInternalIndex);
778 Если (!ensureMsgf(SubObjectData.SubObjectRootIndex == InvalidInternalNetRefIndex, TEXT("FNetRefHandleManager::AddSubObject %s is already marked as a subobject"), ToCStr(SubObjectData.RefHandle.ToString())))
780   Возвращает false
784 Объявляет — FNetDependencyData::FInternalNetIndexArray& SubObjectArray = SubObjects.GetOrCreateInternalIndexArray<FNetDependencyData::SubObjects>(RootObjectInternalIndex);
785 Вызывает SubObjectArray.Add(SubObjectInternalIndex)
787 Записывает в SubObjectData.SubObjectRootIndex значение RootObjectInternalIndex
790 Вызывает SetIsSubObject(SubObjectInternalIndex, true)
792 Объявляет — FInternalNetRefIndex ParentOfSubObjectIndex = RootObjectInternalIndex;
794 Если (OptionalParentSubObjectInternalIndex != InvalidInternalNetRefIndex && OptionalParentSubObjectInternalIndex != RootObjectInternalIndex)
797   Объявляет — const bool bIsValidOuter = SubObjectArray.Contains(OptionalParentSubObjectInternalIndex);
798   Если (ensureMsgf(bIsValidOuter, TEXT("ParentSubObjectInternalIndex %s must be a Subobject of %s"), *PrintObjectFromIndex(OptionalParentSubObjectInternalIndex), *PrintObjectFromIndex(RootObjectInternalIndex)))
800     Записывает в ParentOfSubObjectIndex значение OptionalParentSubObjectInternalIndex
805 Объявляет — FNetDependencyData::FSubObjectConditionalsArray* SubObjectConditionalsArray = nullptr;
806 Объявляет — FNetDependencyData::FInternalNetIndexArray& ChildSubObjectArray = SubObjects.GetOrCreateInternalChildSubObjectsArray(ParentOfSubObjectIndex, SubObjectConditionalsArray);
808 Если (EnumHasAnyFlags(Flags, EAddSubObjectFlags::InsertAtStart))
811   Вызывает ChildSubObjectArray.Insert(SubObjectInternalIndex, 0)
812   Если (SubObjectConditionalsArray)
814     Вызывает SubObjectConditionalsArray->Insert(ELifetimeCondition::COND_None, 0)
817 Иначе
817   Если (EnumHasAnyFlags(Flags, EAddSubObjectFlags::InsertAtStartOrAfterOther))
820     Объявляет — const int32 RelativeIndex = RelativeOtherSubObjectInternalIndex != InvalidInternalNetRefIndex ? ChildSubObjectArray.Find(RelativeOtherSubObjectInternalIndex) : INDEX_NONE;
821     Объявляет — const int32 InsertIndex = (RelativeIndex == INDEX_NONE) ? 0 : (RelativeIndex + 1);
823     Вызывает ChildSubObjectArray.Insert(SubObjectInternalIndex, InsertIndex)
824     Если (SubObjectConditionalsArray)
826       Вызывает SubObjectConditionalsArray->Insert(ELifetimeCondition::COND_None, InsertIndex)
829   Иначе
832     Вызывает ChildSubObjectArray.Add(SubObjectInternalIndex)
833     Если (SubObjectConditionalsArray)
835       Вызывает SubObjectConditionalsArray->Add(ELifetimeCondition::COND_None)
839 Если (ObjectsWithCreationDependencies.GetBit(RootObjectInternalIndex))
842   Вызывает ObjectsWithDirtyCreationDependencies.SetBit(SubObjectInternalIndex)
845 Записывает в SubObjectData.SubObjectParentIndex значение ParentOfSubObjectIndex
846 Записывает в SubObjectData.bReplicateChildSubObjectsAfterParent значение EnumHasAnyFlags(Flags, EAddSubObjectFlags::ReplicateChildSubObjectsAfterParent) ? 1U : 0U
848 Возвращает true
```

<a id="sym-1490210"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 851 · function

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveSubObject(FInternalNetRefIndex RootObjectInternalIndex,FInternalNetRefIndex SubObjectInternalIndex,bool bRemoveFromSubObjectArray)
```

AST · строки 851–902

```
854 Если (RootObjectInternalIndex == InvalidInternalNetRefIndex || SubObjectInternalIndex == InvalidInternalNetRefIndex)
856   Завершает вызов без значения
859 Объявляет — FReplicatedObjectData& SubObjectData = GetReplicatedObjectDataNoCheck(SubObjectInternalIndex);
860 Вызывает check(SubObjectData.SubObjectRootIndex == RootObjectInternalIndex)
862 Если (bRemoveFromSubObjectArray)
865   Если (FNetDependencyData::FInternalNetIndexArray* SubObjectArray = SubObjects.GetInternalIndexArray<FNetDependencyData::EArrayType::SubObjects>(RootObjectInternalIndex))
867     Вызывает SubObjectArray->Remove(SubObjectInternalIndex)
871   Если (SubObjectData.SubObjectParentIndex != InvalidInternalNetRefIndex)
873     Объявляет — FNetDependencyData::FInternalNetIndexArray* ChildSubObjectArray;
874     Объявляет — FNetDependencyData::FSubObjectConditionalsArray* SubObjectConditionsArray;
876     Если (SubObjects.GetInternalChildSubObjectAndConditionalArrays(SubObjectData.SubObjectParentIndex, ChildSubObjectArray, SubObjectConditionsArray))
878       Объявляет — const int32 ArrayIndex = ChildSubObjectArray->Find(SubObjectInternalIndex);
879       Если (ensureMsgf(ArrayIndex != INDEX_NONE, TEXT("Subobject: %s not found in the list of the parent"), *PrintObjectFromIndex(SubObjectInternalIndex)))
881         Вызывает ChildSubObjectArray->RemoveAt(ArrayIndex)
882         Если (SubObjectConditionsArray)
884           Вызывает SubObjectConditionsArray->RemoveAt(ArrayIndex)
885           Вызывает check(SubObjectConditionsArray->Num() == ChildSubObjectArray->Num())
892 Если (ObjectsWithCreationDependencies.GetBit(SubObjectData.SubObjectRootIndex))
895   Вызывает ObjectsWithDirtyCreationDependencies.SetBit(SubObjectInternalIndex)
898 Записывает в SubObjectData.SubObjectRootIndex значение InvalidInternalNetRefIndex
899 Записывает в SubObjectData.SubObjectParentIndex значение InvalidInternalNetRefIndex
901 Вызывает SetIsSubObject(SubObjectInternalIndex, false)
```

<a id="sym-1490211"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 904 · function

```
void UE::Net::Private::FNetRefHandleManager::RemoveSubObject(FNetRefHandle Handle)
```

AST · строки 904–917

```
906 Объявляет — FInternalNetRefIndex SubObjectInternalIndex = GetInternalIndex(Handle);
907 Вызывает checkSlow(SubObjectInternalIndex)
909 Если (SubObjectInternalIndex != InvalidInternalNetRefIndex)
911   Объявляет — const FInternalNetRefIndex RootObjectInternalIndex = ReplicatedObjectData[SubObjectInternalIndex].SubObjectRootIndex;
912   Если (RootObjectInternalIndex != InvalidInternalNetRefIndex)
914     Вызывает InternalRemoveSubObject(RootObjectInternalIndex, SubObjectInternalIndex)
```

<a id="sym-1490212"></a>

## UE::Net::Private::FNetRefHandleManager::SetSubObjectNetCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 919 · function

```
bool UE::Net::Private::FNetRefHandleManager::SetSubObjectNetCondition(FInternalNetRefIndex SubObjectInternalIndex,FLifeTimeConditionStorage SubObjectCondition,bool & bOutWasModified)
```

AST · строки 919–963

```
921 Если (ensure(SubObjectInternalIndex != InvalidInternalNetRefIndex))
923   Объявляет — const FInternalNetRefIndex SubObjectParentIndex = ReplicatedObjectData[SubObjectInternalIndex].SubObjectParentIndex;
924   Если (ensure(SubObjectParentIndex != InvalidInternalNetRefIndex))
926     Объявляет — FNetDependencyData::FInternalNetIndexArray* SubObjectsArray;
927     Объявляет — FNetDependencyData::FSubObjectConditionalsArray* SubObjectConditionals;
929     Если (SubObjects.GetInternalChildSubObjectAndConditionalArrays(SubObjectParentIndex, SubObjectsArray, SubObjectConditionals))
931       Объявляет — const int32 SubObjectArrayIndex = SubObjectsArray->Find(SubObjectInternalIndex);
932       Если (ensure(SubObjectArrayIndex != INDEX_NONE))
934         Если (!SubObjectConditionals)
937           Если (SubObjectCondition == ELifetimeCondition::COND_None)
940             Записывает в bOutWasModified значение false
941             Возвращает true
944           Записывает в SubObjectConditionals значение &SubObjects.GetOrCreateSubObjectConditionalsArray(SubObjectParentIndex)
947         Вызывает check(SubObjectConditionals->Num() == SubObjectsArray->Num())
949         Объявляет — const FLifeTimeConditionStorage OldCondition = (*SubObjectConditionals)[SubObjectArrayIndex];
950         Записывает в bOutWasModified значение OldCondition != SubObjectCondition
952         Записывает в (*SubObjectConditionals)[SubObjectArrayIndex] значение SubObjectCondition
954         Возвращает true
961 Записывает в bOutWasModified значение false
962 Возвращает false
```

<a id="sym-1490213"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectOfAnyObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 965 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetRootObjectOfAnyObject(FNetRefHandle NetRefHandle) const
```

AST · строки 965–977

```
967 Объявляет — const FInternalNetRefIndex InternalIndex = GetInternalIndex(NetRefHandle);
968 Если (!IsValidIndex(InternalIndex))
970   Возвращает FNetRefHandle()
974 Объявляет — const FInternalNetRefIndex RootObjectInternalIndex = ReplicatedObjectData[InternalIndex].IsSubObject() ? ReplicatedObjectData[InternalIndex].SubObjectRootIndex : InternalIndex;
976 Возвращает IsValidIndex(RootObjectInternalIndex) ? ReplicatedObjectData[RootObjectInternalIndex].RefHandle : FNetRefHandle()
```

<a id="sym-1490214"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectOfSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 979 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetRootObjectOfSubObject(FNetRefHandle SubObjectRefHandle) const
```

AST · строки 979–985

```
981 Объявляет — const FInternalNetRefIndex SubObjectInternalIndex = GetInternalIndex(SubObjectRefHandle);
982 Объявляет — const FInternalNetRefIndex OwnerInternalIndex = IsValidIndex(SubObjectInternalIndex) ? ReplicatedObjectData[SubObjectInternalIndex].SubObjectRootIndex : InvalidInternalNetRefIndex;
984 Возвращает IsValidIndex(OwnerInternalIndex) ? ReplicatedObjectData[OwnerInternalIndex].RefHandle : FNetRefHandle()
```

<a id="sym-1490215"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfAnyObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 987 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfAnyObject(FInternalNetRefIndex InternalIndex) const
```

AST · строки 987–992

```
990 Объявляет — const FReplicatedObjectData& ObjectData = ReplicatedObjectData[InternalIndex];
991 Возвращает ObjectData.IsSubObject() ? ObjectData.SubObjectRootIndex : InternalIndex
```

<a id="sym-1490216"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 994 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfSubObject(FInternalNetRefIndex SubObjectIndex) const
```

AST · строки 994–998

```
997 Возвращает ReplicatedObjectData[SubObjectIndex].SubObjectRootIndex
```

<a id="sym-1490217"></a>

## UE::Net::Private::FNetRefHandleManager::AddDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1000 · function

```
bool UE::Net::Private::FNetRefHandleManager::AddDependentObject(FNetRefHandle ParentRefHandle,FNetRefHandle DependentObjectRefHandle,EDependentObjectSchedulingHint SchedulingHint)
```

AST · строки 1000–1090

```
1002 Если (ParentRefHandle == DependentObjectRefHandle)
1004   Вызывает UE_LOGF(LogIris, Error, "FNetRefHandleManager::AddDependentObject: ParentObject %ls cannot be dependent on itself. Please fix calling code.", *PrintObjectFromNetRefHandle(ParentRefHandle))
1005   Вызывает ensureMsgf(ParentRefHandle != DependentObjectRefHandle, TEXT("ParentObject %s cannot be dependent on itself."), *PrintObjectFromNetRefHandle(ParentRefHandle))
1006   Возвращает false
1010 Объявляет — FInternalNetRefIndex ParentInternalIndex = GetInternalIndex(ParentRefHandle);
1011 Объявляет — FInternalNetRefIndex DependentObjectInternalIndex = GetInternalIndex(DependentObjectRefHandle);
1013 Объявляет — const bool bIsValidOwner = ensure(ParentInternalIndex != InvalidInternalNetRefIndex);
1014 Объявляет — const bool bIsValidDependentObject = ensure(DependentObjectInternalIndex != InvalidInternalNetRefIndex);
1016 Если (!(bIsValidOwner && bIsValidDependentObject))
1018   Возвращает false
1021 Объявляет — FReplicatedObjectData& DependentObjectData = GetReplicatedObjectDataNoCheck(DependentObjectInternalIndex);
1022 Объявляет — FReplicatedObjectData& ParentObjectData = GetReplicatedObjectDataNoCheck(ParentInternalIndex);
1025 Если (DependentObjectData.IsSubObject() || ParentObjectData.IsSubObject() || SubObjectInternalIndices.GetBit(DependentObjectInternalIndex) || SubObjectInternalIndices.GetBit(ParentInternalIndex))
1027   Вызывает UE_LOGF(LogIris, Warning, "FNetRefHandleManager::AddDependentObject: SubObjects cannot have or be dependent objects. Parent: %ls child: %ls.", *PrintObjectFromNetRefHandle(ParentRefHandle), *PrintObjectFromNetRefHandle(DependentObjectRefHandle))
1028   Вызывает ensure(!DependentObjectData.IsSubObject() && !ParentObjectData.IsSubObject())
1029   Вызывает ensure(!SubObjectInternalIndices.GetBit(DependentObjectInternalIndex))
1030   Вызывает ensure(!SubObjectInternalIndices.GetBit(ParentInternalIndex))
1031   Возвращает false
1035 Если (DependentObjectData.IsDebugObject() || ParentObjectData.IsDebugObject())
1037   Вызывает UE_LOGF(LogIris, Warning, "FNetRefHandleManager::AddDependentObject: DebugObjects cannot have or be dependent objects. Parent: %ls child: %ls.", *PrintObjectFromNetRefHandle(ParentRefHandle), *PrintObjectFromNetRefHandle(DependentObjectRefHandle))
1038   Вызывает ensure(!DependentObjectData.IsDebugObject())
1039   Вызывает ensure(!ParentObjectData.IsDebugObject())
1040   Возвращает false
1043 Объявляет — FNetDependencyData::FDependentObjectInfoArray& ParentDependentObjectsArray = SubObjects.GetOrCreateDependentObjectInfoArray(ParentInternalIndex);
1044 Объявляет — FNetDependencyData::FInternalNetIndexArray& DependentParentObjectArray = SubObjects.GetOrCreateInternalIndexArray<FNetDependencyData::DependentParentObjects>(DependentObjectInternalIndex);
1048 Объявляет — const FDependentObjectInfo* DependentInfo = ParentDependentObjectsArray.FindByPredicate([DependentObjectInternalIndex](const FDependentObjectInfo& Entry) { return Entry.NetRefIndex == DependentObjectInternalIndex;});
1049 Если (DependentInfo)
1052   Вызывает checkf(DependentParentObjectArray.Find(ParentInternalIndex) != INDEX_NONE, TEXT("FNetRefHandleManager::AddDependentObject: Parent: %s already has child: %s as dependent but not the inverse."), *PrintObjectFromNetRefHandle(ParentRefHandle), *PrintObjectFromNetRefHandle(DependentObjectRefHandle))
1056   Вызывает UE_LOGF(LogIris, Warning, "FNetRefHandleManager::AddDependentObject: Parent: %ls already has child: %ls as a dependent", *PrintObjectFromNetRefHandle(ParentRefHandle), *PrintObjectFromNetRefHandle(DependentObjectRefHandle))
1057   Вызывает ensureMsgf(DependentInfo->SchedulingHint == SchedulingHint, TEXT("FNetRefHandleManager::AddDependentObject: Conflicting scheduling hint between Child: %s and Parent: %s. Requested %s but was already set to %s"), *PrintObjectFromNetRefHandle(DependentObjectRefHandle), *PrintObjectFromNetRefHandle(ParentRefHandle), LexToString(SchedulingHint), LexToString(DependentInfo->SchedulingHint))
1059   Возвращает false
1064 Вызывает checkf(DependentParentObjectArray.Find(ParentInternalIndex) == INDEX_NONE, TEXT("FNetRefHandleManager::AddDependentObject: Child: %s already dependent of Parent: %s but not the inverse."), *PrintObjectFromNetRefHandle(DependentObjectRefHandle), *PrintObjectFromNetRefHandle(ParentRefHandle))
1067 Если (AddingDependencyWouldCreateCircularDependency(ParentInternalIndex, DependentObjectInternalIndex))
1069   Вызывает UE_LOGF(LogIris, Warning, "FNetRefHandleManager::AddDependentObject: Child: %ls has an implicit or direct dependency on Parent: %ls. Denying circular dependency.", *PrintObjectFromNetRefHandle(DependentObjectRefHandle), *PrintObjectFromNetRefHandle(ParentRefHandle))
1070   Вызывает ensureMsgf(false, TEXT("FNetRefHandleManager::AddDependentObject: Child: %s has an implicit or direct dependency on Parent: %s. Denying circular dependency."), *PrintObjectFromNetRefHandle(DependentObjectRefHandle), *PrintObjectFromNetRefHandle(ParentRefHandle))
1071   Возвращает false
1075 Объявляет — FDependentObjectInfo DependentObjectInfo;
1076 Записывает в DependentObjectInfo.NetRefIndex значение DependentObjectInternalIndex
1077 Записывает в DependentObjectInfo.SchedulingHint значение SchedulingHint
1078 Вызывает ParentDependentObjectsArray.Add(DependentObjectInfo)
1081 Вызывает DependentParentObjectArray.Add(ParentInternalIndex)
1084 Записывает в DependentObjectData.bIsDependentObject значение true
1085 Записывает в ParentObjectData.bHasDependentObjects значение true
1086 Вызывает ObjectsWithDependentObjectsInternalIndices.SetBit(ParentInternalIndex)
1087 Вызывает DependentObjectInternalIndices.SetBit(DependentObjectInternalIndex)
1089 Возвращает true
```

<a id="sym-1490218"></a>

## UE::Net::Private::FNetRefHandleManager::AddDependentObject::__anone1e2626e0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1048 · function

```
UE::Net::Private::FNetRefHandleManager::AddDependentObject::__anone1e2626e0202(const FDependentObjectInfo& Entry)
```

Лямбда AST · строки 1048–1048

```
1048 Захват лямбды — [DependentObjectInternalIndex]
1048 Возвращает Entry.NetRefIndex == DependentObjectInternalIndex
```

<a id="sym-1490219"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1092 · function

```
void UE::Net::Private::FNetRefHandleManager::RemoveDependentObject(FNetRefHandle DependentHandle)
```

AST · строки 1092–1100

```
1094 Объявляет — FInternalNetRefIndex DependentInternalIndex = GetInternalIndex(DependentHandle);
1096 Если (DependentInternalIndex != InvalidInternalNetRefIndex)
1098   Вызывает InternalRemoveAllDependencies(DependentInternalIndex)
```

<a id="sym-1490220"></a>

## UE::Net::Private::FNetRefHandleManager::AddCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1102 · function

```
bool UE::Net::Private::FNetRefHandleManager::AddCreationDependency(FNetRefHandle Parent,FNetRefHandle Child)
```

AST · строки 1102–1114

```
1104 Если (Parent == Child)
1106   Вызывает ensureMsgf(false, TEXT("Cannot add a creation dependency on yourself: %s"), *PrintObjectFromNetRefHandle(Child))
1107   Возвращает false
1110 Объявляет — FInternalNetRefIndex ParentIndex = GetInternalIndex(Parent);
1111 Объявляет — FInternalNetRefIndex ChildIndex = GetInternalIndex(Child);
1113 Возвращает InternalAddCreationDependency(ParentIndex, ChildIndex)
```

<a id="sym-1490221"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1116 · function

```
void UE::Net::Private::FNetRefHandleManager::RemoveCreationDependency(FNetRefHandle Parent,FNetRefHandle Child)
```

AST · строки 1116–1122

```
1118 Объявляет — FInternalNetRefIndex ParentIndex = GetInternalIndex(Parent);
1119 Объявляет — FInternalNetRefIndex ChildIndex = GetInternalIndex(Child);
1121 Вызывает InternalRemoveCreationDependency(ParentIndex, ChildIndex)
```

<a id="sym-1490222"></a>

## UE::Net::Private::FNetRefHandleManager::InternalAddCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1124 · function

```
bool UE::Net::Private::FNetRefHandleManager::InternalAddCreationDependency(FInternalNetRefIndex ParentIndex,FInternalNetRefIndex ChildIndex)
```

AST · строки 1124–1161

```
1126 Если (ParentIndex == InvalidInternalNetRefIndex || ChildIndex == InvalidInternalNetRefIndex)
1128   Вызывает ensureMsgf(false, TEXT("AddCreationDependency failed due to invalid reference. Parent: %s | Child: %s"), *PrintObjectFromIndex(ParentIndex), *PrintObjectFromIndex(ChildIndex))
1129   Возвращает false
1132 Если (IsSubObject(ParentIndex) || IsSubObject(ChildIndex))
1134   Вызывает UE_LOGF(LogIris, Error, "AddCreationDependency only works on RootObjects. Parent: %ls | Child: %ls", *PrintObjectFromIndex(ParentIndex), *PrintObjectFromIndex(ChildIndex))
1135   Вызывает ensureMsgf(false, TEXT("AddCreationDependency not supported on subobjects"))
1136   Возвращает false
1140 Объявляет — FNetDependencyData::FCreationDependentInfoArray& CreationDependentInfo = SubObjects.GetOrCreateCreationDependentInfoArray(ParentIndex);
1142 Если (CreationDependentInfo.Find(ChildIndex) == INDEX_NONE)
1144   Вызывает CreationDependentInfo.Add(ChildIndex)
1145   Вызывает ObjectsWithCreationDependents.SetBit(ParentIndex)
1149 Объявляет — FNetDependencyData::FCreationDependencyInfoArray& CreationDependencyInfo = SubObjects.GetOrCreateCreationDependencyInfoArray(ChildIndex);
1151 Если (CreationDependencyInfo.Find(ParentIndex) == INDEX_NONE)
1153   Вызывает CreationDependencyInfo.Add(ParentIndex)
1154   Вызывает ObjectsWithCreationDependencies.SetBit(ChildIndex)
1158 Вызывает ObjectsWithDirtyCreationDependencies.SetBit(ChildIndex)
1160 Возвращает true
```

<a id="sym-1490223"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1163 · function

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveCreationDependency(FInternalNetRefIndex ParentIndex,FInternalNetRefIndex ChildIndex)
```

AST · строки 1163–1197

```
1165 Если (ParentIndex == InvalidInternalNetRefIndex || ChildIndex == InvalidInternalNetRefIndex)
1167   Вызывает ensureMsgf(false, TEXT("RemoveCreationDependency failed due to invalid reference. Parent: %s | Child: %s"), *PrintObjectFromIndex(ParentIndex), *PrintObjectFromIndex(ChildIndex))
1168   Завершает вызов без значения
1172 Объявляет — FNetDependencyData::FCreationDependentInfoArray* CreationDependentInfo = SubObjects.GetCreationDependentInfoArray(ParentIndex);
1173 Если (CreationDependentInfo)
1175   Вызывает CreationDependentInfo->Remove(ChildIndex)
1176   Если (CreationDependentInfo->IsEmpty())
1178     Вызывает ObjectsWithCreationDependents.ClearBit(ParentIndex)
1183 Объявляет — FNetDependencyData::FCreationDependencyInfoArray* CreationDependencyInfo = SubObjects.GetCreationDependencyInfoArray(ChildIndex);
1184 Если (CreationDependencyInfo)
1186   Вызывает CreationDependencyInfo->Remove(ParentIndex)
1188   Если (CreationDependencyInfo->IsEmpty())
1190     Вызывает ObjectsWithCreationDependencies.ClearBit(ChildIndex)
1196 Вызывает ObjectsWithDirtyCreationDependencies.SetBit(ChildIndex)
```

<a id="sym-1490224"></a>

## UE::Net::Private::FNetRefHandleManager::GetCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1199 · function

```
TConstArrayView<FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetCreationDependents(FInternalNetRefIndex ParentInternalIndex) const
```

AST · строки 1199–1214

```
1201 Если (ObjectsWithCreationDependents.IsBitSet(ParentInternalIndex) == false)
1203   Возвращает MakeArrayView<const FInternalNetRefIndex>(nullptr, 0)
1206 Объявляет — const FNetDependencyData::FCreationDependentInfoArray* CreationDependentArray = SubObjects.GetCreationDependentInfoArray(ParentInternalIndex);
1208 Если (!CreationDependentArray)
1210   Возвращает MakeArrayView<const FInternalNetRefIndex>(nullptr, 0)
1213 Возвращает MakeArrayView(*CreationDependentArray)
```

<a id="sym-1490225"></a>

## UE::Net::Private::FNetRefHandleManager::GetCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1216 · function

```
TConstArrayView<FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetCreationDependencies(FInternalNetRefIndex ChildInternalIndex) const
```

AST · строки 1216–1231

```
1218 Если (ObjectsWithCreationDependencies.IsBitSet(ChildInternalIndex) == false)
1220   Возвращает MakeArrayView<const FInternalNetRefIndex>(nullptr, 0)
1223 Объявляет — const FNetDependencyData::FCreationDependencyInfoArray* CreationDependencyArray = SubObjects.GetCreationDependencyInfoArray(ChildInternalIndex);
1225 Если (!CreationDependencyArray)
1227   Возвращает MakeArrayView<const FInternalNetRefIndex>(nullptr, 0)
1230 Возвращает MakeArrayView(*CreationDependencyArray)
```

<a id="sym-1490226"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1233 · function

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveDependentObject(FInternalNetRefIndex ParentInternalIndex,FInternalNetRefIndex DependentInternalIndex,ERemoveDependentObjectFlags Flags)
```

AST · строки 1233–1268

```
1235 Если (EnumHasAnyFlags(Flags, ERemoveDependentObjectFlags::RemoveFromDependentParentObjects))
1237   Если (FNetDependencyData::FInternalNetIndexArray* ParentObjectArray = SubObjects.GetInternalIndexArray<FNetDependencyData::DependentParentObjects>(DependentInternalIndex))
1239     Вызывает ParentObjectArray->Remove(ParentInternalIndex)
1240     Если (ParentObjectArray->Num() == 0)
1242       Объявляет — FReplicatedObjectData& DependentObjectData = GetReplicatedObjectDataNoCheck(DependentInternalIndex);
1243       Записывает в DependentObjectData.bIsDependentObject значение false
1244       Вызывает DependentObjectInternalIndices.ClearBit(DependentInternalIndex)
1249 Если (EnumHasAnyFlags(Flags, ERemoveDependentObjectFlags::RemoveFromParentDependentObjects))
1251   Объявляет — FReplicatedObjectData& ParentObjectData = GetReplicatedObjectDataNoCheck(ParentInternalIndex);
1252   Объявляет — FNetDependencyData::FDependentObjectInfoArray* ParentDependentObjectsArray = ParentObjectData.bHasDependentObjects ? SubObjects.GetDependentObjectInfoArray(ParentInternalIndex) : nullptr;
1253   Если (ParentDependentObjectsArray)
1255     Объявляет — const int32 ArrayIndex = ParentDependentObjectsArray->FindLastByPredicate([DependentInternalIndex](const FDependentObjectInfo& Entry) { return Entry.NetRefIndex == DependentInternalIndex;});
1256     Если (ArrayIndex != INDEX_NONE)
1258       Вызывает ParentDependentObjectsArray->RemoveAt(ArrayIndex)
1261     Если (ParentDependentObjectsArray->Num() == 0)
1263       Записывает в ParentObjectData.bHasDependentObjects значение false
1264       Вызывает ObjectsWithDependentObjectsInternalIndices.ClearBit(ParentInternalIndex)
```

<a id="sym-1490227"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveDependentObject::__anone1e2626e0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1255 · function

```
UE::Net::Private::FNetRefHandleManager::InternalRemoveDependentObject::__anone1e2626e0302(const FDependentObjectInfo& Entry)
```

Лямбда AST · строки 1255–1255

```
1255 Захват лямбды — [DependentInternalIndex]
1255 Возвращает Entry.NetRefIndex == DependentInternalIndex
```

<a id="sym-1490228"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveAllDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1270 · function

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveAllDependencies(FInternalNetRefIndex DependentInternalIndex)
```

AST · строки 1270–1327

```
1273 Если (FNetDependencyData::FInternalNetIndexArray* ParentObjectArray = SubObjects.GetInternalIndexArray<FNetDependencyData::DependentParentObjects>(DependentInternalIndex))
1275   Перебор — for (FInternalNetRefIndex ParentInternalIndex : *ParentObjectArray)
1278     Вызывает InternalRemoveDependentObject(ParentInternalIndex, DependentInternalIndex, ERemoveDependentObjectFlags::RemoveFromParentDependentObjects)
1280   Вызывает ParentObjectArray->Reset()
1284 Если (FNetDependencyData::FDependentObjectInfoArray* DependentObjectArray = SubObjects.GetDependentObjectInfoArray(DependentInternalIndex))
1286   Перебор — for (const FDependentObjectInfo& ChildDependentObjectInfo : *DependentObjectArray)
1289     Вызывает InternalRemoveDependentObject(DependentInternalIndex, ChildDependentObjectInfo.NetRefIndex, ERemoveDependentObjectFlags::RemoveFromDependentParentObjects)
1291   Вызывает DependentObjectArray->Reset()
1294 Если (FNetDependencyData::FCreationDependentInfoArray* CreationDependentsArray = SubObjects.GetCreationDependentInfoArray(DependentInternalIndex))
1297   Цикл — for (int32 DependentsArrayIndex = CreationDependentsArray->Num() - 1; DependentsArrayIndex >= 0; --DependentsArrayIndex)
1299     Объявляет — FInternalNetRefIndex ChildIndex = CreationDependentsArray->GetData()[DependentsArrayIndex];
1300     Вызывает InternalRemoveCreationDependency(DependentInternalIndex, ChildIndex)
1303   Вызывает CreationDependentsArray->Reset()
1306 Если (FNetDependencyData::FCreationDependencyInfoArray* CreationDependenciesArray = SubObjects.GetCreationDependencyInfoArray(DependentInternalIndex))
1309   Цикл — for (int32 DependenciesArrayIndex = CreationDependenciesArray->Num() - 1; DependenciesArrayIndex >= 0; --DependenciesArrayIndex)
1311     Объявляет — FInternalNetRefIndex ParentIndex = CreationDependenciesArray->GetData()[DependenciesArrayIndex];
1312     Вызывает InternalRemoveCreationDependency(ParentIndex, DependentInternalIndex)
1315   Вызывает CreationDependenciesArray->Reset()
1318 Объявляет — FReplicatedObjectData& DependentObjectData = GetReplicatedObjectDataNoCheck(DependentInternalIndex);
1321 Записывает в DependentObjectData.bIsDependentObject значение false
1322 Записывает в DependentObjectData.bHasDependentObjects значение false
1323 Вызывает ObjectsWithDependentObjectsInternalIndices.ClearBit(DependentInternalIndex)
1324 Вызывает DependentObjectInternalIndices.ClearBit(DependentInternalIndex)
1325 Вызывает ObjectsWithCreationDependents.ClearBit(DependentInternalIndex)
1326 Вызывает ObjectsWithCreationDependencies.ClearBit(DependentInternalIndex)
```

<a id="sym-1490229"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1329 · function

```
void UE::Net::Private::FNetRefHandleManager::RemoveDependentObject(FNetRefHandle ParentHandle,FNetRefHandle DependentHandle)
```

AST · строки 1329–1341

```
1332 Объявляет — FInternalNetRefIndex ParentInternalIndex = GetInternalIndex(ParentHandle);
1333 Объявляет — FInternalNetRefIndex DependentInternalIndex = GetInternalIndex(DependentHandle);
1335 Если ((ParentInternalIndex == InvalidInternalNetRefIndex) || (DependentInternalIndex == InvalidInternalNetRefIndex))
1337   Завершает вызов без значения
1340 Вызывает InternalRemoveDependentObject(ParentInternalIndex, DependentInternalIndex)
```

<a id="sym-1490230"></a>

## UE::Net::Private::FNetRefHandleManager::AddingDependencyWouldCreateCircularDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1343 · function

```
bool UE::Net::Private::FNetRefHandleManager::AddingDependencyWouldCreateCircularDependency(FInternalNetRefIndex ParentInternalIndex,FInternalNetRefIndex DependentInternalIndex) const
```

AST · строки 1343–1371

```
1345 Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<64>> DependentObjects;
1346 Вызывает DependentObjects.Push(DependentInternalIndex)
1348 Тело цикла — do
1350   Если (const FInternalNetRefIndex ObjectIndex = DependentObjects.Pop(EAllowShrinking::No))
1352     Если (ObjectsWithDependentObjectsInternalIndices.GetBit(ObjectIndex))
1354       Объявляет — TConstArrayView<FDependentObjectInfo> DependentObjectInfos = GetDependentObjectInfos(ObjectIndex);
1355       Вызывает DependentObjects.Reserve(DependentObjects.Num() + DependentObjectInfos.Num())
1356       Перебор — for (const FDependentObjectInfo& DependentObjectInfo : DependentObjectInfos)
1358         Если (DependentObjectInfo.NetRefIndex == ParentInternalIndex)
1360           Возвращает true
1363         Вызывает DependentObjects.Add(DependentObjectInfo.NetRefIndex)
1348 Условие продолжения — (!DependentObjects.IsEmpty())
1370 Возвращает false
```

<a id="sym-1490231"></a>

## UE::Net::Private::FNetRefHandleManager::SetIsDebugObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1373 · function

```
void UE::Net::Private::FNetRefHandleManager::SetIsDebugObject(FNetRefHandle Handle)
```

AST · строки 1373–1380

```
1375 Объявляет — FInternalNetRefIndex ObjectInternalIndex = GetInternalIndex(Handle);
1376 Если (ObjectInternalIndex != InvalidInternalNetRefIndex && ensureMsgf(ReplicatedObjectRefCount[ObjectInternalIndex] == 0U, TEXT("SetIsDebugObject can only be called before we have started to replicate an object. %s"), *PrintObjectFromIndex(ObjectInternalIndex)))
1378   Записывает в ReplicatedObjectData[ObjectInternalIndex].bIsDebugObject значение 1U
```

<a id="sym-1490232"></a>

## UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1382 · function

```
void UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates(FInternalNetRefIndex ObjectInternalIndex,bool bShouldPropagateChangedStates)
```

AST · строки 1382–1398

```
1384 Если (ObjectInternalIndex != InvalidInternalNetRefIndex)
1386   Если (bShouldPropagateChangedStates)
1392     Вызывает checkf(false, TEXT("Re-enabling state change propagation is currently Not implemented."))
1393     Завершает вызов без значения
1396   Записывает в ReplicatedObjectData[ObjectInternalIndex].bShouldPropagateChangedStates значение bShouldPropagateChangedStates ? 1U : 0U
```

<a id="sym-1490233"></a>

## UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1400 · function

```
void UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates(FNetRefHandle Handle,bool bShouldPropagateChangedStates)
```

AST · строки 1400–1404

```
1402 Объявляет — FInternalNetRefIndex ObjectInternalIndex = GetInternalIndex(Handle);
1403 Возвращает SetShouldPropagateChangedStates(ObjectInternalIndex, bShouldPropagateChangedStates)
```

<a id="sym-1490234"></a>

## UE::Net::Private::FNetRefHandleManager::AllocateStateBuffer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1406 · function

```
uint8 * UE::Net::Private::FNetRefHandleManager::AllocateStateBuffer(FNetRefHandleManager::EStateBufferType BufferType,const FReplicationProtocol * Protocol)
```

AST · строки 1406–1417

```
1408 Объявляет — uint8* StateBuffer = static_cast<uint8*>(FMemory::MallocZeroed(FPlatformMath::Max(Protocol->InternalTotalSize, 1U), Protocol->InternalTotalAlignment));
1409 Если (BufferType == EStateBufferType::Outgoing && EnumHasAnyFlags(Protocol->ProtocolTraits, EReplicationProtocolTraits::HasConditionalChangeMask))
1412   Объявляет — FNetBitArrayView ConditionalChangeMask(reinterpret_cast<uint32*>(StateBuffer + Protocol->GetConditionalChangeMaskOffset()), Protocol->ChangeMaskBitCount, FNetBitArrayView::NoResetNoValidate);
1413   Вызывает ConditionalChangeMask.SetAllBits()
1416 Возвращает StateBuffer
```

<a id="sym-1490235"></a>

## UE::Net::Private::FNetRefHandleManager::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1419 · function

```
void UE::Net::Private::FNetRefHandleManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1419–1425

```
1421 Перебор — for (TObjectPtr<UObject>& Object : ReplicatedInstances)
1423   Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-1490236"></a>

## UE::Net::Private::FNetRefHandleManager::StoreCachedCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1427 · function

```
void UE::Net::Private::FNetRefHandleManager::StoreCachedCreationInfo(FInternalNetRefIndex InternalIndex,TUniquePtr<FNetObjectCreationHeader> && Header)
```

AST · строки 1427–1435

```
1429 Если (InternalIndex != InvalidInternalNetRefIndex)
1431   Объявляет — FReplicatedObjectData& ObjectData = GetReplicatedObjectDataNoCheck(InternalIndex);
1432   Записывает в ObjectData.bHasCachedCreationInfo значение 1U
1433   Вызывает CachedCreationHeaders.Add(InternalIndex, MoveTemp(Header))
```

<a id="sym-1490237"></a>

## UE::Net::Private::FNetRefHandleManager::ClearCachedCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1437 · function

```
void UE::Net::Private::FNetRefHandleManager::ClearCachedCreationInfo(FInternalNetRefIndex InternalIndex)
```

AST · строки 1437–1445

```
1439 Если (InternalIndex != InvalidInternalNetRefIndex)
1441   Объявляет — FReplicatedObjectData& ObjectData = GetReplicatedObjectDataNoCheck(InternalIndex);
1442   Записывает в ObjectData.bHasCachedCreationInfo значение 0U
1443   Вызывает CachedCreationHeaders.Remove(InternalIndex)
```

<a id="sym-1490238"></a>

## UE::Net::Private::FNetRefHandleManager::GetCachedCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1447 · function

```
const FNetObjectCreationHeader * UE::Net::Private::FNetRefHandleManager::GetCachedCreationInfo(FInternalNetRefIndex InternalIndex) const
```

AST · строки 1447–1457

```
1449 Если (const TUniquePtr<const FNetObjectCreationHeader>* CachedHeader = CachedCreationHeaders.Find(InternalIndex))
1451   Возвращает CachedHeader->Get()
1453 Иначе
1455   Возвращает nullptr
```

<a id="sym-1490239"></a>

## UE::Net::Private::FNetRefHandleManager::GetInternalIndicesReplicatingNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1460 · function

```
TConstArrayView<FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetInternalIndicesReplicatingNetRefHandle(FNetRefHandle NetRefHandle) const
```

AST · строки 1460–1471

```
1462 Объявляет — const TArray<FInternalNetRefIndex, TInlineAllocator<2>>* Entry = InternalIndicesReplicatingNetRefHandle.Find(NetRefHandle);
1463 Если (!Entry)
1465   Возвращает MakeConstArrayView<FInternalNetRefIndex>(nullptr, 0)
1467 Иначе
1469   Возвращает MakeConstArrayView(*Entry)
```

<a id="sym-1490240"></a>

## UE::Net::Private::FNetRefHandleManager::MakeNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1474 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::MakeNetRefHandle(uint64 Id,uint32 ReplicationSystemId)
```

AST · строки 1474–1486

```
1476 Вызывает check(Id <= FNetRefHandle::MaxId)
1477 Вызывает check(ReplicationSystemId < FNetRefHandle::MaxReplicationSystemId)
1479 Объявляет — FNetRefHandle Handle;
1481 Записывает в Handle.Fields.Static значение Id & 1
1482 Записывает в Handle.Fields.Serial значение Id >> 1
1483 Записывает в Handle.Fields.ReplicationSystemId значение ReplicationSystemId + 1U
1485 Возвращает Handle
```

<a id="sym-1490241"></a>

## UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromId

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1488 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromId(uint64 Id)
```

AST · строки 1488–1500

```
1491 Вызывает ensure(Id <= FNetRefHandle::MaxId)
1493 Объявляет — FNetRefHandle Handle;
1495 Записывает в Handle.Fields.Static значение Id & 1
1496 Записывает в Handle.Fields.Serial значение Id >> 1
1497 Записывает в Handle.Fields.ReplicationSystemId значение 0U
1499 Возвращает Handle
```

<a id="sym-1490242"></a>

## UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromSerial

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1502 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromSerial(uint64 Serial,bool bIsStatic,uint32 ReplicationSystemId)
```

AST · строки 1502–1513

```
1504 Вызывает check(Serial <= FNetRefHandle::MaxSerial)
1506 Объявляет — FNetRefHandle Handle;
1508 Записывает в Handle.Fields.Static значение bIsStatic
1509 Записывает в Handle.Fields.Serial значение Serial
1510 Записывает в Handle.Fields.ReplicationSystemId значение ReplicationSystemId + 1U
1512 Возвращает Handle
```

<a id="sym-1490243"></a>

## UE::Net::Private::FNetRefHandleManager::OnPreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1515 · function

```
void UE::Net::Private::FNetRefHandleManager::OnPreSendUpdate()
```

AST · строки 1515–1522

```
1518 Вызывает ScopeFrameData.CurrentFrameScopableInternalIndices.Copy(GlobalScopableInternalIndices)
1521 Записывает в ScopeFrameData.bIsValid значение true
```

<a id="sym-1490244"></a>

## UE::Net::Private::FNetRefHandleManager::OnPostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1524 · function

```
void UE::Net::Private::FNetRefHandleManager::OnPostSendUpdate()
```

AST · строки 1524–1533

```
1527 Вызывает ScopeFrameData.PrevFrameScopableInternalIndices.Copy(ScopeFrameData.CurrentFrameScopableInternalIndices)
1530 Записывает в ScopeFrameData.bIsValid значение false
1532 Вызывает CSV_CUSTOM_STAT(IrisCommon, ActiveReplicatedObjectCount, (float)ActiveObjectCount, ECsvCustomStatOp::Set)
```

<a id="sym-1490245"></a>

## UE::Net::Private::FNetRefHandleManager::PrintObjectFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1535 · function

```
FString UE::Net::Private::FNetRefHandleManager::PrintObjectFromIndex(FInternalNetRefIndex ObjectIndex) const
```

AST · строки 1535–1565

```
1537 Если (ObjectIndex != InvalidInternalNetRefIndex)
1539   Объявляет — const bool bIsIndexAssigned = AssignedInternalIndices.GetBit(ObjectIndex);
1540   Если (!bIsIndexAssigned)
1543     Возвращает FString::Printf(TEXT("UnassignedObject (InternalIndex: %u)"), ObjectIndex)
1546   Объявляет — const FReplicatedObjectData& ObjectData = GetReplicatedObjectDataNoCheck(ObjectIndex);
1547   Объявляет — const FNetRefHandle NetRefHandle = ObjectData.RefHandle;
1549   Если (ObjectData.SubObjectRootIndex == InvalidInternalNetRefIndex)
1551     Возвращает FString::Printf(TEXT("RootObject %s (InternalIndex: %u) (%s) Protocol: (%s)"), *GetNameSafe(ReplicatedInstances[ObjectIndex]), ObjectIndex, *NetRefHandle.ToString(), ObjectData.Protocol->DebugName->Name)
1553   Иначе
1555     Объявляет — const FNetRefHandle RootNetRefHandle = GetNetRefHandleFromInternalIndex(ObjectData.SubObjectRootIndex);
1556     Возвращает FString::Printf(TEXT("SubObject %s (InternalIndex: %u) (%s) tied to RootObject %s (InternalIndex: %u) (%s) Protocol: (%s)"), *GetNameSafe(ReplicatedInstances[ObjectIndex]), ObjectIndex, *NetRefHandle.ToString(), *GetNameSafe(ReplicatedInstances[ObjectData.SubObjectRootIndex]), ObjectData.SubObjectRootIndex, *RootNetRefHandle.ToString(), ObjectData.Protocol->DebugName->Name)
1561 Иначе
1563   Возвращает FString("InvalidObject (InternalIndex: Invalid)")
```

<a id="sym-1490246"></a>

## UE::Net::Private::FNetRefHandleManager::PrintObjectFromNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.cpp, строка 1567 · function

```
FString UE::Net::Private::FNetRefHandleManager::PrintObjectFromNetRefHandle(FNetRefHandle ObjectHandle) const
```

AST · строки 1567–1579

```
1569 Объявляет — const FInternalNetRefIndex ObjectIndex = GetInternalIndex(ObjectHandle);
1570 Если (ObjectIndex != InvalidInternalNetRefIndex)
1572   Возвращает PrintObjectFromIndex(ObjectIndex)
1574 Иначе
1576   Возвращает FString::Printf(TEXT("NetObject None (InternalIndex: None) (%s)"), *ObjectHandle.ToString())
```

<a id="sym-1490247"></a>

## UE::Net::Private::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 60 · prototype

```
UE::Net::Private::ENUM_CLASS_FLAGS(EAddSubObjectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1490248"></a>

## UE::Net::Private::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 69 · prototype

```
UE::Net::Private::ENUM_CLASS_FLAGS(ERemoveDependentObjectFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1490249"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::FReplicatedObjectData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 80 · prototype

```
UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::FReplicatedObjectData()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1490250"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::FReplicatedObjectData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 83 · prototype

```
UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::FReplicatedObjectData(FReplicatedObjectData &&)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1490251"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::operator =

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 84 · prototype

```
FReplicatedObjectData & UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::operator =(FReplicatedObjectData &&)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1490252"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::FReplicatedObjectData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 85 · prototype

```
UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::FReplicatedObjectData(const FReplicatedObjectData &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1490253"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::operator =

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 86 · prototype

```
FReplicatedObjectData & UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::operator =(const FReplicatedObjectData &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1490254"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::Reset

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 88 · function

```
void UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::Reset()
```

AST · строки 88–91

```
90 Операция — new (this) FReplicatedObjectData()
```

<a id="sym-1490255"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 135 · function

```
bool UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsRootObject() const
```

Результат определяет оператор == для левого операнда SubObjectRootIndex и правого операнда InvalidInternalNetRefIndex.

AST · строки 135–135

```
135 Возвращает SubObjectRootIndex == InvalidInternalNetRefIndex
```

<a id="sym-1490256"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 138 · function

```
bool UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsSubObject() const
```

Результат определяет оператор != для левого операнда SubObjectRootIndex и правого операнда InvalidInternalNetRefIndex.

AST · строки 138–138

```
138 Возвращает SubObjectRootIndex != InvalidInternalNetRefIndex
```

<a id="sym-1490257"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 141 · function

```
bool UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsDependentObject() const
```

AST · строки 141–141

```
141 Возвращает bIsDependentObject
```

<a id="sym-1490258"></a>

## UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsDebugObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 144 · function

```
bool UE::Net::Private::FNetRefHandleManager::FReplicatedObjectData::IsDebugObject() const
```

AST · строки 144–144

```
144 Возвращает bIsDebugObject
```

<a id="sym-1490259"></a>

## UE::Net::Private::FNetRefHandleManager::FNetRefHandleManager

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 166 · prototype

```
UE::Net::Private::FNetRefHandleManager::FNetRefHandleManager(FReplicationProtocolManager & InReplicationProtocolManager)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490183)

<a id="sym-1490260"></a>

## UE::Net::Private::FNetRefHandleManager::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 168 · prototype

```
void UE::Net::Private::FNetRefHandleManager::Init(const FInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490184)

<a id="sym-1490261"></a>

## UE::Net::Private::FNetRefHandleManager::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 169 · prototype

```
void UE::Net::Private::FNetRefHandleManager::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490185)

<a id="sym-1490262"></a>

## UE::Net::Private::FNetRefHandleManager::OnPreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 172 · prototype

```
void UE::Net::Private::FNetRefHandleManager::OnPreSendUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490243)

Комментарий исходника

```
Callback triggered at the beginning of PreSendUpdate. Used to sync current frame data.
```

<a id="sym-1490263"></a>

## UE::Net::Private::FNetRefHandleManager::OnPostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 175 · prototype

```
void UE::Net::Private::FNetRefHandleManager::OnPostSendUpdate()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490244)

Комментарий исходника

```
Callback triggered at the end of SendUpdate. Used to clear current frame data.
```

<a id="sym-1490264"></a>

## UE::Net::Private::FNetRefHandleManager::IsScopableIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 178 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsScopableIndex(FInternalNetRefIndex InternalIndex) const
```

Возвращает результат GlobalScopableInternalIndices.GetBit с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает GlobalScopableInternalIndices.GetBit(InternalIndex)
```

<a id="sym-1490265"></a>

## UE::Net::Private::FNetRefHandleManager::MakeNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 180 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::MakeNetRefHandle(uint64 Id,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490240)

<a id="sym-1490266"></a>

## UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromId

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 181 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromId(uint64 Id)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490241)

<a id="sym-1490267"></a>

## UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromSerial

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 182 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::MakeNetRefHandleFromSerial(uint64 Serial,bool bIsStatic,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490242)

<a id="sym-1490268"></a>

## UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandleFromSerial

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 185 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandleFromSerial(uint64 Serial,bool bIsStatic)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490198)

Комментарий исходника

```
Returns a valid handle using a bespoke identifier.
```

<a id="sym-1490269"></a>

## UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 188 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::AllocateNetRefHandle(bool bIsStatic)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490197)

Комментарий исходника

```
Returns a valid handle using an internally generated identifier.
```

<a id="sym-1490270"></a>

## UE::Net::Private::FNetRefHandleManager::CreateNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 191 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::CreateNetObject(FNetRefHandle WantedHandle,FNetHandle GlobalHandle,const FCreateNetObjectParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490199)

Комментарий исходника

```
Create local Net Object
```

<a id="sym-1490271"></a>

## UE::Net::Private::FNetRefHandleManager::CreateNetObjectFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 194 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::CreateNetObjectFromRemote(FNetRefHandle WantedHandle,const FCreateNetObjectParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490200)

Комментарий исходника

```
Create NetObject on request from remote
```

<a id="sym-1490272"></a>

## UE::Net::Private::FNetRefHandleManager::AttachInstanceProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 198 · prototype

```
void UE::Net::Private::FNetRefHandleManager::AttachInstanceProtocol(FInternalNetRefIndex InternalIndex,const FReplicationInstanceProtocol * InstanceProtocol,UObject * Instance)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490194)

Комментарий исходника

```
Attach Instance protocol to handle
Instance can be null, we only track the Instance for legacy support
```

<a id="sym-1490273"></a>

## UE::Net::Private::FNetRefHandleManager::DetachInstanceProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 201 · prototype

```
const FReplicationInstanceProtocol * UE::Net::Private::FNetRefHandleManager::DetachInstanceProtocol(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490195)

Комментарий исходника

```
Used when we want to detach the instance protocol due to async destroy
```

<a id="sym-1490274"></a>

## UE::Net::Private::FNetRefHandleManager::HasInstanceProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 204 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::HasInstanceProtocol(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490196)

Комментарий исходника

```
Does this object has an instance protocol attached to it
```

<a id="sym-1490275"></a>

## UE::Net::Private::FNetRefHandleManager::CreateHandleForDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 209 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::CreateHandleForDestructionInfo(FNetRefHandle Handle,const FCreateNetObjectParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490204)

Комментарий исходника

```
Creates a DestructionInfo Handle which is used to replicate persistently destroyed static objects when late joining or streaming in levels with static objects that already has been destroyed
Returns a new handle used to replicate the destruction info, and adds a cross-reference to the original handle being destroyed if that still exists
Handle is a reference to an already replicated Handle that is about to be destroyed
```

<a id="sym-1490276"></a>

## UE::Net::Private::FNetRefHandleManager::ResetDestroyedStartupObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 212 · prototype

```
void UE::Net::Private::FNetRefHandleManager::ResetDestroyedStartupObject(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490201)

Комментарий исходника

```
Reset state of object tracked as internal index.
```

<a id="sym-1490277"></a>

## UE::Net::Private::FNetRefHandleManager::DestroyNetObjectByIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 214 · prototype

```
void UE::Net::Private::FNetRefHandleManager::DestroyNetObjectByIndex(FInternalNetRefIndex InternalIndex,bool bKeepInScopeAndMarkForFlush=false)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490206)

<a id="sym-1490278"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveFromScope

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 217 · prototype

```
void UE::Net::Private::FNetRefHandleManager::RemoveFromScope(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490205)

Комментарий исходника

```
Mark object as no longer scopable, object will be removed from scope for all connections
```

<a id="sym-1490279"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsPendingDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 226 · function

```
TConstArrayView<FPendingDestroyInfo> UE::Net::Private::FNetRefHandleManager::GetObjectsPendingDestroy() const
```

Возвращает результат MakeArrayView с аргументами PendingDestroyInfos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает MakeArrayView(PendingDestroyInfos)
```

<a id="sym-1490280"></a>

## UE::Net::Private::FNetRefHandleManager::DestroyObjectsPendingDestroy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 227 · prototype

```
void UE::Net::Private::FNetRefHandleManager::DestroyObjectsPendingDestroy()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490207)

<a id="sym-1490281"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectDataNoCheck

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 229 · function

```
const FReplicatedObjectData & UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectDataNoCheck(FInternalNetRefIndex InternalIndex) const
```

Возвращает результат индексирования ReplicatedObjectData значением InternalIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReplicatedObjectData.

Границы Ctags · строки 229–229

```
229 Возвращает ReplicatedObjectData[InternalIndex]
```

<a id="sym-1490282"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectDataNoCheck

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 230 · function

```
FReplicatedObjectData & UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectDataNoCheck(FInternalNetRefIndex InternalIndex)
```

Возвращает результат индексирования ReplicatedObjectData значением InternalIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReplicatedObjectData.

Границы Ctags · строки 230–230

```
230 Возвращает ReplicatedObjectData[InternalIndex]
```

<a id="sym-1490283"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 232 · prototype

```
const FReplicatedObjectData & UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectData(FInternalNetRefIndex InternalIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1490284"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectStateBufferNoCheck

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 234 · function

```
const uint8 * UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectStateBufferNoCheck(FInternalNetRefIndex InternalObjectIndex) const
```

Возвращает результат индексирования ReplicatedObjectStateBuffers значением InternalObjectIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReplicatedObjectStateBuffers.

AST · строки 234–234

```
234 Возвращает ReplicatedObjectStateBuffers[InternalObjectIndex]
```

<a id="sym-1490285"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectStateBufferNoCheck

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 235 · function

```
uint8 * UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectStateBufferNoCheck(FInternalNetRefIndex InternalObjectIndex)
```

Возвращает результат индексирования ReplicatedObjectStateBuffers значением InternalObjectIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReplicatedObjectStateBuffers.

AST · строки 235–235

```
235 Возвращает ReplicatedObjectStateBuffers[InternalObjectIndex]
```

<a id="sym-1490286"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectStateBuffers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 236 · function

```
const TNetChunkedArray<uint8 * > & UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectStateBuffers() const
```

Границы Ctags · строки 236–236

```
236 Возвращает ReplicatedObjectStateBuffers
```

<a id="sym-1490287"></a>

## UE::Net::Private::FNetRefHandleManager::GetIrisAsyncLoadingPriority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 238 · prototype

```
EIrisAsyncLoadingPriority UE::Net::Private::FNetRefHandleManager::GetIrisAsyncLoadingPriority(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490392)

<a id="sym-1490288"></a>

## UE::Net::Private::FNetRefHandleManager::IsNetRefHandleAssigned

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 241 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::IsNetRefHandleAssigned(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490393)

Комментарий исходника

```
Returns true if the handle has been assigned an internal index and it's replicated object has been bound to local storage data.
```

<a id="sym-1490289"></a>

## UE::Net::Private::FNetRefHandleManager::IsLocal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 244 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::IsLocal(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490394)

Комментарий исходника

```
Returns true if the InternaIndex belongs to a replicated object owned by the local peer.
```

<a id="sym-1490290"></a>

## UE::Net::Private::FNetRefHandleManager::IsLocalNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 247 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::IsLocalNetRefHandle(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490395)

Комментарий исходника

```
Returns true if the handle belongs to a replicated object owned by the local peer.
```

<a id="sym-1490291"></a>

## UE::Net::Private::FNetRefHandleManager::IsRemoteNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 250 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::IsRemoteNetRefHandle(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490396)

Комментарий исходника

```
Returns true if the handle is for a remote replicated object.
```

<a id="sym-1490292"></a>

## UE::Net::Private::FNetRefHandleManager::IsRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 253 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::IsRootObject(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490397)

Комментарий исходника

```
Returns true if the handle is associated with a root object
```

<a id="sym-1490293"></a>

## UE::Net::Private::FNetRefHandleManager::GetCompleteNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 256 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetCompleteNetRefHandle(FNetRefHandle IncompleteHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490391)

Комментарий исходника

```
Extract a full handle from an incomplete one consisting of only an index.
```

<a id="sym-1490294"></a>

## UE::Net::Private::FNetRefHandleManager::GetNetRefHandleFromInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 259 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetNetRefHandleFromInternalIndex(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490390)

Комментарий исходника

```
Get Handle from internal index
```

<a id="sym-1490295"></a>

## UE::Net::Private::FNetRefHandleManager::GetInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 262 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetInternalIndex(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490388)

Комментарий исходника

```
Get internal index from handle
```

<a id="sym-1490296"></a>

## UE::Net::Private::FNetRefHandleManager::GetInternalIndexFromNetHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 265 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetInternalIndexFromNetHandle(FNetHandle Handle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490389)

Комментарий исходника

```
Get internal index from NetHandle
```

<a id="sym-1490297"></a>

## UE::Net::Private::FNetRefHandleManager::GetGlobalScopableInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 268 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetGlobalScopableInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами GlobalScopableInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает MakeNetBitArrayView(GlobalScopableInternalIndices)
```

<a id="sym-1490298"></a>

## UE::Net::Private::FNetRefHandleManager::GetCurrentFrameScopableInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 271 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetCurrentFrameScopableInternalIndices() const
```

AST · строки 271–271

```
271 Вызывает check(ScopeFrameData.bIsValid)
271 Возвращает MakeNetBitArrayView(ScopeFrameData.CurrentFrameScopableInternalIndices)
```

<a id="sym-1490299"></a>

## UE::Net::Private::FNetRefHandleManager::GetPrevFrameScopableInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 274 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetPrevFrameScopableInternalIndices() const
```

AST · строки 274–274

```
274 Вызывает check(ScopeFrameData.bIsValid)
274 Возвращает MakeNetBitArrayView(ScopeFrameData.PrevFrameScopableInternalIndices)
```

<a id="sym-1490300"></a>

## UE::Net::Private::FNetRefHandleManager::GetRelevantObjectsInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 277 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetRelevantObjectsInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами RelevantObjectsInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает MakeNetBitArrayView(RelevantObjectsInternalIndices)
```

<a id="sym-1490301"></a>

## UE::Net::Private::FNetRefHandleManager::GetPolledObjectsInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 280 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetPolledObjectsInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами PolledObjectsInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает MakeNetBitArrayView(PolledObjectsInternalIndices)
```

<a id="sym-1490302"></a>

## UE::Net::Private::FNetRefHandleManager::GetDirtyObjectsToQuantize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 283 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetDirtyObjectsToQuantize() const
```

Возвращает результат MakeNetBitArrayView с аргументами DirtyObjectsToQuantize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает MakeNetBitArrayView(DirtyObjectsToQuantize)
```

<a id="sym-1490303"></a>

## UE::Net::Private::FNetRefHandleManager::GetAssignedInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 286 · function

```
const FNetBitArray & UE::Net::Private::FNetRefHandleManager::GetAssignedInternalIndices() const
```

Границы Ctags · строки 286–286

```
286 Возвращает AssignedInternalIndices
```

<a id="sym-1490304"></a>

## UE::Net::Private::FNetRefHandleManager::GetAssignedInternalIndicesView

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 287 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetAssignedInternalIndicesView() const
```

Возвращает результат MakeNetBitArrayView с аргументами AssignedInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает MakeNetBitArrayView(AssignedInternalIndices)
```

<a id="sym-1490305"></a>

## UE::Net::Private::FNetRefHandleManager::GetSubObjectInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 290 · function

```
const FNetBitArray & UE::Net::Private::FNetRefHandleManager::GetSubObjectInternalIndices() const
```

Границы Ctags · строки 290–290

```
290 Возвращает SubObjectInternalIndices
```

<a id="sym-1490306"></a>

## UE::Net::Private::FNetRefHandleManager::GetSubObjectInternalIndicesView

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 291 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetSubObjectInternalIndicesView() const
```

Возвращает результат MakeNetBitArrayView с аргументами SubObjectInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает MakeNetBitArrayView(SubObjectInternalIndices)
```

<a id="sym-1490307"></a>

## UE::Net::Private::FNetRefHandleManager::AddSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 293 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::AddSubObject(FNetRefHandle ParentObjectHandle,FNetRefHandle SubObjectHandle,FNetRefHandle RelativeOtherSubObjectHandle,EAddSubObjectFlags Flags=EAddSubObjectFlags::None)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490208)

<a id="sym-1490308"></a>

## UE::Net::Private::FNetRefHandleManager::AddSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 294 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::AddSubObject(FNetRefHandle ParentObjectHandle,FNetRefHandle SubObjectHandle,EAddSubObjectFlags Flags=EAddSubObjectFlags::None)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490400)

<a id="sym-1490309"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 295 · prototype

```
void UE::Net::Private::FNetRefHandleManager::RemoveSubObject(FNetRefHandle SubObjectHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490211)

<a id="sym-1490310"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectOfAnyObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 297 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetRootObjectOfAnyObject(FNetRefHandle NetRefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490213)

<a id="sym-1490311"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectOfSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 298 · prototype

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetRootObjectOfSubObject(FNetRefHandle SubObjectHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490214)

<a id="sym-1490312"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfAnyObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 301 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfAnyObject(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490215)

Комментарий исходника

```
If InternalIndex is a root object or invalid it will be returned. If it's a subobject then its root object index will be returned.
```

<a id="sym-1490313"></a>

## UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 304 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetRootObjectInternalIndexOfSubObject(FInternalNetRefIndex SubObjectIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490216)

Комментарий исходника

```
If SubObjectIndex is valid and a subobject then its root object index is returned, otherwise InvalidInternalNetRefIndex is returned.
```

<a id="sym-1490314"></a>

## UE::Net::Private::FNetRefHandleManager::SetSubObjectNetCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 306 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::SetSubObjectNetCondition(FInternalNetRefIndex SubObjectInternalIndex,FLifeTimeConditionStorage SubObjectCondition,bool & bOutWasModified)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490212)

<a id="sym-1490315"></a>

## UE::Net::Private::FNetRefHandleManager::IsRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 308 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsRootObject(FInternalNetRefIndex InternalIndex) const
```

AST · строки 308–311

```
310 Возвращает SubObjectInternalIndices.IsBitSet(InternalIndex) == false
```

<a id="sym-1490316"></a>

## UE::Net::Private::FNetRefHandleManager::IsSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 313 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsSubObject(FInternalNetRefIndex InternalIndex) const
```

Возвращает результат SubObjectInternalIndices.GetBit с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает SubObjectInternalIndices.GetBit(InternalIndex)
```

<a id="sym-1490317"></a>

## UE::Net::Private::FNetRefHandleManager::GetDependentObjectInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 319 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetDependentObjectInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами DependentObjectInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает MakeNetBitArrayView(DependentObjectInternalIndices)
```

<a id="sym-1490318"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsWithDependentObjectsInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 320 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetObjectsWithDependentObjectsInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithDependentObjectsInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает MakeNetBitArrayView(ObjectsWithDependentObjectsInternalIndices)
```

<a id="sym-1490319"></a>

## UE::Net::Private::FNetRefHandleManager::AddDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 322 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::AddDependentObject(FNetRefHandle ParentHandle,FNetRefHandle DependentHandle,EDependentObjectSchedulingHint SchedulingHint)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490217)

<a id="sym-1490320"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 323 · prototype

```
void UE::Net::Private::FNetRefHandleManager::RemoveDependentObject(FNetRefHandle ParentHandle,FNetRefHandle DependentHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490229)

<a id="sym-1490321"></a>

## UE::Net::Private::FNetRefHandleManager::AddCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 326 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::AddCreationDependency(FNetRefHandle Parent,FNetRefHandle Child)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490220)

Комментарий исходника

```
Creation dependency API
```

<a id="sym-1490322"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 327 · prototype

```
void UE::Net::Private::FNetRefHandleManager::RemoveCreationDependency(FNetRefHandle Parent,FNetRefHandle Child)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490221)

<a id="sym-1490323"></a>

## UE::Net::Private::FNetRefHandleManager::InternalAddCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 330 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::InternalAddCreationDependency(FInternalNetRefIndex ParentIndex,FInternalNetRefIndex ChildIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490222)

<a id="sym-1490324"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveCreationDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 331 · prototype

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveCreationDependency(FInternalNetRefIndex ParentIndex,FInternalNetRefIndex ChildIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490223)

<a id="sym-1490325"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsWithCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 334 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetObjectsWithCreationDependents() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithCreationDependents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает MakeNetBitArrayView(ObjectsWithCreationDependents)
```

<a id="sym-1490326"></a>

## UE::Net::Private::FNetRefHandleManager::GetCreationDependents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 339 · prototype

```
TConstArrayView<FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetCreationDependents(FInternalNetRefIndex ParentInternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490224)

<a id="sym-1490327"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsWithCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 341 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetObjectsWithCreationDependencies() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithCreationDependencies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает MakeNetBitArrayView(ObjectsWithCreationDependencies)
```

<a id="sym-1490328"></a>

## UE::Net::Private::FNetRefHandleManager::GetCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 346 · prototype

```
TConstArrayView<FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetCreationDependencies(FInternalNetRefIndex ChildInternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490225)

<a id="sym-1490329"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsWithDirtyCreationDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 348 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetObjectsWithDirtyCreationDependencies() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithDirtyCreationDependencies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает MakeNetBitArrayView(ObjectsWithDirtyCreationDependencies)
```

<a id="sym-1490330"></a>

## UE::Net::Private::FNetRefHandleManager::RemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 355 · prototype

```
void UE::Net::Private::FNetRefHandleManager::RemoveDependentObject(FNetRefHandle DependentHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490219)

Комментарий исходника

```
Remove DependentHandles from all dependent object tracking
$TODO: This might need a pass ObjectReplicationBridge as well since most likely also must restore filter/polling logic
```

<a id="sym-1490331"></a>

## UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 357 · prototype

```
void UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates(FNetRefHandle Handle,bool bShouldPropagateChangedStates)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490233)

<a id="sym-1490332"></a>

## UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 358 · prototype

```
void UE::Net::Private::FNetRefHandleManager::SetShouldPropagateChangedStates(FInternalNetRefIndex ObjectInternalIndex,bool bShouldPropagateChangedStates)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490232)

<a id="sym-1490333"></a>

## UE::Net::Private::FNetRefHandleManager::SetIsDebugObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 360 · prototype

```
void UE::Net::Private::FNetRefHandleManager::SetIsDebugObject(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490231)

<a id="sym-1490334"></a>

## UE::Net::Private::FNetRefHandleManager::GetCurrentMaxInternalNetRefIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 363 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetCurrentMaxInternalNetRefIndex() const
```

AST · строки 363–363

```
363 Возвращает CurrentMaxInternalNetRefIndex
```

<a id="sym-1490335"></a>

## UE::Net::Private::FNetRefHandleManager::GetMaxActiveObjectCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 366 · function

```
uint32 UE::Net::Private::FNetRefHandleManager::GetMaxActiveObjectCount() const
```

AST · строки 366–366

```
366 Возвращает MaxActiveObjectCount
```

<a id="sym-1490336"></a>

## UE::Net::Private::FNetRefHandleManager::GetActiveObjectCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 369 · function

```
uint32 UE::Net::Private::FNetRefHandleManager::GetActiveObjectCount() const
```

AST · строки 369–369

```
369 Возвращает ActiveObjectCount
```

<a id="sym-1490337"></a>

## UE::Net::Private::FNetRefHandleManager::AddNetObjectRef

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 372 · function

```
void UE::Net::Private::FNetRefHandleManager::AddNetObjectRef(FInternalNetRefIndex InternalIndex)
```

AST · строки 372–372

```
372 Операция — ++ReplicatedObjectRefCount[InternalIndex]
```

<a id="sym-1490338"></a>

## UE::Net::Private::FNetRefHandleManager::ReleaseNetObjectRef

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 373 · function

```
void UE::Net::Private::FNetRefHandleManager::ReleaseNetObjectRef(FInternalNetRefIndex InternalIndex)
```

AST · строки 373–373

```
373 Вызывает check(ReplicatedObjectRefCount[InternalIndex] > 0)
373 Операция — --ReplicatedObjectRefCount[InternalIndex]
```

<a id="sym-1490339"></a>

## UE::Net::Private::FNetRefHandleManager::GetNetObjectRefCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 374 · function

```
uint16 UE::Net::Private::FNetRefHandleManager::GetNetObjectRefCount(FInternalNetRefIndex ObjectInternalIndex) const
```

Возвращает результат индексирования ReplicatedObjectRefCount значением ObjectInternalIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReplicatedObjectRefCount.

AST · строки 374–374

```
374 Возвращает ReplicatedObjectRefCount[ObjectInternalIndex]
```

<a id="sym-1490340"></a>

## UE::Net::Private::FNetRefHandleManager::GetDependentObjectInfos

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 377 · function

```
TArrayView<const FDependentObjectInfo> UE::Net::Private::FNetRefHandleManager::GetDependentObjectInfos(FInternalNetRefIndex ParentIndex) const
```

Возвращает результат SubObjects.GetDependentObjectInfoArray с аргументами ParentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает SubObjects.GetDependentObjectInfoArray(ParentIndex)
```

<a id="sym-1490341"></a>

## UE::Net::Private::FNetRefHandleManager::GetDependentObjectParents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 380 · prototype

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetDependentObjectParents(FInternalNetRefIndex DependentIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490404)

Комментарий исходника

```
Get all parents of the given DependentIndex
```

<a id="sym-1490342"></a>

## UE::Net::Private::FNetRefHandleManager::GetSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 383 · prototype

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetSubObjects(FInternalNetRefIndex OwnerIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490401)

Комментарий исходника

```
Get all subobjects for the given OwnerIndex, Note: only valid for the root
```

<a id="sym-1490343"></a>

## UE::Net::Private::FNetRefHandleManager::GetChildSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 386 · prototype

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetChildSubObjects(FInternalNetRefIndex ParentObjectIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490403)

Комментарий исходника

```
Get child subobjects for a object, used when we do hierarchical operations such as conditional serialization
```

<a id="sym-1490344"></a>

## UE::Net::Private::FNetRefHandleManager::GetChildSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 389 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::GetChildSubObjects(FInternalNetRefIndex OwnerIndex,FChildSubObjectsInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490402)

Комментарий исходника

```
Get child subobjects and conditionals array if one exists, if there are no child subobjects the method returns false
```

<a id="sym-1490345"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedHandles

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 392 · function

```
const FRefHandleMap & UE::Net::Private::FNetRefHandleManager::GetReplicatedHandles() const
```

Границы Ctags · строки 392–392

```
392 Возвращает RefHandleToInternalIndex
```

<a id="sym-1490346"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectInstance

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 395 · function

```
UObject * UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectInstance(FInternalNetRefIndex ObjectIndex) const
```

Возвращает результат индексирования ReplicatedInstances значением ObjectIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReplicatedInstances.

AST · строки 395–395

```
395 Возвращает ReplicatedInstances[ObjectIndex]
```

<a id="sym-1490347"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedInstances

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 398 · function

```
const TNetChunkedArray<TObjectPtr<UObject>> & UE::Net::Private::FNetRefHandleManager::GetReplicatedInstances() const
```

Границы Ctags · строки 398–398

```
398 Возвращает ReplicatedInstances
```

<a id="sym-1490348"></a>

## UE::Net::Private::FNetRefHandleManager::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 400 · prototype

```
void UE::Net::Private::FNetRefHandleManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490235)

<a id="sym-1490349"></a>

## UE::Net::Private::FNetRefHandleManager::IsDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 403 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::IsDestructionInfo(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490398)

Комментарий исходника

```
IsDestructionInfo will return true if it's a destruction info for a destroyed startup object.
```

<a id="sym-1490350"></a>

## UE::Net::Private::FNetRefHandleManager::IsDestroyedStartupObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 406 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsDestroyedStartupObject(FInternalNetRefIndex InternalIndex) const
```

Возвращает результат DestroyedStartupObjectInternalIndices.GetBit с аргументами InternalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает DestroyedStartupObjectInternalIndices.GetBit(InternalIndex)
```

<a id="sym-1490351"></a>

## UE::Net::Private::FNetRefHandleManager::GetOriginalDestroyedStartupObjectIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 409 · prototype

```
uint32 UE::Net::Private::FNetRefHandleManager::GetOriginalDestroyedStartupObjectIndex(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490399)

Комментарий исходника

```
Will return the destruction info object index if passing a destroyed startup object index and vice versa.
```

<a id="sym-1490352"></a>

## UE::Net::Private::FNetRefHandleManager::GetDestroyedStartupObjectInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 411 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetDestroyedStartupObjectInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами DestroyedStartupObjectInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–411

```
411 Возвращает MakeNetBitArrayView(DestroyedStartupObjectInternalIndices)
```

<a id="sym-1490353"></a>

## UE::Net::Private::FNetRefHandleManager::GetWantToBeDormantInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 414 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetWantToBeDormantInternalIndices() const
```

Возвращает результат MakeNetBitArrayView с аргументами WantToBeDormantInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–414

```
414 Возвращает MakeNetBitArrayView(WantToBeDormantInternalIndices)
```

<a id="sym-1490354"></a>

## UE::Net::Private::FNetRefHandleManager::GetWantToBeDormantInternalIndices

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 415 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetWantToBeDormantInternalIndices()
```

Возвращает результат MakeNetBitArrayView с аргументами WantToBeDormantInternalIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–415

```
415 Возвращает MakeNetBitArrayView(WantToBeDormantInternalIndices)
```

<a id="sym-1490355"></a>

## UE::Net::Private::FNetRefHandleManager::GetDormantObjectsPendingFlushNet

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 418 · function

```
const FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetDormantObjectsPendingFlushNet() const
```

Возвращает результат MakeNetBitArrayView с аргументами DormantObjectsPendingFlushNet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–418

```
418 Возвращает MakeNetBitArrayView(DormantObjectsPendingFlushNet)
```

<a id="sym-1490356"></a>

## UE::Net::Private::FNetRefHandleManager::GetDormantObjectsPendingFlushNet

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 419 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetDormantObjectsPendingFlushNet()
```

Возвращает результат MakeNetBitArrayView с аргументами DormantObjectsPendingFlushNet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–419

```
419 Возвращает MakeNetBitArrayView(DormantObjectsPendingFlushNet)
```

<a id="sym-1490357"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsWithPreUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 422 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetObjectsWithPreUpdate() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithPreUpdate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает MakeNetBitArrayView(ObjectsWithPreUpdate)
```

<a id="sym-1490358"></a>

## UE::Net::Private::FNetRefHandleManager::GetObjectsWithFullPushBasedDirtiness

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 425 · function

```
FNetBitArrayView UE::Net::Private::FNetRefHandleManager::GetObjectsWithFullPushBasedDirtiness() const
```

Возвращает результат MakeNetBitArrayView с аргументами ObjectsWithFullPushBasedDirtiness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает MakeNetBitArrayView(ObjectsWithFullPushBasedDirtiness)
```

<a id="sym-1490359"></a>

## UE::Net::Private::FNetRefHandleManager::PrintObjectFromIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 430 · prototype

```
FString UE::Net::Private::FNetRefHandleManager::PrintObjectFromIndex(FInternalNetRefIndex ObjectIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490245)

Комментарий исходника

```
Return a string to identify the object linked to an index in logs
```

<a id="sym-1490360"></a>

## UE::Net::Private::FNetRefHandleManager::PrintObjectFromNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 431 · prototype

```
FString UE::Net::Private::FNetRefHandleManager::PrintObjectFromNetRefHandle(FNetRefHandle ObjectHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490246)

Комментарий исходника

```
Return a string to identify the object linked to an index in logs
```

<a id="sym-1490361"></a>

## UE::Net::Private::FNetRefHandleManager::GetOnNetChunkedArrayIncreaseDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 437 · function

```
FOnNetChunkedArrayIncrease::RegistrationType & UE::Net::Private::FNetRefHandleManager::GetOnNetChunkedArrayIncreaseDelegate() const
```

Границы Ctags · строки 437–437

```
437 Возвращает OnNetChunkedArrayIncrease
```

<a id="sym-1490362"></a>

## UE::Net::Private::FNetRefHandleManager::GetHighestNetChunkedArrayInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 440 · function

```
uint32 UE::Net::Private::FNetRefHandleManager::GetHighestNetChunkedArrayInternalIndex() const
```

AST · строки 440–440

```
440 Возвращает HighestNetChunkedArrayInternalIndex
```

<a id="sym-1490363"></a>

## UE::Net::Private::FNetRefHandleManager::GetOnMaxInternalNetRefIndexIncreasedDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 444 · function

```
FOnMaxInternalNetRefIndexIncreased::RegistrationType & UE::Net::Private::FNetRefHandleManager::GetOnMaxInternalNetRefIndexIncreasedDelegate() const
```

Границы Ctags · строки 444–444

```
444 Возвращает OnMaxInternalNetRefIndexIncreased
```

<a id="sym-1490364"></a>

## UE::Net::Private::FNetRefHandleManager::GetOnInternalNetRefIndicesFreedDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 448 · function

```
FOnInternalNetRefIndicesFreed::RegistrationType & UE::Net::Private::FNetRefHandleManager::GetOnInternalNetRefIndicesFreedDelegate() const
```

Границы Ctags · строки 448–448

```
448 Возвращает OnInternalNetRefIndicesFreed
```

<a id="sym-1490365"></a>

## UE::Net::Private::FNetRefHandleManager::StoreCachedCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 451 · prototype

```
void UE::Net::Private::FNetRefHandleManager::StoreCachedCreationInfo(FInternalNetRefIndex,TUniquePtr<FNetObjectCreationHeader> && Header)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490236)

Комментарий исходника

```
Store cached creation info allowing us to send data for objects for which we no longer has an instance
```

<a id="sym-1490366"></a>

## UE::Net::Private::FNetRefHandleManager::GetCachedCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 454 · prototype

```
const FNetObjectCreationHeader * UE::Net::Private::FNetRefHandleManager::GetCachedCreationInfo(FInternalNetRefIndex InternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490238)

Комментарий исходника

```
Get cached creation header
```

<a id="sym-1490367"></a>

## UE::Net::Private::FNetRefHandleManager::ClearCachedCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 457 · prototype

```
void UE::Net::Private::FNetRefHandleManager::ClearCachedCreationInfo(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490237)

Комментарий исходника

```
Clear cached creation info
```

<a id="sym-1490368"></a>

## UE::Net::Private::FNetRefHandleManager::GetInternalIndicesReplicatingNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 460 · prototype

```
TConstArrayView<FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetInternalIndicesReplicatingNetRefHandle(FNetRefHandle NetRefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490239)

Комментарий исходника

```
Get internal indices if more than one internal indices are replicating the same NetRefHandle during flush.
```

<a id="sym-1490369"></a>

## UE::Net::Private::FNetRefHandleManager::ForAllDependentObjectsRecursive

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 466 · function

```
void UE::Net::Private::FNetRefHandleManager::ForAllDependentObjectsRecursive(FInternalNetRefIndex ObjectIndex,T && Functor) const
```

AST · строки 466–477

```
468 Если (ObjectsWithDependentObjectsInternalIndices.GetBit(ObjectIndex))
470   Перебор — for (const FDependentObjectInfo& DependentObjectInfo : GetDependentObjectInfos(ObjectIndex))
472     Вызывает Functor(DependentObjectInfo.NetRefIndex)
473     Вызывает ForAllDependentObjectsRecursive(DependentObjectInfo.NetRefIndex, Functor)
475   Завершает вызов без значения
```

<a id="sym-1490370"></a>

## UE::Net::Private::FNetRefHandleManager::InitNetBitArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 486 · prototype

```
void UE::Net::Private::FNetRefHandleManager::InitNetBitArray(FNetBitArray * NetBitArray)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490187)

<a id="sym-1490371"></a>

## UE::Net::Private::FNetRefHandleManager::InternalCreateNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 488 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::InternalCreateNetObject(const FNetRefHandle NetRefHandle,const FNetHandle GlobalHandle,const FCreateNetObjectParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490193)

<a id="sym-1490372"></a>

## UE::Net::Private::FNetRefHandleManager::InternalDestroyNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 490 · prototype

```
void UE::Net::Private::FNetRefHandleManager::InternalDestroyNetObject(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490202)

<a id="sym-1490373"></a>

## UE::Net::Private::FNetRefHandleManager::ClearStateForFreedInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 493 · prototype

```
void UE::Net::Private::FNetRefHandleManager::ClearStateForFreedInternalIndex(FInternalNetRefIndex FreedInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490203)

Комментарий исходника

```
Clear the status of all internal bit arrays when an internal index is put back in the free list
```

<a id="sym-1490374"></a>

## UE::Net::Private::FNetRefHandleManager::GetNextNetRefHandleSerial

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 495 · prototype

```
uint64 UE::Net::Private::FNetRefHandleManager::GetNextNetRefHandleSerial(uint64 HandleIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490191)

<a id="sym-1490375"></a>

## UE::Net::Private::FNetRefHandleManager::GetNextFreeInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 498 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetNextFreeInternalIndex() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490192)

Комментарий исходника

```
Get the next free internal index, returns InvalidInternalNetRefIndex if a free one cannot be found
```

<a id="sym-1490376"></a>

## UE::Net::Private::FNetRefHandleManager::InternalAddSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 500 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::InternalAddSubObject(FInternalNetRefIndex RootObjectInternalIndex,FInternalNetRefIndex ParentSubObjectInternalIndex,FInternalNetRefIndex SubObjectInternalIndex,FInternalNetRefIndex RelativeOtherSubObjectInternalIndex,EAddSubObjectFlags Flags)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490209)

<a id="sym-1490377"></a>

## UE::Net::Private::FNetRefHandleManager::SetIsSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 502 · function

```
void UE::Net::Private::FNetRefHandleManager::SetIsSubObject(FInternalNetRefIndex InternalIndex,bool IsSubObject)
```

Передаёт управление SubObjectInternalIndices.SetBitValue с аргументами InternalIndex, IsSubObject. Сам вызов записан как отдельная инструкция.

AST · строки 502–502

```
502 Вызывает SubObjectInternalIndices.SetBitValue(InternalIndex, IsSubObject)
```

<a id="sym-1490378"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 503 · prototype

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveSubObject(FInternalNetRefIndex RootObjectInternalIndex,FInternalNetRefIndex SubObjectInternalIndex,bool bRemoveFromSubObjectArray=true)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490210)

<a id="sym-1490379"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 505 · prototype

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveDependentObject(FInternalNetRefIndex ParentInternalIndex,FInternalNetRefIndex DependentInternalIndex,ERemoveDependentObjectFlags Flags=ERemoveDependentObjectFlags::All)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490226)

<a id="sym-1490380"></a>

## UE::Net::Private::FNetRefHandleManager::InternalRemoveAllDependencies

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 506 · prototype

```
void UE::Net::Private::FNetRefHandleManager::InternalRemoveAllDependencies(FInternalNetRefIndex DependentInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490228)

<a id="sym-1490381"></a>

## UE::Net::Private::FNetRefHandleManager::AddingDependencyWouldCreateCircularDependency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 507 · prototype

```
bool UE::Net::Private::FNetRefHandleManager::AddingDependencyWouldCreateCircularDependency(FInternalNetRefIndex ParentInternalIndex,FInternalNetRefIndex DependentInternalIndex) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490230)

<a id="sym-1490382"></a>

## UE::Net::Private::FNetRefHandleManager::GrowNetObjectLists

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 513 · prototype

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GrowNetObjectLists()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490188)

Комментарий исходника

```
Grow the NetObjectLists to fit more internal indexes.
Returns the newest available index if the increase worked or InvalidInternalNetRefIndex if we hit the maximum.
```

<a id="sym-1490383"></a>

## UE::Net::Private::FNetRefHandleManager::GrowNetChunkedArrayBuffers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 516 · prototype

```
void UE::Net::Private::FNetRefHandleManager::GrowNetChunkedArrayBuffers(FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490190)

Комментарий исходника

```
Grow memory buffers when we use an index higher than the previous maximum.
```

<a id="sym-1490384"></a>

## UE::Net::Private::FNetRefHandleManager::MaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 519 · prototype

```
void UE::Net::Private::FNetRefHandleManager::MaxInternalNetRefIndexIncreased(uint32 NewBitCount)
```

Комментарий исходника

```
Deal with the increase to the max index and tell other systems about it
```

<a id="sym-1490385"></a>

## UE::Net::Private::FNetRefHandleManager::AllocateStateBuffer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 521 · prototype

```
uint8 * UE::Net::Private::FNetRefHandleManager::AllocateStateBuffer(EStateBufferType BufferType,const FReplicationProtocol * Protocol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1490386"></a>

## UE::Net::Private::FNetRefHandleManager::FScopeFrameData::FScopeFrameData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 547 · function

```
UE::Net::Private::FNetRefHandleManager::FScopeFrameData::FScopeFrameData()
```

AST · строки 547–547

```
547 Инициализирует — : bIsValid(false)
547 Пустое тело функции.
```

<a id="sym-1490387"></a>

## UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 665 · function

```
const FNetRefHandleManager::FReplicatedObjectData & UE::Net::Private::FNetRefHandleManager::GetReplicatedObjectData(FInternalNetRefIndex InternalIndex) const
```

Границы Ctags · строки 665–669

```
667 Вызывает check(AssignedInternalIndices.GetBit(InternalIndex))
668 Возвращает GetReplicatedObjectDataNoCheck(InternalIndex)
```

<a id="sym-1490388"></a>

## UE::Net::Private::FNetRefHandleManager::GetInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 671 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetInternalIndex(FNetRefHandle Handle) const
```

AST · строки 671–675

```
673 Объявляет — const FInternalNetRefIndex* InternalIndex = RefHandleToInternalIndex.Find(Handle);
674 Возвращает InternalIndex ? *InternalIndex : InvalidInternalNetRefIndex
```

<a id="sym-1490389"></a>

## UE::Net::Private::FNetRefHandleManager::GetInternalIndexFromNetHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 677 · function

```
FInternalNetRefIndex UE::Net::Private::FNetRefHandleManager::GetInternalIndexFromNetHandle(FNetHandle Handle) const
```

AST · строки 677–681

```
679 Объявляет — const FInternalNetRefIndex* InternalIndex = NetHandleToInternalIndex.Find(Handle);
680 Возвращает InternalIndex ? *InternalIndex : InvalidInternalNetRefIndex
```

<a id="sym-1490390"></a>

## UE::Net::Private::FNetRefHandleManager::GetNetRefHandleFromInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 683 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetNetRefHandleFromInternalIndex(FInternalNetRefIndex InternalIndex) const
```

AST · строки 683–687

```
685 Вызывает check(AssignedInternalIndices.GetBit(InternalIndex))
686 Возвращает GetReplicatedObjectDataNoCheck(InternalIndex).RefHandle
```

<a id="sym-1490391"></a>

## UE::Net::Private::FNetRefHandleManager::GetCompleteNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 689 · function

```
FNetRefHandle UE::Net::Private::FNetRefHandleManager::GetCompleteNetRefHandle(FNetRefHandle IncompleteHandle) const
```

AST · строки 689–699

```
691 Если (const FInternalNetRefIndex* InternalIndex = RefHandleToInternalIndex.Find(IncompleteHandle))
693   Возвращает GetReplicatedObjectDataNoCheck(*InternalIndex).RefHandle
695 Иначе
697   Возвращает FNetRefHandle::GetInvalid()
```

<a id="sym-1490392"></a>

## UE::Net::Private::FNetRefHandleManager::GetIrisAsyncLoadingPriority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 701 · function

```
EIrisAsyncLoadingPriority UE::Net::Private::FNetRefHandleManager::GetIrisAsyncLoadingPriority(FInternalNetRefIndex InternalIndex) const
```

AST · строки 701–712

```
703 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = GetReplicatedObjectDataNoCheck(InternalIndex);
706 Если (ObjectData.SubObjectRootIndex != InvalidInternalNetRefIndex)
708   Возвращает GetReplicatedObjectDataNoCheck(ObjectData.SubObjectRootIndex).IrisAsyncLoadingPriority
711 Возвращает ObjectData.IrisAsyncLoadingPriority
```

<a id="sym-1490393"></a>

## UE::Net::Private::FNetRefHandleManager::IsNetRefHandleAssigned

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 714 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsNetRefHandleAssigned(FNetRefHandle Handle) const
```

Возвращает результат RefHandleToInternalIndex.Contains с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–717

```
716 Возвращает RefHandleToInternalIndex.Contains(Handle)
```

<a id="sym-1490394"></a>

## UE::Net::Private::FNetRefHandleManager::IsLocal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 719 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsLocal(FInternalNetRefIndex InternalIndex) const
```

AST · строки 719–722

```
721 Возвращает GetReplicatedObjectDataNoCheck(InternalIndex).bIsLocal
```

<a id="sym-1490395"></a>

## UE::Net::Private::FNetRefHandleManager::IsLocalNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 724 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsLocalNetRefHandle(FNetRefHandle Handle) const
```

AST · строки 724–727

```
726 Возвращает IsLocal(GetInternalIndex(Handle))
```

<a id="sym-1490396"></a>

## UE::Net::Private::FNetRefHandleManager::IsRemoteNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 729 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsRemoteNetRefHandle(FNetRefHandle Handle) const
```

AST · строки 729–737

```
731 Если (const uint32 InternalIndex = GetInternalIndex(Handle))
733   Возвращает !IsLocal(InternalIndex)
736 Возвращает false
```

<a id="sym-1490397"></a>

## UE::Net::Private::FNetRefHandleManager::IsRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 739 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsRootObject(FNetRefHandle Handle) const
```

AST · строки 739–743

```
741 Объявляет — const uint32 InternalIndex = GetInternalIndex(Handle);
742 Возвращает (InternalIndex != InvalidInternalNetRefIndex) ? IsRootObject(InternalIndex) : false
```

<a id="sym-1490398"></a>

## UE::Net::Private::FNetRefHandleManager::IsDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 745 · function

```
bool UE::Net::Private::FNetRefHandleManager::IsDestructionInfo(FInternalNetRefIndex InternalIndex) const
```

AST · строки 745–748

```
747 Возвращает GetReplicatedObjectDataNoCheck(InternalIndex).bIsDestructionInfo
```

<a id="sym-1490399"></a>

## UE::Net::Private::FNetRefHandleManager::GetOriginalDestroyedStartupObjectIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 750 · function

```
uint32 UE::Net::Private::FNetRefHandleManager::GetOriginalDestroyedStartupObjectIndex(FInternalNetRefIndex InternalIndex) const
```

AST · строки 750–754

```
752 Объявляет — const uint32* FoundOriginalInternalIndex = DestroyedStartupObject.Find(InternalIndex);
753 Возвращает FoundOriginalInternalIndex ? *FoundOriginalInternalIndex : 0U
```

<a id="sym-1490400"></a>

## UE::Net::Private::FNetRefHandleManager::AddSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 756 · function

```
bool UE::Net::Private::FNetRefHandleManager::AddSubObject(FNetRefHandle RootObjectHandle,FNetRefHandle SubObjectHandle,EAddSubObjectFlags Flags)
```

AST · строки 756–759

```
758 Возвращает AddSubObject(RootObjectHandle, SubObjectHandle, FNetRefHandle::GetInvalid(), Flags)
```

<a id="sym-1490401"></a>

## UE::Net::Private::FNetRefHandleManager::GetSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 761 · function

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetSubObjects(FInternalNetRefIndex OwnerIndex) const
```

AST · строки 761–764

```
763 Возвращает SubObjects.GetInternalIndexArray<FNetDependencyData::EArrayType::SubObjects>(OwnerIndex)
```

<a id="sym-1490402"></a>

## UE::Net::Private::FNetRefHandleManager::GetChildSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 766 · function

```
bool UE::Net::Private::FNetRefHandleManager::GetChildSubObjects(FInternalNetRefIndex OwnerIndex,FChildSubObjectsInfo & OutInfo) const
```

AST · строки 766–775

```
768 Если (!SubObjects.GetChildSubObjects(OwnerIndex, OutInfo) || OutInfo.NumSubObjects == 0U)
770   Возвращает false
773 Записывает в OutInfo.bReplicateChildSubObjectsAfterParent значение GetReplicatedObjectDataNoCheck(OwnerIndex).bReplicateChildSubObjectsAfterParent
774 Возвращает true
```

<a id="sym-1490403"></a>

## UE::Net::Private::FNetRefHandleManager::GetChildSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 777 · function

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetChildSubObjects(FInternalNetRefIndex OwnerIndex) const
```

AST · строки 777–780

```
779 Возвращает SubObjects.GetInternalIndexArray<FNetDependencyData::EArrayType::ChildSubObjects>(OwnerIndex)
```

<a id="sym-1490404"></a>

## UE::Net::Private::FNetRefHandleManager::GetDependentObjectParents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManager.h, строка 782 · function

```
TArrayView<const FInternalNetRefIndex> UE::Net::Private::FNetRefHandleManager::GetDependentObjectParents(FInternalNetRefIndex DependentIndex) const
```

AST · строки 782–785

```
784 Возвращает SubObjects.GetInternalIndexArray<FNetDependencyData::EArrayType::DependentParentObjects>(DependentIndex)
```

<a id="sym-1490405"></a>

## UE::Net::Private::LexToString

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManagerTypes.h, строка 41 · prototype

```
const TCHAR * UE::Net::Private::LexToString(EInternalDetachReason DetachReason)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490181)

<a id="sym-1490406"></a>

## UE::Net::Private::GetDetachReasonBitsNeeded

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetRefHandleManagerTypes.h, строка 43 · function

```
uint32 UE::Net::Private::GetDetachReasonBitsNeeded()
```

AST · строки 43–46

```
45 Возвращает UE::Net::GetBitsNeeded(static_cast<uint32>(EInternalDetachReason::Max) - 1U)
```

<a id="sym-1490407"></a>

## UNetTokenDataStream::UNetTokenDataStream

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 45 · function

```
UNetTokenDataStream::UNetTokenDataStream()
```

AST · строки 45–52

```
46 Инициализирует — : NetTokenStore(nullptr) , RemoteNetTokenStoreState(nullptr) , NetExports(nullptr) , ReplicationSystemId(UE::Net::InvalidReplicationSystemId) , ConnectionId(~0U)
51 Пустое тело функции.
```

<a id="sym-1490408"></a>

## UNetTokenDataStream::~UNetTokenDataStream

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 54 · function

```
UNetTokenDataStream::~UNetTokenDataStream()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1490409"></a>

## UNetTokenDataStream::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 58 · function

```
void UNetTokenDataStream::Init(const UDataStream::FInitParameters & Params)
```

AST · строки 58–81

```
60 Вызывает Super::Init(Params)
62 Объявляет — using namespace UE::Net;
64 Записывает в ReplicationSystemId значение Params.ReplicationSystemId
65 Записывает в ConnectionId значение Params.ConnectionId
67 Объявляет — UReplicationSystem* ReplicationSystem = UE::Net::GetReplicationSystem(ReplicationSystemId);
68 Записывает в NetTokenStore значение ReplicationSystem->GetNetTokenStore()
69 Записывает в RemoteNetTokenStoreState значение NetTokenStore->GetRemoteNetTokenStoreState(Params.ConnectionId)
70 Записывает в NetExports значение Params.NetExports
73 Если (Private::bIrisPreExportExistingNetTokensOnConnect)
75   Объявляет — TArray<FNetToken> Tokens(NetTokenStore->GetAllNetTokens());
76   Перебор — for (const FNetToken& Token : Tokens)
78     Вызывает NetTokensPendingExport.Add(Token)
```

<a id="sym-1490410"></a>

## UNetTokenDataStream::AddNetTokenForExplicitExport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 83 · function

```
void UNetTokenDataStream::AddNetTokenForExplicitExport(UE::Net::FNetToken NetToken)
```

Передаёт управление NetTokensPendingExport.Add с аргументами NetToken. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает NetTokensPendingExport.Add(NetToken)
```

<a id="sym-1490411"></a>

## UNetTokenDataStream::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 88 · function

```
UDataStream::EWriteResult UNetTokenDataStream::BeginWrite(const FBeginWriteParameters & Params)
```

AST · строки 88–96

```
90 Если (!ensure(NetTokenStore) || NetTokensPendingExport.Num() == 0)
92   Возвращает EWriteResult::NoData
95 Возвращает EWriteResult::HasMoreData
```

<a id="sym-1490412"></a>

## UNetTokenDataStream::WriteData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 98 · function

```
UDataStream::EWriteResult UNetTokenDataStream::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

AST · строки 98–192

```
100 Объявляет — using namespace UE::Net;
101 Объявляет — using namespace UE::Net::Private;
103 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
105 Если (!ensure(NetTokenStore) || NetTokensPendingExport.Num() == 0 || Writer->GetBitsLeft() < 1U)
108   Если (NetTokenExports.Num() == 0)
110     Вызывает NetTokenExports.Trim()
111     Вызывает NetTokensPendingExport.Trim()
114   Возвращает EWriteResult::NoData
117 Объявляет — const FStringTokenStore* StringTokenStore = NetTokenStore->GetDataStore<const FStringTokenStore>();
118 Объявляет — FNetExportContext* ExportContext = Context.GetExportContext();
121 Объявляет — uint32 WrittenCount = 0;
123 Вызывает UE_NET_TRACE_SCOPE(NetTokenDataStream, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
126 Объявляет — FNetBitStreamWriter SubStream = Writer->CreateSubstream(Writer->GetBitsLeft() - 1U);
127 Объявляет — FNetSerializationContext SubContext = Context.MakeSubContext(&SubStream);
129 Объявляет — const bool bIsNetTokenAuthority = NetTokenStore->IsAuthority();
130 Цикл с условием — while (NetTokensPendingExport.Num())
132   Объявляет — FNetBitStreamRollbackScope SequenceRollback(SubStream);
133   Объявляет — FNetExportRollbackScope ExportsRollbackScope(SubContext);
136   Объявляет — const FNetToken& Token = NetTokensPendingExport.GetAtIndexNoCheck(0);
139   Если (!(Token.IsAssignedByAuthority() && !bIsNetTokenAuthority) && !ExportContext->IsExported(Token))
141     Вызывает UE_NET_TRACE_NAMED_SCOPE(ExportScope, NetTokenExport, SubStream, SubContext.GetTraceCollector(), ENetTraceVerbosity::Verbose)
143     Вызывает SubStream.WriteBool(true)
144     Вызывает NetTokenStore->WriteNetToken(SubContext, Token)
145     Вызывает NetTokenStore->WriteTokenData(SubContext, Token)
147     Если (SubStream.IsOverflown())
149       Выходит из ближайшего цикла или switch — break;
151     Иначе
153       Вызывает UE_NET_TRACE_SET_SCOPE_NAME(ExportScope, StringTokenStore->ResolveToken(Token))
156       Вызывает ExportContext->AddExported(Token)
159       Вызывает NetTokenExports.Add(Token)
160       Операция — ++WrittenCount
164   Вызывает NetTokensPendingExport.PopFrontNoCheck()
168 Если (WrittenCount)
170   Вызывает Writer->CommitSubstream(SubStream)
171   Вызывает Writer->WriteBool(false)
174   Объявляет — UPTRINT& OutRecordCount = *reinterpret_cast<UPTRINT*>(&OutRecord);
175   Записывает в OutRecordCount значение WrittenCount
177   Объявляет — const bool bHasMoreDataToSend = NetTokensPendingExport.Num() > 0;
178   Возвращает bHasMoreDataToSend ? EWriteResult::HasMoreData : EWriteResult::Ok
180 Иначе
182   Вызывает Writer->DiscardSubstream(SubStream)
184   Объявляет — const bool bHasMoreDataToSend = NetTokensPendingExport.Num() > 0;
189   Вызывает ensureAlways(!bHasMoreDataToSend)
190   Возвращает EWriteResult::NoData
```

<a id="sym-1490413"></a>

## UNetTokenDataStream::ReadData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 194 · function

```
void UNetTokenDataStream::ReadData(UE::Net::FNetSerializationContext & Context)
```

AST · строки 194–217

```
196 Объявляет — using namespace UE::Net;
198 Если (!ensure(NetTokenStore))
200   Завершает вызов без значения
203 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
205 Вызывает UE_NET_TRACE_SCOPE(NetTokenDataStream, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
207 Цикл с условием — while (Reader->ReadBool())
209   Если (Reader->IsOverflown())
211     Выходит из ближайшего цикла или switch — break;
214   Объявляет — FNetToken Token = NetTokenStore->ReadNetToken(Context);
215   Вызывает NetTokenStore->ReadTokenData(Context, Token, *RemoteNetTokenStoreState)
```

<a id="sym-1490414"></a>

## UNetTokenDataStream::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 219 · function

```
void UNetTokenDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

AST · строки 219–243

```
222 Объявляет — UPTRINT RecordCount = reinterpret_cast<UPTRINT>(Record);
225 Если (Status == UE::Net::EPacketDeliveryStatus::Lost)
227   Цикл с условием — while (RecordCount)
230     Вызывает NetTokensPendingExport.AddFront(NetTokenExports.GetAtIndexNoCheck(0))
231     Вызывает NetTokenExports.PopFrontNoCheck()
232     Операция — --RecordCount
235 Иначе
237   Цикл с условием — while (RecordCount)
239     Вызывает NetTokenExports.PopFrontNoCheck()
240     Операция — --RecordCount
```

<a id="sym-1490415"></a>

## UNetTokenDataStream::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.cpp, строка 245 · function

```
bool UNetTokenDataStream::HasAcknowledgedAllReliableData() const
```

AST · строки 245–248

```
247 Возвращает NetTokensPendingExport.Num() == 0 && NetTokenExports.Num() == 0
```

<a id="sym-1490416"></a>

## UNetTokenDataStream::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 31 · function

```
const UE::Net::FNetTokenStoreState * UNetTokenDataStream::GetRemoteNetTokenStoreState() const
```

AST · строки 31–31

```
31 Возвращает RemoteNetTokenStoreState
```

<a id="sym-1490417"></a>

## UNetTokenDataStream::AddNetTokenForExplicitExport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 32 · prototype

```
void UNetTokenDataStream::AddNetTokenForExplicitExport(UE::Net::FNetToken NetToken)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490410)

<a id="sym-1490418"></a>

## UNetTokenDataStream::UNetTokenDataStream

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 35 · prototype

```
UNetTokenDataStream::UNetTokenDataStream()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490407)

<a id="sym-1490419"></a>

## UNetTokenDataStream::~UNetTokenDataStream

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 36 · prototype

```
UNetTokenDataStream::~UNetTokenDataStream()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490408)

<a id="sym-1490420"></a>

## UNetTokenDataStream::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 39 · prototype

```
void UNetTokenDataStream::Init(const UDataStream::FInitParameters & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490409)

Комментарий исходника

```
UDataStream interface
```

<a id="sym-1490421"></a>

## UNetTokenDataStream::BeginWrite

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 40 · prototype

```
EWriteResult UNetTokenDataStream::BeginWrite(const FBeginWriteParameters & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490411)

<a id="sym-1490422"></a>

## UNetTokenDataStream::WriteData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 41 · prototype

```
EWriteResult UNetTokenDataStream::WriteData(UE::Net::FNetSerializationContext & Context,FDataStreamRecord const * & OutRecord)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490412)

<a id="sym-1490423"></a>

## UNetTokenDataStream::ReadData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 42 · prototype

```
void UNetTokenDataStream::ReadData(UE::Net::FNetSerializationContext & Context)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490413)

<a id="sym-1490424"></a>

## UNetTokenDataStream::ProcessPacketDeliveryStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 43 · prototype

```
void UNetTokenDataStream::ProcessPacketDeliveryStatus(UE::Net::EPacketDeliveryStatus Status,FDataStreamRecord const * Record)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490414)

<a id="sym-1490425"></a>

## UNetTokenDataStream::HasAcknowledgedAllReliableData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenDataStream.h, строка 44 · prototype

```
bool UNetTokenDataStream::HasAcknowledgedAllReliableData() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490415)

<a id="sym-1490426"></a>

## UE::Net::FNetTokenStoreState::FNetTokenStoreState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 27 · function

```
UE::Net::FNetTokenStoreState::FNetTokenStoreState()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Reset()
```

<a id="sym-1490427"></a>

## UE::Net::FNetTokenStoreState::ReserveTokenCount

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 33 · function

```
bool UE::Net::FNetTokenStoreState::ReserveTokenCount(uint32 TypeIndex,uint32 NewCount)
```

AST · строки 33–44

```
35 Если ((TypeIndex >= FNetToken::MaxTypeIdCount) || (NewCount >= FNetToken::MaxNetTokenCount))
37   Возвращает false
40 Объявляет — const uint32 NewSize = FMath::Max<uint32>(TokenInfoArray[TypeIndex].Num(), NewCount);
41 Вызывает TokenInfoArray[TypeIndex].SetNumZeroed(NewSize)
43 Возвращает true
```

<a id="sym-1490428"></a>

## UE::Net::FNetTokenStoreState::Reset

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 46 · function

```
void UE::Net::FNetTokenStoreState::Reset()
```

AST · строки 46–53

```
49 Перебор — for (TArray<FNetTokenStoreKey>& TokenInfos : TokenInfoArray)
51   Вызывает TokenInfos.SetNum(1)
```

<a id="sym-1490429"></a>

## UE::Net::FNetTokenDataStore::FNetTokenDataStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 59 · function

```
UE::Net::FNetTokenDataStore::FNetTokenDataStore(FNetTokenStore & InTokenStore)
```

AST · строки 59–65

```
60 Инициализирует — : TokenStore(InTokenStore) , TypeId(FNetToken::InvalidTokenTypeId)
64 Вызывает StoredTokens.Add(FNetToken())
```

<a id="sym-1490430"></a>

## UE::Net::FNetTokenDataStore::~FNetTokenDataStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 67 · function

```
UE::Net::FNetTokenDataStore::~FNetTokenDataStore()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1490431"></a>

## UE::Net::FNetTokenDataStore::GetTokenKey

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 71 · function

```
FNetTokenDataStore::FNetTokenStoreKey UE::Net::FNetTokenDataStore::GetTokenKey(FNetToken Token,const FNetTokenStoreState & TokenStoreState) const
```

AST с фрагментами · строки 71–87

```
73 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(&TokenStore))
73 Операция — ;
75 Если (Token.GetTypeId() == GetTypeId())
77   Объявляет — const TArray<FNetTokenStoreKey>& TokenStoreKeysForType = TokenStoreState.TokenInfoArray[GetTypeId()];
78   Объявляет — const int32 TokenIndex(Token.GetIndex());
80   Возвращает TokenIndex < TokenStoreKeysForType.Num() ? TokenStoreKeysForType[TokenIndex] : FNetTokenStoreKey()
82 Иначе
84   Вызывает UE_LOGF(LogNetToken, Error, "FNetTokenDataStore::GetTokenKey Invalid tokentype %ls StoreTypeId: %u", *Token.ToString(), GetTypeId())
85   Возвращает FNetTokenStoreKey()
```

<a id="sym-1490432"></a>

## UE::Net::FNetTokenDataStore::CreateAndStoreTokenForKey

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 89 · function

```
FNetToken UE::Net::FNetTokenDataStore::CreateAndStoreTokenForKey(FNetTokenStoreKey Key)
```

AST с фрагментами · строки 89–112

```
91 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(&TokenStore))
91 Операция — ;
93 Объявляет — FNetTokenStoreState& LocalNetTokenStoreState = *TokenStore.GetLocalNetTokenStoreState();
96 Объявляет — const uint32 NextTokenIndex = LocalNetTokenStoreState.TokenInfoArray[GetTypeId()].Num();
98 Если (!ensure(NextTokenIndex < FNetToken::MaxNetTokenCount))
100   Возвращает FNetToken()
103 Объявляет — FNetToken NewToken = FNetTokenStore::MakeNetToken(TypeId, NextTokenIndex, TokenStore.IsAuthority() ? FNetToken::ENetTokenAuthority::Authority : FNetToken::ENetTokenAuthority::None);
106 Вызывает LocalNetTokenStoreState.TokenInfoArray[GetTypeId()].Add(Key)
109 Записывает в StoredTokens[Key.GetKeyIndex()] значение NewToken
111 Возвращает NewToken
```

<a id="sym-1490433"></a>

## UE::Net::FNetTokenDataStore::StoreTokenForKey

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 114 · function

```
void UE::Net::FNetTokenDataStore::StoreTokenForKey(FNetTokenStoreKey Key,FNetToken NetToken)
```

AST с фрагментами · строки 114–120

```
116 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(&TokenStore))
116 Операция — ;
119 Записывает в StoredTokens[Key.GetKeyIndex()] значение NetToken
```

<a id="sym-1490434"></a>

## UE::Net::FNetTokenDataStore::GetNetTokenFromKey

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 122 · function

```
FNetToken UE::Net::FNetTokenDataStore::GetNetTokenFromKey(FNetTokenStoreKey Key) const
```

AST с фрагментами · строки 122–126

```
124 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(&TokenStore))
124 Операция — ;
125 Возвращает StoredTokens[Key.GetKeyIndex()]
```

<a id="sym-1490435"></a>

## UE::Net::FNetTokenStore::InternalReadNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 128 · function

```
FNetToken UE::Net::FNetTokenStore::InternalReadNetToken(UE::Net::FNetSerializationContext & Context,FNetToken::FTypeId TokenTypeId)
```

AST · строки 128–160

```
130 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
132 Объявляет — FNetToken ReadToken;
134 Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(TokenScope, FName(), *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
135 Объявляет — const uint32 TokenIndex = ReadPackedUint32(Reader);
136 Если (const bool bIsValid = (TokenIndex != FNetToken::InvalidTokenIndex))
138   Объявляет — const bool bIsAssignedByAuthority = Reader->ReadBool();
139   Если (TokenTypeId == FNetToken::InvalidTokenTypeId)
141     Записывает в TokenTypeId значение Reader->ReadBits(FNetToken::TokenTypeIdBits)
144   Если (!Context.HasErrorOrOverflow())
146     Записывает в ReadToken значение FNetTokenStore::MakeNetToken(TokenTypeId, TokenIndex, bIsAssignedByAuthority ? FNetToken::ENetTokenAuthority::Authority : FNetToken::ENetTokenAuthority::None)
147     Вызывает UE_NET_TRACE_SET_SCOPE_NAME(TokenScope, *ReadToken.ToString())
150     Если (!ReadToken.IsValid())
152       Вызывает Context.SetError(GNetError_InvalidValue)
153       Вызывает UE_LOGF(LogNetToken, Error, "Expected a valid token but got an invalid one. TokenTypeId: %u TokenIndex: %u.", TokenTypeId, TokenIndex)
154       Вызывает ensure(false)
159 Возвращает ReadToken
```

<a id="sym-1490436"></a>

## UE::Net::FNetTokenStore::InternalWriteNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 162 · function

```
void UE::Net::FNetTokenStore::InternalWriteNetToken(UE::Net::FNetSerializationContext & Context,FNetToken Token,bool bWriteTokenType)
```

AST · строки 162–177

```
164 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(*Token.ToString(), *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
165 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
167 Объявляет — const uint32 TokenIndex = Token.GetIndex();
168 Вызывает WritePackedUint32(Writer, TokenIndex)
169 Если (TokenIndex != FNetToken::InvalidTokenIndex)
171   Вызывает Writer->WriteBool(Token.IsAssignedByAuthority())
172   Если (bWriteTokenType)
174     Вызывает Writer->WriteBits(Token.GetTypeId(), FNetToken::TokenTypeIdBits)
```

<a id="sym-1490437"></a>

## UE::Net::FNetTokenStore::InternalReadNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 179 · function

```
FNetToken UE::Net::FNetTokenStore::InternalReadNetToken(FArchive & Ar,FNetToken::FTypeId TokenTypeId)
```

AST · строки 179–204

```
181 Объявляет — FNetToken ReadToken;
183 Объявляет — uint32 TokenIndex = 0;
184 Вызывает Ar.SerializeIntPacked(TokenIndex)
185 Если (const bool bIsValid = (TokenIndex != FNetToken::InvalidTokenIndex))
187   Объявляет — bool bIsAssignedByAuthority = false;
188   Вызывает Ar.SerializeBits(&bIsAssignedByAuthority, 1)
190   Если (TokenTypeId == FNetToken::InvalidTokenTypeId)
192     Объявляет — uint32 TempTokenTypeId = 0;
193     Вызывает Ar.SerializeBits(&TempTokenTypeId, FNetToken::TokenTypeIdBits)
194     Записывает в TokenTypeId значение TempTokenTypeId
197   Если (!Ar.IsError())
199     Записывает в ReadToken значение FNetTokenStore::MakeNetToken(TokenTypeId, TokenIndex, bIsAssignedByAuthority ? FNetToken::ENetTokenAuthority::Authority : FNetToken::ENetTokenAuthority::None)
203 Возвращает ReadToken
```

<a id="sym-1490438"></a>

## UE::Net::FNetTokenStore::InternalWriteNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 207 · function

```
void UE::Net::FNetTokenStore::InternalWriteNetToken(FArchive & Ar,FNetToken Token,bool bWriteTokenType)
```

AST · строки 207–223

```
209 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(*Token.ToString(), static_cast<FNetBitWriter&>(Ar), GetTraceCollector(static_cast<FNetBitWriter&>(Ar)), ENetTraceVerbosity::VeryVerbose)
210 Объявляет — uint32 TokenIndex = Token.GetIndex();
211 Вызывает Ar.SerializeIntPacked(TokenIndex)
212 Если (TokenIndex != FNetToken::InvalidTokenIndex)
214   Объявляет — bool bIsAssignedByAuthority = Token.IsAssignedByAuthority();
215   Вызывает Ar.SerializeBits(&bIsAssignedByAuthority, 1)
217   Если (bWriteTokenType)
219     Объявляет — uint32 TokenTypeId = Token.GetTypeId();
220     Вызывает Ar.SerializeBits(&TokenTypeId, FNetToken::TokenTypeIdBits)
```

<a id="sym-1490439"></a>

## UE::Net::FNetTokenDataStore::ReadNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 225 · function

```
FNetToken UE::Net::FNetTokenDataStore::ReadNetToken(UE::Net::FNetSerializationContext & Context)
```

AST · строки 225–228

```
227 Возвращает FNetTokenStore::InternalReadNetToken(Context, GetTypeId())
```

<a id="sym-1490440"></a>

## UE::Net::FNetTokenDataStore::WriteNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 230 · function

```
void UE::Net::FNetTokenDataStore::WriteNetToken(UE::Net::FNetSerializationContext & Context,FNetToken Token) const
```

AST · строки 230–234

```
232 Объявляет — const bool bWriteTokenTypeId = false;
233 Возвращает FNetTokenStore::InternalWriteNetToken(Context, Token, bWriteTokenTypeId)
```

<a id="sym-1490441"></a>

## UE::Net::FNetTokenDataStore::ReadNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 236 · function

```
FNetToken UE::Net::FNetTokenDataStore::ReadNetToken(FArchive & Ar)
```

AST · строки 236–239

```
238 Возвращает FNetTokenStore::InternalReadNetToken(Ar, GetTypeId())
```

<a id="sym-1490442"></a>

## UE::Net::FNetTokenDataStore::WriteNetToken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 241 · function

```
void UE::Net::FNetTokenDataStore::WriteNetToken(FArchive & Ar,FNetToken Token)
```

AST · строки 241–245

```
243 Объявляет — const bool bWriteTokenTypeId = false;
244 Вызывает FNetTokenStore::InternalWriteNetToken(Ar, Token, bWriteTokenTypeId)
```

<a id="sym-1490443"></a>

## UE::Net::FNetTokenStore::FNetTokenStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 247 · function

```
UE::Net::FNetTokenStore::FNetTokenStore()
```

AST · строки 247–250

```
248 Инициализирует — : LocalNetTokenStoreState(new FNetTokenStoreState)
249 Пустое тело функции.
```

<a id="sym-1490444"></a>

## UE::Net::FNetTokenStore::~FNetTokenStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 252 · function

```
UE::Net::FNetTokenStore::~FNetTokenStore()
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-1490445"></a>

## UE::Net::FNetTokenStore::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 256 · function

```
void UE::Net::FNetTokenStore::Init(FNetTokenStore::FInitParams & InParams)
```

AST · строки 256–260

```
258 Записывает в Params значение InParams
259 Вызывает RemoteNetTokenStoreStates.SetNum(InParams.MaxConnections)
```

<a id="sym-1490446"></a>

## UE::Net::FNetTokenStore::InitRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 262 · function

```
void UE::Net::FNetTokenStore::InitRemoteNetTokenStoreState(uint32 ConnectionId)
```

AST · строки 262–275

```
264 Если (ensureMsgf((ConnectionId != InvalidConnectionId) && (ConnectionId < (uint32)RemoteNetTokenStoreStates.Num()), TEXT("Trying to init RemoteNetTokenStoreState for invalid connection %u"), ConnectionId))
266   Если (FNetTokenStoreState* ExistingState = RemoteNetTokenStoreStates[ConnectionId].Get())
268     Вызывает ExistingState->Reset()
270   Иначе
272     Записывает в RemoteNetTokenStoreStates[ConnectionId] значение MakeUnique<FNetTokenStoreState>()
```

<a id="sym-1490447"></a>

## UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 277 · function

```
const FNetTokenStoreState * UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState(uint32 ConnectionId) const
```

AST · строки 277–284

```
279 Если (!ensureMsgf((ConnectionId != InvalidConnectionId) && (ConnectionId < (uint32)RemoteNetTokenStoreStates.Num()), TEXT("Trying to access RemoteNetTokenStoreState for ConnectionID: %u"), ConnectionId))
281   Возвращает nullptr
283 Возвращает RemoteNetTokenStoreStates[ConnectionId].Get()
```

<a id="sym-1490448"></a>

## UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 286 · function

```
FNetTokenStoreState * UE::Net::FNetTokenStore::GetRemoteNetTokenStoreState(uint32 ConnectionId)
```

AST · строки 286–293

```
288 Если (!ensureMsgf((ConnectionId != InvalidConnectionId) && (ConnectionId < (uint32)RemoteNetTokenStoreStates.Num()), TEXT("Trying to access non existing RemoteNetTokenStoreState for ConnectionId: %u"), ConnectionId))
290   Возвращает nullptr
292 Возвращает RemoteNetTokenStoreStates[ConnectionId].Get()
```

<a id="sym-1490449"></a>

## UE::Net::FNetTokenStore::GetDataStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 295 · function

```
const FNetTokenDataStore * UE::Net::FNetTokenStore::GetDataStore(FName Name) const
```

AST · строки 295–299

```
297 Объявляет — const TTuple<FName, TUniquePtr<FNetTokenDataStore>>* Entry = TokenDataStores.FindByPredicate([Name](const TTuple<FName, TUniquePtr<FNetTokenDataStore>>& Entry){ return Name == Entry.Get<0>(); });
298 Возвращает Entry ? Entry->Get<1>().Get() : nullptr
```

<a id="sym-1490450"></a>

## UE::Net::FNetTokenStore::GetDataStore::__anon733d55180102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 297 · function

```
UE::Net::FNetTokenStore::GetDataStore::__anon733d55180102(const TTuple<FName, TUniquePtr<FNetTokenDataStore>>& Entry)
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [Name]
297 Возвращает Name == Entry.Get<0>()
```

<a id="sym-1490451"></a>

## UE::Net::FNetTokenStore::GetDataStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 301 · function

```
FNetTokenDataStore * UE::Net::FNetTokenStore::GetDataStore(FName Name)
```

AST · строки 301–305

```
303 Объявляет — TTuple<FName, TUniquePtr<FNetTokenDataStore>>* Entry = TokenDataStores.FindByPredicate([Name](TTuple<FName, TUniquePtr<FNetTokenDataStore>>& Entry){ return Name == Entry.Get<0>(); });
304 Возвращает Entry ? Entry->Get<1>().Get() : nullptr
```

<a id="sym-1490452"></a>

## UE::Net::FNetTokenStore::GetDataStore::__anon733d55180202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 303 · function

```
UE::Net::FNetTokenStore::GetDataStore::__anon733d55180202(TTuple<FName, TUniquePtr<FNetTokenDataStore>>& Entry)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [Name]
303 Возвращает Name == Entry.Get<0>()
```

<a id="sym-1490453"></a>

## UE::Net::FNetTokenStore::RegisterDataStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 307 · function

```
bool UE::Net::FNetTokenStore::RegisterDataStore(TUniquePtr<FNetTokenDataStore> DataStore,FName TokenStoreName)
```

AST · строки 307–358

```
309 Если (TokenDataStores.Num() >= FNetToken::MaxTypeIdCount)
311   Возвращает false
314 Если (!DataStore)
316   Возвращает false
319 Если (!ensure(GetDataStore(TokenStoreName) == nullptr))
322   Возвращает false
325 Объявляет — const UNetTokenTypeIdConfig* TypeIDConfig = GetDefault<UNetTokenTypeIdConfig>();
326 Объявляет — const uint32 TypeId = TypeIDConfig->GetTypeID(TokenStoreName);
327 Записывает в DataStore->TypeId значение TypeId
328 Если (!ensureAlwaysMsgf(DataStore->TypeId != FNetToken::InvalidTokenTypeId, TEXT("No TypeID information found in [/Script/IrisCore.NetTokenTypeIdConfig] Engine.ini for %s"), *TokenStoreName.ToString()))
330   Вызывает UE_LOGF(LogNetToken, Error, "No TypeID information found in [/Script/IrisCore.NetTokenTypeIdConfig] Engine.ini for %ls", *TokenStoreName.ToString())
331   Возвращает false
334 Если (!ensure(TypeId != FNetToken::InvalidTokenTypeId && TypeId < FNetToken::MaxTypeIdCount))
336   Вызывает UE_LOGF(LogNetToken, Error, "Invalid TypeID information found for %ls", *TokenStoreName.ToString())
337   Возвращает false
340 Объявляет — bool bLargeEnough = static_cast<uint32>(TokenDataStores.Num()) > DataStore->TypeId;
341 Объявляет — bool bSomethingAlreadyExists = bLargeEnough ? TokenDataStores[DataStore->TypeId].Value.IsValid() : false;
342 Объявляет — FName ExistingName = bLargeEnough ? TokenDataStores[DataStore->TypeId].Key : NAME_None;
343 Если (!ensureAlwaysMsgf(!bSomethingAlreadyExists, TEXT("An existing TokenDataStore (Name %s) has been created with that TypeId when Trying to add New TokenDataStore with name: %s"),*ExistingName.ToString(),*TokenStoreName.ToString()))
345   Вызывает UE_LOGF(LogNetToken, Error, "An existing TokenDataStore (Name %ls) has been created with that TypeId when Trying to add New TokenDataStore with name: %ls",*ExistingName.ToString(),*TokenStoreName.ToString())
346   Возвращает false
350 Если (!bLargeEnough)
352   Вызывает TokenDataStores.SetNum(DataStore->TypeId + 1)
355 Вызывает TokenDataStores.EmplaceAt(DataStore->TypeId, TokenStoreName, MoveTemp(DataStore))
357 Возвращает true
```

<a id="sym-1490454"></a>

## UE::Net::FNetTokenStore::UnRegisterDataStore

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 360 · function

```
bool UE::Net::FNetTokenStore::UnRegisterDataStore(FName TokenStoreName)
```

AST · строки 360–377

```
362 Если (TokenDataStores.Num() >= FNetToken::MaxTypeIdCount)
364   Возвращает false
367 Если (FNetTokenDataStore* DataStore = GetDataStore(TokenStoreName))
370   Вызывает TokenDataStores[DataStore->TypeId].Value.Reset()
371   Записывает в TokenDataStores[DataStore->TypeId].Key значение NAME_None
372   Возвращает true
376 Возвращает false
```

<a id="sym-1490455"></a>

## UE::Net::FNetTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 379 · function

```
void UE::Net::FNetTokenStore::WriteTokenData(FNetSerializationContext & Context,const FNetToken NetToken) const
```

AST с фрагментами · строки 379–392

```
381 Если (NetToken.IsValid())
383   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(this))
383   Операция — ;
385   Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
387   Объявляет — const FNetTokenStoreKey& TokenKey = LocalNetTokenStoreState->TokenInfoArray[NetToken.GetTypeId()][NetToken.GetIndex()];
390   Вызывает TokenDataStores[NetToken.GetTypeId()].Get<1>().Get()->WriteTokenData(Context, TokenKey)
```

<a id="sym-1490456"></a>

## UE::Net::FNetTokenStore::WriteTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 394 · function

```
void UE::Net::FNetTokenStore::WriteTokenData(FArchive & Ar,const FNetToken NetToken,UPackageMap * Map) const
```

AST с фрагментами · строки 394–414

```
396 Если (NetToken.IsValid())
398   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(this))
398   Операция — ;
400   Объявляет — const FNetToken::FTypeId TokenTypeId = NetToken.GetTypeId();
403   Если ((TokenTypeId >= FNetToken::MaxTypeIdCount) || (NetToken.GetIndex() >= (uint32)LocalNetTokenStoreState->TokenInfoArray[TokenTypeId].Num()))
405     Вызывает UE_LOGF(LogNetToken, Error, "Trying to write data for unknown NetToken %ls", *NetToken.ToString())
406     Завершает вызов без значения
409   Объявляет — const FNetTokenStoreKey TokenKey = LocalNetTokenStoreState->TokenInfoArray[NetToken.GetTypeId()][NetToken.GetIndex()];
412   Вызывает TokenDataStores[NetToken.GetTypeId()].Get<1>()->WriteTokenData(Ar, TokenKey, Map)
```

<a id="sym-1490457"></a>

## UE::Net::FNetTokenStore::ValidateAndStoreNetTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 416 · function

```
bool UE::Net::FNetTokenStore::ValidateAndStoreNetTokenData(FNetTokenDataStore & DataStore,FNetTokenStoreState & RemoteNetTokenStoreState,const FNetToken NetToken,const FNetTokenStoreKey StoreKey)
```

AST с фрагментами · строки 416–446

```
418 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(this))
418 Операция — ;
419 Если (!StoreKey.IsValid() || !RemoteNetTokenStoreState.ReserveTokenCount(NetToken.GetTypeId(), NetToken.GetIndex() + 1))
421   Возвращает false
424 Объявляет — TArray<FNetTokenStoreKey>& TokenStoreKeysForType = RemoteNetTokenStoreState.TokenInfoArray[NetToken.GetTypeId()];
427 Объявляет — const FNetTokenStoreKey& ExistingStoreKey = TokenStoreKeysForType[NetToken.GetIndex()];
428 Если (!ensureAlways(!ExistingStoreKey.IsValid() || StoreKey == ExistingStoreKey))
430   Возвращает false
434 Если (NetToken.IsAssignedByAuthority() && !IsAuthority())
436   Вызывает UE_LOGF(LogNetToken, Verbose, "FNetTokenStore::ReadTokenData - Replaced local key %ls with %ls", *DataStore.StoredTokens[StoreKey.GetKeyIndex()].ToString(), *NetToken.ToString())
439   Записывает в DataStore.StoredTokens[StoreKey.GetKeyIndex()] значение NetToken
443 Записывает в TokenStoreKeysForType[NetToken.GetIndex()] значение StoreKey
445 Возвращает true
```

<a id="sym-1490458"></a>

## UE::Net::FNetTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 448 · function

```
void UE::Net::FNetTokenStore::ReadTokenData(FNetSerializationContext & Context,const FNetToken NetToken,FNetTokenStoreState & RemoteNetTokenStoreState)
```

AST с фрагментами · строки 448–477

```
450 Если (NetToken.IsValid())
452   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(this))
452   Операция — ;
454   Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
456   Объявляет — FNetToken::FTypeId TokenTypeId = NetToken.GetTypeId();
458   Если (TokenTypeId >= (uint32)TokenDataStores.Num())
460     Вызывает Context.SetError(GNetError_InvalidValue)
461     Вызывает UE_LOGF(LogNetToken, Error, "Failed to read ReadTokenData for %ls.", *NetToken.ToString())
462     Вызывает ensure(false)
463     Завершает вызов без значения
466   Объявляет — FNetTokenDataStore* DataStore = TokenDataStores[TokenTypeId].Get<1>().Get();
467   Объявляет — const FNetTokenStoreKey StoreKey = DataStore->ReadTokenData(Context, NetToken);
469   Если (!ValidateAndStoreNetTokenData(*DataStore, RemoteNetTokenStoreState, NetToken, StoreKey))
471     Вызывает Context.SetError(GNetError_InvalidValue)
472     Вызывает UE_LOGF(LogNetToken, Error, "Failed to read ReadTokenData for %ls.", *NetToken.ToString())
473     Вызывает ensure(false)
474     Завершает вызов без значения
```

<a id="sym-1490459"></a>

## UE::Net::FNetTokenStore::ReadTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 479 · function

```
void UE::Net::FNetTokenStore::ReadTokenData(FArchive & Ar,const FNetToken NetToken,FNetTokenStoreState & RemoteNetTokenStoreState,UPackageMap * Map)
```

AST с фрагментами · строки 479–507

```
481 Если (NetToken.IsValid())
483   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(this))
483   Операция — ;
486   Объявляет — FNetToken::FTypeId TokenTypeId = NetToken.GetTypeId();
489   Если (Ar.IsError() || TokenTypeId >= (uint32)TokenDataStores.Num() )
491     Вызывает Ar.SetError()
492     Вызывает UE_LOGF(LogNetToken, Error, "Failed to read ReadTokenData for %ls.", *NetToken.ToString())
493     Завершает вызов без значения
496   Объявляет — FNetTokenDataStore* DataStore = TokenDataStores[TokenTypeId].Get<1>().Get();
497   Объявляет — const FNetTokenStoreKey StoreKey = DataStore->ReadTokenData(Ar, NetToken, Map);
499   Если (!ValidateAndStoreNetTokenData(*DataStore, RemoteNetTokenStoreState, NetToken, StoreKey))
501     Вызывает Ar.SetError()
502     Вызывает UE_LOGF(LogNetToken, Error, "Failed to read ReadTokenData for %ls.", *NetToken.ToString())
503     Вызывает ensure(false)
504     Завершает вызов без значения
```

<a id="sym-1490460"></a>

## UE::Net::FNetTokenStore::ConditionalWriteNetTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 509 · function

```
void UE::Net::FNetTokenStore::ConditionalWriteNetTokenData(FNetSerializationContext & Context,Private::FNetExportContext * ExportContext,const FNetToken NetToken) const
```

AST · строки 509–533

```
511 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
514 Если (IsAuthority() != NetToken.IsAssignedByAuthority())
516   Вызывает Writer->WriteBool(false)
517   Завершает вызов без значения
520 Если (ExportContext)
522   Если (Writer->WriteBool(!ExportContext->IsExported(NetToken)))
524     Вызывает WriteTokenData(Context, NetToken)
525     Вызывает ExportContext->AddExported(NetToken)
528 Иначе
530   Вызывает Writer->WriteBool(true)
531   Вызывает WriteTokenData(Context, NetToken)
```

<a id="sym-1490461"></a>

## UE::Net::FNetTokenStore::ConditionalReadNetTokenData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 535 · function

```
void UE::Net::FNetTokenStore::ConditionalReadNetTokenData(FNetSerializationContext & Context,const FNetToken NetToken)
```

AST · строки 535–551

```
537 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
539 Объявляет — const bool bIsExportToken = Reader->ReadBool();
540 Если (bIsExportToken)
542   Если (Reader->IsOverflown())
544     Завершает вызов без значения
547   Объявляет — FNetObjectResolveContext& ResolveContext = Context.GetInternalContext()->ResolveContext;
549   Вызывает ReadTokenData(Context, NetToken, *ResolveContext.RemoteNetTokenStoreState)
```

<a id="sym-1490462"></a>

## UE::Net::FNetTokenStore::AppendExport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 553 · function

```
void UE::Net::FNetTokenStore::AppendExport(FNetSerializationContext & Context,FNetToken NetToken)
```

AST · строки 553–562

```
555 Объявляет — using namespace UE::Net::Private;
557 Объявляет — FNetExportContext* ExportContext = Context.GetExportContext();
558 Если (ensure(ExportContext))
560   Вызывает ExportContext->AddPendingExport(NetToken)
```

<a id="sym-1490463"></a>

## UE::Net::FNetTokenStore::GetAllNetTokens

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 564 · function

```
TArray<FNetToken> UE::Net::FNetTokenStore::GetAllNetTokens() const
```

AST с фрагментами · строки 564–582

```
566 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess ScopeAccess(this))
566 Операция — ;
568 Объявляет — TArray<FNetToken> Result;
570 Объявляет — const FNetTokenStoreState* TokenStoreState = GetLocalNetTokenStoreState();
571 Перебор — for (const TTuple<FName, TUniquePtr<FNetTokenDataStore>>& TokenDataStore : TokenDataStores)
573   Объявляет — const uint32 TypeId = TokenDataStore.Get<1>()->GetTypeId();
574   Объявляет — const uint32 NumTokensForType = TokenStoreState->TokenInfoArray[TypeId].Num();
575   Если (NumTokensForType > 1)
577     Вызывает Result.Append(MakeArrayView(&TokenDataStore.Get<1>()->StoredTokens[1], NumTokensForType - 1))
581 Возвращает MoveTemp(Result)
```

<a id="sym-1490464"></a>

## UE::Net::FScopedNetTokenStoreAccess::FScopedNetTokenStoreAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 584 · function

```
UE::Net::FScopedNetTokenStoreAccess::FScopedNetTokenStoreAccess(const FNetTokenStore * InTokenStore)
```

AST · строки 584–591

```
586 Ветка препроцессора — #if UE_SUPPORT_PARALLEL_IRIS
587   Вызывает check(InTokenStore)
588   Вызывает InTokenStore->NetTokenStoreCS.Lock()
589   Записывает в TokenStore значение InTokenStore
```

<a id="sym-1490465"></a>

## UE::Net::FScopedNetTokenStoreAccess::~FScopedNetTokenStoreAccess

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 593 · function

```
UE::Net::FScopedNetTokenStoreAccess::~FScopedNetTokenStoreAccess()
```

AST · строки 593–600

```
595 Ветка препроцессора — #if UE_SUPPORT_PARALLEL_IRIS
596   Вызывает check(TokenStore)
598   Вызывает TokenStore->NetTokenStoreCS.Unlock()
```

<a id="sym-1490466"></a>

## UNetTokenTypeIdConfig::GetTypeID

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 604 · function

```
uint32 UNetTokenTypeIdConfig::GetTypeID(const FString & TypeName) const
```

AST · строки 604–621

```
607 Объявляет — bool bTypeIdsAppearValid = ReservedTypeIdsAppearValid();
608 Если (!ensureAlwaysMsgf(bTypeIdsAppearValid, TEXT("Duplicate or Invalid TypeIds detected!")))
610   Возвращает UE::Net::FNetToken::InvalidTokenTypeId
612 Перебор — for (const FNetTokenStoreTypeIdPair& TypePair : ReservedTypeIds)
614   Если (TypePair.StoreTypeName == TypeName)
616     Возвращает TypePair.TypeID
619 Вызывает checkf(false, TEXT("Unknown Token Store Type %s. StoreType MUST be declared in Engine.ini."), *TypeName)
620 Возвращает UE::Net::FNetToken::InvalidTokenTypeId
```

<a id="sym-1490467"></a>

## UNetTokenTypeIdConfig::ReservedTypeIdsAppearValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/NetTokenStore.cpp, строка 623 · function

```
bool UNetTokenTypeIdConfig::ReservedTypeIdsAppearValid() const
```

AST · строки 623–646

```
625 Если (ReservedTypeIds.Num() == 0)
627   Вызывает UE_LOGF(LogNetToken, Error, "No TypeID information found in [/Script/IrisCore.NetTokenTypeIdConfig] Engine.ini")
628   Возвращает false
630 Объявляет — TMap<uint32,FString> Found;
631 Перебор — for (const FNetTokenStoreTypeIdPair& TypeIdPair : ReservedTypeIds)
633   Если (!ensureAlwaysMsgf(TypeIdPair.TypeID < UE::Net::FNetToken::MaxTypeIdCount, TEXT("TypeID %d found for %s that is larger than FNetToken::MaxIdCount %d"), TypeIdPair.TypeID, *TypeIdPair.StoreTypeName, UE::Net::FNetToken::MaxTypeIdCount))
635     Вызывает UE_LOGF(LogNetToken, Error, "TypeID %d found for %ls that is larger than FNetToken::MaxIdCount %d", TypeIdPair.TypeID, *TypeIdPair.StoreTypeName, UE::Net::FNetToken::MaxTypeIdCount)
636     Возвращает false
638   Если (!ensureAlwaysMsgf(!Found.Contains(TypeIdPair.TypeID), TEXT("Duplicate TypeIDs found: %s and %s with TypeId: %u"), *Found[TypeIdPair.TypeID], *TypeIdPair.StoreTypeName, TypeIdPair.TypeID))
640     Вызывает UE_LOGF(LogNetToken, Error, "Duplicate TypeID information found in [/Script/IrisCore.NetTokenTypeIdConfig] Engine.ini for%ls and %ls with TypeId: %u", *Found[TypeIdPair.TypeID], *TypeIdPair.StoreTypeName, TypeIdPair.TypeID)
641     Возвращает false
643   Вызывает Found.Add(TypeIdPair.TypeID, TypeIdPair.StoreTypeName)
645 Возвращает true
```

<a id="sym-1490468"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::FObjectPollFrequencyLimiter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 12 · function

```
UE::Net::Private::FObjectPollFrequencyLimiter::FObjectPollFrequencyLimiter()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1490469"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 16 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::Init(FInternalNetRefIndex InMaxInternalIndex,const Private::FNetRefHandleManager * InNetRefHandleManager)
```

AST · строки 16–20

```
18 Записывает в NetRefHandleManager значение InNetRefHandleManager
19 Вызывает OnMaxInternalNetRefIndexIncreased(InMaxInternalIndex)
```

<a id="sym-1490470"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 22 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::Deinit()
```

AST · строки 22–28

```
24 Вызывает FramesBetweenUpdates.Empty()
25 Вызывает FrameCounters.Empty()
26 Вызывает Frequencies.Empty()
27 Записывает в NetRefHandleManager значение nullptr
```

<a id="sym-1490471"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 30 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 30–37

```
32 Объявляет — const uint32 StorageObjectCount = Align(NewMaxInternalIndex, 32U);
34 Вызывает FramesBetweenUpdates.SetNumZeroed(StorageObjectCount)
35 Вызывает FrameCounters.SetNumZeroed(StorageObjectCount)
36 Вызывает Frequencies.SetNumZeroed(StorageObjectCount)
```

<a id="sym-1490472"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::Update

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 39 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::Update(const FNetBitArrayView & RelevantObjects,const FNetBitArrayView & DirtyObjects,FNetBitArrayView & OutObjectsToPoll)
```

AST · строки 39–219

```
41 Вызывает IRIS_PROFILER_SCOPE(ObjectPollFrequencyLimiter_Update)
43 Операция — typedef FNetBitArrayView::StorageWordType WordType;
44 Объявляет — constexpr uint32 WordBitCount = FNetBitArrayView::WordBitCount;
46 Если (!MaxInternalIndex)
48   Завершает вызов без значения
51 Операция — ++FrameIndex
53 Объявляет — uint8* CountersData = FrameCounters.GetData();
54 Объявляет — const uint8* FramesBetweenUpdatesData = FramesBetweenUpdates.GetData();
56 Объявляет — const WordType* RelevantObjectsData = RelevantObjects.GetData();
57 Объявляет — const WordType* DirtyObjectsData = DirtyObjects.GetData();
58 Объявляет — WordType* ObjectsToPollData = OutObjectsToPoll.GetData();
62 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS == 1 && !PLATFORM_ENABLE_VECTORINTRINSICS_NEON
64   Операция — static_assert(WordBitCount == 32U, "Code assumes a NetBitArray word size of 32 bits.");
66   Объявляет — const VectorRegisterInt AllBitsSet = _mm_cmpeq_epi32(_mm_setzero_si128(), _mm_setzero_si128());
67   Объявляет — const VectorRegisterInt Zero = _mm_setzero_si128();
68   Объявляет — const VectorRegisterInt One = _mm_set1_epi8(char(1));
70   Цикл — for (FInternalNetRefIndex ObjectIndex = 0, ObjectEndIndex = MaxInternalIndex; ObjectIndex <= ObjectEndIndex; ObjectIndex += WordBitCount, CountersData += WordBitCount, FramesBetweenUpdatesData += WordBitCount, ++RelevantObjectsData, ++DirtyObjectsData, ++ObjectsToPollData)
75     Объявляет — const WordType ObjectsInScopeWord = *RelevantObjectsData;
76     Если (!ObjectsInScopeWord)
78       Переходит к следующей итерации — continue;
81     Объявляет — VectorRegisterInt Values0 = _mm_loadu_si128(reinterpret_cast<const __m128i*>(CountersData + 0U));
82     Объявляет — VectorRegisterInt Values1 = _mm_loadu_si128(reinterpret_cast<const __m128i*>(CountersData + 16U));
84     Объявляет — const VectorRegisterInt FramesBetweenUpdates0 = _mm_loadu_si128(reinterpret_cast<const __m128i*>(FramesBetweenUpdatesData + 0U));
85     Объявляет — const VectorRegisterInt FramesBetweenUpdates1 = _mm_loadu_si128(reinterpret_cast<const __m128i*>(FramesBetweenUpdatesData + 16U));
87     Записывает в Values0 значение _mm_sub_epi8(Values0, One)
88     Объявляет — const VectorRegisterInt MaskToUpdate0 = _mm_cmpeq_epi8(Values0, AllBitsSet);
89     Записывает в Values0 значение VectorIntSelect(MaskToUpdate0, FramesBetweenUpdates0, Values0)
91     Записывает в Values1 значение _mm_sub_epi8(Values1, One)
92     Объявляет — const VectorRegisterInt MaskToUpdate1 = _mm_cmpeq_epi8(Values1, AllBitsSet);
93     Записывает в Values1 значение VectorIntSelect(MaskToUpdate1, FramesBetweenUpdates1, Values1)
95     Объявляет — const uint32 ObjectsToPoll0 = _mm_movemask_epi8(MaskToUpdate0);
96     Объявляет — const uint32 ObjectsToPoll1 = _mm_movemask_epi8(MaskToUpdate1);
98     Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(CountersData + 0U), Values0)
99     Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(CountersData + 16U), Values1)
102     Объявляет — const WordType ObjectsToPoll = (ObjectsToPoll1 << 16U) | ObjectsToPoll0;
103     Объявляет — const WordType DirtyObjectWord = *DirtyObjectsData;
104     Записывает в *ObjectsToPollData значение (ObjectsToPoll | DirtyObjectWord) & ObjectsInScopeWord
107   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS == 1 && PLATFORM_ENABLE_VECTORINTRINSICS_NEON
109     Объявляет — const uint16x8_t AndMask = vdupq_n_u16(0x0180U);
110     Объявляет — const uint8x16_t AllBitsSet = vdupq_n_u8(255U);
111     Объявляет — const int16_t ShiftAmountsData[8] = { -7, -5, -3, -1, 1, 3, 5, 7 };
112     Объявляет — const int16x8_t ShiftAmounts = vld1q_s16(ShiftAmountsData);
114     Цикл — for (FInternalNetRefIndex ObjectIndex = 0, ObjectEndIndex = MaxInternalIndex; ObjectIndex <= ObjectEndIndex; ObjectIndex += WordBitCount, CountersData += WordBitCount, FramesBetweenUpdatesData += WordBitCount, ++RelevantObjectsData, ++DirtyObjectsData, ++ObjectsToPollData)
119       Объявляет — const WordType ObjectsInScopeWord = *RelevantObjectsData;
120       Если (!ObjectsInScopeWord)
122         Переходит к следующей итерации — continue;
125       Объявляет — uint8x16_t Values0 = vld1q_u8(CountersData + 0U);
126       Объявляет — uint8x16_t Values1 = vld1q_u8(CountersData + 16U);
128       Объявляет — const uint8x16_t FramesBetweenUpdates0 = vld1q_u8(FramesBetweenUpdatesData + 0U);
129       Объявляет — const uint8x16_t FramesBetweenUpdates1 = vld1q_u8(FramesBetweenUpdatesData + 16U);
131       Объявляет — uint8x16_t MaskToUpdate0 = vceqzq_u8(Values0);
132       Записывает в Values0 значение vaddq_u8(Values0, AllBitsSet)
133       Записывает в Values0 значение vbslq_u8(MaskToUpdate0, FramesBetweenUpdates0, Values0)
135       Объявляет — uint8x16_t MaskToUpdate1 = vceqzq_u8(Values1);
136       Записывает в Values1 значение vaddq_u8(Values1, AllBitsSet)
137       Записывает в Values1 значение vbslq_u8(MaskToUpdate1, FramesBetweenUpdates1, Values1)
140       Объявляет — uint16x8_t MiddleBits0 = vandq_u16(vreinterpretq_u16_u8(MaskToUpdate0), AndMask);
141       Объявляет — uint16x8_t MiddleBits1 = vandq_u16(vreinterpretq_u16_u8(MaskToUpdate1), AndMask);
143       Объявляет — uint16x8_t BitsInPlace0 = vshlq_u16(MiddleBits0, ShiftAmounts);
144       Объявляет — uint16x8_t BitsInPlace1 = vshlq_u16(MiddleBits1, ShiftAmounts);
146       Объявляет — const WordType ObjectsToPoll0 = vaddvq_u16(BitsInPlace0);
147       Объявляет — const WordType ObjectsToPoll1 = vaddvq_u16(BitsInPlace1);
149       Вызывает vst1q_u8(CountersData + 0U, Values0)
150       Вызывает vst1q_u8(CountersData + 16U, Values1)
152       Объявляет — const WordType ObjectsToPoll = ObjectsToPoll0 | (ObjectsToPoll1 << 16U);
153       Объявляет — const WordType DirtyObjectWord = *DirtyObjectsData;
154       Записывает в *ObjectsToPollData значение (ObjectsToPoll | DirtyObjectWord) & ObjectsInScopeWord
157     Ветка препроцессора — #else
160       Цикл — for (FInternalNetRefIndex ObjectIndex = 0, ObjectEndIndex = MaxInternalIndex; ObjectIndex <= ObjectEndIndex; ObjectIndex += WordBitCount, CountersData += WordBitCount, FramesBetweenUpdatesData += WordBitCount, ++RelevantObjectsData, ++DirtyObjectsData, ++ObjectsToPollData)
165         Объявляет — WordType ObjectsInScopeWord = *RelevantObjectsData;
166         Если (!ObjectsInScopeWord)
168           Переходит к следующей итерации — continue;
171         Объявляет — WordType ObjectsToPoll = 0;
172         Объявляет — WordType ObjectsInScopeMask = ObjectsInScopeWord;
173         Цикл — for (SIZE_T It = 0, IndexOffset = 0; It < 8; ++It, IndexOffset += 4U, ObjectsInScopeMask >>= 4U)
175           Если (!(ObjectsInScopeMask & 15U))
177             Переходит к следующей итерации — continue;
180           Объявляет — uint8 Counter0 = CountersData[IndexOffset + 0];
181           Объявляет — uint8 Counter1 = CountersData[IndexOffset + 1];
182           Объявляет — uint8 Counter2 = CountersData[IndexOffset + 2];
183           Объявляет — uint8 Counter3 = CountersData[IndexOffset + 3];
185           Объявляет — const uint8 FramesBetweenUpdates0 = FramesBetweenUpdatesData[IndexOffset + 0];
186           Объявляет — const uint8 FramesBetweenUpdates1 = FramesBetweenUpdatesData[IndexOffset + 1];
187           Объявляет — const uint8 FramesBetweenUpdates2 = FramesBetweenUpdatesData[IndexOffset + 2];
188           Объявляет — const uint8 FramesBetweenUpdates3 = FramesBetweenUpdatesData[IndexOffset + 3];
190           Операция — --Counter0
191           Операция — --Counter1
192           Операция — --Counter2
193           Операция — --Counter3
195           Объявляет — const uint32 Mask0 = Counter0 == 255 ? 1 : 0;
196           Объявляет — const uint32 Mask1 = Counter1 == 255 ? 2 : 0;
197           Объявляет — const uint32 Mask2 = Counter2 == 255 ? 4 : 0;
198           Объявляет — const uint32 Mask3 = Counter3 == 255 ? 8 : 0;
200           Записывает в Counter0 значение Mask0 ? FramesBetweenUpdates0 : Counter0
201           Записывает в Counter1 значение Mask1 ? FramesBetweenUpdates1 : Counter1
202           Записывает в Counter2 значение Mask2 ? FramesBetweenUpdates2 : Counter2
203           Записывает в Counter3 значение Mask3 ? FramesBetweenUpdates3 : Counter3
205           Объявляет — const uint32 Mask = Mask3 | Mask2 | Mask1 | Mask0;
206           Обновляет ObjectsToPoll операцией |= с (Mask << IndexOffset)
208           Записывает в CountersData[IndexOffset + 0] значение Counter0
209           Записывает в CountersData[IndexOffset + 1] значение Counter1
210           Записывает в CountersData[IndexOffset + 2] значение Counter2
211           Записывает в CountersData[IndexOffset + 3] значение Counter3
214         Объявляет — const WordType DirtyObjectWord = *DirtyObjectsData;
215         Записывает в *ObjectsToPollData значение (ObjectsToPoll | DirtyObjectWord) & ObjectsInScopeWord
```

<a id="sym-1490473"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::ReinitFramesBetweenUpdates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 221 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::ReinitFramesBetweenUpdates()
```

AST · строки 221–244

```
223 Если (!NetRefHandleManager)
225   Завершает вызов без значения
228 Объявляет — auto UpdatePollFrequency = [this](uint32 RootObjectIndex) { const float PollFrequency = Frequencies[RootObjectIndex]; SetPollFrequency(RootObjectIndex, PollFrequency); // Make sure the subobjects are polled the same frame as the root object. for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(RootObjectIndex)) { SetPollWithObject(RootObjectIndex, SubObjectIndex); } };
241 Объявляет — const FNetBitArrayView ReplicatedObjects = NetRefHandleManager->GetGlobalScopableInternalIndices();
242 Объявляет — const FNetBitArrayView SubObjects = MakeNetBitArrayView(NetRefHandleManager->GetSubObjectInternalIndices());
243 Вызывает FNetBitArrayView::ForAllSetBits(ReplicatedObjects, SubObjects, FNetBitArrayView::AndNotOp, UpdatePollFrequency)
```

<a id="sym-1490474"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::ReinitFramesBetweenUpdates::__anon102211590102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.cpp, строка 229 · function

```
UE::Net::Private::FObjectPollFrequencyLimiter::ReinitFramesBetweenUpdates::__anon102211590102(uint32 RootObjectIndex)
```

Лямбда AST · строки 229–238

```
228 Захват лямбды — [this]
230 Объявляет — const float PollFrequency = Frequencies[RootObjectIndex];
231 Вызывает SetPollFrequency(RootObjectIndex, PollFrequency)
234 Перебор — for (const FInternalNetRefIndex SubObjectIndex : NetRefHandleManager->GetSubObjects(RootObjectIndex))
236   Вызывает SetPollWithObject(RootObjectIndex, SubObjectIndex)
```

<a id="sym-1490475"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::FObjectPollFrequencyLimiter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 24 · prototype

```
UE::Net::Private::FObjectPollFrequencyLimiter::FObjectPollFrequencyLimiter()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490468)

<a id="sym-1490476"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 26 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::Init(FInternalNetRefIndex MaxInternalIndex,const Private::FNetRefHandleManager * InNetRefHandleManager=nullptr)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490469)

<a id="sym-1490477"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 27 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490470)

<a id="sym-1490478"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetUpdateFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 29 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetUpdateFrequency(float Frequency)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490487)

<a id="sym-1490479"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::GetUpdateFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 30 · prototype

```
float UE::Net::Private::FObjectPollFrequencyLimiter::GetUpdateFrequency() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490488)

<a id="sym-1490480"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 32 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490471)

<a id="sym-1490481"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 34 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFrequency(FInternalNetRefIndex InternalIndex,float PollFrequency)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490489)

<a id="sym-1490482"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetPollWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 36 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetPollWithObject(FInternalNetRefIndex ObjectToPollWithInternalIndex,FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490491)

<a id="sym-1490483"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::Update

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 42 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::Update(const FNetBitArrayView & RelevantObjects,const FNetBitArrayView & DirtyObjects,FNetBitArrayView & OutObjectsToPoll)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490472)

Комментарий исходника

```
Produces the list of objects that should be polled this frame.
This list is composed of relevant objects that are dirty or that hit their poll period this frame.
```

<a id="sym-1490484"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFramePeriod

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 45 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFramePeriod(FInternalNetRefIndex InternalIndex,uint8 PollFramePeriod)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490490)

<a id="sym-1490485"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::ConvertFrequencyToFramesBetweenUpdates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 46 · prototype

```
uint8 UE::Net::Private::FObjectPollFrequencyLimiter::ConvertFrequencyToFramesBetweenUpdates(float Frequency)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490492)

<a id="sym-1490486"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::ReinitFramesBetweenUpdates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 47 · prototype

```
void UE::Net::Private::FObjectPollFrequencyLimiter::ReinitFramesBetweenUpdates()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490473)

<a id="sym-1490487"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetUpdateFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 64 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetUpdateFrequency(float InUpdateFrequency)
```

AST · строки 64–78

```
66 Если (InUpdateFrequency <= 0.0f)
69   Вызывает ensureMsgf(false, TEXT("ObjectPollFrequencyLimiter update frequency must be greater than zero"))
70   Записывает в InUpdateFrequency значение 1.0f
73 Если (InUpdateFrequency != UpdateFrequency)
75   Записывает в UpdateFrequency значение InUpdateFrequency
76   Вызывает ReinitFramesBetweenUpdates()
```

<a id="sym-1490488"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::GetUpdateFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 80 · function

```
float UE::Net::Private::FObjectPollFrequencyLimiter::GetUpdateFrequency() const
```

AST · строки 80–83

```
82 Возвращает UpdateFrequency
```

<a id="sym-1490489"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 85 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFrequency(FInternalNetRefIndex InternalIndex,float PollFrequency)
```

AST · строки 85–89

```
87 Записывает в Frequencies[InternalIndex] значение PollFrequency
88 Вызывает SetPollFramePeriod(InternalIndex, ConvertFrequencyToFramesBetweenUpdates(PollFrequency))
```

<a id="sym-1490490"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFramePeriod

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 91 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetPollFramePeriod(FInternalNetRefIndex InternalIndex,uint8 PollFramePeriod)
```

AST · строки 91–99

```
93 Записывает в MaxInternalIndex значение FPlatformMath::Max(MaxInternalIndex, InternalIndex)
95 Записывает в FramesBetweenUpdates[InternalIndex] значение PollFramePeriod
97 Объявляет — const uint8 FrameOffset = --FrameIndexOffsets[PollFramePeriod];
98 Записывает в FrameCounters[InternalIndex] значение static_cast<uint8>(uint32(~(FrameIndex + FrameOffset)) % uint32(PollFramePeriod + 1U))
```

<a id="sym-1490491"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::SetPollWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 101 · function

```
void UE::Net::Private::FObjectPollFrequencyLimiter::SetPollWithObject(FInternalNetRefIndex ObjectToPollWithInternalIndex,FInternalNetRefIndex InternalIndex)
```

AST · строки 101–112

```
103 Записывает в MaxInternalIndex значение FPlatformMath::Max(MaxInternalIndex, InternalIndex)
106 Записывает в FramesBetweenUpdates[InternalIndex] значение FramesBetweenUpdates[ObjectToPollWithInternalIndex]
107 Записывает в FrameCounters[InternalIndex] значение FrameCounters[ObjectToPollWithInternalIndex]
111 Записывает в Frequencies[InternalIndex] значение Frequencies[ObjectToPollWithInternalIndex]
```

<a id="sym-1490492"></a>

## UE::Net::Private::FObjectPollFrequencyLimiter::ConvertFrequencyToFramesBetweenUpdates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectPollFrequencyLimiter.h, строка 114 · function

```
uint8 UE::Net::Private::FObjectPollFrequencyLimiter::ConvertFrequencyToFramesBetweenUpdates(float Frequency)
```

AST · строки 114–128

```
116 Если (Frequency <= 0.0f)
118   Возвращает 0U
121 Объявляет — uint32 FramesBetweenUpdatesForObject = static_cast<uint32>(UpdateFrequency/FPlatformMath::Max(0.001f, Frequency));
122 Если (FramesBetweenUpdatesForObject > 0)
124   Операция — FramesBetweenUpdatesForObject--
127 Возвращает static_cast<uint8>(FMath::Clamp<uint32>(FramesBetweenUpdatesForObject, 0U, 255U))
```

<a id="sym-1490493"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogIrisReferences,Log,UE_NET_REFERENCECACHE_LOG_COMPILE_VERBOSITY)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1490494"></a>

## UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::FPendingAsyncLoadRequest

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 103 · function

```
UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::FPendingAsyncLoadRequest(FNetRefHandle InNetRefHandle,double InRequestStartTime)
```

Передаёт управление NetRefHandles.Add с аргументами InNetRefHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 103–107

```
106 Вызывает NetRefHandles.Add(InNetRefHandle)
```

<a id="sym-1490495"></a>

## UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 109 · function

```
void UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge(const FPendingAsyncLoadRequest & Other)
```

Границы Ctags · строки 109–115

```
111 Перебор — for (FNetRefHandle OtherNetRefHandle : Other.NetRefHandles)
113   Вызывает NetRefHandles.AddUnique(OtherNetRefHandle)
```

<a id="sym-1490496"></a>

## UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 117 · function

```
void UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge(FNetRefHandle InNetRefHandle)
```

Передаёт управление NetRefHandles.AddUnique с аргументами InNetRefHandle. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 117–120

```
119 Вызывает NetRefHandles.AddUnique(InNetRefHandle)
```

<a id="sym-1490497"></a>

## UE::Net::Private::FObjectReferenceCache::FObjectReferenceCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 126 · function

```
UE::Net::Private::FObjectReferenceCache::FObjectReferenceCache()
```

Передаёт управление SetAsyncLoadMode с аргументами EAsyncLoadMode::UseCVar. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает SetAsyncLoadMode(EAsyncLoadMode::UseCVar)
```

<a id="sym-1490498"></a>

## UE::Net::Private::FObjectReferenceCache::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 131 · function

```
void UE::Net::Private::FObjectReferenceCache::Init(const FObjectReferenceCacheParams & Params)
```

AST · строки 131–136

```
133 Записывает в bIsAuthority значение Params.bAuthority
134 Записывает в ObjectToNetRefHandleSerial значение Params.ObjectToNetRefHandleSerial
135 Записывает в NetRefHandleSerialToObject значение Params.NetRefHandleSerialToObject
```

<a id="sym-1490499"></a>

## UE::Net::Private::FObjectReferenceCache::SupportsObjectInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 138 · function

```
bool UE::Net::Private::FObjectReferenceCache::SupportsObjectInternal(const UObject * Object) const
```

AST · строки 138–153

```
140 Если (Object->IsFullNameStableForNetworking())
143   Возвращает true
146 Если (Object->IsSupportedForNetworking())
149   Возвращает true
152 Возвращает false
```

<a id="sym-1490500"></a>

## UE::Net::Private::FObjectReferenceCache::IsDynamicObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 155 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsDynamicObject(const UObject * Object) const
```

AST · строки 155–162

```
157 Вызывает checkSlow(Object != nullptr)
158 Вызывает checkSlow(Object->IsSupportedForNetworking())
161 Возвращает IsDynamicInternal(Object)
```

<a id="sym-1490501"></a>

## UE::Net::Private::FObjectReferenceCache::IsDynamicInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 164 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsDynamicInternal(const UObject * Object) const
```

AST · строки 164–168

```
167 Возвращает !Object->IsFullNameStableForNetworking()
```

<a id="sym-1490502"></a>

## UE::Net::Private::FObjectReferenceCache::CanClientLoadObjectInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 170 · function

```
bool UE::Net::Private::FObjectReferenceCache::CanClientLoadObjectInternal(const UObject * Object,bool bIsDynamic) const
```

AST · строки 170–196

```
174 Если (bIsDynamic)
176   Возвращает false
179 Если (Object->GetPackage()->ContainsMap())
181   Возвращает false
184 Ветка препроцессора — #if WITH_EDITOR
187   Объявляет — UObject* OutermostObject = Object->GetOutermostObject();
188   Если (OutermostObject && OutermostObject->GetPackage()->ContainsMap())
190     Возвращает false
195 Возвращает true
```

<a id="sym-1490503"></a>

## UE::Net::Private::FObjectReferenceCache::ShouldIgnoreWhenMissing

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 198 · function

```
bool UE::Net::Private::FObjectReferenceCache::ShouldIgnoreWhenMissing(FNetRefHandle RefHandle) const
```

AST с фрагментами · строки 198–242

```
200 Если (RefHandle.IsDynamic())
202   Возвращает true
205 Если (IsAuthority())
207   Возвращает false
210 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
210 Операция — ;
212 Объявляет — const FCachedNetObjectReference* CacheObject = ReferenceHandleToCachedReference.Find(RefHandle);
213 Если (CacheObject == nullptr)
215   Возвращает false
218 Объявляет — const FCachedNetObjectReference* OutermostCacheObject = CacheObject;
220 Цикл с условием — while (OutermostCacheObject != nullptr && OutermostCacheObject->OuterNetRefHandle.IsValid())
222   Записывает в OutermostCacheObject значение ReferenceHandleToCachedReference.Find(OutermostCacheObject->OuterNetRefHandle)
225 Если (OutermostCacheObject != nullptr)
228   Если (OutermostCacheObject->bIsPending)
231     Возвращает true
234   Если (OutermostCacheObject->Object != nullptr && !OutermostCacheObject->Object->GetPackage()->IsFullyLoaded())
236     Возвращает true
241 Возвращает CacheObject->bIgnoreWhenMissing
```

<a id="sym-1490504"></a>

## UE::Net::Private::FObjectReferenceCache::RenamePathForPie

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 244 · function

```
bool UE::Net::Private::FObjectReferenceCache::RenamePathForPie(uint32 ConnectionId,FString & Str,bool bReading,UReplicationSystem * ReplicationSystem)
```

AST · строки 244–255

```
246 Если (WITH_EDITOR)
248   Объявляет — UObjectReplicationBridge* ReplicationBridge = ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>();
249   Возвращает ReplicationBridge->RemapPathForPIE(ConnectionId, Str, bReading)
251 Иначе
253   Возвращает false
```

<a id="sym-1490505"></a>

## UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReferenceUsingPath

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 257 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReferenceUsingPath(const UObject * Instance,UReplicationSystem * ReplicationSystem)
```

AST · строки 257–270

```
259 Если (Instance && Instance->IsFullNameStableForNetworking())
261   Объявляет — FStringTokenStore* LocalStringTokenStore = ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
263   Объявляет — FString ObjectPath = Instance->GetPathName();
264   Объявляет — const FNetToken ObjectPathToken = LocalStringTokenStore->GetOrCreateToken(ObjectPath);
266   Возвращает MakeNetObjectReference(FNetRefHandle::GetInvalid(), ObjectPathToken)
269 Возвращает GetOrCreateObjectReference(Instance, ReplicationSystem)
```

<a id="sym-1490506"></a>

## UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 272 · function

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceHandle(const UObject * Object,UReplicationSystem * ReplicationSystem)
```

AST · строки 272–278

```
274 Объявляет — FNetObjectReference Ref;
275 Вызывает CreateObjectReferenceInternal(Object, Ref, ReplicationSystem)
277 Возвращает Ref.GetRefHandle()
```

<a id="sym-1490507"></a>

## UE::Net::Private::FObjectReferenceCache::ReassignObjectRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 280 · function

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::ReassignObjectRefHandle(const UObject * Object,UReplicationSystem * ReplicationSystem)
```

AST · строки 280–301

```
283 Объявляет — const FSetElementId ObjectToNetRefId = ObjectToNetReferenceHandle.FindId(Object);
284 Если (ObjectToNetRefId.IsValidId())
294   Вызывает ObjectToNetReferenceHandle.Remove(ObjectToNetRefId)
297 Объявляет — FNetObjectReference ObjectRef;
298 Объявляет — bool bSuccess = CreateObjectReferenceInternal(Object, ObjectRef, ReplicationSystem);
300 Возвращает bSuccess ? ObjectRef.GetRefHandle() : FNetRefHandle::GetInvalid()
```

<a id="sym-1490508"></a>

## UE::Net::Private::FObjectReferenceCache::PreRegisterObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 303 · function

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::PreRegisterObjectReferenceHandle(const UObject * Object,UReplicationSystem * ReplicationSystem)
```

AST с фрагментами · строки 303–326

```
305 Если (IsAuthority())
307   Объявляет — FNetObjectReference Ref;
308   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
308   Операция — ;
309   Вызывает CreateObjectReferenceInternal(Object, Ref, ReplicationSystem)
311   Объявляет — FCachedNetObjectReference* CachedRef = ReferenceHandleToCachedReference.Find(Ref.GetRefHandle());
312   Если (CachedRef)
314     Записывает в CachedRef->bIsPreRegistered значение true
317   Возвращает Ref.GetRefHandle()
319 Иначе
321   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("FObjectReferenceCache::PreRegisterObjectReferenceHandle attempted to create new handle for object %s but this is not the reference authority (it's a client)."), *GetFullNameSafe(Object))
322   Вызывает ensureMsgf(false, TEXT("FObjectReferenceCache::PreRegisterObjectReferenceHandle attempted to create new handle without having reference authority."))
325 Возвращает FNetRefHandle::GetInvalid()
```

<a id="sym-1490509"></a>

## UE::Net::Private::FObjectReferenceCache::IsCachedOuterChainValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 328 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsCachedOuterChainValid(const UObject * Object,FNetRefHandle RefHandle,const FCachedNetObjectReference & CachedObject) const
```

AST · строки 328–360

```
330 Если (!(RefHandle.IsDynamic() && CachedObject.RelativePath.IsValid()))
332   Возвращает true
335 Объявляет — const UObject* CurrentOuter = Object->GetOuter();
336 Объявляет — FNetRefHandle CurrentCachedOuterHandle = CachedObject.OuterNetRefHandle;
338 Цикл с условием — while (CurrentOuter != nullptr || CurrentCachedOuterHandle.IsValid())
340   Объявляет — const FCachedNetObjectReference* CachedOuterPtr = CurrentCachedOuterHandle.IsValid() ? ReferenceHandleToCachedReference.Find(CurrentCachedOuterHandle) : nullptr;
341   Если (CachedOuterPtr)
343     Если (CachedOuterPtr->Object.Get() != CurrentOuter)
345       Возвращает false
347     Если (!(CurrentCachedOuterHandle.IsDynamic() && CachedOuterPtr->RelativePath.IsValid()))
349       Выходит из ближайшего цикла или switch — break;
351     Записывает в CurrentOuter значение CurrentOuter ? CurrentOuter->GetOuter() : nullptr
352     Записывает в CurrentCachedOuterHandle значение CachedOuterPtr->OuterNetRefHandle
354   Иначе
356     Возвращает !CurrentCachedOuterHandle.IsValid()
359 Возвращает true
```

<a id="sym-1490510"></a>

## UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 362 · function

```
bool UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceInternal(const UObject * Object,FNetObjectReference & OutReference,UReplicationSystem * ReplicationSystem)
```

AST с фрагментами · строки 362–595

```
364 Если (!IsValid(Object))
366   Возвращает false
369 Объявляет — FStringTokenStore* LocalStringTokenStore = ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
371 Вызывает CA_ASSUME(Object != nullptr)
373 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
373 Операция — ;
376 Если (FNetRefHandle* RefHandlePtr = ObjectToNetReferenceHandle.Find(Object))
379   Объявляет — const FNetRefHandle RefHandle = *RefHandlePtr;
382   Если (FCachedNetObjectReference* CachedObjectPtr = ReferenceHandleToCachedReference.Find(RefHandle))
384     Объявляет — FCachedNetObjectReference& CachedObject = *CachedObjectPtr;
385     Если (CachedObject.Object.Get() == Object)
387       Объявляет — const bool bOuterChainValid = !bIrisVerifyOuterForStaleDynamicReferences || IsCachedOuterChainValid(Object, RefHandle, CachedObject);
389       Если (bOuterChainValid)
391         Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::CreateObjectReferenceHandle Found existing %s for ObjectPath %s Object: %s (0x%p), OuterNetRefHandle: %s"), *CachedObject.NetRefHandle.ToString(), ToCStr(Object->GetPathName()), *GetNameSafe(Object), Object, *CachedObject.OuterNetRefHandle.ToString())
393         Записывает в OutReference значение MakeNetObjectReference(CachedObject)
395         Возвращает true
399     Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::CreateObjectReferenceHandle Removed %s from ObjectToNetReferenceHandle due to stale cache. Cached Object (0x%p).  New object %s (0x%p)"), *CachedObject.NetRefHandle.ToString(), CachedObject.ObjectKey, *GetNameSafe(Object), Object)
402     Вызывает ObjectToNetReferenceHandle.Remove(CachedObject.ObjectKey)
403     Вызывает ObjectToNetReferenceHandle.Remove(Object)
404     Записывает в RefHandlePtr значение nullptr
406     Если (RefHandle.IsStatic())
408       Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::CreateObjectReferenceHandle clearing stale cache for static handle %s. Cached Object (0x%p).  New object %s (0x%p)"), *CachedObject.NetRefHandle.ToString(), CachedObject.ObjectKey, *GetNameSafe(Object), Object)
413       Записывает в CachedObject.ObjectKey значение nullptr
414       Записывает в CachedObject.Object значение nullptr
417     Иначе
419       Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::CreateObjectReferenceHandle removing cache for handle %s. Cached Object (0x%p). New object %s (0x%p)"), *CachedObject.NetRefHandle.ToString(), CachedObject.ObjectKey, *GetNameSafe(Object), Object)
422       Вызывает ReferenceHandleToCachedReference.Remove(RefHandle)
425   Иначе
427     Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ObjectReferenceCache::CreateObjectReferenceInternal removed %s from ObjectToNetReferenceHandle due to mismatch with cache. Object %s (0x%p) "), *RefHandle.ToString(), *GetNameSafe(Object), Object)
428     Вызывает ObjectToNetReferenceHandle.Remove(Object)
429     Записывает в RefHandlePtr значение nullptr
434 Ветка препроцессора — #if WITH_EDITOR
435   Объявляет — const UPackage* ObjectPackage = Object->GetPackage();
436   Если (ObjectPackage->HasAnyPackageFlags(PKG_PlayInEditor))
438     Объявляет — const int32 ReplicationSystemPIEInstanceID = ReplicationSystem->GetPIEInstanceID();
439     Объявляет — const int32 ObjectPIEInstanceID = ObjectPackage->GetPIEInstanceID();
441     Если (!ensureMsgf(ReplicationSystemPIEInstanceID == ObjectPIEInstanceID, TEXT("FObjectRefereceCache::CreateObjectReferenceInternal: Object %s is not supported since its PIE InstanceID: %d differs from the one of the NetDriver's world PIE InstanceID: %d, it will replicate as an invalid reference."), *GetPathNameSafe(Object), ObjectPIEInstanceID, ReplicationSystemPIEInstanceID))
444       Возвращает false
450 Объявляет — const bool bIsFullNameStableForNetworking = Object->IsFullNameStableForNetworking();
451 Объявляет — const bool bIsStableForNetworking = Object->IsNameStableForNetworking();
452 Объявляет — const bool bIsDynamic = !bIsFullNameStableForNetworking;
453 Объявляет — const bool bIsStatic = !bIsDynamic;
456 Если (!(bIsFullNameStableForNetworking || Object->IsSupportedForNetworking()))
458   Возвращает false
462 Если (!IsAuthority())
465   Цикл — for (const UObject* Outer = Object; Outer != nullptr; Outer = Outer->GetOuter())
467     Если (FNetRefHandle* ReplicatedOuter = ObjectToNetReferenceHandle.Find(Outer))
469       Объявляет — FString RelativeObjectPath = Object->GetPathName(Outer);
470       Объявляет — constexpr bool bReading = false;
472       Вызывает RenamePathForPie(UE::Net::InvalidConnectionId, RelativeObjectPath, bReading, ReplicationSystem)
473       Записывает в OutReference значение MakeNetObjectReference(*ReplicatedOuter, LocalStringTokenStore->GetOrCreateToken(RelativeObjectPath))
475       Возвращает true
480   Если (bIsStatic)
482     Объявляет — FString ObjectPath = Object->GetPathName();
483     Объявляет — constexpr bool bReading = false;
485     Вызывает RenamePathForPie(UE::Net::InvalidConnectionId, ObjectPath, bReading, ReplicationSystem)
486     Записывает в OutReference значение MakeNetObjectReference(FNetRefHandle::GetInvalid(), LocalStringTokenStore->GetOrCreateToken(ObjectPath))
488     Возвращает true
492   Возвращает false
496 Объявляет — FNetRefHandle NetRefHandle;
498 Объявляет — FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
500 Если (ReplicationSystem->GetProxyType() == UE::Net::EProxyType::Frontend)
502   Объявляет — TSharedPtr<FObjectReferenceCache> SharedObjectReferenceCache = FReplicationSystemFactory::GetSharedObjectReferenceCache();
503   Если (!ensureMsgf(SharedObjectReferenceCache, TEXT("Failed initializing and retrieving the shared object reference cache.")))
505     Возвращает false
508   Объявляет — FNetRefHandle SharedNetRefHandle = SharedObjectReferenceCache->GetObjectReferenceHandleFromObject(Object);
509   Если (SharedNetRefHandle.IsValid())
511     Вызывает UE_LOGF(LogIris, Verbose, "ObjectReferenceCache::CreateObjectReferenceHandle Found a valid NetRefHandle %ls in the shared object reference cache for object %ls", *SharedNetRefHandle.ToString(), *Object->GetName())
512     Записывает в NetRefHandle значение NetRefHandleManager.MakeNetRefHandle(SharedNetRefHandle.GetId(), ReplicationSystem->GetId())
514   Иначе
516     Вызывает UE_LOGF(LogIris, Warning, "ObjectReferenceCache::CreateObjectReferenceHandle Unable to find a NetRefHandle for object %ls in the shared object reference cache.", *Object->GetName())
517     Возвращает false
520 Иначе
522   Если (ObjectToNetRefHandleSerial.IsBound())
524     Объявляет — TObjectPtr<const UObject> ObjectPtr(Object);
525     Объявляет — const uint64 Serial = ObjectToNetRefHandleSerial.Execute(ObjectPtr);
526     Записывает в NetRefHandle значение NetRefHandleManager.AllocateNetRefHandleFromSerial(Serial, bIsStatic)
528   Иначе
530     Записывает в NetRefHandle значение NetRefHandleManager.AllocateNetRefHandle(bIsStatic)
534 Вызывает check(NetRefHandle.IsValid())
536 Объявляет — FNetToken PathToken;
539 Если (bIsFullNameStableForNetworking || Object->IsNameStableForNetworking())
541   Объявляет — FString ObjectPath = Object->GetName();
542   Объявляет — constexpr bool bReading = false;
544   Вызывает RenamePathForPie(UE::Net::InvalidConnectionId, ObjectPath, bReading, ReplicationSystem)
546   Ветка препроцессора — #if WITH_EDITOR
547     Вызывает ensureMsgf(!ObjectPath.IsEmpty(), TEXT("NetworkRemapPath found %s to be an invalid name for %s. This object will not replicate!"), *Object->GetName(), *GetPathNameSafe(Object))
550   Записывает в PathToken значение LocalStringTokenStore->GetOrCreateToken(ObjectPath)
554 Объявляет — FCachedNetObjectReference CachedObject;
556 Записывает в CachedObject.Object значение MakeWeakObjectPtr(const_cast<UObject*>(Object))
557 Записывает в CachedObject.ObjectKey значение Object
558 Записывает в CachedObject.NetRefHandle значение NetRefHandle
559 Вызывает CachedObject.RelativePath.AssignToken(PathToken, { .ReplicationSystemId = ReplicationSystem->GetId(), .ConnectionId = InvalidConnectionId })
560 Записывает в CachedObject.OuterNetRefHandle значение CreateObjectReferenceHandle(Object->GetOuter(), ReplicationSystem)
561 Записывает в CachedObject.bIsPackage значение bIsStatic && !Object->GetOuter()
562 Записывает в CachedObject.bNoLoad значение !CanClientLoadObjectInternal(Object, bIsDynamic)
563 Записывает в CachedObject.bIgnoreWhenMissing значение !CachedObject.bNoLoad
564 Записывает в CachedObject.bIsPending значение false
565 Записывает в CachedObject.bIsBroken значение false
568 Вызывает check(CachedObject.bIsPackage == (Cast<UPackage>(Object) != nullptr))
570 Вызывает ReferenceHandleToCachedReference.Add(NetRefHandle, CachedObject)
571 Вызывает ObjectToNetReferenceHandle.Add(Object, NetRefHandle)
573 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
574   Если (NetRefHandle.IsValid())
576     Объявляет — TStringBuilder<512> Builder;
577     Вызывает Builder.Appendf(TEXT("Ref_%s"), PathToken.IsValid() ? LocalStringTokenStore->ResolveToken(PathToken) : ToCStr(Object->GetName()))
578     Вызывает UE_NET_TRACE_NETHANDLE_CREATED(NetRefHandle, CreatePersistentNetDebugName(Builder.ToString()), 0, IsAuthority() ? 1U : 0U)
582 Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::CreateObjectReferenceHandle Adding %s to ObjectToNetReferenceHandle and Cache for ObjectPath %s, Name: %s, Object (0x%p), OuterNetRefHandle: %s"), *CachedObject.NetRefHandle.ToString(), ToCStr(Object->GetPathName()), *GetNameSafe(Object), Object, *CachedObject.OuterNetRefHandle.ToString())
586 Записывает в OutReference значение MakeNetObjectReference(CachedObject)
588 Объявляет — const FNetRefHandle ReplicatedOuterHandle = GetFullyDynamicOuter(CachedObject);
589 Если (ReplicatedOuterHandle.IsValid())
591   Вызывает HandleToDynamicOuter.Add(ReplicatedOuterHandle, NetRefHandle)
594 Возвращает true
```

<a id="sym-1490511"></a>

## UE::Net::Private::FObjectReferenceCache::GetObjectReferenceHandleFromObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 597 · function

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::GetObjectReferenceHandleFromObject(const UObject * Object,EGetRefHandleFlags GetRefHandleFlags) const
```

AST с фрагментами · строки 597–635

```
599 Если (Object == nullptr)
601   Возвращает FNetRefHandle::GetInvalid()
605 Если (const FNetRefHandle* Reference = ObjectToNetReferenceHandle.Find(Object))
608   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
608   Операция — ;
609   Объявляет — const FCachedNetObjectReference* CachedObjectPtr = ReferenceHandleToCachedReference.Find(*Reference);
610   Если (CachedObjectPtr == nullptr)
612     Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::GetObjectReferenceHandleFromObject removed %s from ObjectToNetReferenceHandle due to ReferenceHandleToCachedReference not holding the handle. For Object %s (0x%p) "), *Reference->ToString(), *GetNameSafe(Object), Object)
613     Вызывает const_cast<TMap<const UObject*, FNetRefHandle>&>(ObjectToNetReferenceHandle).Remove(Object)
614     Возвращает FNetRefHandle::GetInvalid()
617   Объявляет — const FCachedNetObjectReference& CachedObject = *CachedObjectPtr;
619   Объявляет — const bool bEvenIfGarbage = EnumHasAnyFlags(GetRefHandleFlags, EGetRefHandleFlags::EvenIfGarbage);
620   Объявляет — const UObject* ExistingObject = CachedObject.Object.Get(bEvenIfGarbage);
621   Если (ExistingObject == Object)
623     Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::GetObjectReferenceHandleFromObject Found existing %s for Object %s, OuterNetRefHandle: %s"), *CachedObject.NetRefHandle.ToString(), ToCStr(Object->GetPathName()), *CachedObject.OuterNetRefHandle.ToString())
625     Возвращает *Reference
627   Иначе
629     Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::Found %s cached RefHandle %s for object %s (0x%p) but cache was holding an invalid object."), CachedObject.Object.IsStale() ? TEXT("Stale") : TEXT("UnResolved"), *CachedObject.NetRefHandle.ToString(), *GetNameSafe(Object), Object)
634 Возвращает FNetRefHandle::GetInvalid()
```

<a id="sym-1490512"></a>

## UE::Net::Private::FObjectReferenceCache::BindRemoteReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 637 · function

```
void UE::Net::Private::FObjectReferenceCache::BindRemoteReference(FNetRefHandle RefHandle,const UObject * Object)
```

AST · строки 637–688

```
640 Вызывает check(!IsAuthority())
641 Вызывает check(IsValid(Object))
642 Вызывает check(RefHandle.IsCompleteHandle())
644 Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("%hs: Binding Handle: %s to Object: %s (0x%p)" ), __FUNCTION__, *RefHandle.ToString(), *GetNameSafe(Object), Object)
645 Ветка препроцессора — #if UE_NET_VALIDATE_REFERENCECACHE
647   Если (FNetRefHandle* ExistingHandle = ObjectToNetReferenceHandle.Find(Object))
649     Если (FCachedNetObjectReference* ExistingCachedObject = ReferenceHandleToCachedReference.Find(*ExistingHandle))
651       Если (ExistingCachedObject->NetRefHandle != RefHandle)
653         Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("%hs: Detected conflicting Ref %s: Received: %s, Object: %s (0x%p)"), __FUNCTION__, *ExistingCachedObject->NetRefHandle.ToString(), *RefHandle.ToString(), *GetNameSafe(Object), Object)
655         Вызывает ensure(false)
662 Если (FCachedNetObjectReference* CacheObjectPtr = ReferenceHandleToCachedReference.Find(RefHandle))
664   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("%hs: Updating handle:%s to Object: %s (0x%p). Previous ptr: (0x%p)"), __FUNCTION__, *RefHandle.ToString(), *GetNameSafe(Object), Object, CacheObjectPtr->ObjectKey)
667   Записывает в CacheObjectPtr->Object значение MakeWeakObjectPtr(const_cast<UObject*>(Object))
668   Записывает в CacheObjectPtr->ObjectKey значение Object
671 Иначе
673   Вызывает LLM_SCOPE_BYTAG(Iris)
675   Объявляет — FCachedNetObjectReference CachedObject;
677   Записывает в CachedObject.Object значение MakeWeakObjectPtr(const_cast<UObject*>(Object))
678   Записывает в CachedObject.ObjectKey значение Object
679   Записывает в CachedObject.NetRefHandle значение RefHandle
680   Записывает в CachedObject.OuterNetRefHandle значение FNetRefHandle::GetInvalid()
682   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("%hs: Adding new cache entry for: %s with Object: %s (0x%p)."), __FUNCTION__, *RefHandle.ToString(), *GetNameSafe(Object), Object)
684   Вызывает ReferenceHandleToCachedReference.Add(RefHandle, CachedObject)
687 Вызывает ObjectToNetReferenceHandle.Add(Object, RefHandle)
```

<a id="sym-1490513"></a>

## UE::Net::Private::FObjectReferenceCache::AddPreRegisteredReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 690 · function

```
void UE::Net::Private::FObjectReferenceCache::AddPreRegisteredReference(FNetRefHandle RefHandle,const UObject * Object,UReplicationSystem * ReplicationSystem)
```

AST · строки 690–708

```
692 Если (!IsAuthority())
695   Объявляет — FNetRefHandle CompleteRefHandle = FNetRefHandleManager::MakeNetRefHandle(RefHandle.GetId(), ReplicationSystem->GetId());
697   Вызывает BindRemoteReference(CompleteRefHandle, Object)
698   Если (FCachedNetObjectReference* CacheObjectPtr = ReferenceHandleToCachedReference.Find(CompleteRefHandle))
700     Записывает в CacheObjectPtr->bIsPreRegistered значение true
703 Иначе
705   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("FObjectReferenceCache::AddPreRegisteredReference attempted to associate handle %s with object %s on the reference authority (server)."), *RefHandle.ToString(), *GetFullNameSafe(Object))
706   Вызывает ensureMsgf(false, TEXT("FObjectReferenceCache::AddPreRegisteredReference attempted to associate a handle with an object on the reference authority."))
```

<a id="sym-1490514"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 710 · function

```
void UE::Net::Private::FObjectReferenceCache::RemoveReference(FNetRefHandle RefHandle,const UObject * Object,bool & bOutInvalidatedTrackedSubObjectHandles)
```

AST · строки 710–817

```
712 Записывает в bOutInvalidatedTrackedSubObjectHandles значение false
715 Объявляет — const bool bIsDynamic = RefHandle.IsDynamic();
716 Если (!bIsDynamic)
718   Вызывает ensureMsgf(!bIsDynamic, TEXT("%hs not allowed on static handles: %s - %s"), __FUNCTION__, *RefHandle.ToString(), *GetNameSafe(Object))
719   Завершает вызов без значения
723 Объявляет — auto SafeRemoveObjectToRefHandleMapping = [this](const UObject* ObjectKeyToRemove, FNetRefHandle ExpectedRefHandle) { if (ObjectKeyToRemove) { // We create an iterator to avoid having to find the key twice TMap<const UObject*, FNetRefHandle>::TKeyIterator ObjectIt = ObjectToNetReferenceHandle.CreateKeyIterator(ObjectKeyToRemove); if (ObjectIt) { const FNetRefHandle ExistingRefHandle = ObjectIt.Value(); if (ExistingRefHandle == ExpectedRefHandle) { UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s removed from ObjectToNetReferenceHandle Object: (0x%p)."), *ExpectedRefHandle.ToString(), ObjectKeyToRemove); ObjectIt.RemoveCurrent(); } else { // If we have an existing handle associated with the Object that differs from the one stored in the cache it means that the client might have destroyed the instance without notifying the replication system // and reused the instance, if that is the case we just leave the association as it is UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: ExistingReference %s != RefHandle being removed: %s, Object: %s (0x%p) "), *(ExistingRefHandle.ToString()), *ExpectedRefHandle.ToString(), *GetNameSafe(ObjectKeyToRemove), ObjectKeyToRemove); } } else { UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s, Object: %s (0x%p). Skipped removing since ObjectToNetReferenceHandle had no entry"), *ExpectedRefHandle.ToString(), *GetNameSafe(ObjectKeyToRemove), ObjectKeyToRemove); } } };
754 Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s, Object: %s (0x%p)"), *RefHandle.ToString(), *GetNameSafe(Object), Object)
757 Объявляет — TMap<FNetRefHandle, FCachedNetObjectReference>::TKeyIterator It = ReferenceHandleToCachedReference.CreateKeyIterator(RefHandle);
758 Если (It)
760   Объявляет — FCachedNetObjectReference& CachedItemToRemove = It.Value();
761   Если (Object == nullptr)
764     Записывает в Object значение CachedItemToRemove.ObjectKey
766   Иначе
769     Вызывает ensureMsgf(CachedItemToRemove.ObjectKey == nullptr || Object == CachedItemToRemove.ObjectKey, TEXT("ObjectReferenceCache::RemoveReference: %s, Object 0x%p doesn't match cached reference 0x%p."), *RefHandle.ToString(), Object, CachedItemToRemove.ObjectKey)
777   Объявляет — TArray<FNetRefHandle, TInlineAllocator<16>> SubReferences;
778   Вызывает HandleToDynamicOuter.MultiFind(RefHandle, SubReferences)
779   Если (SubReferences.Num())
781     Перебор — for (FNetRefHandle SubRefHandle : SubReferences)
783       Если (FCachedNetObjectReference* SubObjectRef = ReferenceHandleToCachedReference.Find(SubRefHandle))
785         Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s invalidating subref %s. Object: %s Pointer: %p"), *RefHandle.ToString(), *SubRefHandle.ToString(), SubObjectRef->Object.Get() ? *SubObjectRef->Object->GetName() : TEXT("NULL"), SubObjectRef->ObjectKey)
790         Вызывает SafeRemoveObjectToRefHandleMapping(SubObjectRef->ObjectKey, SubRefHandle)
793         Записывает в SubObjectRef->ObjectKey значение nullptr
794         Вызывает SubObjectRef->Object.Reset()
797     Записывает в bOutInvalidatedTrackedSubObjectHandles значение true
801   Если (!CachedItemToRemove.RelativePath.IsValid())
803     Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s, Object: (0x%p). Destroying cache since Path is invalid (%s)"), *RefHandle.ToString(), Object, *CachedItemToRemove.RelativePath.ToString())
805     Вызывает It.RemoveCurrent()
807   Иначе
809     Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s, Object: (0x%p). Clearing cache reference to (0x%p)"), *RefHandle.ToString(), Object, CachedItemToRemove.ObjectKey)
811     Записывает в CachedItemToRemove.ObjectKey значение nullptr
812     Вызывает CachedItemToRemove.Object.Reset()
816 Вызывает SafeRemoveObjectToRefHandleMapping(Object, RefHandle)
```

<a id="sym-1490515"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveReference::__anonc6d1b41d0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 724 · function

```
UE::Net::Private::FObjectReferenceCache::RemoveReference::__anonc6d1b41d0102(const UObject* ObjectKeyToRemove, FNetRefHandle ExpectedRefHandle)
```

Лямбда AST · строки 724–752

```
723 Захват лямбды — [this]
725 Если (ObjectKeyToRemove)
728   Объявляет — TMap<const UObject*, FNetRefHandle>::TKeyIterator ObjectIt = ObjectToNetReferenceHandle.CreateKeyIterator(ObjectKeyToRemove);
729   Если (ObjectIt)
731     Объявляет — const FNetRefHandle ExistingRefHandle = ObjectIt.Value();
732     Если (ExistingRefHandle == ExpectedRefHandle)
734       Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s removed from ObjectToNetReferenceHandle Object: (0x%p)."), *ExpectedRefHandle.ToString(), ObjectKeyToRemove)
736       Вызывает ObjectIt.RemoveCurrent()
738     Иначе
742       Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: ExistingReference %s != RefHandle being removed: %s, Object: %s (0x%p) "), *(ExistingRefHandle.ToString()), *ExpectedRefHandle.ToString(), *GetNameSafe(ObjectKeyToRemove), ObjectKeyToRemove)
746   Иначе
748     Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::RemoveReference: %s, Object: %s (0x%p). Skipped removing since ObjectToNetReferenceHandle had no entry"), *ExpectedRefHandle.ToString(), *GetNameSafe(ObjectKeyToRemove), ObjectKeyToRemove)
```

<a id="sym-1490516"></a>

## UE::Net::Private::FObjectReferenceCache::GetObjectFromReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 819 · function

```
UObject * UE::Net::Private::FObjectReferenceCache::GetObjectFromReferenceHandle(FNetRefHandle RefHandle)
```

AST с фрагментами · строки 819–827

```
821 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
821 Операция — ;
822 Объявляет — FCachedNetObjectReference* CachedObject = ReferenceHandleToCachedReference.Find(RefHandle);
824 Объявляет — UObject* ResolvedObject = CachedObject ? CachedObject->Object.Get() : nullptr;
826 Возвращает ResolvedObject
```

<a id="sym-1490517"></a>

## UE::Net::Private::FObjectReferenceCache::GetPreRegisteredObjectFromReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 829 · function

```
UObject * UE::Net::Private::FObjectReferenceCache::GetPreRegisteredObjectFromReferenceHandle(FNetRefHandle RefHandle)
```

AST с фрагментами · строки 829–837

```
831 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
831 Операция — ;
832 Объявляет — FCachedNetObjectReference* CachedObject = ReferenceHandleToCachedReference.Find(RefHandle);
834 Объявляет — UObject* ResolvedObject = (CachedObject && CachedObject->bIsPreRegistered) ? CachedObject->Object.Get() : nullptr;
836 Возвращает ResolvedObject
```

<a id="sym-1490518"></a>

## UE::Net::Private::FObjectReferenceCache::IsNetRefHandleBroken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 839 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsNetRefHandleBroken(FNetRefHandle RefHandle,bool bMustBeRegistered) const
```

AST с фрагментами · строки 839–844

```
841 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
841 Операция — ;
842 Объявляет — const FCachedNetObjectReference* CacheObjectPtr = ReferenceHandleToCachedReference.Find(RefHandle);
843 Возвращает CacheObjectPtr ? CacheObjectPtr->bIsBroken : bMustBeRegistered
```

<a id="sym-1490519"></a>

## UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePreRegistered

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 846 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePreRegistered(FNetRefHandle RefHandle) const
```

AST с фрагментами · строки 846–851

```
848 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
848 Операция — ;
849 Объявляет — const FCachedNetObjectReference* CacheObjectPtr = ReferenceHandleToCachedReference.Find(RefHandle);
850 Возвращает CacheObjectPtr ? CacheObjectPtr->bIsPreRegistered : false
```

<a id="sym-1490520"></a>

## UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePending

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 853 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePending(FNetRefHandle NetRefHandle,const FPendingBatchHolder & PendingBatchHolder) const
```

AST с фрагментами · строки 853–881

```
856 Цикл с условием — while (NetRefHandle.IsValid())
859   Если (PendingBatchHolder.Contains(NetRefHandle))
861     Возвращает true
864   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
864   Операция — ;
865   Объявляет — const FCachedNetObjectReference* CacheObjectPtr = ReferenceHandleToCachedReference.Find(NetRefHandle);
867   Если (!CacheObjectPtr)
869     Возвращает false
872   Если (CacheObjectPtr->bIsPending)
874     Возвращает true
877   Записывает в NetRefHandle значение CacheObjectPtr->OuterNetRefHandle
880 Возвращает false
```

<a id="sym-1490521"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandleInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 883 · function

```
UObject * UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandleInternal(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext,bool & bOutMustBeMapped)
```

AST с фрагментами · строки 883–1225

```
885 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
885 Операция — ;
886 Объявляет — FCachedNetObjectReference* CacheObjectPtr = ReferenceHandleToCachedReference.Find(RefHandle);
888 Если (!CacheObjectPtr)
890   Записывает в bOutMustBeMapped значение false
891   Возвращает nullptr
894 Объявляет — UObject* Object = CacheObjectPtr->Object.Get();
896 Записывает в bOutMustBeMapped значение !CacheObjectPtr->bNoLoad
898 Если (Object != nullptr)
902   Ветка препроцессора — #if UE_NET_VALIDATE_REFERENCECACHE
909     Объявляет — FNetRefHandle* ExistingRefHandle = ObjectToNetReferenceHandle.Find(Object);
910     Если (ExistingRefHandle && *ExistingRefHandle != RefHandle)
912       Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ObjectReferenceCache::ResolveObjectRefererenceHandle detected potential conflicting references: %s and %s"), *RefHandle.ToString(), *(ExistingRefHandle->ToString()))
916   Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::ResolveObjectRefererenceHandle Found existing object for %s for Object: %s Pointer: 0x%p"), *RefHandle.ToString(), ToCStr(Object->GetPathName()), Object)
917   Возвращает Object
920 Если (CacheObjectPtr->bIsBroken)
924   Возвращает nullptr
927 Если (CacheObjectPtr->bIsPending)
930   Возвращает nullptr
934 Если (!CacheObjectPtr->RelativePath.IsValid())
937   Вызывает ensure(RefHandle.IsDynamic())
939   Возвращает nullptr
943 Объявляет — UObject* ObjOuter = nullptr;
945 Если (CacheObjectPtr->OuterNetRefHandle.IsValid())
948   Объявляет — FCachedNetObjectReference* OuterCacheObject = ReferenceHandleToCachedReference.Find(CacheObjectPtr->OuterNetRefHandle);
949   Если (OuterCacheObject == nullptr)
952     Если (CacheObjectPtr->OuterNetRefHandle.IsStatic())
954       Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Static outer not registered. FullPath: %ls", ToCStr(FullPath(RefHandle, ResolveContext)))
955       Записывает в CacheObjectPtr->bIsBroken значение 1
957     Возвращает nullptr
961   Если (OuterCacheObject->bIsBroken)
963     Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle:  Outer is broken. FullPath: %ls", ToCStr(FullPath(RefHandle, ResolveContext)))
964     Записывает в CacheObjectPtr->bIsBroken значение 1
966     Возвращает nullptr
970   Объявляет — bool bOuterMustBeMapped;
971   Записывает в ObjOuter значение ResolveObjectReferenceHandleInternal(CacheObjectPtr->OuterNetRefHandle, ResolveContext, bOuterMustBeMapped)
974   Если (ObjOuter == nullptr)
976     Возвращает nullptr
981 Объявляет — const uint32 TreatAsLoadedFlags = EPackageFlags::PKG_CompiledIn | EPackageFlags::PKG_PlayInEditor;
982 Вызывает check(!CacheObjectPtr->bIsPending)
984 Если (!ensure(ObjOuter == nullptr || ObjOuter->GetPackage()->IsFullyLoaded() || ObjOuter->GetPackage()->HasAnyPackageFlags(TreatAsLoadedFlags)))
986   Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Outer is null or package is not fully loaded. FullPath: %ls Outer: %ls", ToCStr(FullPath(RefHandle, ResolveContext)), *GetFullNameSafe(ObjOuter))
989 Объявляет — const TCHAR* ResolvedToken = CacheObjectPtr->RelativePath.ResolveToken();
991 Если (ResolvedToken == nullptr)
993   Возвращает nullptr
996 Объявляет — FString ObjectPath(ResolvedToken);
997 Объявляет — constexpr bool bReading = true;
998 Вызывает RenamePathForPie(ResolveContext.ConnectionId, ObjectPath, bReading, ResolveContext.ReplicationSystem)
1000 Ветка препроцессора — #if WITH_EDITOR
1001   Вызывает ensureMsgf(!ObjectPath.IsEmpty(), TEXT("NetworkRemapPath found %s to be an invalid name. This object will not be binded and replicated!"), ResolvedToken)
1004 Объявляет — const FName ObjectPathName(ObjectPath);
1007 Записывает в Object значение FindObjectFast<UObject>(ObjOuter, ObjectPathName)
1008 Ветка препроцессора — #if WITH_EDITOR
1010   Если (Object && Object->GetPackage()->IsDynamicPIEPackagePending())
1012     Записывает в Object значение nullptr
1017 Объявляет — const bool bIsPackage = CacheObjectPtr->bIsPackage;
1019 Если (Object == nullptr && !CacheObjectPtr->bNoLoad)
1021   Если (IsAuthority())
1024     Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Server re-loading object (might have been GC'd). FullPath: %ls", ToCStr(FullPath(RefHandle, ResolveContext)))
1027   Если (bIsPackage)
1035     Если (ShouldAsyncLoad() && !ResolveContext.bForceSyncLoad)
1037       Если (!PendingAsyncLoadRequests.Contains(ObjectPathName))
1039         Записывает в CacheObjectPtr->bIsPending значение true
1041         Вызывает StartAsyncLoadingPackage(*CacheObjectPtr, ObjectPathName, ResolveContext.AsyncLoadingPriority, RefHandle, false, ResolveContext.ReplicationSystem)
1042         Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("GetObjectFromRefHandle: Async loading package. Path: %s, %s"), *ObjectPath, *RefHandle.ToString())
1044       Иначе
1046         Вызывает ValidateAsyncLoadingPackage(*CacheObjectPtr, ObjectPathName, RefHandle)
1050       Возвращает nullptr
1052     Иначе
1055       Записывает в Object значение LoadPackage(nullptr, *ObjectPath, LOAD_None)
1058   Иначе
1065     Если (ShouldAsyncLoad() && !ResolveContext.bForceSyncLoad)
1067       Если (bIrisAllowAsyncReload)
1070         Объявляет — const bool bUseSubObjectDelimiter = ObjOuter->GetClass() != UPackage::StaticClass() && ObjOuter->GetOuter()->GetClass() == UPackage::StaticClass();
1071         Объявляет — FSoftObjectPath SoftPath(FString::Printf(TEXT("%s%c%s"), *ObjOuter->GetPathName(), bUseSubObjectDelimiter ? SUBOBJECT_DELIMITER_CHAR : TEXT('.'), *ObjectPath));
1073         Если (!PendingAsyncObjectLoadRequests.Contains(SoftPath))
1075           Записывает в CacheObjectPtr->bIsPending значение true
1076           Вызывает StartAsyncLoadingObject(*CacheObjectPtr, SoftPath, ResolveContext.AsyncLoadingPriority, RefHandle, ResolveContext.ReplicationSystem)
1077           Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("GetObjectFromRefHandle: Async loading object. Path: %s, %s"), *SoftPath.ToString(), *RefHandle.ToString())
1079         Иначе
1082           Вызывает PendingAsyncObjectLoadRequests[SoftPath].Merge(RefHandle)
1083           Записывает в CacheObjectPtr->bIsPending значение true
1084           Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("GetObjectFromRefHandle: Already async loading object. Path: %s, %s"), *SoftPath.ToString(), *RefHandle.ToString())
1086         Возвращает nullptr
1088       Иначе
1090         Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Forced blocking load. Path: %ls, %ls", *ObjectPath, *RefHandle.ToString())
1094     Записывает в Object значение StaticLoadObject(UObject::StaticClass(), ObjOuter, *ObjectPath, nullptr, LOAD_NoWarn)
1098 Если (Object == nullptr)
1100   Если (!CacheObjectPtr->bIgnoreWhenMissing)
1102     Записывает в CacheObjectPtr->bIsBroken значение 1
1103     Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Failed to resolve. FullPath: %ls", ToCStr(FullPath(RefHandle, ResolveContext)))
1106   Возвращает nullptr
1109 Если (bIsPackage)
1111   Объявляет — UPackage* Package = Cast<UPackage>(Object);
1113   Если (Package == nullptr)
1116     Записывает в CacheObjectPtr->bIsBroken значение true
1117     Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Object is not a package but should be! Path: %ls, NetRefHandle: %ls", *ObjectPath, *RefHandle.ToString() )
1118     Возвращает nullptr
1121   Если (!Package->IsFullyLoaded() && !Package->HasAnyPackageFlags(TreatAsLoadedFlags))
1124     Если (ShouldAsyncLoad() && !ResolveContext.bForceSyncLoad && Package->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
1127       Вызывает StartAsyncLoadingPackage(*CacheObjectPtr, ObjectPathName, ResolveContext.AsyncLoadingPriority, RefHandle, true, ResolveContext.ReplicationSystem)
1128       Вызывает UE_LOGF(LogIrisReferences, Verbose, "GetObjectFromRefHandle: Listening to existing async load. Path: %ls, NetRefHandle: %ls", *ObjectPath, *RefHandle.ToString())
1130     Иначе
1130       Если (/*!GbNetCheckNoLoadPackages ||*/ !CacheObjectPtr->bNoLoad)
1133         Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ObjectReferenceCache::GetObjectFromRefHandle Blocking load of %s, %s"), ToCStr(ObjectPath), *RefHandle.ToString())
1134         Записывает в Object значение LoadPackage(nullptr, ToCStr(ObjectPath), LOAD_None)
1136       Иначе
1138         Возвращает nullptr
1143 Объявляет — UObjectReplicationBridge* ReplicationBridge = ResolveContext.ReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>();
1144 Если (Object && !ReplicationBridge->ObjectContainerHasFinishedLoading(Object))
1146   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("GetObjectFromRefHandle: Forcing object to NULL since container is not loaded yet. Object: %s" ), *Object->GetFullName())
1148   Возвращает nullptr
1152 Если (!Object)
1154   Если (!CacheObjectPtr->bIgnoreWhenMissing)
1156     Записывает в CacheObjectPtr->bIsBroken значение 1
1157     Вызывает UE_LOGF(LogIris, Error, "GetObjectFromRefHandle: Failed to resolve. FullPath: %ls non existing", ToCStr(FullPath(RefHandle, ResolveContext)))
1159   Возвращает nullptr
1162 Если (!IsValid(Object))
1164   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("GetObjectFromRefHandle: Resolved object Pointer: %p that is not valid? FullPath: %s"), Object, ToCStr(FullPath(RefHandle, ResolveContext)))
1167 Записывает в CacheObjectPtr->Object значение MakeWeakObjectPtr(Object)
1168 Записывает в CacheObjectPtr->ObjectKey значение Object
1171 Объявляет — FNetRefHandle CompleteRefHandle = FNetRefHandleManager::MakeNetRefHandle(RefHandle.GetId(), ResolveContext.ReplicationSystem->GetId());
1180 Объявляет — bool bShouldAssign = true;
1181 Объявляет — FNetRefHandle* ExistingHandle = ObjectToNetReferenceHandle.Find(Object);
1182 Если (ExistingHandle && (*ExistingHandle != CompleteRefHandle))
1184   Если (FCachedNetObjectReference* ExistingCachedObjectPtr = ReferenceHandleToCachedReference.Find(*ExistingHandle))
1186     Объявляет — FCachedNetObjectReference& ExistingCachedObject = *ExistingCachedObjectPtr;
1187     Если (ExistingCachedObject.Object.IsStale())
1189       Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("Invalidating object for Stale Ref %s with %s as the object has been reused"), *ExistingCachedObject.NetRefHandle.ToString(), *CompleteRefHandle.ToString())
1191     Иначе
1191       Если (ExistingCachedObject.Object.HasSameIndexAndSerialNumber(CacheObjectPtr->Object))
1193         Записывает в bShouldAssign значение CompleteRefHandle.GetId() > (*ExistingHandle).GetId()
1194         Если (bShouldAssign)
1196           Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("Invalidating object for conflicting Ref %s with %s"), *ExistingCachedObject.NetRefHandle.ToString(), *CompleteRefHandle.ToString())
1200   Иначе
1202     Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ObjectReferenceCache::ResolveObjectReferenceHandleInternal removed %s from ObjectToNetReferenceHandle due to mismatch with cache. Object %s (0x%p) "), *ExistingHandle->ToString(), *GetNameSafe(Object), Object)
1203     Вызывает ObjectToNetReferenceHandle.Remove(Object)
1204     Записывает в ExistingHandle значение nullptr
1208 Вызывает LLM_SCOPE_BYTAG(Iris)
1210 Если (bShouldAssign)
1212   Вызывает ObjectToNetReferenceHandle.Add(Object, CompleteRefHandle)
1213   Вызывает UE_NET_TRACE_NETHANDLE_CREATED(CompleteRefHandle, CreatePersistentNetDebugName(ResolvedToken), 0, IsAuthority() ? 1U : 0U)
1215   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::ResolveObjectReferenceHandleInternal Adding %s Object %s (0x%p) to ObjectToNetReferenceHandle"), *CompleteRefHandle.ToString(), *GetNameSafe(Object), Object)
1219 Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::ResolveObjectRefererenceHandle %s for ObjectPath: %s Object %s (0x%p)"), *RefHandle.ToString(), ToCStr(Object->GetPathName()), *GetNameSafe(Object), Object)
1222 Вызывает UpdateTrackedQueuedBatchObjectReference(CompleteRefHandle, Object)
1224 Возвращает Object
```

<a id="sym-1490522"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1227 · function

```
ENetObjectReferenceResolveResult UE::Net::Private::FObjectReferenceCache::ResolveObjectReference(const FNetObjectReference & Reference,const FNetObjectResolveContext & ResolveContext,UObject * & OutResolvedObject)
```

AST · строки 1227–1314

```
1229 Объявляет — UObject* ResolvedObject = nullptr;
1230 Объявляет — bool bMustBeMapped = false;
1232 Если (Reference.PathToken.IsValid())
1234   Объявляет — FStringTokenStore* LocalStringTokenStore = ResolveContext.ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1237   Объявляет — const TCHAR* ResolvedToken = LocalStringTokenStore->ResolveRemoteToken(Reference.PathToken, *ResolveContext.RemoteNetTokenStoreState);
1238   Если (ResolvedToken)
1240     Объявляет — FString ObjectPath(ResolvedToken);
1241     Объявляет — constexpr bool bReading = true;
1242     Вызывает RenamePathForPie(ResolveContext.ConnectionId, ObjectPath, bReading, ResolveContext.ReplicationSystem)
1245     Если (Reference.GetRefHandle().IsValid())
1247       Объявляет — UObject* ReplicatedOuter = nullptr;
1249       Если (ReplicatedOuter == nullptr)
1251         Объявляет — bool bLocalMustBeMapped = false;
1252         Записывает в ReplicatedOuter значение ResolveObjectReferenceHandleInternal(Reference.GetRefHandle(), ResolveContext, bLocalMustBeMapped)
1255       Если (ReplicatedOuter == nullptr && NetRefHandleSerialToObject.IsBound())
1257         Объявляет — const uint64 Serial = Reference.GetRefHandle().GetSerial();
1258         Записывает в ReplicatedOuter значение NetRefHandleSerialToObject.Execute(Serial)
1261       Записывает в ResolvedObject значение ReplicatedOuter ? StaticFindObject(UObject::StaticClass(), ReplicatedOuter, ToCStr(ObjectPath), EFindObjectFlags::None) : nullptr
1263       Если (ResolvedObject == nullptr)
1265         Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ResolveObjectReference Failed to resolve clientassigned ref: %s due to not finding object with relative path %s."), *Reference.ToString(), *ObjectPath)
1268     Иначе
1270       Записывает в ResolvedObject значение StaticFindObject(UObject::StaticClass(), nullptr, *ObjectPath, EFindObjectFlags::None)
1273       Если (ResolvedObject == nullptr)
1275         Объявляет — FPackagePath Path = FPackagePath::FromPackageNameChecked(FPackageName::ObjectPathToPackageName(ObjectPath));
1276         Если (UPackage* LoadedPackage = LoadPackage(nullptr, Path, LOAD_None))
1278           Записывает в ResolvedObject значение StaticFindObject(UObject::StaticClass(), nullptr, *ObjectPath, EFindObjectFlags::None)
1282       Если (ResolvedObject == nullptr)
1284         Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ResolveObjectReference Failed to resolve clientassigned ref: due to not finding object with path %s."), *ObjectPath)
1288   Иначе
1290     Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ResolveObjectReference Failed to resolve clientassigned ref: %s due to missing token:"), *Reference.ToString())
1293 Иначе
1295   Записывает в ResolvedObject значение ResolveObjectReferenceHandleInternal(Reference.GetRefHandle(), ResolveContext, bMustBeMapped)
1297   Если (ResolvedObject == nullptr && Reference.GetRefHandle().IsValid() && NetRefHandleSerialToObject.IsBound())
1299     Объявляет — const uint64 Serial = Reference.GetRefHandle().GetSerial();
1300     Записывает в ResolvedObject значение NetRefHandleSerialToObject.Execute(Reference.GetRefHandle().GetSerial())
1304 Объявляет — ENetObjectReferenceResolveResult Result = ENetObjectReferenceResolveResult::None;
1305 Если (!ResolvedObject && Reference.IsValid())
1307   Обновляет Result операцией |= с ENetObjectReferenceResolveResult::HasUnresolvedReferences
1308   Обновляет Result операцией |= с bMustBeMapped ? ENetObjectReferenceResolveResult::HasUnresolvedMustBeMappedReferences : ENetObjectReferenceResolveResult::None
1311 Записывает в OutResolvedObject значение ResolvedObject
1313 Возвращает Result
```

<a id="sym-1490523"></a>

## UE::Net::Private::FObjectReferenceCache::GetReplicatedOuter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1317 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetReplicatedOuter(const FNetObjectReference & Reference,UReplicationSystem * ReplicationSystem) const
```

AST с фрагментами · строки 1317–1341

```
1319 Если (!Reference.IsValid())
1321   Возвращает FNetObjectReference()
1324 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1324 Операция — ;
1325 Объявляет — const FCachedNetObjectReference* CachedObject = ReferenceHandleToCachedReference.Find(Reference.GetRefHandle());
1326 Объявляет — FNetRefHandle OuterNetRefHandle = CachedObject ? CachedObject->OuterNetRefHandle : FNetRefHandle::GetInvalid();
1328 Цикл с условием — while (OuterNetRefHandle.IsValid())
1330   Объявляет — FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
1331   Если (NetRefHandleManager.GetInternalIndex(OuterNetRefHandle))
1333     Возвращает FNetObjectReference(OuterNetRefHandle)
1336   Записывает в CachedObject значение ReferenceHandleToCachedReference.Find(OuterNetRefHandle)
1337   Записывает в OuterNetRefHandle значение CachedObject ? CachedObject->OuterNetRefHandle : FNetRefHandle::GetInvalid()
1338 Операция — ;
1340 Возвращает FNetObjectReference()
```

<a id="sym-1490524"></a>

## UE::Net::Private::FObjectReferenceCache::GetFullyDynamicOuter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1343 · function

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::GetFullyDynamicOuter(const FCachedNetObjectReference & Reference) const
```

AST с фрагментами · строки 1343–1365

```
1345 Если (!Reference.NetRefHandle.IsDynamic() || !Reference.RelativePath.IsValid())
1347   Возвращает FNetRefHandle::GetInvalid()
1350 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1350 Операция — ;
1351 Объявляет — const FCachedNetObjectReference* CachedObject = &Reference;
1352 Цикл с условием — while (CachedObject && CachedObject->NetRefHandle.IsDynamic())
1354   Если (CachedObject->RelativePath.IsValid())
1356     Записывает в CachedObject значение ReferenceHandleToCachedReference.Find(CachedObject->OuterNetRefHandle)
1358   Иначе
1360     Возвращает CachedObject->NetRefHandle
1364 Возвращает FNetRefHandle::GetInvalid()
```

<a id="sym-1490525"></a>

## UE::Net::Private::FObjectReferenceCache::GetNumObjectsWithTrackedSubObjectHandles

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1367 · function

```
uint32 UE::Net::Private::FObjectReferenceCache::GetNumObjectsWithTrackedSubObjectHandles() const
```

AST · строки 1367–1370

```
1369 Возвращает (uint32)HandleToDynamicOuter.Num()
```

<a id="sym-1490526"></a>

## UE::Net::Private::FObjectReferenceCache::GetTrackedSubObjectHandles

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1372 · function

```
void UE::Net::Private::FObjectReferenceCache::GetTrackedSubObjectHandles(FNetRefHandle ReplicatedObjectHandle,TArray<FNetRefHandle> & OutSubObjectHandles) const
```

AST с фрагментами · строки 1372–1376

```
1374 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1374 Операция — ;
1375 Вызывает HandleToDynamicOuter.MultiFind(ReplicatedObjectHandle, OutSubObjectHandles)
```

<a id="sym-1490527"></a>

## UE::Net::Private::FObjectReferenceCache::MarkTrackedSubObjectHandlesForEviction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1378 · function

```
void UE::Net::Private::FObjectReferenceCache::MarkTrackedSubObjectHandlesForEviction(FInternalNetRefIndex ObjectIndex,FNetRefHandle ReplicatedObjectHandle)
```

AST с фрагментами · строки 1378–1387

```
1380 Если (!bIrisEvictTrackedReferencesWithDynamicOuterFromCache)
1382   Завершает вызов без значения
1385 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1385 Операция — ;
1386 Вызывает DynamicHandlesToEvictFromCache.Add(ObjectIndex, ReplicatedObjectHandle)
```

<a id="sym-1490528"></a>

## UE::Net::Private::FObjectReferenceCache::OnInternalNetRefIndicesFreed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1389 · function

```
void UE::Net::Private::FObjectReferenceCache::OnInternalNetRefIndicesFreed(const TConstArrayView<FInternalNetRefIndex> & FreedIndices)
```

AST с фрагментами · строки 1389–1416

```
1391 Если (!bIrisEvictTrackedReferencesWithDynamicOuterFromCache)
1393   Завершает вызов без значения
1396 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1396 Операция — ;
1397 Перебор — for (const FInternalNetRefIndex ObjectIndex : FreedIndices)
1399   Объявляет — FNetRefHandle HandleWithDynamicReferences;
1400   Если (DynamicHandlesToEvictFromCache.RemoveAndCopyValue(ObjectIndex, HandleWithDynamicReferences))
1403     Объявляет — TArray<FNetRefHandle, TInlineAllocator<16>> SubReferences;
1404     Вызывает HandleToDynamicOuter.MultiFind(HandleWithDynamicReferences, SubReferences)
1405     Если (SubReferences.Num())
1407       Перебор — for (FNetRefHandle SubRefHandle : SubReferences)
1409         Вызывает ReferenceHandleToCachedReference.Remove(SubRefHandle)
1410         Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::OnInternalNetRefIndicesFreed: Evicting invalidating subref %s.from cache"), *SubRefHandle.ToString())
1412       Вызывает HandleToDynamicOuter.Remove(HandleWithDynamicReferences)
```

<a id="sym-1490529"></a>

## UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1418 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference(const UObject * Instance,UReplicationSystem * ReplicationSystem)
```

AST · строки 1418–1424

```
1420 Объявляет — FNetObjectReference ObjectReference;
1421 Вызывает CreateObjectReferenceInternal(Instance, ObjectReference, ReplicationSystem)
1423 Возвращает ObjectReference
```

<a id="sym-1490530"></a>

## UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1426 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference(const FString & ObjectPath,const UObject * Outer,UReplicationSystem * ReplicationSystem)
```

AST с фрагментами · строки 1426–1470

```
1429 Если (!IsAuthority())
1431   Возвращает FNetObjectReference()
1435 Объявляет — FNetObjectReference OutReference;
1437 Объявляет — const bool bIsStatic = true;
1438 Объявляет — FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
1439 Объявляет — FNetRefHandle RefHandle = NetRefHandleManager.AllocateNetRefHandle(bIsStatic);
1441 Если (RefHandle.IsValid())
1443   Вызывает LLM_SCOPE_BYTAG(Iris)
1445   Объявляет — FStringTokenStore* LocalStringTokenStore = ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1448   Объявляет — FCachedNetObjectReference CachedObject;
1450   Записывает в CachedObject.ObjectKey значение nullptr
1451   Записывает в CachedObject.NetRefHandle значение RefHandle
1452   Вызывает CachedObject.RelativePath.AssignToken(LocalStringTokenStore->GetOrCreateToken(ObjectPath), { .ReplicationSystemId = ReplicationSystem->GetId(), .ConnectionId = InvalidConnectionId })
1453   Записывает в CachedObject.OuterNetRefHandle значение CreateObjectReferenceHandle(Outer, ReplicationSystem)
1454   Записывает в CachedObject.bIsPackage значение 0U
1455   Записывает в CachedObject.bNoLoad значение 1U
1456   Записывает в CachedObject.bIgnoreWhenMissing значение 1U
1457   Записывает в CachedObject.bIsPending значение 0U
1458   Записывает в CachedObject.bIsBroken значение 0U
1460   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1460   Операция — ;
1461   Вызывает ReferenceHandleToCachedReference.Add(RefHandle, CachedObject)
1463   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::GetOrCreateObjectReference(FromPath) Added cache for %s for Object: %s, OuterHandle %s OuterObject: %s (0x%p)"), *CachedObject.NetRefHandle.ToString(), ToCStr(ObjectPath), *CachedObject.OuterNetRefHandle.ToString(), *GetNameSafe(Outer), Outer)
1467 Записывает в OutReference значение FNetObjectReference(RefHandle)
1469 Возвращает OutReference
```

<a id="sym-1490531"></a>

## UE::Net::Private::FObjectReferenceCache::WriteFullReferenceInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1472 · function

```
void UE::Net::Private::FObjectReferenceCache::WriteFullReferenceInternal(FNetSerializationContext & Context,const FNetObjectReference & Ref) const
```

AST с фрагментами · строки 1472–1522

```
1474 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
1475 Объявляет — const FNetRefHandle RefHandle = Ref.GetRefHandle();
1477 Вызывает UE_NET_TRACE_OBJECT_SCOPE(RefHandle, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1479 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1479 Операция — ;
1482 Объявляет — const FCachedNetObjectReference* CachedObject = RefHandle.IsValid() ? ReferenceHandleToCachedReference.Find(RefHandle) : nullptr;
1484 Если (!CachedObject)
1486   Вызывает UE_CLOGF(RefHandle.IsValid(), LogIrisReferences, Log, "ObjectReferenceCache::WriteFullReference Trying to write Stale handle, %ls", *RefHandle.ToString())
1488   Вызывает WriteNetRefHandle(Context, FNetRefHandle::GetInvalid())
1489   Завершает вызов без значения
1493 Вызывает WriteNetRefHandle(Context, RefHandle)
1495 Объявляет — const bool bHasPath = CachedObject->RelativePath.IsValid();
1497 Объявляет — FNetExportContext* ExportContext = Context.GetExportContext();
1500 Объявляет — const bool bMustExport = bHasPath && IsAuthority() && (!ExportContext || !ExportContext->IsExported(RefHandle));
1502 Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::WriteFullReferenceInternal Auth: %u %s, Outer: %s Export: %u"), IsAuthority() ? 1U : 0U, *CachedObject->NetRefHandle.ToString(), *CachedObject->OuterNetRefHandle.ToString(), bMustExport ? 1U : 0U)
1504 Если (Writer->WriteBool(bMustExport))
1507   Вызывает Writer->WriteBits(CachedObject->bNoLoad, 1U)
1509   Если (Writer->WriteBool(bHasPath))
1512     Вызывает CachedObject->RelativePath.WriteNetToken(Context)
1513     Вызывает CachedObject->RelativePath.ConditionalWriteNetTokenData(Context, ExportContext)
1514     Вызывает WriteFullReferenceInternal(Context, FNetObjectReference(CachedObject->OuterNetRefHandle))
1517   Если (ExportContext)
1519     Вызывает ExportContext->AddExported(RefHandle)
```

<a id="sym-1490532"></a>

## UE::Net::Private::FObjectReferenceCache::ReadFullReferenceInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1524 · function

```
void UE::Net::Private::FObjectReferenceCache::ReadFullReferenceInternal(FNetSerializationContext & Context,FNetObjectReference & OutObjectRef,uint32 RecursionCount)
```

AST · строки 1524–1657

```
1526 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
1528 Если (RecursionCount > INTERNAL_READ_REF_RECURSION_LIMIT)
1530   Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("ReadFullReferenceInternal: Hit recursion limit."))
1531   Вызывает Context.SetError(GNetError_InternalError)
1532   Записывает в OutObjectRef значение FNetObjectReference()
1534   Завершает вызов без значения
1537 Вызывает UE_NET_TRACE_NAMED_OBJECT_SCOPE(ReferenceScope, FNetRefHandle::GetInvalid(), *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1539 Объявляет — const FNetRefHandle NetRefHandle = ReadNetRefHandle(Context);
1541 Если (!NetRefHandle.IsValid())
1543   Записывает в OutObjectRef значение FNetObjectReference()
1544   Завершает вызов без значения
1547 Объявляет — const bool bIsExported = Reader->ReadBool();
1548 Если (Reader->IsOverflown())
1550   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadFullReferenceInternal: Bitstream overflow"))
1551   Вызывает Context.SetError(GNetError_BitStreamOverflow)
1552   Записывает в OutObjectRef значение FNetObjectReference()
1553   Завершает вызов без значения
1556 Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::ReadFullReferenceInternal Auth: %u %s, IsExported: %u"), IsAuthority() ? 1U : 0U, *NetRefHandle.ToString(), bIsExported ? 1U : 0U)
1559 Объявляет — uint8 bNoLoad = NetRefHandle.IsDynamic();
1562 Объявляет — FNetObjectReference OuterRef;
1563 Объявляет — FNetToken RelativePath;
1566 Если (bIsExported)
1569   Записывает в bNoLoad значение Reader->ReadBits(1U) & 1
1570   Если (Reader->IsOverflown())
1572     Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadFullReferenceInternal: Bitstream overflow"))
1573     Вызывает Context.SetError(GNetError_BitStreamOverflow)
1574     Записывает в OutObjectRef значение FNetObjectReference()
1575     Завершает вызов без значения
1578   Если (Reader->ReadBool())
1580     Объявляет — FStringTokenStore* LocalStringTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1581     Записывает в RelativePath значение LocalStringTokenStore->ReadNetToken(Context)
1582     Объявляет — FNetTokenStore* LocalNetTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore();
1583     Вызывает LocalNetTokenStore->ConditionalReadNetTokenData(Context, RelativePath)
1584     Вызывает ReadFullReferenceInternal(Context, OuterRef, RecursionCount + 1U)
1588 Если (Reader->IsOverflown())
1590   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadFullReferenceInternal: Bitstream overflow"))
1591   Вызывает Context.SetError(GNetError_BitStreamOverflow)
1592   Записывает в OutObjectRef значение FNetObjectReference()
1593   Завершает вызов без значения
1596 Вызывает UE_NET_TRACE_SET_SCOPE_OBJECTID(ReferenceScope, NetRefHandle)
1599 Если (const FCachedNetObjectReference* CachedObject = ReferenceHandleToCachedReference.Find(NetRefHandle))
1601   Объявляет — FNetTokenResolveContext ReceivedTokenContext = Context.GetInternalContext()->ReplicationSystem->GetNetTokenResolveContext(Context.GetLocalConnectionId());
1604   Вызывает check(!bIsExported || ((CachedObject->NetRefHandle == NetRefHandle && CachedObject->RelativePath.IsEqualToToken(RelativePath, ReceivedTokenContext) && CachedObject->OuterNetRefHandle == OuterRef.GetRefHandle()) || (NetRefHandle.IsDynamic() && (NetRefHandle == CachedObject->NetRefHandle))))
1607   Записывает в OutObjectRef значение FNetObjectReference(NetRefHandle)
1609   Завершает вызов без значения
1611 Иначе
1613   Если (!(bIsExported || NetRefHandle.IsDynamic()))
1615     Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ObjectReferenceCache::ReadFullReferenceInternal Fail reading %s IsExported:%u"), *NetRefHandle.ToString(), bIsExported ? 1U : 0U)
1616     Вызывает Context.SetError(GNetError_InvalidNetHandle)
1617     Завершает вызов без значения
1622 Если (!IsAuthority())
1625   Объявляет — FCachedNetObjectReference CachedObject;
1627   Объявляет — FSharedStringNetToken::FTokenSource TokenSource = { .ReplicationSystemId = Context.GetInternalContext()->ReplicationSystem->GetId(), .ConnectionId = Context.GetLocalConnectionId() };
1633   Записывает в CachedObject.ObjectKey значение nullptr
1634   Записывает в CachedObject.NetRefHandle значение NetRefHandle
1635   Вызывает CachedObject.RelativePath.AssignToken(RelativePath, TokenSource)
1636   Записывает в CachedObject.OuterNetRefHandle значение OuterRef.GetRefHandle()
1637   Записывает в CachedObject.bIsPackage значение NetRefHandle.IsStatic() && !OuterRef.GetRefHandle().IsValid()
1638   Записывает в CachedObject.bNoLoad значение bNoLoad
1639   Записывает в CachedObject.bIsBroken значение false
1640   Записывает в CachedObject.bIsPending значение false
1641   Записывает в CachedObject.bIgnoreWhenMissing значение bNoLoad
1643   Вызывает ReferenceHandleToCachedReference.Add(NetRefHandle, CachedObject)
1645   Вызывает UE_LOG_REFERENCECACHE(Verbose, TEXT("ObjectReferenceCache::ReadFullReferenceInternal Added cache for %s for Object: %s, OuterHandle %s"), *CachedObject.NetRefHandle.ToString(), *RelativePath.ToString(), *OuterRef.GetRefHandle().ToString())
1649   Объявляет — const FNetRefHandle DynamicOuterHandle = GetFullyDynamicOuter(CachedObject);
1650   Если (DynamicOuterHandle.IsValid())
1652     Вызывает HandleToDynamicOuter.Add(DynamicOuterHandle, NetRefHandle)
1656 Записывает в OutObjectRef значение FNetObjectReference(NetRefHandle)
```

<a id="sym-1490533"></a>

## UE::Net::Private::FObjectReferenceCache::ReadFullReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1659 · function

```
void UE::Net::Private::FObjectReferenceCache::ReadFullReference(FNetSerializationContext & Context,FNetObjectReference & OutRef)
```

AST · строки 1659–1713

```
1661 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
1663 Вызывает UE_NET_TRACE_SCOPE(FullNetObjectReference, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
1664 Вызывает LLM_SCOPE_BYTAG(Iris)
1667 Если (const bool bIsClientAssignedReference = Reader->ReadBool())
1669   Вызывает UE_NET_TRACE_SCOPE(ClientAssigned, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1671   Объявляет — FNetTokenStore* LocalNetTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore();
1672   Объявляет — FStringTokenStore* LocalStringTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1674   Объявляет — const FNetRefHandle NetRefHandle = ReadNetRefHandle(Context);
1675   Объявляет — FNetToken RelativePath = LocalStringTokenStore->ReadNetToken(Context);
1676   Вызывает LocalNetTokenStore->ConditionalReadNetTokenData(Context, RelativePath)
1679   Если (!RelativePath.IsValid())
1681     Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadFullReference: Invalid relative path"))
1682     Вызывает Context.SetError(GNetError_InvalidValue)
1685   Если (Context.HasErrorOrOverflow())
1687     Записывает в OutRef значение FNetObjectReference()
1689   Иначе
1691     Записывает в OutRef.RefHandle значение NetRefHandle
1692     Записывает в OutRef.PathToken значение RelativePath
1695   Завершает вызов без значения
1699 Если (Context.GetInternalContext()->bInlineObjectReferenceExports == 0U)
1701   Вызывает ReadReference(Context, OutRef)
1702   Завершает вызов без значения
1705 Объявляет — FNetObjectReference ObjectRef;
1707 Вызывает UE_NET_TRACE_NAMED_OBJECT_SCOPE(ReferenceScope, FNetRefHandle::GetInvalid(), *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1708 Вызывает ReadFullReferenceInternal(Context, ObjectRef, 0U)
1710 Вызывает UE_NET_TRACE_SET_SCOPE_OBJECTID(ReferenceScope, ObjectRef.GetRefHandle())
1712 Записывает в OutRef значение ObjectRef
```

<a id="sym-1490534"></a>

## UE::Net::Private::FObjectReferenceCache::WriteFullReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1715 · function

```
void UE::Net::Private::FObjectReferenceCache::WriteFullReference(FNetSerializationContext & Context,FNetObjectReference Ref) const
```

AST · строки 1715–1749

```
1717 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
1719 Вызывает UE_NET_TRACE_SCOPE(FullNetObjectReference, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
1722 Объявляет — const bool bIsClientAssignedReference = Ref.PathToken.IsValid();
1723 Если (Writer->WriteBool(bIsClientAssignedReference))
1725   Вызывает UE_NET_TRACE_SCOPE(ClientAssigned, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1727   Объявляет — FNetTokenStore* LocalNetTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore();
1728   Объявляет — FStringTokenStore* LocalStringTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1730   Вызывает WriteNetRefHandle(Context, Ref.GetRefHandle())
1732   Вызывает LocalStringTokenStore->WriteNetToken(Context, Ref.PathToken)
1733   Вызывает LocalNetTokenStore->ConditionalWriteNetTokenData(Context, Context.GetExportContext(), Ref.PathToken)
1734   Завершает вызов без значения
1738 Если (Context.GetInternalContext()->bInlineObjectReferenceExports == 0U)
1740   Если (FNetExportContext* ExportContext = Context.GetExportContext())
1742     Вызывает AddPendingExport(*ExportContext, Ref)
1744   Вызывает WriteReference(Context, Ref)
1745   Завершает вызов без значения
1748 Вызывает WriteFullReferenceInternal(Context, Ref)
```

<a id="sym-1490535"></a>

## UE::Net::Private::FObjectReferenceCache::WriteReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1751 · function

```
void UE::Net::Private::FObjectReferenceCache::WriteReference(FNetSerializationContext & Context,FNetObjectReference Ref) const
```

AST с фрагментами · строки 1751–1793

```
1753 Вызывает UE_NET_TRACE_SCOPE(NetObjectReference, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
1754 Вызывает UE_NET_TRACE_OBJECT_SCOPE(Ref.GetRefHandle(), *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
1756 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
1757 Объявляет — const FNetRefHandle RefHandle = Ref.GetRefHandle();
1760 Объявляет — const bool bIsClientAssignedReference = Ref.PathToken.IsValid();
1761 Если (Writer->WriteBool(bIsClientAssignedReference))
1763   Объявляет — FStringTokenStore* LocalStringTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1765   Вызывает WriteNetRefHandle(Context, Ref.GetRefHandle())
1767   Вызывает LocalStringTokenStore->WriteNetToken(Context, Ref.PathToken)
1769   Завершает вызов без значения
1772 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1772 Операция — ;
1775 Объявляет — const FCachedNetObjectReference* CachedObject = RefHandle.IsValid() ? ReferenceHandleToCachedReference.Find(RefHandle) : nullptr;
1778 Если (!CachedObject)
1780   Вызывает UE_CLOGF(RefHandle.IsValid(), LogIrisReferences, Verbose, "ObjectReferenceCache::WriteReference Trying to write Stale handle, %ls", *RefHandle.ToString())
1782   Вызывает WriteNetRefHandle(Context, FNetRefHandle::GetInvalid())
1784   Завершает вызов без значения
1787 Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::WriteReference Auth: %u %s"), IsAuthority() ? 1U : 0U, *RefHandle.ToString())
1789 Вызывает checkSlow(Ref.CanBeExported() || RefHandle.IsDynamic())
1792 Вызывает WriteNetRefHandle(Context, RefHandle)
```

<a id="sym-1490536"></a>

## UE::Net::Private::FObjectReferenceCache::ReadReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1795 · function

```
void UE::Net::Private::FObjectReferenceCache::ReadReference(FNetSerializationContext & Context,FNetObjectReference & OutRef)
```

AST с фрагментами · строки 1795–1859

```
1797 Вызывает UE_NET_TRACE_SCOPE(NetObjectReference, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Trace)
1798 Вызывает UE_NET_TRACE_NAMED_OBJECT_SCOPE(ReferenceScope, FNetRefHandle::GetInvalid(), *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1800 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
1802 Если (const bool bIsClientAssignedReference = Reader->ReadBool())
1804   Объявляет — FStringTokenStore* LocalStringTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
1806   Объявляет — const FNetRefHandle NetRefHandle = ReadNetRefHandle(Context);
1807   Объявляет — FNetToken RelativePath = LocalStringTokenStore->ReadNetToken(Context);
1810   Если (!RelativePath.IsValid())
1812     Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadReference: Invalid relative path"))
1813     Вызывает Context.SetError(GNetError_InvalidValue)
1816   Если (Context.HasErrorOrOverflow())
1818     Записывает в OutRef значение FNetObjectReference()
1820   Иначе
1822     Записывает в OutRef.RefHandle значение NetRefHandle
1823     Записывает в OutRef.PathToken значение RelativePath
1826   Завершает вызов без значения
1829 Объявляет — const FNetRefHandle NetRefHandle = ReadNetRefHandle(Context);
1831 Если (Reader->IsOverflown())
1833   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadReference: Bitstream overflow"))
1834   Вызывает Context.SetError(GNetError_BitStreamOverflow)
1835   Записывает в OutRef значение FNetObjectReference()
1836   Завершает вызов без значения
1839 Если (!NetRefHandle.IsValid())
1841   Записывает в OutRef значение FNetObjectReference()
1842   Завершает вызов без значения
1845 Вызывает UE_NET_TRACE_SET_SCOPE_OBJECTID(ReferenceScope, NetRefHandle)
1847 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
1847 Операция — ;
1850 Если (ensureMsgf(NetRefHandle.IsDynamic() || ReferenceHandleToCachedReference.Find(NetRefHandle), TEXT("FObjectReferenceCache::ReadReference: Handle %s must already be known or be dynamic"), *NetRefHandle.ToString()))
1852   Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ObjectReferenceCache::ReadReference Auth: %u %s"), IsAuthority() ? 1U : 0U, *NetRefHandle.ToString())
1853   Записывает в OutRef значение FNetObjectReference(NetRefHandle)
1855 Иначе
1857   Записывает в OutRef значение FNetObjectReference()
```

<a id="sym-1490537"></a>

## UE::Net::Private::FObjectReferenceCache::AddPendingExport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1861 · function

```
void UE::Net::Private::FObjectReferenceCache::AddPendingExport(FNetExportContext & ExportContext,const FNetObjectReference & Reference) const
```

AST · строки 1861–1871

```
1863 Объявляет — const bool bIsClientAssigned = Reference.PathToken.IsValid();
1864 Объявляет — const FNetRefHandle Handle = Reference.GetRefHandle();
1866 Если (bIsClientAssigned || (IsAuthority() && Reference.CanBeExported()))
1868   Вызывает LLM_SCOPE_BYTAG(Iris)
1869   Вызывает ExportContext.AddPendingExport(Reference)
```

<a id="sym-1490538"></a>

## UE::Net::Private::FObjectReferenceCache::AddPendingExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1873 · function

```
void UE::Net::Private::FObjectReferenceCache::AddPendingExports(FNetSerializationContext & Context,TArrayView<const FNetObjectReference> ExportsView) const
```

AST · строки 1873–1882

```
1875 Если (FNetExportContext* ExportContext = Context.GetExportContext())
1877   Перебор — for (const FNetObjectReference& Reference : ExportsView)
1879     Вызывает AddPendingExport(*ExportContext, Reference)
```

<a id="sym-1490539"></a>

## UE::Net::Private::FObjectReferenceCache::AddPendingExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1884 · function

```
void UE::Net::Private::FObjectReferenceCache::AddPendingExports(FNetSerializationContext & Context,TArrayView<const FObjectNetSerializerQuantizedReferenceStorage> ExportsView) const
```

AST · строки 1884–1898

```
1886 Если (FNetExportContext* ExportContext = Context.GetExportContext())
1888   Перебор — for (const FObjectNetSerializerQuantizedReferenceStorage& Reference : ExportsView)
1890     Объявляет — const FQuantizedObjectReference& InternalReference = *reinterpret_cast<const FQuantizedObjectReference*>(&Reference.Storage);
1892     Если (InternalReference.IsNetReference())
1894       Вызывает AddPendingExport(*ExportContext, InternalReference.NetReference)
```

<a id="sym-1490540"></a>

## UE::Net::Private::FObjectReferenceCache::WritePendingExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1900 · function

```
FObjectReferenceCache::EWriteExportsResult UE::Net::Private::FObjectReferenceCache::WritePendingExports(FNetSerializationContext & Context,FInternalNetRefIndex ObjectIndex)
```

AST · строки 1900–1990

```
1902 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
1904 Объявляет — FNetExportContext* ExportContext = Context.GetExportContext();
1905 Если (!ExportContext || !ExportContext->GetBatchExports().HasPendingExports())
1907   Возвращает EWriteExportsResult::NoExports
1910 Вызывает UE_NET_TRACE_SCOPE(Exports, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1911 Объявляет — FNetBitStreamRollbackScope Rollback(*Context.GetBitStreamWriter());
1912 Объявляет — const uint32 ExportsStartBitPos = Writer.GetPosBits();
1914 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
1915   Объявляет — uint32 CountExports = 0;
1919 Объявляет — TArrayView<const FNetObjectReference> NetObjectReferenceExportsView = MakeArrayView(ExportContext->GetBatchExports().ReferencesPendingExportInCurrentBatch);
1923 Объявляет — FForceInlineExportScope ForceInlineExportScope(Context.GetInternalContext());
1926 Объявляет — TArrayView<const FNetToken> NetTokenExportsView = MakeArrayView(ExportContext->GetBatchExports().NetTokensPendingExportInCurrentBatch);
1928 Вызывает UE_NET_TRACE_SCOPE(NetTokenExports, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
1929 Объявляет — FNetTokenStore* LocalNetTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore();
1930 Объявляет — const bool bIsNetTokenAuthority = LocalNetTokenStore->IsAuthority();
1932 Перебор — for (const FNetToken& NetToken : NetTokenExportsView)
1935   Если (!(NetToken.IsAssignedByAuthority() && !bIsNetTokenAuthority) && !ExportContext->IsExported(NetToken))
1937     Вызывает Writer.WriteBool(true)
1939     Вызывает LocalNetTokenStore->WriteNetToken(Context, NetToken)
1940     Вызывает LocalNetTokenStore->WriteTokenData(Context, NetToken)
1942     Вызывает ExportContext->AddExported(NetToken)
1947 Вызывает Writer.WriteBool(false)
1949 Перебор — for (const FNetObjectReference& Reference : NetObjectReferenceExportsView)
1951   Объявляет — const bool bIsClientAssigned = Reference.PathToken.IsValid();
1952   Объявляет — const FNetRefHandle Handle = Reference.GetRefHandle();
1953   Если ((bIsClientAssigned && !ExportContext->IsExported(Reference.GetPathToken())) || (IsAuthority() && Reference.CanBeExported() && !ExportContext->IsExported(Handle)))
1955     Вызывает Writer.WriteBool(true)
1956     Вызывает WriteFullReference(Context, Reference)
1960     Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
1961       Операция — ++CountExports
1966 Вызывает UE_NET_IRIS_STATS_ADD_COUNT_FOR_OBJECT(Context.GetNetStatsContext(), WriteExports, ObjectIndex, CountExports)
1969 Вызывает Writer.WriteBool(false)
1973 Вызывает WriteMustBeMappedExports(Context, ObjectIndex, NetObjectReferenceExportsView)
1976 Вызывает ExportContext->ClearPendingExports()
1978 Если (Writer.IsOverflown())
1980   Возвращает EWriteExportsResult::BitStreamOverflow
1982 Иначе
1982   Если ((Writer.GetPosBits() - ExportsStartBitPos) > 2U)
1984     Возвращает EWriteExportsResult::WroteExports
1987 Вызывает Rollback.Rollback()
1989 Возвращает EWriteExportsResult::NoExports
```

<a id="sym-1490541"></a>

## UE::Net::Private::FObjectReferenceCache::ReadExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 1992 · function

```
bool UE::Net::Private::FObjectReferenceCache::ReadExports(const FNetRefHandle & NetObjectHandle,FNetSerializationContext & Context,TArray<FNetRefHandle> * MustBeMappedExports,EIrisAsyncLoadingPriority & OutIrisAsyncLoadingPriority)
```

AST · строки 1992–2048

```
1994 Если (!MustBeMappedExports)
1996   Вызывает Context.SetError(GNetError_InvalidValue)
1997   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadExports: Null MustBeMappedExports"))
1998   Вызывает ensure(false)
1999   Возвращает false
2002 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
2006 Объявляет — bool bHasExportsToRead = Reader.ReadBool();
2007 Вызывает UE_NET_TRACE_SCOPE(NetTokenExports, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
2011 Объявляет — FNetObjectResolveContext& ResolveContext = Context.GetInternalContext()->ResolveContext;
2013 Объявляет — FForceInlineExportScope ForceInlineExportScope(Context.GetInternalContext());
2014 Цикл с условием — while (bHasExportsToRead && !Context.HasErrorOrOverflow())
2016   Объявляет — FNetTokenStore* LocalNetTokenStore = Context.GetInternalContext()->ReplicationSystem->GetNetTokenStore();
2018   Объявляет — FNetToken ImportedNetToken = LocalNetTokenStore->ReadNetToken(Context);
2019   Вызывает LocalNetTokenStore->ReadTokenData(Context, ImportedNetToken, *ResolveContext.RemoteNetTokenStoreState)
2020   Записывает в bHasExportsToRead значение Reader.ReadBool()
2027 Объявляет — bool bHasExportsToRead = Reader.ReadBool();
2028 Вызывает UE_NET_TRACE_SCOPE(NetObjectReferenceExports, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
2032 Объявляет — FForceInlineExportScope ForceInlineExportScope(Context.GetInternalContext());
2033 Цикл с условием — while (bHasExportsToRead && !Context.HasErrorOrOverflow())
2035   Объявляет — FNetObjectReference Import;
2036   Вызывает ReadFullReference(Context, Import)
2037   Записывает в bHasExportsToRead значение Reader.ReadBool()
2042 Если (!Context.HasErrorOrOverflow())
2044   Вызывает ReadMustBeMappedExports(NetObjectHandle, Context, MustBeMappedExports, OutIrisAsyncLoadingPriority)
2047 Возвращает !Context.HasErrorOrOverflow()
```

<a id="sym-1490542"></a>

## UE::Net::Private::FObjectReferenceCache::WriteMustBeMappedExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2050 · function

```
bool UE::Net::Private::FObjectReferenceCache::WriteMustBeMappedExports(FNetSerializationContext & Context,FInternalNetRefIndex ObjectIndex,TArrayView<const FNetObjectReference> ExportsView) const
```

AST с фрагментами · строки 2050–2111

```
2052 Объявляет — FNetBitStreamWriter& Writer = *Context.GetBitStreamWriter();
2053 Объявляет — FNetExportContext* ExportContext = Context.GetExportContext();
2055 Если (IsAuthority() && ShouldAsyncLoad() && ExportContext)
2057   Вызывает UE_NET_TRACE_SCOPE(MustBeMappedExports, Writer, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
2059   Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
2060     Объявляет — uint32 CountExports = 0;
2063   Объявляет — UReplicationSystem* ReplicationSystem = Context.GetInternalContext()->ReplicationSystem;
2064   Объявляет — FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
2065   Объявляет — const EIrisAsyncLoadingPriority IrisAsyncLoadingPriority = NetRefHandleManager.GetIrisAsyncLoadingPriority(ObjectIndex);
2068   Объявляет — bool bHasWrittenPriority = false;
2070   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
2070   Операция — ;
2072   Перебор — for (const FNetObjectReference& Reference : ExportsView)
2074     Объявляет — const FNetRefHandle Handle = Reference.GetRefHandle();
2075     Объявляет — const FCachedNetObjectReference* CachedObject = Reference.CanBeExported() ? ReferenceHandleToCachedReference.Find(Handle) : nullptr;
2076     Если (CachedObject && !CachedObject->bNoLoad)
2078       Вызывает UE_NET_TRACE_OBJECT_SCOPE(Handle, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
2079       Вызывает Writer.WriteBool(true)
2081       Если (!bHasWrittenPriority)
2083         Записывает в bHasWrittenPriority значение true
2084         Вызывает Writer.WriteBits((uint32)IrisAsyncLoadingPriority, GetIrisAsyncLoadingPriorityBits())
2087       Вызывает WriteNetRefHandle(Context, Handle)
2089       Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
2090         Вызывает UE_LOGF(LogIrisReferences, VeryVerbose, "WriteMustBeMappedExports for %ls. MustBeMapped[%d] %ls (%ls)", *NetRefHandleManager.PrintObjectFromIndex(ObjectIndex), CountExports, *GetNameSafe(CachedObject->Object.Get()), *Handle.ToString())
2093       Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
2094         Операция — ++CountExports
2099   Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
2100     Вызывает UE_CLOGF(CountExports>0, LogIrisReferences, VeryVerbose, "WriteMustBeMappedExports for %ls. Wrote %d exports with priority: %ls", *NetRefHandleManager.PrintObjectFromIndex(ObjectIndex), CountExports, LexToString(IrisAsyncLoadingPriority))
2104   Вызывает UE_NET_IRIS_STATS_ADD_COUNT_FOR_OBJECT(Context.GetNetStatsContext(), WriteExports, ObjectIndex, CountExports)
2108 Вызывает Writer.WriteBool(false)
2110 Возвращает !Writer.IsOverflown()
```

<a id="sym-1490543"></a>

## UE::Net::Private::FObjectReferenceCache::ReadMustBeMappedExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2113 · function

```
void UE::Net::Private::FObjectReferenceCache::ReadMustBeMappedExports(const FNetRefHandle & NetObjectHandle,FNetSerializationContext & Context,TArray<FNetRefHandle> * MustBeMappedExports,EIrisAsyncLoadingPriority & OutIrisAsyncLoadingPriority)
```

AST · строки 2113–2147

```
2115 Если (!MustBeMappedExports)
2117   Вызывает Context.SetError(GNetError_InvalidValue)
2118   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("ReadMustBeMappedExports: Null MustBeMappedExports"))
2119   Вызывает ensure(false)
2120   Завершает вызов без значения
2123 Объявляет — FNetBitStreamReader& Reader = *Context.GetBitStreamReader();
2125 Объявляет — bool bHasExportsToRead = Reader.ReadBool();
2126 Вызывает UE_NET_TRACE_SCOPE(MustBeMappedExports, Reader, Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
2128 Если (bHasExportsToRead)
2130   Записывает в OutIrisAsyncLoadingPriority значение static_cast<EIrisAsyncLoadingPriority>(Reader.ReadBits(GetIrisAsyncLoadingPriorityBits()))
2133 Цикл с условием — while (bHasExportsToRead && !Context.HasErrorOrOverflow())
2135   Вызывает UE_NET_TRACE_NAMED_OBJECT_SCOPE(ReferenceScope, FNetRefHandle::GetInvalid(), *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
2136   Объявляет — const FNetRefHandle MustBeMappedHandle = ReadNetRefHandle(Context);
2137   Вызывает UE_NET_TRACE_SET_SCOPE_OBJECTID(ReferenceScope, MustBeMappedHandle)
2139   Записывает в bHasExportsToRead значение Reader.ReadBool()
2141   Вызывает UE_LOGF(LogIrisReferences, VeryVerbose, "ReadMustBeMappedExports for %ls. MustBeMapped[%d] %ls", *NetObjectHandle.ToString(), MustBeMappedExports->Num(), *MustBeMappedHandle.ToString())
2143   Вызывает MustBeMappedExports->Add(MustBeMappedHandle)
2146 Вызывает UE_CLOGF(MustBeMappedExports->Num() > 0, LogIrisReferences, VeryVerbose, "ReadMustBeMappedExports for %ls. Read %d references with priority: %ls", *NetObjectHandle.ToString(), MustBeMappedExports->Num(), LexToString(OutIrisAsyncLoadingPriority))
```

<a id="sym-1490544"></a>

## UE::Net::Private::FObjectReferenceCache::DescribeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2149 · function

```
FString UE::Net::Private::FObjectReferenceCache::DescribeObjectReference(const FNetObjectReference Ref,const FNetObjectResolveContext & ResolveContext)
```

AST · строки 2149–2177

```
2151 Объявляет — FString FullPath;
2153 Вызывает GenerateFullPath_r(Ref.GetRefHandle(), ResolveContext, FullPath)
2156 Если (Ref.PathToken.IsValid())
2158   Объявляет — FStringTokenStore* LocalStringTokenStore = ResolveContext.ReplicationSystem->GetNetTokenStore()->GetDataStore<FStringTokenStore>();
2161   Объявляет — const TCHAR* ResolvedToken = LocalStringTokenStore->ResolveRemoteToken(Ref.PathToken, *ResolveContext.RemoteNetTokenStoreState);
2162   Если (ResolvedToken)
2164     Если (!FullPath.IsEmpty())
2166       Обновляет FullPath операцией += с TEXT(".")
2169     Объявляет — FString ObjectPath(ResolvedToken);
2170     Объявляет — constexpr bool bReading = true;
2171     Вызывает RenamePathForPie(ResolveContext.ConnectionId, ObjectPath, bReading, ResolveContext.ReplicationSystem)
2172     Обновляет FullPath операцией += с FString::Printf(TEXT("%s"), ResolvedToken)
2176 Возвращает FullPath
```

<a id="sym-1490545"></a>

## UE::Net::Private::FObjectReferenceCache::FullPath

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2179 · function

```
FString UE::Net::Private::FObjectReferenceCache::FullPath(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext) const
```

AST · строки 2179–2186

```
2181 Объявляет — FString FullPath;
2183 Вызывает GenerateFullPath_r(RefHandle, ResolveContext, FullPath)
2185 Возвращает FullPath
```

<a id="sym-1490546"></a>

## UE::Net::Private::FObjectReferenceCache::GenerateFullPath_r

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2188 · function

```
void UE::Net::Private::FObjectReferenceCache::GenerateFullPath_r(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext,FString & FullPath) const
```

AST с фрагментами · строки 2188–2241

```
2190 Если (!RefHandle.IsValid())
2193   Завершает вызов без значения
2196 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
2196 Операция — ;
2198 Объявляет — const FCachedNetObjectReference* CacheObject = ReferenceHandleToCachedReference.Find(RefHandle);
2200 Если (CacheObject == nullptr)
2204   Обновляет FullPath операцией += с FString::Printf(TEXT("[%s](NOT_IN_CACHE)" ), *RefHandle.ToString())
2205   Завершает вызов без значения
2208 Вызывает GenerateFullPath_r(CacheObject->OuterNetRefHandle, ResolveContext, FullPath)
2210 Если (!FullPath.IsEmpty())
2212   Обновляет FullPath операцией += с TEXT(".")
2216 Если (CacheObject->Object.IsValid())
2226   Обновляет FullPath операцией += с FString::Printf(TEXT("[%s](%s)"), *RefHandle.ToString(), *CacheObject->Object->GetName())
2228 Иначе
2230   Если (!CacheObject->RelativePath.IsValid())
2233     Обновляет FullPath операцией += с FString::Printf(TEXT("[%s](EMPTY)" ), *RefHandle.ToString())
2235   Иначе
2237     Объявляет — const TCHAR* ResolvedPath = CacheObject->RelativePath.ResolveToken();
2238     Обновляет FullPath операцией += с FString::Printf(TEXT("[%s](%s)"), *RefHandle.ToString(), ResolvedPath ? ResolvedPath : TEXT("EMPTY"))
```

<a id="sym-1490547"></a>

## UE::Net::Private::FObjectReferenceCache::ValidateAsyncLoadingPackage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2244 · function

```
void UE::Net::Private::FObjectReferenceCache::ValidateAsyncLoadingPackage(FCachedNetObjectReference & CacheObject,FName PackagePath,const FNetRefHandle RefHandle)
```

AST · строки 2244–2271

```
2253 Объявляет — FPendingAsyncLoadRequest& PendingLoadRequest = PendingAsyncLoadRequests[PackagePath];
2255 Вызывает PendingLoadRequest.Merge(RefHandle)
2256 Записывает в CacheObject.bIsPending значение true
2258 Если (PendingLoadRequest.NetRefHandles.Last() != RefHandle)
2260   Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ValidateAsyncLoadingPackage: Already async loading package with a different NetRefHandle. Path: %s, original RefHandle: %s, new RefHandle: %s"), *PackagePath.ToString(), *PendingLoadRequest.NetRefHandles.Last().ToString(), *RefHandle.ToString())
2263 Иначе
2265   Вызывает UE_LOG_REFERENCECACHE(VeryVerbose, TEXT("ValidateAsyncLoadingPackage: Already async loading package. Path: %s, RefHandle: %s"), *PackagePath.ToString(), *RefHandle.ToString())
```

<a id="sym-1490548"></a>

## UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingPackage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2273 · function

```
void UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingPackage(FCachedNetObjectReference & CacheObject,FName PackagePath,TAsyncLoadPriority AsyncLoadingPriority,const FNetRefHandle RefHandle,const bool bWasAlreadyAsyncLoading,UReplicationSystem * ReplicationSystem)
```

AST с фрагментами · строки 2273–2329

```
2275 Вызывает LLM_SCOPE_BYTAG(Iris)
2277 Объявляет — const bool bIsPrioritySet = AsyncLoadingPriority != INDEX_NONE;
2278 Если (!bIsPrioritySet)
2280   Вызывает ensureMsgf(false, TEXT("AsyncLoadingPriorty wasn't set in the ResolveContext. Using default value as fallback"))
2281   Записывает в AsyncLoadingPriority значение ConvertAsyncLoadingPriority(EIrisAsyncLoadingPriority::Default)
2284 Объявляет — FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
2286 Вызывает UE_LOGF(LogIrisReferences, Verbose, "StartAsyncLoadingPackage for %ls: Package: %ls (Async loading priority: %d)", *NetRefHandleManager.PrintObjectFromNetRefHandle(RefHandle), *PackagePath.ToString(), AsyncLoadingPriority)
2289 Объявляет — FPendingAsyncLoadRequest LoadRequest(RefHandle, ReplicationSystem->GetElapsedTime());
2295 Записывает в CacheObject.bIsPending значение true
2297 Объявляет — FPendingAsyncLoadRequest* ExistingRequest = PendingAsyncLoadRequests.Find(PackagePath);
2298 Если (ExistingRequest)
2301   Вызывает ExistingRequest->Merge(LoadRequest)
2302   Завершает вызов без значения
2305 Вызывает PendingAsyncLoadRequests.Emplace(PackagePath, MoveTemp(LoadRequest))
2309 Ветка препроцессора — #if UE_NET_OBJECTREFERENCECACHE_ASYNCLOAD_DEBUG
2310   Если (bIrisAsyncLoadingFailAllLoads || bIrisAsyncLoadingFailNextLoad || (IrisAsyncLoadingFailPackageName.Len() > 0 && PackagePath.ToString().Find(IrisAsyncLoadingFailPackageName) != INDEX_NONE))
2312     Записывает в bIrisAsyncLoadingFailNextLoad значение false
2314     Вызывает AsyncPackageForcedFailCallback(PackagePath, nullptr, EAsyncLoadingResult::Failed)
2316   Фрагмент с неоднозначным синтаксисом — else
2319 Вызывает LoadPackageAsync( PackagePath.ToString(), FLoadPackageAsyncDelegate::CreateWeakLambda(ReplicationSystem, [this](const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result) { AsyncPackageCallback(PackageName, Package, Result); }), AsyncLoadingPriority )
```

<a id="sym-1490549"></a>

## UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingPackage::__anonc6d1b41d0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2323 · function

```
UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingPackage::__anonc6d1b41d0202(const FName& PackageName, UPackage* Package, EAsyncLoadingResult::Type Result)
```

Лямбда AST · строки 2323–2325

```
2322 Захват лямбды — [this]
2324 Вызывает AsyncPackageCallback(PackageName, Package, Result)
```

<a id="sym-1490550"></a>

## UE::Net::Private::FObjectReferenceCache::AsyncPackageCallback

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2331 · function

```
void UE::Net::Private::FObjectReferenceCache::AsyncPackageCallback(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

AST с фрагментами · строки 2331–2403

```
2337 Вызывает LLM_SCOPE_BYTAG(Iris)
2339 Вызывает check(Package == nullptr || Package->IsFullyLoaded())
2341 Если (FPendingAsyncLoadRequest const* const PendingLoadRequest = PendingAsyncLoadRequests.Find(PackageName))
2343   Объявляет — const bool bIsBroken = (Package == nullptr);
2345   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
2345   Операция — ;
2347   Перебор — for (FNetRefHandle RefHandleToProcess : PendingLoadRequest->NetRefHandles)
2349     Если (FCachedNetObjectReference* CacheObject = ReferenceHandleToCachedReference.Find(RefHandleToProcess))
2351       Если (!CacheObject->bIsPending)
2353         Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncPackageCallback: Package wasn't pending. Path: %s, RefHandle: %s"), *PackageName.ToString(), *RefHandleToProcess.ToString())
2356       Записывает в CacheObject->bIsPending значение false
2358       Если (bIsBroken)
2360         Записывает в CacheObject->bIsBroken значение true
2361         Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncPackageCallback: Package FAILED to load. Path: %s, RefHandle: %s"), *PackageName.ToString(), *RefHandleToProcess.ToString())
2366       Если (UObject* Object = CacheObject->Object.Get())
2369         Вызывает UpdateTrackedQueuedBatchObjectReference(RefHandleToProcess, Object)
2372     Иначе
2374       Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncPackageCallback: Could not find NetRefHandle. Path: %s, RefHandle: %s"), *PackageName.ToString(), *RefHandleToProcess.ToString())
2397   Вызывает PendingAsyncLoadRequests.Remove(PackageName)
2399 Иначе
2401   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT( "AsyncPackageCallback: Could not find package. Path: %s" ), *PackageName.ToString())
```

<a id="sym-1490551"></a>

## UE::Net::Private::FObjectReferenceCache::AsyncPackageForcedFailCallback

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2405 · function

```
void UE::Net::Private::FObjectReferenceCache::AsyncPackageForcedFailCallback(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

AST с фрагментами · строки 2405–2433

```
2407 Ветка препроцессора — #if UE_NET_OBJECTREFERENCECACHE_ASYNCLOAD_DEBUG
2408   Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("AsyncPackageCallback: Force fail async package load. Path: %s"), ToCStr(PackageName.ToString()))
2410   Если (FPendingAsyncLoadRequest const* const PendingLoadRequest = PendingAsyncLoadRequests.Find(PackageName))
2412     Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
2412     Операция — ;
2414     Перебор — for (FNetRefHandle RefHandleToProcess : PendingLoadRequest->NetRefHandles)
2416       Если (FCachedNetObjectReference* CacheObject = ReferenceHandleToCachedReference.Find(RefHandleToProcess))
2418         Записывает в CacheObject->bIsPending значение false
2419         Записывает в CacheObject->bIsBroken значение true
2421         Если (UObject* Object = CacheObject->Object.Get())
2424           Вызывает UpdateTrackedQueuedBatchObjectReference(RefHandleToProcess, Object)
2430     Вызывает PendingAsyncLoadRequests.Remove(PackageName)
```

<a id="sym-1490552"></a>

## UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2435 · function

```
void UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingObject(FCachedNetObjectReference & CacheObject,const FSoftObjectPath & ObjectPath,TAsyncLoadPriority AsyncLoadingPriority,const FNetRefHandle RefHandle,UReplicationSystem * ReplicationSystem)
```

AST с фрагментами · строки 2435–2487

```
2437 Вызывает LLM_SCOPE_BYTAG(Iris)
2439 Объявляет — const bool bIsPrioritySet = AsyncLoadingPriority != INDEX_NONE;
2440 Если (!bIsPrioritySet)
2442   Вызывает ensureMsgf(false, TEXT("AsyncLoadingPriority wasn't set in the ResolveContext. Using default value as fallback"))
2443   Записывает в AsyncLoadingPriority значение ConvertAsyncLoadingPriority(EIrisAsyncLoadingPriority::Default)
2446 Объявляет — FNetRefHandleManager& NetRefHandleManager = ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
2448 Вызывает UE_LOGF(LogIrisReferences, Verbose, "StartAsyncLoadingObject for %ls: Object: %ls (Async loading priority: %d)", *NetRefHandleManager.PrintObjectFromNetRefHandle(RefHandle), *ObjectPath.ToString(), AsyncLoadingPriority)
2450 Объявляет — FPendingAsyncObjectLoadRequest LoadRequest(RefHandle, ReplicationSystem->GetElapsedTime());
2452 Записывает в CacheObject.bIsPending значение true
2454 Объявляет — FPendingAsyncObjectLoadRequest* ExistingRequest = PendingAsyncObjectLoadRequests.Find(ObjectPath);
2455 Если (ExistingRequest)
2458   Вызывает ExistingRequest->Merge(LoadRequest)
2459   Завершает вызов без значения
2462 Вызывает PendingAsyncObjectLoadRequests.Emplace(ObjectPath, MoveTemp(LoadRequest))
2464 Ветка препроцессора — #if UE_NET_OBJECTREFERENCECACHE_ASYNCLOAD_DEBUG
2465   Объявляет — FName PackageName = ObjectPath.GetAssetPath().GetPackageName();
2466   Если (bIrisAsyncLoadingFailAllLoads || bIrisAsyncLoadingFailNextLoad || (IrisAsyncLoadingFailPackageName.Len() > 0 && PackageName.ToString().Find(IrisAsyncLoadingFailPackageName) != INDEX_NONE))
2468     Записывает в bIrisAsyncLoadingFailNextLoad значение false
2470     Вызывает AsyncObjectCallback(ObjectPath, nullptr)
2472   Фрагмент с неоднозначным синтаксисом — else
2475 Объявляет — FLoadAssetAsyncOptionalParams OptionalParams;
2476 Записывает в OptionalParams.PackagePriority значение AsyncLoadingPriority
2478 Вызывает ObjectPath.LoadAsync( FLoadSoftObjectPathAsyncDelegate::CreateWeakLambda(ReplicationSystem, [this, ObjectPath](const FSoftObjectPath& InObjectPath, UObject* LoadedObject) { AsyncObjectCallback(InObjectPath, LoadedObject); }), OptionalParams )
```

<a id="sym-1490553"></a>

## UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingObject::__anonc6d1b41d0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2481 · function

```
UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingObject::__anonc6d1b41d0302(const FSoftObjectPath& InObjectPath, UObject* LoadedObject)
```

Лямбда AST · строки 2481–2483

```
2480 Захват лямбды — [this, ObjectPath]
2482 Вызывает AsyncObjectCallback(InObjectPath, LoadedObject)
```

<a id="sym-1490554"></a>

## UE::Net::Private::FObjectReferenceCache::AsyncObjectCallback

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2489 · function

```
void UE::Net::Private::FObjectReferenceCache::AsyncObjectCallback(const FSoftObjectPath & ObjectPath,UObject * LoadedObject)
```

AST с фрагментами · строки 2489–2536

```
2491 Вызывает LLM_SCOPE_BYTAG(Iris)
2493 Если (FPendingAsyncObjectLoadRequest const* const PendingLoadRequest = PendingAsyncObjectLoadRequests.Find(ObjectPath))
2495   Объявляет — const bool bIsBroken = (LoadedObject == nullptr);
2497   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
2497   Операция — ;
2499   Перебор — for (FNetRefHandle RefHandleToProcess : PendingLoadRequest->NetRefHandles)
2501     Если (FCachedNetObjectReference* CacheObject = ReferenceHandleToCachedReference.Find(RefHandleToProcess))
2503       Если (!CacheObject->bIsPending)
2505         Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncObjectCallback: Object wasn't pending. Path: %s, RefHandle: %s"), *ObjectPath.ToString(), *RefHandleToProcess.ToString())
2508       Записывает в CacheObject->bIsPending значение false
2510       Если (bIsBroken)
2512         Записывает в CacheObject->bIsBroken значение true
2513         Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncObjectCallback: Object FAILED to load. Path: %s, RefHandle: %s"), *ObjectPath.ToString(), *RefHandleToProcess.ToString())
2518       Если (UObject* Object = LoadedObject)
2521         Вызывает UpdateTrackedQueuedBatchObjectReference(RefHandleToProcess, Object)
2524     Иначе
2526       Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncObjectCallback: Could not find net ref handle. Path: %s, RefHandle: %s"), *ObjectPath.ToString(), *RefHandleToProcess.ToString())
2530   Вызывает PendingAsyncObjectLoadRequests.Remove(ObjectPath)
2532 Иначе
2534   Вызывает UE_LOG_REFERENCECACHE(Error, TEXT("AsyncObjectCallback: Could not find object. Path: %s"), *ObjectPath.ToString())
```

<a id="sym-1490555"></a>

## UE::Net::Private::FObjectReferenceCache::SetAsyncLoadMode

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2538 · function

```
void UE::Net::Private::FObjectReferenceCache::SetAsyncLoadMode(const EAsyncLoadMode NewMode)
```

AST · строки 2538–2545

```
2540 Записывает в AsyncLoadMode значение NewMode
2541 Если (const IConsoleVariable* CVarAllowAsyncLoading = IConsoleManager::Get().FindConsoleVariable(TEXT("net.AllowAsyncLoading"), false /* bTrackFrequentCalls */))
2543   Записывает в bCachedCVarAllowAsyncLoading значение CVarAllowAsyncLoading->GetInt() > 0
```

<a id="sym-1490556"></a>

## UE::Net::Private::FObjectReferenceCache::ShouldAsyncLoad

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2547 · function

```
bool UE::Net::Private::FObjectReferenceCache::ShouldAsyncLoad() const
```

AST · строки 2547–2568

```
2549 Ветка препроцессора — #if UE_NET_ASYNCLOADING_DEBUG
2550   Если (bForceAsyncLoading)
2552     Возвращает true
2556 Если (!bIrisAllowAsyncLoading)
2558   Возвращает false
2561 Выбор ветви — switch (AsyncLoadMode)
2563   Ветка EAsyncLoadMode::UseCVar
2563     Возвращает bCachedCVarAllowAsyncLoading
2564   Ветка EAsyncLoadMode::ForceDisable
2564     Возвращает false
2565   Ветка EAsyncLoadMode::ForceEnable
2565     Возвращает true
2566   Ветка default
2566     Вызывает ensureMsgf( false, TEXT( "Invalid AsyncLoadMode: %i" ), (int32)AsyncLoadMode )
2566     Возвращает false
```

<a id="sym-1490557"></a>

## UE::Net::Private::FObjectReferenceCache::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2569 · function

```
void UE::Net::Private::FObjectReferenceCache::AddReferencedObjects(FReferenceCollector & ReferenceCollector,UReplicationSystem * ReplicationSystem)
```

AST · строки 2569–2586

```
2571 Перебор — for (auto& It : QueuedBatchObjectReferences)
2573   Объявляет — FQueuedBatchObjectReference& Ref = It.Value;
2575   Если (Ref.Object)
2578     Вызывает ReferenceCollector.AddReferencedObject(Ref.Object, ReplicationSystem)
2580     Если (!Ref.Object)
2582       Вызывает UE_LOG_REFERENCECACHE(Warning, TEXT("FObjectReferenceCache::CollectReferences: QueuedBatchObjectReference was killed by GC. %s"), *(It.Key.ToString()))
```

<a id="sym-1490558"></a>

## UE::Net::Private::FObjectReferenceCache::AddTrackedQueuedBatchObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2588 · function

```
void UE::Net::Private::FObjectReferenceCache::AddTrackedQueuedBatchObjectReference(const FNetRefHandle InHandle,const UObject * InObject)
```

AST · строки 2588–2593

```
2590 Объявляет — FQueuedBatchObjectReference& Ref = QueuedBatchObjectReferences.FindOrAdd(InHandle);
2591 Записывает в Ref.Object значение InObject
2592 Операция — ++Ref.RefCount
```

<a id="sym-1490559"></a>

## UE::Net::Private::FObjectReferenceCache::UpdateTrackedQueuedBatchObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2595 · function

```
void UE::Net::Private::FObjectReferenceCache::UpdateTrackedQueuedBatchObjectReference(const FNetRefHandle InHandle,const UObject * NewObject)
```

AST · строки 2595–2601

```
2597 Если (FQueuedBatchObjectReference* Ref = QueuedBatchObjectReferences.Find(InHandle))
2599   Записывает в Ref->Object значение NewObject
```

<a id="sym-1490560"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveTrackedQueuedBatchObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2603 · function

```
void UE::Net::Private::FObjectReferenceCache::RemoveTrackedQueuedBatchObjectReference(const FNetRefHandle InHandle)
```

AST · строки 2603–2614

```
2605 Если (auto It = QueuedBatchObjectReferences.CreateKeyIterator(InHandle))
2607   Объявляет — FQueuedBatchObjectReference& Ref = It.Value();
2608   Вызывает check(Ref.RefCount > 0)
2609   Если (--Ref.RefCount == 0)
2611     Вызывает It.RemoveCurrent()
```

<a id="sym-1490561"></a>

## UE::Net::Private::FObjectReferenceCache::GetObjectRelativePath

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2616 · function

```
const TCHAR * UE::Net::Private::FObjectReferenceCache::GetObjectRelativePath(FNetRefHandle NetRefHandle,UReplicationSystem * ReplicationSystem) const
```

AST с фрагментами · строки 2616–2627

```
2618 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(UE::TScopeLock InternalLock(ObjectReferenceCacheInternalCS))
2618 Операция — ;
2620 Если (const FCachedNetObjectReference* CacheObject = ReferenceHandleToCachedReference.Find(NetRefHandle))
2622   Объявляет — const TCHAR* ResolvedToken = CacheObject->RelativePath.ResolveToken();
2623   Возвращает ResolvedToken
2626 Возвращает nullptr
```

<a id="sym-1490562"></a>

## UE::Net::Private::FObjectReferenceCache::ReplicationSystemDestroyed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2629 · function

```
void UE::Net::Private::FObjectReferenceCache::ReplicationSystemDestroyed(UReplicationSystem * RepSystem)
```

AST · строки 2629–2640

```
2632 Перебор — for (TPair<FNetRefHandle, FCachedNetObjectReference>& ReferencePair : ReferenceHandleToCachedReference)
2634   Объявляет — FSharedStringNetToken& RelativePath = ReferencePair.Value.RelativePath;
2635   Если (RelativePath.GetSourceReplicationSystemId() == RepSystem->GetId())
2637     Вызывает RelativePath.MarkStale()
```

<a id="sym-1490563"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.cpp, строка 2642 · function

```
void UE::Net::Private::FObjectReferenceCache::RemoveConnection(UReplicationSystem * RepSystem,uint32 ConnectionId)
```

AST · строки 2642–2654

```
2645 Перебор — for (TPair<FNetRefHandle, FCachedNetObjectReference>& ReferencePair : ReferenceHandleToCachedReference)
2647   Объявляет — FSharedStringNetToken& RelativePath = ReferencePair.Value.RelativePath;
2648   Если (RelativePath.GetSourceReplicationSystemId() == RepSystem->GetId() && RelativePath.GetSourceConnectionId() == ConnectionId)
2651     Вызывает RelativePath.MarkStale()
```

<a id="sym-1490564"></a>

## UE::Net::Private::FObjectReferenceCache::FObjectReferenceCache

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 55 · prototype

```
UE::Net::Private::FObjectReferenceCache::FObjectReferenceCache()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490497)

<a id="sym-1490565"></a>

## UE::Net::Private::FObjectReferenceCache::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 57 · prototype

```
void UE::Net::Private::FObjectReferenceCache::Init(const FObjectReferenceCacheParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490498)

<a id="sym-1490566"></a>

## UE::Net::Private::FObjectReferenceCache::IsDynamicObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 60 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::IsDynamicObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490500)

Комментарий исходника

```
Determine if the object is dynamic
```

<a id="sym-1490567"></a>

## UE::Net::Private::FObjectReferenceCache::IsAuthority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 63 · function

```
bool UE::Net::Private::FObjectReferenceCache::IsAuthority() const
```

AST · строки 63–66

```
65 Возвращает bIsAuthority
```

<a id="sym-1490568"></a>

## UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 69 · prototype

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceHandle(const UObject * Object,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490506)

Комментарий исходника

```
Create and assign a new NetHandle to the object
```

<a id="sym-1490569"></a>

## UE::Net::Private::FObjectReferenceCache::ReassignObjectRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 72 · prototype

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::ReassignObjectRefHandle(const UObject * Object,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490507)

Комментарий исходника

```
Remove any previous Object->NetRefHandle maps and ensures a new NetRefHandle is assigned to the object.
```

<a id="sym-1490570"></a>

## UE::Net::Private::FObjectReferenceCache::PreRegisterObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 75 · prototype

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::PreRegisterObjectReferenceHandle(const UObject * Object,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490508)

Комментарий исходника

```
Create and assign a new pre-registered NetHandle to the object
```

<a id="sym-1490571"></a>

## UE::Net::Private::FObjectReferenceCache::GetObjectReferenceHandleFromObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 78 · prototype

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::GetObjectReferenceHandleFromObject(const UObject * Object,EGetRefHandleFlags GetRefHandleFlags=EGetRefHandleFlags::None) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490511)

Комментарий исходника

```
Get existing handle for object
```

<a id="sym-1490572"></a>

## UE::Net::Private::FObjectReferenceCache::GetObjectFromReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 81 · prototype

```
UObject * UE::Net::Private::FObjectReferenceCache::GetObjectFromReferenceHandle(FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490516)

Комментарий исходника

```
Get object from handle, only if the object is in the cache.
```

<a id="sym-1490573"></a>

## UE::Net::Private::FObjectReferenceCache::GetPreRegisteredObjectFromReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 84 · prototype

```
UObject * UE::Net::Private::FObjectReferenceCache::GetPreRegisteredObjectFromReferenceHandle(FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490517)

Комментарий исходника

```
Get object from handle, only if the object is in the cache and only if it was registered via PreregisterObjectReferenceHandle or AddPreregisteredReference.
```

<a id="sym-1490574"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 87 · prototype

```
UObject * UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandle(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490637)

Комментарий исходника

```
Try to resolve the object reference and try to load it if the object cannot be found
```

<a id="sym-1490575"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 89 · prototype

```
UObject * UE::Net::Private::FObjectReferenceCache::ResolveObjectReference(const FNetObjectReference & ObjectRef,const FNetObjectResolveContext & ResolveContext)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490638)

<a id="sym-1490576"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 90 · prototype

```
ENetObjectReferenceResolveResult UE::Net::Private::FObjectReferenceCache::ResolveObjectReference(const FNetObjectReference & ObjectRef,const FNetObjectResolveContext & ResolveContext,UObject * & OutResolvedObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490522)

<a id="sym-1490577"></a>

## UE::Net::Private::FObjectReferenceCache::IsNetRefHandleBroken

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 93 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::IsNetRefHandleBroken(FNetRefHandle Handle,bool bMustBeRegistered) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490518)

Комментарий исходника

```
Returns true of this NetRefHandle is marked as broken
```

<a id="sym-1490578"></a>

## UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePending

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 96 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePending(FNetRefHandle NetRefHandle,const FPendingBatchHolder & PendingBatchHolder) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490520)

Комментарий исходника

```
Returns true of the provided NetRefHandle or one of its outers is pending async loading.
```

<a id="sym-1490579"></a>

## UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePreRegistered

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 99 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::IsNetRefHandlePreRegistered(FNetRefHandle NetRefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490519)

Комментарий исходника

```
Returns true of the provided NetRefHandle was assigned via PreRegisterObjectReferenceHandle or AddPreregisteredReference.
```

<a id="sym-1490580"></a>

## UE::Net::Private::FObjectReferenceCache::GetReplicatedOuter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 102 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetReplicatedOuter(const FNetObjectReference & Reference,UReplicationSystem * ReplicationSystem) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490523)

Комментарий исходника

```
Find replicated outer
```

<a id="sym-1490581"></a>

## UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 105 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference(const UObject * Instance,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490529)

Комментарий исходника

```
Get or create a NetObjectReference from the object
```

<a id="sym-1490582"></a>

## UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 108 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReference(const FString & ObjectPath,const UObject * Outer,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490530)

Комментарий исходника

```
Get or create a NetObjectReference from the object identifed by path relative to outer
```

<a id="sym-1490583"></a>

## UE::Net::Private::FObjectReferenceCache::BindRemoteReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 111 · prototype

```
void UE::Net::Private::FObjectReferenceCache::BindRemoteReference(FNetRefHandle RefHandle,const UObject * Object)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490512)

Комментарий исходника

```
Bind a nethandle and the object reference cache on the client
```

<a id="sym-1490584"></a>

## UE::Net::Private::FObjectReferenceCache::AddPreRegisteredReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 114 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AddPreRegisteredReference(FNetRefHandle RefHandle,const UObject * Object,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490513)

Комментарий исходника

```
Add reference for pre-registered object (client)
```

<a id="sym-1490585"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 117 · prototype

```
void UE::Net::Private::FObjectReferenceCache::RemoveReference(FNetRefHandle RefHandle,const UObject * Object,bool & bOutInvalidatedTrackedSubObjectHandles)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490514)

Комментарий исходника

```
Remove references to dynamic objects, sets bOutInvalidatedTrackedSubObjectHandles to true if removed refhandle had tracked subobjecthandles that were invalidated
```

<a id="sym-1490586"></a>

## UE::Net::Private::FObjectReferenceCache::WriteFullReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 120 · prototype

```
void UE::Net::Private::FObjectReferenceCache::WriteFullReference(FNetSerializationContext & Context,FNetObjectReference Ref) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490534)

Комментарий исходника

```
Write full chain of object references for RefHandle
```

<a id="sym-1490587"></a>

## UE::Net::Private::FObjectReferenceCache::ReadFullReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 123 · prototype

```
void UE::Net::Private::FObjectReferenceCache::ReadFullReference(FNetSerializationContext & Context,FNetObjectReference & OutRef)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490533)

Комментарий исходника

```
Read/load full reference data, this will populate the cache on the receiving end, but will not try to resolve the actual objects
```

<a id="sym-1490588"></a>

## UE::Net::Private::FObjectReferenceCache::WriteReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 126 · prototype

```
void UE::Net::Private::FObjectReferenceCache::WriteReference(FNetSerializationContext & Context,FNetObjectReference Ref) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490535)

Комментарий исходника

```
Write reference, the reference must already be exported
```

<a id="sym-1490589"></a>

## UE::Net::Private::FObjectReferenceCache::ReadReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 129 · prototype

```
void UE::Net::Private::FObjectReferenceCache::ReadReference(FNetSerializationContext & Context,FNetObjectReference & OutRef)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490536)

Комментарий исходника

```
Read reference, as written by WriteReference
```

<a id="sym-1490590"></a>

## UE::Net::Private::FObjectReferenceCache::AddPendingExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 132 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AddPendingExports(FNetSerializationContext & Context,TArrayView<const FNetObjectReference> ExportsView) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490538)

Комментарий исходника

```
Add exports to the set of pending exports for the current batch being written
```

<a id="sym-1490591"></a>

## UE::Net::Private::FObjectReferenceCache::AddPendingExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 135 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AddPendingExports(FNetSerializationContext & Context,TArrayView<const FObjectNetSerializerQuantizedReferenceStorage> ExportsView) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490539)

Комментарий исходника

```
Add exports to the set of pending exports for the current batch being written
```

<a id="sym-1490592"></a>

## UE::Net::Private::FObjectReferenceCache::AddPendingExport

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 138 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AddPendingExport(FNetExportContext & ExportContext,const FNetObjectReference & Reference) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490537)

Комментарий исходника

```
Add export to the set of pending exports for the current batch being written
```

<a id="sym-1490593"></a>

## UE::Net::Private::FObjectReferenceCache::WritePendingExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 154 · prototype

```
EWriteExportsResult UE::Net::Private::FObjectReferenceCache::WritePendingExports(FNetSerializationContext & Context,FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490540)

Комментарий исходника

```
Exports are expected to be part of the written state, so if the result is a BitStreamOverflow
it is up to the caller to roll back written data and pending exports
```

<a id="sym-1490594"></a>

## UE::Net::Private::FObjectReferenceCache::ReadExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 156 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::ReadExports(const FNetRefHandle & NetObjectHandle,FNetSerializationContext & Context,TArray<FNetRefHandle> * MustBeMappedExports,EIrisAsyncLoadingPriority & OutIrisAsyncLoadingPriority)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490541)

<a id="sym-1490595"></a>

## UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 158 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490639)

<a id="sym-1490596"></a>

## UE::Net::Private::FObjectReferenceCache::SetAsyncLoadMode

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 168 · prototype

```
void UE::Net::Private::FObjectReferenceCache::SetAsyncLoadMode(const EAsyncLoadMode NewMode)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490555)

<a id="sym-1490597"></a>

## UE::Net::Private::FObjectReferenceCache::ShouldAsyncLoad

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 169 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::ShouldAsyncLoad() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490556)

<a id="sym-1490598"></a>

## UE::Net::Private::FObjectReferenceCache::AddReferencedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 173 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AddReferencedObjects(FReferenceCollector & ReferenceCollector,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490557)

Комментарий исходника

```
While async loading of pending must be mapped references we need to maintain references to already resolved objects as there will be no instance referencing them
```

<a id="sym-1490599"></a>

## UE::Net::Private::FObjectReferenceCache::AddTrackedQueuedBatchObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 174 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AddTrackedQueuedBatchObjectReference(const FNetRefHandle InHandle,const UObject * InObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490558)

<a id="sym-1490600"></a>

## UE::Net::Private::FObjectReferenceCache::UpdateTrackedQueuedBatchObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 175 · prototype

```
void UE::Net::Private::FObjectReferenceCache::UpdateTrackedQueuedBatchObjectReference(const FNetRefHandle InHandle,const UObject * NewObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490559)

<a id="sym-1490601"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveTrackedQueuedBatchObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 176 · prototype

```
void UE::Net::Private::FObjectReferenceCache::RemoveTrackedQueuedBatchObjectReference(const FNetRefHandle InHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490560)

<a id="sym-1490602"></a>

## UE::Net::Private::FObjectReferenceCache::DescribeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 178 · prototype

```
FString UE::Net::Private::FObjectReferenceCache::DescribeObjectReference(const FNetObjectReference Ref,const FNetObjectResolveContext & ResolveContext)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490544)

<a id="sym-1490603"></a>

## UE::Net::Private::FObjectReferenceCache::GetObjectRelativePath

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 181 · prototype

```
const TCHAR * UE::Net::Private::FObjectReferenceCache::GetObjectRelativePath(FNetRefHandle NetRefHandle,UReplicationSystem * ReplicationSystem) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490561)

Комментарий исходника

```
Return the stored relative path of a replicated object if it's in the cache.
```

<a id="sym-1490604"></a>

## UE::Net::Private::FObjectReferenceCache::ReplicationSystemDestroyed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 184 · prototype

```
void UE::Net::Private::FObjectReferenceCache::ReplicationSystemDestroyed(UReplicationSystem * RepSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490562)

Комментарий исходника

```
Called on the shared ObjectReferenceCache to invalidate cached data owned by the RepSystem (like FNetTokens)
```

<a id="sym-1490605"></a>

## UE::Net::Private::FObjectReferenceCache::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 187 · prototype

```
void UE::Net::Private::FObjectReferenceCache::RemoveConnection(UReplicationSystem * RepSystem,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490563)

Комментарий исходника

```
Called on the shared ObjectReferenceCache to invalidate cached data owned by the connection (like remote FNetTokens)
```

<a id="sym-1490606"></a>

## UE::Net::Private::FObjectReferenceCache::GetNumObjectsWithTrackedSubObjectHandles

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 190 · prototype

```
uint32 UE::Net::Private::FObjectReferenceCache::GetNumObjectsWithTrackedSubObjectHandles() const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490525)

Комментарий исходника

```
Get number of tracked objects that have registered references to subobjects with relative path
```

<a id="sym-1490607"></a>

## UE::Net::Private::FObjectReferenceCache::GetTrackedSubObjectHandles

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 193 · prototype

```
void UE::Net::Private::FObjectReferenceCache::GetTrackedSubObjectHandles(FNetRefHandle ReplicatedObjectHandle,TArray<FNetRefHandle> & OutSubObjectHandles) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490526)

Комментарий исходника

```
Get all subobject handles tracked for a given replicated object. Used for updating unresolvable reference tracking.
```

<a id="sym-1490608"></a>

## UE::Net::Private::FObjectReferenceCache::MarkTrackedSubObjectHandlesForEviction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 196 · prototype

```
void UE::Net::Private::FObjectReferenceCache::MarkTrackedSubObjectHandlesForEviction(FInternalNetRefIndex ObjectIndex,FNetRefHandle ReplicatedObjectHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490527)

Комментарий исходника

```
When we know that an object is being destroyed, we can evict its references from the cache once it has stopped replicating
```

<a id="sym-1490609"></a>

## UE::Net::Private::FObjectReferenceCache::OnInternalNetRefIndicesFreed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 199 · prototype

```
void UE::Net::Private::FObjectReferenceCache::OnInternalNetRefIndicesFreed(const TConstArrayView<FInternalNetRefIndex> & FreedIndices)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490528)

Комментарий исходника

```
Called when when one or more NetRefInternalIndices have been freed and can be re-assigned to new objects.
```

<a id="sym-1490610"></a>

## UE::Net::Private::FObjectReferenceCache::AsyncPackageCallback

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 202 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AsyncPackageCallback(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490550)

<a id="sym-1490611"></a>

## UE::Net::Private::FObjectReferenceCache::AsyncPackageForcedFailCallback

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 203 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AsyncPackageForcedFailCallback(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490551)

<a id="sym-1490612"></a>

## UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::FPendingAsyncLoadRequest

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 236 · prototype

```
UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::FPendingAsyncLoadRequest(FNetRefHandle InNetRefHandle,double InRequestStartTime)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490494)

<a id="sym-1490613"></a>

## UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 237 · prototype

```
void UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge(const FPendingAsyncLoadRequest & Other)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490495)

<a id="sym-1490614"></a>

## UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 238 · prototype

```
void UE::Net::Private::FObjectReferenceCache::FPendingAsyncLoadRequest::Merge(FNetRefHandle InNetRefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490496)

<a id="sym-1490615"></a>

## UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 247 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::CreateObjectReferenceInternal(const UObject * Object,FNetObjectReference & OutReference,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490510)

<a id="sym-1490616"></a>

## UE::Net::Private::FObjectReferenceCache::ReadFullReferenceInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 250 · prototype

```
void UE::Net::Private::FObjectReferenceCache::ReadFullReferenceInternal(FNetSerializationContext & Context,FNetObjectReference & OutRef,uint32 RecursionCount)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490532)

<a id="sym-1490617"></a>

## UE::Net::Private::FObjectReferenceCache::WriteFullReferenceInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 251 · prototype

```
void UE::Net::Private::FObjectReferenceCache::WriteFullReferenceInternal(FNetSerializationContext & Context,const FNetObjectReference & Ref) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490531)

<a id="sym-1490618"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandleInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 253 · prototype

```
UObject * UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandleInternal(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext,bool & bOutMustBeMapped)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490521)

<a id="sym-1490619"></a>

## UE::Net::Private::FObjectReferenceCache::IsDynamicInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 254 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::IsDynamicInternal(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490501)

<a id="sym-1490620"></a>

## UE::Net::Private::FObjectReferenceCache::SupportsObjectInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 255 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::SupportsObjectInternal(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490499)

<a id="sym-1490621"></a>

## UE::Net::Private::FObjectReferenceCache::CanClientLoadObjectInternal

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 256 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::CanClientLoadObjectInternal(const UObject * Object,bool bIsDynamic) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490502)

<a id="sym-1490622"></a>

## UE::Net::Private::FObjectReferenceCache::ShouldIgnoreWhenMissing

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 257 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::ShouldIgnoreWhenMissing(FNetRefHandle RefHandle) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490503)

<a id="sym-1490623"></a>

## UE::Net::Private::FObjectReferenceCache::RenamePathForPie

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 258 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::RenamePathForPie(uint32 ConnectionId,FString & Str,bool bReading,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490504)

<a id="sym-1490624"></a>

## UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReferenceUsingPath

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 261 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::GetOrCreateObjectReferenceUsingPath(const UObject * Instance,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490505)

Комментарий исходника

```
Get or create a NetObjectReference from an object: always using the object path if static, and a NetRefHandle if dynamic.
```

<a id="sym-1490625"></a>

## UE::Net::Private::FObjectReferenceCache::FullPath

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 264 · prototype

```
FString UE::Net::Private::FObjectReferenceCache::FullPath(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490545)

Комментарий исходника

```
Get the string path of RefHandle
```

<a id="sym-1490626"></a>

## UE::Net::Private::FObjectReferenceCache::GenerateFullPath_r

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 265 · prototype

```
void UE::Net::Private::FObjectReferenceCache::GenerateFullPath_r(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext,FString & OutFullPath) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490546)

<a id="sym-1490627"></a>

## UE::Net::Private::FObjectReferenceCache::GetFullyDynamicOuter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 268 · prototype

```
FNetRefHandle UE::Net::Private::FObjectReferenceCache::GetFullyDynamicOuter(const FCachedNetObjectReference & Reference) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490524)

Комментарий исходника

```
Find outer that is not expressed relative to another reference, returns invalid if there is no outer or if it is not dynamic.
```

<a id="sym-1490628"></a>

## UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 270 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference(FNetRefHandle RefHandle,FNetToken RelativePath)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490640)

<a id="sym-1490629"></a>

## UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 271 · prototype

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference(const FCachedNetObjectReference & CachedReference)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490641)

<a id="sym-1490630"></a>

## UE::Net::Private::FObjectReferenceCache::IsCachedOuterChainValid

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 272 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::IsCachedOuterChainValid(const UObject * Object,FNetRefHandle RefHandle,const FCachedNetObjectReference & CachedObject) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490509)

<a id="sym-1490631"></a>

## UE::Net::Private::FObjectReferenceCache::WriteMustBeMappedExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 276 · prototype

```
bool UE::Net::Private::FObjectReferenceCache::WriteMustBeMappedExports(FNetSerializationContext & Context,FInternalNetRefIndex ObjectIndex,TArrayView<const FNetObjectReference> ExportsView) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490542)

Комментарий исходника

```
Must be mapped exports are written for each batch that serializes object references, if async loading is enabled the client
will defer application of data contained in the batch until the must be mapped exports are resolvable.
```

<a id="sym-1490632"></a>

## UE::Net::Private::FObjectReferenceCache::ReadMustBeMappedExports

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 277 · prototype

```
void UE::Net::Private::FObjectReferenceCache::ReadMustBeMappedExports(const FNetRefHandle & NetObjectHandle,FNetSerializationContext & Context,TArray<FNetRefHandle> * MustBeMappedExports,EIrisAsyncLoadingPriority & OutIrisAsyncLoadingPriority)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490543)

<a id="sym-1490633"></a>

## UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingPackage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 279 · prototype

```
void UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingPackage(FCachedNetObjectReference & Object,FName PackagePath,TAsyncLoadPriority AsyncLoadingPriority,const FNetRefHandle RefHandle,const bool bWasAlreadyAsyncLoading,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490548)

<a id="sym-1490634"></a>

## UE::Net::Private::FObjectReferenceCache::ValidateAsyncLoadingPackage

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 280 · prototype

```
void UE::Net::Private::FObjectReferenceCache::ValidateAsyncLoadingPackage(FCachedNetObjectReference & Object,FName PackagePath,const FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490547)

<a id="sym-1490635"></a>

## UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 282 · prototype

```
void UE::Net::Private::FObjectReferenceCache::StartAsyncLoadingObject(FCachedNetObjectReference & CacheObject,const FSoftObjectPath & ObjectPath,TAsyncLoadPriority AsyncLoadingPriority,const FNetRefHandle RefHandle,UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490552)

<a id="sym-1490636"></a>

## UE::Net::Private::FObjectReferenceCache::AsyncObjectCallback

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 283 · prototype

```
void UE::Net::Private::FObjectReferenceCache::AsyncObjectCallback(const FSoftObjectPath & ObjectPath,UObject * LoadedObject)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490554)

<a id="sym-1490637"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 347 · function

```
UObject * UE::Net::Private::FObjectReferenceCache::ResolveObjectReferenceHandle(FNetRefHandle RefHandle,const FNetObjectResolveContext & ResolveContext)
```

AST · строки 347–351

```
349 Объявляет — bool bOutMustBeMapped;
350 Возвращает ResolveObjectReferenceHandleInternal(RefHandle, ResolveContext, bOutMustBeMapped)
```

<a id="sym-1490638"></a>

## UE::Net::Private::FObjectReferenceCache::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 353 · function

```
UObject * UE::Net::Private::FObjectReferenceCache::ResolveObjectReference(const FNetObjectReference & ObjectRef,const FNetObjectResolveContext & ResolveContext)
```

AST · строки 353–358

```
355 Объявляет — UObject* ResolvedObject = nullptr;
356 Вызывает ResolveObjectReference(ObjectRef, ResolveContext, ResolvedObject)
357 Возвращает ResolvedObject
```

<a id="sym-1490639"></a>

## UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 360 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference(FNetRefHandle Handle)
```

Возвращает результат FNetObjectReference с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает FNetObjectReference(Handle)
```

<a id="sym-1490640"></a>

## UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 365 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference(FNetRefHandle RefHandle,FNetToken RelativePath)
```

AST · строки 365–369

```
367 Объявляет — const ENetObjectReferenceTraits Traits = RelativePath.IsValid() ? ENetObjectReferenceTraits::CanBeExported : ENetObjectReferenceTraits::None;
368 Возвращает FNetObjectReference(RefHandle, RelativePath, Traits)
```

<a id="sym-1490641"></a>

## UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceCache.h, строка 371 · function

```
FNetObjectReference UE::Net::Private::FObjectReferenceCache::MakeNetObjectReference(const FCachedNetObjectReference & CachedReference)
```

AST · строки 371–375

```
373 Объявляет — const ENetObjectReferenceTraits Traits = CachedReference.RelativePath.IsValid() ? ENetObjectReferenceTraits::CanBeExported : ENetObjectReferenceTraits::None;
374 Возвращает FNetObjectReference(CachedReference.NetRefHandle, FNetToken(), Traits)
```

<a id="sym-1490642"></a>

## ConvertAsyncLoadingPriority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReferenceTypes.cpp, строка 34 · function

```
TAsyncLoadPriority ConvertAsyncLoadingPriority(EIrisAsyncLoadingPriority IrisPriority)
```

AST · строки 34–59

```
36 Выбор ветви — switch(IrisPriority)
38   Ветка EIrisAsyncLoadingPriority::High
40     Возвращает UE::Net::Private::IrisHighAsyncLoadingPriority
43   Ветка EIrisAsyncLoadingPriority::VeryHigh
45     Возвращает UE::Net::Private::IrisVeryHighAsyncLoadingPriority
48   Ветка EIrisAsyncLoadingPriority::Invalid
50     Вызывает ensureMsgf(false, TEXT("Invalid config used, should not happen."))
51     Возвращает UE::Net::Private::IrisDefaultAsyncLoadingPriority
54   Ветка default
56     Возвращает UE::Net::Private::IrisDefaultAsyncLoadingPriority
```

<a id="sym-1490643"></a>

## UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 59 · prototype

```
void UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected(TMap<FObjectKey,bool> & ArchetypesAlreadyPrinted,UReplicationSystem *,uint32,const FReplicationFragments &,const UObject *,const UObject *,FDebugCDOState * OutCDOState=nullptr)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490803)

<a id="sym-1490644"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 66 · prototype

```
DEFINE_LOG_CATEGORY(LogIrisFilterConfig)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1490645"></a>

## UE::Net::Private::CallRegisterReplicationFragments

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 184 · function

```
void UE::Net::Private::CallRegisterReplicationFragments(UObject * Object,FFragmentRegistrationContext & Context,EFragmentRegistrationFlags RegistrationFlags)
```

AST · строки 184–195

```
187 Вызывает Object->RegisterReplicationFragments(Context, RegistrationFlags)
190 Если (!Context.WasRegistered())
192   Вызывает FReplicationFragmentUtil::CreateAndRegisterFragmentsForObject(Object, Context, RegistrationFlags)
193   Вызывает ensure(Context.WasRegistered())
```

<a id="sym-1490646"></a>

## UE::Net::Private::FReplicationInstanceProtocolDeleter::operator ()

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 199 · function

```
void UE::Net::Private::FReplicationInstanceProtocolDeleter::operator ()(FReplicationInstanceProtocol * InstanceProtocol)
```

AST · строки 199–205

```
201 Если (InstanceProtocol != nullptr)
203   Вызывает FReplicationProtocolManager::DestroyInstanceProtocol(InstanceProtocol)
```

<a id="sym-1490647"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectPostInitDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 209 · function

```
FOnRootObjectPostInit::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectPostInitDelegate(UObjectReplicationBridge * Bridge)
```

Границы Ctags · строки 209–212

```
211 Возвращает Bridge->OnRootObjectPostInit
```

<a id="sym-1490648"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectDetachedDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 214 · function

```
FOnRootObjectDetached::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectDetachedDelegate(UObjectReplicationBridge * Bridge)
```

Границы Ctags · строки 214–217

```
216 Возвращает Bridge->OnRootObjectDetached
```

<a id="sym-1490649"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectPostInitDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 219 · function

```
FOnSubObjectPostInit::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectPostInitDelegate(UObjectReplicationBridge * Bridge)
```

Границы Ctags · строки 219–222

```
221 Возвращает Bridge->OnSubObjectPostInit
```

<a id="sym-1490650"></a>

## UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectDetachedDelegate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 224 · function

```
FOnSubObjectDetached::RegistrationType & UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectDetachedDelegate(UObjectReplicationBridge * Bridge)
```

Границы Ctags · строки 224–227

```
226 Возвращает Bridge->OnSubObjectDetached
```

<a id="sym-1490651"></a>

## UObjectReplicationBridge::UObjectReplicationBridge

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 230 · function

```
UObjectReplicationBridge::UObjectReplicationBridge()
```

AST · строки 230–237

```
231 Инициализирует — : Super() , PollFrequencyLimiter(new UE::Net::Private::FObjectPollFrequencyLimiter()) , DefaultSpatialFilterHandle(UE::Net::InvalidNetObjectFilterHandle)
235 Вызывает SetShouldUseDefaultSpatialFilterFunction([](const UClass*){ return false; })
236 Вызывает SetShouldSubclassUseSameFilterFunction([](const UClass*,const UClass*){ return true; })
```

<a id="sym-1490652"></a>

## UObjectReplicationBridge::UObjectReplicationBridge::__anon3c6863810102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 235 · function

```
UObjectReplicationBridge::UObjectReplicationBridge::__anon3c6863810102(const UClass*)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — []
235 Возвращает false
```

<a id="sym-1490653"></a>

## UObjectReplicationBridge::UObjectReplicationBridge::__anon3c6863810202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 236 · function

```
UObjectReplicationBridge::UObjectReplicationBridge::__anon3c6863810202(const UClass*,const UClass*)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает true
```

<a id="sym-1490654"></a>

## UObjectReplicationBridge::~UObjectReplicationBridge

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 239 · function

```
UObjectReplicationBridge::~UObjectReplicationBridge()
```

AST · строки 239–242

```
241 Операция — delete PollFrequencyLimiter
```

<a id="sym-1490655"></a>

## UObjectReplicationBridge::ShouldUseVerboseCsvStats

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 244 · function

```
bool UObjectReplicationBridge::ShouldUseVerboseCsvStats() const
```

AST · строки 244–247

```
246 Возвращает bUseVerboseIrisCsvStats
```

<a id="sym-1490656"></a>

## UObjectReplicationBridge::Initialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 249 · function

```
void UObjectReplicationBridge::Initialize(UReplicationSystem * InReplicationSystem)
```

AST · строки 249–269

```
251 Вызывает Super::Initialize(InReplicationSystem)
253 Вызывает CreateDestructionProtocol()
255 Объявляет — const uint32 CurrentMaxInternalIndex = NetRefHandleManager->GetCurrentMaxInternalNetRefIndex();
256 Вызывает PollFrequencyLimiter->Init(CurrentMaxInternalIndex, NetRefHandleManager)
257 Вызывает ObjectsWithObjectReferences.Init(CurrentMaxInternalIndex)
258 Вызывает GarbageCollectionAffectedObjects.Init(CurrentMaxInternalIndex)
260 Вызывает NetRefHandleManager->GetOnMaxInternalNetRefIndexIncreasedDelegate().AddUObject(this, &UObjectReplicationBridge::OnMaxInternalNetRefIndexIncreased)
262 Вызывает LoadConfig()
264 Вызывает IgnoreProtocolMismatchForClasses.RemoveSpacesInline()
265 Вызывает IgnoreProtocolMismatchForClasses.ParseIntoArray(ClassNamesToIgnoreProtocolMismatch, TEXT(","))
267 Вызывает InitConditionalPropertyDelegates()
268 Вызывает InitNetObjectFactories()
```

<a id="sym-1490657"></a>

## UObjectReplicationBridge::Deinitialize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 271 · function

```
void UObjectReplicationBridge::Deinitialize()
```

AST · строки 271–291

```
273 Вызывает NetRefHandleManager->GetOnMaxInternalNetRefIndexIncreasedDelegate().RemoveAll(this)
275 Вызывает DeinitNetObjectFactories()
277 Вызывает UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyCustomConditionChangedDelegate().Remove(OnCustomConditionChangedHandle)
278 Вызывает UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyDynamicConditionChangedDelegate().Remove(OnDynamicConditionChangedHandle)
279 Вызывает OnCustomConditionChangedHandle.Reset()
280 Вызывает OnDynamicConditionChangedHandle.Reset()
281 Вызывает PollFrequencyLimiter->Deinit()
284 Если (DestructionInfoProtocol)
286   Вызывает DestructionInfoProtocol->Release()
287   Записывает в DestructionInfoProtocol значение nullptr
290 Вызывает Super::Deinitialize()
```

<a id="sym-1490658"></a>

## UObjectReplicationBridge::CreateDestructionProtocol

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 293 · function

```
void UObjectReplicationBridge::CreateDestructionProtocol()
```

AST · строки 293–310

```
295 Объявляет — using namespace UE::Net;
296 Объявляет — using namespace UE::Net::Private;
299 Объявляет — const FReplicationFragments RegisteredFragments;
300 Объявляет — const FReplicationProtocolIdentifier ProtocolId = FReplicationProtocolManager::CalculateProtocolIdentifier(RegisteredFragments);
301 Объявляет — const FCreateReplicationProtocolParameters CreateProtocolParams { .bValidateProtocolId = false, .bHasTemplateKey = false, // Destruction info protocol doesn't need a TemplateKey .TypeStatsIndex = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetTypeStats().GetOrCreateTypeStats(FName("DestructionInfo")), };
307 Записывает в DestructionInfoProtocol значение ReplicationProtocolManager->CreateReplicationProtocol(ProtocolId, RegisteredFragments, TEXT("InternalDestructionInfo"), CreateProtocolParams)
309 Вызывает DestructionInfoProtocol->AddRef()
```

<a id="sym-1490659"></a>

## UObjectReplicationBridge::InitNetObjectFactories

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 312 · function

```
void UObjectReplicationBridge::InitNetObjectFactories()
```

AST · строки 312–333

```
314 Объявляет — using namespace UE::Net;
315 Объявляет — const TConstArrayView<FNetObjectFactoryRegistry::FFactoryData> RegisteredFactories = FNetObjectFactoryRegistry::GetRegisteredFactories();
317 Вызывает check(NetObjectFactories.IsEmpty())
319 Цикл — for(int32 Index=0; Index < RegisteredFactories.Num(); ++Index )
321   Объявляет — const FNetObjectFactoryRegistry::FFactoryData& Data = RegisteredFactories[Index];
322   Если (Data.Id != InvalidNetObjectFactoryId)
324     Вызывает check(Data.Id == (FNetObjectFactoryId)Index)
325     Вызывает check(Data.NetFactoryClass.Get())
327     Объявляет — UNetObjectFactory* Factory = NewObject<UNetObjectFactory>(this, Data.NetFactoryClass.Get());
328     Вызывает NetObjectFactories.Add(Factory)
330     Вызывает Factory->Init(Data.Id, this)
```

<a id="sym-1490660"></a>

## UObjectReplicationBridge::DeinitNetObjectFactories

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 335 · function

```
void UObjectReplicationBridge::DeinitNetObjectFactories()
```

AST · строки 335–343

```
337 Перебор — for (UNetObjectFactory* Factory : NetObjectFactories)
339   Вызывает Factory->Deinit()
342 Вызывает NetObjectFactories.Empty()
```

<a id="sym-1490661"></a>

## UObjectReplicationBridge::GetNetFactory

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 345 · function

```
UNetObjectFactory * UObjectReplicationBridge::GetNetFactory(UE::Net::FNetObjectFactoryId FactoryId) const
```

AST · строки 345–353

```
347 Если (ensureMsgf(FactoryId < NetObjectFactories.Num() && FactoryId != UE::Net::InvalidNetObjectFactoryId, TEXT("GetNetFactory invalid factory ID %u, num factories: %d"), FactoryId, NetObjectFactories.Num()))
349   Возвращает NetObjectFactories[FactoryId]
352 Возвращает nullptr
```

<a id="sym-1490662"></a>

## UObjectReplicationBridge::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 355 · function

```
void UObjectReplicationBridge::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 355–360

```
357 Вызывает PollFrequencyLimiter->OnMaxInternalNetRefIndexIncreased(NewMaxInternalIndex)
358 Вызывает ObjectsWithObjectReferences.SetNumBits(NewMaxInternalIndex)
359 Вызывает GarbageCollectionAffectedObjects.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1490663"></a>

## UObjectReplicationBridge::GetObjectFromReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 362 · function

```
UObject * UObjectReplicationBridge::GetObjectFromReferenceHandle(FNetRefHandle RefHandle) const
```

AST · строки 362–365

```
364 Возвращает GetObjectReferenceCache()->GetObjectFromReferenceHandle(RefHandle)
```

<a id="sym-1490664"></a>

## UObjectReplicationBridge::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 367 · function

```
UObject * UObjectReplicationBridge::ResolveObjectReference(const UE::Net::FNetObjectReference & Reference,const UE::Net::FNetObjectResolveContext & ResolveContext)
```

AST · строки 367–370

```
369 Возвращает GetObjectReferenceCache()->ResolveObjectReference(Reference, ResolveContext)
```

<a id="sym-1490665"></a>

## UObjectReplicationBridge::DescribeObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 372 · function

```
FString UObjectReplicationBridge::DescribeObjectReference(const UE::Net::FNetObjectReference & Reference,const UE::Net::FNetObjectResolveContext & ResolveContext)
```

AST · строки 372–375

```
374 Возвращает GetObjectReferenceCache()->DescribeObjectReference(Reference, ResolveContext)
```

<a id="sym-1490666"></a>

## UObjectReplicationBridge::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 377 · function

```
UE::Net::FNetObjectReference UObjectReplicationBridge::GetOrCreateObjectReference(const UObject * Instance) const
```

AST · строки 377–380

```
379 Возвращает GetObjectReferenceCache()->GetOrCreateObjectReference(Instance, GetReplicationSystem())
```

<a id="sym-1490667"></a>

## UObjectReplicationBridge::GetOrCreateObjectReference

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 382 · function

```
UE::Net::FNetObjectReference UObjectReplicationBridge::GetOrCreateObjectReference(const FString & Path,const UObject * Outer) const
```

AST · строки 382–385

```
384 Возвращает GetObjectReferenceCache()->GetOrCreateObjectReference(Path, Outer, GetReplicationSystem())
```

<a id="sym-1490668"></a>

## UObjectReplicationBridge::AddStaticDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 387 · function

```
void UObjectReplicationBridge::AddStaticDestructionInfo(const FString & ObjectPath,const UObject * Outer,const UE::Net::FDestructionParameters & Parameters)
```

AST · строки 387–394

```
389 Объявляет — UE::Net::FNetObjectReference ObjectRef = GetOrCreateObjectReference(ObjectPath, Outer);
390 Если (ObjectRef.IsValid())
392   Вызывает StoreDestructionInfo(ObjectRef.GetRefHandle(), Parameters)
```

<a id="sym-1490669"></a>

## UObjectReplicationBridge::StoreDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 396 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::StoreDestructionInfo(FNetRefHandle Handle,const UE::Net::FDestructionParameters & Parameters)
```

AST · строки 396–466

```
398 Объявляет — using namespace UE::Net;
399 Объявляет — using namespace UE::Net::Private;
401 Если (!FNetObjectFactoryRegistry::IsValidFactoryId(Parameters.NetFactoryId))
403   Вызывает ensureMsgf(false, TEXT("StoreDestructionInfo received invalid NetFactoryId: %u for %s"), Parameters.NetFactoryId, *PrintObjectFromNetRefHandle(Handle))
404   Вызывает UE_LOGF(LogIris, Error, "StoreDestructionInfo received invalid NetFactoryID: %u for %ls", Parameters.NetFactoryId, *PrintObjectFromNetRefHandle(Handle))
406   Возвращает FNetRefHandle::GetInvalid()
410 Если (!CanCreateDestructionInfo())
412   Возвращает FNetRefHandle::GetInvalid()
415 Объявляет — FReplicationProtocolManager* ProtocolManager = GetReplicationProtocolManager();
417 Объявляет — const FCreateNetObjectParams CreateNetObjectParams { .NetFactoryId = Parameters.NetFactoryId, .ReplicationProtocol = DestructionInfoProtocol, };
424 Объявляет — const FNetObjectGroupHandle ContainerGroupHandle = GetContainerGroup(Parameters.Container);
425 Объявляет — FNetRefHandle DestructionInfoHandle = NetRefHandleManager->CreateHandleForDestructionInfo(Handle, CreateNetObjectParams);
427 Если (ContainerGroupHandle.IsValid())
429   Вызывает GetReplicationSystem()->AddToGroup(ContainerGroupHandle, DestructionInfoHandle)
432 Объявляет — const FInternalNetRefIndex InternalReplicationIndex = NetRefHandleManager->GetInternalIndex(DestructionInfoHandle);
435 Объявляет — FStaticDestructionInfo PersistentDestructionInfo { .StaticRef = FObjectReferenceCache::MakeNetObjectReference(Handle), .ContainerGroupHandle = ContainerGroupHandle, .NetFactoryId = Parameters.NetFactoryId, .InternalReplicationIndex = InternalReplicationIndex };
443 Вызывает StaticObjectsPendingDestroy.Add(DestructionInfoHandle, PersistentDestructionInfo)
444 Вызывает DestroyedStaticObjectToDestructionInfoHandleMap.Add(Handle, DestructionInfoHandle)
447 Объявляет — const bool bUseDynamicPrioritization = Parameters.bUseDistanceBasedPrioritization;
448 Если (bUseDynamicPrioritization)
451   Объявляет — FWorldLocations& WorldLocations = GetReplicationSystem()->GetReplicationSystemInternal()->GetWorldLocations();
454   Вызывает ensureMsgf(Parameters.Location.X >= WorldLocations.GetWorldMinPos().X && Parameters.Location.X <= WorldLocations.GetWorldMaxPos().X && Parameters.Location.Y >= WorldLocations.GetWorldMinPos().Y && Parameters.Location.Y <= WorldLocations.GetWorldMaxPos().Y, TEXT("Object %s with position %s lies outside configured world boundary."), ToCStr(NetRefHandleManager->PrintObjectFromIndex((InternalReplicationIndex))), *Parameters.Location.ToString())
457   Вызывает WorldLocations.InitObjectInfoCache(InternalReplicationIndex)
458   Вызывает WorldLocations.SetObjectInfo(InternalReplicationIndex, Parameters.Location, 0.0f)
460   Вызывает GetReplicationSystem()->SetPrioritizer(DestructionInfoHandle, DefaultSpatialNetObjectPrioritizerHandle)
463 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("StoreDestructionInfo %s (InternalIndex: %u ) for %s GroupIndex: %u"), *DestructionInfoHandle.ToString(), InternalReplicationIndex, *PrintObjectFromNetRefHandle(Handle), ContainerGroupHandle.GetGroupIndex())
465 Возвращает DestructionInfoHandle
```

<a id="sym-1490670"></a>

## UObjectReplicationBridge::RemoveDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 468 · function

```
void UObjectReplicationBridge::RemoveDestructionInfo(FNetRefHandle Handle)
```

AST · строки 468–490

```
470 Объявляет — using namespace UE::Net;
471 Объявляет — using namespace UE::Net::Private;
473 Если (FNetRefHandle* DestructionInfoHandlePtr = DestroyedStaticObjectToDestructionInfoHandleMap.Find(Handle))
475   Объявляет — const FNetRefHandle DestructionInfoHandle = *DestructionInfoHandlePtr;
476   Если (const UE::Net::Private::FStaticDestructionInfo* Info = StaticObjectsPendingDestroy.Find(DestructionInfoHandle))
478     Объявляет — const FInternalNetRefIndex InternalObjectIndex = Info->InternalReplicationIndex;
480     Если (NetRefHandleManager->IsDestroyedStartupObject(InternalObjectIndex))
483       Вызывает NetRefHandleManager->ResetDestroyedStartupObject(InternalObjectIndex)
484       Вызывает RemoveDestructionInfo(InternalObjectIndex)
486       Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("RemoveDestructionInfo %s (InternalIndex: %u ) for handle %s"), *DestructionInfoHandle.ToString(), InternalObjectIndex, *Handle.ToString())
```

<a id="sym-1490671"></a>

## UObjectReplicationBridge::RemoveDestructionInfosForGroup

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 492 · function

```
void UObjectReplicationBridge::RemoveDestructionInfosForGroup(UE::Net::FNetObjectGroupHandle GroupHandle)
```

AST · строки 492–541

```
494 Объявляет — using namespace UE::Net;
495 Объявляет — using namespace UE::Net::Private;
497 Объявляет — FWorldLocations& WorldLocations = GetReplicationSystem()->GetReplicationSystemInternal()->GetWorldLocations();
499 Если (GroupHandle.IsValid())
501   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("RemoveDestructionInfosForGroup GroupIndex: %u"), GroupHandle.GetGroupIndex())
503   Объявляет — FNetObjectGroup* Group = Groups->GetGroup(GroupHandle);
504   Вызывает check(Group)
506   Объявляет — TArray<FInternalNetRefIndex, TInlineAllocator<384>> ObjectIndicesToRemove;
507   Перебор — for (FInternalNetRefIndex InternalObjectIndex : MakeArrayView(Group->Members))
509     Если (NetRefHandleManager->IsDestroyedStartupObject(InternalObjectIndex))
511       Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalObjectIndex);
512       Объявляет — FStaticDestructionInfo RemovedDestructionInfo;
513       Если (StaticObjectsPendingDestroy.RemoveAndCopyValue(ObjectData.RefHandle, RemovedDestructionInfo))
515         Вызывает DestroyedStaticObjectToDestructionInfoHandleMap.Remove(RemovedDestructionInfo.StaticRef.GetRefHandle())
516         Вызывает ObjectIndicesToRemove.Add(InternalObjectIndex)
522   Перебор — for (FInternalNetRefIndex InternalObjectIndex : MakeArrayView(ObjectIndicesToRemove))
524     Вызывает NetRefHandleManager->DestroyNetObjectByIndex(InternalObjectIndex)
525     Вызывает WorldLocations.RemoveObjectInfoCache(InternalObjectIndex)
528 Иначе
531   Перебор — for (const TPair<FNetRefHandle, UE::Net::Private::FStaticDestructionInfo>& It : StaticObjectsPendingDestroy)
533     Объявляет — const UE::Net::FInternalNetRefIndex InternalObjectIndex = It.Value.InternalReplicationIndex;
534     Вызывает NetRefHandleManager->DestroyNetObjectByIndex(InternalObjectIndex)
535     Вызывает WorldLocations.RemoveObjectInfoCache(InternalObjectIndex)
538   Вызывает StaticObjectsPendingDestroy.Empty()
539   Вызывает DestroyedStaticObjectToDestructionInfoHandleMap.Empty()
```

<a id="sym-1490672"></a>

## UObjectReplicationBridge::RemoveDestructionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 543 · function

```
void UObjectReplicationBridge::RemoveDestructionInfo(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

AST · строки 543–564

```
545 Объявляет — using namespace UE::Net;
546 Объявляет — using namespace UE::Net::Private;
548 Если (InternalObjectIndex == InvalidInternalNetRefIndex)
550   Завершает вызов без значения
553 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalObjectIndex);
554 Объявляет — FStaticDestructionInfo RemovedDestructionInfo;
555 Если (StaticObjectsPendingDestroy.RemoveAndCopyValue(ObjectData.RefHandle, RemovedDestructionInfo))
557   Вызывает DestroyedStaticObjectToDestructionInfoHandleMap.Remove(RemovedDestructionInfo.StaticRef.GetRefHandle())
559   Объявляет — FWorldLocations& WorldLocations = GetReplicationSystem()->GetReplicationSystemInternal()->GetWorldLocations();
561   Вызывает NetRefHandleManager->DestroyNetObjectByIndex(InternalObjectIndex)
562   Вызывает WorldLocations.RemoveObjectInfoCache(InternalObjectIndex)
```

<a id="sym-1490673"></a>

## UObjectReplicationBridge::ReadAndExecuteDestructionInfoFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 566 · function

```
void UObjectReplicationBridge::ReadAndExecuteDestructionInfoFromRemote(FReplicationBridgeSerializationContext & Context)
```

AST · строки 566–603

```
568 Объявляет — using namespace UE::Net;
569 Объявляет — using namespace UE::Net::Private;
571 Вызывает check(Context.bIsDestructionInfo)
573 Вызывает UE_NET_TRACE_SCOPE(DestructionInfo, *Context.SerializationContext.GetBitStreamReader(), Context.SerializationContext.GetTraceCollector(), ENetTraceVerbosity::Trace)
578 Объявляет — FNetObjectReference ReferenceToDestroy;
579 Вызывает ReadFullNetObjectReference(Context.SerializationContext, ReferenceToDestroy)
582 Объявляет — const FNetObjectFactoryId NetFactoryId = (FNetObjectFactoryId)Context.SerializationContext.GetBitStreamReader()->ReadBits(FNetObjectFactoryRegistry::GetMaxBits());
585 Объявляет — const UObject* Instance = ObjectReferenceCache->ResolveObjectReference(ReferenceToDestroy, Context.SerializationContext.GetInternalContext()->ResolveContext);
586 Если (!Instance)
589   Завершает вызов без значения
593 Объявляет — const FInternalNetRefIndex InternalReplicationIndex = NetRefHandleManager->GetInternalIndex(ReferenceToDestroy.GetRefHandle());
594 Если (InternalReplicationIndex != InvalidInternalNetRefIndex)
596   Записывает в NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalReplicationIndex).bPendingEndReplication значение 1U
599 Вызывает UE_LOGF(LogIris, VeryVerbose, "ReadAndExecuteDestructionInfoFromRemote on %ls | %ls | NetFactoryId: %u", *ReferenceToDestroy.ToString(), *ReferenceToDestroy.GetRefHandle().ToString(), NetFactoryId)
601 Объявляет — constexpr EDetachReason DetachReason = EDetachReason::StaticDestroyed;
602 Вызывает DetachRootObjectFromRemote(ReferenceToDestroy.GetRefHandle(), DetachReason, NetFactoryId)
```

<a id="sym-1490674"></a>

## UObjectReplicationBridge::GetReplicatedObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 605 · function

```
UObject * UObjectReplicationBridge::GetReplicatedObject(FNetRefHandle Handle) const
```

AST · строки 605–608

```
607 Возвращает IsReplicatedHandle(Handle) ? GetObjectFromReferenceHandle(Handle) : nullptr
```

<a id="sym-1490675"></a>

## UObjectReplicationBridge::GetPreRegisteredObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 610 · function

```
UObject * UObjectReplicationBridge::GetPreRegisteredObject(FNetRefHandle Handle) const
```

AST · строки 610–613

```
612 Возвращает GetObjectReferenceCache()->GetPreRegisteredObjectFromReferenceHandle(Handle)
```

<a id="sym-1490676"></a>

## UObjectReplicationBridge::GetReplicatedRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 615 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::GetReplicatedRefHandle(const UObject * Object,EGetRefHandleFlags GetRefHandleFlags) const
```

AST · строки 615–619

```
617 Объявляет — const FNetRefHandle Handle = GetObjectReferenceCache()->GetObjectReferenceHandleFromObject(Object, GetRefHandleFlags);
618 Возвращает IsReplicatedHandle(Handle) ? Handle : FNetRefHandle::GetInvalid()
```

<a id="sym-1490677"></a>

## UObjectReplicationBridge::GetReplicatedRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 621 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::GetReplicatedRefHandle(FNetHandle Handle) const
```

AST · строки 621–643

```
623 Объявляет — using namespace UE::Net;
624 Объявляет — using namespace UE::Net::Private;
627 Объявляет — FInternalNetRefIndex ObjectInternalIndex = NetRefHandleManager->GetInternalIndexFromNetHandle(Handle);
628 Если (ObjectInternalIndex == InvalidInternalNetRefIndex)
630   Возвращает FNetRefHandle::GetInvalid()
633 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectInternalIndex);
636 Объявляет — const bool bPendingStopDueToFlushOrTearOff = ObjectData.bTearOff || ObjectData.bFlush;
637 Если (bPendingStopDueToFlushOrTearOff)
639   Возвращает FNetRefHandle::GetInvalid()
642 Возвращает ObjectData.RefHandle
```

<a id="sym-1490678"></a>

## UObjectReplicationBridge::IsNetRefHandlePreRegistered

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 645 · function

```
bool UObjectReplicationBridge::IsNetRefHandlePreRegistered(FNetRefHandle Handle)
```

Возвращает результат ObjectReferenceCache->IsNetRefHandlePreRegistered с аргументами Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает ObjectReferenceCache->IsNetRefHandlePreRegistered(Handle)
```

<a id="sym-1490679"></a>

## UObjectReplicationBridge::PreRegisterNewObjectReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 650 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::PreRegisterNewObjectReferenceHandle(UObject * Instance)
```

AST · строки 650–653

```
652 Возвращает ObjectReferenceCache->PreRegisterObjectReferenceHandle(Instance, GetReplicationSystem())
```

<a id="sym-1490680"></a>

## UObjectReplicationBridge::PreRegisterObjectWithReferenceHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 655 · function

```
void UObjectReplicationBridge::PreRegisterObjectWithReferenceHandle(const UObject * Instance,FNetRefHandle Handle)
```

Передаёт управление ObjectReferenceCache->AddPreRegisteredReference с аргументами Handle, Instance, ReplicationSystem. Сам вызов записан как отдельная инструкция.

AST · строки 655–658

```
657 Вызывает ObjectReferenceCache->AddPreRegisteredReference(Handle, Instance, ReplicationSystem)
```

<a id="sym-1490681"></a>

## UObjectReplicationBridge::IsReplicatingTransactionally

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 660 · function

```
bool UObjectReplicationBridge::IsReplicatingTransactionally() const
```

AST · строки 660–663

```
662 Возвращает GetReplicationSystem()->IsReplicatingTransactionally()
```

<a id="sym-1490682"></a>

## UObjectReplicationBridge::StartReplicatingNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 665 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::StartReplicatingNetObject(UObject * Instance,UE::Net::EReplicationFragmentTraits Traits,UE::Net::FNetObjectFactoryId NetFactoryId,bool bForceNewHandle)
```

AST с фрагментами · строки 665–835

```
667 Объявляет — using namespace UE::Net;
668 Объявляет — using namespace UE::Net::Private;
670 Объявляет — FNetRefHandle AllocatedRefHandle = ObjectReferenceCache->CreateObjectReferenceHandle(Instance, ReplicationSystem);
673 Если (!AllocatedRefHandle.IsValid())
675   Возвращает FNetRefHandle::GetInvalid()
679 Если (IsReplicatedHandle(AllocatedRefHandle) && RestartOrStopObjectPendingAsyncStopReplication(AllocatedRefHandle, bForceNewHandle))
681   Вызывает ensureMsgf(bForceNewHandle == false, TEXT("bForceNewHandle was requested for %s but it is already replicating. The object must stop replicating first or use async stop replication."), *PrintObjectFromNetRefHandle(AllocatedRefHandle))
682   Возвращает AllocatedRefHandle
685 Если (bRemoveDestructionInfoIfRestartingReplication)
687   Вызывает RemoveDestructionInfo(AllocatedRefHandle)
693 Если (bForceNewHandle)
695   Записывает в AllocatedRefHandle значение ObjectReferenceCache->ReassignObjectRefHandle(Instance, ReplicationSystem)
697   Если (!AllocatedRefHandle.IsValid())
699     Вызывает ensureMsgf(AllocatedRefHandle.IsValid(), TEXT("Reassignment for %s failed to return a valid handle"), *GetNameSafe(Instance))
700     Возвращает FNetRefHandle::GetInvalid()
704 Вызывает IRIS_PROFILER_SCOPE(StartReplicatingNetObject)
706 Объявляет — FFragmentRegistrationContext FragmentRegistrationContext(GetReplicationStateDescriptorRegistry(), ReplicationSystem, Traits, Instance);
709 Вызывает CallRegisterReplicationFragments(Instance, FragmentRegistrationContext, EFragmentRegistrationFlags::None)
711 Объявляет — const FReplicationFragments& RegisteredFragments = FFragmentRegistrationContextPrivateAccessor::GetReplicationFragments(FragmentRegistrationContext);
713 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
714   Если (RegisteredFragments.IsEmpty() && !FragmentRegistrationContext.IsFragmentlessNetObject())
717     Объявляет — TArray<FLifetimeProperty> ReplicatedProps;
718     Вызывает Instance->GetLifetimeReplicatedProps(ReplicatedProps)
720     Если (ReplicatedProps.IsEmpty())
722       Вызывает ensureMsgf(false, TEXT("NetObject %s (class %s) registered no fragments. Call SetIsFragmentlessNetObject if this is intentional."), *GetNameSafe(Instance), *GetNameSafe(Instance->GetClass()))
724     Иначе
726       Вызывает ensureMsgf(false, TEXT("NetObject %s (class %s) registered no fragments but GetLifetimeReplicatedProps returned %d variables. Make sure to call CreateAndRegisterFragmentsForObject in RegisterReplicationFragments"), *GetNameSafe(Instance), *GetNameSafe(Instance->GetClass()), ReplicatedProps.Num())
730   Иначе
730     Если (FragmentRegistrationContext.IsFragmentlessNetObject() && !RegisteredFragments.IsEmpty())
732       Вызывает ensureMsgf(false, TEXT("NetObject %s (class %s) says that it is Fragment-less but still created %d Fragments."), *GetNameSafe(Instance), *GetNameSafe(Instance->GetClass()), RegisteredFragments.Num())
738 Объявляет — const UObject* TemplateKey = FFragmentRegistrationContextPrivateAccessor::GetDefaultStateSource(FragmentRegistrationContext);
741 Если (!TemplateKey)
743   Записывает в TemplateKey значение Instance->GetArchetype()
747 Объявляет — FReplicationProtocolManager* ProtocolManager = GetReplicationProtocolManager();
749 Объявляет — FReplicationInstanceProtocolPtr InstanceProtocol(ProtocolManager->CreateInstanceProtocol(RegisteredFragments, FragmentRegistrationContext.GetFragmentTraits()));
751 Объявляет — FReplicationProtocolIdentifier ProtocolIdentifier = FReplicationProtocolManager::CalculateProtocolIdentifier(RegisteredFragments);
752 Объявляет — const FReplicationProtocol* ReplicationProtocol = ProtocolManager->GetReplicationProtocol(ProtocolIdentifier, TemplateKey);
753 Если (!ReplicationProtocol)
755   Объявляет — const FCreateReplicationProtocolParameters CreateProtocolParams { .TemplateKey = TemplateKey, .TypeStatsIndex = GetTypeStatsIndex(Instance->GetClass()) };
760   Записывает в ReplicationProtocol значение ProtocolManager->CreateReplicationProtocol(ProtocolIdentifier, RegisteredFragments, *Instance->GetClass()->GetName(), CreateProtocolParams)
762 Ветка препроцессора — #if UE_IRIS_VALIDATE_PROTOCOLS
763   Операция — else { const bool bIsValidProtocol = FReplicationProtocolManager::ValidateReplicationProtocol(ReplicationProtocol, RegisteredFragments)
766   Если (!bIsValidProtocol)
768     Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Error, TEXT("StartReplicatingNetObject Found invalid protocol ProtocolId:0x%x for Object named %s"), ReplicationProtocol->ProtocolIdentifier, *Instance->GetName())
769     Возвращает FNetRefHandle::GetInvalid()
771   Фрагмент с неоднозначным синтаксисом — }
774 Если (!ReplicationProtocol)
776   Вызывает UE_LOGF(LogIris, Error, "StartReplicatingNetObject - Failed to create protocol for %ls", ToCStr(Instance->GetPathName()))
777   Возвращает FNetRefHandle::GetInvalid()
780 Вызывает IRIS_PROFILER_PROTOCOL_NAME(ReplicationProtocol->DebugName->Name)
782 Объявляет — const FCreateNetObjectParams CreateNetObjectParams { .NetFactoryId = NetFactoryId, .IrisAsyncLoadingPriority = GetClassIrisAsyncLoadingPriority(Instance->GetClass()), .ReplicationProtocol = ReplicationProtocol, };
790 Объявляет — FNetHandle NetHandle = FNetHandleManager::GetOrCreateNetHandle(Instance);
791 Объявляет — FNetRefHandle RefHandle = InternalCreateNetObject(AllocatedRefHandle, NetHandle, CreateNetObjectParams);
793 Если (!RefHandle.IsValid())
795   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Warning, TEXT("StartReplicatingNetObject Failed to create NetRefHandle with ProtocolId:0x%x for Object named %s"), (ReplicationProtocol != nullptr ? ReplicationProtocol->ProtocolIdentifier : FReplicationProtocolIdentifier(0)), *Instance->GetName())
796   Возвращает FNetRefHandle::GetInvalid()
799 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("StartReplicatingNetObject Created %s [handle:%s|stable:%s] with ProtocolId:0x%x for Object named %s"), *RefHandle.ToString(), RefHandle.IsStatic()?TEXT("Static"):TEXT("Dynamic"), Instance->IsNameStableForNetworking()?TEXT("yes"):TEXT("no"), ReplicationProtocol->ProtocolIdentifier, *Instance->GetName() )
808 Объявляет — constexpr bool bBindInstanceProtocol = true;
809 Вызывает InternalAttachInstanceToNetRefHandle(RefHandle, bBindInstanceProtocol, InstanceProtocol.Get(), Instance, NetHandle)
810 Ветка препроцессора — #if WITH_PUSH_MODEL
811   Вызывает SetNetPushIdOnInstance(InstanceProtocol.Get(), NetHandle)
814 Объявляет — const FInternalNetRefIndex InternalReplicationIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
816 Вызывает check(NetFactoryId != InvalidNetObjectFactoryId)
817 Записывает в NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalReplicationIndex).NetFactoryId значение NetFactoryId
820 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = ReplicationSystem->GetReplicationSystemInternal();
821 Вызывает ReplicationSystemInternal->GetConditionals().InitPropertyCustomConditions(InternalReplicationIndex)
824 Вызывает ObjectsWithObjectReferences.SetBitValue(InternalReplicationIndex, EnumHasAnyFlags(InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::HasObjectReference))
826 Если (ShouldClassBeDeltaCompressed(Instance->GetClass()))
828   Вызывает ReplicationSystem->SetDeltaCompressionStatus(RefHandle, ENetObjectDeltaCompressionStatus::Allow)
832 Операция — (void)InstanceProtocol.Release()
834 Возвращает RefHandle
```

<a id="sym-1490683"></a>

## UObjectReplicationBridge::InternalStartReplicatingRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 837 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::InternalStartReplicatingRootObject(UObject * Instance,const FRootObjectReplicationParams & Params,UE::Net::FNetObjectFactoryId NetFactoryId)
```

AST · строки 837–913

```
839 Вызывает LLM_SCOPE_BYTAG(IrisState)
841 Объявляет — using namespace UE::Net;
842 Объявляет — using namespace UE::Net::Private;
844 Если (bBlockStartRootObjectReplication)
846   Вызывает ensureMsgf(false, TEXT("StartReplicatingRootObject is not allowed during this operation. %s will not be replicated"), *GetNameSafe(Instance))
847   Возвращает FNetRefHandle::GetInvalid()
850 Если (!ensureMsgf(!Instance->IsTemplate(), TEXT("Object %s cannot be replicated because it's an %s"), *GetNameSafe(Instance), Instance->HasAnyFlags(RF_ArchetypeObject)?TEXT("Archetype"):TEXT("DefaultObject")))
853   Возвращает FNetRefHandle::GetInvalid()
856 Объявляет — EReplicationFragmentTraits Traits = EReplicationFragmentTraits::CanReplicate;
857 Обновляет Traits операцией |= с Params.bNeedsPreUpdate ? EReplicationFragmentTraits::NeedsPreSendUpdate : EReplicationFragmentTraits::None
860 Объявляет — FNetRefHandle RefHandle = StartReplicatingNetObject(Instance, Traits, NetFactoryId, Params.bForceNewHandle);
862 Если (!RefHandle.IsValid())
864   Возвращает FNetRefHandle::GetInvalid()
864   Операция — ;
868 Объявляет — const FInternalNetRefIndex ObjectIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
871 Объявляет — float PollFrequency = Params.PollFrequency;
872 Вызывает FindOrCachePollFrequency(Instance->GetClass(), PollFrequency)
873 Вызывает PollFrequencyLimiter->SetPollFrequency(ObjectIndex, PollFrequency)
875 Если (Params.bNeedsWorldLocationUpdate)
877   Объявляет — FWorldLocations& WorldLocations = ReplicationSystem->GetReplicationSystemInternal()->GetWorldLocations();
878   Вызывает WorldLocations.InitObjectInfoCache(ObjectIndex)
879   Вызывает ForceUpdateWorldLocation(RefHandle, ObjectIndex)
883 Объявляет — const bool bRequireForceEnabled = Params.StaticPriority > 0.0f;
884 Объявляет — const FNetObjectPrioritizerHandle PrioritizerHandle = GetPrioritizer(Instance->GetClass(), bRequireForceEnabled);
887 Если (Params.StaticPriority > 0.0f && PrioritizerHandle == InvalidNetObjectPrioritizerHandle)
889   Вызывает ReplicationSystem->SetStaticPriority(RefHandle, Params.StaticPriority)
891 Иначе
893   Если (PrioritizerHandle != InvalidNetObjectPrioritizerHandle)
895     Вызывает ReplicationSystem->SetPrioritizer(RefHandle, PrioritizerHandle)
897   Иначе
897     Если (Params.bNeedsWorldLocationUpdate || HasRepTag(ReplicationSystem->GetReplicationProtocol(RefHandle), RepTag_WorldLocation))
899       Вызывает ReplicationSystem->SetPrioritizer(RefHandle, DefaultSpatialNetObjectPrioritizerHandle)
904 Вызывает AssignDynamicFilter(Instance, Params, RefHandle)
907 Если (Params.bNeedsWorldLocationUpdate && !Params.bIsDormant)
909   Вызывает OptionallySetObjectRequiresFrequentWorldLocationUpdate(RefHandle, true)
912 Возвращает RefHandle
```

<a id="sym-1490684"></a>

## UObjectReplicationBridge::StartReplicatingRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 915 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::StartReplicatingRootObject(UObject * Instance,const FRootObjectReplicationParams & Params,UE::Net::FNetObjectFactoryId NetFactoryId)
```

Возвращает результат InternalStartReplicatingRootObject с аргументами Instance, Params, NetFactoryId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает InternalStartReplicatingRootObject(Instance, Params, NetFactoryId)
```

<a id="sym-1490685"></a>

## UObjectReplicationBridge::StartReplicatingRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 920 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::StartReplicatingRootObject(UObject * Instance,UE::Net::FNetObjectFactoryId NetFactoryId)
```

AST · строки 920–941

```
922 Объявляет — using namespace UE::Net;
924 Вызывает LLM_SCOPE_BYTAG(IrisState)
926 Если (UNetObjectFactory* NetObjectFactory = GetNetFactory(NetFactoryId))
928   Объявляет — FRootObjectReplicationParamsContext ParamsContext;
929   Объявляет — FRootObjectReplicationParams Params;
930   Записывает в ParamsContext.Object значение Instance
931   Записывает в ParamsContext.Reason значение ERootObjectReplicationParamsReason::StartReplication
932   Вызывает NetObjectFactory->FillRootObjectReplicationParams(ParamsContext, Params)
934   Возвращает InternalStartReplicatingRootObject(Instance, Params, NetFactoryId)
936 Иначе
938   Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("%hs: Unknown NetObjectFactory (Id: %u)"), __FUNCTION__, NetFactoryId)
939   Возвращает FNetRefHandle::GetInvalid()
```

<a id="sym-1490686"></a>

## UObjectReplicationBridge::AssignDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 943 · function

```
void UObjectReplicationBridge::AssignDynamicFilter(UObject * Instance,const FRootObjectReplicationParams & Params,FNetRefHandle RefHandle)
```

AST · строки 943–976

```
945 Объявляет — using namespace UE::Net;
947 Если (!bEnableFilterMappings)
949   Завершает вызов без значения
952 Объявляет — FNetObjectFilterHandle FilterHandle = InvalidNetObjectFilterHandle;
953 Объявляет — FName FilterConfigProfile;
955 Если (Params.bUseExplicitDynamicFilter)
957   Если (Params.ExplicitDynamicFilterName != NAME_None)
959     Записывает в FilterHandle значение ReplicationSystem->GetFilterHandle(Params.ExplicitDynamicFilterName)
961     Вызывает UE_CLOGF(FilterHandle == InvalidNetObjectFilterHandle, LogIris, Error, "Could not assign explicit dynamic filter to %ls. No filters named %ls exist", *GetPathNameSafe(Instance), *Params.ExplicitDynamicFilterName.ToString() )
962     Вызывает ensure(FilterHandle != InvalidNetObjectFilterHandle)
965 Иначе
965   Если (Params.bUseClassConfigDynamicFilter)
967     Объявляет — constexpr bool bRequireForceEnabled = false;
968     Записывает в FilterHandle значение GetDynamicFilter(Instance->GetClass(), bRequireForceEnabled, FilterConfigProfile)
971 Если (FilterHandle != InvalidNetObjectFilterHandle)
973   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("StartReplicatingRootObject Filter: %s will be used for %s. (FilterProfile: %s)"), *(ReplicationSystem->GetFilterName(FilterHandle).ToString()), *NetRefHandleManager->PrintObjectFromNetRefHandle(RefHandle), *FilterConfigProfile.ToString())
974   Вызывает ReplicationSystem->SetFilter(RefHandle, FilterHandle, FilterConfigProfile)
```

<a id="sym-1490687"></a>

## UObjectReplicationBridge::StartReplicatingSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 978 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::StartReplicatingSubObject(UObject * Instance,const FSubObjectReplicationParams & Params,UE::Net::FNetObjectFactoryId NetFactoryId)
```

AST с фрагментами · строки 978–1073

```
980 Вызывает LLM_SCOPE_BYTAG(IrisState)
982 Объявляет — using namespace UE::Net;
983 Объявляет — using namespace UE::Net::Private;
985 Объявляет — const FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
986 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
988 Объявляет — const FInternalNetRefIndex RootObjectIndex = LocalNetRefHandleManager.GetInternalIndex(Params.RootObjectHandle);
990 Если (!ensureMsgf(!Instance->IsTemplate(), TEXT("Iris cannot replicate subobject %s with root %s because it's an %s"), *GetNameSafe(Instance), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(RootObjectIndex)), Instance->HasAnyFlags(RF_ArchetypeObject)?TEXT("Archetype"):TEXT("DefaultObject")))
993   Возвращает FNetRefHandle::GetInvalid()
996 Если (!ensureMsgf(IsReplicatedHandle(Params.RootObjectHandle), TEXT("Root %s (%s) must be replicated for subobject %s to replicate."), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(RootObjectIndex)), *Params.RootObjectHandle.ToString(), *GetNameSafe(Instance)))
999   Возвращает FNetRefHandle::GetInvalid()
1002 Если (!LocalNetRefHandleManager.IsScopableIndex(RootObjectIndex))
1004   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Warning, TEXT("Root %s (%s) must be in scope for subobject %s to replicate."), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(RootObjectIndex)), *Params.RootObjectHandle.ToString(), *GetNameSafe(Instance))
1006   Возвращает FNetRefHandle::GetInvalid()
1010 Если (Params.ParentSubObjectHandle.IsValid() && (Params.ParentSubObjectHandle != Params.RootObjectHandle))
1012   Если (!ensureMsgf(NetRefHandleManager->GetRootObjectOfSubObject(Params.ParentSubObjectHandle) == Params.RootObjectHandle, TEXT("ParentSubObjectHandle %s must be a replicated subobject with same RootObjectHandle %s. Trying to add subobject: %s"), *LocalNetRefHandleManager.PrintObjectFromNetRefHandle(Params.ParentSubObjectHandle), *LocalNetRefHandleManager.PrintObjectFromNetRefHandle(Params.RootObjectHandle), *GetNameSafe(Instance)))
1015     Возвращает FNetRefHandle::GetInvalid()
1021 Объявляет — const FNetRefHandle PotentiallyPreRegisteredHandle = GetObjectReferenceCache()->GetObjectReferenceHandleFromObject(Instance);
1022 Если (PotentiallyPreRegisteredHandle.IsValid() && IsNetRefHandlePreRegistered(PotentiallyPreRegisteredHandle))
1024   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Error, TEXT("StartReplicatingSubObject attempted to replicate pre-registered object %s."), *GetFullNameSafe(Instance))
1025   Вызывает ensureMsgf(false, TEXT("Attempted to replicate a pre-registered subobject"))
1026   Возвращает FNetRefHandle::GetInvalid()
1030 Объявляет — FNetRefHandle SubObjectRefHandle = GetReplicatedRefHandle(Instance);
1031 Если (SubObjectRefHandle.IsValid() && RestartOrStopObjectPendingAsyncStopReplication(SubObjectRefHandle, Params.bForceNewHandle))
1034   Объявляет — const FNetRefHandle ExistingRootObjectHandle = LocalNetRefHandleManager.GetRootObjectOfSubObject(SubObjectRefHandle);
1035   Если (Params.RootObjectHandle != ExistingRootObjectHandle)
1037     Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Error, TEXT("StartReplicatingSubObject attempted to replicate already replicating subobject (%s) with a different rootobject (%s)."), *LocalNetRefHandleManager.PrintObjectFromNetRefHandle(SubObjectRefHandle), *LocalNetRefHandleManager.PrintObjectFromNetRefHandle(Params.RootObjectHandle))
1039     Вызывает ensureMsgf(false, TEXT("Attempted to replicate already replicating subobject with a different root"))
1041   Возвращает SubObjectRefHandle
1044 Объявляет — const EReplicationFragmentTraits Traits = EReplicationFragmentTraits::CanReplicate;
1045 Записывает в SubObjectRefHandle значение StartReplicatingNetObject(Instance, Traits, NetFactoryId, Params.bForceNewHandle)
1047 Если (!SubObjectRefHandle.IsValid())
1049   Возвращает FNetRefHandle::GetInvalid()
1054 Если (Params.ParentSubObjectHandle.IsValid() && Params.ParentSubObjectHandle != Params.RootObjectHandle)
1056   Вызывает InternalAddSubObject(Params.ParentSubObjectHandle, SubObjectRefHandle, Params.InsertRelativeToSubObjectHandle, Params.InsertionOrder, Params.ChildSubObjectsReplicationOrder)
1057   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("StartReplicatingChildSubObject Added %s RelativeToSubObjectHandle %s"), *PrintObjectFromNetRefHandle(SubObjectRefHandle), *PrintObjectFromNetRefHandle(Params.InsertRelativeToSubObjectHandle))
1059 Иначе
1061   Вызывает InternalAddSubObject(Params.RootObjectHandle, SubObjectRefHandle, Params.InsertRelativeToSubObjectHandle, Params.InsertionOrder, Params.ChildSubObjectsReplicationOrder)
1062   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("StartReplicatingSubObject Added %s RelativeToSubObjectHandle %s"), *PrintObjectFromNetRefHandle(SubObjectRefHandle), *PrintObjectFromNetRefHandle(Params.InsertRelativeToSubObjectHandle))
1067 Вызывает SetPollWithObject(Params.RootObjectHandle, SubObjectRefHandle)
1070 Вызывает SetSubObjectDormancyStatus(SubObjectRefHandle, Params.RootObjectHandle)
1072 Возвращает SubObjectRefHandle
```

<a id="sym-1490688"></a>

## ConvertDetachReasonFromInternalToPublic

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1075 · function

```
UE::Net::EDetachReason ConvertDetachReasonFromInternalToPublic(UE::Net::Private::EInternalDetachReason InternalDetachReason)
```

AST · строки 1075–1114

```
1077 Объявляет — using namespace UE::Net;
1078 Объявляет — using namespace UE::Net::Private;
1079 Выбор ветви — switch (InternalDetachReason)
1081   Ветка EInternalDetachReason::Normal
1083     Возвращает EDetachReason::Stopped
1086   Ветка EInternalDetachReason::NotRelevant
1088     Возвращает EDetachReason::NoLongerRelevant
1091   Ветка EInternalDetachReason::StaticDestroyed
1093     Возвращает EDetachReason::StaticDestroyed
1096   Ветка EInternalDetachReason::ProxyReuse
1099     Вызывает ensureMsgf(false, TEXT("ProxyReuse isn't a public DetachReason"))
1100     Выходит из ближайшего цикла или switch — break;
1102   Ветка EInternalDetachReason::TornOff
1104     Возвращает EDetachReason::TornOff
1107   Ветка default
1109     Вызывает ensureMsgf(false, TEXT("Missing entry!"))
1110     Выходит из ближайшего цикла или switch — break;
1113 Возвращает EDetachReason::Stopped
```

<a id="sym-1490689"></a>

## UObjectReplicationBridge::DestroyNetObjectFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1116 · function

```
void UObjectReplicationBridge::DestroyNetObjectFromRemote(UE::Net::FInternalNetRefIndex InternalObjectIndex,UE::Net::Private::EInternalDetachReason InternalDetachReason)
```

AST · строки 1116–1168

```
1118 Объявляет — using namespace UE::Net;
1119 Объявляет — using namespace UE::Net::Private;
1121 Если (InternalObjectIndex == InvalidInternalNetRefIndex)
1123   Завершает вызов без значения
1126 Вызывает ensure(InternalDetachReason != EInternalDetachReason::Max)
1128 Объявляет — FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalObjectIndex);
1130 Записывает в ObjectData.bTearOff значение (InternalDetachReason == EInternalDetachReason::TornOff)
1131 Записывает в ObjectData.InternalDetachReason значение InternalDetachReason
1134 Записывает в ObjectData.bPendingEndReplication значение 1U
1137 Если (InternalDetachReason != EInternalDetachReason::ProxyReuse)
1140   Объявляет — EDetachReason PublicDetachReason = ConvertDetachReasonFromInternalToPublic(InternalDetachReason);
1142   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("DestroyNetObjectFromRemote for %s | InternalReason: %s | PublicReason: %s"), *NetRefHandleManager->PrintObjectFromIndex(InternalObjectIndex), LexToString(InternalDetachReason), LexToString(PublicDetachReason))
1144   Объявляет — const FNetRefHandle DestroyedObjectHandle = ObjectData.RefHandle;
1145   Вызывает ensureMsgf(DestroyedObjectHandle.IsValid(), TEXT("Object with InternalIndex assigned an invalid handle: %s"), *NetRefHandleManager->PrintObjectFromIndex(InternalObjectIndex))
1146   Если (!DestroyedObjectHandle.IsValid())
1148     Завершает вызов без значения
1151   Если (ObjectData.IsRootObject())
1155     Вызывает DetachRootObjectFromRemote(DestroyedObjectHandle, PublicDetachReason, ObjectData.NetFactoryId)
1157   Иначе
1159     Вызывает DetachSubObjectFromRemote(DestroyedObjectHandle, PublicDetachReason, ObjectData.NetFactoryId)
1164 Вызывает InternalDetachInstanceFromNetRefHandle(InternalObjectIndex)
1167 Вызывает InternalDestroyNetObject(InternalObjectIndex)
```

<a id="sym-1490690"></a>

## UObjectReplicationBridge::SetSubObjectDormancyStatus

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1170 · function

```
void UObjectReplicationBridge::SetSubObjectDormancyStatus(FNetRefHandle SubObjectRefHandle,FNetRefHandle OwnerRefHandle)
```

AST · строки 1170–1181

```
1172 Объявляет — using namespace UE::Net;
1173 Объявляет — using namespace UE::Net::Private;
1175 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = *NetRefHandleManager;
1176 Объявляет — const FInternalNetRefIndex SubObjectInternalIndex = LocalNetRefHandleManager.GetInternalIndex(SubObjectRefHandle);
1177 Объявляет — const FInternalNetRefIndex OwnerInternalIndex = LocalNetRefHandleManager.GetInternalIndex(OwnerRefHandle);
1179 Объявляет — FNetBitArrayView DormantObjects = LocalNetRefHandleManager.GetWantToBeDormantInternalIndices();
1180 Вызывает DormantObjects.SetBitValue(SubObjectInternalIndex, DormantObjects.GetBit(OwnerInternalIndex))
```

<a id="sym-1490691"></a>

## UObjectReplicationBridge::SetSubObjectNetCondition

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1183 · function

```
void UObjectReplicationBridge::SetSubObjectNetCondition(FNetRefHandle SubObjectRefHandle,ELifetimeCondition Condition)
```

AST · строки 1183–1209

```
1185 Объявляет — using namespace UE::Net;
1186 Объявляет — using namespace UE::Net::Private;
1189 Операция — static_assert(ELifetimeCondition::COND_Max <= INT8_MAX);
1191 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
1192 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
1194 Объявляет — const FInternalNetRefIndex SubObjectInternalIndex = LocalNetRefHandleManager.GetInternalIndex(SubObjectRefHandle);
1195 Объявляет — bool bWasModified = false;
1197 Если (LocalNetRefHandleManager.SetSubObjectNetCondition(SubObjectInternalIndex, (int8)Condition, bWasModified))
1199   Если (bWasModified)
1201     Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("SetSubObjectNetCondition for SubObject %s Condition %s"), *PrintObjectFromNetRefHandle(SubObjectRefHandle), *UEnum::GetValueAsString<ELifetimeCondition>(Condition))
1202     Вызывает MarkNetObjectStateDirty(ReplicationSystem->GetId(), SubObjectInternalIndex)
1205 Иначе
1207   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Warning, TEXT("Failed to Set SubObjectNetCondition for SubObject %s Condition %s"), *PrintObjectFromNetRefHandle(SubObjectRefHandle), *UEnum::GetValueAsString<ELifetimeCondition>(Condition))
```

<a id="sym-1490692"></a>

## UObjectReplicationBridge::IsRootObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1211 · function

```
bool UObjectReplicationBridge::IsRootObject(FNetRefHandle RootObjectHandle) const
```

AST · строки 1211–1214

```
1213 Возвращает GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager().IsRootObject(RootObjectHandle)
```

<a id="sym-1490693"></a>

## UObjectReplicationBridge::GetRootObjectOfAnyObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1216 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::GetRootObjectOfAnyObject(FNetRefHandle NetRefHandle) const
```

AST · строки 1216–1219

```
1218 Возвращает GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager().GetRootObjectOfAnyObject(NetRefHandle)
```

<a id="sym-1490694"></a>

## UObjectReplicationBridge::GetRootObjectOfSubObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1221 · function

```
UE::Net::FNetRefHandle UObjectReplicationBridge::GetRootObjectOfSubObject(FNetRefHandle SubObjectHandle) const
```

AST · строки 1221–1224

```
1223 Возвращает GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager().GetRootObjectOfSubObject(SubObjectHandle)
```

<a id="sym-1490695"></a>

## UObjectReplicationBridge::AddDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1227 · function

```
void UObjectReplicationBridge::AddDependentObject(FNetRefHandle ParentHandle,FNetRefHandle DependentHandle,UE::Net::EDependentObjectSchedulingHint SchedulingHint)
```

AST · строки 1227–1247

```
1229 Объявляет — using namespace UE::Net;
1230 Объявляет — using namespace UE::Net::Private;
1232 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
1233 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
1235 Если (LocalNetRefHandleManager.AddDependentObject(ParentHandle, DependentHandle, SchedulingHint))
1237   Объявляет — FReplicationFiltering& Filtering = ReplicationSystemInternal->GetFiltering();
1238   Объявляет — const FInternalNetRefIndex DependentInternalIndex = LocalNetRefHandleManager.GetInternalIndex(DependentHandle);
1239   Вызывает Filtering.NotifyAddedDependentObject(DependentInternalIndex)
1241   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("AddDependentObject Added dependent object %s to parent %s"), *PrintObjectFromNetRefHandle(DependentHandle), *PrintObjectFromNetRefHandle(ParentHandle))
1243 Иначе
1245   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Warning , TEXT("AddDependentObject Failed to add dependent object %s to parent %s"), *PrintObjectFromNetRefHandle(DependentHandle), *PrintObjectFromNetRefHandle(ParentHandle))
```

<a id="sym-1490696"></a>

## UObjectReplicationBridge::RemoveDependentObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1249 · function

```
void UObjectReplicationBridge::RemoveDependentObject(FNetRefHandle ParentHandle,FNetRefHandle DependentHandle)
```

AST · строки 1249–1268

```
1251 Объявляет — using namespace UE::Net;
1252 Объявляет — using namespace UE::Net::Private;
1254 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("RemoveDependentObject Removing dependent object %s from parent %s"), *DependentHandle.ToString(), *ParentHandle.ToString())
1256 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
1259 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
1260 Вызывает LocalNetRefHandleManager.RemoveDependentObject(ParentHandle, DependentHandle)
1262 Объявляет — const FInternalNetRefIndex DependentInternalIndex = LocalNetRefHandleManager.GetInternalIndex(DependentHandle);
1263 Если (DependentInternalIndex != InvalidInternalNetRefIndex)
1265   Объявляет — FReplicationFiltering& Filtering = ReplicationSystemInternal->GetFiltering();
1266   Вызывает Filtering.NotifyRemovedDependentObject(DependentInternalIndex)
```

<a id="sym-1490697"></a>

## UObjectReplicationBridge::AddCreationDependencyLink

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1270 · function

```
void UObjectReplicationBridge::AddCreationDependencyLink(FNetRefHandle Parent,FNetRefHandle Child)
```

AST · строки 1270–1288

```
1272 Объявляет — using namespace UE::Net;
1273 Объявляет — using namespace UE::Net::Private;
1275 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
1276 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
1278 Объявляет — const bool bSuccess = LocalNetRefHandleManager.AddCreationDependency(Parent, Child);
1280 Если (bSuccess)
1282   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("AddCreationDependencyLink Added creation dependency between child: %s and parent: %s"), *PrintObjectFromNetRefHandle(Child), *PrintObjectFromNetRefHandle(Parent))
1284 Иначе
1286   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Warning , TEXT("AddCreationDependencyLink Failed to add creation dependent between child: %s and parent: %s"), *PrintObjectFromNetRefHandle(Child), *PrintObjectFromNetRefHandle(Parent))
```

<a id="sym-1490698"></a>

## UObjectReplicationBridge::RemoveCreationDependencyLink

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1290 · function

```
void UObjectReplicationBridge::RemoveCreationDependencyLink(FNetRefHandle Parent,FNetRefHandle Child)
```

AST · строки 1290–1299

```
1292 Объявляет — using namespace UE::Net;
1293 Объявляет — using namespace UE::Net::Private;
1295 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
1296 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
1298 Вызывает LocalNetRefHandleManager.RemoveCreationDependency(Parent, Child)
```

<a id="sym-1490699"></a>

## UObjectReplicationBridge::WriteNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1301 · function

```
bool UObjectReplicationBridge::WriteNetRefHandleCreationInfo(FReplicationBridgeSerializationContext & Context,FNetRefHandle Handle,UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

AST с фрагментами · строки 1301–1355

```
1303 Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopeLock ScopeLock(&WriteNetRefHandleCreationCS))
1303 Операция — ;
1304 Объявляет — using namespace UE::Net;
1305 Объявляет — using namespace UE::Net::Private;
1307 Вызывает check(!Context.bIsDestructionInfo)
1310 Если (!NetRefHandleManager->IsLocal(InternalObjectIndex))
1312   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Error, TEXT("WriteNetRefHandleCreationInfo: Cannot write creationinfo for %s ( InternalIndex: %u ), since it is no longer a valid object."), *Handle.ToString(), InternalObjectIndex)
1313   Вызывает ensureMsgf(false, TEXT("Cannot write creationinfo for %s ( InternalIndex: %u ), since it is no longer a valid object."), *Handle.ToString(), InternalObjectIndex)
1314   Возвращает false
1317 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalObjectIndex);
1320 Если (const FNetObjectCreationHeader* Header = ObjectData.bHasCachedCreationInfo ? NetRefHandleManager->GetCachedCreationInfo(InternalObjectIndex) : nullptr)
1326   Объявляет — UNetObjectFactory* Factory = GetNetFactory(Header->GetNetFactoryId());
1327   Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("WriteNetRefHandleCreationInfo (cached) for %s : Factory: %s (id:%u) Header: %s"), *Handle.ToString(), *GetNameSafe(Factory), Header->GetNetFactoryId(), *Header->ToString())
1328   Возвращает Factory->WriteHeader(Handle, Context.SerializationContext, Header)
1332 Объявляет — const UE::Net::FReplicationProtocol* Protocol = ObjectData.Protocol;
1333 Если (!Protocol)
1335   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Error, TEXT("WriteNetRefHandleCreationInfo: Cannot write creationinfo for %s, since protocol has been detached"), *Handle.ToString())
1336   Вызывает ensureMsgf(Protocol, TEXT("WriteNetRefHandleCreationInfo: Cannot write creationinfo for %s, since protocol has been detached"), *Handle.ToString())
1337   Возвращает false
1340 Объявляет — const FNetObjectFactoryId FactoryId = ObjectData.NetFactoryId;
1342 Объявляет — UNetObjectFactory* Factory = GetNetFactory(FactoryId);
1343 Вызывает check(Factory)
1344 Объявляет — TUniquePtr<FNetObjectCreationHeader> Header = Factory->CreateHeader(Handle, Protocol->ProtocolIdentifier);
1346 Если (!Header.IsValid())
1348   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("WriteNetRefHandleCreationInfo: CreateHeader via %s failed for %s"), *GetNameSafe(Factory), *Handle.ToString())
1349   Возвращает false
1352 Вызывает UE_LOG_BRIDGEID(LogIris, VeryVerbose, TEXT("WriteNetRefHandleCreationInfo (new) for %s : Factory: %s (id:%u) Header: %s"), *Handle.ToString(), *GetNameSafe(Factory), FactoryId, *Header->ToString())
1354 Возвращает Factory->WriteHeader(Handle, Context.SerializationContext, Header.Get())
```

<a id="sym-1490700"></a>

## UObjectReplicationBridge::CacheNetRefHandleCreationInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1357 · function

```
bool UObjectReplicationBridge::CacheNetRefHandleCreationInfo(FNetRefHandle Handle)
```

AST · строки 1357–1389

```
1359 Объявляет — using namespace UE::Net;
1360 Объявляет — using namespace UE::Net::Private;
1362 Объявляет — const FReplicationProtocol* Protocol = GetReplicationSystem()->GetReplicationProtocol(Handle);
1363 Если (!Protocol)
1365   Возвращает false
1368 Объявляет — const FInternalNetRefIndex ObjectIndex = NetRefHandleManager->GetInternalIndex(Handle);
1369 Если (ObjectIndex == InvalidInternalNetRefIndex)
1371   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("CacheNetRefHandleCreationInfo cannot cache creation info for %s: no internal index assigned to it"), *Handle.ToString())
1372   Вызывает ensureMsgf(false, TEXT("CacheNetRefHandleCreationInfo cannot cache creation info for %s: no internal index assigned to it"), *Handle.ToString())
1373   Возвращает false
1376 Объявляет — const FNetObjectFactoryId FactoryId = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex).NetFactoryId;
1378 Объявляет — UNetObjectFactory* Factory = GetNetFactory(FactoryId);
1379 Вызывает check(Factory)
1380 Объявляет — TUniquePtr<FNetObjectCreationHeader> Header = Factory->CreateHeader(Handle, Protocol->ProtocolIdentifier);
1382 Если (!Header.IsValid())
1384   Возвращает false
1387 Вызывает NetRefHandleManager->StoreCachedCreationInfo(ObjectIndex, MoveTemp(Header))
1388 Возвращает true
```

<a id="sym-1490701"></a>

## UObjectReplicationBridge::StopReplicatingNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1391 · function

```
void UObjectReplicationBridge::StopReplicatingNetObject(UObject * Instance,EEndReplicationFlags EndReplicationFlags)
```

AST · строки 1391–1399

```
1393 Объявляет — const FNetRefHandle RefHandle = GetReplicatedRefHandle(Instance, EGetRefHandleFlags::EvenIfGarbage);
1394 Если (RefHandle.IsValid())
1396   Вызывает ensureMsgf(IsValid(Instance), TEXT("Calling StopReplicatingNetObject for Invalid Object: %s."), *PrintObjectFromNetRefHandle(RefHandle))
1397   Вызывает StopReplicatingNetRefHandle(RefHandle, EndReplicationFlags)
```

<a id="sym-1490702"></a>

## UObjectReplicationBridge::DetachRootObjectFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1401 · function

```
void UObjectReplicationBridge::DetachRootObjectFromRemote(FNetRefHandle RootObjectHandle,UE::Net::EDetachReason DetachReason,UE::Net::FNetObjectFactoryId NetFactoryId)
```

AST · строки 1401–1481

```
1403 Объявляет — using namespace UE::Net;
1404 Объявляет — using namespace UE::Net::Private;
1406 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("%hs: %s Reason: %s"), __FUNCTION__, *PrintObjectFromNetRefHandle(RootObjectHandle), LexToString(DetachReason))
1408 Если (!FNetObjectFactoryRegistry::IsValidFactoryId(NetFactoryId))
1410   Вызывает ensureMsgf(false, TEXT("Received invalid netfactory: %u for %s"), NetFactoryId, *PrintObjectFromNetRefHandle(RootObjectHandle))
1411   Завершает вызов без значения
1414 Объявляет — UNetObjectFactory* RootObjectFactory = GetNetFactory(NetFactoryId);
1416 Объявляет — const FInternalNetRefIndex DetachedInternalIndex = NetRefHandleManager->GetInternalIndex(RootObjectHandle);
1419 Объявляет — UObject* RootObjectInstance = GetObjectFromReferenceHandle(RootObjectHandle);
1421 Объявляет — const UNetObjectFactory::FSubObjectDetachContext SubObjectDetachContext { .RootObject = RootObjectInstance, .RootObjectHandle = RootObjectHandle, .RootObjectDetachReason = DetachReason, };
1429 Перебор — for (const FInternalNetRefIndex SubObjectInternalIndex : NetRefHandleManager->GetChildSubObjects(DetachedInternalIndex))
1431   Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("%hs: Subobject %s | Reason: %s"), __FUNCTION__, *NetRefHandleManager->PrintObjectFromIndex(SubObjectInternalIndex), LexToString(DetachReason))
1433   Объявляет — FNetRefHandleManager::FReplicatedObjectData& SubObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(SubObjectInternalIndex);
1435   Записывает в SubObjectData.bTearOff значение DetachReason == EDetachReason::TornOff
1436   Записывает в SubObjectData.bPendingEndReplication значение 1U
1438   Объявляет — const FNetRefHandle SubObjectHandle = SubObjectData.RefHandle;
1440   Объявляет — const UNetObjectFactory::FDetachContext DetachContext { .DetachedInstance = GetObjectFromReferenceHandle(SubObjectHandle), .DetachedObjectHandle = SubObjectHandle, .Reason = DetachReason, };
1447   Если (OnSubObjectDetached.IsBound())
1449     Вызывает OnSubObjectDetached.Broadcast(SubObjectHandle, DetachContext.DetachedInstance, RootObjectHandle, RootObjectInstance, DetachReason)
1453   Вызывает RootObjectFactory->SubObjectDetachedFromReplication(DetachContext, SubObjectDetachContext)
1456   Если (UNetObjectFactory* SubObjectFactory = GetNetFactory(SubObjectData.NetFactoryId))
1458     Вызывает SubObjectFactory->DetachedFromReplication(DetachContext, SubObjectDetachContext)
1461   Вызывает UnregisterInstance(SubObjectInternalIndex)
1466 Если (OnRootObjectDetached.IsBound())
1468   Вызывает OnRootObjectDetached.Broadcast(RootObjectHandle, RootObjectInstance, DetachReason)
1471 Объявляет — const UNetObjectFactory::FDetachContext DetachContext { .DetachedInstance = RootObjectInstance, .DetachedObjectHandle = RootObjectHandle, .Reason = DetachReason, };
1478 Вызывает RootObjectFactory->DetachedFromReplication(DetachContext, {})
1480 Вызывает UnregisterInstance(DetachedInternalIndex)
```

<a id="sym-1490703"></a>

## UObjectReplicationBridge::DetachSubObjectFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1483 · function

```
void UObjectReplicationBridge::DetachSubObjectFromRemote(FNetRefHandle DetachedSubObjectHandle,UE::Net::EDetachReason DetachReason,UE::Net::FNetObjectFactoryId NetFactoryId)
```

AST · строки 1483–1544

```
1485 Объявляет — using namespace UE::Net;
1486 Объявляет — using namespace UE::Net::Private;
1488 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("%hs: %s Reason: %s"), __FUNCTION__, *PrintObjectFromNetRefHandle(DetachedSubObjectHandle), LexToString(DetachReason))
1490 Если (!FNetObjectFactoryRegistry::IsValidFactoryId(NetFactoryId))
1492   Вызывает ensureMsgf(false, TEXT("Received invalid netfactory: %u for %s"), NetFactoryId, *PrintObjectFromNetRefHandle(DetachedSubObjectHandle))
1493   Завершает вызов без значения
1496 Объявляет — UNetObjectFactory* SubObjectFactory = GetNetFactory(NetFactoryId);
1498 Объявляет — const FInternalNetRefIndex SubObjectInternalIndex = NetRefHandleManager->GetInternalIndex(DetachedSubObjectHandle);
1500 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& DetachedSubObjectData = NetRefHandleManager->GetReplicatedObjectData(SubObjectInternalIndex);
1502 Если (!DetachedSubObjectData.IsSubObject())
1504   Вызывает ensureMsgf(false, TEXT("Detached obbject %s is not a subobject."), *PrintObjectFromNetRefHandle(DetachedSubObjectHandle))
1505   Завершает вызов без значения
1509 Объявляет — UObject* DetachedSubObjectInstance = GetObjectFromReferenceHandle(DetachedSubObjectHandle);
1511 Объявляет — const FInternalNetRefIndex RootObjectIndex = DetachedSubObjectData.SubObjectRootIndex;
1512 Объявляет — const FNetRefHandle RootObjectHandle = NetRefHandleManager->GetNetRefHandleFromInternalIndex(RootObjectIndex);
1513 Объявляет — UObject* RootObjectInstance = GetObjectFromReferenceHandle(RootObjectHandle);
1514 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& RootObjectData = NetRefHandleManager->GetReplicatedObjectData(RootObjectIndex);
1516 Если (OnSubObjectDetached.IsBound())
1518   Вызывает OnSubObjectDetached.Broadcast(DetachedSubObjectHandle, DetachedSubObjectInstance, RootObjectHandle, RootObjectInstance, DetachReason)
1521 Объявляет — const UNetObjectFactory::FDetachContext DetachContext { .DetachedInstance = DetachedSubObjectInstance, .DetachedObjectHandle = DetachedSubObjectHandle, .Reason = DetachReason, };
1528 Объявляет — const UNetObjectFactory::FSubObjectDetachContext SubObjectDetachContext { .RootObject = RootObjectInstance, .RootObjectHandle = RootObjectHandle, .RootObjectDetachReason = EDetachReason::RootObjectStillRelevant, };
1536 Если (UNetObjectFactory* RootObjectFactory = GetNetFactory(RootObjectData.NetFactoryId))
1538   Вызывает RootObjectFactory->SubObjectDetachedFromReplication(DetachContext, SubObjectDetachContext)
1541 Вызывает SubObjectFactory->DetachedFromReplication(DetachContext, SubObjectDetachContext)
1543 Вызывает UnregisterInstance(SubObjectInternalIndex)
```

<a id="sym-1490704"></a>

## UObjectReplicationBridge::RegisterRemoteInstance

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1546 · function

```
void UObjectReplicationBridge::RegisterRemoteInstance(FNetRefHandle RefHandle,UObject * Instance,const UE::Net::FReplicationProtocol * Protocol,UE::Net::FReplicationInstanceProtocol * InstanceProtocol,uint32 ConnectionId)
```

AST · строки 1546–1553

```
1549 Объявляет — constexpr bool bBindInstanceProtocol = false;
1550 Вызывает InternalAttachInstanceToNetRefHandle(RefHandle, bBindInstanceProtocol, InstanceProtocol, Instance, FNetHandle())
1552 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("RegisterRemoteInstance %s %s with ProtocolId:0x%x"), *PrintObjectFromNetRefHandle(RefHandle), ToCStr(Instance->GetName()), Protocol->ProtocolIdentifier)
```

<a id="sym-1490705"></a>

## UObjectReplicationBridge::CreateNetRefHandleFromRemote

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1555 · function

```
FReplicationBridgeCreateNetRefHandleResult UObjectReplicationBridge::CreateNetRefHandleFromRemote(FNetRefHandle RootObjectOfSubObject,FNetRefHandle WantedNetHandle,FReplicationBridgeSerializationContext & Context)
```

AST · строки 1555–1827

```
1557 Вызывает LLM_SCOPE_BYTAG(IrisState)
1559 Объявляет — using namespace UE::Net;
1560 Объявляет — using namespace UE::Net::Private;
1562 Вызывает check(!Context.bIsDestructionInfo)
1564 Объявляет — FNetBitStreamReader* Reader = Context.SerializationContext.GetBitStreamReader();
1566 Объявляет — const FNetObjectFactoryId FactoryId = (FNetObjectFactoryId)Reader->ReadBits(FNetObjectFactoryRegistry::GetMaxBits());
1567 Объявляет — UNetObjectFactory* Factory = GetNetFactory(FactoryId);
1568 Если (Factory == nullptr)
1571   Вызывает Context.SerializationContext.SetError(GNetError_InvalidValue)
1572   Возвращает FReplicationBridgeCreateNetRefHandleResult()
1575 Объявляет — TUniquePtr<FNetObjectCreationHeader> Header = Factory->ReadHeader(WantedNetHandle, Context.SerializationContext);
1577 Если (!Header.IsValid() || Context.SerializationContext.HasErrorOrOverflow())
1579   Возвращает FReplicationBridgeCreateNetRefHandleResult()
1582 Объявляет — const FReplicationProtocolIdentifier ReceivedProtocolId = Header->GetProtocolId();
1585 Вызывает Context.SerializationContext.SetErrorProtocolId(ReceivedProtocolId)
1587 Если (UE_LOG_ACTIVE(LogIris, Verbose))
1589   Если (RootObjectOfSubObject.IsValid())
1591     Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("CreateNetRefHandleFromRemote: SubObject: %s of RootObject: %s using header: %s"), *WantedNetHandle.ToString(), *RootObjectOfSubObject.ToString(), ToCStr(Header->ToString()))
1593   Иначе
1595     Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("CreateNetRefHandleFromRemote: RootObject: %s using header: %s"), *WantedNetHandle.ToString(), ToCStr(Header->ToString()))
1602 Объявляет — UObject* InstancePtr = nullptr;
1605 Объявляет — const UNetObjectFactory::FInstantiateContext InstantiateContext(WantedNetHandle, Context.SerializationContext.GetInternalContext()->ResolveContext, RootObjectOfSubObject);
1607 Объявляет — UNetObjectFactory::FInstantiateResult Result;
1609 Если (GetReplicationSystem()->GetProxyType() == UE::Net::EProxyType::Backend)
1611   Объявляет — const FNetRefHandle CompleteLookupNetHandle = NetRefHandleManager->MakeNetRefHandle(WantedNetHandle.GetId(), GetReplicationSystem()->GetId());
1612   Если (UObject* ExistingObject = GetObjectReferenceCache()->GetObjectFromReferenceHandle(CompleteLookupNetHandle))
1614     Вызывает UE_LOG_BRIDGEID(LogIris, Verbose, TEXT("CreateNetRefHandleFromRemote: Reusing existing object found in the object reference cache: Object: %s NetHandle: %s"), *GetNameSafe(ExistingObject), *CompleteLookupNetHandle.ToString())
1616     Записывает в Result значение { .Instance = ExistingObject }
1620 Если (!Result.Instance)
1622   Записывает в Result значение Factory->InstantiateReplicatedObjectFromHeader(InstantiateContext, Header.Get())
1626 Если (!Result.Instance)
1628   Если (UE_LOG_ACTIVE(LogIris, Warning) && !bSuppressCreateInstanceFailedEnsure)
1630     Если (RootObjectOfSubObject.IsValid())
1632       Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("CreateNetRefHandleFromRemote: Failed to instantiate SubObject NetHandle: %s of %s using header: %s"), *WantedNetHandle.ToString(), *PrintObjectFromNetRefHandle(RootObjectOfSubObject), ToCStr(Header->ToString()))
1634     Иначе
1636       Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("CreateNetRefHandleFromRemote: Failed to instantiate RootObject NetHandle: %s using header: %s"), *WantedNetHandle.ToString(), ToCStr(Header->ToString()))
1640   Если (Result.FailureDiagnosticMessage.IsEmpty())
1642     Вызывает Context.SerializationContext.SetErrorDiagnostic(FString::Printf(TEXT("Factory %s failed to instantiate. No diagnostic message returned."), *Factory->GetName()))
1644   Иначе
1646     Вызывает Context.SerializationContext.SetErrorDiagnostic(FString::Printf(TEXT("Factory %s failed to instantiate. Error: %s"), *Factory->GetName(), *Result.FailureDiagnosticMessage))
1649   Вызывает ensureMsgf(bSuppressCreateInstanceFailedEnsure, TEXT("Failed to instantiate Handle: %s"), *WantedNetHandle.ToString())
1650   Возвращает FReplicationBridgeCreateNetRefHandleResult()
1653 Записывает в InstancePtr значение Result.Instance
1656 Объявляет — FFragmentRegistrationContext FragmentRegistrationContext(GetReplicationStateDescriptorRegistry(), GetReplicationSystem(), EReplicationFragmentTraits::CanReceive, InstancePtr);
1659 Вызывает FFragmentRegistrationContextPrivateAccessor::SetTemplate(FragmentRegistrationContext, Result.Template)
1662 Вызывает CallRegisterReplicationFragments(InstancePtr, FragmentRegistrationContext, EFragmentRegistrationFlags::None)
1665 Объявляет — const UObject* TemplateKey = FFragmentRegistrationContextPrivateAccessor::GetDefaultStateSource(FragmentRegistrationContext);
1668 Если (!TemplateKey)
1671   Записывает в TemplateKey значение Result.Template ? Result.Template : InstancePtr->GetArchetype()
1674 Объявляет — FReplicationProtocolManager* ProtocolManager = GetReplicationProtocolManager();
1675 Объявляет — const FReplicationFragments& RegisteredFragments = FFragmentRegistrationContextPrivateAccessor::GetReplicationFragments(FragmentRegistrationContext);
1678 Объявляет — FReplicationInstanceProtocolPtr InstanceProtocol(ProtocolManager->CreateInstanceProtocol(RegisteredFragments, FragmentRegistrationContext.GetFragmentTraits()));
1681 Объявляет — const FReplicationProtocol* ReplicationProtocol = ProtocolManager->GetReplicationProtocol(ReceivedProtocolId, TemplateKey);
1682 Если (!ReplicationProtocol)
1685   Объявляет — bool bValidateProtocol = true;
1687   Объявляет — const FString ClassName = InstancePtr->GetClass()->GetName();
1689   Если (ClassNamesToIgnoreProtocolMismatch.Num())
1691     Перебор — for (const FString& ClassNameToIgnore : ClassNamesToIgnoreProtocolMismatch)
1693       Если (ClassName.Contains(ClassNameToIgnore))
1696         Записывает в bValidateProtocol значение false
1697         Выходит из ближайшего цикла или switch — break;
1704   Объявляет — const FCreateReplicationProtocolParameters CreateProtocolParams { .TemplateKey = TemplateKey, .bValidateProtocolId = bValidateProtocol, };
1709   Записывает в ReplicationProtocol значение ProtocolManager->CreateReplicationProtocol(ReceivedProtocolId, RegisteredFragments, *ClassName, CreateProtocolParams)
1711 Иначе
1714   Объявляет — constexpr bool bDoNotLogErrors = false;
1717   Объявляет — const bool bIsValid = FReplicationProtocolManager::ValidateReplicationProtocol(ReplicationProtocol, RegisteredFragments, bDoNotLogErrors);
1718   Если (!bIsValid)
1720     Записывает в ReplicationProtocol значение nullptr
1724 Если (!ReplicationProtocol)
1726   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Protocol mismatch prevents binding %s to instanced object %s (Template: %s)."), *WantedNetHandle.ToString(), *GetNameSafe(InstancePtr), *GetPathNameSafe(TemplateKey))
1728   Объявляет — TArray<uint8> CDOStateBytes;
1729   Объявляет — bool bLogCDOState = !bSendCDOStateOnProtocolMismatch;
1731   Если (UE_LOG_ACTIVE(LogIris, Error))
1733     Если (bSendCDOStateOnProtocolMismatch)
1735       Объявляет — UE::Net::Private::FDebugCDOState CDOState;
1736       Вызывает UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected(ArchetypesAlreadyPrinted, ReplicationSystem, Context.ConnectionId, RegisteredFragments, TemplateKey, InstancePtr, &CDOState)
1738       Если (CDOState.Fragments.Num() > 0)
1740         Записывает в CDOStateBytes значение FReplicationInstanceOperations::SerializeInternalDefaultState(CDOState)
1741         Если (CDOStateBytes.Num() > MaxCDOStateBytesOnProtocolMismatch)
1743           Вызывает UE_LOGF(LogIris, Warning, "Client CDO state for %ls is %d bytes, exceeds %d byte limit. Logging state locally and sending plain protocol mismatch instead.", *GetPathNameSafe(TemplateKey), CDOStateBytes.Num(), MaxCDOStateBytesOnProtocolMismatch)
1745           Вызывает CDOStateBytes.Reset()
1746           Записывает в bLogCDOState значение true
1751     Если (bLogCDOState)
1753       Если (!bSendCDOStateOnProtocolMismatch)
1756         Вызывает UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected(ArchetypesAlreadyPrinted, ReplicationSystem, Context.ConnectionId, RegisteredFragments, TemplateKey, InstancePtr)
1758       Иначе
1761         Объявляет — TStringBuilder<4096> StringBuilder;
1762         Вызывает FReplicationInstanceOperations::OutputInternalDefaultStateMemberHashesToString(ReplicationSystem, StringBuilder, RegisteredFragments)
1763         Вызывает UE_LOGF(LogIris, Error, "Printing replication state of CDO %ls used for %ls:\n%ls", *GetNameSafe(TemplateKey), *GetNameSafe(InstancePtr), StringBuilder.ToString())
1769   Вызывает FIrisDelegates::GetCriticalErrorDetectedDelegate().Broadcast(ReplicationSystem)
1771   Вызывает OnProtocolMismatchDetected(WantedNetHandle, CDOStateBytes)
1772   Возвращает FReplicationBridgeCreateNetRefHandleResult()
1776 Объявляет — const FCreateNetObjectParams CreateNetObjectParams { .NetFactoryId = FactoryId, .ReplicationProtocol = ReplicationProtocol, };
1782 Объявляет — const FNetRefHandle CreatedNetRefHandle = InternalCreateNetObjectFromRemote(WantedNetHandle, CreateNetObjectParams);
1784 Если (!CreatedNetRefHandle.IsValid())
1786   Возвращает FReplicationBridgeCreateNetRefHandleResult()
1789 Вызывает UE_CLOGF_IRISCREATIONFLOW(!RootObjectOfSubObject.IsValid(), UE::Net::CreationFlowLog::IsTracedClass(InstancePtr->GetClass()), Verbose, "[CreateRef] Handle=%ls Class=%ls", *CreatedNetRefHandle.ToString(), *GetNameSafe(InstancePtr->GetClass()))
1792 Объявляет — const FReplicationBridgeCreateNetRefHandleResult CreateResult { .NetRefHandle = CreatedNetRefHandle, .Flags = Result.Flags, };
1798 Вызывает RegisterRemoteInstance(CreateResult.NetRefHandle, InstancePtr, ReplicationProtocol, InstanceProtocol.Get(), Context.ConnectionId)
1801 Операция — (void)InstanceProtocol.Release()
1804 Если (CreateResult.NetRefHandle.IsDynamic() || EnumHasAnyFlags(CreateResult.Flags, EReplicationBridgeCreateNetRefHandleResultFlags::BindStaticObjectInReferenceCache))
1806   Вызывает GetObjectReferenceCache()->BindRemoteReference(CreateResult.NetRefHandle, InstancePtr)
1811 Объявляет — const UNetObjectFactory::FPostInstantiationContext PostContext { .Instance = InstancePtr, .Header = Header.Get(), .ConnectionId = Context.ConnectionId };
1817 Вызывает Factory->PostInstantiation(PostContext)
1821 Если (RootObjectOfSubObject.IsValid())
1823   Вызывает NetRefHandleManager->AddSubObject(RootObjectOfSubObject, CreateResult.NetRefHandle)
1826 Возвращает CreateResult
```

<a id="sym-1490706"></a>

## UObjectReplicationBridge::SubObjectCreatedFromReplication

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1829 · function

```
void UObjectReplicationBridge::SubObjectCreatedFromReplication(UE::Net::FInternalNetRefIndex RootObjectIndex,FNetRefHandle SubObjectCreated)
```

AST · строки 1829–1838

```
1831 Объявляет — using namespace UE::Net;
1832 Объявляет — using namespace UE::Net::Private;
1834 Объявляет — const FNetObjectFactoryId FactoryId = NetRefHandleManager->GetReplicatedObjectDataNoCheck(RootObjectIndex).NetFactoryId;
1835 Объявляет — UNetObjectFactory* Factory = GetNetFactory(FactoryId);
1836 Вызывает check(Factory)
1837 Вызывает Factory->SubObjectCreatedFromReplication(NetRefHandleManager->GetNetRefHandleFromInternalIndex(RootObjectIndex), SubObjectCreated)
```

<a id="sym-1490707"></a>

## UObjectReplicationBridge::PostApplyInitialState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1840 · function

```
void UObjectReplicationBridge::PostApplyInitialState(UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

AST · строки 1840–1874

```
1842 Объявляет — using namespace UE::Net;
1843 Объявляет — using namespace UE::Net::Private;
1845 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalObjectIndex);
1846 Объявляет — const FNetObjectFactoryId FactoryId = ObjectData.NetFactoryId;
1847 Объявляет — UNetObjectFactory* Factory = GetNetFactory(FactoryId);
1848 Вызывает check(Factory)
1849 Объявляет — const UNetObjectFactory::FPostInitContext Context { .Instance = NetRefHandleManager->GetReplicatedObjectInstance(InternalObjectIndex), .Handle = NetRefHandleManager->GetNetRefHandleFromInternalIndex(InternalObjectIndex) };
1854 Вызывает Factory->PostInit(Context)
1856 Вызывает UE_CLOGF_IRISCREATIONFLOW(ObjectData.IsRootObject() && Context.Instance != nullptr, UE::Net::CreationFlowLog::IsTracedClass(Context.Instance->GetClass()), Verbose, "[PostInit] Handle=%ls Class=%ls Instance=%ls", *Context.Handle.ToString(), *GetNameSafe(Context.Instance->GetClass()), *GetNameSafe(Context.Instance))
1858 Если (ObjectData.IsRootObject())
1860   Если (OnRootObjectPostInit.IsBound())
1862     Вызывает OnRootObjectPostInit.Broadcast(Context.Handle, Context.Instance, FactoryId)
1865 Иначе
1867   Если (OnSubObjectPostInit.IsBound())
1869     Объявляет — const FNetRefHandle RootObjectHandle = NetRefHandleManager->GetNetRefHandleFromInternalIndex(ObjectData.SubObjectRootIndex);
1870     Объявляет — UObject* RootObject = NetRefHandleManager->GetReplicatedObjectInstance(ObjectData.SubObjectRootIndex);
1871     Вызывает OnSubObjectPostInit.Broadcast(Context.Handle, Context.Instance, RootObjectHandle, RootObject, FactoryId)
```

<a id="sym-1490708"></a>

## UObjectReplicationBridge::PreSendUpdateSingleHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1876 · function

```
void UObjectReplicationBridge::PreSendUpdateSingleHandle(FNetRefHandle RefHandle)
```

Передаёт управление ForcePollObject с аргументами RefHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1876–1879

```
1878 Вызывает ForcePollObject(RefHandle)
```

<a id="sym-1490709"></a>

## UObjectReplicationBridge::OnStartPreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1881 · function

```
void UObjectReplicationBridge::OnStartPreSendUpdate()
```

Выполняет присваивание bBlockStartRootObjectReplication из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1881–1885

```
1884 Записывает в bBlockStartRootObjectReplication значение true
```

<a id="sym-1490710"></a>

## UObjectReplicationBridge::PreSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1887 · function

```
void UObjectReplicationBridge::PreSendUpdate()
```

AST · строки 1887–1919

```
1889 Объявляет — using namespace UE::Net;
1890 Объявляет — using namespace UE::Net::Private;
1892 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
1895 Объявляет — const uint32 InitialNumBits = LocalNetRefHandleManager.GetPolledObjectsInternalIndices().GetNumBits();
1897 Объявляет — FNetBitArray InitialPollList(InitialNumBits);
1898 Объявляет — FNetBitArrayView InitialPollListView(MakeNetBitArrayView(InitialPollList));
1899 Вызывает BuildPollList(InitialPollListView)
1901 Вызывает PreUpdate(InitialPollListView)
1905 Объявляет — FNetBitArrayView CachedPollList(LocalNetRefHandleManager.GetPolledObjectsInternalIndices().GetData(), InitialNumBits);
1907 Вызывает CachedPollList.Copy(InitialPollList)
1910 Вызывает FinalizeDirtyObjects()
1913 Объявляет — FNetBitArrayView ObjectsConsideredForPolling = LocalNetRefHandleManager.GetPolledObjectsInternalIndices();
1915 Вызывает ReconcileNewSubObjects(ObjectsConsideredForPolling)
1917 Вызывает PollAndCopy(ObjectsConsideredForPolling)
```

<a id="sym-1490711"></a>

## UObjectReplicationBridge::OnPostSendUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1921 · function

```
void UObjectReplicationBridge::OnPostSendUpdate()
```

Выполняет присваивание bBlockStartRootObjectReplication из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1921–1924

```
1923 Записывает в bBlockStartRootObjectReplication значение false
```

<a id="sym-1490712"></a>

## UObjectReplicationBridge::OnPostReceiveUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1926 · function

```
void UObjectReplicationBridge::OnPostReceiveUpdate()
```

AST · строки 1926–1932

```
1928 Перебор — for (UNetObjectFactory* NetFactory : NetObjectFactories)
1930   Вызывает NetFactory->PostReceiveUpdate()
```

<a id="sym-1490713"></a>

## UObjectReplicationBridge::PruneStaleObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1934 · function

```
void UObjectReplicationBridge::PruneStaleObjects()
```

AST · строки 1934–1990

```
1936 Объявляет — using namespace UE::Net;
1937 Объявляет — using namespace UE::Net::Private;
1939 Вызывает IRIS_PROFILER_SCOPE(UObjectReplicationBridge_PruneStaleObjects)
1942 Записывает в GarbageCollectionAffectedObjects значение ObjectsWithObjectReferences
1944 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
1945 Объявляет — const TNetChunkedArray<TObjectPtr<UObject>>& ReplicatedInstances = LocalNetRefHandleManager.GetReplicatedInstances();
1947 Объявляет — TArray<FNetRefHandle> StaleObjects;
1950 Объявляет — auto DetectStaleObjectsFunc = [&LocalNetRefHandleManager, &StaleObjects, &ReplicatedInstances, this](uint32 InternalNetHandleIndex) { if (!IsValid(ReplicatedInstances[InternalNetHandleIndex])) { const FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalNetHandleIndex); if (ObjectData.InstanceProtocol) { const FReplicationProtocol* Protocol = ObjectData.Protocol; const FNetDebugName* DebugName = Protocol ? Protocol->DebugName : nullptr; // Only log warning if pruned object is not marked as async stopping. UE_CLOGF(!ObjectData.bIsAsyncStopping, LogIris, Warning, "UObjectReplicationBridge::PruneStaleObjects ObjectInstance replicated as: %ls of Type named:%ls has been destroyed without notifying the ReplicationSystem %u", *ObjectData.RefHandle.ToString(), ToCStr(DebugName), ObjectData.RefHandle.GetReplicationSystemId()); // If instance protocol is bound, we detach and destroy instance protocol without touching the instance if (EnumHasAnyFlags(ObjectData.InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::IsBound)) { // Ensure, to bring extra attention if we have missed to call StopReplication on bound object. ensureMsgf(ObjectData.bIsAsyncStopping, TEXT("UObjectReplicationBridge::PruneStaleObjects Bound ObjectInstance replicated as: %s has been destroyed without notifying the ReplicationSystem."), *ObjectData.RefHandle.ToString()); // Destroy instance protocol without modifying it to avoid potentially touching bad objects. const bool bUnbindInstanceProtocol = false; InternalDetachInstanceFromNetRefHandle(InternalNetHandleIndex, bUnbindInstanceProtocol); } StaleObjects.Push(ObjectData.RefHandle); } } };
1980 Вызывает FNetBitArrayView::ForAllSetBits(LocalNetRefHandleManager.GetAssignedInternalIndicesView(), LocalNetRefHandleManager.GetDestroyedStartupObjectInternalIndices(), FNetBitArrayView::AndNotOp, DetectStaleObjectsFunc)
1983 Перебор — for (FNetRefHandle Handle : MakeArrayView(StaleObjects.GetData(), StaleObjects.Num()))
1985   Вызывает StopReplicatingNetRefHandle(Handle, EEndReplicationFlags::Destroy)
1989 Записывает в bHasDirtyClassesInPollPeriodOverrides значение ClassHierarchyPollPeriodOverrides.Num() > 0
```

<a id="sym-1490714"></a>

## UObjectReplicationBridge::PruneStaleObjects::__anon3c6863810302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1951 · function

```
UObjectReplicationBridge::PruneStaleObjects::__anon3c6863810302(uint32 InternalNetHandleIndex)
```

Лямбда AST · строки 1951–1977

```
1950 Захват лямбды — [&LocalNetRefHandleManager, &StaleObjects, &ReplicatedInstances, this]
1952 Если (!IsValid(ReplicatedInstances[InternalNetHandleIndex]))
1954   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalNetHandleIndex);
1955   Если (ObjectData.InstanceProtocol)
1957     Объявляет — const FReplicationProtocol* Protocol = ObjectData.Protocol;
1958     Объявляет — const FNetDebugName* DebugName = Protocol ? Protocol->DebugName : nullptr;
1961     Вызывает UE_CLOGF(!ObjectData.bIsAsyncStopping, LogIris, Warning, "UObjectReplicationBridge::PruneStaleObjects ObjectInstance replicated as: %ls of Type named:%ls has been destroyed without notifying the ReplicationSystem %u", *ObjectData.RefHandle.ToString(), ToCStr(DebugName), ObjectData.RefHandle.GetReplicationSystemId())
1964     Если (EnumHasAnyFlags(ObjectData.InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::IsBound))
1967       Вызывает ensureMsgf(ObjectData.bIsAsyncStopping, TEXT("UObjectReplicationBridge::PruneStaleObjects Bound ObjectInstance replicated as: %s has been destroyed without notifying the ReplicationSystem."), *ObjectData.RefHandle.ToString())
1970       Объявляет — const bool bUnbindInstanceProtocol = false;
1971       Вызывает InternalDetachInstanceFromNetRefHandle(InternalNetHandleIndex, bUnbindInstanceProtocol)
1974     Вызывает StaleObjects.Push(ObjectData.RefHandle)
```

<a id="sym-1490715"></a>

## UObjectReplicationBridge::SetInstancePreUpdateFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1992 · function

```
void UObjectReplicationBridge::SetInstancePreUpdateFunction(FInstancePreUpdateFunction InPreUpdateFunction)
```

Выполняет присваивание PreUpdateInstanceFunction из InPreUpdateFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1992–1995

```
1994 Записывает в PreUpdateInstanceFunction значение InPreUpdateFunction
```

<a id="sym-1490716"></a>

## UObjectReplicationBridge::GetInstancePreUpdateFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 1997 · function

```
UObjectReplicationBridge::FInstancePreUpdateFunction UObjectReplicationBridge::GetInstancePreUpdateFunction() const
```

AST · строки 1997–2000

```
1999 Возвращает PreUpdateInstanceFunction
```

<a id="sym-1490717"></a>

## UObjectReplicationBridge::ForcePollObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2002 · function

```
void UObjectReplicationBridge::ForcePollObject(FNetRefHandle Handle)
```

AST · строки 2002–2037

```
2004 Объявляет — using namespace UE::Net;
2005 Объявляет — using namespace UE::Net::Private;
2007 Если (!Handle.IsValid())
2009   Завершает вызов без значения
2012 Вызывает IRIS_PROFILER_SCOPE(UObjectReplicationBridge_ForcePollAndCopyObject)
2014 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
2016 Объявляет — const FInternalNetRefIndex ObjectIndex = LocalNetRefHandleManager.GetInternalIndex(Handle);
2017 Если (ObjectIndex == UE::Net::InvalidInternalNetRefIndex)
2019   Завершает вызов без значения
2022 Если (PreUpdateInstanceFunction)
2024   Объявляет — UObject* Instance = LocalNetRefHandleManager.GetReplicatedInstances()[ObjectIndex];
2025   Если (Instance && LocalNetRefHandleManager.GetObjectsWithPreUpdate().GetBit(ObjectIndex))
2027     Вызывает PreUpdateInstanceFunction(MakeArrayView<UObject*>(&Instance, 1U), this)
2031 Объявляет — FObjectPoller::FInitParams PollerInitParams;
2032 Записывает в PollerInitParams.ObjectReplicationBridge значение this
2033 Записывает в PollerInitParams.ReplicationSystemInternal значение GetReplicationSystem()->GetReplicationSystemInternal()
2034 Объявляет — FObjectPoller Poller(PollerInitParams);
2036 Вызывает Poller.PollAndCopySingleObject(ObjectIndex)
```

<a id="sym-1490718"></a>

## UObjectReplicationBridge::BuildPollList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2039 · function

```
void UObjectReplicationBridge::BuildPollList(UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

AST · строки 2039–2177

```
2041 Объявляет — using namespace UE::Net;
2042 Объявляет — using namespace UE::Net::Private;
2044 Вызывает IRIS_PROFILER_SCOPE(UObjectReplicationBridge_BuildPollList)
2047 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
2048 Объявляет — FDirtyNetObjectTracker& DirtyNetObjectTracker = ReplicationSystemInternal->GetDirtyNetObjectTracker();
2050 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
2051 Объявляет — const FNetBitArrayView RelevantObjects = LocalNetRefHandleManager.GetRelevantObjectsInternalIndices();
2052 Объявляет — const FNetBitArrayView WantToBeDormantObjects = LocalNetRefHandleManager.GetWantToBeDormantInternalIndices();
2054 Если (bUseFrequencyBasedPolling)
2056   Если (bEnableForceNetUpdate)
2059     Объявляет — const FNetBitArrayView ForceNetUpdateObjects = DirtyNetObjectTracker.GetForceNetUpdateObjects();
2060     Вызывает PollFrequencyLimiter->Update(RelevantObjects, ForceNetUpdateObjects, ObjectsConsideredForPolling)
2062   Иначе
2065     Объявляет — const FNetBitArrayView AccumulatedDirtyObjects = DirtyNetObjectTracker.GetAccumulatedDirtyNetObjects();
2066     Вызывает PollFrequencyLimiter->Update(RelevantObjects, AccumulatedDirtyObjects, ObjectsConsideredForPolling)
2069 Иначе
2071   Вызывает ObjectsConsideredForPolling.Copy(RelevantObjects)
2075 Если (bUseDormancyToFilterPolling)
2077   Вызывает IRIS_PROFILER_SCOPE(BuildPollList_Dormancy)
2080   Вызывает ObjectsConsideredForPolling.Combine(WantToBeDormantObjects, FNetBitArrayView::AndNotOp)
2083   Объявляет — FNetBitArrayView DormantObjectsPendingFlushNet = LocalNetRefHandleManager.GetDormantObjectsPendingFlushNet();
2084   Объявляет — FNetBitArrayView ForceNetUpdateObjects = ReplicationSystemInternal->GetDirtyNetObjectTracker().GetForceNetUpdateObjects();
2086   Объявляет — uint32 FlushNetCount = 0;
2087   Объявляет — auto FlushNetDormancyForRelevantObjects = [&](uint32 DormantObjectIndex) { // Poll the dormant object this frame and treat it as a forcenetupdate in order to also schedule subobjects correctly ObjectsConsideredForPolling.SetBit(DormantObjectIndex); ForceNetUpdateObjects.SetBit(DormantObjectIndex); ++FlushNetCount; };
2095   Вызывает FNetBitArrayView::ForAllSetBits(DormantObjectsPendingFlushNet, RelevantObjects, FNetBitArrayView::AndOp, FlushNetDormancyForRelevantObjects)
2098   Вызывает DormantObjectsPendingFlushNet.Combine(RelevantObjects, FNetBitArrayView::AndNotOp)
2100   Вызывает UE_NET_TRACE_FRAME_STATSCOUNTER(ReplicationSystem->GetId(), FlushDormancyObjectCount, FlushNetCount, ENetTraceVerbosity::Trace)
2110 Объявляет — auto PropagateSubObjectDirtinessToOwner = [&LocalNetRefHandleManager, &ObjectsConsideredForPolling](uint32 InternalObjectIndex) { const FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex); ObjectsConsideredForPolling.SetBit(ObjectData.SubObjectRootIndex); };
2116 Объявляет — auto PropagateOwnerDirtinessToSubObjects = [&LocalNetRefHandleManager, &ObjectsConsideredForPolling](uint32 InternalObjectIndex) { const FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex); for (const FInternalNetRefIndex SubObjectInternalIndex : LocalNetRefHandleManager.GetSubObjects(InternalObjectIndex)) { ObjectsConsideredForPolling.SetBit(SubObjectInternalIndex); } };
2125 Вызывает IRIS_PROFILER_SCOPE(BuildPollList_PropagatePolling)
2128 Объявляет — const FNetBitArrayView SubObjects = MakeNetBitArrayView(LocalNetRefHandleManager.GetSubObjectInternalIndices());
2129 Объявляет — const FNetBitArrayView ForceNetUpdateObjects = DirtyNetObjectTracker.GetForceNetUpdateObjects();
2131 Если (bEnableForceNetUpdate)
2134   Объявляет — FNetBitArray ForceNetUpdateAndRelevantObjects(RelevantObjects.GetNumBits(), FNetBitArray::NoResetNoValidate);
2135   Объявляет — FNetBitArrayView ForceNetUpdateAndRelevantObjectsView = MakeNetBitArrayView(ForceNetUpdateAndRelevantObjects, FNetBitArrayView::NoResetNoValidate);
2137   Вызывает ForceNetUpdateAndRelevantObjectsView.Set(RelevantObjects, FNetBitArray::AndOp, ForceNetUpdateObjects)
2139   Вызывает FNetBitArrayView::ForAllSetBits(ForceNetUpdateAndRelevantObjectsView, SubObjects, FNetBitArray::AndOp, PropagateSubObjectDirtinessToOwner)
2141 Иначе
2144   Объявляет — FNetBitArray DirtyAndRelevantObjects(RelevantObjects.GetNumBits(), FNetBitArray::NoResetNoValidate);
2145   Объявляет — FNetBitArrayView DirtyAndRelevantObjectsView = MakeNetBitArrayView(DirtyAndRelevantObjects, FNetBitArrayView::NoResetNoValidate);
2149   Объявляет — const FNetBitArrayView AccumulatedDirtyNetObject = DirtyNetObjectTracker.GetAccumulatedDirtyNetObjects();
2150   Вызывает DirtyAndRelevantObjectsView.Set(AccumulatedDirtyNetObject, FNetBitArray::OrOp, ForceNetUpdateObjects)
2151   Вызывает DirtyAndRelevantObjectsView.Combine(RelevantObjects, FNetBitArray::AndOp)
2154   Вызывает FNetBitArrayView::ForAllSetBits(DirtyAndRelevantObjectsView, SubObjects, FNetBitArray::AndOp, PropagateSubObjectDirtinessToOwner)
2159 Вызывает IRIS_PROFILER_SCOPE(BuildPollList_PatchDependentObjects)
2161 Объявляет — FNetBitArray TempObjectsConsideredForPolling;
2162 Вызывает TempObjectsConsideredForPolling.InitAndCopy(ObjectsConsideredForPolling)
2163 Вызывает FNetBitArrayView::ForAllSetBits(MakeNetBitArrayView(TempObjectsConsideredForPolling), NetRefHandleManager->GetObjectsWithDependentObjectsInternalIndices(), FNetBitArray::AndOp, [&LocalNetRefHandleManager, &ObjectsConsideredForPolling](FInternalNetRefIndex ObjectIndex) { LocalNetRefHandleManager.ForAllDependentObjectsRecursive(ObjectIndex, [&ObjectsConsideredForPolling, ObjectIndex](FInternalNetRefIndex DependentObjectIndex) { ObjectsConsideredForPolling.SetBit(DependentObjectIndex); }); } )
2175 Вызывает FNetBitArrayView::ForAllSetBits(ObjectsConsideredForPolling, SubObjects, FNetBitArray::AndNotOp, PropagateOwnerDirtinessToSubObjects)
```

<a id="sym-1490719"></a>

## UObjectReplicationBridge::BuildPollList::__anon3c6863810402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2088 · function

```
UObjectReplicationBridge::BuildPollList::__anon3c6863810402(uint32 DormantObjectIndex)
```

Лямбда AST · строки 2088–2093

```
2087 Захват лямбды — [&]
2090 Вызывает ObjectsConsideredForPolling.SetBit(DormantObjectIndex)
2091 Вызывает ForceNetUpdateObjects.SetBit(DormantObjectIndex)
2092 Операция — ++FlushNetCount
```

<a id="sym-1490720"></a>

## UObjectReplicationBridge::BuildPollList::__anon3c6863810502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2111 · function

```
UObjectReplicationBridge::BuildPollList::__anon3c6863810502(uint32 InternalObjectIndex)
```

Лямбда AST · строки 2111–2114

```
2110 Захват лямбды — [&LocalNetRefHandleManager, &ObjectsConsideredForPolling]
2112 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex);
2113 Вызывает ObjectsConsideredForPolling.SetBit(ObjectData.SubObjectRootIndex)
```

<a id="sym-1490721"></a>

## UObjectReplicationBridge::BuildPollList::__anon3c6863810602

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2117 · function

```
UObjectReplicationBridge::BuildPollList::__anon3c6863810602(uint32 InternalObjectIndex)
```

Лямбда AST · строки 2117–2123

```
2116 Захват лямбды — [&LocalNetRefHandleManager, &ObjectsConsideredForPolling]
2118 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(InternalObjectIndex);
2119 Перебор — for (const FInternalNetRefIndex SubObjectInternalIndex : LocalNetRefHandleManager.GetSubObjects(InternalObjectIndex))
2121   Вызывает ObjectsConsideredForPolling.SetBit(SubObjectInternalIndex)
```

<a id="sym-1490722"></a>

## UObjectReplicationBridge::BuildPollList::__anon3c6863810702

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2165 · function

```
UObjectReplicationBridge::BuildPollList::__anon3c6863810702(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 2165–2170

```
2164 Захват лямбды — [&LocalNetRefHandleManager, &ObjectsConsideredForPolling]
2166 Вызывает LocalNetRefHandleManager.ForAllDependentObjectsRecursive(ObjectIndex, [&ObjectsConsideredForPolling, ObjectIndex](FInternalNetRefIndex DependentObjectIndex) { ObjectsConsideredForPolling.SetBit(DependentObjectIndex); })
```

<a id="sym-1490723"></a>

## UObjectReplicationBridge::BuildPollList::__anon3c6863810702::__anon3c6863810802

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2167 · function

```
UObjectReplicationBridge::BuildPollList::__anon3c6863810702::__anon3c6863810802(FInternalNetRefIndex DependentObjectIndex)
```

Лямбда AST · строки 2167–2169

```
2166 Захват лямбды — [&ObjectsConsideredForPolling, ObjectIndex]
2168 Вызывает ObjectsConsideredForPolling.SetBit(DependentObjectIndex)
```

<a id="sym-1490724"></a>

## UObjectReplicationBridge::PreUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2179 · function

```
void UObjectReplicationBridge::PreUpdate(const UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

AST · строки 2179–2231

```
2181 Объявляет — using namespace UE::Net;
2182 Объявляет — using namespace UE::Net::Private;
2184 Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, ReplicationBridge_PreUpdate)
2185 Вызывает IRIS_PROFILER_SCOPE_VERBOSE(PreUpdatePass)
2187 Если (!PreUpdateInstanceFunction)
2189   Завершает вызов без значения
2192 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
2194 Объявляет — const TNetChunkedArray<TObjectPtr<UObject>>& ReplicatedInstances = LocalNetRefHandleManager.GetReplicatedInstances();
2196 Объявляет — uint32 PreUpdatedObjectCount = 0;
2198 Объявляет — constexpr uint32 PreUpdateBatchCount = 128U;
2199 Объявляет — UObject* BatchedObjects[PreUpdateBatchCount];
2200 Объявляет — uint32 BatchedObjectCount = 0U;
2202 Объявляет — auto BatchedPreUpdate = [&](FInternalNetRefIndex Objectindex) { // Flush if needed if (BatchedObjectCount == PreUpdateBatchCount) { PreUpdateInstanceFunction(MakeArrayView<UObject*>(BatchedObjects, BatchedObjectCount), this); PreUpdatedObjectCount += BatchedObjectCount; BatchedObjectCount = 0U; } UObject* Instance = ReplicatedInstances[Objectindex]; BatchedObjects[BatchedObjectCount] = Instance; BatchedObjectCount += Instance ? 1U : 0U; };
2218 Объявляет — FNetBitArray ObjectsWithPreUpdate;
2219 Вызывает ObjectsWithPreUpdate.InitAndCopy(LocalNetRefHandleManager.GetObjectsWithPreUpdate())
2221 Вызывает FNetBitArrayView::ForAllSetBits(ObjectsConsideredForPolling, MakeNetBitArrayView(ObjectsWithPreUpdate), FNetBitArrayView::AndOp, BatchedPreUpdate)
2224 Если (BatchedObjectCount > 0)
2226   Вызывает PreUpdateInstanceFunction(MakeArrayView(BatchedObjects, BatchedObjectCount), this)
2227   Обновляет PreUpdatedObjectCount операцией += с BatchedObjectCount
2230 Вызывает UE_NET_TRACE_FRAME_STATSCOUNTER(ReplicationSystem->GetId(), ReplicationSystem.PreUpdatedObjectCount, PreUpdatedObjectCount, ENetTraceVerbosity::Trace)
```

<a id="sym-1490725"></a>

## UObjectReplicationBridge::PreUpdate::__anon3c6863810902

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2203 · function

```
UObjectReplicationBridge::PreUpdate::__anon3c6863810902(FInternalNetRefIndex Objectindex)
```

Лямбда AST · строки 2203–2215

```
2202 Захват лямбды — [&]
2205 Если (BatchedObjectCount == PreUpdateBatchCount)
2207   Вызывает PreUpdateInstanceFunction(MakeArrayView<UObject*>(BatchedObjects, BatchedObjectCount), this)
2208   Обновляет PreUpdatedObjectCount операцией += с BatchedObjectCount
2209   Записывает в BatchedObjectCount значение 0U
2212 Объявляет — UObject* Instance = ReplicatedInstances[Objectindex];
2213 Записывает в BatchedObjects[BatchedObjectCount] значение Instance
2214 Обновляет BatchedObjectCount операцией += с Instance ? 1U : 0U
```

<a id="sym-1490726"></a>

## UObjectReplicationBridge::PollAndCopy

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2233 · function

```
void UObjectReplicationBridge::PollAndCopy(const UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

AST · строки 2233–2251

```
2235 Объявляет — using namespace UE::Net::Private;
2237 Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, ReplicationBridge_PollAndCopy)
2239 Объявляет — FObjectPoller::FInitParams PollerInitParams;
2240 Записывает в PollerInitParams.ObjectReplicationBridge значение this
2241 Записывает в PollerInitParams.ReplicationSystemInternal значение GetReplicationSystem()->GetReplicationSystemInternal()
2243 Объявляет — FObjectPoller Poller(PollerInitParams);
2244 Вызывает Poller.PollAndCopyObjects(ObjectsConsideredForPolling)
2246 Объявляет — FObjectPoller::FPreUpdateAndPollStats Stats = Poller.GetPollStats();
2249 Вызывает UE_NET_TRACE_FRAME_STATSCOUNTER(ReplicationSystem->GetId(), ReplicationSystem.PolledObjectCount, Stats.PolledObjectCount, ENetTraceVerbosity::Trace)
2250 Вызывает UE_NET_TRACE_FRAME_STATSCOUNTER(ReplicationSystem->GetId(), ReplicationSystem.PolledReferencesObjectCount, Stats.PolledReferencesObjectCount, ENetTraceVerbosity::Trace)
```

<a id="sym-1490727"></a>

## UObjectReplicationBridge::FinalizeDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2253 · function

```
void UObjectReplicationBridge::FinalizeDirtyObjects()
```

AST · строки 2253–2261

```
2255 Объявляет — using namespace UE::Net::Private;
2257 Вызывает IRIS_PROFILER_SCOPE(UObjectReplicationBridge_FinalizeDirtyObjects)
2260 Вызывает GetReplicationSystem()->GetReplicationSystemInternal()->GetDirtyNetObjectTracker().UpdateAndLockDirtyNetObjects()
```

<a id="sym-1490728"></a>

## UObjectReplicationBridge::ReconcileNewSubObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2263 · function

```
void UObjectReplicationBridge::ReconcileNewSubObjects(UE::Net::FNetBitArrayView ObjectsConsideredForPolling)
```

AST · строки 2263–2316

```
2265 Объявляет — using namespace UE::Net;
2266 Объявляет — using namespace UE::Net::Private;
2268 Вызывает IRIS_PROFILER_SCOPE(UObjectReplicationBridge_ReconcileNewSubObjects)
2270 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
2271 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
2273 Объявляет — const FNetBitArrayView SubObjectList = LocalNetRefHandleManager.GetSubObjectInternalIndicesView();
2274 Объявляет — FReplicationConnections& Connections = ReplicationSystemInternal->GetConnections();
2275 Объявляет — FReplicationFiltering& Filtering = ReplicationSystemInternal->GetFiltering();
2277 Объявляет — auto HandleNewSubObject = [&](FInternalNetRefIndex SubObjectIndex) { const bool bIsSubObject = SubObjectList.IsBitSet(SubObjectIndex); checkf(bIsSubObject, TEXT("Found a root object %s (Index:%u) that was created after the start of PreSendUpdate(). This is not supported"), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(SubObjectIndex)), SubObjectIndex); if (UNLIKELY(!bIsSubObject)) { return; } const FInternalNetRefIndex RootObjectIndex = LocalNetRefHandleManager.GetRootObjectInternalIndexOfSubObject(SubObjectIndex); if (UNLIKELY(RootObjectIndex == InvalidInternalNetRefIndex)) { ensureMsgf(RootObjectIndex != InvalidInternalNetRefIndex, TEXT("SubObject %s (Index:%u) had invalid RootObjectIndex"), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(SubObjectIndex)), SubObjectIndex); return; } // Add the new subobject to the Poll list ObjectsConsideredForPolling.SetBit(SubObjectIndex); // Iterate over all connections and add the subobject if the root object is relevant to the connection auto UpdateConnectionScope = [&Filtering, &Connections, RootObjectIndex, SubObjectIndex](uint32 ConnectionId) { FReplicationConnection* Conn = Connections.GetConnection(ConnectionId); FNetBitArrayView ObjectsInScope = Filtering.GetRelevantObjectsInScope(ConnectionId); if (ObjectsInScope.IsBitSet(RootObjectIndex)) { ObjectsInScope.SetBit(SubObjectIndex); } }; const FNetBitArray& ValidConnections = Connections.GetValidConnections(); ValidConnections.ForAllSetBits(UpdateConnectionScope); };
2313 Объявляет — const FNetBitArrayView GlobalScopeList = LocalNetRefHandleManager.GetGlobalScopableInternalIndices();
2314 Объявляет — const FNetBitArrayView CurrentFrameScopeList = LocalNetRefHandleManager.GetCurrentFrameScopableInternalIndices();
2315 Вызывает FNetBitArrayView::ForAllSetBits(GlobalScopeList, CurrentFrameScopeList, FNetBitArrayView::AndNotOp, HandleNewSubObject)
```

<a id="sym-1490729"></a>

## UObjectReplicationBridge::ReconcileNewSubObjects::__anon3c6863810a02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2278 · function

```
UObjectReplicationBridge::ReconcileNewSubObjects::__anon3c6863810a02(FInternalNetRefIndex SubObjectIndex)
```

Лямбда AST · строки 2278–2310

```
2277 Захват лямбды — [&]
2279 Объявляет — const bool bIsSubObject = SubObjectList.IsBitSet(SubObjectIndex);
2280 Вызывает checkf(bIsSubObject, TEXT("Found a root object %s (Index:%u) that was created after the start of PreSendUpdate(). This is not supported"), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(SubObjectIndex)), SubObjectIndex)
2281 Если (UNLIKELY(!bIsSubObject))
2283   Завершает вызов без значения
2286 Объявляет — const FInternalNetRefIndex RootObjectIndex = LocalNetRefHandleManager.GetRootObjectInternalIndexOfSubObject(SubObjectIndex);
2287 Если (UNLIKELY(RootObjectIndex == InvalidInternalNetRefIndex))
2289   Вызывает ensureMsgf(RootObjectIndex != InvalidInternalNetRefIndex, TEXT("SubObject %s (Index:%u) had invalid RootObjectIndex"), *GetNameSafe(LocalNetRefHandleManager.GetReplicatedObjectInstance(SubObjectIndex)), SubObjectIndex)
2290   Завершает вызов без значения
2294 Вызывает ObjectsConsideredForPolling.SetBit(SubObjectIndex)
2297 Объявляет — auto UpdateConnectionScope = [&Filtering, &Connections, RootObjectIndex, SubObjectIndex](uint32 ConnectionId) { FReplicationConnection* Conn = Connections.GetConnection(ConnectionId); FNetBitArrayView ObjectsInScope = Filtering.GetRelevantObjectsInScope(ConnectionId); if (ObjectsInScope.IsBitSet(RootObjectIndex)) { ObjectsInScope.SetBit(SubObjectIndex); } };
2308 Объявляет — const FNetBitArray& ValidConnections = Connections.GetValidConnections();
2309 Вызывает ValidConnections.ForAllSetBits(UpdateConnectionScope)
```

<a id="sym-1490730"></a>

## UObjectReplicationBridge::ReconcileNewSubObjects::__anon3c6863810a02::__anon3c6863810b02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2298 · function

```
UObjectReplicationBridge::ReconcileNewSubObjects::__anon3c6863810a02::__anon3c6863810b02(uint32 ConnectionId)
```

Лямбда AST · строки 2298–2306

```
2297 Захват лямбды — [&Filtering, &Connections, RootObjectIndex, SubObjectIndex]
2299 Объявляет — FReplicationConnection* Conn = Connections.GetConnection(ConnectionId);
2300 Объявляет — FNetBitArrayView ObjectsInScope = Filtering.GetRelevantObjectsInScope(ConnectionId);
2302 Если (ObjectsInScope.IsBitSet(RootObjectIndex))
2304   Вызывает ObjectsInScope.SetBit(SubObjectIndex)
```

<a id="sym-1490731"></a>

## UObjectReplicationBridge::ForceUpdateWorldLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2318 · function

```
void UObjectReplicationBridge::ForceUpdateWorldLocation(FNetRefHandle NetRefHandle,UE::Net::FInternalNetRefIndex InternalObjectIndex)
```

AST · строки 2318–2337

```
2320 Объявляет — using namespace UE::Net;
2322 Объявляет — FWorldLocations& WorldLocations = GetReplicationSystem()->GetReplicationSystemInternal()->GetWorldLocations();
2324 Если (!WorldLocations.HasInfoForObject(InternalObjectIndex))
2326   Вызывает ensureMsgf(false, TEXT("UObjectReplicationBridge::ForceUpdateWorldLocation was called on object that is not registered in the WorldLocations cache: %s"), *PrintObjectFromNetRefHandle(NetRefHandle))
2327   Завершает вызов без значения
2330 Объявляет — const FUpdateWorldInfoContext UpdateContext { .WorldLocations = WorldLocations, .ObjectIndex = InternalObjectIndex, .NetRefHandle = NetRefHandle, };
2336 Вызывает UpdateRootObjectWorldInfo(UpdateContext)
```

<a id="sym-1490732"></a>

## UObjectReplicationBridge::UpdateRootObjectWorldInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2339 · function

```
void UObjectReplicationBridge::UpdateRootObjectWorldInfo(const FUpdateWorldInfoContext & UpdateContext)
```

AST · строки 2339–2400

```
2341 Объявляет — using namespace UE::Net::Private;
2342 Операция — using FWorldInfoData = UNetObjectFactory::FWorldInfoData;
2344 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(UpdateContext.ObjectIndex);
2347 Объявляет — UNetObjectFactory* NetFactory = GetNetFactory(ObjectData.NetFactoryId);
2349 Объявляет — const UNetObjectFactory::FWorldInfoContext WorldInfoContext { .Instance = NetRefHandleManager->GetReplicatedObjectInstance(UpdateContext.ObjectIndex), .Handle = UpdateContext.NetRefHandle, .InfoRequested = UNetObjectFactory::EWorldInfoRequested::All, };
2356 Объявляет — TOptional<FWorldInfoData> OptWorldInfo = NetFactory->GetWorldInfo(WorldInfoContext);
2357 Если (!OptWorldInfo)
2360   Завершает вызов без значения
2363 Объявляет — const FWorldInfoData& WorldInfo = OptWorldInfo.GetValue();
2367 Если (UE_LOG_ACTIVE(LogIris, Warning) && GInvalidLocationWarnings != 0)
2369   Объявляет — const bool bIsValidLocation = UpdateContext.WorldLocations.IsValidLocation(WorldInfo.WorldLocation);
2371   Если (!bIsValidLocation)
2373     Объявляет — FObjectKey ClassOrObject;
2376     Если (GInvalidLocationWarnings == 1)
2378       Записывает в ClassOrObject значение WorldInfoContext.Instance ? WorldInfoContext.Instance->GetClass() : nullptr
2381     Иначе
2381       Если (GInvalidLocationWarnings >= 2)
2383         Записывает в ClassOrObject значение WorldInfoContext.Instance
2386     Объявляет — bool bAlreadyWarned(false);
2387     Вызывает WorldLocationOOBWarnings.FindOrAdd(ClassOrObject, &bAlreadyWarned)
2390     Если (!bAlreadyWarned || GInvalidLocationWarnings == 3)
2392       Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("RootObject %s has a location %s that is out of bounds."), ToCStr(NetRefHandleManager->PrintObjectFromIndex(UpdateContext.ObjectIndex)), *WorldInfo.WorldLocation.ToCompactString())
2394       Записывает в bAlreadyWarned значение true
2399 Вызывает UpdateContext.WorldLocations.SetObjectInfo(UpdateContext.ObjectIndex, WorldInfo.WorldLocation, WorldInfo.CullDistance)
```

<a id="sym-1490733"></a>

## UObjectReplicationBridge::UpdateInstancesWorldLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2402 · function

```
void UObjectReplicationBridge::UpdateInstancesWorldLocation()
```

AST · строки 2402–2432

```
2404 Объявляет — using namespace UE::Net;
2405 Объявляет — using namespace UE::Net::Private;
2407 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
2408 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
2409 Объявляет — FWorldLocations& WorldLocations = ReplicationSystemInternal->GetWorldLocations();
2411 Объявляет — FUpdateWorldInfoContext UpdateContext { .WorldLocations = WorldLocations };
2417 Объявляет — auto UpdateInstanceWorldLocation = [this, &LocalNetRefHandleManager, &UpdateContext](uint32 InternalObjectIndex) { if (UpdateContext.WorldLocations.HasInfoForObject(InternalObjectIndex)) { UpdateContext.ObjectIndex = InternalObjectIndex; UpdateContext.NetRefHandle = LocalNetRefHandleManager.GetNetRefHandleFromInternalIndex(InternalObjectIndex); UpdateRootObjectWorldInfo(UpdateContext); } };
2428 Объявляет — FDirtyObjectsAccessor DirtyObjectsAccessor(ReplicationSystemInternal->GetDirtyNetObjectTracker());
2429 Объявляет — const FNetBitArrayView DirtyObjectsThisFrame = DirtyObjectsAccessor.GetDirtyNetObjects();
2430 Объявляет — const FNetBitArrayView ObjectsRequiringFrequentUpdates = WorldLocations.GetObjectsRequiringFrequentWorldLocationUpdate();
2431 Вызывает FNetBitArrayView::ForAllSetBits(DirtyObjectsThisFrame, ObjectsRequiringFrequentUpdates, FNetBitArrayBase::OrOp, UpdateInstanceWorldLocation)
```

<a id="sym-1490734"></a>

## UObjectReplicationBridge::UpdateInstancesWorldLocation::__anon3c6863810c02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2418 · function

```
UObjectReplicationBridge::UpdateInstancesWorldLocation::__anon3c6863810c02(uint32 InternalObjectIndex)
```

Лямбда AST · строки 2418–2425

```
2417 Захват лямбды — [this, &LocalNetRefHandleManager, &UpdateContext]
2419 Если (UpdateContext.WorldLocations.HasInfoForObject(InternalObjectIndex))
2421   Записывает в UpdateContext.ObjectIndex значение InternalObjectIndex
2422   Записывает в UpdateContext.NetRefHandle значение LocalNetRefHandleManager.GetNetRefHandleFromInternalIndex(InternalObjectIndex)
2423   Вызывает UpdateRootObjectWorldInfo(UpdateContext)
```

<a id="sym-1490735"></a>

## UObjectReplicationBridge::SetPollWithObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2434 · function

```
void UObjectReplicationBridge::SetPollWithObject(FNetRefHandle ObjectToPollWithHandle,FNetRefHandle ObjectHandle)
```

AST · строки 2434–2439

```
2436 Объявляет — const UE::Net::FInternalNetRefIndex PollWithInternalReplicationIndex = NetRefHandleManager->GetInternalIndex(ObjectToPollWithHandle);
2437 Объявляет — const UE::Net::FInternalNetRefIndex InternalReplicationIndex = NetRefHandleManager->GetInternalIndex(ObjectHandle);
2438 Вызывает PollFrequencyLimiter->SetPollWithObject(PollWithInternalReplicationIndex, InternalReplicationIndex)
```

<a id="sym-1490736"></a>

## UObjectReplicationBridge::GetObjectWantsToBeDormant

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2441 · function

```
bool UObjectReplicationBridge::GetObjectWantsToBeDormant(FNetRefHandle Handle) const
```

AST · строки 2441–2455

```
2443 Объявляет — using namespace UE::Net;
2444 Объявляет — using namespace UE::Net::Private;
2446 Объявляет — const FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
2447 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
2449 Если (const FInternalNetRefIndex InternalObjectIndex = LocalNetRefHandleManager.GetInternalIndex(Handle))
2451   Возвращает LocalNetRefHandleManager.GetWantToBeDormantInternalIndices().GetBit(InternalObjectIndex)
2454 Возвращает false
```

<a id="sym-1490737"></a>

## UObjectReplicationBridge::SetObjectWantsToBeDormant

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2457 · function

```
void UObjectReplicationBridge::SetObjectWantsToBeDormant(FNetRefHandle Handle,bool bWantsToBeDormant)
```

AST · строки 2457–2492

```
2459 Объявляет — using namespace UE::Net;
2460 Объявляет — using namespace UE::Net::Private;
2462 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
2464 Объявляет — const FInternalNetRefIndex InternalObjectIndex = LocalNetRefHandleManager.GetInternalIndex(Handle);
2465 Если (InternalObjectIndex == InvalidInternalNetRefIndex)
2467   Завершает вызов без значения
2470 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("SetObjectWantsToBeDormant: %s wants to be %s "), *LocalNetRefHandleManager.PrintObjectFromIndex(InternalObjectIndex), bWantsToBeDormant ? TEXT("Dormant"):TEXT("Awake"))
2473 Вызывает ensureMsgf(!LocalNetRefHandleManager.GetSubObjectInternalIndices().IsBitSet(InternalObjectIndex), TEXT("Only root objects can become dormant: %s "), *LocalNetRefHandleManager.PrintObjectFromIndex(InternalObjectIndex))
2475 Объявляет — FNetBitArrayView WantToBeDormantObjects = LocalNetRefHandleManager.GetWantToBeDormantInternalIndices();
2478 Вызывает WantToBeDormantObjects.SetBitValue(InternalObjectIndex, bWantsToBeDormant)
2481 Вызывает LocalNetRefHandleManager.GetDormantObjectsPendingFlushNet().SetBitValue(InternalObjectIndex, bWantsToBeDormant)
2485 Перебор — for (const FInternalNetRefIndex SubObjectInternalIndex : LocalNetRefHandleManager.GetSubObjects(InternalObjectIndex))
2487   Вызывает WantToBeDormantObjects.SetBitValue(SubObjectInternalIndex, bWantsToBeDormant)
2491 Вызывает OptionallySetObjectRequiresFrequentWorldLocationUpdate(Handle, !bWantsToBeDormant)
```

<a id="sym-1490738"></a>

## UObjectReplicationBridge::NetFlushDormantObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2494 · function

```
void UObjectReplicationBridge::NetFlushDormantObject(FNetRefHandle Handle)
```

AST · строки 2494–2513

```
2496 Объявляет — using namespace UE::Net;
2497 Объявляет — using namespace UE::Net::Private;
2499 Объявляет — FNetRefHandleManager& LocalNetRefHandleManager = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetRefHandleManager();
2501 Объявляет — const FInternalNetRefIndex InternalObjectIndex = LocalNetRefHandleManager.GetInternalIndex(Handle);
2502 Если (InternalObjectIndex == InvalidInternalNetRefIndex)
2504   Завершает вызов без значения
2507 Вызывает UE_LOG_OBJECTREPLICATIONBRIDGE(Verbose, TEXT("NetFlushDormantObject: %s"), *LocalNetRefHandleManager.PrintObjectFromIndex(InternalObjectIndex))
2509 Вызывает LocalNetRefHandleManager.GetDormantObjectsPendingFlushNet().SetBit(InternalObjectIndex)
2512 Вызывает ReplicationSystem->MarkDirty(Handle)
```

<a id="sym-1490739"></a>

## UObjectReplicationBridge::SetNetPushIdOnInstance

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2515 · function

```
void UObjectReplicationBridge::SetNetPushIdOnInstance(UE::Net::FReplicationInstanceProtocol * InstanceProtocol,FNetHandle NetHandle)
```

AST · строки 2515–2528

```
2517 Ветка препроцессора — #if WITH_PUSH_MODEL
2518   Объявляет — using namespace UE::Net;
2521   Если (EnumHasAnyFlags(InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::HasPushBasedDirtiness))
2523     Объявляет — const Private::FNetPushObjectHandle PushHandle(NetHandle);
2524     Объявляет — TArrayView<const FReplicationFragment* const> Fragments(InstanceProtocol->Fragments, InstanceProtocol->FragmentCount);
2525     Вызывает SetNetPushIdOnFragments(Fragments, PushHandle)
```

<a id="sym-1490740"></a>

## UObjectReplicationBridge::GetClassPollFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2530 · function

```
bool UObjectReplicationBridge::GetClassPollFrequency(const UClass * Class,float & OutPollFrequency) const
```

AST · строки 2530–2588

```
2532 Если (!(bAllowPollPeriodOverrides & bHasPollOverrides))
2534   Возвращает false
2537 Объявляет — const FName ClassName = Class->GetFName();
2538 Если (const FPollInfo* PollInfo = ClassesWithPollPeriodOverride.Find(ClassName))
2540   Записывает в OutPollFrequency значение PollInfo->PollFrequency
2541   Возвращает true
2544 Если (ClassesWithoutPollPeriodOverride.Find(ClassName))
2546   Возвращает false
2549 Объявляет — bool bFoundOverride = false;
2550 Объявляет — const UClass* SuperclassWithPollInfo = nullptr;
2551 Объявляет — FPollInfo SuperclassPollInfo;
2552 Перебор — for (const auto& ClassNameAndPollInfo : ClassHierarchyPollPeriodOverrides)
2554   Объявляет — const UClass* ClassWithPollInfo = ClassNameAndPollInfo.Value.Class.Get();
2555   Если (ClassWithPollInfo == nullptr)
2557     Переходит к следующей итерации — continue;
2560   Если (Class->IsChildOf(ClassWithPollInfo))
2563     Если (SuperclassWithPollInfo != nullptr)
2565       Если (ClassWithPollInfo->IsChildOf(SuperclassWithPollInfo))
2567         Записывает в bFoundOverride значение true
2568         Записывает в SuperclassWithPollInfo значение ClassWithPollInfo
2569         Записывает в SuperclassPollInfo значение ClassNameAndPollInfo.Value
2572     Иначе
2574       Записывает в bFoundOverride значение true
2575       Записывает в SuperclassWithPollInfo значение ClassWithPollInfo
2576       Записывает в SuperclassPollInfo значение ClassNameAndPollInfo.Value
2581 Если (bFoundOverride)
2583   Записывает в OutPollFrequency значение SuperclassPollInfo.PollFrequency
2584   Возвращает true
2587 Возвращает false
```

<a id="sym-1490741"></a>

## UObjectReplicationBridge::FindOrCachePollFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2590 · function

```
bool UObjectReplicationBridge::FindOrCachePollFrequency(const UClass * Class,float & OutPollFrequency)
```

AST · строки 2590–2689

```
2592 Если (!(bAllowPollPeriodOverrides & bHasPollOverrides))
2594   Возвращает false
2597 Объявляет — const FName ClassName = Class->GetFName();
2598 Если (const FPollInfo* PollInfo = ClassesWithPollPeriodOverride.Find(ClassName))
2600   Записывает в OutPollFrequency значение PollInfo->PollFrequency
2601   Возвращает true
2604 Если (ClassesWithoutPollPeriodOverride.Find(ClassName))
2606   Возвращает false
2613 Если (ClassHierarchyPollPeriodOverrides.Num() == 0)
2615   Возвращает false
2619 Если (bHasDirtyClassesInPollPeriodOverrides)
2621   Вызывает FindClassesInPollPeriodOverrides()
2624 Объявляет — const UClass* SuperclassWithPollInfo = nullptr;
2625 Объявляет — FPollInfo SuperclassPollInfo;
2626 Перебор — for (const auto& ClassNameAndPollInfo : ClassHierarchyPollPeriodOverrides)
2628   Объявляет — const UClass* ClassWithPollInfo = ClassNameAndPollInfo.Value.Class.Get();
2629   Если (ClassWithPollInfo == nullptr)
2631     Переходит к следующей итерации — continue;
2634   Если (Class->IsChildOf(ClassWithPollInfo))
2637     Если (SuperclassWithPollInfo != nullptr)
2639       Если (ClassWithPollInfo->IsChildOf(SuperclassWithPollInfo))
2641         Записывает в SuperclassWithPollInfo значение ClassWithPollInfo
2642         Записывает в SuperclassPollInfo значение ClassNameAndPollInfo.Value
2645     Иначе
2647       Записывает в SuperclassWithPollInfo значение ClassWithPollInfo
2648       Записывает в SuperclassPollInfo значение ClassNameAndPollInfo.Value
2653 Если (SuperclassWithPollInfo != nullptr)
2659   Вызывает SuperclassPollInfo.Class.Reset()
2662   Цикл — for (const UClass* ClassToAdd = Class; ClassToAdd != nullptr; ClassToAdd = ClassToAdd->GetSuperClass())
2664     Объявляет — const FName ClassToAddName = ClassToAdd->GetFName();
2665     Вызывает ClassesWithPollPeriodOverride.FindOrAdd(ClassToAddName, SuperclassPollInfo)
2668   Записывает в OutPollFrequency значение SuperclassPollInfo.PollFrequency
2669   Возвращает true
2671 Иначе
2674   Цикл — for (const UClass* ClassToAdd = Class; ClassToAdd != nullptr; ClassToAdd = ClassToAdd->GetSuperClass())
2678     Объявляет — const FName ClassToAddName = ClassToAdd->GetFName();
2679     Если (ClassesWithPollPeriodOverride.Contains(ClassToAddName))
2681       Переходит к следующей итерации — continue;
2684     Вызывает ClassesWithoutPollPeriodOverride.Add(ClassToAddName)
2688 Возвращает false
```

<a id="sym-1490742"></a>

## UObjectReplicationBridge::GetClassIrisAsyncLoadingPriority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2691 · function

```
EIrisAsyncLoadingPriority UObjectReplicationBridge::GetClassIrisAsyncLoadingPriority(const UClass * Class)
```

AST · строки 2691–2706

```
2693 Объявляет — const FName ClassName = GetConfigClassPathName(Class);
2696 Цикл — for (const UClass* ClassToFind = Class; ClassToFind != nullptr; ClassToFind = ClassToFind->GetSuperClass())
2698   Объявляет — const FName ClassToFindName = GetConfigClassPathName(ClassToFind);
2699   Если (const EIrisAsyncLoadingPriority* AsyncLoadingPriority = ClassesIrisAsyncLoadingPriority.Find(ClassToFindName))
2701     Возвращает *AsyncLoadingPriority
2705 Возвращает EIrisAsyncLoadingPriority::Default
```

<a id="sym-1490743"></a>

## UObjectReplicationBridge::GetConfigClassPathName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2708 · function

```
FName UObjectReplicationBridge::GetConfigClassPathName(const UClass * Class)
```

AST · строки 2708–2720

```
2710 Если (FName* CachedPathName = ConfigClassPathNameCache.Find(Class))
2712   Возвращает *CachedPathName
2715 Объявляет — const FName ClassPathName(Class->GetPathName());
2717 Вызывает ConfigClassPathNameCache.Add(Class, ClassPathName)
2719 Возвращает ClassPathName
```

<a id="sym-1490744"></a>

## UObjectReplicationBridge::ShouldClassBeDeltaCompressed

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2722 · function

```
bool UObjectReplicationBridge::ShouldClassBeDeltaCompressed(const UClass * Class)
```

AST · строки 2722–2738

```
2724 Объявляет — using namespace UE::Net;
2726 Если (ClassesWithDeltaCompression.Num() > 0)
2728   Цикл — for (; Class != nullptr; Class = Class->GetSuperClass())
2730     Если (bool* bShouldBeDeltaCompressed = ClassesWithDeltaCompression.Find(GetConfigClassPathName(Class)))
2732       Возвращает *bShouldBeDeltaCompressed
2737 Возвращает false
```

<a id="sym-1490745"></a>

## UObjectReplicationBridge::IsClassCritical

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2740 · function

```
bool UObjectReplicationBridge::IsClassCritical(const UClass * Class)
```

AST · строки 2740–2760

```
2742 Объявляет — const UObjectReplicationBridgeConfig* BridgeConfig = UObjectReplicationBridgeConfig::GetConfig();
2743 Если (BridgeConfig->AreAllClassesCritical())
2745   Возвращает true
2748 Если (ClassesFlaggedCritical.Num() > 0)
2750   Цикл — for (; Class != nullptr; Class = Class->GetSuperClass())
2752     Если (bool* bIsClassCritical = ClassesFlaggedCritical.Find(GetConfigClassPathName(Class)))
2754       Возвращает *bIsClassCritical
2759 Возвращает false
```

<a id="sym-1490746"></a>

## UObjectReplicationBridge::IsClassReplicatedByDefault

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2762 · function

```
bool UObjectReplicationBridge::IsClassReplicatedByDefault(const UClass * Class) const
```

Результат определяет оператор != для левого операнда Class и правого операнда nullptr.

AST · строки 2762–2765

```
2764 Возвращает Class != nullptr
```

<a id="sym-1490747"></a>

## UObjectReplicationBridge::PrintConnectionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2767 · function

```
FString UObjectReplicationBridge::PrintConnectionInfo(uint32 ConnectionId) const
```

AST · строки 2767–2770

```
2769 Возвращает FString::Printf(TEXT("ConnectionId:%u"), ConnectionId)
```

<a id="sym-1490748"></a>

## UObjectReplicationBridge::SetMaxTickRate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2772 · function

```
void UObjectReplicationBridge::SetMaxTickRate(float InMaxTickRate)
```

AST · строки 2772–2776

```
2774 Записывает в MaxTickRate значение InMaxTickRate
2775 Вызывает PollFrequencyLimiter->SetUpdateFrequency(InMaxTickRate)
```

<a id="sym-1490749"></a>

## UObjectReplicationBridge::OptionallySetObjectRequiresFrequentWorldLocationUpdate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2778 · function

```
void UObjectReplicationBridge::OptionallySetObjectRequiresFrequentWorldLocationUpdate(FNetRefHandle RefHandle,bool bDesiresFrequentWorldLocationUpdate)
```

AST · строки 2778–2794

```
2780 Объявляет — using namespace UE::Net;
2781 Объявляет — using namespace UE::Net::Private;
2783 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
2784 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
2785 Объявляет — const FInternalNetRefIndex InternalObjectIndex = LocalNetRefHandleManager.GetInternalIndex(RefHandle);
2786 Объявляет — FWorldLocations& WorldLocations = ReplicationSystemInternal->GetWorldLocations();
2788 Если (WorldLocations.HasInfoForObject(InternalObjectIndex))
2790   Объявляет — const FReplicationFiltering& Filtering = ReplicationSystemInternal->GetFiltering();
2791   Объявляет — const bool bRequireFrequentWorldLocationUpdates = bDesiresFrequentWorldLocationUpdate && Filtering.IsUsingSpatialFilter(InternalObjectIndex);
2792   Вызывает WorldLocations.SetObjectRequiresFrequentWorldLocationUpdate(InternalObjectIndex, bRequireFrequentWorldLocationUpdates)
```

<a id="sym-1490750"></a>

## UObjectReplicationBridge::GetTypeStatsIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2796 · function

```
int32 UObjectReplicationBridge::GetTypeStatsIndex(const UClass * Class)
```

AST · строки 2796–2828

```
2798 Объявляет — using namespace UE::Net;
2799 Объявляет — using namespace UE::Net::Private;
2801 Объявляет — const UClass* const CachedClass = Class;
2803 Если (ClassesWithTypeStats.Num() > 0)
2805   Объявляет — FNetTypeStats& TypeStats = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetTypeStats();
2806   Цикл — for (; Class != nullptr; Class = Class->GetSuperClass())
2808     Если (FName* TypeStatsName = ClassesWithTypeStats.Find(GetConfigClassPathName(Class)))
2810       Возвращает TypeStats.GetOrCreateTypeStats(*TypeStatsName)
2815 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2816   Если (bUseVeryVerboseIrisCsvStats)
2818     Объявляет — FNetTypeStats& TypeStats = GetReplicationSystem()->GetReplicationSystemInternal()->GetNetTypeStats();
2819     Если (CachedClass)
2821       Объявляет — const FName ClassName = CachedClass->GetFName();
2822       Возвращает TypeStats.GetOrCreateTypeStats(ClassName)
2827 Возвращает FNetTypeStats::DefaultTypeStatsIndex
```

<a id="sym-1490751"></a>

## UObjectReplicationBridge::SetClassTypeStatsConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2830 · function

```
void UObjectReplicationBridge::SetClassTypeStatsConfig(FName ClassPathName,FName TypeStatsName)
```

AST · строки 2830–2839

```
2832 Если (ClassPathName.IsNone())
2834   Завершает вызов без значения
2837 Вызывает ClassesWithTypeStats.Add(ClassPathName, TypeStatsName)
```

<a id="sym-1490752"></a>

## UObjectReplicationBridge::SetClassTypeStatsConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2841 · function

```
void UObjectReplicationBridge::SetClassTypeStatsConfig(const FString & ClassPathName,const FString & TypeStatsName)
```

AST · строки 2841–2844

```
2843 Вызывает SetClassTypeStatsConfig(FName(ClassPathName), FName(TypeStatsName))
```

<a id="sym-1490753"></a>

## UObjectReplicationBridge::SetClassDynamicFilterConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2846 · function

```
void UObjectReplicationBridge::SetClassDynamicFilterConfig(FName ClassPathName,const UE::Net::FNetObjectFilterHandle FilterHandle,FName FilterProfile)
```

AST · строки 2846–2878

```
2848 Если (ClassPathName.IsNone())
2850   Завершает вызов без значения
2853 Если (UE_LOG_ACTIVE(LogIrisFilterConfig, Log))
2855   Если (const FClassFilterInfo* OldFilterInfo = ClassesWithDynamicFilter.Find(ClassPathName))
2857     Если (OldFilterInfo->FilterHandle != FilterHandle)
2859       Вызывает UE_LOG_BRIDGEID(LogIrisFilterConfig, Log, TEXT("SetClassDynamicFilterConfig assigned %s to use filter %s (Profile %s). Previously using filter %s."), *ClassPathName.ToString(), *(ReplicationSystem->GetFilterName(FilterHandle).ToString()), *FilterProfile.ToString(), *(ReplicationSystem->GetFilterName(OldFilterInfo->FilterHandle).ToString()))
2862     Иначе
2864       Вызывает UE_LOG_BRIDGEID(LogIrisFilterConfig, Log, TEXT("SetClassDynamicFilterConfig assigned %s to use filter %s but the class was already assigned to this filter."), *ClassPathName.ToString(), *(ReplicationSystem->GetFilterName(FilterHandle).ToString()))
2867   Иначе
2869     Вызывает UE_LOG_BRIDGEID(LogIrisFilterConfig, Log, TEXT("SetClassDynamicFilterConfig assigned %s to use filter %s (Profile %s)."), *ClassPathName.ToString(), *(ReplicationSystem->GetFilterName(FilterHandle).ToString()), *FilterProfile.ToString())
2873 Объявляет — FClassFilterInfo FilterInfo;
2874 Записывает в FilterInfo.FilterHandle значение FilterHandle
2875 Записывает в FilterInfo.FilterProfile значение FilterProfile
2876 Записывает в FilterInfo.bForceEnable значение false
2877 Вызывает ClassesWithDynamicFilter.Add(ClassPathName, FilterInfo)
```

<a id="sym-1490754"></a>

## UObjectReplicationBridge::SetClassDynamicFilterConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2880 · function

```
void UObjectReplicationBridge::SetClassDynamicFilterConfig(FName ClassPathName,FName FilterName,FName FilterProfile)
```

AST · строки 2880–2903

```
2882 Объявляет — using namespace UE::Net;
2884 Если (ClassPathName.IsNone())
2886   Завершает вызов без значения
2889 Если (FilterName != NAME_None)
2891   Объявляет — FNetObjectFilterHandle FilterHandle = GetReplicationSystem()->GetFilterHandle(FilterName);
2893   Если (ensureMsgf(FilterHandle != InvalidNetObjectFilterHandle, TEXT("SetClassDynamicFilterConfig for %s received invalid filter named %s"), *ClassPathName.ToString(), *FilterName.ToString()))
2895     Вызывает SetClassDynamicFilterConfig(ClassPathName, FilterHandle, FilterProfile)
2898 Иначе
2901   Вызывает SetClassDynamicFilterConfig(ClassPathName, InvalidNetObjectFilterHandle, FilterProfile)
```

<a id="sym-1490755"></a>

## UObjectReplicationBridge::GetDynamicFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2905 · function

```
UE::Net::FNetObjectFilterHandle UObjectReplicationBridge::GetDynamicFilter(const UClass * Class,bool bRequireForceEnabled,FName & OutFilterProfile)
```

AST · строки 2905–2979

```
2907 Объявляет — using namespace UE::Net;
2909 Если (ClassesWithDynamicFilter.IsEmpty())
2915   Объявляет — const FNetObjectFilterHandle FilterHandle = ShouldUseDefaultSpatialFilterFunction(Class) ? DefaultSpatialFilterHandle : InvalidNetObjectFilterHandle;
2916   Возвращает FilterHandle
2919 Объявляет — const FName ClassName = GetConfigClassPathName(Class);
2922 Если (FClassFilterInfo* FilterInfoPtr = ClassesWithDynamicFilter.Find(ClassName))
2924   Объявляет — const bool bUseFilter = !bRequireForceEnabled || FilterInfoPtr->bForceEnable;
2925   Если (bUseFilter)
2927     Записывает в OutFilterProfile значение FilterInfoPtr->FilterProfile
2928     Возвращает FilterInfoPtr->FilterHandle
2930   Иначе
2932     Возвращает InvalidNetObjectFilterHandle
2941 Цикл — for (const UClass* SuperClass = Class->GetSuperClass(); SuperClass != nullptr; SuperClass = SuperClass->GetSuperClass())
2943   Объявляет — const FName SuperClassName = GetConfigClassPathName(SuperClass);
2946   Если (FClassFilterInfo* FilterInfoPtr = ClassesWithDynamicFilter.Find(SuperClassName))
2948     Если (ShouldSubclassUseSameFilterFunction(SuperClass, Class))
2950       Объявляет — FClassFilterInfo FilterInfo = *FilterInfoPtr;
2951       Вызывает ClassesWithDynamicFilter.Add(ClassName, FilterInfo)
2953       Объявляет — const bool bUseFilter = !bRequireForceEnabled || FilterInfo.bForceEnable;
2955       Если (bUseFilter)
2957         Записывает в OutFilterProfile значение FilterInfo.FilterProfile
2958         Возвращает FilterInfo.FilterHandle
2960       Иначе
2962         Возвращает InvalidNetObjectFilterHandle
2969     Выходит из ближайшего цикла или switch — break;
2974 Объявляет — FClassFilterInfo FilterInfo;
2975 Записывает в FilterInfo.FilterHandle значение ShouldUseDefaultSpatialFilterFunction(Class) ? DefaultSpatialFilterHandle : InvalidNetObjectFilterHandle
2976 Записывает в FilterInfo.bForceEnable значение false
2977 Вызывает ClassesWithDynamicFilter.Add(ClassName, FilterInfo)
2978 Возвращает FilterInfo.FilterHandle
```

<a id="sym-1490756"></a>

## UObjectReplicationBridge::GetPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 2981 · function

```
UE::Net::FNetObjectPrioritizerHandle UObjectReplicationBridge::GetPrioritizer(const UClass * Class,bool bRequireForceEnabled)
```

AST · строки 2981–3015

```
2983 Объявляет — using namespace UE::Net;
2985 Если (ClassesWithPrioritizer.Num() > 0)
2987   Объявляет — const FName ClassName = GetConfigClassPathName(Class);
2990   Если (const FClassPrioritizerInfo* PrioritizerInfo = ClassesWithPrioritizer.Find(ClassName))
2992     Объявляет — const bool bUsePrioritizer = !bRequireForceEnabled || PrioritizerInfo->bForceEnable;
2993     Возвращает bUsePrioritizer ? PrioritizerInfo->PrioritizerHandle : InvalidNetObjectPrioritizerHandle
2997   Цикл — for (const UClass* SuperClass = Class->GetSuperClass(); SuperClass != nullptr; SuperClass = SuperClass->GetSuperClass())
2999     Объявляет — const FName SuperClassName = GetConfigClassPathName(SuperClass);
3001     Если (const FClassPrioritizerInfo* PrioritizerInfoPtr = ClassesWithPrioritizer.Find(SuperClassName))
3004       Объявляет — FClassPrioritizerInfo PrioritizerInfo = *PrioritizerInfoPtr;
3005       Вызывает ClassesWithPrioritizer.Add(ClassName, PrioritizerInfo)
3007       Объявляет — const bool bUsePrioritizer = !bRequireForceEnabled || PrioritizerInfo.bForceEnable;
3008       Возвращает bUsePrioritizer ? PrioritizerInfo.PrioritizerHandle : InvalidNetObjectPrioritizerHandle
3014 Возвращает InvalidNetObjectPrioritizerHandle
```

<a id="sym-1490757"></a>

## UObjectReplicationBridge::ReloadConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3017 · function

```
void UObjectReplicationBridge::ReloadConfig()
```

Передаёт управление LoadConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3017–3020

```
3019 Вызывает LoadConfig()
```

<a id="sym-1490758"></a>

## UObjectReplicationBridge::LoadConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3022 · function

```
void UObjectReplicationBridge::LoadConfig()
```

AST · строки 3022–3149

```
3025 Записывает в bHasPollOverrides значение false
3026 Записывает в bHasDirtyClassesInPollPeriodOverrides значение false
3027 Вызывает ClassHierarchyPollPeriodOverrides.Empty()
3028 Вызывает ClassesWithPollPeriodOverride.Empty()
3029 Вызывает ClassesWithoutPollPeriodOverride.Empty()
3030 Вызывает ClassesWithDynamicFilter.Empty()
3031 Вызывает ClassesWithPrioritizer.Empty()
3032 Вызывает ClassesWithDeltaCompression.Empty()
3033 Вызывает ClassesFlaggedCritical.Empty()
3034 Вызывает ClassesIrisAsyncLoadingPriority.Empty()
3037 Вызывает ConfigClassPathNameCache.Empty()
3039 Объявляет — const UObjectReplicationBridgeConfig* BridgeConfig = UObjectReplicationBridgeConfig::GetConfig();
3045 Объявляет — const FName ForbiddenNames[] = {NAME_Object, NAME_Actor};
3046 Объявляет — const TConstArrayView<FName> ForbiddenNamesArray = MakeArrayView(ForbiddenNames);
3048 Перебор — for (const FObjectReplicationBridgePollConfig& PollOverride : BridgeConfig->GetPollConfigs())
3050   Если (!ensure(!ForbiddenNamesArray.Contains(PollOverride.ClassName)))
3052     Переходит к следующей итерации — continue;
3055   Записывает в bHasPollOverrides значение true
3057   Объявляет — FPollInfo PollInfo;
3058   Записывает в PollInfo.PollFrequency значение FPlatformMath::Max(PollOverride.PollFrequency, 0.0f)
3059   Если (PollOverride.bIncludeSubclasses)
3061     Записывает в bHasDirtyClassesInPollPeriodOverrides значение true
3062     Вызывает ClassHierarchyPollPeriodOverrides.Add(PollOverride.ClassName, PollInfo)
3064   Иначе
3066     Вызывает ClassesWithPollPeriodOverride.Add(PollOverride.ClassName, PollInfo)
3070 Если (bHasDirtyClassesInPollPeriodOverrides)
3072   Вызывает FindClassesInPollPeriodOverrides()
3076 Записывает в DefaultSpatialFilterName значение BridgeConfig->GetDefaultSpatialFilterName()
3077 Записывает в DefaultSpatialFilterHandle значение ReplicationSystem->GetFilterHandle(DefaultSpatialFilterName)
3080 Перебор — for (const FObjectReplicationBridgeFilterConfig& FilterConfig : BridgeConfig->GetFilterConfigs())
3082   Объявляет — FClassFilterInfo FilterInfo;
3083   Записывает в FilterInfo.FilterHandle значение ReplicationSystem->GetFilterHandle(FilterConfig.DynamicFilterName)
3084   Записывает в FilterInfo.FilterProfile значение FilterConfig.FilterProfile
3085   Записывает в FilterInfo.bForceEnable значение FilterConfig.bForceEnableOnAllInstances
3086   Вызывает ClassesWithDynamicFilter.Add(FilterConfig.ClassName, FilterInfo)
3092 Перебор — for (const FObjectReplicationBridgePrioritizerConfig& PrioritizerConfig : BridgeConfig->GetPrioritizerConfigs())
3094   Объявляет — FClassPrioritizerInfo PrioInfo;
3095   Записывает в PrioInfo.PrioritizerHandle значение ReplicationSystem->GetPrioritizerHandle(PrioritizerConfig.PrioritizerName)
3096   Записывает в PrioInfo.bForceEnable значение PrioritizerConfig.bForceEnableOnAllInstances
3097   Вызывает ClassesWithPrioritizer.Add(PrioritizerConfig.ClassName, PrioInfo)
3103 Перебор — for (const FObjectReplicationBridgeDeltaCompressionConfig& DCConfig : BridgeConfig->GetDeltaCompressionConfigs())
3105   Если (!ensure(!ForbiddenNamesArray.Contains(DCConfig.ClassName)))
3107     Переходит к следующей итерации — continue;
3110   Вызывает ClassesWithDeltaCompression.Add(DCConfig.ClassName, DCConfig.bEnableDeltaCompression)
3115 Если (!BridgeConfig->AreAllClassesCritical())
3117   Перебор — for (const FObjectReplicatedBridgeCriticalClassConfig& CriticalClassConfig : BridgeConfig->GetCriticalClassConfigs())
3119     Если (!ensure(!ForbiddenNamesArray.Contains(CriticalClassConfig.ClassName)))
3121       Переходит к следующей итерации — continue;
3124     Вызывает ClassesFlaggedCritical.Add(CriticalClassConfig.ClassName, CriticalClassConfig.bDisconnectOnProtocolMismatch)
3130 Перебор — for (const FObjectReplicationBridgeTypeStatsConfig& TypeStatsConfig : BridgeConfig->GetTypeStatsConfigs())
3133   Если (!bUseVerboseIrisCsvStats && !TypeStatsConfig.bIncludeInMinimalCSVStats)
3135     Переходит к следующей итерации — continue;
3138   Вызывает ClassesWithTypeStats.Add(TypeStatsConfig.ClassName, TypeStatsConfig.TypeStatsName)
3144 Перебор — for (const FObjectReplicationBridgeAsyncLoadingClassConfig& AsyncLoadingConfig : BridgeConfig->GetAsyncLoadingClassConfigs())
3146   Вызывает ClassesIrisAsyncLoadingPriority.Add(AsyncLoadingConfig.ClassName, AsyncLoadingConfig.IrisAsyncLoadingPriority)
```

<a id="sym-1490759"></a>

## UObjectReplicationBridge::FindClassesInPollPeriodOverrides

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3151 · function

```
void UObjectReplicationBridge::FindClassesInPollPeriodOverrides()
```

AST · строки 3151–3167

```
3153 Объявляет — bool bFailedToFindClass = false;
3154 Перебор — for (auto& ClassNameAndPollInfo : ClassHierarchyPollPeriodOverrides)
3156   Объявляет — FPollInfo& PollInfo = ClassNameAndPollInfo.Value;
3157   Если (!PollInfo.Class.IsValid())
3159     Объявляет — constexpr UObject* ClassOuter = nullptr;
3160     Объявляет — const UClass* Class = CastChecked<UClass>(StaticFindObject(UClass::StaticClass(), ClassOuter, ToCStr(ClassNameAndPollInfo.Key.ToString()), EFindObjectFlags::ExactClass));
3161     Обновляет bFailedToFindClass операцией |= с (Class == nullptr)
3162     Записывает в PollInfo.Class значение Class
3166 Записывает в bHasDirtyClassesInPollPeriodOverrides значение bFailedToFindClass
```

<a id="sym-1490760"></a>

## UObjectReplicationBridge::SetShouldUseDefaultSpatialFilterFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3169 · function

```
void UObjectReplicationBridge::SetShouldUseDefaultSpatialFilterFunction(TFunction<bool (const UClass *)> InShouldUseDefaultSpatialFilterFunction)
```

AST · строки 3169–3177

```
3171 Если (!ensureMsgf((bool)InShouldUseDefaultSpatialFilterFunction, TEXT("%s"), TEXT("A valid function must be provided for SetShouldUseDefaultSpatialFilterFunction.")))
3173   Завершает вызов без значения
3176 Записывает в ShouldUseDefaultSpatialFilterFunction значение InShouldUseDefaultSpatialFilterFunction
```

<a id="sym-1490761"></a>

## UObjectReplicationBridge::SetShouldSubclassUseSameFilterFunction

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3179 · function

```
void UObjectReplicationBridge::SetShouldSubclassUseSameFilterFunction(TFunction<bool (const UClass * Class,const UClass * Subclass)> InShouldSubclassUseSameFilterFunction)
```

AST · строки 3179–3187

```
3181 Если (!ensureMsgf((bool)InShouldSubclassUseSameFilterFunction, TEXT("%s"), TEXT("A valid function must be provided for SetShouldSubclassUseSameFilterFunction.")))
3183   Завершает вызов без значения
3186 Записывает в ShouldSubclassUseSameFilterFunction значение InShouldSubclassUseSameFilterFunction
```

<a id="sym-1490762"></a>

## UObjectReplicationBridge::InitConditionalPropertyDelegates

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3189 · function

```
void UObjectReplicationBridge::InitConditionalPropertyDelegates()
```

AST · строки 3189–3221

```
3191 Объявляет — using namespace UE::Net;
3192 Объявляет — using namespace UE::Net::Private;
3195 Записывает в OnCustomConditionChangedHandle значение UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyCustomConditionChangedDelegate().AddLambda([this](const UObject* Owner, uint16 RepIndex, bool bEnable) { const FNetRefHandle RefHandle = this->GetReplicatedRefHandle(Owner); if (RefHandle.IsValid()) { FReplicationSystemInternal* ReplicationSystemInternal = this->GetReplicationSystem()->GetReplicationSystemInternal(); const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager(); FReplicationConditionals& Conditionals = ReplicationSystemInternal->GetConditionals(); Conditionals.SetPropertyCustomCondition(LocalNetRefHandleManager.GetInternalIndex(RefHandle), Owner, RepIndex, bEnable); } })
3209 Записывает в OnDynamicConditionChangedHandle значение UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyDynamicConditionChangedDelegate().AddLambda([this](const UObject* Owner, uint16 RepIndex, ELifetimeCondition Condition) { const FNetRefHandle RefHandle = this->GetReplicatedRefHandle(Owner); if (RefHandle.IsValid()) { FReplicationSystemInternal* ReplicationSystemInternal = this->GetReplicationSystem()->GetReplicationSystemInternal(); const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager(); FReplicationConditionals& Conditionals = ReplicationSystemInternal->GetConditionals(); Conditionals.SetPropertyDynamicCondition(LocalNetRefHandleManager.GetInternalIndex(RefHandle), Owner, RepIndex, Condition); } })
```

<a id="sym-1490763"></a>

## UObjectReplicationBridge::InitConditionalPropertyDelegates::__anon3c6863810d02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3196 · function

```
UObjectReplicationBridge::InitConditionalPropertyDelegates::__anon3c6863810d02(const UObject* Owner, uint16 RepIndex, bool bEnable)
```

Лямбда AST · строки 3196–3206

```
3195 Захват лямбды — [this]
3197 Объявляет — const FNetRefHandle RefHandle = this->GetReplicatedRefHandle(Owner);
3198 Если (RefHandle.IsValid())
3200   Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = this->GetReplicationSystem()->GetReplicationSystemInternal();
3201   Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
3202   Объявляет — FReplicationConditionals& Conditionals = ReplicationSystemInternal->GetConditionals();
3204   Вызывает Conditionals.SetPropertyCustomCondition(LocalNetRefHandleManager.GetInternalIndex(RefHandle), Owner, RepIndex, bEnable)
```

<a id="sym-1490764"></a>

## UObjectReplicationBridge::InitConditionalPropertyDelegates::__anon3c6863810e02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3210 · function

```
UObjectReplicationBridge::InitConditionalPropertyDelegates::__anon3c6863810e02(const UObject* Owner, uint16 RepIndex, ELifetimeCondition Condition)
```

Лямбда AST · строки 3210–3220

```
3209 Захват лямбды — [this]
3211 Объявляет — const FNetRefHandle RefHandle = this->GetReplicatedRefHandle(Owner);
3212 Если (RefHandle.IsValid())
3214   Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = this->GetReplicationSystem()->GetReplicationSystemInternal();
3215   Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
3216   Объявляет — FReplicationConditionals& Conditionals = ReplicationSystemInternal->GetConditionals();
3218   Вызывает Conditionals.SetPropertyDynamicCondition(LocalNetRefHandleManager.GetInternalIndex(RefHandle), Owner, RepIndex, Condition)
```

<a id="sym-1490765"></a>

## UObjectReplicationBridge::ReinitPollFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3223 · function

```
void UObjectReplicationBridge::ReinitPollFrequency()
```

AST · строки 3223–3225

```
3224 Пустое тело функции.
```

<a id="sym-1490766"></a>

## UObjectReplicationBridge::SetPollFrequency

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3227 · function

```
void UObjectReplicationBridge::SetPollFrequency(FNetRefHandle RefHandle,float PollFrequency)
```

AST · строки 3227–3248

```
3229 Объявляет — using namespace UE::Net;
3230 Объявляет — using namespace UE::Net::Private;
3232 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
3233 Объявляет — const FNetRefHandleManager& LocalNetRefHandleManager = ReplicationSystemInternal->GetNetRefHandleManager();
3235 Объявляет — FInternalNetRefIndex RootObjectIndex = LocalNetRefHandleManager.GetInternalIndex(RefHandle);
3236 Если (RootObjectIndex == InvalidInternalNetRefIndex)
3238   Завершает вызов без значения
3241 Вызывает PollFrequencyLimiter->SetPollFrequency(RootObjectIndex, PollFrequency)
3244 Перебор — for (const FInternalNetRefIndex SubObjectIndex : LocalNetRefHandleManager.GetSubObjects(RootObjectIndex))
3246   Вызывает PollFrequencyLimiter->SetPollWithObject(RootObjectIndex, SubObjectIndex)
```

<a id="sym-1490767"></a>

## UObjectReplicationBridge::OnProtocolMismatchReported

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3250 · function

```
void UObjectReplicationBridge::OnProtocolMismatchReported(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<uint8> & ClientCDOStateBytes)
```

AST с фрагментами · строки 3250–3330

```
3252 Объявляет — using namespace UE::Net;
3253 Объявляет — using namespace UE::Net::Private;
3256 Операция — ON_SCOPE_EXIT { ensureMsgf(false, TEXT("Protocol mismatch detected from %s. Check the server log for CDO state differences."), *PrintConnectionInfo(ConnectionId)); }
3262 Объявляет — const FInternalNetRefIndex ObjectInternalIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
3263 Если (ObjectInternalIndex == InvalidInternalNetRefIndex)
3265   Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("OnProtocolMismatchReported from Connection:%s for %s. But object has no InternalIndex."), *PrintConnectionInfo(ConnectionId), *RefHandle.ToString())
3266   Завершает вызов без значения
3269 Объявляет — UObject* ObjInstance = NetRefHandleManager->GetReplicatedObjectInstance(ObjectInternalIndex);
3270 Объявляет — UObject* ObjArchetype = ObjInstance ? ObjInstance->GetArchetype() : nullptr;
3272 Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("OnProtocolMismatchReported from client:%s when instancing %s. CDO:%s ReplicatedObject:%s NetObject:%s"), *PrintConnectionInfo(ConnectionId), *RefHandle.ToString(), *GetPathNameSafe(ObjArchetype), *GetNameSafe(ObjInstance), *NetRefHandleManager->PrintObjectFromIndex(ObjectInternalIndex))
3274 Если (UE_LOG_ACTIVE(LogIris, Error))
3276   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectInternalIndex);
3277   Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ObjectData.InstanceProtocol;
3278   Если (!InstanceProtocol)
3280     Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("OnProtocolMismatchReported from Connection:%s for %s. But object %s has no InstanceProtocol."), *PrintConnectionInfo(ConnectionId), *RefHandle.ToString(), *GetNameSafe(ObjInstance))
3281     Завершает вызов без значения
3284   Объявляет — const FReplicationProtocol* Protocol = ObjectData.Protocol;
3285   Если (!Protocol)
3287     Вызывает UE_LOG_BRIDGEID(LogIris, Warning, TEXT("OnProtocolMismatchReported from Connection:%s for %s. But object %s has no Protocol."), *PrintConnectionInfo(ConnectionId), *RefHandle.ToString(), *GetNameSafe(ObjInstance))
3288     Завершает вызов без значения
3291   Вызывает check(Protocol->ReplicationStateCount == InstanceProtocol->FragmentCount)
3294   Объявляет — FReplicationFragments Fragments;
3295   Цикл — for (uint16 FragmentIndex=0; FragmentIndex < InstanceProtocol->FragmentCount; ++FragmentIndex)
3297     Объявляет — FReplicationFragmentInfo FragmentInfo;
3298     Записывает в FragmentInfo.Fragment значение InstanceProtocol->Fragments[FragmentIndex]
3299     Записывает в FragmentInfo.Descriptor значение Protocol->ReplicationStateDescriptors[FragmentIndex]
3301     Вызывает Fragments.Emplace(MoveTemp(FragmentInfo))
3306   Объявляет — const bool bWantDiff = ClientCDOStateBytes.Num() > 0;
3307   Объявляет — UE::Net::Private::FDebugCDOState ServerCDOState;
3308   Вызывает UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected(ArchetypesAlreadyPrinted, ReplicationSystem, ConnectionId, Fragments, ObjArchetype, ObjInstance, bWantDiff ? &ServerCDOState : nullptr)
3310   Если (bWantDiff)
3312     Объявляет — UE::Net::Private::FDebugCDOState ClientCDOState;
3313     Если (FReplicationInstanceOperations::DeserializeInternalDefaultState(ClientCDOStateBytes, ClientCDOState))
3315       Вызывает FReplicationInstanceOperations::DiffAndLogInternalDefaultState(ClientCDOState, ServerCDOState)
3317     Иначе
3320       Вызывает UE_LOGF(LogIris, Error, "Client CDO state bytes were malformed, falling back to server-side text dump.")
3321       Объявляет — TStringBuilder<4096> StringBuilder;
3322       Вызывает FReplicationInstanceOperations::OutputInternalDefaultStateMemberHashesToString(ReplicationSystem, StringBuilder, Fragments)
3323       Вызывает UE_LOGF(LogIris, Error, "Printing replication state of CDO %ls used for %ls:\n%ls", *GetNameSafe(ObjArchetype), *GetNameSafe(ObjInstance), StringBuilder.ToString())
```

<a id="sym-1490768"></a>

## UObjectReplicationBridge::OnErrorWithNetRefHandleReported

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3332 · function

```
void UObjectReplicationBridge::OnErrorWithNetRefHandleReported(UE::Net::ENetRefHandleError ErrorType,FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & ExtraHandles,const FString & DiagnosticMessage)
```

AST · строки 3332–3367

```
3334 Объявляет — using namespace UE::Net;
3335 Объявляет — using namespace UE::Net::Private;
3337 Выбор ветви — switch(ErrorType)
3339   Ветка ENetRefHandleError::BitstreamCorrupted
3341     Вызывает OnErrorBitstreamCorrupted(RefHandle, ConnectionId)
3342     Выходит из ближайшего цикла или switch — break;
3344   Ветка ENetRefHandleError::ReplicationDisabled
3346     Вызывает OnErrorCannotReplicateObject(RefHandle, ConnectionId, DiagnosticMessage)
3347     Выходит из ближайшего цикла или switch — break;
3349   Ветка ENetRefHandleError::BlockedByMustBeMapped
3351     Вызывает OnErrorBlockedByAsyncLoading(RefHandle, ConnectionId, ExtraHandles)
3352     Выходит из ближайшего цикла или switch — break;
3354   Ветка ENetRefHandleError::BlockedByCreationParents
3356     Вызывает OnErrorBlockedByParents(RefHandle, ConnectionId, ExtraHandles)
3357     Выходит из ближайшего цикла или switch — break;
3359   Ветка default
3361     Вызывает ensureMsgf(false, TEXT("Not implemented"))
3362     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1490769"></a>

## UObjectReplicationBridge::OnErrorBitstreamCorrupted

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3369 · function

```
void UObjectReplicationBridge::OnErrorBitstreamCorrupted(FNetRefHandle RefHandle,uint32 ConnectionId)
```

AST · строки 3369–3385

```
3371 Объявляет — using namespace UE::Net;
3372 Объявляет — using namespace UE::Net::Private;
3374 Объявляет — const FInternalNetRefIndex ObjectInternalIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
3375 Если (ObjectInternalIndex == InvalidInternalNetRefIndex)
3377   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Bitstream corruption from unmapped handle: %s. Reported by client: %s."), *RefHandle.ToString(), *PrintConnectionInfo(ConnectionId))
3379 Иначе
3381   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Bitstream corruption from object: %s. Reported by client: %s"), *NetRefHandleManager->PrintObjectFromIndex(ObjectInternalIndex), *PrintConnectionInfo(ConnectionId))
3384 Вызывает ensureMsgf(false, TEXT("Bitstream corruption reported with %s. Look at the log for important information on the object tied to the handle."), *NetRefHandleManager->PrintObjectFromNetRefHandle(RefHandle))
```

<a id="sym-1490770"></a>

## UObjectReplicationBridge::OnErrorCannotReplicateObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3387 · function

```
void UObjectReplicationBridge::OnErrorCannotReplicateObject(FNetRefHandle RefHandle,uint32 ConnectionId,const FString & ClientDiagnosticMessage)
```

AST · строки 3387–3410

```
3389 Объявляет — using namespace UE::Net;
3390 Объявляет — using namespace UE::Net::Private;
3392 Объявляет — const FInternalNetRefIndex ObjectInternalIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
3393 Если (ObjectInternalIndex == InvalidInternalNetRefIndex)
3395   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Client cannot replicate unmapped handle: %s. Reported by client: %s."), *RefHandle.ToString(), *PrintConnectionInfo(ConnectionId))
3397 Иначе
3399   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Client cannot replicate object: %s. Reported by client: %s"), *NetRefHandleManager->PrintObjectFromIndex(ObjectInternalIndex), *PrintConnectionInfo(ConnectionId))
3404 Если (!ClientDiagnosticMessage.IsEmpty())
3406   Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Client could not instantiate %s. Reason: %s"), *NetRefHandleManager->PrintObjectFromNetRefHandle(RefHandle), *ClientDiagnosticMessage)
3409 Вызывает ensureMsgf(false, TEXT("Client could not instantiate %s, replication disabled. %s"), *NetRefHandleManager->PrintObjectFromNetRefHandle(RefHandle), ClientDiagnosticMessage.IsEmpty() ? TEXT("Reason unknown.") : TEXT("Look at the log for the client diagnostic message."))
```

<a id="sym-1490771"></a>

## UObjectReplicationBridge::OnErrorBlockedByAsyncLoading

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3412 · function

```
void UObjectReplicationBridge::OnErrorBlockedByAsyncLoading(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & MustBeMappedRefs)
```

AST · строки 3412–3445

```
3414 Объявляет — using namespace UE::Net;
3415 Объявляет — using namespace UE::Net::Private;
3417 Ветка препроцессора — #if DO_ENSURE
3419   Если (!bLogBlockedByAsyncLoadingError)
3421     Завершает вызов без значения
3426   Объявляет — const FInternalNetRefIndex ObjectInternalIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
3428   Если (ObjectInternalIndex == InvalidInternalNetRefIndex)
3430     Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Replication Blocked by AsyncLoading for unmapped handle: %s. Client: %s"), *RefHandle.ToString(), *PrintConnectionInfo(ConnectionId))
3432   Иначе
3434     Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Replication Blocked by AsyncLoading for: %s. Client: %s"), *NetRefHandleManager->PrintObjectFromIndex(ObjectInternalIndex), *PrintConnectionInfo(ConnectionId))
3437   Перебор — for (FNetRefHandle MustBeMappedRef : MustBeMappedRefs)
3439     Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("AsyncLoading reference: %s | PathName: %s"), *NetRefHandleManager->PrintObjectFromNetRefHandle(MustBeMappedRef), GetObjectReferenceCache()->GetObjectRelativePath(MustBeMappedRef, ReplicationSystem))
3442   Вызывает ensureMsgf(false, TEXT("Blocked by AsyncLoading error: Replication blocked for %s due to %d unmapped references."), *NetRefHandleManager->PrintObjectFromNetRefHandle(RefHandle), MustBeMappedRefs.Num())
```

<a id="sym-1490772"></a>

## UObjectReplicationBridge::OnErrorBlockedByParents

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3448 · function

```
void UObjectReplicationBridge::OnErrorBlockedByParents(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<FNetRefHandle> & BlockedParents)
```

AST · строки 3448–3480

```
3450 Объявляет — using namespace UE::Net;
3451 Объявляет — using namespace UE::Net::Private;
3453 Ветка препроцессора — #if DO_ENSURE
3455   Если (!bLogMissingParentsError)
3457     Завершает вызов без значения
3461   Объявляет — const FInternalNetRefIndex ObjectInternalIndex = NetRefHandleManager->GetInternalIndex(RefHandle);
3463   Если (ObjectInternalIndex == InvalidInternalNetRefIndex)
3465     Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Client cannot spawn unmapped object: %s. Reported by client: %s"), *RefHandle.ToString(), *PrintConnectionInfo(ConnectionId))
3467   Иначе
3469     Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Client cannot spawn object: %s. Reported by client: %s"), *NetRefHandleManager->PrintObjectFromIndex(ObjectInternalIndex), *PrintConnectionInfo(ConnectionId))
3472   Перебор — for (FNetRefHandle BlockedParent : BlockedParents)
3474     Вызывает UE_LOG_BRIDGEID(LogIris, Error, TEXT("Missing Creation Dependency Parent: %s"), *NetRefHandleManager->PrintObjectFromNetRefHandle(BlockedParent))
3477   Вызывает ensureMsgf(false, TEXT("Client cannot spawn: %s. Blocked by %d missing Parents."), *NetRefHandleManager->PrintObjectFromNetRefHandle(RefHandle), BlockedParents.Num())
```

<a id="sym-1490773"></a>

## UObjectReplicationBridge::FindConnectionsFromArgs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3482 · function

```
TArray<uint32> UObjectReplicationBridge::FindConnectionsFromArgs(const TArray<FString> & Args) const
```

AST · строки 3482–3513

```
3484 Объявляет — using namespace UE::Net::Private;
3486 Объявляет — TArray<uint32> ConnectionList;
3489 Если (const FString* ArgConnectionIds = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("ConnectionId=")); }))
3491   Объявляет — constexpr bool bIgnoreSeperators = false;
3494   Объявляет — FString StrConnectionIds;
3495   Если (FParse::Value(**ArgConnectionIds, TEXT("ConnectionId="), StrConnectionIds, bIgnoreSeperators))
3497     Объявляет — TArray<FString> StrIds;
3498     Вызывает StrConnectionIds.ParseIntoArray(StrIds, TEXT(","))
3500     Перебор — for (const FString& StrId : StrIds)
3502       Объявляет — int32 Id = INDEX_NONE;
3503       Вызывает LexFromString(Id, *StrId)
3504       Если (Id > INDEX_NONE)
3506         Вызывает ConnectionList.AddUnique((uint32)Id)
3512 Возвращает ConnectionList
```

<a id="sym-1490774"></a>

## UObjectReplicationBridge::FindConnectionsFromArgs::__anon3c6863810f02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridge.cpp, строка 3489 · function

```
UObjectReplicationBridge::FindConnectionsFromArgs::__anon3c6863810f02(const FString& Str)
```

Лямбда AST · строки 3489–3489

```
3489 Захват лямбды — []
3489 Возвращает Str.Contains(TEXT("ConnectionId="))
```

<a id="sym-1490775"></a>

## UObjectReplicationBridgeConfig::UObjectReplicationBridgeConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 8 · function

```
UObjectReplicationBridgeConfig::UObjectReplicationBridgeConfig()
```

AST · строки 8–11

```
9 Инициализирует — : Super()
10 Пустое тело функции.
```

<a id="sym-1490776"></a>

## UObjectReplicationBridgeConfig::GetConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 13 · function

```
const UObjectReplicationBridgeConfig * UObjectReplicationBridgeConfig::GetConfig()
```

AST · строки 13–16

```
15 Возвращает GetDefault<UObjectReplicationBridgeConfig>()
```

<a id="sym-1490777"></a>

## UObjectReplicationBridgeConfig::GetPollConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 18 · function

```
TConstArrayView<FObjectReplicationBridgePollConfig> UObjectReplicationBridgeConfig::GetPollConfigs() const
```

Возвращает результат MakeArrayView с аргументами PollConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeArrayView(PollConfigs)
```

<a id="sym-1490778"></a>

## UObjectReplicationBridgeConfig::GetFilterConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 23 · function

```
TConstArrayView<FObjectReplicationBridgeFilterConfig> UObjectReplicationBridgeConfig::GetFilterConfigs() const
```

Возвращает результат MakeArrayView с аргументами FilterConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает MakeArrayView(FilterConfigs)
```

<a id="sym-1490779"></a>

## UObjectReplicationBridgeConfig::GetPrioritizerConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 28 · function

```
TConstArrayView<FObjectReplicationBridgePrioritizerConfig> UObjectReplicationBridgeConfig::GetPrioritizerConfigs() const
```

Возвращает результат MakeArrayView с аргументами PrioritizerConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeArrayView(PrioritizerConfigs)
```

<a id="sym-1490780"></a>

## UObjectReplicationBridgeConfig::GetDeltaCompressionConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 33 · function

```
TConstArrayView<FObjectReplicationBridgeDeltaCompressionConfig> UObjectReplicationBridgeConfig::GetDeltaCompressionConfigs() const
```

Возвращает результат MakeArrayView с аргументами DeltaCompressionConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает MakeArrayView(DeltaCompressionConfigs)
```

<a id="sym-1490781"></a>

## UObjectReplicationBridgeConfig::GetCriticalClassConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 38 · function

```
TConstArrayView<FObjectReplicatedBridgeCriticalClassConfig> UObjectReplicationBridgeConfig::GetCriticalClassConfigs() const
```

Возвращает результат MakeArrayView с аргументами CriticalClassConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MakeArrayView(CriticalClassConfigs)
```

<a id="sym-1490782"></a>

## UObjectReplicationBridgeConfig::GetTypeStatsConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 43 · function

```
TConstArrayView<FObjectReplicationBridgeTypeStatsConfig> UObjectReplicationBridgeConfig::GetTypeStatsConfigs() const
```

Возвращает результат MakeArrayView с аргументами TypeStatsConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeArrayView(TypeStatsConfigs)
```

<a id="sym-1490783"></a>

## UObjectReplicationBridgeConfig::GetAsyncLoadingClassConfigs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeConfig.cpp, строка 48 · function

```
TConstArrayView<FObjectReplicationBridgeAsyncLoadingClassConfig> UObjectReplicationBridgeConfig::GetAsyncLoadingClassConfigs() const
```

Возвращает результат MakeArrayView с аргументами AsyncLoadingClassConfigs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeArrayView(AsyncLoadingClassConfigs)
```

<a id="sym-1490784"></a>

## UE::Net::Private::ObjectBridgeDebugging::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 60 · prototype

```
UE::Net::Private::ObjectBridgeDebugging::ENUM_CLASS_FLAGS(EPrintTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1490785"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 63 · function

```
EPrintTraits UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs(const TArray<FString> & Args)
```

AST · строки 63–82

```
65 Объявляет — EPrintTraits Traits = EPrintTraits::Default;
67 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("WithSubObjects")); }))
69   Записывает в Traits значение Traits | EPrintTraits::LogSubObjects
72 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("SortByClass")); }) )
74   Записывает в Traits значение Traits | EPrintTraits::SortByClass
76 Иначе
76   Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("SortByNetRefHandle")); }))
78     Записывает в Traits значение Traits | EPrintTraits::SortByNetRefHandle
81 Возвращает Traits
```

<a id="sym-1490786"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs::__anon553aa42d0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 67 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs::__anon553aa42d0102(const FString& Str)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Str.Contains(TEXT("WithSubObjects"))
```

<a id="sym-1490787"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs::__anon553aa42d0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 72 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs::__anon553aa42d0202(const FString& Str)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — []
72 Возвращает Str.Contains(TEXT("SortByClass"))
```

<a id="sym-1490788"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs::__anon553aa42d0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 76 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindPrintTraitsFromArgs::__anon553aa42d0302(const FString& Str)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает Str.Contains(TEXT("SortByNetRefHandle"))
```

<a id="sym-1490789"></a>

## UE::Net::Private::ObjectBridgeDebugging::ENUM_CLASS_FLAGS

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 100 · prototype

```
UE::Net::Private::ObjectBridgeDebugging::ENUM_CLASS_FLAGS(EDynamicFilterPrintTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1490790"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 103 · function

```
EDynamicFilterPrintTraits UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs(const TArray<FString> & Args)
```

AST · строки 103–128

```
105 Объявляет — EDynamicFilterPrintTraits Traits = EDynamicFilterPrintTraits::Default;
107 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("Config")); }))
109   Записывает в Traits значение Traits | EDynamicFilterPrintTraits::Config
112 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("IssueDetection")); }))
114   Записывает в Traits значение Traits | EDynamicFilterPrintTraits::IssueDetection
117 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("SkipBPIssueDetection")); }) )
119   Записывает в Traits значение Traits | EDynamicFilterPrintTraits::SkipBPIssueDetection
122 Если (Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("SkipActorChildIssueDetection")); }) )
124   Записывает в Traits значение Traits | EDynamicFilterPrintTraits::SkipActorChildIssueDetection
127 Возвращает Traits
```

<a id="sym-1490791"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 107 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0402(const FString& Str)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает Str.Contains(TEXT("Config"))
```

<a id="sym-1490792"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 112 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0502(const FString& Str)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — []
112 Возвращает Str.Contains(TEXT("IssueDetection"))
```

<a id="sym-1490793"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0602

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 117 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0602(const FString& Str)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает Str.Contains(TEXT("SkipBPIssueDetection"))
```

<a id="sym-1490794"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0702

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 122 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindDynamicFilterPrintTraitsFromArgs::__anon553aa42d0702(const FString& Str)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Возвращает Str.Contains(TEXT("SkipActorChildIssueDetection"))
```

<a id="sym-1490795"></a>

## UE::Net::Private::ObjectBridgeDebugging::FillRootObjectArrayFromBitArray

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 140 · function

```
void UE::Net::Private::ObjectBridgeDebugging::FillRootObjectArrayFromBitArray(TArray<FRootObjectData> & OutRootObjects,const FNetBitArrayView RootObjectList,FNetRefHandleManager * NetRefHandleManager)
```

AST · строки 140–152

```
142 Вызывает RootObjectList.ForAllSetBits([&](uint32 RootObjectIndex) { FRootObjectData Data; Data.ObjectIndex = RootObjectIndex; Data.NetHandle = NetRefHandleManager->GetNetRefHandleFromInternalIndex(RootObjectIndex); Data.Instance = NetRefHandleManager->GetReplicatedObjectInstance(RootObjectIndex); Data.Class = Data.Instance ? Data.Instance->GetClass() : nullptr; OutRootObjects.Emplace(MoveTemp(Data)); })
```

<a id="sym-1490796"></a>

## UE::Net::Private::ObjectBridgeDebugging::FillRootObjectArrayFromBitArray::__anon553aa42d0802

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 143 · function

```
UE::Net::Private::ObjectBridgeDebugging::FillRootObjectArrayFromBitArray::__anon553aa42d0802(uint32 RootObjectIndex)
```

Лямбда AST · строки 143–151

```
142 Захват лямбды — [&]
144 Объявляет — FRootObjectData Data;
145 Записывает в Data.ObjectIndex значение RootObjectIndex
146 Записывает в Data.NetHandle значение NetRefHandleManager->GetNetRefHandleFromInternalIndex(RootObjectIndex)
147 Записывает в Data.Instance значение NetRefHandleManager->GetReplicatedObjectInstance(RootObjectIndex)
148 Записывает в Data.Class значение Data.Instance ? Data.Instance->GetClass() : nullptr
150 Вызывает OutRootObjects.Emplace(MoveTemp(Data))
```

<a id="sym-1490797"></a>

## UE::Net::Private::ObjectBridgeDebugging::SortByClassName

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 154 · function

```
void UE::Net::Private::ObjectBridgeDebugging::SortByClassName(TArray<FRootObjectData> & OutArray)
```

AST · строки 154–163

```
156 Вызывает Algo::Sort(OutArray, [](const FRootObjectData& lhs, const FRootObjectData& rhs) { if (lhs.Class == rhs.Class) { return false; } if (!lhs.Class) { return false; } if (!rhs.Class) { return true; } return lhs.Class->GetName() < rhs.Class->GetName(); })
```

<a id="sym-1490798"></a>

## UE::Net::Private::ObjectBridgeDebugging::SortByClassName::__anon553aa42d0902

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 157 · function

```
UE::Net::Private::ObjectBridgeDebugging::SortByClassName::__anon553aa42d0902(const FRootObjectData& lhs, const FRootObjectData& rhs)
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — []
158 Если (lhs.Class == rhs.Class)
158   Возвращает false
159 Если (!lhs.Class)
159   Возвращает false
160 Если (!rhs.Class)
160   Возвращает true
161 Возвращает lhs.Class->GetName() < rhs.Class->GetName()
```

<a id="sym-1490799"></a>

## UE::Net::Private::ObjectBridgeDebugging::SortByNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 165 · function

```
void UE::Net::Private::ObjectBridgeDebugging::SortByNetRefHandle(TArray<FRootObjectData> & OutArray)
```

AST · строки 165–177

```
168 Вызывает Algo::Sort(OutArray, [](const FRootObjectData& lhs, const FRootObjectData& rhs) { if (lhs.NetHandle == rhs.NetHandle) { return false; } if (!lhs.NetHandle.IsValid()) { return false; } if (!rhs.NetHandle.IsValid()) { return true; } if (lhs.NetHandle.IsStatic() && rhs.NetHandle.IsDynamic()) { return false; } if (lhs.NetHandle.IsDynamic() && rhs.NetHandle.IsStatic()) { return true; } return lhs.NetHandle < rhs.NetHandle; })
```

<a id="sym-1490800"></a>

## UE::Net::Private::ObjectBridgeDebugging::SortByNetRefHandle::__anon553aa42d0a02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 169 · function

```
UE::Net::Private::ObjectBridgeDebugging::SortByNetRefHandle::__anon553aa42d0a02(const FRootObjectData& lhs, const FRootObjectData& rhs)
```

Лямбда AST · строки 169–176

```
168 Захват лямбды — []
170 Если (lhs.NetHandle == rhs.NetHandle)
170   Возвращает false
171 Если (!lhs.NetHandle.IsValid())
171   Возвращает false
172 Если (!rhs.NetHandle.IsValid())
172   Возвращает true
173 Если (lhs.NetHandle.IsStatic() && rhs.NetHandle.IsDynamic())
173   Возвращает false
174 Если (lhs.NetHandle.IsDynamic() && rhs.NetHandle.IsStatic())
174   Возвращает true
175 Возвращает lhs.NetHandle < rhs.NetHandle
```

<a id="sym-1490801"></a>

## UE::Net::Private::ObjectBridgeDebugging::SortViaTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 180 · function

```
void UE::Net::Private::ObjectBridgeDebugging::SortViaTrait(TArray<FRootObjectData> & OutArray,EPrintTraits ArgTraits,EPrintTraits DefaultTraits)
```

AST · строки 180–193

```
182 Объявляет — EPrintTraits SelectedTrait = ArgTraits & EPrintTraits::SortTraits;
183 Если (SelectedTrait == EPrintTraits::Default)
185   Записывает в SelectedTrait значение DefaultTraits
188 Выбор ветви — switch(SelectedTrait)
190   Ветка EPrintTraits::SortByClass
190     Вызывает SortByClassName(OutArray)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка EPrintTraits::SortByNetRefHandle
191     Вызывает SortByNetRefHandle(OutArray)
191     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1490802"></a>

## UE::Net::Private::ObjectBridgeDebugging::PrintDefaultNetObjectState

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 196 · function

```
void UE::Net::Private::ObjectBridgeDebugging::PrintDefaultNetObjectState(UReplicationSystem * ReplicationSystem,uint32 ConnectionId,const FReplicationFragments & RegisteredFragments,FStringBuilderBase & StringBuilder)
```

AST · строки 196–215

```
198 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = ReplicationSystem->GetReplicationSystemInternal();
201 Объявляет — FInternalNetSerializationContext InternalContext;
202 Объявляет — FInternalNetSerializationContext::FInitParameters InternalContextInitParams;
203 Записывает в InternalContextInitParams.ReplicationSystem значение ReplicationSystem
204 Записывает в InternalContextInitParams.PackageMap значение ReplicationSystemInternal->GetIrisObjectReferencePackageMap()
205 Записывает в InternalContextInitParams.ObjectResolveContext.RemoteNetTokenStoreState значение ReplicationSystem->GetNetTokenStore()->GetRemoteNetTokenStoreState(ConnectionId)
206 Записывает в InternalContextInitParams.ObjectResolveContext.ConnectionId значение ConnectionId
207 Вызывает InternalContext.Init(InternalContextInitParams)
209 Объявляет — FNetSerializationContext NetSerializationContext;
210 Вызывает NetSerializationContext.SetInternalContext(&InternalContext)
211 Вызывает NetSerializationContext.SetLocalConnectionId(ConnectionId)
213 Вызывает FReplicationInstanceOperations::OutputInternalDefaultStateToString(NetSerializationContext, StringBuilder, RegisteredFragments)
214 Вызывает FReplicationInstanceOperations::OutputInternalDefaultStateMemberHashesToString(ReplicationSystem, StringBuilder, RegisteredFragments)
```

<a id="sym-1490803"></a>

## UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 217 · function

```
void UE::Net::Private::ObjectBridgeDebugging::RemoteProtocolMismatchDetected(TMap<FObjectKey,bool> & ArchetypesAlreadyPrinted,UReplicationSystem * ReplicationSystem,uint32 ConnectionId,const FReplicationFragments & RegisteredFragments,const UObject * ArchetypeOrCDOKey,const UObject * InstancePtr,FDebugCDOState * OutCDOState)
```

AST · строки 217–239

```
219 Если (UE_LOG_ACTIVE(LogIris, Error))
222   Если (ArchetypesAlreadyPrinted.Find(FObjectKey(ArchetypeOrCDOKey)) == nullptr)
224     Вызывает ArchetypesAlreadyPrinted.Add(FObjectKey(ArchetypeOrCDOKey), true)
226     Если (OutCDOState)
229       Вызывает FReplicationInstanceOperations::BuildInternalDefaultState(ReplicationSystem, RegisteredFragments, *OutCDOState)
231     Иначе
233       Объявляет — TStringBuilder<4096> StringBuilder;
234       Вызывает PrintDefaultNetObjectState(ReplicationSystem, ConnectionId, RegisteredFragments, StringBuilder)
235       Вызывает UE_LOGF(LogIris, Error, "Printing replication state of CDO %ls used for %ls:\n%ls", *GetNameSafe(ArchetypeOrCDOKey), *GetNameSafe(InstancePtr), StringBuilder.ToString())
```

<a id="sym-1490804"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindReplicationSystemFromArg

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 243 · function

```
UReplicationSystem * UE::Net::Private::ObjectBridgeDebugging::FindReplicationSystemFromArg(const TArray<FString> & Args)
```

AST · строки 243–254

```
245 Объявляет — uint32 RepSystemId = 0;
248 Если (const FString* ArgRepSystemId = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("RepSystemId=")); }))
250   Вызывает FParse::Value(**ArgRepSystemId, TEXT("RepSystemId="), RepSystemId)
253 Возвращает UE::Net::GetReplicationSystem(RepSystemId)
```

<a id="sym-1490805"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindReplicationSystemFromArg::__anon553aa42d0b02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 248 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindReplicationSystemFromArg::__anon553aa42d0b02(const FString& Str)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Возвращает Str.Contains(TEXT("RepSystemId="))
```

<a id="sym-1490806"></a>

## UE::Net::Private::ObjectBridgeDebugging::PrintNetObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 257 · function

```
FString UE::Net::Private::ObjectBridgeDebugging::PrintNetObject(FNetRefHandleManager * NetRefHandleManager,FInternalNetRefIndex ObjectIndex)
```

AST · строки 257–270

```
259 Объявляет — using namespace UE::Net;
260 Объявляет — using namespace UE::Net::Private;
262 Объявляет — FNetRefHandle NetRefHandle = NetRefHandleManager->GetNetRefHandleFromInternalIndex(ObjectIndex);
263 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& NetObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
264 Объявляет — UObject* ObjectPtr = NetRefHandleManager->GetReplicatedObjectInstance(ObjectIndex);
266 Возвращает FString::Printf(TEXT("%s %s (InternalIndex: %u) (%s)"), (NetObjectData.SubObjectRootIndex == InvalidInternalNetRefIndex) ? TEXT("RootObject"):TEXT("SubObject"), *GetNameSafe(ObjectPtr), ObjectIndex, *NetRefHandle.ToString() )
```

<a id="sym-1490807"></a>

## UE::Net::Private::ObjectBridgeDebugging::LogRootObjectList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 286 · function

```
void UE::Net::Private::ObjectBridgeDebugging::LogRootObjectList(FLogContext & LogContext,bool bLogSubObjects)
```

AST · строки 286–310

```
288 Объявляет — using namespace UE::Net;
289 Объявляет — using namespace UE::Net::Private;
291 Объявляет — FNetRefHandleManager* NetRefHandleManager = LogContext.NetRefHandleManager;
293 Перебор — for (const FRootObjectData& RootObject : LogContext.RootObjectArray)
295   Вызывает UE_LOGF(LogIris, Display, "%ls %ls", *PrintNetObject(NetRefHandleManager, RootObject.ObjectIndex), LogContext.OptionalObjectPrint ? *LogContext.OptionalObjectPrint(RootObject.ObjectIndex) : TEXT(""))
297   Операция — LogContext.NumRootObjects++
299   Если (bLogSubObjects)
301     Объявляет — TArrayView<const FInternalNetRefIndex> SubObjects = NetRefHandleManager->GetSubObjects(RootObject.ObjectIndex);
302     Перебор — for (FInternalNetRefIndex SubObjectIndex : SubObjects)
304       Вызывает UE_LOGF(LogIris, Display, "\t%ls %ls", *PrintNetObject(NetRefHandleManager, SubObjectIndex), LogContext.OptionalObjectPrint ? *LogContext.OptionalObjectPrint(SubObjectIndex) : TEXT(""))
306       Операция — LogContext.NumSubObjects++
309 Операция — ;
```

<a id="sym-1490808"></a>

## UE::Net::Private::ObjectBridgeDebugging::LogViaTrait

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 312 · function

```
void UE::Net::Private::ObjectBridgeDebugging::LogViaTrait(FLogContext & LogContext,EPrintTraits ArgTraits,EPrintTraits DefaultTraits)
```

AST · строки 312–322

```
314 Объявляет — EPrintTraits SelectedTrait = ArgTraits & EPrintTraits::LogTraits;
315 Если (SelectedTrait == EPrintTraits::Default)
317   Записывает в SelectedTrait значение DefaultTraits & EPrintTraits::LogTraits
320 Объявляет — const bool bLogSubObjects = (SelectedTrait & EPrintTraits::LogSubObjects) != EPrintTraits::Default;
321 Вызывает LogRootObjectList(LogContext, bLogSubObjects)
```

<a id="sym-1490809"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 327 · function

```
TArray<FNetRefHandle> UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg(UReplicationSystem * RepSystem,const TArray<FString> & Args)
```

AST · строки 327–417

```
331 Объявляет — TArray<FNetRefHandle> NetRefHandles;
333 Объявляет — const FNetRefHandleManager& NetRefHandleManager = RepSystem->GetReplicationSystemInternal()->GetNetRefHandleManager();
335 Если (const FString* FindByClass = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("FindByClass=")); }))
337   Объявляет — FString ClassNameToFind;
338   Вызывает FParse::Value(**FindByClass, TEXT("FindByClass="), ClassNameToFind)
340   Перебор — for (const auto& MapIt : NetRefHandleManager.GetReplicatedHandles())
342     Объявляет — const FInternalNetRefIndex InternalIndex = NetRefHandleManager.GetInternalIndex(MapIt.Key);
343     Объявляет — UObject* ReplicatedObject = NetRefHandleManager.GetReplicatedObjectInstance(InternalIndex);
344     Если (IsValid(ReplicatedObject))
346       Цикл — for (const UClass* Class = ReplicatedObject->GetClass(); Class; Class = Class->GetSuperClass())
348         Объявляет — const FString ClassName = Class->GetPathName();
349         Если (ClassName.Contains(ClassNameToFind))
352           Вызывает NetRefHandles.Emplace(MapIt.Key)
353           Выходит из ближайшего цикла или switch — break;
360 Если (const FString* FindByName = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("FindByName=")); }))
362   Объявляет — FString ObjectNameToFind;
363   Вызывает FParse::Value(**FindByName, TEXT("FindByName="), ObjectNameToFind)
365   Объявляет — TArray<UObject*> FoundObjects;
367   Цикл — for (FThreadSafeObjectIterator It; It; ++It)
369     Объявляет — UObject* Object = *It;
371     Если (!IsValid(Object) || Object->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
373       Переходит к следующей итерации — continue;
376     Объявляет — const FString FullName = Object->GetName();
377     Если (FullName.Contains(ObjectNameToFind))
379       Вызывает FoundObjects.Emplace(Object)
384   Перебор — for (UObject* FoundObject : FoundObjects)
386     Объявляет — const FNetRefHandle NetHandle = RepSystem->GetReplicationBridge()->GetReplicatedRefHandle(FoundObject);
387     Если (NetHandle.IsValid())
389       Вызывает NetRefHandles.Emplace(NetHandle)
391     Иначе
398 Если (const FString* FindById = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("FindById=")); }))
400   Объявляет — FString IdSubString;
401   Объявляет — constexpr bool bShouldStopOnSeperator = false;
402   Вызывает FParse::Value(**FindById, TEXT("FindById="), IdSubString, bShouldStopOnSeperator)
404   Объявляет — TArray<FString> StringIds;
405   Вызывает IdSubString.ParseIntoArray(StringIds, TEXT(","))
407   Перебор — for (FString& StringId : StringIds)
409     Вызывает StringId.TrimStartAndEndInline()
410     Объявляет — const int64 HandleId = FCString::Atoi64(*StringId);
411     Объявляет — const FNetRefHandle Handle = FNetRefHandleManager::MakeNetRefHandle(HandleId, RepSystem->GetId());
412     Вызывает NetRefHandles.Emplace(Handle)
416 Возвращает NetRefHandles
```

<a id="sym-1490810"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg::__anon553aa42d0c02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 335 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg::__anon553aa42d0c02(const FString& Str)
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — []
335 Возвращает Str.Contains(TEXT("FindByClass="))
```

<a id="sym-1490811"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg::__anon553aa42d0d02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 360 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg::__anon553aa42d0d02(const FString& Str)
```

Лямбда AST · строки 360–360

```
360 Захват лямбды — []
360 Возвращает Str.Contains(TEXT("FindByName="))
```

<a id="sym-1490812"></a>

## UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg::__anon553aa42d0e02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 398 · function

```
UE::Net::Private::ObjectBridgeDebugging::FindNetRefHandlesFromArg::__anon553aa42d0e02(const FString& Str)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Возвращает Str.Contains(TEXT("FindById="))
```

<a id="sym-1490813"></a>

## __anon553aa42d0f02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 430 · function

```
__anon553aa42d0f02(const TArray< FString >& Args)
```

Лямбда AST · строки 430–449

```
429 Захват лямбды — []
431 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
433 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
434 Если (!RepSystem)
436   Вызывает UE_LOGF(LogIris, Error, "Could not find ReplicationSystem.")
437   Завершает вызов без значения
440 Объявляет — UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge();
441 Если (!ObjectBridge)
443   Вызывает UE_LOGF(LogIris, Error, "Could not find ObjectReplicationBridge.")
444   Завершает вызов без значения
447 Объявляет — const EDynamicFilterPrintTraits PrintTraits = EDynamicFilterPrintTraits::Config | FindDynamicFilterPrintTraitsFromArgs(Args);
448 Вызывает ObjectBridge->PrintDynamicFilterClassConfig(static_cast<uint32>(PrintTraits))
```

<a id="sym-1490814"></a>

## __anon553aa42d1002

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 455 · function

```
__anon553aa42d1002(const TArray< FString >& Args)
```

Лямбда AST · строки 455–474

```
454 Захват лямбды — []
456 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
458 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
459 Если (!RepSystem)
461   Вызывает UE_LOGF(LogIris, Error, "Could not find ReplicationSystem.")
462   Завершает вызов без значения
465 Объявляет — UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge();
466 Если (!ObjectBridge)
468   Вызывает UE_LOGF(LogIris, Error, "Could not find ObjectReplicationBridge.")
469   Завершает вызов без значения
472 Объявляет — const EDynamicFilterPrintTraits PrintTraits = EDynamicFilterPrintTraits::IssueDetection | FindDynamicFilterPrintTraitsFromArgs(Args);
473 Вызывает ObjectBridge->PrintDynamicFilterClassConfig(static_cast<uint32>(PrintTraits))
```

<a id="sym-1490815"></a>

## UObjectReplicationBridge::PrintDynamicFilterClassConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 476 · function

```
void UObjectReplicationBridge::PrintDynamicFilterClassConfig(uint32 ArgTraits)
```

AST · строки 476–677

```
478 Объявляет — using namespace UE::Net;
479 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
481 Объявляет — const UReplicationSystem* RepSystem = GetReplicationSystem();
483 Вызывает UE_LOGF(LogIrisFilterConfig, Display, "")
485 Объявляет — const EDynamicFilterPrintTraits PrintTraits = static_cast<EDynamicFilterPrintTraits>(ArgTraits);
486 Если (EnumHasAnyFlags(PrintTraits, EDynamicFilterPrintTraits::Config))
488   Вызывает UE_LOGF(LogIrisFilterConfig, Display, "### Begin Default Dynamic Filter Class Config ###")
490   Объявляет — TMap<FName, FClassFilterInfo> SortedClassConfig = ClassesWithDynamicFilter;
492   Вызывает SortedClassConfig.KeyStableSort([](FName lhs, FName rhs) { return lhs.Compare(rhs) < 0; })
493   Цикл — for (auto MapIt = SortedClassConfig.CreateConstIterator(); MapIt; ++MapIt)
495     Объявляет — const FName ClassName = MapIt.Key();
496     Объявляет — const FClassFilterInfo FilterInfo = MapIt.Value();
498     Вызывает UE_LOGF(LogIrisFilterConfig, Display, "\t%ls -> %ls", *ClassName.ToString(), *RepSystem->GetFilterName(FilterInfo.FilterHandle).ToString())
501   Вызывает UE_LOGF(LogIrisFilterConfig, Display, "### End Default Dynamic Filter Class Config ###")
504 Если (EnumHasAnyFlags(PrintTraits, EDynamicFilterPrintTraits::IssueDetection))
506   Вызывает UE_LOGF(LogIrisFilterConfig, Display, "### Begin Dynamic Filter Class Config Issue Detection ###")
508   Объявляет — const UObjectReplicationBridgeConfig* BridgeConfig = UObjectReplicationBridgeConfig::GetConfig();
511   Объявляет — TGuardValue<TMap<FName, FClassFilterInfo>> GuardClassesWithDynamicFilter(ClassesWithDynamicFilter, TMap<FName, FClassFilterInfo>());
514   Перебор — for (const FObjectReplicationBridgeFilterConfig& FilterConfig : BridgeConfig->GetFilterConfigs())
516     Объявляет — FClassFilterInfo FilterInfo;
517     Записывает в FilterInfo.FilterHandle значение ReplicationSystem->GetFilterHandle(FilterConfig.DynamicFilterName)
518     Записывает в FilterInfo.FilterProfile значение FilterConfig.FilterProfile
519     Записывает в FilterInfo.bForceEnable значение FilterConfig.bForceEnableOnAllInstances
520     Вызывает ClassesWithDynamicFilter.Add(FilterConfig.ClassName, FilterInfo)
524   Объявляет — FClassTree FilterConfigClassTree(UObject::StaticClass());
525   Если (!ClassesWithDynamicFilter.IsEmpty())
527     Объявляет — TArray<UObject*> Classes;
528     Вызывает Classes.Reserve(128*1024)
529     Объявляет — constexpr bool bIncludeDerivedClasses = true;
530     Вызывает GetObjectsOfClass(UClass::StaticClass(), Classes, bIncludeDerivedClasses, RF_ClassDefaultObject, GetObjectIteratorDefaultInternalExclusionFlags(EInternalObjectFlags::None))
531     Если (EnumHasAnyFlags(PrintTraits, EDynamicFilterPrintTraits::SkipBPIssueDetection))
533       Перебор — for (UObject* Object : Classes)
535         Объявляет — UClass* Class = static_cast<UClass*>(Object);
536         Если (Class->HasAnyClassFlags(CLASS_Native))
538           Вызывает FilterConfigClassTree.AddClass(Class)
542     Иначе
544       Перебор — for (UObject* Object : Classes)
546         Объявляет — UClass* Class = static_cast<UClass*>(Object);
547         Вызывает FilterConfigClassTree.AddClass(Class)
553   Объявляет — TSet<UClass*> ClassesWithConfig;
554   Объявляет — TSet<UClass*> ValidatedClasses;
555   Объявляет — TArray<const FClassTree*> ClassesToValidate;
556   Объявляет — TArray<const FClassTree*> ClassesToValidateNext;
557   Объявляет — const bool bSkipActorChildIssues = EnumHasAnyFlags(PrintTraits, EDynamicFilterPrintTraits::SkipActorChildIssueDetection);
560   Перебор — for (const FObjectReplicationBridgeFilterConfig& FilterConfig : BridgeConfig->GetFilterConfigs())
562     Объявляет — const FString& ClassName = FilterConfig.ClassName.ToString();
564     Объявляет — constexpr UObject* ClassOuter = nullptr;
565     Объявляет — UClass* Class = Cast<UClass>(StaticFindObject(UClass::StaticClass(), ClassOuter, ToCStr(ClassName), EFindObjectFlags::ExactClass));
566     Если (Class)
568       Вызывает ClassesWithConfig.Add(Class)
570     Иначе
572       Вызывает UE_LOGF(LogIrisFilterConfig, Warning, "\tCan't find class %ls. Check spelling.", ToCStr(ClassName))
577   Объявляет — TArray<UClass*> RootClassProspects;
578   Объявляет — bool bAlreadyValidated = false;
579   Перебор — for (UClass* Class : ClassesWithConfig)
581     Если (ValidatedClasses.Find(Class))
583       Переходит к следующей итерации — continue;
587     Вызывает RootClassProspects.Reset()
588     Вызывает RootClassProspects.Add(Class)
589     Цикл — for (UClass* SuperClass = Class->GetSuperClass(); SuperClass; SuperClass = SuperClass->GetSuperClass())
591       Если (ClassesWithConfig.Find(SuperClass))
593         Вызывает RootClassProspects.Add(SuperClass)
597     Объявляет — UClass* ClassToValidate = RootClassProspects.Last();
598     Вызывает ValidatedClasses.FindOrAdd(ClassToValidate, &bAlreadyValidated)
599     Если (bAlreadyValidated)
601       Переходит к следующей итерации — continue;
604     Объявляет — const FClassTree* ClassTreeToValidate = FilterConfigClassTree.FindNode(ClassToValidate);
605     Если (ClassTreeToValidate)
607       Объявляет — constexpr bool bRecurse = false;
608       Вызывает ClassTreeToValidate->GetChildClasses(ClassesToValidate, bRecurse)
611     Цикл с условием — while (!ClassesToValidate.IsEmpty())
613       Перебор — for (const FClassTree* ChildClassTree : ClassesToValidate)
615         Если (!ChildClassTree)
617           Переходит к следующей итерации — continue;
620         Объявляет — UClass* ChildClass = ChildClassTree->GetClass();
622         Вызывает ValidatedClasses.FindOrAdd(ChildClass, &bAlreadyValidated)
623         Если (bAlreadyValidated)
625           Переходит к следующей итерации — continue;
629         Объявляет — bool bShouldValidateChildClasses = true;
630         Если (IsClassReplicatedByDefault(ChildClass))
632           Объявляет — constexpr bool bRequireForceEnabled = false;
633           Объявляет — FName FilterProfile;
634           Объявляет — const FNetObjectFilterHandle ChildClassFilter = GetDynamicFilter(ChildClass, bRequireForceEnabled, FilterProfile);
637           Записывает в bShouldValidateChildClasses значение ClassesWithConfig.Contains(ChildClass)
638           Если (!bShouldValidateChildClasses)
640             Цикл — for (UClass* SuperClass = ChildClass->GetSuperClass(); SuperClass; SuperClass = SuperClass->GetSuperClass())
642               Объявляет — const FName SuperClassPath = GetConfigClassPathName(SuperClass);
643               Если (const FClassFilterInfo* SuperClassFilterInfo = ClassesWithDynamicFilter.Find(SuperClassPath))
645                 Если (SuperClassFilterInfo->FilterHandle == ChildClassFilter || (bSkipActorChildIssues && SuperClass->GetFName() == NAME_Actor))
647                   Записывает в bShouldValidateChildClasses значение true
649                 Иначе
652                   Вызывает UE_LOGF(LogIrisFilterConfig, Display, "Child class %ls uses a different filter than its closest configured super class %ls. Child class filter: %ls Parent class filter: %ls. Recommend adding an explicit filter config.", ToCStr(GetConfigClassPathName(ChildClass).ToString()), ToCStr(SuperClassPath.ToString()), ToCStr(RepSystem->GetFilterName(ChildClassFilter).ToString()), ToCStr(RepSystem->GetFilterName(SuperClassFilterInfo->FilterHandle).ToString()))
654                 Выходит из ближайшего цикла или switch — break;
661         Если (bShouldValidateChildClasses)
663           Объявляет — TArray<const FClassTree*> ChildClasses;
664           Объявляет — constexpr bool bRecurse = false;
665           Вызывает ChildClassTree->GetChildClasses(ChildClasses, bRecurse)
666           Вызывает ClassesToValidateNext.Append(ChildClasses)
670       Вызывает Swap(ClassesToValidate, ClassesToValidateNext)
671       Вызывает ClassesToValidateNext.Reset()
675   Вызывает UE_LOGF(LogIrisFilterConfig, Display, "### End Dynamic Filter Class Config Issue Dection ###")
```

<a id="sym-1490816"></a>

## UObjectReplicationBridge::PrintDynamicFilterClassConfig::__anon553aa42d1102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 492 · function

```
UObjectReplicationBridge::PrintDynamicFilterClassConfig::__anon553aa42d1102(FName lhs, FName rhs)
```

Лямбда AST · строки 492–492

```
492 Захват лямбды — []
492 Возвращает lhs.Compare(rhs) < 0
```

<a id="sym-1490817"></a>

## __anon553aa42d1202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 684 · function

```
__anon553aa42d1202(const TArray< FString >& Args)
```

Лямбда AST · строки 684–696

```
683 Захват лямбды — []
685 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
687 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
688 Если (RepSystem)
690   Если (UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge())
692     Объявляет — EPrintTraits ArgTraits = FindPrintTraitsFromArgs(Args);
693     Вызывает ObjectBridge->PrintReplicatedObjects((uint32)ArgTraits)
```

<a id="sym-1490818"></a>

## UObjectReplicationBridge::PrintReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 698 · function

```
void UObjectReplicationBridge::PrintReplicatedObjects(uint32 ArgTraits) const
```

AST · строки 698–735

```
700 Объявляет — using namespace UE::Net;
701 Объявляет — using namespace UE::Net::Private;
702 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
704 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing ALL Replicated Objects ################")
705 Вызывает UE_LOGF(LogIris, Display, "")
707 Объявляет — uint32 TotalRootObjects = 0;
708 Объявляет — uint32 TotalSubObjects = 0;
710 Объявляет — FNetBitArray RootObjects;
711 Вызывает RootObjects.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex())
712 Объявляет — FNetBitArrayView RootObjectsView = MakeNetBitArrayView(RootObjects);
713 Вызывает RootObjectsView.Set(NetRefHandleManager->GetGlobalScopableInternalIndices(), FNetBitArrayView::AndNotOp, NetRefHandleManager->GetSubObjectInternalIndicesView())
715 Объявляет — TArray<FRootObjectData> RootObjectArray;
717 Вызывает FillRootObjectArrayFromBitArray(RootObjectArray, RootObjectsView, NetRefHandleManager)
718 Вызывает SortViaTrait(RootObjectArray, (EPrintTraits)ArgTraits, EPrintTraits::Default)
721 Объявляет — auto PrintClassOrProtocol = [&](FInternalNetRefIndex ObjectIndex) -> FString { const FNetRefHandleManager::FReplicatedObjectData& NetObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex); UObject* ObjectPtr = NetRefHandleManager->GetReplicatedObjectInstance(ObjectIndex); return FString::Printf(TEXT("Class %s"), ObjectPtr ? *(ObjectPtr->GetClass()->GetName()) : NetObjectData.Protocol->DebugName->Name); };
729 Объявляет — FLogContext LogContext = {.NetRefHandleManager = NetRefHandleManager, .RootObjectArray = RootObjectArray, .OptionalObjectPrint = PrintClassOrProtocol};
730 Вызывает LogViaTrait(LogContext, (EPrintTraits)ArgTraits, EPrintTraits::Default)
732 Вызывает UE_LOGF(LogIris, Display, "")
733 Вызывает UE_LOGF(LogIris, Display, "Printed %u root objects and %u sub objects", LogContext.NumRootObjects, LogContext.NumSubObjects)
734 Вызывает UE_LOGF(LogIris, Display, "################ Stop Printing ALL Replicated Objects ################")
```

<a id="sym-1490819"></a>

## UObjectReplicationBridge::PrintReplicatedObjects::__anon553aa42d1302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 722 · function

```
FString UObjectReplicationBridge::PrintReplicatedObjects::__anon553aa42d1302(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 722–727

```
721 Захват лямбды — [&]
723 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& NetObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
724 Объявляет — UObject* ObjectPtr = NetRefHandleManager->GetReplicatedObjectInstance(ObjectIndex);
726 Возвращает FString::Printf(TEXT("Class %s"), ObjectPtr ? *(ObjectPtr->GetClass()->GetName()) : NetObjectData.Protocol->DebugName->Name)
```

<a id="sym-1490820"></a>

## __anon553aa42d1402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 742 · function

```
__anon553aa42d1402(const TArray< FString >& Args)
```

Лямбда AST · строки 742–753

```
741 Захват лямбды — []
743 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
745 Если (UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args))
747   Если (UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge())
749     Объявляет — EPrintTraits ArgTraits = FindPrintTraitsFromArgs(Args);
750     Вызывает ObjectBridge->PrintRelevantObjects((uint32)ArgTraits)
```

<a id="sym-1490821"></a>

## UObjectReplicationBridge::PrintRelevantObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 755 · function

```
void UObjectReplicationBridge::PrintRelevantObjects(uint32 ArgTraits) const
```

AST · строки 755–781

```
757 Объявляет — using namespace UE::Net;
758 Объявляет — using namespace UE::Net::Private;
759 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
761 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing Relevant Objects ################")
762 Вызывает UE_LOGF(LogIris, Display, "")
764 Объявляет — FNetBitArray RootObjects;
765 Вызывает RootObjects.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex())
766 Объявляет — FNetBitArrayView RootObjectsView = MakeNetBitArrayView(RootObjects);
767 Вызывает RootObjectsView.Set(NetRefHandleManager->GetRelevantObjectsInternalIndices(), FNetBitArrayView::AndNotOp, NetRefHandleManager->GetSubObjectInternalIndicesView())
769 Объявляет — TArray<FRootObjectData> RootObjectArray;
771 Вызывает FillRootObjectArrayFromBitArray(RootObjectArray, RootObjectsView, NetRefHandleManager)
772 Вызывает SortViaTrait(RootObjectArray, (EPrintTraits)ArgTraits, EPrintTraits::Default)
775 Объявляет — FLogContext LogContext = {.NetRefHandleManager = NetRefHandleManager, .RootObjectArray = RootObjectArray };
776 Вызывает LogViaTrait(LogContext, (EPrintTraits)ArgTraits, EPrintTraits::Default)
778 Вызывает UE_LOGF(LogIris, Display, "")
779 Вызывает UE_LOGF(LogIris, Display, "Printed %u root objects and %u sub objects", LogContext.NumRootObjects, LogContext.NumSubObjects)
780 Вызывает UE_LOGF(LogIris, Display, "################ Stop Printing Relevant Objects ################")
```

<a id="sym-1490822"></a>

## __anon553aa42d1502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 788 · function

```
__anon553aa42d1502(const TArray< FString >& Args)
```

Лямбда AST · строки 788–799

```
787 Захват лямбды — []
789 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
791 Если (UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args))
793   Если (UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge())
795     Объявляет — EPrintTraits ArgTraits = FindPrintTraitsFromArgs(Args);
796     Вызывает ObjectBridge->PrintAlwaysRelevantObjects((uint32)ArgTraits)
```

<a id="sym-1490823"></a>

## UObjectReplicationBridge::PrintAlwaysRelevantObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 801 · function

```
void UObjectReplicationBridge::PrintAlwaysRelevantObjects(uint32 ArgTraits) const
```

AST · строки 801–849

```
803 Объявляет — using namespace UE::Net;
804 Объявляет — using namespace UE::Net::Private;
805 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
807 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
809 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing Always Relevant Objects ################")
810 Вызывает UE_LOGF(LogIris, Display, "")
812 Объявляет — FNetBitArray AlwaysRelevantList;
813 Вызывает AlwaysRelevantList.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex())
815 Вызывает ReplicationSystemInternal->GetFiltering().BuildAlwaysRelevantList(MakeNetBitArrayView(AlwaysRelevantList), ReplicationSystemInternal->GetNetRefHandleManager().GetGlobalScopableInternalIndices())
819 Объявляет — const FName AlwaysRelevantFilterName("/Script/IrisCore.AlwaysRelevantNetObjectFilter");
820 Объявляет — const UNetObjectFilterDefinitions* FilterDefinitions = GetDefault<UNetObjectFilterDefinitions>();
821 Перебор — for (const FNetObjectFilterDefinition& FilterConfig : FilterDefinitions->GetFilterDefinitions())
824   Если (FilterConfig.ClassName == AlwaysRelevantFilterName)
826     Объявляет — FNetBitArray DynamicFilterAlwaysRelevantRelevant;
827     Вызывает DynamicFilterAlwaysRelevantRelevant.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex())
828     Вызывает ReplicationSystemInternal->GetFiltering().BuildObjectsInFilterList(MakeNetBitArrayView(DynamicFilterAlwaysRelevantRelevant), FilterConfig.FilterName)
829     Вызывает MakeNetBitArrayView(AlwaysRelevantList).Combine(MakeNetBitArrayView(DynamicFilterAlwaysRelevantRelevant), FNetBitArrayView::OrOp)
835 Вызывает MakeNetBitArrayView(AlwaysRelevantList).Combine(NetRefHandleManager->GetSubObjectInternalIndicesView(), FNetBitArrayView::AndNotOp)
837 Объявляет — TArray<FRootObjectData> AlwaysRelevantObjects;
839 Вызывает FillRootObjectArrayFromBitArray(AlwaysRelevantObjects, MakeNetBitArrayView(AlwaysRelevantList), NetRefHandleManager)
840 Вызывает SortViaTrait(AlwaysRelevantObjects, (EPrintTraits)ArgTraits, EPrintTraits::SortByClass)
843 Объявляет — FLogContext LogContext = {.NetRefHandleManager=NetRefHandleManager, .RootObjectArray=AlwaysRelevantObjects };
844 Вызывает LogViaTrait(LogContext, (EPrintTraits)ArgTraits, EPrintTraits::Default)
846 Вызывает UE_LOGF(LogIris, Display, "")
847 Вызывает UE_LOGF(LogIris, Display, "Printed %u root objects and %u subobjects", LogContext.NumRootObjects, LogContext.NumSubObjects)
848 Вызывает UE_LOGF(LogIris, Display, "################ Stop Printing Always Relevant Objects ################")
```

<a id="sym-1490824"></a>

## __anon553aa42d1602

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 857 · function

```
__anon553aa42d1602(const TArray< FString >& Args)
```

Лямбда AST · строки 857–872

```
856 Захват лямбды — []
858 Объявляет — using namespace UE::Net;
859 Объявляет — using namespace UE::Net::Private;
860 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
862 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
863 Если (RepSystem)
865   Если (UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge())
867     Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = RepSystem->GetReplicationSystemInternal();
869     Вызывает ObjectBridge->PrintRelevantObjectsForConnections(Args)
```

<a id="sym-1490825"></a>

## UObjectReplicationBridge::PrintRelevantObjectsForConnections

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 874 · function

```
void UObjectReplicationBridge::PrintRelevantObjectsForConnections(const TArray<FString> & Args) const
```

AST · строки 874–955

```
876 Объявляет — using namespace UE::Net;
877 Объявляет — using namespace UE::Net::Private;
878 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
880 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
882 Объявляет — FReplicationConnections& Connections = ReplicationSystemInternal->GetConnections();
883 Объявляет — const FNetBitArray& ValidConnections = Connections.GetValidConnections();
885 Объявляет — const FReplicationFiltering& Filtering = ReplicationSystemInternal->GetFiltering();
888 Объявляет — FNetBitArray ConnectionsToPrint;
889 Вызывает ConnectionsToPrint.InitAndCopy(ValidConnections)
892 Объявляет — TArray<uint32> RequestedConnectionList = FindConnectionsFromArgs(Args);
893 Если (RequestedConnectionList.Num())
895   Вызывает ConnectionsToPrint.ClearAllBits()
896   Перебор — for (uint32 ConnectionId : RequestedConnectionList)
898     Если (ValidConnections.IsBitSet(ConnectionId))
900       Вызывает ConnectionsToPrint.SetBit(ConnectionId)
902     Иначе
904       Вызывает UE_LOGF(LogIris, Warning, "UObjectReplicationBridge::PrintRelevantObjectsForConnections ConnectionId: %u is not valid", ConnectionId)
909 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing Relevant Objects of %d Connections ################", ConnectionsToPrint.CountSetBits())
910 Вызывает UE_LOGF(LogIris, Display, "")
912 Объявляет — const bool bWithFilterInfo = nullptr != Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("WithFilter")); });
914 Объявляет — EPrintTraits ArgTraits = FindPrintTraitsFromArgs(Args);
916 Вызывает ConnectionsToPrint.ForAllSetBits([&](uint32 ConnectionId) { const FReplicationView& ConnectionViews = Connections.GetReplicationView(ConnectionId); FString ViewLocs; for (const FReplicationView::FView& UserView : ConnectionViews.Views ) { ViewLocs += FString::Printf(TEXT("%s "), *UserView.Pos.ToCompactString()); } UE_LOGF(LogIris, Display, ""); UE_LOGF(LogIris, Display, "###### Begin Relevant list of Connection:%u ViewPos:%ls Named: %ls ######", ConnectionId, *ViewLocs, *PrintConnectionInfo(ConnectionId)); UE_LOGF(LogIris, Display, ""); FNetBitArray RootObjects; RootObjects.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex()); MakeNetBitArrayView(RootObjects).Set(GetReplicationSystem()->GetReplicationSystemInternal()->GetFiltering().GetRelevantObjectsInScope(ConnectionId), FNetBitArrayView::AndNotOp, NetRefHandleManager->GetSubObjectInternalIndicesView()); TArray<FRootObjectData> RelevantObjects; { FillRootObjectArrayFromBitArray(RelevantObjects, MakeNetBitArrayView(RootObjects), NetRefHandleManager); SortViaTrait(RelevantObjects, ArgTraits, EPrintTraits::SortByClass); } auto AddFilterInfo = [&](FInternalNetRefIndex ObjectIndex) -> FString { // TODO: When printing with subobjects. Try to tell if they are relevant or not to the connection. return FString::Printf(TEXT("\t%s"), *Filtering.PrintFilterObjectInfo(ObjectIndex, ConnectionId)); }; FLogContext LogContext = {.NetRefHandleManager=NetRefHandleManager, .RootObjectArray=RelevantObjects, .OptionalObjectPrint=AddFilterInfo}; LogViaTrait(LogContext, ArgTraits, EPrintTraits::Default); UE_LOGF(LogIris, Display, ""); UE_LOGF(LogIris, Display, "###### Stop Relevant list of Connection:%u | Total: %u root objects relevant ######", ConnectionId, LogContext.NumRootObjects); UE_LOGF(LogIris, Display, ""); })
953 Вызывает UE_LOGF(LogIris, Display, "")
954 Вызывает UE_LOGF(LogIris, Display, "################ Stop Printing Relevant Objects of %d Connections ################", ConnectionsToPrint.CountSetBits())
```

<a id="sym-1490826"></a>

## UObjectReplicationBridge::PrintRelevantObjectsForConnections::__anon553aa42d1702

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 912 · function

```
UObjectReplicationBridge::PrintRelevantObjectsForConnections::__anon553aa42d1702(const FString& Str)
```

Лямбда AST · строки 912–912

```
912 Захват лямбды — []
912 Возвращает Str.Contains(TEXT("WithFilter"))
```

<a id="sym-1490827"></a>

## UObjectReplicationBridge::PrintRelevantObjectsForConnections::__anon553aa42d1802

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 917 · function

```
UObjectReplicationBridge::PrintRelevantObjectsForConnections::__anon553aa42d1802(uint32 ConnectionId)
```

Лямбда AST · строки 917–951

```
916 Захват лямбды — [&]
918 Объявляет — const FReplicationView& ConnectionViews = Connections.GetReplicationView(ConnectionId);
919 Объявляет — FString ViewLocs;
920 Перебор — for (const FReplicationView::FView& UserView : ConnectionViews.Views )
922   Обновляет ViewLocs операцией += с FString::Printf(TEXT("%s "), *UserView.Pos.ToCompactString())
925 Вызывает UE_LOGF(LogIris, Display, "")
926 Вызывает UE_LOGF(LogIris, Display, "###### Begin Relevant list of Connection:%u ViewPos:%ls Named: %ls ######", ConnectionId, *ViewLocs, *PrintConnectionInfo(ConnectionId))
927 Вызывает UE_LOGF(LogIris, Display, "")
929 Объявляет — FNetBitArray RootObjects;
930 Вызывает RootObjects.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex())
931 Вызывает MakeNetBitArrayView(RootObjects).Set(GetReplicationSystem()->GetReplicationSystemInternal()->GetFiltering().GetRelevantObjectsInScope(ConnectionId), FNetBitArrayView::AndNotOp, NetRefHandleManager->GetSubObjectInternalIndicesView())
933 Объявляет — TArray<FRootObjectData> RelevantObjects;
935 Вызывает FillRootObjectArrayFromBitArray(RelevantObjects, MakeNetBitArrayView(RootObjects), NetRefHandleManager)
936 Вызывает SortViaTrait(RelevantObjects, ArgTraits, EPrintTraits::SortByClass)
939 Объявляет — auto AddFilterInfo = [&](FInternalNetRefIndex ObjectIndex) -> FString { // TODO: When printing with subobjects. Try to tell if they are relevant or not to the connection. return FString::Printf(TEXT("\t%s"), *Filtering.PrintFilterObjectInfo(ObjectIndex, ConnectionId)); };
945 Объявляет — FLogContext LogContext = {.NetRefHandleManager=NetRefHandleManager, .RootObjectArray=RelevantObjects, .OptionalObjectPrint=AddFilterInfo};
946 Вызывает LogViaTrait(LogContext, ArgTraits, EPrintTraits::Default)
948 Вызывает UE_LOGF(LogIris, Display, "")
949 Вызывает UE_LOGF(LogIris, Display, "###### Stop Relevant list of Connection:%u | Total: %u root objects relevant ######", ConnectionId, LogContext.NumRootObjects)
950 Вызывает UE_LOGF(LogIris, Display, "")
```

<a id="sym-1490828"></a>

## UObjectReplicationBridge::PrintRelevantObjectsForConnections::__anon553aa42d1802::__anon553aa42d1902

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 940 · function

```
FString UObjectReplicationBridge::PrintRelevantObjectsForConnections::__anon553aa42d1802::__anon553aa42d1902(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 940–943

```
939 Захват лямбды — [&]
942 Возвращает FString::Printf(TEXT("\t%s"), *Filtering.PrintFilterObjectInfo(ObjectIndex, ConnectionId))
```

<a id="sym-1490829"></a>

## __anon553aa42d1a02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 962 · function

```
__anon553aa42d1a02(const TArray< FString >& Args)
```

Лямбда AST · строки 962–975

```
961 Захват лямбды — []
963 Объявляет — using namespace UE::Net;
964 Объявляет — using namespace UE::Net::Private;
965 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
967 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
968 Если (RepSystem)
970   Если (UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge())
972     Вызывает ObjectBridge->PrintNetCullDistances(Args)
```

<a id="sym-1490830"></a>

## UObjectReplicationBridge::PrintNetCullDistances

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 977 · function

```
void UObjectReplicationBridge::PrintNetCullDistances(const TArray<FString> & Args) const
```

AST · строки 977–1108

```
979 Объявляет — using namespace UE::Net;
980 Объявляет — using namespace UE::Net::Private;
981 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
984 Объявляет — int32 NumClassesToPrint = 0;
985 Если (const FString* ClassCountArg = Args.FindByPredicate([](const FString& Str) { return Str.Contains(TEXT("NumClasses=")); }))
987   Вызывает FParse::Value(**ClassCountArg, TEXT("NumClasses="), NumClassesToPrint)
990 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
991 Объявляет — const FWorldLocations& WorldLocations = ReplicationSystemInternal->GetWorldLocations();
993 Операция — struct FCullDistanceInfo { UClass* Class = nullptr; // Total replicated root objects of this class uint32 NumTotal = 0; // Total objects with a cull distance override uint32 NumOverrides = 0; // Track unique culldistance values for replicated root objects TMap<float /*CullDistance*/, uint32 /*ActorCount with culldistance value*/> UniqueCullDistances; const float FindMostUsedCullDistance() const { float MostUsedCullDistance = 0.0; uint32 MostUsedCount = 0; for (auto It : UniqueCullDistances) { if (It.Value >= MostUsedCount) { MostUsedCount = It.Value; MostUsedCullDistance = FMath::Max(It.Key, MostUsedCullDistance); } } return MostUsedCullDistance; } }
1023 Объявляет — TMap<UClass*, FCullDistanceInfo> ClassCullDistanceMap;
1025 Объявляет — FNetBitArray RootObjects;
1026 Вызывает RootObjects.InitAndCopy(NetRefHandleManager->GetGlobalScopableInternalIndices())
1029 Вызывает MakeNetBitArrayView(RootObjects).Combine(WorldLocations.GetObjectsWithWorldInfo(), FNetBitArrayView::AndOp)
1033 Объявляет — FNetBitArray GridFilterList;
1034 Вызывает GridFilterList.Init(NetRefHandleManager->GetCurrentMaxInternalNetRefIndex())
1035 Вызывает ReplicationSystemInternal->GetFiltering().BuildObjectsInFilterList(MakeNetBitArrayView(GridFilterList), TEXT("Spatial"))
1036 Вызывает RootObjects.Combine(GridFilterList, FNetBitArray::AndOp)
1039 Вызывает RootObjects.ForAllSetBits([&](uint32 RootObjectIndex) { if( UObject* RepObj = NetRefHandleManager->GetReplicatedObjectInstance(RootObjectIndex) ) { UClass* RepObjClass = RepObj->GetClass(); FCullDistanceInfo& Info = ClassCullDistanceMap.FindOrAdd(RepObjClass); Info.Class = RepObjClass; Info.NumTotal++; if (WorldLocations.HasCullDistanceOverride(RootObjectIndex)) { Info.NumOverrides++; } // Find this object's current net cull distance float RootObjectCullDistance = WorldLocations.GetCullDistance(RootObjectIndex); uint32& NumUsingCullDistance = Info.UniqueCullDistances.FindOrAdd(RootObjectCullDistance, 0); ++NumUsingCullDistance; } })
1062 Объявляет — EPrintTraits PrintArgs = FindPrintTraitsFromArgs(Args);
1065 Если (PrintArgs == EPrintTraits::Default)
1068   Вызывает ClassCullDistanceMap.ValueSort([](const FCullDistanceInfo& lhs, const FCullDistanceInfo& rhs) { const float LHSSortingCullDistance = lhs.FindMostUsedCullDistance(); const float RHSSortingCullDistance = rhs.FindMostUsedCullDistance(); return LHSSortingCullDistance >= RHSSortingCullDistance; })
1075 Иначе
1075   Если (PrintArgs == EPrintTraits::SortByClass)
1077     Вызывает ClassCullDistanceMap.KeySort([](const UClass& lhs, const UClass& rhs) { return lhs.GetName() < rhs.GetName(); })
1083 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing NetCullDistance Values ################")
1084 Вызывает UE_LOGF(LogIris, Display, "")
1086 Объявляет — int32 NumClassesPrinted = 0;
1087 Цикл — for (auto ClassIt = ClassCullDistanceMap.CreateIterator(); ClassIt; ++ClassIt)
1089   Объявляет — FCullDistanceInfo& Info = ClassIt.Value();
1090   Объявляет — UClass* Class = Info.Class;
1092   Вызывает UE_LOGF(LogIris, Display, "MostCommon NetCullDistance: %f | Class: %ls | Instances: %u | Overrides: %u", Info.FindMostUsedCullDistance(), *Info.Class->GetName(), Info.NumTotal, Info.NumOverrides)
1094   Вызывает Info.UniqueCullDistances.KeySort([](const float& lhs, const float& rhs){ return lhs >= rhs; })
1095   Цикл — for (auto DivergentIt = Info.UniqueCullDistances.CreateConstIterator(); DivergentIt; ++DivergentIt)
1097     Вызывает UE_LOGF(LogIris, Display, "\tNetCullDistance: %f | UseCount: %d/%d (%.2f%%)", DivergentIt.Key(), DivergentIt.Value(), Info.NumTotal,((float)DivergentIt.Value()/(float)Info.NumTotal)*100.f)
1100   Если (++NumClassesPrinted == NumClassesToPrint)
1102     Выходит из ближайшего цикла или switch — break;
1106 Вызывает UE_LOGF(LogIris, Display, "")
1107 Вызывает UE_LOGF(LogIris, Display, "################ Stop Printing NetCullDistance Values ################")
```

<a id="sym-1490831"></a>

## UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1b02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 985 · function

```
UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1b02(const FString& Str)
```

Лямбда AST · строки 985–985

```
985 Захват лямбды — []
985 Возвращает Str.Contains(TEXT("NumClasses="))
```

<a id="sym-1490832"></a>

## UObjectReplicationBridge::PrintNetCullDistances::FCullDistanceInfo::FindMostUsedCullDistance

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1006 · function

```
const float UObjectReplicationBridge::PrintNetCullDistances::FCullDistanceInfo::FindMostUsedCullDistance() const
```

AST · строки 1006–1020

```
1008 Объявляет — float MostUsedCullDistance = 0.0;
1009 Объявляет — uint32 MostUsedCount = 0;
1010 Перебор — for (auto It : UniqueCullDistances)
1012   Если (It.Value >= MostUsedCount)
1014     Записывает в MostUsedCount значение It.Value
1015     Записывает в MostUsedCullDistance значение FMath::Max(It.Key, MostUsedCullDistance)
1019 Возвращает MostUsedCullDistance
```

<a id="sym-1490833"></a>

## UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1c02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1040 · function

```
UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1c02(uint32 RootObjectIndex)
```

Лямбда AST · строки 1040–1060

```
1039 Захват лямбды — [&]
1041 Если ( UObject* RepObj = NetRefHandleManager->GetReplicatedObjectInstance(RootObjectIndex) )
1043   Объявляет — UClass* RepObjClass = RepObj->GetClass();
1045   Объявляет — FCullDistanceInfo& Info = ClassCullDistanceMap.FindOrAdd(RepObjClass);
1046   Записывает в Info.Class значение RepObjClass
1047   Операция — Info.NumTotal++
1049   Если (WorldLocations.HasCullDistanceOverride(RootObjectIndex))
1051     Операция — Info.NumOverrides++
1055   Объявляет — float RootObjectCullDistance = WorldLocations.GetCullDistance(RootObjectIndex);
1057   Объявляет — uint32& NumUsingCullDistance = Info.UniqueCullDistances.FindOrAdd(RootObjectCullDistance, 0);
1058   Операция — ++NumUsingCullDistance
```

<a id="sym-1490834"></a>

## UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1d02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1069 · function

```
UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1d02(const FCullDistanceInfo& lhs, const FCullDistanceInfo& rhs)
```

Лямбда AST · строки 1069–1073

```
1068 Захват лямбды — []
1070 Объявляет — const float LHSSortingCullDistance = lhs.FindMostUsedCullDistance();
1071 Объявляет — const float RHSSortingCullDistance = rhs.FindMostUsedCullDistance();
1072 Возвращает LHSSortingCullDistance >= RHSSortingCullDistance
```

<a id="sym-1490835"></a>

## UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1e02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1078 · function

```
UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1e02(const UClass& lhs, const UClass& rhs)
```

Лямбда AST · строки 1078–1080

```
1077 Захват лямбды — []
1079 Возвращает lhs.GetName() < rhs.GetName()
```

<a id="sym-1490836"></a>

## UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1f02

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1094 · function

```
UObjectReplicationBridge::PrintNetCullDistances::__anon553aa42d1f02(const float& lhs, const float& rhs)
```

Лямбда AST · строки 1094–1094

```
1094 Захват лямбды — []
1094 Возвращает lhs >= rhs
```

<a id="sym-1490837"></a>

## __anon553aa42d2002

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1115 · function

```
__anon553aa42d2002(const TArray< FString >& Args)
```

Лямбда AST · строки 1115–1134

```
1114 Захват лямбды — []
1116 Объявляет — using namespace UE::Net::Private;
1117 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
1119 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
1120 Если (!RepSystem)
1122   Вызывает UE_LOGF(LogIris, Error, "Could not find ReplicationSystem.")
1123   Завершает вызов без значения
1126 Объявляет — UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge();
1127 Если (!ObjectBridge)
1129   Вызывает UE_LOGF(LogIris, Error, "Could not find ObjectReplicationBridge.")
1130   Завершает вызов без значения
1133 Вызывает ObjectBridge->PrintPushBasedStatuses()
```

<a id="sym-1490838"></a>

## UObjectReplicationBridge::PrintPushBasedStatuses

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1136 · function

```
void UObjectReplicationBridge::PrintPushBasedStatuses() const
```

AST · строки 1136–1217

```
1138 Объявляет — using namespace UE::Net;
1139 Объявляет — using namespace UE::Net::Private;
1141 Объявляет — FReplicationProtocolManager* ProtocolManager = GetReplicationProtocolManager();
1142 Если (!ProtocolManager)
1144   Вызывает UE_LOGF(LogIris, Error, "Could not find ReplicationProtocolManager.")
1145   Завершает вызов без значения
1148 Операция — struct FPushBasedInfo { const UClass* Class = nullptr; int32 RefCount = 0; bool bIsFullyPushBased = false; }
1155 Объявляет — TArray<FPushBasedInfo> PushBasedInfos;
1156 Вызывает ProtocolManager->ForEachProtocol([&](const FReplicationProtocol* Protocol, const FObjectKey TemplateKey) { UObject* Template = TemplateKey.ResolveObjectPtr(); if (!Template) { return; } for (const FReplicationStateDescriptor* StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors, Protocol->ReplicationStateCount)) { if (!EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness)) { PushBasedInfos.Add({ Template->GetClass(), Protocol->GetRefCount(), false}); return; } } PushBasedInfos.Add({ Template->GetClass(), Protocol->GetRefCount(), true}); })
1177 Вызывает Algo::Sort(PushBasedInfos, [](const FPushBasedInfo& A, const FPushBasedInfo& B) { if (A.bIsFullyPushBased != B.bIsFullyPushBased) { return B.bIsFullyPushBased; } else if (A.RefCount != B.RefCount) { return A.RefCount > B.RefCount; } return A.Class->GetName() < B.Class->GetName(); })
1190 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing Push-Based Statuses ################")
1191 Вызывает UE_LOGF(LogIris, Display, "")
1193 Перебор — for (const FPushBasedInfo& Info : PushBasedInfos)
1195   Вызывает UE_LOGF(LogIris, Display, "%ls (RefCount: %d) (PushBased: %d)", ToCStr(Info.Class->GetName()), Info.RefCount, (int32)Info.bIsFullyPushBased)
1196   Если (!Info.bIsFullyPushBased)
1198     Вызывает UE_LOGF(LogIris, Display, "\tPrinting properties that aren't push-based:")
1200     Объявляет — TArray<FLifetimeProperty> LifetimeProps;
1201     Вызывает LifetimeProps.Reserve(Info.Class->ClassReps.Num())
1202     Вызывает Info.Class->GetDefaultObject()->GetLifetimeReplicatedProps(LifetimeProps)
1203     Перебор — for (const FLifetimeProperty& LifetimeProp : LifetimeProps)
1205       Если (!LifetimeProp.bIsPushBased && LifetimeProp.Condition != COND_Never)
1207         Объявляет — const FRepRecord& RepRecord = Info.Class->ClassReps[LifetimeProp.RepIndex];
1208         Объявляет — const FProperty* Prop = RepRecord.Property;
1209         Вызывает UE_LOGF(LogIris, Display, "\t\t%ls", ToCStr(Prop->GetPathName()))
1215 Вызывает UE_LOGF(LogIris, Display, "")
1216 Вызывает UE_LOGF(LogIris, Display, "################ Stop Printing Push-Based Statuses ################")
```

<a id="sym-1490839"></a>

## UObjectReplicationBridge::PrintPushBasedStatuses::__anon553aa42d2102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1157 · function

```
UObjectReplicationBridge::PrintPushBasedStatuses::__anon553aa42d2102(const FReplicationProtocol* Protocol, const FObjectKey TemplateKey)
```

Лямбда AST · строки 1157–1174

```
1156 Захват лямбды — [&]
1158 Объявляет — UObject* Template = TemplateKey.ResolveObjectPtr();
1159 Если (!Template)
1161   Завершает вызов без значения
1164 Перебор — for (const FReplicationStateDescriptor* StateDescriptor : MakeArrayView(Protocol->ReplicationStateDescriptors, Protocol->ReplicationStateCount))
1166   Если (!EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasPushBasedDirtiness))
1168     Вызывает PushBasedInfos.Add({ Template->GetClass(), Protocol->GetRefCount(), false})
1169     Завершает вызов без значения
1173 Вызывает PushBasedInfos.Add({ Template->GetClass(), Protocol->GetRefCount(), true})
```

<a id="sym-1490840"></a>

## UObjectReplicationBridge::PrintPushBasedStatuses::__anon553aa42d2202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1178 · function

```
UObjectReplicationBridge::PrintPushBasedStatuses::__anon553aa42d2202(const FPushBasedInfo& A, const FPushBasedInfo& B)
```

Лямбда AST · строки 1178–1188

```
1177 Захват лямбды — []
1179 Если (A.bIsFullyPushBased != B.bIsFullyPushBased)
1181   Возвращает B.bIsFullyPushBased
1183 Иначе
1183   Если (A.RefCount != B.RefCount)
1185     Возвращает A.RefCount > B.RefCount
1187 Возвращает A.Class->GetName() < B.Class->GetName()
```

<a id="sym-1490841"></a>

## __anon553aa42d2302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1233 · function

```
__anon553aa42d2302(const TArray< FString >& Args)
```

Лямбда AST · строки 1233–1257

```
1232 Захват лямбды — []
1234 Объявляет — using namespace UE::Net;
1235 Объявляет — using namespace UE::Net::Private;
1236 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
1238 Объявляет — UReplicationSystem* RepSystem = FindReplicationSystemFromArg(Args);
1239 Если (!RepSystem)
1241   Вызывает UE_LOGF(LogIris, Error, "Could not find ReplicationSystem.")
1242   Завершает вызов без значения
1245 Объявляет — UObjectReplicationBridge* ObjectBridge = RepSystem->GetReplicationBridge();
1246 Если (!ObjectBridge)
1248   Вызывает UE_LOGF(LogIris, Error, "Could not find ObjectReplicationBridge.")
1249   Завершает вызов без значения
1252 Объявляет — const TArray<FNetRefHandle> NetHandles = FindNetRefHandlesFromArg(RepSystem, Args);
1254 Объявляет — UObjectReplicationBridge::EPrintDebugInfoTraits PrintTraits = UObjectReplicationBridge::EPrintDebugInfoTraits::Default;
1255 Вызывает ObjectBridge->PrintDebugInfoForNetRefHandlesAndConnections(NetHandles, Args, PrintTraits)
```

<a id="sym-1490842"></a>

## UObjectReplicationBridge::PrintDebugInfoForNetRefHandlesAndConnections

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1259 · function

```
void UObjectReplicationBridge::PrintDebugInfoForNetRefHandlesAndConnections(const TArray<FNetRefHandle> & NetHandles,const TArray<FString> & Args,EPrintDebugInfoTraits PrintTraits)
```

AST · строки 1259–1297

```
1261 Объявляет — using namespace UE::Net;
1262 Объявляет — using namespace UE::Net::Private;
1263 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
1265 Объявляет — FReplicationConnections& Connections = GetReplicationSystem()->GetReplicationSystemInternal()->GetConnections();
1266 Объявляет — const FNetBitArray& ValidConnections = Connections.GetValidConnections();
1269 Объявляет — FNetBitArray ConnectionsToPrint(ValidConnections);
1273 Объявляет — const TArray<uint32> RequestedConnectionList = FindConnectionsFromArgs(Args);
1274 Если (!RequestedConnectionList.IsEmpty())
1276   Вызывает ConnectionsToPrint.ClearAllBits()
1278   Перебор — for (uint32 ConnectionId : RequestedConnectionList)
1280     Вызывает ConnectionsToPrint.SetBitValue(ConnectionId, ValidConnections.GetBit(ConnectionId))
1285 Объявляет — EPrintDebugInfoTraits DebugPrintTraits = (EPrintDebugInfoTraits)PrintTraits;
1287 Вызывает ConnectionsToPrint.ForAllSetBits([&](uint32 ConnectionId) { for (const FNetRefHandle& NetHandle : NetHandles) { PrintDebugInfoForNetRefHandle(NetHandle, ConnectionId, DebugPrintTraits); } // Do not print the object state for the other connections since there is only one global state for all EnumAddFlags(DebugPrintTraits, EPrintDebugInfoTraits::NoProtocolState); })
```

<a id="sym-1490843"></a>

## UObjectReplicationBridge::PrintDebugInfoForNetRefHandlesAndConnections::__anon553aa42d2402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1288 · function

```
UObjectReplicationBridge::PrintDebugInfoForNetRefHandlesAndConnections::__anon553aa42d2402(uint32 ConnectionId)
```

Лямбда AST · строки 1288–1296

```
1287 Захват лямбды — [&]
1289 Перебор — for (const FNetRefHandle& NetHandle : NetHandles)
1291   Вызывает PrintDebugInfoForNetRefHandle(NetHandle, ConnectionId, DebugPrintTraits)
1295 Вызывает EnumAddFlags(DebugPrintTraits, EPrintDebugInfoTraits::NoProtocolState)
```

<a id="sym-1490844"></a>

## UObjectReplicationBridge::PrintDebugInfoForNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/ObjectReplicationBridgeDebugging.cpp, строка 1300 · function

```
void UObjectReplicationBridge::PrintDebugInfoForNetRefHandle(const FNetRefHandle NetRefHandle,uint32 ConnectionId,EPrintDebugInfoTraits PrintTraits) const
```

AST с фрагментами · строки 1300–1455

```
1302 Объявляет — using namespace UE::Net::Private;
1303 Объявляет — using namespace UE::Net;
1304 Объявляет — using namespace UE::Net::Private::ObjectBridgeDebugging;
1306 Объявляет — FReplicationSystemInternal* ReplicationSystemInternal = GetReplicationSystem()->GetReplicationSystemInternal();
1308 Объявляет — const FWorldLocations& WorldLocations = ReplicationSystemInternal->GetWorldLocations();
1309 Объявляет — const FReplicationConnections& Connections = ReplicationSystemInternal->GetConnections();
1310 Объявляет — const FReplicationPrioritization& Prioritization = ReplicationSystemInternal->GetPrioritization();
1311 Объявляет — const FDeltaCompressionBaselineManager& DeltaManager = ReplicationSystemInternal->GetDeltaCompressionBaselineManager();
1312 Объявляет — const FReplicationFiltering& Filtering = ReplicationSystemInternal->GetFiltering();
1314 Объявляет — const FInternalNetRefIndex ObjectIndex = NetRefHandleManager->GetInternalIndex(NetRefHandle);
1316 Вызывает UE_LOGF(LogIris, Display, "################ Start Printing debug info for: %ls ################", *NetRefHandleManager->PrintObjectFromNetRefHandle(NetRefHandle))
1317 Вызывает UE_LOGF(LogIris, Display, "")
1319 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1320   Если (!EnumHasAnyFlags(PrintTraits, EPrintDebugInfoTraits::NoProtocolState))
1322     Объявляет — TStringBuilder<4096> StringBuilder;
1323     Вызывает IrisDebugHelper::NetObjectStateToString(StringBuilder, NetRefHandle)
1326     Вызывает UE_LOGF(LogIris, Display, "\tNetObjectState: %ls", *StringBuilder)
1330 Вызывает UE_LOGF(LogIris, Display, "")
1331 Вызывает UE_LOGF(LogIris, Display, "For Connection: %ls", *PrintConnectionInfo(ConnectionId))
1332 Вызывает UE_LOGF(LogIris, Display, "")
1334 Если (GetReplicationSystem()->IsServer())
1337   Если (const FReplicationConnection* Connection = Connections.GetConnection(ConnectionId))
1339     Если (Filtering.GetRelevantObjectsInScope(ConnectionId).IsBitSet(ObjectIndex))
1341       Вызывает UE_LOGF(LogIris, Display, "\tRelevant to connection: %d", ConnectionId)
1343     Иначе
1345       Вызывает UE_LOGF(LogIris, Display, "\tNot relevant to connection: %d", ConnectionId)
1348     Если (const FReplicationWriter* ReplicationWriter = Connection->ReplicationWriter)
1351       Вызывает UE_LOGF(LogIris, Display, "\tReplicationWriter: %ls", *ReplicationWriter->PrintObjectInfo(ObjectIndex))
1353     Иначе
1355       Вызывает UE_LOGF(LogIris, Display, "\tReplicationWriter: not found ?")
1359     Вызывает UE_LOGF(LogIris, Display, "\tPrioritizer: Priority: %f", Prioritization.GetObjectPriorityForConnection(ConnectionId, ObjectIndex))
1362     Если (DeltaManager.GetDeltaCompressionStatus(ObjectIndex) == ENetObjectDeltaCompressionStatus::Allow)
1364       Вызывает UE_LOGF(LogIris, Display, "\tDeltaCompression: %ls", *DeltaManager.PrintDeltaCompressionStatus(ConnectionId, ObjectIndex))
1366     Иначе
1368       Вызывает UE_LOGF(LogIris, Display, "\tDeltaCompression: not enabled")
1371   Иначе
1373     Вызывает UE_LOGF(LogIris, Display, "\tNo valid connection with id: %u", ConnectionId)
1377   Если (const TOptional<FWorldLocations::FWorldInfo> WorldInfo = WorldLocations.GetWorldInfo(ObjectIndex))
1379     Вызывает UE_LOGF(LogIris, Display, "\tWorldLocation: %ls | CullDistance: %f", *WorldInfo->WorldLocation.ToCompactString(), WorldInfo->CullDistance)
1381   Иначе
1383     Вызывает UE_LOGF(LogIris, Display, "\tWorldLocation: None")
1387   Вызывает UE_LOGF(LogIris, Display, "\tFilterInfo: %ls", *Filtering.PrintFilterObjectInfo(ObjectIndex, ConnectionId))
1391   Объявляет — const TArrayView<const FDependentObjectInfo> DependentInfos = NetRefHandleManager->GetDependentObjectInfos(ObjectIndex);
1393   Вызывает UE_CLOGF(!DependentInfos.IsEmpty(), LogIris, Display, "\tChildDependents: %d childs", DependentInfos.Num())
1394   Цикл — for (int32 i=0; i < DependentInfos.Num(); ++i)
1396     Вызывает UE_LOGF(LogIris, Display, "\t\t[%i] %ls (%ls)", i, *NetRefHandleManager->PrintObjectFromIndex(DependentInfos[i].NetRefIndex), LexToString(DependentInfos[i].SchedulingHint))
1403   Объявляет — const TArrayView<const FInternalNetRefIndex> ParentDependents = NetRefHandleManager->GetDependentObjectParents(ObjectIndex);
1404   Вызывает UE_CLOGF(!ParentDependents.IsEmpty(), LogIris, Display, "\tParentDependents: %d parents", ParentDependents.Num())
1405   Цикл — for (int32 i = 0; i < ParentDependents.Num(); ++i)
1407     Вызывает UE_LOGF(LogIris, Display, "\t\t[%i] %ls", i, *NetRefHandleManager->PrintObjectFromIndex(ParentDependents[i]))
1413   Объявляет — TConstArrayView<const FInternalNetRefIndex> CreationDependencies = NetRefHandleManager->GetCreationDependencies(ObjectIndex);
1414   Вызывает UE_CLOGF(!CreationDependencies.IsEmpty(), LogIris, Display, "\tCreationDependencies: %d parents", CreationDependencies.Num())
1415   Цикл — for (int32 i=0; i < CreationDependencies.Num(); i++)
1417     Вызывает UE_LOGF(LogIris, Display, "\t\t[%i] %ls", i, *NetRefHandleManager->PrintObjectFromIndex(CreationDependencies[i]))
1421 Иначе
1423   Если (const FReplicationConnection* Connection = Connections.GetConnection(ConnectionId))
1425     Если (const FReplicationReader* ReplicationReader = Connection->ReplicationReader)
1427       Вызывает UE_LOGF(LogIris, Display, "\tReplicationReader: %ls", *ReplicationReader->PrintObjectInfo(ObjectIndex, NetRefHandle))
1429     Иначе
1431       Вызывает UE_LOGF(LogIris, Display, "\tReplicationReader not found ?")
1434   Иначе
1436     Вызывает UE_LOGF(LogIris, Display, "\tNo valid connection with id: %u", ConnectionId)
1440 Вызывает UE_LOGF(LogIris, Display, "")
1441 Вызывает UE_LOGF(LogIris, Display, "################ Stopped Printing debug info for: %ls ################", *NetRefHandleManager->PrintObjectFromNetRefHandle(NetRefHandle))
1444 Если (GetReplicationSystem()->IsServer() && EnumHasAnyFlags(PrintTraits, EPrintDebugInfoTraits::WithDependents))
1446   Объявляет — const TArrayView<const FDependentObjectInfo> ChildDependents = NetRefHandleManager->GetDependentObjectInfos(ObjectIndex);
1447   Перебор — for (const FDependentObjectInfo& DependentInfo : ChildDependents)
1449     Вызывает UE_LOGF(LogIris, Display, "")
1450     Вызывает UE_LOGF(LogIris, Display, "################ Start printing dependent %ls of parent %ls ################", *NetRefHandleManager->PrintObjectFromIndex(DependentInfo.NetRefIndex), *NetRefHandleManager->PrintObjectFromIndex(ObjectIndex))
1451     Вызывает UE_LOGF(LogIris, Display, "")
1452     Вызывает PrintDebugInfoForNetRefHandle(NetRefHandleManager->GetNetRefHandleFromInternalIndex(DependentInfo.NetRefIndex), ConnectionId, PrintTraits)
```

<a id="sym-1490845"></a>

## UE::Net::Private::FQueuedDataChunk::FQueuedDataChunk

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 24 · function

```
UE::Net::Private::FQueuedDataChunk::FQueuedDataChunk()
```

AST · строки 24–30

```
25 Инициализирует — : StorageOffset(0U) , NumBits(0U) , bHasBatchOwnerData(0U) , bIsEndReplicationChunk(0U)
29 Пустое тело функции.
```

<a id="sym-1490846"></a>

## UE::Net::Private::FPendingBatchHolder::Contains

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 77 · function

```
bool UE::Net::Private::FPendingBatchHolder::Contains(FNetRefHandle NetRefHandle) const
```

Возвращает результат PendingBatches.Contains с аргументами NetRefHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает PendingBatches.Contains(NetRefHandle)
```

<a id="sym-1490847"></a>

## UE::Net::Private::FPendingBatchHolder::Find

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 82 · function

```
FPendingBatchData * UE::Net::Private::FPendingBatchHolder::Find(FNetRefHandle NetRefHandle)
```

AST · строки 82–86

```
84 Объявляет — FPendingBatchDataPtr* Ptr = PendingBatches.Find(NetRefHandle);
85 Возвращает Ptr ? Ptr->Get() : nullptr
```

<a id="sym-1490848"></a>

## UE::Net::Private::FPendingBatchHolder::Find

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 88 · function

```
const FPendingBatchData * UE::Net::Private::FPendingBatchHolder::Find(FNetRefHandle NetRefHandle) const
```

AST · строки 88–92

```
90 Объявляет — const FPendingBatchDataPtr* Ptr = PendingBatches.Find(NetRefHandle);
91 Возвращает Ptr ? Ptr->Get() : nullptr
```

<a id="sym-1490849"></a>

## UE::Net::Private::FPendingBatchHolder::FindOrCreate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 94 · function

```
FPendingBatchData * UE::Net::Private::FPendingBatchHolder::FindOrCreate(FNetRefHandle NetRefHandle)
```

AST · строки 94–98

```
96 Объявляет — FPendingBatchDataPtr* Ptr = PendingBatches.Find(NetRefHandle);
97 Возвращает Ptr ? Ptr->Get() : CreatePendingBatch(NetRefHandle)
```

<a id="sym-1490850"></a>

## UE::Net::Private::FPendingBatchHolder::Remove

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 100 · function

```
void UE::Net::Private::FPendingBatchHolder::Remove(FNetRefHandle NetRefHandle)
```

Передаёт управление PendingBatches.Remove с аргументами NetRefHandle. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает PendingBatches.Remove(NetRefHandle)
```

<a id="sym-1490851"></a>

## UE::Net::Private::FPendingBatchHolder::IsEmpty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 105 · function

```
bool UE::Net::Private::FPendingBatchHolder::IsEmpty() const
```

Возвращает результат PendingBatches.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает PendingBatches.IsEmpty()
```

<a id="sym-1490852"></a>

## UE::Net::Private::FPendingBatchHolder::Num

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 110 · function

```
int32 UE::Net::Private::FPendingBatchHolder::Num() const
```

Возвращает результат PendingBatches.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает PendingBatches.Num()
```

<a id="sym-1490853"></a>

## UE::Net::Private::FPendingBatchHolder::CreateConstIterator

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 115 · function

```
auto UE::Net::Private::FPendingBatchHolder::CreateConstIterator() const
```

Возвращает результат PendingBatches.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает PendingBatches.CreateConstIterator()
```

<a id="sym-1490854"></a>

## UE::Net::Private::FPendingBatchHolder::Empty

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 120 · function

```
void UE::Net::Private::FPendingBatchHolder::Empty()
```

Передаёт управление PendingBatches.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает PendingBatches.Empty()
```

<a id="sym-1490855"></a>

## UE::Net::Private::FPendingBatchHolder::CreatePendingBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/PendingBatchData.h, строка 127 · prototype

```
FPendingBatchData * UE::Net::Private::FPendingBatchHolder::CreatePendingBatch(FNetRefHandle Owner)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491343)

<a id="sym-1490856"></a>

## UE::Net::Private::FReplicationPollTaskData::FReplicationPollTaskData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 73 · function

```
UE::Net::Private::FReplicationPollTaskData::FReplicationPollTaskData(const FNetBitArrayView & ObjectsConsideredForPollingIn)
```

AST · строки 73–75

```
74 Инициализирует — : ObjectsConsideredForPolling(ObjectsConsideredForPollingIn)
75 Пустое тело функции.
```

<a id="sym-1490857"></a>

## UE::Net::Private::FReplicationPollTask::FReplicationPollTask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 88 · function

```
UE::Net::Private::FReplicationPollTask::FReplicationPollTask(FObjectPoller * InPoller,FReplicationPollTaskData & InPollTaskData,FReplicationSystemInternal * InReplicationSystemInternal)
```

AST · строки 88–97

```
93 Инициализирует — : Poller(InPoller) , PollTaskData(InPollTaskData) , ReplicationSystemInternal(InReplicationSystemInternal)
96 Пустое тело функции.
```

<a id="sym-1490858"></a>

## UE::Net::Private::FReplicationPollTask::DoTask

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 99 · function

```
void UE::Net::Private::FReplicationPollTask::DoTask() const
```

AST · строки 99–149

```
101 Вызывает check(ReplicationSystemInternal->IsInParallelPhase())
103 Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, ReplicationPollAndCopyTask)
105 Вызывает IRIS_PROFILER_SCOPE_CONDITIONAL(PollAndCopyPushBased, PollTaskData.bUsePushModel)
106 Вызывает IRIS_PROFILER_SCOPE_CONDITIONAL(ForcePollAndCopy, !PollTaskData.bUsePushModel)
108 Объявляет — FNetStatsContext* ChildNetStatsContext = PollTaskData.NetTypeStats->AcquireChildNetStatsContext();
111 Объявляет — auto PushModelPoll = [this, ChildNetStatsContext](uint32 ObjectIndex) { Poller->PushModelPollObject(ObjectIndex, ChildNetStatsContext, PollTaskData.PollStats); };
115 Объявляет — auto ForcePoll = [this, ChildNetStatsContext](uint32 ObjectIndex) { Poller->ForcePollObject(ObjectIndex, ChildNetStatsContext, PollTaskData.PollStats); };
121 Объявляет — TFunctionRef<void(uint32 ObjectIndex)> PushModelPollFunc = PushModelPoll;
122 Объявляет — TFunctionRef<void(uint32 ObjectIndex)> ForcePollFunc = ForcePoll;
123 Объявляет — TFunctionRef<void(uint32 ObjectIndex)> PollingLambdaFunc = PollTaskData.bUsePushModel ? PushModelPollFunc : ForcePollFunc;
129 Объявляет — uint32 CurrentBit = PollTaskData.CurrentTaskIndex * PollTaskData.BitsPerChunk;
131 Цикл с условием — while (CurrentBit < PollTaskData.ObjectsConsideredForPolling.GetNumBits())
133   Объявляет — const uint32 ObjectIndexRangeStart = CurrentBit;
134   Объявляет — uint32 ObjectIndexRangeEnd = CurrentBit + PollTaskData.BitsPerChunk - 1;
136   Если (ObjectIndexRangeEnd >= PollTaskData.ObjectsConsideredForPolling.GetNumBits())
138     Записывает в ObjectIndexRangeEnd значение PollTaskData.ObjectsConsideredForPolling.GetNumBits()
142   Вызывает PollTaskData.ObjectsConsideredForPolling.ForAllSetBitsInRange(ObjectIndexRangeStart, ObjectIndexRangeEnd, PollingLambdaFunc)
145   Обновляет CurrentBit операцией += с PollTaskData.ChunkStride
148 Вызывает PollTaskData.NetTypeStats->ReleaseChildNetStatsContext(ChildNetStatsContext)
```

<a id="sym-1490859"></a>

## UE::Net::Private::FReplicationPollTask::DoTask::__anon78f5950c0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 112 · function

```
UE::Net::Private::FReplicationPollTask::DoTask::__anon78f5950c0102(uint32 ObjectIndex)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [this, ChildNetStatsContext]
113 Вызывает Poller->PushModelPollObject(ObjectIndex, ChildNetStatsContext, PollTaskData.PollStats)
```

<a id="sym-1490860"></a>

## UE::Net::Private::FReplicationPollTask::DoTask::__anon78f5950c0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 116 · function

```
UE::Net::Private::FReplicationPollTask::DoTask::__anon78f5950c0202(uint32 ObjectIndex)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [this, ChildNetStatsContext]
117 Вызывает Poller->ForcePollObject(ObjectIndex, ChildNetStatsContext, PollTaskData.PollStats)
```

<a id="sym-1490861"></a>

## UE::Net::Private::FObjectPoller::FObjectPoller

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 152 · function

```
UE::Net::Private::FObjectPoller::FObjectPoller(const FInitParams & InitParams)
```

AST · строки 152–165

```
153 Инициализирует — : ObjectReplicationBridge(InitParams.ObjectReplicationBridge) , ReplicationSystemInternal(InitParams.ReplicationSystemInternal) , LocalNetRefHandleManager(ReplicationSystemInternal->GetNetRefHandleManager()) , NetStatsContext(nullptr) , ReplicatedInstances(LocalNetRefHandleManager.GetReplicatedInstances()) , AccumulatedDirtyObjects(ReplicationSystemInternal->GetDirtyNetObjectTracker().GetAccumulatedDirtyNetObjects()) , DirtyObjectsToQuantize(LocalNetRefHandleManager.GetDirtyObjectsToQuantize())
161 Записывает в GarbageCollectionAffectedObjects значение MakeNetBitArrayView(ObjectReplicationBridge->GarbageCollectionAffectedObjects)
164 Записывает в bUsePerPropertyDirtyTracking значение FGlobalDirtyNetObjectTracker::IsUsingPerPropertyDirtyTracking()
```

<a id="sym-1490862"></a>

## UE::Net::Private::FObjectPoller::PollAndCopyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 167 · function

```
void UE::Net::Private::FObjectPoller::PollAndCopyObjects(const FNetBitArrayView & InObjectsConsideredForPolling)
```

Текст тела в диапазоне Ctags · строки 167–295

```
169 Строка реализации — FDirtyObjectsAccessor DirtyObjectsAccessor(ReplicationSystemInternal->GetDirtyNetObjectTracker());
170 Строка реализации — DirtyObjectsThisFrame = DirtyObjectsAccessor.GetDirtyNetObjects();
172 Строка реализации — NetStatsContext = ReplicationSystemInternal->GetNetTypeStats().GetNetStatsContext();
174 Строка реализации — const bool bIsIrisPushModelEnabled = IsIrisPushModelEnabled();
176 Строка реализации — FNetBitArray TempObjectsToPoll;
179 Строка реализации — const bool bUseFilteredObjectsConsideredForPolling = CVars::bFilterOutNonDirtyPushBasedObjects && bIsIrisPushModelEnabled;
180 Условие в исходнике — if (bUseFilteredObjectsConsideredForPolling)
182 Строка реализации — IRIS_PROFILER_SCOPE(FilterObjectsConsideredForPolling);
184 Строка реализации — using StorageWordType = UE::Net::FNetBitArrayBase::StorageWordType;
186 Строка реализации — TempObjectsToPoll.Init(InObjectsConsideredForPolling.GetNumBits());
188 Строка реализации — const FNetBitArrayView ObjectsWithFullPushBasedDirtiness = LocalNetRefHandleManager.GetObjectsWithFullPushBasedDirtiness();
190 Строка реализации — const StorageWordType* ObjectsConsideredForPollingData = InObjectsConsideredForPolling.GetData();
191 Строка реализации — const StorageWordType* ObjectsWithFullPushBasedDirtinessData = ObjectsWithFullPushBasedDirtiness.GetData();
192 Строка реализации — const StorageWordType* DirtyObjectsThisFrameData = DirtyObjectsThisFrame.GetData();
193 Строка реализации — const StorageWordType* AccumulatedDirtyObjectsData = AccumulatedDirtyObjects.GetData();
194 Строка реализации — const StorageWordType* GarbageCollectionAffectedObjectsData = GarbageCollectionAffectedObjects.GetData();
195 Строка реализации — StorageWordType* TempObjectsToPollData = TempObjectsToPoll.GetData();
199 Цикл — for (uint32 WordIt = 0U; WordIt < InObjectsConsideredForPolling.GetNumWords(); ++WordIt)
201 Строка реализации — const FNetBitArrayBase::StorageWordType SkippableObjects = ObjectsWithFullPushBasedDirtinessData[WordIt] & ~(DirtyObjectsThisFrameData[WordIt] | AccumulatedDirtyObjectsData[WordIt] | GarbageCollectionAffectedObjectsData[WordIt]);
202 Строка реализации — TempObjectsToPollData[WordIt] = ObjectsConsideredForPollingData[WordIt] & ~SkippableObjects;
207 Строка реализации — const FNetBitArrayView ObjectsConsideredForPolling = bUseFilteredObjectsConsideredForPolling ? UE::Net::MakeNetBitArrayView(TempObjectsToPoll, FNetBitArrayBase::NoResetNoValidate) : InObjectsConsideredForPolling;
213 Строка реализации — const uint32 NumPollingTasks = CVars::GNumPollingTasks;
214 Строка реализации — const uint32 BitsPerChunk = CVars::GNumWordsPerChunk * FNetBitArray::WordBitCount;
215 Строка реализации — const bool bEachTaskHasAChunkOfWork = (BitsPerChunk * NumPollingTasks) < ObjectsConsideredForPolling.GetNumBits();
217 Условие в исходнике — if (ReplicationSystemInternal->AreParallelTasksAllowed() && bEachTaskHasAChunkOfWork && NumPollingTasks > 0)
219 Строка реализации — ReplicationSystemInternal->StartParallelPhase();
221 Строка реализации — TArray<UE::Tasks::TTask<void>> TasksToComplete;
222 Строка реализации — TArray<FReplicationPollTaskData> TaskData;
223 Строка реализации — TaskData.Init(FReplicationPollTaskData(ObjectsConsideredForPolling), NumPollingTasks);
225 Цикл — for (uint32 CurrentTaskIndex = 0; CurrentTaskIndex < NumPollingTasks; CurrentTaskIndex++)
227 Строка реализации — IRIS_PROFILER_SCOPE(PrepareAndDispatchTask);
229 Строка реализации — FReplicationPollTaskData& Data = TaskData[CurrentTaskIndex];
230 Строка реализации — Data.bUsePushModel = bIsIrisPushModelEnabled;//If pushmodel is disabled, call ForcePollObject instead
231 Строка реализации — Data.NetTypeStats = &ReplicationSystemInternal->GetNetTypeStats();
232 Строка реализации — Data.CurrentTaskIndex = CurrentTaskIndex;
233 Строка реализации — Data.BitsPerChunk = BitsPerChunk;
234 Строка реализации — Data.ChunkStride = NumPollingTasks * BitsPerChunk;//How many bits should the task skip to get to the next Chunk it owns?
237 Строка реализации — IRIS_PROFILER_SCOPE(UObjectPoller_DispatchTask);
239 Строка реализации — TasksToComplete.Add(UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &Data]()
241 Строка реализации — FReplicationPollTask NewTask = FReplicationPollTask(this, Data, ReplicationSystemInternal);
242 Директива препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
243 Условие в исходнике — if (IsInGameThread())
244 Директива препроцессора — #endif
246 Строка реализации — NewTask.DoTask();
248 Директива препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
249 Альтернативная ветвь — else
252 Строка реализации — Verse::FRunningContext::Create([&NewTask](Verse::FRunningContext Context) { NewTask.DoTask(); });
254 Директива препроцессора — #endif
256 Строка реализации — ));
261 Строка реализации — UE::Tasks::Wait(TasksToComplete);
263 Строка реализации — ReplicationSystemInternal->StopParallelPhase();
266 Цикл — for (const FReplicationPollTaskData& ThisTaskData : TaskData)
268 Строка реализации — PollStats.Accumulate(ThisTaskData.PollStats);
271 Альтернативная ветвь — else
274 Условие в исходнике — if (IsIrisPushModelEnabled())
276 Строка реализации — IRIS_PROFILER_SCOPE(PollAndCopyPushBased);
278 Строка реализации — ObjectsConsideredForPolling.ForAllSetBits([this](FInternalNetRefIndex Objectindex)
280 Строка реализации — PushModelPollObject(Objectindex, NetStatsContext, PollStats);
281 Строка реализации — });
283 Альтернативная ветвь — else
285 Строка реализации — IRIS_PROFILER_SCOPE(ForcePollAndCopy);
287 Строка реализации — ObjectsConsideredForPolling.ForAllSetBits([this](FInternalNetRefIndex Objectindex)
289 Строка реализации — ForcePollObject(Objectindex, NetStatsContext, PollStats);
290 Строка реализации — });
294 Строка реализации — NetStatsContext = nullptr;
```

<a id="sym-1490863"></a>

## UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 240 · function

```
UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0302()
```

Тело лямбды с фрагментами · строки 240–255

```
241 Объявляет — FReplicationPollTask NewTask = FReplicationPollTask(this, Data, ReplicationSystemInternal);
242 Фрагмент с неоднозначным синтаксисом — #if WITH_VERSE_VM || defined(__INTELLISENSE__) if (IsInGameThread()) #endif { NewTask.DoTask(); } #if WITH_VERSE_VM || defined(__INTELLISENSE__) else { // Acquire Verse heap access in case the property data to be copied includes VCell references. Verse::FRunningContext::Create([&NewTask](Verse::FRunningContext Context) { NewTask.DoTask(); }); } #endif
```

<a id="sym-1490864"></a>

## UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0302::__anon78f5950c0402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 252 · function

```
UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0302::__anon78f5950c0402(Verse::FRunningContext Context)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [&NewTask]
252 Вызывает NewTask.DoTask()
```

<a id="sym-1490865"></a>

## UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 279 · function

```
UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0502(FInternalNetRefIndex Objectindex)
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — [this]
280 Вызывает PushModelPollObject(Objectindex, NetStatsContext, PollStats)
```

<a id="sym-1490866"></a>

## UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0602

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 288 · function

```
UE::Net::Private::FObjectPoller::PollAndCopyObjects::__anon78f5950c0602(FInternalNetRefIndex Objectindex)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [this]
289 Вызывает ForcePollObject(Objectindex, NetStatsContext, PollStats)
```

<a id="sym-1490867"></a>

## UE::Net::Private::FObjectPoller::PollAndCopySingleObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 297 · function

```
void UE::Net::Private::FObjectPoller::PollAndCopySingleObject(FInternalNetRefIndex ObjectIndex)
```

AST · строки 297–311

```
299 Объявляет — FDirtyObjectsAccessor DirtyObjectsAccessor(ReplicationSystemInternal->GetDirtyNetObjectTracker());
300 Записывает в DirtyObjectsThisFrame значение DirtyObjectsAccessor.GetDirtyNetObjects()
303 Вызывает check(!ReplicationSystemInternal->IsInParallelPhase())
305 Вызывает IRIS_PROFILER_SCOPE_VERBOSE(ForcePollAndCopy)
306 Вызывает ForcePollObject(ObjectIndex, NetStatsContext, PollStats)
309 Записывает в DirtyObjectsThisFrame значение FNetBitArrayView()
310 Записывает в NetStatsContext значение nullptr
```

<a id="sym-1490868"></a>

## UE::Net::Private::FObjectPoller::ForcePollObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 313 · function

```
void UE::Net::Private::FObjectPoller::ForcePollObject(FInternalNetRefIndex ObjectIndex,FNetStatsContext * InNetStatsContext,FPreUpdateAndPollStats & InPollStats)
```

AST · строки 313–360

```
315 Объявляет — FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(ObjectIndex);
316 Если (UNLIKELY(ObjectData.InstanceProtocol == nullptr))
318   Завершает вызов без значения
322 Записывает в ObjectData.bWantsFullPoll значение 0U
325 Если (EnumHasAnyFlags(ObjectData.InstanceProtocol->InstanceTraits, EReplicationInstanceProtocolTraits::NeedsPoll))
327   Вызывает IRIS_PROFILER_PROTOCOL_NAME_CONDITIONAL(ObjectData.Protocol->DebugName->Name, CVars::bEnableVerbosePollProfiling)
328   Вызывает UE_NET_IRIS_STATS_TIMER(Timer, InNetStatsContext)
329   Вызывает UE_NET_TRACE_POLL_OBJECT_SCOPE(ObjectData.RefHandle, Timer)
331   Объявляет — const bool bIsGCAffectedObject = GarbageCollectionAffectedObjects.GetBit(ObjectIndex);
332   Вызывает GarbageCollectionAffectedObjects.ClearBit(ObjectIndex)
335   Объявляет — EReplicationFragmentPollFlags PollOptions = EReplicationFragmentPollFlags::PollAllState;
336   Обновляет PollOptions операцией |= с CVars::bEnableVerbosePollProfiling ? EReplicationFragmentPollFlags::EnableVerboseProfiling : EReplicationFragmentPollFlags::None
337   Обновляет PollOptions операцией |= с bIsGCAffectedObject ? EReplicationFragmentPollFlags::ForceRefreshCachedObjectReferencesAfterGC : EReplicationFragmentPollFlags::None
339   Объявляет — const bool bWasAlreadyDirty = DirtyObjectsThisFrame.IsBitSet(ObjectIndex);
340   Объявляет — const bool bPollFoundDirty = FReplicationInstanceOperations::PollAndCopyPropertyData(ObjectData.InstanceProtocol, PollOptions);
341   Если (bWasAlreadyDirty || bPollFoundDirty)
343     Вызывает UE_NET_IRIS_STATS_ADD_TIME_AND_COUNT_FOR_OBJECT(Timer, Poll, ObjectIndex)
345     Вызывает DirtyObjectsToQuantize.SetBit(ObjectIndex)
346     Вызывает DirtyObjectsThisFrame.SetBit(ObjectIndex)
348   Иначе
350     Вызывает UE_NET_IRIS_STATS_ADD_TIME_AND_COUNT_FOR_OBJECT_AS_WASTE(Timer, Poll, ObjectIndex)
351     Вызывает UE_NET_TRACE_POLL_OBJECT_IS_WASTE()
353   Операция — ++InPollStats.PolledObjectCount
355 Иначе
357   Вызывает DirtyObjectsToQuantize.SetBit(ObjectIndex)
358   Вызывает DirtyObjectsThisFrame.SetBit(ObjectIndex)
```

<a id="sym-1490869"></a>

## UE::Net::Private::FObjectPoller::PushModelPollObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.cpp, строка 362 · function

```
void UE::Net::Private::FObjectPoller::PushModelPollObject(FInternalNetRefIndex ObjectIndex,FNetStatsContext * InNetStatsContext,FPreUpdateAndPollStats & InPollStats)
```

AST · строки 362–475

```
364 Объявляет — FNetRefHandleManager::FReplicatedObjectData& ObjectData = LocalNetRefHandleManager.GetReplicatedObjectDataNoCheck(ObjectIndex);
365 Объявляет — const FReplicationInstanceProtocol* InstanceProtocol = ObjectData.InstanceProtocol;
366 Если (UNLIKELY(InstanceProtocol == nullptr))
368   Завершает вызов без значения
371 Объявляет — const EReplicationInstanceProtocolTraits InstanceTraits = InstanceProtocol->InstanceTraits;
372 Объявляет — const bool bNeedsPoll = EnumHasAnyFlags(InstanceTraits, EReplicationInstanceProtocolTraits::NeedsPoll);
374 Объявляет — bool bIsDirtyObject = AccumulatedDirtyObjects.GetBit(ObjectIndex) || DirtyObjectsThisFrame.GetBit(ObjectIndex);
376 Если (bIsDirtyObject)
378   Вызывает DirtyObjectsToQuantize.SetBit(ObjectIndex)
379   Вызывает DirtyObjectsThisFrame.SetBit(ObjectIndex)
382 Объявляет — const bool bIsGCAffectedObject = GarbageCollectionAffectedObjects.GetBit(ObjectIndex);
383 Вызывает GarbageCollectionAffectedObjects.ClearBit(ObjectIndex)
386 Если (!bNeedsPoll)
388   Завершает вызов без значения
392 Объявляет — const bool bWantsFullPoll = ObjectData.bWantsFullPoll;
393 Записывает в ObjectData.bWantsFullPoll значение 0U
396 Объявляет — bool bPollFoundDirty = false;
397 Если (EnumHasAnyFlags(InstanceTraits, EReplicationInstanceProtocolTraits::HasFullPushBasedDirtiness))
399   Если (bIsDirtyObject || bWantsFullPoll)
401     Вызывает IRIS_PROFILER_PROTOCOL_NAME_CONDITIONAL(ObjectData.Protocol->DebugName->Name, CVars::bEnableVerbosePollProfiling)
402     Вызывает UE_NET_IRIS_STATS_TIMER(Timer, InNetStatsContext)
403     Вызывает UE_NET_TRACE_POLL_OBJECT_SCOPE(ObjectData.RefHandle, Timer)
406     Объявляет — EReplicationFragmentPollFlags PollOptions = bUsePerPropertyDirtyTracking && !bWantsFullPoll ? EReplicationFragmentPollFlags::PollDirtyState : EReplicationFragmentPollFlags::PollAllState;
407     Обновляет PollOptions операцией |= с CVars::bEnableVerbosePollProfiling ? EReplicationFragmentPollFlags::EnableVerboseProfiling : EReplicationFragmentPollFlags::None
408     Обновляет PollOptions операцией |= с bIsGCAffectedObject ? EReplicationFragmentPollFlags::ForceRefreshCachedObjectReferencesAfterGC : EReplicationFragmentPollFlags::None
409     Записывает в bPollFoundDirty значение FReplicationInstanceOperations::PollAndCopyPropertyData(InstanceProtocol, EReplicationFragmentTraits::None, PollOptions)
410     Операция — ++InPollStats.PolledObjectCount
412     Вызывает UE_NET_IRIS_STATS_ADD_TIME_AND_COUNT_FOR_OBJECT(Timer, Poll, ObjectIndex)
414   Иначе
414     Если (bIsGCAffectedObject)
416       Вызывает IRIS_PROFILER_PROTOCOL_NAME_CONDITIONAL(ObjectData.Protocol->DebugName->Name, CVars::bEnableVerbosePollProfiling)
417       Вызывает UE_NET_IRIS_STATS_TIMER(Timer, InNetStatsContext)
418       Вызывает UE_NET_TRACE_POLL_OBJECT_SCOPE(ObjectData.RefHandle, Timer)
421       Записывает в bPollFoundDirty значение FReplicationInstanceOperations::PollAndCopyObjectReferences(InstanceProtocol, EReplicationFragmentTraits::None)
422       Операция — ++InPollStats.PolledReferencesObjectCount
424       Вызывает UE_NET_IRIS_STATS_ADD_TIME_AND_COUNT_FOR_OBJECT(Timer, Poll, ObjectIndex)
426     Иначе
428       Операция — ++PollStats.SkippedObjectCount
431 Иначе
433   Вызывает IRIS_PROFILER_PROTOCOL_NAME_CONDITIONAL(ObjectData.Protocol->DebugName->Name, CVars::bEnableVerbosePollProfiling)
434   Вызывает UE_NET_IRIS_STATS_TIMER(Timer, InNetStatsContext)
435   Вызывает UE_NET_TRACE_POLL_OBJECT_SCOPE(ObjectData.RefHandle, Timer)
438   Объявляет — const bool bHasPushBasedFragments = EnumHasAnyFlags(InstanceTraits, EReplicationInstanceProtocolTraits::HasPushBasedDirtiness);
439   Объявляет — const bool bHasObjectReferences = EnumHasAnyFlags(InstanceTraits, EReplicationInstanceProtocolTraits::HasObjectReference);
440   Объявляет — const bool bNeedsRefreshOfCachedObjectReferences = ((!(bWantsFullPoll | bIsDirtyObject)) & bIsGCAffectedObject & bHasPushBasedFragments & bHasObjectReferences);
441   Если (bNeedsRefreshOfCachedObjectReferences)
444     Объявляет — const EReplicationFragmentTraits RequiredTraits = EReplicationFragmentTraits::HasFullPushBasedDirtiness;
445     Записывает в bPollFoundDirty значение FReplicationInstanceOperations::PollAndCopyObjectReferences(InstanceProtocol, RequiredTraits)
446     Операция — ++InPollStats.PolledReferencesObjectCount
450   Объявляет — const bool bIsMultiOwnerInstance = EnumHasAnyFlags(InstanceTraits, EReplicationInstanceProtocolTraits::IsMultiObjectInstance);
453   Объявляет — EReplicationFragmentPollFlags PollOptions = bUsePerPropertyDirtyTracking && !bWantsFullPoll && !bIsMultiOwnerInstance ? EReplicationFragmentPollFlags::PollDirtyState : EReplicationFragmentPollFlags::PollAllState;
454   Обновляет PollOptions операцией |= с CVars::bEnableVerbosePollProfiling ? EReplicationFragmentPollFlags::EnableVerboseProfiling : EReplicationFragmentPollFlags::None
455   Обновляет PollOptions операцией |= с bIsGCAffectedObject ? EReplicationFragmentPollFlags::ForceRefreshCachedObjectReferencesAfterGC : EReplicationFragmentPollFlags::None
458   Объявляет — const EReplicationFragmentTraits ExcludeTraits = (bIsDirtyObject || bWantsFullPoll || bIsMultiOwnerInstance) ? EReplicationFragmentTraits::None : EReplicationFragmentTraits::HasFullPushBasedDirtiness;
459   Обновляет bPollFoundDirty операцией |= с FReplicationInstanceOperations::PollAndCopyPropertyData(InstanceProtocol, ExcludeTraits, PollOptions)
460   Операция — ++InPollStats.PolledObjectCount
462   Если (bPollFoundDirty)
464     Вызывает UE_NET_IRIS_STATS_ADD_TIME_AND_COUNT_FOR_OBJECT(Timer, Poll, ObjectIndex)
466     Вызывает DirtyObjectsToQuantize.SetBit(ObjectIndex)
467     Вызывает DirtyObjectsThisFrame.SetBit(ObjectIndex)
469   Иначе
471     Вызывает UE_NET_IRIS_STATS_ADD_TIME_AND_COUNT_FOR_OBJECT_AS_WASTE(Timer, Poll, ObjectIndex)
472     Вызывает UE_NET_TRACE_POLL_OBJECT_IS_WASTE()
```

<a id="sym-1490870"></a>

## UE::Net::Private::FObjectPoller::FPreUpdateAndPollStats::Accumulate

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 43 · function

```
void UE::Net::Private::FObjectPoller::FPreUpdateAndPollStats::Accumulate(const FPreUpdateAndPollStats & StatsToAdd)
```

AST · строки 43–48

```
45 Обновляет PreUpdatedObjectCount операцией += с StatsToAdd.PreUpdatedObjectCount
46 Обновляет PolledObjectCount операцией += с StatsToAdd.PolledObjectCount
47 Обновляет PolledReferencesObjectCount операцией += с StatsToAdd.PolledReferencesObjectCount
```

<a id="sym-1490871"></a>

## UE::Net::Private::FObjectPoller::FObjectPoller

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 59 · prototype

```
UE::Net::Private::FObjectPoller::FObjectPoller(const FInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490861)

<a id="sym-1490872"></a>

## UE::Net::Private::FObjectPoller::GetPollStats

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 61 · function

```
const FPreUpdateAndPollStats & UE::Net::Private::FObjectPoller::GetPollStats() const
```

Границы Ctags · строки 61–61

```
61 Возвращает PollStats
```

<a id="sym-1490873"></a>

## UE::Net::Private::FObjectPoller::PollAndCopyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 64 · prototype

```
void UE::Net::Private::FObjectPoller::PollAndCopyObjects(const FNetBitArrayView & ObjectsConsideredForPolling)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490862)

Комментарий исходника

```
Poll all the objects whose bit index is set in the array and copy any dirty data into ReplicationState buffers
```

<a id="sym-1490874"></a>

## UE::Net::Private::FObjectPoller::PollAndCopySingleObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 67 · prototype

```
void UE::Net::Private::FObjectPoller::PollAndCopySingleObject(FInternalNetRefIndex ObjectIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490867)

Комментарий исходника

```
Poll a single replicated object
```

<a id="sym-1490875"></a>

## UE::Net::Private::FObjectPoller::ForcePollObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 72 · prototype

```
void UE::Net::Private::FObjectPoller::ForcePollObject(FInternalNetRefIndex ObjectIndex,FNetStatsContext * InNetStatsContext,FPreUpdateAndPollStats & InPollStats)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490868)

Комментарий исходника

```
Polls an object in every circumstance
```

<a id="sym-1490876"></a>

## UE::Net::Private::FObjectPoller::PushModelPollObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Polling/ObjectPoller.h, строка 75 · prototype

```
void UE::Net::Private::FObjectPoller::PushModelPollObject(FInternalNetRefIndex ObjectIndex,FNetStatsContext * InNetStatsContext,FPreUpdateAndPollStats & InPollStats)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490869)

Комментарий исходника

```
Polls an object only if it is required or considered dirty
```

<a id="sym-1490877"></a>

## UFieldOfViewNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 11 · function

```
void UFieldOfViewNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

AST · строки 11–17

```
13 Вызывает checkf(Params.Config != nullptr, TEXT("Need config to operate."))
14 Записывает в Config значение TStrongObjectPtr<UFieldOfViewNetObjectPrioritizerConfig>(CastChecked<UFieldOfViewNetObjectPrioritizerConfig>(Params.Config))
16 Вызывает Super::Init(Params)
```

<a id="sym-1490878"></a>

## UFieldOfViewNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 19 · function

```
void UFieldOfViewNetObjectPrioritizer::Deinit()
```

AST · строки 19–24

```
21 Вызывает Super::Deinit()
23 Вызывает Config.Reset()
```

<a id="sym-1490879"></a>

## UFieldOfViewNetObjectPrioritizer::Prioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 26 · function

```
void UFieldOfViewNetObjectPrioritizer::Prioritize(FNetObjectPrioritizationParams & PrioritizationParams)
```

AST · строки 26–51

```
28 Вызывает IRIS_CSV_PROFILER_SCOPE(Iris, UFieldOfViewNetObjectPrioritizer_Prioritize)
30 Объявляет — FMemStack& Mem = FMemStack::Get();
31 Объявляет — FMemMark MemMark(Mem);
34 Объявляет — constexpr uint32 MaxBatchObjectCount = 1024U;
36 Объявляет — uint32 BatchObjectCount = FMath::Min((PrioritizationParams.ObjectCount + 3U) & ~3U, MaxBatchObjectCount);
37 Объявляет — FBatchParams BatchParams;
38 Вызывает SetupBatchParams(BatchParams, PrioritizationParams, BatchObjectCount, Mem)
40 Цикл — for (uint32 ObjectIt = 0U, ObjectEndIt = PrioritizationParams.ObjectCount; ObjectIt < ObjectEndIt; )
42   Объявляет — const uint32 CurrentBatchObjectCount = FMath::Min(ObjectEndIt - ObjectIt, MaxBatchObjectCount);
44   Записывает в BatchParams.ObjectCount значение CurrentBatchObjectCount
45   Вызывает PrepareBatch(BatchParams, PrioritizationParams, ObjectIt)
46   Вызывает PrioritizeBatch(BatchParams)
47   Вызывает FinishBatch(BatchParams, PrioritizationParams, ObjectIt)
49   Обновляет ObjectIt операцией += с CurrentBatchObjectCount
```

<a id="sym-1490880"></a>

## UFieldOfViewNetObjectPrioritizer::PrepareBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 53 · function

```
void UFieldOfViewNetObjectPrioritizer::PrepareBatch(FBatchParams & BatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

AST · строки 53–90

```
55 Вызывает IRIS_PROFILER_SCOPE(UFieldOfViewNetObjectPrioritizer_PrepareBatch)
56 Объявляет — const float* ExternalPriorities = PrioritizationParams.Priorities;
57 Объявляет — const uint32* ObjectIndices = PrioritizationParams.ObjectIndices;
58 Объявляет — const FNetObjectPrioritizationInfo* PrioritizationInfos = PrioritizationParams.PrioritizationInfos;
60 Объявляет — float* LocalPriorities = BatchParams.Priorities;
61 Объявляет — VectorRegister* Positions = BatchParams.Positions;
65 Объявляет — uint32 LocalObjIt = 0;
66 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = ObjIt + BatchParams.ObjectCount; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
68   Объявляет — const uint32 ObjectIndex = ObjectIndices[ObjIt];
69   Записывает в LocalPriorities[LocalObjIt] значение ExternalPriorities[ObjectIndex]
74 Объявляет — uint32 LocalObjIt = 0;
76 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = ObjIt + BatchParams.ObjectCount; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
78   Объявляет — const uint32 ObjectIndex = ObjectIndices[ObjIt];
79   Объявляет — const FObjectLocationInfo& Info = static_cast<const FObjectLocationInfo&>(PrioritizationInfos[ObjectIndex]);
80   Записывает в Positions[LocalObjIt] значение GetLocation(Info)
85 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = (ObjIt + 3U) & ~3U; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
87   Записывает в LocalPriorities[LocalObjIt] значение 0.0f
88   Записывает в Positions[LocalObjIt] значение VectorZero()
```

<a id="sym-1490881"></a>

## UFieldOfViewNetObjectPrioritizer::PrioritizeBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 92 · function

```
void UFieldOfViewNetObjectPrioritizer::PrioritizeBatch(FBatchParams & BatchParams)
```

AST · строки 92–208

```
94 Вызывает IRIS_PROFILER_SCOPE(UFieldOfViewNetObjectPrioritizer_PrioritizeBatch)
96 Объявляет — TArray<VectorRegister, TInlineAllocator<16>> ViewPositions;
97 Объявляет — TArray<VectorRegister, TInlineAllocator<16>> ViewDirs;
98 Перебор — for (const UE::Net::FReplicationView::FView& View : BatchParams.View.Views)
100   Объявляет — const FVector& ViewPos = View.Pos;
101   Объявляет — const FVector& ViewDir = View.Dir;
102   Вызывает ViewPositions.Add(VectorLoadFloat3_W0(&ViewPos))
103   Вызывает ViewDirs.Add(VectorLoadFloat3_W0(&ViewDir))
106 Объявляет — const VectorRegister* Positions = BatchParams.Positions;
107 Объявляет — float* Priorities = BatchParams.Priorities;
108 Объявляет — const int ViewCount = BatchParams.View.Views.Num();
109 Цикл — for (uint32 ObjIt = 0, ObjEndIt = BatchParams.ObjectCount; ObjIt < ObjEndIt; ObjIt += 4)
111   Объявляет — VectorRegister Priorities0123 = VectorMax(VectorLoadAligned(Priorities + ObjIt), BatchParams.PriorityCalculationConstants.OutsidePriority);
113   Цикл — for (int ViewIt = 0, ViewEndIt = ViewCount; ViewIt < ViewEndIt; ++ViewIt)
115     Объявляет — const VectorRegister ViewPos = ViewPositions[ViewIt];
116     Объявляет — const VectorRegister ViewDir = ViewDirs[ViewIt];
117     Объявляет — const VectorRegister ReverseViewDir = VectorNegate(ViewDir);
120     Объявляет — const VectorRegister ObjectDir0 = VectorSubtract(Positions[ObjIt + 0], ViewPos);
121     Объявляет — const VectorRegister ObjectDir1 = VectorSubtract(Positions[ObjIt + 1], ViewPos);
122     Объявляет — const VectorRegister ObjectDir2 = VectorSubtract(Positions[ObjIt + 2], ViewPos);
123     Объявляет — const VectorRegister ObjectDir3 = VectorSubtract(Positions[ObjIt + 3], ViewPos);
126     Объявляет — const VectorRegister DistSqrToViewPos0 = VectorDot4(ObjectDir0, ObjectDir0);
127     Объявляет — const VectorRegister DistSqrToViewPos1 = VectorDot4(ObjectDir1, ObjectDir1);
128     Объявляет — const VectorRegister DistSqrToViewPos2 = VectorDot4(ObjectDir2, ObjectDir2);
129     Объявляет — const VectorRegister DistSqrToViewPos3 = VectorDot4(ObjectDir3, ObjectDir3);
132     Объявляет — const VectorRegister DistSqrToViewPos0101 = VectorSwizzle(VectorCombineHigh(DistSqrToViewPos0, DistSqrToViewPos1), 0, 2, 1, 3);
133     Объявляет — const VectorRegister DistSqrToViewPos2323 = VectorSwizzle(VectorCombineHigh(DistSqrToViewPos2, DistSqrToViewPos3), 0, 2, 1, 3);
134     Объявляет — const VectorRegister DistSqrToViewPos0123 = VectorCombineHigh(DistSqrToViewPos0101, DistSqrToViewPos2323);
135     Объявляет — const VectorRegister DistToViewPos0123 = VectorSqrt(DistSqrToViewPos0123);
138     Объявляет — const VectorRegister ConeDist0 = VectorDot4(ObjectDir0, ViewDir);
139     Объявляет — const VectorRegister ConeDist1 = VectorDot4(ObjectDir1, ViewDir);
140     Объявляет — const VectorRegister ConeDist2 = VectorDot4(ObjectDir2, ViewDir);
141     Объявляет — const VectorRegister ConeDist3 = VectorDot4(ObjectDir3, ViewDir);
146     Объявляет — VectorRegister DistSqrToConeCenterAxis0 = VectorMultiplyAdd(ConeDist0, ReverseViewDir, ObjectDir0);
147     Объявляет — VectorRegister DistSqrToConeCenterAxis1 = VectorMultiplyAdd(ConeDist1, ReverseViewDir, ObjectDir1);
148     Объявляет — VectorRegister DistSqrToConeCenterAxis2 = VectorMultiplyAdd(ConeDist2, ReverseViewDir, ObjectDir2);
149     Объявляет — VectorRegister DistSqrToConeCenterAxis3 = VectorMultiplyAdd(ConeDist3, ReverseViewDir, ObjectDir3);
151     Записывает в DistSqrToConeCenterAxis0 значение VectorDot4(DistSqrToConeCenterAxis0, DistSqrToConeCenterAxis0)
152     Записывает в DistSqrToConeCenterAxis1 значение VectorDot4(DistSqrToConeCenterAxis1, DistSqrToConeCenterAxis1)
153     Записывает в DistSqrToConeCenterAxis2 значение VectorDot4(DistSqrToConeCenterAxis2, DistSqrToConeCenterAxis2)
154     Записывает в DistSqrToConeCenterAxis3 значение VectorDot4(DistSqrToConeCenterAxis3, DistSqrToConeCenterAxis3)
157     Объявляет — const VectorRegister ConeDist0101 = VectorSwizzle(VectorCombineHigh(ConeDist0, ConeDist1), 0, 2, 1, 3);
158     Объявляет — const VectorRegister ConeDist2323 = VectorSwizzle(VectorCombineHigh(ConeDist2, ConeDist3), 0, 2, 1, 3);
159     Объявляет — const VectorRegister ConeDist0123 = VectorCombineHigh(ConeDist0101, ConeDist2323);
162     Объявляет — const VectorRegister DistSqrToConeCenterAxis0101 = VectorSwizzle(VectorCombineHigh(DistSqrToConeCenterAxis0, DistSqrToConeCenterAxis1), 0, 2, 1, 3);
163     Объявляет — const VectorRegister DistSqrToConeCenterAxis2323 = VectorSwizzle(VectorCombineHigh(DistSqrToConeCenterAxis2, DistSqrToConeCenterAxis3), 0, 2, 1, 3);
164     Объявляет — const VectorRegister DistSqrToConeCenterAxis0123 = VectorCombineHigh(DistSqrToConeCenterAxis0101, DistSqrToConeCenterAxis2323);
167     Объявляет — const VectorRegister ConeDistGEZeroMask = VectorCompareGE(ConeDist0123, VectorZeroVectorRegister());
168     Объявляет — const VectorRegister ConeDistLEDistMask = VectorCompareLE(ConeDist0123, BatchParams.PriorityCalculationConstants.ConeLength);
169     Объявляет — const VectorRegister ConeDistInRangeMask = VectorBitwiseAnd(ConeDistGEZeroMask, ConeDistLEDistMask);
172     Объявляет — VectorRegister ConeRadiusAtDistSqr = VectorMultiply(ConeDist0123, BatchParams.PriorityCalculationConstants.ConeRadiusFactor);
173     Записывает в ConeRadiusAtDistSqr значение VectorMultiply(ConeRadiusAtDistSqr, ConeRadiusAtDistSqr)
181     Объявляет — const VectorRegister InsideConeMask = VectorBitwiseAnd(VectorCompareLE(DistSqrToConeCenterAxis0123, ConeRadiusAtDistSqr), ConeDistInRangeMask);
182     Объявляет — const VectorRegister InsideInnerConeMask = VectorCompareLE(ConeDist0123, BatchParams.PriorityCalculationConstants.InnerConeLength);
183     Объявляет — const VectorRegister ConeLengthFactor = VectorMultiply(VectorSubtract(DistToViewPos0123, BatchParams.PriorityCalculationConstants.InnerConeLength), BatchParams.PriorityCalculationConstants.InvConeLengthDiff);
184     Объявляет — VectorRegister ConePriorities0123 = VectorMultiplyAdd(ConeLengthFactor, BatchParams.PriorityCalculationConstants.ConePriorityDiff, BatchParams.PriorityCalculationConstants.InnerConePriority);
185     Записывает в ConePriorities0123 значение VectorSelect(InsideInnerConeMask, BatchParams.PriorityCalculationConstants.InnerConePriority, ConePriorities0123)
186     Записывает в ConePriorities0123 значение VectorBitwiseAnd(ConePriorities0123, InsideConeMask)
189     Объявляет — const VectorRegister InsideLineOfSightMask = VectorBitwiseAnd(VectorCompareLE(DistSqrToConeCenterAxis0123, BatchParams.PriorityCalculationConstants.LineOfSightRadiusSqr), ConeDistInRangeMask);
190     Объявляет — const VectorRegister LoSPriorities0123 = VectorBitwiseAnd(InsideLineOfSightMask, BatchParams.PriorityCalculationConstants.LineOfSightPriority);
193     Объявляет — const VectorRegister InsideOuterSphereMask = VectorCompareLE(DistSqrToViewPos0123, BatchParams.PriorityCalculationConstants.OuterSphereRadiusSqr);
194     Объявляет — const VectorRegister OuterSpherePriorities0123 = VectorBitwiseAnd(InsideOuterSphereMask, BatchParams.PriorityCalculationConstants.OuterSpherePriority);
197     Объявляет — const VectorRegister InsideInnerSphereMask = VectorCompareLE(DistSqrToViewPos0123, BatchParams.PriorityCalculationConstants.InnerSphereRadiusSqr);
198     Объявляет — const VectorRegister InsideSpherePriorities0123 = VectorBitwiseAnd(InsideInnerSphereMask, BatchParams.PriorityCalculationConstants.InnerSpherePriority);
201     Записывает в Priorities0123 значение VectorMax(Priorities0123, VectorMax(ConePriorities0123, LoSPriorities0123))
202     Записывает в Priorities0123 значение VectorMax(Priorities0123, VectorMax(OuterSpherePriorities0123, InsideSpherePriorities0123))
206   Вызывает VectorStoreAligned(Priorities0123, Priorities + ObjIt)
```

<a id="sym-1490882"></a>

## UFieldOfViewNetObjectPrioritizer::FinishBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 210 · function

```
void UFieldOfViewNetObjectPrioritizer::FinishBatch(const FBatchParams & BatchParams,FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

AST · строки 210–225

```
212 Вызывает IRIS_PROFILER_SCOPE(UFieldOfViewNetObjectPrioritizer_FinishBatch)
213 Объявляет — float* ExternalPriorities = PrioritizationParams.Priorities;
214 Объявляет — const uint32* ObjectIndices = PrioritizationParams.ObjectIndices;
216 Объявляет — const float* LocalPriorities = BatchParams.Priorities;
219 Объявляет — uint32 LocalObjIt = 0;
220 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = ObjIt + BatchParams.ObjectCount; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
222   Объявляет — const uint32 ObjectIndex = ObjectIndices[ObjIt];
223   Записывает в ExternalPriorities[ObjectIndex] значение LocalPriorities[LocalObjIt]
```

<a id="sym-1490883"></a>

## UFieldOfViewNetObjectPrioritizer::SetupBatchParams

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 227 · function

```
void UFieldOfViewNetObjectPrioritizer::SetupBatchParams(FBatchParams & OutBatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 MaxBatchObjectCount,FMemStackBase & Mem)
```

AST · строки 227–237

```
229 Записывает в OutBatchParams.View значение PrioritizationParams.View
230 Записывает в OutBatchParams.ConnectionId значение PrioritizationParams.ConnectionId
231 Записывает в OutBatchParams.Positions значение static_cast<VectorRegister*>(Mem.Alloc(MaxBatchObjectCount*sizeof(VectorRegister), alignof(VectorRegister)))
232 Записывает в OutBatchParams.Priorities значение static_cast<float*>(Mem.Alloc(MaxBatchObjectCount*sizeof(float), 16))
234 Вызывает SetupCalculationConstants(OutBatchParams.PriorityCalculationConstants)
236 Вызывает FMemory::Memzero(OutBatchParams.Positions, MaxBatchObjectCount*sizeof(VectorRegister))
```

<a id="sym-1490884"></a>

## UFieldOfViewNetObjectPrioritizer::SetupCalculationConstants

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/FieldOfViewNetObjectPrioritizer.cpp, строка 239 · function

```
void UFieldOfViewNetObjectPrioritizer::SetupCalculationConstants(FPriorityCalculationConstants & OutConstants)
```

AST · строки 239–284

```
242 Объявляет — VectorRegister InnerConeLength = VectorSetFloat1(Config->InnerConeLength);
243 Объявляет — VectorRegister ConeLength = VectorSetFloat1(Config->ConeLength);
244 Объявляет — VectorRegister ConeLengthDiff = VectorSubtract(ConeLength, InnerConeLength);
245 Объявляет — VectorRegister InvConeLengthDiff = VectorReciprocalAccurate(ConeLengthDiff);
246 Объявляет — VectorRegister ConeRadius = VectorSetFloat1(Config->ConeLength*FMath::Tan(0.5f*FMath::DegreesToRadians(Config->ConeFieldOfViewDegrees)));
247 Объявляет — VectorRegister ConeRadiusFactor = VectorDivide(ConeRadius, ConeLength);
248 Объявляет — VectorRegister InnerConePriority = VectorSetFloat1(Config->MaxConePriority);
249 Объявляет — VectorRegister OuterConePriority = VectorSetFloat1(Config->MinConePriority);
250 Объявляет — VectorRegister ConePriorityDiff = VectorSubtract(OuterConePriority, InnerConePriority);
253 Объявляет — VectorRegister InnerSphereRadiusSqr = VectorSetFloat1(FMath::Square(Config->InnerSphereRadius));
254 Объявляет — VectorRegister OuterSphereRadiusSqr = VectorSetFloat1(FMath::Square(Config->OuterSphereRadius));
255 Объявляет — VectorRegister InnerSpherePriority = VectorSetFloat1(Config->InnerSpherePriority);
256 Объявляет — VectorRegister OuterSpherePriority = VectorSetFloat1(Config->OuterSpherePriority);
259 Объявляет — VectorRegister LineOfSightRadiusSqr = VectorSetFloat1(FMath::Square(0.5f*Config->LineOfSightWidth));
260 Объявляет — VectorRegister LineOfSightPriority = VectorSetFloat1(Config->LineOfSightPriority);
263 Объявляет — VectorRegister OutsidePriority = VectorSetFloat1(Config->OutsidePriority);
266 Записывает в OutConstants.InnerConeLength значение InnerConeLength
267 Записывает в OutConstants.ConeLength значение ConeLength
268 Записывает в OutConstants.ConeLengthDiff значение ConeLengthDiff
269 Записывает в OutConstants.InvConeLengthDiff значение InvConeLengthDiff
270 Записывает в OutConstants.ConeRadiusFactor значение ConeRadiusFactor
271 Записывает в OutConstants.InnerConePriority значение InnerConePriority
272 Записывает в OutConstants.OuterConePriority значение OuterConePriority
273 Записывает в OutConstants.ConePriorityDiff значение ConePriorityDiff
275 Записывает в OutConstants.InnerSphereRadiusSqr значение InnerSphereRadiusSqr
276 Записывает в OutConstants.OuterSphereRadiusSqr значение OuterSphereRadiusSqr
277 Записывает в OutConstants.InnerSpherePriority значение InnerSpherePriority
278 Записывает в OutConstants.OuterSpherePriority значение OuterSpherePriority
280 Записывает в OutConstants.LineOfSightRadiusSqr значение LineOfSightRadiusSqr
281 Записывает в OutConstants.LineOfSightPriority значение LineOfSightPriority
283 Записывает в OutConstants.OutsidePriority значение OutsidePriority
```

<a id="sym-1490885"></a>

## ULocationBasedNetObjectPrioritizer::ULocationBasedNetObjectPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 13 · function

```
ULocationBasedNetObjectPrioritizer::ULocationBasedNetObjectPrioritizer()
```

AST · строки 13–16

```
15 Операция — static_assert(sizeof(FObjectLocationInfo) == sizeof(FNetObjectPrioritizationInfo), "Can't add members to FNetObjectPrioritizationInfo.");
```

<a id="sym-1490886"></a>

## ULocationBasedNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 18 · function

```
void ULocationBasedNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

AST · строки 18–22

```
20 Вызывает AssignedLocationIndices.Init(Params.CurrentMaxInternalIndex)
21 Записывает в WorldLocations значение &Params.ReplicationSystem->GetWorldLocations()
```

<a id="sym-1490887"></a>

## ULocationBasedNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 24 · function

```
void ULocationBasedNetObjectPrioritizer::Deinit()
```

Выполняет присваивание WorldLocations из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в WorldLocations значение nullptr
```

<a id="sym-1490888"></a>

## ULocationBasedNetObjectPrioritizer::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 29 · function

```
void ULocationBasedNetObjectPrioritizer::OnMaxInternalNetRefIndexIncreased(UE::Net::FInternalNetRefIndex NewMaxInternalIndex)
```

Передаёт управление AssignedLocationIndices.SetNumBits с аргументами NewMaxInternalIndex. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает AssignedLocationIndices.SetNumBits(NewMaxInternalIndex)
```

<a id="sym-1490889"></a>

## ULocationBasedNetObjectPrioritizer::AddObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 34 · function

```
bool ULocationBasedNetObjectPrioritizer::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerAddObjectParams & Params)
```

AST · строки 34–66

```
37 Объявляет — UE::Net::FRepTagFindInfo TagInfo;
38 Объявляет — bool bHasWorldLocation = false;
39 Если (WorldLocations->HasInfoForObject(ObjectIndex))
41   Записывает в bHasWorldLocation значение true
43   Записывает в TagInfo.StateIndex значение InvalidStateIndex
44   Записывает в TagInfo.ExternalStateOffset значение InvalidStateOffset
46 Иначе
46   Если (!UE::Net::FindRepTag(Params.Protocol, UE::Net::RepTag_WorldLocation, TagInfo))
48     Возвращает false
52 Если (!bHasWorldLocation && ((TagInfo.ExternalStateOffset >= MAX_uint16) || (TagInfo.StateIndex >= MAX_uint16)))
54   Возвращает false
57 Объявляет — FObjectLocationInfo& ObjectInfo = static_cast<FObjectLocationInfo&>(Params.OutInfo);
58 Вызывает ObjectInfo.SetLocationStateOffset(static_cast<uint16>(TagInfo.ExternalStateOffset))
59 Вызывает ObjectInfo.SetLocationStateIndex(static_cast<uint16>(TagInfo.StateIndex))
60 Объявляет — const uint32 LocationIndex = AllocLocation();
61 Вызывает ObjectInfo.SetLocationIndex(LocationIndex)
63 Вызывает UpdateLocation(ObjectIndex, ObjectInfo, Params.InstanceProtocol)
65 Возвращает true
```

<a id="sym-1490890"></a>

## ULocationBasedNetObjectPrioritizer::RemoveObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 68 · function

```
void ULocationBasedNetObjectPrioritizer::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectPrioritizationInfo & Info)
```

AST · строки 68–72

```
70 Объявляет — const FObjectLocationInfo& ObjectInfo = static_cast<const FObjectLocationInfo&>(Info);
71 Вызывает FreeLocation(ObjectInfo.GetLocationIndex())
```

<a id="sym-1490891"></a>

## ULocationBasedNetObjectPrioritizer::UpdateObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 74 · function

```
void ULocationBasedNetObjectPrioritizer::UpdateObjects(FNetObjectPrioritizerUpdateParams & Params)
```

AST · строки 74–84

```
76 Цикл — for (SIZE_T ObjectIt = 0, ObjectEndIt = Params.ObjectCount; ObjectIt != ObjectEndIt; ++ObjectIt)
78   Объявляет — const uint32 ObjectIndex = Params.ObjectIndices[ObjectIt];
80   Объявляет — const FObjectLocationInfo& ObjectInfo = static_cast<const FObjectLocationInfo&>(Params.PrioritizationInfos[ObjectIndex]);
81   Объявляет — const UE::Net::FReplicationInstanceProtocol* InstanceProtocol = Params.InstanceProtocols[ObjectIt];
82   Вызывает UpdateLocation(ObjectIndex, ObjectInfo, InstanceProtocol)
```

<a id="sym-1490892"></a>

## ULocationBasedNetObjectPrioritizer::AllocLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 86 · function

```
uint32 ULocationBasedNetObjectPrioritizer::AllocLocation()
```

AST · строки 86–97

```
88 Объявляет — uint32 Index = AssignedLocationIndices.FindFirstZero();
89 Если (Index >= uint32(Locations.Num()))
91   Объявляет — constexpr int32 NumElementsPerChunk = LocationsChunkSize / sizeof(VectorRegister);
92   Вызывает Locations.Add(NumElementsPerChunk)
95 Вызывает AssignedLocationIndices.SetBit(Index)
96 Возвращает Index
```

<a id="sym-1490893"></a>

## ULocationBasedNetObjectPrioritizer::FreeLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 99 · function

```
void ULocationBasedNetObjectPrioritizer::FreeLocation(uint32 Index)
```

Передаёт управление AssignedLocationIndices.ClearBit с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает AssignedLocationIndices.ClearBit(Index)
```

<a id="sym-1490894"></a>

## ULocationBasedNetObjectPrioritizer::GetLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 104 · function

```
VectorRegister ULocationBasedNetObjectPrioritizer::GetLocation(const FObjectLocationInfo & Info) const
```

AST · строки 104–107

```
106 Возвращает Locations[Info.GetLocationIndex()]
```

<a id="sym-1490895"></a>

## ULocationBasedNetObjectPrioritizer::SetLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 109 · function

```
void ULocationBasedNetObjectPrioritizer::SetLocation(const FObjectLocationInfo & Info,VectorRegister Location)
```

AST · строки 109–112

```
111 Записывает в Locations[Info.GetLocationIndex()] значение Location
```

<a id="sym-1490896"></a>

## ULocationBasedNetObjectPrioritizer::UpdateLocation

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/LocationBasedNetObjectPrioritizer.cpp, строка 114 · function

```
void ULocationBasedNetObjectPrioritizer::UpdateLocation(const UE::Net::FInternalNetRefIndex ObjectIndex,const FObjectLocationInfo & Info,const UE::Net::FReplicationInstanceProtocol * InstanceProtocol)
```

AST · строки 114–128

```
116 Если (Info.IsUsingWorldLocations())
118   Объявляет — const FVector WorldLocation = WorldLocations->GetWorldLocation(ObjectIndex);
119   Вызывает SetLocation(Info, VectorLoadFloat3_W0(&WorldLocation))
121 Иначе
123   Объявляет — TArrayView<const UE::Net::FReplicationInstanceProtocol::FFragmentData> FragmentDatas = MakeArrayView(InstanceProtocol->FragmentData, InstanceProtocol->FragmentCount);
124   Объявляет — const UE::Net::FReplicationInstanceProtocol::FFragmentData& FragmentData = FragmentDatas[Info.GetLocationStateIndex()];
125   Объявляет — const uint8* LocationOffset = FragmentData.ExternalSrcBuffer + Info.GetLocationStateOffset();
126   Вызывает SetLocation(Info, VectorLoadFloat3_W0(reinterpret_cast<const FVector*>(LocationOffset)))
```

<a id="sym-1490897"></a>

## UNetObjectConnectionFilter::SetReplicateToConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 12 · function

```
void UNetObjectConnectionFilter::SetReplicateToConnection(UE::Net::FNetRefHandle RefHandle,uint32 ConnectionId,UE::Net::ENetFilterStatus FilterStatus)
```

AST · строки 12–35

```
14 Если (ConnectionId >= static_cast<uint32>(PerConnectionInfos.Num()))
16   Вызывает ensureMsgf(false, TEXT("UNetObjectConnectionFilter::SetReplicateToConnection received invalid ConnectionId:%u | Max:%u"), ConnectionId, PerConnectionInfos.Num())
17   Завершает вызов без значения
20 Объявляет — const UE::Net::FInternalNetRefIndex ObjectIndex = GetObjectIndex(RefHandle);
22 Если (ObjectIndex == UE::Net::InvalidInternalNetRefIndex)
24   Завершает вызов без значения
27 Если (const FFilteringInfo* FilteringInfo = static_cast<const FFilteringInfo*>(GetFilteringInfo(ObjectIndex)))
29   Объявляет — const uint16 LocalIndex = FilteringInfo->GetLocalObjectIndex();
31   Объявляет — FPerConnectionInfo& PerConnectionInfo = PerConnectionInfos[ConnectionId];
32   Вызывает ensureMsgf(LocalIndex < PerConnectionInfo.ReplicationEnabledObjects.GetNumBits(), TEXT("UNetObjectConnectionFilter::SetReplicateToConnection Object %u mapped to invalid local index %u"), ObjectIndex, LocalIndex)
33   Вызывает PerConnectionInfo.ReplicationEnabledObjects.SetBitValue(LocalIndex, FilterStatus == UE::Net::ENetFilterStatus::Allow)
```

<a id="sym-1490898"></a>

## UNetObjectConnectionFilter::OnInit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 37 · function

```
void UNetObjectConnectionFilter::OnInit(const FNetObjectFilterInitParams & Params)
```

AST · строки 37–48

```
39 Записывает в MaxInternalIndex значение Params.CurrentMaxInternalIndex
41 Записывает в Config значение TStrongObjectPtr<UNetObjectConnectionFilterConfig>(CastChecked<UNetObjectConnectionFilterConfig>(Params.Config))
43 Объявляет — const uint16 MaxLocalObjectCount = static_cast<uint16>(FPlatformMath::Min<uint32>(Params.AbsoluteMaxNetObjectCount, Config->MaxObjectCount));
44 Вызывает UsedLocalInfoIndices.Init(MaxLocalObjectCount)
45 Вызывает LocalToNetRefIndex.SetNumZeroed(MaxLocalObjectCount)
47 Вызывает PerConnectionInfos.SetNum(Params.MaxConnectionCount + 1)
```

<a id="sym-1490899"></a>

## UNetObjectConnectionFilter::OnDeinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 50 · function

```
void UNetObjectConnectionFilter::OnDeinit()
```

AST · строки 50–56

```
52 Записывает в Config значение nullptr
54 Вызывает UsedLocalInfoIndices.Empty()
55 Вызывает LocalToNetRefIndex.Empty()
```

<a id="sym-1490900"></a>

## UNetObjectConnectionFilter::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 58 · function

```
void UNetObjectConnectionFilter::AddConnection(uint32 ConnectionId)
```

AST · строки 58–62

```
60 Объявляет — FPerConnectionInfo& ConnInfo = PerConnectionInfos[ConnectionId];
61 Вызывает ConnInfo.ReplicationEnabledObjects.Init(UsedLocalInfoIndices.GetNumBits())
```

<a id="sym-1490901"></a>

## UNetObjectConnectionFilter::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 64 · function

```
void UNetObjectConnectionFilter::RemoveConnection(uint32 ConnectionId)
```

AST · строки 64–69

```
67 Объявляет — FPerConnectionInfo& ConnInfo = PerConnectionInfos[ConnectionId];
68 Записывает в ConnInfo значение FPerConnectionInfo()
```

<a id="sym-1490902"></a>

## UNetObjectConnectionFilter::AddObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 71 · function

```
bool UNetObjectConnectionFilter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectFilterAddObjectParams & Params)
```

AST · строки 71–89

```
73 Объявляет — const uint32 LocalIndex = UsedLocalInfoIndices.FindFirstZero();
74 Если (LocalIndex == UE::Net::FNetBitArrayBase::InvalidIndex)
76   Вызывает ensureMsgf(false, TEXT("%hs. MaxObjectCount: %u. Config type %s."), "Too many objects added to NetObjectConnectionFilter. Object will not be handled by filter!", (Config.IsValid() ? Config->MaxObjectCount : uint16(0)), ToCStr(GetNameSafe(Config.Get())))
77   Возвращает false
80 Вызывает UE_LOGF(LogIris, Verbose, "UNetObjectConnectionFilter::AddObject added %u | Mapped to LocalIndex %u", ObjectIndex, LocalIndex)
82 Вызывает UsedLocalInfoIndices.SetBit(LocalIndex)
83 Записывает в LocalToNetRefIndex[LocalIndex] значение ObjectIndex
85 Объявляет — FFilteringInfo& Info = static_cast<FFilteringInfo&>(Params.OutInfo);
86 Вызывает Info.SetLocalObjectIndex((uint16)(LocalIndex))
88 Возвращает true
```

<a id="sym-1490903"></a>

## UNetObjectConnectionFilter::RemoveObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 91 · function

```
void UNetObjectConnectionFilter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectFilteringInfo & InInfo)
```

AST · строки 91–104

```
93 Записывает в bObjectRemoved значение true
95 Объявляет — const FFilteringInfo& Info = static_cast<const FFilteringInfo&>(InInfo);
97 Объявляет — const uint16 LocalIndex = Info.GetLocalObjectIndex();
98 Вызывает UsedLocalInfoIndices.ClearBit(LocalIndex)
100 Вызывает UE_LOGF(LogIris, Verbose, "UNetObjectConnectionFilter::RemoveObject removed %u | Mapped to LocalIndex %u", ObjectIndex, LocalIndex)
103 Записывает в LocalToNetRefIndex[LocalIndex] значение UE::Net::InvalidInternalNetRefIndex
```

<a id="sym-1490904"></a>

## UNetObjectConnectionFilter::PreFilter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 106 · function

```
void UNetObjectConnectionFilter::PreFilter(FNetObjectPreFilteringParams & Params)
```

AST · строки 106–123

```
108 Если (!bObjectRemoved)
110   Завершает вызов без значения
113 Записывает в bObjectRemoved значение false
116 Вызывает Params.ValidConnections.ForAllSetBits( [this](uint32 ConnectionId) { FPerConnectionInfo& Info = this->PerConnectionInfos[ConnectionId]; Info.ReplicationEnabledObjects.Combine(this->UsedLocalInfoIndices, UE::Net::FNetBitArrayBase::AndOp); } )
```

<a id="sym-1490905"></a>

## UNetObjectConnectionFilter::PreFilter::__anon00eba02d0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 118 · function

```
UNetObjectConnectionFilter::PreFilter::__anon00eba02d0102(uint32 ConnectionId)
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [this]
119 Объявляет — FPerConnectionInfo& Info = this->PerConnectionInfos[ConnectionId];
120 Вызывает Info.ReplicationEnabledObjects.Combine(this->UsedLocalInfoIndices, UE::Net::FNetBitArrayBase::AndOp)
```

<a id="sym-1490906"></a>

## UNetObjectConnectionFilter::Filter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 125 · function

```
void UNetObjectConnectionFilter::Filter(FNetObjectFilteringParams & Params)
```

AST · строки 125–140

```
127 Вызывает IRIS_PROFILER_SCOPE(UNetObjectConnectionFilter_Filter)
129 Объявляет — UE::Net::FNetBitArrayView& AllowedObjects = Params.OutAllowedObjects;
130 Вызывает AllowedObjects.ClearAllBits()
132 Объявляет — FPerConnectionInfo& ConnectionInfo = PerConnectionInfos[Params.ConnectionId];
133 Вызывает ConnectionInfo.ReplicationEnabledObjects.ForAllSetBits( [&AllowedObjects, &ToNetRefIndex = LocalToNetRefIndex](uint32 LocalObjectIndex) { const uint32 ObjectIndex = ToNetRefIndex[LocalObjectIndex]; AllowedObjects.SetBit(ObjectIndex); } )
```

<a id="sym-1490907"></a>

## UNetObjectConnectionFilter::Filter::__anon00eba02d0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectConnectionFilter.cpp, строка 135 · function

```
UNetObjectConnectionFilter::Filter::__anon00eba02d0202(uint32 LocalObjectIndex)
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [&AllowedObjects, &ToNetRefIndex = LocalToNetRefIndex]
136 Объявляет — const uint32 ObjectIndex = ToNetRefIndex[LocalObjectIndex];
137 Вызывает AllowedObjects.SetBit(ObjectIndex)
```

<a id="sym-1490908"></a>

## UNetObjectCountLimiter::UNetObjectCountLimiter

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 15 · function

```
UNetObjectCountLimiter::UNetObjectCountLimiter()
```

AST · строки 15–20

```
16 Инициализирует — : PrioFrame(0) , ReplicationSystemId(UE::Net::InvalidReplicationSystemId)
19 Операция — static_assert(sizeof(FObjectInfo) == sizeof(FNetObjectPrioritizationInfo), "Can't add members to FNetObjectPrioritizationInfo.");
```

<a id="sym-1490909"></a>

## UNetObjectCountLimiter::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 22 · function

```
void UNetObjectCountLimiter::Init(FNetObjectPrioritizerInitParams & Params)
```

AST · строки 22–33

```
24 Вызывает checkf(Params.Config != nullptr, TEXT("Need config to operate."))
25 Вызывает checkf(Params.MaxConnectionCount < 65536U, TEXT("Assumption being able to use uint16 for ConnectionIds is incorrect."))
26 Записывает в Config значение TStrongObjectPtr<UNetObjectCountLimiterConfig>(CastChecked<UNetObjectCountLimiterConfig>(Params.Config))
27 Вызывает ensureMsgf(Config->MaxObjectCount >= 1U, TEXT("Prioritizer will not consider any object for replication. They will be replicated once when constructed, but never again."))
29 Вызывает InternalObjectIndices.Init(ObjectGrowCount)
30 Вызывает PerConnectionInfos.SetNum(Params.MaxConnectionCount + 1)
32 Записывает в ReplicationSystem значение Params.ReplicationSystem
```

<a id="sym-1490910"></a>

## UNetObjectCountLimiter::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 35 · function

```
void UNetObjectCountLimiter::Deinit()
```

AST · строки 35–41

```
37 Записывает в ReplicationSystem значение nullptr
38 Записывает в Config значение nullptr
40 Вызывает InternalObjectIndices.Empty()
```

<a id="sym-1490911"></a>

## UNetObjectCountLimiter::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 43 · function

```
void UNetObjectCountLimiter::AddConnection(uint32 ConnectionId)
```

AST · строки 43–47

```
45 Объявляет — FPerConnectionInfo& Info = PerConnectionInfos[ConnectionId];
46 Вызывает Info.LastConsiderFrames.Init(PrioFrame, InternalObjectIndices.GetNumBits())
```

<a id="sym-1490912"></a>

## UNetObjectCountLimiter::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 49 · function

```
void UNetObjectCountLimiter::RemoveConnection(uint32 ConnectionId)
```

AST · строки 49–54

```
51 Объявляет — FPerConnectionInfo& Info = PerConnectionInfos[ConnectionId];
52 Объявляет — FPerConnectionInfo Empty;
53 Записывает в Info значение MoveTemp(Empty)
```

<a id="sym-1490913"></a>

## UNetObjectCountLimiter::AddObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 56 · function

```
bool UNetObjectCountLimiter::AddObject(UE::Net::FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerAddObjectParams & Params)
```

AST · строки 56–62

```
58 Объявляет — FObjectInfo& Info = static_cast<FObjectInfo&>(Params.OutInfo);
59 Объявляет — const uint16 Index = AllocInternalIndex();
60 Вызывает Info.SetPrioritizerInternalIndex(Index)
61 Возвращает true
```

<a id="sym-1490914"></a>

## UNetObjectCountLimiter::RemoveObject

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 64 · function

```
void UNetObjectCountLimiter::RemoveObject(UE::Net::FInternalNetRefIndex ObjectIndex,const FNetObjectPrioritizationInfo & InInfo)
```

AST · строки 64–68

```
66 Объявляет — const FObjectInfo& Info = static_cast<const FObjectInfo&>(InInfo);
67 Вызывает FreeInternalIndex(Info.GetPrioritizerInternalIndex())
```

<a id="sym-1490915"></a>

## UNetObjectCountLimiter::UpdateObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 70 · function

```
void UNetObjectCountLimiter::UpdateObjects(FNetObjectPrioritizerUpdateParams & Params)
```

AST · строки 70–80

```
72 Объявляет — const UE::Net::Private::FReplicationFiltering& ReplicationFiltering = ReplicationSystem->GetReplicationSystemInternal()->GetFiltering();
74 Перебор — for (const uint32 ObjectIndex : MakeArrayView(Params.ObjectIndices, Params.ObjectCount))
76   Объявляет — FObjectInfo& ObjectInfo = static_cast<FObjectInfo&>(Params.PrioritizationInfos[ObjectIndex]);
77   Объявляет — const uint32 OwningConnection = ReplicationFiltering.GetOwningConnection(ObjectIndex);
78   Вызывает ObjectInfo.SetOwningConnection(OwningConnection)
```

<a id="sym-1490916"></a>

## UNetObjectCountLimiter::PrePrioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 82 · function

```
void UNetObjectCountLimiter::PrePrioritize(FNetObjectPrePrioritizationParams & Params)
```

AST · строки 82–104

```
84 Операция — ++PrioFrame
85 Выбор ветви — switch (Config->Mode)
87   Ветка ENetObjectCountLimiterMode::RoundRobin
89     Вызывает PrePrioritizeForRoundRobin()
90     Выходит из ближайшего цикла или switch — break;
91     Операция — ;
93   Ветка ENetObjectCountLimiterMode::Fill
96     Выходит из ближайшего цикла или switch — break;
97     Операция — ;
99   Ветка default
101     Выходит из ближайшего цикла или switch — break;
103 Операция — ;
```

<a id="sym-1490917"></a>

## UNetObjectCountLimiter::Prioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 106 · function

```
void UNetObjectCountLimiter::Prioritize(FNetObjectPrioritizationParams & Params)
```

AST · строки 106–122

```
108 Выбор ветви — switch (Config->Mode)
110   Ветка ENetObjectCountLimiterMode::RoundRobin
112     Вызывает PrioritizeForRoundRobin(Params)
113     Выходит из ближайшего цикла или switch — break;
114     Операция — ;
116   Ветка ENetObjectCountLimiterMode::Fill
118     Вызывает PrioritizeForFill(Params)
119     Выходит из ближайшего цикла или switch — break;
120     Операция — ;
```

<a id="sym-1490918"></a>

## UNetObjectCountLimiter::AllocInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 124 · function

```
uint16 UNetObjectCountLimiter::AllocInternalIndex()
```

AST · строки 124–136

```
126 Объявляет — uint32 Index = InternalObjectIndices.FindFirstZero();
127 Если (Index == UE::Net::FNetBitArray::InvalidIndex)
129   Записывает в Index значение InternalObjectIndices.GetNumBits()
130   Вызывает check(Index <= 65535U)
131   Вызывает InternalObjectIndices.AddBits(ObjectGrowCount)
134 Вызывает InternalObjectIndices.SetBit(Index)
135 Возвращает static_cast<uint16>(Index)
```

<a id="sym-1490919"></a>

## UNetObjectCountLimiter::FreeInternalIndex

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 138 · function

```
void UNetObjectCountLimiter::FreeInternalIndex(uint16 Index)
```

Передаёт управление InternalObjectIndices.ClearBit с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает InternalObjectIndices.ClearBit(Index)
```

<a id="sym-1490920"></a>

## UNetObjectCountLimiter::PrePrioritizeForRoundRobin

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 143 · function

```
void UNetObjectCountLimiter::PrePrioritizeForRoundRobin()
```

AST · строки 143–177

```
145 Вызывает IRIS_PROFILER_SCOPE(UNetObjectCountLimiter_PrePrioritizeForRoundRobin)
148 Объявляет — const uint32 IndexCount = InternalObjectIndices.GetNumBits();
149 Вызывает RoundRobinState.InternalObjectIndices.Init(IndexCount)
150 Если (RoundRobinState.NextIndexToConsider >= IndexCount)
152   Записывает в RoundRobinState.NextIndexToConsider значение 0
155 Объявляет — const uint32 MaxObjectCount = Config->MaxObjectCount;
157 Если (MaxObjectCount == 0)
159   Завершает вызов без значения
162 Объявляет — uint32* Indices = static_cast<uint32*>(FMemory_Alloca(MaxObjectCount*sizeof(uint32)));
163 Объявляет — uint32 ObjectCount = InternalObjectIndices.GetSetBitIndices(RoundRobinState.NextIndexToConsider, ~0U, Indices, MaxObjectCount);
164 Если (RoundRobinState.NextIndexToConsider > 0 && ObjectCount < MaxObjectCount)
166   Обновляет ObjectCount операцией += с InternalObjectIndices.GetSetBitIndices(0U, RoundRobinState.NextIndexToConsider - 1U, Indices + ObjectCount, MaxObjectCount - ObjectCount)
169 Если (ObjectCount)
171   Записывает в RoundRobinState.NextIndexToConsider значение static_cast<uint16>(Indices[ObjectCount - 1U] + 1U)
172   Перебор — for (uint32 Index : MakeArrayView(Indices, ObjectCount))
174     Вызывает RoundRobinState.InternalObjectIndices.SetBit(Index)
```

<a id="sym-1490921"></a>

## UNetObjectCountLimiter::PrioritizeForRoundRobin

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 179 · function

```
void UNetObjectCountLimiter::PrioritizeForRoundRobin(FNetObjectPrioritizationParams & Params) const
```

AST · строки 179–230

```
181 Вызывает IRIS_PROFILER_SCOPE(UNetObjectCountLimiter_PrioritizeForRoundRobin)
183 Объявляет — const bool bEnableOwnedObjectsFastLane = Config->bEnableOwnedObjectsFastLane;
184 Объявляет — const float StandardPriority = Config->Priority;
185 Объявляет — const float OwningConnectionPriority = Config->OwningConnectionPriority;
187 Объявляет — const uint32 MaxConsiderCount = Config->MaxObjectCount;
188 Объявляет — uint32 ConsiderCount = 0U;
189 Если (bEnableOwnedObjectsFastLane)
191   Перебор — for (const uint32 ObjectIndex : MakeArrayView(Params.ObjectIndices, Params.ObjectCount))
193     Объявляет — const FObjectInfo& Info = static_cast<const FObjectInfo&>(Params.PrioritizationInfos[ObjectIndex]);
194     Объявляет — const bool bIsRoundRobin = RoundRobinState.InternalObjectIndices.GetBit(Info.GetPrioritizerInternalIndex());
195     Объявляет — const bool bIsOwnedByConnection = Info.GetOwningConnection() == Params.ConnectionId;
196     Если (!(bIsRoundRobin | bIsOwnedByConnection))
198       Переходит к следующей итерации — continue;
201     Если (bIsOwnedByConnection)
203       Записывает в Params.Priorities[ObjectIndex] значение OwningConnectionPriority
205     Иначе
205       Если (ConsiderCount < MaxConsiderCount)
207         Операция — ++ConsiderCount
208         Записывает в Params.Priorities[ObjectIndex] значение StandardPriority
212 Иначе
214   Перебор — for (const uint32 ObjectIndex : MakeArrayView(Params.ObjectIndices, Params.ObjectCount))
216     Объявляет — const FObjectInfo& Info = static_cast<const FObjectInfo&>(Params.PrioritizationInfos[ObjectIndex]);
217     Если (!RoundRobinState.InternalObjectIndices.GetBit(Info.GetPrioritizerInternalIndex()))
219       Переходит к следующей итерации — continue;
222     Объявляет — const float Priority = (Info.GetOwningConnection() == Params.ConnectionId ? OwningConnectionPriority : StandardPriority);
223     Записывает в Params.Priorities[ObjectIndex] значение Priority
224     Если (++ConsiderCount == MaxConsiderCount)
226       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1490922"></a>

## UNetObjectCountLimiter::PrioritizeForFill

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 232 · function

```
void UNetObjectCountLimiter::PrioritizeForFill(FNetObjectPrioritizationParams & Params)
```

AST · строки 232–368

```
234 Вызывает IRIS_PROFILER_SCOPE(UNetObjectCountLimiter_PrioritizeForFill)
247 Вызывает ensureMsgf(FillState.LastPrioFrame != PrioFrame || FillState.LastConnectionId != Params.ConnectionId, TEXT("%s"), TEXT("UNetObjectCountLimiter::PrioritizeForFill. Too many objects are being prioritized"))
249 Записывает в FillState.LastPrioFrame значение PrioFrame
250 Записывает в FillState.LastConnectionId значение Params.ConnectionId
252 Объявляет — const uint32 ConnectionId = Params.ConnectionId;
253 Объявляет — FPerConnectionInfo& ConnectionInfo = PerConnectionInfos[Params.ConnectionId];
256 Если (static_cast<uint32>(ConnectionInfo.LastConsiderFrames.Num()) < InternalObjectIndices.GetNumBits())
264   Вызывает ConnectionInfo.LastConsiderFrames.SetNum(InternalObjectIndices.GetNumBits())
267 Объявляет — uint32* LastConsideredFrames = ConnectionInfo.LastConsiderFrames.GetData();
269 Операция — struct FSortInfo { uint32 ObjectIndex; uint32 InternalIndex; uint32 FrameCountSinceConsidered; bool bIsOwnedByConnection; }
278 Объявляет — FSortInfo* SortInfosAlloc = static_cast<FSortInfo*>(FMemory_Alloca(sizeof(FSortInfo)*Params.ObjectCount));
279 Объявляет — TArrayView<FSortInfo> SortInfos = MakeArrayView(SortInfosAlloc, Params.ObjectCount);
283 Объявляет — FSortInfo* SortInfoIter = SortInfosAlloc;
284 Перебор — for (const uint32 ObjectIndex : MakeArrayView(Params.ObjectIndices, Params.ObjectCount))
286   Объявляет — const FObjectInfo& ObjectInfo = static_cast<const FObjectInfo&>(Params.PrioritizationInfos[ObjectIndex]);
287   Объявляет — const uint32 PrioritizerInternalIndex = ObjectInfo.GetPrioritizerInternalIndex();
289   Объявляет — FSortInfo& SortInfo = *SortInfoIter++;
290   Записывает в SortInfo.ObjectIndex значение ObjectIndex
291   Записывает в SortInfo.InternalIndex значение PrioritizerInternalIndex
293   Записывает в SortInfo.FrameCountSinceConsidered значение PrioFrame - LastConsideredFrames[PrioritizerInternalIndex]
294   Записывает в SortInfo.bIsOwnedByConnection значение (ObjectInfo.GetOwningConnection() == ConnectionId)
300 Объявляет — const float StandardPriority = Config->Priority;
301 Объявляет — const float OwningConnectionPriority = Config->OwningConnectionPriority;
302 Объявляет — const uint32 MaxConsiderCount = Config->MaxObjectCount;
303 Объявляет — uint32 ConsiderCount = 0U;
305 Если (Config->bEnableOwnedObjectsFastLane)
307   Объявляет — auto ByOwnerAndLeastConsidered = [](const FSortInfo& A, const FSortInfo& B) { if (A.bIsOwnedByConnection != B.bIsOwnedByConnection) { return A.bIsOwnedByConnection; } if (A.FrameCountSinceConsidered != B.FrameCountSinceConsidered) { return A.FrameCountSinceConsidered > B.FrameCountSinceConsidered; } // Tie-breaker return (A.InternalIndex < B.InternalIndex); };
323   Вызывает Algo::Sort(SortInfos, ByOwnerAndLeastConsidered)
325   Перебор — for (const FSortInfo& Info : SortInfos)
327     Записывает в LastConsideredFrames[Info.InternalIndex] значение PrioFrame
329     Объявляет — const float Priority = (Info.bIsOwnedByConnection ? OwningConnectionPriority : StandardPriority);
330     Записывает в Params.Priorities[Info.ObjectIndex] значение Priority
333     Обновляет ConsiderCount операцией += с !Info.bIsOwnedByConnection
334     Если (ConsiderCount == MaxConsiderCount)
336       Выходит из ближайшего цикла или switch — break;
340 Иначе
342   Объявляет — auto ByLeastConsidered = [](const FSortInfo& A, const FSortInfo& B) { if (A.FrameCountSinceConsidered != B.FrameCountSinceConsidered) { return A.FrameCountSinceConsidered > B.FrameCountSinceConsidered; } // Tie-breaker return (A.InternalIndex < B.InternalIndex); };
352   Вызывает Algo::Sort(SortInfos, ByLeastConsidered)
354   Перебор — for (const FSortInfo& Info : SortInfos)
356     Записывает в LastConsideredFrames[Info.InternalIndex] значение PrioFrame
358     Объявляет — const float Priority = (Info.bIsOwnedByConnection ? OwningConnectionPriority : StandardPriority);
359     Записывает в Params.Priorities[Info.ObjectIndex] значение Priority
361     Если (++ConsiderCount == MaxConsiderCount)
363       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1490923"></a>

## UNetObjectCountLimiter::PrioritizeForFill::__anona89cf0760102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 308 · function

```
UNetObjectCountLimiter::PrioritizeForFill::__anona89cf0760102(const FSortInfo& A, const FSortInfo& B)
```

Лямбда AST · строки 308–321

```
307 Захват лямбды — []
309 Если (A.bIsOwnedByConnection != B.bIsOwnedByConnection)
311   Возвращает A.bIsOwnedByConnection
314 Если (A.FrameCountSinceConsidered != B.FrameCountSinceConsidered)
316   Возвращает A.FrameCountSinceConsidered > B.FrameCountSinceConsidered
320 Возвращает (A.InternalIndex < B.InternalIndex)
```

<a id="sym-1490924"></a>

## UNetObjectCountLimiter::PrioritizeForFill::__anona89cf0760202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectCountLimiter.cpp, строка 343 · function

```
UNetObjectCountLimiter::PrioritizeForFill::__anona89cf0760202(const FSortInfo& A, const FSortInfo& B)
```

Лямбда AST · строки 343–351

```
342 Захват лямбды — []
344 Если (A.FrameCountSinceConsidered != B.FrameCountSinceConsidered)
346   Возвращает A.FrameCountSinceConsidered > B.FrameCountSinceConsidered
350 Возвращает (A.InternalIndex < B.InternalIndex)
```

<a id="sym-1490925"></a>

## UNetObjectPrioritizer::UNetObjectPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.cpp, строка 19 · function

```
UNetObjectPrioritizer::UNetObjectPrioritizer()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1490926"></a>

## UNetObjectPrioritizer::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.cpp, строка 23 · function

```
void UNetObjectPrioritizer::AddConnection(uint32 ConnectionId)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1490927"></a>

## UNetObjectPrioritizer::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.cpp, строка 27 · function

```
void UNetObjectPrioritizer::RemoveConnection(uint32 ConnectionId)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1490928"></a>

## UNetObjectPrioritizer::PrePrioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.cpp, строка 31 · function

```
void UNetObjectPrioritizer::PrePrioritize(FNetObjectPrePrioritizationParams &)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1490929"></a>

## UNetObjectPrioritizer::PostPrioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizer.cpp, строка 35 · function

```
void UNetObjectPrioritizer::PostPrioritize(FNetObjectPostPrioritizationParams &)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1490930"></a>

## UNetObjectPrioritizerDefinitions::GetValidDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.cpp, строка 9 · function

```
void UNetObjectPrioritizerDefinitions::GetValidDefinitions(TArray<FNetObjectPrioritizerDefinition> & OutDefinitions) const
```

AST · строки 9–19

```
11 Вызывает OutDefinitions.Reserve(NetObjectPrioritizerDefinitions.Num())
12 Перебор — for (const FNetObjectPrioritizerDefinition& Definition : NetObjectPrioritizerDefinitions)
14   Если (Definition.Class != nullptr && (Definition.ConfigClassName.IsNone() || Definition.ConfigClass != nullptr))
16     Вызывает OutDefinitions.Push(Definition)
```

<a id="sym-1490931"></a>

## UNetObjectPrioritizerDefinitions::PostInitProperties

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.cpp, строка 21 · function

```
void UNetObjectPrioritizerDefinitions::PostInitProperties()
```

AST · строки 21–28

```
23 Вызывает Super::PostInitProperties()
24 Если (!HasAnyFlags(RF_ClassDefaultObject))
26   Вызывает LoadDefinitions()
```

<a id="sym-1490932"></a>

## UNetObjectPrioritizerDefinitions::PostReloadConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.cpp, строка 30 · function

```
void UNetObjectPrioritizerDefinitions::PostReloadConfig(FProperty * PropertyToLoad)
```

AST · строки 30–36

```
32 Если (!HasAnyFlags(RF_ClassDefaultObject))
34   Вызывает LoadDefinitions()
```

<a id="sym-1490933"></a>

## UNetObjectPrioritizerDefinitions::LoadDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.cpp, строка 38 · function

```
void UNetObjectPrioritizerDefinitions::LoadDefinitions()
```

AST · строки 38–51

```
40 Перебор — for (FNetObjectPrioritizerDefinition& Definition : NetObjectPrioritizerDefinitions)
42   Записывает в Definition.Class значение StaticLoadClass(UNetObjectPrioritizer::StaticClass(), nullptr, *Definition.ClassName.ToString(), nullptr, LOAD_Quiet)
43   Вызывает UE_CLOGF(Definition.Class == nullptr, LogIris, Error, "NetObjectPrioritizer class could not be loaded: %ls", *Definition.ClassName.GetPlainNameString())
45   Если (!Definition.ConfigClassName.IsNone())
47     Записывает в Definition.ConfigClass значение StaticLoadClass(UNetObjectPrioritizerConfig::StaticClass(), nullptr, *Definition.ConfigClassName.ToString(), nullptr, LOAD_Quiet)
48     Вызывает UE_CLOGF(Definition.ConfigClass == nullptr, LogIris, Error, "NetObjectPrioritizerConfig class could not be loaded: %ls", *Definition.ConfigClassName.GetPlainNameString())
```

<a id="sym-1490934"></a>

## UNetObjectPrioritizerDefinitions::GetValidDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.h, строка 49 · prototype

```
void UNetObjectPrioritizerDefinitions::GetValidDefinitions(TArray<FNetObjectPrioritizerDefinition> & OutDefinitions) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490930)

Комментарий исходника

```
Retrieve the valid prioritizer definitions- those that should be able to create valid prioritizers.
```

<a id="sym-1490935"></a>

## UNetObjectPrioritizerDefinitions::PostInitProperties

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.h, строка 53 · prototype

```
void UNetObjectPrioritizerDefinitions::PostInitProperties()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490931)

Комментарий исходника

```
UObject
```

<a id="sym-1490936"></a>

## UNetObjectPrioritizerDefinitions::PostReloadConfig

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.h, строка 54 · prototype

```
void UNetObjectPrioritizerDefinitions::PostReloadConfig(FProperty * PropertyToLoad)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490932)

<a id="sym-1490937"></a>

## UNetObjectPrioritizerDefinitions::LoadDefinitions

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/NetObjectPrioritizerDefinitions.h, строка 57 · prototype

```
void UNetObjectPrioritizerDefinitions::LoadDefinitions()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490933)

<a id="sym-1490938"></a>

## UE::Net::Private::TChunkedArrayWithChunkManagement::PopChunkSafe

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 35 · function

```
void UE::Net::Private::TChunkedArrayWithChunkManagement::PopChunkSafe()
```

AST · строки 35–45

```
37 Если (Super::NumElements > 0)
39   Обновляет Super::NumElements операцией -= с FPlatformMath::Min(Super::NumElements, static_cast<int32>(Super::NumElementsPerChunk))
41   Объявляет — constexpr int32 Index = 0;
42   Объявляет — constexpr int32 Count = 1;
43   Вызывает Super::Chunks.RemoveAt(Index, Count, EAllowShrinking::No)
```

<a id="sym-1490939"></a>

## UE::Net::Private::TChunkedArrayWithChunkManagement::Emplace_GetRef

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 48 · function

```
InElementType & UE::Net::Private::TChunkedArrayWithChunkManagement::Emplace_GetRef()
```

Границы Ctags с фрагментами · строки 48–61

```
50 Если ((static_cast<uint32>(Super::NumElements) % static_cast<uint32>(Super::NumElementsPerChunk)) == 0U)
52   Операция — ++Super::NumElements
53   Объявляет — typename Super::FChunk* Chunk = new typename Super::FChunk;
54   Вызывает Super::Chunks.Add(Chunk)
55   Возвращает Chunk->Elements[0]
57 Иначе
59   Возвращает this->operator[](Super::NumElements++)
```

<a id="sym-1490940"></a>

## UE::Net::Private::TChunkedArrayWithChunkManagement::GetFirstChunkNum

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 64 · function

```
int32 UE::Net::Private::TChunkedArrayWithChunkManagement::GetFirstChunkNum() const
```

AST · строки 64–67

```
66 Возвращает FPlatformMath::Min(Super::NumElements, static_cast<int32>(Super::NumElementsPerChunk))
```

<a id="sym-1490941"></a>

## UE::Net::Private::TChunkedArrayWithChunkManagement::GetFirstChunkData

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 70 · function

```
const InElementType * UE::Net::Private::TChunkedArrayWithChunkManagement::GetFirstChunkData() const
```

AST · строки 70–78

```
72 Если (typename Super::FChunk const** ChunkPtr = Super::Chunks.GetData())
74   Возвращает &(*ChunkPtr)->Elements[0]
77 Возвращает nullptr
```

<a id="sym-1490942"></a>

## UE::Net::Private::TChunkedArrayWithChunkManagement::Reset

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 81 · function

```
void UE::Net::Private::TChunkedArrayWithChunkManagement::Reset()
```

AST · строки 81–85

```
83 Вызывает Super::Chunks.Reset(0)
84 Записывает в Super::NumElements значение 0
```

<a id="sym-1490943"></a>

## UE::Net::Private::FReplicationPrioritization::FPrioritizerBatchHelper::FPrioritizerBatchHelper

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 108 · function

```
UE::Net::Private::FReplicationPrioritization::FPrioritizerBatchHelper::FPrioritizerBatchHelper(uint32 PrioritizerCount)
```

Передаёт управление PerPrioritizerInfos.SetNum с аргументами PrioritizerCount. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает PerPrioritizerInfos.SetNum(PrioritizerCount)
```

<a id="sym-1490944"></a>

## UE::Net::Private::FReplicationPrioritization::FPrioritizerBatchHelper::InitForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 113 · function

```
void UE::Net::Private::FReplicationPrioritization::FPrioritizerBatchHelper::InitForConnection()
```

AST · строки 113–121

```
115 Записывает в BatchInfo значение FBatchInfo()
117 Перебор — for (FPerPrioritizerInfo& PerPrioritizerInfo : PerPrioritizerInfos)
119   Вызывает PerPrioritizerInfo.ObjectIndices.Reset()
```

<a id="sym-1490945"></a>

## UE::Net::Private::FReplicationPrioritization::FPrioritizerBatchHelper::PrepareBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 123 · function

```
EBatchProcessStatus UE::Net::Private::FReplicationPrioritization::FPrioritizerBatchHelper::PrepareBatch(FPerConnectionInfo & ConnInfo,const FNetBitArrayView Objects,const uint8 * PrioritizerIndices,const float * InDefaultPriorities)
```

AST · строки 123–201

```
125 Вызывает IRIS_PROFILER_SCOPE(FReplicationPrioritization_PrioritizeForConnection_PrepareBatch)
127 Если (!ensure(BatchInfo.CurrentObjectIndex < Objects.GetNumBits()))
129   Возвращает EBatchProcessStatus::NothingToProcess
132 Объявляет — float* ConnPriorities = ConnInfo.Priorities.GetData();
133 Объявляет — FPerPrioritizerInfo* PerPrioritizerInfosData = PerPrioritizerInfos.GetData();
135 Объявляет — uint32 ObjectIndices[MaxObjectCountPerBatch];
143 Объявляет — constexpr uint32 BitCount = ~0U;
144 Цикл — for (uint32 ObjectCount = 0; (ObjectCount = Objects.GetSetBitIndices(BatchInfo.CurrentObjectIndex, BitCount, ObjectIndices, MaxObjectCountPerBatch)) > 0; )
146   Если (ObjectCount < MaxObjectCountPerBatch)
149     Записывает в BatchInfo.CurrentObjectIndex значение Objects.GetNumBits()
151   Иначе
153     Записывает в BatchInfo.CurrentObjectIndex значение ObjectIndices[ObjectCount - 1] + 1U
156   Перебор — for (const uint32 ObjectIndex : MakeArrayView(ObjectIndices, ObjectCount))
158     Объявляет — const uint8 PrioritizerIndex = PrioritizerIndices[ObjectIndex];
159     Если (PrioritizerIndex == FReplicationPrioritization_InvalidNetObjectPrioritizerIndex)
161       Переходит к следующей итерации — continue;
164     Объявляет — FPerPrioritizerInfo& PerPrioritizerInfo = PerPrioritizerInfosData[PrioritizerIndex];
165     Записывает в PerPrioritizerInfo.ObjectIndices.Emplace_GetRef() значение ObjectIndex
168     Записывает в ConnPriorities[ObjectIndex] значение InDefaultPriorities[ObjectIndex]
176   Если ((ObjectCount < MaxObjectCountPerBatch) || (BatchInfo.CurrentObjectIndex == Objects.GetNumBits()))
178     Возвращает EBatchProcessStatus::ProcessAllBatchesAndStop
184   Иначе
186     Перебор — for (const FPerPrioritizerInfo& PerPrioritizerInfo : PerPrioritizerInfos)
188       Если (PerPrioritizerInfo.ObjectIndices.Num() >= MaxObjectCountPerBatch)
190         Возвращает EBatchProcessStatus::ProcessFullBatchesAndContinue
200 Возвращает EBatchProcessStatus::ProcessAllBatchesAndStop
```

<a id="sym-1490946"></a>

## UE::Net::Private::FReplicationPrioritization::FUpdateDirtyObjectsBatchHelper::FUpdateDirtyObjectsBatchHelper

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 230 · function

```
UE::Net::Private::FReplicationPrioritization::FUpdateDirtyObjectsBatchHelper::FUpdateDirtyObjectsBatchHelper(const FNetRefHandleManager * InNetRefHandleManager,uint32 PrioritizerCount)
```

AST · строки 230–244

```
231 Инициализирует — : NetRefHandleManager(InNetRefHandleManager)
233 Вызывает PerPrioritizerInfos.SetNumUninitialized(PrioritizerCount)
234 Вызывает ObjectIndicesStorage.SetNumUninitialized(PrioritizerCount*MaxObjectCountPerBatch)
235 Вызывает InstanceProtocolsStorage.SetNumUninitialized(PrioritizerCount*MaxObjectCountPerBatch)
237 Объявляет — uint32 PrioritizerIndex = 0;
238 Перебор — for (FPerPrioritizerInfo& PerPrioritizerInfo : PerPrioritizerInfos)
240   Записывает в PerPrioritizerInfo.ObjectIndices значение ObjectIndicesStorage.GetData() + PrioritizerIndex*MaxObjectCountPerBatch
241   Записывает в PerPrioritizerInfo.InstanceProtocols значение InstanceProtocolsStorage.GetData() + PrioritizerIndex*MaxObjectCountPerBatch
242   Операция — ++PrioritizerIndex
```

<a id="sym-1490947"></a>

## UE::Net::Private::FReplicationPrioritization::FUpdateDirtyObjectsBatchHelper::PrepareBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 246 · function

```
void UE::Net::Private::FReplicationPrioritization::FUpdateDirtyObjectsBatchHelper::PrepareBatch(const uint32 * ObjectIndices,uint32 ObjectCount,const uint8 * PrioritizerIndices)
```

AST · строки 246–267

```
248 Вызывает ResetBatch()
250 Объявляет — FPerPrioritizerInfo* PerPrioritizerInfosData = PerPrioritizerInfos.GetData();
251 Перебор — for (const uint32 ObjectIndex : MakeArrayView(ObjectIndices, ObjectCount))
253   Объявляет — const uint8 PrioritizerIndex = PrioritizerIndices[ObjectIndex];
254   Если (PrioritizerIndex == FReplicationPrioritization_InvalidNetObjectPrioritizerIndex)
256     Переходит к следующей итерации — continue;
259   Если (const FReplicationInstanceProtocol* InstanceProtocol = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex).InstanceProtocol)
261     Объявляет — FPerPrioritizerInfo& PerPrioritizerInfo = PerPrioritizerInfosData[PrioritizerIndex];
262     Записывает в PerPrioritizerInfo.ObjectIndices[PerPrioritizerInfo.ObjectCount] значение ObjectIndex
263     Записывает в PerPrioritizerInfo.InstanceProtocols[PerPrioritizerInfo.ObjectCount] значение InstanceProtocol
264     Операция — ++PerPrioritizerInfo.ObjectCount
```

<a id="sym-1490948"></a>

## UE::Net::Private::FReplicationPrioritization::FUpdateDirtyObjectsBatchHelper::ResetBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 272 · function

```
void UE::Net::Private::FReplicationPrioritization::FUpdateDirtyObjectsBatchHelper::ResetBatch()
```

AST · строки 272–278

```
274 Перебор — for (FPerPrioritizerInfo& PerPrioritizerInfo : PerPrioritizerInfos)
276   Записывает в PerPrioritizerInfo.ObjectCount значение 0U
```

<a id="sym-1490949"></a>

## UE::Net::Private::FReplicationPrioritization::FReplicationPrioritization

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 285 · function

```
UE::Net::Private::FReplicationPrioritization::FReplicationPrioritization()
```

AST · строки 285–288

```
286 Инициализирует — : HasNewObjectsWithStaticPriority(0)
287 Пустое тело функции.
```

<a id="sym-1490950"></a>

## UE::Net::Private::FReplicationPrioritization::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 290 · function

```
void UE::Net::Private::FReplicationPrioritization::Init(FReplicationPrioritizationInitParams & Params)
```

AST · строки 290–307

```
292 Вызывает check(Params.Connections != nullptr)
293 Вызывает check(Params.NetRefHandleManager != nullptr)
295 Записывает в ReplicationSystem значение Params.ReplicationSystem
297 Записывает в Connections значение Params.Connections
298 Записывает в NetRefHandleManager значение Params.NetRefHandleManager
300 Записывает в MaxInternalNetRefIndex значение Params.MaxInternalNetRefIndex
302 Вызывает SetNetObjectListsSize(MaxInternalNetRefIndex)
304 Вызывает ConnectionInfos.Reserve(Params.Connections->GetMaxConnectionCount())
306 Вызывает InitPrioritizers()
```

<a id="sym-1490951"></a>

## UE::Net::Private::FReplicationPrioritization::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 309 · function

```
void UE::Net::Private::FReplicationPrioritization::Deinit()
```

AST · строки 309–327

```
311 Перебор — for (FPrioritizerInfo& Info : PrioritizerInfos)
313   Вызывает Info.Prioritizer->Deinit()
314   Записывает в Info.Prioritizer значение nullptr
317 Записывает в PrioritizerDefinitions значение nullptr
319 Записывает в ReplicationSystem значение nullptr
320 Записывает в Connections значение nullptr
321 Записывает в NetRefHandleManager значение nullptr
323 Вызывает NetObjectPrioritizationInfos.Empty()
324 Вызывает ObjectIndexToPrioritizer.Empty()
325 Вызывает DefaultPriorities.Empty()
326 Вызывает ObjectsWithNewStaticPriority.Empty()
```

<a id="sym-1490952"></a>

## UE::Net::Private::FReplicationPrioritization::SetNetObjectListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 329 · function

```
void UE::Net::Private::FReplicationPrioritization::SetNetObjectListsSize(FInternalNetRefIndex MaxInternalIndex)
```

AST · строки 329–354

```
331 Объявляет — constexpr EAllowShrinking NoShrinking = EAllowShrinking::No;
334 Вызывает NetObjectPrioritizationInfos.SetNumUninitialized(MaxInternalIndex, NoShrinking)
338 Объявляет — const int32 PreviousSize = ObjectIndexToPrioritizer.Num();
339 Вызывает ObjectIndexToPrioritizer.SetNumUninitialized(MaxInternalIndex, NoShrinking)
341 Объявляет — uint8* BufferData = ObjectIndexToPrioritizer.GetData();
342 Обновляет BufferData операцией += с PreviousSize
344 Вызывает check((int32)MaxInternalIndex >= PreviousSize)
345 Объявляет — const int32 UninitNum = (int32)MaxInternalIndex - PreviousSize;
347 Вызывает FMemory::Memset(BufferData, FReplicationPrioritization_InvalidNetObjectPrioritizerIndex, UninitNum * sizeof(decltype(ObjectIndexToPrioritizer)::ElementType))
351 Вызывает ResizePrioritiesList(DefaultPriorities, MaxInternalIndex)
353 Вызывает ObjectsWithNewStaticPriority.SetNumBits(MaxInternalIndex)
```

<a id="sym-1490953"></a>

## UE::Net::Private::FReplicationPrioritization::ResizePrioritiesList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 356 · function

```
void UE::Net::Private::FReplicationPrioritization::ResizePrioritiesList(TArray<float> & OutPriorities,FInternalNetRefIndex MaxInternalIndex)
```

AST · строки 356–365

```
358 Объявляет — const int32 PreviousSize = OutPriorities.Num();
359 Вызывает OutPriorities.SetNumUninitialized(MaxInternalIndex, EAllowShrinking::No)
361 Цикл — for (int32 PrioIndex = PreviousSize; PrioIndex < (int32)MaxInternalIndex; ++PrioIndex)
363   Записывает в OutPriorities[PrioIndex] значение DefaultPriority
```

<a id="sym-1490954"></a>

## UE::Net::Private::FReplicationPrioritization::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 367 · function

```
void UE::Net::Private::FReplicationPrioritization::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

AST · строки 367–385

```
369 Записывает в MaxInternalNetRefIndex значение NewMaxInternalIndex
371 Вызывает SetNetObjectListsSize(NewMaxInternalIndex)
373 Перебор — for (FPrioritizerInfo& PrioritizerInfo : PrioritizerInfos)
375   Вызывает PrioritizerInfo.Prioritizer->OnMaxInternalNetRefIndexIncreased(NewMaxInternalIndex)
378 Перебор — for (FPerConnectionInfo& ConnectionInfo : ConnectionInfos)
380   Если (ConnectionInfo.IsValid)
382     Вызывает ResizePrioritiesList(ConnectionInfo.Priorities, NewMaxInternalIndex)
```

<a id="sym-1490955"></a>

## UE::Net::Private::FReplicationPrioritization::SetStaticPriority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 387 · function

```
void UE::Net::Private::FReplicationPrioritization::SetStaticPriority(FInternalNetRefIndex ObjectIndex,float NewPrio)
```

AST · строки 387–412

```
389 Если (!ensureMsgf(NewPrio >= 0.0f, TEXT("Trying to set invalid priority %f"), NewPrio))
391   Завершает вызов без значения
394 Объявляет — uint8& Prioritizer = ObjectIndexToPrioritizer[ObjectIndex];
395 Объявляет — float& Prio = DefaultPriorities[ObjectIndex];
397 Объявляет — bool bPrioritizerDiffers = Prioritizer != FReplicationPrioritization_InvalidNetObjectPrioritizerIndex;
398 Объявляет — bool bPrioDiffers = Prio != NewPrio;
399 Если (bPrioritizerDiffers || bPrioDiffers)
401   Записывает в Prio значение NewPrio
402   Если (bPrioritizerDiffers)
404     Объявляет — FPrioritizerInfo& PrioritizerInfo = PrioritizerInfos[Prioritizer];
405     Операция — --PrioritizerInfo.ObjectCount
406     Вызывает PrioritizerInfo.Prioritizer->RemoveObject(ObjectIndex, NetObjectPrioritizationInfos[ObjectIndex])
407     Записывает в Prioritizer значение FReplicationPrioritization_InvalidNetObjectPrioritizerIndex
410   Вызывает ObjectsWithNewStaticPriority.SetBit(ObjectIndex)
```

<a id="sym-1490956"></a>

## UE::Net::Private::FReplicationPrioritization::SetPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 414 · function

```
bool UE::Net::Private::FReplicationPrioritization::SetPrioritizer(FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerHandle NewPrioritizer)
```

AST · строки 414–472

```
416 Если (!ensureMsgf(NewPrioritizer != InvalidNetObjectPrioritizerHandle, TEXT("%s"), TEXT("Call SetStaticPriority if you want to use a static priority for the object.")))
418   Возвращает false
421 Если (PrioritizerInfos.Num() == 0 || !ensureMsgf(NewPrioritizer < FNetObjectPrioritizerHandle(uint32(PrioritizerInfos.Num())), TEXT("Trying to set invalid prioritizer 0x%08x"), NewPrioritizer))
423   Возвращает false
432 Записывает в DefaultPriorities[ObjectIndex] значение 0.0f
435 Объявляет — uint8& Prioritizer = ObjectIndexToPrioritizer[ObjectIndex];
436 Объявляет — FNetObjectPrioritizationInfo& NetObjectPrioritizationInfo = NetObjectPrioritizationInfos[ObjectIndex];
437 Объявляет — const bool bWasUsingStaticPriority = (Prioritizer == FReplicationPrioritization_InvalidNetObjectPrioritizerIndex);
438 Если (!bWasUsingStaticPriority)
440   Объявляет — FPrioritizerInfo& OldPrioritizerInfo = PrioritizerInfos[Prioritizer];
441   Операция — --OldPrioritizerInfo.ObjectCount
442   Вызывает OldPrioritizerInfo.Prioritizer->RemoveObject(ObjectIndex, NetObjectPrioritizationInfo)
447 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectIndex);
449 Записывает в NetObjectPrioritizationInfo значение FNetObjectPrioritizationInfo{}
450 Объявляет — FNetObjectPrioritizerAddObjectParams AddParams = {NetObjectPrioritizationInfo, ObjectData.InstanceProtocol, ObjectData.Protocol, NetRefHandleManager->GetReplicatedObjectStateBufferNoCheck(ObjectIndex)};
451 Объявляет — FPrioritizerInfo& PrioritizerInfo = PrioritizerInfos[NewPrioritizer];
452 Если (PrioritizerInfo.Prioritizer->AddObject(ObjectIndex, AddParams))
454   Записывает в Prioritizer значение static_cast<uint8>(NewPrioritizer)
455   Операция — ++PrioritizerInfo.ObjectCount
456   Возвращает true
460 Вызывает UE_LOGF(LogIris, Verbose, "Prioritizer '%ls' does not support prioritizing object %u", ToCStr(PrioritizerInfo.Prioritizer->GetFName().GetPlainNameString()), ObjectIndex)
463 Если (!bWasUsingStaticPriority)
465   Записывает в DefaultPriorities[ObjectIndex] значение DefaultPriority
466   Записывает в Prioritizer значение FReplicationPrioritization_InvalidNetObjectPrioritizerIndex
467   Вызывает ObjectsWithNewStaticPriority.SetBit(ObjectIndex)
471 Возвращает false
```

<a id="sym-1490957"></a>

## UE::Net::Private::FReplicationPrioritization::GetPrioritizerHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 474 · function

```
FNetObjectPrioritizerHandle UE::Net::Private::FReplicationPrioritization::GetPrioritizerHandle(const FName PrioritizerName) const
```

AST · строки 474–494

```
476 Объявляет — FNetObjectPrioritizerHandle Handle = 0;
478 Перебор — for (const FPrioritizerInfo& Info : PrioritizerInfos)
480   Если (Info.Name == PrioritizerName)
482     Возвращает Handle
485   Операция — ++Handle
488 Если (PrioritizerName == UE::Net::Private::NAME_DefaultPrioritizer)
490   Возвращает DefaultSpatialNetObjectPrioritizerHandle
493 Возвращает InvalidNetObjectPrioritizerHandle
```

<a id="sym-1490958"></a>

## UE::Net::Private::FReplicationPrioritization::GetPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 496 · function

```
UNetObjectPrioritizer * UE::Net::Private::FReplicationPrioritization::GetPrioritizer(const FName PrioritizerName) const
```

AST · строки 496–508

```
499 Перебор — for (const FPrioritizerInfo& Info : PrioritizerInfos)
501   Если (Info.Name == PrioritizerName)
503     Возвращает Info.Prioritizer.Get()
507 Возвращает nullptr
```

<a id="sym-1490959"></a>

## UE::Net::Private::FReplicationPrioritization::Prioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 545 · function

```
void UE::Net::Private::FReplicationPrioritization::Prioritize(const FNetBitArrayView & ReplicatingConnections,const FNetBitArrayView & DirtyObjectsThisFrame)
```

AST · строки 545–615

```
547 Вызывает UpdatePrioritiesForNewAndDeletedObjects()
548 Вызывает NotifyPrioritizersOfDirtyObjects(DirtyObjectsThisFrame)
550 Если (!ReplicatingConnections.IsAnyBitSet())
552   Завершает вызов без значения
557 Объявляет — FNetObjectPrePrioritizationParams PrePrioParams;
558 Перебор — for (FPrioritizerInfo& Info : PrioritizerInfos)
560   Если (Info.ObjectCount == 0U)
562     Переходит к следующей итерации — continue;
565   Вызывает Info.Prioritizer->PrePrioritize(PrePrioParams)
570 Объявляет — uint32* ConnectionIds = static_cast<uint32*>(FMemory_Alloca(ReplicatingConnections.GetNumBits()*4));
571 Объявляет — uint32 ReplicatingConnectionCount = 0;
572 Вызывает ReplicatingConnections.ForAllSetBits([ConnectionIds, &ReplicatingConnectionCount](uint32 Bit) { ConnectionIds[ReplicatingConnectionCount++] = Bit; })
574 Объявляет — FPrioritizerBatchHelper BatchHelper(PrioritizerInfos.Num());
576 Перебор — for (const uint32 ConnId : MakeArrayView(ConnectionIds, ReplicatingConnectionCount))
579   Если (Connections->GetReplicationView(ConnId).Views.Num() <= 0)
581     Переходит к следующей итерации — continue;
584   Объявляет — FReplicationConnection* Connection = Connections->GetConnection(ConnId);
585   Объявляет — FReplicationWriter* ReplicationWriter = Connection->ReplicationWriter;
586   Объявляет — const FNetBitArray& Objects = ReplicationWriter->GetObjectsRequiringPriorityUpdate();
587   Если (Objects.GetNumBits() == 0)
589     Переходит к следующей итерации — continue;
592   Вызывает PrioritizeForConnection(ConnId, BatchHelper, MakeNetBitArrayView(Objects))
596   Объявляет — FPerConnectionInfo& ConnInfo = ConnectionInfos[ConnId];
597   Объявляет — const float* Priorities = ConnInfo.Priorities.GetData();
598   Вызывает ReplicationWriter->UpdatePriorities(Priorities)
604 Объявляет — FNetObjectPostPrioritizationParams PostPrioParams;
605 Перебор — for (FPrioritizerInfo& Info : PrioritizerInfos)
607   Если (Info.ObjectCount == 0U)
609     Переходит к следующей итерации — continue;
612   Вызывает Info.Prioritizer->PostPrioritize(PostPrioParams)
```

<a id="sym-1490960"></a>

## UE::Net::Private::FReplicationPrioritization::Prioritize::__anon4ea3d51a0102

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 572 · function

```
UE::Net::Private::FReplicationPrioritization::Prioritize::__anon4ea3d51a0102(uint32 Bit)
```

Лямбда AST · строки 572–572

```
572 Захват лямбды — [ConnectionIds, &ReplicatingConnectionCount]
572 Записывает в ConnectionIds[ReplicatingConnectionCount++] значение Bit
```

<a id="sym-1490961"></a>

## UE::Net::Private::FReplicationPrioritization::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 617 · function

```
void UE::Net::Private::FReplicationPrioritization::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

AST · строки 617–634

```
619 Если (ConnectionId >= (uint32)ConnectionInfos.Num())
621   Вызывает ConnectionInfos.SetNum(ConnectionId + 1U, EAllowShrinking::No)
624 Операция — ++ConnectionCount
625 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
626 Записывает в ConnectionInfo.Priorities значение DefaultPriorities
627 Записывает в ConnectionInfo.NextObjectIndexToProcess значение 0
628 Записывает в ConnectionInfo.IsValid значение 1
630 Перебор — for (FPrioritizerInfo& Info : PrioritizerInfos)
632   Вызывает Info.Prioritizer->AddConnection(ConnectionId)
```

<a id="sym-1490962"></a>

## UE::Net::Private::FReplicationPrioritization::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 636 · function

```
void UE::Net::Private::FReplicationPrioritization::RemoveConnection(uint32 ConnectionId)
```

AST · строки 636–649

```
638 Вызывает checkSlow(ConnectionId < (uint32)ConnectionInfos.Num())
640 Операция — --ConnectionCount
641 Объявляет — FPerConnectionInfo& ConnectionInfo = ConnectionInfos[ConnectionId];
642 Записывает в ConnectionInfo.IsValid значение 0
643 Вызывает ConnectionInfo.Priorities.Empty()
645 Перебор — for (FPrioritizerInfo& Info : PrioritizerInfos)
647   Вызывает Info.Prioritizer->RemoveConnection(ConnectionId)
```

<a id="sym-1490963"></a>

## UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 656 · function

```
void UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects()
```

AST · строки 656–727

```
658 Вызывает IRIS_PROFILER_SCOPE(FReplicationPrioritization_UpdatePrioritiesForNewAndDeletedObjects)
660 Объявляет — const FNetBitArrayView PrevScopedIndices = NetRefHandleManager->GetPrevFrameScopableInternalIndices();
661 Объявляет — const FNetBitArrayView ScopedIndices = NetRefHandleManager->GetCurrentFrameScopableInternalIndices();
663 Объявляет — auto ForEachRemovedObject = [this](uint32 ObjectIndex) { uint8& Prioritizer = ObjectIndexToPrioritizer[ObjectIndex]; if (Prioritizer != FReplicationPrioritization_InvalidNetObjectPrioritizerIndex) { FPrioritizerInfo& OldPrioritizerInfo = PrioritizerInfos[Prioritizer]; --OldPrioritizerInfo.ObjectCount; OldPrioritizerInfo.Prioritizer->RemoveObject(ObjectIndex, NetObjectPrioritizationInfos[ObjectIndex]); } Prioritizer = FReplicationPrioritization_InvalidNetObjectPrioritizerIndex; DefaultPriorities[ObjectIndex] = DefaultPriority; };
677 Объявляет — TArray<FInternalNetRefIndex> NewIndices;
678 Объявляет — TFunction<void(FInternalNetRefIndex)> DoNothing = [](FInternalNetRefIndex ObjectIndex){};
679 Объявляет — TFunction<void(FInternalNetRefIndex)> AddIndexAndClearFromNewPriority = [&NewIndices, this](FInternalNetRefIndex ObjectIndex) { NewIndices.Add(ObjectIndex); // Prevent the same index from being added twice this->ObjectsWithNewStaticPriority.ClearBit(ObjectIndex); };
686 Объявляет — TFunction<void(FInternalNetRefIndex)> ForEachNewObject = (ConnectionCount > 0 ? AddIndexAndClearFromNewPriority : DoNothing);
687 Если (ConnectionCount > 0)
689   Вызывает NewIndices.Reserve(FMath::Min(1024U, MaxInternalNetRefIndex))
692 Вызывает FNetBitArrayView::ForAllExclusiveBits(ScopedIndices, PrevScopedIndices, ForEachNewObject, ForEachRemovedObject)
694 Если (HasNewObjectsWithStaticPriority)
696   Записывает в HasNewObjectsWithStaticPriority значение 0
698   Если (ConnectionCount > 0)
700     Вызывает ObjectsWithNewStaticPriority.ForAllSetBits([this, &NewIndices](FInternalNetRefIndex ObjectIndex) { NewIndices.Add(ObjectIndex); })
707   Вызывает ObjectsWithNewStaticPriority.ClearAllBits()
711 Если (NewIndices.Num() > 0 && ConnectionCount > 0)
713   Объявляет — const TArrayView<FInternalNetRefIndex> ObjectIndices = MakeArrayView(NewIndices);
714   Перебор — for (FPerConnectionInfo& ConnectionInfo : ConnectionInfos)
716     Если (!ConnectionInfo.IsValid)
718       Переходит к следующей итерации — continue;
721     Перебор — for (const FInternalNetRefIndex ObjectIndex : ObjectIndices)
723       Записывает в ConnectionInfo.Priorities[ObjectIndex] значение DefaultPriorities[ObjectIndex]
```

<a id="sym-1490964"></a>

## UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0202

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 664 · function

```
UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0202(uint32 ObjectIndex)
```

Лямбда AST · строки 664–675

```
663 Захват лямбды — [this]
665 Объявляет — uint8& Prioritizer = ObjectIndexToPrioritizer[ObjectIndex];
666 Если (Prioritizer != FReplicationPrioritization_InvalidNetObjectPrioritizerIndex)
668   Объявляет — FPrioritizerInfo& OldPrioritizerInfo = PrioritizerInfos[Prioritizer];
669   Операция — --OldPrioritizerInfo.ObjectCount
670   Вызывает OldPrioritizerInfo.Prioritizer->RemoveObject(ObjectIndex, NetObjectPrioritizationInfos[ObjectIndex])
673 Записывает в Prioritizer значение FReplicationPrioritization_InvalidNetObjectPrioritizerIndex
674 Записывает в DefaultPriorities[ObjectIndex] значение DefaultPriority
```

<a id="sym-1490965"></a>

## UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0302

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 678 · function

```
UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0302(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 678–678

```
678 Захват лямбды — []
678 Пустое тело функции.
```

<a id="sym-1490966"></a>

## UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0402

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 680 · function

```
UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0402(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 680–684

```
679 Захват лямбды — [&NewIndices, this]
681 Вызывает NewIndices.Add(ObjectIndex)
683 Вызывает this->ObjectsWithNewStaticPriority.ClearBit(ObjectIndex)
```

<a id="sym-1490967"></a>

## UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0502

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 701 · function

```
UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects::__anon4ea3d51a0502(FInternalNetRefIndex ObjectIndex)
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [this, &NewIndices]
702 Вызывает NewIndices.Add(ObjectIndex)
```

<a id="sym-1490968"></a>

## UE::Net::Private::FReplicationPrioritization::PrioritizeForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 733 · function

```
void UE::Net::Private::FReplicationPrioritization::PrioritizeForConnection(uint32 ConnId,FPrioritizerBatchHelper & BatchHelper,const FNetBitArrayView Objects)
```

AST · строки 733–805

```
735 Вызывает IRIS_PROFILER_SCOPE(FReplicationPrioritization_PrioritizeForConnection)
737 Объявляет — FPerConnectionInfo& ConnInfo = ConnectionInfos[ConnId];
739 Объявляет — FNetObjectPrioritizationParams PrioParameters;
742 Записывает в PrioParameters.Priorities значение ConnInfo.Priorities.GetData()
743 Записывает в PrioParameters.PrioritizationInfos значение NetObjectPrioritizationInfos.GetData()
744 Записывает в PrioParameters.ConnectionId значение ConnId
745 Записывает в PrioParameters.View значение Connections->GetReplicationView(ConnId)
752 Вызывает BatchHelper.InitForConnection()
753 Цикл с условием — while (true)
755   Объявляет — const FPrioritizerBatchHelper::EBatchProcessStatus ProcessStatus = BatchHelper.PrepareBatch(ConnInfo, Objects, ObjectIndexToPrioritizer.GetData(), DefaultPriorities.GetData());
756   Если (ProcessStatus == FPrioritizerBatchHelper::EBatchProcessStatus::ProcessAllBatchesAndStop)
758     Перебор — for (FPrioritizerBatchHelper::FPerPrioritizerInfo& PerPrioritizerInfo : BatchHelper.PerPrioritizerInfos)
760       Цикл — for (int32 ObjectCount = PerPrioritizerInfo.ObjectIndices.Num(); ObjectCount > 0; ObjectCount = PerPrioritizerInfo.ObjectIndices.Num())
762         Записывает в PrioParameters.ObjectIndices значение PerPrioritizerInfo.ObjectIndices.GetFirstChunkData()
763         Записывает в PrioParameters.ObjectCount значение PerPrioritizerInfo.ObjectIndices.GetFirstChunkNum()
765         Объявляет — const int32 PrioritizerIndex = static_cast<int32>(&PerPrioritizerInfo - BatchHelper.PerPrioritizerInfos.GetData());
766         Объявляет — UNetObjectPrioritizer* Prioritizer = PrioritizerInfos[PrioritizerIndex].Prioritizer.Get();
767         Вызывает Prioritizer->Prioritize(PrioParameters)
769         Вызывает PerPrioritizerInfo.ObjectIndices.PopChunkSafe()
772     Выходит из ближайшего цикла или switch — break;
774   Иначе
774     Если (ProcessStatus == FPrioritizerBatchHelper::EBatchProcessStatus::ProcessFullBatchesAndContinue)
776       Перебор — for (FPrioritizerBatchHelper::FPerPrioritizerInfo& PerPrioritizerInfo : BatchHelper.PerPrioritizerInfos)
778         Если (PerPrioritizerInfo.ObjectIndices.Num() < FPrioritizerBatchHelper::MaxObjectCountPerBatch)
780           Переходит к следующей итерации — continue;
783         Записывает в PrioParameters.ObjectIndices значение PerPrioritizerInfo.ObjectIndices.GetFirstChunkData()
784         Записывает в PrioParameters.ObjectCount значение PerPrioritizerInfo.ObjectIndices.GetFirstChunkNum()
786         Объявляет — const int32 PrioritizerIndex = static_cast<int32>(&PerPrioritizerInfo - BatchHelper.PerPrioritizerInfos.GetData());
787         Объявляет — UNetObjectPrioritizer* Prioritizer = PrioritizerInfos[PrioritizerIndex].Prioritizer.Get();
788         Вызывает Prioritizer->Prioritize(PrioParameters)
790         Вызывает PerPrioritizerInfo.ObjectIndices.PopChunkSafe()
793       Переходит к следующей итерации — continue;
797   Выходит из ближайшего цикла или switch — break;
801 Если (CVar_ForceConnectionViewerPriority > 0)
803   Вызывает SetHighPriorityOnViewTargets(MakeArrayView(ConnInfo.Priorities), PrioParameters.View)
```

<a id="sym-1490969"></a>

## UE::Net::Private::FReplicationPrioritization::SetHighPriorityOnViewTargets

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 807 · function

```
void UE::Net::Private::FReplicationPrioritization::SetHighPriorityOnViewTargets(const TArrayView<float> & Priorities,const FReplicationView & ReplicationView)
```

AST · строки 807–833

```
809 Объявляет — using namespace UE::Net::Private;
812 Объявляет — TArray<FNetHandle, TInlineAllocator<16>> ViewTargets;
813 Перебор — for (const FReplicationView::FView& View : ReplicationView.Views)
815   Если (View.Controller.IsValid())
817     Вызывает ViewTargets.Add(View.Controller)
819   Если (View.ViewTarget != View.Controller && View.ViewTarget.IsValid())
821     Вызывает ViewTargets.Add(View.ViewTarget)
825 Перебор — for (FNetHandle NetHandle : ViewTargets)
827   Объявляет — const FInternalNetRefIndex ViewTargetInternalIndex = NetRefHandleManager->GetInternalIndexFromNetHandle(NetHandle);
828   Если (ViewTargetInternalIndex != InvalidInternalNetRefIndex)
830     Записывает в Priorities[ViewTargetInternalIndex] значение ViewTargetHighPriority
```

<a id="sym-1490970"></a>

## UE::Net::Private::FReplicationPrioritization::NotifyPrioritizersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 838 · function

```
void UE::Net::Private::FReplicationPrioritization::NotifyPrioritizersOfDirtyObjects(const FNetBitArrayView & DirtyObjectsThisFrame)
```

AST · строки 838–858

```
840 Вызывает IRIS_PROFILER_SCOPE(FReplicationPrioritization_NotifyPrioritizersOfDirtyObjects)
842 Объявляет — FUpdateDirtyObjectsBatchHelper BatchHelper(NetRefHandleManager, PrioritizerInfos.Num());
844 Объявляет — constexpr SIZE_T MaxBatchObjectCount = FUpdateDirtyObjectsBatchHelper::Constants::MaxObjectCountPerBatch;
845 Объявляет — FInternalNetRefIndex ObjectIndices[MaxBatchObjectCount];
847 Объявляет — const uint32 BitCount = ~0U;
848 Цикл — for (uint32 ObjectCount, StartIndex = 0; (ObjectCount = DirtyObjectsThisFrame.GetSetBitIndices(StartIndex, BitCount, ObjectIndices, MaxBatchObjectCount)) > 0; )
850   Вызывает BatchNotifyPrioritizersOfDirtyObjects(BatchHelper, ObjectIndices, ObjectCount)
852   Записывает в StartIndex значение ObjectIndices[ObjectCount - 1] + 1U
853   Если ((StartIndex == DirtyObjectsThisFrame.GetNumBits()) | (ObjectCount < MaxBatchObjectCount))
855     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1490971"></a>

## UE::Net::Private::FReplicationPrioritization::BatchNotifyPrioritizersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 860 · function

```
void UE::Net::Private::FReplicationPrioritization::BatchNotifyPrioritizersOfDirtyObjects(FUpdateDirtyObjectsBatchHelper & BatchHelper,FInternalNetRefIndex * ObjectIndices,uint32 ObjectCount)
```

AST · строки 860–883

```
862 Вызывает BatchHelper.PrepareBatch(ObjectIndices, ObjectCount, ObjectIndexToPrioritizer.GetData())
864 Объявляет — FNetObjectPrioritizerUpdateParams UpdateParameters;
865 Записывает в UpdateParameters.StateBuffers значение &NetRefHandleManager->GetReplicatedObjectStateBuffers()
866 Записывает в UpdateParameters.PrioritizationInfos значение NetObjectPrioritizationInfos.GetData()
868 Перебор — for (const FUpdateDirtyObjectsBatchHelper::FPerPrioritizerInfo& PerPrioritizerInfo : BatchHelper.PerPrioritizerInfos)
870   Если (PerPrioritizerInfo.ObjectCount == 0)
872     Переходит к следующей итерации — continue;
875   Записывает в UpdateParameters.ObjectIndices значение PerPrioritizerInfo.ObjectIndices
876   Записывает в UpdateParameters.ObjectCount значение PerPrioritizerInfo.ObjectCount
877   Записывает в UpdateParameters.InstanceProtocols значение PerPrioritizerInfo.InstanceProtocols
879   Объявляет — const int32 PrioritizerIndex = static_cast<int32>(&PerPrioritizerInfo - BatchHelper.PerPrioritizerInfos.GetData());
880   Объявляет — UNetObjectPrioritizer* Prioritizer = PrioritizerInfos[PrioritizerIndex].Prioritizer.Get();
881   Вызывает Prioritizer->UpdateObjects(UpdateParameters)
```

<a id="sym-1490972"></a>

## UE::Net::Private::FReplicationPrioritization::InitPrioritizers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.cpp, строка 885 · function

```
void UE::Net::Private::FReplicationPrioritization::InitPrioritizers()
```

AST · строки 885–926

```
896 Записывает в PrioritizerDefinitions значение TStrongObjectPtr<UNetObjectPrioritizerDefinitions>(NewObject<UNetObjectPrioritizerDefinitions>())
897 Объявляет — TArray<FNetObjectPrioritizerDefinition> Definitions;
898 Вызывает PrioritizerDefinitions->GetValidDefinitions(Definitions)
901 Вызывает check(Definitions.Num() <= 256)
903 Вызывает PrioritizerInfos.Reserve(Definitions.Num())
904 Перебор — for (FNetObjectPrioritizerDefinition& Definition : Definitions)
906   Объявляет — TStrongObjectPtr<UNetObjectPrioritizer> Prioritizer(NewObject<UNetObjectPrioritizer>((UObject*)GetTransientPackage(), Definition.Class, MakeUniqueObjectName(nullptr, Definition.Class, Definition.PrioritizerName)));
908   Объявляет — FNetObjectPrioritizerInitParams InitParams;
909   Записывает в InitParams.ReplicationSystem значение ReplicationSystem
910   Записывает в InitParams.Config значение (Definition.ConfigClass != nullptr ? NewObject<UNetObjectPrioritizerConfig>((UObject*)GetTransientPackage(), Definition.ConfigClass) : nullptr)
911   Записывает в InitParams.AbsoluteMaxNetObjectCount значение NetRefHandleManager->GetMaxActiveObjectCount()
912   Записывает в InitParams.CurrentMaxInternalIndex значение MaxInternalNetRefIndex
913   Записывает в InitParams.MaxConnectionCount значение Connections->GetMaxConnectionCount()
915   Вызывает Prioritizer->Init(InitParams)
917   Объявляет — FPrioritizerInfo& Info = PrioritizerInfos.Emplace_GetRef();
918   Записывает в Info.Prioritizer значение Prioritizer
919   Записывает в Info.Name значение Definition.PrioritizerName
920   Записывает в Info.ObjectCount значение 0
923 Ветка препроцессора — #if UE_GAME || UE_SERVER
924   Вызывает UE_CLOGF(PrioritizerInfos.Num() == 0, LogIris, Warning, "%ls", TEXT("No prioritizers have been registered. This may result in a bad gameplay experience because nearby actors will not have higher priority than actors far away."))
```

<a id="sym-1490973"></a>

## UE::Net::Private::FReplicationPrioritization::FReplicationPrioritization

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 45 · prototype

```
UE::Net::Private::FReplicationPrioritization::FReplicationPrioritization()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490949)

<a id="sym-1490974"></a>

## UE::Net::Private::FReplicationPrioritization::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 47 · prototype

```
void UE::Net::Private::FReplicationPrioritization::Init(FReplicationPrioritizationInitParams & Params)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490950)

<a id="sym-1490975"></a>

## UE::Net::Private::FReplicationPrioritization::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 48 · prototype

```
void UE::Net::Private::FReplicationPrioritization::Deinit()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490951)

<a id="sym-1490976"></a>

## UE::Net::Private::FReplicationPrioritization::OnMaxInternalNetRefIndexIncreased

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 51 · prototype

```
void UE::Net::Private::FReplicationPrioritization::OnMaxInternalNetRefIndexIncreased(FInternalNetRefIndex NewMaxInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490954)

Комментарий исходника

```
Called when the maximum InternalNetRefIndex increased and we need to realloc our lists
```

<a id="sym-1490977"></a>

## UE::Net::Private::FReplicationPrioritization::Prioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 53 · prototype

```
void UE::Net::Private::FReplicationPrioritization::Prioritize(const FNetBitArrayView & ConnectionsToSend,const FNetBitArrayView & DirtyObjectsThisFrame)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490959)

<a id="sym-1490978"></a>

## UE::Net::Private::FReplicationPrioritization::SetStaticPriority

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 55 · prototype

```
void UE::Net::Private::FReplicationPrioritization::SetStaticPriority(FInternalNetRefIndex ObjectIndex,float Prio)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490955)

<a id="sym-1490979"></a>

## UE::Net::Private::FReplicationPrioritization::SetPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 56 · prototype

```
bool UE::Net::Private::FReplicationPrioritization::SetPrioritizer(FInternalNetRefIndex ObjectIndex,FNetObjectPrioritizerHandle Prioritizer)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490956)

<a id="sym-1490980"></a>

## UE::Net::Private::FReplicationPrioritization::GetPrioritizerHandle

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 57 · prototype

```
FNetObjectPrioritizerHandle UE::Net::Private::FReplicationPrioritization::GetPrioritizerHandle(const FName PrioritizerName) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490957)

<a id="sym-1490981"></a>

## UE::Net::Private::FReplicationPrioritization::GetPrioritizer

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 58 · prototype

```
UNetObjectPrioritizer * UE::Net::Private::FReplicationPrioritization::GetPrioritizer(const FName PrioritizerName) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490958)

<a id="sym-1490982"></a>

## UE::Net::Private::FReplicationPrioritization::AddConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 60 · prototype

```
void UE::Net::Private::FReplicationPrioritization::AddConnection(uint32 ConnectionId,ENetConnectionTraits NetConnectionTraits)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490961)

<a id="sym-1490983"></a>

## UE::Net::Private::FReplicationPrioritization::RemoveConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 61 · prototype

```
void UE::Net::Private::FReplicationPrioritization::RemoveConnection(uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490962)

<a id="sym-1490984"></a>

## UE::Net::Private::FReplicationPrioritization::GetObjectPriorityForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 63 · function

```
float UE::Net::Private::FReplicationPrioritization::GetObjectPriorityForConnection(uint32 ConnectionId,FInternalNetRefIndex InternalIndex) const
```

AST · строки 63–66

```
65 Возвращает GetPrioritiesForConnection(ConnectionId)[InternalIndex]
```

<a id="sym-1490985"></a>

## UE::Net::Private::FReplicationPrioritization::SetNetObjectListsSize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 72 · prototype

```
void UE::Net::Private::FReplicationPrioritization::SetNetObjectListsSize(FInternalNetRefIndex MaxInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490952)

<a id="sym-1490986"></a>

## UE::Net::Private::FReplicationPrioritization::ResizePrioritiesList

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 73 · prototype

```
void UE::Net::Private::FReplicationPrioritization::ResizePrioritiesList(TArray<float> & OutPriorities,FInternalNetRefIndex MaxInternalIndex)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490953)

<a id="sym-1490987"></a>

## UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 75 · prototype

```
void UE::Net::Private::FReplicationPrioritization::UpdatePrioritiesForNewAndDeletedObjects()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490963)

<a id="sym-1490988"></a>

## UE::Net::Private::FReplicationPrioritization::PrioritizeForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 76 · prototype

```
void UE::Net::Private::FReplicationPrioritization::PrioritizeForConnection(uint32 ConnId,FPrioritizerBatchHelper & BatchHelper,FNetBitArrayView Objects)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490968)

<a id="sym-1490989"></a>

## UE::Net::Private::FReplicationPrioritization::SetHighPriorityOnViewTargets

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 77 · prototype

```
void UE::Net::Private::FReplicationPrioritization::SetHighPriorityOnViewTargets(const TArrayView<float> & Priorities,const FReplicationView & View)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490969)

<a id="sym-1490990"></a>

## UE::Net::Private::FReplicationPrioritization::NotifyPrioritizersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 78 · prototype

```
void UE::Net::Private::FReplicationPrioritization::NotifyPrioritizersOfDirtyObjects(const FNetBitArrayView & DirtyObjectsThisFrame)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490970)

<a id="sym-1490991"></a>

## UE::Net::Private::FReplicationPrioritization::BatchNotifyPrioritizersOfDirtyObjects

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 79 · prototype

```
void UE::Net::Private::FReplicationPrioritization::BatchNotifyPrioritizersOfDirtyObjects(FUpdateDirtyObjectsBatchHelper & BatchHelper,FInternalNetRefIndex * ObjectIndices,uint32 ObjectCount)
```

[Разбор связанной реализации](symbols-1491.md#sym-1490971)

<a id="sym-1490992"></a>

## UE::Net::Private::FReplicationPrioritization::InitPrioritizers

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 80 · prototype

```
void UE::Net::Private::FReplicationPrioritization::InitPrioritizers()
```

[Разбор связанной реализации](symbols-1491.md#sym-1490972)

<a id="sym-1490993"></a>

## UE::Net::Private::FReplicationPrioritization::GetPrioritiesForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 86 · prototype

```
TConstArrayView<float> UE::Net::Private::FReplicationPrioritization::GetPrioritiesForConnection(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1491.md#sym-1490995)

Комментарий исходника

```
For testing
```

<a id="sym-1490994"></a>

## UE::Net::Private::FReplicationPrioritization::FPerConnectionInfo::FPerConnectionInfo

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 97 · function

```
UE::Net::Private::FReplicationPrioritization::FPerConnectionInfo::FPerConnectionInfo()
```

AST · строки 97–97

```
97 Инициализирует — : NextObjectIndexToProcess(0), IsValid(0)
97 Пустое тело функции.
```

<a id="sym-1490995"></a>

## UE::Net::Private::FReplicationPrioritization::GetPrioritiesForConnection

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/ReplicationPrioritization.h, строка 126 · function

```
TConstArrayView<float> UE::Net::Private::FReplicationPrioritization::GetPrioritiesForConnection(uint32 ConnectionId) const
```

Возвращает результат MakeArrayView с аргументами ConnectionInfos[ConnectionId].Priorities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает MakeArrayView(ConnectionInfos[ConnectionId].Priorities)
```

<a id="sym-1490996"></a>

## USphereNetObjectPrioritizer::Init

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.cpp, строка 12 · function

```
void USphereNetObjectPrioritizer::Init(FNetObjectPrioritizerInitParams & Params)
```

AST · строки 12–18

```
14 Вызывает checkf(Params.Config != nullptr, TEXT("Need config to operate."))
15 Записывает в Config значение TStrongObjectPtr<USphereNetObjectPrioritizerConfig>(CastChecked<USphereNetObjectPrioritizerConfig>(Params.Config))
17 Вызывает Super::Init(Params)
```

<a id="sym-1490997"></a>

## USphereNetObjectPrioritizer::Deinit

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.cpp, строка 20 · function

```
void USphereNetObjectPrioritizer::Deinit()
```

AST · строки 20–25

```
22 Вызывает Super::Deinit()
24 Записывает в Config значение nullptr
```

<a id="sym-1490998"></a>

## USphereNetObjectPrioritizer::Prioritize

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.cpp, строка 27 · function

```
void USphereNetObjectPrioritizer::Prioritize(FNetObjectPrioritizationParams & PrioritizationParams)
```

AST · строки 27–52

```
29 Вызывает IRIS_PROFILER_SCOPE(USphereNetObjectPrioritizer_Prioritize)
31 Объявляет — FMemStack& Mem = FMemStack::Get();
32 Объявляет — FMemMark MemMark(Mem);
35 Объявляет — constexpr uint32 MaxBatchObjectCount = 1024U;
37 Объявляет — uint32 BatchObjectCount = FMath::Min((PrioritizationParams.ObjectCount + 3U) & ~3U, MaxBatchObjectCount);
38 Объявляет — FBatchParams BatchParams;
39 Вызывает SetupBatchParams(BatchParams, PrioritizationParams, BatchObjectCount, Mem)
41 Цикл — for (uint32 ObjectIt = 0, ObjectEndIt = PrioritizationParams.ObjectCount; ObjectIt < ObjectEndIt; )
43   Объявляет — const uint32 CurrentBatchObjectCount = FMath::Min(ObjectEndIt - ObjectIt, MaxBatchObjectCount);
45   Записывает в BatchParams.ObjectCount значение CurrentBatchObjectCount
46   Вызывает PrepareBatch(BatchParams, PrioritizationParams, ObjectIt)
47   Вызывает PrioritizeBatch(BatchParams)
48   Вызывает FinishBatch(BatchParams, PrioritizationParams, ObjectIt)
50   Обновляет ObjectIt операцией += с CurrentBatchObjectCount
```

<a id="sym-1490999"></a>

## USphereNetObjectPrioritizer::PrepareBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.cpp, строка 54 · function

```
void USphereNetObjectPrioritizer::PrepareBatch(FBatchParams & BatchParams,const FNetObjectPrioritizationParams & PrioritizationParams,uint32 ObjectIndexStartOffset)
```

AST · строки 54–91

```
56 Вызывает IRIS_PROFILER_SCOPE(USphereNetObjectPrioritizer_PrepareBatch)
57 Объявляет — const float* ExternalPriorities = PrioritizationParams.Priorities;
58 Объявляет — const uint32* ObjectIndices = PrioritizationParams.ObjectIndices;
59 Объявляет — const FNetObjectPrioritizationInfo* PrioritizationInfos = PrioritizationParams.PrioritizationInfos;
61 Объявляет — float* LocalPriorities = BatchParams.Priorities;
62 Объявляет — VectorRegister* Positions = BatchParams.Positions;
66 Объявляет — uint32 LocalObjIt = 0;
67 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = ObjIt + BatchParams.ObjectCount; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
69   Объявляет — const uint32 ObjectIndex = ObjectIndices[ObjIt];
70   Записывает в LocalPriorities[LocalObjIt] значение ExternalPriorities[ObjectIndex]
75 Объявляет — uint32 LocalObjIt = 0;
77 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = ObjIt + BatchParams.ObjectCount; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
79   Объявляет — const uint32 ObjectIndex = ObjectIndices[ObjIt];
80   Объявляет — const FObjectLocationInfo& Info = static_cast<const FObjectLocationInfo&>(PrioritizationInfos[ObjectIndex]);
81   Записывает в Positions[LocalObjIt] значение GetLocation(Info)
86 Цикл — for (uint32 ObjIt = ObjectIndexStartOffset, ObjEndIt = (ObjIt + 3U) & ~3U; ObjIt != ObjEndIt; ++ObjIt, ++LocalObjIt)
88   Записывает в LocalPriorities[LocalObjIt] значение 0.0f
89   Записывает в Positions[LocalObjIt] значение VectorZero()
```

<a id="sym-1491000"></a>

## USphereNetObjectPrioritizer::PrioritizeBatch

Source/Runtime/Net/Iris/Private/Iris/ReplicationSystem/Prioritization/SphereNetObjectPrioritizer.cpp, строка 93 · function

```
void USphereNetObjectPrioritizer::PrioritizeBatch(FBatchParams & BatchParams)
```

AST · строки 93–108

```
95 Объявляет — const int32 ViewCount = BatchParams.View.Views.Num();
96 Если (ViewCount == 1)
98   Вызывает PrioritizeBatchForSingleView(BatchParams)
100 Иначе
100   Если (ViewCount == 2)
102     Вызывает PrioritizeBatchForDualView(BatchParams)
104   Иначе
106     Вызывает PrioritizeBatchForMultiView(BatchParams)
```

